//! Changes the file with the settings, which other programs may use too.

use std::fs::{self, File, OpenOptions};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

use serde_json::{Map, Value};

#[cfg(unix)]
use pyext::log::Logger;

use crate::{Device, Loaded, Result, yaml};

#[cfg(unix)]
const LOG: Logger = Logger("mineru");

/// Takes from others what they may do with a file.
#[cfg(unix)]
pub(crate) fn make_private(path: &Path) -> io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    // Rights that a folder of macOS gives to new files go beyond the mode.
    #[cfg(target_os = "macos")]
    private::protect(path)?;
    let mode = fs::metadata(path)?.permissions().mode();
    if mode & 0o077 != 0 {
        fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o700))?;
    }
    Ok(())
}

/// Takes from others the right to change what is in the folder with MinerU's
/// files, if it is the usual one: with it, they could put another file with
/// settings there. A folder that somebody chose stays as it is.
#[cfg(unix)]
pub(crate) fn protect_home(folder: &Path) -> io::Result<()> {
    use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
    let is_chosen = |name| std::env::var_os(name).is_some_and(|value| !value.is_empty());
    let is_plain = folder.is_absolute() && folder.components().collect::<PathBuf>().as_os_str() == folder.as_os_str();
    let is_plain = is_plain && !folder.components().any(|part| part == std::path::Component::ParentDir);
    if is_chosen("MINERU_HOME") || is_chosen("MINERU_CONFIG") || !is_plain {
        return Ok(());
    }
    let known = fs::symlink_metadata(folder)?;
    if !known.is_dir() || known.mode() & 0o022 == 0 {
        return Ok(());
    }
    // The same folder is looked at and changed, whatever its path leads to by now.
    let opened = OpenOptions::new().read(true).custom_flags(libc::O_DIRECTORY | libc::O_NOFOLLOW).open(folder)?;
    let known = opened.metadata()?;
    // SAFETY: has no conditions.
    let is_own = known.uid() == unsafe { libc::getuid() };
    if is_own && known.mode() & 0o022 != 0 {
        let mode = known.mode() & 0o7777 & !0o022;
        opened.set_permissions(fs::Permissions::from_mode(mode))?;
        LOG.warning(&format!("others may not change {} any more (it has the mode {mode:o} now)", folder.display()));
    }
    Ok(())
}

#[cfg(not(unix))]
pub(crate) fn protect_home(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Leaves a file to this user and the system, as Python does.
#[cfg(windows)]
pub(crate) fn make_private(path: &Path) -> io::Result<()> {
    private::protect(path)
}

#[cfg(not(any(unix, windows)))]
pub(crate) fn make_private(_: &Path) -> io::Result<()> {
    Ok(())
}

/// Writes a file that nobody else can read, and that is only seen when it is
/// whole.
pub fn write_private(path: &Path, text: &str) -> io::Result<()> {
    let part = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let done = options
        .open(&part)
        .and_then(|mut file| make_private(&part).and_then(|()| file.write_all(text.as_bytes())))
        .and_then(|()| fs::rename(&part, path));
    if done.is_err() {
        let _ = fs::remove_file(part);
    }
    done
}

/// The settings' file with something more at the end of its name.
fn beside(file: &Path, end: &str) -> PathBuf {
    let mut name = file.as_os_str().to_owned();
    name.push(end);
    name.into()
}

/// Makes the folder with the settings' file, for this user only.
pub(crate) fn make_folder(folder: &Path) -> io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    #[cfg(unix)]
    std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
    builder.recursive(true).create(folder)
}

/// Holds others off until it is dropped; waits for them at most so long.
fn lock(path: &Path, most: Option<Duration>) -> io::Result<File> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let file = OpenOptions::new().write(true).create(true).truncate(false).open(path)?;
    let Some(most) = most else {
        file.lock()?;
        return Ok(file);
    };
    let start = Instant::now();
    loop {
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(fs::TryLockError::Error(e)) => return Err(e),
            Err(fs::TryLockError::WouldBlock) if start.elapsed() >= most => return Err(io::ErrorKind::TimedOut.into()),
            Err(fs::TryLockError::WouldBlock) => std::thread::sleep(Duration::from_millis(50)),
        }
    }
}

impl Loaded {
    /// Holds off others that change the file.
    pub(crate) fn hold(&self) -> io::Result<File> {
        lock(&beside(&self.file, ".lock"), None)
    }

    /// Holds off others that look for the best device. They may measure for a
    /// while.
    pub fn hold_device(&self) -> io::Result<File> {
        lock(&beside(&self.file, ".onnx-selection.lock"), Some(Duration::from_secs(30)))
    }

    /// Where the times are that the choice of a device came from.
    pub fn calibration_file(&self) -> PathBuf {
        beside(&self.file, ".onnx-calibration.json")
    }

    /// The file as it is, without the variables in it filled in.
    pub(crate) fn raw(&self) -> Result<Value> {
        match fs::read_to_string(&self.file) {
            Ok(text) => yaml::read(&text, &Ok),
            Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Value::Null),
            Err(e) => Err(e.to_string()),
        }
    }

    /// Notes which device is best, if the file leaves that open.
    pub fn save_device(&self, device: Device) -> Result<()> {
        let failed = |e: io::Error| format!("{}: {e}", self.file.display());
        let _lock = self.hold().map_err(failed)?;
        let mut tree = self.raw()?;
        if tree["model"]["onnx_device"].as_str().is_some_and(|device| device != "auto") {
            return Ok(());
        }
        *place(&mut tree, &["model", "onnx_device"]) = device.name().into();
        write_private(&self.file, &yaml::write(&tree)).map_err(failed)
    }
}

/// The place of a setting, which is made if it is not there.
pub(crate) fn place<'t>(tree: &'t mut Value, path: &[&str]) -> &'t mut Value {
    path.iter().fold(tree, |tree, name| {
        if !tree.is_object() {
            *tree = Value::Object(Map::new());
        }
        &mut tree[*name]
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_device_is_only_noted_if_none_is_named() {
        let folder = std::env::temp_dir().join(format!("config-update-{}", std::process::id()));
        let file = folder.join("config.yaml");
        let loaded = Loaded {
            config: crate::Config::default(),
            file: file.clone(),
            has_file: false,
            in_file: Value::Null,
            in_environment: Value::Null,
        };
        loaded.save_device(Device::Gpu).unwrap();
        assert_eq!(fs::read_to_string(&file).unwrap(), "model:\n  onnx_device: gpu\n");
        fs::write(&file, "log: {level: '${LEVEL}'}\nmodel: {onnx_device: auto, source: x}\n").unwrap();
        loaded.save_device(Device::Cpu).unwrap();
        loaded.save_device(Device::Gpu).unwrap();
        // the variable stays as it was written, and the first choice stays
        let wanted = serde_json::json!({"log": {"level": "${LEVEL}"}, "model": {"onnx_device": "cpu", "source": "x"}});
        assert_eq!(loaded.raw().unwrap(), wanted);
        fs::remove_dir_all(folder).unwrap();
    }
}

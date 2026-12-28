//! The secret of the document library, which is made at its first start.

use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::Path;

use serde_json::{Map, Value};

use crate::{Loaded, Result, yaml};

/// Whether a text can be a secret: long enough, and nothing that a header
/// cannot have.
pub fn is_token(token: &str) -> bool {
    token.len() >= 32 && token.bytes().all(|b| b.is_ascii_alphanumeric() || b"._~+/=-".contains(&b))
}

fn new_token() -> Result<String> {
    const LETTERS: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789-_";
    let mut bytes = [0; 43];
    getrandom::fill(&mut bytes).map_err(|e| e.to_string())?;
    Ok(bytes.iter().map(|byte| char::from(LETTERS[usize::from(byte % 64)])).collect())
}

/// Takes from others what they may do with a file.
#[cfg(unix)]
fn make_private(path: &Path) -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let mode = fs::metadata(path)?.permissions().mode();
    if mode & 0o077 != 0 {
        fs::set_permissions(path, fs::Permissions::from_mode(mode & 0o700))?;
    }
    Ok(())
}

#[cfg(not(unix))]
fn make_private(_: &Path) -> std::io::Result<()> {
    Ok(())
}

/// Writes a file that nobody else can read, and that is only seen when it is
/// whole.
fn write_private(path: &Path, text: &str) -> std::io::Result<()> {
    let part = path.with_extension(format!("{}.tmp", std::process::id()));
    let mut options = OpenOptions::new();
    options.write(true).create(true).truncate(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let done = options
        .open(&part)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .and_then(|()| make_private(&part))
        .and_then(|()| fs::rename(&part, path));
    if done.is_err() {
        let _ = fs::remove_file(part);
    }
    done
}

/// Loads the settings for the library, and makes its secret if it has none.
pub fn load_for_library() -> Result<Loaded> {
    let loaded = Loaded::load()?;
    let failed = |e: std::io::Error| format!("{}: {e}", loaded.file.display());
    if let Some(folder) = loaded.file.parent() {
        fs::create_dir_all(folder).map_err(failed)?;
    }
    let mut lock = loaded.file.clone().into_os_string();
    lock.push(".lock");
    let lock = File::create(lock).map_err(failed)?;
    lock.lock().map_err(failed)?;
    // Another program may have written it meanwhile.
    let loaded = Loaded::load()?;
    if loaded.has_file {
        make_private(&loaded.file).map_err(failed)?;
    }
    if let Some(token) = &loaded.config.doclib.auth.token {
        let message = "Doclib token must contain at least 32 ASCII Bearer-token characters.";
        return if is_token(token) { Ok(loaded) } else { Err(message.into()) };
    }
    let mut tree = match loaded.has_file {
        true => yaml::read(&fs::read_to_string(&loaded.file).map_err(failed)?, &Ok)?,
        false => Value::Null,
    };
    let mut place = &mut tree;
    for name in ["doclib", "auth"] {
        if !place.is_object() {
            *place = Value::Object(Map::new());
        }
        place = &mut place[name];
    }
    if !place.is_object() {
        *place = Value::Object(Map::new());
    }
    place["token"] = new_token()?.into();
    write_private(&loaded.file, &yaml::write(&tree)).map_err(failed)?;
    Loaded::load()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tokens() {
        let token = new_token().unwrap();
        assert!(is_token(&token) && token.len() == 43 && token != new_token().unwrap());
        assert!(!is_token("short") && !is_token(&"ä".repeat(40)) && !is_token(&" ".repeat(40)));
    }
}

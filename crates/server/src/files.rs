//! Files that were sent and results, kept by the hash of their content.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use pyext::log::Logger;
use sha2::{Digest, Sha256};

use crate::problem::{Problem, Result};
use crate::time::{now, token};

const LOG: Logger = Logger("mineru.server");

/// A name under which some content can be asked for.
#[derive(Clone, Debug)]
pub struct View {
    pub name: String,
    pub bytes: u64,
    pub sha256: String,
    pub created: u64,
    /// `None` while its task is not over, or if it is kept for ever.
    pub expires: Option<f64>,
    /// Whether it is a result and not a file that was sent.
    pub is_result: bool,
    /// Who may use it.
    pub owner: String,
}

#[derive(Default)]
struct State {
    views: HashMap<String, View>,
    /// How often some content is in use.
    pins: HashMap<String, usize>,
}

pub struct Files {
    root: PathBuf,
    /// Whether the folder goes with the server.
    is_temporary: bool,
    /// Held as long as the server uses the folder.
    _lock: File,
    /// The seconds for which results are kept; 0 for ever.
    pub retention: u64,
    state: Mutex<State>,
}

/// Content that stays there until this is dropped.
pub struct Blob {
    files: Arc<Files>,
    pub path: PathBuf,
    pub bytes: u64,
    pub sha256: String,
}

impl Drop for Blob {
    fn drop(&mut self) {
        let mut state = self.files.state();
        if let Some(count) = state.pins.get_mut(&self.sha256) {
            *count -= 1;
            if *count == 0 {
                state.pins.remove(&self.sha256);
            }
        }
    }
}

/// A file that is deleted when this is dropped.
pub struct Temporary(pub PathBuf);

impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
    }
}

/// A file that is being received. It is deleted unless it is kept.
pub struct Incoming {
    files: Arc<Files>,
    path: PathBuf,
    file: File,
    hash: Sha256,
    pub bytes: u64,
}

impl Drop for Incoming {
    fn drop(&mut self) {
        // It is gone if it was kept.
        let _ = fs::remove_file(&self.path);
    }
}

impl Incoming {
    pub fn write(&mut self, data: &[u8]) -> io::Result<()> {
        self.file.write_all(data)?;
        self.hash.update(data);
        self.bytes += data.len() as u64;
        Ok(())
    }

    pub fn sha256(&self) -> String {
        self.hash.clone().finalize().iter().map(|byte| format!("{byte:02x}")).collect()
    }

    pub fn keep(self) -> io::Result<Blob> {
        let sha256 = self.sha256();
        let path = self.files.place(&sha256);
        // Pinned first, so that nobody clears it away in between.
        *self.files.state().pins.entry(sha256.clone()).or_default() += 1;
        let blob = Blob { files: self.files.clone(), path, bytes: self.bytes, sha256 };
        fs::create_dir_all(blob.path.parent().unwrap_or(&self.files.root))?;
        fs::rename(&self.path, &blob.path)?;
        Ok(blob)
    }
}

/// A new folder of this server in the system's one for temporary files.
fn temporary_folder() -> io::Result<PathBuf> {
    let path = std::env::temp_dir().join(format!("mineru_{}", token(8)));
    fs::create_dir(&path)?;
    Ok(path)
}

impl Files {
    pub fn open(folder: Option<&Path>, retention: u64) -> io::Result<Arc<Self>> {
        let root = folder.map_or_else(temporary_folder, |folder| {
            fs::create_dir_all(folder)?;
            folder.canonicalize()
        })?;
        let lock = File::create(root.join(".mineru-service.lock"))?;
        let used = || io::Error::other("the upload directory is already in use by another server");
        lock.try_lock().map_err(|_| used())?;
        fs::create_dir_all(root.join("blobs"))?;
        let state = Mutex::default();
        Ok(Arc::new(Self { root, is_temporary: folder.is_none(), _lock: lock, retention, state }))
    }

    fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    fn place(&self, sha256: &str) -> PathBuf {
        self.root.join("blobs").join(&sha256[..2]).join(&sha256[2..])
    }

    pub fn receive(self: &Arc<Self>) -> io::Result<Incoming> {
        let path = self.root.join(format!("incoming-{}", token(12)));
        let file = File::create_new(&path)?;
        Ok(Incoming { files: self.clone(), path, file, hash: Sha256::new(), bytes: 0 })
    }

    /// Where a file can be written that is then adopted.
    pub fn new_place(&self) -> Temporary {
        Temporary(self.root.join(format!("incoming-{}", token(12))))
    }

    /// Takes over a file that is already there.
    pub fn adopt(self: &Arc<Self>, path: &Path) -> io::Result<Incoming> {
        let (mut file, mut hash) = (File::open(path)?, Sha256::new());
        let bytes = io::copy(&mut file, &mut hash)?;
        Ok(Incoming { files: self.clone(), path: path.into(), file, hash, bytes })
    }

    fn pin(self: &Arc<Self>, sha256: &str) -> Option<Blob> {
        let path = self.place(sha256);
        let mut state = self.state();
        let data = fs::metadata(&path).ok().filter(|data| data.is_file())?;
        *state.pins.entry(sha256.into()).or_default() += 1;
        Some(Blob { files: self.clone(), path, bytes: data.len(), sha256: sha256.into() })
    }

    /// Content that somebody sent or got before.
    pub fn find(self: &Arc<Self>, sha256: &str, owner: &str) -> Option<Blob> {
        let is_known = {
            let now = now();
            let is_there = |view: &View| view.expires.is_none_or(|expires| expires > now);
            self.state().views.values().any(|view| view.sha256 == sha256 && view.owner == owner && is_there(view))
        };
        if is_known { self.pin(sha256) } else { None }
    }

    /// When something expires that is kept from this time on.
    pub fn expiry(&self, from: f64) -> Option<f64> {
        (self.retention > 0).then_some(from + self.retention as f64)
    }

    /// Gives some content a name.
    pub fn publish(&self, id: &str, name: &str, blob: &Blob, is_result: bool, owner: &str) {
        let view = View {
            name: name.into(),
            bytes: blob.bytes,
            sha256: blob.sha256.clone(),
            created: now() as u64,
            expires: None,
            is_result,
            owner: owner.into(),
        };
        self.state().views.insert(id.into(), view);
    }

    /// Lets the names expire some time after this one.
    pub fn release(&self, ids: &[String], from: f64) {
        let mut state = self.state();
        for id in ids {
            if let Some(view) = state.views.get_mut(id) {
                view.expires = self.expiry(from);
            }
        }
    }

    pub fn view(&self, id: &str) -> Result<View> {
        let view = self.state().views.get(id).cloned();
        let view = view.filter(|view| view.expires.is_none_or(|expires| expires > now()));
        view.ok_or_else(|| Problem::new(404, "file_not_found", format!("File {id} not found")))
    }

    pub fn content(self: &Arc<Self>, view: &View) -> Result<Blob> {
        self.pin(&view.sha256).ok_or_else(|| Problem::new(404, "file_not_found", "Output expired"))
    }

    /// Deletes what expired, and content that nothing has used for as long.
    pub fn clear_expired(&self) {
        let expiry = Duration::from_secs(self.retention);
        if expiry.is_zero() {
            return;
        }
        let mut state = self.state();
        let now = now();
        state.views.retain(|_, view| view.expires.is_none_or(|expires| expires > now));
        let is_hex = |name: &str| name.bytes().all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
        let folders = fs::read_dir(self.root.join("blobs")).into_iter().flatten().flatten();
        for folder in folders.filter(|folder| folder.file_type().is_ok_and(|kind| kind.is_dir())) {
            let start = folder.file_name().to_string_lossy().into_owned();
            if start.len() != 2 || !is_hex(&start) {
                continue;
            }
            for file in fs::read_dir(folder.path()).into_iter().flatten().flatten() {
                let name = file.file_name().to_string_lossy().into_owned();
                let (hash, rest) = name.split_once('.').unwrap_or((&name, "0"));
                let sha256 = format!("{start}{hash}");
                let is_own = hash.len() == 62 && is_hex(hash) && is_hex(rest);
                let is_used =
                    state.pins.contains_key(&sha256) || state.views.values().any(|view| view.sha256 == sha256);
                let is_old = || {
                    let changed = file.metadata().ok().filter(|data| data.is_file())?.modified().ok()?;
                    SystemTime::now().duration_since(changed).ok().filter(|age| *age >= expiry)
                };
                if is_own && !is_used && is_old().is_some() {
                    let _ = fs::remove_file(file.path());
                }
            }
        }
    }

    /// Deletes the folder if it was made for this server alone.
    pub fn close(&self) {
        if self.is_temporary
            && let Err(e) = fs::remove_dir_all(&self.root)
        {
            LOG.warning(&format!("{} cannot be deleted: {e}", self.root.display()));
        }
    }
}

impl Blob {
    pub fn read(&self) -> io::Result<Vec<u8>> {
        let mut out = Vec::with_capacity(self.bytes as usize);
        File::open(&self.path)?.read_to_end(&mut out)?;
        Ok(out)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_is_kept_once_and_as_long_as_it_is_used() {
        let files = Files::open(None, 1).unwrap();
        let keep = |text: &str| {
            let mut incoming = files.receive().unwrap();
            incoming.write(text.as_bytes()).unwrap();
            incoming.keep().unwrap()
        };
        let (first, second) = (keep("a"), keep("a"));
        assert_eq!(first.path, second.path);
        assert!(files.find(&first.sha256, "me").is_none());
        files.publish("1", "a.txt", &first, false, "me");
        assert!(files.find(&first.sha256, "me").is_some() && files.find(&first.sha256, "you").is_none());
        let sha256 = first.sha256.clone();
        files.release(&["1".into()], now() - 2.0);
        assert!(files.view("1").is_err() && files.find(&sha256, "me").is_none());
        let old = SystemTime::now() - Duration::from_secs(5);
        File::options().write(true).open(&first.path).unwrap().set_modified(old).unwrap();
        drop(first);
        files.clear_expired();
        assert!(second.path.exists());
        let path = second.path.clone();
        drop(second);
        files.clear_expired();
        assert!(!path.exists());
        files.close();
        assert!(!files.root.exists());
    }
}

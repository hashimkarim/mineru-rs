//! How programs find the server: the port of `endpoint.py` and
//! `instance_lock.py`.

use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

/// The form of the file.
const VERSION: i64 = 3;

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Address {
    Uds { path: String },
    Tcp { base_url: String },
}

/// Where a server is.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Endpoint {
    pub pid: Option<u32>,
    pub server_id: Option<String>,
    pub transports: Vec<Address>,
    pub version: i64,
}

impl Endpoint {
    pub fn new(server_id: &str, transports: Vec<Address>) -> Self {
        Self { pid: Some(std::process::id()), server_id: Some(server_id.into()), transports, version: VERSION }
    }

    /// Whether this version can talk to it.
    pub fn is_current(&self) -> bool {
        self.version == VERSION
    }

    /// `None` if no server wrote it.
    pub fn read(path: &Path) -> Option<Self> {
        let file: serde_json::Value = serde_json::from_str(&fs::read_to_string(path).ok()?).ok()?;
        let version = file.get("version")?.as_i64()?;
        let pid = file.get("pid").and_then(|pid| u32::try_from(pid.as_u64()?).ok()).filter(|pid| *pid > 0);
        let server_id = file.get("server_id").and_then(|id| id.as_str()).filter(|id| !id.is_empty());
        let is_known = match version {
            1 => pid.is_some(),
            2 | VERSION => server_id.is_some(),
            _ => false,
        };
        let transports = file.get("transports")?.as_array()?;
        let transports = transports.iter().filter_map(|item| Address::deserialize(item).ok()).collect();
        let server_id = server_id.filter(|_| version > 1).map(Into::into);
        is_known.then_some(Self { pid, server_id, transports, version })
    }

    /// Writes it so that only its owner can read it.
    pub fn write(&self, path: &Path) -> io::Result<()> {
        if let Some(folder) = path.parent() {
            fs::create_dir_all(folder)?;
        }
        let mut part = path.as_os_str().to_owned();
        part.push(".tmp");
        fs::write(&part, format!("{}\n", serde_json::to_string_pretty(self)?))?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let _ = fs::set_permissions(&part, fs::Permissions::from_mode(0o600));
        }
        fs::rename(part, path)
    }
}

fn lock_file() -> PathBuf {
    PathBuf::from(config::home_file("doclib.lock"))
}

/// Held by the server of this home. `None` if there is one already.
pub fn own_home() -> io::Result<Option<File>> {
    let path = lock_file();
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let file = File::options().create(true).read(true).append(true).open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(Some(file)),
        Err(TryLockError::WouldBlock) => Ok(None),
        Err(TryLockError::Error(e)) => Err(e),
    }
}

/// Says that another server has this home.
pub fn owned_message(endpoint: &Path) -> String {
    let home = lock_file().parent().map(|home| home.display().to_string()).unwrap_or_default();
    let pid = Endpoint::read(endpoint).and_then(|endpoint| endpoint.pid);
    let pid = pid.map(|pid| format!(" (reported PID {pid})")).unwrap_or_default();
    format!("MinerU home [{home}] is currently owned by another doclib server process{pid}.")
}

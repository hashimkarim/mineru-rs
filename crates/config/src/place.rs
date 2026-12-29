//! Where MinerU keeps its files.

use std::path::{Path, PathBuf};

/// A path that may begin with `~`.
pub fn expand(path: &str) -> PathBuf {
    match (path.strip_prefix('~'), pyext::path::home()) {
        (Some(""), Some(home)) => home,
        (Some(rest), Some(home)) if rest.starts_with(['/', std::path::MAIN_SEPARATOR]) => home.join(&rest[1..]),
        _ => path.into(),
    }
}

/// The folder for all of MinerU's files.
pub fn home() -> PathBuf {
    let own = std::env::var("MINERU_HOME").ok().filter(|path| !path.is_empty());
    expand(own.as_deref().unwrap_or("~/.mineru"))
}

pub fn home_file(name: &str) -> String {
    home().join(name).to_string_lossy().into_owned()
}

pub fn join(folder: &str, name: &str) -> String {
    Path::new(folder).join(name).to_string_lossy().into_owned()
}

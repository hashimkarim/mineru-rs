//! Paths as Python has them.

use std::io;
use std::path::{Path, PathBuf};

/// The user's folder, as `expanduser` finds it.
pub fn home() -> Option<PathBuf> {
    std::env::var_os(if cfg!(windows) { "USERPROFILE" } else { "HOME" }).map(PathBuf::from)
}

/// `Path.resolve(strict=True)`: without links. Windows gives such paths in a
/// form that many programs do not know, which is only kept where it is needed.
pub fn real(path: &Path) -> io::Result<PathBuf> {
    path.canonicalize().map(plain)
}

#[cfg(not(windows))]
fn plain(path: PathBuf) -> PathBuf {
    path
}

#[cfg(windows)]
fn plain(path: PathBuf) -> PathBuf {
    use std::path::{Component, Prefix};
    /// Longer ones need the form.
    const MOST: usize = 259;
    let mut parts = path.components();
    let start = match parts.next() {
        Some(Component::Prefix(prefix)) => match prefix.kind() {
            Prefix::VerbatimDisk(letter) => format!("{}:", letter as char),
            Prefix::VerbatimUNC(server, share) => match (server.to_str(), share.to_str()) {
                (Some(server), Some(share)) => format!(r"\\{server}\{share}"),
                _ => return path,
            },
            _ => return path,
        },
        _ => return path,
    };
    let short = Path::new(&start).join(parts.as_path());
    // Other names mean something else without the form, as `con` or `a.`.
    let is_same = std::path::absolute(&short).is_ok_and(|same| same == short);
    if is_same && short.as_os_str().len() <= MOST { short } else { path }
}

/// This program, without links that lead to it.
pub fn program() -> io::Result<PathBuf> {
    real(&std::env::current_exe()?)
}

/// `Path.as_uri` of a whole path.
pub fn uri(path: &Path) -> String {
    let bytes = path.as_os_str().as_encoded_bytes();
    if !cfg!(windows) {
        return format!("file://{}", crate::quote(bytes));
    }
    let bytes: Vec<u8> = bytes.iter().map(|byte| if *byte == b'\\' { b'/' } else { *byte }).collect();
    match bytes.get(..2) {
        Some(b"//") => format!("file:{}", crate::quote(&bytes)),
        Some([letter, b':']) => format!("file:///{}:{}", *letter as char, crate::quote(&bytes[2..])),
        _ => format!("file://{}", crate::quote(&bytes)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn real_paths_can_be_shown() {
        let path = std::env::temp_dir();
        let real = real(&path).unwrap();
        assert!(real.is_dir() && !real.to_string_lossy().starts_with(r"\\?\"), "{real:?}");
        assert!(program().unwrap().is_file());
    }

    #[test]
    fn addresses() {
        if cfg!(windows) {
            assert_eq!(uri(Path::new(r"C:\a b\ä#.html")), "file:///C:/a%20b/%C3%A4%23.html");
            assert_eq!(uri(Path::new(r"\\host\share\a")), "file://host/share/a");
        } else {
            assert_eq!(uri(Path::new("/a b/ä#.html")), "file:///a%20b/%C3%A4%23.html");
        }
    }
}

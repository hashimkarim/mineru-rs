//! Paths as the library keeps them: the port of `utils/path_utils.py`.

use std::fs;
use std::path::{Component, Path, PathBuf};

use crate::fault::Result;

/// A whole path without needless parts. Links are not followed. Empty stays
/// empty.
pub fn normal(path: &str) -> String {
    let path = pyext::strip(path);
    if path.is_empty() {
        return String::new();
    }
    let path = config::expand(path);
    let path = std::path::absolute(&path).unwrap_or(path);
    let mut out = PathBuf::new();
    for part in path.components() {
        if part == Component::ParentDir {
            out.pop();
        } else {
            out.push(part);
        }
    }
    out.to_string_lossy().into_owned()
}

/// The same path below the folder as it was given, if that is reached over a
/// link and the system told the real path.
pub fn below(path: &str, folder: &str) -> String {
    let (path, folder) = (normal(path), normal(folder));
    match real(Path::new(&path)).strip_prefix(real(Path::new(&folder))) {
        Ok(rest) if !folder.is_empty() => normal(&Path::new(&folder).join(rest).to_string_lossy()),
        _ => path,
    }
}

/// The real path, as far as it exists.
fn real(path: &Path) -> PathBuf {
    pyext::path::real(path).unwrap_or_else(|_| match (path.parent(), path.file_name()) {
        (Some(folder), Some(name)) => real(folder).join(name),
        _ => path.into(),
    })
}

/// The path with which those of all files in a folder begin, and one that is
/// after all of them.
pub fn bounds(folder: &str) -> (String, String) {
    let separator = std::path::MAIN_SEPARATOR;
    let first = format!("{}{separator}", folder.trim_end_matches(separator));
    let end = format!("{first}\u{10ffff}");
    (first, end)
}

/// Gives the files below a folder. Links to folders and folders that cannot
/// be read are left out, as are hidden ones.
pub fn each_file(folder: &Path, act: &mut dyn FnMut(&Path) -> Result<()>) -> Result<()> {
    let mut open = vec![folder.to_path_buf()];
    while let Some(folder) = open.pop() {
        let Ok(entries) = fs::read_dir(&folder) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_dir() {
                act(&path)?;
            } else if entry.file_type().is_ok_and(|kind| !kind.is_symlink())
                && !entry.file_name().to_string_lossy().starts_with('.')
            {
                open.push(path);
            }
        }
    }
    Ok(())
}

/// Whether a path is like a pattern of a shell, where `*` also stands for
/// separators: the port of `fnmatch`. On Windows both separators are the same,
/// and small and large letters too.
pub fn is_like(path: &str, pattern: &str) -> bool {
    let plain = |text: &str| -> Vec<char> {
        if cfg!(windows) { text.replace('/', "\\").to_lowercase().chars().collect() } else { text.chars().collect() }
    };
    let (path, pattern) = (plain(path), plain(pattern));
    // Where to go on if what follows the last star does not fit.
    let mut star = None;
    let (mut at, mut next) = (0, 0);
    loop {
        if pattern.get(next) == Some(&'*') {
            star = Some((at, next + 1));
            next += 1;
            continue;
        }
        let fits = match (path.get(at), pattern.get(next)) {
            (None, None) => return true,
            (Some(char), Some(_)) => one(*char, &pattern[next..]),
            _ => None,
        };
        if let Some(length) = fits {
            (at, next) = (at + 1, next + length);
        } else if let Some((from, rest)) = star.filter(|(from, _)| *from < path.len()) {
            star = Some((from + 1, rest));
            (at, next) = (from + 1, rest);
        } else {
            return false;
        }
    }
}

/// Whether a character fits to the start of a pattern, and how long that is.
fn one(char: char, pattern: &[char]) -> Option<usize> {
    match pattern[0] {
        '?' => Some(1),
        '[' => {
            let inside = &pattern[1..];
            let is_other = inside.first() == Some(&'!');
            let inside = &inside[usize::from(is_other)..];
            // A bracket that comes first is part of the set.
            let Some(end) = inside.iter().skip(1).position(|c| *c == ']').map(|end| end + 1) else {
                return (char == '[').then_some(1);
            };
            let (set, mut at, mut is_in) = (&inside[..end], 0, false);
            while at < end {
                if at + 2 < end && set[at + 1] == '-' {
                    is_in |= (set[at]..=set[at + 2]).contains(&char);
                    at += 3;
                } else {
                    is_in |= set[at] == char;
                    at += 1;
                }
            }
            (is_in != is_other).then_some(end + 2 + usize::from(is_other))
        }
        other => (other == char).then_some(1),
    }
}

/// A whole path as this system writes it.
#[cfg(test)]
pub fn here(path: &str) -> String {
    if cfg!(windows) { format!("C:{}", path.replace('/', "\\")) } else { path.into() }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn patterns() {
        assert!(is_like("/a/.git/b/c", "*/.git/*") && !is_like("/a/git/b", "*/.git/*"));
        assert!(is_like("ab1.pdf", "a?[0-9].*") && !is_like("abx.pdf", "a?[0-9].*") && is_like("abx.pdf", "a?[!0-9]*"));
        assert!(is_like("a]", "a[]]") && is_like("a[b", "a[b") && is_like("", "*") && !is_like("a", ""));
        assert_eq!(is_like(r"C:\Ä\b.PDF", "c:/ä/*.pdf"), cfg!(windows));
        assert!(is_like("aXbXc", "*X*c") && is_like("a-", "a[x-]") && !is_like("ay", "a[x-]"));
    }

    #[test]
    fn paths() {
        assert_eq!(normal(&format!(" {} ", here("/a//b/./../c/"))), here("/a/c"));
        assert_eq!(normal("  "), "");
        assert_eq!(normal(&here("/../a")), here("/a"));
        assert_eq!(bounds(&here("/a")).0, here("/a/"));
        assert_eq!(bounds(&here("/")).0, here("/"));
    }
}

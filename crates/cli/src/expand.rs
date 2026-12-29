//! What a shell does with the words of a command line, for Windows, whose
//! shells do not: `_expand_args` of Click.

use std::ffi::OsString;
use std::path::{Path, PathBuf};

use library::place::is_like;
use pyext::re;

/// The words with home folders, variables and patterns of files filled in.
pub fn words(words: Vec<OsString>, variable: &dyn Fn(&str) -> Option<String>) -> Vec<OsString> {
    let mut out = Vec::new();
    for word in words {
        let Some(text) = word.to_str() else {
            out.push(word);
            continue;
        };
        let home = config::expand(text).into_os_string();
        let text = variables(&home.to_string_lossy(), variable);
        let found = if text.contains(['*', '?', '[']) { files(&text) } else { Vec::new() };
        if found.is_empty() {
            out.push(text.into());
        } else {
            out.extend(found.into_iter().map(PathBuf::into_os_string));
        }
    }
    out
}

/// `ntpath.expandvars`: `$name`, `${name}` and `%name%`, but not in single
/// quotes. Unknown ones stay.
fn variables(text: &str, variable: &dyn Fn(&str) -> Option<String>) -> String {
    let pattern = re!(r"'[^']*'?|%(%|[^%]*%?)|\$(\$|[-\w]+|\{[^}]*\}?)");
    let (mut out, mut at) = (String::new(), 0);
    for found in pattern.captures_all(text) {
        let Some(whole) = found.get(0) else { continue };
        let value = match (found.get(1).map(|name| name.as_str()), found.get(2).map(|name| name.as_str())) {
            (Some("%"), _) => Some("%".into()),
            (Some(name), _) => name.strip_suffix('%').and_then(variable),
            (_, Some("$")) => Some("$".into()),
            (_, Some(name)) => match name.strip_prefix('{') {
                Some(name) => name.strip_suffix('}').and_then(variable),
                None => variable(name),
            },
            _ => None,
        };
        out += &text[at..whole.start()];
        out += value.as_deref().unwrap_or(whole.as_str());
        at = whole.end();
    }
    out + &text[at..]
}

/// `glob.glob(pattern, recursive=True)`
fn files(pattern: &str) -> Vec<PathBuf> {
    let is_separator = |c| c == '/' || cfg!(windows) && c == '\\';
    // What stands before the first pattern stays as it was written.
    let start = pattern.find(['*', '?', '[']).unwrap_or_default();
    let start = pattern[..start].rfind(is_separator).map_or(0, |at| at + 1);
    let mut found = vec![PathBuf::from(&pattern[..start])];
    let parts: Vec<&str> = pattern[start..].split(is_separator).collect();
    for (at, part) in parts.iter().enumerate() {
        let is_last = at + 1 == parts.len();
        let mut next = Vec::new();
        for folder in found {
            match *part {
                "" => next.push(folder.join("")),
                "**" => below(&folder, is_last, &mut next),
                _ if part.contains(['*', '?', '[']) => {
                    let names = names(&folder).into_iter().filter(|(name, _)| fits(name, part));
                    next.extend(names.map(|(name, _)| folder.join(name)));
                }
                _ => next.push(folder.join(part)),
            }
        }
        next.retain(|path| if is_last { path.symlink_metadata().is_ok() } else { path.is_dir() });
        found = next;
    }
    found
}

/// Whether a name fits to a pattern, which has to ask for hidden ones.
fn fits(name: &str, pattern: &str) -> bool {
    let is_shown = !name.starts_with('.') || pattern.starts_with('.');
    let same = |text: &str| if cfg!(windows) { text.to_lowercase() } else { text.into() };
    is_shown && is_like(&same(name), &same(pattern))
}

/// The names in a folder, in the order of the system, and whether they are
/// folders.
fn names(folder: &Path) -> Vec<(String, bool)> {
    let folder = if folder.as_os_str().is_empty() { Path::new(".") } else { folder };
    let entries = std::fs::read_dir(folder).into_iter().flatten().flatten();
    entries.filter_map(|entry| Some((entry.file_name().into_string().ok()?, entry.path().is_dir()))).collect()
}

/// A folder and all that is below it, without what is hidden.
fn below(folder: &Path, with_files: bool, out: &mut Vec<PathBuf>) {
    if !folder.as_os_str().is_empty() || !with_files {
        out.push(folder.into());
    }
    for (name, is_folder) in names(folder) {
        let path = folder.join(&name);
        if name.starts_with('.') {
            continue;
        }
        if is_folder {
            below(&path, with_files, out);
        } else if with_files {
            out.push(path);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn variables_are_filled_in() {
        let variable = |name: &str| (name == "a b" || name == "x-1").then(|| "V".to_string());
        for (text, expected) in [
            ("%a b%/c", "V/c"),
            ("$x-1.pdf ${a b}", "V.pdf V"),
            ("100% %no% $no %%", "100% %no% $no %%"),
            ("%%no%%", "%no%"),
            ("'%a b%' %a b%", "'%a b%' V"),
            ("ä$$", "ä$"),
        ] {
            assert_eq!(variables(text, &variable), expected, "{text}");
        }
    }

    #[test]
    fn patterns_name_files() {
        let folder = std::env::temp_dir().join(format!("cli-expand-{}", std::process::id()));
        std::fs::create_dir_all(folder.join("in ä/deep")).unwrap();
        for name in ["a.pdf", "b.pdf", ".c.pdf", "d.txt", "in ä/e.pdf", "in ä/deep/f.pdf"] {
            std::fs::write(folder.join(name), "").unwrap();
        }
        let found = |pattern: &str| {
            let word = folder.join(pattern).into_os_string();
            let mut found = words(vec![word], &|_| None);
            found.sort();
            let names = found.iter().map(|path| Path::new(path).strip_prefix(&folder).unwrap().to_path_buf());
            names.collect::<Vec<_>>()
        };
        let paths = |names: &[&str]| names.iter().map(PathBuf::from).collect::<Vec<_>>();
        assert_eq!(found("*.pdf"), paths(&["a.pdf", "b.pdf"]));
        assert_eq!(found("?.[pt]*"), paths(&["a.pdf", "b.pdf", "d.txt"]));
        assert_eq!(found("in*/*.pdf"), paths(&["in ä/e.pdf"]));
        assert_eq!(found("**/*.pdf"), paths(&["a.pdf", "b.pdf", "in ä/deep/f.pdf", "in ä/e.pdf"]));
        assert_eq!(found(".*"), paths(&[".c.pdf"]));
        assert_eq!(found("no*"), paths(&["no*"]));
        assert_eq!(found("d.txt"), paths(&["d.txt"]));
        std::fs::remove_dir_all(folder).unwrap();
    }
}

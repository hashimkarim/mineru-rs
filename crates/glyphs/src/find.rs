//! Finds a font of the system by the name that a document gives: the port of
//! `metafile_render/fonts` and of how Pillow finds files by their name.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock};

use crate::Face;

/// How a font is asked for.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Style<'a> {
    pub name: &'a str,
    /// 700 and more is bold.
    pub weight: i32,
    pub is_italic: bool,
    /// The number of Windows for a set of characters.
    pub charset: i32,
}

fn home() -> PathBuf {
    std::env::home_dir().unwrap_or_default()
}

/// Folders with fonts for the list of all fonts.
fn folders() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        vec!["/System/Library/Fonts".into(), "/Library/Fonts".into(), home().join("Library/Fonts")]
    } else if cfg!(windows) {
        vec![Path::new(&pyext::env::var("WINDIR").unwrap_or_else(|| "C:/Windows".into())).join("Fonts")]
    } else {
        let own = [home().join(".fonts"), home().join(".local/share/fonts")];
        ["/usr/share/fonts".into(), "/usr/local/share/fonts".into()].into_iter().chain(own).collect()
    }
}

/// Folders in which Pillow looks for a file of a name.
fn pillow_folders() -> Vec<PathBuf> {
    if cfg!(target_os = "macos") {
        return vec!["/Library/Fonts".into(), "/System/Library/Fonts".into(), home().join("Library/Fonts")];
    }
    if cfg!(windows) {
        return pyext::env::var("WINDIR").map(|folder| Path::new(&folder).join("fonts")).into_iter().collect();
    }
    let set = |name| pyext::env::var(name).filter(|value| !value.is_empty());
    let own = set("XDG_DATA_HOME").map_or_else(|| home().join(".local/share"), PathBuf::from);
    let shared = set("XDG_DATA_DIRS").unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    std::iter::once(own).chain(shared.split(':').map(PathBuf::from)).map(|folder| folder.join("fonts")).collect()
}

/// Files below a folder: first those directly in it, in the order of the
/// system.
fn files(folder: &Path, out: &mut Vec<PathBuf>) {
    let mut inner = Vec::new();
    for entry in fs::read_dir(folder).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if !path.is_symlink() {
                inner.push(path);
            }
        } else {
            out.push(path);
        }
    }
    inner.iter().for_each(|folder| files(folder, out));
}

fn key(name: &str) -> String {
    pyext::casefold(name).replace(' ', "")
}

/// The name without its extension, and the extension with its dot.
fn split(name: &str) -> (&str, &str) {
    let start = name.len() - name.trim_start_matches('.').len();
    match name[start..].rfind('.') {
        Some(at) if at > 0 => name.split_at(start + at),
        _ => (name, ""),
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().unwrap_or_default().to_string_lossy().into_owned()
}

/// All fonts by their names.
static FONTS: LazyLock<HashMap<String, PathBuf>> = LazyLock::new(|| {
    let mut out = HashMap::new();
    for folder in folders() {
        let mut all = Vec::new();
        files(&folder, &mut all);
        all.sort();
        for path in all {
            let name = file_name(&path);
            let (stem, extension) = split(&name);
            if [".ttf", ".ttc", ".otf"].contains(&extension.to_lowercase().as_str()) {
                out.entry(key(stem)).or_insert(path);
            }
        }
    }
    out
});

static FILES: LazyLock<Vec<PathBuf>> = LazyLock::new(|| {
    let mut out = Vec::new();
    pillow_folders().iter().for_each(|folder| files(folder, &mut out));
    out
});

/// The file that Pillow takes for a name.
fn by_name(name: &str) -> Option<&'static Path> {
    let name = name.rsplit(|c| c == '/' || cfg!(windows) && matches!(c, '\\' | ':')).next().unwrap_or_default();
    if name.is_empty() {
        return None;
    }
    if !split(name).1.is_empty() {
        return FILES.iter().find(|path| file_name(path) == name).map(PathBuf::as_path);
    }
    let mut other = None;
    for path in &*FILES {
        let file = file_name(path);
        match split(&file) {
            (stem, ".ttf") if stem == name => return Some(path),
            (stem, _) if stem == name && other.is_none() => other = Some(path.as_path()),
            _ => {}
        }
    }
    other
}

/// The names to look for, best first.
fn aliases(name: &str, charset: i32) -> Vec<&str> {
    let mut out: Vec<&str> = match key(name).as_str() {
        "arial" => vec!["Arial", "LiberationSans-Regular", "DejaVuSans"],
        "calibri" => vec!["Calibri", "Carlito-Regular", "Arial", "DejaVuSans"],
        "cambria" => vec!["Cambria", "Caladea-Regular", "DejaVuSerif"],
        "timesnewroman" => vec!["Times New Roman", "LiberationSerif-Regular", "DejaVuSerif"],
        "couriernew" => vec!["Courier New", "LiberationMono-Regular", "DejaVuSansMono"],
        "simsun" => vec!["SimSun", "Songti SC", "NotoSerifCJKsc-Regular", "DejaVuSans"],
        "microsoftyahei" => vec!["Microsoft YaHei", "PingFang SC", "NotoSansCJKsc-Regular", "DejaVuSans"],
        _ => vec![name],
    };
    if [128, 129, 134, 136].contains(&charset) {
        out.extend(["PingFang SC", "NotoSansCJKsc-Regular", "NotoSansCJK-Regular"]);
    }
    out.push("DejaVuSans");
    out
}

/// Names of the bold or slanted kind of a font, and at last its own.
fn styled(name: &str, is_bold: bool, is_italic: bool) -> Vec<String> {
    let (suffixes, kind): (&[&str], usize) = match (is_bold, is_italic) {
        (false, false) => return vec![name.into()],
        (true, false) => (&["Bold"], 0),
        (false, true) => (&["Italic", "Oblique"], 1),
        (true, true) => (&["BoldItalic", "BoldOblique"], 2),
    };
    let short = match key(name).as_str() {
        "arial" => Some(["arialbd", "ariali", "arialbi"]),
        "timesnewroman" => Some(["timesbd", "timesi", "timesbi"]),
        "couriernew" => Some(["courbd", "couri", "courbi"]),
        "calibri" => Some(["calibrib", "calibrii", "calibriz"]),
        "cambria" => Some(["cambriab", "cambriai", "cambriaz"]),
        _ => None,
    };
    let base = name.strip_suffix("-Regular").unwrap_or(name);
    let base = base.strip_suffix("Regular").unwrap_or(base);
    let mut out: Vec<String> = short.map(|names| names[kind].to_string()).into_iter().collect();
    out.extend(suffixes.iter().flat_map(|suffix| [format!("{base}{suffix}"), format!("{base}-{suffix}")]));
    out.push(name.into());
    out
}

/// The font that is closest to what is asked for. Python also takes a file of
/// this name in the current folder, or at a path that the document gives; no
/// document should choose files.
pub fn find(style: &Style, pixels: u32) -> Face {
    let pixels = pixels.clamp(1, 4096);
    let open = |path: &Path| Face::open(Arc::from(fs::read(path).ok()?), pixels);
    for alias in aliases(style.name, style.charset) {
        for name in styled(alias, style.weight >= 700, style.is_italic) {
            let listed = FONTS.get(&key(&name)).map(PathBuf::as_path);
            let files = [listed, by_name(&name), by_name(&format!("{name}.ttf"))];
            if let Some(face) = files.into_iter().flatten().find_map(open) {
                return face;
            }
        }
    }
    Face::own(pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        assert_eq!(split("a.b.ttf"), ("a.b", ".ttf"));
        assert_eq!(split(".hidden"), (".hidden", ""));
        assert_eq!(styled("LiberationSans-Regular", true, false)[1], "LiberationSans-Bold");
        assert_eq!(styled("Arial", true, true)[0], "arialbi");
        assert_eq!(aliases("Foo", 0), ["Foo", "DejaVuSans"]);
    }

    #[test]
    fn own_font() {
        let face = Face::own(20);
        assert!(face.length("Hello") > 30.0);
        assert_eq!(face.length(""), 0.0);
    }
}

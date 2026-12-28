//! Kinds of files by their extension: the port of `filetypes.py`.

use std::path::Path;

pub use mineru::input::split_name;
use mineru::input::{FLASH_ONLY, PICTURES, is_convertible};

/// Those of plain text, which are only searched, and what they are called.
const TEXT: [(&str, &str); 11] = [
    ("txt", "text"),
    ("text", "text"),
    ("ftxt", "text"),
    ("md", "markdown"),
    ("markdown", "markdown"),
    ("mdx", "markdown"),
    ("rst", "rst"),
    ("tex", "tex"),
    ("latex", "tex"),
    ("adoc", "asciidoc"),
    ("asciidoc", "asciidoc"),
];

/// The extension in lower case.
pub fn extension(path: &str) -> String {
    split_name(Path::new(path)).1.to_lowercase()
}

pub fn is_text(extension: &str) -> bool {
    TEXT.iter().any(|(known, _)| *known == extension)
}

/// Whether a kind, as it stands in the database, is one of plain text.
pub fn is_text_kind(kind: Option<&str>) -> bool {
    TEXT.iter().any(|(_, known)| Some(*known) == kind)
}

pub fn is_picture(extension: &str) -> bool {
    PICTURES.contains(&extension)
}

/// Whether there is more than one way to read such files.
pub fn has_tiers(extension: &str) -> bool {
    extension == "pdf" || is_picture(extension)
}

/// Whether such a file can be in the library.
pub fn is_known(extension: &str) -> bool {
    is_convertible(extension) || is_text(extension)
}

/// Whether such files are looked for in folders.
pub fn is_looked_for(extension: &str) -> bool {
    is_known(extension) && !is_picture(extension)
}

/// What the kind is called.
pub fn kind(extension: &str) -> &str {
    match extension {
        "html" | "htm" | "shtml" => "html",
        "mhtml" | "mht" => "mhtml",
        "" => "unknown",
        _ if is_picture(extension) => "image",
        _ => TEXT.iter().find(|(known, _)| *known == extension).map_or(extension, |(_, kind)| kind),
    }
}

/// Whether it is the file by which Office notes that a document is open.
pub fn is_lock(path: &str) -> bool {
    const OTHERS: [&str; 9] = ["csv", "epub", "htm", "html", "mht", "mhtml", "ofd", "shtml", "tsv"];
    let extension = extension(path);
    let name = Path::new(path).file_name().unwrap_or_default().to_string_lossy();
    let is_office = FLASH_ONLY.contains(&extension.as_str()) && !OTHERS.contains(&extension.as_str());
    name.starts_with("~$") && is_office
}

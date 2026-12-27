//! What kind of file something is, from its content first and its name second:
//! the port of `document/detection.py`.

use vision::language::BINARY;

use crate::error::{Error, Result};
use crate::language::Guesser;

const IMAGES: &[&str] = &["png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "jp2"];
const OFFICE: &[&str] = &["doc", "docx", "ppt", "pptx", "xls", "xlsx"];
/// Packages that only count if their content is what they should have.
const PACKAGES: &[&str] = &["odt", "ods", "odp", "epub", "ofd"];
const IWORK: &[&str] = &["pages", "numbers", "key"];
const TABLES: &[&str] = &["csv", "tsv"];
const HTML: &[&str] = &["html", "htm", "shtml"];
const TEX: &[&str] = &["tex", "latex"];

/// The bytes that the rules for text look at.
const HEAD: usize = 65536;

pub fn is_image(kind: &str) -> bool {
    IMAGES.contains(&kind)
}

/// Whether the content alone says it, whatever the name is.
fn is_certain(kind: &str) -> bool {
    is_image(kind)
        || [OFFICE, PACKAGES, IWORK].iter().any(|kinds| kinds.contains(&kind))
        || ["pdf", "rtf", "mhtml"].contains(&kind)
}

fn is_rtf(data: &[u8]) -> bool {
    let data = &data[..data.len().min(128)];
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    let spaces = data.iter().take(64).take_while(|b| b" \t\r\n".contains(b)).count();
    let rest = &data[spaces..];
    rest.len() > 5 && rest[..5].eq_ignore_ascii_case(b"{\\rtf") && rest[5].is_ascii_digit()
}

/// Whether the first bytes hold all that a JPEG file has before its pixels.
fn has_jpeg_head(data: &[u8]) -> bool {
    let mut has_size = false;
    let mut at = 2;
    while let Some(&[0xff, marker, a, b]) = data.get(at..at + 4) {
        match marker {
            0xff => {
                at += 1;
                continue;
            }
            0xda => return has_size,
            0xc0..=0xc3 | 0xc5..=0xc7 | 0xc9..=0xcb | 0xcd..=0xcf => has_size = true,
            _ => {}
        }
        at += 2 + usize::from(u16::from_be_bytes([a, b]));
    }
    false
}

/// What the name adds to a guess from the content.
fn with_name(guess: &str, head: &[u8], extension: &str) -> String {
    let mut kind = guess;
    if OFFICE.contains(&kind) && OFFICE.contains(&extension) {
        kind = extension;
    }
    if PACKAGES.contains(&kind) || IWORK.contains(&kind) {
        kind = BINARY;
    }
    if TABLES.contains(&extension) && !is_certain(kind) {
        kind = extension;
    } else if TABLES.contains(&kind) && !TABLES.contains(&extension) {
        let is_other = extension.is_empty() || ["odt", "ods", "odp"].contains(&extension);
        kind = if is_other { "txt" } else { extension };
    }
    if IWORK.contains(&kind) {
        return BINARY.into();
    }
    if HTML.contains(&extension) && !is_certain(kind) {
        kind = "html";
    }
    if !is_certain(kind) && (TEX.contains(&extension) || TEX.contains(&kind)) {
        let is_binary = head.is_empty()
            || head.contains(&0)
            || head.starts_with(b"PK\x03\x04")
            || head.starts_with(b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1");
        let has = |text: &[u8]| head.windows(text.len()).any(|part| part == text);
        let is_document = || extension.is_empty() && (has(b"\\documentclass") || has(b"\\begin{document}"));
        kind = if is_binary {
            BINARY
        } else if TEX.contains(&extension) || is_document() {
            "tex"
        } else {
            "txt"
        };
    }
    kind.into()
}

/// The kind of a file, named by its usual extension. `extension` is that of
/// its name, in small letters.
pub fn kind(data: &[u8], extension: &str, guesser: &Guesser) -> Result<String> {
    if is_rtf(data) {
        return Ok("rtf".into());
    }
    if data.starts_with(b"%PDF") {
        return Ok("pdf".into());
    }
    let guess = guesser.kind(data).map_err(Error::failed)?;
    let head = &data[..data.len().min(HEAD)];
    if guess == BINARY && head.starts_with(b"\xff\xd8\xff") && has_jpeg_head(head) {
        return Ok("jpeg".into());
    }
    Ok(with_name(guess, head, extension))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_settle_what_content_leaves_open() {
        assert_eq!(with_name("csv", b"a,b", "txt"), "txt");
        assert_eq!(with_name("txt", b"a,b", "csv"), "csv");
        assert_eq!(with_name("png", b"", "csv"), "png");
        assert_eq!(with_name("docx", b"", "xlsx"), "xlsx");
        assert_eq!(with_name("epub", b"", "epub"), BINARY);
        assert_eq!(with_name("txt", b"a", "htm"), "html");
        assert_eq!(with_name("latex", b"\\documentclass", ""), "tex");
        assert_eq!(with_name("latex", b"\\relax", "aux"), "txt");
        assert_eq!(with_name("txt", b"a\0", "tex"), BINARY);
    }

    #[test]
    fn rich_text() {
        assert!(is_rtf(b"\xef\xbb\xbf \n{\\RTF1"));
        assert!(!is_rtf(b"{\\rtfx"));
        assert!(!is_rtf(b"x{\\rtf1"));
    }
}

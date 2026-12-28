//! What kind of file something is, from its content first and its name second:
//! the port of `document/detection.py`.

use pack::ole::Ole;
use pack::{OfficeKind, Zip};
use vision::language::BINARY;
use xml::Element;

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

const OPEN_DOCUMENTS: &[(&str, &str)] = &[
    ("application/vnd.oasis.opendocument.text", "odt"),
    ("application/vnd.oasis.opendocument.spreadsheet", "ods"),
    ("application/vnd.oasis.opendocument.presentation", "odp"),
];

fn read_xml(package: &Zip, name: &str) -> Option<Element> {
    xml::parse(&package.read(name).ok()?).ok()
}

/// Whether an element of a package has this name; some write no namespace.
fn is_part(element: &Element, kind: &str, name: &str) -> bool {
    let ns = element.ns.as_deref();
    let known = format!("http://schemas.openxmlformats.org/package/2006/{kind}");
    &*element.name == name && (ns.is_none() || ns == Some(&known))
}

/// Which program of Office a package belongs to.
fn office_kind(package: &Zip) -> Option<&'static str> {
    let clean = |name: &str| name.replace('\\', "/").trim_start_matches('/').to_string();
    let relations = read_xml(package, "_rels/.rels");
    let targets: Vec<String> = relations
        .iter()
        .flat_map(Element::elements)
        .filter(|e| is_part(e, "relationships", "Relationship") && e.attr("TargetMode") != Some("External"))
        .filter(|e| {
            let kind = e.attr("Type").unwrap_or_default();
            kind == "http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument"
                || kind == "http://purl.oclc.org/ooxml/officeDocument/relationships/officeDocument"
        })
        .map(|e| clean(e.attr("Target").unwrap_or_default()))
        .filter(|target| !target.is_empty())
        .collect();
    let types = read_xml(package, "[Content_Types].xml");
    let type_of = |target: &String| {
        let parts = types.iter().flat_map(Element::elements).filter(|e| is_part(e, "content-types", "Override"));
        let parts = parts.filter(|e| clean(e.attr("PartName").unwrap_or_default()) == *target);
        match parts.last()?.attr("ContentType")? {
            "application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml" => Some("docx"),
            "application/vnd.openxmlformats-officedocument.presentationml.presentation.main+xml" => Some("pptx"),
            "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml" => Some("xlsx"),
            _ => None,
        }
    };
    let root_of = |name: &str| {
        let root = xml::root(&package.read(name).ok()?).ok()?;
        let ns = root.0.as_deref()?;
        let is_known = |name: &str| {
            ns == format!("http://schemas.openxmlformats.org/{name}/2006/main")
                || ns == format!("http://purl.oclc.org/ooxml/{name}/main")
        };
        match &*root.1 {
            "document" if is_known("wordprocessingml") => Some("docx"),
            "presentation" if is_known("presentationml") => Some("pptx"),
            "workbook" if is_known("spreadsheetml") => Some("xlsx"),
            _ => None,
        }
    };
    let usual = ["word/document.xml", "ppt/presentation.xml", "xl/workbook.xml"];
    let by_type = targets.iter().find_map(type_of);
    by_type.or_else(|| targets.iter().map(String::as_str).chain(usual).find_map(root_of))
}

fn is_ofd(package: &Zip) -> bool {
    let is_small = package.entry("OFD.xml").is_some_and(|e| e.size <= 128 << 20 && !e.is_encrypted() && e.is_common());
    let read = || {
        let options = xml::Options { keeps_entities: true, ..Default::default() };
        xml::read(&package.read("OFD.xml").ok()?, options).ok().filter(|document| !document.has_doctype)
    };
    let Some(root) = is_small.then(read).flatten().map(|document| document.root) else { return false };
    let version = pyext::strip(root.attr("Version").unwrap_or_default());
    let kind = pyext::strip(root.attr("DocType").unwrap_or("OFD")).to_uppercase();
    &*root.name == "OFD"
        && matches!(root.ns.as_deref(), Some("http://www.ofdspec.org/2016" | "http://www.ofdspec.org"))
        && pyext::re!(r"\A1(?:\.\d+)?\Z").is_match(version)
        && ["", "OFD", "OFD-A"].contains(&kind.as_str())
        && root.elements().any(|e| &*e.name == "DocBody")
}

fn is_epub(package: &Zip) -> bool {
    const MIME: &[u8] = b"application/epub+zip";
    let is_named = package.entry("mimetype").is_some_and(|entry| {
        entry.size <= MIME.len() as u64 && package.read_entry(entry).is_ok_and(|data| data == MIME)
    });
    if is_named {
        return true;
    }
    if pack::check_entries(package, 128 << 20, 512 << 20, 100_000).is_err() {
        return false;
    }
    let read = || {
        let options = xml::Options { keeps_entities: true, ..Default::default() };
        let document = xml::read(&package.read("META-INF/container.xml").ok()?, options);
        document.ok().filter(|document| !document.has_doctype)
    };
    let Some(document) = read() else { return false };
    let mut files = document.root.descendants().filter(|e| &*e.name == "rootfile");
    files.any(|e| package.has(e.attr("full-path").unwrap_or_default().trim_start_matches('/')))
}

fn open_document_kind(package: &Zip) -> Option<&'static str> {
    const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
    let named = |name: &str| OPEN_DOCUMENTS.iter().find(|(known, _)| *known == name).map(|(_, kind)| *kind);
    let own = package.entry("mimetype").filter(|entry| entry.size <= 256);
    let own = own.and_then(|entry| package.read_entry(entry).ok()).and_then(|data| String::from_utf8(data).ok());
    if let Some(kind) = own.and_then(|name| named(pyext::strip(&name))) {
        return Some(kind);
    }
    package.entry("META-INF/manifest.xml").filter(|entry| entry.size <= 1 << 20)?;
    let manifest = read_xml(package, "META-INF/manifest.xml")?;
    let mut entries = manifest.descendants().filter(|e| e.is(MANIFEST, "file-entry"));
    let root = entries.find(|e| e.attr_ns(MANIFEST, "full-path") == Some("/"))?;
    named(pyext::strip(root.attr_ns(MANIFEST, "media-type").unwrap_or_default()))
}

fn compound_kind(file: &Ole) -> Option<&'static str> {
    file.names().find_map(|name| match name {
        "WordDocument" => Some("doc"),
        "Workbook" | "Book" => Some("xls"),
        "PowerPoint Document" => Some("ppt"),
        _ => None,
    })
}

/// Whether a file that nothing else says anything about is at least packed as
/// its name says.
fn has_container(package: Option<&Zip>, compound: Option<&Ole>, extension: &str) -> bool {
    if !["docx", "pptx", "xlsx"].contains(&extension) {
        return compound.is_some_and(|file| file.names().next().is_some());
    }
    let has = |file: &str, kind: &str, name: &str| {
        package.and_then(|package| read_xml(package, file)).is_some_and(|root| is_part(&root, kind, name))
    };
    has("[Content_Types].xml", "content-types", "Types") && has("_rels/.rels", "relationships", "Relationships")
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
    let package = pack::check_office(data)?;
    if let Some((package, kind)) = &package {
        let office = match kind {
            OfficeKind::Office => office_kind(package),
            OfficeKind::IWork => Some("pages"),
            OfficeKind::Other => None,
        };
        let other = [is_ofd(package).then_some("ofd"), is_epub(package).then_some("epub")];
        if let Some(kind) = other.into_iter().chain([office]).flatten().next().or_else(|| open_document_kind(package)) {
            return Ok(kind.into());
        }
    }
    let compound = Ole::open(data).ok();
    if let Some(kind) = compound.as_ref().and_then(compound_kind) {
        return Ok(kind.into());
    }
    if data.starts_with(b"%PDF") {
        return Ok("pdf".into());
    }
    if markup::mhtml::is_archive(&data[..data.len().min(HEAD)]) {
        return Ok("mhtml".into());
    }
    let guess = guesser.kind(data).map_err(Error::failed)?;
    let head = &data[..data.len().min(HEAD)];
    if guess == BINARY && head.starts_with(b"\xff\xd8\xff") && has_jpeg_head(head) {
        return Ok("jpeg".into());
    }
    let kind = with_name(guess, head, extension);
    let package = package.as_ref().map(|(package, _)| package);
    let is_packed = || OFFICE.contains(&extension) && has_container(package, compound.as_ref(), extension);
    Ok(if kind == BINARY && is_packed() { extension.into() } else { kind })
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

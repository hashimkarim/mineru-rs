//! What kind of file it is, from its first bytes: the rules of the Python
//! package `filetype`, for the kinds Marker asks for.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Image,
    Pdf,
    Epub,
    Docx,
    Xlsx,
    Pptx,
}

/// Extensions of the images `filetype` knows, in its order.
pub const IMAGE_EXTENSIONS: [&str; 17] = [
    "dwg", "xcf", "jpg", "jpx", "apng", "png", "gif", "webp", "tif", "cr2", "bmp", "jxr", "psd", "ico", "heic", "dcm",
    "avif",
];

/// The kind of a file from its first 8192 bytes.
pub fn kind(data: &[u8]) -> Option<Kind> {
    let data = &data[..data.len().min(8192)];
    if is_image(data) {
        return Some(Kind::Image);
    }
    let pdf = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    if pdf.len() > 3 && pdf.starts_with(b"%PDF") {
        return Some(Kind::Pdf);
    }
    if data.starts_with(b"PK\x03\x04") && data.get(30..58) == Some(b"mimetypeapplication/epub+zip") {
        return Some(Kind::Epub);
    }
    office(data)
}

fn is_image(data: &[u8]) -> bool {
    let starts = |s: &[u8]| data.starts_with(s);
    let is_tiff = (starts(b"II*\0") || starts(b"MM\0*")) && data.len() > 9;
    starts(b"AC10")
        || starts(b"gimp xcf v")
        || starts(b"\xff\xd8\xff")
        || (data.len() > 50 && starts(b"\0\0\0\x0c") && &data[16..24] == b"ftypjp2 ")
        || starts(b"\x89PNG")
        || starts(b"GIF")
        || (data.len() > 13 && starts(b"RIFF") && &data[8..14] == b"WEBPVP")
        || is_tiff
        || starts(b"BM")
        || starts(b"II\xbc")
        || starts(b"8BPS")
        || starts(b"\0\0\x01\0")
        || data.get(128..132).is_some_and(|m| m == b"DICM" && data.len() > 132)
        || is_isobmff(data)
}

/// HEIC and AVIF.
fn is_isobmff(data: &[u8]) -> bool {
    if data.len() < 16 || &data[4..8] != b"ftyp" {
        return false;
    }
    let len = u32::from_be_bytes([data[0], data[1], data[2], data[3]]) as usize;
    if data.len() < len {
        return false;
    }
    let is_ours = |brand: &[u8]| brand == b"heic" || brand == b"avif";
    let major = &data[8..12];
    let is_general = major == b"mif1" || major == b"msf1";
    is_ours(major) || (is_general && data.get(16..len).is_some_and(|b| b.chunks(4).any(is_ours)))
}

fn office(data: &[u8]) -> Option<Kind> {
    let next = |start: usize| {
        let end = (start + 6000).min(data.len());
        data.get(start..end)?.windows(4).position(|w| w == b"PK\x03\x04").map(|i| i + start)
    };
    let by_name = |at: usize| {
        let name = data.get(at..)?;
        [(&b"word/"[..], Kind::Docx), (b"ppt/", Kind::Pptx), (b"xl/", Kind::Xlsx)]
            .into_iter()
            .find_map(|(start, kind)| name.starts_with(start).then_some(kind))
    };
    if next(0) != Some(0) {
        return None;
    }
    if let Some(kind) = by_name(30) {
        return Some(kind);
    }
    let first = data.get(30..)?;
    if ![&b"[Content_Types].xml"[..], b"_rels/.rels", b"docProps"].iter().any(|n| first.starts_with(n)) {
        return None;
    }
    let mut at = 0;
    for _ in 0..4 {
        at = next(at + 4)?;
        if let Some(kind) = by_name(at + 30) {
            return Some(kind);
        }
    }
    None
}

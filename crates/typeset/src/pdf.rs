//! The objects of a PDF file, numbered in the order ReportLab numbers them.

use std::collections::HashMap;
use std::io::Write;

use md5::{Digest, Md5};

use crate::font::{Font, escape};
use crate::image::Pixels;
use crate::number::{number, numbers};
use crate::truetype::{self, FACE, Subsets};

/// What the file says about itself.
#[derive(Clone, Debug)]
pub struct Info {
    pub title: String,
    pub author: &'static str,
    pub subject: &'static str,
    pub creator: &'static str,
    pub keywords: &'static str,
}

/// A place on a page that links lead to.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Place {
    /// The number of the page, from 0.
    pub page: usize,
    pub left: f64,
    pub top: f64,
}

/// Where a link leads.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    Url(String),
    Place(String),
}

pub(crate) struct Page {
    pub size: (f64, f64),
    pub code: String,
    /// Names of pictures.
    pub images: Vec<String>,
    /// Numbers of links.
    pub links: Vec<usize>,
}

enum Object {
    Fonts,
    Ready(Vec<u8>),
    Link { bounds: [f64; 4], target: Target },
    Page(Page),
    Pages,
    Catalog { pages: usize },
}

pub(crate) struct Document {
    /// The first has number 1.
    objects: Vec<Object>,
    /// The name in the file and the number of the object.
    fonts: Vec<(String, usize)>,
    names: HashMap<Font, String>,
    subsets: Option<Subsets>,
    images: HashMap<String, usize>,
    pages: Vec<usize>,
    pub places: HashMap<String, Place>,
    pub has_colors: bool,
}

/// The first of January 2000, for files that are the same each time.
const MADE_AT: &str = "D:20000101000000+00'00'";

fn reference(object: usize) -> String {
    format!("{object} 0 R")
}

/// Joins parts with blanks, with a new line after so many.
fn wrapped(parts: Vec<String>, every: usize) -> String {
    let mut out = String::new();
    for (i, part) in parts.iter().enumerate() {
        if i > 0 {
            out += if i % every == 0 { " \n  " } else { " " };
        }
        out += part;
    }
    out
}

pub(crate) fn array(parts: Vec<String>) -> String {
    format!("[ {} ]", wrapped(parts, 10))
}

fn dictionary<K: AsRef<str>>(entries: impl IntoIterator<Item = (K, String)>) -> String {
    let mut entries: Vec<(K, String)> = entries.into_iter().collect();
    entries.sort_by(|a, b| a.0.as_ref().cmp(b.0.as_ref()));
    let parts = entries.iter().map(|(key, value)| format!("/{} {value}", key.as_ref())).collect();
    format!("<<\n{}\n>>", wrapped(parts, 6))
}

/// Text in the encoding of PDF files, or in UTF-16 if it has other characters.
fn text(value: &str) -> String {
    let encoded: Option<Vec<u8>> = value.chars().map(crate::font::document_code).collect();
    let bytes = encoded
        .unwrap_or_else(|| std::iter::once(0xfeff).chain(value.encode_utf16()).flat_map(u16::to_be_bytes).collect());
    format!("({})", escape(&bytes))
}

fn deflate(data: &[u8]) -> Vec<u8> {
    let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
    encoder.write_all(data).and_then(|()| encoder.finish()).expect("writing to memory")
}

/// Bytes as text, five characters for four of them.
fn base85(data: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(data.len() / 4 * 5 + 8);
    for chunk in data.chunks(4) {
        let mut word = [0; 4];
        word[..chunk.len()].copy_from_slice(chunk);
        let mut value = u32::from_be_bytes(word);
        if value == 0 && chunk.len() == 4 {
            out.push(b'z');
            continue;
        }
        let mut digits = [0; 5];
        for digit in digits.iter_mut().rev() {
            *digit = b'!' + (value % 85) as u8;
            value /= 85;
        }
        out.extend(&digits[..=chunk.len()]);
    }
    out.extend(b"~>");
    out
}

fn stream(mut entries: Vec<(&str, String)>, data: &[u8]) -> Vec<u8> {
    entries.push(("Length", data.len().to_string()));
    let mut out = dictionary(entries).into_bytes();
    out.extend(b"\nstream\n");
    out.extend(data);
    out.extend(b"endstream\n");
    out
}

fn deflated(mut entries: Vec<(&str, String)>, data: &[u8]) -> Vec<u8> {
    entries.push(("Filter", "[ /FlateDecode ]".into()));
    stream(entries, &deflate(data))
}

impl Document {
    pub fn new() -> Document {
        Document {
            objects: vec![Object::Fonts],
            fonts: Vec::new(),
            names: HashMap::new(),
            subsets: None,
            images: HashMap::new(),
            pages: Vec::new(),
            places: HashMap::new(),
            has_colors: false,
        }
    }

    fn add(&mut self, object: Object) -> usize {
        self.objects.push(object);
        self.objects.len()
    }

    fn ready(&mut self, object: String) -> usize {
        self.add(Object::Ready(object.into_bytes()))
    }

    /// The name of a font in the file; the font is added when it is first used.
    pub fn font(&mut self, font: Font) -> String {
        if let Some(name) = self.names.get(&font) {
            return name.clone();
        }
        let name = format!("F{}", self.names.len() + 1);
        if font != Font::Unicode {
            let number = self.ready(font.object(&name));
            self.fonts.push((name.clone(), number));
        }
        self.names.insert(font, name.clone());
        name
    }

    /// Text in the font that is put into the file: the number of a set of its
    /// characters, and bytes.
    pub fn split(&mut self, text: &str) -> Vec<(usize, Vec<u8>)> {
        self.subsets.get_or_insert_with(Subsets::new).split(text)
    }

    /// Adds a picture unless it is there, and gives its name.
    pub fn image(&mut self, name: &str, pixels: impl FnOnce() -> Pixels) -> String {
        let name = format!("FormXob.{name}");
        if self.images.contains_key(&name) {
            return name;
        }
        let pixels = pixels();
        let number = self.add(Object::Ready(Vec::new()));
        self.images.insert(name.clone(), number);
        let mut entries = image_entries(pixels.size, pixels.colors, pixels.is_jpeg);
        if let Some(color) = pixels.transparent {
            entries.push(("Mask", array(color.iter().flat_map(|part| [part, part]).map(u8::to_string).collect())));
        }
        if pixels.is_jpeg && pixels.colors == "DeviceCMYK" {
            entries.push(("Decode", "[ 1 0 1 0 1 0 1 0 ]".into()));
        }
        if let Some((name, alpha)) = pixels.alpha {
            let name = format!("FormXob.{name}");
            let mask = self.images.get(&name).copied().unwrap_or_else(|| {
                let mut entries = image_entries(pixels.size, "DeviceGray", false);
                entries.push(("Decode", "[ 0 1 ]".into()));
                let number = self.add(Object::Ready(stream(entries, &base85(&deflate(&alpha)))));
                self.images.insert(name, number);
                number
            });
            entries.push(("SMask", reference(mask)));
        }
        let data = if pixels.is_jpeg { base85(&pixels.data) } else { base85(&deflate(&pixels.data)) };
        self.objects[number - 1] = Object::Ready(stream(entries, &data));
        name
    }

    pub fn link(&mut self, bounds: [f64; 4], target: Target) -> usize {
        self.add(Object::Link { bounds, target })
    }

    pub fn page(&mut self, page: Page) {
        let number = self.add(Object::Page(page));
        self.pages.push(number);
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    fn add_unicode_font(&mut self) {
        let (Some(name), Some(subsets)) = (self.names.get(&Font::Unicode).cloned(), self.subsets.take()) else {
            return;
        };
        for (i, set) in subsets.sets.iter().enumerate() {
            let (name, full_name) = (format!("{name}+{i}"), truetype::subset_name(i));
            let meanings = deflated(Vec::new(), truetype::to_unicode(&full_name, set).as_bytes());
            let meanings = self.add(Object::Ready(meanings));
            let data = FACE.subset(set);
            let data = deflated(vec![("Length1", data.len().to_string())], &data);
            let data = self.add(Object::Ready(data));
            let descriptor = self.ready(dictionary([
                ("Type", "/FontDescriptor".into()),
                ("Ascent", number(FACE.ascent)),
                ("CapHeight", number(FACE.ascent)),
                ("Descent", number(FACE.descent)),
                ("Flags", "4".into()),
                ("FontBBox", array(FACE.bounds.iter().map(|&edge| number(edge)).collect())),
                ("FontName", format!("/{full_name}")),
                ("ItalicAngle", "0".into()),
                ("StemV", FACE.stem.to_string()),
                ("FontFile2", reference(data)),
                ("MissingWidth", number(FACE.default_width)),
            ]));
            let font = self.ready(dictionary([
                ("Type", "/Font".into()),
                ("Subtype", "/TrueType".into()),
                ("BaseFont", format!("/{full_name}")),
                ("Name", format!("/{name}")),
                ("FirstChar", "0".into()),
                ("LastChar", (set.len() - 1).to_string()),
                ("Widths", array(truetype::code_widths(set).into_iter().map(number).collect())),
                ("ToUnicode", reference(meanings)),
                ("FontDescriptor", reference(descriptor)),
            ]));
            self.fonts.push((name, font));
        }
    }

    /// The file. Nothing if a link leads to a place that no page has.
    pub fn write(mut self, info: &Info) -> Option<Vec<u8>> {
        self.add_unicode_font();
        // The list of pages gets the number after the notes on the file.
        let pages = self.objects.len() + 3;
        let catalog = self.add(Object::Catalog { pages });
        let notes = self.ready(dictionary([
            ("Title", text(&info.title)),
            ("Author", text(info.author)),
            ("Subject", text(info.subject)),
            ("Creator", text(info.creator)),
            ("Keywords", text(info.keywords)),
            ("Producer", text("ReportLab PDF Library - (opensource)")),
            ("CreationDate", text(MADE_AT)),
            ("ModDate", text(MADE_AT)),
            ("Trapped", "/False".into()),
        ]));
        self.add(Object::Pages);

        let version = if self.has_colors { 4 } else { 3 };
        let mut out = format!("%PDF-1.{version}\n").into_bytes();
        out.extend(
            "%\u{93}\u{8c}\u{8b}\u{9e} ReportLab Generated PDF document (opensource)\n".chars().map(|c| c as u8),
        );
        let mut starts = Vec::with_capacity(self.objects.len());
        let mut i = 0;
        // Pages add their contents at the end while they are written.
        while i < self.objects.len() {
            let object = std::mem::replace(&mut self.objects[i], Object::Pages);
            starts.push(out.len());
            i += 1;
            let body = match object {
                Object::Ready(body) => body,
                Object::Fonts => {
                    dictionary(self.fonts.iter().map(|(name, font)| (name, reference(*font)))).into_bytes()
                }
                Object::Catalog { pages } => {
                    let entries =
                        [("Type", "/Catalog".into()), ("PageMode", "/UseNone".into()), ("Pages", reference(pages))];
                    dictionary(entries).into_bytes()
                }
                Object::Pages => {
                    let kids = array(self.pages.iter().map(|&page| reference(page)).collect());
                    let count = self.pages.len().to_string();
                    dictionary([("Type", "/Pages".into()), ("Kids", kids), ("Count", count)]).into_bytes()
                }
                Object::Link { bounds, target } => self.shown_link(bounds, &target)?.into_bytes(),
                Object::Page(page) => {
                    let code = base85(&deflate(page.code.as_bytes()));
                    let entries = vec![("Filter", "[ /ASCII85Decode /FlateDecode ]".into())];
                    let contents = self.add(Object::Ready(stream(entries, &code)));
                    self.shown_page(&page, pages, contents).into_bytes()
                }
            };
            out.extend(format!("{i} 0 obj\n").bytes());
            out.extend(&body);
            if !body.ends_with(b"\n") {
                out.push(b'\n');
            }
            out.extend(b"endobj\n");
        }

        let table = out.len();
        let count = self.objects.len() + 1;
        out.extend(format!("xref\n0 {count}\n0000000000 65535 f \n").bytes());
        for start in starts {
            out.extend(format!("{start:010} 00000 n \n").bytes());
        }
        let mark = mark(info);
        let trailer = format!(
            "trailer\n<<\n/ID \n[<{mark}><{mark}>]\n% ReportLab generated PDF document -- digest (opensource)\n\n\
             /Info {notes} 0 R\n/Root {catalog} 0 R\n/Size {count}\n>>\nstartxref\n{table}\n%%EOF\n"
        );
        out.extend(trailer.bytes());
        Some(out)
    }

    fn shown_link(&self, bounds: [f64; 4], target: &Target) -> Option<String> {
        let mut entries = vec![
            ("Type", "/Annot".to_string()),
            ("Subtype", "/Link".into()),
            ("Rect", format!("[ {} ]", numbers(&bounds))),
            ("Border", "[ 0 0 0 ]".into()),
        ];
        match target {
            Target::Url(url) => {
                let action = dictionary([("Type", "/Action".into()), ("S", "/URI".into()), ("URI", text(url))]);
                entries.push(("A", action));
            }
            Target::Place(name) => {
                let place = self.places.get(name)?;
                let page = reference(*self.pages.get(place.page)?);
                entries.push(("Contents", "()".into()));
                entries.push(("Dest", format!("[ {page} /XYZ {} 0 ]", numbers(&[place.left, place.top]))));
            }
        }
        Some(dictionary(entries))
    }

    fn shown_page(&self, page: &Page, parent: usize, contents: usize) -> String {
        let mut resources = vec![("Font", reference(1)), ("ProcSet", "[ /PDF /Text /ImageB /ImageC /ImageI ]".into())];
        if !page.images.is_empty() {
            let mut names: Vec<&String> = page.images.iter().collect();
            names.sort();
            names.dedup();
            resources.push(("XObject", dictionary(names.iter().map(|name| (name, reference(self.images[*name]))))));
        }
        let mut entries = vec![
            ("Type", "/Page".to_string()),
            ("Parent", reference(parent)),
            ("MediaBox", format!("[ 0 0 {} ]", numbers(&[page.size.0, page.size.1]))),
            ("Resources", dictionary(resources)),
            ("Contents", reference(contents)),
            ("Rotate", "0".into()),
            ("Trans", "<<\n\n>>".into()),
        ];
        if !page.links.is_empty() {
            entries.push(("Annots", array(page.links.iter().map(|&link| reference(link)).collect())));
        }
        dictionary(entries)
    }
}

fn image_entries(size: (usize, usize), colors: &str, is_jpeg: bool) -> Vec<(&'static str, String)> {
    let filter = if is_jpeg { "[ /ASCII85Decode /DCTDecode ]" } else { "[ /ASCII85Decode /FlateDecode ]" };
    vec![
        ("Type", "/XObject".into()),
        ("Subtype", "/Image".into()),
        ("Width", size.0.to_string()),
        ("Height", size.1.to_string()),
        ("BitsPerComponent", "8".into()),
        ("ColorSpace", format!("/{colors}")),
        ("Filter", filter.into()),
    ]
}

/// What tells this file from others: made from what it says about itself.
fn mark(info: &Info) -> String {
    let mut digest = Md5::new();
    digest.update(b"a reportlab document946684800.0");
    for part in [&info.title, info.author, info.subject, info.keywords] {
        digest.update(part);
    }
    digest.finalize().iter().map(|byte| format!("{byte:02x}")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_bytes() {
        assert_eq!(base85(b"Man \0\0\0\0su"), b"9jqo^zF*.~>");
        assert_eq!(base85(b""), b"~>");
    }

    #[test]
    fn breaks_long_lists() {
        assert_eq!(array((0..11).map(|i| i.to_string()).collect()), "[ 0 1 2 3 4 5 6 7 8 9 \n  10 ]");
        assert_eq!(dictionary([("B", "1".into()), ("A", "2".into())]), "<<\n/A 2 /B 1\n>>");
    }

    #[test]
    fn text_with_other_characters() {
        assert_eq!(text("a(•"), "(a\\(\\200)");
        assert_eq!(text("я"), "(\\376\\377\\004O)");
    }
}

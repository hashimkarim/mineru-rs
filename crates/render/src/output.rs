//! What the programs write.

use std::io;

use blocks::block::Block;
use blocks::document::Document;
use serde::Serialize;
use serde_json::ser::{Formatter, PrettyFormatter};

use crate::files::{Files, take_pictures};
use crate::structured::Structured;
use crate::{Delimiters, markdown as md};

/// JSON as Python's `json.dumps(…, ensure_ascii=False, indent=2)` writes it.
#[derive(Default)]
struct PythonJson(PrettyFormatter<'static>);

macro_rules! forward {
    ($($name:ident($($arg:ident: $kind:ty),*);)*) => {
        $(fn $name<W: ?Sized + io::Write>(&mut self, writer: &mut W $(, $arg: $kind)*) -> io::Result<()> {
            self.0.$name(writer $(, $arg)*)
        })*
    };
}

impl Formatter for PythonJson {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(pyext::float_repr(value).as_bytes())
    }

    forward! {
        begin_array();
        end_array();
        begin_array_value(first: bool);
        end_array_value();
        begin_object();
        end_object();
        begin_object_key(first: bool);
        begin_object_value();
        end_object_value();
    }
}

/// JSON without spaces, with numbers as Python writes them.
struct PythonFloats;

impl Formatter for PythonFloats {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(pyext::float_repr(value).as_bytes())
    }
}

pub fn dense_json(value: &impl Serialize) -> serde_json::Result<String> {
    written(value, PythonFloats)
}

pub fn python_json(value: &impl Serialize) -> serde_json::Result<String> {
    written(value, PythonJson::default())
}

fn written(value: &impl Serialize, formatter: impl Formatter) -> serde_json::Result<String> {
    let mut out = Vec::new();
    value.serialize(&mut serde_json::Serializer::with_formatter(&mut out, formatter))?;
    Ok(String::from_utf8(out).expect("JSON is UTF-8"))
}

/// The document as JSON. Pictures cut out of a PDF are left out.
pub fn middle_json(mut document: Document) -> serde_json::Result<String> {
    fn forget_pictures(block: &mut Block) {
        block.image.inline = None;
        block.children_mut().iter_mut().for_each(forget_pictures);
    }
    if document.suffix == "pdf" {
        document.pages.iter_mut().flat_map(|page| &mut page.blocks).for_each(forget_pictures);
    }
    python_json(&document)
}

pub fn markdown(document: &Document, delimiters: &Delimiters) -> String {
    if let Some(markdown) = &document.markdown {
        return markdown.clone();
    }
    let options = md::Options { delimiters: delimiters.clone(), ..Default::default() };
    md::render(&document.pages, &options)
}

/// The three files of the format `default`. The document has no pictures left.
fn default_files(document: Document, delimiters: &Delimiters) -> io::Result<[(&'static str, Vec<u8>); 3]> {
    let keeps_tables = document.markdown.is_some();
    let options = md::Options { delimiters: delimiters.clone(), keeps_tables, ..Default::default() };
    Ok([
        ("markdown.md", markdown(&document, delimiters).into_bytes()),
        ("structured_content.json", python_json(&Structured { document: &document, options: &options })?.into_bytes()),
        ("middle_json.json", middle_json(document)?.into_bytes()),
    ])
}

/// All of the format `default` and the pictures in one archive.
pub fn zip(mut document: Document, delimiters: &Delimiters) -> io::Result<Vec<u8>> {
    let mut files = take_pictures(&mut document).map_err(io::Error::other)?;
    for (name, data) in default_files(document, delimiters)? {
        files.insert(name.into(), data.into());
    }
    let mut archive = pack::Writer::new(None);
    for (name, data) in &files {
        archive.add(name, data);
    }
    Ok(archive.finish())
}

/// What the server can write.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Format {
    Default,
    Docx,
    Html,
    Latex,
}

impl Format {
    pub const ALL: [Self; 4] = [Self::Default, Self::Docx, Self::Html, Self::Latex];

    pub fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::Docx => "docx",
            Self::Html => "html",
            Self::Latex => "latex",
        }
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|format| format.name() == name)
    }
}

/// A result of the server: the extension of its file and the content. A Word
/// file or a page alone is that file, all else an archive. The port of
/// `parser/task_outputs.py`.
pub fn result(
    mut document: Document,
    formats: &[Format],
    delimiters: &Delimiters,
) -> Result<(&'static str, Vec<u8>), String> {
    let mut files = take_pictures(&mut document)?;
    let has = |format: Format| formats.contains(&format);
    let mut entries: Vec<(&str, Vec<u8>)> = Vec::new();
    if has(Format::Docx) {
        entries.push(("document.docx", crate::docx::render(&document.pages, Some(&files))?));
    }
    if has(Format::Html) {
        let html = crate::html::render(&document.pages, &crate::html::Options::default());
        let html = crate::html::with_pictures(&html, &files).ok_or("a picture of the page is missing")?;
        entries.push(("document.html", html.into_bytes()));
    }
    if let [Format::Docx | Format::Html] = formats {
        let (name, data) = entries.remove(0);
        return Ok((name.trim_start_matches("document"), data));
    }
    if has(Format::Latex) {
        let mut copy = document.clone();
        let pictures = crate::latex::prepare_pictures(&mut copy, files.clone())?;
        entries.push(("document.tex", crate::latex::render(&copy.pages, &Default::default())?.into_bytes()));
        if has(Format::Default) { files.extend(pictures) } else { files = pictures }
    }
    if has(Format::Default) {
        let divided = document.divided.clone();
        let [markdown, structured, middle] = default_files(document, delimiters).map_err(|e| e.to_string())?;
        let mut first = vec![markdown, middle, structured];
        if let Some(divided) = divided {
            first.push(("pagination/source.pdf", divided.pdf.to_vec()));
            first.push(("pagination/plan.json", divided.plan.into_bytes()));
        }
        entries.splice(0..0, first);
    }
    let shows_pictures = has(Format::Default) || has(Format::Latex);
    Ok((".zip", archive(&entries, shows_pictures.then_some(&files))))
}

fn archive(entries: &[(&str, Vec<u8>)], pictures: Option<&Files>) -> Vec<u8> {
    let mut archive = pack::Writer::new(None);
    for (name, data) in entries {
        archive.add(name, data);
    }
    if let Some(files) = pictures {
        archive.store("images/", b"");
        files.iter().for_each(|(name, data)| archive.add(name, data));
    }
    archive.finish()
}

#[cfg(test)]
mod tests {
    #[test]
    fn json_as_python_writes_it() {
        let value = serde_json::json!({"a": [1, 0.5, 1e-7, 1e16], "b": {}, "c": [], "d": "é\n\u{7f}"});
        let expected = "{\n  \"a\": [\n    1,\n    0.5,\n    1e-07,\n    1e+16\n  ],\n  \"b\": {},\n  \"c\": [],\n  \"d\": \"é\\n\u{7f}\"\n}";
        assert_eq!(super::python_json(&value).unwrap(), expected);
    }
}

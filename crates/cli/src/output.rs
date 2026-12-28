//! What the programs write.

use std::io::{self, Write};

use blocks::block::Block;
use blocks::document::Document;
use render::Delimiters;
use render::files::take_pictures;
use render::structured::Structured;
use serde::Serialize;
use serde_json::ser::{Formatter, PrettyFormatter};
use zip::write::SimpleFileOptions;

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

pub fn python_json(value: &impl Serialize) -> serde_json::Result<String> {
    let mut out = Vec::new();
    value.serialize(&mut serde_json::Serializer::with_formatter(&mut out, PythonJson::default()))?;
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
    let options = render::markdown::Options { delimiters: delimiters.clone(), ..Default::default() };
    render::markdown::render(&document.pages, &options)
}

/// All formats and the pictures in one archive.
pub fn zip(mut document: Document, delimiters: &Delimiters) -> io::Result<Vec<u8>> {
    let mut files = take_pictures(&mut document).map_err(io::Error::other)?;
    let options = render::markdown::Options { delimiters: delimiters.clone(), ..Default::default() };
    let mut add = |name: &str, text: String| files.insert(name.into(), text.into_bytes().into());
    add("markdown.md", markdown(&document, delimiters));
    add("structured_content.json", python_json(&Structured { document: &document, options: &options })?);
    add("middle_json.json", middle_json(document)?);
    let mut archive = zip::ZipWriter::new(io::Cursor::new(Vec::new()));
    for (name, data) in &files {
        archive.start_file(name.as_str(), SimpleFileOptions::default())?;
        archive.write_all(data)?;
    }
    Ok(archive.finish()?.into_inner())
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

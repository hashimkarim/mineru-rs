//! Tables of Word files as HTML, the way mammoth converts them: from marker-rs,
//! which ported mammoth.

mod body;
mod convert;
mod dingbats;
mod document;
mod html;
mod parts;
mod relationship;
mod style_map;
mod xml;

use std::rc::Rc;

use body::Reader;
pub use dingbats::find as symbol;
use document::{Comment, Document, Node, Note, NoteKind};
use parts::{ContentTypes, Numbering, Parts, Styles};
use relationship::{Relationship, join};
use style_map::StyleMap;

use crate::xml::Element;

/// Errors carry the text that Python's exceptions have.
pub type Result<T> = std::result::Result<T, String>;

/// Gives the address of a picture from its content and its media type.
pub type Images<'a> = &'a mut dyn FnMut(Vec<u8>, Option<&str>) -> String;

/// Where the parts of a Word file are read from.
pub trait Source {
    fn has(&self, name: &str) -> bool;
    fn bytes(&self, name: &str) -> Result<Vec<u8>>;
    fn xml(&self, name: &str) -> Result<::xml::Element>;
}

/// `int(text)`.
fn py_int(text: &str) -> Result<i64> {
    let stripped = pyext::strip(text);
    stripped.parse().map_err(|_| format!("invalid literal for int() with base 10: {}", pyext::str_repr(text)))
}

/// Reads a part, if there is one.
fn part<T: Default>(source: &dyn Source, name: &str, read: impl FnOnce(&Element) -> Result<T>) -> Result<T> {
    if !source.has(name) {
        return Ok(T::default());
    }
    read(&*xml::from(source.xml(name)?)?)
}

const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

/// Where a related part is.
fn find(source: &dyn Source, relationships: &[Relationship], kind: &str, base: &str, fallback: &str) -> String {
    let of_kind = relationships.iter().filter(|r| r.kind.strip_prefix(OFFICE) == Some(kind));
    let mut paths = of_kind.map(|r| join(&[base, &r.target]).trim_start_matches('/').to_string());
    paths.find(|p| source.has(p)).unwrap_or_else(|| fallback.to_string())
}

/// A Word file, with what its text refers to.
pub struct Word<'a> {
    source: &'a dyn Source,
    parts: Parts,
    styles: StyleMap,
    /// The names of the main part, the notes and the comments.
    main: String,
    footnotes: String,
    endnotes: String,
    comments: String,
}

impl<'a> Word<'a> {
    pub fn open(source: &'a dyn Source) -> Result<Self> {
        let package = relationship::of_part(source, "")?;
        let main = find(source, &package, "officeDocument", "", "word/document.xml");
        if !source.has(&main) {
            return Err("Could not find main document part. Are you sure this is a valid .docx file?".to_string());
        }
        let own = relationship::of_part(source, &main)?;
        let base = main.rsplit_once('/').map_or("", |(folder, _)| folder);
        let [comments, endnotes, footnotes, numbering, styles] =
            ["comments", "endnotes", "footnotes", "numbering", "styles"]
                .map(|name| find(source, &own, name, base, &format!("word/{name}.xml")));
        let parts = Parts {
            content_types: part(source, "[Content_Types].xml", ContentTypes::read)?,
            styles: part(source, &styles, Styles::read)?,
            numbering: part(source, &numbering, Numbering::read)?,
        };
        let embedded = match source.has("mammoth/style-map") {
            true => String::from_utf8(source.bytes("mammoth/style-map")?).map_err(|e| e.to_string())?,
            false => String::new(),
        };
        Ok(Self { source, parts, styles: StyleMap::new(&embedded), main, footnotes, endnotes, comments })
    }

    fn reader(&self, part: &str) -> Result<Reader<'_>> {
        Ok(Reader::new(&self.parts, relationship::of_part(self.source, part)?))
    }

    /// The tables that are in no other element, with the notes they refer to.
    pub fn tables(&self, images: Images) -> Result<String> {
        let mut notes = self.read_notes(&self.footnotes, NoteKind::Footnote)?;
        notes.extend(self.read_notes(&self.endnotes, NoteKind::Endnote)?);
        let comments = self.read_comments()?;
        let root = xml::from(self.source.xml(&self.main)?)?;
        let body = root.find("w:body").ok_or("Could not find the body element: are you sure this is a docx file?")?;
        let mut children = self.reader(&self.main)?.body(&body.children)?;
        children.retain(|node| matches!(node, Node::Table { .. }));
        let document = Document { children, notes, comments };
        convert::to_html(&document, None, &self.styles, self.source, images)
    }

    /// One table by itself.
    pub fn table(&self, table: ::xml::Element, images: Images) -> Result<String> {
        let table = Rc::new(xml::Node::Element(xml::from(table)?));
        let found = self.reader(&self.main)?.body(&[table])?;
        let node = found.first().ok_or("list index out of range")?;
        let document = Document { children: Vec::new(), notes: Vec::new(), comments: Vec::new() };
        convert::to_html(&document, Some(node), &self.styles, self.source, images)
    }

    fn read_notes(&self, name: &str, kind: NoteKind) -> Result<Vec<Note>> {
        let mut reader = self.reader(name)?;
        part(self.source, name, |root| {
            let tag = format!("w:{}", kind.name());
            let is_note = |e: &&Rc<Element>| !matches!(e.attr("w:type"), Some("continuationSeparator" | "separator"));
            let read = |e: &Rc<Element>| {
                let body = reader.body(&e.children)?;
                Ok(Note { kind, id: e.required("w:id")?.to_string(), body })
            };
            root.find_all(&tag).filter(is_note).map(read).collect()
        })
    }

    fn read_comments(&self) -> Result<Vec<Comment>> {
        let mut reader = self.reader(&self.comments)?;
        part(self.source, &self.comments, |root| {
            let read = |e: &Rc<Element>| {
                let body = reader.body(&e.children)?;
                let initials = e.attr("w:initials").map(pyext::strip).filter(|i| !i.is_empty());
                let initials = initials.map(str::to_string);
                Ok(Comment { id: e.required("w:id")?.to_string(), body, initials })
            };
            root.find_all("w:comment").map(read).collect()
        })
    }
}

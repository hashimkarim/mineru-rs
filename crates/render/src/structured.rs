//! Structured content, a tree of blocks with their text as Markdown: the port
//! of `render/_internal/structured_content/renderer.py`.

use blocks::block::{BBox, Block, Kind};
use blocks::document::Document;
use blocks::post::Page;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::assets;
use crate::markdown::{self, Options, escape, inline};

/// Serializes as the structured content of a document.
pub struct Structured<'a>(pub &'a Document);

struct Pages<'a>(&'a [Page]);
struct Blocks<'a>(&'a [Block]);
struct Entry<'a>(&'a Block);

#[derive(Serialize)]
struct Note<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    bbox: Option<BBox>,
    #[serde(skip_serializing_if = "Option::is_none")]
    anchor: Option<&'a str>,
    content: String,
}

impl Serialize for Structured<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("pages", &Pages(&self.0.pages))?;
        self.0.put_head(&mut map)?;
        map.serialize_entry("is_full_document", &self.0.is_full)?;
        map.end()
    }
}

impl Serialize for Pages<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        #[derive(Serialize)]
        struct One<'a> {
            page_idx: usize,
            blocks: Blocks<'a>,
        }
        serializer.collect_seq(self.0.iter().map(|page| One { page_idx: page.index, blocks: Blocks(&page.blocks) }))
    }
}

impl Serialize for Blocks<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.collect_seq(self.0.iter().map(Entry))
    }
}

impl Serialize for Entry<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let block = self.0;
        let options = Options::default();
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("type", block.kind.name())?;
        let is_visual = block.kind.parts().is_some();
        // The place of a figure is that of its body.
        let own = block.bbox;
        let bbox = if is_visual { block.body().and_then(|body| body.bbox) } else { own };
        if let Some(bbox) = bbox.filter(|_| own.is_some()) {
            map.serialize_entry("bbox", &bbox)?;
        }
        block.put_traits(&mut map)?;
        if let Some(bbox) = bbox.filter(|_| own.is_none()) {
            map.serialize_entry("bbox", &bbox)?;
        }
        let pictured = match block.kind.parts() {
            Some([_, caption, note]) => {
                map.serialize_entry("content", &markdown::body(block, &options))?;
                map.serialize_entry("captions", &notes(block, caption, &options))?;
                map.serialize_entry("footnotes", &notes(block, note, &options))?;
                block.body().filter(|_| block.kind != Kind::Code)
            }
            None => {
                map.serialize_entry("content", &text(block, &options))?;
                (block.kind == Kind::Equation).then_some(block)
            }
        };
        if let Some(source) = pictured.and_then(|b| assets::source(b, &options.base)) {
            map.serialize_entry("image_source", &assets::quote(&source))?;
        }
        map.end()
    }
}

fn text(block: &Block, options: &Options) -> String {
    use Kind::*;
    match block.kind {
        DocTitle | ParagraphTitle | Text | Header | Footer | PageNumber | AsideText | PageFootnote => {
            escape::rule(escape::start(inline::render(block.spans(), &options.delimiters)))
        }
        Equation => pyext::strip(&block.plain()).to_string(),
        _ => markdown::single(block, options),
    }
}

/// The captions or notes of a figure by their numbers.
fn notes<'a>(block: &'a Block, kind: Kind, options: &Options) -> Vec<Note<'a>> {
    let mut found: Vec<&Block> = block.children().iter().filter(|child| child.kind == kind).collect();
    found.sort_by_key(|child| (child.index.is_none(), child.index));
    let note = |child: &'a Block| Note {
        bbox: child.bbox,
        anchor: child.anchor.as_deref(),
        content: escape::rule(inline::render(child.spans(), &options.delimiters)),
    };
    found.into_iter().map(note).collect()
}

#[cfg(test)]
mod tests {
    use blocks::block::Content;
    use blocks::span::Span;

    use super::*;

    #[test]
    fn a_table_has_the_place_of_its_body() {
        let part = |kind, bbox, content| Block { index: Some(1), ..Block::new(kind, Some(bbox), content) };
        let caption = |text: &str| Content::Spans(vec![Span::text(text)]);
        let children = vec![
            Block { index: Some(3), ..part(Kind::TableCaption, [0.0; 4], caption("two")) },
            part(Kind::TableCaption, [0.0; 4], caption("one")),
            part(Kind::TableBody, [0.5; 4], Content::Plain(String::new())),
        ];
        let table = Block::new(Kind::Table, Some([0.0; 4]), Content::Blocks(children));
        let found = serde_json::to_value(Entry(&table)).unwrap();
        assert_eq!(found["bbox"][0], 0.5);
        assert_eq!(found["captions"][0]["content"], "one");
        assert_eq!(found["captions"][1]["content"], "two");
        assert_eq!(found["content"], "");
        assert!(found.get("image_source").is_none());
    }
}

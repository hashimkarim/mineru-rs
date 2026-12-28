//! The blocks of a document: the port of the block types in `schema.py`.

use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use serde::ser::SerializeMap;
use serde::{Serialize, Serializer};

use crate::span::{Span, plain};

/// `[left, top, right, bottom]` in shares of the page.
pub type BBox = [f64; 4];

macro_rules! kinds {
    ($($kind:ident $name:literal,)*) => {
        /// What a block is. Those from `Algorithm` on only stand in what is found on
        /// a page.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
        pub enum Kind { $($kind,)* }

        impl Kind {
            pub fn name(self) -> &'static str {
                match self { $(Self::$kind => $name,)* }
            }

            pub fn named(name: &str) -> Option<Self> {
                match name { $($name => Some(Self::$kind),)* _ => None }
            }
        }
    };
}

kinds! {
    Image "image",
    ImageBody "image_body",
    ImageCaption "image_caption",
    ImageFootnote "image_footnote",
    Table "table",
    TableBody "table_body",
    TableCaption "table_caption",
    TableFootnote "table_footnote",
    Chart "chart",
    ChartBody "chart_body",
    ChartCaption "chart_caption",
    ChartFootnote "chart_footnote",
    Code "code",
    CodeBody "code_body",
    AlgorithmBody "algorithm_body",
    CodeCaption "code_caption",
    CodeFootnote "code_footnote",
    Text "text",
    Equation "equation",
    List "list",
    Index "index",
    RefText "ref_text",
    Header "header",
    Footer "footer",
    PageNumber "page_number",
    AsideText "aside_text",
    PageFootnote "page_footnote",
    DocTitle "doc_title",
    ParagraphTitle "paragraph_title",
    Algorithm "algorithm",
    Caption "caption",
    Footnote "footnote",
    FormulaNumber "formula_number",
    Phonetic "phonetic",
    Title "title",
    ListItem "list_item",
    ImageBlock "image_block",
    EquationBlock "equation_block",
    Unknown "unknown",
}

impl Kind {
    /// Headers, footers and the like, which text goes on across.
    pub fn is_auxiliary(self) -> bool {
        matches!(self, Self::Header | Self::Footer | Self::PageNumber | Self::AsideText)
    }

    /// The same with the notes of a page.
    pub fn is_marginal(self) -> bool {
        self.is_auxiliary() || self == Self::PageFootnote
    }

    pub fn is_title(self) -> bool {
        matches!(self, Self::DocTitle | Self::ParagraphTitle)
    }

    /// The kinds of the body, the captions and the notes of a figure, table,
    /// chart or listing.
    pub fn parts(self) -> Option<[Self; 3]> {
        Some(match self {
            Self::Image => [Self::ImageBody, Self::ImageCaption, Self::ImageFootnote],
            Self::Table => [Self::TableBody, Self::TableCaption, Self::TableFootnote],
            Self::Chart => [Self::ChartBody, Self::ChartCaption, Self::ChartFootnote],
            Self::Code => [Self::CodeBody, Self::CodeCaption, Self::CodeFootnote],
            _ => return None,
        })
    }
}

/// An image file inside the document.
#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// As in its MIME type: `webp`, `png`, `svg+xml`.
    pub format: String,
    pub data: Arc<[u8]>,
}

impl Picture {
    pub fn webp(data: Vec<u8>) -> Self {
        Self { format: "webp".into(), data: data.into() }
    }

    /// `None` if it is not a data URI with an image.
    pub fn from_uri(uri: &str) -> Option<Self> {
        let (format, data) = uri.strip_prefix("data:image/")?.split_once(";base64,")?;
        Some(Self { format: format.into(), data: STANDARD.decode(data).ok()?.into() })
    }

    pub fn uri(&self) -> String {
        format!("data:image/{};base64,{}", self.format, STANDARD.encode(&self.data))
    }
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Image {
    pub inline: Option<Picture>,
    pub path: Option<String>,
    pub url: Option<String>,
}

impl Image {
    pub fn is_empty(&self) -> bool {
        self.inline.is_none() && self.path.is_none() && self.url.is_none()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Content {
    /// Code, HTML of a table, LaTeX of a formula, a description of an image.
    Plain(String),
    Spans(Vec<Span>),
    Blocks(Vec<Block>),
}

impl Default for Content {
    fn default() -> Self {
        Self::Plain(String::new())
    }
}

/// What the steps before the document know about a block. It is not written.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Hints {
    pub angle: i32,
    /// The boxes of the lines of text. `None` if it has no such text.
    pub lines: Option<Vec<BBox>>,
    /// Whether it begins an entry of a list of references, if it is in one.
    pub starts_reference: Option<bool>,
    /// It is not a continuation of the text above.
    pub starts_paragraph: bool,
    /// The box of the figure or table that it belongs to.
    pub owner: Option<BBox>,
    /// The characters of the page in it, as ranges of their numbers.
    pub glyphs: Vec<(usize, usize)>,
    /// The boxes of its lines by the structure that the PDF itself has.
    pub tagged_lines: Vec<BBox>,
    /// The layout model says that its text runs from top to bottom.
    pub is_vertical: bool,
    pub inline_images: Option<Box<InlineImages>>,
    /// It comes from the structure that the PDF itself has.
    pub structure: Option<Box<Structure>>,
    /// Of a heading: whether its style numbers it.
    pub is_numbered: Option<bool>,
    /// Of a list: whether its items have numbers, and the first one.
    pub is_ordered: bool,
    pub start: Option<i64>,
    /// Of an item of a list: its mark, if that is known.
    pub label: Option<String>,
    /// The numbers of the elements that its text comes from.
    pub sources: Vec<usize>,
    /// Where it and what was joined to it stand in the document.
    pub places: Vec<Place>,
}

/// The place of a block in a document.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Place {
    #[serde(rename = "page_idx")]
    pub page: usize,
    /// The number of the block on the page.
    #[serde(rename = "block_index")]
    pub index: usize,
    /// The way to a block in it.
    #[serde(rename = "child_path")]
    pub path: Vec<usize>,
    pub bbox: BBox,
}

impl Place {
    /// A name for the block.
    pub fn name(&self) -> String {
        let path: String = self.path.iter().map(|part| format!("-c{part}")).collect();
        format!("p{}-b{}{path}", self.page, self.index)
    }
}

/// Small pictures that stand inside a text: a stamp, a button, a symbol.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct InlineImages {
    /// The text without spaces.
    pub text: String,
    /// How many characters of it stand before each picture.
    pub offsets: Vec<usize>,
    pub boxes: Vec<BBox>,
}

/// Where a block stands in the structure tree of a PDF.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Structure {
    pub node: String,
    /// Shared by the parts of one element on several pages.
    pub logical: Option<String>,
    /// The figure or table that it is a caption of.
    pub parent: Option<String>,
    /// The same, but only by its place on the page.
    pub inferred_parent: Option<String>,
    /// An image that lies behind the text.
    pub is_backdrop: bool,
    pub components: Vec<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Block {
    pub kind: Kind,
    pub index: Option<usize>,
    pub bbox: Option<BBox>,
    pub content: Content,
    pub image: Image,
    /// It goes on with the block of this kind before it.
    pub continues: Option<bool>,
    pub anchor: Option<String>,
    /// Of a title: 1 for that of the document, else 2 to 6.
    pub level: Option<i64>,
    pub sub_type: Option<String>,
    pub language: Option<String>,
    /// Per column of a table that goes on: whether the first cell belongs to
    /// the last one before.
    pub cell_merge: Option<Vec<u8>>,
    pub hints: Hints,
}

impl Block {
    pub fn new(kind: Kind, bbox: Option<BBox>, content: Content) -> Self {
        Self {
            kind,
            index: None,
            bbox,
            content,
            image: Image::default(),
            continues: None,
            anchor: None,
            level: None,
            sub_type: None,
            language: None,
            cell_merge: None,
            hints: Hints::default(),
        }
    }

    pub fn children(&self) -> &[Block] {
        match &self.content {
            Content::Blocks(blocks) => blocks,
            _ => &[],
        }
    }

    pub fn children_mut(&mut self) -> &mut [Block] {
        match &mut self.content {
            Content::Blocks(blocks) => blocks,
            _ => &mut [],
        }
    }

    pub fn spans(&self) -> &[Span] {
        match &self.content {
            Content::Spans(spans) => spans,
            _ => &[],
        }
    }

    /// Its text without styles; for blocks in blocks nothing.
    pub fn plain(&self) -> String {
        match &self.content {
            Content::Plain(text) => text.clone(),
            Content::Spans(spans) => plain(spans),
            Content::Blocks(_) => String::new(),
        }
    }

    pub fn is_plain(&self) -> bool {
        matches!(self.content, Content::Plain(_))
    }

    /// The figure, table, chart or listing itself, without captions and notes.
    pub fn body(&self) -> Option<&Block> {
        let is_body = |kind| {
            use Kind::*;
            matches!(kind, ImageBody | TableBody | ChartBody | CodeBody | AlgorithmBody)
        };
        self.children().iter().find(|child| is_body(child.kind))
    }

    /// The box around what it holds.
    pub fn enclosing(&self) -> Option<BBox> {
        let boxes = self.children().iter().filter_map(|child| child.bbox);
        boxes.reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
    }
}

impl Serialize for Block {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        map.serialize_entry("type", self.kind.name())?;
        macro_rules! put {
            ($name:literal, $value:expr) => {
                if let Some(value) = &$value {
                    map.serialize_entry($name, value)?;
                }
            };
        }
        put!("index", self.index);
        put!("bbox", self.bbox);
        put!("image_base64", self.image.inline.as_ref().map(Picture::uri));
        put!("image_path", self.image.path);
        put!("image_url", self.image.url);
        match &self.content {
            Content::Plain(text) => map.serialize_entry("content", text)?,
            Content::Spans(spans) => map.serialize_entry("content", spans)?,
            Content::Blocks(blocks) => map.serialize_entry("content", blocks)?,
        }
        self.put_traits(&mut map)?;
        put!("guess_lang", self.language);
        map.end()
    }
}

impl Block {
    /// Writes its smaller fields, in the order that each type has in Python.
    pub fn put_traits<M: SerializeMap>(&self, map: &mut M) -> Result<(), M::Error> {
        macro_rules! put {
            ($name:literal, $value:expr) => {
                if let Some(value) = &$value {
                    map.serialize_entry($name, value)?;
                }
            };
        }
        if self.kind == Kind::List {
            put!("sub_type", self.sub_type);
            put!("continues_prev", self.continues);
        } else {
            put!("continues_prev", self.continues);
            put!("sub_type", self.sub_type);
        }
        put!("anchor", self.anchor);
        put!("level", self.level);
        put!("cell_merge", self.cell_merge);
        Ok(())
    }
}

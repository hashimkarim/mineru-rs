//! A block of a page, with what later steps need to know about it.

use std::collections::BTreeSet;

use crate::formulas::vectors::Shape;
use crate::geom::{self, BBox};
use crate::glyphs::{self, Glyphs};
use crate::model::{Id, Kind, Line, Signature};

/// Why a block of text begins where it does.
#[derive(Clone, Copy, Debug, Default)]
pub struct Breaks {
    /// Something sets it apart from the text above.
    pub is_hard: bool,
    /// The same, for certain.
    pub is_protected: bool,
    /// Its first line begins a paragraph or an entry.
    pub is_explicit: bool,
    /// A rule stands above it.
    pub by_rule: bool,
    /// The text above ran beside something else.
    pub by_shape: bool,
}

/// How a block of text stands among others.
#[derive(Clone, Debug, Default)]
pub struct Place {
    /// The edges of its column.
    pub lane: Option<(f64, f64)>,
    /// Whether it runs across several columns, if it was put into columns.
    pub is_span: Option<bool>,
    pub breaks: Breaks,
    /// The rows of the page that it has parts of.
    pub rows: BTreeSet<i64>,
    /// The row that it is a part of, if it is no more than that.
    pub row: Option<i64>,
    /// The group that its lines were put in.
    pub group: Option<i64>,
    /// The entry with indented rows that it is part of.
    pub hanging: Option<i64>,
    pub starts_bold: bool,
}

#[derive(Clone, Debug)]
pub struct Block {
    pub kind: Kind,
    pub bbox: BBox,
    pub angle: i32,
    pub content: String,
    /// Its lines, if it is made of lines of text.
    pub lines: Vec<Id>,
    /// Characters it holds besides those of its lines.
    pub glyphs: Glyphs,
    /// The line with the number that stands beside this code.
    pub code_marker: Option<i64>,
    /// The boxes of its lines, turned upright, and the same of their ink where
    /// this is known.
    pub local_lines: Vec<BBox>,
    pub local_inks: Vec<BBox>,
    /// Whether the ink of a line is known.
    pub has_ink: bool,
    /// The box of its ink, if it is known.
    pub tight: Option<BBox>,
    /// The heights and the fonts of its lines.
    pub heights: Vec<f64>,
    pub fonts: Vec<Signature>,
    /// A figure that was found by its caption.
    pub by_caption: bool,
    /// A figure whose labels form a grid of numbers.
    pub is_numeric_grid: bool,
    /// The row of text that this image stands in.
    pub inline_row: Option<i64>,
    /// The caption or the notes of a table, complete.
    pub is_table_note: bool,
    /// Rows of a table's caption that are known for sure, and whether they
    /// stand above it.
    pub caption_rows: Vec<(BBox, bool)>,
    /// A statement with a column for each period.
    pub is_period_table: bool,
    /// The label on an image that serves as a card.
    pub card_label: Option<BBox>,
    /// What a drawing at the edge of the page looks like.
    pub decoration: Option<Shape>,
    /// The sources of the lines between which this small formula stands.
    pub prose_sources: BTreeSet<i64>,
    pub place: Place,
    /// Where formulas stand in its text.
    pub math: Vec<BBox>,
    /// Formulas make its lines irregular.
    pub in_formula: bool,
    /// It was joined from pieces of formulas.
    pub has_pieces: bool,
    /// What its text runs around.
    pub obstacles: Vec<BBox>,
    /// The number of this figure, if notes refer to it.
    pub number: Option<usize>,
    /// The number of the figure that this belongs to for sure.
    pub note_of: Option<usize>,
    /// The box of the figure or table that this belongs to for sure.
    pub owner: Option<BBox>,
    /// Where an entry of a legend goes in the order: its part and its column.
    pub legend: Option<(f64, f64)>,
    /// This formula was found among the lines of the page.
    pub is_from_lines: bool,
    /// The language of this code, if it is known.
    pub language: Option<String>,
    /// What this image shows, as a WebP file in base64.
    pub picture: Option<blocks::block::Picture>,
    /// The image that this figure lies on, which comes before it.
    pub underlay: Option<Box<Block>>,
    /// The titles that stand on this image, if it is only a backdrop.
    pub backdrop: Option<Box<Backdrop>>,
}

/// An image that may be replaced by the titles that stand on it.
#[derive(Clone, Debug)]
pub struct Backdrop {
    /// The image that lies on this one.
    pub inner: BBox,
    pub content: String,
    pub titles: Vec<Block>,
}

impl Block {
    pub fn new(kind: Kind, bbox: BBox, angle: i32, content: String) -> Self {
        Self {
            kind,
            bbox,
            angle,
            content,
            lines: Vec::new(),
            glyphs: Glyphs::default(),
            code_marker: None,
            local_lines: Vec::new(),
            local_inks: Vec::new(),
            has_ink: false,
            tight: None,
            heights: Vec::new(),
            fonts: Vec::new(),
            by_caption: false,
            is_numeric_grid: false,
            inline_row: None,
            is_table_note: false,
            caption_rows: Vec::new(),
            is_period_table: false,
            card_label: None,
            decoration: None,
            prose_sources: BTreeSet::new(),
            place: Place::default(),
            math: Vec::new(),
            in_formula: false,
            has_pieces: false,
            obstacles: Vec::new(),
            number: None,
            note_of: None,
            owner: None,
            legend: None,
            is_from_lines: false,
            language: None,
            picture: None,
            underlay: None,
            backdrop: None,
        }
    }

    /// The box of its ink if known, else its box.
    pub fn core(&self) -> BBox {
        self.tight.unwrap_or(self.bbox)
    }

    /// The usual height of its lines, or that of its box.
    pub fn em(&self) -> f64 {
        if self.heights.is_empty() { geom::height(&self.bbox) } else { geom::median(self.heights.iter().copied()) }
    }

    /// Whether both have known fonts and none in common.
    pub fn fonts_conflict(&self, other: &Block) -> bool {
        !self.fonts.is_empty() && !other.fonts.is_empty() && !self.shares_font(other)
    }

    pub fn shares_font(&self, other: &Block) -> bool {
        self.fonts.iter().any(|font| other.fonts.contains(font))
    }

    /// Takes in the glyphs of another block.
    pub fn join_glyphs(&mut self, other: &Block) {
        self.glyphs = glyphs::merge([std::mem::take(&mut self.glyphs), other.glyphs.clone()]);
    }

    pub fn image(bbox: BBox, content: String) -> Self {
        Self::new(Kind::Image, bbox, 0, content)
    }

    /// Remembers the characters of these lines.
    pub fn retain(&mut self, lines: &[&Line]) {
        self.glyphs = glyphs::merge([std::mem::take(&mut self.glyphs), glyphs::of_lines(lines)]);
    }
}

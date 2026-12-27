//! A block of a page, with what later steps need to know about it.

use std::collections::BTreeSet;

use crate::formulas::vectors::Shape;
use crate::geom::BBox;
use crate::glyphs::{self, Glyphs};
use crate::model::{Id, Kind, Line, Signature};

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
        }
    }

    /// The box of its ink if known, else its box.
    pub fn core(&self) -> BBox {
        self.tight.unwrap_or(self.bbox)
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

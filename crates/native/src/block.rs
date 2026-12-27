//! A block of a page, with what later steps need to know about it.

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
    /// The heights and the fonts of its lines.
    pub heights: Vec<f64>,
    pub fonts: Vec<Signature>,
    /// A figure that was found by its caption.
    pub by_caption: bool,
    /// A figure whose labels form a grid of numbers.
    pub is_numeric_grid: bool,
    /// The row of text that this image stands in.
    pub inline_row: Option<i64>,
    /// The label on an image that serves as a card.
    pub card_label: Option<BBox>,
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
            heights: Vec::new(),
            fonts: Vec::new(),
            by_caption: false,
            is_numeric_grid: false,
            inline_row: None,
            card_label: None,
        }
    }

    pub fn image(bbox: BBox, content: String) -> Self {
        Self::new(Kind::Image, bbox, 0, content)
    }

    /// Remembers the characters of these lines.
    pub fn retain(&mut self, lines: &[&Line]) {
        self.glyphs = glyphs::merge([std::mem::take(&mut self.glyphs), glyphs::of_lines(lines)]);
    }
}

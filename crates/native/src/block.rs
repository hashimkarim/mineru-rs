//! A block of a page, with what later steps need to know about it.

use crate::geom::BBox;
use crate::glyphs::{self, Glyphs};
use crate::model::{Id, Kind, Line};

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
}

impl Block {
    pub fn new(kind: Kind, bbox: BBox, angle: i32, content: String) -> Self {
        Self { kind, bbox, angle, content, lines: Vec::new(), glyphs: Glyphs::default(), code_marker: None }
    }

    /// Remembers the characters of these lines.
    pub fn retain(&mut self, lines: &[&Line]) {
        self.glyphs = glyphs::merge([std::mem::take(&mut self.glyphs), glyphs::of_lines(lines)]);
    }
}

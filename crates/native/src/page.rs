//! A page after its tables, figures and code have been taken out: the lines
//! that are left, and what the steps after it need to know.

use std::collections::BTreeSet;

use crate::block::Block;
use crate::geom::{BBox, Size};
use crate::model::{Id, Kind, Line, Lines, Rule};

#[derive(Debug, Default)]
pub struct Page {
    pub size: Size,
    /// All lines, also those that are no longer in `ids`.
    pub lines: Lines,
    pub ids: Vec<Id>,
    pub tables: Vec<BBox>,
    pub rules: Vec<Rule>,
    /// Blocks that are not made of `ids`.
    pub blocks: Vec<Block>,
    /// The lines of each footnote.
    pub footnotes: Vec<BTreeSet<i64>>,
}

impl Page {
    pub fn lines(&self) -> Vec<&Line> {
        self.lines.view(&self.ids)
    }

    /// The boxes of its figures.
    pub fn images(&self) -> Vec<BBox> {
        self.blocks.iter().filter(|b| b.kind == Kind::Image).map(|b| b.bbox).collect()
    }
}

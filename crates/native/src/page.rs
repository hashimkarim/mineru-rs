//! A page after its tables, figures and code have been taken out: the lines
//! that are left, and what the steps after it need to know.

use std::collections::BTreeSet;

use crate::block::Block;
use crate::geom::{BBox, Size};
use crate::model::{Id, Kind, Line, Lines, Rule};
use crate::references::References;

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
    /// Lines inside tables, if there are hardly any others.
    pub table_lines: Vec<Line>,
    /// A watermark was removed, so that lines marked as no titles stay so.
    pub keeps_roles: bool,
    /// Heights are compared by the sizes of the fonts.
    pub has_font_scale: bool,
    pub references: References,
    /// Small drawings that may be the bullets of a list.
    pub bullets: Vec<BBox>,
}

impl Page {
    pub fn lines(&self) -> Vec<&Line> {
        self.lines.view(&self.ids)
    }

    /// The boxes of the blocks but those that stand in a row of text.
    pub fn containers(&self) -> Vec<BBox> {
        self.blocks.iter().filter(|b| b.inline_row.is_none()).map(|b| b.bbox).collect()
    }

    /// The boxes of its figures.
    pub fn images(&self) -> Vec<BBox> {
        self.blocks.iter().filter(|b| b.kind == Kind::Image).map(|b| b.bbox).collect()
    }

    /// The boxes of all blocks.
    pub fn all_boxes(&self) -> Vec<BBox> {
        self.blocks.iter().map(|b| b.bbox).collect()
    }
}

//! The rows where a table goes on over the end of a page.

use std::ops::Range;

use super::{CELLS, Table, spans};
use crate::block::Block;
use crate::text::half_width;

/// A cell as it shows in a row, which it may only reach into.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece {
    /// From which column to which.
    pub start: usize,
    pub end: usize,
    pub text: String,
    /// Whether it holds a picture, a formula or the like.
    pub has_picture: bool,
    /// The rows that it covers, also beyond the table.
    pub rows: Range<usize>,
}

impl Piece {
    pub fn has_text(&self) -> bool {
        !pyext::strip(&self.text).is_empty()
    }
}

/// The last row of a table, and the first one below that is no header.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub above: Vec<Piece>,
    pub below: Vec<Piece>,
    pub last: usize,
    pub first: usize,
    /// The rows of the table below.
    pub count: usize,
}

const PICTURES: &[&str] = &["img", "svg", "math", "eq", "table", "figure", "object", "embed", "canvas"];

impl Table {
    fn pieces(&self, row: usize) -> Option<Vec<Piece>> {
        let (sources, _) = self.sources(row)?;
        let piece = |(start, end): (i64, i64)| {
            let (from, number) = *sources.get(&start)?;
            let cell = *self.soup.find_all(self.rows[from], CELLS).get(number)?;
            let height = usize::try_from(spans(&self.soup, cell)?.1).unwrap_or(0);
            Some(Piece {
                start: start as usize,
                end: end as usize,
                text: half_width(pyext::strip(&self.soup.text(cell, "", false)), true),
                has_picture: !self.soup.find_all(cell, PICTURES).is_empty(),
                rows: from..from + height,
            })
        };
        self.segments(row)?.into_iter().map(piece).collect()
    }
}

/// Where the second table goes on with the first, if both rows have as many
/// cells.
pub fn between(previous: &Block, current: &Block) -> Option<Edge> {
    let (above, below) = (Table::of(previous)?, Table::of(current)?);
    let headers = below.whole_headers(above.shared_headers(&below)?)?;
    let (last, first) = (above.last?.index, below.front_rows.get(headers)?.index);
    let edge = Edge { above: above.pieces(last)?, below: below.pieces(first)?, last, first, count: below.rows.len() };
    (!edge.above.is_empty() && edge.above.len() == edge.below.len()).then_some(edge)
}

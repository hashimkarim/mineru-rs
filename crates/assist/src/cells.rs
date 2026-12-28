//! The cells of tables that go on over the end of a page.

use std::collections::BTreeMap;

use blocks::block::Kind;
use blocks::post::Page;
use blocks::table::edge::{self, Piece};
use serde_json::Value;

use crate::{answer, joined, quoted};

/// The last row of a table and the first one below, on the next page.
pub struct Edge {
    /// The page and block of the table that goes on.
    place: (usize, usize),
    rows: edge::Edge,
}

/// The tables that go on, with the one before.
pub fn edges(pages: &[Page]) -> Vec<Edge> {
    let edge = |(at, pair): (usize, &[Page])| {
        let [above, below] = pair else { return None };
        if below.index != above.index + 1 {
            return None;
        }
        let goes_on = below.blocks.iter().position(|b| b.kind == Kind::Table && b.continues == Some(true))?;
        let previous = above.blocks.iter().rfind(|block| block.kind == Kind::Table)?;
        let rows = edge::between(previous, &below.blocks[goes_on])?;
        Some(Edge { place: (at + 1, goes_on), rows })
    };
    pages.windows(2).enumerate().filter_map(edge).collect()
}

fn is_blank(piece: &Piece) -> bool {
    !piece.has_text() && !piece.has_picture
}

impl Edge {
    pub fn prompt(&self) -> String {
        let row = |pieces: &[Piece]| format!("[{}]", joined(pieces.iter().map(|piece| quoted(&piece.text))));
        // the texts may hold the marks too, so all are put in at once
        let mut out = String::new();
        let mut rest = include_str!("cells.txt");
        for (mark, text) in [
            ("{above}", row(&self.rows.above)),
            ("{below}", row(&self.rows.below)),
            ("{count}", self.rows.above.len().to_string()),
        ] {
            let (before, after) = rest.split_once(mark).expect("the prompt has all marks");
            out += before;
            out += &text;
            rest = after;
        }
        out + rest
    }

    /// Per column whether the cells are one, if the answer fits.
    pub fn merged(&self, value: &Value) -> Option<Vec<u8>> {
        let flags = answer::flags(value, self.rows.above.len())?;
        let mut columns = vec![0; self.rows.above.iter().map(|piece| piece.end).max()?];
        for (flag, piece) in self.with_blanks(&flags).into_iter().zip(&self.rows.above) {
            columns[piece.start..piece.end].fill(u8::from(flag));
        }
        Some(columns)
    }

    /// Joins blank cells too, where others say that the row goes on.
    fn with_blanks(&self, said: &[bool]) -> Vec<bool> {
        let edge::Edge { above, below, .. } = &self.rows;
        let mut out = said.to_vec();
        let are_blank: Vec<bool> = above.iter().zip(below).map(|(a, b)| is_blank(a) && is_blank(b)).collect();
        if said.contains(&true) {
            for (flag, (a, b)) in out.iter_mut().zip(above.iter().zip(below)) {
                *flag |= !is_blank(a) && is_blank(b);
            }
        }
        if out.contains(&true) && out.iter().zip(&are_blank).all(|(flag, are_blank)| *flag || *are_blank) {
            out.fill(true);
        }
        for group in self.tall_groups() {
            let is_said = group.iter().any(|&i| above[i].has_text() && below[i].has_text() && said[i]);
            if is_said && group.iter().all(|&i| out[i] || are_blank[i]) {
                group.iter().for_each(|&i| out[i] = true);
            }
        }
        out
    }

    /// Cells of several rows that begin and end together, above and below.
    fn tall_groups(&self) -> Vec<Vec<usize>> {
        let mut groups: BTreeMap<[usize; 4], Vec<usize>> = BTreeMap::new();
        let edge::Edge { above, below, last, first, count } = &self.rows;
        for (i, (a, b)) in above.iter().zip(below).enumerate() {
            let are_tall = a.rows.len() > 1 && b.rows.len() > 1;
            let meet = a.rows.end == last + 1 && b.rows.start == *first && b.rows.end <= *count;
            if (a.start, a.end) == (b.start, b.end) && are_tall && meet {
                groups.entry([a.rows.start, a.rows.end, b.rows.start, b.rows.end]).or_default().push(i);
            }
        }
        groups.into_values().collect()
    }

    pub fn put(&self, pages: &mut [Page], flags: Vec<u8>) {
        pages[self.place.0].blocks[self.place.1].cell_merge = Some(flags);
    }
}

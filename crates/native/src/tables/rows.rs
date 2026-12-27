//! Rows of text in a table.

use std::rc::Rc;

use docvortex_core::columns::Columns;
use docvortex_core::rule_text;

use crate::geom::{self, BBox, Size};
use crate::model::Line;

/// A run of text that may be a cell.
#[derive(Clone, Debug)]
pub struct Fragment {
    pub text: String,
    pub bbox: BBox,
    pub local: BBox,
    pub line: i64,
    pub row: Option<i64>,
}

#[derive(Clone, Debug)]
pub struct VisualRow {
    /// From left to right.
    pub fragments: Vec<Rc<Fragment>>,
    pub center: f64,
    /// Turned upright, as all boxes here.
    pub bbox: BBox,
    pub row: Option<i64>,
}

impl VisualRow {
    pub fn new(fragments: Vec<Rc<Fragment>>, row: Option<i64>) -> Option<Self> {
        let bbox = geom::hull(fragments.iter().map(|f| &f.local))?;
        let center = pyext::pysum(fragments.iter().map(|f| geom::center_y(&f.local))) / fragments.len() as f64;
        Some(Self { fragments, center, bbox, row })
    }

    /// The part of the row between the sides of a box.
    pub fn clip(&self, corridor: &BBox, margin: f64) -> Option<Self> {
        let range = corridor[0] - margin..=corridor[2] + margin;
        let is_inside = |f: &&Rc<Fragment>| range.contains(&geom::center_x(&f.local));
        let mut fragments: Vec<Rc<Fragment>> = self.fragments.iter().filter(is_inside).cloned().collect();
        fragments.sort_by(|a, b| geom::order(a.local[0], b.local[0]));
        Self::new(fragments, self.row)
    }

    /// The part of the row outside these boxes.
    pub fn outside(&self, boxes: &[BBox]) -> Option<Self> {
        let is_free = |f: &&Rc<Fragment>| {
            let (x, y) = (geom::center_x(&f.local), geom::center_y(&f.local));
            !boxes.iter().any(|b| geom::contains(b, x, y))
        };
        Self::new(self.fragments.iter().filter(is_free).cloned().collect(), self.row)
    }

    pub fn text(&self) -> String {
        let texts = self.fragments.iter().map(|f| pyext::strip(&f.text)).filter(|t| !t.is_empty());
        texts.collect::<Vec<_>>().join(" ")
    }

    pub fn is_dense(&self) -> bool {
        self.fragments.len() >= 2
    }
}

pub fn fragments<'a>(lines: impl IntoIterator<Item = &'a Line>, size: Size) -> Vec<Rc<Fragment>> {
    let fragment = |line: &Line| {
        Rc::new(Fragment {
            text: line.text.clone(),
            bbox: line.bbox,
            local: geom::upright(&line.bbox, size, line.angle),
            line: line.source,
            row: line.row,
        })
    };
    lines.into_iter().map(fragment).collect()
}

/// The usual height of the fragments, never 0.
pub fn usual_height(fragments: &[Rc<Fragment>]) -> f64 {
    let heights: Vec<f64> = fragments.iter().map(|f| geom::height(&f.local)).filter(|h| *h > 0.0).collect();
    if heights.is_empty() { 1.0 } else { geom::median(heights).max(0.1) }
}

/// Puts fragments together that stand on one level.
pub fn group(fragments: &[Rc<Fragment>], em: f64) -> Vec<VisualRow> {
    let items: Vec<(f64, f64, Option<i64>)> =
        fragments.iter().map(|f| (geom::center_y(&f.local), f.local[0], f.row)).collect();
    let mean = |ids: &[usize]| {
        let sum = if ids.len() == 1 { items[ids[0]].0 } else { pyext::fsum(ids.iter().map(|i| items[*i].0)) };
        Ok::<f64, std::convert::Infallible>(sum / ids.len() as f64)
    };
    let Ok(groups) = rule_text::fragment_row_groups(&items, (0.5 * em).max(2.0), mean);
    let mut rows: Vec<VisualRow> = Vec::new();
    for ids in groups {
        let mut members: Vec<Rc<Fragment>> = ids.iter().map(|i| fragments[*i].clone()).collect();
        members.sort_by(|a, b| geom::order(a.local[0], b.local[0]));
        let mut ids: Vec<i64> = members.iter().filter_map(|f| f.row).collect();
        ids.dedup();
        let id = ids.first().copied().filter(|_| ids.len() == 1);
        rows.extend(VisualRow::new(members, id));
    }
    rows.sort_by(|a, b| geom::order(a.center, b.center));
    rows
}

/// How many columns the rows have in common, and in what share of the rows
/// the weakest of them occurs.
pub fn stable_columns(rows: &[&VisualRow], em: f64) -> (usize, f64) {
    let edges = |row: &&VisualRow| row.fragments.iter().map(|f| (f.local[0], f.local[2])).collect();
    let anchors: Vec<Vec<(f64, f64)>> = rows.iter().map(edges).collect();
    Columns::new(true).extend(&anchors, (0.75 * em).max(3.0)).unwrap_or((0, 0.0))
}

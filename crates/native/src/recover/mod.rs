//! The rows, columns and cells of a table from its characters and rules: the
//! port of `_table_recovery`.

pub mod aligned;
pub mod banded;
pub mod candidate;
pub mod centered;
pub mod columns;
pub mod corridors;
pub mod engine;
pub mod grouped;
pub mod heads;
pub mod hybrid;
pub mod ink;
pub mod multiline;
pub mod nested;
pub mod quality;
pub mod row_groups;
pub mod rule_band;
pub mod slots;
pub mod text;
pub mod text_grid;
pub mod vector;

use std::collections::BTreeSet;
use std::sync::Arc;

use docvortex_core::tables;
use pdfdoc::paths::PathInfo;

use crate::geom::{self, BBox, Size};
use crate::model::{Char, Rule};
use crate::spatial;

/// A region of a page that holds a table.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub bbox: BBox,
    /// The size of the page.
    pub page: Size,
    pub angle: i32,
    pub chars: &'a [Arc<Char>],
    pub rules: &'a [Rule],
    pub paths: &'a [PathInfo],
}

impl Input<'_> {
    /// The size of the table with its text turned upright.
    pub fn size(&self) -> Size {
        geom::upright_size([geom::width(&self.bbox), geom::height(&self.bbox)], self.angle)
    }

    /// The part of a box in the table, turned upright.
    pub fn local(&self, bbox: &BBox) -> Option<BBox> {
        let table = &self.bbox;
        let b = common(bbox, table)?;
        let b = [b[0] - table[0], b[1] - table[1], b[2] - table[0], b[3] - table[1]];
        Some(geom::upright(&b, [geom::width(table), geom::height(table)], self.angle))
    }

    /// The rules in the table.
    pub fn strokes(&self) -> Vec<Stroke> {
        let size = self.size();
        let stroke = |rule: &Rule| {
            let b = self.local(&geom::coerce(rule.bbox)?)?;
            let (width, height) = (geom::width(&b), geom::height(&b));
            if width >= f64::max(1.0, 3.0 * height.max(0.1)) {
                Some(Stroke {
                    is_horizontal: true,
                    at: (b[1] + b[3]) / 2.0,
                    start: b[0].max(0.0),
                    end: b[2].min(size[0]),
                    width: rule.width.max(height),
                })
            } else if height >= f64::max(1.0, 3.0 * width.max(0.1)) {
                Some(Stroke {
                    is_horizontal: false,
                    at: (b[0] + b[2]) / 2.0,
                    start: b[1].max(0.0),
                    end: b[3].min(size[1]),
                    width: rule.width.max(width),
                })
            } else {
                None
            }
        };
        self.rules.iter().filter_map(stroke).collect()
    }
}

impl Input<'_> {
    /// The rectangles in the table.
    pub fn panels(&self) -> Vec<Panel> {
        let [width, height] = self.size();
        let boxes = self.paths.iter().filter(|p| p.segments == 5 && (p.filled || p.stroked));
        let panel = |p: &PathInfo| {
            let b = self.local(&geom::coerce(p.bbox)?)?;
            let bbox = [b[0].max(0.0), b[1].max(0.0), b[2].min(width), b[3].min(height)];
            (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(Panel { bbox, is_filled: p.filled })
        };
        boxes.filter_map(panel).collect()
    }

    /// The text of some characters with the spaces that the file has between
    /// them.
    fn spaced_text(&self, sources: &[usize]) -> String {
        let sources: BTreeSet<usize> = sources.iter().copied().collect();
        let visible: Vec<usize> = self.chars.iter().filter(|c| c.has_text()).map(|c| c.index).collect();
        let is_own = |c: &&Arc<Char>| {
            let at = visible.partition_point(|i| *i < c.index);
            let is_inner =
                || at > 0 && at < visible.len() && sources.contains(&visible[at - 1]) && sources.contains(&visible[at]);
            sources.contains(&c.index) || c.is_space() && is_inner()
        };
        let chars: Vec<Arc<Char>> = self.chars.iter().filter(is_own).cloned().collect();
        let content = spatial::table_text(&chars, &self.bbox, self.angle);
        pyext::split_ws(&content).collect::<Vec<_>>().join(" ")
    }
}

/// The text without spaces.
fn dense(text: &str) -> String {
    text.chars().filter(|c| !pyext::is_space(*c)).collect()
}

/// The common part of two boxes, if it has an area.
pub fn common(a: &BBox, b: &BBox) -> Option<BBox> {
    let b = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (b[2] > b[0] && b[3] > b[1]).then_some(b)
}

/// The means of values that lie close together.
pub fn cluster(values: impl IntoIterator<Item = f64>, tolerance: f64) -> Vec<f64> {
    let mut values: Vec<f64> = values.into_iter().collect();
    values.sort_by(|a, b| geom::order(*a, *b));
    let mean = |group: &[f64]| pyext::pysum(group.iter().copied()) / group.len() as f64;
    let mut groups: Vec<Vec<f64>> = Vec::new();
    for value in values {
        match groups.last_mut().filter(|group| (value - mean(group)).abs() <= tolerance) {
            Some(group) => group.push(value),
            None => groups.push(vec![value]),
        }
    }
    groups.iter().map(|group| mean(group)).collect()
}

/// The share of a range that intervals cover.
pub fn covered(intervals: &[(f64, f64)], start: f64, end: f64) -> f64 {
    let rules = intervals.iter().map(|(a, b)| (0, 0.0, *a, *b)).collect();
    let covered = tables::coverage_batch(rules, vec![(0, vec![0.0], start, end, 0.0)]);
    covered.and_then(|shares| shares.first().copied()).unwrap_or(0.0)
}

/// The medians of values that lie close to the median of those before them,
/// with these values.
pub fn clusters(values: impl IntoIterator<Item = f64>, tolerance: f64) -> Vec<(f64, Vec<f64>)> {
    let mut values: Vec<f64> = values.into_iter().collect();
    values.sort_by(|a, b| geom::order(*a, *b));
    let mut groups: Vec<Vec<f64>> = Vec::new();
    for value in values {
        let is_near = |group: &&mut Vec<f64>| (value - geom::median(group.iter().copied())).abs() <= tolerance;
        match groups.last_mut().filter(is_near) {
            Some(group) => group.push(value),
            None => groups.push(vec![value]),
        }
    }
    groups.into_iter().map(|group| (geom::median(group.iter().copied()), group)).collect()
}

/// The space between two tracks where something is.
pub fn band(tracks: &[f64], at: f64) -> Option<usize> {
    tracks.windows(2).position(|w| w[0] <= at && at <= w[1])
}

/// The middle between two rows, by all four edges.
fn between(a: &text::Row, b: &text::Row) -> f64 {
    pyext::pysum([a.bbox[1], a.bbox[3], b.bbox[1], b.bbox[3]]) / 4.0
}

/// Values from low to high.
pub fn sorted(values: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut values: Vec<f64> = values.into_iter().collect();
    values.sort_by(|a, b| geom::order(*a, *b));
    values
}

/// Different values from low to high.
pub fn distinct(values: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut values = sorted(values);
    values.dedup();
    values
}

/// Whether each value is larger than the one before it.
pub fn rises(values: &[f64]) -> bool {
    values.windows(2).all(|w| w[0] < w[1])
}

/// How much of a line across is drawn between two places.
pub fn drawn_across(strokes: &[Stroke], y: f64, left: f64, right: f64, tolerance: f64) -> f64 {
    let near = strokes.iter().filter(|r| r.is_horizontal && (r.at - y).abs() <= tolerance);
    covered(&near.map(|r| (r.start, r.end)).collect::<Vec<_>>(), left, right)
}

/// A rectangle in the coordinates of the table.
#[derive(Clone, Copy, Debug)]
pub struct Panel {
    pub bbox: BBox,
    pub is_filled: bool,
}

/// A rule in the coordinates of the table.
#[derive(Clone, Copy, Debug)]
pub struct Stroke {
    pub is_horizontal: bool,
    pub at: f64,
    pub start: f64,
    pub end: f64,
    pub width: f64,
}

impl Stroke {
    pub fn length(&self) -> f64 {
        self.end - self.start
    }
}

/// The box around boxes of which there is at least one.
pub fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

/// Whether a cell holds a number, perhaps with a unit, or a tick.
pub fn is_numeric_value(text: &str) -> bool {
    pyext::re!(r"^(?:[<>≤≥+-]?\d[\d.,\s–—/+-]*(?:%|[kKmMbB])?|[O✓✔✗✘×])\Z").is_match(pyext::strip(text))
}

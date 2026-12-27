//! The rows, columns and cells of a table from its characters and rules: the
//! port of `_table_recovery`.

pub mod aligned;
pub mod candidate;
pub mod ink;
pub mod text;

use std::sync::Arc;

use pdfdoc::paths::PathInfo;

use crate::geom::{self, BBox, Size};
use crate::model::{Char, Rule};

/// A region of a page that holds a table.
#[derive(Clone, Copy, Debug)]
pub struct Input<'a> {
    pub bbox: BBox,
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

/// The common part of two boxes, if it has an area.
pub fn common(a: &BBox, b: &BBox) -> Option<BBox> {
    let b = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (b[2] > b[0] && b[3] > b[1]).then_some(b)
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

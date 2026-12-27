//! The columns of a captioned table whose rules do not separate all of them:
//! the port of `table_open_grid.py`.

use crate::geom::BBox;
use crate::model::Rule;
use crate::source::Source;

/// The missing rules, if the whole table can be read with them.
pub fn infer(_source: &Source, _bounds: &BBox, _divider: f64, _rails: &[BBox]) -> Vec<Rule> {
    // Needs the recovery of whole tables, which is ported next.
    Vec::new()
}

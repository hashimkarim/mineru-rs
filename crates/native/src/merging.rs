//! Joins runs of text that one row was split into: the port of
//! `line_merging.py`.

use crate::geom::{self, Size};
use crate::lanes;
use crate::lines;
use crate::model::Row;

/// The text of a row whose runs keep their distances.
pub fn join_row(row: &[Row], size: Size) -> String {
    let mut row = row.to_vec();
    row.sort_by(|(a, x), (b, y)| geom::order(x[0], y[0]).then(geom::order(x[1], y[1])).then(a.source.cmp(&b.source)));
    let mut text = row.first().map_or(String::new(), |(line, _)| pyext::strip(&line.text).to_string());
    for pair in row.windows(2) {
        let [(a, x), (b, y)] = pair else { unreachable!() };
        let gap = y[0] - x[2];
        let height = lanes::scale(a, x).max(lanes::scale(b, y));
        if gap > (0.2 * height).max(0.5) {
            let widths: Vec<f64> = [a, b].iter().filter_map(|l| lines::glyph_width(l, size)).collect();
            let width = if widths.is_empty() { (0.5 * height).max(1.0) } else { geom::median(widths) };
            text.push_str(&" ".repeat(pyext::round0(gap / width).clamp(1.0, 8.0) as usize));
        }
        text.push_str(pyext::strip(&b.text));
    }
    pyext::strip(&text).to_string()
}

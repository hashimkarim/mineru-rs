//! Writes the table: `plot_html_table` of
//! `unet_table/utils_table_recover.py`.

use std::ops::Range;

use pyext::strip;

use super::Polygon;
use super::grid::Place;

/// The cells on the rows or columns of a table, looked at from one side.
struct Edges<'a> {
    grid: &'a [Vec<Option<usize>>],
    is_empty: &'a [bool],
    /// The usual height of each row or width of each column.
    sizes: Vec<Option<f64>>,
    is_row: bool,
}

impl Edges<'_> {
    /// Whether nothing is in a row or column at the edge, and it is not
    /// complete or has an odd size.
    fn is_noise(&self, at: usize, across: &Range<usize>) -> bool {
        let cell = |k: usize| if self.is_row { self.grid[at][k] } else { self.grid[k][at] };
        if across.clone().filter_map(cell).any(|i| !self.is_empty[i]) {
            return false;
        }
        if across.is_empty() || across.clone().any(|k| cell(k).is_none()) {
            return true;
        }
        let others = self.sizes.iter().enumerate().filter(|(i, _)| *i != at).filter_map(|(_, size)| *size);
        let others: Vec<f64> = others.filter(|size| *size > 0.0).collect();
        let Some(size) = self.sizes[at].filter(|_| !others.is_empty()) else { return false };
        let ratio = size / pyext::median(&others);
        !(0.35..=2.5).contains(&ratio)
    }

    fn trim(&self, mut range: Range<usize>, across: &Range<usize>) -> Range<usize> {
        while !range.is_empty() && self.is_noise(range.start, across) {
            range.start += 1;
        }
        while !range.is_empty() && self.is_noise(range.end - 1, across) {
            range.end -= 1;
        }
        range
    }
}

/// The usual size of what `lines` gives for each cell.
fn sizes(cells: &[Polygon], count: usize, axis: usize, lines: impl Fn(usize) -> Range<usize>) -> Vec<Option<f64>> {
    let mut found: Vec<Vec<f64>> = vec![Vec::new(); count];
    for (i, cell) in cells.iter().enumerate() {
        let least = cell.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
        let most = cell.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max);
        let covered = lines(i);
        let size = (f64::from(most) - f64::from(least)) / covered.len().max(1) as f64;
        if size > 0.0 {
            covered.for_each(|k| found[k].push(size));
        }
    }
    found.iter().map(|sizes| (!sizes.is_empty()).then(|| pyext::median(sizes))).collect()
}

pub fn write(places: &[Place], texts: &[String], cells: &[Polygon]) -> String {
    let rows = places.iter().map(|p| p.last_row + 1).max().unwrap_or(0);
    // A cell without columns ends before its first one.
    let end = |p: &Place| p.last_column.map_or(p.first_column, |c| c + 1);
    let columns = places.iter().map(end).max().unwrap_or(0);
    let mut grid: Vec<Vec<Option<usize>>> = vec![vec![None; columns]; rows];
    for (i, place) in places.iter().enumerate() {
        place.rows().for_each(|row| grid[row][place.columns()].fill(Some(i)));
    }
    let is_empty: Vec<bool> = texts.iter().map(|text| strip(text).is_empty()).collect();
    let row_range = |i: usize| places[i].first_row..places[i].last_row + 1;
    let across = Edges { grid: &grid, is_empty: &is_empty, sizes: sizes(cells, rows, 1, row_range), is_row: true };
    let widths = sizes(cells, columns, 0, |i| places[i].columns());
    let down = Edges { grid: &grid, is_empty: &is_empty, sizes: widths, is_row: false };
    let rows = across.trim(0..rows, &(0..columns));
    let columns = down.trim(0..columns, &rows);

    let mut out = "<html><body><table>".to_owned();
    if !rows.is_empty() && !columns.is_empty() {
        for row in rows.clone() {
            out += "<tr>";
            for column in columns.clone() {
                let Some(i) = grid[row][column] else {
                    out += "<td></td>";
                    continue;
                };
                let place = &places[i];
                let (top, left) = (place.first_row.max(rows.start), place.first_column.max(columns.start));
                if (row, column) != (top, left) {
                    continue;
                }
                out += "<td";
                let down = (place.last_row + 1).min(rows.end) - top;
                let across = place.columns().end.min(columns.end) - left;
                for (name, n) in [("rowspan", down), ("colspan", across)] {
                    if n > 1 {
                        out += &format!(" {name}={n}");
                    }
                }
                out += &format!(">{}</td>", texts[i]);
            }
            out += "</tr>";
        }
    }
    out + "</table></body></html>"
}

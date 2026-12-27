//! Finds which rows and columns each cell covers: the port of
//! `unet_table/table_recover.py`.

use std::ops::RangeInclusive;

use vision::shapes::distance;

use super::Polygon;

/// The first and last row and column of a cell. `last_column` may be before
/// the first one, for cells that find no place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place {
    pub first_row: usize,
    pub last_row: usize,
    pub first_column: usize,
    pub last_column: Option<usize>,
}

impl Place {
    pub fn is_single(&self) -> bool {
        self.first_row == self.last_row && self.last_column == Some(self.first_column)
    }

    pub fn rows(&self) -> RangeInclusive<usize> {
        self.first_row..=self.last_row
    }

    pub fn columns(&self) -> std::ops::Range<usize> {
        self.first_column..self.last_column.map_or(0, |c| c + 1).max(self.first_column)
    }
}

/// Lengths of rows or columns are this near to the length of a cell.
const NEAR: f32 = 10.0;

/// The left edges of the columns, and the widths of the columns.
fn columns(rows: &[Vec<usize>], cells: &[Polygon]) -> (Vec<f32>, Vec<f32>) {
    const NEAR: f32 = 15.0;
    let longest = rows.iter().reduce(|best, row| if row.len() > best.len() { row } else { best });
    let longest = longest.expect("there are cells");
    let mut edges: Vec<f32> = longest.iter().map(|i| cells[*i][0][0]).collect();
    let mut least = edges[0];
    let mut most = cells[longest[longest.len() - 1]][2][0];
    let mut add = |x: f32, is_start: bool| {
        for i in 0..edges.len() {
            let edge = edges[i];
            if x - NEAR <= edge && edge <= x + NEAR {
                return;
            }
            if x < least {
                edges.insert(0, x);
                least = x;
                return;
            }
            if x > most {
                if is_start {
                    edges.push(x);
                }
                most = x;
                return;
            }
            if x < edge {
                edges.insert(i, x);
                return;
            }
        }
    };
    for i in rows.iter().flatten() {
        add(cells[*i][0][0], true);
        add(cells[*i][2][0], false);
    }
    let mut widths: Vec<f32> = edges.windows(2).map(|pair| pair[1] - pair[0]).collect();
    widths.push(most - edges[edges.len() - 1]);
    (edges, widths)
}

/// How many of the lengths from the first one on are as long as a cell.
fn span(lengths: &[f32], long: f32) -> usize {
    let mut before = 0.0;
    for (i, length) in lengths.iter().enumerate() {
        // The last length is in single precision in Python, the others are
        // not, and so is the sum.
        let is_last = i + 1 == lengths.len();
        let sum = if is_last { f64::from(before as f32 + length) } else { before + f64::from(*length) };
        let all = sum as f32;
        if i == 0 && all > long || (all - long).abs() <= NEAR {
            return i + 1;
        }
        if all > long {
            let without = if is_last { all - length } else { (sum - f64::from(*length)) as f32 };
            return if (all - long).abs() < (without - long).abs() { i + 1 } else { i };
        }
        before = sum;
    }
    lengths.len()
}

/// The places of cells that are in reading order.
pub fn places(cells: &[Polygon]) -> Vec<Place> {
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for (i, cell) in cells.iter().enumerate() {
        if i == 0 || (cell[0][1] - cells[i - 1][0][1]).abs() > NEAR {
            rows.push(Vec::new());
        }
        rows.last_mut().expect("there is a row").push(i);
    }
    let (edges, widths) = columns(&rows, cells);
    let tops: Vec<f32> = rows.iter().map(|row| cells[row[0]][0][1]).collect();
    let mut heights: Vec<f32> = tops.windows(2).map(|pair| pair[1] - pair[0]).collect();
    let last = rows[rows.len() - 1].iter().map(|i| distance(cells[*i][3], cells[*i][0]));
    heights.push(last.fold(f32::NEG_INFINITY, f32::max));

    let mut out = Vec::new();
    for (row, members) in rows.iter().enumerate() {
        let mut used = 0;
        for i in members {
            let cell = &cells[*i];
            let away = |edge: &f32| (edge - cell[0][0]).abs();
            let nearest =
                (1..edges.len()).fold(0, |best, c| if away(&edges[c]) < away(&edges[best]) { c } else { best });
            let first = nearest.max(used);
            let across = widths.get(first..).map_or(0, |widths| span(widths, distance(cell[1], cell[0])));
            // Python counts back for cells after the last column.
            used = (used + across).saturating_sub(first.saturating_sub(widths.len()));
            let down = span(&heights[row..], distance(cell[3], cell[0]));
            out.push(Place {
                first_row: row,
                last_row: row + down - 1,
                first_column: first,
                last_column: (first + across).checked_sub(1).filter(|last| *last >= first),
            });
        }
    }
    out
}

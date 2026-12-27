//! Cells of the grid and the text in them: the port of `lynxtsr/grid.py`.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use imgops::{Image, Rgb};

use super::decode::{Join, MOVE_POOR, MOVE_WIDTH, is_drawn};
use super::{Cell, Span};
use crate::Word;
use crate::pixels::{bisect_right, round};

/// The number of the cell at each place of the grid.
pub fn owners(cells: &[Cell], rows: usize, columns: usize) -> Image<usize> {
    let mut out = Image::new(columns, rows, usize::MAX);
    for (i, cell) in cells.iter().enumerate() {
        for r in cell.rows.clone() {
            out.row_mut(r)[cell.columns.clone()].fill(i);
        }
    }
    out
}

pub fn build(joins: &Image<Join>, rows: &[f64], columns: &[f64], words: &[Arc<Word>]) -> Vec<Cell> {
    let (nr, nc) = (joins.h, joins.w);
    let mut is_used = Image::new(nc, nr, false);
    let mut cells: Vec<Cell> = Vec::new();
    let mut add = |is_used: &mut Image<bool>, (r, r1): (usize, usize), (c, c1): (usize, usize)| {
        (r..r1).for_each(|r| is_used.row_mut(r)[c..c1].fill(true));
        let bbox = [columns[c], rows[r], columns[c1], rows[r1]];
        cells.push(Cell { rows: r..r1, columns: c..c1, bbox, spans: vec![] });
    };
    for (r, c) in (0..nr * nc).map(|i| (i / nc, i % nc)) {
        if joins.row(r)[c] != Join::None || is_used.row(r)[c] {
            continue;
        }
        let goes_on = |x: &usize| joins.row(r)[*x] == Join::Left && !is_used.row(r)[*x];
        let c1 = c + 1 + (c + 1..nc).take_while(goes_on).count();
        let goes_down = |y: &usize| {
            joins.row(*y)[c] == Join::Up
                && !is_used.row(*y)[c..c1].contains(&true)
                && !joins.row(*y)[c..c1].contains(&Join::None)
        };
        let r1 = r + 1 + (r + 1..nr).take_while(goes_down).count();
        add(&mut is_used, (r, r1), (c, c1));
    }
    for (r, c) in (0..nr * nc).map(|i| (i / nc, i % nc)) {
        if !is_used.row(r)[c] {
            add(&mut is_used, (r, r + 1), (c, c + 1));
        }
    }
    let owners = owners(&cells, nr, nc);
    for word in words {
        let bbox = word.bbox();
        let r = bisect_right(&rows[1..nr], (bbox[1] + bbox[3]) / 2.0);
        let c = bisect_right(&columns[1..nc], (bbox[0] + bbox[2]) / 2.0);
        cells[owners.row(r)[c]].spans.push(Span { bbox, word: word.clone(), text: None });
    }
    cells
}

/// Moves the edges of columns that go through words, or that leave a column
/// empty, to the only gap that several rows share.
pub fn align(
    image: &Rgb,
    cells: &mut [Cell],
    rows: &[f64],
    columns: &[f64],
    owners: &Image<usize>,
) -> Option<Vec<f64>> {
    if columns.len() <= 2 || rows.len() <= 2 {
        return None;
    }
    let spans: Vec<Span> = cells.iter().flat_map(|c| c.spans.iter().cloned()).collect();
    if spans.len() < 4 || !spans.iter().all(Span::is_text) {
        return None;
    }
    let left: Vec<f64> = spans.iter().map(|s| s.bbox[0]).collect();
    let right: Vec<f64> = spans.iter().map(|s| s.bbox[2]).collect();
    let height = pyext::median(&spans.iter().map(|s| s.bbox[3] - s.bbox[1]).collect::<Vec<_>>());
    if height <= 0.0 {
        return None;
    }
    let row_edges = &rows[1..rows.len() - 1];
    let row: Vec<usize> = spans.iter().map(|s| bisect_right(row_edges, (s.bbox[1] + s.bbox[3]) / 2.0)).collect();
    let center: Vec<f64> = left.iter().zip(&right).map(|(l, r)| (l + r) / 2.0).collect();
    let rows_of = |words: &mut dyn Iterator<Item = usize>| -> HashSet<usize> { words.map(|i| row[i]).collect() };

    let mut moved = columns.to_vec();
    for i in 1..columns.len() - 1 {
        let edge = columns[i];
        let is_active = |w: &usize| {
            owners.row(row[*w])[i - 1] != owners.row(row[*w])[i]
                && center[*w] >= columns[i - 1]
                && center[*w] < columns[i + 1]
        };
        let active: Vec<usize> = (0..spans.len()).filter(is_active).collect();
        if active.len() < 4 {
            continue;
        }
        let before = active.iter().filter(|w| center[**w] < edge).count();
        let is_empty = before == 0 || before == active.len();
        let is_cut = |w: &usize| left[*w] + 0.3 * height < edge && right[*w] - 0.3 * height > edge;
        if !is_empty && rows_of(&mut active.iter().copied().filter(is_cut)).len() < 2 {
            continue;
        }
        if is_drawn(image, round(edge)) {
            continue;
        }
        let order = pyext::argsort(&active.iter().map(|w| left[*w]).collect::<Vec<_>>());
        let mut gaps: Vec<(f64, usize)> = Vec::new();
        let mut end = f64::NEG_INFINITY;
        for pair in order.windows(2) {
            end = end.max(right[active[pair[0]]]);
            let start = left[active[pair[1]]];
            if start - end >= MOVE_WIDTH * height && (end > edge || start < edge) {
                let middle = (end + start) / 2.0;
                let before = rows_of(&mut active.iter().copied().filter(|w| center[*w] < middle));
                let after = rows_of(&mut active.iter().copied().filter(|w| center[*w] >= middle));
                let support = before.intersection(&after).count();
                if support >= 2 {
                    gaps.push((middle, support));
                }
            }
        }
        if let [(middle, support)] = gaps[..] {
            if is_empty && support as f64 <= MOVE_POOR * rows_of(&mut active.iter().copied()).len() as f64 {
                return None;
            }
            moved[i] = middle;
        }
    }
    if moved == columns || moved.windows(2).any(|e| e[1] <= e[0]) {
        return None;
    }
    let owner = |edges: &[f64], w: usize| owners.row(row[w])[bisect_right(&edges[1..edges.len() - 1], center[w])];
    // Words of different cells must not come into one.
    let mut sources: HashMap<usize, usize> = HashMap::new();
    for w in 0..spans.len() {
        let from = owner(columns, w);
        if *sources.entry(owner(&moved, w)).or_insert(from) != from {
            return None;
        }
    }
    for cell in cells.iter_mut() {
        cell.bbox[0] = moved[cell.columns.start];
        cell.bbox[2] = moved[cell.columns.end];
        cell.spans.clear();
    }
    for (w, span) in spans.into_iter().enumerate() {
        cells[owner(&moved, w)].spans.push(span);
    }
    Some(moved)
}

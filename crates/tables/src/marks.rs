//! Repairs ticks, crosses and dashes in cells: the port of
//! `model/table/rec/cell_symbols.py`.

use std::collections::HashSet;

use pyext::is_decimal;

use crate::BBox;
use crate::pixels::{Gray, count, round};

/// A cell that is not merged with others.
pub struct Cell {
    pub row: usize,
    pub column: usize,
    pub text: String,
    pub bbox: BBox,
}

const TICK: &str = "√";
const CROSS: &str = "×";
/// What a dash may have been read as.
const DASHES: [&str; 5] = ["", "一", "-", "–", "—"];

/// Whether there is one short dash in a cell and nothing else.
fn has_dash(image: &Gray, bbox: &BBox, height: f64) -> bool {
    let [x0, y0, x1, y1] = bbox.map(round);
    let within = |v: i64, most: usize| v.clamp(0, most as i64) as usize;
    let (left, top) = (within(x0 + 2, image.w), within(y0 + 2, image.h));
    let (right, bottom) = (within(x1 - 2, image.w), within(y1 - 2, image.h));
    if right < left + 6 || bottom < top + 6 {
        return false;
    }
    let crop = image.crop(left, top, right, bottom);
    let (low, high) = (crop.data.iter().min().unwrap_or(&0), crop.data.iter().max().unwrap_or(&0));
    if high - low < 60 {
        return false;
    }
    let mut sorted = crop.data.clone();
    sorted.sort_unstable();
    let n = sorted.len();
    let middle = (f64::from(sorted[(n - 1) / 2]) + f64::from(sorted[n / 2])) / 2.0;
    let ink: Vec<bool> = crop.data.iter().map(|v| f64::from(*v) < middle - 60.0).collect();
    let rows: Vec<usize> = (0..crop.h).filter(|y| ink[y * crop.w..(y + 1) * crop.w].contains(&true)).collect();
    let columns: Vec<usize> = (0..crop.w).filter(|x| (0..crop.h).any(|y| ink[y * crop.w + x])).collect();
    let (Some(first_row), Some(last_row)) = (rows.first(), rows.last()) else { return false };
    let (first, last) = (columns[0], columns[columns.len() - 1]);
    if *first_row == 0 || *last_row == crop.h - 1 || first == 0 || last == crop.w - 1 {
        return false;
    }
    let (w, h) = (last - first + 1, last_row - first_row + 1);
    if columns.len() != w || rows.len() != h {
        return false;
    }
    let (fw, fh) = (w as f64, h as f64);
    let is_flat = 0.15 * height <= fw && fw <= 1.1 * height && 2 * h <= w && fh <= 0.25 * height;
    is_flat && count(&ink) as f64 >= (0.55 * fw * fh).max(5.0)
}

/// New texts for some of the cells, by their number.
pub fn repair(image: &Gray, cells: &[(usize, Cell)], text_height: Option<f64>) -> Vec<(usize, &'static str)> {
    let count = |text: &str| cells.iter().filter(|(_, c)| c.text == text).count();
    let visible = cells.len() - count("");
    let places = |used: &[&Cell]| -> (HashSet<usize>, HashSet<usize>) {
        (used.iter().map(|c| c.row).collect(), used.iter().map(|c| c.column).collect())
    };
    let (ticks, crosses) = (count(TICK), count(CROSS));
    if ticks >= 2 && crosses >= 2 && 3 * (ticks + crosses) >= visible {
        let marks: Vec<&Cell> = cells.iter().map(|(_, c)| c).filter(|c| c.text == TICK || c.text == CROSS).collect();
        let (rows, columns) = places(&marks);
        let fixed = cells.iter().filter(|(_, c)| rows.contains(&c.row) && columns.contains(&c.column));
        return fixed
            .filter_map(|(i, c)| match c.text.as_str() {
                "V" | "レ" => Some((*i, TICK)),
                "X" => Some((*i, CROSS)),
                _ => None,
            })
            .collect();
    }
    let candidates: usize = DASHES.iter().map(|d| count(d)).sum();
    let Some(height) = text_height.filter(|h| *h != 0.0) else { return vec![] };
    if candidates < 2 || candidates == count("-") {
        return vec![];
    }
    let is_number = |c: &&Cell| {
        let text = c.text.trim_start_matches([' ', '+', '-', '−', '(', '（']);
        text.chars().next().is_some_and(is_decimal)
    };
    let numbers: Vec<&Cell> = cells.iter().map(|(_, c)| c).filter(is_number).collect();
    if numbers.len() < 5 || 3 * numbers.len() < visible {
        return vec![];
    }
    let (rows, columns) = places(&numbers);
    let is_dash = |c: &Cell| {
        DASHES.contains(&c.text.as_str())
            && rows.contains(&c.row)
            && columns.contains(&c.column)
            && has_dash(image, &c.bbox, height)
    };
    let dashes: Vec<&(usize, Cell)> = cells.iter().filter(|(_, c)| is_dash(c)).collect();
    if dashes.len() < 2 {
        return vec![];
    }
    dashes.into_iter().filter(|(_, c)| c.text != "-").map(|(i, _)| (*i, "-")).collect()
}

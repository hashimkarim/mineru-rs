//! Where a sheet has something, and which cells are merged.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use docvortex_core::spreadsheet_regions::ConnectedRegion;

use super::{Area, Place, Sheet};

const ROWS: i64 = 1_048_576;
const COLUMNS: i64 = 16_384;
/// How far merged cells may go beyond what a sheet has before they are cut.
const OVERHANG: i64 = 64;

/// The rows and columns that a sheet uses.
pub struct Bounds {
    pub top: i64,
    pub bottom: i64,
    pub left: i64,
    pub right: i64,
}

/// The columns with something in each row, and the merged cells.
pub struct Contents {
    pub rows: BTreeMap<i64, Vec<i64>>,
    /// The merged cells as far as they are of use.
    pub merged: Vec<Area>,
    last_column: i64,
    first_column: i64,
    /// The first column, last row and last column of merged cells by their
    /// first row, before they were cut.
    whole: BTreeMap<i64, Vec<[i64; 3]>>,
    /// Merged cells that are cut less, for regions that others make longer.
    longer: Option<Merged>,
}

impl Contents {
    pub fn new(sheet: &Sheet) -> Self {
        let places = sheet.cells.keys().chain(sheet.media.keys()).chain(sheet.formulas.keys());
        let places: BTreeSet<Place> =
            places.copied().filter(|(y, x)| (0..ROWS).contains(y) && (0..COLUMNS).contains(x)).collect();
        let mut rows: BTreeMap<i64, Vec<i64>> = BTreeMap::new();
        for (row, column) in &places {
            rows.entry(*row).or_default().push(*column);
        }
        let mut out = Self {
            rows,
            merged: Vec::new(),
            first_column: places.iter().map(|place| place.1).min().unwrap_or(0),
            last_column: places.iter().map(|place| place.1).max().unwrap_or(0),
            whole: BTreeMap::new(),
            longer: None,
        };
        out.merge(&sheet.merged);
        out
    }

    fn first_row(&self) -> i64 {
        self.rows.first_key_value().map_or(0, |(row, _)| *row)
    }

    fn last_row(&self) -> i64 {
        self.rows.last_key_value().map_or(0, |(row, _)| *row)
    }

    fn within(&self, [top, bottom, left, right]: Area) -> impl Iterator<Item = Place> {
        self.rows.range(top..=bottom.max(top)).flat_map(move |(row, columns)| {
            let from = columns.partition_point(|column| *column < left);
            columns[from..].iter().take_while(move |column| **column <= right).map(|column| (*row, *column))
        })
    }

    fn merge(&mut self, areas: &[Area]) {
        if areas.is_empty() || self.rows.is_empty() {
            return;
        }
        let [min_row, max_row] = [self.first_row(), self.last_row()];
        let [min_column, max_column] = [self.first_column, self.last_column];
        let is_outside = |&[top, bottom, left, right]: &Area| {
            bottom < min_row || top > max_row || right < min_column || left > max_column
        };
        let [mut reach_row, mut reach_column] = [max_row, max_column];
        for area @ &[_, bottom, _, right] in areas {
            if is_outside(area) {
                continue;
            }
            if bottom - max_row < OVERHANG {
                reach_row = reach_row.max(bottom);
            }
            if right - max_column < OVERHANG {
                reach_column = reach_column.max(right);
            }
        }
        let [mut cuts_rows, mut cuts_columns] = [false; 2];
        for area @ &[mut top, mut bottom, mut left, mut right] in areas {
            let is_near = min_row <= top && bottom <= reach_row && min_column <= left && right <= reach_column;
            if is_outside(area) && !is_near {
                continue;
            }
            if (top < min_row || left < min_column) && self.within(*area).next().is_none() {
                (top, left) = (top.max(min_row), left.max(min_column));
            }
            self.whole.entry(top).or_default().push([left, bottom, right]);
            if bottom - max_row >= OVERHANG {
                cuts_rows = true;
                bottom = max_row;
            }
            if right - max_column >= OVERHANG {
                cuts_columns = true;
                right = max_column;
            }
            self.merged.push([top, bottom, left, right]);
        }
        self.whole.values_mut().for_each(|areas| areas.sort_unstable());
        let last_row = self.merged.iter().map(|area| area[1]).fold(max_row, i64::max);
        let last_column = self.merged.iter().map(|area| area[3]).fold(max_column, i64::max);
        if cuts_rows && last_row > max_row || cuts_columns && last_column > max_column {
            let whole = self.whole.iter().flat_map(|(top, areas)| areas.iter().map(move |area| (*top, *area)));
            self.longer = Some(Merged::new(
                whole.map(|(top, [left, bottom, right])| [top, bottom.min(last_row), left, right.min(last_column)]),
            ));
        }
    }

    pub fn bounds(&self) -> Bounds {
        let mut out =
            Bounds { top: self.first_row(), bottom: self.last_row(), left: self.first_column, right: self.last_column };
        for &[top, bottom, left, right] in &self.merged {
            out.top = out.top.min(top);
            out.bottom = out.bottom.max(bottom);
            out.left = out.left.min(left);
            out.right = out.right.max(right);
        }
        out
    }

    /// The merged cells for a region that goes beyond the last cell with a
    /// value, if some of them are cut there.
    pub fn merged_until(&self, bottom: i64, right: i64) -> Option<&Merged> {
        self.longer.as_ref().filter(|_| bottom > self.last_row() || right > self.last_column)
    }

    /// How far merged cells make a region longer than its content: `edge`,
    /// unless some of them are far too long.
    fn tail(&self, region: &ConnectedRegion, content: i64, is_down: bool) -> i64 {
        let edge = if is_down { region.row_end } else { region.col_end };
        let cut = content + OVERHANG;
        let mut is_long = edge >= cut;
        let mut end = content;
        for areas in self.whole.range(region.row_start..=region.row_end).map(|(_, areas)| areas) {
            let from = areas.partition_point(|area| area[0] < region.col_start);
            for &[_, bottom, right] in areas[from..].iter().take_while(|area| area[0] <= region.col_end) {
                let last = if is_down { bottom } else { right };
                if last >= cut {
                    is_long = true;
                } else {
                    end = end.max(last);
                }
            }
        }
        if is_long { edge.min(end) } else { edge }
    }

    /// The last row and column of a region, without those that only merged
    /// cells next to its content reach.
    pub fn end_of(&self, region: &ConnectedRegion, merged: &Merged) -> [i64; 2] {
        let [mut bottom, mut right] = [region.row_end, region.col_end];
        let (mut rows, mut columns) = (BTreeSet::new(), BTreeSet::new());
        for (row, column) in self.within([region.row_start, bottom, region.col_start, right]) {
            rows.insert(row);
            columns.insert(column);
        }
        let (Some(&last_row), Some(&last_column)) = (rows.last(), columns.last()) else { return [bottom, right] };
        let merged = self.merged_until(bottom, right).unwrap_or(merged);
        if right > last_column {
            let covers = |column: &i64| rows.iter().all(|row| merged.contains(*row, *column));
            let last = self.tail(region, last_column, false);
            right = (last_column + 1..=last).rev().find(covers).unwrap_or(last_column);
        }
        if bottom > last_row {
            let covers = |row: &i64| columns.iter().all(|column| merged.contains(*row, *column));
            let last = self.tail(region, last_row, true);
            bottom = (last_row + 1..=last).rev().find(covers).unwrap_or(last_row);
        }
        [bottom, right]
    }
}

/// Merged cells by their rows.
#[derive(Default)]
pub struct Merged {
    /// The first and last columns.
    all: HashMap<i64, Vec<[i64; 2]>>,
    /// The same without the cells that show the content.
    hidden: HashMap<i64, Vec<[i64; 2]>>,
    spans: HashMap<Place, [i64; 2]>,
}

fn contains(rows: &HashMap<i64, Vec<[i64; 2]>>, row: i64, column: i64) -> bool {
    let areas = rows.get(&row).into_iter().flatten().take_while(|area| area[0] <= column);
    areas.into_iter().any(|area| column <= area[1])
}

impl Merged {
    pub fn new(areas: impl Iterator<Item = Area>) -> Self {
        let mut out = Self::default();
        for [top, bottom, left, right] in areas {
            out.spans.insert((top, left), [bottom - top + 1, right - left + 1]);
            for row in top..=bottom {
                out.all.entry(row).or_default().push([left, right]);
                let first = if row == top { left + 1 } else { left };
                if first <= right {
                    out.hidden.entry(row).or_default().push([first, right]);
                }
            }
        }
        out.all.values_mut().chain(out.hidden.values_mut()).for_each(|areas| areas.sort_unstable());
        out
    }

    fn contains(&self, row: i64, column: i64) -> bool {
        contains(&self.all, row, column)
    }

    pub fn is_hidden(&self, row: i64, column: i64) -> bool {
        contains(&self.hidden, row, column)
    }

    pub fn span(&self, row: i64, column: i64) -> [i64; 2] {
        self.spans.get(&(row, column)).copied().unwrap_or([1, 1])
    }

    /// The first row and column, and how many there are of each.
    pub fn spans(&self) -> impl Iterator<Item = (i64, i64, i64, i64)> {
        self.spans.iter().map(|((row, column), [rows, columns])| (*row, *column, *rows, *columns))
    }

    /// The merged cells row by row, up to a last row and column.
    pub fn rectangles(&self, last_row: i64, last_column: i64) -> Vec<Area> {
        let rows = self.all.iter().filter(|(row, _)| (0..=last_row).contains(*row));
        let areas = rows.flat_map(|(row, areas)| areas.iter().map(move |area| (*row, *area)));
        let areas = areas.filter(|(_, [left, right])| *left <= last_column && *right >= 0);
        areas.map(|(row, [left, right])| [row, row, left.max(0), right.min(last_column)]).collect()
    }
}

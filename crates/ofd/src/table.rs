//! Tables from the lines around their cells: the port of `table.py`.

use std::collections::HashMap;

use docvortex_core::ofd_tables::{self, Budget};

use crate::geometry::{BBox, area, center, common};
use crate::image::Image;
use crate::lines::{html, merge_pieces};
use crate::path::AxisLine;
use crate::text::Line;
use crate::{Error, Result, limit};

/// How far a line may be from where it should be.
const SLACK: f64 = 0.6;
/// How far lines that touch may be apart.
const GAP: f64 = 0.8;
const MAX_CELLS: usize = 10_000;
const MAX_LINES: usize = 2000;
const MAX_CHECKS: i64 = 2_000_000;

/// How many comparisons there were in a file.
#[derive(Default)]
pub struct Checks(i64);

pub struct Table {
    pub bbox: BBox,
    pub html: String,
    pub order: usize,
    /// The lines and pictures that are in it.
    pub lines: Vec<usize>,
    pub images: Vec<usize>,
}

/// First row and column, and those after the last.
type Cell = [usize; 4];

struct Grid {
    xs: Vec<f64>,
    ys: Vec<f64>,
    cells: Vec<Cell>,
}

fn place(line: &AxisLine) -> f64 {
    let [x, y] = center(line.bbox);
    if line.is_level { y } else { x }
}

fn interval(line: &AxisLine) -> [f64; 2] {
    let [x0, y0, x1, y1] = line.bbox;
    if line.is_level { [x0, x1] } else { [y0, y1] }
}

fn mean(values: &[f64]) -> f64 {
    pyext::pysum(values.iter().copied()) / values.len() as f64
}

fn order(a: [f64; 2], b: [f64; 2]) -> std::cmp::Ordering {
    a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1]))
}

/// The lines with those joined that are one.
fn normalized(lines: &[AxisLine]) -> Vec<AxisLine> {
    let mut sorted: Vec<&AxisLine> = lines.iter().collect();
    sorted.sort_by(|a, b| {
        let places = place(a).total_cmp(&place(b));
        b.is_level.cmp(&a.is_level).then(places).then(order(interval(a), interval(b)))
    });
    let is_near = |a: &AxisLine, b: &AxisLine| a.is_level == b.is_level && (place(a) - place(b)).abs() <= SLACK;
    let mut tracks: Vec<Vec<&AxisLine>> = Vec::new();
    for line in sorted {
        match tracks.last_mut().filter(|track| is_near(line, track[0])) {
            Some(track) => track.push(line),
            None => tracks.push(vec![line]),
        }
    }
    let mut out = Vec::new();
    for track in tracks {
        let at = mean(&track.iter().map(|line| place(line)).collect::<Vec<_>>());
        let mut parts: Vec<[f64; 2]> = track.iter().map(|line| interval(line)).collect();
        parts.sort_by(|a, b| order(*a, *b));
        let mut merged: Vec<[f64; 2]> = Vec::new();
        for [start, end] in parts {
            match merged.last_mut().filter(|last| start <= last[1] + GAP) {
                Some(last) => last[1] = last[1].max(end),
                None => merged.push([start, end]),
            }
        }
        let width = track.iter().map(|line| line.width).fold(f64::MIN, f64::max);
        let order = track.iter().map(|line| line.order).min().unwrap_or(0);
        let is_level = track[0].is_level;
        let (low, high) = (at - width / 2.0, at + width / 2.0);
        out.extend(merged.into_iter().map(|[start, end]| {
            let bbox = if is_level { [start, low, end, high] } else { [low, start, high, end] };
            AxisLine { bbox, is_level, width, order }
        }));
    }
    out
}

fn native(line: &AxisLine) -> ofd_tables::AxisLine {
    let [start, end] = interval(line);
    ofd_tables::AxisLine { horizontal: line.is_level, coordinate: place(line), start, end }
}

/// Values without those close to the one before.
fn clusters(mut values: Vec<f64>) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    values.chunk_by(|a, b| b - a <= SLACK).map(mean).collect()
}

/// Whether lines cover a side from its start to its end.
fn covers<'a>(lines: impl Iterator<Item = &'a AxisLine>, start: f64, end: f64) -> bool {
    let mut parts: Vec<[f64; 2]> = lines.map(interval).collect();
    parts.sort_by(|a, b| order(*a, *b));
    let mut at = start;
    for [left, right] in parts {
        if right < at - GAP {
            continue;
        }
        if left > at + GAP {
            return false;
        }
        at = at.max(right);
        if at >= end - GAP {
            return true;
        }
    }
    at >= end - GAP
}

/// Where the rows and columns of a frame with lines in it begin and end.
fn axes(lines: &[&AxisLine]) -> Option<[Vec<f64>; 2]> {
    let of = |is_level: bool| lines.iter().copied().filter(move |line| line.is_level == is_level);
    if of(true).count() < 2 || of(false).count() < 2 {
        return None;
    }
    let (xs, ys) = (clusters(of(false).map(place).collect()), clusters(of(true).map(place).collect()));
    if xs.len() < 2 || ys.len() < 2 || (xs.len() - 1) * (ys.len() - 1) > MAX_CELLS {
        return None;
    }
    let is_side = |is_level: bool, at: f64, along: &[f64]| {
        let lines = of(is_level).filter(|line| (place(line) - at).abs() <= SLACK);
        covers(lines, along[0], along[along.len() - 1])
    };
    let is_framed = is_side(true, ys[0], &xs)
        && is_side(true, ys[ys.len() - 1], &xs)
        && is_side(false, xs[0], &ys)
        && is_side(false, xs[xs.len() - 1], &ys);
    is_framed.then_some([xs, ys])
}

impl Checks {
    fn finish<T>(&mut self, outcome: std::result::Result<ofd_tables::Outcome<T>, String>) -> Result<Option<T>> {
        let outcome = outcome.map_err(Error::Unusable)?;
        self.0 = outcome.budget_count;
        if outcome.exceeded { limit("max_table_intersection_checks") } else { Ok(outcome.value) }
    }

    fn budget(&self) -> Budget {
        Budget { count: self.0, limit: MAX_CHECKS }
    }
}

/// The first part that a value is in.
fn part_of(values: &[f64], at: f64) -> Option<usize> {
    values.windows(2).position(|pair| pair[0] - SLACK <= at && at <= pair[1] + SLACK)
}

impl Grid {
    fn bbox(&self) -> BBox {
        let (xs, ys) = (&self.xs, &self.ys);
        [xs[0], ys[0], xs[xs.len() - 1], ys[ys.len() - 1]]
    }

    /// The lines of each cell with text, by its first row and column.
    fn lines(&self, contained: &[&Line]) -> HashMap<[usize; 2], Vec<Line>> {
        let mut out: HashMap<[usize; 2], Vec<Line>> = HashMap::new();
        for line in contained {
            let [x, y] = center(line.bbox);
            let (Some(row), Some(column)) = (part_of(&self.ys, y), part_of(&self.xs, x)) else { continue };
            let is_in = |cell: &&Cell| (cell[0]..cell[2]).contains(&row) && (cell[1]..cell[3]).contains(&column);
            if let Some([row, column, ..]) = self.cells.iter().find(is_in) {
                out.entry([*row, *column]).or_default().push((*line).clone());
            }
        }
        out.values_mut().for_each(|lines| *lines = merge_pieces(lines));
        out
    }

    /// The only cell that a picture fits in.
    fn cell_of(&self, image: &Image) -> Option<[usize; 2]> {
        image.picture.as_ref()?;
        let [x0, y0, x1, y1] = image.bbox;
        let mut fitting = self.cells.iter().filter(|[top, left, bottom, right]| {
            self.xs[*left] - SLACK <= x0
                && x1 <= self.xs[*right] + SLACK
                && self.ys[*top] - SLACK <= y0
                && y1 <= self.ys[*bottom] + SLACK
        });
        let cell = fitting.next()?;
        fitting.next().is_none().then_some([cell[0], cell[1]])
    }
}

/// The table as HTML, and the pictures in it.
fn write(grid: &Grid, lines: &HashMap<[usize; 2], Vec<Line>>, images: &[Image]) -> (String, Vec<usize>) {
    let mut cells: HashMap<[usize; 2], Vec<(BBox, usize, String)>> = HashMap::new();
    for (cell, lines) in lines {
        let lines = lines.iter().filter(|line| !pyext::strip(&line.text).is_empty());
        cells.insert(*cell, lines.map(|line| (line.bbox, line.order, html(line))).collect());
    }
    let mut used = Vec::new();
    for (i, image) in images.iter().enumerate() {
        let (Some(cell), Some(picture)) = (grid.cell_of(image), &image.picture) else { continue };
        let width = pyext::round0((image.bbox[2] - image.bbox[0]) * 96.0 / 25.4).max(1.0);
        let text = format!("<img src=\"{}\" width=\"{width}\">", picture.uri());
        cells.entry(cell).or_default().push((image.bbox, image.order, text));
        used.push(i);
    }
    let mut out = String::from("<table>");
    for row in 0..grid.ys.len() - 1 {
        out += "<tr>";
        for [_, left, bottom, right] in grid.cells.iter().filter(|cell| cell[0] == row) {
            out += "<td";
            for (name, size) in [("rowspan", bottom - row), ("colspan", right - left)] {
                if size > 1 {
                    out += &format!(" {name}=\"{size}\"");
                }
            }
            let mut parts = cells.remove(&[row, *left]).unwrap_or_default();
            parts.sort_by(|a, b| order([a.0[1], a.0[0]], [b.0[1], b.0[0]]).then(a.1.cmp(&b.1)));
            let parts: Vec<String> = parts.into_iter().map(|(_, _, text)| text).collect();
            out += &format!(">{}</td>", parts.join("<br>"));
        }
        out += "</tr>";
    }
    (out + "</table>", used)
}

/// The tables of a page.
pub fn tables(axis_lines: &[AxisLine], lines: &[Line], images: &[Image], checks: &mut Checks) -> Result<Vec<Table>> {
    let axis_lines = normalized(axis_lines);
    if !(4..=MAX_LINES).contains(&axis_lines.len()) || lines.len() < 2 {
        return Ok(Vec::new());
    }
    let snapshot: Vec<_> = axis_lines.iter().map(native).collect();
    let mut found = Vec::new();
    for group in checks.finish(ofd_tables::components(&snapshot, checks.budget()))?.unwrap_or_default() {
        let group: Vec<&AxisLine> = group.into_iter().map(|i| &axis_lines[i]).collect();
        let Some([xs, ys]) = axes(&group) else { continue };
        let snapshot: Vec<_> = group.iter().map(|line| native(line)).collect();
        let cells = checks.finish(ofd_tables::logical_cells(&xs, &ys, &snapshot, checks.budget()))?;
        let Some(cells) = cells else { continue };
        let grid = Grid { xs, ys, cells };
        let bbox = grid.bbox();
        let is_in = |line: &Line| {
            let [x, y] = center(line.bbox);
            common(line.bbox, bbox).is_some() && bbox[0] <= x && x <= bbox[2] && bbox[1] <= y && y <= bbox[3]
        };
        let contained: Vec<usize> = (0..lines.len()).filter(|i| is_in(&lines[*i])).collect();
        if contained.len() >= 2 {
            let order = group.iter().map(|line| line.order).min().unwrap_or(0);
            found.push((grid, bbox, contained, order));
        }
    }
    found.sort_by(|(_, a, ..), (_, b, ..)| area(*b).total_cmp(&area(*a)).then(order([a[1], a[0]], [b[1], b[0]])));
    let mut out: Vec<Table> = Vec::new();
    for (grid, bbox, contained, order) in found {
        if out.iter().any(|other| common(bbox, other.bbox).is_some()) {
            continue;
        }
        let texts = grid.lines(&contained.iter().map(|i| &lines[*i]).collect::<Vec<_>>());
        if texts.values().map(Vec::len).sum::<usize>() >= 2 {
            let (html, images) = write(&grid, &texts, images);
            out.push(Table { bbox, html, order, lines: contained, images });
        }
    }
    out.sort_by(|a, b| order([a.bbox[1], a.bbox[0]], [b.bbox[1], b.bbox[0]]).then(a.order.cmp(&b.order)));
    Ok(out)
}

//! Tables whose cells are filled rectangles: the port of
//! `table_filled_grid.py`.

use pdfdoc::paths::PathInfo;
use pyext::re;

use super::{Annotation, Table};
use crate::geom::{self, BBox, Size};
use crate::graphics::strong::{has_inflated_cjk, is_ideograph};
use crate::model::{Kind, Line, Rule};
use crate::source::Source;

fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

fn is_rectangle(path: &PathInfo) -> bool {
    path.form_depth == 0 && path.filled && path.segments == 5
}

/// Groups of rectangles that lie side by side.
fn tiles(boxes: &[BBox], tolerance: f64) -> Vec<Vec<usize>> {
    let mut pending: Vec<usize> = (0..boxes.len()).collect();
    let mut output = Vec::new();
    let touches = |a: &BBox, b: &BBox| {
        let near = |i: usize| (a[i] - b[i + 2]).abs().min((a[i + 2] - b[i]).abs()) <= tolerance;
        near(0) && geom::overlap_y(a, b) >= 0.8 || near(1) && geom::overlap_x(a, b) >= 0.8
    };
    while !pending.is_empty() {
        let mut members = vec![pending.remove(0)];
        let mut at = 0;
        while at < members.len() {
            let own = &boxes[members[at]];
            let (near, rest): (Vec<usize>, Vec<usize>) = pending.iter().partition(|i| touches(own, &boxes[**i]));
            pending = rest;
            members.extend(near);
            at += 1;
        }
        output.push(members);
    }
    output
}

/// Tables of filled cells on pages of Chinese text with inflated boxes.
pub fn tiled(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let [width, height] = source.size;
    if !has_inflated_cjk(&source.chars) {
        return Vec::new();
    }
    let tolerance = (width.min(height) * 0.001).max(0.5);
    let is_cell = |p: &&PathInfo| {
        is_rectangle(p)
            && p.rectangles.len() == 1
            && geom::width(&p.bbox) >= 6.0 * tolerance
            && geom::height(&p.bbox) >= 4.0 * tolerance
            && geom::area(&p.bbox) < 0.65 * width * height
            && !excluded.iter().any(|b| geom::share_of_smaller(&p.bbox, b) >= 0.5)
    };
    let boxes: Vec<BBox> = source.paths.iter().filter(is_cell).map(|p| p.bbox).collect();
    let mut output = Vec::new();
    for members in tiles(&boxes, tolerance).iter().filter(|m| m.len() >= 6) {
        let bounds = hull(members.iter().map(|i| &boxes[*i]));
        output.extend(tiled_table(source, bounds, members.len(), tolerance));
    }
    output.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    separate_captions(source, &mut output, tolerance);
    output
}

fn tiled_table(source: &Source, mut bounds: BBox, count: usize, tolerance: f64) -> Option<Table> {
    let between = |v: f64, low: f64, high: f64| low + tolerance < v && v < high - tolerance;
    let is_column = |r: &&Rule| {
        !r.is_horizontal
            && between(geom::center_x(&r.bbox), bounds[0], bounds[2])
            && geom::overlap_y(&r.bbox, &bounds) >= 0.75
    };
    let is_row = |r: &&Rule| {
        r.is_horizontal
            && between(geom::center_y(&r.bbox), bounds[1], bounds[3])
            && geom::overlap_x(&r.bbox, &bounds) >= 0.8
    };
    let columns: Vec<&Rule> = source.rules.iter().filter(is_column).collect();
    if columns.is_empty() || source.rules.iter().filter(is_row).count() < 2 {
        return None;
    }
    let bottom = columns.iter().map(|r| r.bbox[3]).fold(f64::MIN, f64::max);
    if bottom > bounds[3] && bottom - bounds[3] <= 0.3 * geom::height(&bounds) {
        bounds[3] = bottom;
    }
    let mut members: Vec<&Line> = Vec::new();
    let mut above: Vec<(&Line, BBox)> = Vec::new();
    for line in source.lines() {
        let bbox = geom::hull(line.chars.iter().filter_map(|c| c.tight.as_ref())).unwrap_or(line.bbox);
        let (x, y) = (geom::center_x(&bbox), geom::center_y(&bbox));
        if !(bounds[0] - tolerance..=bounds[2] + tolerance).contains(&x) {
            continue;
        }
        let gap = bounds[1] - bbox[3];
        if (bounds[1]..=bounds[3] + tolerance).contains(&y) {
            members.push(line);
        } else if 0.0 < gap && gap <= 1.5 * geom::height(&bbox).max(tolerance) && pyext::len(&line.text) <= 16 {
            above.push((line, bbox));
        }
    }
    let mut grid = Vec::new();
    let tops = || above.iter().map(|(_, b)| b[1]);
    let top = tops().fold(f64::MAX, f64::min);
    let slack = (2.0 * tolerance).max(0.25 * geom::median(above.iter().map(|(_, b)| geom::height(b))));
    if above.len() >= 2 && tops().fold(f64::MIN, f64::max) - top <= slack {
        let body = bounds[1];
        bounds[1] = top;
        members.extend(above.iter().map(|(l, _)| *l));
        let half = tolerance / 2.0;
        grid.push(Rule { bbox: [bounds[0], top - half, bounds[2], top + half], width: tolerance, is_horizontal: true });
        let mut tracks: Vec<f64> = columns.iter().map(|r| geom::center_x(&r.bbox)).collect();
        tracks.extend([bounds[0], bounds[2]]);
        tracks.sort_by(f64::total_cmp);
        tracks.dedup();
        let vertical = |x: &f64| Rule { bbox: [x - half, top, x + half, body], width: tolerance, is_horizontal: false };
        grid.extend(tracks.iter().map(vertical));
        let around = geom::expand(&bounds, tolerance);
        let is_inside = |r: &&Rule| geom::contains(&around, geom::center_x(&r.bbox), geom::center_y(&r.bbox));
        grid.extend(source.rules.iter().filter(is_inside));
    }
    let mut table = Table::new(bounds, bounds, 0, (130 + count) as f64);
    table.core = Some(bounds);
    table.lines = members.iter().map(|l| l.source).collect();
    table.is_grid_authoritative = !grid.is_empty();
    table.grid = grid;
    Some(table)
}

/// The width of an ideograph on pages where their boxes are inflated.
pub fn inflated_em(source: &Source) -> Option<f64> {
    let widths = source.chars.iter().filter(|c| is_ideograph(&c.text)).map(|c| geom::width(&c.bbox));
    has_inflated_cjk(&source.chars).then(|| geom::median(widths))
}

/// Gives the caption between two tables to the second.
fn separate_captions(source: &Source, tables: &mut [Table], tolerance: f64) {
    if tables.len() < 2 {
        return;
    }
    let widths = source.chars.iter().filter(|c| is_ideograph(&c.text)).map(|c| geom::width(&c.bbox));
    let em = geom::median(widths);
    let lines = source.lines();
    for i in 1..tables.len() {
        let (before, after) = (tables[i - 1].bbox, tables[i].bbox);
        if !(0.0..=2.0 * em).contains(&(after[1] - before[3])) {
            continue;
        }
        let own: Vec<&&Line> = lines.iter().filter(|l| tables[i - 1].lines.contains(&l.source)).collect();
        let is_caption = |l: &&&&Line| {
            re!(r"^[\u4e00-\u9fff]{8,35}\Z").is_match(pyext::strip(&l.text))
                && (l.bbox[0] - before[0]).abs() <= em
                && geom::width(&l.bbox) < 0.6 * geom::width(&before)
                && before[3] - 2.0 * em <= l.bbox[1]
                && l.bbox[1] < after[1]
        };
        let lower = |a: &'_ &&Line, b: &'_ &&Line| b.bbox[1] > a.bbox[1];
        let found = own.iter().filter(is_caption).reduce(|a, b| if lower(a, b) { b } else { a });
        let Some(caption) = found.copied() else { continue };
        let above = own.iter().filter(|l| l.source != caption.source && l.bbox[1] < caption.bbox[1]);
        let Some(bottom) = geom::largest(above.map(|l| l.bbox[3])) else { continue };
        let bounds = [before[0], before[1], before[2], (bottom + tolerance).min(caption.bbox[1] - tolerance)];
        let table = &mut tables[i - 1];
        (table.bbox, table.local, table.core) = (bounds, bounds, Some(bounds));
        table.lines.remove(&caption.source);
        let lines = vec![(caption.source, caption.bbox)];
        tables[i].annotations.push(Annotation { kind: Kind::Caption, bbox: caption.bbox, lines });
    }
}

/// Tables of filled cells on a filled ground.
pub fn grids(paths: &[PathInfo], size: Size, excluded: &[BBox]) -> Vec<Table> {
    let page = size[0] * size[1];
    if page <= 0.0 {
        return Vec::new();
    }
    let boxes: Vec<BBox> =
        paths.iter().filter(|p| is_rectangle(p) && geom::area(&p.bbox) > 0.0).map(|p| p.bbox).collect();
    let mut found: Vec<(Table, (usize, f64, f64))> = Vec::new();
    for outer in &boxes {
        let (width, height, area) = (geom::width(outer), geom::height(outer), geom::area(outer));
        if !(0.005..=0.25).contains(&(area / page))
            || width < 0.12 * size[0]
            || height < 0.03 * size[1]
            || excluded.iter().any(|e| geom::share_of_smaller(outer, e) >= 0.5)
        {
            continue;
        }
        let mut bands = bands(&cells(&boxes, outer), outer);
        bands.retain(|band| covers(band, outer));
        if bands.len() < 4 {
            continue;
        }
        let mut spans: Vec<BBox> = bands.iter().map(hull).collect();
        spans.sort_by(geom::by_top);
        let coverage = pyext::pysum(spans.iter().map(geom::height)) / height;
        if coverage < 0.75 || spans.windows(2).any(|w| w[1][1] - w[0][3] > 0.05 * height) {
            continue;
        }
        let mut table = Table::new(*outer, *outer, 0, 100.0 + spans.len() as f64 + coverage);
        table.core = Some(*outer);
        found.push((table, (spans.len(), coverage, area)));
    }
    found.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let mut output: Vec<Table> = Vec::new();
    for (table, _) in found {
        if !output.iter().any(|t| geom::share_of_smaller(&table.bbox, &t.bbox) >= 0.9) {
            output.push(table);
        }
    }
    output.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    output
}

/// The largest rectangles in the outer one.
fn cells(boxes: &[BBox], outer: &BBox) -> Vec<BBox> {
    let (width, height, area) = (geom::width(outer), geom::height(outer), geom::area(outer));
    let is_in = |a: &BBox, b: &BBox| {
        let (x, y) = (0.01 * width, 0.02 * height);
        a[0] >= b[0] - x && a[1] >= b[1] - y && a[2] <= b[2] + x && a[3] <= b[3] + y
    };
    let is_cell = |b: &&BBox| {
        *b != outer
            && is_in(b, outer)
            && geom::area(b) <= 0.8 * area
            && geom::width(b) >= 0.1 * width
            && geom::height(b) >= 0.06 * height
    };
    let nested: Vec<BBox> = boxes.iter().filter(is_cell).copied().collect();
    let mut ordered = nested.clone();
    ordered.sort_by(|a, b| geom::order(geom::area(b), geom::area(a)).then_with(|| geom::by_top(a, b)));
    let mut output: Vec<BBox> = Vec::new();
    for bbox in ordered {
        let is_part = |other: &BBox| {
            bbox != *other
                && is_in(&bbox, other)
                && geom::area(other) >= 1.08 * geom::area(&bbox)
                && geom::area(other) <= 0.8 * area
                && (geom::width(&bbox) - geom::width(other)).abs() <= 0.01 * width
        };
        if !nested.iter().any(is_part) && !output.iter().any(|o| geom::share_of_smaller(&bbox, o) >= 0.95) {
            output.push(bbox);
        }
    }
    output.sort_by(|a, b| {
        let key = |b: &BBox| [b[1], b[0], b[3], b[2]];
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    output
}

fn bands(cells: &[BBox], outer: &BBox) -> Vec<Vec<BBox>> {
    let tolerance = 0.02 * geom::height(outer);
    let mut cells = cells.to_vec();
    cells.sort_by(|a, b| geom::by_top(a, b).then(geom::order(a[3], b[3])));
    let mut bands: Vec<Vec<BBox>> = Vec::new();
    for cell in cells {
        let fits = |band: &&mut Vec<BBox>| [1, 3].iter().all(|e| (cell[*e] - band[0][*e]).abs() <= tolerance);
        match bands.iter_mut().find(fits) {
            Some(band) => band.push(cell),
            None => bands.push(vec![cell]),
        }
    }
    bands
}

/// Whether the cells of a band fill the whole width.
fn covers(band: &Vec<BBox>, outer: &BBox) -> bool {
    if band.len() < 2 {
        return false;
    }
    let width = geom::width(outer);
    let mut spans: Vec<(f64, f64)> = band.iter().map(|b| (b[0], b[2])).collect();
    spans.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
    let (mut left, mut right) = spans[0];
    let (mut covered, mut widest) = (0.0, 0.0_f64);
    for (start, end) in &spans[1..] {
        if *start <= right {
            right = right.max(*end);
            continue;
        }
        covered += right - left;
        widest = widest.max(start - right);
        (left, right) = (*start, *end);
    }
    covered += right - left;
    let bounds = hull(band);
    covered >= 0.9 * width
        && widest <= 0.01 * width
        && (bounds[0] - outer[0]).abs() <= 0.02 * width
        && (bounds[2] - outer[2]).abs() <= 0.02 * width
}

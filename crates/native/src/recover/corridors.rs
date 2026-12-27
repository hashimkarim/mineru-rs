//! Free space between columns that runs through the whole table, and tables
//! whose rows are bands between rules: the port of `ruled_bands.py`.

use std::collections::{BTreeMap, BTreeSet};

use super::candidate::{self, Candidate, Options, Origin, plain_grid};
use super::text::{Row, Text};
use super::{Input, clusters};
use crate::geom;

fn least_support(count: usize) -> usize {
    ((0.6 * count as f64).ceil() as usize).max(3)
}

/// Free ranges that most of the units, which are rows or groups of them, have
/// text on both sides of.
pub fn corridors(text: &Text, width: f64, units: &[Vec<&Row>]) -> Vec<(f64, f64)> {
    let least = least_support(units.len());
    if units.len() < least || text.glyphs.is_empty() {
        return Vec::new();
    }
    let em = text.em;
    let mut spaces = Vec::new();
    let mut rows = Vec::new();
    for row in &text.rows {
        let mut boxes: Vec<(f64, f64)> = text.members(row).iter().map(|g| (g.bbox[0], g.bbox[2])).collect();
        boxes.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
        let gaps = boxes.windows(2).map(|w| w[1].0 - w[0].1);
        spaces.extend(gaps.filter(|gap| f64::max(0.6, 0.2 * em) < *gap && *gap <= 0.5 * em));
        rows.push(boxes);
    }
    let space = if spaces.is_empty() { 0.28 * em } else { geom::median(spaces) };
    let least_width = (0.55 * em).max(text.width).max(2.0 * space);
    let least_gap = (0.65 * em).max(1.2 * text.width).max(2.3 * space);
    let extent = |unit: &Vec<&Row>| {
        let left = geom::smallest(unit.iter().map(|r| r.bbox[0]))?;
        Some((left, geom::largest(unit.iter().map(|r| r.bbox[2]))?))
    };
    let extents: Vec<(f64, f64)> = units.iter().filter_map(extent).collect();
    let mut boxes: Vec<(f64, f64)> = text.glyphs.iter().map(|g| (g.bbox[0], g.bbox[2])).collect();
    boxes.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
    let mut left = boxes[0].1;
    let mut found = Vec::new();
    for &(right, end) in &boxes[1..] {
        let is_wide = 0.0 < left && left < right && right < width && right - left >= least_width;
        if is_wide && extents.iter().filter(|(low, high)| *low < left && *high > right).count() >= least {
            let is_tight = |row: &Vec<(f64, f64)>| {
                let next = row.iter().map(|b| b.0).find(|x| *x >= right);
                let before = geom::largest(row.iter().map(|b| b.1).filter(|x| *x <= left));
                next.zip(before).is_some_and(|(next, before)| next - before < least_gap)
            };
            if !rows.iter().any(is_tight) {
                found.push((left, right));
            }
        }
        left = left.max(end);
    }
    found
}

/// Whether two rows are beside each other and in different columns.
pub fn interleaves(a: &Row, b: &Row, columns: &BTreeMap<usize, BTreeSet<usize>>, em: f64) -> bool {
    a.bbox[3].min(b.bbox[3]) - a.bbox[1].max(b.bbox[1]) >= 0.2 * em && columns[&a.index].is_disjoint(&columns[&b.index])
}

/// Whether all rows of a band are linked by such pairs.
fn is_connected(rows: &[&Row], columns: &BTreeMap<usize, BTreeSet<usize>>, em: f64) -> bool {
    let mut pending = vec![rows[0]];
    let mut rest = rows[1..].to_vec();
    while let Some(current) = pending.pop() {
        let (near, far) = rest.into_iter().partition(|r| interleaves(current, r, columns, em));
        rest = far;
        let near: Vec<&Row> = near;
        pending.extend(near);
    }
    rest.is_empty()
}

struct Bands {
    edges: Vec<f64>,
    first_body: usize,
    /// The table's last rule is missing.
    is_open: bool,
}

fn bands(input: &Input, text: &Text) -> Option<Bands> {
    let [width, height] = input.size();
    let em = text.em;
    let tolerance = (0.12 * em).max(0.6);
    let strokes = input.strokes();
    if strokes.iter().any(|r| !r.is_horizontal && tolerance < r.at && r.at < width - tolerance) {
        return None;
    }
    let (full, partial): (Vec<_>, Vec<_>) =
        strokes.iter().filter(|r| r.is_horizontal).partition(|r| r.length() >= 0.9 * width);
    let rails: Vec<f64> =
        clusters(full.iter().map(|r: &&super::Stroke| r.at), tolerance).into_iter().map(|(y, _)| y).collect();
    if rails.len() < 3 || partial.iter().any(|r| rails.iter().all(|y| (r.at - y).abs() > tolerance)) {
        return None;
    }
    let (first, last) = (rails[0], rails[rails.len() - 1]);
    let outer = em.max(3.0);
    let trailing: Vec<&Row> = text.rows.iter().filter(|r| geom::center_y(&r.bbox) > last).collect();
    let is_open = !trailing.is_empty();
    if trailing.iter().any(|r| r.bbox[1] < last - 0.5) || !is_open && (height - last).abs() > outer {
        return None;
    }
    let inner = if is_open { &rails[..] } else { &rails[..rails.len() - 1] };
    let head: Vec<&Row> = text.rows.iter().filter(|r| geom::center_y(&r.bbox) < first).collect();
    let (inner, first_body) = if head.is_empty() {
        if first.abs() > outer {
            return None;
        }
        (&inner[1..], 0)
    } else {
        if head.len() > 2 || head.iter().any(|r| r.bbox[3] > first + 0.5) {
            return None;
        }
        (inner, 1)
    };
    let edges = [&[0.0], inner, &[height]].concat();
    (edges.len() > first_body + 3).then_some(Bands { edges, first_body, is_open })
}

/// The grid of a table whose rows lie between rules and hold lines at
/// different heights.
pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    let width = input.size()[0];
    let Bands { edges, first_body, is_open } = bands(input, text)?;
    let em = text.em;
    let place = |y: f64| edges.partition_point(|edge| *edge <= y);
    let mut rows: Vec<Vec<&Row>> = vec![Vec::new(); edges.len() - 1];
    for row in &text.rows {
        let center = geom::center_y(&row.bbox);
        if !(edges[0] <= center && center < edges[edges.len() - 1]) || geom::height(&row.bbox) > 3.0 * em {
            return None;
        }
        rows[place(center) - 1].push(row);
    }
    let crosses = |b: &geom::BBox| {
        let i = place(b[1] + 0.15 * em).max(1);
        i < edges.len() - 1 && edges[i] < b[3] - 0.15 * em
    };
    if rows.iter().any(Vec::is_empty) || text.glyphs.iter().any(|g| crosses(&g.bbox)) {
        return None;
    }
    let body = &rows[first_body..];
    let mut heights: Vec<f64> = edges[first_body..].windows(2).map(|w| w[1] - w[0]).collect();
    if first_body == 0 && body[0].len() == 1 {
        heights.remove(0);
    }
    if geom::largest(heights.iter().copied())? > 3.0 * geom::smallest(heights.iter().copied())? {
        return None;
    }
    if is_open {
        let (last, bounded) = heights.split_last()?;
        let usual = geom::median(bounded.iter().copied());
        if bounded.is_empty() || !(0.5 * usual <= *last && *last <= 1.6 * usual) {
            return None;
        }
    }
    let cuts: Vec<f64> = corridors(text, width, body).iter().map(|(a, b)| (a + b) / 2.0).collect();
    let cols = cuts.len() + 1;
    if !(3..=20).contains(&cols) {
        return None;
    }
    let mut columns: BTreeMap<usize, BTreeSet<usize>> = BTreeMap::new();
    for row in &text.rows {
        let col = |g: &super::text::Glyph| cuts.partition_point(|x| *x <= geom::center_x(&g.bbox));
        columns.insert(row.index, text.members(row).into_iter().map(col).collect());
    }
    let occupied: Vec<BTreeSet<usize>> =
        rows.iter().map(|band| band.iter().flat_map(|r| columns[&r.index].iter().copied()).collect()).collect();
    let least = least_support(body.len());
    let is_rare = |col: usize| occupied[first_body..].iter().filter(|o| o.contains(&col)).count() < least;
    let is_poor_head = first_body > 0 && (occupied[0].len() as f64) < (0.8 * cols as f64).ceil().max(3.0);
    if (0..cols).any(is_rare)
        || is_poor_head
        || body.iter().filter(|band| band.len() >= 2).count() < least
        || !body.iter().all(|band| is_connected(band, &columns, em))
    {
        return None;
    }
    let tracks = [vec![0.0], cuts, vec![width]].concat();
    let options = Options { issues: vec!["evidence=ruled_interleaved_bands"], uses_index: true, ..Options::default() };
    let specs = plain_grid(&tracks, &edges, 0);
    let found = candidate::build(Origin::SparseMultiline, rows.len(), cols, &specs, text, options)
        .filter(Candidate::is_sound)?;
    let sources: Vec<usize> = found.cells.iter().flat_map(|c| c.sources.iter().copied()).collect();
    let unique: BTreeSet<usize> = sources.iter().copied().collect();
    (sources.len() == unique.len() && sources.len() == text.glyphs.len()).then_some(found)
}

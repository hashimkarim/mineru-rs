//! Grids from the places of the text alone: the port of `text_grid.py`.

use std::collections::BTreeSet;

use super::candidate::{self, Candidate, Options, Origin, Spec};
use super::text::{Row, Text};
use super::{Input, band, hull, rises};
use crate::geom::{self, BBox};

/// The least share of rows that support a column.
const SUPPORT: f64 = 0.6;

/// The largest number of tokens that rows have repeatedly.
fn column_count(text: &Text) -> Option<usize> {
    let mut counts: Vec<usize> = text.rows.iter().map(|r| r.tokens.len()).filter(|count| *count >= 2).collect();
    counts.sort_unstable_by(|a, b| b.cmp(a));
    let repeated = counts.windows(2).find(|w| w[0] == w[1]).map(|w| w[0]);
    repeated.or_else(|| counts.first().copied().filter(|_| text.rows.len() <= 3))
}

struct Tracks {
    places: Vec<f64>,
    /// How many rows fill the columns.
    anchors: f64,
    alignment: f64,
}

fn column_tracks(text: &Text, width: f64, cols: usize) -> Option<Tracks> {
    let dense: Vec<&Row> = text.rows.iter().filter(|r| r.tokens.len() == cols).collect();
    if dense.is_empty() || dense.len() < 2 && text.rows.len() > 3 {
        return None;
    }
    let least = (0.15 * text.em).max(1.0);
    let mut places = vec![0.0];
    let mut supports = Vec::new();
    for col in 0..cols - 1 {
        let edges = || dense.iter().map(|r| (r.tokens[col].bbox[2], r.tokens[col + 1].bbox[0]));
        let support = edges().filter(|(a, b)| b - a >= least).count() as f64 / dense.len() as f64;
        if support < SUPPORT {
            return None;
        }
        places.push(geom::median(edges().map(|(a, b)| (a + b) / 2.0)));
        supports.push(support);
    }
    places.push(width);
    if !rises(&places) {
        return None;
    }
    let margin = (0.08 * text.em).max(0.5);
    let is_cut = |b: &BBox| places[1..cols].iter().any(|x| b[0] + margin < *x && *x < b[2] - margin);
    if text.rows[dense[0].index..].iter().flat_map(|r| &r.tokens).any(|t| is_cut(&t.bbox)) {
        return None;
    }
    let mut rows_of = vec![BTreeSet::new(); cols];
    let (mut aligned, mut total) = (0, 0);
    for row in &text.rows {
        let mut previous = 0;
        for token in &row.tokens {
            total += 1;
            let Some(col) = band(&places, geom::center_x(&token.bbox)).filter(|col| *col >= previous) else { continue };
            rows_of[col].insert(row.index);
            aligned += 1;
            previous = col;
        }
    }
    let count = text.rows.len().max(1) as f64;
    let anchors = pyext::pysum(rows_of.iter().map(|rows| rows.len() as f64 / count)) / cols as f64;
    let alignment = if total > 0 { f64::from(aligned) / f64::from(total) } else { 0.0 };
    let gaps = if supports.is_empty() { 1.0 } else { pyext::exact_mean(&supports) };
    (anchors >= SUPPORT).then_some(Tracks { places, anchors, alignment: alignment.min(gaps) })
}

fn row_tracks(rows: &[Row], height: f64) -> Option<Vec<f64>> {
    let centers: Vec<f64> = rows.iter().map(|r| geom::center_y(&r.bbox)).collect();
    let mut tracks = vec![0.0];
    tracks.extend(centers.windows(2).map(|w| (w[0] + w[1]) / 2.0));
    tracks.push(height);
    (rows.len() >= 2 && rises(&tracks)).then_some(tracks)
}

/// The column of each token, if they are in order.
fn columns_of(row: &Row, tracks: &[f64]) -> Option<Vec<usize>> {
    let cols: Vec<usize> = row.tokens.iter().map(|t| band(tracks, geom::center_x(&t.bbox))).collect::<Option<_>>()?;
    cols.is_sorted().then_some(cols)
}

fn has_rule_between(rules: &[BBox], width: f64, above: &Row, below: &Row) -> bool {
    rules.iter().any(|b| {
        let y = geom::center_y(b);
        geom::width(b) >= 0.6 * width
            && geom::width(b) >= 4.0 * geom::height(b).max(0.1)
            && above.bbox[3] <= y
            && y <= below.bbox[1]
    })
}

/// Joins lines that fill only some columns of the row above. `None` if two
/// full rows could be one.
fn logical_rows(input: &Input, text: &Text, tracks: &[f64]) -> Option<Vec<Row>> {
    let width = input.size()[0];
    let rules: Vec<BBox> = input.rules.iter().filter_map(|r| input.local(&geom::coerce(r.bbox)?)).collect();
    let most = (0.4 * text.em).max(0.75);
    let dense = ((SUPPORT * (tracks.len() - 1) as f64).ceil() as usize).max(2);
    let mut groups: Vec<(Vec<&Row>, BTreeSet<usize>)> = Vec::new();
    let mut is_unclear = false;
    for row in &text.rows {
        let filled: BTreeSet<usize> = columns_of(row, tracks).unwrap_or_default().into_iter().collect();
        if let Some((group, above)) = groups.last_mut() {
            let previous = group[group.len() - 1];
            let is_near = row.bbox[1] - previous.bbox[3] <= most && !has_rule_between(&rules, width, previous, row);
            is_unclear |= is_near && filled == *above && filled.len() >= dense;
            if is_near && !filled.is_empty() && filled.len() < above.len() && filled.is_subset(above) {
                group.push(row);
                continue;
            }
        }
        groups.push((vec![row], filled));
    }
    let join = |(index, (group, _)): (usize, (Vec<&Row>, _))| {
        let mut tokens: Vec<_> = group.iter().flat_map(|r| r.tokens.iter().cloned()).collect();
        tokens.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]).then(geom::order(a.bbox[1], b.bbox[1])));
        Row {
            index,
            bbox: hull(group.iter().map(|r| &r.bbox)),
            tokens,
            glyphs: group.iter().flat_map(|r| r.glyphs.iter().copied()).collect(),
        }
    };
    (!is_unclear).then(|| groups.into_iter().enumerate().map(join).collect())
}

/// The first and last column under the labels of a row that groups columns.
fn head_spans(row: &Row, next: &Row, tracks: &[f64]) -> Option<Vec<(usize, usize)>> {
    let is_run = |cols: &[usize]| cols.windows(2).all(|w| w[1] == w[0] + 1);
    if row.tokens.len() < 2 {
        let b = &row.tokens.first()?.bbox;
        let width = geom::width(b);
        let share = |w: &[f64]| (b[2].min(w[1]) - b[0].max(w[0])).max(0.0) / width;
        let covered: Vec<usize> =
            tracks.windows(2).enumerate().filter(|(_, w)| share(w) >= 0.2).map(|(col, _)| col).collect();
        let is_span = width > 0.0 && covered.len() >= 2 && is_run(&covered);
        return is_span.then(|| vec![(covered[0], covered[covered.len() - 1])]);
    }
    let mut children = columns_of(next, tracks)?;
    children.dedup();
    if children.len() < row.tokens.len() {
        return None;
    }
    let centers: Vec<f64> = row.tokens.iter().map(|t| geom::center_x(&t.bbox)).collect();
    let gaps: Vec<f64> = centers.windows(2).filter(|w| w[1] > w[0]).map(|w| w[1] - w[0]).collect();
    let farthest = if gaps.is_empty() { f64::INFINITY } else { 1.5 * geom::median(gaps) };
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); centers.len()];
    for col in children {
        let distance = |i: &usize| ((tracks[col] + tracks[col + 1]) / 2.0 - centers[*i]).abs();
        let owner = geom::first_min(0..centers.len(), distance)?;
        if distance(&owner) <= farthest {
            groups[owner].push(col);
        }
    }
    let span = |(cols, center): (&Vec<usize>, &f64)| {
        let (first, last) = (*cols.first()?, *cols.last()?);
        (is_run(cols) && tracks[first] <= *center && *center <= tracks[last + 1]).then_some((first, last))
    };
    groups.iter().zip(&centers).map(span).collect()
}

/// The spans of a row above the first full one.
fn spans_of(rows: &[Row], at: usize, tracks: &[f64], first_dense: usize) -> Option<Vec<(usize, usize)>> {
    rows.get(at + 1).filter(|_| at < first_dense).and_then(|next| head_spans(&rows[at], next, tracks))
}

/// Whether each row of the head fills all columns.
fn fills_head(rows: &[Row], tracks: &[f64], first_dense: usize) -> bool {
    let is_full = |at: usize| {
        let filled: BTreeSet<usize> = match spans_of(rows, at, tracks, first_dense) {
            Some(spans) => spans.into_iter().flat_map(|(a, b)| a..=b).collect(),
            None => columns_of(&rows[at], tracks).unwrap_or_default().into_iter().collect(),
        };
        filled.len() == tracks.len() - 1
    };
    (0..first_dense).all(is_full)
}

fn specs(rows: &[Row], xs: &[f64], ys: &[f64], first_dense: usize) -> Option<(Vec<Spec>, f64)> {
    let mut specs = Vec::new();
    let mut stable = 0;
    for (at, row) in rows.iter().enumerate() {
        let cell = |a: usize, b: usize| Spec {
            colspan: b - a + 1,
            ..Spec::single(at, a, [xs[a], ys[at], xs[b + 1], ys[at + 1]])
        };
        let spans = spans_of(rows, at, xs, first_dense);
        if let Some(spans) = &spans {
            specs.extend(spans.iter().map(|(a, b)| cell(*a, *b)));
            stable += 1;
        } else {
            let mut cols = columns_of(row, xs)?;
            cols.dedup();
            stable += usize::from(cols.len() >= 2);
        }
        let is_taken = |col: &usize| spans.iter().flatten().any(|(a, b)| (a..=b).contains(&col));
        specs.extend((0..xs.len() - 1).filter(|col| !is_taken(col)).map(|col| cell(col, col)));
    }
    Some((specs, stable as f64 / rows.len() as f64))
}

/// How much long rules and stripes speak for a table, from 0 to 1.
fn drawn(input: &Input, text: &Text) -> f64 {
    let [width, height] = input.size();
    let local = |b: BBox| input.local(&geom::coerce(b)?);
    let is_long = |b: &BBox| geom::width(b) >= 0.5 * width && geom::width(b) >= 4.0 * geom::height(b);
    let is_stripe = |b: &BBox| {
        geom::width(b) >= 0.6 * width
            && 0.3 * text.em <= geom::height(b)
            && geom::height(b) <= (3.0 * text.em).min(0.5 * height)
    };
    let filled = input.paths.iter().filter(|p| p.segments == 5 && p.filled);
    let count = input.rules.iter().filter_map(|r| local(r.bbox)).filter(is_long).count()
        + filled.filter_map(|p| local(p.bbox)).filter(is_stripe).count();
    (count as f64 / 3.0).min(1.0)
}

fn aligned(input: &Input, text: &Text, origin: Origin, drawn: f64) -> Option<Candidate> {
    let cols = column_count(text)?;
    let is_sparse = origin == Origin::SparseGrid;
    if origin == Origin::TextGrid && cols < 3
        || origin == Origin::KeyValue && cols != 2
        || !is_sparse && text.rows.len() < 3
    {
        return None;
    }
    let [width, height] = input.size();
    let tracks = column_tracks(text, width, cols)?;
    let xs = &tracks.places;
    let rows = logical_rows(input, text, xs)?;
    let ys = row_tracks(&rows, height)?;
    let is_dense = |r: &Row| {
        columns_of(r, xs).is_some_and(|mut cols| {
            cols.dedup();
            cols.len() == xs.len() - 1
        })
    };
    let first_dense = rows.iter().position(is_dense).unwrap_or(0);
    if !fills_head(&rows, xs, first_dense) {
        return None;
    }
    let (specs, row_stability) = specs(&rows, xs, &ys, first_dense).filter(|(_, s)| *s >= SUPPORT)?;
    let options = Options {
        structure: if is_sparse { tracks.anchors.max(drawn) } else { tracks.alignment },
        row_stability,
        column_stability: tracks.alignment,
        needs_whole_tokens: true,
        ..Options::default()
    };
    candidate::build(origin, rows.len(), cols, &specs, text, options)
}

pub fn build(input: &Input, text: &Text) -> Vec<Candidate> {
    let drawn = drawn(input, text);
    let sparse = (drawn > 0.0).then(|| aligned(input, text, Origin::SparseGrid, drawn)).flatten();
    let others = [Origin::TextGrid, Origin::KeyValue].map(|origin| aligned(input, text, origin, 0.0));
    sparse.into_iter().chain(others.into_iter().flatten()).collect()
}

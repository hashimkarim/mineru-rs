//! Tables whose first columns have one label for several rows of numbers:
//! the port of `row_groups.py`.

use std::collections::{BTreeSet, HashSet};

use super::candidate::{Candidate, Spec, build_complete, plain_grid};
use super::slots::{Slots, slots};
use super::text::{Glyph, Row, Text, Token};
use super::{Input, Stroke, is_numeric_value};
use crate::geom;

type Span = (f64, f64);

/// The columns that the tokens of the body cover.
fn body_columns(rows: &[Row], em: f64) -> Option<Vec<Span>> {
    let tokens = rows.iter().flat_map(|r| r.tokens.iter().map(|t| (t.bbox[0], t.bbox[2], r.index)));
    let mut intervals: Vec<(f64, f64, usize)> = tokens.collect();
    intervals.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)).then(a.2.cmp(&b.2)));
    let mut groups: Vec<(f64, f64, BTreeSet<usize>)> = Vec::new();
    for (left, right, row) in intervals {
        match groups.last_mut().filter(|g| left <= g.1 + 0.12 * em) {
            Some(group) => {
                group.1 = group.1.max(right);
                group.2.insert(row);
            }
            None => groups.push((left, right, BTreeSet::from([row]))),
        }
    }
    let is_clear = (4..=20).contains(&groups.len()) && groups.iter().all(|g| g.2.len() >= 2);
    is_clear.then(|| groups.into_iter().map(|g| (g.0, g.1)).collect())
}

/// The lines between columns, in gaps that the head has too.
fn head_tracks(text: &Text, head: &Row, columns: &[Span], width: f64, em: f64) -> Option<Vec<f64>> {
    let mut glyphs: Vec<&Glyph> = text.glyphs.iter().filter(|g| g.row == head.index).collect();
    glyphs.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
    let is_wide = |w: &&[&Glyph]| w[1].bbox[0] - w[0].bbox[2] >= if w[1].follows_space { 0.25 } else { 0.5 } * em;
    let gaps: Vec<Span> = glyphs.windows(2).filter(is_wide).map(|w| (w[0].bbox[2], w[1].bbox[0])).collect();
    let mut tracks = vec![0.0];
    for w in columns.windows(2) {
        let (a, b) = (w[0].1, w[1].0);
        let common = gaps.iter().map(|(left, right)| (left.max(a), right.min(b)));
        let mut usable = common.filter(|(left, right)| right - left >= 0.18 * em);
        let (left, right) = usable.next().filter(|_| usable.next().is_none())?;
        tracks.push((left + right) / 2.0);
    }
    tracks.push(width);
    let col = |g: &&Glyph| tracks.partition_point(|x| *x <= geom::center_x(&g.bbox));
    let filled: HashSet<usize> = glyphs.iter().map(col).collect();
    (filled.len() == columns.len()).then_some(tracks)
}

/// The rows with numbers, and the first of the columns that all of them fill.
fn data_rows(rows: &[Slots], cols: usize) -> Option<(Vec<usize>, usize)> {
    let is_data = |i: &usize| {
        rows[*i].contains_key(&(cols - 2)) && rows[*i].get(&(cols - 1)).is_some_and(|t| is_numeric_value(&t.text))
    };
    let anchors: Vec<usize> = (0..rows.len()).filter(is_data).collect();
    if anchors.len() < 6 {
        return None;
    }
    let is_common = |col: usize| anchors.iter().all(|i| rows[*i].contains_key(&col));
    let mut suffix = cols - 2;
    while suffix > 0 && is_common(suffix - 1) {
        suffix -= 1;
    }
    let strays =
        rows.iter().enumerate().filter(|(i, _)| !anchors.contains(i)).any(|(_, r)| r.keys().any(|c| *c >= suffix));
    (suffix > 0 && !strays).then_some((anchors, suffix))
}

/// The edges between rows, on a rule where there is one.
fn row_edges(data: &[Span], rules: &[(f64, usize)], top: f64, height: f64) -> Option<Vec<f64>> {
    let mut edges = vec![top];
    let mut rules = rules.iter().map(|(y, _)| *y).peekable();
    for w in data.windows(2) {
        let (bottom, start) = (w[0].1, w[1].0);
        if bottom >= start {
            return None;
        }
        match rules.next_if(|y| *y <= start) {
            Some(y) if y < bottom => return None,
            Some(y) => edges.push(y),
            None => edges.push((bottom + start) / 2.0),
        }
    }
    edges.push(height);
    rules.next().is_none().then_some(edges)
}

/// The labels of the first columns, each in the middle of its rows.
fn label_specs(
    tracks: &[f64],
    edges: &[f64],
    rows: &[Slots],
    suffix: usize,
    data: &[Span],
    rules: &[(f64, usize)],
    em: f64,
) -> Option<Vec<Spec>> {
    let centers: Vec<f64> = data.iter().map(|(a, b)| (a + b) / 2.0).collect();
    let pitch = geom::median(centers.windows(2).map(|w| w[1] - w[0]));
    let mut specs = Vec::new();
    for col in 0..suffix {
        let mut members = rows.iter().filter_map(|r| r.get(&col));
        let cuts = |i: &usize| rules.iter().rfind(|(y, _)| *y == edges[*i]).is_some_and(|(_, first)| *first <= col);
        let mut top = 0;
        for stop in (1..edges.len() - 1).filter(cuts).chain([data.len()]) {
            if stop - top < 2 {
                return None;
            }
            let b = &members.next()?.bbox;
            let (low, high) = (edges[top], edges[stop]);
            let target = (centers[top] + centers[stop - 1]) / 2.0;
            let tolerance = (0.8 * em).min(if stop - top == 2 { 0.36 } else { 0.55 } * pitch);
            if !(low <= b[1] && b[1] < b[3] && b[3] <= high) || (geom::center_y(b) - target).abs() > tolerance {
                return None;
            }
            let bbox = [tracks[col], low, tracks[col + 1], high];
            specs.push(Spec { rowspan: stop - top, ..Spec::single(top + 1, col, bbox) });
            top = stop;
        }
        if members.next().is_some() {
            return None;
        }
    }
    Some(specs)
}

/// A head of two rows whose upper labels stand over pairs of columns.
fn paired_head(head: &[Row], tracks: &[f64], down: &[Stroke], bottom: f64, em: f64) -> Option<Vec<Spec>> {
    let [upper, lower] = head else { return None };
    let leaves = slots(lower, tracks)?;
    let cols = tracks.len() - 1;
    if leaves.len() != cols || !(2..=cols / 2).contains(&upper.tokens.len()) || upper.bbox[3] >= lower.bbox[1] {
        return None;
    }
    let division = (upper.bbox[3] + lower.bbox[1]) / 2.0;
    let centers: Vec<f64> = leaves.values().map(|t| geom::center_x(&t.bbox)).collect();
    let mut pairs = Vec::new();
    let mut owned = HashSet::new();
    for parent in &upper.tokens {
        let center = geom::center_x(&parent.bbox);
        let fits = |i: &usize| {
            let (a, b) = (centers[*i], centers[i + 1]);
            let is_divided = |r: &Stroke| a < r.at && r.at < b && r.start < upper.bbox[3] && upper.bbox[1] < r.end;
            b - a >= 1.5 * em
                && (center - (a + b) / 2.0).abs() <= 0.22 * em
                && tracks[*i] <= parent.bbox[0]
                && parent.bbox[0] < parent.bbox[2]
                && parent.bbox[2] <= tracks[i + 2]
                && !down.iter().any(is_divided)
        };
        let mut choices = (0..cols - 1).filter(fits);
        let i = choices.next().filter(|i| choices.next().is_none() && *i > 0)?;
        if !owned.insert(i) || !owned.insert(i + 1) {
            return None;
        }
        pairs.push(i);
    }
    let pair = |i: &usize| Spec { colspan: 2, ..Spec::single(0, *i, [tracks[*i], 0.0, tracks[i + 2], division]) };
    let mut specs: Vec<Spec> = pairs.iter().map(pair).collect();
    specs.extend((0..cols).map(|i| {
        let (a, b) = (tracks[i], tracks[i + 1]);
        if owned.contains(&i) {
            Spec::single(1, i, [a, division, b, bottom])
        } else {
            Spec { rowspan: 2, ..Spec::single(0, i, [a, 0.0, b, bottom]) }
        }
    }));
    Some(specs)
}

/// The rows of numbers between two rules, with one label in their middle.
fn label_band(rows: &[Slots], cols: usize, band: Span, rail: f64, down: &[Stroke], em: f64) -> Option<Vec<Span>> {
    let (top, bottom) = band;
    let mut anchored: Vec<Span> = Vec::new();
    let mut labels: Vec<&Token> = Vec::new();
    for row in rows {
        labels.extend(row.get(&0));
        let values: Vec<&Token> = row.iter().filter(|(col, _)| **col > 0).map(|(_, t)| *t).collect();
        if values.is_empty() {
            continue;
        }
        if values.len() != cols - 1 || !values.iter().all(|t| is_numeric_value(&t.text)) {
            return None;
        }
        let low = geom::smallest(values.iter().map(|t| t.bbox[1]))?;
        let high = geom::largest(values.iter().map(|t| t.bbox[3]))?;
        if !(top < low && low < high && high < bottom) {
            return None;
        }
        anchored.push((low, high));
    }
    let [label] = labels[..] else { return None };
    let b = &label.bbox;
    if anchored.len() < 3 || !label.text.chars().any(pyext::is_alpha) || !(top < b[1] && b[1] < b[3] && b[3] < bottom) {
        return None;
    }
    let centers: Vec<f64> = anchored.iter().map(|(low, high)| (low + high) / 2.0).collect();
    let steps: Vec<f64> = centers.windows(2).map(|w| w[1] - w[0]).collect();
    let step = geom::median(steps.iter().copied());
    let (first, last) = (centers[0], centers[centers.len() - 1]);
    let (center, extent) = (geom::center_y(b), last - first);
    let is_rail = |r: &Stroke| {
        (r.at - rail).abs() <= 0.25 * em && r.start <= anchored[0].0 && r.end >= anchored[anchored.len() - 1].1
    };
    let is_even = step >= em
        && geom::largest(steps.iter().map(|s| (s - step).abs()))? <= 0.18 * em
        && first + 0.2 * extent <= center
        && center <= last - 0.2 * extent
        && !centers.iter().any(|y| (center - y).abs() < 0.3 * em);
    (is_even && down.iter().any(is_rail)).then_some(anchored)
}

/// Groups of rows below rules that begin at an inner column.
fn stepped(
    rails: &[Stroke],
    full: &BTreeSet<usize>,
    rows: &[Slots],
    columns: &[Span],
    tracks: &[f64],
    height: f64,
    em: f64,
) -> Option<Vec<Spec>> {
    let cols = columns.len();
    let (anchors, suffix) = data_rows(rows, cols)?;
    let mut rules = Vec::new();
    for (i, rule) in rails.iter().enumerate().take(rails.len() - 1).skip(2) {
        let first = if full.contains(&i) {
            0
        } else {
            let first = (1..=suffix).find(|j| columns[j - 1].1 < rule.start && rule.start < columns[*j].0)?;
            if rule.end < columns[cols - 1].1 - 0.25 * em {
                return None;
            }
            first
        };
        rules.push((rule.at, first));
    }
    if rules.iter().map(|(_, first)| *first).filter(|first| *first > 0).collect::<HashSet<_>>().len() != 1 {
        return None;
    }
    let top = rails[1].at;
    let extent = |i: &usize| {
        let boxes = || (suffix..cols).map(|col| &rows[*i][&col].bbox);
        Some((geom::smallest(boxes().map(|b| b[1]))?, geom::largest(boxes().map(|b| b[3]))?))
    };
    let data: Vec<Span> = anchors.iter().map(extent).collect::<Option<_>>()?;
    if data[data.len() - 1].1 > rails[rails.len() - 1].at {
        return None;
    }
    let edges = row_edges(&data, &rules, top, height)?;
    let mut specs = plain_grid(tracks, &[0.0, top], 0);
    specs.extend(label_specs(tracks, &edges, rows, suffix, &data, &rules, em)?);
    specs.extend(plain_grid(tracks, &edges, 1).into_iter().filter(|s| s.col >= suffix));
    Some(specs)
}

/// The place of the rule down that separates the labels.
fn label_rail(head: &Row, body: &[Row], columns: &[Span], down: &[Stroke], top: f64, em: f64) -> Option<f64> {
    let bottom = body[body.len() - 1].bbox[3];
    let crosses = |r: &Stroke| top < r.end && r.start < bottom && columns.iter().any(|(a, b)| *a < r.at && r.at < *b);
    if down.iter().any(crosses) {
        return None;
    }
    let (left, right) = (columns[0].1, columns[1].0);
    let rails: Vec<f64> = down.iter().map(|r| r.at).filter(|x| left < *x && *x < right).collect();
    if geom::largest(rails.iter().copied())? - geom::smallest(rails.iter().copied())? > 0.25 * em {
        return None;
    }
    let rail = geom::median(rails);
    let [first, second, ..] = &head.tokens[..] else { return None };
    (first.bbox[2] < rail && rail < second.bbox[0]).then_some(rail)
}

/// Groups of rows between full rules, with a rule beside the labels.
fn ruled(
    rails: &[Stroke],
    down: &[Stroke],
    (head, body): (&[Row], &[Row]),
    rows: Vec<Slots>,
    tracks: &[f64],
    height: f64,
    em: f64,
) -> Option<Vec<Spec>> {
    let top = rails[1].at;
    let cols = tracks.len() - 1;
    let mut specs = if let [head] = head {
        slots(head, tracks).filter(|leaves| leaves.len() == cols)?;
        plain_grid(tracks, &[0.0, top], 0)
    } else {
        paired_head(head, tracks, down, top, em)?
    };
    let count = rails.len() - 2;
    let mut bands: Vec<Vec<Slots>> = vec![Vec::new(); count];
    let mut band = 0;
    for (row, members) in body.iter().zip(rows) {
        while band + 1 < count && row.bbox[1] > rails[band + 2].at {
            band += 1;
        }
        if row.bbox[3] >= rails[band + 2].at {
            return None;
        }
        bands[band].push(members);
    }
    let mut start = head.len();
    for (i, members) in bands.iter().enumerate() {
        let (upper, lower) = (rails[i + 1].at, rails[i + 2].at);
        let anchored = label_band(members, cols, (upper, lower), tracks[1], down, em)?;
        let finish = if i + 1 == count { height } else { lower };
        let edges = row_edges(&anchored, &[], upper, finish)?;
        let label = Spec::single(start, 0, [0.0, upper, tracks[1], finish]);
        specs.push(Spec { rowspan: anchored.len(), ..label });
        specs.extend(plain_grid(tracks, &edges, start).into_iter().filter(|s| s.col >= 1));
        start += anchored.len();
    }
    Some(specs)
}

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    if text.rows.len() < 7 || input.rules.len() < 5 {
        return None;
    }
    let [width, height] = input.size();
    let em = text.em;
    let (mut rails, mut down): (Vec<Stroke>, Vec<Stroke>) = input.strokes().into_iter().partition(|r| r.is_horizontal);
    rails.sort_by(|a, b| geom::order(a.at, b.at));
    let is_full = |i: &usize| rails[*i].start <= em && rails[*i].end >= width - em;
    let full: BTreeSet<usize> = (0..rails.len()).filter(is_full).collect();
    if full.len() < 4
        || ![0, 1, rails.len() - 1].iter().all(|i| full.contains(i))
        || rails[0].at > 0.4 * em
        || height - rails[rails.len() - 1].at > 0.4 * em
    {
        return None;
    }
    down.retain(|r| 0.5 * em < r.at && r.at < width - 0.5 * em);
    let is_stepped = full.len() < rails.len();
    if is_stepped && (rails.len() - full.len() < 2 || !down.is_empty()) || !is_stepped && down.is_empty() {
        return None;
    }
    let top = rails[1].at;
    let count = text.rows[..3].iter().filter(|r| r.bbox[3] <= top).count();
    if !(1..=if is_stepped { 1 } else { 2 }).contains(&count) {
        return None;
    }
    let (head, body) = text.rows.split_at(count);
    if top > body[0].bbox[1] {
        return None;
    }
    let columns = body_columns(body, em)?;
    let last = &head[count - 1];
    let mut tracks = head_tracks(text, last, &columns, width, em)?;
    if !is_stepped {
        tracks[1] = label_rail(last, body, &columns, &down, top, em)?;
    }
    let rows: Vec<Slots> = body.iter().map(|r| slots(r, &tracks)).collect::<Option<_>>()?;
    let (specs, evidence) = if is_stepped {
        (stepped(&rails, &full, &rows, &columns, &tracks, height, em)?, "evidence=stepped_body_row_groups")
    } else {
        (ruled(&rails, &down, (head, body), rows, &tracks, height, em)?, "evidence=ruled_body_row_groups")
    };
    build_complete(&specs, text, evidence, is_stepped)
}

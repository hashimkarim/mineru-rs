//! Tables whose body has a full set of columns below a ruled head: the port
//! of `body_tracks.py`.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::candidate::{self, Candidate, Options, Origin, Spec, plain_grid};
use super::columns::Columns;
use super::text::{Row, Text, Token};
use super::{Input, Stroke, clusters, distinct, drawn_across};
use crate::geom;

/// The token of a row in each column.
pub type Slots<'a> = BTreeMap<usize, &'a Token>;

/// `None` if a token does not fit in a column or two are in one.
pub fn slots<'a>(row: &'a Row, tracks: &[f64]) -> Option<Slots<'a>> {
    let mut slots = Slots::new();
    for token in &row.tokens {
        let (left, right) = (token.bbox[0], token.bbox[2]);
        let col = tracks.partition_point(|x| *x <= (left + right) / 2.0).checked_sub(1)?;
        let end = tracks.get(col + 1)?;
        if left < tracks[col] - 0.25 || right > end + 0.25 || slots.insert(col, token).is_some() {
            return None;
        }
    }
    Some(slots)
}

/// Whether the columns are paragraphs side by side, each ending with a stop.
pub fn is_prose(slots: &[Slots], cols: usize, em: f64) -> bool {
    let ends = |t: &Token| t.text.ends_with(['.', '!', '?', '。', '！', '？']);
    if slots.iter().any(|row| row.len() != cols) {
        return false;
    }
    (0..cols).all(|col| {
        let tokens: Vec<&Token> = slots.iter().map(|row| row[&col]).collect();
        let Some((last, rest)) = tokens.split_last() else { return false };
        let is_text = |t: &&Token| geom::width(&t.bbox) >= 3.0 * em && t.text.chars().any(pyext::is_alpha);
        let left = |t: &&Token| t.bbox[0];
        let spread = geom::largest(tokens.iter().map(left)).unwrap_or(0.0)
            - geom::smallest(tokens.iter().map(left)).unwrap_or(0.0);
        ends(last) && !rest.iter().any(|t| ends(t)) && tokens.iter().all(is_text) && spread <= 0.35 * em
    })
}

/// Where the rows of the table end that rows of text belong to.
fn body_edges(rows: &[&Row], tracks: &[f64], rails: &[f64], em: f64) -> Option<Vec<f64>> {
    let slots: Vec<Slots> = rows.iter().map(|r| slots(r, tracks)).collect::<Option<_>>()?;
    let cols = tracks.len() - 1;
    anchored_edges(rows, &slots, cols, rails, em).or_else(|| paired_edges(rows, &slots, cols, rails))
}

/// Rows of numbers that each have a second line in brackets.
fn paired_edges(rows: &[&Row], slots: &[Slots], cols: usize, rails: &[f64]) -> Option<Vec<f64>> {
    if !rails.is_empty() || cols < 4 || rows.len() < 6 || !rows.len().is_multiple_of(2) {
        return None;
    }
    let inner: BTreeSet<usize> = slots[1].keys().copied().collect();
    if inner.len() < 2 || inner.contains(&0) || inner.contains(&(cols - 1)) {
        return None;
    }
    let mut keys = BTreeSet::new();
    for pair in slots.chunks(2) {
        let (main, extra) = (&pair[0], &pair[1]);
        if main.len() != cols || !extra.keys().eq(inner.iter()) {
            return None;
        }
        let key = &main[&0].text;
        let is_note = |t: &&Token| re!(r"^\([\d\s.±+−–-]+\)\Z").is_match(&t.text);
        if !keys.insert(key.as_str())
            || !re!(r"^[0-9]+(?:\.\d+)?\Z").is_match(key)
            || !main[&(cols - 1)].text.chars().any(pyext::is_alpha)
            || !extra.values().all(is_note)
        {
            return None;
        }
    }
    if rows.windows(2).any(|w| w[0].bbox[3] > w[1].bbox[1]) {
        return None;
    }
    let edge = |i: usize| (rows[i].bbox[3] + rows[i + 1].bbox[1]) / 2.0;
    Some((1..rows.len() - 1).step_by(2).map(edge).collect())
}

/// Rows with most columns filled, to which single tokens near them belong.
fn anchored_edges(rows: &[&Row], slots: &[Slots], cols: usize, rails: &[f64], em: f64) -> Option<Vec<f64>> {
    if rails.is_empty() && is_prose(slots, cols, em) {
        return None;
    }
    let share = |part: f64, count: usize| ((part * count as f64).ceil() as usize).max(2);
    let anchors: Vec<usize> = (0..slots.len()).filter(|i| slots[*i].len() >= share(0.65, cols)).collect();
    if anchors.len() < 3 || anchors.iter().filter(|i| slots[**i].len() == cols).count() < 2 {
        return None;
    }
    for col in 0..cols {
        let boxes: Vec<_> = anchors.iter().filter_map(|i| slots[*i].get(&col)).map(|t| t.bbox).collect();
        if boxes.len() < share(0.45, anchors.len()) {
            return None;
        }
        let is_aligned = |place: fn(&geom::BBox) -> f64| {
            let middle = geom::median(boxes.iter().map(place));
            let near = boxes.iter().filter(|b| (place(b) - middle).abs() <= 0.35 * em).count();
            near as f64 >= 0.75 * boxes.len() as f64
        };
        if !is_aligned(|b| b[0]) && !is_aligned(|b| b[2]) && !is_aligned(geom::center_x) {
            return None;
        }
    }
    let centers: Vec<f64> = rows.iter().map(|r| geom::center_y(&r.bbox)).collect();
    let mut bounds: Vec<(f64, f64)> = anchors.iter().map(|i| (rows[*i].bbox[1], rows[*i].bbox[3])).collect();
    for (i, own) in slots.iter().enumerate() {
        if anchors.contains(&i) {
            continue;
        }
        if own.len() != 1 {
            return None;
        }
        let at = anchors.partition_point(|a| *a < i);
        let near = at.saturating_sub(2)..anchors.len().min(at + 2);
        let mut distances: Vec<(f64, usize)> = near.map(|k| ((centers[i] - centers[anchors[k]]).abs(), k)).collect();
        distances.sort_by(|a, b| geom::order(a.0, b.0).then(a.1.cmp(&b.1)));
        let (distance, k) = distances[0];
        if distance > 1.2 * em || distance >= 0.85 * distances.get(1)?.0 {
            return None;
        }
        let other = centers[anchors[k]];
        let (low, high) = (centers[i].min(other), centers[i].max(other));
        if rails.iter().any(|y| low < *y && *y < high) {
            return None;
        }
        bounds[k] = (bounds[k].0.min(rows[i].bbox[1]), bounds[k].1.max(rows[i].bbox[3]));
    }
    let mut edges = Vec::new();
    for pair in bounds.windows(2) {
        let (bottom, top) = (pair[0].1, pair[1].0);
        if top < bottom - 0.25 {
            return None;
        }
        let between: Vec<f64> = rails.iter().copied().filter(|y| bottom - 0.25 <= *y && *y <= top + 0.25).collect();
        match between[..] {
            [] => edges.push((top + bottom) / 2.0),
            [y] => edges.push(y),
            _ => return None,
        }
    }
    rails.iter().all(|y| edges.contains(y)).then_some(edges)
}

/// The cells of a head in two layers, whose groups are kept apart by rules
/// down.
fn grouped_head(head: &[&Row], tracks: &[f64], strokes: &[Stroke], bottom: f64, em: f64) -> Option<Vec<Spec>> {
    let (first, last) = (head.first()?, head.last()?);
    if head.len() < 2 || first.bbox[3] >= last.bbox[1] {
        return None;
    }
    let cols = tracks.len() - 1;
    let mut cuts = BTreeSet::from([0, cols]);
    for rule in strokes {
        if rule.is_horizontal || rule.start > first.bbox[1] || rule.end < last.bbox[3] {
            continue;
        }
        let at = geom::first_min(0..tracks.len(), |j| (tracks[*j] - rule.at).abs())?;
        if (tracks[at] - rule.at).abs() > 0.4 * em {
            return None;
        }
        cuts.insert(at);
    }
    if !(2 < cuts.len() && cuts.len() < tracks.len()) {
        return None;
    }
    let is_partial = |r: &&Stroke| {
        r.is_horizontal && first.bbox[3] <= r.at && r.at <= last.bbox[1] && r.length() >= 0.2 * tracks[tracks.len() - 1]
    };
    let printed = geom::first_max(strokes.iter().filter(is_partial), |r| r.length());
    let y = printed.map_or((first.bbox[3] + last.bbox[1]) / 2.0, |r| r.at);
    let cuts: Vec<usize> = cuts.into_iter().collect();
    let mut specs = Vec::new();
    for cut in cuts.windows(2) {
        let (left, right) = (cut[0], cut[1]);
        let (a, b) = (tracks[left], tracks[right]);
        let is_in = |t: &&Token| {
            let x = geom::center_x(&t.bbox);
            a <= x && x <= b
        };
        let group: Vec<&Token> = head.iter().flat_map(|r| &r.tokens).filter(is_in).collect();
        if group.is_empty() || group.iter().any(|t| t.bbox[0] < a - 0.25 || t.bbox[2] > b + 0.25) {
            return None;
        }
        let is_undivided = || match printed {
            None => group.len() == 1,
            Some(_) => drawn_across(strokes, y, a, b, 0.25 * em) <= 0.2,
        };
        if right == left + 1 && is_undivided() {
            specs.push(Spec { rowspan: 2, ..Spec::single(0, left, [a, 0.0, b, bottom]) });
            continue;
        }
        let upper = group.iter().filter(|t| t.bbox[3] <= y).count();
        let mut lower: Vec<&&Token> = group.iter().filter(|t| t.bbox[1] >= y).collect();
        if upper != 1 || lower.len() != right - left || group.len() != upper + lower.len() {
            return None;
        }
        specs.push(Spec { colspan: right - left, ..Spec::single(0, left, [a, 0.0, b, y]) });
        lower.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        for (col, token) in (left..right).zip(lower) {
            if token.bbox[0] < tracks[col] - 0.25 || token.bbox[2] > tracks[col + 1] + 0.25 {
                return None;
            }
            specs.push(Spec::single(1, col, [tracks[col], y, tracks[col + 1], bottom]));
        }
    }
    Some(specs)
}

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    if text.rows.len() < 4 || input.rules.len() < 3 {
        return None;
    }
    let [width, height] = input.size();
    let strokes = input.strokes();
    let em = text.em;
    let tolerance = (0.15 * em).max(1.0);
    let rails = strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.95 * width).map(|r| r.at);
    let rails = distinct(rails);
    if rails.len() < 3 || rails[0] > tolerance || height - rails[rails.len() - 1] > tolerance {
        return None;
    }
    let top = rails[1];
    let head: Vec<&Row> = text.rows.iter().filter(|r| r.bbox[3] <= top + 0.25).collect();
    let body: Vec<&Row> = text.rows.iter().filter(|r| r.bbox[1] >= top - 0.25).collect();
    if !(1..=3).contains(&head.len()) || head.len() + body.len() != text.rows.len() {
        return None;
    }
    let mut tracks = Columns::new(input, text, &strokes)?.tracks;
    let cols = tracks.len() - 1;
    let is_inside = |x: f64| tolerance < x && x < width - tolerance;
    let down = || strokes.iter().filter(|r| !r.is_horizontal && r.start <= tolerance);
    let full = down().filter(|r| r.end >= height - tolerance && is_inside(r.at)).map(|r| r.at);
    let physical: Vec<f64> = clusters(full, tolerance).into_iter().map(|(x, _)| x).collect();
    if physical.len() == cols - 1 {
        tracks = [vec![0.0], physical, vec![width]].concat();
    }
    let edges = body_edges(&body, &tracks, &rails[2..rails.len() - 1], em)?;
    let verticals: Vec<f64> = down().filter(|r| r.end >= top - tolerance).map(|r| r.at).collect();
    let first = &head[0];
    let is_title = head.len() == 1
        && first.tokens.len() == 1
        && ((first.bbox[0] + first.bbox[2] - width) / 2.0).abs() < em
        && !verticals.iter().any(|x| is_inside(*x));
    let grouped = grouped_head(&head, &tracks, &strokes, top, em);
    let head_rows = if grouped.is_some() { 2 } else { 1 };
    let mut specs = if let Some(specs) = grouped {
        specs
    } else if is_title {
        vec![Spec { colspan: cols, ..Spec::single(0, 0, [0.0, 0.0, width, top]) }]
    } else {
        let occupied: Vec<Slots> = head.iter().map(|r| slots(r, &tracks)).collect::<Option<_>>()?;
        let found: BTreeSet<&usize> = occupied.iter().flat_map(|s| s.keys()).collect();
        if found.len() != cols {
            return None;
        }
        let is_drawn = |x: &f64| verticals.iter().any(|v| (x - v).abs() <= 0.4 * em);
        if occupied.len() > 1 && occupied.iter().any(|s| s.len() != cols) && !tracks[1..cols].iter().all(is_drawn) {
            return None;
        }
        plain_grid(&tracks, &[0.0, top], 0)
    };
    let ys = [vec![top], edges, vec![height]].concat();
    specs.extend(plain_grid(&tracks, &ys, head_rows));
    let options = Options {
        issues: vec!["evidence=ruled_header_body_tracks"],
        needs_whole_tokens: true,
        uses_index: true,
        ..Options::default()
    };
    let rows = head_rows + ys.len() - 1;
    candidate::build(Origin::SparseMultiline, rows, cols, &specs, text, options).filter(Candidate::is_sound)
}

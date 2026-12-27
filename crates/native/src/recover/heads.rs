//! Tables whose head groups columns in several layers: the port of
//! `column_groups.py`.

use std::collections::{BTreeSet, HashMap};

use super::candidate::{self, Candidate, Cell, Options, Origin, Spec};
use super::slots::{Slots, is_prose, slots};
use super::text::{Row, Text, Token};
use super::{Input, Stroke, distinct};
use crate::geom;

/// A cell of the head over some columns.
#[derive(Clone, Copy, Debug)]
struct Heading {
    start: usize,
    stop: usize,
    level: usize,
    center: f64,
    /// The level of the heading above it.
    parent: Option<usize>,
}

/// Which headings each of the headings above them covers.
fn children(
    parents: &[&Token],
    headings: &[Heading],
    active: &[usize],
    tracks: &[f64],
    rails: &[&Stroke],
    em: f64,
) -> Option<Vec<Vec<usize>>> {
    let centers: Vec<f64> = parents.iter().map(|p| geom::center_x(&p.bbox)).collect();
    let mut rail_of = Vec::new();
    for center in &centers {
        let mut over = (0..rails.len()).filter(|i| rails[*i].start < *center && *center < rails[*i].end);
        let found = over.next();
        if over.next().is_some() {
            return None;
        }
        rail_of.push(found);
    }
    let used: BTreeSet<Option<usize>> = rail_of.iter().copied().collect();
    if !rails.is_empty() && (used.contains(&None) || used.len() != rails.len()) {
        return None;
    }
    let mut owned: Vec<Vec<usize>> = vec![Vec::new(); parents.len()];
    for &child in active {
        let center = headings[child].center;
        let owner = if rails.is_empty() {
            geom::first_min(0..parents.len(), |i| (centers[*i] - center).abs())?
        } else {
            let is_under = |i: &usize| {
                rail_of[*i].is_some_and(|r| rails[r].start - 0.25 <= center && center <= rails[r].end + 0.25)
            };
            let choices: Vec<usize> = (0..parents.len()).filter(is_under).collect();
            match choices[..] {
                [] => continue,
                [owner] => owner,
                _ => return None,
            }
        };
        owned[owner].push(child);
    }
    for ((parent, center), kids) in parents.iter().zip(&centers).zip(&owned) {
        let kids: Vec<&Heading> = kids.iter().map(|i| &headings[*i]).collect();
        if kids.len() < 2 || kids.windows(2).any(|w| w[0].stop != w[1].start) {
            return None;
        }
        let (first, last) = (kids[0], kids[kids.len() - 1]);
        let pitch = geom::smallest(kids.windows(2).map(|w| w[1].center - w[0].center))?;
        if (center - (first.center + last.center) / 2.0).abs() > (1.25 * em).min(0.22 * pitch) {
            return None;
        }
        let b = &parent.bbox;
        let is_over_one =
            |k: &&Heading| (center - k.center).abs() < 0.45 * em && tracks[k.start] <= b[0] && b[2] <= tracks[k.stop];
        if rails.is_empty() && kids.iter().any(is_over_one)
            || b[0] < tracks[first.start] - 0.25
            || b[2] > tracks[last.stop] + 0.25
        {
            return None;
        }
    }
    Some(owned)
}

struct Head {
    levels: usize,
    specs: Vec<Spec>,
    /// Groups of columns with a rule below their heading.
    ruled: BTreeSet<(usize, usize)>,
}

fn read_head(head: &[Row], tracks: &[f64], strokes: &[Stroke], bottom: f64, em: f64) -> Option<Head> {
    let (last, upper) = head.split_last()?;
    let leaves = slots(last, tracks).filter(|leaves| leaves.len() >= 2)?;
    let cols = tracks.len() - 1;
    let leaf = |(i, t): (&usize, &&Token)| Heading {
        start: *i,
        stop: i + 1,
        level: 0,
        center: geom::center_x(&t.bbox),
        parent: None,
    };
    let mut headings: Vec<Heading> = leaves.iter().map(leaf).collect();
    let mut active: Vec<usize> = (0..headings.len()).collect();
    let stubs: BTreeSet<usize> = (0..cols).filter(|c| !leaves.contains_key(c)).collect();
    let mut stub_text = BTreeSet::new();
    let mut separators = vec![bottom];
    let mut ruled = BTreeSet::new();
    let mut layer_top = last.bbox[1];
    for row in upper.iter().rev() {
        let mut parents: Vec<&Token> = Vec::new();
        for t in &row.tokens {
            let col = tracks.partition_point(|x| *x <= geom::center_x(&t.bbox)).checked_sub(1);
            let is_stub = col
                .filter(|c| stubs.contains(c) && tracks[*c] - 0.25 <= t.bbox[0] && t.bbox[2] <= tracks[c + 1] + 0.25);
            match is_stub {
                Some(col) if !stub_text.insert(col) => return None,
                Some(_) => {}
                None => parents.push(t),
            }
        }
        if parents.is_empty() {
            continue;
        }
        if separators.len() == 1
            && let Some(occupied) = slots(row, tracks).filter(|s| !s.is_empty())
        {
            // The first line of headings that go on in the next one.
            let goes_on = |(col, t): (&usize, &&Token)| {
                let double = |t: &Token| t.bbox[0] + t.bbox[2];
                stubs.contains(col)
                    || leaves.get(col).is_some_and(|leaf| (double(t) - leaf.bbox[0] - leaf.bbox[2]).abs() <= 0.9 * em)
            };
            if parents.len() >= 2 && occupied.iter().all(goes_on) {
                layer_top = row.bbox[1];
                continue;
            }
        }
        let parent_bottom = geom::largest(parents.iter().map(|t| t.bbox[3]))?;
        if parent_bottom >= layer_top {
            return None;
        }
        let is_between = |r: &&Stroke| r.is_horizontal && parent_bottom <= r.at && r.at <= layer_top && r.length() > em;
        let rails: Vec<&Stroke> = strokes.iter().filter(is_between).collect();
        let places = || rails.iter().map(|r| r.at);
        if geom::largest(places()).unwrap_or(0.0) - geom::smallest(places()).unwrap_or(0.0) > 0.15 * em {
            return None;
        }
        let owned = children(&parents, &headings, &active, tracks, &rails, em)?;
        let level = separators.len();
        separators.push(if rails.is_empty() { (parent_bottom + layer_top) / 2.0 } else { geom::median(places()) });
        active.clear();
        for (token, kids) in parents.iter().zip(owned) {
            kids.iter().for_each(|i| headings[*i].parent = Some(level));
            let (start, stop) = (headings[kids[0]].start, headings[kids[kids.len() - 1]].stop);
            if !rails.is_empty() {
                ruled.insert((start, stop));
            }
            active.push(headings.len());
            headings.push(Heading { start, stop, level, center: geom::center_x(&token.bbox), parent: None });
        }
        layer_top = geom::smallest(parents.iter().map(|p| p.bbox[1]))?;
    }
    let levels = separators.len();
    if levels < 2 {
        return None;
    }
    separators.push(0.0);
    let ys: Vec<f64> = separators.into_iter().rev().collect();
    let cell = |h: &Heading| {
        let (top, end) = (levels - h.parent.unwrap_or(levels), levels - h.level);
        Spec {
            row: top,
            col: h.start,
            rowspan: end - top,
            colspan: h.stop - h.start,
            bbox: [tracks[h.start], ys[top], tracks[h.stop], ys[end]],
        }
    };
    let mut specs: Vec<Spec> = headings.iter().map(cell).collect();
    let stub = |c: &usize| Spec { rowspan: levels, ..Spec::single(0, *c, [tracks[*c], 0.0, tracks[c + 1], bottom]) };
    specs.extend(stubs.iter().map(stub));
    Some(Head { levels, specs, ruled })
}

/// The columns by the rows that have a token in each.
fn data_tracks(rows: &[Row], width: f64, em: f64) -> Option<Vec<f64>> {
    let mut counts: Vec<(usize, usize)> = Vec::new();
    for row in rows {
        match counts.iter_mut().find(|(count, _)| *count == row.tokens.len()) {
            Some((_, rows)) => *rows += 1,
            None => counts.push((row.tokens.len(), 1)),
        }
    }
    let (cols, most) = geom::first_max(counts.iter().copied(), |(_, rows)| *rows as f64)?;
    if !(3..=20).contains(&cols)
        || (most as f64) < (0.65 * rows.len() as f64).max(3.0)
        || counts.iter().any(|(count, _)| *count != 1 && *count != cols)
    {
        return None;
    }
    let full: Vec<&Row> = rows.iter().filter(|r| r.tokens.len() == cols).collect();
    let mut tracks = vec![0.0];
    for col in 0..cols - 1 {
        let left = geom::largest(full.iter().map(|r| r.tokens[col].bbox[2]))?;
        let right = geom::smallest(full.iter().map(|r| r.tokens[col + 1].bbox[0]))?;
        if right - left < 0.35 * em {
            return None;
        }
        tracks.push((left + right) / 2.0);
    }
    tracks.push(width);
    Some(tracks)
}

/// Whether the labels after a section's title end at different places.
fn has_ragged_labels(rows: &[Row], at: usize, edges: &[f64], rails: &[f64], cols: usize, em: f64) -> bool {
    let label = |i: usize| &rows[i].tokens[0].bbox;
    let (first, second) = (label(at + 1), label(at + 2));
    let (mut low, mut high) = (first[2].min(second[2]), first[2].max(second[2]));
    if high - low >= 0.6 * em {
        return true;
    }
    if rails.contains(&edges[at + 1]) || rails.contains(&edges[at + 2]) {
        return false;
    }
    let (mut left, mut right) = (first[0].min(second[0]), first[0].max(second[0]));
    let indent = rows[at].bbox[0] + 0.5 * em;
    for i in at + 3..rows.len() {
        if rails.contains(&edges[i]) || rows[i].tokens.len() != cols {
            break;
        }
        let b = label(i);
        (left, right) = (left.min(b[0]), right.max(b[0]));
        if left < indent || right - left > 0.25 * em {
            break;
        }
        (low, high) = (low.min(b[2]), high.max(b[2]));
        if high - low >= 0.6 * em {
            return true;
        }
    }
    false
}

fn body(rows: &[Row], rails: &[f64], tracks: &[f64], height: f64, em: f64, first_row: usize) -> Option<Vec<Spec>> {
    let cols = tracks.len() - 1;
    if rails.len() == 1 {
        let slots: Vec<Slots> = rows.iter().map(|r| r.tokens.iter().enumerate().collect()).collect();
        if is_prose(&slots, cols, em) {
            return None;
        }
    }
    let mut edges = vec![rails[0]];
    for pair in rows.windows(2) {
        let (bottom, top) = (pair[0].bbox[3], pair[1].bbox[1]);
        if bottom > top + 0.25 {
            return None;
        }
        let start = 1 + rails[1..].partition_point(|y| *y < bottom - 0.25);
        let stop = start + rails[start..].partition_point(|y| *y <= top + 0.25);
        match stop - start {
            0 => edges.push((bottom + top) / 2.0),
            1 => edges.push(rails[start]),
            _ => return None,
        }
    }
    edges.push(height);
    if !rails.iter().all(|y| edges.contains(y)) {
        return None;
    }
    let mut specs = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let (y, end) = (edges[i], edges[i + 1]);
        if row.tokens.len() == 1 {
            if i + 2 >= rows.len()
                || rows[i + 1..i + 3].iter().any(|r| r.tokens.len() != cols)
                || row.bbox[0] >= tracks[1]
                || end - y > 3.0 * em
            {
                return None;
            }
            if rails.contains(&y) {
                specs.push(Spec { colspan: cols, ..Spec::single(i + first_row, 0, [0.0, y, tracks[cols], end]) });
                continue;
            }
            let (a, b) = (rows[i + 1].tokens[0].bbox[0], rows[i + 2].tokens[0].bbox[0]);
            if row.bbox[2] >= tracks[1]
                || a.min(b) < row.bbox[0] + 0.5 * em
                || (a - b).abs() > 0.25 * em
                || !has_ragged_labels(rows, i, &edges, rails, cols, em)
            {
                return None;
            }
        }
        specs.extend(candidate::plain_grid(tracks, &[y, end], i + first_row));
    }
    Some(specs)
}

/// The grid of such a table, better than `previous` if there is one.
pub fn build(input: &Input, text: &Text, previous: Option<&Candidate>) -> Option<Candidate> {
    if text.rows.len() < 5 || input.rules.len() < 3 {
        return None;
    }
    let [width, height] = input.size();
    let strokes = input.strokes();
    let em = text.em;
    if strokes.iter().any(|r| !r.is_horizontal && em < r.at && r.at < width - em) {
        return None;
    }
    let full = distinct(strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.95 * width).map(|r| r.at));
    if full.len() < 3 || full[0] > 0.4 * em || height - full[full.len() - 1] > 0.4 * em {
        return None;
    }
    let mut inner = &full[1..full.len() - 1];
    let top = geom::smallest(text.rows.iter().map(|r| r.bbox[1]))?;
    let bottom = geom::largest(text.rows.iter().map(|r| r.bbox[3]))?;
    // Double rules at the edges.
    if inner[0] - full[0] <= 0.45 * em && inner[0] < top {
        inner = &inner[1..];
    }
    if let Some((last, rest)) = inner.split_last()
        && full[full.len() - 1] - last <= 0.45 * em
        && *last > bottom
    {
        inner = rest;
    }
    let cut = *inner.first()?;
    let head_count = text.rows[..5].iter().filter(|r| r.bbox[3] <= cut + 0.25).count();
    if !(2..=4).contains(&head_count) || text.rows[head_count].bbox[1] < cut - 0.25 {
        return None;
    }
    let (head_rows, body_rows) = text.rows.split_at(head_count);
    let tracks = data_tracks(body_rows, width, em)?;
    let mut head = read_head(head_rows, &tracks, &strokes, cut, em)?;
    let (rows, cols) = (head.levels + body_rows.len(), tracks.len() - 1);
    if previous.is_some_and(|p| p.cols != cols || p.rows > rows || p.rows == rows && head.ruled.is_empty()) {
        return None;
    }
    head.specs.extend(body(body_rows, inner, &tracks, height, em, head.levels)?);
    let options = Options {
        issues: vec!["evidence=column_group_hierarchy"],
        needs_whole_tokens: true,
        aligns_rowspans: true,
        uses_index: true,
        ..Options::default()
    };
    let found = candidate::build(Origin::SparseMultiline, rows, cols, &head.specs, text, options)
        .filter(Candidate::is_exact)?;
    previous.is_none_or(|p| keeps_grid(&found, p, &head)).then_some(found)
}

/// Whether the grid only adds groups of columns to the one before.
fn keeps_grid(found: &Candidate, previous: &Candidate, head: &Head) -> bool {
    let offset = found.rows - previous.rows;
    let by_sources: HashMap<&[usize], &Cell> =
        found.cells.iter().filter(|c| !c.sources.is_empty()).map(|c| (&c.sources[..], c)).collect();
    let mut is_wider = false;
    for old in &previous.cells {
        let s = &old.spec;
        if old.sources.is_empty() || offset > 0 && s.row + offset < head.levels {
            continue;
        }
        let Some(new) = by_sources.get(&old.sources[..]) else { return false };
        let n = &new.spec;
        if new.content != old.content || n.row != s.row + offset || n.rowspan != s.rowspan {
            return false;
        }
        let is_section = offset > 0 && n.row >= head.levels && n.colspan == found.cols && s.col == 0 && n.col == 0;
        if (n.col, n.colspan) == (s.col, s.colspan) || is_section {
            continue;
        }
        let end = n.col + n.colspan;
        if n.row >= head.levels || !head.ruled.contains(&(n.col, end)) || !(n.col <= s.col && s.col + s.colspan <= end)
        {
            return false;
        }
        is_wider = true;
    }
    offset > 0 || is_wider
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_come_from_full_rows() {
        let token = |x: f64| Token { text: "1".into(), bbox: [x, 0.0, x + 5.0, 9.0], glyphs: vec![], sources: vec![] };
        let row = |xs: &[f64]| Row {
            index: 0,
            bbox: [0.0, 0.0, 99.0, 9.0],
            tokens: xs.iter().map(|x| token(*x)).collect(),
            glyphs: vec![],
        };
        let rows = [row(&[0.0, 20.0, 40.0]), row(&[1.0, 21.0, 41.0]), row(&[0.0, 20.0, 40.0]), row(&[2.0])];
        assert_eq!(data_tracks(&rows, 60.0, 9.0), Some(vec![0.0, 13.0, 33.0, 60.0]));
        assert_eq!(data_tracks(&rows[1..], 60.0, 9.0), None);
    }
}

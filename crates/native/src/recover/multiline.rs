//! Tables whose rows have several lines, held together by a key, by rules or
//! by filled bands: the second half of `sparse_multiline.py`.

use std::collections::{BTreeMap, BTreeSet};

use super::candidate::{self, Candidate, Options, Origin, Spec, plain_grid};
use super::columns::{self, Columns, Kind, occupancy};
use super::corridors::{corridors, interleaves};
use super::hybrid::split_head;
use super::text::{Row, Text};
use super::{Input, Stroke, distinct, drawn_across, grouped, rises};
use crate::geom;

/// Where the head ends.
fn head_bottom(text: &Text, columns: &Columns, strokes: &[Stroke], size: [f64; 2]) -> Option<f64> {
    let rows = &text.rows;
    if rows.len() < 3 {
        return None;
    }
    let center = |r: &Row| geom::center_y(&r.bbox);
    let first_full = rows[1..].iter().position(|r| r.tokens.len() == columns.count()).map_or(1, |i| i + 1);
    let above =
        strokes.iter().filter(|r| columns::is_inner_rule(r, size[0], size[1]) && r.at < center(&rows[first_full]));
    let at = match geom::largest(above.map(|r| r.at)) {
        Some(at) => at,
        None if columns.kind != Kind::Ruled => return Some((center(&rows[0]) + center(&rows[1])) / 2.0),
        None => (center(&rows[first_full - 1]) + center(&rows[first_full])) / 2.0,
    };
    (rows[0].bbox[3] - 0.5 <= at && at <= rows[rows.len() - 1].bbox[1] + 0.5).then_some(at)
}

/// The column that begins each row of the table and how often it does.
fn key_column(occupied: &[&BTreeSet<usize>], cols: usize) -> (usize, usize) {
    let stat = |col: usize| {
        let flags: Vec<bool> = occupied.iter().map(|o| o.contains(&col)).collect();
        let runs = flags.chunk_by(|a, b| a == b).filter(|run| run[0]).count();
        (col, runs, flags.iter().filter(|f| **f).count())
    };
    let stats: Vec<(usize, usize, usize)> = (0..cols).map(stat).collect();
    let (_, runs, count) = stats[0];
    if count >= (0.8 * occupied.len() as f64).ceil() as usize {
        return (0, runs);
    }
    let by_rank = |s: &&(usize, usize, usize)| (s.2, std::cmp::Reverse(s.0));
    let repeated: Vec<&(usize, usize, usize)> = stats.iter().filter(|s| s.1 >= 3).collect();
    let most = stats.iter().map(|s| s.2).max().unwrap_or(0) as f64;
    let dense = repeated.iter().find(|s| s.2 as f64 >= 0.6 * most).copied();
    let found = dense.or_else(|| repeated.iter().copied().max_by_key(|s| (s.1, by_rank(s))));
    match found.or_else(|| if count >= 2 { None } else { stats.iter().max_by_key(by_rank) }) {
        Some(found) => (found.0, found.1),
        None => (0, runs),
    }
}

type Occupancy = BTreeMap<usize, BTreeSet<usize>>;

/// Rows of text that form one row of the table each, by the rows with a key.
/// `by_runs` takes keys in rows next to each other as one.
fn split_by_keys(rows: &[&Row], key: usize, occupied: &Occupancy, by_runs: bool) -> Vec<Vec<usize>> {
    let has_key: Vec<usize> = (0..rows.len()).filter(|i| occupied[&rows[*i].index].contains(&key)).collect();
    let anchors: Vec<usize> =
        if by_runs { has_key.chunk_by(|a, b| b - a == 1).map(|run| run[0]).collect() } else { has_key };
    if anchors.is_empty() {
        return Vec::new();
    }
    // A key may stand beside the middle of three lines.
    let mut centered = BTreeMap::new();
    for (owner, &at) in anchors.iter().enumerate().filter(|(_, at)| !by_runs && **at > 0 && **at + 1 < rows.len()) {
        let (above, own, below) = (rows[at - 1], rows[at], rows[at + 1]);
        let columns = &occupied[&above.index];
        let center = |r: &Row| geom::center_y(&r.bbox);
        if !columns.is_empty()
            && *columns == occupied[&below.index]
            && columns.is_disjoint(&occupied[&own.index])
            && (center(above) + center(below) - 2.0 * center(own)).abs() <= 0.5 * geom::height(&own.bbox)
        {
            centered.insert(at - 1, owner);
        }
    }
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); anchors.len()];
    for (at, row) in rows.iter().enumerate() {
        let owner = anchors.partition_point(|a| *a <= at).saturating_sub(1);
        groups[centered.get(&at).copied().unwrap_or(owner)].push(row.index);
    }
    groups.retain(|g| !g.is_empty());
    groups
}

/// Whether lines beside each other ended up in different rows.
fn splits_interleaved(rows: &[&Row], groups: &[Vec<usize>], occupied: &Occupancy, em: f64) -> bool {
    if groups.len() < 2 {
        return false;
    }
    let by_index: BTreeMap<usize, &Row> = rows.iter().map(|r| (r.index, *r)).collect();
    let meets = |a: &usize, b: &usize| interleaves(by_index[a], by_index[b], occupied, em);
    if groups.windows(2).any(|w| w[0].iter().any(|a| w[1].iter().any(|b| meets(a, b)))) {
        return true;
    }
    let owner = |r: &Row| groups.iter().rposition(|g| g.contains(&r.index));
    let overlap = |a: &Row, b: &Row| a.bbox[3].min(b.bbox[3]) - a.bbox[1].max(b.bbox[1]) >= 0.2 * em;
    rows.windows(3).any(|w| {
        let (upper, middle, lower) = (w[0], w[1], w[2]);
        if owner(upper) == owner(middle) && owner(middle) == owner(lower) {
            return false;
        }
        let (above, center, below) = (&occupied[&upper.index], &occupied[&middle.index], &occupied[&lower.index]);
        center.iter().any(|c| !above.contains(c) && !below.contains(c))
            && above.iter().any(|c| below.contains(c) && !center.contains(c))
            && overlap(upper, middle)
            && overlap(lower, middle)
    })
}

/// A row of the table with its rows of text.
struct Record {
    rows: Vec<usize>,
    top: f64,
    bottom: f64,
    occupied: BTreeSet<usize>,
}

struct Body<'a> {
    records: Vec<Record>,
    key: usize,
    /// The rows of text between two rules.
    bands: Vec<Vec<&'a Row>>,
}

fn read_body<'a>(
    text: &'a Text,
    columns: &Columns,
    strokes: &[Stroke],
    head_bottom: f64,
    [width, height]: [f64; 2],
) -> Option<Body<'a>> {
    let center = |r: &Row| geom::center_y(&r.bbox);
    let rows: Vec<&Row> = text.rows.iter().filter(|r| center(r) > head_bottom).collect();
    if rows.len() < 2 {
        return None;
    }
    let occupied: Occupancy = rows.iter().map(|r| (r.index, occupancy(text, r, &columns.tracks))).collect();
    let in_order: Vec<&BTreeSet<usize>> = rows.iter().map(|r| &occupied[&r.index]).collect();
    let rules: Vec<f64> = strokes.iter().filter(|r| columns::is_inner_rule(r, width, height)).map(|r| r.at).collect();
    let last = center(rows[rows.len() - 1]);
    if columns.kind == Kind::Ruled && !rules.iter().any(|y| head_bottom + 0.5 < *y && *y < last) {
        let is_last_only = |o: &BTreeSet<usize>| o.len() == 1 && o.contains(&(columns.count() - 1));
        let (mut is_seen, mut has_gap) = (false, false);
        for o in &in_order {
            if o.contains(&0) {
                if is_seen && has_gap {
                    return None;
                }
                is_seen = true;
            } else if is_seen && !is_last_only(o) {
                has_gap = true;
            }
        }
    }
    let (key, runs) = key_column(&in_order, columns.count());
    let by_runs = columns.kind == Kind::Keyed;
    if by_runs {
        let flags: Vec<bool> = in_order.iter().map(|o| o.contains(&key)).collect();
        let lengths = |wanted: bool| -> Vec<f64> {
            flags.chunk_by(|a, b| a == b).filter(|run| run[0] == wanted).map(|run| run.len() as f64).collect()
        };
        let (keys, gaps) = (lengths(true), lengths(false));
        if runs < 3 || geom::median(keys) > 2.0 || gaps.is_empty() || geom::median(gaps) < 2.0 {
            return None;
        }
    }
    let edges = distinct(rules.into_iter().filter(|y| *y > head_bottom + 0.5).chain([head_bottom, height]));
    let (mut bands, mut groups) = (Vec::new(), Vec::new());
    for edge in edges.windows(2).filter(|w| w[1] - w[0] > 0.5) {
        let band: Vec<&Row> = rows.iter().copied().filter(|r| edge[0] <= center(r) && center(r) <= edge[1]).collect();
        if band.is_empty() {
            continue;
        }
        let found = split_by_keys(&band, key, &occupied, by_runs);
        if columns.kind == Kind::Ruled && splits_interleaved(&band, &found, &occupied, text.em) {
            return None;
        }
        groups.extend(found);
        bands.push(band);
    }
    if groups.len() < 2 {
        return None;
    }
    let extent = |group: &Vec<usize>| {
        let boxes = || rows.iter().filter(|r| group.contains(&r.index)).map(|r| &r.bbox);
        Some((geom::smallest(boxes().map(|b| b[1]))?, geom::largest(boxes().map(|b| b[3]))?))
    };
    let extents: Vec<(f64, f64)> = groups.iter().map(extent).collect::<Option<_>>()?;
    let mut ys = vec![head_bottom];
    ys.extend(extents.windows(2).map(|w| {
        let (a, b) = (w[0], w[1]);
        if a.1 <= b.0 { (a.1 + b.0) / 2.0 } else { ((a.0 + a.1) / 2.0 + (b.0 + b.1) / 2.0) / 2.0 }
    }));
    ys.push(height);
    if !rises(&ys) {
        return None;
    }
    let record = |(i, rows): (usize, Vec<usize>)| {
        let occupied = rows.iter().flat_map(|r| occupied[r].iter().copied()).collect();
        Record { rows, top: ys[i], bottom: ys[i + 1], occupied }
    };
    Some(Body { records: groups.into_iter().enumerate().map(record).collect(), key, bands })
}

/// The rule between two layers of the head.
fn head_rule(text: &Text, strokes: &[Stroke], head_bottom: f64, width: f64) -> Option<f64> {
    let head: Vec<&Row> = text.rows.iter().filter(|r| geom::center_y(&r.bbox) < head_bottom).collect();
    if head.len() < 2 {
        return None;
    }
    let mut rules: Vec<&Stroke> = strokes
        .iter()
        .filter(|r| {
            r.is_horizontal && r.length() >= 0.2 * width && head[0].bbox[3] - 0.5 < r.at && r.at < head_bottom - 0.5
        })
        .collect();
    let distance = |r: &Stroke| (r.at - head_bottom / 2.0).abs();
    rules.sort_by(|a, b| geom::order(b.length(), a.length()).then(geom::order(distance(a), distance(b))));
    rules.first().map(|r| r.at)
}

fn double_head(text: &Text, tracks: &[f64], bottom: f64, rule: f64, strokes: &[Stroke]) -> Option<Vec<Spec>> {
    let tolerance = (0.25 * text.em).max(1.0);
    let drawn: Vec<f64> = tracks.windows(2).map(|w| drawn_across(strokes, rule, w[0], w[1], tolerance)).collect();
    let center = |r: &&Row| geom::center_y(&r.bbox);
    let lower = text.rows.iter().filter(|r| rule < center(r) && center(r) < bottom);
    let occupied: BTreeSet<usize> = lower.flat_map(|r| occupancy(text, r, tracks)).collect();
    let upper = text.rows.iter().filter(|r| (0.0..=rule).contains(&center(r)));
    let tops: Vec<f64> = upper.flat_map(|r| &r.tokens).map(|t| geom::center_x(&t.bbox)).collect();
    split_head(tracks, [0.0, rule, bottom], &drawn, &occupied, &tops, true)
}

fn body_specs(columns: &Columns, body: &Body, first_row: usize) -> Vec<Spec> {
    let (tracks, records) = (&columns.tracks, &body.records);
    // With filled bands, a first cell reaches down to the next one.
    let mut spans: BTreeMap<usize, usize> = BTreeMap::new();
    if columns.kind == Kind::Filled && body.key > 0 {
        let starts: Vec<usize> = (0..records.len()).filter(|i| records[*i].occupied_first()).collect();
        for (i, &start) in starts.iter().enumerate() {
            spans.insert(start, starts.get(i + 1).copied().unwrap_or(records.len()) - start);
        }
    }
    let first_spanned = spans.keys().next().copied().unwrap_or(usize::MAX);
    let mut specs = Vec::new();
    for (i, record) in records.iter().enumerate() {
        if let Some(&rowspan) = spans.get(&i) {
            let bottom = records[i + rowspan - 1].bottom;
            specs.push(Spec { rowspan, ..Spec::single(first_row + i, 0, [tracks[0], record.top, tracks[1], bottom]) });
        } else if i < first_spanned {
            specs.push(Spec::single(first_row + i, 0, [tracks[0], record.top, tracks[1], record.bottom]));
        }
        let cell = |c: usize| Spec::single(first_row + i, c, [tracks[c], record.top, tracks[c + 1], record.bottom]);
        specs.extend((1..columns.count()).map(cell));
    }
    specs
}

impl Record {
    fn occupied_first(&self) -> bool {
        self.occupied.contains(&0)
    }
}

/// Whether there is a free space inside of a column, so that it is two.
fn misses_corridor(columns: &Columns, text: &Text, units: &[Vec<&Row>]) -> bool {
    let tracks = &columns.tracks;
    let tolerance = (0.03 * text.width).max(0.15);
    let found = corridors(text, tracks[tracks.len() - 1], units);
    tracks.windows(2).enumerate().any(|(col, w)| {
        let left = if columns.physical.contains(&col) { w[0] + tolerance } else { w[0] };
        let right = if columns.physical.contains(&(col + 1)) { w[1] - tolerance } else { w[1] };
        found.iter().any(|(start, end)| left < *start && *end < right)
    })
}

/// Whether first cells may reach over several rows.
fn has_unclear_labels(records: &[Record]) -> bool {
    let labelled: Vec<bool> = records.iter().map(Record::occupied_first).collect();
    labelled.chunk_by(|a, b| a == b).filter(|run| run[0]).count() > 1
}

fn by_records(input: &Input, text: &Text) -> Option<Candidate> {
    let size = input.size();
    let strokes = input.strokes();
    let columns = Columns::new(input, text, &strokes)?;
    let bottom = head_bottom(text, &columns, &strokes, size)?;
    if columns::has_formula(text, bottom) {
        return None;
    }
    let body = read_body(text, &columns, &strokes, bottom, size)?;
    let units: Vec<Vec<&Row>> = if columns.kind == Kind::Ruled {
        body.bands.clone()
    } else {
        body.records.iter().map(|r| r.rows.iter().map(|i| &text.rows[*i]).collect()).collect()
    };
    if misses_corridor(&columns, text, &units)
        || columns.kind != Kind::Filled && has_unclear_labels(&body.records)
        || !columns::has_stable_gutters(text, &columns.tracks, &columns.physical, bottom)
    {
        return None;
    }
    let rule = head_rule(text, &strokes, bottom, size[0]);
    let mut specs = match rule {
        None => plain_grid(&columns.tracks, &[0.0, bottom], 0),
        Some(rule) => double_head(text, &columns.tracks, bottom, rule, &strokes)?,
    };
    let head_rows = if rule.is_some() { 2 } else { 1 };
    specs.extend(body_specs(&columns, &body, head_rows));
    let options = Options { issues: vec![columns.kind.evidence()], uses_index: true, ..Options::default() };
    let rows = head_rows + body.records.len();
    let found = candidate::build(Origin::SparseMultiline, rows, columns.count(), &specs, text, options)
        .filter(Candidate::is_sound)?;
    (columns.kind != Kind::Keyed || body.records.len() >= 3).then_some(found)
}

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    by_records(input, text).or_else(|| grouped::build(input, text))
}

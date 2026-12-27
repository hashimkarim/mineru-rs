//! Tables with few rules whose rows of text have the same columns: the port
//! of `sparse_hybrid.py`.

use std::collections::{BTreeMap, BTreeSet};

use super::candidate::{self, Candidate, Options, Origin, Spec, plain_grid};
use super::columns::{middle_tracks, occupancy};
use super::text::{Row, Text};
use super::{Input, Stroke, clusters, covered, distinct, drawn_across, rises};
use crate::geom::{self, BBox};

/// The share of rows that has to have text in a column.
const SUPPORT: f64 = 0.6;

struct Hypothesis {
    evidence: &'static str,
    tracks: Vec<f64>,
    /// The tracks that are drawn.
    physical: BTreeSet<usize>,
    reliability: f64,
}

/// The rows below the head, which have the same number of tokens.
struct Body {
    cols: usize,
    start: usize,
    rows: std::ops::Range<usize>,
}

/// The tracks that vertical rules show, with how much of them is drawn.
fn vertical_tracks(strokes: &[Stroke], size: [f64; 2], tolerance: f64) -> (Vec<f64>, Vec<(f64, f64)>) {
    let [width, height] = size;
    let vertical: Vec<&Stroke> = strokes.iter().filter(|r| !r.is_horizontal).collect();
    let mut drawn: Vec<(f64, f64)> = Vec::new();
    for (at, _) in clusters(vertical.iter().map(|r| r.at), tolerance) {
        let near = vertical.iter().filter(|r| (r.at - at).abs() <= tolerance);
        let share = covered(&near.map(|r| (r.start, r.end)).collect::<Vec<_>>(), 0.0, height);
        if share < 0.75 {
            continue;
        }
        let at = if at <= tolerance {
            0.0
        } else if width - at <= tolerance {
            width
        } else {
            at
        };
        match drawn.iter_mut().find(|(x, _)| *x == at) {
            Some((_, known)) => *known = known.max(share),
            None => drawn.push((at, share)),
        }
    }
    (distinct(drawn.iter().map(|(x, _)| *x).chain([0.0, width])), drawn)
}

/// The edges of thin rectangles and of filled cells of the head.
fn rectangle_edges(input: &Input, text: &Text, tolerance: f64) -> Vec<f64> {
    let [width, height] = input.size();
    let em = text.em;
    let head = (0.3 * height).min(3.0 * em);
    let boxes = input.paths.iter().filter(|p| p.segments == 5 && (p.filled || p.stroked));
    let boxes = boxes.filter_map(|p| input.local(&geom::coerce(p.bbox)?));
    let is_edge = |b: &BBox| {
        let is_thin = geom::height(b) <= (0.4 * em).max(1.5);
        let is_head = b[1] <= head && geom::height(b) <= 3.0 * em;
        geom::width(b) >= 2.0 * text.width && (is_thin || is_head)
    };
    let edges = boxes.filter(is_edge).flat_map(|b| [b[0].max(0.0), b[2].min(width)]);
    let supported = clusters(edges, tolerance)
        .into_iter()
        .filter(|(x, members)| members.len() >= 2 || *x <= tolerance || width - x <= tolerance);
    distinct(supported.map(|(x, _)| x).chain([0.0, width]))
}

fn body(text: &Text) -> Option<Body> {
    let mut rows: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (at, row) in text.rows.iter().enumerate().filter(|(_, r)| r.tokens.len() >= 2) {
        rows.entry(row.tokens.len()).or_default().push(at);
    }
    let run = |(cols, rows): (&usize, &Vec<usize>)| {
        // The longest run of rows without others between, the last of these.
        let run = rows.chunk_by(|a, b| b - a == 1).max_by_key(|run| run.len())?;
        (run.len() >= 2).then(|| (run.len(), rows.len(), *cols, run[0]))
    };
    let (count, _, cols, start) = rows.iter().filter_map(run).max()?;
    Some(Body { cols, start, rows: start..start + count })
}

/// The least and the mean share of the rows that have text in a column, if
/// that is enough.
fn support(text: &Text, tracks: &[f64], start: usize) -> Option<f64> {
    let rows = &text.rows[start..];
    let cols = tracks.len() - 1;
    if rows.len() < 2 || cols < 2 {
        return None;
    }
    let occupied: Vec<BTreeSet<usize>> = rows.iter().map(|r| occupancy(text, r, tracks)).collect();
    let least = (SUPPORT * cols as f64).ceil().max(2.0) as usize;
    if occupied.iter().any(|o| o.len() < least) {
        return None;
    }
    let mut keys: Vec<(usize, usize)> = Vec::new();
    for key in occupied.iter().filter_map(|o| o.first()) {
        match keys.iter_mut().find(|(col, _)| col == key) {
            Some((_, count)) => *count += 1,
            None => keys.push((*key, 1)),
        }
    }
    let (key, _) = geom::first_max(keys, |(_, count)| *count as f64)?;
    let share = |col: usize| occupied.iter().filter(|o| o.contains(&col)).count() as f64 / rows.len() as f64;
    let shares: Vec<f64> = (0..cols).map(share).collect();
    let mean = pyext::exact_mean(&shares);
    let is_enough = share(key) >= SUPPORT && shares.iter().all(|s| *s >= SUPPORT) && mean >= 0.8;
    is_enough.then_some(mean)
}

/// Lines between the rows of text, on rules where there are some.
fn row_tracks(text: &Text, strokes: &[Stroke], height: f64) -> Option<Vec<f64>> {
    if text.rows.len() < 2 {
        return None;
    }
    let mut tracks = vec![0.0];
    for pair in text.rows.windows(2) {
        let (upper, lower) = (&pair[0].bbox, &pair[1].bbox);
        let is_between = |r: &&Stroke| r.is_horizontal && upper[3] - 0.5 <= r.at && r.at <= lower[1] + 0.5;
        let rule = geom::first_max(strokes.iter().filter(is_between), |r| r.length());
        tracks.push(rule.map_or((geom::center_y(upper) + geom::center_y(lower)) / 2.0, |r| r.at));
    }
    tracks.push(height);
    rises(&tracks).then_some(tracks)
}

/// The cells of a head of two rows. A column without a rule between them has
/// one cell.
fn double_head(text: &Text, xs: &[f64], ys: &[f64], strokes: &[Stroke], tolerance: f64) -> Option<Vec<Spec>> {
    let cols = xs.len() - 1;
    let drawn: Vec<f64> = (0..cols).map(|c| drawn_across(strokes, ys[1], xs[c], xs[c + 1], tolerance)).collect();
    let (upper, lower) = (&text.rows[0], &text.rows[1]);
    let occupied = occupancy(text, lower, xs);
    let place = |b: &BBox| super::band(xs, geom::center_x(b));
    let tops: Vec<f64> = upper
        .tokens
        .iter()
        .filter(|t| place(&t.bbox).is_some_and(|c| drawn[c] > 0.2))
        .map(|t| geom::center_x(&t.bbox))
        .collect();
    split_head(xs, [ys[0], ys[1], ys[2]], &drawn, &occupied, &tops, false)
}

/// Puts headings over the columns that are nearest to them. `tops` are their
/// centres; `may_miss` allows headings without columns.
pub fn split_head(
    xs: &[f64],
    ys: [f64; 3],
    drawn: &[f64],
    occupied: &BTreeSet<usize>,
    tops: &[f64],
    may_miss: bool,
) -> Option<Vec<Spec>> {
    if drawn.iter().any(|share| 0.2 < *share && *share < 0.8) {
        return None;
    }
    let (split, whole): (Vec<usize>, Vec<usize>) = (0..drawn.len()).partition(|c| drawn[*c] > 0.2);
    let cell = |row: usize, col: usize| Spec::single(row, col, [xs[col], ys[row], xs[col + 1], ys[row + 1]]);
    let mut specs: Vec<Spec> =
        whole.iter().map(|c| Spec { rowspan: 2, ..Spec::single(0, *c, [xs[*c], ys[0], xs[c + 1], ys[2]]) }).collect();
    let mut groups: Vec<Vec<usize>> = vec![Vec::new(); tops.len()];
    for &col in split.iter().filter(|c| occupied.contains(c)) {
        let center = (xs[col] + xs[col + 1]) / 2.0;
        groups[geom::first_min(0..tops.len(), |i| (center - tops[*i]).abs())?].push(col);
    }
    let mut taken: BTreeSet<usize> = BTreeSet::new();
    for (center, group) in tops.iter().zip(&groups) {
        let (Some(first), Some(last)) = (group.first(), group.last()) else {
            if may_miss {
                continue;
            }
            return None;
        };
        if last - first + 1 != group.len() || !(xs[*first] <= *center && *center <= xs[last + 1]) {
            return None;
        }
        specs.push(Spec { colspan: group.len(), ..Spec::single(0, *first, [xs[*first], ys[0], xs[last + 1], ys[1]]) });
        taken.extend(group);
    }
    specs.extend(split.iter().filter(|c| !taken.contains(c)).map(|c| cell(0, *c)));
    specs.extend(split.iter().map(|c| cell(1, *c)));
    Some(specs)
}

/// Whether tokens are only split where a track is drawn between glyphs.
fn keeps_tokens(text: &Text, found: &Hypothesis, specs: &[Spec]) -> bool {
    let tolerance = (0.05 * text.width).max(0.25);
    let owner = |row: usize, col: usize| {
        let is_in = |s: &Spec| s.row <= row && row < s.row + s.rowspan && s.col <= col && col < s.col + s.colspan;
        specs.iter().rposition(is_in)
    };
    let crosses = |b: &BBox, x: f64| b[0] + tolerance < x && x < b[2] - tolerance;
    text.rows.iter().enumerate().all(|(row, r)| {
        r.tokens.iter().all(|t| {
            (1..found.tracks.len() - 1).all(|i| {
                let x = found.tracks[i];
                !crosses(&t.bbox, x)
                    || owner(row, i - 1) == owner(row, i)
                    || found.physical.contains(&i) && !t.glyphs.iter().any(|g| crosses(&text.glyphs[*g].bbox, x))
            })
        })
    })
}

fn fill(input: &Input, text: &Text, strokes: &[Stroke], found: &Hypothesis, start: usize) -> Option<Candidate> {
    let (xs, ys) = (&found.tracks, row_tracks(text, strokes, input.size()[1])?);
    let mean = support(text, xs, start)?;
    let mut specs = match start {
        0 => Vec::new(),
        1 => plain_grid(xs, &ys[..2], 0),
        2 => double_head(text, xs, &ys, strokes, (0.25 * text.em).max(1.0))?,
        _ => return None,
    };
    specs.extend(plain_grid(xs, &ys[start..], start));
    if !keeps_tokens(text, found, &specs) {
        return None;
    }
    let options = Options {
        structure: found.reliability,
        column_stability: mean.min(1.0),
        issues: vec![found.evidence],
        uses_index: true,
        ..Options::default()
    };
    candidate::build(Origin::SparseHybrid, ys.len() - 1, xs.len() - 1, &specs, text, options)
        .filter(Candidate::is_sound)
}

fn hypotheses(input: &Input, text: &Text, strokes: &[Stroke], body: &Body, tolerance: f64) -> Vec<Hypothesis> {
    let [width, height] = input.size();
    let (vertical, drawn) = vertical_tracks(strokes, [width, height], tolerance);
    let edges = rectangle_edges(input, text, tolerance);
    let snap = |x: f64| {
        if x <= tolerance {
            0.0
        } else if width - x <= tolerance {
            width
        } else {
            x
        }
    };
    let by_edges = distinct(edges.iter().map(|x| snap(*x)));
    let mut found = Vec::new();
    let cols = vertical.len() - 1;
    if cols >= 2 && (cols == body.cols || cols == body.cols + 1) && support(text, &vertical, body.start).is_some() {
        let inner = drawn.iter().filter(|(x, _)| tolerance < *x && *x < width - tolerance).map(|(_, share)| *share);
        let least = geom::smallest(inner).unwrap_or(1.0);
        found.push(Hypothesis {
            evidence: "evidence=vertical_text",
            tracks: vertical.clone(),
            physical: (1..cols).collect(),
            reliability: if cols == body.cols { 1.0 } else { least.min(1.0) },
        });
    }
    let cols = by_edges.len() - 1;
    if cols == body.cols && cols >= 2 && support(text, &by_edges, body.start).is_some() {
        found.push(Hypothesis {
            evidence: "evidence=rect_text",
            tracks: by_edges,
            physical: (1..cols).collect(),
            reliability: 1.0,
        });
    }
    if found.is_empty() {
        let rows: Vec<&Row> = text.rows[body.rows.clone()].iter().collect();
        if let Some(tracks) = middle_tracks(&rows, body.cols, width) {
            let is_drawn = |x: f64| vertical.iter().chain(&edges).any(|p| (x - p).abs() <= tolerance);
            found.push(Hypothesis {
                evidence: "evidence=text_network",
                physical: (1..tracks.len() - 1).filter(|i| is_drawn(tracks[*i])).collect(),
                tracks,
                reliability: 1.0,
            });
        }
    }
    // Two ways to the same tracks count once, the better one.
    let place =
        |h: &Hypothesis| -> Vec<f64> { h.tracks.iter().map(|x| pyext::round0(x / tolerance.max(0.1))).collect() };
    if found.len() == 2 && place(&found[0]) == place(&found[1]) {
        found.remove(usize::from(found[1].reliability <= found[0].reliability));
    }
    found
}

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    let size = input.size();
    let strokes = input.strokes();
    let tolerance = (0.25 * text.em).max(1.0);
    let long = strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.5 * size[0]).count();
    if long < 2 && vertical_tracks(&strokes, size, tolerance).0.len() < 3 {
        return None;
    }
    let body = body(text)?;
    let found = hypotheses(input, text, &strokes, &body, tolerance);
    let mut found = found.iter().filter_map(|h| fill(input, text, &strokes, h, body.start));
    let first = found.next()?;
    found.all(|other| other.topology() == first.topology()).then_some(first)
}

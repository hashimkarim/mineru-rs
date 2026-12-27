//! Grids whose cells are drawn, by rules or by rectangles: the port of
//! `vector.py`.

use std::cell::OnceCell;
use std::collections::{BTreeMap, BTreeSet};

use docvortex_core::tables;

use super::candidate::{self, Candidate, Options, Origin, Spec};
use super::text::{Row, Text};
use super::{Input, band, cluster, common, covered};
use crate::geom::{self, BBox, Size};
use crate::model::Rule;

pub const LINES: &str = "evidence=line_grid";
pub const RECTANGLES: &str = "evidence=rect_grid";
/// Every edge is either drawn or clearly absent.
pub const UNAMBIGUOUS: &str = "ambiguous_separator_ratio=0.0000";

pub const MAX_RULES: usize = 5000;
const MAX_TRACKS: usize = 200;
const MAX_CELLS: usize = 10_000;
/// The share of a cell's edge that has to be drawn.
const COVERED: f64 = 0.8;

const ACROSS: u8 = 0;
const DOWN: u8 = 1;

/// The direction, the place, the start and the end.
type Part = tables::Rule;

/// What the grid is drawn with.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Evidence {
    Lines,
    Rectangles,
}

/// Why there is no grid, as far as it matters for other ways to find one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Gate {
    /// Rows of text in one drawn row that look like rows of the table.
    MissingRows,
    EmptyRow,
    Other,
}

/// What came of an attempt to find a drawn grid.
#[derive(Clone, Debug)]
pub struct Attempt {
    pub evidence: Evidence,
    pub gate: Option<Gate>,
    pub grid: Option<(usize, usize)>,
    pub empty_rows: BTreeSet<usize>,
    /// Rows whose edges are only complete if rules next to each other count
    /// as one.
    pub alias_rows: BTreeSet<usize>,
    /// Rules across that have no part in the grid were left out.
    has_removed: bool,
    pub others: Vec<Attempt>,
}

impl Attempt {
    fn new(evidence: Evidence) -> Self {
        Self {
            evidence,
            gate: None,
            grid: None,
            empty_rows: BTreeSet::new(),
            alias_rows: BTreeSet::new(),
            has_removed: false,
            others: Vec::new(),
        }
    }
}

/// A line between rows or columns, and the rules that it stands for.
#[derive(Clone, Debug, PartialEq)]
struct Track {
    at: f64,
    aliases: Vec<f64>,
}

impl Track {
    fn joined(a: &Track, b: &Track) -> Self {
        let mut aliases: Vec<f64> = a.aliases.iter().chain(&b.aliases).copied().collect();
        aliases.sort_by(f64::total_cmp);
        aliases.dedup();
        Self { at: geom::median(aliases.iter().copied()), aliases }
    }

    fn span(&self) -> f64 {
        self.aliases[self.aliases.len() - 1] - self.aliases[0]
    }

    fn is_near(&self, at: f64, snap: f64) -> bool {
        self.aliases.iter().any(|alias| (at - alias).abs() <= snap)
    }
}

/// How much of a part of a track is drawn.
fn coverage(rules: &[Part], direction: u8, aliases: &[f64], start: f64, end: f64, snap: f64) -> f64 {
    let intervals = rules
        .iter()
        .filter(|r| r.0 == direction && aliases.iter().any(|a| (r.1 - a).abs() <= snap))
        .map(|r| (r.2, r.3))
        .collect::<Vec<_>>();
    covered(&intervals, start, end)
}

/// The rules of a table and the grid that they suggest.
struct Drawn {
    parts: Vec<Part>,
    rules: Vec<Part>,
    xs: Vec<f64>,
    ys: Vec<f64>,
}

/// The distances that go by the size of the text.
struct Scale {
    size: Size,
    snap: f64,
    join: f64,
}

impl Scale {
    fn new(input: &Input, em: f64) -> Self {
        Self { size: input.size(), snap: (0.08 * em).clamp(0.5, 2.5), join: (0.4 * em).clamp(2.0, 8.0) }
    }
}

/// The rules in the table and a little around it.
fn line_parts(input: &Input, rules: &[Rule], halo: f64, snap: f64) -> Vec<Part> {
    let table = &input.bbox;
    let part = |rule: &Rule| -> Option<Part> {
        let bbox = geom::coerce(rule.bbox)?;
        let around = || common(&bbox, &geom::expand(table, halo)).filter(|_| halo > 0.0);
        let b = common(&bbox, table).or_else(around)?;
        let b = [b[0] - table[0], b[1] - table[1], b[2] - table[0], b[3] - table[1]];
        let b = geom::upright(&b, [geom::width(table), geom::height(table)], input.angle);
        let least = f64::max(1.0, 2.0 * snap);
        if geom::width(&b) >= geom::height(&b) {
            (geom::width(&b) >= least).then_some((ACROSS, (b[1] + b[3]) / 2.0, b[0], b[2]))
        } else {
            (geom::height(&b) >= least).then_some((DOWN, (b[0] + b[2]) / 2.0, b[1], b[3]))
        }
    };
    rules.iter().filter_map(part).collect()
}

/// The edges of the rectangles in the table.
fn rectangle_parts(input: &Input, snap: f64) -> Vec<Part> {
    let size = input.size();
    let area = size[0] * size[1];
    let boxes = input.paths.iter().filter(|p| p.segments == 5 && (p.filled || p.stroked));
    let local = boxes.filter_map(|p| input.local(&geom::coerce(p.bbox)?)).filter(|b| {
        let share = if area > 0.0 { geom::area(b) / area } else { 0.0 };
        geom::width(b) > snap && geom::height(b) > snap && share < 0.85
    });
    local
        .flat_map(|b| {
            [(ACROSS, b[1], b[0], b[2]), (ACROSS, b[3], b[0], b[2]), (DOWN, b[0], b[1], b[3]), (DOWN, b[2], b[1], b[3])]
        })
        .collect()
}

/// Joins rules that go on in one line.
fn join(parts: &[Part], scale: &Scale) -> Vec<Part> {
    let places = |direction| {
        let at = parts.iter().filter(|p| p.0 == direction).map(|p| p.1);
        (direction, cluster(at, scale.snap))
    };
    tables::merge_rules(parts.to_vec(), vec![places(ACROSS), places(DOWN)], scale.snap, scale.join).unwrap_or_default()
}

/// Where several of the long rules end, or where they reach the edge.
fn long_ends(rules: &[Part], extent: f64, snap: f64) -> Vec<f64> {
    let Some(longest) = geom::largest(rules.iter().map(|r| r.3 - r.2)) else { return Vec::new() };
    let long: Vec<&Part> = rules.iter().filter(|r| r.3 - r.2 >= 0.8 * longest).collect();
    let least = long.len().div_ceil(2).max(2);
    let mut ends = cluster(long.iter().flat_map(|r| [r.2, r.3]), snap);
    ends.retain(|at| {
        let support = long.iter().filter(|r| (r.2 - at).abs().min((r.3 - at).abs()) <= snap).count();
        support >= least || *at <= 2.0 * snap || extent - at <= 2.0 * snap
    });
    ends
}

/// The tracks, and whether rules across were left out.
fn infer_tracks(rules: &[Part], scale: &Scale, prunes: bool) -> (Vec<f64>, Vec<f64>, bool) {
    let (mut across, down): (Vec<Part>, Vec<Part>) = rules.iter().partition(|r| r.0 == ACROSS);
    let snap = scale.snap;
    let xs = down.iter().map(|r| r.1).chain(long_ends(&across, scale.size[0], snap));
    let xs = cluster(xs, snap);
    let has_removed = prunes && drop_unsupported(&mut across, &xs, scale);
    let ys = across.iter().map(|r| r.1).chain(long_ends(&down, scale.size[1], snap));
    let ys = cluster(ys, snap);
    (xs, ys, has_removed)
}

/// Leaves out rules across that neither run through the table nor fill the
/// space between two columns.
fn drop_unsupported(rules: &mut Vec<Part>, xs: &[f64], scale: &Scale) -> bool {
    if xs.len() < 2 {
        return false;
    }
    let snap = scale.snap;
    let places = cluster(rules.iter().map(|r| r.1), snap);
    let count = places.len();
    let is_supported = |at: &f64| {
        let intervals: Vec<(f64, f64)> =
            rules.iter().filter(|r| (r.1 - at).abs() <= snap).map(|r| (r.2, r.3)).collect();
        let touches = |x: f64| intervals.iter().any(|(start, end)| *start <= x + snap && *end >= x - snap);
        covered(&intervals, 0.0, scale.size[0]) >= COVERED
            || xs.windows(2).any(|w| covered(&intervals, w[0], w[1]) >= COVERED && touches(w[0]) && touches(w[1]))
    };
    let supported: Vec<f64> = places.into_iter().filter(is_supported).collect();
    rules.retain(|r| supported.iter().any(|at| (r.1 - at).abs() <= snap));
    supported.len() < count
}

impl Drawn {
    fn new(parts: Vec<Part>, scale: &Scale, is_limited: bool) -> Self {
        if is_limited && (parts.is_empty() || parts.len() > MAX_RULES) {
            return Self { parts, rules: Vec::new(), xs: Vec::new(), ys: Vec::new() };
        }
        let rules = join(&parts, scale);
        let (xs, ys, _) = infer_tracks(&rules, scale, false);
        Self { parts, rules, xs, ys }
    }
}

/// How the tracks of one direction are joined where they lie close together.
struct Axis<'a> {
    rules: &'a [Part],
    direction: u8,
    /// The places of the glyphs.
    centers: Vec<f64>,
    extent: f64,
    /// How long a track is.
    length: f64,
    narrow: f64,
    halo: f64,
    snap: f64,
    least: usize,
    keeps_double: bool,
    joins_narrow: bool,
    joins_first: bool,
}

impl Axis<'_> {
    fn is_empty_between(&self, a: &Track, b: &Track) -> bool {
        !self.centers.iter().any(|c| a.at < *c && *c < b.at)
    }

    fn drawn(&self, track: &Track) -> f64 {
        coverage(self.rules, self.direction, &track.aliases, 0.0, self.length, self.snap)
    }

    fn rules_of(&self, track: &Track) -> BTreeSet<usize> {
        let is_own = |(_, r): &(usize, &Part)| r.0 == self.direction && track.is_near(r.1, self.snap);
        self.rules.iter().enumerate().filter(is_own).map(|(i, _)| i).collect()
    }

    /// Whether two tracks at the edge are one that was drawn twice.
    fn is_double_edge(&self, a: &Track, b: &Track) -> bool {
        if b.at - a.at > self.narrow || !self.is_empty_between(a, b) {
            return false;
        }
        let near = self.narrow.max(2.0 * self.snap);
        if b.at > near && self.extent - a.at > near {
            return false;
        }
        let (first, second) = (self.rules_of(a), self.rules_of(b));
        if !first.is_empty() && !second.is_empty() && first.is_disjoint(&second) {
            return false;
        }
        let joined = Track::joined(a, b);
        joined.span() <= self.narrow && self.drawn(&joined) >= COVERED
    }

    /// `None` if a track would stand for rules too far apart.
    fn tracks(&self, places: &[f64]) -> Option<Vec<Track>> {
        let mut tracks: Vec<Track> = places.iter().map(|at| Track { at: *at, aliases: vec![*at] }).collect();
        for edge in [0.0, self.extent] {
            let near = tracks.iter().map(|t| t.at).filter(|at| (at - edge).abs() <= self.halo);
            let Some(closest) = geom::first_min(near, |at| (at - edge).abs()) else { continue };
            let is_edge = |t: &Track| (t.at - edge).abs() <= self.halo && (t.at - closest).abs() <= self.snap;
            let first = tracks.iter().position(is_edge)?;
            let last = tracks.iter().rposition(is_edge)?;
            let own = tracks[first..=last].iter().filter(|t| is_edge(t)).flat_map(|t| t.aliases.iter().copied());
            let mut aliases: Vec<f64> = own.chain([edge]).collect();
            aliases.sort_by(f64::total_cmp);
            aliases.dedup();
            tracks.splice(first..=last, [Track { at: edge, aliases }]);
        }
        while tracks.len() >= 2 {
            let last = tracks.len() - 2;
            let mut ends = if self.joins_first { vec![0, last] } else { vec![last] }.into_iter();
            let Some(at) = ends.find(|i| self.is_double_edge(&tracks[*i], &tracks[i + 1])) else { break };
            let joined = Track::joined(&tracks[at], &tracks[at + 1]);
            tracks.splice(at..=at + 1, [joined]);
        }
        let is_narrow = |w: &[Track]| {
            w[1].at - w[0].at <= self.narrow
                && self.is_empty_between(&w[0], &w[1])
                && !(self.keeps_double && self.drawn(&w[0]) > 0.0 && self.drawn(&w[1]) > 0.0)
        };
        while self.joins_narrow && tracks.len() > self.least {
            let Some(at) = tracks.windows(2).position(is_narrow) else { break };
            let joined = Track::joined(&tracks[at], &tracks[at + 1]);
            if joined.span() > self.narrow {
                return None;
            }
            tracks.splice(at..=at + 1, [joined]);
        }
        let is_unique =
            |r: &Part| r.0 != self.direction || tracks.iter().filter(|t| t.is_near(r.1, self.snap)).count() <= 1;
        self.rules.iter().all(is_unique).then_some(tracks)
    }
}

/// A grid of tracks with the rules it is made of.
struct Grid {
    rules: Vec<Part>,
    xs: Vec<Track>,
    ys: Vec<Track>,
    evidence: Evidence,
    snap: f64,
    /// Less than this is too narrow for a row or column.
    narrow: f64,
    width: f64,
}

fn places(tracks: &[Track]) -> Vec<f64> {
    tracks.iter().map(|t| t.at).collect()
}

/// The columns in which a row has text.
fn columns_of(row: &Row, xs: &[f64]) -> BTreeSet<usize> {
    row.tokens.iter().filter_map(|t| band(xs, geom::center_x(&t.bbox))).collect()
}

impl Grid {
    fn is_single_row(&self) -> bool {
        self.evidence == Evidence::Lines && self.ys.len() == 2 && self.xs.len() >= 3
    }

    fn is_single_column(&self) -> bool {
        self.evidence == Evidence::Lines && self.xs.len() == 2 && self.ys.len() >= 3
    }

    fn drawn(&self, direction: u8, track: &Track, start: f64, end: f64) -> f64 {
        coverage(&self.rules, direction, &track.aliases, start, end, self.snap)
    }

    /// Whether a drawn row holds several rows of text that fill the same
    /// columns.
    fn lacks_rows(&self, text: &Text) -> bool {
        let (xs, ys) = (places(&self.xs), places(&self.ys));
        let cols = xs.len() - 1;
        let least = (0.6 * cols as f64).ceil().max(2.0) as usize;
        let mut bands: BTreeMap<usize, Vec<(&Row, BTreeSet<usize>)>> = BTreeMap::new();
        for row in &text.rows {
            if let Some(at) = band(&ys, geom::center_y(&row.bbox)) {
                bands.entry(at).or_default().push((row, columns_of(row, &xs)));
            }
        }
        let has_digit = |row: &Row| row.tokens.iter().any(|t| t.text.chars().any(pyext::is_digit));
        // A form whose head has two lines above columns for the answers.
        let is_form = cols == 3
            && ys.len() > 4
            && bands.get(&0).is_some_and(|rows| {
                rows.len() == 2 && rows.iter().all(|(r, c)| c.iter().eq([&1, &2]) && !has_digit(r))
            })
            && bands.keys().filter(|at| **at > 0).count() >= 3
            && bands.iter().all(|(at, rows)| *at == 0 || rows.iter().all(|(_, c)| c.iter().eq([&0])));
        bands.iter().any(|(at, rows)| {
            if *at == 0 && is_form {
                return false;
            }
            let most = rows.iter().map(|(_, c)| c.len()).max().unwrap_or(0);
            let dense: Vec<&BTreeSet<usize>> = rows.iter().map(|(_, c)| c).filter(|c| c.len() == most).collect();
            if most < least || dense.len() < 2 || dense.iter().any(|c| *c != dense[0]) {
                return false;
            }
            let is_even = rows.iter().all(|(_, c)| c.is_empty() || c == dense[0]);
            let is_drawn = |t: &Track| self.drawn(DOWN, t, ys[*at], ys[at + 1]) >= COVERED;
            is_even || !self.xs[1..cols].iter().any(is_drawn)
        })
    }

    /// Whether a row of the table lies outside of the grid.
    fn lacks_outer_rows(&self, text: &Text) -> bool {
        let tolerance = (0.08 * text.em).max(0.5);
        let (xs, ys) = (places(&self.xs), places(&self.ys));
        let is_outside = |row: &&Row| {
            let y = geom::center_y(&row.bbox);
            !(ys[0] - tolerance <= y && y <= ys[ys.len() - 1] + tolerance)
        };
        let count = |row: &Row| {
            let inside = |t: &super::text::Token| {
                let x = geom::center_x(&t.bbox);
                xs.windows(2).enumerate().filter(move |(_, w)| w[0] <= x && x <= w[1]).map(|(i, _)| i)
            };
            row.tokens.iter().flat_map(inside).collect::<BTreeSet<usize>>().len()
        };
        text.rows.iter().filter(is_outside).any(|row| count(row) >= 2)
    }

    /// How sure it is that the only column of a grid is one.
    fn single_column(&self, text: &Text) -> f64 {
        let ys = places(&self.ys);
        let (left, right) = (self.xs[0].at, self.xs[1].at);
        let (top, bottom) = (ys[0], ys[ys.len() - 1]);
        if text.glyphs.iter().any(|g| ys[1..ys.len() - 1].iter().any(|y| g.bbox[1] < *y && *y < g.bbox[3])) {
            return 0.0;
        }
        let edges = self.ys.iter().map(|t| self.drawn(ACROSS, t, left, right));
        let sides = self.xs.iter().map(|t| self.drawn(DOWN, t, top, bottom));
        let heights = ys.windows(2).map(|w| ((w[1] - w[0]) / self.narrow.max(0.1)).min(1.0));
        geom::smallest(edges.chain(sides).chain(heights)).unwrap_or(0.0)
    }

    /// The same for the only row.
    fn single_row(&self, text: &Text) -> f64 {
        let xs = places(&self.xs);
        let (top, bottom) = (self.ys[0].at, self.ys[1].at);
        if text.glyphs.iter().any(|g| xs[1..xs.len() - 1].iter().any(|x| g.bbox[0] < *x && *x < g.bbox[2])) {
            return 0.0;
        }
        let edges = self.ys.iter().map(|t| self.drawn(ACROSS, t, xs[0], xs[xs.len() - 1]));
        let sides = self.xs.iter().map(|t| self.drawn(DOWN, t, top, bottom));
        let height = ((bottom - top) / self.narrow.max(0.1)).min(1.0);
        geom::smallest(edges.chain(sides).chain([height])).unwrap_or(0.0)
    }

    /// The rows whose edges are all drawn.
    fn drawn_rows(&self, text: &Text) -> BTreeSet<usize> {
        let (first, last) = (&self.xs[0], &self.xs[self.xs.len() - 1]);
        let is_drawn = |w: &[Track]| {
            let (top, bottom) = (w[0].at, w[1].at);
            let edges = self.drawn(ACROSS, &w[0], first.at, last.at).min(self.drawn(ACROSS, &w[1], first.at, last.at));
            let (mut left, mut right) = (self.drawn(DOWN, first, top, bottom), self.drawn(DOWN, last, top, bottom));
            if first.at <= 2.0 * self.snap {
                left = left.max(edges);
            }
            if self.width - last.at <= 2.0 * self.snap {
                right = right.max(edges);
            }
            let is_crossed = text.glyphs.iter().any(|g| {
                let y = geom::center_y(&g.bbox);
                g.bbox[1] < bottom && g.bbox[3] > top && !(top <= y && y <= bottom)
            });
            let height = (bottom - top) / self.narrow.max(0.1);
            !is_crossed && edges.min(left).min(right).min(height) >= COVERED
        };
        self.ys.windows(2).enumerate().filter(|(_, w)| is_drawn(w)).map(|(i, _)| i).collect()
    }
}

/// Which places of the grid are one cell.
struct Topology {
    specs: Vec<Spec>,
    /// How clear each separator is.
    clarity: Vec<f64>,
    ambiguity: f64,
    alias_rows: BTreeSet<usize>,
}

fn sureness(reliability: f64) -> f64 {
    if reliability < COVERED { 0.0 } else { (0.95 + 0.05 * (reliability - COVERED) / (1.0 - COVERED)).min(1.0) }
}

impl Topology {
    fn new(grid: &Grid) -> (Option<Self>, BTreeSet<usize>) {
        let (xs, ys) = (places(&grid.xs), places(&grid.ys));
        let (rows, cols) = (ys.len() - 1, xs.len() - 1);
        // Each inner edge: its track, its extent and the cells beside it.
        let mut edges = Vec::new();
        for row in 0..rows {
            for (at, track) in grid.xs.iter().enumerate().take(cols).skip(1) {
                let cells = (row * cols + at - 1, row * cols + at);
                edges.push((DOWN, track, ys[row], ys[row + 1], cells, vec![row]));
            }
        }
        for (at, track) in grid.ys.iter().enumerate().take(rows).skip(1) {
            for col in 0..cols {
                let cells = ((at - 1) * cols + col, at * cols + col);
                edges.push((ACROSS, track, xs[col], xs[col + 1], cells, vec![at - 1, at]));
            }
        }
        let query = |aliases: &dyn Fn(&Track) -> Vec<f64>| {
            let queries = edges.iter().map(|e| (e.0, aliases(e.1), e.2, e.3, grid.snap)).collect();
            tables::coverage_batch(grid.rules.clone(), queries).unwrap_or_default()
        };
        let strict = query(&|t| vec![t.at]);
        let drawn = query(&|t| t.aliases.clone());
        let mut alias_rows = BTreeSet::new();
        let (mut connections, mut ambiguous) = (Vec::new(), 0);
        for ((edge, strict), drawn) in edges.iter().zip(strict).zip(&drawn) {
            let (_, track, _, _, cells, beside) = edge;
            if track.aliases.len() > 1 && strict <= 1.0 - COVERED && *drawn >= COVERED {
                alias_rows.extend(beside);
            }
            if *drawn <= 1.0 - COVERED {
                connections.push(*cells);
            } else if *drawn < COVERED {
                ambiguous += 1;
            }
        }
        let clarity: Vec<f64> = drawn.iter().map(|c| c.max(1.0 - c)).collect();
        let ambiguity = if clarity.is_empty() { 0.0 } else { f64::from(ambiguous) / clarity.len() as f64 };
        let found = || {
            let parents = tables::grid_parents(rows * cols, connections);
            let specs: Vec<Spec> = tables::component_specs(parents, rows, cols)
                .1?
                .into_iter()
                .map(|(row, col, rowspan, colspan)| Spec {
                    row,
                    col,
                    rowspan,
                    colspan,
                    bbox: [xs[col], ys[row], xs[col + colspan], ys[row + rowspan]],
                })
                .collect();
            Some(Self { specs, clarity, ambiguity, alias_rows: alias_rows.clone() })
        };
        let topology = if ambiguity > 0.05 { None } else { found() };
        (topology, alias_rows)
    }

    /// Whether some row or column is divided.
    fn is_divided(&self, grid: &Grid) -> bool {
        let (rows, cols) = (grid.ys.len() - 1, grid.xs.len() - 1);
        let is_row = (0..rows).any(|r| self.specs.iter().filter(|s| s.row <= r && r < s.row + s.rowspan).count() >= 2);
        let is_col = (0..cols).any(|c| self.specs.iter().filter(|s| s.col <= c && c < s.col + s.colspan).count() >= 2);
        (is_row || grid.is_single_column()) && (is_col || grid.is_single_row())
    }
}

/// The share of rows and columns that have text or are drawn completely.
fn stability(text: &Text, grid: &Grid, drawn: &BTreeSet<usize>) -> (f64, f64) {
    let (xs, ys) = (places(&grid.xs), places(&grid.ys));
    let mut rows: BTreeSet<usize> = text.rows.iter().filter_map(|r| band(&ys, geom::center_y(&r.bbox))).collect();
    rows.extend(drawn);
    let cols: BTreeSet<usize> = text.rows.iter().flat_map(|r| columns_of(r, &xs)).collect();
    let most = text.rows.iter().map(|r| r.tokens.len()).max().unwrap_or(1);
    let share = |found: usize, possible: usize| (found as f64 / possible as f64).min(1.0);
    (share(rows.len(), (ys.len() - 1).min(text.rows.len().max(1))), share(cols.len(), (xs.len() - 1).min(most)))
}

/// What a table's rules and rectangles are looked at with.
struct Search<'a> {
    input: &'a Input<'a>,
    rules: &'a [Rule],
    text: &'a Text,
    scale: Scale,
    evidence: Evidence,
    exact: Drawn,
    /// With the rules a little outside of the table.
    around: OnceCell<Drawn>,
}

impl<'a> Search<'a> {
    fn new(input: &'a Input<'a>, rules: &'a [Rule], text: &'a Text, evidence: Evidence) -> Self {
        let scale = Scale::new(input, text.em);
        let parts = match evidence {
            Evidence::Lines => line_parts(input, rules, 0.0, scale.snap),
            Evidence::Rectangles => rectangle_parts(input, scale.snap),
        };
        let exact = Drawn::new(parts, &scale, true);
        Self { input, rules, text, scale, evidence, exact, around: OnceCell::new() }
    }

    /// How far outside of the table rules may belong to it.
    fn halo(&self) -> f64 {
        if self.evidence == Evidence::Rectangles {
            return 0.0;
        }
        let em = self.text.em;
        let halo = (0.25 * em).clamp(1.0, 3.0);
        let (xs, ys, width) = (&self.exact.xs, &self.exact.ys, self.scale.size[0]);
        let edge = (3.0 * halo).max(2.0);
        let is_column =
            ys.len() >= 3 && xs.len() >= 2 && width > 0.0 && xs.iter().all(|x| x.abs().min((width - x).abs()) <= edge);
        let is_thin = || geom::smallest(ys.windows(2).map(|w| w[1] - w[0])).is_some_and(|h| h <= 0.75 * em);
        if is_column || ys.len() == 2 || ys.len() == 3 && is_thin() { halo } else { 0.0 }
    }

    fn grid(&self, prunes: bool, attempt: &mut Attempt) -> Result<Grid, Gate> {
        if self.exact.parts.is_empty() || self.exact.parts.len() > MAX_RULES {
            return Err(Gate::Other);
        }
        let (scale, text) = (&self.scale, self.text);
        let ([width, height], snap) = (scale.size, scale.snap);
        let halo = self.halo();
        let drawn = if halo > 0.0 {
            let read = || Drawn::new(line_parts(self.input, self.rules, halo, snap), scale, false);
            self.around.get_or_init(read)
        } else {
            &self.exact
        };
        let rules = drawn.rules.clone();
        let (xs, ys) = if prunes {
            let (xs, ys, has_removed) = infer_tracks(&rules, scale, true);
            attempt.has_removed = has_removed;
            (xs, ys)
        } else {
            (drawn.xs.clone(), drawn.ys.clone())
        };
        if self.evidence == Evidence::Rectangles && !is_lattice(&rules, &xs, &ys, snap) {
            return Err(Gate::Other);
        }
        let widths: Vec<f64> = self.rules.iter().map(|r| r.width).filter(|w| *w > 0.0).collect();
        let narrow = (0.75 * text.em).max(3.0 * geom::median(widths));
        let x_axis = Axis {
            rules: &rules,
            direction: DOWN,
            centers: text.glyphs.iter().map(|g| geom::center_x(&g.bbox)).collect(),
            extent: width,
            length: height,
            narrow,
            halo,
            snap,
            least: 3,
            keeps_double: false,
            joins_narrow: true,
            joins_first: true,
        };
        let y_axis = Axis {
            rules: &rules,
            direction: ACROSS,
            centers: text.glyphs.iter().map(|g| geom::center_y(&g.bbox)).collect(),
            extent: height,
            length: width,
            narrow,
            halo,
            snap,
            least: 2,
            keeps_double: true,
            joins_narrow: self.exact.ys.len() <= 3,
            joins_first: false,
        };
        let xs = x_axis.tracks(&xs).ok_or(Gate::Other)?;
        let ys = y_axis.tracks(&ys).ok_or(Gate::Other)?;
        let is_empty = |axis: &Axis, w: &[Track]| w[1].at - w[0].at <= narrow && axis.is_empty_between(&w[0], &w[1]);
        if xs.windows(2).any(|w| is_empty(&x_axis, w)) {
            return Err(Gate::Other);
        }
        let grid = Grid { rules: rules.clone(), xs, ys, evidence: self.evidence, snap, narrow, width };
        if grid.xs.is_empty() || grid.ys.is_empty() {
            return Err(Gate::Other);
        }
        let (left, right) = (grid.xs[0].at, grid.xs[grid.xs.len() - 1].at);
        let is_drawn = |t: &Track| grid.drawn(ACROSS, t, left, right) >= COVERED;
        if grid.ys.windows(2).any(|w| is_empty(&y_axis, w) && is_drawn(&w[0]) && is_drawn(&w[1])) {
            return Err(Gate::Other);
        }
        let least_xs = if grid.is_single_column() { 2 } else { 3 };
        let least_ys = if grid.is_single_row() { 2 } else { 3 };
        let (x_count, y_count) = (grid.xs.len(), grid.ys.len());
        if x_count < least_xs || y_count < least_ys || x_count > MAX_TRACKS || y_count > MAX_TRACKS {
            return Err(Gate::Other);
        }
        attempt.grid = Some((y_count - 1, x_count - 1));
        if (y_count - 1) * (x_count - 1) > MAX_CELLS {
            return Err(Gate::Other);
        }
        if self.evidence == Evidence::Lines {
            if grid.lacks_rows(text) {
                return Err(Gate::MissingRows);
            }
            if grid.lacks_outer_rows(text) {
                return Err(Gate::Other);
            }
        }
        Ok(grid)
    }

    fn fill(&self, grid: &Grid, attempt: &mut Attempt) -> Result<Candidate, Gate> {
        let text = self.text;
        let (topology, alias_rows) = Topology::new(grid);
        attempt.alias_rows = alias_rows;
        let topology = topology.ok_or(Gate::Other)?;
        let mut single: Option<f64> = None;
        if grid.is_single_row() {
            single = Some(sureness(grid.single_row(text)));
        } else if grid.is_single_column() {
            single = Some(sureness(grid.single_column(text)));
        }
        if single == Some(0.0) || !topology.is_divided(grid) {
            return Err(Gate::Other);
        }
        let (rows, cols) = (grid.ys.len() - 1, grid.xs.len() - 1);
        let clarity = &topology.clarity;
        let mean = if clarity.is_empty() { 1.0 } else { pyext::exact_mean(clarity) };
        let evidence = (grid.rules.len() as f64 / (rows + cols).max(1) as f64).min(1.0);
        let sure = single.unwrap_or(1.0);
        let structure = mean.max(single.unwrap_or(0.0)).min(evidence).min(1.0 - topology.ambiguity).min(sure);
        let is_lines = grid.evidence == Evidence::Lines;
        let drawn = if is_lines { grid.drawn_rows(text) } else { BTreeSet::new() };
        let (row_stability, column_stability) = stability(text, grid, &drawn);
        let mut issues = vec![if is_lines { LINES } else { RECTANGLES }];
        if topology.ambiguity < 0.00005 {
            issues.push(UNAMBIGUOUS);
        }
        let options = Options {
            structure,
            row_stability,
            column_stability,
            issues,
            allows_single_row: grid.is_single_row(),
            allows_single_column: grid.is_single_column(),
            uses_index: true,
            ..Options::default()
        };
        let found =
            candidate::build(Origin::VectorGrid, rows, cols, &topology.specs, text, options).ok_or(Gate::Other)?;
        if single.is_some() && (found.capture < 1.0 || found.order < 1.0) {
            return Err(Gate::Other);
        }
        let has_text = |row: usize| {
            let is_in = |c: &&candidate::Cell| c.spec.row <= row && row < c.spec.row + c.spec.rowspan;
            found.cells.iter().filter(is_in).any(|c| !pyext::strip(&c.content).is_empty())
        };
        let empty: BTreeSet<usize> = (0..rows).filter(|row| !has_text(*row)).collect();
        let is_proven = is_lines && empty.is_disjoint(&topology.alias_rows) && empty.is_subset(&drawn);
        attempt.empty_rows = empty;
        if !attempt.empty_rows.is_empty() && text.rows.len() >= 2 && !is_proven {
            return Err(Gate::EmptyRow);
        }
        Ok(found)
    }

    fn run(&self, prunes: bool) -> (Option<Candidate>, Attempt) {
        let mut attempt = Attempt::new(self.evidence);
        let found = self.grid(prunes, &mut attempt).and_then(|grid| self.fill(&grid, &mut attempt));
        attempt.gate = found.as_ref().err().copied();
        (found.ok(), attempt)
    }
}

/// Whether rectangles stand in rows and columns.
fn is_lattice(rules: &[Part], xs: &[f64], ys: &[f64], snap: f64) -> bool {
    if xs.len() < 3 || ys.len() < 3 {
        return false;
    }
    // Per track, which of its parts are drawn.
    let parts = |direction, tracks: &[f64], ends: &[f64]| -> Vec<Vec<bool>> {
        let is_drawn = |at: f64, w: &[f64]| coverage(rules, direction, &[at], w[0], w[1], snap) >= COVERED;
        tracks.iter().map(|at| ends.windows(2).map(|w| is_drawn(*at, w)).collect()).collect()
    };
    let (down, across) = (parts(DOWN, xs, ys), parts(ACROSS, ys, xs));
    let repeats =
        |parts: &[Vec<bool>]| parts[1..parts.len() - 1].iter().any(|drawn| drawn.iter().filter(|d| **d).count() >= 2);
    let all: Vec<bool> = down.iter().chain(&across).flatten().copied().collect();
    let share = all.iter().filter(|d| **d).count() as f64 / all.len() as f64;
    share >= COVERED && repeats(&down) && repeats(&across)
}

/// The rules without short ones down the table's edge that separate nothing.
fn without_ornaments(input: &Input, text: &Text) -> Vec<Rule> {
    let [width, height] = input.size();
    let tolerance = (0.08 * text.em).max(0.5);
    let local = |rule: &Rule| input.local(&geom::coerce(rule.bbox)?);
    let is_down = |b: &BBox| geom::height(b) > geom::width(b);
    let down: Vec<BBox> = input.rules.iter().filter_map(local).filter(is_down).collect();
    let is_ornament = |b: &BBox| {
        let at = geom::center_x(b);
        let distance = at.min(width - at);
        if !(tolerance < distance && distance < (0.05 * width).min(2.0 * text.em)) {
            return false;
        }
        let same = down.iter().filter(|other| (geom::center_x(other) - at).abs() <= tolerance);
        let intervals: Vec<(f64, f64)> = same.map(|b| (b[1], b[3])).collect();
        if covered(&intervals, 0.0, height) >= 0.3 {
            return false;
        }
        let is_left = at < width / 2.0;
        let has_outside = text.glyphs.iter().any(|g| {
            let x = geom::center_x(&g.bbox);
            if is_left { x < at } else { x > at }
        });
        let cuts = text.glyphs.iter().any(|g| {
            g.bbox[0] + tolerance < at
                && at < g.bbox[2] - tolerance
                && intervals.iter().all(|(start, end)| g.bbox[3] < start - tolerance || g.bbox[1] > end + tolerance)
        });
        !has_outside || cuts
    };
    let is_kept = |rule: &&Rule| !local(rule).filter(is_down).is_some_and(|b| is_ornament(&b));
    input.rules.iter().filter(is_kept).copied().collect()
}

/// The grids drawn by rules and by rectangles, and what came of each attempt.
pub fn build(input: &Input, text: &Text) -> (Vec<Candidate>, Vec<Attempt>) {
    let rules = without_ornaments(input, text);
    let search = Search::new(input, &rules, text, Evidence::Lines);
    let (mut lines, mut attempt) = search.run(false);
    let mut tried = vec![attempt.clone()];
    if lines.as_ref().is_none_or(|c| c.score < 0.95 || !c.has(UNAMBIGUOUS)) {
        let (found, other) = search.run(true);
        let is_better = found.as_ref().is_some_and(|c| lines.is_none() || c.score >= 0.95);
        if other.has_removed {
            tried.push(other.clone());
        }
        if other.has_removed || is_better {
            attempt = other;
        }
        if is_better {
            lines = found;
        }
    }
    attempt.others = tried;
    let (rectangles, other) = Search::new(input, input.rules, text, Evidence::Rectangles).run(false);
    (lines.into_iter().chain(rectangles).collect(), vec![attempt, other])
}

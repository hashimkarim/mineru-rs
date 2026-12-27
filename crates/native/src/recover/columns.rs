//! The columns of a table that has few rules, by its text and rectangles: the
//! first half of `sparse_multiline.py`.

use std::collections::{BTreeMap, BTreeSet};

use super::text::{Glyph, Row, Text, Token};
use super::{Input, Panel, Stroke, band, clusters, rises};
use crate::geom;

pub const RULE_BAND: &str = "evidence=rule_band";

/// What holds the records of a table apart.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    /// Filled bands.
    Filled,
    /// Rules through the whole table.
    Ruled,
    /// Rows that begin with a key.
    Keyed,
}

impl Kind {
    pub fn evidence(self) -> &'static str {
        match self {
            Self::Filled => "evidence=filled_record",
            Self::Ruled => RULE_BAND,
            Self::Keyed => "evidence=keyed_record",
        }
    }
}

#[derive(Clone, Debug)]
pub struct Columns {
    pub kind: Kind,
    pub tracks: Vec<f64>,
    /// Those of them that rectangles show.
    pub physical: BTreeSet<usize>,
}

impl Columns {
    pub fn count(&self) -> usize {
        self.tracks.len() - 1
    }

    pub fn new(input: &Input, text: &Text, strokes: &[Stroke]) -> Option<Self> {
        let width = input.size()[0];
        let panels = input.panels();
        let count = usual_count(text)?;
        let tolerance = (0.25 * text.em).max(1.0);
        let by_panels = panel_tracks(&panels, width, tolerance, tolerance.max(1.5 * text.em));
        let (tracks, physical) = if by_panels.len() == count + 1 {
            (by_panels, (1..count).collect())
        } else {
            (text_tracks(text, width, count)?, BTreeSet::new())
        };
        let bottom = geom::largest(text.rows.iter().map(|r| r.bbox[3])).unwrap_or(0.0);
        let kind = if !physical.is_empty() && filled_bands(&panels, width, text.em, tolerance) >= 2 {
            Kind::Filled
        } else if strokes.iter().any(|r| is_inner_rule(r, width, bottom)) {
            Kind::Ruled
        } else {
            Kind::Keyed
        };
        Some(Self { kind, tracks, physical })
    }
}

/// Whether a rule runs through the table, not along its edge.
pub fn is_inner_rule(rule: &Stroke, width: f64, height: f64) -> bool {
    rule.is_horizontal && rule.length() >= 0.9 * width && 0.01 * height < rule.at && rule.at < 0.99 * height
}

/// The largest number of tokens that at least two rows have.
pub fn usual_count(text: &Text) -> Option<usize> {
    let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
    for count in text.rows.iter().map(|r| r.tokens.len()).filter(|n| (2..=20).contains(n)) {
        *counts.entry(count).or_default() += 1;
    }
    counts.into_iter().rev().find(|(_, rows)| *rows >= 2).map(|(count, _)| count)
}

pub fn text_tracks(text: &Text, width: f64, count: usize) -> Option<Vec<f64>> {
    let rows: Vec<&Row> = text.rows.iter().filter(|r| r.tokens.len() == count).collect();
    if rows.len() < 2 {
        return None;
    }
    let mut tracks = vec![0.0];
    for col in 0..count - 1 {
        let gaps: Vec<(f64, f64)> = rows.iter().map(|r| (r.tokens[col].bbox[2], r.tokens[col + 1].bbox[0])).collect();
        let left = geom::largest(gaps.iter().map(|g| g.0))?;
        let right = geom::smallest(gaps.iter().map(|g| g.1))?;
        let at = if left < right {
            (left + right) / 2.0
        } else {
            geom::median(gaps.iter().map(|(left, right)| (left + right) / 2.0))
        };
        if !(0.0 < at && at < width) {
            return None;
        }
        tracks.push(at);
    }
    tracks.push(width);
    let tracks = refine(text, &tracks);
    let least = (0.5 * text.width).max(1.0);
    (!tracks.windows(2).any(|w| w[1] - w[0] < least)).then_some(tracks)
}

/// Moves each track to the middle of the gap between the tokens beside it.
fn refine(text: &Text, tracks: &[f64]) -> Vec<f64> {
    let mut refined = tracks.to_vec();
    let inner = &tracks[1..tracks.len() - 1];
    let is_simple = |t: &&Token| inner.iter().filter(|x| t.bbox[0] < **x && **x < t.bbox[2]).count() <= 1;
    let tokens: Vec<&Token> = text.rows.iter().flat_map(|r| &r.tokens).filter(is_simple).collect();
    for i in 1..tracks.len() - 1 {
        let at = refined[i];
        let left = tokens.iter().filter(|t| geom::center_x(&t.bbox) < at).map(|t| t.bbox[2]);
        let right = tokens.iter().filter(|t| geom::center_x(&t.bbox) > at).map(|t| t.bbox[0]);
        let (Some(low), Some(high)) = (geom::largest(left), geom::smallest(right)) else { continue };
        if refined[i - 1] < low && low < high && high < refined[i + 1] {
            refined[i] = (low + high) / 2.0;
        }
    }
    refined
}

/// Where at least two rectangles have an edge.
fn panel_tracks(panels: &[Panel], width: f64, tolerance: f64, outer: f64) -> Vec<f64> {
    let edges = clusters(panels.iter().flat_map(|p| [p.bbox[0], p.bbox[2]]), tolerance);
    let snap = |x: f64| {
        if x <= outer {
            0.0
        } else if width - x <= outer {
            width
        } else {
            x
        }
    };
    let edges = edges.into_iter().filter(|(_, members)| members.len() >= 2).map(|(x, _)| snap(x));
    super::distinct(edges.chain([0.0, width]))
}

fn filled_bands(panels: &[Panel], width: f64, em: f64, tolerance: f64) -> usize {
    let is_band =
        |p: &&Panel| p.is_filled && geom::height(&p.bbox) >= 0.75 * em && geom::width(&p.bbox) >= 0.08 * width;
    clusters(panels.iter().filter(is_band).map(|p| geom::center_y(&p.bbox)), tolerance.max(0.5 * em)).len()
}

/// The columns in which a row has glyphs.
pub fn occupancy(text: &Text, row: &Row, tracks: &[f64]) -> BTreeSet<usize> {
    row.glyphs.iter().filter_map(|i| band(tracks, geom::center_x(&text.glyphs[*i].bbox))).collect()
}

/// Whether the space between the columns stays free in the rows below the
/// head.
pub fn has_stable_gutters(text: &Text, tracks: &[f64], physical: &BTreeSet<usize>, head_bottom: f64) -> bool {
    let tolerance = (0.03 * text.width).max(0.15);
    let least = (0.1 * text.width).max(0.25);
    let rows: Vec<Vec<&Glyph>> =
        text.rows.iter().filter(|r| geom::center_y(&r.bbox) > head_bottom).map(|r| text.members(r)).collect();
    (1..tracks.len() - 1).all(|i| {
        let at = tracks[i];
        let is_crossed = |g: &&Glyph| g.bbox[0] + tolerance < at && at < g.bbox[2] - tolerance;
        if rows.iter().flatten().any(is_crossed) {
            return false;
        }
        if physical.contains(&i) {
            return true;
        }
        let gap = |row: &Vec<&Glyph>| {
            let left = geom::largest(row.iter().filter(|g| g.bbox[2] <= at).map(|g| g.bbox[2]))?;
            let right = geom::smallest(row.iter().filter(|g| g.bbox[0] >= at).map(|g| g.bbox[0]))?;
            Some(right - left)
        };
        let gaps: Vec<f64> = rows.iter().filter_map(gap).collect();
        let stable = gaps.iter().filter(|g| **g >= least).count();
        gaps.len() >= 3 && stable as f64 / gaps.len() as f64 >= 0.8
    })
}

/// Whether a row below the head is so high that it may hold a formula.
pub fn has_formula(text: &Text, head_bottom: f64) -> bool {
    text.rows.iter().any(|r| geom::center_y(&r.bbox) > head_bottom && geom::height(&r.bbox) > 3.0 * text.em)
}

/// Whether a token of these rows crosses a track.
pub fn is_token_split<'a>(rows: impl IntoIterator<Item = &'a Row>, tracks: &[f64], margin: f64) -> bool {
    let inner = &tracks[1..tracks.len() - 1];
    let is_split = |t: &Token| inner.iter().any(|x| t.bbox[0] + margin < *x && *x < t.bbox[2] - margin);
    rows.into_iter().any(|r| r.tokens.iter().any(is_split))
}

/// The middles between tokens of rows that have one in each column.
pub fn middle_tracks(rows: &[&Row], count: usize, width: f64) -> Option<Vec<f64>> {
    let middle =
        |col: usize| geom::median(rows.iter().map(|r| (r.tokens[col].bbox[2] + r.tokens[col + 1].bbox[0]) / 2.0));
    let mut tracks = vec![0.0];
    tracks.extend((0..count - 1).map(middle));
    if tracks[1..].iter().any(|x| !(0.0 < *x && *x < width)) {
        return None;
    }
    tracks.push(width);
    rises(&tracks).then_some(tracks)
}

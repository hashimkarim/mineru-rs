//! Tables with titles between rules that head groups of rows: the port of
//! `grouped_rule_band.py`.

use std::collections::{BTreeMap, BTreeSet};

use super::candidate::{self, Candidate, Options, Origin, Spec, plain_grid};
use super::columns::{has_formula, has_stable_gutters, is_token_split, occupancy, text_tracks, usual_count};
use super::text::{Row, Text};
use super::{Input, between, clusters, dense};
use crate::geom;

pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    let [width, height] = input.size();
    let strokes = input.strokes();
    let tolerance = (0.1 * text.em).max(0.5);
    let range = -3.0 * tolerance..=height + 3.0 * tolerance;
    let long = strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.9 * width && range.contains(&r.at));
    let rails: Vec<f64> = clusters(long.map(|r| r.at), tolerance).into_iter().map(|(y, _)| y).collect();
    if rails.len() < 4 || rails[0] > 3.0 * tolerance {
        return None;
    }
    // The titles by their rows, with the rules around them.
    let mut titles: BTreeMap<usize, (f64, f64)> = BTreeMap::new();
    for pair in rails.windows(2) {
        let (upper, lower) = (pair[0], pair[1]);
        let is_in = |r: &&Row| {
            let y = geom::center_y(&r.bbox);
            upper < y && y < lower
        };
        let mut members = text.rows.iter().filter(is_in);
        let Some(row) = members.next().filter(|_| members.next().is_none()) else { continue };
        if row.index == 0 || row.tokens.len() != 1 {
            continue;
        }
        let is_divided = strokes.iter().any(|r| {
            !r.is_horizontal
                && tolerance < r.at
                && r.at < width - tolerance
                && lower.min(r.end) - upper.max(r.start) > tolerance
        });
        if row.bbox[1] < upper - tolerance || row.bbox[3] > lower + tolerance || is_divided {
            return None;
        }
        titles.insert(row.index, (upper, lower));
    }
    let mut starts: Vec<usize> = titles.keys().copied().collect();
    if starts.len() < 2 || starts[0] != 1 || has_formula(text, -1.0) {
        return None;
    }
    starts.push(text.rows.len());
    if starts.windows(2).any(|w| w[1] - w[0] < 2) {
        return None;
    }
    let rows = text.rows[1..].iter().filter(|r| !titles.contains_key(&r.index)).cloned().collect();
    let data = Text { glyphs: text.glyphs.clone(), rows, ..*text };
    let cols = usual_count(&data).filter(|cols| *cols >= 3)?;
    let tracks = text_tracks(&data, width, cols)?;
    // Only the first column may be empty.
    let is_full = |occupied: &BTreeSet<usize>| (1..cols).all(|c| occupied.contains(&c));
    let is_data = |r: &Row| {
        let occupied = occupancy(text, r, &tracks);
        is_full(&occupied) && r.tokens.len() == occupied.len()
    };
    let head = &text.rows[0];
    if !data.rows.iter().all(is_data)
        || !is_full(&occupancy(text, head, &tracks))
        || is_token_split([head], &tracks, (0.03 * text.width).max(0.15))
        || !has_stable_gutters(&data, &tracks, &BTreeSet::new(), -1.0)
    {
        return None;
    }
    let mut edges = vec![0.0];
    for pair in text.rows.windows(2) {
        let (a, b) = (&pair[0], &pair[1]);
        let rule = titles.get(&b.index).map(|t| t.0).or_else(|| titles.get(&a.index).map(|t| t.1));
        if rule.is_some_and(|y| !(a.bbox[3] - tolerance <= y && y <= b.bbox[1] + tolerance)) {
            return None;
        }
        edges.push(rule.unwrap_or(between(a, b)));
    }
    edges.push(height);
    let mut specs = Vec::new();
    for (i, y) in edges.windows(2).enumerate() {
        if titles.contains_key(&i) {
            specs.push(Spec { colspan: cols, ..Spec::single(i, 0, [0.0, y[0], width, y[1]]) });
        } else {
            specs.extend(plain_grid(&tracks, y, i));
        }
    }
    let options = Options {
        issues: vec!["evidence=grouped_rule_band"],
        uses_index: true,
        needs_whole_tokens: true,
        ..Options::default()
    };
    let mut found = candidate::build(Origin::SparseMultiline, text.rows.len(), cols, &specs, text, options)
        .filter(Candidate::is_sound)?;
    for cell in found.cells.iter_mut().filter(|c| c.spec.colspan == cols) {
        let content = input.spaced_text(&cell.sources);
        if dense(&content) != dense(&cell.content) {
            return None;
        }
        cell.content = content;
    }
    Some(found)
}

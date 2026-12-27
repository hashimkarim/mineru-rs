//! A table that has a smaller one in its last column: the port of
//! `hierarchical.py`.

use std::collections::{HashMap, HashSet};

use super::candidate::{self, Candidate, Options, Origin, Spec};
use super::text::{Glyph, Row, Text, Token};
use super::{Input, Stroke, clusters, hull, hybrid};
use crate::geom::{self, BBox};
use crate::model::Rule;

/// A region with rows of its own.
#[derive(Clone, Debug)]
pub struct Region {
    pub bbox: BBox,
    /// The grid of the region, if it is clear.
    pub child: Option<Candidate>,
}

fn shift(b: &BBox, left: f64, top: f64) -> BBox {
    [b[0] - left, b[1] - top, b[2] - left, b[3] - top]
}

/// The text of a region in its own coordinates. `None` if there is none or
/// the region's edge splits a token.
fn subset(text: &Text, bbox: &BBox) -> Option<Text> {
    let [left, top, right, bottom] = *bbox;
    let is_in = |g: &Glyph| {
        let (x, y) = (geom::center_x(&g.bbox), geom::center_y(&g.bbox));
        left <= x && x < right && top <= y && y < bottom
    };
    let mut ids: HashMap<usize, usize> = HashMap::new();
    for glyph in text.glyphs.iter().filter(|g| is_in(g)) {
        ids.insert(glyph.id, ids.len());
    }
    let renumber = |old: &[usize]| -> Vec<usize> { old.iter().filter_map(|i| ids.get(i).copied()).collect() };
    let mut rows: Vec<Row> = Vec::new();
    let mut numbers: HashMap<usize, usize> = HashMap::new();
    for row in &text.rows {
        let tokens: Vec<&Token> = row.tokens.iter().filter(|t| t.glyphs.iter().any(|i| ids.contains_key(i))).collect();
        if tokens.is_empty() {
            continue;
        }
        if tokens.iter().any(|t| t.glyphs.iter().any(|i| !ids.contains_key(i))) {
            return None;
        }
        numbers.insert(row.index, rows.len());
        let token = |t: &&Token| Token {
            text: t.text.clone(),
            bbox: shift(&t.bbox, left, top),
            glyphs: renumber(&t.glyphs),
            sources: t.sources.clone(),
        };
        rows.push(Row {
            index: rows.len(),
            bbox: shift(&hull(tokens.iter().map(|t| &t.bbox)), left, top),
            tokens: tokens.iter().map(token).collect(),
            glyphs: renumber(&row.glyphs),
        });
    }
    if rows.is_empty() {
        return None;
    }
    let glyph = |g: &Glyph| {
        Some(Glyph {
            id: ids[&g.id],
            bbox: shift(&g.bbox, left, top),
            advance: g.advance.map(|b| shift(&b, left, top)),
            origin: g.origin.map(|o| [o[0] - left, o[1] - top]),
            row: *numbers.get(&g.row)?,
            ..g.clone()
        })
    };
    let glyphs = text.glyphs.iter().filter(|g| ids.contains_key(&g.id)).map(glyph).collect::<Option<_>>()?;
    Some(Text { glyphs, rows, width: text.width, em: text.em })
}

/// The rules of a table in its own coordinates, as those of a page.
fn local_rules(strokes: &[Stroke]) -> Vec<Rule> {
    let rule = |r: &Stroke| {
        let half = (r.width / 2.0).max(0.05);
        let bbox = if r.is_horizontal {
            [r.start, r.at - half, r.end, r.at + half]
        } else {
            [r.at - half, r.start, r.at + half, r.end]
        };
        Rule { bbox, width: r.width, is_horizontal: r.is_horizontal }
    };
    strokes.iter().map(rule).collect()
}

/// The plain grid of a region with one row for each row of its text.
fn plain(size: [f64; 2], rules: &[Rule], text: &Text, bbox: &BBox) -> Option<Candidate> {
    let text = subset(text, bbox).filter(|t| t.rows.len() >= 3)?;
    let input = Input { bbox: *bbox, page: size, angle: 0, chars: &[], rules, paths: &[] };
    let is_filled =
        |c: &candidate::Cell| c.spec.rowspan == 1 && c.spec.colspan == 1 && !pyext::strip(&c.content).is_empty();
    hybrid::build(&input, &text).filter(|c| {
        c.score >= 0.98
            && c.capture == 1.0
            && c.order == 1.0
            && c.rows == text.rows.len()
            && c.cols >= 2
            && c.cells.iter().all(is_filled)
    })
}

/// Whether most rows have the same columns.
fn repeats_columns(text: &Text) -> bool {
    let wide = || text.rows.iter().map(|r| r.tokens.len()).filter(|count| *count >= 2);
    let support = |cols: usize| wide().filter(|count| *count == cols).count();
    let Some(cols) = geom::first_max(wide(), |cols| support(*cols) as f64) else { return false };
    if support(cols) < 3 || (support(cols) as f64) < 0.6 * text.rows.len() as f64 {
        return false;
    }
    let rows: Vec<&Row> = text.rows.iter().filter(|r| r.tokens.len() == cols).collect();
    let tolerance = (0.2 * text.em).max(0.5);
    let edge = |col: usize, side: usize| rows.iter().map(move |r| r.tokens[col].bbox[side]);
    let low = |col| edge(col, 0).fold(f64::INFINITY, f64::min);
    let high = |col, side| edge(col, side).fold(f64::NEG_INFINITY, f64::max);
    (0..cols).all(|col| high(col, 0) - low(col) <= tolerance)
        && (1..cols).all(|col| low(col) - high(col - 1, 2) >= 2.0 * text.width)
}

/// The regions right of a rule down that rules divide only from there on.
pub fn find(input: &Input, text: &Text) -> Vec<Region> {
    if text.glyphs.iter().any(|g| g.direction != Some(0)) {
        return Vec::new();
    }
    let size = input.size();
    let width = size[0];
    let strokes = input.strokes();
    let (across, down): (Vec<&Stroke>, Vec<&Stroke>) = strokes.iter().partition(|r| r.is_horizontal);
    let tolerance = (0.12 * text.em).max(0.5);
    let full: Vec<f64> = across.iter().filter(|r| r.length() >= 0.9 * width).map(|r| r.at).collect();
    let rules = local_rules(&strokes);
    let mut output: Vec<Region> = Vec::new();
    for line in down {
        if !(0.1 * width < line.at && line.at < 0.8 * width) {
            continue;
        }
        let is_partial = |r: &&&Stroke| {
            (r.start - line.at).abs() <= tolerance
                && width - r.end <= 3.0 * tolerance
                && line.start - tolerance <= r.at
                && r.at <= line.end + tolerance
        };
        let separators = clusters(across.iter().filter(is_partial).map(|r| r.at), tolerance).len();
        let upper = full.iter().copied().filter(|y| line.start - 2.0 * tolerance <= *y && *y <= line.start);
        let lower = full.iter().copied().filter(|y| line.end <= *y && *y <= line.end + 2.0 * tolerance);
        let (Some(top), Some(bottom)) = (geom::largest(upper), geom::smallest(lower)) else { continue };
        let bbox = [line.at, top, width, bottom];
        let is_known =
            |r: &Region| (bbox[0] - r.bbox[0]).abs() <= tolerance && (bbox[1] - r.bbox[1]).abs() <= tolerance;
        if separators < 3 || output.iter().any(is_known) {
            continue;
        }
        let Some(own) = subset(text, &bbox).filter(|t| t.rows.len() == separators + 1) else { continue };
        let child = plain(size, &rules, text, &bbox);
        if child.is_none() && !repeats_columns(&own) {
            continue;
        }
        if subset(text, &[0.0, top, line.at, bottom]).is_some_and(|parent| parent.rows.len() < own.rows.len()) {
            output.push(Region { bbox, child });
        }
    }
    output
}

/// Whether a grid keeps the cells of the smaller tables apart.
pub fn preserves(found: &Candidate, regions: &[Region]) -> bool {
    let owners: HashMap<usize, usize> =
        found.cells.iter().enumerate().flat_map(|(i, c)| c.sources.iter().map(move |s| (*s, i))).collect();
    regions.iter().all(|region| {
        let Some(child) = &region.child else { return false };
        let mut taken = HashSet::new();
        child.cells.iter().all(|cell| {
            let mut own = cell.sources.iter().map(|s| owners.get(s));
            let Some(first) = own.next().flatten() else { return false };
            own.all(|other| other == Some(first)) && taken.insert(*first)
        })
    })
}

/// The grid of a table of two columns that ends with a smaller table.
pub fn build(input: &Input, text: &Text, regions: &[Region]) -> Option<Candidate> {
    let [region] = regions else { return None };
    let [split, top, width, bottom] = region.bbox;
    let child = region.child.as_ref()?;
    let size = input.size();
    let height = size[1];
    if text.glyphs.iter().any(|g| geom::center_y(&g.bbox) >= bottom) {
        return None;
    }
    let rules = local_rules(&input.strokes());
    let upper = plain(size, &rules, text, &[0.0, 0.0, width, top]).filter(|c| c.cols == 2)?;
    let mut specs = Vec::new();
    for cell in &upper.cells {
        let Spec { row, col, bbox, .. } = cell.spec;
        let (left, right, colspan) = if col == 0 { (0.0, split, 1) } else { (split, width, child.cols) };
        specs.push(Spec { colspan, ..Spec::single(row, col.min(1), [left, bbox[1], right, bbox[3]]) });
    }
    specs.push(Spec { rowspan: child.rows, ..Spec::single(upper.rows, 0, [0.0, top, split, height]) });
    for cell in &child.cells {
        let mut bbox = shift(&cell.spec.bbox, -split, -top);
        if cell.spec.row + 1 == child.rows {
            bbox[3] = height;
        }
        specs.push(Spec::single(cell.spec.row + upper.rows, cell.spec.col + 1, bbox));
    }
    let options = Options {
        structure: upper.score.min(child.score),
        issues: vec!["evidence=hierarchical_rule_bands"],
        uses_index: true,
        needs_whole_tokens: true,
        ..Options::default()
    };
    let (rows, cols) = (upper.rows + child.rows, child.cols + 1);
    let found = candidate::build(Origin::SparseHybrid, rows, cols, &specs, text, options)
        .filter(|c| c.capture == 1.0 && c.order == 1.0)?;
    let sources = |c: &candidate::Cell| -> HashSet<usize> { c.sources.iter().copied().collect() };
    // The cells of the upper part come first, in the same order.
    let is_same = upper.cells.iter().zip(&found.cells).all(|(a, b)| sources(a) == sources(b));
    (is_same && preserves(&found, regions)).then_some(found)
}

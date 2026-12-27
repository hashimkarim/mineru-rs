//! One block of text across several columns: the port of
//! `layout_gutter_risk.py`.

use std::sync::Arc;

use blocks::block::{Block, Kind};

use super::{Proof, is_upright, lines, scaled};
use crate::geom::{self, BBox};
use crate::model::Char;

/// A visible character with its box, baseline and size.
struct Glyph {
    is_letter: bool,
    bbox: BBox,
    baseline: f64,
    em: f64,
}

fn has_columns(glyphs: &[Glyph], bounds: &BBox, page_width: f64) -> bool {
    let [left, _, right, _] = *bounds;
    let is_inside = |g: &&Glyph| {
        let (x, y) = (geom::center_x(&g.bbox), geom::center_y(&g.bbox));
        left <= x && x <= right && bounds[1] <= y && y <= bounds[3]
    };
    let mut local: Vec<&Glyph> = glyphs.iter().filter(is_inside).collect();
    if local.len() < 8 * 24 {
        return false;
    }
    let em = geom::median(local.iter().map(|g| g.em));
    if !(0.25..=100.0).contains(&em) {
        return false;
    }
    local.sort_by(|a, b| geom::order(a.baseline, b.baseline));
    let mut rows: Vec<Vec<&Glyph>> = Vec::new();
    for glyph in local {
        match rows.last_mut() {
            Some(row) if glyph.baseline - row[0].baseline <= 0.22 * em => row.push(glyph),
            _ => rows.push(vec![glyph]),
        }
    }
    if rows.len() < 8 {
        return false;
    }
    let step = em / 16.0;
    let bins = ((right - left) / step).ceil() as usize + 1;
    let mut ink = vec![vec![false; bins]; rows.len()];
    for (row, marks) in rows.iter().zip(&mut ink) {
        for glyph in row {
            let start = ((glyph.bbox[0] - left) / step).max(0.0) as usize;
            let end = bins.min(((glyph.bbox[2] - left) / step).ceil().max(0.0) as usize);
            if start < end {
                marks[start..end].fill(true);
            }
        }
    }
    let share =
        |test: &dyn Fn(&Vec<bool>) -> bool| ink.iter().filter(|marks| test(marks)).count() as f64 / rows.len() as f64;
    let is_free: Vec<bool> = (0..bins).map(|i| share(&|marks| marks[i]) <= 0.1).collect();
    let mut cuts = Vec::new();
    let mut end = 0;
    for run in is_free.chunk_by(|a, b| a == b) {
        let start = end;
        end += run.len();
        let width = run.len() as f64 * step;
        if !run[0]
            || !(0.18 * em <= width && width <= 2.5 * em)
            || (start.min(bins - end) as f64) * step < 0.1 * page_width
        {
            continue;
        }
        let is_between = |marks: &Vec<bool>| {
            marks[start.saturating_sub(9)..start].contains(&true) && marks[end..bins.min(end + 9)].contains(&true)
        };
        if share(&is_between) >= 0.7 {
            cuts.push(left + (start + end) as f64 * step / 2.0);
        }
    }
    if cuts.len() < 2 {
        return false;
    }
    let edges: Vec<f64> = [left].into_iter().chain(cuts.iter().copied()).chain([right]).collect();
    let widths: Vec<f64> = edges.windows(2).map(|pair| pair[1] - pair[0]).collect();
    if widths.iter().any(|width| *width < 0.1 * page_width) {
        return false;
    }
    let is_full = |row: &&Vec<&Glyph>| {
        let mut lanes: Vec<Vec<&Glyph>> = vec![Vec::new(); widths.len()];
        for glyph in *row {
            lanes[cuts.partition_point(|cut| *cut < geom::center_x(&glyph.bbox))].push(glyph);
        }
        lanes.iter().zip(&widths).all(|(lane, width)| {
            let extent = geom::hull(lane.iter().map(|g| &g.bbox)).map_or(0.0, |b| geom::width(&b));
            lane.iter().filter(|g| g.is_letter).count() >= 8 && extent >= 0.65 * width
        })
    };
    rows.iter().filter(is_full).count() as f64 >= 0.8 * rows.len() as f64
}

pub fn has_collapsed_columns(blocks: &[Block], proof: &Proof) -> bool {
    let is_wide = |block: &&Block| {
        block.kind == Kind::Text
            && is_upright(block)
            && lines(block).len() >= 8
            && block.bbox.is_some_and(|b| geom::width(&b) >= 0.6 && geom::height(&b) >= 0.045)
    };
    let mut wide = blocks.iter().filter(is_wide).filter_map(|b| b.bbox).peekable();
    if wide.peek().is_none() {
        return false;
    }
    let glyph = |c: &Arc<Char>| {
        let is_usable = !pyext::strip(&c.text).is_empty() && c.font.size > 0.0;
        c.origin.filter(|_| is_usable).map(|origin| Glyph {
            is_letter: pyext::all(&c.text, pyext::is_alpha),
            bbox: c.tight.unwrap_or(c.bbox),
            baseline: origin[1],
            em: c.font.size,
        })
    };
    let glyphs: Vec<Glyph> = proof.lines().iter().flat_map(|line| line.chars()).filter_map(glyph).collect();
    wide.any(|b| has_columns(&glyphs, &scaled(&b, proof.size), proof.size[0]))
}

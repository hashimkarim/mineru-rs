//! The regions of a page as PaddleOCR's pipeline PaddleOCR-VL 1.8 takes them
//! from the same model: the port of `layout_analysis/{processors,utils}.py`
//! in PaddleX, as far as its default options go.

use std::collections::BTreeSet;

use pyext::argsort;

use super::decode::{Candidate, ranks};
use super::quads::{Cover, plain_area};
use super::{Answer, Label, Pixels, Quad};

#[derive(Clone, Debug, PartialEq)]
pub struct Region {
    pub label: Label,
    pub score: f32,
    pub bbox: Pixels,
    pub quad: Quad,
}

/// The least score is above this.
const THRESHOLD: f32 = 0.3;

/// The place of each candidate in the reading order.
fn order(answer: &Answer, kept: &[&Candidate]) -> Vec<usize> {
    if kept.len() <= 1 {
        return vec![0; kept.len()];
    }
    let n = answer.n;
    let ids: Vec<usize> = kept.iter().map(|c| c.query).collect::<BTreeSet<_>>().into_iter().collect();
    let part = |all: &[f32]| ids.iter().flat_map(|i| ids.iter().map(move |j| all[i * n + j])).collect::<Vec<f32>>();
    let ranks = ranks(&part(&answer.relative), &part(&answer.successor), ids.len(), |votes| votes.iter().sum());
    kept.iter().map(|c| ranks[ids.partition_point(|id| *id < c.query)]).collect()
}

/// Leaves out what others with a higher score cover.
fn suppress(kept: &[&Candidate], covers: &[Cover]) -> Vec<usize> {
    let scores: Vec<f64> = kept.iter().map(|c| f64::from(c.score)).collect();
    let mut left: Vec<usize> = argsort(&scores).into_iter().rev().collect();
    let mut out = Vec::new();
    while !left.is_empty() {
        let best = left.remove(0);
        out.push(best);
        left.retain(|other| {
            let shared = covers[best].shared(&covers[*other]);
            let both = covers[best].area + covers[*other].area - shared;
            let share = if both > 0.0 { shared / both } else { 0.0 };
            share < if kept[best].label == kept[*other].label { 0.6 } else { 0.98 }
        });
    }
    out
}

/// The size of an image from its corners, in `f32`.
fn area_f32(quad: &Quad) -> f32 {
    let points = quad.map(|p| p.map(|v| v as f32));
    let next = points.iter().cycle().skip(1);
    let sum = points.iter().zip(next).fold(0f32, |sum, (a, b)| sum + (a[0] * b[1] - b[0] * a[1]));
    sum.abs() / 2.0
}

/// Regions of these kinds take in others that lie in them.
fn takes_in(label: Label) -> bool {
    use Label::*;
    matches!(label, Chart | DisplayFormula | DocTitle | InlineFormula | ParagraphTitle)
}

/// The regions of a page of `w` by `h` pixels, in reading order.
pub fn regions(answer: &Answer, w: usize, h: usize) -> Vec<Region> {
    let kept: Vec<&Candidate> = answer.candidates.iter().filter(|c| c.score > THRESHOLD).collect();
    let covers: Vec<Cover> = kept.iter().map(|c| Cover::of(&c.quad)).collect();
    let order = order(answer, &kept);
    let mut left = suppress(&kept, &covers);
    // Images of the whole page say nothing, unless there is nothing else.
    let most = if w > h { 0.82 } else { 0.93 } * w as f64 * h as f64;
    let is_page = |at: &usize| kept[*at].label == Label::Image && area_f32(&kept[*at].quad) > most as f32;
    if left.len() > 1 && !left.iter().all(is_page) {
        left.retain(|at| !is_page(at));
    }
    let is_inner = |at: usize| {
        let lies_in = |other: usize| {
            other != at && takes_in(kept[other].label) && covers[at].shared(&covers[other]) / covers[at].area >= 0.9
        };
        covers[at].area > 0.0 && left.iter().any(|other| lies_in(*other))
    };
    let left: Vec<usize> = left.iter().copied().filter(|at| !is_inner(*at)).collect();
    let sorted = argsort(&left.iter().map(|at| order[*at] as f64).collect::<Vec<_>>());
    let region = |at: usize| {
        let Candidate { label, score, quad, bbox, .. } = *kept[left[at]];
        let [x0, y0, x1, y1] = bbox.map(|v| v.round_ties_even() as i64);
        let bbox = [x0.max(0), y0.max(0), x1.min(w as i64), y1.min(h as i64)];
        (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(Region { label, score, bbox, quad })
    };
    sorted.into_iter().filter_map(region).collect()
}

/// The regions without those that others cover, and without whole lists of
/// references.
pub fn without_overlaps(regions: &[Region]) -> Vec<Region> {
    use Label::*;
    let all: Vec<&Region> = regions.iter().filter(|r| r.label != Reference).collect();
    let covers: Vec<Cover> = all.iter().map(|r| Cover::of(&r.quad)).collect();
    let areas: Vec<f64> = all.iter().map(|r| plain_area(&r.quad)).collect();
    let mut is_dropped = vec![false; all.len()];
    for (i, one) in all.iter().enumerate() {
        let [x0, y0, x1, y1] = one.bbox;
        is_dropped[i] |= x1 - x0 < 6 || y1 - y0 < 6;
        for (j, other) in all.iter().enumerate().skip(i + 1) {
            if is_dropped[i] || is_dropped[j] {
                continue;
            }
            let least = covers[i].area.min(covers[j].area);
            let share = if least > 0.0 { covers[i].shared(&covers[j]) / least } else { 0.0 };
            let pair = [one.label, other.label];
            if pair.contains(&InlineFormula) && share > 0.5 {
                is_dropped[i] |= one.label == InlineFormula;
                is_dropped[j] |= other.label == InlineFormula;
                continue;
            }
            if share <= 0.7 {
                continue;
            }
            // Pictures may lie in text and tables, but text not in tables.
            let has_visual = pair.iter().any(|label| label.is_visual());
            let is_apart = !pair.contains(&Table) || pair.iter().all(|label| label.is_visual());
            if has_visual && one.label != other.label && is_apart {
                continue;
            }
            is_dropped[if areas[i] >= areas[j] { j } else { i }] = true;
        }
    }
    all.into_iter().zip(is_dropped).filter(|(_, is_dropped)| !is_dropped).map(|(region, _)| region.clone()).collect()
}

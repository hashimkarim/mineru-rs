//! Ties captions to figures where the structure does not: the port of
//! `tagged_captions.py`.

use std::collections::HashMap;

use blocks::block::{BBox, Kind};
use native::captions::is_caption;
use native::geom;
use pyext::re;

use crate::assemble::Tagged;
use crate::tree::NodeId;

/// Paragraphs and captions that stand on one page and refer to nothing, and
/// whether they are captions by the structure.
pub type Loose = HashMap<NodeId, bool>;

/// The length of the number with which the caption of a figure begins.
pub fn figure_number(text: &str) -> Option<usize> {
    let pattern = re!(r"(?i)^\s*(?:fig(?:ure)?\.?\s*|图\s*)\d+(?:(?:\s*\.\s*|[-–])\d+)*(?:[.．:：]\s+|\s*[:：]\s*)");
    pattern.find(text).map(|found| found.end)
}

/// How often each element has a block.
pub fn count(blocks: &[Tagged]) -> HashMap<NodeId, usize> {
    let mut counts = HashMap::new();
    for id in blocks.iter().filter_map(|b| b.node) {
        *counts.entry(id).or_insert(0) += 1;
    }
    counts
}

fn bind(caption: &mut Tagged, figure: &str) {
    caption.block.kind = Kind::ImageCaption;
    caption.block.hints.structure.get_or_insert_default().inferred_parent = Some(figure.to_string());
}

/// The figure right above or below a caption, if no other could be meant.
fn neighbour(blocks: &[Tagged], at: usize, is_declared: bool, figures: &[usize]) -> Option<usize> {
    let bbox = |i: usize| blocks[i].block.bbox;
    let q = bbox(at)?;
    let height = geom::height(&q).min(0.018);
    let mut options: Vec<(f64, usize, BBox)> = Vec::new();
    for &figure in figures {
        let p = bbox(figure)?;
        let gap = (q[1] - p[3]).max(p[1] - q[3]);
        if 0.0 <= gap && gap <= 2.0 * height && geom::overlap_x(&q, &p) >= 0.7 {
            options.push((gap, figure, p));
        }
    }
    options.sort_by(|a, b| geom::order(a.0, b.0));
    let (gap, figure, p) = *options.first()?;
    let is_below = q[1] >= p[3];
    if figure.abs_diff(at) != 1
        || options.get(1).is_some_and(|other| other.0 - gap <= 0.5 * height)
        || ((q[0] + q[2]) - (p[0] + p[2])).abs() > 0.36 * geom::width(&q).max(geom::width(&p))
        || !is_declared && !is_below
    {
        return None;
    }
    let (top, bottom) = if is_below { (p[3], q[1]) } else { (q[3], p[1]) };
    let (left, right) = (q[0].max(p[0]), q[2].min(p[2]));
    for (i, tagged) in blocks.iter().enumerate() {
        let Some(b) = tagged.block.bbox.filter(|_| i != at && i != figure) else { continue };
        let kind = tagged.block.kind;
        if kind == Kind::Image {
            // A row of panels of the same height has one caption for all.
            let gap = (b[0] - p[2]).max(p[0] - b[2]);
            if 0.0 <= gap
                && gap <= 0.2 * geom::width(&b).min(geom::width(&p))
                && (b[1] - p[1]).abs().max((b[3] - p[3]).abs()) <= 0.15 * geom::height(&p)
            {
                return None;
            }
        }
        let is_between = right.min(b[2]) > left.max(b[0]) && bottom.min(b[3]) > top.max(b[1]);
        let is_beside = matches!(kind, Kind::Image | Kind::Table | Kind::Equation | Kind::Code)
            && geom::overlap_y(&p, &b) >= 0.5
            && q[2].min(b[2]) - q[0].max(b[0]) > 0.2 * geom::width(&q);
        if is_between || is_beside {
            return None;
        }
    }
    Some(figure)
}

/// The letter after the last of `(a)`, `(b)` and so on in the text, which
/// begins with one.
fn next_panel(text: &str, expected: Option<u32>) -> Option<u32> {
    let text = pyext::lstrip(text);
    let pattern = re!(r"(?i)\(([a-z])\.?\)");
    if pattern.find(text)?.start != 0 {
        return None;
    }
    let labels: Vec<u32> = pattern
        .captures_all(text)
        .iter()
        .filter_map(|c| c[1].chars().flat_map(char::to_lowercase).next().map(u32::from))
        .collect();
    let first = labels[0];
    let is_run = labels.iter().zip(first..).all(|(label, wanted)| *label == wanted);
    (is_run && expected.is_none_or(|e| e == first)).then(|| labels[labels.len() - 1] + 1)
}

/// Whether a line goes on right below the one before it with the same height
/// and center.
fn goes_on(previous: &Tagged, next: &Tagged, loose: &Loose) -> bool {
    let is_loose = next.node.is_some_and(|id| loose.contains_key(&id));
    if next.block.kind != Kind::Text || next.block.hints.angle != 0 || !is_loose || next.owner().is_some() {
        return false;
    }
    let lines = |tagged: &Tagged| tagged.block.hints.lines.clone().unwrap_or_default();
    let (before, after) = (lines(previous), lines(next));
    let (Some(a), Some(b)) = (before.last(), after.first()) else { return false };
    let height = geom::height(a);
    let gap = b[1] - a[3];
    height > 0.0
        && 0.0 <= gap
        && gap <= 0.55 * height
        && (geom::height(b) - height).abs() <= 0.12 * height
        && (a[0] + a[2] - b[0] - b[2]).abs() <= 0.1 * geom::width(a)
        && geom::overlap_x(a, b) >= 0.9
}

/// Ties captions to figures, given by their places, with the lines about the
/// panels of the figure that follow.
pub fn bind_moved(blocks: &mut [Tagged], pairs: &[(usize, usize)], loose: &Loose) {
    for &(figure, lead) in pairs {
        let name = blocks[figure].name().unwrap_or_default().to_string();
        bind(&mut blocks[lead], &name);
        let text = blocks[lead].block.plain();
        let mut expected = figure_number(&text).and_then(|end| next_panel(&text[end..], None));
        for i in lead + 1..blocks.len() {
            if expected.is_none() || !goes_on(&blocks[i - 1], &blocks[i], loose) {
                break;
            }
            expected = next_panel(&blocks[i].block.plain(), expected);
            if expected.is_none() {
                break;
            }
            bind(&mut blocks[i], &name);
        }
    }
}

/// Ties numbered captions to the only figure beside them.
pub fn bind_loose(blocks: &mut [Tagged], loose: &Loose) {
    let is_figure = |b: &Tagged| b.block.kind == Kind::Image && b.block.bbox.is_some() && b.node.is_some();
    let figures: Vec<usize> = (0..blocks.len()).filter(|i| is_figure(&blocks[*i])).collect();
    if figures.is_empty() {
        return;
    }
    let counts = count(blocks);
    let is_single = |b: &Tagged| b.node.is_some_and(|id| counts[&id] == 1);
    let mut found: Vec<(String, Vec<usize>)> = Vec::new();
    for (i, tagged) in blocks.iter().enumerate() {
        let Some(is_declared) = tagged.node.and_then(|id| loose.get(&id)) else { continue };
        if !is_single(tagged) || tagged.block.kind != Kind::Text || tagged.block.bbox.is_none() {
            continue;
        }
        let text = tagged.block.plain();
        if !re!(r"(?i)^\s*(?:fig(?:ure)?[.\s\d]|图\s*\d)").is_match(&text) || !is_caption(&text) {
            continue;
        }
        let Some(figure) = neighbour(blocks, i, *is_declared, &figures) else { continue };
        let name = blocks[figure].name().unwrap_or_default().to_string();
        match found.iter_mut().find(|(other, _)| *other == name) {
            Some((_, captions)) => captions.push(i),
            None => found.push((name, vec![i])),
        }
    }
    let is_free = |name: &str| {
        let is_it = |b: &&Tagged| b.name() == Some(name);
        !blocks.iter().any(|b| b.owner() == Some(name)) && blocks.iter().filter(is_it).count() == 1
    };
    found.retain(|(name, captions)| captions.len() == 1 && is_free(name));
    for (name, captions) in found {
        bind(&mut blocks[captions[0]], &name);
    }
}

//! Figures that are images in the file, with the text on them: the last part
//! of `graphics.py` and `raster_composites.py`.

use std::collections::BTreeSet;

use super::{labels, usual_height};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::model::Line;
use crate::source::{BoxMap, Source};

/// Images below this share of the page need a reason to be kept.
const SMALLEST: f64 = 0.0038;
/// The common area from which on an image belongs to another block.
const CONTAINED: f64 = 0.5;

fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

fn is_near(a: &BBox, b: &BBox) -> bool {
    a.iter().zip(b).all(|(x, y)| (x - y).abs() <= 0.5)
}

fn is_in(bbox: &BBox, containers: &[BBox]) -> bool {
    containers.iter().any(|c| geom::share_of_smaller(bbox, c) >= CONTAINED)
}

/// Joins stripes of one image that lie below each other.
fn join_tiles(boxes: &[BBox], size: Size) -> Vec<BBox> {
    let page = size[0].max(0.0) * size[1].max(0.0);
    if boxes.len() < 3 || page <= 0.0 {
        return boxes.to_vec();
    }
    let tolerance = (0.002 * size[0]).max(0.75);
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    order.sort_by(|a, b| {
        let key = |i: usize| [boxes[i][0], boxes[i][2], boxes[i][1]];
        key(*a).partial_cmp(&key(*b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for i in order {
        let fits = |group: &&mut Vec<usize>| {
            [0, 2].iter().all(|e| (boxes[i][*e] - geom::median(group.iter().map(|j| boxes[*j][*e]))).abs() <= tolerance)
        };
        match groups.iter_mut().find(fits) {
            Some(group) => group.push(i),
            None => groups.push(vec![i]),
        }
    }
    let mut merged = Vec::new();
    let mut consumed = BTreeSet::new();
    for mut group in groups {
        group.sort_by(|a, b| geom::order(boxes[*a][1], boxes[*b][1]).then(geom::order(boxes[*a][3], boxes[*b][3])));
        let mut segments: Vec<Vec<usize>> = Vec::new();
        for i in group {
            let b = &boxes[i];
            let goes_on = |segment: &&mut Vec<usize>| {
                let last = &boxes[segment[segment.len() - 1]];
                let higher = geom::height(last).max(0.1).max(geom::height(b).max(0.1));
                b[1] - last[3] <= (0.5 * higher).max(1.0)
            };
            match segments.last_mut().filter(goes_on) {
                Some(segment) => segment.push(i),
                None => segments.push(vec![i]),
            }
        }
        for segment in segments.iter().filter(|s| s.len() >= 3) {
            let whole = hull(segment.iter().map(|i| &boxes[*i]));
            let width = geom::width(&whole);
            let covered = pyext::pysum(segment.iter().map(|i| geom::height(&boxes[*i]).max(0.0)));
            if geom::area(&whole) / page >= SMALLEST
                && (0.12 * size[0]..=0.9 * size[0]).contains(&width)
                && covered / geom::height(&whole).max(0.1) >= 0.9
            {
                merged.push(whole);
                consumed.extend(segment.iter().copied());
            }
        }
    }
    merged.extend((0..boxes.len()).filter(|i| !consumed.contains(i)).map(|i| boxes[i]));
    merged.sort_by(super::strong::by_place);
    merged
}

/// Whether a page's text stands on this image.
pub fn is_text_background(source: &Source, bbox: &BBox) -> bool {
    if geom::area(bbox) < 0.6 * source.size[0] * source.size[1] {
        return false;
    }
    let lines = source.lines();
    let members = lines.iter().filter(|l| l.is_upright() && geom::share_in(&l.bbox, bbox) >= 0.9);
    let lengths: Vec<usize> = members.map(|l| pyext::len(&l.text)).collect();
    lengths.iter().filter(|n| **n >= 12).count() >= 8 && lengths.iter().sum::<usize>() >= 300
}

/// Without photos that lie in a frame of their own.
fn drop_framed(source: &Source, boxes: &[BBox], containers: &[BBox]) -> Vec<BBox> {
    let mut proven: Vec<(BBox, BBox)> = Vec::new();
    for info in &source.composites {
        proven.extend(info.occluded.iter().chain(info.pair.as_ref().map(|p| &p.0)).map(|inner| (info.bbox, *inner)));
    }
    let centers: Vec<(f64, f64)> =
        source.lines().iter().map(|l| (geom::center_x(&l.bbox), geom::center_y(&l.bbox))).collect();
    let mut consumed = BTreeSet::new();
    for (i, outer) in boxes.iter().enumerate() {
        let (width, height) = (geom::width(outer), geom::height(outer));
        if width.min(height) <= 0.0 {
            continue;
        }
        for (j, inner) in boxes.iter().enumerate() {
            if i == j || proven.contains(&(*outer, *inner)) || geom::area(inner) >= geom::area(outer) {
                continue;
            }
            let is_frame = geom::share_in(inner, outer) >= 0.999
                && geom::area(inner) / geom::area(outer) >= 0.85
                && (0.0..=0.08 * width).contains(&(inner[0] - outer[0]))
                && (0.0..=0.08 * width).contains(&(outer[2] - inner[2]))
                && (0.0..=0.08 * height).contains(&(inner[1] - outer[1]))
                && (0.0..=0.08 * height).contains(&(outer[3] - inner[3]));
            if !is_frame {
                continue;
            }
            if is_in(outer, containers) {
                break;
            }
            if !centers.iter().any(|(x, y)| geom::contains(outer, *x, *y) && !geom::contains(inner, *x, *y)) {
                consumed.insert(j);
            }
        }
    }
    boxes.iter().enumerate().filter(|(i, _)| !consumed.contains(i)).map(|(_, b)| *b).collect()
}

/// Whether a small image is large enough beside the text to matter.
fn is_meaningful(source: &Source, bbox: &BBox) -> bool {
    let lines = source.lines();
    if !lines.iter().any(|l| l.is_upright()) {
        return false;
    }
    let em = usual_height(&lines, 0.0);
    geom::width(bbox).min(geom::height(bbox)) >= 3.0 * em
        && geom::area(bbox) >= 0.0005 * source.size[0] * source.size[1]
        && !lines.iter().any(|l| geom::share_in(&l.bbox, bbox) > 0.01)
}

/// The one piece of text between two images on a row.
fn between<'a>(lines: &[&'a Line], left: &BBox, right: &BBox, claimed: &BTreeSet<i64>, em: f64) -> Option<&'a Line> {
    let (a, b) = (geom::height(left).max(0.1), geom::height(right).max(0.1));
    let common = (left[3].min(right[3]) - left[1].max(right[1])).max(0.0);
    if a.max(b) / a.min(b) > 1.25 || common / a.min(b) < 0.8 || !(0.0..=1.5 * em).contains(&(right[0] - left[2])) {
        return None;
    }
    let slack = (0.25 * em).max(0.5);
    let band = left[1].max(right[1]) - slack..=left[3].min(right[3]) + slack;
    let is_member = |l: &&&Line| {
        !claimed.contains(&l.source)
            && l.is_upright()
            && l.split_from_row
            && l.row.is_some()
            && (left[2] - slack..=right[0] + slack).contains(&geom::center_x(&l.bbox))
            && band.contains(&geom::center_y(&l.bbox))
    };
    let mut members = lines.iter().filter(is_member);
    let member = members.next().filter(|_| members.next().is_none())?;
    let fits = (member.bbox[0] - left[2]).abs() <= slack && (member.bbox[2] - right[0]).abs() <= slack;
    fits.then_some(*member)
}

/// Joins at least three images on a row of text with the text between them.
fn join_inline(
    source: &Source,
    boxes: &[BBox],
    containers: &[BBox],
    claimed: &BTreeSet<i64>,
) -> Vec<(BBox, Option<i64>)> {
    if boxes.len() < 3 {
        return boxes.iter().map(|b| (*b, None)).collect();
    }
    let all = source.lines();
    let free: Vec<&Line> = all.iter().filter(|l| !claimed.contains(&l.source)).copied().collect();
    let em = usual_height(&free, 1.0);
    let mut gaps: Vec<((usize, usize), &Line)> = Vec::new();
    let mut group: Vec<usize> = (0..boxes.len()).collect();
    for (i, a) in boxes.iter().enumerate() {
        for (j, b) in boxes.iter().enumerate().filter(|(j, b)| i != *j && a[0] < b[0]) {
            if let Some(member) = between(&all, a, b, claimed, em) {
                gaps.push(((i, j), member));
                let (from, to) = (group[j], group[i]);
                group.iter_mut().filter(|g| **g == from).for_each(|g| *g = to);
            }
        }
    }
    let mut output = Vec::new();
    let mut consumed = BTreeSet::new();
    let mut seen = BTreeSet::new();
    for g in group.iter().filter(|g| seen.insert(**g)) {
        let mut members: Vec<usize> = (0..boxes.len()).filter(|i| group[*i] == *g).collect();
        members.sort_by(|a, b| geom::order(boxes[*a][0], boxes[*b][0]));
        let gap = |w: &[usize]| gaps.iter().find(|(pair, _)| *pair == (w[0], w[1])).map(|(_, l)| *l);
        let Some(texts) = members.windows(2).map(gap).collect::<Option<Vec<&Line>>>() else { continue };
        if members.len() < 3 || texts.iter().any(|l| l.row != texts[0].row) {
            continue;
        }
        let whole = hull(members.iter().map(|i| &boxes[*i]).chain(texts.iter().map(|l| &l.bbox)));
        let is_foreign = |l: &&Line| {
            let (x, y) = (geom::center_x(&l.bbox), geom::center_y(&l.bbox));
            geom::contains(&whole, x, y)
                && !texts.iter().any(|t| t.source == l.source)
                && !members.iter().any(|i| geom::contains(&boxes[*i], x, y))
        };
        if !is_in(&whole, containers) && !free.iter().any(is_foreign) {
            output.push((whole, texts[0].row));
            consumed.extend(members);
        }
    }
    output.extend((0..boxes.len()).filter(|i| !consumed.contains(i)).map(|i| (boxes[i], None)));
    output.sort_by(|a, b| super::strong::by_place(&a.0, &b.0));
    output
}

/// The boxes of the ink of all lines with text.
fn inks(source: &Source) -> Vec<BBox> {
    source.lines().iter().filter(|l| !pyext::strip(&l.text).is_empty()).map(|l| l.ink_or_box()).collect()
}

/// A shadow's box without the lines that stand on it beside its panel.
fn clip_shadow(source: &Source, outer: &BBox, inner: &BBox, ink: &BBox, foreign: &[BBox]) -> Option<BBox> {
    let mut crop = *outer;
    for line in foreign {
        let is_decoration = |p: &&pdfdoc::paths::PathInfo| {
            p.filled
                && p.fill.is_some_and(|c| c[3] >= 192)
                && geom::area(&p.bbox) <= (8.0 * geom::area(line)).min(0.18 * geom::area(outer))
                && geom::share_in(line, &p.bbox) >= 0.9
                && geom::share_in(&p.bbox, inner) <= 0.01
        };
        let decorations = source.paths.iter().filter(is_decoration).map(|p| p.bbox);
        let obstacle = decorations.reduce(|a, b| if geom::area(&b) > geom::area(&a) { b } else { a }).unwrap_or(*line);
        if geom::share_in(&obstacle, outer) <= 0.0 {
            continue;
        }
        let sides = [
            (obstacle[2] - crop[0], 0, obstacle[2], obstacle[2] <= inner[0]),
            (obstacle[3] - crop[1], 1, obstacle[3], obstacle[3] <= inner[1]),
            (crop[2] - obstacle[0], 2, obstacle[0], obstacle[0] >= inner[2]),
            (crop[3] - obstacle[1], 3, obstacle[1], obstacle[1] >= inner[3]),
        ];
        let choices = sides.into_iter().filter(|(loss, .., is_free)| *is_free && *loss >= 0.0);
        let (_, side, at, _) = choices.reduce(|a, b| if b.0 < a.0 { b } else { a })?;
        crop[side] = at;
    }
    (geom::share_in(ink, &crop) >= 0.96).then_some(crop)
}

/// Joins panels with their frames and shadows. Also returns the labels of
/// images that serve as cards.
fn join_composites(source: &Source, boxes: &[BBox]) -> (Vec<BBox>, BoxMap<BBox>) {
    let mut consumed: Vec<BBox> = Vec::new();
    let mut replaced: BoxMap<BBox> = BoxMap::default();
    let mut cards = BoxMap::default();
    let lines = inks(source);
    for info in &source.composites {
        let outer = info.bbox;
        if let Some((inner, crop)) = info.pair {
            let is_foreign = |b: &BBox| geom::share_in(b, &crop) >= 0.05 && geom::share_in(b, &inner) < 0.6;
            if crop == outer
                && boxes.contains(&outer)
                && boxes.contains(&inner)
                && !consumed.contains(&outer)
                && !consumed.contains(&inner)
                && !replaced.contains(&inner)
                && !lines.iter().any(is_foreign)
            {
                replaced.insert(outer, crop);
                consumed.push(inner);
            }
            continue;
        }
        let members: Vec<BBox> =
            info.inner.iter().filter(|b| boxes.contains(b) && !consumed.contains(b)).copied().collect();
        if consumed.contains(&outer) || !boxes.contains(&outer) || members.is_empty() && info.shadow_ink.is_some() {
            continue;
        }
        let inside = if info.shadow_ink.is_some() { &members } else { &info.inner };
        let margin = info.shadow_ink.map_or(0.0, |_| 0.05 * geom::width(&outer).min(geom::height(&outer)));
        let vicinity = geom::expand(&outer, margin);
        let is_foreign =
            |l: &&BBox| geom::share_in(l, &vicinity) >= 0.05 && !inside.iter().any(|b| geom::share_in(l, b) >= 0.6);
        let foreign: Vec<BBox> = lines.iter().filter(is_foreign).copied().collect();
        let mut crop = outer;
        match info.shadow_ink {
            None => {
                let is_label = |l: &&BBox| inside.iter().any(|b| geom::share_in(l, b) >= 0.9);
                let Some(label) = geom::hull(lines.iter().filter(is_label)) else { continue };
                if !foreign.is_empty() {
                    continue;
                }
                cards.insert(outer, label);
            }
            Some(ink) if !foreign.is_empty() => {
                let Some(clipped) = clip_shadow(source, &outer, &members[0], &ink, &foreign) else { continue };
                crop = clipped;
            }
            Some(_) => {}
        }
        replaced.insert(outer, crop);
        consumed.extend(members);
    }
    let kept = boxes.iter().filter(|b| !consumed.contains(b));
    (kept.map(|b| replaced.get(b).copied().unwrap_or(*b)).collect(), cards)
}

/// Images that others cover completely.
pub fn hidden(source: &Source, plain: &[BBox]) -> Vec<BBox> {
    let lines = inks(source);
    let mut composites: Vec<_> = source.composites.iter().collect();
    composites.sort_by(|a, b| geom::order(geom::area(&b.bbox), geom::area(&a.bbox)));
    let mut removed: Vec<BBox> = Vec::new();
    for info in composites {
        if !plain.contains(&info.bbox) || removed.contains(&info.bbox) {
            continue;
        }
        for inner in &info.occluded {
            if plain.contains(inner) && !lines.iter().any(|l| geom::share_in(l, inner) > 0.0) {
                removed.push(*inner);
            }
        }
    }
    removed
}

/// Without images that others cover, and with those joined that one image
/// was painted in.
fn drop_hidden(source: &Source, specs: Vec<(BBox, Option<i64>)>) -> Vec<(BBox, Option<i64>)> {
    let plain: Vec<BBox> = specs.iter().filter(|(_, row)| row.is_none()).map(|(b, _)| *b).collect();
    let mut removed = hidden(source, &plain);
    let in_row = |b: &BBox| specs.iter().any(|(o, row)| o == b && row.is_some());
    let available = |b: &BBox| plain.contains(b) && !removed.contains(b) && !in_row(b);
    let mut pairs: Vec<(BBox, BBox)> = Vec::new();
    for info in &source.composites {
        let inner = info.repainted.iter().filter(|b| available(b) && available(&info.bbox));
        pairs.extend(inner.map(|b| (*b, info.bbox)));
    }
    let lines = inks(source);
    let count = |b: &BBox| pairs.iter().map(|(x, y)| usize::from(x == b) + usize::from(y == b)).sum::<usize>();
    let mut replaced = BoxMap::default();
    for (inner, outer) in &pairs {
        let whole = geom::union(inner, outer);
        if count(inner) == 1 && count(outer) == 1 && !lines.iter().any(|l| geom::share_in(l, &whole) > 0.0) {
            replaced.insert(*outer, whole);
            removed.push(*inner);
        }
    }
    let kept = specs.into_iter().filter(|(b, row)| row.is_some() || !removed.contains(b));
    kept.map(|(b, row)| (if row.is_none() { replaced.get(&b).copied().unwrap_or(b) } else { b }, row)).collect()
}

/// Figures for the images that no other block holds, and the lines on them.
pub fn build(
    source: &Source,
    containers: &[BBox],
    claimed: &BTreeSet<i64>,
    confirmed: &[BBox],
) -> (Vec<Block>, BTreeSet<i64>) {
    let page = source.size[0].max(0.0) * source.size[1].max(0.0);
    if page <= 0.0 {
        return Default::default();
    }
    let mut signatures: Vec<BBox> = Vec::new();
    for bbox in source.signatures.iter().filter_map(|b| geom::clip(*b, source.size)) {
        if !is_in(&bbox, containers) && !signatures.iter().any(|s| is_near(&bbox, s)) {
            signatures.push(bbox);
        }
    }
    let clipped: Vec<BBox> = source.images.iter().filter_map(|b| geom::clip(*b, source.size)).collect();
    let mut boxes = join_tiles(&drop_framed(source, &clipped, containers), source.size);
    boxes.retain(|b| {
        !is_text_background(source, b)
            && (geom::area(b) / page >= SMALLEST || is_meaningful(source, b))
            && !is_in(b, containers)
            && !signatures.iter().any(|s| is_near(b, s))
    });
    let mut cards = BoxMap::default();
    if !source.composites.is_empty() {
        (boxes, cards) = join_composites(source, &boxes);
    }
    let mut specs: Vec<(BBox, Option<i64>)> = Vec::new();
    for spec in join_inline(source, &boxes, containers, claimed) {
        if !specs.contains(&spec) {
            specs.push(spec);
        }
    }
    if !source.composites.is_empty() {
        specs = drop_hidden(source, specs);
    }
    specs.extend(signatures.iter().chain(confirmed).map(|b| (*b, None)));
    specs.sort_by(|a, b| super::strong::by_place(&a.0, &b.0));
    let mut members: Vec<Vec<&Line>> = vec![Vec::new(); specs.len()];
    let mut taken = BTreeSet::new();
    for line in source.lines().into_iter().filter(|l| !claimed.contains(&l.source)) {
        let (x, y) = (geom::center_x(&line.bbox), geom::center_y(&line.bbox));
        let around = (0..specs.len()).filter(|i| geom::contains(&specs[*i].0, x, y));
        let smallest =
            around.min_by(|a, b| geom::order(geom::area(&specs[*a].0), geom::area(&specs[*b].0)).then(a.cmp(b)));
        if let Some(at) = smallest {
            members[at].push(line);
            taken.insert(line.source);
        }
    }
    let mut blocks = Vec::new();
    for ((bbox, row), members) in specs.iter().zip(&members) {
        let mut block = Block::image(*bbox, labels::content(members, source.size));
        block.inline_row = *row;
        block.card_label = if members.is_empty() { None } else { cards.get(bbox).copied() };
        block.retain(members);
        blocks.push(block);
    }
    blocks.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    (blocks, taken)
}

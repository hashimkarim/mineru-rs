//! Tidies what the layout model found: repeated and nested regions, formulas
//! in text, pictures in parts. The port of `_apply_layout_post_process`.

use std::cmp::Reverse;
use std::collections::HashMap;

use super::{Label, Pixels, Region};

/// A region and, for an image, the places of the images it took in.
struct Item {
    region: Region,
    parts: Vec<usize>,
}

fn area(b: &Pixels) -> f64 {
    ((b[2] - b[0]).max(0) * (b[3] - b[1]).max(0)) as f64
}

fn shared(a: &Pixels, b: &Pixels) -> f64 {
    area(&[a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])])
}

fn share_of_smaller(a: &Pixels, b: &Pixels) -> f64 {
    let least = area(a).min(area(b));
    if least <= 0.0 { 0.0 } else { shared(a, b) / least }
}

fn share_of_both(a: &Pixels, b: &Pixels) -> f64 {
    let shared = shared(a, b);
    let both = area(a) + area(b) - shared;
    if both <= 0.0 { 0.0 } else { shared / both }
}

/// How much of `a` lies in `b`.
fn share_in(a: &Pixels, b: &Pixels) -> f64 {
    if area(a) <= 0.0 { 0.0 } else { shared(a, b) / area(a) }
}

fn union(a: &Pixels, b: &Pixels) -> Pixels {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Sorts high numbers first.
fn down(v: f64) -> Reverse<ordered::F64> {
    Reverse(ordered::F64(v))
}

mod ordered {
    #[derive(PartialEq)]
    pub struct F64(pub f64);
    impl Eq for F64 {}
    impl PartialOrd for F64 {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            Some(self.cmp(other))
        }
    }
    impl Ord for F64 {
        fn cmp(&self, other: &Self) -> std::cmp::Ordering {
            self.0.total_cmp(&other.0)
        }
    }
}

pub fn clean(mut regions: Vec<Region>) -> Vec<Region> {
    let was_inline: Vec<bool> = regions.iter().map(|r| r.label == Label::InlineFormula).collect();
    relabel_formulas(&mut regions);
    let mut was_inline = was_inline.into_iter();
    regions.retain(|r| {
        let is_inline = was_inline.next() == Some(true) || r.label == Label::InlineFormula;
        let is_large = r.bbox[2] - r.bbox[0] >= 6 && r.bbox[3] - r.bbox[1] >= 6;
        r.label != Label::Reference && (is_inline || is_large)
    });
    let regions = drop_tables_of_tables(drop_repeated(regions));
    let (mut items, pairs) = merge(&regions);
    drop_nested_text(&mut items);
    drop_labels_in_images(&mut items);
    drop_captions_in_visuals(&mut items);
    drop_marginal_formulas(&mut items);
    let parts: HashMap<usize, Vec<usize>> = items.iter().map(|i| (i.region.index, i.parts.clone())).collect();
    let mut regions: Vec<Region> = items.into_iter().map(|i| i.region).collect();
    relabel_formulas(&mut regions);
    drop_formulas_that_are_images(&mut regions);
    let place = |r: &Region| match parts.get(&r.index) {
        Some(parts) if r.label == Label::Image && !parts.is_empty() => {
            pyext::median(&parts.iter().map(|i| *i as f64).collect::<Vec<_>>())
        }
        _ => r.index as f64,
    };
    regions.sort_by(|a, b| place(a).total_cmp(&place(b)).then(a.index.cmp(&b.index)));
    pairs.iter().for_each(|pair| group_pair(&mut regions, pair));
    order_nested(&mut regions);
    regions.iter_mut().enumerate().for_each(|(at, region)| region.index = at + 1);
    regions
}

/// A formula in some other region is in its text, one by itself is not.
fn relabel_formulas(regions: &mut [Region]) {
    let parents: Vec<Pixels> = regions
        .iter()
        .filter(|r| !r.label.is_formula() && !matches!(r.label, Label::FormulaNumber | Label::Reference))
        .map(|r| r.bbox)
        .collect();
    for region in regions.iter_mut().filter(|r| r.label.is_formula()) {
        let is_inside = parents.iter().any(|p| share_in(&region.bbox, p) >= 0.7);
        region.label = if is_inside { Label::InlineFormula } else { Label::DisplayFormula };
    }
}

/// A formula and its text, or a formula's number and anything else, are two
/// things even where they cover each other.
fn are_formula_and_other(a: &Region, b: &Region) -> bool {
    (a.label == Label::FormulaNumber) != (b.label == Label::FormulaNumber)
        || a.label.is_formula() != b.label.is_formula()
}

fn drop_repeated(regions: Vec<Region>) -> Vec<Region> {
    let mut order: Vec<usize> = (0..regions.len()).collect();
    order.sort_by_key(|&i| (down(regions[i].score), down(area(&regions[i].bbox)), regions[i].index));
    let mut dropped = vec![false; regions.len()];
    let mut kept = Vec::new();
    for (at, &current) in order.iter().enumerate() {
        if dropped[current] {
            continue;
        }
        let mut result = regions[current].clone();
        for &other in &order[at + 1..] {
            // Always by the first box, so that it does not grow over others.
            if !dropped[other]
                && !are_formula_and_other(&regions[current], &regions[other])
                && share_of_both(&regions[current].bbox, &regions[other].bbox) > 0.9
            {
                dropped[other] = true;
                result.bbox = union(&result.bbox, &regions[other].bbox);
            }
        }
        kept.push(result);
    }
    kept.sort_by_key(|r| r.index);
    kept
}

/// The boxes lie apart by at least this share of `parent` in one direction.
fn are_separate(parent: &Pixels, children: &[Pixels], gap: f64) -> bool {
    let x_gap = (parent[2] - parent[0]) as f64 * gap;
    let y_gap = (parent[3] - parent[1]) as f64 * gap;
    children.iter().enumerate().all(|(at, a)| {
        children[at + 1..]
            .iter()
            .all(|b| (a[0] - b[2]).max(b[0] - a[2]) as f64 >= x_gap || (a[1] - b[3]).max(b[1] - a[3]) as f64 >= y_gap)
    })
}

/// Drops a table that is made up of separate tables.
fn drop_tables_of_tables(regions: Vec<Region>) -> Vec<Region> {
    let mut tables: Vec<(usize, Pixels, f64)> = regions
        .iter()
        .enumerate()
        .filter(|(_, r)| r.label == Label::Table)
        .map(|(i, r)| (i, r.bbox, area(&r.bbox)))
        .collect();
    if tables.len() < 3 {
        return regions;
    }
    tables.sort_by(|a, b| a.2.total_cmp(&b.2));
    let mut dropped = vec![false; regions.len()];
    for &(index, parent, size) in &tables {
        let children: Vec<(Pixels, f64)> = tables
            .iter()
            .filter(|(i, _, area)| !dropped[*i] && 0.0 < *area && *area < size)
            .map(|(_, child, area)| (*child, shared(child, &parent), *area))
            .filter(|(_, inside, area)| *inside >= 0.90 * area)
            .map(|(child, inside, _)| (child, inside))
            .collect();
        let covered: f64 = children.iter().map(|c| c.1).sum();
        // Two may also be the head and the body of one table.
        let is_covered = match children.len() {
            0 | 1 => false,
            2 => covered >= 0.90 * size && children.iter().all(|c| c.1 >= 0.15 * size),
            _ => covered >= 0.80 * size,
        };
        let children: Vec<Pixels> = children.into_iter().map(|c| c.0).collect();
        dropped[index] = is_covered && are_separate(&parent, &children, 0.01);
    }
    let mut dropped = dropped.into_iter();
    regions.into_iter().filter(|_| dropped.next() == Some(false)).collect()
}

fn can_merge(a: &Region, b: &Region) -> bool {
    if are_formula_and_other(a, b) {
        return false;
    }
    if a.label != b.label && (a.label.is_visual() || b.label.is_visual()) {
        let has_table = a.label == Label::Table || b.label == Label::Table;
        return has_table && !(a.label.is_visual() && b.label.is_visual());
    }
    true
}

/// Several separate regions that are more certain cover most of this one.
fn is_better_apart(parent: &Region, children: &[&Region]) -> bool {
    let is_image = parent.label == Label::Image;
    if children.len() < 2 || !is_image && !parent.label.is_body_text() {
        return false;
    }
    let mut covered = 0.0;
    for child in children {
        let is_same = if is_image { child.label == Label::Image } else { child.label.is_body_text() };
        let inside = shared(&parent.bbox, &child.bbox);
        if !is_same || child.score < parent.score + 0.05 || inside < 0.9 * area(&child.bbox) {
            return false;
        }
        covered += inside;
    }
    let children: Vec<Pixels> = children.iter().map(|c| c.bbox).collect();
    covered >= area(&parent.bbox) * 2.0 / 3.0
        && are_separate(&parent.bbox, &children, if is_image { 0.10 } else { 0.03 })
}

fn is_weak_table_in(table: &Region, image: &Region) -> bool {
    image.label == Label::Image
        && image.score >= 0.8
        && table.score < 0.5
        && area(&table.bbox) <= area(&image.bbox) * 0.25
        && share_in(&table.bbox, &image.bbox) == 1.0
}

/// Large regions take in what mostly lies in them. Also gives the pairs of
/// images whose common box was dropped.
fn merge(regions: &[Region]) -> (Vec<Item>, Vec<[usize; 2]>) {
    let areas: Vec<f64> = regions.iter().map(|r| area(&r.bbox)).collect();
    let mut anchors: Vec<usize> = (0..regions.len()).collect();
    let mut candidates = anchors.clone();
    anchors.sort_by_key(|&i| (down(areas[i]), down(regions[i].score), regions[i].index));
    candidates.sort_by_key(|&i| (down(regions[i].score), down(areas[i]), regions[i].index));
    let mut is_used = vec![false; regions.len()];
    let mut kept: Vec<(usize, Item)> = Vec::new();
    let mut pairs = Vec::new();
    for at in anchors {
        if std::mem::replace(&mut is_used[at], true) {
            continue;
        }
        let anchor = &regions[at];
        if anchor.label == Label::Table && kept.iter().any(|(i, _)| is_weak_table_in(anchor, &regions[*i])) {
            continue;
        }
        let mut bbox = anchor.bbox;
        let (mut members, mut parts) = (Vec::new(), Vec::new());
        for &i in &candidates {
            let candidate = &regions[i];
            if is_used[i]
                || !can_merge(anchor, candidate)
                || share_of_smaller(&anchor.bbox, &candidate.bbox) <= 0.7
                || area(&union(&bbox, &candidate.bbox)) > areas[at] * 1.5
            {
                continue;
            }
            bbox = union(&bbox, &candidate.bbox);
            members.push(i);
            if anchor.label == Label::Image && candidate.label == Label::Image && areas[i] < areas[at] {
                parts.push(candidate.index);
            }
        }
        if is_better_apart(anchor, &members.iter().map(|&i| &regions[i]).collect::<Vec<_>>()) {
            if let [a, b] = parts[..] {
                pairs.push([a, b]);
            }
            continue;
        }
        members.into_iter().for_each(|i| is_used[i] = true);
        kept.push((at, Item { region: Region { bbox, ..anchor.clone() }, parts }));
    }
    kept.sort_by_key(|(at, item)| (item.region.index, *at));
    (kept.into_iter().map(|k| k.1).collect(), pairs)
}

/// Drops text inside of text of the same kind.
fn drop_nested_text(items: &mut Vec<Item>) {
    use Label::*;
    let is_text = |label: Label| {
        matches!(
            label,
            Text | VerticalText
                | Abstract
                | DocTitle
                | ParagraphTitle
                | ReferenceContent
                | Header
                | Footer
                | Footnote
                | AsideText
                | FigureTitle
                | VisionFootnote
        )
    };
    let mut order: Vec<usize> = (0..items.len()).filter(|&i| is_text(items[i].region.label)).collect();
    order.sort_by_key(|&i| (down(area(&items[i].region.bbox)), down(items[i].region.score)));
    let mut kept: Vec<usize> = Vec::new();
    let mut dropped = vec![false; items.len()];
    for i in order {
        let (label, b) = (items[i].region.label, items[i].region.bbox);
        let is_inside = kept.iter().map(|&k| &items[k].region).any(|p| {
            p.label == label && p.bbox[0] <= b[0] && p.bbox[1] <= b[1] && p.bbox[2] >= b[2] && p.bbox[3] >= b[3]
        });
        if is_inside {
            dropped[i] = true;
        } else {
            kept.push(i);
        }
    }
    let mut dropped = dropped.into_iter();
    items.retain(|_| dropped.next() == Some(false));
}

/// Drops the scattered labels of a screenshot, which are no titles.
fn drop_labels_in_images(items: &mut Vec<Item>) {
    let is_plain = |all: &[usize], items: &[Item]| all.iter().all(|&i| items[i].region.label == Label::Text);
    let texts: Vec<usize> = (0..items.len()).filter(|&i| items[i].region.label.is_body_text()).collect();
    if texts.len() < 3 || is_plain(&texts, items) {
        return;
    }
    let mut dropped = vec![false; items.len()];
    for image in items.iter().map(|i| &i.region).filter(|r| r.label == Label::Image) {
        let labels: Vec<usize> =
            texts.iter().copied().filter(|&i| share_in(&items[i].region.bbox, &image.bbox) == 1.0).collect();
        if labels.len() < 3 || is_plain(&labels, items) {
            continue;
        }
        let is_text = |i: &usize| {
            let text = &items[*i].region;
            text.score >= 0.8 || share_in(&image.bbox, &text.bbox) > 1.0 / 3.0
        };
        let has_formula =
            items.iter().any(|i| i.region.label.is_formula() && shared(&image.bbox, &i.region.bbox) != 0.0);
        if !labels.iter().any(is_text) && !has_formula {
            labels.into_iter().for_each(|i| dropped[i] = true);
        }
    }
    let mut dropped = dropped.into_iter();
    items.retain(|_| dropped.next() == Some(false));
}

/// Drops captions inside of pictures and tables, such as (a) and (b).
fn drop_captions_in_visuals(items: &mut Vec<Item>) {
    let visuals: Vec<Pixels> = items.iter().filter(|i| i.region.label.is_visual()).map(|i| i.region.bbox).collect();
    items.retain(|item| {
        let b = &item.region.bbox;
        let (x, y) = ((b[0] + b[2]) as f64 / 2.0, (b[1] + b[3]) as f64 / 2.0);
        let is_inside = |v: &Pixels| {
            let v64 = v.map(|n| n as f64);
            v64[0] <= x && x <= v64[2] && v64[1] <= y && y <= v64[3] && share_in(b, v) >= 0.8
        };
        !matches!(item.region.label, Label::FigureTitle | Label::VisionFootnote) || !visuals.iter().any(is_inside)
    });
}

fn drop_marginal_formulas(items: &mut Vec<Item>) {
    use Label::*;
    let is_marginal = |i: &&Item| matches!(i.region.label, Header | HeaderImage | Footer | FooterImage);
    let marginals: Vec<Pixels> = items.iter().filter(is_marginal).map(|i| i.region.bbox).collect();
    items.retain(|i| !i.region.label.is_formula() || marginals.iter().all(|m| share_in(&i.region.bbox, m) < 0.8));
}

/// Drops a formula with the very box of an image if nothing else is there.
fn drop_formulas_that_are_images(regions: &mut Vec<Region>) {
    let is_image = |r: &Region| r.label == Label::Image;
    let keep: Vec<bool> = regions
        .iter()
        .enumerate()
        .map(|(at, formula)| {
            formula.label != Label::InlineFormula
                || !regions.iter().any(|r| is_image(r) && r.bbox == formula.bbox)
                || regions
                    .iter()
                    .enumerate()
                    .any(|(i, r)| i != at && !is_image(r) && shared(&formula.bbox, &r.bbox) > 0.0)
        })
        .collect();
    let mut keep = keep.into_iter();
    regions.retain(|_| keep.next() == Some(true));
}

/// Two images side by side that were one, with their captions, come before
/// the two columns of text below them.
fn group_pair(regions: &mut [Region], pair: &[usize; 2]) {
    let found: Vec<usize> =
        (0..regions.len()).filter(|&i| regions[i].label == Label::Image && pair.contains(&regions[i].index)).collect();
    let [left, right] = found[..] else { return };
    if right <= left + 2 || right + 1 >= regions.len() {
        return;
    }
    let (a, b) = (regions[left].bbox, regions[right].bbox);
    let beside = (a[3].min(b[3]) - a[1].max(b[1])) as f64;
    if a[2] > b[0] || beside < 0.8 * (a[3] - a[1]).max(b[3] - b[1]) as f64 {
        return;
    }
    let has_caption = |at: usize| {
        let (image, caption) = (&regions[at].bbox, &regions[at + 1]);
        let [x0, y0, x1, _] = caption.bbox;
        let twice_center = image[0] + image[2];
        caption.label == Label::FigureTitle && y0 >= image[3] && 2 * x0 <= twice_center && twice_center <= 2 * x1
    };
    if !has_caption(left) || !has_caption(right) {
        return;
    }
    let bottom = regions[left + 1].bbox[3].max(regions[right + 1].bbox[3]);
    if regions[left + 2..right].iter().all(|r| r.label == Label::Text && r.bbox[1] >= bottom) {
        regions[left + 2..right + 2].rotate_right(2);
    }
}

/// A title in a photo and the text around small images come before them.
fn order_nested(regions: &mut [Region]) {
    use Label::*;
    for i in 0..regions.len().saturating_sub(1) {
        if regions[i].label != Image || !matches!(regions[i + 1].label, FigureTitle | VisionFootnote) {
            continue;
        }
        let bbox = regions[i].bbox;
        let titles: Vec<usize> =
            (0..i).filter(|&j| regions[j].label == DocTitle && share_in(&regions[j].bbox, &bbox) == 1.0).collect();
        if let [title] = titles[..]
            && title + 1 < i
        {
            regions[title..i].rotate_left(1);
        }
    }
    for i in 1..regions.len() {
        if regions[i].label != Text || regions[i - 1].label != Image {
            continue;
        }
        let text = regions[i].bbox;
        let is_embedded =
            |r: &Region| r.label == Image && share_in(&r.bbox, &text) >= 0.7 && area(&r.bbox) <= area(&text) / 4.0;
        let before = regions[..i].iter().rev().take_while(|r| is_embedded(r)).count();
        if before >= 2 || before == 1 && regions.get(i + 1).is_some_and(is_embedded) {
            regions[i - before..=i].rotate_right(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn region(label: Label, score: f64, bbox: Pixels, index: usize) -> Region {
        Region { label, score, bbox, index }
    }

    fn names(regions: &[Region]) -> Vec<&str> {
        regions.iter().map(|r| r.label.name()).collect()
    }

    #[test]
    fn formulas_in_text_are_inline() {
        let text = region(Label::Text, 0.9, [0, 0, 100, 100], 1);
        let inside = region(Label::DisplayFormula, 0.9, [10, 10, 30, 20], 2);
        let below = region(Label::InlineFormula, 0.9, [0, 200, 90, 220], 3);
        assert_eq!(names(&clean(vec![text, inside, below])), ["text", "inline_formula", "display_formula"]);
    }

    #[test]
    fn repeated_regions_become_one() {
        let a = region(Label::Text, 0.6, [0, 0, 100, 50], 1);
        let b = region(Label::ParagraphTitle, 0.9, [0, 0, 101, 50], 2);
        assert_eq!(clean(vec![a, b]), [region(Label::ParagraphTitle, 0.9, [0, 0, 101, 50], 1)]);
    }

    #[test]
    fn text_comes_before_its_small_images() {
        let image = |x: i64, index| region(Label::Image, 0.9, [x, 60, x + 20, 80], index);
        let text = region(Label::Text, 0.9, [0, 0, 200, 100], 3);
        assert_eq!(names(&clean(vec![image(10, 1), image(100, 2), text])), ["text", "image", "image"]);
    }
}

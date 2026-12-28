//! How large titles are: the port of `pdf/{font_plan,title_layout}.py`.

use std::collections::BTreeMap;

use blocks::block::Kind;

use super::boxes::{Fit, GAP, Item, Rect, SMALL, fit_box, measure, middle};
use crate::prepared::Result;

/// The next tenth of a point.
fn round_up(size: f64) -> f64 {
    (size * 10.0 - 1e-8).ceil() / 10.0
}

/// The text that a title belongs to: its box and the size of its letters.
fn text_of(items: &[Item], own: usize) -> Option<(Rect, f64)> {
    let title = items[own].rect;
    let texts = items.iter().enumerate().filter_map(|(i, item)| Some((i, item.rect, item.body?.1)));
    let texts = texts.filter(|(_, body, _)| {
        let shared = title[2].min(body[2]) - title[0].max(body[0]);
        body[0] - 6.0 <= title[0] && title[0] < body[2] && shared >= 0.5 * (title[2] - title[0]).min(body[2] - body[0])
    });
    let texts: Vec<(usize, Rect, f64)> = texts.collect();
    let nearest = |texts: &mut dyn Iterator<Item = &(usize, Rect, f64)>, distance: &dyn Fn(&Rect) -> f64| {
        texts.min_by(|a, b| distance(&a.1).total_cmp(&distance(&b.1))).map(|text| (text.1, text.2))
    };
    let mut after = texts.iter().filter(|(i, body, _)| *i > own && body[1] >= title[1]);
    nearest(&mut after, &|body| body[1] - title[1])
        .or_else(|| nearest(&mut texts.iter(), &|body| (body[1] + body[3] - (title[1] + title[3])).abs()))
}

/// Finds one size for all titles of a level.
pub fn plan_sizes(pages: &mut [Vec<Item>]) {
    let bodies: Vec<f64> = pages.iter().flatten().filter_map(|item| Some(item.body?.1)).collect();
    let usual = if bodies.is_empty() { 10.5 } else { pyext::median(&bodies) };
    let mut groups: BTreeMap<(bool, i64), Vec<(usize, usize)>> = BTreeMap::new();
    for (page, items) in pages.iter_mut().enumerate() {
        for i in 0..items.len() {
            let Some((kind, level)) = items[i].group else { continue };
            let text = text_of(items, i);
            items[i].reference = text.map_or(usual, |text| text.1);
            items[i].reference_rect = text.map(|text| text.0);
            groups.entry((kind == Kind::DocTitle, level)).or_default().push((page, i));
        }
    }
    // Titles of documents come after those of chapters.
    let mut largest: Option<f64> = None;
    for ((is_document, _), members) in groups {
        let more = if is_document { 4.0 } else { 2.0 };
        let reference = middle(members.iter().map(|&(page, i)| pages[page][i].reference));
        let target = match largest.filter(|_| is_document) {
            Some(largest) => largest + 2.0,
            None => reference + more,
        };
        let target = round_up(target);
        for (page, i) in members {
            let item = &mut pages[page][i];
            item.target = round_up(target.max(item.reference + more));
            if !is_document {
                largest = Some(largest.unwrap_or(0.0).max(item.target));
            }
        }
    }
}

fn overlaps(a: Rect, b: Rect, gap: f64) -> bool {
    a[2].min(b[2]) > a[0].max(b[0]) - gap + SMALL && a[3].min(b[3]) > a[1].max(b[1]) - gap + SMALL
}

/// How far a title may go to the right.
fn right_end(item: &Item, page_width: f64) -> f64 {
    page_width.min(item.reference_rect.map_or(item.rect[2], |text| item.rect[2].max(text[2])))
}

fn free_areas(items: &[Item], own: usize, page: (f64, f64)) -> Vec<Rect> {
    let title = &items[own];
    let [x0, y0, x1, y1] = title.rect;
    let right = right_end(title, page.0);
    let others = || items.iter().enumerate().filter(|(i, _)| *i != own).map(|(_, item)| item);
    let mut edges = vec![right, x1];
    edges.extend(others().map(|other| other.rect[0] - GAP).filter(|edge| x1 <= *edge && *edge <= right));
    edges.sort_by(|a, b| b.total_cmp(a));
    edges.dedup();
    let area = |edge: f64| {
        let (mut top, mut bottom) = (0.0f64, page.1);
        if edge <= x0 {
            return None;
        }
        for other in others() {
            let is_title = other.group.is_some();
            let [left, above, mut end, below] = other.rect;
            if is_title {
                end = right_end(other, page.0);
            }
            if edge.min(end) <= x0.max(left) - GAP + SMALL {
                continue;
            }
            if below <= y0 + SMALL {
                top = top.max(if is_title { (below + y0) / 2.0 + GAP / 2.0 } else { below + GAP });
            } else if above >= y1 - SMALL {
                bottom = bottom.min(if is_title { (y1 + above) / 2.0 - GAP / 2.0 } else { above - GAP });
            } else {
                return None;
            }
        }
        (bottom > top).then_some([x0, top, edge, bottom])
    };
    edges.into_iter().filter_map(area).collect()
}

fn fits(fit: &Fit, area: Rect) -> bool {
    fit.width <= area[2] - area[0] + SMALL && fit.height <= area[3] - area[1] + SMALL
}

fn put(item: &mut Item, area: Rect, fit: Fit) {
    let top = item.rect[1].max(area[1]).min(area[3] - fit.height);
    item.drawn = Some([area[0], top, area[2], top + fit.height]);
    item.fit = Some(fit);
}

fn set(item: &mut Item, size: f64, width: f64) -> Result<Fit> {
    let scale = size / item.base;
    Ok(measure(&mut item.parts, width / scale)?.scaled(scale))
}

/// Sets a title in its box, in the free room around it, or smaller.
pub fn place_title(items: &mut [Item], own: usize, page: (f64, f64)) -> Result<()> {
    let rect = items[own].rect;
    let touches = |gap| items.iter().enumerate().any(|(i, item)| i != own && overlaps(rect, item.rect, gap));
    let (is_covered, is_close) = (touches(0.0), touches(GAP));
    let mut areas = if is_covered { Vec::new() } else { free_areas(items, own, page) };
    let item = &mut items[own];
    let (size, width) = (item.target, item.size.0);
    let fit = set(item, size, width)?;
    if fits(&fit, rect) && !is_close {
        (item.fit, item.drawn) = (Some(fit), Some(rect));
        return Ok(());
    }
    if areas.is_empty() {
        areas.push(rect);
    }
    for &area in &areas {
        let fit = set(item, size, area[2] - area[0])?;
        if fits(&fit, area) {
            put(item, area, fit);
            return Ok(());
        }
    }
    // The largest size in tenths of a point that fits somewhere.
    let mut best: Option<(i64, Rect)> = None;
    for &area in &areas {
        let width = area[2] - area[0];
        let (mut low, mut high) = (60, (size * 10.0 + 1e-8).floor() as i64 - 1);
        if high < low || !fits(&set(item, 6.0, width)?, area) {
            continue;
        }
        while low < high {
            let middle = (low + high + 1) / 2;
            if fits(&set(item, middle as f64 / 10.0, width)?, area) {
                low = middle;
            } else {
                high = middle - 1;
            }
        }
        if best.is_none_or(|best| low > best.0) {
            best = Some((low, area));
        }
    }
    if let Some((size, area)) = best {
        let fit = set(item, size as f64 / 10.0, area[2] - area[0])?;
        put(item, area, fit);
        return Ok(());
    }
    let least = |item: &mut Item, area: Rect| {
        fit_box(&mut item.parts, (area[2] - area[0], area[3] - area[1]), size.min(6.0) / item.base, Some(item.base))
    };
    let mut small: Option<(f64, Rect)> = None;
    for area in areas {
        let scale = least(item, area)?.scale;
        if small.is_none_or(|(known, _)| scale > known) {
            small = Some((scale, area));
        }
    }
    if let Some((_, area)) = small {
        // Once more, as lines that are broken again can differ.
        let fit = least(item, area)?;
        put(item, area, fit);
    }
    Ok(())
}

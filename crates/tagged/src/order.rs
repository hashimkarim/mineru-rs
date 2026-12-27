//! The order of reading of tagged pages, where the structure's own order
//! contradicts what the page shows: the port of `tagged_order.py`.

use std::collections::HashMap;

use blocks::block::{BBox, Kind};
use native::geom::{self, Size};
use native::order::{sort_boxes, sort_boxes_with};
use pyext::re;

use crate::assemble::Tagged;
use crate::captions::{self, Loose, figure_number};
use crate::tree::NodeId;

fn is_visual(tagged: &Tagged) -> bool {
    matches!(tagged.block.kind, Kind::Image | Kind::Table | Kind::Chart)
}

fn is_turned(tagged: &Tagged) -> bool {
    tagged.block.hints.angle != 0
}

/// The box of a block that is known to have one.
fn bbox(tagged: &Tagged) -> BBox {
    tagged.block.bbox.unwrap_or_default()
}

fn have_boxes(blocks: &[Tagged]) -> bool {
    blocks.iter().all(|tagged| tagged.block.bbox.is_some())
}

/// The order of the blocks by their places. Headers come first, footers last,
/// and a figure stays with its captions.
pub fn by_place(blocks: &[Tagged], size: Size) -> Vec<usize> {
    let points = |i: usize| {
        let b = bbox(&blocks[i]);
        [b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]]
    };
    let (mut headers, mut footers, mut body, mut invalid) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for (i, tagged) in blocks.iter().enumerate() {
        let Some(b) = tagged.block.bbox else {
            invalid.push(i);
            continue;
        };
        match tagged.block.kind {
            _ if tagged.owner().is_some() => body.push(i),
            Kind::Header => headers.push(i),
            Kind::Footer => footers.push(i),
            Kind::PageNumber if b[3] < 0.12 => headers.push(i),
            Kind::PageNumber => footers.push(i),
            _ => body.push(i),
        }
    }
    let mut by_name: HashMap<&str, Option<usize>> = HashMap::new();
    for &i in &body {
        if let Some(name) = blocks[i].name() {
            by_name.entry(name).and_modify(|other| *other = None).or_insert(Some(i));
        }
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let head_of = |i: usize| {
        let head = blocks[i].owner().and_then(|owner| by_name.get(owner).copied().flatten());
        head.filter(|head| *head != i)
    };
    let mut parts: HashMap<usize, Vec<usize>> = HashMap::new();
    for &i in &body {
        if let Some(head) = head_of(i) {
            parts.entry(head).or_default().push(i);
        }
    }
    let (mut boxes, mut widths, mut text_widths) = (Vec::new(), Vec::new(), Vec::new());
    for &i in body.iter().filter(|i| head_of(**i).is_none()) {
        let mut group = parts.remove(&i).unwrap_or_default();
        group.push(i);
        group.sort_unstable();
        let members: Vec<BBox> = group.iter().map(|i| points(*i)).collect();
        let hull = geom::hull(&members).unwrap_or_default();
        let width = geom::width(&hull);
        if width > 0.0 {
            widths.push(width);
            let is_text = matches!(blocks[i].block.kind, Kind::Text | Kind::List) && !is_turned(&blocks[i]);
            if group.len() == 1 && is_text {
                text_widths.push(width);
            }
        }
        boxes.push(hull);
        groups.push(group);
    }
    let usual = (text_widths.len() >= 3).then(|| {
        let (text, all) = (geom::median(text_widths), geom::median(widths));
        if all < 0.5 * size[0] { text.max(all) } else { text }
    });
    let sorted = |ids: &[usize]| {
        let boxes: Vec<BBox> = ids.iter().map(|i| points(*i)).collect();
        sort_boxes(&boxes, None).into_iter().map(|i| ids[i]).collect::<Vec<usize>>()
    };
    let mut out = sorted(&headers);
    out.extend(sort_boxes_with(&boxes, usual, 1.0).into_iter().flat_map(|i| &groups[i]));
    out.extend(sorted(&footers));
    out.extend(invalid);
    out
}

#[derive(Clone, Copy, PartialEq)]
enum Side {
    /// The caption stands below its figure.
    Below,
    Above,
}

/// Whether text below the figure comes between a caption and a figure that
/// stand right at each other.
fn inversion(blocks: &[Tagged], caption: usize, figure: usize) -> Option<Side> {
    let (image, text) = (bbox(&blocks[figure]), bbox(&blocks[caption]));
    let height = geom::height(&text);
    if geom::overlap_x(&image, &text) < 0.85 {
        return None;
    }
    let (below, above) = (text[1] - image[3], image[1] - text[3]);
    let limit = 2.2 * height;
    let (side, gap, inside, floor, reach) = if 0.0 <= below && below <= limit {
        (Side::Below, below, (image[3], text[1]), text[3], (image[3] - height, text[3]))
    } else if 0.0 <= above && above <= limit {
        (Side::Above, above, (text[3], image[1]), image[3], (text[1], image[1] + height))
    } else {
        return None;
    };
    let interrupts = |tagged: &Tagged| {
        let b = bbox(tagged);
        matches!(tagged.block.kind, Kind::Text | Kind::List) && b[1] >= floor && geom::overlap_x(&image, &b) >= 0.35
    };
    if !blocks[caption + 1..figure].iter().any(interrupts) {
        return None;
    }
    for (i, tagged) in blocks.iter().enumerate() {
        let b = bbox(tagged);
        if i == figure || geom::overlap_x(&b, &text) < 0.25 {
            continue;
        }
        if i != caption && b[1] < inside.1 && b[3] > inside.0 {
            return None;
        }
        if is_visual(tagged) {
            let other = if side == Side::Below { b[1] - text[3] } else { text[1] - b[3] };
            if b[1] < reach.1 && b[3] >= reach.0 || 0.0 <= other && other <= gap * 1.5 {
                return None;
            }
        }
    }
    Some(side)
}

/// Figures that come after their caption and more text: figure, caption and
/// where the caption stands.
fn inversions(blocks: &[Tagged], loose: &Loose) -> Vec<(usize, usize, Side)> {
    let is_figure = |tagged: &Tagged| tagged.block.kind == Kind::Image && tagged.node.is_some();
    if loose.is_empty() || blocks.len() < 3 || !blocks.iter().any(is_figure) || !have_boxes(blocks) {
        return Vec::new();
    }
    let counts = captions::count(blocks);
    let untagged = blocks.iter().filter(|tagged| tagged.node.is_none()).count();
    let is_caption = |tagged: &Tagged| {
        matches!(tagged.block.kind, Kind::Text | Kind::Caption | Kind::ImageCaption)
            && !is_turned(tagged)
            && tagged.node.is_some_and(|id| loose.contains_key(&id))
            && tagged.owner().is_none()
            && figure_number(&tagged.block.plain()).is_some()
    };
    let mut captions = Vec::new();
    let mut found = Vec::new();
    for (i, tagged) in blocks.iter().enumerate() {
        if tagged.node.map_or(untagged, |id| counts[&id]) != 1 {
            continue;
        }
        if is_caption(tagged) {
            captions.push(i);
        } else if is_figure(tagged) && !is_turned(tagged) {
            let name = tagged.name();
            if !blocks.iter().any(|other| other.owner().is_some() && other.owner() == name) {
                found.extend(captions.iter().filter_map(|j| Some((i, *j, inversion(blocks, *j, i)?))));
            }
        }
    }
    let is_single = |(figure, caption, _): &(usize, usize, Side)| {
        found.iter().filter(|other| other.0 == *figure).count() == 1
            && found.iter().filter(|other| other.1 == *caption).count() == 1
    };
    found.iter().filter(|pair| is_single(pair)).copied().collect()
}

/// Puts such figures at their captions, if the order by place agrees.
fn move_figures(blocks: &[Tagged], size: Size, loose: &Loose) -> Option<Vec<Tagged>> {
    let found = inversions(blocks, loose);
    if found.is_empty() {
        return None;
    }
    let order = by_place(blocks, size);
    let place = |i: usize| order.iter().position(|j| *j == i).unwrap_or(0);
    let agrees = |(figure, caption, side): &(usize, usize, Side)| {
        let (first, last) = if *side == Side::Below { (*figure, *caption) } else { (*caption, *figure) };
        let (from, to) = (place(first), place(last));
        from < to && order[from + 1..to].iter().all(|i| blocks[*i].block.kind == Kind::Image)
    };
    let moved: Vec<(usize, usize, Side)> = found.into_iter().filter(agrees).collect();
    if moved.is_empty() {
        return None;
    }
    let mut order = Vec::new();
    for i in 0..blocks.len() {
        if moved.iter().any(|(figure, ..)| *figure == i) {
            continue;
        }
        match moved.iter().find(|(_, caption, _)| *caption == i) {
            Some((figure, _, Side::Below)) => order.extend([*figure, i]),
            Some((figure, _, Side::Above)) => order.extend([i, *figure]),
            None => order.push(i),
        }
    }
    let place = |i: usize| order.iter().position(|j| *j == i).unwrap_or(0);
    let pairs: Vec<(usize, usize)> =
        moved.iter().map(|(figure, caption, _)| (place(*figure), place(*caption))).collect();
    let mut sorted: Vec<Tagged> = order.iter().map(|i| blocks[*i].clone()).collect();
    captions::bind_moved(&mut sorted, &pairs, loose);
    Some(sorted)
}

/// A number alone at the top or bottom of a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Folio {
    pub number: u32,
    pub bbox: BBox,
}

impl Folio {
    pub fn of(text: &str, bbox: BBox) -> Option<Self> {
        let text = pyext::strip(text);
        let is_number = (1..=5).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit());
        let is_at_edge = bbox[1] > 0.9 || bbox[3] < 0.1;
        (is_number && is_at_edge).then(|| Self { number: text.parse().unwrap_or(0), bbox })
    }

    /// Whether another page has the number so many pages on at this place.
    fn is_at(&self, number: i64, bbox: &BBox) -> bool {
        let off = |i: usize| (self.bbox[i] - bbox[i]).abs();
        i64::from(self.number) == number && off(0) <= 0.025 && off(1).max(off(3)) <= 0.005
    }
}

fn folio(tagged: &Tagged) -> Option<Folio> {
    let is_text = matches!(tagged.block.kind, Kind::Text | Kind::PageNumber);
    if !is_text || is_turned(tagged) || tagged.owner().is_some() {
        return None;
    }
    Folio::of(&tagged.block.plain(), tagged.block.bbox?)
}

/// The numbers at the edges of the pages before and after a page.
struct Neighbours([Vec<Folio>; 2]);

impl Neighbours {
    fn confirm(&self, tagged: &Tagged) -> bool {
        let Some(own) = folio(tagged) else { return false };
        let is_next = |(folios, offset): (&Vec<Folio>, i64)| {
            folios.iter().filter(|f| f.is_at(i64::from(own.number) + offset, &own.bbox)).count() == 1
        };
        self.0.iter().zip([-1, 1]).all(is_next)
    }
}

/// A page number that the structure has before the text, so that text without
/// structure went to the top of the page: the order without it.
fn free_body(blocks: &[Tagged], size: Size, around: &dyn Fn() -> Neighbours) -> Option<(usize, Vec<usize>)> {
    let first = blocks.first().filter(|_| blocks.len() >= 5)?;
    let rows = first.block.hints.lines.as_ref().map_or(0, Vec::len);
    if first.block.kind != Kind::Text
        || first.node.is_some()
        || rows < 2
        || !have_boxes(blocks)
        || blocks.iter().any(is_turned)
    {
        return None;
    }
    let (tagged, others): (Vec<usize>, Vec<usize>) = (0..blocks.len()).partition(|i| blocks[*i].node.is_some());
    if tagged.len() < 4 || blocks[tagged[1]].block.kind != Kind::ParagraphTitle {
        return None;
    }
    let number = tagged[0];
    let edge = bbox(&blocks[number])[1];
    let notes: Vec<usize> = others.iter().copied().filter(|i| blocks[*i].block.kind == Kind::PageFootnote).collect();
    let [left, top, right, bottom] = bbox(first);
    if edge <= 0.9
        || folio(&blocks[number]).is_none()
        || others.len() != notes.len() + 1
        || bottom - top < 0.035
        || tagged[1..].iter().filter(|i| bbox(&blocks[**i])[3] < top - 0.007).count() < 3
    {
        return None;
    }
    let is_body = |i: usize| {
        let b = bbox(&blocks[i]);
        let kind = blocks[i].block.kind;
        matches!(kind, Kind::Text | Kind::ParagraphTitle)
            && (b[0] - left).abs() <= 0.035
            && b[3] < edge
            && (kind != Kind::Text || b[2].min(right) - b[0].max(left) >= 0.4)
    };
    if !is_body(0) || !tagged[1..].iter().all(|i| is_body(*i)) || !around().confirm(&blocks[number]) {
        return None;
    }
    let order = by_place(blocks, size);
    let is_in_body = |i: &usize| *i == 0 || tagged[1..].contains(i);
    let mut wanted: Vec<usize> = order.iter().copied().filter(is_in_body).collect();
    let agrees = wanted.iter().filter(|i| **i != 0).eq(&tagged[1..]);
    wanted.extend(&notes);
    wanted.push(number);
    let is_stacked = order.windows(2).all(|pair| bbox(&blocks[pair[0]])[3] <= bbox(&blocks[pair[1]])[1]);
    (agrees && order == wanted && is_stacked).then_some((number, order))
}

/// Makes numbers at the edges page numbers if the pages around go on counting.
fn mark_folios(blocks: &mut Vec<Tagged>, around: &dyn Fn() -> Neighbours) {
    let Some(front) = blocks.first() else { return };
    let is_number = |tagged: &Tagged| tagged.node.is_some() && folio(tagged).is_some();
    let top = bbox(front)[1];
    if blocks.len() >= 2 && is_number(front) && top > 0.9 && have_boxes(&blocks[1..]) {
        let is_above = |tagged: &Tagged| bbox(tagged)[3] <= top || bbox(tagged)[1] >= 0.9;
        if blocks[1..].iter().all(is_above) && around().confirm(front) {
            let mut front = blocks.remove(0);
            front.block.kind = Kind::PageNumber;
            blocks.push(front);
            return;
        }
    }
    let last = blocks.len() - 1;
    let is_candidate = |i: usize| is_number(&blocks[i]) && blocks[i].block.kind == Kind::Text;
    let is_top = is_candidate(0) && bbox(&blocks[0])[3] < 0.1;
    let is_bottom = is_candidate(last) && bbox(&blocks[last])[1] > 0.9;
    if !is_top && !is_bottom {
        return;
    }
    let around = around();
    let confirmed: Vec<usize> = [(0, is_top), (last, is_bottom)]
        .into_iter()
        .filter(|(i, is_candidate)| *is_candidate && around.confirm(&blocks[*i]))
        .map(|(i, _)| i)
        .collect();
    confirmed.into_iter().for_each(|i| blocks[i].block.kind = Kind::PageNumber);
}

fn is_prose(tagged: &Tagged) -> bool {
    matches!(tagged.block.kind, Kind::Text | Kind::List) || tagged.block.kind.is_title()
}

/// The boxes of the running text, without notes and labels in figures.
fn prose(blocks: &[Tagged], only_tagged: bool) -> Vec<BBox> {
    let is_figure = |b: &BBox| geom::width(b) >= 0.15 && geom::height(b) >= 0.1 && geom::area(b) < 0.8;
    let figures = blocks.iter().filter(|tagged| tagged.block.kind == Kind::Image);
    let figures: Vec<BBox> = figures.filter_map(|tagged| tagged.block.bbox).filter(is_figure).collect();
    let read = |tagged: &Tagged| {
        let b = tagged.block.bbox?;
        let kind = tagged.block.kind;
        let text = tagged.block.plain();
        let is_note = || kind == Kind::Text && re!(r"^\s*(?:\d{1,3}|[*†‡§])[\s.)]\s*\S").is_match(&text);
        let is_kept = is_prose(tagged)
            && (!only_tagged || tagged.node.is_some())
            && !is_turned(tagged)
            && b[1] > 0.05
            && b[3] > 0.1
            && b[3] < 0.92
            && !(b[1] >= 0.78 && is_note())
            && (kind == Kind::List || text.chars().any(pyext::is_alnum))
            && !(kind == Kind::Text && figures.iter().any(|f| geom::share_of_smaller(&b, f) >= 0.5));
        is_kept.then_some(b)
    };
    blocks.iter().filter_map(read).collect()
}

/// Whether the text jumps far up in the same column.
fn jumps_up(prose: &[BBox]) -> bool {
    let is_jump = |a: &BBox, b: &BBox| a[1] - b[3] >= 0.15 && geom::overlap_x(a, b) >= 0.7;
    prose.iter().enumerate().any(|(i, a)| prose[i + 1..].iter().any(|b| is_jump(a, b)))
}

/// Whether the text goes to a column beside it and back again.
fn returns_to_column(prose: &[BBox], to_the_same: bool) -> bool {
    let is_left = |a: &BBox, b: &BBox| a[2] + 0.02 < b[0];
    for (i, middle) in prose.iter().enumerate() {
        let is_beside = |b: &&BBox| geom::overlap_y(b, middle) >= 0.3;
        let before: Vec<&BBox> = prose[..i].iter().filter(is_beside).collect();
        let left: Vec<&BBox> = before.iter().copied().filter(|b| is_left(b, middle)).collect();
        let has_right = before.iter().any(|b| !is_left(b, middle) && is_left(middle, b));
        for next in prose[i + 1..].iter().filter(is_beside) {
            let is_same = || !to_the_same || left.iter().any(|b| geom::overlap_x(b, next) >= 0.5);
            if !left.is_empty() && is_left(next, middle) && is_same() || has_right && is_left(middle, next) {
                return true;
            }
        }
    }
    false
}

/// The order by place for a page whose text jumps about, if it does not then.
fn untangled(blocks: &[Tagged], size: Size) -> Option<Vec<Tagged>> {
    let is_placed = |tagged: &&Tagged| tagged.node.is_some() && tagged.block.bbox.is_some() && !is_turned(tagged);
    if blocks.iter().filter(is_placed).count() < 3 {
        return None;
    }
    let boxes: Vec<BBox> = blocks.iter().filter(is_placed).filter(|t| is_prose(t)).map(bbox).collect();
    let overlap = |a: &BBox, b: &BBox| {
        a[0] < b[2] && b[0] < a[2] && a[1] < b[3] && b[1] < a[3] && geom::share_of_smaller(a, b) >= 0.05
    };
    if boxes.iter().enumerate().any(|(i, a)| boxes[i + 1..].iter().any(|b| overlap(a, b))) {
        return None;
    }
    let tagged = prose(blocks, true);
    if !jumps_up(&tagged) && !returns_to_column(&tagged, true) {
        return None;
    }
    let order = by_place(blocks, size);
    if order.is_sorted() {
        return None;
    }
    let sorted: Vec<Tagged> = order.into_iter().map(|i| blocks[i].clone()).collect();
    let all = prose(&sorted, false);
    (!jumps_up(&all) && !returns_to_column(&all, false)).then_some(sorted)
}

/// Swaps figures and tables with the numbered caption that follows them but
/// stands right above.
fn swap_captions(blocks: &mut [Tagged], size: Size) {
    if !blocks.iter().any(|tagged| is_visual(tagged) && tagged.node.is_some()) || !have_boxes(blocks) {
        return;
    }
    let order = by_place(blocks, size);
    let counts = captions::count(blocks);
    let is_single = |tagged: &Tagged| tagged.node.is_some_and(|id| counts[&id] == 1) && !is_turned(tagged);
    let follows = |a: usize, b: usize| order.windows(2).any(|pair| pair == [a, b]);
    let is_swapped = |at: &usize| {
        let (visual, caption) = (&blocks[*at], &blocks[at + 1]);
        let is_owned = caption.owner().is_some() && caption.owner() == visual.name();
        let text = caption.block.plain();
        let is_caption = if visual.block.kind == Kind::Table {
            let number =
                re!(r"(?i)^\s*(?:tab(?:le)?\.?\s*|表\s*)\d+(?:(?:\s*\.\s*|[-–])\d+)*(?:[.．:：]\s+|\s*[:：]\s*)");
            matches!(caption.block.kind, Kind::Text | Kind::Caption | Kind::TableCaption) && number.is_match(&text)
        } else {
            matches!(caption.block.kind, Kind::Text | Kind::Caption | Kind::ImageCaption)
                && figure_number(&text).is_some()
        };
        let (v, c) = (bbox(visual), bbox(caption));
        let gap = v[1] - c[3];
        if !is_visual(visual)
            || !is_single(visual)
            || !is_single(caption)
            || caption.owner().is_some() && !is_owned
            || !is_caption
            || !(0.0..=f64::max(2.2 * geom::height(&c), 0.03)).contains(&gap)
            || geom::overlap_x(&v, &c) < 0.7
            || !follows(at + 1, *at) && !(is_owned && follows(*at, at + 1))
        {
            return false;
        }
        let is_in_the_way = |(i, tagged): (usize, &Tagged)| {
            let b = bbox(tagged);
            let above = c[1] - b[3];
            i != *at
                && geom::overlap_x(&b, &c) >= 0.25
                && (i != at + 1 && b[1] < v[1] && b[3] > c[3]
                    || !is_owned && is_visual(tagged) && 0.0 <= above && above <= f64::max(gap * 1.5, 0.005))
        };
        !blocks.iter().enumerate().any(is_in_the_way)
    };
    let swaps: Vec<usize> = (0..blocks.len().saturating_sub(1)).filter(is_swapped).collect();
    swaps.into_iter().for_each(|at| blocks.swap(at, at + 1));
}

/// Mends the order of all pages. `sizes` are those of the pages; a file that
/// claims to follow PDF/UA is trusted further.
pub fn mend(pages: &mut [Vec<Tagged>], sizes: &[Size], loose: &Loose, declares_ua: bool) {
    for i in 0..pages.len() {
        let folios = |page: Option<&Vec<Tagged>>| {
            page.map(|blocks| blocks.iter().filter_map(folio).collect()).unwrap_or_default()
        };
        let around =
            || Neighbours([folios(i.checked_sub(1).and_then(|before| pages.get(before))), folios(pages.get(i + 1))]);
        let mut blocks = pages[i].clone();
        if let Some(moved) = move_figures(&blocks, sizes[i], loose) {
            blocks = moved;
            mark_folios(&mut blocks, &around);
        } else if let Some((number, order)) = free_body(&blocks, sizes[i], &around) {
            blocks[number].block.kind = Kind::PageNumber;
            blocks = order.into_iter().map(|i| blocks[i].clone()).collect();
        } else {
            mark_folios(&mut blocks, &around);
            if !declares_ua && let Some(sorted) = untangled(&blocks, sizes[i]) {
                blocks = sorted;
            }
            swap_captions(&mut blocks, sizes[i]);
        }
        pages[i] = blocks;
    }
}

/// The longest rising run of values: their places.
fn rising(values: &[usize]) -> Vec<usize> {
    let mut ends: Vec<usize> = Vec::new();
    let mut before = vec![None; values.len()];
    for (i, value) in values.iter().enumerate() {
        let at = ends.partition_point(|end| values[*end] < *value);
        before[i] = at.checked_sub(1).map(|at| ends[at]);
        if at == ends.len() { ends.push(i) } else { ends[at] = i }
    }
    let mut run: Vec<usize> = std::iter::successors(ends.last().copied(), |i| before[*i]).collect();
    run.reverse();
    run
}

/// Puts blocks found without the structure between those of the structure,
/// which keep their order.
pub fn merge(tagged: Vec<Tagged>, others: Vec<Tagged>, size: Size) -> Vec<Tagged> {
    let (moved, kept): (Vec<Tagged>, Vec<Tagged>) = tagged.into_iter().partition(|block| block.is_on_panel);
    if kept.is_empty() && moved.is_empty() {
        return others;
    }
    if others.is_empty() && moved.is_empty() {
        return kept;
    }
    let count = kept.len();
    let all: Vec<Tagged> = kept.into_iter().chain(others).chain(moved).collect();
    let order = by_place(&all, size);
    let mut ranks = vec![None; all.len()];
    for (rank, i) in order.into_iter().enumerate() {
        ranks[i] = all[i].block.bbox.map(|_| rank);
    }
    let placed: Vec<(usize, usize)> = (0..count).filter_map(|i| Some((i, ranks[i]?))).collect();
    let anchors: Vec<usize> =
        rising(&placed.iter().map(|(_, rank)| *rank).collect::<Vec<_>>()).into_iter().map(|i| placed[i].0).collect();
    let mut pending: Vec<usize> = (count..all.len()).filter(|i| ranks[*i].is_some()).collect();
    pending.sort_by_key(|i| ranks[*i]);
    let mut pending = pending.into_iter().peekable();
    let mut order = Vec::with_capacity(all.len());
    for i in 0..count {
        if anchors.contains(&i) {
            order.extend(std::iter::from_fn(|| pending.next_if(|j| ranks[*j] < ranks[i])));
        }
        order.push(i);
    }
    order.extend(pending);
    order.extend((count..all.len()).filter(|i| ranks[*i].is_none()));
    let mut slots: Vec<Option<Tagged>> = all.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| slots[i].take()).collect()
}

/// The paragraphs and captions that may be captions of a figure.
pub fn loose(tree: &crate::tree::Tree) -> Loose {
    let is_loose = |id: &NodeId| {
        let node = &tree.nodes[*id];
        matches!(&*node.role, "P" | "Caption") && node.references.is_empty() && tree.pages[*id].len() == 1
    };
    (0..tree.nodes.len()).filter(is_loose).map(|id| (id, tree.nodes[id].role == "Caption")).collect()
}

#[cfg(test)]
mod tests {
    use super::rising;

    #[test]
    fn longest_run() {
        assert_eq!(rising(&[9, 1, 2, 7, 3, 4]), [1, 2, 4, 5]);
        assert_eq!(rising(&[]), [] as [usize; 0]);
    }
}

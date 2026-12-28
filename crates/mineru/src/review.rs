//! Puts right what the large model says about the layout of pages, with the
//! regions that the small one found: the port of `layout_review.py`,
//! `visual_containers.py` and `normalization.py::_apply_layout_title_split` in
//! `backend/analysis/pdf`.

use std::collections::HashSet;

use blocks::block::{BBox, Block, Content, Kind};
use native::geom;
use vision::layout::Label;

use crate::visuals::IN_GROUP;
use crate::window::Page;

/// A title is that of the document if so much of it is in both.
const SAME_TITLE: f64 = 0.8;
/// A group is made if its parts cover so much of it.
const FILLED_GROUP: f64 = 0.9;

fn bbox_of(block: &Block) -> Option<BBox> {
    block.bbox.and_then(geom::valid)
}

fn is_blank(block: &Block) -> bool {
    pyext::strip(&block.plain()).is_empty()
}

/// Whether the file has text in all of these boxes.
pub type HasText<'a> = &'a dyn Fn(&[BBox]) -> bool;

/// On pages without other text, headers in one line that are a title for the
/// small model become it. `has_text` is given if the text comes from the file.
fn join_titles(blocks: &mut Vec<Block>, local: &[Block], has_text: Option<HasText>) {
    if blocks.iter().any(|b| matches!(b.kind, Kind::Text | Kind::RefText | Kind::List | Kind::Code)) {
        return;
    }
    for title in local.iter().filter(|b| b.kind.is_title() && b.hints.angle == 0) {
        let Some(bbox) = title.bbox else { continue };
        let is_same = |b: &Block| b.bbox.is_some_and(|b| geom::share_of_smaller(&bbox, &b) >= 0.5);
        if local.iter().any(|b| b.kind == Kind::Header && is_same(b)) {
            continue;
        }
        let is_part = |b: &Block| {
            b.kind == Kind::Header
                && b.hints.angle == 0
                && (has_text.is_some() || !is_blank(b))
                && bbox_of(b).is_some_and(|b| geom::share_in(&b, &bbox) >= 0.5)
        };
        let places: Vec<usize> = (0..blocks.len()).filter(|at| is_part(&blocks[*at])).collect();
        let (Some(&first), Some(&last)) = (places.first(), places.last()) else { continue };
        if last - first + 1 != places.len() {
            continue;
        }
        let parts = &blocks[first..=last];
        let boxes: Vec<BBox> = parts.iter().filter_map(|b| b.bbox).collect();
        if boxes.windows(2).any(|pair| pair[0][2] > pair[1][0]) {
            continue;
        }
        let Some(whole) = geom::hull(&boxes) else { continue };
        let whole = [boxes[0][0], whole[1], boxes[boxes.len() - 1][2], whole[3]];
        if geom::share_in(&bbox, &whole) < 0.8 || geom::share_in(&whole, &bbox) < 0.6 {
            continue;
        }
        let content = match has_text {
            Some(has_text) if !has_text(&boxes) => continue,
            Some(_) => String::new(),
            None => parts.iter().map(|b| pyext::strip(&b.plain()).to_string()).collect::<Vec<_>>().join(" "),
        };
        let mut block = Block::new(title.kind, Some(whole), Content::Plain(content));
        block.level = Some(if title.kind == Kind::DocTitle { 1 } else { 2 });
        blocks.splice(first..=last, [block]);
    }
}

/// Text in the lower half that the small model has as a note of the page
/// becomes one, and so does what follows below it in the same column.
fn find_notes(blocks: &mut [Block], local: &[Block]) {
    let is_note = |b: &Block| b.kind == Kind::PageFootnote;
    let notes: Vec<BBox> = local.iter().filter(|b| is_note(b) && b.hints.angle == 0).filter_map(|b| b.bbox).collect();
    if notes.is_empty() && !blocks.iter().any(is_note) {
        return;
    }
    let is_text = |b: &Block| matches!(b.kind, Kind::Text | Kind::PageFootnote) && b.hints.angle == 0;
    let others: Vec<BBox> = local.iter().filter(|b| !is_text(b)).filter_map(|b| b.bbox).collect();
    let place = |(at, block): (usize, &Block)| Some((bbox_of(block).filter(|b| b[1] >= 0.5)?, at));
    let mut lower: Vec<(BBox, usize)> = blocks.iter().enumerate().filter_map(place).collect();
    lower.sort_by(|a, b| a.0[1].total_cmp(&b.0[1]));
    let mut starts = vec![false; lower.len()];
    let mut can_be = vec![false; lower.len()];
    for (i, (bbox, at)) in lower.iter().enumerate() {
        let block = &mut blocks[*at];
        if !is_text(block) {
            continue;
        }
        if block.kind == Kind::Text {
            if others.iter().any(|other| geom::share_in(bbox, other) >= 0.9) {
                continue;
            }
            // The small model may take a sign beside the note for a part of it.
            let is_same = |note: &&BBox| geom::share_in(bbox, note) >= 0.9 && geom::share_in(note, bbox) >= 0.75;
            match notes.iter().filter(is_same).count() {
                0 => {}
                1 => block.kind = Kind::PageFootnote,
                _ => continue,
            }
        }
        can_be[i] = true;
        starts[i] = block.kind == Kind::PageFootnote;
    }
    for i in 0..lower.len() {
        if !starts[i] {
            continue;
        }
        let [left, _, right, mut bottom] = lower[i].0;
        for j in i + 1..lower.len() {
            let ([x0, top, x1, end], at) = lower[j];
            if top - bottom > 0.015 {
                break;
            }
            let common = x1.min(right) - x0.max(left);
            if common <= 0.0 {
                continue;
            }
            if common < 0.8 * (x1 - x0) || top < bottom - 0.005 || !can_be[j] {
                break;
            }
            starts[j] = false;
            blocks[at].kind = Kind::PageFootnote;
            bottom = end;
        }
    }
}

/// `local` are the blocks of the small model.
pub fn review(blocks: &mut Vec<Block>, local: &[Block], has_text: Option<HasText>) {
    join_titles(blocks, local, has_text);
    find_notes(blocks, local);
}

/// Gives captions and notes the kinds that they have elsewhere, and tells the
/// title of the document from others.
pub fn name_kinds(blocks: &mut [Block], page: &Page) {
    use Kind::*;
    let titles: Vec<BBox> =
        page.regions.iter().filter(|r| r.label == Label::DocTitle).filter_map(|r| page.place_of(r)).collect();
    for block in blocks {
        match block.kind {
            TableCaption | ImageCaption | CodeCaption => block.kind = Caption,
            TableFootnote | ImageFootnote => block.kind = Footnote,
            Title => {
                let Some(bbox) = page.place(block) else { continue };
                let is_first = titles.iter().any(|title| geom::share_of_smaller(&bbox, title) >= SAME_TITLE);
                (block.kind, block.level) = if is_first { (DocTitle, Some(1)) } else { (ParagraphTitle, Some(2)) };
            }
            _ => {}
        }
    }
}

/// Adds the groups of pictures that only the small model has seen.
pub fn add_groups(blocks: &mut Vec<Block>, local: &[Block]) {
    let is_group = |b: &Block| b.kind == Kind::ImageBlock;
    let is_picture = |b: &Block| matches!(b.kind, Kind::Image | Kind::Chart);
    let groups: Vec<BBox> = blocks.iter().filter(|b| is_group(b)).filter_map(bbox_of).collect();
    let is_in_group = |bbox: &BBox| groups.iter().any(|group| geom::share_in(bbox, group) >= IN_GROUP);
    let free: Vec<(usize, BBox)> = blocks
        .iter()
        .enumerate()
        .filter(|(_, b)| !is_group(b))
        .filter_map(|(at, b)| Some((at, bbox_of(b).filter(|b| !is_in_group(b))?)))
        .collect();
    let mut found: Vec<(usize, f64, &Block, Vec<usize>)> = Vec::new();
    for block in local.iter().filter(|b| b.kind == Kind::Image && !crate::seals::is_seal(b)) {
        let Some(bbox) = bbox_of(block) else { continue };
        if groups.iter().any(|group| geom::share_of_smaller(&bbox, group) >= IN_GROUP) {
            continue;
        }
        let inner: Vec<&(usize, BBox)> = free.iter().filter(|(_, b)| geom::share_in(b, &bbox) >= IN_GROUP).collect();
        let pictures = inner.iter().filter(|(at, _)| is_picture(&blocks[*at])).count();
        if pictures < 2 {
            continue;
        }
        let area = |b: &BBox| (b[2] - b[0]) * (b[3] - b[1]);
        let counts = |b: &Block| {
            let is_caption =
                matches!(b.kind, Kind::ImageCaption | Kind::Caption | Kind::ImageFootnote | Kind::Footnote);
            is_caption || is_picture(b)
        };
        let filled = inner.iter().filter(|(at, _)| counts(&blocks[*at])).map(|(_, b)| area(b)).sum::<f64>();
        if filled / area(&bbox) < FILLED_GROUP - 1e-12 {
            continue;
        }
        found.push((pictures, area(&bbox), block, inner.iter().map(|(at, _)| *at).collect()));
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then(a.1.total_cmp(&b.1)));
    let mut used = HashSet::new();
    let mut new = Vec::new();
    for (_, _, block, inner) in found {
        if inner.iter().any(|at| used.contains(at)) {
            continue;
        }
        let mut group = Block::new(Kind::ImageBlock, block.bbox, Content::default());
        group.hints.angle = block.hints.angle;
        new.push((inner[0], group));
        used.extend(inner);
    }
    new.sort_by_key(|(at, _)| std::cmp::Reverse(*at));
    for (at, group) in new {
        blocks.insert(at, group);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: Kind, bbox: BBox, text: &str) -> Block {
        Block::new(kind, Some(bbox), Content::Plain(text.into()))
    }

    #[test]
    fn headers_become_a_title() {
        let mut blocks =
            vec![block(Kind::Header, [0.1, 0.1, 0.4, 0.15], "A "), block(Kind::Header, [0.41, 0.1, 0.8, 0.15], "b")];
        join_titles(&mut blocks, &[block(Kind::DocTitle, [0.1, 0.1, 0.8, 0.15], "")], None);
        assert_eq!((blocks.len(), blocks[0].kind, &*blocks[0].plain()), (1, Kind::DocTitle, "A b"));
    }

    #[test]
    fn notes_go_on_below() {
        let mut blocks = vec![
            block(Kind::Text, [0.1, 0.80, 0.5, 0.82], ""),
            block(Kind::Text, [0.1, 0.825, 0.4, 0.84], ""),
            block(Kind::Text, [0.6, 0.825, 0.9, 0.84], ""),
            block(Kind::Text, [0.1, 0.9, 0.4, 0.92], ""),
        ];
        find_notes(&mut blocks, &[block(Kind::PageFootnote, [0.1, 0.80, 0.5, 0.82], "")]);
        let is_note: Vec<bool> = blocks.iter().map(|b| b.kind == Kind::PageFootnote).collect();
        assert_eq!(is_note, [true, true, false, false]);
    }

    #[test]
    fn groups_stand_before_their_parts() {
        let mut blocks = vec![
            block(Kind::Text, [0.0, 0.0, 1.0, 0.1], ""),
            block(Kind::Image, [0.1, 0.2, 0.5, 0.6], ""),
            block(Kind::Chart, [0.5, 0.2, 0.9, 0.6], ""),
        ];
        add_groups(&mut blocks, &[block(Kind::Image, [0.1, 0.2, 0.9, 0.6], "")]);
        assert_eq!(blocks[1].kind, Kind::ImageBlock);
        assert_eq!(blocks.len(), 4);
    }
}

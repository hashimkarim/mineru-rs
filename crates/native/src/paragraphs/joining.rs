//! Joins paragraphs that were split too far: the port of
//! `text_assembly/merging.py`.

use std::cmp::Ordering;
use std::collections::BTreeSet;

use pyext::re;

use super::{Around, FIGURE, Joined, LABEL, LIST_ITEM, URL, join_blocks};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::model::{Kind, Lines};

/// Where blocks of text stand in the order from the top.
fn by_first_line(a: &Block, b: &Block) -> Ordering {
    geom::by_top(&a.local_lines[0], &b.local_lines[0])
}

/// The usual height of the lines of some blocks.
fn common_em<'a>(blocks: impl IntoIterator<Item = &'a Block>) -> f64 {
    geom::median(blocks.into_iter().flat_map(|b| b.heights.iter().copied()))
}

fn page_width(block: &Block, size: Size) -> f64 {
    geom::upright_size(size, block.angle)[0]
}

fn hull(boxes: &[BBox]) -> BBox {
    geom::hull(boxes).unwrap_or_default()
}

impl Block {
    fn is_text(&self) -> bool {
        self.kind == Kind::Text && !self.local_lines.is_empty()
    }

    fn first_line(&self) -> &BBox {
        &self.local_lines[0]
    }

    fn last_line(&self) -> &BBox {
        &self.local_lines[self.local_lines.len() - 1]
    }

    /// Its column, whole or narrower.
    pub(crate) fn lane(&self) -> Option<(f64, f64)> {
        self.place.lane.filter(|(left, right)| right > left)
    }

    /// Its column, unless it runs across several.
    pub(crate) fn column(&self) -> Option<(f64, f64)> {
        self.lane().filter(|_| self.place.is_span == Some(false))
    }

    fn has_same_column(&self, other: &Block, em: f64) -> bool {
        let limit = 0.75 * em;
        self.column().zip(other.column()).is_some_and(|(a, b)| (a.0 - b.0).abs() <= limit && (a.1 - b.1).abs() <= limit)
    }

    /// Whether both run across the page, or stand in the same column.
    pub(super) fn shares_lane(&self, other: &Block, em: f64) -> bool {
        match (self.place.is_span, other.place.is_span) {
            (Some(true), Some(true)) | (None, None) => true,
            (Some(false), Some(false)) => self.has_same_column(other, em),
            _ => false,
        }
    }

    /// The width of the column of both, or that of the page.
    fn width_with(&self, other: &Block, width: f64, em: f64) -> f64 {
        match self.column().zip(other.column()) {
            Some((a, b)) if self.has_same_column(other, em) => (a.1 - a.0).min(b.1 - b.0),
            _ => width,
        }
    }
}

/// Whether another block stands between the last line of one and the first of
/// another.
fn skips_block(blocks: &[Block], first: usize, second: usize, em: f64) -> bool {
    let (a, b) = (blocks[first].last_line(), blocks[second].first_line());
    let (top, bottom) = (geom::center_y(a).min(geom::center_y(b)), geom::center_y(a).max(geom::center_y(b)));
    let corridor = [a[0].min(b[0]), top, a[2].max(b[2]), bottom];
    blocks.iter().enumerate().any(|(i, block)| {
        i != first
            && i != second
            && block.local_lines.first().is_some_and(|line| {
                let y = geom::center_y(line);
                top + 0.1 * em < y && y < bottom - 0.1 * em && geom::overlap_x(&corridor, line) >= 0.2
            })
    })
}

/// Joins a bullet or the beginning of a number with the text beside it.
fn join_prefixes(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let mut joined = Joined::default();
    for (i, prefix) in blocks.iter().enumerate() {
        let text = pyext::strip(&prefix.content);
        let is_bullet = matches!(text, "•" | "●" | "▪") && prefix.place.breaks.is_protected;
        if joined.used.contains(&i)
            || !prefix.is_text()
            || prefix.local_lines.len() != 1
            || !(is_bullet || re!(r"^(?:[（(]\s*\d{1,3}|\d{1,2}\s*[:：]\s*\d{2})$").is_match(text))
        {
            continue;
        }
        let (a, em) = (prefix.first_line(), prefix.em());
        let (reach, least) =
            if is_bullet { (3.5 * em, 2.0 * em) } else { (1.25 * em, 0.15 * page_width(prefix, size)) };
        let hosts = (0..blocks.len()).filter(|j| {
            let host = &blocks[*j];
            *j != i && !joined.used.contains(j) && host.is_text() && host.angle == prefix.angle && {
                let b = host.first_line();
                b[0] >= a[2] && b[0] - a[2] <= reach && geom::width(b) >= least && geom::overlap_y(a, b) >= 0.5
            }
        });
        if let Some(host) = geom::first_min(hosts, |j| blocks[*j].first_line()[0] - a[2]) {
            joined.put(i.min(host), join_blocks(&blocks, &[i, host], true), &[i, host]);
        }
    }
    joined.finish(blocks)
}

/// Sets of blocks that belong together.
struct Groups(Vec<usize>);

impl Groups {
    fn root(&self, mut i: usize) -> usize {
        while self.0[i] != i {
            i = self.0[i];
        }
        i
    }

    fn join(&mut self, a: usize, b: usize) {
        let (a, b) = (self.root(a), self.root(b));
        self.0[b] = a;
    }
}

/// Blocks of text of one angle that may continue each other.
struct Flowing<'a> {
    blocks: &'a [Block],
    members: Vec<usize>,
    em: f64,
    width: f64,
    /// Blocks that begin a section and so continue nothing.
    sections: BTreeSet<usize>,
}

impl Flowing<'_> {
    fn may_follow(&self, i: usize, j: usize, em: f64) -> bool {
        i != j && !self.blocks[j].place.breaks.is_hard && self.blocks[i].shares_lane(&self.blocks[j], em)
    }

    /// Short lines, each with the wide text right below it.
    fn openers(&self) -> Vec<(usize, usize)> {
        let em = self.em;
        let body_of = |i: usize| {
            let opener = &self.blocks[i];
            let a = opener.first_line();
            let bodies = self.members.iter().copied().filter(|j| {
                self.may_follow(i, *j, em) && {
                    let b = self.blocks[*j].first_line();
                    let (gap, width) = (b[1] - a[3], opener.width_with(&self.blocks[*j], self.width, em));
                    (0.0..=0.75 * em).contains(&gap)
                        && (b[0] - a[0]).abs() <= 0.75 * em
                        && geom::width(a) <= 0.35 * width
                        && geom::width(b) >= 0.6 * width
                        && !skips_block(self.blocks, i, *j, em)
                }
            });
            geom::first_min(bodies, |j| self.blocks[*j].first_line()[1] - a[3]).map(|j| (i, j))
        };
        let single = self.members.iter().copied().filter(|i| self.blocks[*i].local_lines.len() == 1);
        single.filter_map(body_of).collect()
    }

    /// The text right below a block.
    fn next(&self, i: usize) -> Option<usize> {
        let reach = 0.75 * self.em;
        let em = reach / 0.75;
        let a = self.blocks[i].last_line();
        let place = |j: &usize| {
            let b = self.blocks[*j].first_line();
            ((b[1] - a[3]).max(0.0), (b[0] - a[0]).abs())
        };
        let followers = self.members.iter().copied().filter(|j| {
            !self.sections.contains(j) && self.may_follow(i, *j, em) && {
                let b = self.blocks[*j].first_line();
                (-0.25 * reach..=reach).contains(&(b[1] - a[3]))
                    && (geom::overlap_x(a, b) >= 0.5 || place(j).1 <= 3.0 * reach)
                    && !skips_block(self.blocks, i, *j, em)
            }
        });
        followers.min_by(|j, k| {
            let (a, b) = (place(j), place(k));
            geom::order(a.0, b.0).then(geom::order(a.1, b.1))
        })
    }

    fn has_neighbor(&self, i: usize) -> bool {
        let a = &self.blocks[i].bbox;
        self.members.iter().any(|j| {
            let b = &self.blocks[*j].bbox;
            *j != i && a[3].min(b[3]) - a[1].max(b[1]) > 0.0 && (b[0] >= a[2] || a[0] >= b[2])
        })
    }

    /// The last short rows of a block, a little further below it.
    fn tail(&self, i: usize) -> Option<usize> {
        let em = self.em;
        let a = self.blocks[i].last_line();
        let tails = self.members.iter().copied().filter(|j| {
            !self.sections.contains(j) && self.may_follow(i, *j, em) && {
                let block = &self.blocks[*j];
                let (b, last, gap) = (block.first_line(), block.last_line(), block.first_line()[1] - a[3]);
                0.75 * em < gap
                    && gap <= 1.5 * em
                    && block.local_lines.len() <= 2
                    && (b[0] - a[0]).abs() <= 0.75 * em
                    && geom::width(b) <= 0.85 * geom::width(a)
                    && geom::width(last) <= geom::width(b) + 0.5 * em
                    && !skips_block(self.blocks, i, *j, em)
            }
        });
        geom::first_min(tails, |j| self.blocks[*j].first_line()[1] - a[3])
    }
}

/// Joins the parts of a section that begins with a short line, and the last
/// rows of text beside other text.
fn join_near(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let mut groups = Groups((0..blocks.len()).collect());
    let angles: BTreeSet<i32> = blocks.iter().filter(|b| b.is_text()).map(|b| b.angle).collect();
    for angle in angles {
        let members: Vec<usize> =
            (0..blocks.len()).filter(|i| blocks[*i].is_text() && blocks[*i].angle == angle).collect();
        if members.len() < 2 {
            continue;
        }
        let em = common_em(members.iter().map(|i| &blocks[*i]));
        let width = geom::upright_size(size, angle)[0];
        let opens = |i: &usize| {
            let block = &blocks[*i];
            let [first, second, ..] = block.local_lines[..] else { return false };
            let whole = block.column().map_or(width, |(left, right)| right - left);
            let (first, second) = (geom::width(&first), geom::width(&second));
            first <= 0.35 * whole && second >= (0.25 * whole).max(1.8 * first)
        };
        let sections = members.iter().copied().filter(opens).collect();
        let mut flowing = Flowing { blocks: &blocks, members, em, width, sections };
        for (opener, body) in flowing.openers() {
            flowing.sections.insert(opener);
            groups.join(opener, body);
        }
        let mut ordered = flowing.members.clone();
        ordered.sort_by(|i, j| by_first_line(&blocks[*i], &blocks[*j]));
        for i in ordered {
            let root = groups.root(i);
            if flowing.sections.iter().any(|section| groups.root(*section) == root)
                && let Some(next) = flowing.next(i)
            {
                groups.join(i, next);
            }
        }
        for i in &flowing.members {
            if flowing.has_neighbor(*i)
                && let Some(tail) = flowing.tail(*i)
            {
                groups.join(*i, tail);
            }
        }
    }
    let mut joined = Joined::default();
    let roots: Vec<usize> = (0..blocks.len()).map(|i| groups.root(i)).collect();
    for i in 0..blocks.len() {
        let members: Vec<usize> = (i..blocks.len()).filter(|j| roots[*j] == roots[i]).collect();
        if members.len() > 1 && !joined.used.contains(&i) {
            joined.put(i, join_blocks(&blocks, &members, false), &members);
        }
    }
    joined.finish(blocks)
}

/// Joins what introduces a list with its first entry, or into one block.
fn join_list_intros(blocks: Vec<Block>) -> Vec<Block> {
    let mut slots: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    let mut merged = BTreeSet::new();
    for i in 0..slots.len() {
        let Some(entry) = slots[i].as_ref().filter(|b| !merged.contains(&i) && b.is_text()) else { continue };
        if !re!(r"^\s*[（(]1[）)]\s").is_match(&entry.content) || entry.place.breaks.is_protected {
            continue;
        }
        let (a, em) = (*entry.first_line(), entry.em());
        let is_intro = |j: &usize| {
            slots[*j].as_ref().is_some_and(|b| {
                *j != i
                    && b.is_text()
                    && b.local_lines.len() == 1
                    && (0.0..=0.5 * em).contains(&(a[1] - b.bbox[3]))
                    && (a[0] - b.bbox[0]).abs() < 0.3 * em
                    && b.fonts == entry.fonts
            })
        };
        let intros: Vec<usize> = (0..slots.len()).filter(is_intro).collect();
        if let [intro] = intros[..]
            && let (Some(first), Some(second)) = (slots[intro].take(), slots[i].take())
        {
            slots[intro] = Some(join_blocks(&[first, second], &[0, 1], false));
            merged.insert(intro);
        }
    }
    let blocks: Vec<Block> = slots.into_iter().flatten().collect();
    let mut joined = Joined::default();
    let last = |members: &[usize]| {
        members.iter().copied().reduce(|i, j| if by_first_line(&blocks[j], &blocks[i]).is_gt() { j } else { i })
    };
    for entry in blocks.iter().filter(|b| b.is_text()) {
        if !entry.place.breaks.is_hard || !re!(LIST_ITEM).is_match(&entry.content) {
            continue;
        }
        let is_before =
            |i: &usize| blocks[*i].is_text() && !joined.used.contains(i) && by_first_line(&blocks[*i], entry).is_lt();
        let before: Vec<usize> = (0..blocks.len()).filter(is_before).collect();
        let Some(intro) = last(&before) else { continue };
        let block = &blocks[intro];
        let em = block.em();
        let is_short =
            block.column().is_some_and(|(left, right)| geom::width(block.last_line()) <= 0.35 * (right - left));
        if !is_short || !pyext::rstrip(&block.content).ends_with([':', '：']) || !block.shares_lane(entry, em) {
            continue;
        }
        let (mut group, mut current) = (vec![intro], block);
        while group.len() < 3 {
            let is_earlier = |i: &usize| {
                !group.contains(i) && by_first_line(&blocks[*i], current).is_lt() && blocks[*i].shares_lane(current, em)
            };
            let earlier: Vec<usize> = before.iter().copied().filter(is_earlier).collect();
            let Some(previous) = last(&earlier) else { break };
            let block = &blocks[previous];
            let em = common_em([block, current]);
            let gap = current.first_line()[1] - block.last_line()[3];
            if block.place.breaks.is_hard || !block.shares_lane(current, em) || !(-em..=em).contains(&gap) {
                break;
            }
            group.push(previous);
            current = block;
        }
        if group.len() >= 2 {
            group.sort_by(|i, j| by_first_line(&blocks[*i], &blocks[*j]));
            let at = group.iter().copied().min().unwrap_or(intro);
            joined.put(at, join_blocks(&blocks, &group, false), &group);
        }
    }
    joined.finish(blocks)
}

/// Whether the second text goes on where the first stops without an end.
fn goes_on(blocks: &[Block], i: usize, j: usize) -> bool {
    let (first, second) = (&blocks[i], &blocks[j]);
    let (a, b) = (first.last_line(), second.first_line());
    let em = common_em([first, second]);
    let row_em = geom::median([geom::height(a).max(0.1), geom::height(b).max(0.1)]);
    let span_em = em.max(row_em);
    let are_spans = first.place.is_span == Some(true)
        && second.place.is_span == Some(true)
        && first.angle == second.angle
        && first
            .lane()
            .zip(second.lane())
            .is_some_and(|(a, b)| (a.0 - b.0).abs() <= 0.75 * span_em && (a.1 - b.1).abs() <= 0.75 * span_em);
    let is_single = second.local_lines.len() == 1;
    let ends_with_colon = pyext::rstrip(&first.content).ends_with([':', '：']);
    let breaks = second.place.breaks;
    let is_numbered = is_single && !breaks.is_hard && re!(LIST_ITEM).is_match(&second.content) && ends_with_colon;
    let is_url = re!(URL).is_match(&second.content);
    let is_aligned = first.local_lines.len() >= 2 && is_single && (b[0] - a[0]).abs() <= 0.75 * em;
    let is_narrow = is_numbered || is_url || is_aligned;
    let whole = if are_spans { second.lane() } else { second.column() };
    let is_label = !is_url
        && re!(LABEL).is_match(&second.content)
        && whole.is_some_and(|(left, right)| geom::width(b) >= 0.5 * (right - left));
    let has_ended = || re!(r#"[.!?。！？:：;；][\]\)}）】》”’'"]*$"#).is_match(pyext::rstrip(&first.content));
    if breaks.is_protected
        || (breaks.is_hard && (are_spans || !is_narrow))
        || second.place.starts_bold
        || (is_label && (are_spans || !is_aligned))
        || first.place.hanging.is_some()
        || second.place.hanging.is_some()
        || re!(FIGURE).is_match(&first.content)
        || (!are_spans && !is_numbered && !is_url && has_ended())
    {
        return false;
    }
    let left = geom::smallest(first.local_lines.iter().map(|b| b[0])).unwrap_or(0.0);
    let right = geom::largest(first.local_lines.iter().map(|b| b[2])).unwrap_or(0.0);
    let gap = b[1] - a[3];
    // Text beside a figure whose next row starts a wider column.
    let continues_row = || {
        first.place.is_span == Some(false)
            && second.place.is_span == Some(false)
            && first
                .lane()
                .zip(second.lane())
                .is_some_and(|(a, b)| b.0 <= a.0 - 3.0 * em && (b.1 - a.1).abs() <= 0.75 * em)
            && first.local_lines.len() >= 2
            && pyext::lstrip(&second.content).chars().next().is_some_and(pyext::is_lower)
            && (0.0..=0.5 * em).contains(&gap)
            && (b[0] - a[0]).abs() <= 0.25 * em
            && ((b[2] - a[2]).abs() <= 0.25 * em || is_single && geom::width(b) >= 0.5 * geom::width(a))
            && geom::width(a) >= 0.85 * (right - left)
            && !first.fonts.is_empty()
            && first.fonts == second.fonts
    };
    let lane = if are_spans {
        first.lane()
    } else if continues_row() {
        Some((left, right))
    } else {
        first.column().filter(|_| first.shares_lane(second, em))
    };
    let Some(lane) = lane else { return false };
    let width = lane.1 - lane.0;
    let least = if are_spans {
        0.8
    } else if is_numbered {
        0.5
    } else {
        0.65
    };
    let em = if are_spans { span_em } else { em };
    let first_width = if is_narrow {
        geom::largest(first.local_lines.iter().map(geom::width)).unwrap_or(0.0)
    } else {
        geom::width(a)
    };
    first_width >= least * width
        && (!are_spans && is_narrow || geom::width(b) >= if are_spans { 0.8 } else { 0.65 } * width)
        && (-em..=1.5 * em).contains(&gap)
        && !first.fonts_conflict(second)
        && !skips_block(blocks, i, j, em)
}

/// Joins text that stops without an end with the text below it.
fn join_unfinished(mut blocks: Vec<Block>) -> Vec<Block> {
    loop {
        let mut order: Vec<usize> = (0..blocks.len()).filter(|i| blocks[*i].is_text()).collect();
        order.sort_by(|i, j| by_first_line(&blocks[*i], &blocks[*j]));
        let below = |at: usize| {
            let line = blocks[order[at]].last_line();
            order[at + 1..].iter().copied().find(|j| geom::overlap_x(line, blocks[*j].first_line()) >= 0.5)
        };
        let mut pairs = (0..order.len()).filter_map(|at| Some((order[at], below(at)?)));
        let Some((i, j)) = pairs.find(|(i, j)| goes_on(&blocks, *i, *j)) else { return blocks };
        blocks[i] = join_blocks(&blocks, &[i, j], false);
        blocks.remove(j);
    }
}

/// Whether the last row of one block and the first of another are one row.
fn shares_edge_row(first: &Block, second: &Block, em: f64) -> bool {
    let counts = (first.local_lines.len(), second.local_lines.len());
    if counts.0.max(counts.1) < 3 || counts.0 + counts.1 > 6 || !first.shares_lane(second, em) {
        return false;
    }
    let (upper, lower) = if first.bbox[1] <= second.bbox[1] { (first, second) } else { (second, first) };
    let by_center =
        |a: &&BBox, b: &&BBox| geom::order(geom::center_y(a), geom::center_y(b)).then(geom::order(a[0], b[0]));
    let (Some(a), Some(b)) = (upper.local_lines.iter().max_by(by_center), lower.local_lines.iter().min_by(by_center))
    else {
        return false;
    };
    let common = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    common / geom::height(a).min(geom::height(b)).max(0.1) >= 0.7
        && (-0.2 * em..=0.75 * em).contains(&(b[0] - a[2]))
        && geom::height(&geom::union(&first.bbox, &second.bbox)) <= 6.0 * em
}

/// Joins blocks that lie over each other.
fn join_overlapping(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let is_wide =
        |b: &Block| b.is_text() && b.local_lines.len() <= 5 && geom::width(&b.bbox) >= 0.3 * page_width(b, size);
    let are_one = |first: &Block, second: &Block| {
        let later = if by_first_line(second, first).is_gt() { second } else { first };
        let (a, b) = (&first.bbox, &second.bbox);
        let em = first.em().max(second.em()).max(0.1);
        let common = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
        let counts = (first.local_lines.len(), second.local_lines.len());
        let is_compact = counts.0.max(counts.1) <= 2
            && counts.0.min(counts.1) == 1
            && (a[0] - b[0]).abs() <= em
            && common / geom::height(a).min(geom::height(b)).max(0.1) >= 0.5
            && geom::overlap_x(a, b) >= 0.75
            && geom::height(&geom::union(a, b)) <= 4.0 * em;
        first.angle == second.angle
            && !later.place.breaks.is_hard
            && !first.fonts_conflict(second)
            && (is_compact || shares_edge_row(first, second, em))
    };
    let mut joined = Joined::default();
    for i in 0..blocks.len() {
        if joined.used.contains(&i) || !is_wide(&blocks[i]) {
            continue;
        }
        let other = (i + 1..blocks.len())
            .find(|j| !joined.used.contains(j) && is_wide(&blocks[*j]) && are_one(&blocks[i], &blocks[*j]));
        if let Some(j) = other {
            joined.put(i, join_blocks(&blocks, &[i, j], false), &[i, j]);
        }
    }
    joined.finish(blocks)
}

/// One block from text and pieces of formulas in it.
fn join_pieces(blocks: &[Block], members: &[usize]) -> Block {
    let boxes: Vec<BBox> = members.iter().map(|i| blocks[*i].bbox).collect();
    let widest = geom::largest(boxes.iter().map(geom::width)).unwrap_or(0.0);
    let is_small = |b: &&BBox| widest <= 0.0 || geom::width(b) <= 0.25 * widest;
    let small: Vec<BBox> = boxes.iter().filter(is_small).copied().collect();
    let mut block = join_blocks(blocks, members, false);
    block.has_pieces = true;
    block.math.extend(if small.is_empty() { boxes } else { small });
    block
}

/// Joins a line of text with the pieces of formulas in it.
fn join_formula_lines(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let mut joined = Joined::default();
    for (i, host) in blocks.iter().enumerate() {
        let a = &host.bbox;
        if joined.used.contains(&i)
            || !host.is_text()
            || (host.place.row.is_none() && host.local_lines.len() > 2)
            || geom::width(a) < 0.35 * page_width(host, size)
        {
            continue;
        }
        let em = host.em();
        let is_piece = |j: &usize| {
            let (piece, b) = (&blocks[*j], &blocks[*j].bbox);
            *j != i
                && !joined.used.contains(j)
                && piece.is_text()
                && piece.angle == host.angle
                && piece.local_lines.len() == 1
                && geom::width(b) <= 0.25 * geom::width(a)
                && geom::overlap_x(a, b) > 0.0
                && (a[1].max(b[1]) - a[3].min(b[3])).max(0.0) <= 0.75 * em
                && geom::height(&geom::union(a, b)) <= 3.5 * em
        };
        let mut members = vec![i];
        members.extend((0..blocks.len()).filter(is_piece));
        if members.len() >= 3 {
            joined.put(members[0].min(members[1]), join_pieces(&blocks, &members), &members);
        }
    }
    joined.finish(blocks)
}

/// Joins the pieces of a formula that stands by itself.
fn join_formula_pieces(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let is_piece =
        |b: &Block| b.is_text() && b.local_lines.len() == 1 && geom::width(&b.bbox) <= 0.25 * page_width(b, size);
    let are_near = |first: &Block, second: &Block| {
        let (a, b, em) = (&first.bbox, &second.bbox, first.em().max(second.em()));
        first.angle == second.angle
            && (a[1].max(b[1]) - a[3].min(b[3])).max(0.0) <= 0.75 * em
            && (a[0].max(b[0]) - a[2].min(b[2])).max(0.0) <= 1.5 * em
    };
    let mut open: BTreeSet<usize> = (0..blocks.len()).filter(|i| is_piece(&blocks[*i])).collect();
    let mut joined = Joined::default();
    while let Some(first) = open.pop_first() {
        let mut members = vec![first];
        let mut at = 0;
        while at < members.len() {
            let near: Vec<usize> =
                open.iter().copied().filter(|i| are_near(&blocks[*i], &blocks[members[at]])).collect();
            for i in &near {
                open.remove(i);
            }
            members.extend(near);
            at += 1;
        }
        members.sort_unstable();
        if members.len() < 4 {
            continue;
        }
        let em = common_em(members.iter().map(|i| &blocks[*i]));
        let whole = geom::hull(members.iter().map(|i| &blocks[*i].bbox)).unwrap_or_default();
        let fonts: BTreeSet<_> = members.iter().flat_map(|i| &blocks[*i].fonts).collect();
        let width = page_width(&blocks[first], size);
        let wide = members.iter().filter(|i| geom::width(&blocks[**i].bbox) >= 3.5 * em).count();
        if fonts.len() >= 2
            && (0.25 * width..=0.5 * width).contains(&geom::width(&whole))
            && geom::height(&whole) <= 3.5 * em
            && wide >= 2
        {
            joined.put(members[0], join_pieces(&blocks, &members), &members);
        }
    }
    joined.finish(blocks)
}

/// Joins a tiny block with the only text that it stands in.
fn join_tiny(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let mut joined = Joined::default();
    for (i, tiny) in blocks.iter().enumerate() {
        let (a, width) = (&tiny.bbox, page_width(tiny, size));
        if !tiny.is_text() || tiny.local_lines.len() != 1 || geom::width(a) > 0.05 * width {
            continue;
        }
        let is_host = |j: &usize| {
            let (host, b) = (&blocks[*j], &blocks[*j].bbox);
            if *j == i
                || joined.used.contains(j)
                || host.kind != Kind::Text
                || host.angle != tiny.angle
                || geom::width(b) < 0.3 * width
                || a[0] < b[0]
                || a[2] > b[2]
            {
                return false;
            }
            let (own, other) = (tiny.em(), host.em());
            let em = own.max(other).max(0.1);
            let common = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
            let gap = (a[1].max(b[1]) - a[3].min(b[3])).max(0.0);
            (common >= 0.35 * own.min(other) || gap <= 0.5 * em) && geom::height(&geom::union(a, b)) <= 3.0 * em
        };
        let hosts: Vec<usize> = (0..blocks.len()).filter(is_host).collect();
        if let [host] = hosts[..] {
            joined.put(i.min(host), join_pieces(&blocks, &[i, host]), &[i, host]);
        }
    }
    joined.finish(blocks)
}

/// Joins a paragraph that was split at its rows with formulas.
fn join_formula_paragraphs(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    if blocks.iter().filter(|b| b.has_pieces).count() < 2 {
        return blocks;
    }
    let mut order: Vec<usize> =
        (0..blocks.len()).filter(|i| blocks[*i].is_text() && blocks[*i].place.is_span.is_some()).collect();
    order.sort_by(|i, j| {
        let (a, b) = (&blocks[*i], &blocks[*j]);
        a.angle.cmp(&b.angle).then_with(|| by_first_line(a, b))
    });
    let mut lanes: Vec<Vec<usize>> = Vec::new();
    for i in order {
        let block = &blocks[i];
        let fits = |lane: &&mut Vec<usize>| {
            let first = &blocks[lane[0]];
            first.angle == block.angle && first.shares_lane(block, common_em([first, block]))
        };
        match lanes.iter_mut().find(fits) {
            Some(lane) => lane.push(i),
            None => lanes.push(vec![i]),
        }
    }
    let follows = |i: usize, j: usize| {
        let (first, second) = (&blocks[i], &blocks[j]);
        let (a, b) = (hull(&first.local_lines), hull(&second.local_lines));
        let em = common_em([first, second]);
        let width = first.width_with(second, page_width(first, size), em);
        first.shares_lane(second, em)
            && geom::width(&a) >= 0.8 * width
            && geom::width(&b) >= 0.8 * width
            && (a[0] - b[0]).abs() <= 0.75 * em
            && (-0.75 * em..=0.75 * em).contains(&(b[1] - a[3]))
            && !first.fonts_conflict(second)
            && !skips_block(&blocks, i, j, em)
    };
    let mut joined = Joined::default();
    for lane in lanes {
        for chain in lane.chunk_by(|i, j| follows(*i, *j)) {
            let members = || chain.iter().map(|i| &blocks[*i]);
            if chain.len() < 3 || members().filter(|b| b.has_pieces).count() < 2 {
                continue;
            }
            let whole = geom::hull(members().flat_map(|b| &b.local_lines)).unwrap_or_default();
            if geom::height(&whole) <= 24.0 * common_em(members()) {
                let mut block = join_blocks(&blocks, chain, false);
                block.has_pieces = true;
                joined.put(chain.iter().copied().min().unwrap_or(chain[0]), block, chain);
            }
        }
    }
    joined.finish(blocks)
}

/// Joins what formulas split in a paragraph.
fn join_around_formulas(lines: &Lines, blocks: Vec<Block>, around: &Around) -> Vec<Block> {
    let seeds: Vec<usize> =
        (0..blocks.len()).filter(|i| blocks[*i].kind == Kind::Text && blocks[*i].in_formula).collect();
    if seeds.is_empty() {
        return blocks;
    }
    let lead = |b: &Block| {
        let first = &lines[*b.lines.first()?];
        (first.leads_run_in && b.angle == 0).then_some((b.bbox, first.bbox))
    };
    let leads: Vec<(BBox, BBox)> = blocks.iter().filter_map(lead).collect();
    let whole =
        |b: &Block| geom::hull(b.local_lines.iter().filter(|line| geom::width(line) > 0.0 && geom::height(line) > 0.0));
    let are_one = |block: &Block, member: &Block| {
        let em = common_em([block, member]);
        let (Some(a), Some(b)) = (whole(block), whole(member)) else { return false };
        if block.angle != member.angle || !block.shares_lane(member, em) || geom::gap_y(&a, &b) > 1.5 * em {
            return false;
        }
        let shift = geom::center_y(&a) - geom::center_y(&b);
        if shift.abs() > 0.35 * em {
            let (upper, lower) = if shift > 0.0 { (member, block) } else { (block, member) };
            let end = re!(r#"[.!?:。！？：][\]\)}）】》”’'"]*$"#);
            if lower.place.breaks.is_hard || end.is_match(pyext::rstrip(&upper.content)) {
                return false;
            }
        }
        let (top, bottom) = (a[1].min(b[1]), a[1].max(b[1]));
        member.angle != 0
            || !leads.iter().any(|(whole, lead)| {
                top < lead[1]
                    && lead[1] <= bottom
                    && geom::overlap_x(&a, whole) > 0.0
                    && geom::overlap_x(&b, whole) > 0.0
            })
    };
    let mut joined = Joined::default();
    for seed in seeds {
        if joined.used.contains(&seed) {
            continue;
        }
        let mut group = vec![seed];
        let mut bounds = blocks[seed].bbox;
        let found = |group: &[usize], bounds: &BBox| {
            (0..blocks.len()).find(|i| {
                let block = &blocks[*i];
                let whole = geom::union(bounds, &block.bbox);
                !group.contains(i)
                    && !joined.used.contains(i)
                    && block.kind == Kind::Text
                    && !around.equations.iter().any(|e| geom::share_in(e, &whole) >= 0.99)
                    && group.iter().any(|j| are_one(block, &blocks[*j]))
            })
        };
        while let Some(i) = found(&group, &bounds) {
            group.push(i);
            bounds = geom::union(&bounds, &blocks[i].bbox);
        }
        if group.len() < 2 {
            continue;
        }
        group.sort_unstable();
        let mut block = join_blocks(&blocks, &group, false);
        let widest = geom::largest(block.local_lines.iter().map(geom::width)).unwrap_or(0.0);
        let body: Vec<&BBox> = block.local_lines.iter().filter(|b| geom::width(b) >= 0.75 * widest).collect();
        if body.len() >= 2 {
            let (body, all) = (geom::hull(body).unwrap_or_default(), hull(&block.local_lines));
            block.bbox = geom::turned(&[body[0], all[1], body[2], all[3]], around.size, block.angle);
        }
        joined.put(group[0], block, &group);
    }
    joined.finish(blocks)
}

/// Joins the paragraphs of a page where they were split too far.
pub(super) fn join(lines: &Lines, blocks: Vec<Block>, around: &Around) -> Vec<Block> {
    let size = around.size;
    let blocks = join_prefixes(blocks, size);
    let blocks = join_near(blocks, size);
    let blocks = join_list_intros(blocks);
    let blocks = join_unfinished(blocks);
    let blocks = join_overlapping(blocks, size);
    let blocks = join_formula_lines(blocks, size);
    let blocks = join_formula_pieces(blocks, size);
    let blocks = join_tiny(blocks, size);
    let blocks = join_formula_paragraphs(blocks, size);
    join_around_formulas(lines, blocks, around)
}

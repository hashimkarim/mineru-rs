//! Which captions and notes belong to which figure, table, chart or
//! listing: the port of `postprocess/visual.py`.

use pyext::re;

use super::{box_of, scaled};
use crate::block::{BBox, Block, Content, Kind};
use crate::table;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Caption,
    Note,
}

/// Whether a block of this kind is a caption or a note.
pub fn part(kind: Kind) -> Option<Part> {
    use Kind::*;
    Some(match kind {
        Caption | ImageCaption | TableCaption | ChartCaption | CodeCaption => Part::Caption,
        Footnote | ImageFootnote | TableFootnote | ChartFootnote | CodeFootnote => Part::Note,
        _ => return None,
    })
}

/// What a caption or a note belongs to, if its kind says so.
fn wanted(kind: Kind) -> Option<Kind> {
    let all = [Kind::Image, Kind::Table, Kind::Chart, Kind::Code];
    all.into_iter().find(|whole| whole.parts().is_some_and(|parts| parts[1..].contains(&kind)))
}

/// The figure, table, chart or listing that a body is of.
pub fn whole(kind: Kind) -> Option<Kind> {
    Some(match kind {
        Kind::ImageBody => Kind::Image,
        Kind::TableBody => Kind::Table,
        Kind::ChartBody => Kind::Chart,
        Kind::CodeBody => Kind::Code,
        _ => return None,
    })
}

fn is_fragment(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::Footnote)
}

fn text_of(block: &Block) -> String {
    block.plain()
}

/// Whether the box is that of the figure or table that `block` belongs to.
fn is_owner(owner: &BBox, block: &Block) -> bool {
    box_of(block).iter().zip(scaled(owner)).all(|(a, b)| (a - b).abs() <= 1e-6)
}

/// A note that is known to belong to another figure or table.
fn is_note_of_other(block: &Block, main: &Block) -> bool {
    block.kind == Kind::Footnote && block.hints.owner.is_some_and(|owner| !is_owner(&owner, main))
}

fn is_single_line(block: &Block) -> bool {
    block.hints.lines.as_ref().is_none_or(|lines| lines.len() <= 1)
}

fn is_note(text: &str) -> bool {
    re!(concat!(
        r"^(?i:(?:注|备注|附注|说明|资料来源|数据来源|信息来源|来源|notes?|(?:data\s+)?sources?)",
        r"\s*[\d一二三四五六七八九十①-⑩]?\s*[:：.、)]|[*†‡※]|\(\d+\)|（\d+）|[①-⑩]|\d+[.、)])"
    ))
    .is_match(pyext::strip(text))
}

pub fn is_unit(text: &str) -> bool {
    let text = pyext::strip(text);
    (1..=40).contains(&pyext::len(text))
        && !text.contains('\n')
        && !text.ends_with('。')
        && !is_note(text)
        && re!(r"(?i)(?:(?:金额|货币|数量)?单位|units?)\s*[:：]").is_match(text)
}

fn height(b: &BBox) -> f64 {
    (b[3] - b[1]).max(1.0)
}

fn max_gap(height: f64) -> f64 {
    (height * 1.5).max(12.0)
}

fn max_overlap(height: f64) -> f64 {
    (height * 0.3).max(2.0)
}

fn is_same_line(a: &BBox, b: &BBox) -> bool {
    let overlap = a[3].min(b[3]) - a[1].max(b[1]);
    let apart = ((a[1] + a[3]) / 2.0 - (b[1] + b[3]) / 2.0).abs();
    overlap / height(a).min(height(b)) >= 0.6 || apart <= height(a).max(height(b)) * 0.5
}

/// Whether a block is left or right of a table by no more than a little.
fn is_near(block: &Block, table: &Block) -> bool {
    let (table, block) = (box_of(table), box_of(block));
    let reach = ((table[2] - table[0]).max(1.0) * 0.03).max(12.0);
    !(block[2] < table[0] - reach || block[0] > table[2] + reach)
}

/// Text and notes that are really parts of a caption become captions.
/// `skip` are blocks that take no part.
pub fn find_captions(blocks: &mut [Block], skip: &[bool]) {
    let used: Vec<usize> = (0..blocks.len()).filter(|i| !skip[*i]).collect();
    if used.len() >= 2 {
        beside_captions(blocks, &used);
        above_tables(blocks, &used);
        notes_above_tables(blocks, &used);
    }
    continuations(blocks, &used);
}

/// Text on the line of a caption, just above the figure or table.
fn beside_captions(blocks: &mut [Block], used: &[usize]) {
    for (at, &index) in used.iter().enumerate() {
        if !is_fragment(blocks[index].kind) {
            continue;
        }
        let shows = |i: &&usize| !blocks[**i].kind.is_marginal();
        let previous = used[..at].iter().rev().find(shows);
        let next = used[at + 1..].iter().find(shows);
        let (Some(&previous), Some(&next)) = (previous, next) else { continue };
        if blocks[previous].kind != Kind::Caption || whole(blocks[next].kind).is_none() {
            continue;
        }
        let (caption, text, main) = (box_of(&blocks[previous]), box_of(&blocks[index]), box_of(&blocks[next]));
        let gap = main[1] - caption[3].max(text[3]);
        let is_part =
            is_same_line(&caption, &text) && 0.0 <= gap && gap <= max_gap(height(&caption).max(height(&text)));
        if is_part && !is_note_of_other(&blocks[index], &blocks[next]) {
            blocks[index].kind = Kind::Caption;
        }
    }
}

/// The captions, text and notes stacked right above a table, from the top.
fn stack_above(blocks: &[Block], used: &[usize], table: usize) -> Vec<usize> {
    let top = box_of(&blocks[table])[1];
    let is_barrier = |kind| matches!(kind, Kind::Table | Kind::TableBody | Kind::DocTitle | Kind::ParagraphTitle);
    let is_above = |index: &usize| {
        let block = &blocks[*index];
        let bbox = box_of(block);
        let is_placed = if is_barrier(block.kind) {
            bbox[1] < top && bbox[3] <= top + 2.0
        } else {
            matches!(block.kind, Kind::Caption | Kind::Text | Kind::Footnote)
                && (bbox[1] + bbox[3]) / 2.0 < top
                && bbox[3] <= top + max_overlap(bbox[3] - bbox[1])
        };
        *index != table && is_placed && is_near(block, &blocks[table])
    };
    let mut above: Vec<usize> = used.iter().copied().filter(is_above).collect();
    above.sort_by(|a, b| box_of(&blocks[*b])[1].total_cmp(&box_of(&blocks[*a])[1]).then(b.cmp(a)));
    let mut out = Vec::new();
    let (mut next, mut tallest) = (top, 1.0f64);
    for index in above.into_iter().take_while(|i| !is_barrier(blocks[*i].kind)) {
        let bbox = box_of(&blocks[index]);
        tallest = tallest.max(height(&bbox));
        let gap = next - bbox[3];
        if (bbox[1] + bbox[3]) / 2.0 >= next || gap < -max_overlap(height(&bbox)) || gap > max_gap(tallest) {
            break;
        }
        out.push(index);
        next = bbox[1];
    }
    out.reverse();
    out
}

fn tables(blocks: &[Block], used: &[usize]) -> Vec<usize> {
    used.iter().copied().filter(|i| blocks[*i].kind == Kind::TableBody).collect()
}

/// Single lines between a caption and its table.
fn above_tables(blocks: &mut [Block], used: &[usize]) {
    for table in tables(blocks, used) {
        let stack = stack_above(blocks, used, table);
        let Some(last) = stack.iter().rposition(|i| blocks[*i].kind == Kind::Caption) else { continue };
        for &index in &stack[last + 1..] {
            let block = &blocks[index];
            if is_fragment(block.kind) && is_single_line(block) && !is_note_of_other(block, &blocks[table]) {
                blocks[index].kind = Kind::Caption;
            }
        }
    }
}

/// Titles and units above a table that were taken for notes.
fn notes_above_tables(blocks: &mut [Block], used: &[usize]) {
    if !used.iter().any(|i| blocks[*i].kind == Kind::Footnote) {
        return;
    }
    for table in tables(blocks, used) {
        let stack = stack_above(blocks, used, table);
        if stack.iter().any(|i| blocks[*i].kind == Kind::Caption) {
            continue;
        }
        let is_own = |index: &usize| {
            let block = &blocks[*index];
            block.kind == Kind::Footnote && is_single_line(block) && !is_note_of_other(block, &blocks[table])
        };
        let Some(&bottom) = stack.last().filter(|i| is_own(i)) else { continue };
        let text = text_of(&blocks[bottom]);
        if is_unit(&text) || table::has_title_prefix(&text) {
            let above = stack.len().checked_sub(2).map(|i| stack[i]);
            let title = above.filter(|i| is_unit(&text) && is_own(i) && table::has_title_prefix(&text_of(&blocks[*i])));
            for index in [Some(bottom), title].into_iter().flatten() {
                blocks[index].kind = Kind::Caption;
            }
        } else if !is_note(&text)
            && !pyext::strip(&text).ends_with(['。', '.'])
            && stands_apart(blocks, used, bottom, table)
        {
            blocks[bottom].kind = Kind::Caption;
        }
    }
}

/// Whether a line is nearer to the table below it than to what is above.
fn stands_apart(blocks: &[Block], used: &[usize], line: usize, table: usize) -> bool {
    let [left, top, right, bottom] = box_of(&blocks[line]);
    let below = box_of(&blocks[table]);
    let height = (bottom - top).max(1.0);
    let gap = (below[1] - bottom).max(0.0);
    if gap > (height * 0.8).max(8.0) {
        return false;
    }
    let mut upper: Option<usize> = None;
    for &index in used.iter().filter(|i| **i != line && **i != table && !blocks[**i].kind.is_marginal()) {
        let bbox = box_of(&blocks[index]);
        let is_above = (bbox[1] + bbox[3]) / 2.0 < top && bbox[3] <= top + max_overlap(height);
        if is_above && is_near(&blocks[index], &blocks[table]) && upper.is_none_or(|u| bbox[3] > box_of(&blocks[u])[3])
        {
            upper = Some(index);
        }
    }
    let Some(upper) = upper else { return false };
    let above = box_of(&blocks[upper]);
    if (top - above[3]).max(0.0) > (gap * 2.0).max(height * 0.6) {
        return true;
    }
    let width = (below[2] - below[0]).max(1.0);
    let center = (below[0] + below[2]) / 2.0;
    let is_centered = ((left + right) / 2.0 - center).abs() <= width * 0.12;
    let is_right = (right - below[2]).abs() <= width * 0.08 && left > center;
    blocks[upper].kind == Kind::Footnote
        && gap <= (height * 0.5).max(6.0)
        && left - above[0] >= width * 0.15
        && (is_centered || is_right)
}

/// Lines at the top of a page that say that a table goes on.
fn continuations(blocks: &mut [Block], used: &[usize]) {
    let shown: Vec<usize> = used.iter().copied().filter(|i| !blocks[*i].kind.is_marginal()).collect();
    let says_so = |i: &&usize| {
        let block = &blocks[**i];
        is_fragment(block.kind) && is_single_line(block) && table::is_continuation(&text_of(block))
    };
    let count = shown.iter().take_while(says_so).count();
    let Some(&table) = shown.get(count).filter(|i| count > 0 && blocks[**i].kind == Kind::TableBody) else { return };
    let (mut next, mut tallest) = (box_of(&blocks[table])[1], 1.0f64);
    for &index in shown[..count].iter().rev() {
        let bbox = box_of(&blocks[index]);
        tallest = tallest.max(height(&bbox));
        let gap = next - bbox[3];
        if !is_near(&blocks[index], &blocks[table]) || gap > max_gap(tallest) || gap < -max_overlap(height(&bbox)) {
            return;
        }
        next = bbox[1];
    }
    shown[..count].iter().for_each(|i| blocks[*i].kind = Kind::Caption);
}

fn overlap(a: &BBox, b: &BBox) -> bool {
    !(a[2] <= b[0] || a[0] >= b[2] || a[3] <= b[1] || a[1] >= b[3])
}

/// The blocks that take part, by their place in reading order.
struct Order<'a> {
    blocks: &'a [Block],
    used: &'a [usize],
    /// Whether the blocks have a place on the page.
    has_boxes: bool,
}

impl Order<'_> {
    fn block(&self, place: usize) -> &Block {
        &self.blocks[self.used[place]]
    }

    fn part(&self, place: usize) -> Option<Part> {
        part(self.block(place).kind)
    }

    fn bbox(&self, place: usize) -> BBox {
        box_of(self.block(place))
    }

    /// Whether nothing stands between a caption or note and `main`.
    fn are_neighbours(&self, own: usize, main: usize) -> bool {
        let kind = self.part(own);
        if kind == Some(Part::Note) && own < main {
            return false;
        }
        if !self.has_boxes {
            return (own.min(main) + 1..own.max(main)).all(|place| {
                let between = self.part(place);
                between == Some(Part::Caption) || between.is_some() && kind == Some(Part::Note)
            });
        }
        let (a, b) = (self.bbox(own), self.bbox(main));
        let gap = if a[3] <= b[1] {
            Some((a[3], b[1]))
        } else if b[3] <= a[1] {
            Some((b[3], a[1]))
        } else {
            None
        };
        (own.min(main) + 1..own.max(main)).all(|place| {
            let between = self.part(place);
            let bbox = self.bbox(place);
            let is_aside = gap.is_some_and(|(top, bottom)| {
                !overlap(&bbox, &a) && !overlap(&bbox, &b) && !(bbox[1] < bottom && bbox[3] > top)
            });
            between == Some(Part::Caption) || between.is_some() && kind == Some(Part::Note) || is_aside
        })
    }

    /// How many blocks away `main` is, without others of the same part.
    fn steps(&self, own: usize, main: usize) -> usize {
        let (start, end) = (own.min(main), own.max(main));
        end - start - (start + 1..end).filter(|place| self.part(*place) == self.part(own)).count()
    }

    /// Whether a line below a caption between tables goes on with it.
    fn is_one_caption(&self, upper: usize, lower: usize, tables: &[usize]) -> bool {
        let is_between = |table: &usize| {
            is_near(self.block(upper), self.block(*table)) && is_near(self.block(lower), self.block(*table))
        };
        if table::has_title_prefix(&text_of(self.block(lower))) || !tables.iter().any(is_between) {
            return false;
        }
        let (a, b) = (self.bbox(upper), self.bbox(lower));
        let gap = b[1] - a[3];
        is_same_line(&a, &b)
            || a[1] + a[3] < b[1] + b[3]
                && -max_overlap(height(&a)) <= gap
                && gap <= max_gap(height(&a).max(height(&b)))
    }

    /// The box around all lines of a caption that stands between tables.
    fn whole_caption(&self, own: usize, tables: &[usize]) -> BBox {
        let near = |place: usize, tables: &[usize]| -> Vec<usize> {
            tables.iter().copied().filter(|t| is_near(self.block(place), self.block(*t))).collect()
        };
        let mut bbox = self.bbox(own);
        let mut shared = near(own, tables);
        let (Some(&first), Some(&last)) = (tables.iter().min(), tables.iter().max()) else { return bbox };
        if shared.is_empty() {
            return bbox;
        }
        for is_up in [true, false] {
            let mut place = own;
            loop {
                let next = if is_up { place.wrapping_sub(1) } else { place + 1 };
                if !(first < next && next < last) || self.part(next) != Some(Part::Caption) {
                    break;
                }
                let tables = near(next, &shared);
                let (upper, lower) = if is_up { (next, place) } else { (place, next) };
                if tables.is_empty() || !self.is_one_caption(upper, lower, &tables) {
                    break;
                }
                shared = tables;
                let b = self.bbox(next);
                bbox = [bbox[0].min(b[0]), bbox[1].min(b[1]), bbox[2].max(b[2]), bbox[3].max(b[3])];
                place = next;
            }
        }
        bbox
    }

    /// Whether a row of tables with only captions between them has one at its
    /// end, above or below.
    fn is_titled(&self, table: usize, is_above: bool) -> bool {
        let next = |place: usize| {
            let next = if is_above { place.checked_sub(1) } else { Some(place + 1) };
            next.filter(|place| *place < self.used.len())
        };
        let is_caption = |place: usize| {
            self.part(place) == Some(Part::Caption)
                && wanted(self.block(place).kind).is_none_or(|kind| kind == Kind::Table)
        };
        let mut table = table;
        loop {
            let mut place = next(table);
            if !place.is_some_and(is_caption) {
                return false;
            }
            let mut last = table;
            while let Some(at) = place.filter(|at| is_caption(*at)) {
                (last, place) = (at, next(at));
            }
            let Some(end) = place else { return true };
            match whole(self.block(end).kind) {
                Some(Kind::Table) => table = end,
                // A caption right below another figure is of that one.
                Some(_) if is_above => return wanted(self.block(last).kind) == Some(Kind::Table),
                _ => return true,
            }
        }
    }

    /// The figure, table, chart or listing that a caption or note belongs to.
    fn owner(&self, own: usize, mains: &[usize]) -> Option<usize> {
        let mains: Vec<usize> = mains.iter().copied().filter(|main| self.are_neighbours(own, *main)).collect();
        if let Some(owner) = self.block(own).hints.owner.filter(|_| self.has_boxes) {
            let mut matches = mains.iter().filter(|main| is_owner(&owner, self.block(**main)));
            if let (Some(only), None) = (matches.next(), matches.next()) {
                return Some(*only);
            }
        }
        let nearest = mains.iter().map(|main| self.steps(own, *main)).min()?;
        let mains: Vec<usize> = mains.into_iter().filter(|main| self.steps(own, *main) == nearest).collect();
        if let [only] = mains[..] {
            return Some(only);
        }
        let is_caption = self.part(own) == Some(Part::Caption);
        let is_between_tables = is_caption && mains.iter().all(|main| self.block(*main).kind == Kind::TableBody);
        if !self.has_boxes {
            let (first, last) = (mains.iter().min().copied()?, mains.iter().max().copied()?);
            if is_between_tables && (self.is_titled(first, true) || !self.is_titled(last, false)) {
                return Some(last);
            }
            return mains.iter().filter(|main| **main < own).max().copied().or(Some(first));
        }
        let bbox = if is_between_tables { self.whole_caption(own, &mains) } else { self.bbox(own) };
        let distances: Vec<f64> = mains.iter().map(|main| distance(&bbox, &self.bbox(*main))).collect();
        let first_min = |keys: Vec<f64>| {
            let best = mains.iter().zip(keys).reduce(|a, b| if (b.1, b.0) < (a.1, a.0) { b } else { a });
            best.map(|(main, _)| *main)
        };
        let (least, most) =
            distances.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(a, b), d| (a.min(*d), b.max(*d)));
        if most - least > 2.0 {
            return first_min(distances);
        }
        if is_between_tables {
            return mains.iter().max().copied();
        }
        if !is_caption {
            return mains.iter().min().copied();
        }
        let center = |b: &BBox| ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
        let own = center(&bbox);
        let apart = |main: &usize| {
            let other = center(&self.bbox(*main));
            pyext::hypot(own.0 - other.0, own.1 - other.1)
        };
        first_min(mains.iter().map(apart).collect())
    }
}

/// How far two boxes are apart.
fn distance(a: &BBox, b: &BBox) -> f64 {
    let (left, right) = (b[2] < a[0], a[2] < b[0]);
    let (above, below) = (b[3] < a[1], a[3] < b[1]);
    let x = if left { a[0] - b[2] } else { a[2] - b[0] };
    let y = if above { a[1] - b[3] } else { a[3] - b[1] };
    match (left || right, above || below) {
        (true, true) => pyext::hypot(x, y),
        (true, false) => x.abs(),
        (false, true) => y.abs(),
        (false, false) => 0.0,
    }
}

/// For each block the figure, table, chart or listing that it is a caption
/// or note of. `used` are the blocks that take part, in order.
pub fn owners(blocks: &[Block], used: &[usize], has_boxes: bool) -> Vec<Option<usize>> {
    let order = Order { blocks, used, has_boxes };
    let mains: Vec<usize> = (0..used.len()).filter(|place| whole(order.block(*place).kind).is_some()).collect();
    let mut out = vec![None; blocks.len()];
    for own in (0..used.len()).filter(|place| order.part(*place).is_some()) {
        let wanted = wanted(order.block(own).kind);
        let fits = |main: &usize| wanted.is_none() || whole(order.block(*main).kind) == wanted;
        let mains: Vec<usize> = mains.iter().copied().filter(fits).collect();
        out[used[own]] = order.owner(own, &mains).map(|main| used[main]);
    }
    out
}

/// A body with its captions and notes as one block.
pub fn group(mut body: Block, mut parts: Vec<Block>) -> Block {
    let kind = whole(body.kind).unwrap_or(body.kind);
    let mut out = Block::new(kind, body.bbox, Content::default());
    out.index = body.index;
    out.sub_type = body.sub_type.take().filter(|t| !t.is_empty());
    out.language = body.language.take().filter(|_| kind == Kind::Code);
    out.cell_merge = body.cell_merge.take();
    out.hints.structure = body.hints.structure.clone();
    let kinds = kind.parts().unwrap_or([body.kind; 3]);
    for block in &mut parts {
        block.kind = if part(block.kind) == Some(Part::Caption) { kinds[1] } else { kinds[2] };
    }
    parts.push(body);
    parts.sort_by_key(|block| block.index);
    out.content = Content::Blocks(parts);
    out
}

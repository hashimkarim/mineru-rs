//! The order of reading: the port of `xycut.py`, `panel_order.py` and the end
//! of `pipeline.py`.

mod cut;
mod panels;

use std::collections::{BTreeMap, BTreeSet};

pub use cut::{sort_boxes, sort_boxes_with, sort_shapes};

use crate::block::Block;
use crate::formulas;
use crate::geom::{self, BBox, Size};
use crate::layout::Layout;
use crate::model::{Id, Kind, Lines};
use crate::titles;

/// Blocks that are sorted as one.
struct Entry {
    bbox: BBox,
    members: Vec<usize>,
    /// Sorts the blocks of a row, once it has its place.
    in_row: Option<Row>,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Row {
    /// Parts of one row of text.
    Text,
    /// Small images inside a row of text.
    Inline,
}

fn hull(blocks: &[Block], members: &[usize]) -> BBox {
    geom::hull(members.iter().map(|i| &blocks[*i].bbox)).unwrap_or_default()
}

fn local(block: &Block, size: Size) -> BBox {
    geom::upright(&block.bbox, size, block.angle)
}

fn is_marginal(block: &Block) -> bool {
    matches!(block.kind, Kind::Header | Kind::Footer | Kind::PageNumber)
}

/// Puts blocks in this order.
fn permute(blocks: Vec<Block>, order: &[usize]) -> Vec<Block> {
    let mut slots: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    order.iter().filter_map(|i| slots[*i].take()).collect()
}

/// Puts these blocks, each into the place of another of them, in this order.
pub(crate) fn reorder(blocks: Vec<Block>, places: &[usize], order: &[usize]) -> Vec<Block> {
    let mut all: Vec<usize> = (0..blocks.len()).collect();
    for (place, i) in places.iter().zip(order) {
        all[*place] = *i;
    }
    permute(blocks, &all)
}

/// A number beside the statements of a page, below everything else.
fn is_side_number(block: &Block, tables: &BBox, last: f64, size: Size) -> bool {
    let (b, [width, height]) = (&block.bbox, size);
    let number: String = pyext::split_ws(&block.content).collect();
    block.kind == Kind::Text
        && block.angle == 0
        && b[1] >= (0.92 * height).max(last)
        && geom::width(b) <= 0.025 * width
        && (b[2] < (0.1 * width).min(tables[0] - 0.02 * width) || b[0] > (0.9 * width).max(tables[2] + 0.02 * width))
        && pyext::len(&number) <= 4
        && pyext::all(&number, pyext::is_decimal)
}

/// The usual width of blocks, where those that begin with a numbered heading
/// count as two, if formulas side by side would otherwise pass for headings.
fn usual_width(lines: &Lines, blocks: &[Block], entries: &[Entry]) -> Option<f64> {
    let mut widths = Vec::new();
    for entry in entries {
        let block = (entry.members.len() == 1 && entry.in_row.is_none()).then(|| &blocks[entry.members[0]]);
        let rows = block.map(|block| lines.view(&block.lines)).unwrap_or_default();
        match &rows[..] {
            [first, rest @ ..] if !rest.is_empty() && first.starts_run_in && block.is_some_and(|b| b.angle == 0) => {
                widths.push(geom::width(&first.bbox));
                widths.extend(geom::hull(rest.iter().map(|l| &l.bbox)).map(|b| geom::width(&b)));
            }
            _ => widths.push(geom::width(&entry.bbox)),
        }
    }
    if widths.len() == entries.len() {
        return None;
    }
    let usual = geom::median(widths);
    let lower = 1.3 * geom::median(entries.iter().map(|entry| geom::width(&entry.bbox)));
    let is_equation = |entry: &&Entry| entry.members.len() == 1 && blocks[entry.members[0]].kind == Kind::Equation;
    let equations: Vec<&BBox> = entries.iter().filter(is_equation).map(|entry| &entry.bbox).collect();
    let is_beside = |b: &&&BBox| {
        lower <= geom::width(b)
            && geom::width(b) < 1.3 * usual
            && equations.iter().any(|a| {
                let gap = b[0] - a[2];
                0.0 <= gap && gap <= geom::height(b).min(geom::height(a)) && geom::overlap_y(b, a) >= 0.75
            })
    };
    equations.iter().any(|b| is_beside(&b)).then_some(usual)
}

/// Text with the small images that stand in its rows.
fn inline_rows(blocks: &[Block], body: &[usize], used: &BTreeSet<usize>) -> Vec<Vec<usize>> {
    let free = || body.iter().copied().filter(|i| !used.contains(i));
    let mut images: BTreeMap<i64, Vec<usize>> = BTreeMap::new();
    for i in free().filter(|i| blocks[*i].kind == Kind::Image) {
        if let Some(row) = blocks[i].inline_row {
            images.entry(row).or_default().push(i);
        }
    }
    let mut taken = BTreeSet::new();
    let mut rows = Vec::new();
    for (row, mut members) in images {
        let is_text =
            |i: &usize| !taken.contains(i) && blocks[*i].kind == Kind::Text && blocks[*i].place.rows.contains(&row);
        let texts: Vec<usize> = free().filter(is_text).collect();
        if !texts.is_empty() {
            members.extend(&texts);
            taken.extend(texts);
            rows.push(members);
        }
    }
    rows
}

/// Orders headers, footers and notes: notes first, the others by rows.
fn sort_marginals(blocks: &[Block], ids: Vec<usize>, size: Size) -> Vec<usize> {
    let (notes, others): (Vec<usize>, Vec<usize>) =
        ids.iter().copied().partition(|i| blocks[*i].kind == Kind::PageFootnote);
    if notes.len() >= 2 && others.is_empty() {
        let boxes: Vec<BBox> = notes.iter().map(|i| blocks[*i].bbox).collect();
        return sort_boxes(&boxes, None).into_iter().map(|i| notes[i]).collect();
    }
    if !notes.is_empty() && !others.is_empty() {
        let mut sorted = sort_marginals(blocks, notes, size);
        sorted.extend(sort_marginals(blocks, others, size));
        return sorted;
    }
    if ids.len() < 2 {
        return ids;
    }
    let mut heights: Vec<f64> = ids.iter().flat_map(|i| blocks[*i].heights.iter().copied()).collect();
    heights.sort_by(|a, b| geom::order(*a, *b));
    let em = heights.get(heights.len() / 2).copied().unwrap_or(1.0);
    let y = |i: &usize| geom::center_y(&local(&blocks[*i], size));
    let middle = |row: &[usize]| pyext::pysum(row.iter().map(&y)) / row.len() as f64;
    let mut sorted = ids;
    sorted.sort_by(|i, j| geom::order(y(i), y(j)));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in sorted {
        match rows.iter_mut().find(|row| (y(&i) - middle(row)).abs() <= 0.75 * em) {
            Some(row) => row.push(i),
            None => rows.push(vec![i]),
        }
    }
    rows.sort_by(|a, b| geom::order(middle(a), middle(b)));
    for row in &mut rows {
        row.sort_by(|i, j| geom::order(local(&blocks[*i], size)[0], local(&blocks[*j], size)[0]));
    }
    rows.into_iter().flatten().collect()
}

/// Whether the first of two texts in one column stands below the second.
fn is_inverted(first: &Block, second: &Block, size: Size) -> bool {
    let Some((lane, other)) = first.place.lane.zip(second.place.lane) else { return false };
    let (a, b) = (local(first, size), local(second, size));
    let em = geom::smallest(first.heights.iter().chain(&second.heights).copied()).unwrap_or(1.0);
    let limit = 0.75 * em;
    first.place.is_span == second.place.is_span
        && first.angle == second.angle
        && (lane.0 - other.0).abs() <= limit
        && (lane.1 - other.1).abs() <= limit
        && geom::center_y(&a) > geom::center_y(&b) + 0.1 * limit
        && geom::overlap_x(&a, &b) >= 0.35
        && a[3].min(b[3]) - a[1].max(b[1]) >= 0.0
}

/// Puts the blocks of a page in the order of reading. `regions` are the
/// figures and tables with their captions and notes.
pub fn sort(lines: &Lines, blocks: Vec<Block>, size: Size, regions: &[Vec<usize>]) -> Vec<Block> {
    let boxes_of =
        |test: &dyn Fn(&Block) -> bool| -> Vec<BBox> { blocks.iter().filter(|b| test(b)).map(|b| b.bbox).collect() };
    let tables = geom::hull(&boxes_of(&|b| b.is_period_table));
    let above = boxes_of(&|b| !is_marginal(b) && b.kind != Kind::PageFootnote);
    let last = geom::largest(above.iter().map(|b| b[1])).unwrap_or(0.0);
    let (mut top, mut bottom, mut body) = (Vec::new(), Vec::new(), Vec::new());
    for (i, block) in blocks.iter().enumerate() {
        let is_upper = block.kind == Kind::PageNumber && geom::center_y(&block.bbox) <= 0.5 * size[1];
        if block.kind == Kind::Header || is_upper {
            top.push(i);
        } else if matches!(block.kind, Kind::Footer | Kind::PageFootnote | Kind::PageNumber)
            || tables.is_some_and(|tables| is_side_number(block, &tables, last, size))
        {
            bottom.push(i);
        } else {
            body.push(i);
        }
    }
    let mut used: BTreeSet<usize> = BTreeSet::new();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for region in regions {
        let members: Vec<usize> = region.iter().copied().filter(|i| body.contains(i)).collect();
        if members.len() >= 2 && !members.iter().any(|i| used.contains(i)) {
            used.extend(&members);
            groups.push(members);
        }
    }
    let in_region = used.clone();
    let mut groups = panels::join_numbered(&blocks, groups, &body);
    for find in [panels::with_headings, panels::with_steps, panels::of_cards] {
        for group in find(&blocks, &body, &used) {
            used.extend(&group);
            groups.push(group);
        }
    }
    let inline = inline_rows(&blocks, &body, &used);
    used.extend(inline.iter().flatten());
    let mut rows: Vec<(i64, Vec<usize>)> = Vec::new();
    for i in body.iter().copied().filter(|i| !used.contains(i)) {
        if let Some(row) = blocks[i].place.row {
            match rows.iter_mut().find(|(other, _)| *other == row) {
                Some((_, members)) => members.push(i),
                None => rows.push((row, vec![i])),
            }
        }
    }
    rows.retain(|(_, members)| members.len() >= 2);
    used.extend(rows.iter().flat_map(|(_, members)| members));
    let is_long = |i: &&usize| blocks[**i].kind == Kind::Text && blocks[**i].lines.len() >= 3;
    let long: Vec<Id> = body.iter().filter(is_long).flat_map(|i| blocks[*i].lines.iter().copied()).collect();
    let layout = Layout::new(lines, &long, size, 0, &[]);
    // A figure in the only column is as wide as the column.
    let widened = |members: &[usize]| {
        let whole = hull(&blocks, members);
        let [lane] = &layout.lanes[..] else { return whole };
        let is_beside = |i: &&usize| {
            !members.contains(i)
                && matches!(
                    blocks[**i].kind,
                    Kind::Text | Kind::ParagraphTitle | Kind::Image | Kind::Table | Kind::Code
                )
                && geom::overlap_y(&blocks[**i].bbox, &whole) >= 0.1
        };
        if lane.left <= whole[0] && whole[0] < whole[2] && whole[2] <= lane.right && !body.iter().any(|i| is_beside(&i))
        {
            [lane.left, whole[1], lane.right, whole[3]]
        } else {
            whole
        }
    };
    let single = body.iter().filter(|i| !used.contains(i));
    let mut entries: Vec<Entry> =
        single.map(|i| Entry { bbox: blocks[*i].bbox, members: vec![*i], in_row: None }).collect();
    entries.extend(groups.into_iter().map(|members| Entry { bbox: widened(&members), members, in_row: None }));
    let row = |in_row| {
        let blocks = &blocks;
        move |members: Vec<usize>| Entry { bbox: hull(blocks, &members), members, in_row: Some(in_row) }
    };
    entries.extend(inline.into_iter().map(row(Row::Inline)));
    entries.extend(rows.into_iter().map(|(_, members)| members).map(row(Row::Text)));
    let boxes: Vec<BBox> = entries.iter().map(|entry| entry.bbox).collect();
    let mut order: Vec<usize> = Vec::new();
    for i in sort_boxes(&boxes, usual_width(lines, &blocks, &entries)) {
        let Entry { members, in_row, .. } = &entries[i];
        let mut members = members.clone();
        let angle = blocks[members[0]].angle;
        let key = |i: &usize| {
            let block = &blocks[*i];
            let (b, rank) = match in_row {
                Some(Row::Inline) if block.kind == Kind::Text => {
                    (block.local_lines.first().copied().unwrap_or_else(|| local(block, size)), 1)
                }
                Some(Row::Inline) => (local(block, size), i32::from(block.kind != Kind::Image)),
                _ => (geom::upright(&block.bbox, size, angle), 0),
            };
            (b[0], b[1], rank)
        };
        if in_row.is_some() {
            members.sort_by(|i, j| {
                let (a, b) = (key(i), key(j));
                geom::order(a.0, b.0).then(geom::order(a.1, b.1)).then(a.2.cmp(&b.2))
            });
        }
        order.extend(members);
    }
    for _ in 0..order.len() {
        let mut is_changed = false;
        for i in 1..order.len() {
            let (first, second) = (order[i - 1], order[i]);
            if !in_region.contains(&first)
                && !in_region.contains(&second)
                && is_inverted(&blocks[first], &blocks[second], size)
            {
                order.swap(i - 1, i);
                is_changed = true;
            }
        }
        if !is_changed {
            break;
        }
    }
    let top = sort_marginals(&blocks, top, size);
    let bottom = sort_marginals(&blocks, bottom, size);
    let whole: Vec<usize> = top.iter().chain(&order).chain(&bottom).copied().collect();
    let mut sorted = permute(blocks, &whole);
    let mut rest = sorted.split_off(top.len());
    let last = rest.split_off(order.len());
    sorted.extend(formulas::order_numbers(titles::order_leading(rest, size)));
    sorted.extend(last);
    sorted
}

/// Keeps the columns of a page together that has a figure in one of them.
pub fn keep_columns(lines: &Lines, blocks: Vec<Block>, size: Size) -> Vec<Block> {
    if !blocks.iter().any(|b| b.by_caption) {
        return blocks;
    }
    let is_content = |i: &usize| !is_marginal(&blocks[*i]) && blocks[*i].kind != Kind::AsideText;
    let content: Vec<usize> = (0..blocks.len()).filter(is_content).collect();
    let is_body = |i: &&usize| blocks[**i].kind == Kind::Text && blocks[**i].lines.len() >= 2;
    let body: Vec<usize> = content.iter().filter(is_body).copied().collect();
    let ids: Vec<Id> = body.iter().flat_map(|i| blocks[*i].lines.iter().copied()).collect();
    let layout = Layout::new(lines, &ids, size, 0, &[]);
    if layout.lanes.len() < 2 || body.len() < 3 {
        return blocks;
    }
    let lane = |i: &usize| {
        let lane = layout.corridor(&blocks[*i].bbox).filter(|lane| *lane != (0.0, size[0]))?;
        Some((lane.0, *i))
    };
    let Some(mut sorted) = content.iter().map(lane).collect::<Option<Vec<_>>>() else { return blocks };
    sorted.sort_by(|a, b| geom::order(a.0, b.0).then_with(|| geom::by_top(&blocks[a.1].bbox, &blocks[b.1].bbox)));
    let order: Vec<usize> = sorted.into_iter().map(|(_, i)| i).collect();
    reorder(blocks, &content, &order)
}

/// Orders the affiliations of authors from the top.
pub fn sort_affiliations(blocks: Vec<Block>) -> Vec<Block> {
    let places: Vec<usize> =
        (0..blocks.len()).filter(|i| blocks[*i].place.group.is_some_and(|group| group < 0)).collect();
    let mut order = places.clone();
    order.sort_by(|i, j| geom::order(blocks[*i].bbox[1], blocks[*j].bbox[1]));
    reorder(blocks, &places, &order)
}

//! Paragraphs from the lines of a page: the port of `text_assembly`.

mod annotations;
mod breaks;
mod joining;
mod notes;

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

pub use annotations::{
    join_captions, join_front_columns, join_headers, join_repeated_titles, join_titles, restore_around_captions,
    split_notes,
};

use crate::block::{Block, Breaks, Place};
use crate::geom::{self, BBox, Size};
use crate::join;
use crate::lanes::{self, Flow, Lane, row_scale};
use crate::lines::normalize_run;
use crate::model::{Id, Item, Kind, Line, Lines, Rule, local_rules};
use crate::page::Page;
use breaks::{Column, Sources};

const REFERENCE: &str = r"^[［\[]\s*\d+\s*[］\]]";
/// "Figure 3 …".
pub fn starts_figure_caption(text: &str) -> bool {
    re!(FIGURE).is_match(text)
}

const FIGURE: &str = r"(?i)^(?:图\s*[0-9０-９一二三四五六七八九十]|fig(?:ure)?\.?\s*[0-9])";
const LIST_ITEM: &str = r"(?i)^\s*(?:[（(]\s*(?:\d+|[ivxlcdm]+)\s*[）)]|[①-⑳]|[•●▪])";
const BULLET: &str = r"^\s*[•●▪]";
const LABEL: &str = r"^\s*(?P<label>[A-Za-z\u3400-\u9fff]{1,12})\s*[:：]";
const URL: &str = r"(?i)^\s*(?:https?://|www\.)";

/// What stands around the text of a page.
#[derive(Clone, Copy, Default)]
pub struct Around<'a> {
    pub size: Size,
    pub tables: &'a [BBox],
    pub rules: &'a [Rule],
    pub equations: &'a [BBox],
    pub visuals: &'a [BBox],
    /// The lines of each footnote.
    pub notes: &'a [BTreeSet<i64>],
    /// The number of the page from 0.
    pub index: Option<usize>,
}

/// Several blocks as one. The first in reading order gives what it is and how
/// it stands; `in_row` joins blocks side by side.
pub(crate) fn join_blocks(blocks: &[Block], members: &[usize], in_row: bool) -> Block {
    let mut members: Vec<&Block> = members.iter().map(|i| &blocks[*i]).collect();
    members.sort_by(|a, b| {
        if in_row { geom::order(a.bbox[0], b.bbox[0]) } else { geom::by_top(&a.local_lines[0], &b.local_lines[0]) }
    });
    let mut joined = members[0].clone();
    joined.bbox = geom::hull(members.iter().map(|b| &b.bbox)).unwrap_or(joined.bbox);
    let texts = members.iter().map(|b| &*b.content);
    joined.content = if in_row {
        texts.map(pyext::strip).filter(|text| !text.is_empty()).collect::<Vec<_>>().join(" ")
    } else {
        join::raw_lines(texts)
    };
    joined.place.row = None;
    for other in &members[1..] {
        joined.place.rows.extend(&other.place.rows);
        joined.lines.extend(&other.lines);
        joined.local_lines.extend(&other.local_lines);
        joined.local_inks.extend(&other.local_inks);
        joined.has_ink |= other.has_ink;
        joined.heights.extend(&other.heights);
        joined.fonts.extend(other.fonts.iter().cloned());
        joined.math.extend(&other.math);
        joined.in_formula |= other.in_formula;
        joined.join_glyphs(other);
    }
    joined.fonts.sort();
    joined.fonts.dedup();
    joined
}

/// Puts joined blocks in the places of their first members.
#[derive(Default)]
struct Joined {
    used: BTreeSet<usize>,
    blocks: BTreeMap<usize, Block>,
}

impl Joined {
    fn put(&mut self, at: usize, block: Block, members: &[usize]) {
        self.blocks.insert(at, block);
        self.used.extend(members);
    }

    fn finish(mut self, blocks: Vec<Block>) -> Vec<Block> {
        if self.used.is_empty() {
            return blocks;
        }
        let place = |(i, block)| self.blocks.remove(&i).or_else(|| (!self.used.contains(&i)).then_some(block));
        blocks.into_iter().enumerate().filter_map(place).collect()
    }
}

/// Notes which words the compounds of a document, such as "co\u{2011}author",
/// go on with, for lines that end inside one.
pub fn note_compounds(pages: &mut [Page]) {
    let ends = |line: &Line| line.text.ends_with('\u{2011}');
    if !pages.iter().flat_map(Page::lines).any(ends) {
        return;
    }
    let mut compounds: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
    for line in pages.iter().flat_map(Page::lines).filter(|line| line.text.contains('\u{2011}')) {
        for found in re!(r"(?=\b([A-Za-z]+)\u2011([A-Za-z]+)\b)").captures_all(&line.text) {
            if let (Some(head), Some(tail)) = (found.get(1), found.get(2)) {
                compounds.entry(pyext::casefold(head.as_str())).or_default().insert(pyext::casefold(tail.as_str()));
            }
        }
    }
    for page in pages {
        for id in &page.ids {
            let line = &mut page.lines[*id];
            let head = re!(r"\b([A-Za-z]+)\u2011$").captures(&line.text).and_then(|found| found.get(1));
            if let Some(tails) = head.and_then(|head| compounds.get(&pyext::casefold(head.as_str()))) {
                line.hyphen_tails = tails.clone();
            }
        }
    }
}

/// The text of the lines of a paragraph.
fn text_of(lines: &[&Line]) -> String {
    let mut parts = vec![lines[0].text.clone()];
    for pair in lines.windows(2) {
        let text = pyext::lstrip(&pair[1].text);
        let word = re!(r"^([A-Za-z]+)\b").captures(text).and_then(|found| found.get(1));
        let is_known = word.is_some_and(|word| pair[0].hyphen_tails.contains(&pyext::casefold(word.as_str())));
        match parts.last_mut().filter(|_| is_known) {
            Some(last) => last.push_str(text),
            None => parts.push(pair[1].text.clone()),
        }
    }
    join::raw_lines(parts.iter().map(String::as_str))
}

/// A column with all that is known about where its paragraphs begin.
struct Builder<'a> {
    lines: &'a Lines,
    around: &'a Around<'a>,
    angle: i32,
    lane: &'a Lane,
    /// Narrower columns inside it, and which holds a line.
    local: Vec<Lane>,
    by_source: BTreeMap<i64, usize>,
    hanging: BTreeMap<i64, i64>,
    hard: Sources,
    protected: Sources,
    explicit: Sources,
    by_rule: Sources,
}

impl Builder<'_> {
    /// The narrower column that holds both lines, or the whole one.
    fn lane_of(&self, sources: &[i64]) -> &Lane {
        let local = self.by_source.get(&sources[0]);
        local.filter(|_| sources.iter().all(|s| self.by_source.get(s) == local)).map_or(self.lane, |i| &self.local[*i])
    }

    fn block(&self, items: &[Item]) -> Option<Block> {
        let ids: Vec<Id> = items.iter().map(|item| item.0).collect();
        let members = self.lines.view(&ids);
        let first = members[0];
        let content = if first.is(Kind::DocTitle) {
            let rows: Vec<String> =
                members.iter().map(|l| normalize_run(&l.text)).filter(|text| !text.is_empty()).collect();
            rows.join("\n")
        } else {
            text_of(&members)
        };
        if content.is_empty() {
            return None;
        }
        let lane = self.lane_of(&members.iter().map(|l| l.source).collect::<Vec<_>>());
        let bbox = geom::hull(members.iter().map(|l| &l.bbox))?;
        let mut block = Block::new(first.kind.unwrap_or(Kind::Text), bbox, self.angle, content);
        (block.local_inks, block.has_ink) = breaks::local_inks(&members, self.around.size, self.angle);
        block.local_lines = items.iter().map(|item| item.1).collect();
        block.heights = items.iter().map(|item| row_scale(self.lines.row(item))).collect();
        block.fonts = members.iter().filter(|l| l.font_coverage >= 0.5).filter_map(|l| l.font.clone()).collect();
        block.fonts.sort();
        block.fonts.dedup();
        block.math = members.iter().flat_map(|l| l.inline_math.iter().copied()).collect();
        block.in_formula = members.iter().any(|l| l.in_formula_paragraph);
        let source = &first.source;
        block.place = Place {
            lane: Some((lane.left, lane.right)),
            is_span: Some(lane.is_span),
            breaks: Breaks {
                is_hard: self.hard.contains(source),
                is_protected: self.protected.contains(source),
                is_explicit: self.explicit.contains(source),
                by_rule: self.by_rule.contains(source),
                by_shape: false,
            },
            rows: members.iter().filter_map(|l| l.row).collect(),
            row: first.row.filter(|_| members.len() == 1 && first.split_from_row),
            group: first.paragraph,
            hanging: first.paragraph.filter(|group| *group != 0).or_else(|| self.hanging.get(source).copied()),
            starts_bold: breaks::starts_bold(self.lines, &ids),
        };
        block.lines = ids;
        Some(block)
    }
}

/// Splits a column into paragraphs.
fn read_lane(lines: &Lines, lane: &mut Lane, frame: &Frame) -> Vec<Block> {
    let Frame { around, angle, bullets, rules, visuals, split_rows, .. } = frame;
    let (angle, page_height) = (*angle, geom::upright_size(around.size, *angle)[1]);
    let (usual, spread) = lanes::usual_gap(lines, lane);
    let lane = &*lane;
    if lane.items.is_empty() {
        return Vec::new();
    }
    let column = Column { lines, lane, usual, spread };
    let (local, by_source) = breaks::local_lanes(lines, lane);
    let rows: Vec<_> = lane.items.iter().map(|item| lines.row(item)).collect();
    let mut explicit = column.at_marks();
    let after_proof = rows.windows(2).filter(|w| {
        let (a, b) = (w[0].0, w[1].0);
        a.ends_paragraph && a.text.ends_with('▲') && a.row != b.row
    });
    explicit.extend(after_proof.map(|w| w[1].0.source));
    explicit.extend(column.between_paragraphs());
    explicit.extend(column.at_slants());
    explicit.extend(column.between_cjk());
    explicit.extend(column.at_cjk_entries());
    let mut protected = bullets.clone();
    protected.extend(column.below_visuals(visuals, page_height));
    protected.extend(column.at_typography());
    protected.extend(column.at_formulas());
    protected.extend(column.around_captions());
    protected.extend(column.after_quote());
    protected.extend(column.below_top(page_height));
    if around.index == Some(0) {
        protected.extend(column.at_fields(page_height));
    }
    protected.extend(&explicit);
    let is_ruled = |w: &&[(&Line, BBox)]| {
        let ink = |(line, b): (&Line, BBox)| line.ink.map_or(b, |ink| geom::upright(&ink, around.size, angle));
        let own = by_source.get(&w[1].0.source).map_or(lane, |i| &local[*i]);
        w[0].0.kind == w[1].0.kind && lanes::rule_separates(&ink(w[0]), &ink(w[1]), own, rules)
    };
    let by_rule: Sources = rows.windows(2).filter(is_ruled).map(|w| w[1].0.source).collect();
    protected.extend(&by_rule);
    let mut hard = column.at_emphasis();
    hard.extend(column.at_indents());
    hard.extend(&protected);
    let mut hanging = column.hanging(around.tables, rules);
    for (line, _) in &rows {
        if hard.contains(&line.source) && re!(r"^\s*[（(]\d+[）)]\s*[\u3400-\u9fff]").is_match(&line.text) {
            hanging.remove(&line.source);
        }
    }
    let mut builder =
        Builder { lines, around, angle, lane, local, by_source, hanging, hard, protected, explicit, by_rule };
    let mut parts: Vec<Vec<Item>> = vec![vec![lane.items[0]]];
    for (w, item) in rows.windows(2).zip(&lane.items[1..]) {
        let (previous, current) = (w[0], w[1]);
        let ((a, a_box), (b, b_box)) = (previous, current);
        let flows = || {
            let lane = builder.lane_of(&[a.source, b.source]);
            Flow { lines, lane, usual, spread, tables: around.tables, rules }.connects(previous, current)
        };
        let mut connects = if a.paragraph.is_some() || b.paragraph.is_some() {
            a.paragraph == b.paragraph
        } else if builder.by_rule.contains(&b.source) || a.kind != b.kind {
            false
        } else if a.kind.is_some() {
            lanes::connects_semantic(previous, current, lane, usual, around.tables, rules)
        } else {
            let (before, own) = (builder.hanging.get(&a.source), builder.hanging.get(&b.source));
            let is_split = b.is_scale_repaired
                && b.split_from_row
                && b.row.is_some_and(|row| split_rows.get(&row).is_some_and(|count| *count >= 2));
            if is_split || builder.hard.contains(&b.source) || breaks::starts_reference(previous, current) {
                false
            } else if !join::ends_with_hyphen(&a.text) && (before.is_some() || own.is_some()) {
                before == own
            } else {
                flows()
            }
        };
        if connects && b.in_formula_paragraph && angle == 0 {
            let whole = geom::union(&a_box, &b_box);
            let is_beside =
                |e: &BBox| b_box[2] <= e[0] && geom::overlap_y(&b_box, e) >= 0.7 && geom::share_in(e, &whole) >= 0.5;
            if around.equations.iter().any(is_beside) {
                connects = false;
                builder.protected.insert(b.source);
                builder.hard.insert(b.source);
            }
        }
        match parts.last_mut().filter(|_| connects) {
            Some(part) => part.push(*item),
            None => parts.push(vec![*item]),
        }
    }
    parts.iter().filter_map(|part| builder.block(part)).collect()
}

/// The lines of one angle, with what holds for all their columns.
struct Frame<'a> {
    around: &'a Around<'a>,
    angle: i32,
    bullets: Sources,
    rules: Vec<crate::model::LocalRule>,
    visuals: Vec<BBox>,
    /// How many parts each row was split into.
    split_rows: BTreeMap<i64, usize>,
}

/// Builds the paragraphs, titles, notes and the like of a page.
pub fn build(lines: &Lines, ids: &[Id], around: &Around) -> Vec<Block> {
    let size = around.size;
    let (mut blocks, used) = notes::build(lines, ids, around.notes, size);
    let ids: Vec<Id> = ids.iter().copied().filter(|id| !used.contains(&lines[*id].source)).collect();
    let angles: BTreeSet<i32> = ids.iter().map(|id| lines[*id].angle).collect();
    for angle in angles {
        let own: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].angle == angle).collect();
        let mut items = lines.items(&own, size);
        items.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(lines[a.0].source.cmp(&lines[b.0].source)));
        let height = geom::median(items.iter().map(|item| row_scale(lines.row(item))));
        let mut split_rows = BTreeMap::new();
        for line in lines.view(&own).iter().filter(|l| l.split_from_row) {
            if let Some(row) = line.row {
                *split_rows.entry(row).or_default() += 1;
            }
        }
        let frame = Frame {
            around,
            angle,
            bullets: breaks::repeated_bullets(lines, &items),
            rules: local_rules(around.rules, size, angle),
            visuals: around.visuals.iter().map(|b| geom::upright(b, size, angle)).collect(),
            split_rows,
        };
        for mut lane in lanes::infer(lines, &items, geom::upright_size(size, angle)[0], height, true) {
            blocks.extend(read_lane(lines, &mut lane, &frame));
        }
    }
    let (mut grouped, blocks): (Vec<Block>, Vec<Block>) = blocks.into_iter().partition(|b| b.place.group.is_some());
    grouped.extend(joining::join(lines, blocks, around));
    grouped
}

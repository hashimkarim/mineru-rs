//! Which text goes on from the block, column or page before: the port of
//! `postprocess/paragraphs.py`.

use pyext::re;

use crate::block::{Block, Kind};
use crate::span::plain;
use crate::table::thousandths;

type Line = [i64; 4];

/// The blocks of all pages in order.
struct Flow<'a> {
    /// The number of the page of each block, and the block.
    blocks: Vec<(usize, &'a Block)>,
}

/// The text and the boxes of a block, as far as they can be compared.
struct Measured {
    text: String,
    bbox: Option<Line>,
    lines: Vec<Line>,
}

impl Measured {
    fn of(block: &Block) -> Self {
        let lines = block.hints.lines.iter().flatten().map(|bbox| thousandths(Some(*bbox)));
        Self {
            text: pyext::strip(&plain(block.spans())).to_string(),
            bbox: thousandths(block.bbox),
            lines: lines.collect::<Option<_>>().unwrap_or_default(),
        }
    }
}

fn width(line: &Line) -> i64 {
    line[2] - line[0]
}

fn height(line: &Line) -> i64 {
    line[3] - line[1]
}

fn half(size: i64) -> f64 {
    size as f64 / 2.0
}

fn hull(lines: &[Line]) -> Line {
    let whole = |a: Line, b: &Line| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])];
    lines.iter().fold([i64::MAX, i64::MAX, i64::MIN, i64::MIN], whole)
}

fn are_vertical(lines: &[Line]) -> bool {
    let count = lines.iter().filter(|line| height(line) as f64 / width(line) as f64 > 2.0).count();
    count as f64 / lines.len() as f64 > 0.8
}

/// The lines turned so that text runs from left to right. What was right of
/// a line is then above it.
fn upright(line: &Line) -> Line {
    [line[1], -line[2], line[3], -line[0]]
}

fn starts_item(text: &str) -> bool {
    re!(concat!(
        r"^(?:[-*+•●○▪▫◦‣⁃–—](?:\s|$)|[（(]?(?:\d+|[A-Za-z]|[IVXLCDMivxlcdm]+)[.．、)）]|[\[［]\d+[\]］]",
        r"|[一二三四五六七八九十百]+[、.．)）]|[①-⑳])"
    ))
    .is_match(text)
}

/// A paragraph whose first line begins further right than the others.
fn is_indented(block: &Block) -> bool {
    if block.kind != Kind::Text || block.hints.starts_reference.is_some() {
        return false;
    }
    let Measured { text, bbox, lines } = Measured::of(block);
    if text.is_empty() || starts_item(&text) || bbox.is_none() || lines.len() < 2 || are_vertical(&lines) {
        return false;
    }
    let left = lines[1..].iter().map(|line| line[0]).min().unwrap_or(0);
    let right = lines.iter().map(|line| line[2]).max().unwrap_or(0);
    let first = &lines[0];
    right - first[2] < height(first)
        && (first[0] - left) as f64 >= half(height(first))
        && lines[1..].iter().all(|line| ((line[0] - left).abs() as f64) < half(height(line)))
}

fn wraps_to_next_column(current: &Measured, previous: &Measured) -> bool {
    let (Some(first), Some(last)) = (current.lines.first(), previous.lines.last()) else { return false };
    hull(&current.lines)[0] >= hull(&previous.lines)[2] && first[3] < last[1]
}

/// What the first text may begin with and how strictly the lines have to fit.
#[derive(Clone, Copy)]
struct Rules {
    is_reference: bool,
    /// The layout itself says that text may go on after the end of a sentence.
    layout: bool,
}

/// Whether the texts can be one, by their last and first characters.
fn texts_join(current: &str, previous: &str, rules: Rules, is_relaxed: bool) -> bool {
    let ends_sentence = previous.ends_with(['.', '!', '?', '。', '！', '？']);
    if (ends_sentence && !is_relaxed) || previous.ends_with([')', '）', '"', '”', ':', '：', ';', '；']) {
        return false;
    }
    let Some(first) = current.chars().next() else { return false };
    rules.is_reference || !pyext::is_digit(first) && (is_relaxed || !pyext::is_upper(first))
}

/// Whether upright lines fit: the first text has to fill its last line and
/// both have to be about as wide.
fn lines_join(lines: &[Line], previous: &[Line], bbox: &Line, previous_bbox: &Line, rules: Rules) -> bool {
    let (Some(first), Some(last)) = (lines.first(), previous.last()) else { return false };
    let (own, other) = (hull(lines), hull(previous));
    let is_led = rules.is_reference || ((own[0] - first[0]).abs() as f64) < half(height(first));
    let (a, b) = (width(&own), width(&other));
    is_led
        && (other[2] - last[2]).abs() < height(last)
        && (a - b).abs() < a.min(b)
        && (lines.len() > 1 || previous.len() > 1)
        && bbox[1] < previous_bbox[3]
}

fn can_join(current: &Measured, previous: &Measured, rules: Rules) -> bool {
    let (Some(bbox), Some(previous_bbox)) = (&current.bbox, &previous.bbox) else { return false };
    if current.lines.is_empty() || previous.lines.is_empty() || current.text.is_empty() || previous.text.is_empty() {
        return false;
    }
    let is_vertical = are_vertical(&current.lines);
    if is_vertical != are_vertical(&previous.lines) {
        return false;
    }
    let is_relaxed = rules.layout && !is_vertical && current.lines.len() > 1;
    texts_join(&current.text, &previous.text, rules, is_relaxed)
        && fits(&current.lines, &previous.lines, bbox, previous_bbox, rules, is_vertical)
}

fn fits(lines: &[Line], previous: &[Line], bbox: &Line, other: &Line, rules: Rules, is_vertical: bool) -> bool {
    if !is_vertical {
        return lines_join(lines, previous, bbox, other, rules);
    }
    let turn = |lines: &[Line]| lines.iter().map(upright).collect::<Vec<_>>();
    let (lines, previous) = (turn(lines), turn(previous));
    // A column may stand alone, unlike a line.
    let (Some(first), Some(last)) = (lines.first(), previous.last()) else { return false };
    let (own, all) = (hull(&lines), hull(&previous));
    let is_led = rules.is_reference || ((own[0] - first[0]).abs() as f64) < half(height(first));
    let (a, b) = (width(&own), width(&all));
    is_led && (all[2] - last[2]).abs() < height(last) && (a - b).abs() < a.min(b) && bbox[2] > other[0]
}

fn is_transparent(kind: Kind) -> bool {
    kind.is_marginal() || matches!(kind, Kind::Image | Kind::Table | Kind::Chart | Kind::Code)
}

impl Flow<'_> {
    fn kind(&self, at: usize) -> Kind {
        self.blocks[at].1.kind
    }

    /// The text that a block may go on from: its place, and the last item if
    /// it is a list.
    fn text_before(&self, at: usize) -> Option<(usize, &Block)> {
        let previous = (0..at).rev().find(|i| !is_transparent(self.kind(*i)))?;
        let block = self.blocks[previous].1;
        match block.kind {
            Kind::Text => Some((previous, block)),
            Kind::List => {
                let is_text = block.sub_type.as_deref() == Some(Kind::Text.name());
                let last = block.children().last().filter(|last| is_text && last.kind == Kind::Text)?;
                let text = plain(self.blocks[at].1.spans());
                (!starts_item(pyext::strip(&text))).then_some((previous, last))
            }
            _ => None,
        }
    }

    fn before_marginals(&self, at: usize) -> Option<usize> {
        (0..at).rev().find(|i| !self.kind(*i).is_marginal())
    }

    /// The next lines on the page that run the same way.
    fn lines_after(&self, at: usize, is_vertical: bool) -> Vec<Line> {
        let (page, block) = self.blocks[at];
        let mut out = Vec::new();
        for (_, next) in self.blocks[at + 1..].iter().take_while(|(p, _)| *p == page) {
            if next.kind != block.kind {
                let passes = if block.kind == Kind::Text { is_transparent(next.kind) } else { next.kind.is_marginal() };
                if passes {
                    continue;
                }
                break;
            }
            let lines = Measured::of(next).lines;
            if lines.is_empty() || are_vertical(&lines) != is_vertical {
                break;
            }
            out.extend(lines);
            if out.len() >= 5 {
                break;
            }
        }
        out.truncate(5);
        out
    }

    /// The same as [`can_join`] for a single line, which counts as wide as
    /// the lines below it.
    fn can_join_line(&self, at: usize, current: &Measured, previous: &Measured, rules: Rules) -> bool {
        let ([line], true) = (&current.lines[..], previous.lines.len() > 1) else { return false };
        let is_vertical = are_vertical(&current.lines);
        if are_vertical(&previous.lines) != is_vertical {
            return false;
        }
        let turn = |line: &Line| if is_vertical { upright(line) } else { *line };
        let own = turn(line);
        let is_aligned = |other: &Line| {
            let (a, b) = (height(&own), height(other));
            a.max(b) as f64 / a.min(b) as f64 <= 1.5 && (other[0] - own[0]).abs() <= a.max(b)
        };
        let mut after: Vec<Line> = self.lines_after(at, is_vertical).iter().map(turn).collect();
        after.retain(is_aligned);
        let (Some(bbox), Some(previous_bbox)) = (&current.bbox, &previous.bbox) else { return false };
        if after.len() < 3 || current.text.is_empty() || previous.text.is_empty() {
            return false;
        }
        let mut lefts: Vec<i64> = after.iter().map(|line| line[0]).collect();
        lefts.sort_unstable();
        let middle = (lefts[(lefts.len() - 1) / 2] + lefts[lefts.len() / 2]) as f64 / 2.0;
        let is_relaxed = rules.layout && !is_vertical && (own[0] as f64 - middle).abs() < half(height(&own));
        let end = after.iter().map(|line| line[2]).fold(own[2], i64::max);
        let wide = if is_vertical { [line[0], line[1], line[2], end] } else { [line[0], line[1], end, line[3]] };
        texts_join(&current.text, &previous.text, rules, is_relaxed)
            && fits(&[wide], &previous.lines, bbox, previous_bbox, rules, is_vertical)
    }

    /// Whether a block goes on; `None` if that is not asked of it.
    fn goes_on(&self, at: usize, indented: &[usize]) -> Option<bool> {
        let (page, block) = self.blocks[at];
        let follows = |other: usize| page == other || page == other + 1;
        let is_reference_list =
            |block: &Block| block.kind == Kind::List && block.sub_type.as_deref() == Some(Kind::RefText.name());
        if block.kind == Kind::List {
            let previous = self.before_marginals(at).filter(|_| is_reference_list(block))?;
            let (page, previous) = self.blocks[previous];
            return (is_reference_list(previous) && follows(page)).then_some(true);
        }
        let is_reference = block.kind == Kind::RefText;
        if !is_reference && block.kind != Kind::Text || block.hints.lines.is_none() {
            return None;
        }
        if block.hints.starts_reference == Some(true) || block.hints.starts_paragraph {
            return Some(false);
        }
        let previous = if is_reference {
            let previous = self.before_marginals(at).filter(|i| self.kind(*i) == Kind::RefText);
            previous.map(|i| (i, self.blocks[i].1))
        } else {
            self.text_before(at)
        };
        let Some((place, previous)) = previous else { return Some(false) };
        let previous_page = self.blocks[place].0;
        if previous.hints.structure.is_some() || !follows(previous_page) {
            return Some(false);
        }
        let after_list = self.kind(place) == Kind::List;
        let references = (block.hints.starts_reference, previous.hints.starts_reference);
        if !after_list && references.0 == Some(false) && references.1.is_some() {
            return Some(true);
        }
        let (current, previous) = (Measured::of(block), Measured::of(previous));
        let layout = !is_reference
            && !after_list
            && references == (None, None)
            && indented.contains(&page)
            && (page != previous_page || wraps_to_next_column(&current, &previous));
        let rules = Rules { is_reference, layout };
        Some(can_join(&current, &previous, rules) || self.can_join_line(at, &current, &previous, rules))
    }
}

/// Marks text and lists of references that go on from the block before.
/// `pages` are the number of each page and its blocks.
pub fn mark_continued(pages: &mut [(usize, Vec<Block>)]) {
    fn clear(block: &mut Block) {
        for child in block.children_mut() {
            child.continues = None;
            clear(child);
        }
    }
    for block in pages.iter_mut().flat_map(|(_, blocks)| blocks) {
        clear(block);
        if !matches!(block.kind, Kind::Text | Kind::RefText) {
            block.continues = None;
        }
    }
    let is_indented_page = |(_, blocks): &&(usize, Vec<Block>)| blocks.iter().any(is_indented);
    let indented: Vec<usize> = pages.iter().filter(is_indented_page).map(|(page, _)| *page).collect();
    let blocks = pages.iter().flat_map(|(page, blocks)| blocks.iter().map(move |block| (*page, block)));
    let flow = Flow { blocks: blocks.collect() };
    let found: Vec<Option<bool>> = (0..flow.blocks.len()).map(|at| flow.goes_on(at, &indented)).collect();
    for (block, goes_on) in pages.iter_mut().flat_map(|(_, blocks)| blocks).zip(found) {
        if let Some(goes_on) = goes_on {
            block.continues = goes_on.then_some(true);
        }
    }
}

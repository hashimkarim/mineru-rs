//! Pieces of text as whole lines, and which of them belong next to each other:
//! the port of the first part of `assembly.py`.

use std::borrow::Cow;

use blocks::span::{Span, Styles, push_text};
use pyext::Bidi;

use crate::geometry::{BBox, Point, center, hull, union};
use crate::text::{Line, Place};

/// Rows with more pieces than this are left alone.
const MAX_PIECES: usize = 64;

/// How list items begin.
pub fn starts_item(text: &str) -> bool {
    pyext::re!(
        r"\A\s*(?:[•●▪◆]|[-*]\s|\d+[.)、]\s*|[一二三四五六七八九十]+[、）]|第[零〇一二三四五六七八九十百千万两\d]+条)"
    )
    .is_match(text)
}

/// Whether the text begins an article of a law. A number before it comes first.
pub fn starts_article(text: &str) -> bool {
    pyext::re!(r"\A\s*第[零〇一二三四五六七八九十百千万两\d]+条").is_match(text)
}

/// A direction of writing, by which points are turned upright.
#[derive(Clone, Copy)]
struct Turn {
    cosine: f64,
    sine: f64,
}

impl Turn {
    fn new(angle: i32) -> Self {
        let radians = f64::from(angle).to_radians();
        Self { cosine: pyext::round_n(radians.cos(), 12), sine: pyext::round_n(radians.sin(), 12) }
    }

    fn apply(self, [x, y]: Point) -> Point {
        [self.cosine * x + self.sine * y, -self.sine * x + self.cosine * y]
    }
}

/// A box as it is when its text is level.
pub fn upright([x0, y0, x1, y1]: BBox, angle: i32) -> BBox {
    let turn = Turn::new(angle);
    let points = [[x0, y0], [x0, y1], [x1, y0], [x1, y1]].map(|point| turn.apply(point));
    let boxes = points.map(|[x, y]| [x, y, x, y]);
    boxes[1..].iter().fold(boxes[0], |all, point| union(all, *point))
}

/// The height of the base line when the text is level.
pub fn base(line: &Line) -> f64 {
    let turn = Turn::new(line.angle);
    let heights: Vec<f64> = line.glyphs.iter().map(|glyph| turn.apply(glyph.origin)[1]).collect();
    if heights.is_empty() { center(upright(line.bbox, line.angle))[1] } else { pyext::median(&heights) }
}

pub fn spans(line: &Line) -> Vec<Span> {
    let runs = line.runs.iter().map(|(text, styles)| {
        let mut out = Vec::new();
        push_text(&mut out, text, *styles);
        out
    });
    runs.flatten().collect()
}

pub fn html(line: &Line) -> String {
    let run = |(text, styles): &(String, Styles)| {
        let mut out = pyext::html_escape_text(text);
        for (style, tag) in [(Styles::BOLD, "strong"), (Styles::ITALIC, "em")] {
            if styles.has(style) {
                out = format!("<{tag}>{out}</{tag}>");
            }
        }
        out
    };
    line.runs.iter().map(run).collect()
}

/// Whether two boxes have an area in common.
fn overlaps(a: BBox, b: BBox) -> bool {
    a[2].min(b[2]) > a[0].max(b[0]) && a[3].min(b[3]) > a[1].max(b[1])
}

/// A line with its measures when it is level.
#[derive(Clone, Copy)]
struct Measured<'a> {
    line: &'a Line,
    base: f64,
    bbox: BBox,
}

impl<'a> Measured<'a> {
    fn new(line: &'a Line) -> Self {
        Self { line, base: base(line), bbox: upright(line.bbox, line.angle) }
    }

    /// Lines only belong together if these are equal.
    fn scope(&self) -> (i32, &'a str, Option<u64>) {
        (self.line.angle, &self.line.layer, self.line.template)
    }
}

fn measure(lines: &[Line]) -> Vec<Measured<'_>> {
    lines.iter().map(Measured::new).collect()
}

/// Lines by their base, as places in the list.
fn rows(lines: &[Measured]) -> Vec<Vec<usize>> {
    let mut order: Vec<usize> = (0..lines.len()).collect();
    // Python takes the template 0 for none here.
    let key = |i: usize| {
        let (angle, layer, template) = lines[i].scope();
        (angle, layer, template.filter(|id| *id != 0))
    };
    order.sort_by(|a, b| key(*a).cmp(&key(*b)).then(lines[*a].base.total_cmp(&lines[*b].base)));
    let mut out: Vec<Vec<usize>> = Vec::new();
    for i in order {
        let line = &lines[i];
        let row = out.last_mut().filter(|row| {
            let first = &lines[row[0]];
            line.scope() == first.scope() && (line.base - first.base).abs() <= 0.2 * line.line.size.min(first.line.size)
        });
        match row {
            Some(row) => row.push(i),
            None => out.push(vec![i]),
        }
    }
    out
}

/// The lines of a row from the left.
fn from_left(row: &[usize], lines: &[Measured]) -> Vec<usize> {
    let mut out = row.to_vec();
    let key = |i: usize| (lines[i].bbox[0], lines[i].line.order);
    out.sort_by(|a, b| key(*a).0.total_cmp(&key(*b).0).then(key(*a).1.cmp(&key(*b).1)));
    out
}

/// Whether a blank belongs between two pieces.
fn is_apart(a: &Line, b: &Line) -> bool {
    let (Some(end), Some(start)) = (a.text.chars().last(), b.text.chars().next()) else { return false };
    if !end.is_ascii_alphanumeric() || !start.is_ascii_alphanumeric() || end.is_ascii_digit() && start.is_ascii_digit()
    {
        return false;
    }
    let left = upright(a.glyphs.last().map_or(a.bbox, |glyph| glyph.bbox), a.angle);
    let right = upright(b.glyphs.first().map_or(b.bbox, |glyph| glyph.bbox), b.angle);
    let width = pyext::median(&[left[2] - left[0], right[2] - right[0]]);
    right[0] - left[2] >= 0.2 * a.size.min(b.size).max(width).max(0.5)
}

/// Where two lines stand together, if the file has one right after the other.
fn joined_place(a: Option<Place>, b: Option<Place>) -> Option<Place> {
    let (a, b) = (a?, b?);
    let is_next = a.0 == b.0 && (a.2 + 1 == b.1 || b.2 + 1 == a.1);
    is_next.then_some((a.0, a.1.min(b.1), a.2.max(b.2)))
}

fn joined(a: &Line, b: &Line) -> Line {
    let mut out = a.clone();
    if is_apart(a, b) {
        out.text.push(' ');
        out.runs.push((" ".into(), Styles::NONE));
    }
    out.text += &b.text;
    out.runs.extend(b.runs.iter().cloned());
    out.bbox = union(a.bbox, b.bbox);
    out.glyphs.extend(&b.glyphs);
    out.order = a.order.min(b.order);
    out.given = a.given.zip(b.given).map(|(a, b)| union(a, b));
    out.place = joined_place(a.place, b.place);
    out
}

/// Joins pieces on one base that nearly touch.
pub fn merge_pieces(lines: &[Line]) -> Vec<Line> {
    let measured = measure(lines);
    let mut out: Vec<Line> = Vec::new();
    for row in rows(&measured) {
        let start = out.len();
        for i in from_left(&row, &measured) {
            let line = &lines[i];
            if let Some(last) = out[start..].last_mut() {
                let gap = measured[i].bbox[0] - upright(last.bbox, line.angle)[2];
                let (small, large) = (last.size.min(line.size), last.size.max(line.size));
                if small > 0.0 && large <= 1.35 * small && -0.25 * small <= gap && gap <= 0.8 * small {
                    *last = joined(last, line);
                    continue;
                }
            }
            out.push(line.clone());
        }
    }
    out
}

/// Two lines on one base whose boxes in the file are close.
struct Pair {
    size: f64,
    base: f64,
    left: BBox,
    right: BBox,
}

impl Pair {
    fn new(left: &Measured, right: &Measured) -> Option<Self> {
        let (a, b) = (left.line, right.line);
        let (given_left, given_right) = (a.given?, b.given?);
        let size = a.size.min(b.size);
        if a.angle % 90 != 0 || size <= 0.0 || a.size.max(b.size) > 1.35 * size {
            return None;
        }
        let gap = right.bbox[0] - left.bbox[2];
        if (left.base - right.base).abs() > 0.2 * size || gap <= 0.8 * size {
            return None;
        }
        let (given_left, given_right) = (upright(given_left, a.angle), upright(given_right, a.angle));
        let given_gap = given_right[0] - given_left[2];
        let is_far = if given_gap < 0.0 {
            gap > 2.0 * size
        } else {
            given_gap > 0.8 * size || given_left[2] - left.bbox[2] > size || right.bbox[0] - given_right[0] > size
        };
        (!is_far).then_some(Self { size, base: left.base, left: left.bbox, right: right.bbox })
    }

    /// Whether a row above or below has one column under each of the two.
    fn has_columns(&self, row: &[Measured], scope: (i32, &str, Option<u64>), is_below: bool) -> bool {
        let distance = |line: &Measured| if is_below { line.base - self.base } else { self.base - line.base };
        let is_near = |line: &&Measured| {
            line.scope() == scope && 0.5 * self.size <= distance(line) && distance(line) <= 3.0 * self.size
        };
        let boxes: Vec<BBox> = row.iter().filter(is_near).map(|line| line.bbox).collect();
        boxes.iter().any(|b| b[0] < self.left[2] && b[2] <= self.right[0])
            && boxes.iter().any(|b| b[0] >= self.left[2] && b[2] > self.right[0])
            && !boxes.iter().any(|b| b[0] <= self.left[2] && b[2] >= self.right[0])
    }

    /// Whether the line below goes on under both.
    fn goes_on(&self, above: &[Measured], below: &[Measured], scope: Scope, barriers: &[BBox]) -> bool {
        if self.has_columns(above, scope, false) {
            return false;
        }
        let Self { size, base, left, right } = *self;
        below.iter().filter(|line| line.scope() == scope).any(|line| {
            let (bbox, own) = (line.bbox, line.line.size);
            let (step, indent) = (line.base - base, bbox[0] - left[0]);
            size.max(own) <= 1.25 * size.min(own)
                && 0.5 * size <= step
                && step <= 3.0 * size
                && -2.5 * size <= indent
                && indent <= 0.8 * size
                && bbox[0] <= left[2]
                && bbox[2] >= right[0]
                && pyext::len(pyext::strip(&line.line.text)) > 4
                && !starts_item(&line.line.text)
                && !barriers.iter().any(|barrier| overlaps(union(union(left, right), bbox), *barrier))
        })
    }
}

type Scope<'a> = (i32, &'a str, Option<u64>);

/// Tables, pictures and lines that text does not go on over, for each angle.
struct Barriers<'a> {
    boxes: &'a [BBox],
    known: Vec<(i32, Vec<BBox>)>,
}

impl<'a> Barriers<'a> {
    fn new(boxes: &'a [BBox]) -> Self {
        Self { boxes, known: Vec::new() }
    }

    fn at(&mut self, angle: i32) -> &[BBox] {
        let at = self.known.iter().position(|(known, _)| *known == angle).unwrap_or_else(|| {
            self.known.push((angle, self.boxes.iter().map(|bbox| upright(*bbox, angle)).collect()));
            self.known.len() - 1
        });
        &self.known[at].1
    }
}

/// Lines with those that stay as they are.
#[derive(Clone, Copy)]
pub struct Text<'a> {
    pub lines: &'a [Line],
    pub is_fixed: &'a [bool],
    pub barriers: &'a [BBox],
}

/// A row with those above and below it, unless they have too many pieces. Lines
/// that stay as they are count for the row only.
type Around<'a> = (Vec<usize>, Vec<Measured<'a>>, Vec<Measured<'a>>);

impl<'a> Text<'a> {
    fn count(&self, test: impl Fn(&Line) -> bool) -> usize {
        self.lines.iter().zip(self.is_fixed).filter(|(line, is_fixed)| !**is_fixed && test(line)).count()
    }

    fn around(&self, lines: &[Measured<'a>], rows: &[Vec<usize>]) -> Vec<Around<'a>> {
        let free = |row: Option<&Vec<usize>>| -> Vec<Measured<'a>> {
            row.into_iter().flatten().filter(|i| !self.is_fixed[**i]).map(|i| lines[*i]).collect()
        };
        let is_long = |row: Option<&Vec<usize>>| row.is_some_and(|row| row.len() > MAX_PIECES);
        let around = |(i, row): (usize, &Vec<usize>)| {
            let (above, below) = (i.checked_sub(1).and_then(|i| rows.get(i)), rows.get(i + 1));
            let is_usable = !is_long(above) && !is_long(Some(row)) && !is_long(below);
            is_usable.then(|| (from_left(row, lines), free(above), free(below)))
        };
        rows.iter().enumerate().filter_map(around).collect()
    }

    /// Joins lines on one base that the file puts next to each other, if the
    /// line below shows that they are one.
    pub fn merge(self) -> (Vec<Line>, Vec<bool>) {
        if self.count(|line| line.given.is_some()) < 2 {
            return (self.lines.to_vec(), self.is_fixed.to_vec());
        }
        let lines = measure(self.lines);
        let mut barriers = Barriers::new(self.barriers);
        // What each line is replaced with; nothing for those that others took.
        let mut out: Vec<Option<Cow<Line>>> = self.lines.iter().map(|line| Some(Cow::Borrowed(line))).collect();
        for (row, above, below) in self.around(&lines, &rows(&lines)) {
            let mut last: Option<usize> = None;
            for i in row {
                if let Some(at) = last.filter(|at| !self.is_fixed[*at] && !self.is_fixed[i])
                    && let Some(left) = &out[at]
                {
                    let left = Measured::new(left);
                    let barriers = barriers.at(self.lines[i].angle);
                    let pair = Pair::new(&left, &lines[i]);
                    if pair.is_some_and(|pair| pair.goes_on(&above, &below, left.scope(), barriers)) {
                        out[at] = Some(Cow::Owned(joined(left.line, &self.lines[i])));
                        out[i] = None;
                        continue;
                    }
                }
                last = Some(i);
            }
        }
        let kept = out.into_iter().zip(self.is_fixed).filter_map(|(line, fixed)| Some((line?.into_owned(), *fixed)));
        kept.unzip()
    }

    /// Lines on one base that are read one after the other, as places in the
    /// list.
    pub fn inline_groups(self) -> Vec<Vec<usize>> {
        if self.count(|line| line.place.is_some()) < 2 {
            return Vec::new();
        }
        let lines = measure(self.lines);
        let mut barriers = Barriers::new(self.barriers);
        let mut out = Vec::new();
        for (row, above, below) in self.around(&lines, &rows(&lines)) {
            let mut chain: Vec<usize> = Vec::new();
            for i in row {
                let belongs = chain.last().is_some_and(|last| {
                    !self.is_fixed[*last]
                        && !self.is_fixed[i]
                        && is_inline(&lines[*last], &lines[i], &above, &below, barriers.at(self.lines[i].angle))
                });
                if !belongs {
                    out.push(std::mem::take(&mut chain));
                }
                chain.push(i);
            }
            out.push(chain);
        }
        out.retain(|chain| chain.len() > 1);
        out
    }

    /// Pairs of short lines side by side below full lines.
    pub fn parallel_rows(self) -> Vec<[usize; 2]> {
        if self.lines.len() < 4 || self.count(|line| line.place.is_some()) < 2 {
            return Vec::new();
        }
        let lines = measure(self.lines);
        let rows = rows(&lines);
        let mut barriers = Barriers::new(self.barriers);
        let mut out = Vec::new();
        for around in rows.windows(3) {
            let ([before], [previous], [_, _]) = (&around[0][..], &around[1][..], &around[2][..]) else { continue };
            let row = from_left(&around[2], &lines);
            let used = [row[0], row[1], *before, *previous];
            if used.iter().any(|i| self.is_fixed[*i]) {
                continue;
            }
            if is_parallel(used, &lines, barriers.at(self.lines[row[0]].angle)) {
                out.push([row[0], row[1]]);
            }
        }
        out
    }
}

fn is_inline(left: &Measured, right: &Measured, above: &[Measured], below: &[Measured], barriers: &[BBox]) -> bool {
    if joined_place(left.line.place, right.line.place).is_none() {
        return false;
    }
    Pair::new(left, right).is_some_and(|pair| {
        pair.right[0] - pair.left[2] <= 2.0 * pair.size
            && !pair.has_columns(above, left.scope(), false)
            && !pair.has_columns(below, left.scope(), true)
            && !barriers.iter().any(|barrier| overlaps(union(pair.left, pair.right), *barrier))
    })
}

/// Whether the text only has letters written from the left.
fn is_from_left(text: &str) -> bool {
    let is_mark = |c: char| matches!(c, '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}');
    let kinds = || text.chars().map(pyext::bidirectional);
    kinds().any(|kind| kind == Bidi::L)
        && !kinds().any(|kind| matches!(kind, Bidi::R | Bidi::Al | Bidi::An))
        && !text.chars().any(is_mark)
}

/// Whether two lines stand side by side below two full ones: `used` are the two,
/// the one before the last, and the last one above.
fn is_parallel(used: [usize; 4], all: &[Measured], barriers: &[BBox]) -> bool {
    let lines = used.map(|i| all[i]);
    let [left, right, before, previous] = lines;
    let (a, b) = (left.line, right.line);
    let (Some(given_left), Some(given_right)) = (a.given, b.given) else { return false };
    if a.angle % 90 != 0 || joined_place(a.place, b.place).is_none() {
        return false;
    }
    let sizes = lines.map(|line| line.line.size);
    let size = sizes.into_iter().fold(f64::MAX, f64::min);
    if size <= 0.0
        || sizes.into_iter().fold(f64::MIN, f64::max) > 1.35 * size
        || lines.iter().any(|line| line.scope() != left.scope())
        || !is_from_left(&a.text)
        || !is_from_left(&b.text)
        || (left.base - right.base).abs() > 0.2 * size
        || right.bbox[0] - left.bbox[2] <= 2.0 * size
        || upright(given_right, a.angle)[0] < upright(given_left, a.angle)[2]
    {
        return false;
    }
    let is_step = |step: f64, most: f64| 0.5 * size <= step && step <= most * size;
    let is_full = |bbox: &BBox| bbox[0] <= left.bbox[2] && bbox[2] >= right.bbox[0];
    if !is_step(left.base - previous.base, 4.0)
        || !is_step(previous.base - before.base, 3.0)
        || !is_full(&before.bbox)
        || !is_full(&previous.bbox)
    {
        return false;
    }
    let Some(region) = hull(lines.iter().map(|line| line.bbox)) else { return false };
    if barriers.iter().any(|barrier| overlaps(region, *barrier)) {
        return false;
    }
    let others = all.iter().enumerate().filter(|(i, _)| !used.contains(i));
    !others.into_iter().any(|(_, line)| {
        let is_level = line.line.angle == a.angle;
        let bbox = if is_level { line.bbox } else { upright(line.line.bbox, a.angle) };
        let base = if is_level { line.base } else { (bbox[1] + bbox[3]) / 2.0 };
        let is_under = |member: BBox| bbox[2].min(member[2]) > bbox[0].max(member[0]);
        overlaps(region, bbox)
            || is_step(base - left.base, 4.0) && !is_full(&bbox) && (is_under(left.bbox) || is_under(right.bbox))
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Glyph;

    fn line(text: &str, x: f64, y: f64, order: usize) -> Line {
        let bbox = [x, y - 4.0, x + 4.0 * pyext::len(text) as f64, y];
        let glyph = |i: usize| {
            let x = x + 4.0 * i as f64;
            Glyph { bbox: [x, y - 4.0, x + 4.0, y], origin: [x, y] }
        };
        Line {
            text: text.into(),
            runs: vec![(text.into(), Styles::NONE)],
            bbox,
            glyphs: (0..pyext::len(text)).map(glyph).collect(),
            angle: 0,
            size: 4.0,
            order,
            layer: "Body".into(),
            template: None,
            given: Some(bbox),
            place: Some((0, order, order)),
        }
    }

    #[test]
    fn pieces_become_lines() {
        let pieces = [line("ab", 9.0, 10.0, 1), line("cd", 0.0, 10.0, 0), line("e", 40.0, 10.0, 2)];
        let texts: Vec<String> = merge_pieces(&pieces).into_iter().map(|line| line.text).collect();
        assert_eq!(texts, ["cd ab", "e"]);
    }

    #[test]
    fn items() {
        assert!(starts_article(" 第十二条 a") && starts_item("第1条") && starts_item("1、a") && starts_item("- a"));
        assert!(!starts_article("1. 第一条") && !starts_item("-a"));
    }

    #[test]
    fn upright_boxes() {
        assert_eq!(upright([1.0, 2.0, 3.0, 5.0], 90), [2.0, -3.0, 5.0, -1.0]);
    }
}

//! The order in which a page is read, and what each part of it is: the port of
//! `reading_order.py` and of the paragraphs in `assembly.py`.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use blocks::block::{Block, Content, Image as Shown, Kind, Picture};
use blocks::span::{Span, Styles, push_text};

use crate::Result;
use crate::geometry::{BBox, center, relative, union};
use crate::lines::{self, Text, merge_pieces, starts_article, starts_item, upright};
use crate::scene::Scene;
use crate::table::{self, Checks, Table};
use crate::text::Line;

/// What part of a page something is at.
fn place(bbox: BBox, page: BBox) -> [f64; 2] {
    let [x, y] = center(bbox);
    [(x - page[0]) / (page[2] - page[0]).max(1.0), (y - page[1]) / (page[3] - page[1]).max(1.0)]
}

/// The text without its numbers, and about where it is.
type Signature = (String, i64, i64);

fn signature(line: &Line, page: BBox) -> Signature {
    let text = pyext::re!(r"\s+").sub("", &line.text);
    let text = pyext::casefold(&pyext::re!(r"\d+").sub("#", &text));
    let [x, y] = place(line.bbox, page).map(|part| pyext::round0(part * 20.0) as i64);
    (text, x, y)
}

/// What stands at the edge of at least two pages.
fn repeated(scenes: &[Scene]) -> HashSet<Signature> {
    let mut pages: HashMap<Signature, HashSet<usize>> = HashMap::new();
    for scene in scenes {
        for line in &scene.lines {
            let y = place(line.bbox, scene.page)[1];
            let signature = signature(line, scene.page);
            if !(0.18 < y && y < 0.82) && !signature.0.is_empty() {
                pages.entry(signature).or_default().insert(scene.index);
            }
        }
    }
    pages.into_iter().filter(|(_, pages)| pages.len() >= 2).map(|(signature, _)| signature).collect()
}

/// Something on a page with what is needed to put it in order.
#[derive(Clone)]
struct Item {
    kind: Kind,
    bbox: BBox,
    order: usize,
    angle: i32,
    what: What,
}

#[derive(Clone)]
enum What {
    Text(Paragraph),
    Table(String),
    /// Nothing if it cannot be shown, but it still takes its place.
    Picture(Option<Picture>),
}

#[derive(Clone)]
struct Paragraph {
    spans: Vec<Span>,
    level: Option<i64>,
    /// The text of its last line.
    last_text: String,
    layer: Rc<str>,
    template: Option<u64>,
    size: f64,
    base: f64,
    boxes: Vec<BBox>,
    /// The line that it began with.
    line: usize,
    starts: bool,
}

impl Item {
    /// Its text, if that is a part of running text.
    fn running(&self) -> Option<&Paragraph> {
        match &self.what {
            What::Text(text) if self.kind == Kind::Text => Some(text),
            _ => None,
        }
    }

    fn into_block(self, page: BBox) -> Option<Block> {
        let content = match &self.what {
            What::Text(_) => Content::Spans(Vec::new()),
            What::Table(html) => Content::Plain(html.clone()),
            What::Picture(None) => return None,
            What::Picture(_) => Content::Plain(String::new()),
        };
        let mut out = Block::new(self.kind, Some(relative(self.bbox, page)?), content);
        out.hints.angle = self.angle;
        match self.what {
            What::Text(text) => {
                out.content = Content::Spans(text.spans);
                out.level = text.level;
                out.hints.starts_paragraph = text.starts;
                let boxes: Vec<BBox> = text.boxes.into_iter().filter_map(|bbox| relative(bbox, page)).collect();
                out.hints.lines = Some(boxes).filter(|boxes| !boxes.is_empty());
            }
            What::Picture(picture) => out.image = Shown { inline: picture, ..Shown::default() },
            What::Table(_) => {}
        }
        Some(out)
    }
}

/// How a paragraph ends and the next one begins decides about a blank.
fn separator(before: &str, after: &str) -> &'static str {
    let (Some(last), Some(first)) = (before.chars().last(), after.chars().next()) else { return "" };
    let is_apart = last.is_ascii()
        && first.is_ascii()
        && (last.is_ascii_alphanumeric() || ".,;:!?)]}\"".contains(last))
        && (first.is_ascii_alphanumeric() || "([\"".contains(first));
    if is_apart { " " } else { "" }
}

/// The usual distance between the lines around one, and where they end on the
/// right.
fn around(items: &[Item], at: usize, item: &Item, text: &Paragraph) -> (f64, f64) {
    let own = upright(item.bbox, item.angle);
    let size = text.size;
    let mut near = vec![(own, text.base)];
    let mut before = items[..at].iter().rev().take(8);
    let mut after = items[at + 1..].iter().take(8);
    let mut collect = |other: &Item| {
        let Some(found) = other.running().filter(|_| other.angle == item.angle) else { return false };
        if (&found.layer, found.template) != (&text.layer, text.template) {
            return false;
        }
        let bbox = upright(other.bbox, item.angle);
        if (bbox[1] - own[1]).abs() > 20.0 * size || bbox[2].min(own[2]) <= bbox[0].max(own[0]) {
            return false;
        }
        if (bbox[0] - own[0]).abs() <= 3.0 * size {
            near.push((bbox, found.base));
        }
        true
    };
    let _ = before.all(&mut collect);
    let _ = after.all(&mut collect);
    let right = near.iter().map(|(bbox, _)| bbox[2]).fold(f64::MIN, f64::max);
    let mut bases: Vec<f64> = near.iter().map(|(_, base)| *base).collect();
    bases.sort_by(f64::total_cmp);
    let steps: Vec<f64> = bases.windows(2).map(|pair| pair[1] - pair[0]).filter(|step| *step >= 0.5 * size).collect();
    (if steps.is_empty() { 1.5 * size } else { pyext::median(&steps) }, right)
}

/// Joins the lines of paragraphs.
fn merge_paragraphs(items: &[Item]) -> Vec<Item> {
    let mut out: Vec<Item> = Vec::new();
    for (i, item) in items.iter().enumerate() {
        if let (Some(text), Some(last)) = (item.running(), out.last_mut())
            && last.kind == Kind::Text
            && last.angle == item.angle
            && let What::Text(before) = &mut last.what
            && (&before.layer, before.template) == (&text.layer, text.template)
        {
            let (pitch, right) = around(items, i, item, text);
            let own = upright(item.bbox, item.angle);
            let above = upright(before.boxes[before.boxes.len() - 1], item.angle);
            let (size, step, indent) = (text.size, text.base - before.base, own[0] - above[0]);
            let (old, new) = (pyext::strip(&before.last_text), pyext::strip(&text.last_text));
            let goes_on = size.min(before.size) > 0.0
                && size.max(before.size) <= 1.25 * size.min(before.size)
                && 0.5 * size <= step
                && step <= (1.4 * pitch).min(3.0 * size)
                && -2.5 * size <= indent
                && indent <= 0.8 * size
                && right - above[2] <= 1.5 * size
                && above[2].min(own[2]) > above[0].max(own[0])
                && !starts_item(new)
                && !text.starts
                && pyext::len(old) > 4
                && pyext::len(new) > 4;
            if goes_on {
                let mut between = Vec::new();
                push_text(&mut between, separator(&before.last_text, &text.last_text), Styles::NONE);
                before.spans.extend(between.into_iter().chain(text.spans.iter().cloned()));
                before.boxes.extend(&text.boxes);
                before.base = text.base;
                before.last_text.clone_from(&text.last_text);
                last.bbox = union(last.bbox, item.bbox);
                continue;
            }
        }
        out.push(item.clone());
    }
    out
}

/// The line that an item is, if it still is a single one of running text.
fn single_line(item: &Item) -> Option<usize> {
    item.running().filter(|text| text.boxes.len() == 1).map(|text| text.line)
}

/// Puts lines on one base next to each other in their order.
fn restore_inline(items: Vec<Item>, groups: &[Vec<usize>]) -> Vec<Item> {
    let lines = items.iter().enumerate().filter_map(|(i, item)| Some((single_line(item)?, i)));
    let places: HashMap<usize, usize> = lines.collect();
    let mut out: Vec<usize> = (0..items.len()).collect();
    for group in groups {
        let Some(wanted) = group.iter().map(|line| places.get(line).copied()).collect::<Option<Vec<_>>>() else {
            continue;
        };
        let (start, end) = wanted.iter().fold((usize::MAX, 0), |(a, b), i| (a.min(*i), b.max(*i)));
        if end + 1 - start == wanted.len() {
            out[start..=end].copy_from_slice(&wanted);
        }
    }
    let mut items: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    out.into_iter().filter_map(|i| items[i].take()).collect()
}

/// A box as it is when the page is turned so that its text is level.
fn turned([x0, y0, x1, y1]: BBox, page: BBox, angle: i32) -> BBox {
    let (w, h) = (page[2] - page[0], page[3] - page[1]);
    let [x0, y0, x1, y1] = [x0 - page[0], y0 - page[1], x1 - page[0], y1 - page[1]];
    match angle {
        90 => [y0, w - x1, y1, w - x0],
        180 => [w - x1, h - y1, w - x0, h - y0],
        270 => [h - y1, x0, h - y0, x1],
        _ => [x0, y0, x1, y1],
    }
}

/// Orders the main part of a page, with short lines side by side as one.
fn sort_body(items: Vec<Item>, page: BBox, pairs: &[[usize; 2]]) -> Vec<Item> {
    let line_of = |item: &Item| if let What::Text(text) = &item.what { Some(text.line) } else { None };
    let places: HashMap<usize, usize> =
        items.iter().enumerate().filter_map(|(i, item)| Some((line_of(item)?, i))).collect();
    let mut partner: HashMap<usize, [usize; 2]> = HashMap::new();
    for pair in pairs {
        let [Some(a), Some(b)] = pair.map(|line| places.get(&line).copied()) else { continue };
        let is_free = |i: usize| !partner.contains_key(&i) && single_line(&items[i]).is_some();
        if is_free(a) && is_free(b) {
            partner.insert(a, [a, b]);
            partner.insert(b, [a, b]);
        }
    }
    let mut groups: Vec<Vec<usize>> = Vec::new();
    let mut boxes = Vec::new();
    let mut seen = HashSet::new();
    for (i, item) in items.iter().enumerate() {
        let members = partner.get(&i).map_or_else(|| vec![i], |pair| pair.to_vec());
        if !seen.insert(members[0]) {
            continue;
        }
        let bbox = members.iter().fold(item.bbox, |all, i| union(all, items[*i].bbox));
        boxes.push(turned(bbox, page, item.angle).map(|value| value * 72.0 / 25.4));
        groups.push(members);
    }
    let mut items: Vec<Option<Item>> = items.into_iter().map(Some).collect();
    let mut out = Vec::new();
    let mut follows_pair = false;
    for i in native::order::sort_boxes(&boxes, None) {
        let is_pair = groups[i].len() > 1;
        for mut item in groups[i].iter().filter_map(|i| items[*i].take()) {
            if (is_pair || follows_pair)
                && item.kind == Kind::Text
                && let What::Text(text) = &mut item.what
            {
                text.starts = true;
            }
            out.push(item);
            follows_pair = is_pair;
        }
    }
    out
}

/// What is known of all pages together.
struct Reader {
    repeated: HashSet<Signature>,
    /// The usual size of text.
    size: f64,
    has_title: bool,
    checks: Checks,
}

impl Reader {
    /// What a line at the edge of a page is.
    fn marginal(&self, line: &Line, scene: &Scene) -> Option<Kind> {
        let [x, y] = place(line.bbox, scene.page);
        let text = pyext::strip(&line.text);
        let is_number = pyext::len(text) <= 6 && pyext::re!(r"(?i)\A(?:\d+|[IVXLCDM]+)\Z").is_match(text);
        if is_number && !(0.08 < y && y < 0.92) {
            return Some(Kind::PageNumber);
        }
        let [center_x, center_y] = center(line.bbox);
        let is_outside = scene.content.is_some_and(|content| {
            !(content[0] <= center_x && center_x <= content[2] && content[1] <= center_y && center_y <= content[3])
        });
        let is_repeated = self.repeated.contains(&signature(line, scene.page));
        if is_outside && y <= 0.2 || is_repeated && y <= 0.08 {
            Some(Kind::Header)
        } else if is_outside && y >= 0.8 || is_repeated && y >= 0.92 {
            Some(Kind::Footer)
        } else {
            (is_outside && !(0.12 < x && x < 0.88)).then_some(Kind::AsideText)
        }
    }

    fn item(&mut self, index: usize, line: &Line, scene: &Scene) -> Item {
        let marginal = self.marginal(line, scene);
        let top = (line.bbox[1] - scene.page[1]) / (scene.page[3] - scene.page[1]).max(1.0);
        let (kind, level) = if let Some(kind) = marginal {
            (kind, None)
        } else if line.size >= 1.8 * self.size && top <= 0.35 && !self.has_title {
            self.has_title = true;
            (Kind::DocTitle, Some(1))
        } else if line.size >= 1.45 * self.size {
            (Kind::ParagraphTitle, Some(2))
        } else {
            (Kind::Text, None)
        };
        let text = Paragraph {
            spans: lines::spans(line),
            level,
            last_text: line.text.clone(),
            layer: line.layer.clone(),
            template: line.template,
            size: line.size,
            base: lines::base(line),
            boxes: vec![line.bbox],
            line: index,
            starts: kind == Kind::Text && starts_article(&line.text),
        };
        Item { kind, bbox: line.bbox, order: line.order, angle: line.angle, what: What::Text(text) }
    }

    fn page(&mut self, scene: Scene) -> Result<Vec<Block>> {
        let tables = table::tables(&scene.axis_lines, &scene.lines, &scene.images, &mut self.checks)?;
        let in_table =
            |own: fn(&Table) -> &[usize]| -> HashSet<usize> { tables.iter().flat_map(own).copied().collect() };
        let (used_lines, used_images) = (in_table(|table| &table.lines), in_table(|table| &table.images));
        let free = scene.lines.iter().enumerate().filter(|(i, _)| !used_lines.contains(i));
        let free: Vec<Line> = free.map(|(_, line)| line.clone()).collect();
        let merged = merge_pieces(&free);
        let is_fixed = |line: &Line| line.size >= 1.45 * self.size || self.marginal(line, &scene).is_some();
        let is_fixed: Vec<bool> = merged.iter().map(is_fixed).collect();
        let mut barriers: Vec<BBox> = tables.iter().map(|table| table.bbox).collect();
        barriers.extend(scene.images.iter().map(|image| image.bbox));
        barriers.extend(merged.iter().zip(&is_fixed).filter(|(_, fixed)| **fixed).map(|(line, _)| line.bbox));
        let (merged, is_fixed) = Text { lines: &merged, is_fixed: &is_fixed, barriers: &barriers }.merge();
        let text = Text { lines: &merged, is_fixed: &is_fixed, barriers: &barriers };
        let (groups, pairs) = (text.inline_groups(), text.parallel_rows());
        let mut items: Vec<Item> = merged.iter().enumerate().map(|(i, line)| self.item(i, line, &scene)).collect();
        let plain = |kind, bbox, order, what| Item { kind, bbox, order, angle: 0, what };
        items.extend(
            tables.into_iter().map(|table| plain(Kind::Table, table.bbox, table.order, What::Table(table.html))),
        );
        let images = scene.images.into_iter().enumerate().filter(|(i, _)| !used_images.contains(i));
        items
            .extend(images.map(|(_, image)| plain(Kind::Image, image.bbox, image.order, What::Picture(image.picture))));
        let middle = center(scene.page)[1];
        let (mut top, mut bottom, mut body) = (Vec::new(), Vec::new(), Vec::new());
        for item in items {
            match item.kind {
                Kind::Header => top.push(item),
                Kind::PageNumber if center(item.bbox)[1] < middle => top.push(item),
                Kind::Footer | Kind::PageNumber => bottom.push(item),
                _ => body.push(item),
            }
        }
        for edge in [&mut top, &mut bottom] {
            edge.sort_by(|a, b| {
                a.bbox[1].total_cmp(&b.bbox[1]).then(a.bbox[0].total_cmp(&b.bbox[0])).then(a.order.cmp(&b.order))
            });
        }
        let body = restore_inline(merge_paragraphs(&sort_body(body, scene.page, &pairs)), &groups);
        let all = top.into_iter().chain(body).chain(bottom);
        Ok(all.filter_map(|item| item.into_block(scene.page)).collect())
    }
}

/// The blocks of each page in the order of reading.
pub fn pages(scenes: Vec<Scene>) -> Result<Vec<Vec<Block>>> {
    let sizes = scenes.iter().flat_map(|scene| &scene.lines).map(|line| line.size).filter(|size| *size > 0.0);
    let sizes: Vec<f64> = sizes.collect();
    let mut reader = Reader {
        repeated: repeated(&scenes),
        size: if sizes.is_empty() { 1.0 } else { pyext::median(&sizes) },
        has_title: false,
        checks: Checks::default(),
    };
    scenes.into_iter().map(|scene| reader.page(scene)).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blanks_between_lines() {
        assert_eq!(separator("end.", "Next"), " ");
        assert_eq!(separator("中", "Next"), "");
        assert_eq!(separator("a", "'b"), "");
        assert_eq!(separator("a", "\"b"), " ");
    }

    #[test]
    fn turned_boxes() {
        let page = [0.0, 0.0, 10.0, 20.0];
        assert_eq!(turned([1.0, 2.0, 3.0, 5.0], page, 90), [2.0, 7.0, 5.0, 9.0]);
        assert_eq!(turned([1.0, 2.0, 3.0, 5.0], page, 270), [15.0, 1.0, 18.0, 3.0]);
    }
}

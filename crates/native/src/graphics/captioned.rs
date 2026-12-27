//! Figures above their captions.

use std::collections::BTreeSet;

use pyext::re;

use super::{figure_caption, forms, labels, usual_height};
use crate::block::Block;
use crate::geom::{self, BBox};
use crate::layout::Layout;
use crate::model::{Id, Kind, Line, Lines};
use crate::source::Source;
use crate::tables::{detect, visual};
use crate::{code, lanes};

fn words(text: &str) -> usize {
    re!(r"[A-Za-z]{2,}|[\u3400-\u9fff]").count(text)
}

/// The end of a large heading between the caption and the image above it.
fn heading_end(source: &Source, lines: &[&Line], caption: &BBox, em: f64) -> f64 {
    let mut end: f64 = 0.0;
    let mut by_top = lines.to_vec();
    by_top.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    for image in &source.images {
        if !(image[3] <= caption[1] + 0.2 * em
            && (0.0..=8.0 * em).contains(&(caption[1] - image[3]))
            && geom::overlap_x(image, caption) >= 0.35)
        {
            continue;
        }
        let width = geom::width(image);
        let is_centered = |b: &BBox| (geom::center_x(b) - geom::center_x(image)).abs() <= 0.08 * width;
        for heading in lines {
            let height = lanes::scale(heading, &heading.bbox);
            if !(heading.is_upright()
                && !heading.starts_caption
                && height >= 1.3 * em
                && geom::width(&heading.bbox) >= 0.5 * width
                && is_centered(&heading.bbox)
                && (0.5 * em..=4.0 * em).contains(&(image[1] - heading.bbox[3])))
            {
                continue;
            }
            let mut bottom = heading.bbox[3];
            for tail in &by_top {
                if tail.is_upright()
                    && tail.font == heading.font
                    && (0.0..=0.75 * em).contains(&(tail.bbox[1] - bottom))
                    && tail.bbox[3] < image[1]
                    && is_centered(&tail.bbox)
                    && (0.85..=1.15).contains(&(lanes::scale(tail, &tail.bbox) / height))
                {
                    bottom = tail.bbox[3];
                }
            }
            end = end.max(bottom);
        }
    }
    end
}

/// The end of formulas above a figure, whose bars are no part of it.
fn formula_end(strokes: &[BBox], lines: &[&Line], width: f64, em: f64, floor: f64) -> f64 {
    let is_core = |b: &&BBox| geom::height(b) > 0.25 * em || geom::width(b) >= 0.5 * width;
    let Some(top) = geom::smallest(strokes.iter().filter(is_core).map(|b| b[1])) else { return floor };
    let mut floor = floor;
    for stroke in strokes.iter().filter(|b| b[3] <= top - 1.5 * em) {
        let near: Vec<(&&Line, BBox)> = lines
            .iter()
            .filter(|l| l.is_upright())
            .map(|l| (l, l.ink_or_box()))
            .filter(|(_, b)| geom::overlap_x(stroke, b) > 0.0 && geom::distance(stroke, b) <= em)
            .collect();
        let is_fraction = near.iter().any(|(_, b)| b[3] <= stroke[1]) && near.iter().any(|(_, b)| b[1] >= stroke[3]);
        let has_sign = |(l, b): &(&&Line, BBox)| {
            pyext::len(&l.text) <= 48 && re!(r"[=＝±×÷]").is_match(&l.text) && geom::distance(stroke, b) <= 0.8 * em
        };
        if is_fraction || near.iter().any(has_sign) {
            floor = near.iter().map(|(l, _)| l.bbox[3]).fold(floor.max(stroke[3]), f64::max);
        }
    }
    floor
}

/// A caption that stands with its description in a frame beside the image.
fn framed_members(source: &Source, id: Id) -> Vec<Id> {
    let caption = &source.lines[id];
    if !re!(r"(?i)^\s*(?:figure|fig\.)\s*\d+\s*\Z").is_match(&caption.text) || caption.font.is_none() {
        return Vec::new();
    }
    let em = lanes::scale(caption, &caption.bbox);
    let is_beside = |b: &&BBox| {
        geom::width(b) >= 8.0 * em
            && geom::height(b) >= 8.0 * em
            && (0.0..=6.0 * em).contains(&(caption.bbox[0] - b[2]))
            && (b[1]..=b[3]).contains(&geom::center_y(&caption.bbox))
    };
    if source.images.iter().filter(is_beside).count() != 1 {
        return Vec::new();
    }
    let describes = |l: &Line| {
        l.angle == caption.angle
            && l.kind.is_none()
            && l.font == caption.font
            && (0.85..=1.15).contains(&(lanes::scale(l, &l.bbox) / em))
            && (0.5 * em..=6.0 * em).contains(&(l.bbox[0] - caption.bbox[2]))
            && (geom::center_y(&l.bbox) - geom::center_y(&caption.bbox)).abs() <= 3.0 * em
    };
    let mut members: Vec<Id> =
        source.ids.iter().copied().filter(|i| *i != id && describes(&source.lines[*i])).collect();
    members.sort_by(|a, b| geom::by_top(&source.lines[*a].bbox, &source.lines[*b].bbox));
    let rows = source.lines.view(&members);
    let lefts = || rows.iter().map(|l| l.bbox[0]);
    let steps = |w: &[&Line]| geom::center_y(&w[1].bbox) - geom::center_y(&w[0].bbox);
    let text = rows.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    if rows.len() < 3
        || re!(r"[A-Za-z]{2,}").count(&text) < 8
        || lefts().fold(f64::MIN, f64::max) - lefts().fold(f64::MAX, f64::min) > 0.5 * em
        || rows.windows(2).any(|w| !(0.7 * em..=1.75 * em).contains(&steps(w)))
    {
        return Vec::new();
    }
    let bounds = geom::hull(rows.iter().map(|l| &l.bbox).chain([&caption.bbox])).expect("there are lines");
    let thin = |is_horizontal: bool| {
        let at = if is_horizontal { 0 } else { 1 };
        source.rules.iter().map(move |r| (r, &r.bbox)).filter(move |(r, b)| {
            r.is_horizontal == is_horizontal
                && r.width <= 0.15 * em
                && b[at] <= bounds[at] + 0.25 * em
                && b[at + 2] >= bounds[at + 2] - 0.25 * em
        })
    };
    let near = |gap: f64| (-0.1 * em..=0.5 * em).contains(&gap);
    let is_framed = thin(true).any(|(_, b)| near(bounds[1] - b[3]))
        && thin(true).any(|(_, b)| near(b[1] - bounds[3]))
        && thin(false).any(|(_, b)| (0.0..=em).contains(&(bounds[0] - b[2])))
        && thin(false).any(|(_, b)| (0.0..=1.5 * em).contains(&(b[0] - bounds[2])));
    if !is_framed {
        return Vec::new();
    }
    members.insert(0, id);
    members
}

/// A row of prose outside all images.
struct ProseRow {
    ids: Vec<Id>,
    bbox: BBox,
}

impl ProseRow {
    /// The first of its longest lines.
    fn main<'a>(&self, lines: &'a Lines) -> &'a Line {
        let longest = |a: Id, b: Id| if pyext::len(&lines[b].text) > pyext::len(&lines[a].text) { b } else { a };
        &lines[self.ids.iter().copied().reduce(longest).expect("a row has lines")]
    }

    fn text(&self, lines: &Lines) -> String {
        self.ids.iter().map(|i| lines[*i].text.as_str()).collect::<Vec<_>>().join(" ")
    }
}

/// Paragraphs beside or below images. Marks those that belong together.
fn prose_outside(source: &mut Source, images: &[BBox], captions: &BTreeSet<i64>, em: f64) -> BTreeSet<i64> {
    let is_free = |l: &Line| {
        l.is_upright()
            && l.kind.is_none()
            && !captions.contains(&l.source)
            && words(&l.text) >= 1
            && (0.7 * em..=1.3 * em).contains(&lanes::scale(l, &l.bbox))
            && images.iter().all(|image| geom::share_in(&l.ink_or_box(), image) <= 0.1)
    };
    let mut free: Vec<Id> = source.ids.iter().copied().filter(|i| is_free(&source.lines[*i])).collect();
    free.sort_by(|a, b| geom::by_top(&source.lines[*a].bbox, &source.lines[*b].bbox));
    let mut pending: Vec<ProseRow> = Vec::new();
    for id in free {
        let bbox = source.lines[id].bbox;
        let goes_on = |row: &&mut ProseRow| {
            geom::overlap_y(&source.lines[row.ids[0]].bbox, &bbox) >= 0.65
                && (-0.1 * em..=3.0 * em).contains(&(bbox[0] - row.bbox[2]))
        };
        match pending.iter_mut().rev().find(goes_on) {
            Some(row) => {
                row.ids.push(id);
                row.bbox = geom::union(&row.bbox, &bbox);
            }
            None => pending.push(ProseRow { ids: vec![id], bbox }),
        }
    }
    let mut kept = BTreeSet::new();
    while !pending.is_empty() {
        let mut run = vec![pending.remove(0)];
        while let Some(at) = following(&source.lines, &run, &pending, em) {
            run.push(pending.remove(at));
        }
        let text = run.iter().map(|row| row.text(&source.lines)).collect::<Vec<_>>().join(" ");
        if run.len() < 3 || words(&text) < 15 || !re!(r"[.!?。！？][\d\s]*$").is_match(pyext::strip(&text)) {
            continue;
        }
        let ids: Vec<Id> = run.iter().flat_map(|row| row.ids.iter().copied()).collect();
        kept.extend(ids.iter().map(|i| source.lines[*i].source));
        let bounds = geom::hull(run.iter().map(|row| &row.bbox)).expect("a run has rows");
        let last = run.last().expect("a run has rows");
        let is_beside = |image: &BBox| {
            geom::overlap_x(&bounds, image) <= 0.1
                && geom::overlap_y(&bounds, image) >= 0.5
                && geom::width(&bounds) <= 1.5 * geom::width(image)
                && (-0.3 * em..=2.0 * em).contains(&(bounds[1] - image[1]))
                && (0.0..=5.0 * em).contains(&(bounds[3] - image[3]))
                && source.lines[last.ids[0]].ends_paragraph
                && last.bbox[2] - bounds[0] < 0.7 * geom::width(&bounds)
        };
        if images.iter().any(is_beside) {
            let group = source.lines().iter().filter_map(|l| l.paragraph).max().unwrap_or(-1) + 1;
            ids.iter().for_each(|i| source.lines[*i].paragraph = Some(group));
        }
    }
    kept
}

/// The row that goes on with a paragraph.
fn following(lines: &Lines, run: &[ProseRow], pending: &[ProseRow], em: f64) -> Option<usize> {
    let last = run.last()?;
    let font = &last.main(lines).font;
    let goes_on = |row: &ProseRow| {
        row.main(lines).font == *font
            && (row.bbox[0] - last.bbox[0]).abs() <= 0.4 * em
            && (-0.25 * em..=0.85 * em).contains(&(row.bbox[1] - last.bbox[3]))
            && geom::center_y(&row.bbox) > geom::center_y(&last.bbox) + 0.5 * em
    };
    let found = pending.iter().enumerate().filter(|(_, row)| goes_on(row));
    let (at, row) = found.reduce(|a, b| if b.1.bbox[1] < a.1.bbox[1] { b } else { a })?;
    let is_end = run.len() >= 2
        && last.ids.iter().any(|i| lines[*i].ends_paragraph)
        && re!(r"[.!?。！？]$").is_match(pyext::strip(&last.text(lines)))
        && geom::width(&last.bbox) < 0.65 * geom::width(&row.bbox);
    (!is_end).then_some(at)
}

fn is_visible_mark(source: &Source, path: &pdfdoc::paths::PathInfo) -> bool {
    let is_white = path.fill.is_some_and(|c| c[0].min(c[1]).min(c[2]) >= 250) && !path.stroked;
    (path.filled || path.stroked) && !(is_white && geom::area(&path.bbox) > 0.02 * source.size[0] * source.size[1])
}

/// Finds the figures above captions; also returns the lines they took.
pub fn build(
    source: &mut Source,
    captions: &BTreeSet<i64>,
    tables: &[BBox],
    code: &[BBox],
) -> (Vec<Block>, BTreeSet<i64>) {
    let em = usual_height(&source.lines(), 10.0);
    let is_caption = |l: &Line| {
        l.is_upright()
            && figure_caption().is_match(&l.text)
            && captions.contains(&l.source)
            && !source.retained_forms.iter().any(|f| forms::owned_box(source, l, f).is_some())
    };
    let mut starts: Vec<Id> = source.ids.iter().copied().filter(|i| is_caption(&source.lines[*i])).collect();
    let is_picture = |b: &&BBox| geom::width(b) >= 5.0 * em && geom::height(b) >= 5.0 * em;
    let pictures: Vec<BBox> = source.images.iter().filter(is_picture).copied().collect();
    let prose = if captions.is_empty() { BTreeSet::new() } else { prose_outside(source, &pictures, captions, em) };
    let source = &*source;
    let mut marks = source.images.clone();
    marks.extend(source.paths.iter().filter(|p| is_visible_mark(source, p)).map(|p| p.bbox));
    let barriers: Vec<BBox> = tables.iter().chain(code).copied().collect();
    let layout = Layout::new(&source.lines, &source.ids, source.size, 0, &barriers);
    let finder = Finder { source, lines: source.lines(), captions, starts: starts.clone(), tables, code, marks, em };
    starts.sort_by(|a, b| geom::by_top(&source.lines[*a].bbox, &source.lines[*b].bbox));
    let mut blocks: Vec<Block> = Vec::new();
    let mut claimed = BTreeSet::new();
    for id in starts {
        let beside = framed_members(source, id);
        if !beside.is_empty() {
            blocks.push(side_caption(&source.lines.view(&beside)));
            claimed.extend(beside.iter().map(|i| source.lines[*i].source));
            continue;
        }
        let Some((bbox, members)) = finder.figure(id, &layout, &prose, &claimed) else { continue };
        let is_same = |b: &Block| b.bbox.iter().zip(&bbox).all(|(x, y)| (x - y).abs() <= 0.5);
        if blocks.iter().any(is_same) {
            continue;
        }
        let mut block = Block::image(bbox, labels::content(&members, source.size));
        block.by_caption = true;
        block.is_numeric_grid = labels::is_numeric_grid(&members);
        block.retain(&members);
        claimed.extend(members.iter().map(|l| l.source));
        blocks.push(block);
    }
    (blocks, claimed)
}

fn side_caption(lines: &[&Line]) -> Block {
    let bbox = geom::hull(lines.iter().map(|l| &l.bbox)).expect("there are lines");
    let text = lines.iter().map(|l| pyext::strip(&l.text)).collect::<Vec<_>>().join(" ");
    let mut block = Block::new(Kind::Caption, bbox, 0, text);
    block.heights = lines.iter().map(|l| lanes::scale(l, &l.bbox)).collect();
    for font in lines.iter().filter_map(|l| l.font.as_ref()) {
        if !block.fonts.contains(font) {
            block.fonts.push(font.clone());
        }
    }
    block.retain(lines);
    block
}

struct Finder<'a> {
    source: &'a Source,
    lines: Vec<&'a Line>,
    captions: &'a BTreeSet<i64>,
    starts: Vec<Id>,
    tables: &'a [BBox],
    code: &'a [BBox],
    /// Images and visible paths.
    marks: Vec<BBox>,
    em: f64,
}

impl<'a> Finder<'a> {
    fn is_start(&self, line: &Line) -> bool {
        self.starts.iter().any(|i| std::ptr::eq(&self.source.lines[*i], line))
    }

    /// The end of what stands above a caption and cannot be in its figure.
    fn floor(&self, id: Id, caption: &BBox, left: f64, right: f64) -> f64 {
        let em = self.em;
        let [width, height] = self.source.size;
        let is_prose = |l: &Line| {
            let is_long = re!(r"[A-Za-z]{3,}").count(&l.text) >= 6 || re!(r"[\u3400-\u9fff]").count(&l.text) >= 10;
            let on_panel = |p: &pdfdoc::paths::PathInfo| {
                let area = geom::area(&p.bbox);
                p.filled
                    && p.segments >= 4
                    && geom::area(&l.bbox) < area
                    && area < 0.4 * width * height
                    && geom::share_in(&l.bbox, &p.bbox) >= 0.95
            };
            is_long
                && geom::width(&l.bbox) > 0.25 * (right - left)
                && !self.captions.contains(&l.source)
                && !self.source.form_boxes.iter().any(|f| geom::share_in(&l.bbox, f) >= 0.9)
                && !self.source.paths.iter().any(on_panel)
        };
        let is_barrier = |l: &&&Line| {
            l.is_upright()
                && !std::ptr::eq(**l, &self.source.lines[id])
                && l.bbox[3] <= caption[1] - 0.3 * em
                && (left..=right).contains(&geom::center_x(&l.bbox))
                && (self.is_start(l) || is_prose(l))
        };
        let above = self.lines.iter().filter(is_barrier).map(|l| l.bbox[3]);
        let floor = geom::largest(above).unwrap_or(0.06 * height);
        let floor = floor.max(heading_end(self.source, &self.lines, caption, em));
        let blocks = self.tables.iter().chain(self.code);
        let above = blocks.filter(|b| b[3] <= caption[1] && b[2] > left && b[0] < right).map(|b| b[3]);
        above.fold(floor, f64::max)
    }

    /// The caption with what stands right beside it.
    fn whole_caption(&self, id: Id) -> BBox {
        let own = &self.source.lines[id];
        let b = own.bbox;
        let is_companion = |l: &&&Line| {
            l.is_upright()
                && !std::ptr::eq(**l, own)
                && !self.is_start(l)
                && geom::overlap_y(&b, &l.bbox) >= 0.5
                && (l.bbox[0] - b[2]).abs().min((b[0] - l.bbox[2]).abs()) <= self.em
        };
        geom::hull(self.lines.iter().filter(is_companion).map(|l| &l.bbox).chain([&b])).expect("not empty")
    }

    fn figure(
        &self,
        id: Id,
        layout: &Layout,
        prose: &BTreeSet<i64>,
        claimed: &BTreeSet<i64>,
    ) -> Option<(BBox, Vec<&'a Line>)> {
        let (em, source) = (self.em, self.source);
        let caption = self.whole_caption(id);
        let (mut left, mut right) = layout.corridor(&caption)?;
        for peer in self.starts.iter().filter(|i| **i != id).map(|i| &source.lines[*i].bbox) {
            if (geom::center_y(peer) - geom::center_y(&caption)).abs() > 1.5 * em {
                continue;
            }
            if peer[2] <= caption[0] - 0.5 * em {
                left = left.max((peer[2] + caption[0]) / 2.0);
            } else if peer[0] >= caption[2] + 0.5 * em {
                right = right.min((caption[2] + peer[0]) / 2.0);
            }
        }
        let mut floor = self.floor(id, &caption, left, right);
        let is_candidate = |b: &&BBox| {
            b[1] >= floor - 0.3 * em
                && b[3] <= caption[1] + 0.2 * em
                && (left..=right).contains(&geom::center_x(b))
                && b[0] >= left - em
                && b[2] <= right + em
                && !self.tables.iter().chain(self.code).any(|t| geom::share_in(b, t) >= 0.25)
        };
        let mut marks: Vec<BBox> = self.marks.iter().filter(is_candidate).copied().collect();
        let bottom = geom::largest(marks.iter().map(|b| b[3]))?;
        if caption[1] - bottom > 8.0 * em {
            return None;
        }
        let end = formula_end(&marks, &self.lines, right - left, em, floor);
        if end > floor {
            marks.retain(|b| b[1] >= end);
        }
        floor = end;
        let mut bbox = geom::hull(&marks)?;
        let has_core =
            |image: &BBox| geom::share_in(image, &bbox) >= 0.95 && geom::area(image) >= 0.85 * geom::area(&bbox);
        let is_photo = source.images.iter().any(has_core);
        if self.code.iter().any(|c| geom::share_of_smaller(&bbox, c) >= 0.8)
            || geom::width(&bbox) < 4.0 * em
            || geom::height(&bbox) < 3.0 * em
            || marks.len() < 4 && !source.images.iter().any(|i| geom::share_in(i, &bbox) >= 0.95)
        {
            return None;
        }
        let in_code = |l: &Line| self.code.iter().any(|c| geom::share_in(&l.bbox, c) >= 0.8);
        let is_free = |l: &&&Line| {
            !claimed.contains(&l.source)
                && !(is_photo && prose.contains(&l.source))
                && !in_code(l)
                && !self.captions.contains(&l.source)
                && (l.kind.is_none() || matches!(l.angle, 90 | 270))
                && l.bbox[1] >= floor
                && l.bbox[3] <= caption[1]
                && (left..=right).contains(&geom::center_x(&l.bbox))
        };
        let free: Vec<&&Line> = self.lines.iter().filter(is_free).collect();
        let mut members: Vec<&'a Line> = Vec::new();
        for _ in 0..2 {
            members = free.iter().map(|l| **l).filter(|l| self.is_member(l, &bbox)).collect();
            let inks: Vec<BBox> = members.iter().map(|l| l.ink_or_box()).collect();
            bbox = geom::hull(inks.iter().chain([&bbox])).expect("not empty");
        }
        Some((bbox, members))
    }

    /// Whether a line in the corridor belongs to a figure of this size.
    fn is_member(&self, line: &Line, bbox: &BBox) -> bool {
        let inside = geom::share_in(&line.bbox, bbox);
        let in_form = |f: &BBox| geom::share_in(&line.bbox, f) >= 0.95 && geom::share_in(f, bbox) >= 0.75;
        let text = pyext::rstrip(&line.text);
        let is_sentence = || {
            text.ends_with(['。', '！', '？'])
                || re!(r"[.!?]$").is_match(text) && re!(r"[A-Za-z]{2,}").count(&line.text) >= 2
        };
        geom::distance(&line.ink_or_box(), bbox) <= 4.0 * self.em
            && forms::allows(self.source, line, bbox)
            && (pyext::split_ws(&line.text).count() < 8 || inside >= 0.9 || self.source.form_boxes.iter().any(in_form))
            && !(inside < 0.5 && is_sentence())
    }
}

/// Finds the figures above captions if the page has any, but not where tables
/// or code are.
pub fn supported(source: &mut Source) -> (Vec<Block>, BTreeSet<i64>) {
    let lines = source.lines();
    let captions: BTreeSet<i64> =
        lines.iter().filter(|l| crate::captions::is_caption(&l.text)).map(|l| l.source).collect();
    let is_figure = |l: &&Line| captions.contains(&l.source) && re!(r"(?i)^\s*(?:figure|fig\.)").is_match(&l.text);
    if !lines.iter().any(is_figure) {
        return Default::default();
    }
    let labels: Vec<&Line> =
        lines.iter().copied().filter(|l| re!(r"(?i)^\s*(?:table|tab\.?|表)\s*\d").is_match(&l.text)).collect();
    let mut tables = Vec::new();
    let mut seen: Option<Vec<visual::VisualTable>> = None;
    for table in detect::detect(source, &[], &[]) {
        let bbox = table.core_or_box();
        let is_labelled = |l: &&Line| {
            let gap = (l.bbox[1] - bbox[3]).max(bbox[1] - l.bbox[3]);
            captions.contains(&l.source)
                && !table.lines.contains(&l.source)
                && (0.0..=1.5 * lanes::scale(l, &l.bbox)).contains(&gap)
                && geom::overlap_x(&l.bbox, &bbox) >= 0.8
        };
        if !labels.is_empty() && !table.annotations.is_empty() || detect::has_closed_grid(source, &table, false) {
            tables.push(bbox);
        } else if table.angle == 0 && labels.iter().any(is_labelled) {
            let seen = seen.get_or_insert_with(|| visual::find(&lines, &source.rules, &source.paths, source.size));
            if seen.iter().any(|t| geom::share_in(&bbox, &t.bbox).min(geom::share_in(&t.bbox, &bbox)) >= 0.9) {
                tables.push(bbox);
            }
        }
    }
    let keywords = re!(r"(?im)^\s*(?:\d+\s*[:.]?\s*)?(?:int|float|void|class|def|for|while|if|return|else)\b");
    let (panels, _) = code::on_panels(source, &[], &BTreeSet::new(), &[]);
    let (ruled, _) = code::between_rules(source, &[], &BTreeSet::new());
    let ruled = ruled.into_iter().filter(|b| keywords.count(&b.content) >= 2);
    let code: Vec<BBox> = panels.into_iter().chain(ruled).map(|b| b.bbox).collect();
    build(source, &captions, &tables, &code)
}

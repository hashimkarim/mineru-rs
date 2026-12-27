//! Titles that are known by the whole document: where files state the heights
//! of their text wrongly, and where they do not state weights.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pyext::re;

use super::profile::{Body, Styles};
use super::{
    Setting, angles, body_below, by_place, classify, hull_of, is_inside, is_open, is_title_or_open, physical_gaps,
    sort_rows,
};
use crate::geom::{self, BBox};
use crate::lanes;
use crate::layout::Layout;
use crate::model::{Id, Item, Kind, Line, Signature};
use crate::page::Page;

/// A line on a page.
type Place = (usize, i64);

/// A line that stands apart in its column.
struct Candidate<'a> {
    id: Id,
    is_regular: bool,
    family: Option<(&'a str, i32)>,
}

/// The lines on a page that stand like titles, found by the sizes of their
/// fonts.
fn standing(page: &Page, index: usize, body: &Body) -> BTreeSet<i64> {
    let lines = &page.lines;
    let em = body.height.max(0.1);
    let containers = page.containers();
    let (mut strong, mut starts): (Vec<Candidate>, Vec<Candidate>) = (Vec::new(), Vec::new());
    for angle in angles(lines, &page.ids, |l| l.kind.is_none()) {
        let own = page.ids.iter().filter(|id| lines[**id].angle == angle && lines[**id].kind.is_none());
        let mut items: Vec<Item> =
            own.map(|id| (*id, geom::upright(&lines[*id].source_bbox, page.size, angle))).collect();
        sort_rows(lines, &mut items);
        if items.len() < 4 {
            continue;
        }
        let [page_width, page_height] = geom::upright_size(page.size, angle);
        let height = geom::median(items.iter().map(|(id, b)| lanes::font_scale(&lines[*id], b)));
        let lanes = lanes::infer(lines, &items, page_width, height, true);
        let gaps = physical_gaps(lines, &items);
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, page.size, angle)).collect();
        // The left edges and heights of titles that are found already.
        let mut anchors: Vec<(f64, f64)> = Vec::new();
        for (id, b) in &items {
            let line = &lines[*id];
            let (x, y) = (geom::center_x(b), geom::center_y(b));
            if page.keeps_roles && line.cannot_be_title || index == 0 && y < 0.64 * page_height {
                continue;
            }
            let related = lanes.iter().filter(|lane| {
                !lane.is_span && lane.items.len() >= 3 && (lane.left - em..=lane.right + em).contains(&x)
            });
            let mut best: Option<&lanes::Lane> = None;
            for lane in related {
                let key = |lane: &lanes::Lane| (lane.items.len(), lane.right - lane.left);
                if best.is_none_or(|known| key(lane) > key(known)) {
                    best = Some(lane);
                }
            }
            let Some(lane) = best else { continue };
            let share = geom::width(b) / lane.width();
            let offset = (b[0] - lane.left) / em;
            let is_regular = body.has_font(line);
            if !(0.75..=1.35).contains(&(lanes::font_scale(line, b) / em))
                || share > 0.8
                || offset > 0.75
                || offset < if is_regular { -0.75 } else { -3.0 }
                || is_inside(b, &boxes)
            {
                continue;
            }
            let is_text = |(other, c): &Item| {
                other != id
                    && b[1] < c[1]
                    && c[1] - b[3] <= 3.0 * em
                    && lane.left - em <= c[0]
                    && c[0] <= lane.left + 3.5 * em
                    && geom::width(c) >= 0.4 * lane.width()
            };
            if !items.iter().any(is_text) {
                continue;
            }
            let (above, below) = gaps.get(&line.source).copied().unwrap_or_default();
            let ratio = geom::height(b) / em;
            if is_regular && ratio < 1.3 && line.font_coverage < 0.75 {
                continue;
            }
            let is_apart = above.zip(below).is_some_and(|(above, below)| {
                let is_usual = above >= 0.65 * em && below >= 0.35 * em && (!is_regular || below <= 1.5 * em);
                let is_wide = || {
                    above >= 0.5 * em
                        && below >= 0.45 * em
                        && below <= 0.7 * em
                        && share >= 0.75
                        && line.font_coverage <= 0.7
                        && ratio >= 1.8
                        && !anchors
                            .iter()
                            .any(|(left, top)| (left - lane.left).abs() <= em && 0.0 < y - top && y - top <= 12.0 * em)
                };
                let is_short = above >= 0.65 * em
                    && below >= 0.15 * em
                    && share <= 0.45
                    && line.font_coverage >= 0.75
                    && ratio <= 1.3;
                is_usual || is_wide() || is_short
            });
            let family = line.font.as_ref().map(|f| (&*f.family, f.flags));
            let candidate = Candidate { id: *id, is_regular, family };
            if is_apart || above.is_none() && below.is_some_and(|gap| gap >= 0.6 * em) && !is_regular {
                strong.push(candidate);
                anchors.push((lane.left, y));
            } else if above.is_none()
                && b[1] <= 0.18 * page_height
                && share <= 0.6
                && (line.font_coverage >= 0.75 || !is_regular && line.font_coverage >= 0.5)
            {
                starts.push(candidate);
            }
        }
    }
    let is_known =
        |c: &&Candidate| !c.is_regular || c.family.is_some() && strong.iter().any(|other| other.family == c.family);
    let known = starts.iter().filter(is_known);
    strong.iter().chain(known).map(|c| lines[c.id].source).collect()
}

/// The lines on a page that are titles by the heights that the file states.
fn stated(page: &Page, index: usize, body: &Body, styles: Option<&Styles>) -> BTreeSet<i64> {
    let mut lines = page.lines.clone();
    for id in &page.ids {
        let line = &mut lines[*id];
        line.is_scale_repaired = false;
        line.is_structural_title = false;
        line.read_markers();
    }
    let captioned: Vec<BBox> =
        page.blocks.iter().filter(|b| matches!(b.kind, Kind::Image | Kind::Code)).map(|b| b.bbox).collect();
    let containers = page.containers();
    let setting = Setting {
        containers: &containers,
        captioned: &captioned,
        body: Some(body),
        styles,
        ..Setting::new(page.size, index)
    };
    classify(&mut lines, &page.ids, &setting);
    page.ids.iter().map(|id| &lines[*id]).filter(|l| l.is(Kind::ParagraphTitle)).map(|l| l.source).collect()
}

/// The look of a line by the size of its font, in quarters of a point.
fn look(line: &Line) -> Option<(String, i32, i64, i32)> {
    let font = line.font.as_ref().filter(|f| line.em > 0.0 && !f.family.is_empty())?;
    Some((font.family.clone(), font.flags, pyext::round0(line.em * 4.0) as i64, line.angle))
}

/// Finds titles in documents whose stated heights had to be repaired. `legacy`
/// is the text by its stated heights.
pub fn classify_structural(pages: &mut [Page], body: Option<&Body>, legacy: Option<&Body>, styles: Option<&Styles>) {
    let Some(body) = body.filter(|body| body.has_repairs) else { return };
    let mut standing_lines: BTreeSet<Place> = BTreeSet::new();
    let mut stated_lines: BTreeSet<Place> = BTreeSet::new();
    let legacy = legacy.map(|legacy| Body { has_repairs: false, ..legacy.clone() });
    for (i, page) in pages.iter_mut().enumerate() {
        // Every line is measured by its font.
        let known: Vec<bool> = page.ids.iter().map(|id| page.lines[*id].is_scale_repaired).collect();
        for id in &page.ids {
            page.lines[*id].is_scale_repaired = true;
        }
        standing_lines.extend(standing(page, i, body).into_iter().map(|source| (i, source)));
        // A line that was one before stays one.
        for (id, known) in page.ids.iter().zip(known) {
            page.lines[*id].is_scale_repaired = known;
        }
        if let Some(legacy) = &legacy {
            stated_lines.extend(stated(page, i, legacy, styles).into_iter().map(|source| (i, source)));
        }
    }
    let em = body.height.max(0.1);
    let mut looks: HashMap<_, Vec<usize>> = HashMap::new();
    for (i, page) in pages.iter_mut().enumerate() {
        for id in &page.ids {
            let line = &mut page.lines[*id];
            let place = (i, line.source);
            if !standing_lines.contains(&place) {
                continue;
            }
            let ratio = geom::height(&geom::upright(&line.source_bbox, page.size, line.angle)) / em;
            let is_stated = stated_lines.contains(&place);
            if is_stated || ratio >= 1.8 || !body.has_font(line) {
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
                if !is_stated
                    && ratio >= 1.8
                    && let Some(look) = look(line)
                {
                    looks.entry(look).or_default().push(i);
                }
            }
        }
    }
    looks.retain(|_, pages| {
        let mut counts: BTreeMap<usize, usize> = BTreeMap::new();
        for page in pages {
            *counts.entry(*page).or_default() += 1;
        }
        counts.len() >= 2 || counts.values().any(|count| *count >= 3)
    });
    if looks.is_empty() {
        return;
    }
    for page in pages {
        page.has_font_scale = true;
        for id in &page.ids {
            let line = &mut page.lines[*id];
            if look(line).is_some_and(|look| looks.contains_key(&look)) {
                line.is_scale_repaired = true;
            }
        }
    }
}

/// Finds titles of unknown weight by a font that comes back above text and
/// has no paragraphs of its own.
pub fn classify_recurrent(pages: &mut [Page]) {
    let mut groups: HashMap<Signature, Vec<(usize, Vec<Id>)>> = HashMap::new();
    let mut texts: BTreeSet<Signature> = BTreeSet::new();
    for (index, page) in pages.iter().enumerate().skip(1) {
        let (lines, [_, height]) = (&page.lines, page.size);
        let containers: Vec<BBox> = page.blocks.iter().map(|b| b.bbox).collect();
        let layout = Layout::new(lines, &page.ids, page.size, 0, &containers);
        for lane in &layout.lanes {
            let Some((left, right)) = layout.corridor(&[lane.left, 0.0, lane.right, 1.0]) else { continue };
            let is_row = |id: &Id| {
                let line = &lines[*id];
                let x = geom::center_x(&line.bbox);
                line.is_upright()
                    && left <= x
                    && x < right
                    && line.bbox[1] >= 0.06 * height
                    && line.bbox[3] <= 0.93 * height
                    && is_title_or_open(line)
                    && !is_inside(&line.bbox, &containers)
            };
            let rows = by_place(lines, &page.ids.iter().copied().filter(is_row).collect::<Vec<_>>());
            if rows.len() < 4 {
                continue;
            }
            let row = |i: usize| &lines[rows[i]];
            let em = geom::median((0..rows.len()).map(|i| lanes::scale(row(i), &row(i).bbox)));
            let mut start = 0;
            while start < rows.len() {
                let first = row(start);
                let mut end = start + 1;
                while end < rows.len() {
                    let (line, gap) = (row(end), row(end).bbox[1] - row(end - 1).bbox[3]);
                    let is_aligned = (line.bbox[0] - first.bbox[0]).abs() <= 0.5 * em
                        || (geom::center_x(&line.bbox) - geom::center_x(&first.bbox)).abs() <= 0.5 * em;
                    if line.font != first.font || !is_aligned || !(-0.25 * em..=0.8 * em).contains(&gap) {
                        break;
                    }
                    end += 1;
                }
                let group = &rows[start..end];
                let above = start.checked_sub(1).map(|i| row(i).bbox[3]);
                start = end;
                let Some(font) = &first.font else { continue };
                if group.len() >= 4 {
                    texts.insert(font.clone());
                }
                let members = lines.view(group);
                let words: usize = members.iter().map(|l| super::words(&l.text)).sum();
                let word = pyext::strip(&first.text);
                let is_word = words == 1 && pyext::all(word, pyext::is_alpha) && (5..=25).contains(&pyext::len(word));
                if group.len() > 3
                    || end >= rows.len()
                    || !((2..=30).contains(&words) || is_word)
                    || members.iter().any(|l| l.weight.is_some() || l.font_coverage < 0.75 || l.ends_paragraph)
                {
                    continue;
                }
                let next = row(end);
                let whole = hull_of(&members);
                let is_centered = || {
                    body_below(lines, &rows, end, em)
                        .is_some_and(|text| (geom::center_x(&whole) - geom::center_x(&text)).abs() <= 0.5 * em)
                };
                let gap = next.bbox[1] - members[members.len() - 1].bbox[3];
                let from_center = (geom::center_x(&first.bbox) - (lane.left + lane.right) / 2.0).abs();
                if next.font != first.font
                    && geom::width(&next.bbox) >= 0.25 * (right - left)
                    && re!(r"[A-Za-z]{2,}").count(&next.text) >= 4
                    && ((next.bbox[0] - first.bbox[0]).abs() <= em || from_center <= em || is_centered())
                    && (-0.1 * em..=1.5 * em).contains(&gap)
                    && above.is_none_or(|above| first.bbox[1] - above >= 0.3 * em)
                {
                    groups.entry(font.clone()).or_default().push((index, group.to_vec()));
                }
            }
        }
    }
    for (font, groups) in groups {
        let count = groups.iter().map(|(page, _)| page).collect::<BTreeSet<_>>().len();
        if texts.contains(&font) || groups.len() < 3 || count < 2 {
            continue;
        }
        for (page, ids) in groups {
            for id in ids {
                let line = &mut pages[page].lines[id];
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
            }
        }
    }
}

/// Finds titles that are smaller than the text but bolder.
pub fn classify_compact(page: &mut Page, index: usize) {
    if index == 0 {
        return;
    }
    let (ids, height) = (&page.ids, page.size[1]);
    let containers: Vec<BBox> = page.blocks.iter().map(|b| b.bbox).collect();
    let columns: Vec<(f64, f64)> = {
        let layout = Layout::new(&page.lines, ids, page.size, 0, &containers);
        layout.lanes.iter().filter_map(|lane| layout.corridor(&[lane.left, 0.0, lane.right, 1.0])).collect()
    };
    let lines = &mut page.lines;
    for (left, right) in columns {
        let is_row = |id: &Id| {
            let x = geom::center_x(&lines[*id].bbox);
            lines[*id].is_upright() && left <= x && x < right
        };
        let rows = by_place(lines, &ids.iter().copied().filter(is_row).collect::<Vec<_>>());
        for i in 0..rows.len() {
            let is_free = |l: &Line| is_open(l) && l.paragraph.is_none() && !l.ends_paragraph;
            let first = &lines[rows[i]];
            let Some(weight) = first.weight.filter(|_| is_free(first)) else { continue };
            if first.font_coverage < 0.9 || first.starts_caption {
                continue;
            }
            let scale = lanes::scale(first, &first.bbox);
            let mut end = i + 1;
            while end < rows.len() && end - i < 3 {
                let (line, above) = (&lines[rows[end]], &lines[rows[end - 1]]);
                if !is_free(line)
                    || line.font != first.font
                    || (line.bbox[0] - first.bbox[0]).abs() > 0.5 * scale
                    || !(-0.1 * scale..=0.8 * scale).contains(&(line.bbox[1] - above.bbox[3]))
                {
                    break;
                }
                end += 1;
            }
            let Some(next) = rows.get(end) else { continue };
            let text = &lines[*next];
            let em = lanes::scale(text, &text.bbox);
            let Some(bounds) = body_below(lines, &rows, end, em) else { continue };
            let Some(usual) = text.weight.filter(|_| text.font_coverage >= 0.9) else { continue };
            let band = hull_of(&lines.view(&rows[i..end]));
            let is_text = |l: &&Line| !matches!(l.kind, Some(Kind::Header | Kind::Footer | Kind::PageNumber));
            let above = rows[..i].iter().map(|id| &lines[*id]).rfind(is_text);
            let is_top = || {
                let is_same = |l: &&Line| {
                    l.is_upright()
                        && l.kind.is_none()
                        && l.paragraph.is_none()
                        && l.font == text.font
                        && (0.9..=1.1).contains(&(lanes::scale(l, &l.bbox) / em))
                        && geom::width(&l.bbox) >= 0.6 * geom::width(&bounds)
                };
                let tops = ids.iter().map(|id| &lines[*id]).filter(is_same).map(|l| l.bbox[1]);
                geom::smallest(tops).is_some_and(|top| (-3.5 * em..=0.5 * em).contains(&(band[1] - top)))
            };
            if !(0.65..=0.85).contains(&(scale / em))
                || weight < (usual + 100.0).max(1.15 * usual)
                || band[2] > bounds[2] + 0.5 * em
                || !(-0.5 * em..=1.5 * em).contains(&(band[0] - bounds[0]))
                || !above.map_or_else(is_top, |l| (0.65 * em..=2.5 * em).contains(&(band[1] - l.bbox[3])))
                || !(0.35 * em..=2.5 * em).contains(&(text.bbox[1] - band[3]))
                || !(0.07 * height < band[1] && band[1] < band[3] && band[3] < 0.93 * height)
                || is_inside(&band, &containers)
                || super::is_beside(&band, &containers, em)
            {
                continue;
            }
            let source = first.source;
            for id in &rows[i..end] {
                let line = &mut lines[*id];
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
                line.title_band = Some(source);
            }
        }
    }
}

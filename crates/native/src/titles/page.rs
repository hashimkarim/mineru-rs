//! The titles of one page: the document's title at the top of the first page,
//! then the titles of sections.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;
use unicode_normalization::UnicodeNormalization;

use super::lane::LaneTitles;
use super::profile::{Body, LaneBodies, LaneBody, Styles, is_bolder, weights_differ};
use super::{
    angles, is_beside, is_inside, is_open, is_title_or_open, physical_gaps, set_title, sort_rows, usual_height, words,
};
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{ITALIC, Id, Item, Kind, Line, Lines, Row};

/// The end of a sentence, with what may close it.
macro_rules! sentence_end {
    () => {
        r#"[.!?。！？][\]\)}）】》”’'"]*$"#
    };
}

/// What is known when the titles of a page are looked for.
#[derive(Clone, Copy)]
pub struct Setting<'a> {
    pub size: Size,
    /// The number of the page from 0.
    pub index: usize,
    pub containers: &'a [BBox],
    /// Figures and code, which may have captions.
    pub captioned: &'a [BBox],
    /// The sources of lines that are text for certain.
    pub prose: &'a BTreeSet<i64>,
    pub body: Option<&'a Body>,
    pub styles: Option<&'a Styles>,
}

impl Setting<'_> {
    pub fn new(size: Size, index: usize) -> Self {
        static NONE: BTreeSet<i64> = BTreeSet::new();
        Self { size, index, containers: &[], captioned: &[], prose: &NONE, body: None, styles: None }
    }
}

/// A title in a second language above the abstract.
fn classify_second_title(lines: &mut Lines, ids: &[Id], [width, height]: Size) {
    let has = |test: &pyext::re::Re| ids.iter().any(|id| test.is_match(&lines[*id].text));
    if !has(re!(r"(?i)^\s*(?:abstract|摘要)\s*[:：]")) || !has(re!(r"(?i)^\s*(?:key\s*words?|关键词)\s*[:：]")) {
        return;
    }
    let is_near = |id: &Id| {
        let line = &lines[*id];
        line.is_upright()
            && is_open(line)
            && (0.075 * height..=0.18 * height).contains(&line.bbox[1])
            && (geom::center_x(&line.bbox) - width / 2.0).abs() <= 0.04 * width
            && re!(r"[A-Za-z]{3,}").is_match(&line.text)
    };
    let mut rows: Vec<Id> = ids.iter().copied().filter(is_near).collect();
    rows.sort_by(|a, b| geom::order(lines[*a].bbox[1], lines[*b].bbox[1]));
    let is_wide = |id: &Id| geom::width(&lines[*id].bbox) >= 0.65 * width;
    if !(2..=4).contains(&rows.len()) || !rows.iter().any(is_wide) {
        return;
    }
    let last = &lines[rows[rows.len() - 1]];
    let (bottom, em) = (last.bbox[3], lanes::scale(last, &last.bbox));
    let is_author = |line: &&Line| {
        bottom < line.bbox[1]
            && line.bbox[1] < bottom + 6.0 * em
            && re!(r"\b[A-Z]{2,}\s+[A-Z][a-z]+").is_match(&line.text)
    };
    let authors = ids.iter().map(|id| &lines[*id]).filter(is_author);
    if geom::smallest(authors.map(|l| l.bbox[1])).is_none_or(|top| top - bottom < em) {
        return;
    }
    let band = rows.iter().map(|id| lines[*id].source).min();
    for id in rows {
        let line = &mut lines[id];
        line.kind = Some(Kind::DocTitle);
        line.title_band = band;
        line.is_structural_title = true;
    }
}

/// Where the authors work, above an abstract, is no title.
fn protect_affiliations(lines: &mut Lines, ids: &[Id], page_width: f64) {
    let texts: Vec<String> = ids.iter().map(|id| lines[*id].text.nfkc().collect()).collect();
    let is_abstract = re!(r"(?i)^\s*(?:abstract|摘要)\s*[:：]");
    let rows = || ids.iter().map(|id| &lines[*id]).zip(&texts);
    let abstracts: Vec<f64> = rows().filter(|(_, t)| is_abstract.is_match(t)).map(|(l, _)| l.bbox[1]).collect();
    let is_affiliation = |(line, text): (&Line, &String)| {
        let reach = line.bbox[3] + 12.0 * lanes::scale(line, &line.bbox);
        let is_under = |(peer, text): (&Line, &String)| {
            peer.bbox[3] < line.bbox[1]
                && line.bbox[1] - peer.bbox[3] <= 8.0 * lanes::scale(peer, &peer.bbox)
                && geom::width(&peer.bbox) >= 0.6 * page_width
                && re!(r"[A-Za-z]").count(text) >= 20
        };
        line.kind.is_none()
            && re!(r"^\s*\d{1,2}[A-Z][a-z]").is_match(text)
            && abstracts.iter().any(|top| line.bbox[3] < *top && *top <= reach)
            && rows().any(is_under)
    };
    let mut found: Vec<Id> = Vec::new();
    for (id, row) in ids.iter().zip(rows()) {
        if is_affiliation(row) {
            found.push(*id);
        }
    }
    for id in found {
        lines[id].kind = Some(Kind::Text);
        lines[id].cannot_be_title = true;
    }
}

/// The sources of the rows of captions that end with a short row.
pub fn caption_tails(lines: &Lines, ids: &[Id], visuals: &[BBox]) -> BTreeSet<i64> {
    let mut protected = BTreeSet::new();
    if visuals.is_empty() {
        return protected;
    }
    let mut rows: BTreeMap<i64, Vec<&Line>> = BTreeMap::new();
    for line in ids.iter().map(|id| &lines[*id]).filter(|l| l.is_upright()) {
        if let Some(row) = line.row {
            rows.entry(row).or_default().push(line);
        }
    }
    for lead in ids.iter().map(|id| &lines[*id]).filter(|l| l.starts_caption && l.is_upright()) {
        let (Some(row), Some(mut baseline)) = (lead.row, lead.baseline) else { continue };
        if !re!(r"(?i)^(?:fig(?:ure)?\.?|table)\s*\d").is_match(&lead.text)
            || lead.typographic_scale.is_none_or(|s| s == 0.0)
        {
            continue;
        }
        let first = &rows[&row];
        let whole = super::hull_of(first);
        let em = geom::height(&whole);
        if em <= 0.0 {
            continue;
        }
        let is_beside =
            |v: &BBox| (0.0..=2.0 * em).contains(&(whole[0] - v[2])) && v[1] - em <= whole[1] && whole[1] < v[3];
        let is_below = |v: &BBox| {
            (-0.25 * em..=2.0 * em).contains(&(whole[1] - v[3]))
                && (geom::center_x(&whole) - geom::center_x(v)).abs() <= em
        };
        let below = visuals.iter().any(is_below);
        if !below && !visuals.iter().any(is_beside) {
            continue;
        }
        let mut group: Vec<i64> = first.iter().map(|l| l.source).collect();
        let Some(mut previous) = geom::first_max(first.iter().copied(), |l| l.bbox[2]) else { continue };
        for next in row + 1.. {
            let Some([tail]) = rows.get(&next).map(|r| &r[..]) else { break };
            let text = pyext::strip(&tail.text);
            let Some(own) = tail.baseline else { break };
            if tail.starts_caption
                || tail.is_structural_title
                || tail.is_section_title
                || tail.kind.is_some()
                || tail.typographic_scale != lead.typographic_scale
                || !(0.6 * em..=1.65 * em).contains(&(own - baseline))
                || re!(r"[.!?:;]\s*$").is_match(&previous.text)
                || !(text.chars().next().is_some_and(pyext::is_lower) || re!(r"^\d+[.]\Z").is_match(text))
                || (tail.bbox[0] - whole[0]).abs() > 0.55 * em
                    && !(below && (geom::center_x(&tail.bbox) - geom::center_x(&whole)).abs() <= em)
            {
                break;
            }
            group.push(tail.source);
            if pyext::len(text) <= 70
                && geom::width(&tail.bbox) < 0.75 * geom::width(&whole)
                && text.ends_with(['.', '!', '?'])
            {
                protected.extend(group);
                break;
            }
            (previous, baseline) = (tail, own);
        }
    }
    protected
}

/// Finds the titles among the lines that have no role yet.
pub fn classify(lines: &mut Lines, ids: &[Id], setting: &Setting) {
    if setting.index > 0 {
        classify_second_title(lines, ids, setting.size);
        protect_affiliations(lines, ids, setting.size[0]);
    }
    for angle in angles(lines, ids, is_open) {
        let is_own = |l: &Line| l.angle == angle && (l.kind.is_none() || l.is_section_title) && !l.cannot_be_title;
        let own: Vec<Id> = ids.iter().copied().filter(|id| is_own(&lines[*id])).collect();
        let items = lines.items(&own, setting.size);
        if !items.is_empty() {
            Side::new(lines, items, angle, setting).classify(ids);
        }
    }
    for id in ids {
        let line = &mut lines[*id];
        if setting.prose.contains(&line.source) && matches!(line.kind, Some(Kind::ParagraphTitle | Kind::DocTitle)) {
            line.kind = None;
        }
    }
}

/// The lines of one direction, all boxes turned upright.
struct Side<'a> {
    lines: &'a mut Lines,
    items: Vec<Item>,
    setting: &'a Setting<'a>,
    angle: i32,
    width: f64,
    height: f64,
    em: f64,
    containers: Vec<BBox>,
}

impl<'a> Side<'a> {
    fn new(lines: &'a mut Lines, items: Vec<Item>, angle: i32, setting: &'a Setting<'a>) -> Self {
        let [width, height] = geom::upright_size(setting.size, angle);
        let em = usual_height(lines, &items);
        let containers = setting.containers.iter().map(|b| geom::upright(b, setting.size, angle)).collect();
        Self { lines, items, setting, angle, width, height, em, containers }
    }

    fn row(&self, item: &Item) -> Row<'_> {
        self.lines.row(item)
    }

    fn scale(&self, item: &Item) -> f64 {
        lanes::row_scale(self.row(item))
    }

    fn is_open(&self, item: &Item) -> bool {
        self.lines[item.0].kind.is_none()
    }

    fn classify(mut self, ids: &[Id]) {
        let setting = self.setting;
        let mut lanes = lanes::infer(self.lines, &self.items, self.width, self.em, true);
        for lane in &mut lanes {
            sort_rows(self.lines, &mut lane.items);
        }
        let gaps = physical_gaps(self.lines, &self.items);
        let mut suppressed = self.grid_heads(&lanes);
        suppressed.extend(self.rows_beside_containers());
        suppressed.extend(setting.prose);
        for item in &self.items {
            let line = &mut self.lines[item.0];
            line.cannot_be_title |= setting.prose.contains(&line.source);
        }
        let mut bottom = None;
        if setting.index == 0 {
            bottom = self.document_title(&mut lanes);
            bottom = self.widen_document_title(bottom);
            bottom = self.more_document_titles(bottom);
        }
        let keeps_front = self.title_is_small(&mut lanes);
        self.classify_centered(&lanes, bottom);
        self.classify_slanted(&lanes, bottom);
        for lane in &mut lanes {
            let body = LaneBody::of(self.lines, lane);
            let titles = LaneTitles {
                lines: self.lines,
                lane,
                body: &body,
                setting,
                size: [self.width, self.height],
                containers: &self.containers,
                title_bottom: bottom,
                keeps_front,
                gaps: &gaps,
                suppressed: &suppressed,
            };
            titles.classify();
        }
        self.widen_titles();
        self.demote_hanging(&lanes);
        self.demote_ends_of_text(&lanes);
        self.demote_captions();
        let angle = self.angle;
        let open = |lines: &Lines| -> Vec<Item> {
            let is_own = |l: &Line| l.angle == angle && is_title_or_open(l) && !l.cannot_be_title;
            let own: Vec<Id> = ids.iter().copied().filter(|id| is_own(&lines[*id])).collect();
            lines.items(&own, setting.size)
        };
        let peers = open(self.lines);
        self.demote_ends_of_sentences(&peers);
        if setting.body.is_some_and(|body| body.has_repairs) {
            for item in &self.items {
                let line = &mut self.lines[item.0];
                if line.is(Kind::ParagraphTitle) && !line.is_structural_title {
                    line.kind = None;
                }
            }
        }
        let peers = open(self.lines);
        self.restore_parallel_labels(&peers);
    }

    /// Small labels above the columns of a page, of which one is a title.
    fn restore_parallel_labels(&mut self, peers: &[Item]) {
        let is_label = |item: &&Item| {
            let (line, b) = self.row(item);
            let em = lanes::scale(line, &b);
            let text = pyext::strip(&line.text);
            if line.ends_paragraph
                || line.starts_caption
                || line.font.is_none()
                || !(1..=6).contains(&words(&line.text))
                || re!(r"\d|[.!?：:;,]$").is_match(text)
                || geom::width(&b) > 9.0 * em
                || is_inside(&b, &self.containers)
            {
                return false;
            }
            let follows = |other: &&Item| {
                let (o, c) = self.row(other);
                other.0 != item.0
                    && o.kind.is_none()
                    && (c[0] - b[0]).abs() <= 0.25 * em
                    && (0.5 * em..=2.0 * em).contains(&(c[1] - b[3]))
                    && (1.2 * em..=1.6 * em).contains(&lanes::scale(o, &c))
                    && geom::width(&c) >= 1.3 * geom::width(&b)
                    && re!(r"[A-Za-z]{2,}|[\u3400-\u9fff]").count(&o.text) >= 2
            };
            peers.iter().filter(follows).count() == 1
        };
        let labels: Vec<Item> = peers.iter().filter(is_label).copied().collect();
        for item in &labels {
            let (line, b) = self.row(item);
            let em = lanes::scale(line, &b);
            let is_same_row = |other: &&Item| {
                let (o, c) = self.row(other);
                o.font == line.font
                    && (0.9 * em..=1.1 * em).contains(&lanes::scale(o, &c))
                    && crate::formulas::center_gap(&c, &b) <= 0.15 * em
            };
            let mut band: Vec<Item> = labels.iter().filter(is_same_row).copied().collect();
            band.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
            if band.len() < 3
                || !band.iter().any(|other| self.lines[other.0].is(Kind::ParagraphTitle))
                || band.windows(2).any(|pair| pair[1].1[0] - pair[0].1[2] < 4.0 * em)
            {
                continue;
            }
            for (id, _) in band {
                let source = self.lines[id].source;
                set_title(&mut self.lines[id], source);
            }
        }
    }

    /// The first rows of the cells of a table without rules.
    fn grid_heads(&self, lanes: &[Lane]) -> BTreeSet<i64> {
        let em = self.em;
        let mut heads: Vec<(usize, i64, f64)> = Vec::new();
        for (i, lane) in lanes.iter().enumerate().filter(|(_, lane)| !lane.is_span) {
            for pair in lane.items.windows(2) {
                let (first, second) = (self.row(&pair[0]), self.row(&pair[1]));
                let (own, next) = (geom::width(&first.1), geom::width(&second.1));
                if first.0.kind.is_none()
                    && second.0.kind.is_none()
                    && own <= 0.35 * lane.width()
                    && next >= (0.6 * lane.width()).max(1.8 * own)
                    && (second.1[0] - first.1[0]).abs() <= 0.75 * em
                    && (-0.25 * em..=0.75 * em).contains(&lanes::row_gap(first, second))
                {
                    heads.push((i, first.0.source, geom::center_y(&first.1)));
                }
            }
        }
        heads.sort_by(|a, b| geom::order(a.2, b.2));
        let mut bands: Vec<Vec<(usize, i64, f64)>> = Vec::new();
        for head in heads {
            let is_near = |band: &&mut Vec<(usize, i64, f64)>| {
                (head.2 - geom::median(band.iter().map(|h| h.2))).abs() <= 0.5 * em
            };
            match bands.iter_mut().find(is_near) {
                Some(band) => band.push(head),
                None => bands.push(vec![head]),
            }
        }
        bands.retain(|band| band.iter().any(|head| head.0 != band[0].0));
        if bands.len() < 2 {
            return BTreeSet::new();
        }
        bands.iter().flatten().map(|head| head.1).collect()
    }

    /// Rows of several lines close to a figure or a table.
    fn rows_beside_containers(&self) -> BTreeSet<i64> {
        let mut rows: BTreeMap<i64, Vec<&Item>> = BTreeMap::new();
        for item in &self.items {
            if let Some(row) = self.lines[item.0].row {
                rows.entry(row).or_default().push(item);
            }
        }
        let is_close = |members: &&Vec<&Item>| {
            let Some(whole) = geom::hull(members.iter().map(|item| &item.1)) else { return false };
            members.len() >= 2
                && self.containers.iter().any(|c| {
                    geom::overlap_x(&whole, c) >= 0.35
                        && (whole[1] - c[3]).max(c[1] - whole[3]).max(0.0) <= 1.5 * self.em
                })
        };
        rows.values().filter(is_close).flatten().map(|item| self.lines[item.0].source).collect()
    }

    /// Finds the document's title, and returns where it ends.
    fn document_title(&mut self, lanes: &mut [Lane]) -> Option<f64> {
        let bodies: Vec<f64> = lanes.iter_mut().map(|lane| LaneBody::of(self.lines, lane).height).collect();
        let body = match self.setting.body {
            Some(body) => body.height,
            None => {
                let columns: Vec<f64> =
                    lanes.iter().zip(&bodies).filter(|(lane, _)| !lane.is_span).map(|(_, h)| *h).collect();
                if columns.is_empty() {
                    geom::smallest(bodies.iter().copied()).unwrap_or(1.0)
                } else {
                    geom::median(columns)
                }
            }
        };
        let has_repairs = self.setting.body.is_some_and(|body| body.has_repairs);
        let mut best: Option<(f64, usize, Item)> = None;
        for (i, (lane, own)) in lanes.iter().zip(&bodies).enumerate() {
            let open: Vec<&Item> = lane.items.iter().filter(|item| self.is_open(item)).collect();
            for (n, item) in open.iter().enumerate() {
                let (line, b) = self.row(item);
                let height = lanes::scale(line, &b);
                let ratio = height / own.min(1.25 * body).max(0.1);
                let to_body = height / body.max(0.1);
                let share = geom::width(&b) / lane.width();
                let center = geom::center_x(&b);
                let is_centered = (center - (lane.left + lane.right) / 2.0).abs() <= 0.15 * lane.width();
                let on_page = (center - 0.5 * self.width).abs() <= 0.15 * self.width;
                let page_share = geom::width(&b) / self.width.max(0.1);
                let y = geom::center_y(&b);
                let is_across = lane.is_span && is_centered && share >= 0.65 && to_body >= 1.3;
                let is_alone = || {
                    let is_single = open.iter().all(|other| {
                        let (o, c) = self.row(other);
                        !(o.font == line.font && c[1] > b[1])
                            && (other.0 == item.0 || (c[1] - b[1]).abs() > 1.5 * height)
                    });
                    on_page && page_share >= 0.5 && to_body >= 1.12 && y < 0.25 * self.height && is_single
                };
                if y > 0.45 * self.height
                    || ratio < 1.4 && !is_across && !is_alone()
                    || share < 0.2
                    || !is_centered && ratio < 1.7
                    || !on_page && page_share < 0.45 && ratio < 1.8
                {
                    continue;
                }
                let top = (0.45 - y / self.height).max(0.0);
                let weight = if has_repairs { 4.0 } else { 1.0 };
                let score = ratio
                    + if is_centered { 0.75 } else { 0.0 }
                    + if on_page { 1.25 } else { 0.0 }
                    + if page_share >= 0.55 { 0.75 } else { 0.0 }
                    + weight * top
                    - 0.02 * n as f64;
                if best.is_none_or(|(known, ..)| score > known) {
                    best = Some((score, i, **item));
                }
            }
        }
        let (_, lane, anchor) = best?;
        let lane = &lanes[lane];
        let em = self.scale(&anchor);
        let at = lane.items.iter().position(|item| item.0 == anchor.0)?;
        self.lines[anchor.0].kind = Some(Kind::DocTitle);
        let mut bottom = anchor.1[3];
        let before: Vec<Item> = lane.items[..at].iter().rev().copied().collect();
        for rows in [&before[..], &lane.items[at + 1..]] {
            let mut previous = anchor.1;
            for item in rows {
                let ((line, b), first) = (self.row(item), &self.lines[anchor.0]);
                let height = lanes::scale(line, &b);
                let gap = (b[1] - previous[3]).max(previous[1] - b[3]).max(0.0);
                let is_centered = (geom::center_x(&b) - geom::center_x(&anchor.1)).abs() <= 0.18 * lane.width();
                if line.kind.is_some()
                    || b[1] > anchor.1[3] && line.font == first.font && height < 0.9 * em
                    || !(0.8..=1.25).contains(&(height / em))
                    || !may_be_one_title(first, line)
                    || gap > 1.1 * em
                    || !(is_centered || (b[0] - anchor.1[0]).abs() <= 0.75 * em)
                {
                    break;
                }
                self.lines[item.0].kind = Some(Kind::DocTitle);
                bottom = bottom.max(b[3]);
                previous = b;
            }
        }
        Some(bottom)
    }

    /// Adds rows to the document's title that are in other columns.
    fn widen_document_title(&mut self, bottom: Option<f64>) -> Option<f64> {
        let is_title = |item: &&Item| self.lines[item.0].is(Kind::DocTitle);
        let mut title: Vec<Item> = self.items.iter().filter(is_title).copied().collect();
        if title.is_empty() {
            return bottom;
        }
        loop {
            let whole = geom::hull(title.iter().map(|item| &item.1))?;
            let em = geom::median(title.iter().map(|item| self.scale(item)));
            let is_near = |item: &&Item| self.is_open(item) && geom::center_y(&item.1) <= 0.45 * self.height;
            let mut near: Vec<Item> = self.items.iter().filter(is_near).copied().collect();
            let distance = |b: &BBox| (b[1] - whole[3]).abs().min((whole[1] - b[3]).abs());
            near.sort_by(|a, b| geom::order(distance(&a.1), distance(&b.1)));
            let belongs = |item: &Item| {
                let (line, b) = self.row(item);
                let height = lanes::scale(line, &b);
                let members = || title.iter().map(|item| &self.lines[item.0]);
                let gap = (b[1] - whole[3]).max(whole[1] - b[3]).max(0.0);
                let (own, width) = (geom::width(&b), geom::width(&whole).max(0.1));
                let is_aligned = (b[0] - whole[0]).abs() <= 0.75 * em && own >= 0.25 * width;
                let is_centered =
                    (geom::center_x(&b) - geom::center_x(&whole)).abs() <= 0.18 * self.width && own >= 0.45 * width;
                !(b[1] > whole[3] && members().any(|l| l.font == line.font) && height < 0.9 * em)
                    && (0.8..=1.25).contains(&(height / em.max(0.1)))
                    && members().any(|l| may_be_one_title(l, line))
                    && gap <= 1.1 * em
                    && (is_aligned || is_centered)
            };
            let Some(next) = near.into_iter().find(belongs) else { break };
            self.lines[next.0].kind = Some(Kind::DocTitle);
            title.push(next);
        }
        geom::largest(title.iter().map(|item| item.1[3]))
    }

    /// Titles further down the first page, such as those of several articles.
    fn more_document_titles(&mut self, bottom: Option<f64>) -> Option<f64> {
        let (Some(first), Some(body)) = (bottom, self.setting.body.filter(|body| body.has_repairs)) else {
            return bottom;
        };
        let em = body.height.max(0.1);
        let mut sorted = self.items.clone();
        sort_rows(self.lines, &mut sorted);
        let titles = sorted.iter().filter(|item| self.lines[item.0].is(Kind::DocTitle));
        let mut bottoms: Vec<f64> = titles.map(|item| item.1[3]).collect();
        let middle = 0.5 * self.width;
        for (i, item) in sorted.iter().enumerate() {
            let (line, b) = self.row(item);
            let y = geom::center_y(&b);
            if line.kind.is_some()
                || !(first + 4.0 * em..=0.58 * self.height).contains(&y)
                || !(0.4..=0.8).contains(&(geom::width(&b) / self.width.max(0.1)))
                || (geom::center_x(&b) - middle).abs() > 0.08 * self.width
                || body.has_font(line)
            {
                continue;
            }
            let follows = |item: &&Item| self.is_open(item) && geom::center_y(&item.1) > y;
            let Some((_, next)) = sorted[i + 1..].iter().find(follows) else { continue };
            if (geom::center_x(next) - middle).abs() > 0.12 * self.width
                || geom::width(next) / self.width.max(0.1) > 0.45
                || (next[1] - b[3]).max(0.0) > 2.0 * em
            {
                continue;
            }
            self.lines[item.0].kind = Some(Kind::DocTitle);
            bottoms.push(b[3]);
        }
        geom::largest(bottoms).or(bottom)
    }

    /// Whether the document's title is hardly larger than the text.
    fn title_is_small(&self, lanes: &mut [Lane]) -> bool {
        let items = lanes.iter().flat_map(|lane| &lane.items);
        let titles: Vec<f64> =
            items.filter(|item| self.lines[item.0].is(Kind::DocTitle)).map(|item| self.scale(item)).collect();
        let columns = lanes.iter_mut().filter(|lane| !lane.is_span);
        let bodies: Vec<f64> = columns.map(|lane| LaneBody::of(self.lines, lane).height).collect();
        if titles.is_empty() || bodies.is_empty() {
            return false;
        }
        let body = self.setting.body.map_or_else(|| geom::median(bodies), |body| body.height);
        titles.iter().any(|height| (1.3..1.4).contains(&(height / body.max(0.1))))
    }

    /// The columns with at least so many lines that are wide enough.
    fn columns(&self, lanes: &[Lane], rows: usize, width: f64) -> LaneBodies {
        let is_column = |lane: &&Lane| !lane.is_span && lane.items.len() >= rows && lane.right - lane.left >= width;
        LaneBodies::new(lanes.iter().filter(is_column).cloned().collect())
    }

    fn is_in_middle(&self, b: &BBox) -> bool {
        (0.07 * self.height..=0.93 * self.height).contains(&geom::center_y(b))
    }

    /// The column around the box for which `key` is smallest.
    fn column_of(columns: &LaneBodies, b: &BBox, key: impl Fn(&Lane) -> f64) -> Option<usize> {
        let x = geom::center_x(b);
        let holds = |i: &usize| columns.lanes[*i].left <= x && x <= columns.lanes[*i].right;
        geom::first_min((0..columns.lanes.len()).filter(holds), |i| key(&columns.lanes[*i]))
    }

    /// Titles in the middle of a column between its rows of text.
    fn classify_centered(&mut self, lanes: &[Lane], bottom: Option<f64>) {
        let mut columns = self.columns(lanes, 5, 0.2 * self.width);
        for item in self.items.clone() {
            let b = item.1;
            if !is_open(&self.lines[item.0]) || !self.is_in_middle(&b) {
                continue;
            }
            let middle = |lane: &Lane| (geom::center_x(&b) - 0.5 * (lane.left + lane.right)).abs();
            let Some(at) = Self::column_of(&columns, &b, middle) else { continue };
            let body = columns.body(self.lines, at);
            let lane = &columns.lanes[at];
            let (line, em) = (&self.lines[item.0], body.height);
            let (width, height) = (lane.width(), lanes::scale(line, &b));
            let is_usual = |h: f64| (0.75..=1.3).contains(&(h / em.max(0.1)));
            if !(0.08 * width..=0.7 * width).contains(&geom::width(&b))
                || middle(lane) > 0.05 * width
                || !is_usual(height)
            {
                continue;
            }
            let is_regular = line.font_coverage >= 0.75 && lanes::share_family(line.font.as_ref(), body.font.as_ref());
            if self.setting.index == 0 && height < 0.9 * em && is_regular && !is_bolder(line.weight, body.weight)
                || bottom.is_some_and(|bottom| b[1] <= bottom + em)
                || is_inside(&b, &self.containers)
                || is_beside(&b, &self.containers, em)
            {
                continue;
            }
            let is_body = |other: &&Item| {
                other.0 != item.0
                    && self.is_open(other)
                    && geom::width(&other.1) >= 0.5 * width
                    && is_usual(self.scale(other))
            };
            let rows: Vec<&Item> = lane.items.iter().filter(is_body).collect();
            let y = |item: &Item| geom::center_y(&item.1);
            let above = rows.iter().copied().filter(|other| y(other) < y(&item));
            let Some(previous) = geom::first_max(above, |other| y(other)) else { continue };
            let mut below: Vec<&Item> = rows.iter().copied().filter(|other| y(other) > y(&item)).collect();
            below.sort_by(|a, b| geom::order(y(a), y(b)));
            let is_far = |pair: &[&Item]| lanes::row_gap(self.row(pair[0]), self.row(pair[1])) > body.gap + 0.75 * em;
            if below.len() < 3 || below[..3].windows(2).any(is_far) {
                continue;
            }
            let gaps = (b[1] - previous.1[3], below[0].1[1] - b[3]);
            if gaps.0 < 0.3 * em || gaps.1 < -0.1 * em || gaps.0.max(gaps.1) < body.gap + 0.2 * em {
                continue;
            }
            self.lines[item.0].kind = Some(Kind::ParagraphTitle);
            columns.change(item.0);
        }
    }

    /// Titles in a slanted font between the rows of a column.
    fn classify_slanted(&mut self, lanes: &[Lane], bottom: Option<f64>) {
        let mut columns = self.columns(lanes, 5, 0.2 * self.width);
        for item in self.items.clone() {
            let (line, b) = (&self.lines[item.0], item.1);
            let is_slanted = line.font.as_ref().is_some_and(|font| font.flags & ITALIC != 0);
            if line.kind.is_some()
                || !is_slanted
                || self.setting.body.is_some_and(|body| body.has_font(line))
                || !self.is_in_middle(&b)
            {
                continue;
            }
            let Some(at) = Self::column_of(&columns, &b, |lane| (b[0] - lane.left).abs()) else { continue };
            let body = columns.body(self.lines, at);
            let lane = &columns.lanes[at];
            let (em, width) = (body.height, lane.width());
            if body.font.is_none()
                || line.font == body.font
                || line.font_coverage < 0.75
                || geom::width(&b) > 0.9 * width
                || (b[0] - lane.left).abs() > 2.0 * em
                || !(0.8..=1.35).contains(&(lanes::scale(line, &b) / em.max(0.1)))
                || bottom.is_some_and(|bottom| b[1] <= bottom + 2.0 * em)
                || is_inside(&b, &self.containers)
                || is_beside(&b, &self.containers, em)
            {
                continue;
            }
            let is_body = |other: &&Item| {
                other.0 != item.0
                    && self.is_open(other)
                    && self.lines[other.0].font == body.font
                    && geom::width(&other.1) >= 0.45 * width
            };
            let y = |item: &Item| geom::center_y(&item.1);
            let rows: Vec<&Item> = lane.items.iter().filter(is_body).collect();
            let above = geom::first_max(rows.iter().filter(|other| y(other) < y(&item)), |other| y(other));
            let below = geom::first_min(rows.iter().filter(|other| y(other) > y(&item)), |other| y(other));
            let (Some(above), Some(below)) = (above, below) else { continue };
            if b[1] - above.1[3] < 0.35 * em || !(-0.1 * em..=3.0 * em).contains(&(below.1[1] - b[3])) {
                continue;
            }
            self.lines[item.0].kind = Some(Kind::ParagraphTitle);
            columns.change(item.0);
        }
    }

    /// Adds the other rows of titles in several rows.
    fn widen_titles(&mut self) {
        loop {
            let is_title = |item: &&Item| {
                let line = &self.lines[item.0];
                line.is(Kind::ParagraphTitle) && !line.is_section_title
            };
            let titles: Vec<&Item> = self.items.iter().filter(is_title).collect();
            let belongs = |title: &Item, item: &Item| {
                let ((first, a), (line, b)) = (self.row(title), self.row(item));
                let (em, height) = (lanes::scale(first, &a), lanes::scale(line, &b));
                let share = geom::width(&b) / geom::width(&a).max(0.1);
                let pair = em.max(height).max(0.1);
                let is_wide_lead = || {
                    2.0 < share
                        && share <= 2.5
                        && geom::center_y(&b) < geom::center_y(&a)
                        && (-0.1 * pair..=0.15 * pair).contains(&(a[1] - b[3]))
                        && geom::overlap_x(&a, &b) >= 0.8
                        && (geom::center_x(&b) - geom::center_x(&a)).abs() <= 0.5 * pair
                };
                is_open(line)
                    && line.paragraph.is_none()
                    && (0.85..=1.2).contains(&(height / em.max(0.1)))
                    && ((0.25..=2.0).contains(&share) || is_wide_lead())
                    && !(first.font.is_some() && line.font.is_some() && first.font != line.font)
                    && (b[1] - a[3]).max(a[1] - b[3]).max(0.0) <= 0.35 * em.max(height)
                    && !first.ends_paragraph
                    && !line.ends_paragraph
                    && (geom::overlap_x(&a, &b) >= 0.2 || (b[0] - a[0]).abs() <= 2.0 * em)
            };
            let next = titles.iter().find_map(|title| self.items.iter().find(|item| belongs(title, item)));
            let Some(next) = next.map(|item| item.0) else { break };
            self.lines[next].kind = Some(Kind::ParagraphTitle);
        }
    }

    /// Two rows of text of which the first is indented are no title.
    fn demote_hanging(&mut self, lanes: &[Lane]) {
        let Some(body) = self.setting.body.filter(|_| self.setting.index == 0) else { return };
        let em = body.height.max(0.1);
        for lane in lanes {
            let mut rows = lane.items.clone();
            sort_rows(self.lines, &mut rows);
            for pair in rows.windows(2) {
                let (first, second) = (self.row(&pair[0]), self.row(&pair[1]));
                let is_sure = |l: &Line| l.is(Kind::ParagraphTitle) && l.font_coverage >= 0.75;
                let (a, b) = (lanes::row_scale(first), lanes::row_scale(second));
                let height = a.max(b);
                let is_text = is_sure(first.0)
                    && is_sure(second.0)
                    && lanes::share_family(first.0.font.as_ref(), second.0.font.as_ref())
                    && height <= 1.1 * em
                    && a.min(b) >= 0.85 * height
                    && geom::width(&first.1) >= 0.9 * lane.width()
                    && first.1[0] - lane.left >= 0.75 * height
                    && (second.1[0] - lane.left).abs() <= 0.5 * height
                    && (-0.25 * height..=0.5 * height).contains(&lanes::row_gap(first, second));
                if is_text {
                    for (id, _) in pair {
                        self.lines[*id].kind = None;
                        self.lines[*id].cannot_be_title = true;
                    }
                }
            }
        }
    }

    /// The short last row of a paragraph is no title.
    fn demote_ends_of_text(&mut self, lanes: &[Lane]) {
        let mut columns = self.columns(lanes, 4, f64::NEG_INFINITY);
        for item in self.items.clone() {
            let b = item.1;
            if self.lines[item.0].is(Kind::ParagraphTitle) && self.is_end_of_text(&item, &b, &mut columns) {
                self.lines[item.0].kind = None;
                columns.change(item.0);
            }
        }
    }

    fn is_end_of_text(&self, item: &Item, b: &BBox, columns: &mut LaneBodies) -> bool {
        let line = &self.lines[item.0];
        let height = lanes::scale(line, b);
        let y = |item: &Item| geom::center_y(&item.1);
        let last_above = |test: &dyn Fn(&Item) -> bool| {
            let is_above =
                |other: &&Item| other.0 != item.0 && self.is_open(other) && y(other) < y(item) && test(other);
            geom::first_max(self.items.iter().filter(is_above), |other| y(other))
        };
        let has_family = |previous: &Line| {
            previous.font.is_none()
                || line.font.is_none()
                || lanes::share_family(previous.font.as_ref(), line.font.as_ref())
        };
        if let Some(previous) = last_above(&|other| (other.1[0] - b[0]).abs() <= height) {
            let (own, a) = (self.scale(previous), &previous.1);
            let em = height.max(own);
            if has_family(&self.lines[previous.0])
                && (0.9..=1.1).contains(&(height / own.max(0.1)))
                && b[1] - a[3] <= 0.2 * em
                && (b[0] - a[0]).abs() <= 0.75 * em
                && geom::width(a) >= 2.0 * geom::width(b)
            {
                return true;
            }
        }
        let middle = |lane: &Lane| (geom::center_x(b) - 0.5 * (lane.left + lane.right)).abs();
        let Some(at) = Self::column_of(columns, b, middle) else { return false };
        let body = columns.body(self.lines, at);
        let lane = &columns.lanes[at];
        let is_in_lane = |other: &Item| {
            let x = geom::center_x(&other.1);
            lane.left <= x && x <= lane.right
        };
        if geom::width(b) > 0.55 * lane.width() {
            return false;
        }
        let Some(previous) = last_above(&is_in_lane) else { return false };
        let (own, a) = (self.scale(previous), &previous.1);
        let mut most = 0.15 * height.max(own);
        if re!(sentence_end!()).is_match(pyext::rstrip(&line.text)) {
            most = most.max(body.gap + 0.35 * body.height);
        }
        (0.9..=1.1).contains(&(height / own.max(0.1)))
            && has_family(&self.lines[previous.0])
            && geom::width(a) >= 0.5 * lane.width()
            && b[1] - a[3] <= most
            && (b[0] - lane.left).abs() <= (0.75 * height).max(1.0)
    }

    /// Lines right below a figure or code are captions.
    fn demote_captions(&mut self) {
        let boxes: Vec<BBox> =
            self.setting.captioned.iter().map(|b| geom::upright(b, self.setting.size, self.angle)).collect();
        for item in &self.items {
            let (line, b) = self.lines.row(item);
            let em = lanes::scale(line, &b);
            let is_captioned = |c: &BBox| {
                (-0.25 * em..=1.5 * em).contains(&(b[1] - c[3]))
                    && geom::overlap_x(&b, c) >= 0.35
                    && (geom::center_x(&b) - geom::center_x(c)).abs() <= 0.35 * geom::width(c).max(geom::width(&b))
            };
            if line.is(Kind::ParagraphTitle) && boxes.iter().any(is_captioned) {
                self.lines[item.0].kind = None;
            }
        }
    }

    /// The end of a sentence that begins in the row above is no title.
    fn demote_ends_of_sentences(&mut self, peers: &[Item]) {
        for item in peers {
            let (line, b) = self.row(item);
            if !line.is(Kind::ParagraphTitle) || !re!(sentence_end!()).is_match(pyext::rstrip(&line.text)) {
                continue;
            }
            let height = lanes::scale(line, &b);
            let is_above = |other: &&Item| {
                other.0 != item.0
                    && self.is_open(other)
                    && other.1[3] <= b[1]
                    && (other.1[0] - b[0]).abs() <= 0.75 * height
            };
            let Some(previous) = geom::first_max(peers.iter().filter(is_above), |other| other.1[3]) else { continue };
            let (above, a) = self.row(previous);
            let own = lanes::scale(above, &a);
            let has_family = above.font.is_none()
                || line.font.is_none()
                || lanes::share_family(above.font.as_ref(), line.font.as_ref());
            let (low, high) = (geom::height(&b).max(0.1), geom::height(&a).max(0.1));
            let is_similar =
                has_family && (0.75..=1.25).contains(&(height / own.max(0.1))) || (0.8..=1.2).contains(&(low / high));
            if is_similar
                && b[1] - a[3] <= 0.9 * height.max(own).max(low).max(high)
                && geom::width(&a) >= 1.5 * geom::width(&b)
                && !re!(sentence_end!()).is_match(pyext::rstrip(&above.text))
            {
                self.lines[item.0].kind = None;
            }
        }
    }
}

/// Whether two rows may be one title although their fonts are not sure.
fn may_be_one_title(a: &Line, b: &Line) -> bool {
    lanes::fonts_agree(a, b) || a.font_coverage.min(b.font_coverage) < 0.85 && !weights_differ(a.weight, b.weight)
}

//! Headers, footers, page numbers, text at the side and footnotes: the port of
//! `auxiliary_text.py`. The footnotes are in `footnotes`.

pub mod footnotes;

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pyext::difflib::SequenceMatcher;
use pyext::re;
use unicode_normalization::UnicodeNormalization;

use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Id, Item, Kind, Line, Lines, LocalRule, Rule, local_rules};
use crate::page::Page;
use crate::source::Source;
use crate::tables::rules::grid_rules;

/// How much text there is for each angle, by its area.
fn support<'a>(lines: impl IntoIterator<Item = &'a Line>, size: Size) -> BTreeMap<i32, f64> {
    let mut support = BTreeMap::new();
    for line in lines {
        let bbox = geom::upright(&line.bbox, size, line.angle);
        *support.entry(line.angle).or_insert(0.0) += geom::width(&bbox).max(0.1) * lanes::scale(line, &bbox);
    }
    support
}

/// The angle that most text has.
fn main_angle<'a>(lines: impl IntoIterator<Item = &'a Line>, size: Size) -> Option<i32> {
    geom::first_max(support(lines, size), |(_, support)| *support).map(|(angle, _)| angle)
}

/// The rules of a page, turned upright, and those of them that are on tables.
struct Rules {
    all: Vec<LocalRule>,
    tables: Vec<LocalRule>,
    width: f64,
}

impl Rules {
    fn new(rules: &[Rule], tables: &[BBox], size: Size, angle: i32) -> Self {
        let all = local_rules(rules, size, angle);
        let is_on_table = |r: &&LocalRule| {
            let bbox = geom::expand(&r.original, r.width.max(0.5));
            r.is_horizontal && tables.iter().any(|t| geom::intersects(&bbox, t))
        };
        let tables = all.iter().filter(is_on_table).cloned().collect();
        Self { all, tables, width: geom::upright_size(size, angle)[0] }
    }

    fn of(page: &Page, angle: i32) -> Self {
        Self::new(&page.rules, &page.tables, page.size, angle)
    }

    fn horizontal(&self) -> impl Iterator<Item = &LocalRule> {
        self.all.iter().filter(|r| r.is_horizontal)
    }

    /// Whether a rule is on a table or goes on where one of those ends.
    fn is_on_table(&self, rule: &LocalRule) -> bool {
        self.tables.iter().any(|t| {
            (geom::center_y(&rule.bbox) - geom::center_y(&t.bbox)).abs() <= rule.width.max(t.width).max(1.0)
                && geom::gap_x(&rule.bbox, &t.bbox) <= 0.04 * self.width
        })
    }
}

/// Whether a rule touches a table, a figure, a formula or code.
fn is_on_block(rule: &LocalRule, page: &Page) -> bool {
    let bbox = geom::expand(&rule.original, rule.width.max(1.0));
    let is_container = |k: Kind| matches!(k, Kind::Table | Kind::Image | Kind::Equation | Kind::Code);
    let boxes = page.blocks.iter().filter(|b| is_container(b.kind)).filter_map(|b| geom::clip(b.bbox, page.size));
    boxes.into_iter().any(|b| geom::intersects(&bbox, &b))
}

/// Turned text along the edges of an upright page.
pub fn classify_asides(lines: &mut Lines, ids: &[Id], size: Size) {
    let [width, height] = size;
    let open: Vec<&Line> = lines.view(ids).into_iter().filter(|l| l.kind.is_none()).collect();
    if open.iter().filter(|l| l.is_upright()).count() < 4 {
        return;
    }
    let support = support(open.iter().copied(), size);
    let total = pyext::pysum(support.values().copied());
    if total <= 0.0 || support.get(&0).copied().unwrap_or(0.0) / total < 0.8 || width <= 0.0 || height <= 0.0 {
        return;
    }
    let is_aside = |l: &&&Line| {
        matches!(l.angle, 90 | 270)
            && geom::width(&l.bbox) <= 0.08 * width
            && geom::height(&l.bbox) >= 0.15 * height
            && (l.bbox[2] <= 0.12 * width || l.bbox[0] >= 0.88 * width)
    };
    let sources: BTreeSet<i64> = open.iter().filter(is_aside).map(|l| l.source).collect();
    set_kind(lines, ids, &sources, Kind::AsideText);
}

/// Gives the lines without a role that are in `sources` this one.
fn set_kind(lines: &mut Lines, ids: &[Id], sources: &BTreeSet<i64>, kind: Kind) {
    for id in ids {
        let line = &mut lines[*id];
        if line.kind.is_none() && sources.contains(&line.source) {
            line.kind = Some(kind);
        }
    }
}

/// The lines of a page with this angle and without a role, turned upright.
fn open_items(page: &Page, angle: i32, uses_ink: bool) -> Vec<Item> {
    let is_open = |id: &&Id| page.lines[**id].kind.is_none() && page.lines[**id].angle == angle;
    let item = |id: &Id| {
        let line = &page.lines[*id];
        let bbox = if uses_ink { line.ink_or_box() } else { line.bbox };
        (*id, geom::upright(&bbox, page.size, angle))
    };
    page.ids.iter().filter(is_open).map(item).collect()
}

/// The height of the uppermost long rule below one of the boxes.
fn header_rule(page: &Page, angle: i32, boxes: &[BBox]) -> Option<f64> {
    let [width, height] = geom::upright_size(page.size, angle);
    let rules = Rules::of(page, angle);
    let is_rule = |r: &&LocalRule| {
        let y = geom::center_y(&r.bbox);
        y <= 0.15 * height
            && geom::width(&r.bbox) >= 0.6 * width
            && boxes.iter().any(|b| b[3] <= y)
            && !rules.is_on_table(r)
            && !is_on_block(r, page)
    };
    geom::smallest(rules.horizontal().filter(is_rule).map(|r| geom::center_y(&r.bbox)))
}

/// The main angle of a page that has open lines and rules.
fn ruled_angle(page: &Page) -> Option<i32> {
    let lines = page.lines();
    let is_ruled = lines.iter().any(|l| l.kind.is_none()) && !page.rules.is_empty();
    let angle = main_angle(lines.into_iter().filter(|_| is_ruled), page.size)?;
    let [width, height] = page.size;
    (width > 0.0 && height > 0.0).then_some(angle)
}

/// Lines above a rule at the top.
pub fn classify_ruled_headers(pages: &mut [Page]) {
    for page in pages {
        let Some(angle) = ruled_angle(page) else { continue };
        let items = open_items(page, angle, true);
        let is_evidence =
            |l: &&&Line| l.angle == angle && matches!(l.kind, None | Some(Kind::Header | Kind::PageNumber));
        let lines = page.lines();
        let evidence = lines.iter().filter(is_evidence);
        let evidence: Vec<BBox> = evidence.map(|l| geom::upright(&l.ink_or_box(), page.size, angle)).collect();
        let row = |item: &Item| page.lines.row(item);
        let of = |f: fn(&Line, &BBox) -> f64| items.iter().map(row).map(|(l, b)| f(l, &b)).collect::<Vec<f64>>();
        let (heights, scales) = (of(lanes::scale), of(lanes::font_scale));
        let height = if heights.is_empty() { 1.0 } else { geom::median(heights) };
        let scale = if scales.is_empty() { height } else { geom::median(scales) };
        let Some(y) = header_rule(page, angle, &evidence) else { continue };
        if !items.iter().any(|(_, b)| geom::center_y(b) >= y + height) {
            continue;
        }
        for (id, bbox) in items {
            let line = &mut page.lines[id];
            if bbox[3] > y || line.starts_caption {
                continue;
            }
            if lanes::font_scale(line, &bbox) < 1.5 * scale {
                line.kind = Some(Kind::Header);
            } else if line.starts_numbered_heading {
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
                line.is_section_title = true;
            }
        }
    }
}

/// Lines between two rules at the bottom, or small ones below one.
pub fn classify_ruled_footers(pages: &mut [Page]) {
    for page in pages {
        let Some(angle) = ruled_angle(page) else { continue };
        let [width, height] = geom::upright_size(page.size, angle);
        let rules = Rules::of(page, angle);
        let is_low = |r: &&LocalRule| {
            geom::center_y(&r.bbox) >= 0.85 * height
                && geom::width(&r.bbox) >= 0.2 * width
                && !rules.is_on_table(r)
                && !is_on_block(r, page)
        };
        let rules: Vec<BBox> = rules.horizontal().filter(is_low).map(|r| r.bbox).collect();
        let items = open_items(page, angle, false);
        if items.is_empty() {
            continue;
        }
        let em = geom::median(items.iter().map(|item| lanes::row_scale(page.lines.row(item))));
        let mut lanes = lanes::infer(&page.lines, &items, width, em, false);
        lanes.retain(|lane| !lane.is_span);
        for (i, upper) in rules.iter().enumerate().take(rules.len().saturating_sub(1)) {
            for lower in &rules[i + 1..] {
                if !(2.0 * em..=6.0 * em).contains(&(lower[1] - upper[3])) || geom::overlap_x(upper, lower) < 0.9 {
                    continue;
                }
                let (left, right) = (upper[0].max(lower[0]), upper[2].min(lower[2]));
                let is_between = |(_, b): &&Item| {
                    b[1] >= upper[3] && b[3] <= lower[1] && b[0] >= left - 0.5 * em && b[2] <= right + 0.5 * em
                };
                let members: Vec<&Item> = items.iter().filter(is_between).collect();
                let is_centered =
                    |(_, b): &&Item| (geom::center_x(b) - 0.5 * (left + right)).abs() <= 0.15 * (right - left).max(0.1);
                if !(1..=3).contains(&members.len()) || !members.iter().all(is_centered) {
                    continue;
                }
                members.iter().for_each(|(id, _)| page.lines[*id].kind = Some(Kind::Footer));
                break;
            }
        }
        for rule in &rules {
            for id in below_rule(&page.lines, rule, &items, &lanes, em) {
                page.lines[id].kind = Some(Kind::Footer);
            }
        }
    }
}

/// Two to eight small lines right below a rule in the last column.
fn below_rule(lines: &Lines, rule: &BBox, items: &[Item], lanes: &[Lane], em: f64) -> Vec<Id> {
    let center = geom::center_x(rule);
    let holds = |lane: &&Lane| {
        let common = (rule[2].min(lane.right) - rule[0].max(lane.left)).max(0.0);
        common / geom::width(rule).max(0.1) >= 0.8 && lane.left <= center && center <= lane.right
    };
    let matching: Vec<&Lane> = lanes.iter().filter(holds).collect();
    let [lane] = matching[..] else { return Vec::new() };
    let last = geom::largest(lanes.iter().map(|lane| lane.left)).unwrap_or(lane.left);
    if lanes.len() > 1 && lane.left < last - em {
        return Vec::new();
    }
    let is_below = |(id, b): &&Item| {
        lines[*id].kind.is_none() && b[1] >= rule[3] && b[0] >= lane.left - 0.5 * em && b[2] <= lane.right + 0.5 * em
    };
    let mut rows: Vec<Item> = items.iter().filter(is_below).copied().collect();
    rows.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(lines[a.0].source.cmp(&lines[b.0].source)));
    let Some(first) = rows.first().copied() else { return Vec::new() };
    let mut members: Vec<Item> = Vec::new();
    for item in rows {
        let above = members.last().map_or(rule[3], |(_, b)| b[3]);
        if item.1[1] - above > em
            || item.1[3] - first.1[1] > 5.0 * em && !members.is_empty()
            || lanes::row_scale(lines.row(&item)) > 0.9 * em
        {
            break;
        }
        members.push(item);
    }
    let lefts = || members.iter().map(|(_, b)| b[0]);
    let spread = geom::largest(lefts()).unwrap_or(0.0) - geom::smallest(lefts()).unwrap_or(0.0);
    if !(2..=8).contains(&members.len()) || spread > 0.75 * em {
        return Vec::new();
    }
    members.into_iter().map(|(id, _)| id).collect()
}

/// What stands beside or beyond a page number belongs to the header or footer
/// as well.
pub fn classify_beyond_page_numbers(pages: &mut [Page]) {
    for page in pages {
        let numbers: Vec<Id> = page.ids.iter().copied().filter(|id| page.lines[*id].is(Kind::PageNumber)).collect();
        for id in numbers {
            let angle = page.lines[id].angle;
            let size = page.size;
            let height = geom::upright_size(size, angle)[1];
            if height <= 0.0 {
                continue;
            }
            let number = geom::upright(&page.lines[id].bbox, size, angle);
            let y = geom::center_y(&number) / height;
            let is_header = y <= 0.3;
            if !is_header && y < 0.7 {
                continue;
            }
            let mut limit = if is_header { number[1] } else { number[3] };
            if is_header {
                let is_above = |l: &Line, b: &BBox| {
                    l.angle == angle && matches!(l.kind, Some(Kind::Header | Kind::PageNumber)) && b[3] <= number[1]
                };
                let others = page.ids.iter().filter(|other| **other != id).map(|other| &page.lines[*other]);
                let boxes = others.map(|l| (l, geom::upright(&l.bbox, size, angle)));
                let above: Vec<BBox> = boxes.filter(|(l, b)| is_above(l, b)).map(|(_, b)| b).collect();
                let rule = if above.is_empty() { None } else { header_rule(page, angle, &above) };
                if let Some(rule) = rule.filter(|y| *y < number[1]) {
                    // Beside a frame the rule still ends the header.
                    let rules = Rules::of(page, angle).all;
                    let is_side =
                        |r: &LocalRule| !r.is_horizontal && (r.bbox[1] - rule).abs() <= 1.0 && r.bbox[3] >= number[3];
                    let is_floor = |r: &LocalRule| {
                        r.is_horizontal
                            && (r.bbox[0]..=r.bbox[2]).contains(&geom::center_x(&number))
                            && (0.0..=geom::height(&number)).contains(&(r.bbox[1] - number[3]))
                    };
                    if !(rules.iter().any(is_side) && rules.iter().any(is_floor)) {
                        continue;
                    }
                    limit = rule;
                }
            }
            let belongs = |bbox: &BBox| {
                let b = geom::upright(bbox, size, angle);
                (if is_header { b[3] <= limit } else { b[1] >= limit })
                    || geom::overlap_y(&b, &number) >= 0.5 && geom::height(&b) <= 0.15 * height
            };
            let kind = if is_header { Kind::Header } else { Kind::Footer };
            for id in &page.ids {
                let line = &mut page.lines[*id];
                if line.kind.is_none() && line.angle == angle && belongs(&line.bbox) {
                    line.kind = Some(kind);
                }
            }
            for block in &mut page.blocks {
                if block.kind == Kind::Image
                    && block.angle == angle
                    && geom::clip(block.bbox, size).is_some_and(|b| belongs(&b))
                {
                    block.kind = kind;
                }
            }
        }
    }
}

/// The parts of rows that a wide gap split, by angle and row.
fn split_rows(page: &Page, only_open: bool) -> Vec<(i32, Vec<Id>)> {
    let mut rows: Vec<((i32, i64), Vec<Id>)> = Vec::new();
    for id in &page.ids {
        let line = &page.lines[*id];
        let Some(row) = line.row.filter(|_| line.split_from_row && !(only_open && line.kind.is_some())) else {
            continue;
        };
        match rows.iter_mut().find(|(key, _)| *key == (line.angle, row)) {
            Some((_, members)) => members.push(*id),
            None => rows.push(((line.angle, row), vec![*id])),
        }
    }
    rows.into_iter().map(|((angle, _), members)| (angle, members)).collect()
}

/// A row at the edge of the page of which one part is a header or footer.
pub fn classify_split_rows(pages: &mut [Page]) {
    for page in pages {
        for (angle, members) in split_rows(page, false) {
            let height = geom::upright_size(page.size, angle)[1];
            let centers: Vec<f64> = members
                .iter()
                .map(|id| geom::center_y(&geom::upright(&page.lines[*id].bbox, page.size, angle)))
                .collect();
            let center = pyext::fsum(centers.iter().copied()) / centers.len() as f64;
            let kind = if center <= 0.1 * height {
                Kind::Header
            } else if center >= 0.9 * height {
                Kind::Footer
            } else {
                continue;
            };
            let is_anchor = |id: &Id| page.lines[*id].is(kind) || page.lines[*id].is(Kind::PageNumber);
            if members.iter().any(is_anchor) {
                for id in members {
                    page.lines[id].kind.get_or_insert(kind);
                }
            }
        }
    }
}

/// The number that a line which is a page number shows.
pub fn page_number(text: &str) -> Option<i64> {
    let text: String = text.nfkc().collect();
    let form = re!(
        r"(?i)^\s*(?:page\s*)?[\-\u2013\u2014\u00b7\u2022]*\s*(?:\u7b2c\s*)?(?P<value>\d{1,4}|[ivxlcdm]+|[\u3007\u96f6\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341\u767e\u4e24]+)(?:\s*(?:/|of|\u5171)\s*(?:\d{1,4}|[ivxlcdm]+|[\u3007\u96f6\u4e00\u4e8c\u4e09\u56db\u4e94\u516d\u4e03\u516b\u4e5d\u5341\u767e\u4e24]+))?\s*(?:\u9875)?\s*[\-\u2013\u2014\u00b7\u2022]*\s*\Z"
    );
    let found = form.captures(&text)?;
    let value = found.name("value")?.as_str();
    if pyext::all(value, pyext::is_decimal) {
        return pyext::parse_int(value);
    }
    roman(value).or_else(|| chinese(value))
}

fn roman(text: &str) -> Option<i64> {
    let (mut total, mut previous) = (0, 0);
    for c in text.chars().rev() {
        let value = match c.to_ascii_uppercase() {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            'M' => 1000,
            _ => return None,
        };
        total += if value < previous { -value } else { value };
        previous = previous.max(value);
    }
    (1..=4999).contains(&total).then_some(total)
}

fn chinese(text: &str) -> Option<i64> {
    let digit = |c: char| "〇一二三四五六七八九".chars().position(|d| d == c).map(|d| d as i64);
    let digit = |c: char| match c {
        '零' => Some(0),
        '两' => Some(2),
        _ => digit(c),
    };
    if let Some(digits) = text.chars().map(digit).collect::<Option<Vec<i64>>>() {
        return digits.iter().try_fold(0i64, |n, d| n.checked_mul(10)?.checked_add(*d));
    }
    let (mut total, mut current) = (0, 0);
    for c in text.chars() {
        let unit = match (digit(c), c) {
            (Some(value), _) => {
                current = value;
                continue;
            }
            (None, '十') => 10,
            (None, '百') => 100,
            _ => return None,
        };
        total += current.max(1) * unit;
        current = 0;
    }
    (total + current > 0).then_some(total + current)
}

/// The text without what changes from page to page.
fn normalize(text: &str) -> String {
    let text = pyext::casefold(&text.nfkc().collect::<String>());
    let text = re!(r"\d+").sub("#", &text);
    re!(r"\s+").sub("", &text).to_string()
}

/// Text that repeats by chance: years, places in a journal, numbers of
/// formulas and of sections.
fn is_reference(text: &str) -> bool {
    let text = pyext::strip(text);
    re!(r"(?i)^(?:\b(?:18|19|20)\d{2}\s*[;,.:]|\barxiv\s*:\s*\d|\d+\s*:\s*\d+\s*[–—-]\s*\d+)").is_match(text)
        || re!(r"^[（(﹙]\s*[A-Za-z]?\d+(?:[.\-]\d+)*\s*[)）﹚]\Z").is_match(text)
        || re!(r"^\d+(?:\.\d+)+\Z").is_match(text)
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Region {
    Header,
    Footer,
    Side,
}

/// A line at the edge of a page that may repeat on others.
struct Candidate<'a> {
    page: usize,
    id: Id,
    line: &'a Line,
    bbox: BBox,
    size: Size,
    region: Region,
    number: Option<i64>,
    /// `None` if the text says nothing about a header.
    text: Option<Vec<char>>,
    kind: Option<Kind>,
}

impl<'a> Candidate<'a> {
    fn new(page: usize, id: Id, line: &'a Line, size: Size) -> Option<Self> {
        if !matches!(line.kind, None | Some(Kind::PageFootnote)) || line.starts_caption {
            return None;
        }
        let bbox = geom::upright(&line.bbox, size, line.angle);
        let size = geom::upright_size(size, line.angle);
        if size[0] <= 0.0 || size[1] <= 0.0 {
            return None;
        }
        let (x, y) = (geom::center_x(&bbox) / size[0], geom::center_y(&bbox) / size[1]);
        let is_outer = |v: f64, edge: f64| v <= edge || v >= 1.0 - edge;
        let region = if y <= 0.15 {
            Region::Header
        } else if y >= 0.9 {
            Region::Footer
        } else if y <= 0.18 || y >= 0.82 || is_outer(x, 0.15) && (y <= 0.3 || y >= 0.7) {
            Region::Side
        } else {
            return None;
        };
        if line.kind.is_some() && y < 0.94 || lanes::scale(line, &bbox) > 0.06 * size[1] {
            return None;
        }
        let number = page_number(&line.text);
        let text = normalize(&line.text);
        let text = (!text.is_empty() && !is_reference(&line.text)).then(|| text.chars().collect());
        Some(Self { page, id, line, bbox, size, region, number, text, kind: line.kind })
    }

    fn y(&self) -> f64 {
        geom::center_y(&self.bbox) / self.size[1]
    }

    fn height(&self) -> f64 {
        lanes::scale(self.line, &self.bbox) / self.size[1]
    }

    /// Whether another one is at the same place, or mirrored.
    fn is_at(&self, other: &Self) -> bool {
        let (a, b) = (self.height(), other.height());
        let (first, second) = (self.line, other.line);
        if self.region != other.region
            || first.angle != second.angle
            || (self.y() - other.y()).abs() > 0.025
            || a.min(b) <= 0.0
            || a.max(b) / a.min(b) > 1.35
            || first.font.is_some()
                && second.font.is_some()
                && first.font_coverage >= 0.75
                && second.font_coverage >= 0.75
                && first.font != second.font
        {
            return false;
        }
        let unit = |c: &Self| {
            let ([w, h], b) = (c.size, c.bbox);
            [b[0] / w, b[1] / h, b[2] / w, b[3] / h]
        };
        let (a, b) = (unit(self), unit(other));
        let (x, other) = (geom::center_x(&a), geom::center_x(&b));
        geom::overlap_x(&a, &b) >= 0.4 || (x - other).abs() <= 0.08 || (x + other - 1.0).abs() <= 0.12
    }

    /// The same for page numbers, also between an upright and a wide page.
    fn is_number_at(&self, other: &Self) -> bool {
        let is_wide = |c: &Self| c.size[0] > c.size[1];
        let (a, b) = (self.height(), other.height());
        self.is_at(other)
            || is_wide(self) != is_wide(other)
                && self.line.angle == other.line.angle
                && a.min(b) > 0.0
                && a.max(b) / a.min(b) <= 1.5
    }

    fn has_text_of(&self, other: &Self) -> bool {
        let (Some(a), Some(b)) = (&self.text, &other.text) else { return false };
        a == b || a.len().min(b.len()) >= 8 && SequenceMatcher::new(a, b, false).ratio() >= 0.92
    }

    /// Whether this is a digit above or below the bar of a fraction.
    fn is_in_fraction(&self, lines: &[&Line], rules: &[Rule], size: Size) -> bool {
        let line = self.line;
        if !pyext::all(pyext::strip(&line.text), pyext::is_decimal) {
            return false;
        }
        let bbox = geom::upright(&line.ink_or_box(), size, line.angle);
        let em = lanes::scale(line, &bbox);
        let near = 0.0..=1.2 * em;
        local_rules(rules, size, line.angle).iter().filter(|r| r.is_horizontal).any(|rule| {
            let bar = &rule.bbox;
            let y = geom::center_y(bar);
            let is_above = near.contains(&(y - bbox[3]));
            if geom::width(bar) > (6.0 * em).max(0.12 * self.size[0])
                || geom::overlap_x(&bbox, bar) <= 0.0
                || !is_above && !near.contains(&(bbox[1] - y))
            {
                return false;
            }
            lines.iter().any(|other| {
                if std::ptr::eq(*other, line) || other.angle != line.angle || pyext::strip(&other.text).is_empty() {
                    return false;
                }
                let peer = geom::upright(&other.ink_or_box(), size, line.angle);
                let gap = if is_above { peer[1] - y } else { y - peer[3] };
                near.contains(&gap) && geom::overlap_x(&peer, bar) > 0.0
            })
        })
    }
}

/// Rules under the header that several pages have at the same place. They do
/// not belong to tables.
pub fn header_rules(sources: &[Source]) -> Vec<Vec<BBox>> {
    let mut places: BTreeMap<[i64; 3], Vec<(usize, BBox)>> = BTreeMap::new();
    for (page, source) in sources.iter().enumerate() {
        let [width, height] = source.size;
        if width <= 0.0 || height <= 0.0 {
            continue;
        }
        let on_grids = grid_rules(source);
        for rule in source.rules.iter().filter(|r| r.is_horizontal) {
            let (b, y) = (rule.bbox, geom::center_y(&rule.bbox));
            let span = geom::width(&b);
            if y > 0.15 * height || span < 0.6 * width || on_grids.contains(&b) {
                continue;
            }
            let above: Vec<BBox> =
                source.lines().iter().filter(|l| l.is_upright() && l.bbox[3] <= y).map(|l| l.bbox).collect();
            let is_lone = matches!(above[..], [head] if geom::width(&head) < 0.15 * span
                && (geom::center_x(&head) - geom::center_x(&b)).abs() > 0.35 * span);
            if above.is_empty() || is_lone {
                continue;
            }
            let rounded = |v: f64, digits: usize, unit: f64| (pyext::round_n(v, digits) * unit).round() as i64;
            let place =
                [rounded(b[0] / width, 2, 100.0), rounded(b[2] / width, 2, 100.0), rounded(y / height, 3, 1000.0)];
            places.entry(place).or_default().push((page, b));
        }
    }
    let mut out = vec![Vec::new(); sources.len()];
    for members in places.values() {
        let pages: BTreeSet<usize> = members.iter().map(|(page, _)| *page).collect();
        if pages.len() < 3 || pages_with_header(sources, members).len() < 2 {
            continue;
        }
        members.iter().for_each(|(page, b)| out[*page].push(*b));
    }
    out
}

/// The pages where a header stands above the rule.
fn pages_with_header(sources: &[Source], rules: &[(usize, BBox)]) -> BTreeSet<usize> {
    let mut pages = BTreeSet::new();
    let mut candidates: Vec<Candidate> = Vec::new();
    for (page, rule) in rules {
        let source = &sources[*page];
        for id in &source.ids {
            let line = &source.lines[*id];
            if !line.is_upright() || line.bbox[3] > geom::center_y(rule) {
                continue;
            }
            if line.is(Kind::Header) {
                pages.insert(*page);
                continue;
            }
            candidates.extend(Candidate::new(*page, *id, line, source.size).filter(|c| c.region == Region::Header));
        }
    }
    for (i, first) in candidates.iter().enumerate() {
        for second in candidates[i + 1..].iter().take_while(|c| c.page <= first.page + 2) {
            if second.page > first.page && first.is_at(second) && first.has_text_of(second) {
                pages.extend([first.page, second.page]);
            }
        }
    }
    pages
}

/// Finds lines that repeat within two pages. Returns new roles.
fn repeated(mut candidates: Vec<Candidate>) -> Vec<(usize, Id, Kind)> {
    let before: Vec<Option<Kind>> = candidates.iter().map(|c| c.kind).collect();
    // The candidates on the next two pages.
    let following = |i: usize| {
        let page = candidates[i].page;
        let first = candidates.partition_point(|c| c.page <= page);
        first..candidates.partition_point(|c| c.page <= page + 2)
    };
    let mut numbers = Vec::new();
    let mut texts = Vec::new();
    for (i, left) in candidates.iter().enumerate() {
        for j in following(i) {
            let right = &candidates[j];
            match (left.number, right.number) {
                (Some(a), Some(b)) if b - a == (right.page - left.page) as i64 && left.is_number_at(right) => {
                    numbers.push((i, j));
                }
                (None, None)
                    if left.region != Region::Side
                        && right.region != Region::Side
                        && left.is_at(right)
                        && left.has_text_of(right) =>
                {
                    texts.push((i, j));
                }
                _ => {}
            }
        }
    }
    for i in numbers.into_iter().flat_map(|(i, j)| [i, j]) {
        candidates[i].kind = Some(Kind::PageNumber);
    }
    for i in texts.into_iter().flat_map(|(i, j)| [i, j]) {
        candidates[i].kind = Some(if candidates[i].region == Region::Header { Kind::Header } else { Kind::Footer });
    }
    let changed = candidates.iter().zip(before).filter(|(c, before)| c.kind != *before);
    changed.filter_map(|(c, _)| Some((c.page, c.id, c.kind?))).collect()
}

/// Finds repeated headers, footers and page numbers before anything else, but
/// only close to the edges.
pub fn classify_sources(sources: &mut [Source]) {
    if sources.len() < 2 {
        return;
    }
    let mut candidates = Vec::new();
    for (i, source) in sources.iter().enumerate() {
        let lines = source.lines();
        for (id, line) in source.ids.iter().zip(&lines) {
            let is_near_edge = |c: &Candidate| {
                let y = c.y();
                y <= 0.08 || y >= 0.92 || c.number.is_some() && (y <= 0.15 || y >= 0.85)
            };
            let found = Candidate::new(i, *id, line, source.size).filter(is_near_edge);
            candidates.extend(found.filter(|c| !c.is_in_fraction(&lines, &source.rules, source.size)));
        }
    }
    for (page, id, kind) in repeated(candidates) {
        sources[page].lines[id].kind = Some(kind);
    }
}

/// The same for what is left, in a wider area.
pub fn classify_repeated(pages: &mut [Page]) {
    if pages.len() < 2 {
        return;
    }
    let mut candidates = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        let lines = page.lines();
        for (id, line) in page.ids.iter().zip(&lines) {
            let found = Candidate::new(i, *id, line, page.size);
            candidates.extend(found.filter(|c| !c.is_in_fraction(&lines, &page.rules, page.size)));
        }
    }
    for (page, id, kind) in repeated(candidates) {
        pages[page].lines[id].kind = Some(kind);
    }
    settle_page_numbers(pages);
}

/// Keeps one page number at each edge of a page: that which counts on over
/// most pages.
fn settle_page_numbers(pages: &mut [Page]) {
    // The angle, whether at the top, and the number of the first page.
    type Track = (i32, bool, i64);
    let mut tracks: BTreeMap<Track, BTreeSet<usize>> = BTreeMap::new();
    let mut margins: Vec<((usize, i32, bool), Vec<(Id, BBox, i64)>)> = Vec::new();
    for (i, page) in pages.iter().enumerate() {
        for id in &page.ids {
            let line = &page.lines[*id];
            let Some(value) = page_number(&line.text).filter(|_| line.is(Kind::PageNumber)) else { continue };
            let bbox = geom::upright(&line.bbox, page.size, line.angle);
            let y = geom::center_y(&bbox) / geom::upright_size(page.size, line.angle)[1];
            if 0.3 < y && y < 0.7 {
                continue;
            }
            let first = value - i as i64;
            let key = (i, line.angle, y <= 0.3);
            tracks.entry((line.angle, y <= 0.3, first)).or_default().insert(i);
            match margins.iter_mut().find(|(k, _)| *k == key) {
                Some((_, members)) => members.push((*id, bbox, first)),
                None => margins.push((key, vec![(*id, bbox, first)])),
            }
        }
    }
    let mut support: HashMap<(Track, usize), usize> = HashMap::new();
    for (track, on) in &tracks {
        let on: Vec<usize> = on.iter().copied().collect();
        for chain in on.chunk_by(|a, b| b - a <= 2) {
            support.extend(chain.iter().map(|i| ((*track, *i), chain.len())));
        }
    }
    for ((i, angle, is_top), mut members) in margins.into_iter().filter(|(_, m)| m.len() >= 2) {
        let [width, height] = geom::upright_size(pages[i].size, angle);
        if members.len() == 2 {
            // Two pages side by side on one sheet.
            let mut sides = members.clone();
            sides.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
            let [a, b] = &sides[..] else { continue };
            if width > height
                && b.2 - a.2 == 1
                && geom::center_x(&b.1) - geom::center_x(&a.1) > 0.35 * width
                && geom::overlap_y(&a.1, &b.1) >= 0.8
            {
                continue;
            }
        }
        let boxes: Vec<BBox> = members.iter().map(|m| m.1).collect();
        let rule = if is_top { header_rule(&pages[i], angle, &boxes) } else { None };
        let score = |(_, bbox, first): &(Id, BBox, i64)| {
            let y = geom::center_y(bbox);
            let count = support.get(&((angle, is_top, *first), i)).copied().unwrap_or(0);
            (rule.is_some_and(|rule| bbox[3] <= rule), count, if is_top { -y } else { y })
        };
        let mut winner = 0;
        for j in 1..members.len() {
            if score(&members[j]) > score(&members[winner]) {
                winner = j;
            }
        }
        members.remove(winner);
        for (id, ..) in members {
            pages[i].lines[id].kind = None;
        }
    }
}

/// A header in several parts at the top of a document with one page.
pub fn classify_compound_header(pages: &mut [Page]) {
    let [page] = pages else { return };
    if page.size[0] <= 0.0 || page.size[1] <= 0.0 {
        return;
    }
    for (angle, members) in split_rows(page, true).into_iter().filter(|(_, m)| m.len() >= 2) {
        let [width, height] = geom::upright_size(page.size, angle);
        let local = |id: &Id| (*id, geom::upright(&page.lines[*id].bbox, page.size, angle));
        let own: Vec<Item> = members.iter().map(local).collect();
        let Some(row) = geom::hull(own.iter().map(|(_, b)| b)) else { continue };
        if row[1] < 0.0 || row[3] > 0.05 * height {
            continue;
        }
        let is_body = |(id, b): &Item| {
            !members.contains(id)
                && b[1] >= 0.05 * height
                && geom::width(b) >= 0.3 * width
                && geom::overlap_x(&row, b) >= 0.2
        };
        let body: Vec<Item> = open_items(page, angle, false).into_iter().filter(is_body).collect();
        if body.len() < 3 {
            continue;
        }
        let scale = |item: &Item| lanes::row_scale(page.lines.row(item));
        let em = geom::median(body.iter().map(scale));
        let own_height = geom::largest(own.iter().map(scale)).unwrap_or(0.0);
        let right = geom::median(body.iter().map(|(_, b)| b[2]));
        let is_sidecar = |(_, b): &Item| {
            geom::width(b) <= (4.0 * own_height).max(0.12 * width) && (b[2] - right).abs() <= (0.02 * width).max(3.0)
        };
        if own_height <= 0.85 * em && own.iter().any(is_sidecar) {
            members.iter().for_each(|id| page.lines[*id].kind = Some(Kind::Header));
        }
    }
}

/// Lines below the footnotes that are not part of them.
pub fn classify_below_footnotes(pages: &mut [Page]) {
    for page in pages {
        let mut groups: Vec<(f64, BTreeSet<i64>)> = Vec::new();
        for group in &page.footnotes {
            if let Some((_, _, bbox)) = footnote_of(page, group) {
                groups.push((bbox[3], group.clone()));
            }
        }
        groups.sort_by(|a, b| geom::order(b.0, a.0));
        for (_, group) in groups {
            for id in below_footnote(page, &group) {
                page.lines[id].kind = Some(Kind::Footer);
            }
        }
    }
}

/// The lines of a footnote, their angle and their box.
fn footnote_of(page: &Page, sources: &BTreeSet<i64>) -> Option<(Vec<Item>, i32, BBox)> {
    // The last line with a number counts.
    let mut by_source: BTreeMap<i64, Id> = BTreeMap::new();
    by_source.extend(page.ids.iter().map(|id| (page.lines[*id].source, *id)));
    let ids = sources.iter().filter_map(|s| by_source.get(s).copied());
    let ids: Vec<Id> = ids.filter(|id| page.lines[*id].is(Kind::PageFootnote)).collect();
    let angle = page.lines[*ids.first()?].angle;
    if ids.iter().any(|id| page.lines[*id].angle != angle) {
        return None;
    }
    let items = page.lines.items(&ids, page.size);
    let bbox = geom::hull(items.iter().map(|(_, b)| b))?;
    Some((items, angle, bbox))
}

fn below_footnote(page: &Page, sources: &BTreeSet<i64>) -> Vec<Id> {
    find_below_footnote(page, sources).unwrap_or_default()
}

fn find_below_footnote(page: &Page, sources: &BTreeSet<i64>) -> Option<Vec<Id>> {
    let (anchors, angle, note) = footnote_of(page, sources)?;
    let [width, height] = geom::upright_size(page.size, angle);
    if width <= 0.0 || height <= 0.0 || note[3] < 0.75 * height {
        return None;
    }
    let open = open_items(page, angle, false);
    let is_body = |(_, b): &&Item| {
        b[3] <= note[1]
            && geom::width(b) >= 0.3 * width
            && (0.1 * height..=0.94 * height).contains(&geom::center_y(b))
            && geom::overlap_x(&note, b) >= 0.2
    };
    let body: Vec<&Item> = open.iter().filter(is_body).collect();
    let scale = |item: &Item| lanes::row_scale(page.lines.row(item));
    let em = geom::median(body.iter().map(|item| scale(item)));
    if body.len() < 3 || em <= 0.0 || open.iter().any(|(_, b)| b[1] <= note[3] && note[3] < b[3]) {
        return None;
    }
    let by_place =
        |a: &Item, b: &Item| geom::by_top(&a.1, &b.1).then(page.lines[a.0].source.cmp(&page.lines[b.0].source));
    let mut below: Vec<Item> = open.iter().filter(|(_, b)| b[1] > note[3]).copied().collect();
    below.sort_by(by_place);
    let first = below.first()?;
    let bbox = geom::hull(below.iter().map(|(_, b)| b))?;
    let right_most = geom::largest(below.iter().map(|(_, b)| b[0]))?;
    if below.len() > 3
        || first.1[1] < 0.82 * height
        || bbox[0] < note[0] - 0.5 * em
        || bbox[2] > note[2] + 0.5 * em
        || (bbox[0] - note[0]).abs() > em
        || right_most - bbox[0] > 0.75 * em
        || geom::width(&bbox) > 0.6 * width
        || geom::height(&bbox) > 4.0 * em
        || below.iter().any(|item| scale(item) > 0.95 * em)
    {
        return None;
    }
    let last = anchors.iter().filter(|(_, b)| geom::overlap_x(b, &bbox) >= 0.2).max_by(|a, b| by_place(a, b))?;
    let limit = footnotes::largest_gap(em, height);
    let gap = |a: &Item, b: &Item| lanes::row_gap(page.lines.row(a), page.lines.row(b));
    let first_gap = gap(last, first);
    if first_gap <= limit || first_gap > 3.0 * em || below.windows(2).any(|w| gap(&w[0], &w[1]) > limit) {
        return None;
    }
    let bbox = geom::hull(below.iter().map(|(id, _)| &page.lines[*id].bbox))?;
    let mut blocks = page.blocks.iter().filter_map(|b| geom::clip(b.bbox, page.size));
    (!blocks.any(|b| geom::intersects(&bbox, &b))).then(|| below.iter().map(|(id, _)| *id).collect())
}

/// The publisher's line or a single line at the bottom of the first page.
pub fn classify_first_footer(pages: &mut [Page]) {
    if pages.len() < 2 {
        return;
    }
    let page = &mut pages[0];
    let [width, height] = page.size;
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let is_body =
        |(_, b): &&Item| geom::width(b) >= 0.3 * width && (0.1 * height..=0.94 * height).contains(&geom::center_y(b));
    let open = open_items(page, 0, false);
    let body: Vec<Item> = open.iter().filter(is_body).copied().collect();
    if body.len() < 4 {
        return;
    }
    let scale = |lines: &Lines, item: &Item| lanes::row_scale(lines.row(item));
    let em = geom::median(body.iter().map(|item| scale(&page.lines, item)));
    let is_copyright = |(id, b): &&Item| {
        b[1] >= 0.92 * height && re!(r"(?i)(?:©|copyright).*\bpublish").is_match(&page.lines[*id].text)
    };
    let copyright: Vec<&Item> = open.iter().filter(is_copyright).collect();
    if let [(_, anchor)] = copyright[..] {
        let is_level = |(_, b): &&Item| (geom::center_y(b) - geom::center_y(anchor)).abs() <= 0.3 * em;
        let members: Vec<Item> = open.iter().filter(is_level).copied().collect();
        let bbox = geom::hull(members.iter().map(|(_, b)| b)).unwrap_or(*anchor);
        let above = geom::largest(body.iter().map(|(_, b)| b[3]).filter(|y| *y < bbox[1]));
        if geom::width(&bbox) <= 0.6 * width
            && above.is_some_and(|y| bbox[1] - y >= 0.5 * em)
            && members.iter().all(|item| scale(&page.lines, item) <= em)
        {
            members.iter().for_each(|(id, _)| page.lines[*id].kind = Some(Kind::Footer));
        }
    }
    let bottom = geom::largest(body.iter().map(|(_, b)| b[3])).unwrap_or(0.0);
    if bottom < 0.7 * height {
        return;
    }
    let blocks: Vec<BBox> = page.blocks.iter().filter_map(|b| geom::coerce(b.bbox)).collect();
    let is_candidate = |item: &Item| {
        let b = &item.1;
        b[1] >= 0.94 * height
            && geom::width(b) <= 0.6 * width
            && scale(&page.lines, item) <= 0.95 * em
            && b[1] - bottom >= 1.5 * em
            && !blocks.iter().any(|o| geom::intersects(b, o))
    };
    let found: Vec<Item> = open_items(page, 0, false).into_iter().filter(is_candidate).collect();
    let Some(bbox) = geom::hull(found.iter().map(|(_, b)| b)) else { return };
    let centers = || found.iter().map(|(_, b)| geom::center_y(b));
    let spread = geom::largest(centers()).unwrap_or(0.0) - geom::smallest(centers()).unwrap_or(0.0);
    if geom::width(&bbox) <= 0.6 * width
        && (geom::center_x(&bbox) - 0.5 * width).abs() <= 0.08 * width
        && spread <= 0.4 * em
    {
        found.iter().for_each(|(id, _)| page.lines[*id].kind = Some(Kind::Footer));
    }
}

/// Images at the top that are on at least three pages close to each other.
pub fn classify_repeated_images(pages: &mut [Page]) {
    struct Candidate {
        page: usize,
        block: usize,
        bbox: BBox,
        angle: i32,
    }
    let mut candidates: Vec<Candidate> = Vec::new();
    for (i, page) in pages.iter().enumerate().skip(1) {
        let [width, height] = page.size;
        for (block, b) in page.blocks.iter().enumerate().filter(|(_, b)| b.kind == Kind::Image) {
            if let Some([x0, y0, x1, y1]) = geom::clip(b.bbox, page.size).filter(|c| c[3] <= 0.12 * height) {
                let bbox = [x0 / width, y0 / height, x1 / width, y1 / height];
                candidates.push(Candidate { page: i, block, bbox, angle: b.angle });
            }
        }
    }
    if candidates.len() < 3 {
        return;
    }
    let is_same = |a: &BBox, b: &BBox| {
        let is_near = |x: f64, y: f64| x.min(y) > 0.0 && x.max(y) / x.min(y) <= 1.1;
        let common = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
        let all = geom::area(a) + geom::area(b) - common;
        is_near(geom::width(a), geom::width(b))
            && is_near(geom::height(a), geom::height(b))
            && all > 0.0
            && common / all >= 0.9
    };
    let joins = |i: usize, j: usize| {
        let (a, b) = (&candidates[i], &candidates[j]);
        (1..=2).contains(&(b.page - a.page)) && a.angle == b.angle && is_same(&a.bbox, &b.bbox)
    };
    let groups = crate::merging::components(candidates.len(), joins);
    for group in groups {
        let on: BTreeSet<usize> = group.iter().map(|i| candidates[*i].page).collect();
        if on.len() >= 3 {
            for i in group {
                pages[candidates[i].page].blocks[candidates[i].block].kind = Kind::Header;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_numbers() {
        assert_eq!(page_number("Page 12 of 30"), Some(12));
        assert_eq!(page_number("- xiv -"), Some(14));
        assert_eq!(page_number("第二十三页"), Some(23));
        assert_eq!(page_number("一〇五"), Some(105));
        assert_eq!(page_number("12 pages"), None);
    }

    #[test]
    fn text_that_repeats_by_chance() {
        assert!(is_reference("2019; 5") && is_reference("(3.1)") && is_reference("2.4.1"));
        assert_eq!(normalize("Chapter 12  Methods"), normalize("Chapter 13 Methods"));
    }
}

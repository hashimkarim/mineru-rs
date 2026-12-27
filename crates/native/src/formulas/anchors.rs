//! Formulas in one column of text: whole lines, and the parts around a number
//! at the column's right side.

use std::collections::{BTreeSet, HashMap};

use docvortex_core::rule_text;
use pyext::re;

use super::text;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Id, Item, Line, Lines, Signature};

/// A column of text with what is usual in it.
pub(super) struct Column<'a> {
    pub lines: &'a Lines,
    pub lane: &'a Lane,
    /// The usual height of the page's lines.
    pub em: f64,
    /// The font of its text.
    pub font: Option<&'a Signature>,
}

#[derive(Clone, Copy, Debug)]
pub(super) struct Anchor {
    pub item: Item,
    /// It stands above or below the text of the column.
    is_detached: bool,
    /// Several numbers follow each other.
    is_repeated: bool,
}

fn style_scale(line: &Line, bbox: &BBox) -> f64 {
    let own = if line.height != 0.0 { line.height } else { geom::height(bbox) };
    if line.is_scale_repaired && line.em > 0.0 { line.em } else { own }.max(0.1)
}

/// The font that most lines of the column's text have.
pub(super) fn body_font(lines: &Lines, lane: &Lane, em: f64) -> Option<Signature> {
    let mut counts: HashMap<&Signature, usize> = HashMap::new();
    for item in &lane.items {
        let (line, bbox) = lines.row(item);
        let Some(font) = line.font.as_ref().filter(|_| line.font_coverage >= 0.75) else { continue };
        if geom::width(&bbox) >= 0.35 * lane.width().max(0.1)
            && (0.8 * em..=1.25 * em).contains(&lanes::scale(line, &bbox))
        {
            *counts.entry(font).or_default() += 1;
        }
    }
    counts.into_iter().max_by(|(a, x), (b, y)| x.cmp(y).then_with(|| a.cmp(b))).map(|(font, _)| font.clone())
}

/// Whether a line fits a number by its height.
fn is_beside((a, first): (&BBox, f64), (b, second): (&BBox, f64), is_detached: bool) -> bool {
    let shift = (geom::center_y(a) - geom::center_y(b)).abs();
    if is_detached {
        return a[3].min(b[3]) > a[1].max(b[1]) || shift <= first.max(second);
    }
    geom::overlap_y(a, b) >= 0.3 || shift <= 0.6 * first.max(second)
}

/// A line with a formula that is as wide as the column, beside its number.
pub(super) fn is_wide_member(anchor: &Line, member: &Line, bbox: &BBox, width: f64) -> bool {
    let own = geom::width(bbox);
    anchor.is_scale_repaired
        && text::lone_number(&anchor.text).is_some_and(text::is_number)
        && 0.75 * width < own
        && own <= 0.95 * width
        && text::has_operator(&member.text)
        && text::count_cjk(&crate::roles::without_formulas(&member.text)) < 4
        && !text::is_prose_prefix(&text::before_operator(&member.text).unwrap_or_else(|| {
            use unicode_normalization::UnicodeNormalization;
            member.text.nfkc().collect()
        }))
}

/// Whether two parts belong together by their distance.
fn are_connected((first, a): (&Line, &BBox), (second, b): (&Line, &BBox), tables: &[BBox]) -> bool {
    if first.angle != second.angle || lanes::crosses_table(&first.bbox, &second.bbox, tables) {
        return false;
    }
    let height = lanes::scale(first, a).max(lanes::scale(second, b));
    if geom::overlap_y(a, b) < 0.2 && geom::gap_y(a, b) > 0.6 * height {
        return false;
    }
    geom::overlap_x(a, b) > 0.0 || geom::gap_x(a, b) <= 1.5 * height
}

impl<'a> Column<'a> {
    fn width(&self) -> f64 {
        self.lane.width().max(0.1)
    }

    fn line(&self, item: &Item) -> &'a Line {
        &self.lines[item.0]
    }

    fn source(&self, item: &Item) -> i64 {
        self.lines[item.0].source
    }

    fn scale(&self, item: &Item) -> f64 {
        lanes::scale(self.line(item), &item.1)
    }

    fn others(&self, item: &Item) -> impl Iterator<Item = &'a Item> {
        let (lines, source) = (self.lines, self.source(item));
        self.lane.items.iter().filter(move |other| lines[other.0].source != source)
    }

    fn off_center(&self, bbox: &BBox) -> f64 {
        (geom::center_x(bbox) - 0.5 * (self.lane.left + self.lane.right)).abs()
    }

    /// The nearest rows above and below that `is_row` accepts.
    fn neighbors(&self, item: &Item, is_row: impl Fn(&Item) -> bool) -> Option<(&'a Item, &'a Item)> {
        let center = geom::center_y(&item.1);
        let y = |other: &&Item| geom::center_y(&other.1);
        let above = self.others(item).filter(|other| is_row(other) && y(other) < center);
        let below = self.others(item).filter(|other| is_row(other) && y(other) > center);
        Some((geom::first_max(above, y)?, geom::first_min(below, y)?))
    }

    /// The last line of a paragraph with a hanging indent.
    fn is_hanging_tail(&self, item: &Item) -> bool {
        let line = self.line(item);
        let b = &item.1;
        let Some((above, below)) = self.neighbors(item, |_| true).filter(|_| line.font.is_some()) else {
            return false;
        };
        let (a, c) = (&above.1, &below.1);
        let pitches = 0.65 * self.em..=1.6 * self.em;
        self.line(above).font == line.font
            && (a[0] - b[0]).abs() <= 0.5 * self.em
            && geom::width(b) <= 0.9 * geom::width(a)
            && pitches.contains(&(geom::center_y(b) - geom::center_y(a)))
            && pitches.contains(&(geom::center_y(c) - geom::center_y(b)))
            && c[0] <= b[0] - 1.5 * self.em
            && geom::width(c) >= 0.75 * self.width()
    }

    /// A line that holds a formula and its number.
    pub fn is_numbered_line(&self, item: &Item) -> bool {
        let (line, bbox) = (self.line(item), &item.1);
        let Some((prefix, marker)) = text::split_number(&line.text).filter(|_| line.is_scale_repaired) else {
            return false;
        };
        let width = self.width();
        !prefix.is_empty()
            && text::is_number(marker)
            && text::has_operator(prefix)
            && (0.12..=0.98).contains(&(geom::width(bbox) / width))
            && self.off_center(bbox) <= 0.2 * width
            && geom::height(bbox) <= 4.0 * self.em
            && !self.is_hanging_tail(item)
    }

    /// Such a line with the parts above and below that touch it.
    pub fn with_neighbors(&self, item: &Item, claimed: &BTreeSet<i64>, tables: &[BBox]) -> Vec<Item> {
        let narrow = |other: &Item| geom::width(&other.1) <= 1.5 * self.em;
        let is_free = |other: &&Item| {
            !claimed.contains(&self.source(other))
                && geom::width(&other.1) <= 0.35 * self.width()
                && !self.is_text(other)
                && !self.is_title(other)
        };
        let is_math = |other: &Item| {
            let line = self.line(other);
            text::has_operator(&line.text) || line.is_compact_formula || line.only_formula
        };
        let touches = |a: &Item, b: &Item| are_connected((self.line(a), &a.1), (self.line(b), &b.1), tables);
        let reach = item.1[0] - self.em..=item.1[2] + self.em;
        let is_own = |other: &&Item| {
            (is_math(other) || narrow(other) && reach.contains(&geom::center_x(&other.1))) && touches(item, other)
        };
        let mut members = vec![*item];
        members.extend(self.others(item).filter(is_free).filter(is_own));
        let mut sources: BTreeSet<i64> = members.iter().map(|m| self.source(m)).collect();
        loop {
            let before = members.len();
            for other in self.lane.items.iter().filter(is_free) {
                if !sources.contains(&self.source(other))
                    && members.iter().any(|member| touches(member, other))
                    && (is_math(other) || narrow(other))
                {
                    members.push(*other);
                    sources.insert(self.source(other));
                }
            }
            if members.len() == before {
                return members;
            }
        }
    }

    /// A line that is a formula without a number.
    pub fn is_plain_formula(&self, item: &Item) -> bool {
        if self.line(item).is_compact_formula && !self.has_number_beside(item) && self.is_lone_cluster(item) {
            return true;
        }
        self.is_lone_formula(item)
    }

    fn has_number_beside(&self, item: &Item) -> bool {
        self.others(item).any(|other| {
            other.1[0] > geom::center_x(&item.1)
                && (geom::center_y(&other.1) - geom::center_y(&item.1)).abs() <= 2.5 * self.em
                && text::lone_number(&self.line(other).text).is_some()
        })
    }

    fn is_body_height(&self, item: &Item) -> bool {
        (0.8 * self.em..=1.25 * self.em).contains(&self.scale(item))
    }

    fn is_lone_cluster(&self, item: &Item) -> bool {
        let (bbox, width) = (&item.1, self.width());
        if geom::width(bbox) > 0.6 * width || geom::height(bbox) > 3.0 * self.em {
            return false;
        }
        let is_indented = (0.03..=0.25).contains(&((bbox[0] - self.lane.left) / width))
            && (self.lane.right - bbox[2]) / width >= 0.35;
        if self.off_center(bbox) / width > 0.2 && !is_indented {
            return false;
        }
        let is_body = |other: &Item| geom::width(&other.1) >= 0.45 * width && self.is_body_height(other);
        self.neighbors(item, is_body).is_some_and(|(above, below)| self.are_within(item, above, below, 8.0))
    }

    fn are_within(&self, item: &Item, above: &Item, below: &Item, ems: f64) -> bool {
        let center = geom::center_y(&item.1);
        center - geom::center_y(&above.1) <= ems * self.em && geom::center_y(&below.1) - center <= ems * self.em
    }

    fn is_lone_formula(&self, item: &Item) -> bool {
        let (line, bbox, width) = (self.line(item), &item.1, self.width());
        let Some(font) = self.font else { return false };
        if line.is_compact_formula
            || line.font.as_ref().is_none_or(|own| own == font)
            || line.font_coverage >= 0.75
            || !text::has_operator(&line.text)
            || !(0.15 * width..=0.8 * width).contains(&geom::width(bbox))
            || self.off_center(bbox) > 0.08 * width
            || geom::height(bbox) > 1.8 * self.em
            || self.is_hanging_tail(item)
        {
            return false;
        }
        let center = geom::center_y(bbox);
        let is_numbered = |other: &Item| {
            (geom::center_y(&other.1) - center).abs() <= 4.0 * self.em
                && text::lone_number(&self.line(other).text).is_some()
        };
        if self.others(item).any(is_numbered) || self.has_punctuated_number(item) {
            return false;
        }
        let is_body = |other: &Item| {
            let line = self.line(other);
            line.font.as_ref() == Some(font)
                && line.font_coverage >= 0.75
                && geom::width(&other.1) >= 0.45 * width
                && self.is_body_height(other)
        };
        self.neighbors(item, is_body).is_some_and(|(above, below)| self.are_within(item, above, below, 4.0))
    }

    /// Whether a number after a comma or the like stands beside the line.
    fn has_punctuated_number(&self, item: &Item) -> bool {
        let b = &item.1;
        self.others(item).any(|other| {
            let o = &other.1;
            let Some((prefix, _)) = text::split_number(&self.line(other).text) else { return false };
            let prefix = pyext::strip(prefix);
            !prefix.is_empty()
                && prefix.chars().count() <= 3
                && !prefix.chars().any(pyext::is_alnum)
                && o[0] >= b[2] - 0.5 * self.em
                && (o[1].max(b[1]) - o[3].min(b[3])).max(0.0) <= 0.75 * self.em
                && (o[0] - b[2]).max(0.0) <= 4.0 * self.em
        })
    }

    // ---- numbers at the right side ----

    /// Where the text of the column begins and ends.
    fn text_range(&self) -> Option<(f64, f64)> {
        let is_long = |item: &&Item| geom::width(&item.1) >= (4.0 * self.scale(item)).max(0.35 * self.width());
        let mut rows: Vec<&Item> = self.lane.items.iter().filter(is_long).collect();
        rows.sort_by(|a, b| geom::by_top(&a.1, &b.1));
        if rows.len() < 3 {
            return None;
        }
        let is_close = |a: &Item, b: &Item| b.1[1] - a.1[3] <= 1.5 * self.em;
        let is_dense = |i: &usize| {
            *i > 0 && is_close(rows[i - 1], rows[*i]) || *i + 1 < rows.len() && is_close(rows[*i], rows[i + 1])
        };
        let dense: Vec<&Item> = (0..rows.len()).filter(is_dense).map(|i| rows[i]).collect();
        if dense.len() < 3 {
            return None;
        }
        let top = geom::smallest(dense.iter().map(|item| item.1[1]))?;
        Some((top, geom::largest(dense.iter().map(|item| item.1[3]))?))
    }

    fn repeated_numbers(&self, range: Option<(f64, f64)>) -> Vec<Anchor> {
        let is_number = |item: &&Item| {
            (self.lane.right - item.1[2]).abs() <= (0.02 * self.width()).max(3.0)
                && text::lone_number(&self.line(item).text).is_some()
        };
        let markers: Vec<&Item> = self.lane.items.iter().filter(is_number).collect();
        let mut anchors = Vec::new();
        for item in &markers {
            let y = geom::center_y(&item.1);
            let is_near = |other: &&Item| {
                self.source(other) != self.source(item) && (geom::center_y(&other.1) - y).abs() <= 6.0 * self.em
            };
            if !markers.iter().any(is_near) {
                continue;
            }
            let height = self.scale(item);
            let is_peer = |other: &&Item| {
                geom::center_x(&other.1) < item.1[0]
                    && is_beside((&item.1, height), (&other.1, self.scale(other)), true)
            };
            let peers: Vec<&Line> = self.others(item).filter(is_peer).map(|other| self.line(other)).collect();
            let is_math = |l: &&Line| l.only_formula || l.is_compact_formula || l.font_coverage < 0.75;
            if peers.len() < 2 || !peers.iter().any(is_math) {
                continue;
            }
            let is_detached = range.is_none_or(|(top, bottom)| y < top || y > bottom);
            anchors.push(Anchor { item: **item, is_detached, is_repeated: true });
        }
        anchors
    }

    /// The numbers, and short lines like them, that formulas are looked for
    /// around.
    pub fn anchors(&self) -> Vec<Anchor> {
        let range = self.text_range();
        let mut anchors = self.repeated_numbers(range);
        let Some((top, bottom)) = range else { return self.distinct(anchors) };
        let repeated: BTreeSet<i64> = anchors.iter().map(|a| self.source(&a.item)).collect();
        let width = self.width();
        for item in &self.lane.items {
            let (line, bbox) = (self.line(item), &item.1);
            if repeated.contains(&line.source) {
                continue;
            }
            let (height, own) = (self.scale(item), geom::width(bbox));
            let is_short = own <= (4.0 * height).max(0.12 * width);
            let has_number = text::split_number(&line.text).is_some();
            let is_wide = has_number
                && own <= 0.75 * width
                && self.font.is_some()
                && (line.font.as_ref() != self.font || line.font_coverage < 0.75);
            if !is_short && !is_wide {
                continue;
            }
            let row: Vec<Id> = match line.row {
                Some(_) => {
                    let is_part = |id: &Id| {
                        let other = &self.lines[*id];
                        other.row == line.row && (line.split_from_row || other.split_from_row)
                    };
                    self.lane.items.iter().map(|(id, _)| *id).filter(is_part).collect()
                }
                None => Vec::new(),
            };
            let is_other = |id: &Id| {
                let other = &self.lines[*id];
                other.source != line.source
                    && (other.font_coverage < 0.75 || self.font.is_some() && other.font.as_ref() != self.font)
            };
            if row.len() >= 3 && !row.iter().any(is_other)
                || self.row_goes_on(line, &row)
                || (self.lane.right - bbox[2]).abs() > (0.02 * width).max(3.0)
            {
                continue;
            }
            let y = geom::center_y(bbox);
            let is_below = bottom < y && y <= bottom + 6.0 * self.em;
            let is_above = top - 6.0 * self.em <= y && y < top;
            if !(top..=bottom).contains(&y) && !is_below && !is_above {
                continue;
            }
            let is_detached = is_below || is_above;
            let is_peer = |other: &&Item| {
                let is_wide = is_wide_member(line, self.line(other), &other.1, width);
                (geom::width(&other.1) <= 0.75 * width || is_wide)
                    && geom::center_x(&other.1) < bbox[0]
                    && is_beside((bbox, height), (&other.1, self.scale(other)), is_detached || is_wide)
            };
            let peers: Vec<&Item> = self.others(item).filter(is_peer).collect();
            if is_short && !has_number {
                let is_text = |peer: &&Item| {
                    let other = self.line(peer);
                    re!(r"^\d+[.,]?\Z").is_match(pyext::strip(&other.text)) && other.font == line.font
                        || text::has_prose(&other.text) && !text::has_operator(&other.text)
                };
                if re!(r"^[A-Za-z]{3,}[.,]?\Z").is_match(pyext::strip(&line.text))
                    && line.font_coverage >= 0.75
                    && !peers.is_empty()
                    && peers.iter().all(is_text)
                    || peers.iter().any(|peer| geom::overlap_x(bbox, &peer.1) >= 0.5)
                    || !peers.iter().any(|peer| bbox[0] - peer.1[2] >= (0.1 * height).max(0.5))
                {
                    continue;
                }
            }
            if !peers.is_empty() {
                anchors.push(Anchor { item: *item, is_detached, is_repeated: false });
            }
        }
        self.distinct(anchors)
    }

    /// Of numbers on one row the one furthest right.
    fn distinct(&self, mut anchors: Vec<Anchor>) -> Vec<Anchor> {
        let y = |a: &Anchor| geom::center_y(&a.item.1);
        anchors.sort_by(|a, b| geom::order(y(a), y(b)).then(geom::order(-a.item.1[2], -b.item.1[2])));
        let mut out: Vec<Anchor> = Vec::new();
        for anchor in anchors {
            match out.last_mut().filter(|last| (y(&anchor) - y(last)).abs() <= (0.35 * self.em).max(1.5)) {
                Some(last) => {
                    let (a, b) = (&anchor.item.1, &last.item.1);
                    if (a[2], -a[0]) > (b[2], -b[0]) {
                        *last = anchor;
                    }
                }
                None => out.push(anchor),
            }
        }
        out
    }

    /// Whether the runs of a row are text that goes on in the next row.
    fn row_goes_on(&self, line: &Line, row: &[Id]) -> bool {
        if row.len() < 3 || line.row.is_none() {
            return false;
        }
        let sources: BTreeSet<i64> = row.iter().map(|id| self.lines[*id].source).collect();
        let parts: Vec<&Item> = self.lane.items.iter().filter(|item| sources.contains(&self.source(item))).collect();
        let Some(whole) = geom::hull(parts.iter().map(|item| &item.1)).filter(|_| parts.len() >= 3) else {
            return false;
        };
        let (em, width) = (self.em, self.width());
        if geom::width(&whole) < 0.75 * width {
            return false;
        }
        let is_word =
            |l: &Line| re!(r"^[A-Za-z]{4,}[.,]?\Z").is_match(pyext::strip(&l.text)) && text::has_prose(&l.text);
        let y = |item: &&Item| geom::center_y(&item.1);
        if (whole[0] - self.lane.left).abs() <= 0.75 * em
            && is_word(line)
            && !parts.iter().any(|item| text::has_operator(&self.line(item).text))
        {
            let is_plain =
                |item: &&&Item| is_word(self.line(item)) && (0.75 * em..=1.3 * em).contains(&self.scale(item));
            let words: Vec<f64> = parts.iter().filter(is_plain).map(y).collect();
            let spread = geom::largest(words.iter().copied()).zip(geom::smallest(words.iter().copied()));
            let is_near_math = |item: &Item| {
                let (other, b) = (self.line(item), &item.1);
                !sources.contains(&other.source)
                    && other.row != line.row
                    && (geom::center_y(b) - geom::center_y(&whole)).abs() >= 0.5 * em
                    && (whole[1] - b[3]).max(b[1] - whole[3]).max(0.0) <= 2.0 * em
                    && text::has_operator(&other.text)
            };
            if words.len() >= 3
                && spread.is_some_and(|(high, low)| high - low <= 0.25 * em)
                && self.lane.items.iter().any(is_near_math)
            {
                return true;
            }
        }
        let center = geom::median(parts.iter().map(y));
        let is_off =
            |item: &&Item| (y(item) - center).abs() > 0.25 * em || !(0.7 * em..=1.3 * em).contains(&self.scale(item));
        if parts.iter().any(is_off) {
            return false;
        }
        let is_below = |item: &&Item| !sources.contains(&self.source(item)) && y(item) > center + 0.5 * em;
        let below = self.lane.items.iter().filter(is_below);
        let next = below
            .reduce(|a, b| if geom::order(y(&b), y(&a)).then(geom::order(b.1[0], a.1[0])).is_lt() { b } else { a });
        next.is_some_and(|item| {
            let b = &item.1;
            geom::width(b) >= 0.6 * width
                && (b[0] - self.lane.left).abs() <= 0.75 * em
                && (0.75 * em..=1.3 * em).contains(&self.scale(item))
                && b[1] - whole[3] <= 1.25 * em
        })
    }

    // ---- the parts around a number ----

    fn body_scale(&self, is_flush: bool) -> f64 {
        let is_body = |item: &&Item| {
            geom::width(&item.1) >= 0.35 * self.width()
                && (!is_flush || (item.1[0] - self.lane.left).abs() <= (0.75 * self.em).max(3.0))
                && !text::has_operator(&self.line(item).text)
        };
        let scales: Vec<f64> =
            self.lane.items.iter().filter(is_body).map(|item| style_scale(self.line(item), &item.1)).collect();
        if scales.is_empty() { self.em } else { geom::median(scales) }
    }

    /// Whether the line is part of the column's text.
    fn is_text(&self, item: &Item) -> bool {
        let (line, bbox) = (self.line(item), &item.1);
        let (own, width) = (geom::width(bbox), self.width());
        let has_body_font = self.font.is_some() && line.font.as_ref() == self.font && line.font_coverage >= 0.75;
        if !line.is_scale_repaired {
            return has_body_font && own >= 0.3 * width && self.is_body_height(item);
        }
        if text::has_operator(&line.text) {
            return false;
        }
        let body = self.body_scale(false);
        let is_flush = (bbox[0] - self.lane.left).abs() <= (0.75 * body).max(3.0);
        (own >= 0.3 * width || is_flush && own >= 0.08 * width)
            && (0.75 * body..=1.35 * body).contains(&style_scale(line, bbox))
            && (has_body_font || is_flush)
    }

    fn is_title(&self, item: &Item) -> bool {
        let (line, bbox) = (self.line(item), &item.1);
        self.font.is_some()
            && line.font.is_some()
            && line.font.as_ref() != self.font
            && line.font_coverage >= 0.75
            && (1.1 * self.em..=1.6 * self.em).contains(&self.scale(item))
            && geom::width(bbox) >= 0.25 * self.width()
            && (bbox[0] - self.lane.left).abs() <= self.em
    }

    /// Whether the line is text above the formula.
    fn is_text_above(&self, item: &Item, anchor: &Anchor) -> bool {
        let (line, bbox) = (self.line(item), &item.1);
        let height = self.scale(item);
        let least = if anchor.is_repeated { 0.5 } else { 0.75 };
        if line.only_formula
            || geom::center_y(bbox) > geom::center_y(&anchor.item.1) - 0.2 * height.max(self.scale(&anchor.item))
            || (bbox[0] - self.lane.left).abs() > (0.75 * self.em).max(3.0)
        {
            return false;
        }
        if !line.is_scale_repaired && !self.line(&anchor.item).is_scale_repaired {
            return self.font.is_some()
                && line.font.as_ref() == self.font
                && line.font_coverage >= least
                && self.is_body_height(item);
        }
        if geom::width(bbox) < 0.08 * self.width() || text::has_operator(&line.text) {
            return false;
        }
        let body = self.body_scale(true);
        (0.75 * body..=1.35 * body).contains(&style_scale(line, bbox))
            && (self.font.is_none() || line.font.as_ref() == self.font || line.font_coverage <= least)
    }

    /// The parts of the formula whose number is given, between two heights.
    pub fn grow(&self, anchor: &Anchor, band: (f64, f64), claimed: &BTreeSet<i64>, tables: &[BBox]) -> Vec<Item> {
        let (line, bbox) = (self.line(&anchor.item), &anchor.item.1);
        let width = self.width();
        let is_wide = |item: &Item| is_wide_member(line, self.line(item), &item.1, width);
        let is_candidate = |item: &&Item| {
            let y = geom::center_y(&item.1);
            !claimed.contains(&self.source(item))
                && band.0 <= y
                && y <= band.1
                && (geom::width(&item.1) <= 0.8 * width || is_wide(item))
                && !self.is_text(item)
                && !self.is_title(item)
                && !self.is_text_above(item, anchor)
        };
        let candidates: Vec<Item> = self.lane.items.iter().filter(is_candidate).copied().collect();
        let height = self.scale(&anchor.item);
        let is_seed = |item: &&Item| {
            self.source(item) != line.source
                && geom::center_x(&item.1) < bbox[0]
                && is_beside((bbox, height), (&item.1, self.scale(item)), anchor.is_detached || is_wide(item))
                && !lanes::crosses_table(&line.bbox, &self.line(item).bbox, tables)
        };
        let mut items = vec![anchor.item];
        items.extend(candidates.iter().filter(is_seed));
        let seeds = items.len();
        if seeds == 1 {
            return Vec::new();
        }
        items.extend(&candidates);
        let mut numbers: HashMap<i64, i64> = HashMap::new();
        let mut record = |item: &Item| {
            let line = self.line(item);
            let next = numbers.len() as i64;
            let number = *numbers.entry(line.source).or_insert(next);
            // All lines of a column have one angle.
            (item.1, line.bbox, self.scale(item), 0, number)
        };
        let records: Vec<_> = items.iter().map(&mut record).collect();
        let more = rule_text::grow_formula_component(&records, seeds, tables);
        let mut members = items[..seeds].to_vec();
        members.extend(more.into_iter().map(|i| items[i]));
        members
    }

    // ---- text that is no formula ----

    fn before_operator_is_prose(&self, item: &Item) -> bool {
        text::before_operator(&self.line(item).text).is_some_and(|prefix| text::is_prose_prefix(&prefix))
    }

    /// Whether a formula is part of a line of text that begins at the left.
    pub fn has_left_prose(&self, members: &[Item]) -> bool {
        let is_flush = |item: &&Item| (item.1[0] - self.lane.left).abs() <= 0.75 * self.em;
        members.iter().filter(is_flush).any(|item| self.before_operator_is_prose(item)) || self.has_split_prose(members)
    }

    /// The same if the line's beginning is a part of its own.
    pub fn has_split_prose(&self, members: &[Item]) -> bool {
        members.iter().any(|item| {
            let b = &item.1;
            let is_beginning = |other: &Item| {
                let o = &other.1;
                other.0 != item.0
                    && (o[0] - self.lane.left).abs() <= 0.75 * self.em
                    && (0.0..=0.75 * self.em).contains(&(b[0] - o[2]))
                    && geom::overlap_y(b, o) >= 0.7
            };
            members.iter().any(is_beginning) && self.before_operator_is_prose(item)
        })
    }

    /// Whether the parts are a fraction with a number that stands apart from
    /// the text.
    pub fn is_numbered_fraction(&self, members: &[Item], rules: &[BBox]) -> bool {
        if members.len() < 3 || rules.is_empty() {
            return false;
        }
        let is_marker = |item: &&Item| text::lone_number(&self.line(item).text).is_some();
        let markers: Vec<&Item> = members.iter().filter(is_marker).collect();
        let [marker] = markers[..] else { return false };
        let width = self.width();
        if marker.1[2] < self.lane.right - (0.08 * width).max(3.0) || geom::width(&marker.1) > 0.12 * width {
            return false;
        }
        let body: Vec<&BBox> = members.iter().filter(|item| item.0 != marker.0).map(|(_, b)| b).collect();
        let Some(whole) = geom::hull(body.iter().copied()) else { return false };
        let sources: BTreeSet<i64> = members.iter().map(|item| self.source(item)).collect();
        let others = || self.lane.items.iter().filter(|item| !sources.contains(&self.source(item))).map(|(_, b)| b);
        let above = geom::largest(others().filter(|b| b[3] <= whole[1]).map(|b| b[3]));
        let below = geom::smallest(others().filter(|b| b[1] >= whole[3]).map(|b| b[1]));
        let (Some(above), Some(below)) = (above, below) else { return false };
        if (whole[1] - above).min(below - whole[3]) < 0.75 * self.em {
            return false;
        }
        rules.iter().any(|rule| {
            let own = geom::width(rule);
            let y = geom::center_y(rule);
            (3.0 * self.em..=0.75 * width).contains(&own)
                && (rule[2].min(whole[2]) - rule[0].max(whole[0])).max(0.0) >= 0.6 * own
                && body.iter().any(|b| geom::center_y(b) <= y - 0.1 * self.em)
                && body.iter().any(|b| geom::center_y(b) >= y + 0.1 * self.em)
        })
    }
}

/// Runs of one row that are a formula with its number, whose source is given.
pub(super) fn split_rows(lines: &Lines, ids: &[Id], tables: &[BBox], size: Size) -> Vec<(Vec<Item>, i64)> {
    let mut rows: Vec<((i32, i64), Vec<Id>)> = Vec::new();
    for id in ids {
        let line = &lines[*id];
        let Some(row) = line.row.filter(|_| line.split_from_row) else { continue };
        match rows.iter_mut().find(|(key, _)| *key == (line.angle, row)) {
            Some((_, members)) => members.push(*id),
            None => rows.push(((line.angle, row), vec![*id])),
        }
    }
    let mut out = Vec::new();
    for ((angle, _), members) in rows {
        if members.len() < 3 {
            continue;
        }
        let markers: Vec<Id> =
            members.iter().copied().filter(|id| text::lone_number(&lines[*id].text).is_some()).collect();
        let [marker] = markers[..] else { continue };
        if members.iter().any(|id| tables.iter().any(|t| geom::intersects(&lines[*id].bbox, t))) {
            continue;
        }
        let items = lines.items(&members, size);
        let body: Vec<&Item> = items.iter().filter(|(id, _)| *id != marker).collect();
        let Some(left) = items.iter().find(|(id, _)| *id == marker).map(|(_, b)| b[0]) else { continue };
        let Some(last) = geom::largest(body.iter().map(|(_, b)| geom::center_x(b))) else { continue };
        let em = geom::median(items.iter().map(|item| lanes::row_scale(lines.row(item))));
        let center = geom::median(items.iter().map(|(_, b)| geom::center_y(b)));
        if left <= last || items.iter().any(|(_, b)| (geom::center_y(b) - center).abs() > 0.75 * em) {
            continue;
        }
        let fonts: BTreeSet<&Signature> = body.iter().filter_map(|(id, _)| lines[*id].font.as_ref()).collect();
        let is_math = |(id, _): &&Item| lines[*id].is_compact_formula || lines[*id].font_coverage < 0.8;
        if fonts.len() < 2 && !body.iter().any(is_math) {
            continue;
        }
        let Some(whole) = geom::hull(body.iter().map(|(_, b)| b)) else { continue };
        let limit = (0.65 * geom::width(&whole).max(0.1)).max(3.0 * em);
        let is_fragment = |id: &Id| {
            let b = geom::upright(&lines[*id].bbox, size, angle);
            !members.contains(id)
                && lines[*id].angle == angle
                && (b[1].max(whole[1]) - b[3].min(whole[3])).max(0.0) <= 0.75 * em
                && geom::width(&b) <= limit
                && (b[0].max(whole[0]) - b[2].min(whole[2])).max(0.0) <= em
        };
        if ids.iter().any(is_fragment) {
            continue;
        }
        let all = geom::hull(items.iter().map(|(_, b)| b)).unwrap_or(whole);
        if !super::is_in_margin(&all, geom::upright_size(size, angle)[1]) {
            out.push((items, lines[marker].source));
        }
    }
    out
}

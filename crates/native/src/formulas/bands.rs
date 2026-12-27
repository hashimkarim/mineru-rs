//! Formulas found as bands of the page: beside a number, between lines of
//! text, or as rows with their signs in one column.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::{Equation, Finder, block_of, center_gap, equation, inked, text};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::layout::Layout;
use crate::model::{Char, Id, Item, Line, Lines, Row, Rule};

/// The lines that are joined directly or through others, from the first on in
/// the order in which they are reached.
fn grown(count: usize, joins: impl Fn(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut pending: BTreeSet<usize> = (0..count).collect();
    let mut out = Vec::new();
    while let Some(seed) = pending.pop_first() {
        let (mut group, mut frontier) = (vec![seed], vec![seed]);
        while let Some(current) = frontier.pop() {
            let near: Vec<usize> = pending.iter().copied().filter(|other| joins(current, *other)).collect();
            pending.retain(|other| !near.contains(other));
            frontier.extend(&near);
            group.extend(&near);
        }
        out.push(group);
    }
    out
}

/// Whether a band that was found anew adds nothing to the formulas around it.
fn is_enclosed(band: &Equation, overlaps: &[&Equation]) -> bool {
    let core = band.core();
    let proposed: BTreeSet<i64> = band.members.iter().copied().collect();
    let encloses = |e: &&&Equation| {
        let old = e.core();
        old[0] <= core[0] + 1.0 && old[1] <= core[1] + 1.0 && old[2] >= core[2] - 1.0 && old[3] >= core[3] - 1.0
    };
    let around: Vec<&&Equation> = overlaps.iter().filter(encloses).collect();
    if around.is_empty() {
        return false;
    }
    let tags = re!(r"\\tag\{[^}]+\}").find_all(&band.block.content);
    let [tag] = tags[..] else { return true };
    let within = |e: &Equation| !e.members.is_empty() && e.members.iter().all(|m| proposed.contains(m));
    let is_smaller = |e: &&&Equation| {
        let own: BTreeSet<i64> = e.members.iter().copied().collect();
        within(e) && own.len() < proposed.len() && e.block.content.matches(tag).count() == 1
    };
    let count: usize = overlaps.iter().map(|e| e.block.content.matches(r"\tag{").count()).sum();
    !(overlaps.iter().all(|e| within(e)) && around.iter().all(is_smaller) && count == 1)
}

impl Finder<'_> {
    /// Formulas between lines of text that have formulas inside them too.
    pub(super) fn find_mixed(&mut self) {
        let size = self.page.size;
        let free = self.free();
        let angles: BTreeSet<i32> = free.iter().map(|id| self.lines[*id].angle).collect();
        let mut taken: BTreeSet<i64> = BTreeSet::new();
        let mut found = Vec::new();
        for angle in angles {
            let is_plain = |id: &Id| {
                let line = &self.lines[*id];
                line.angle == angle && line.kind.is_none() && !line.in_formula_paragraph
            };
            let ids: Vec<Id> = free.iter().copied().filter(is_plain).collect();
            let items = self.lines.items(&ids, size);
            let width = geom::upright_size(size, angle)[0];
            let mut barriers: Vec<&Item> =
                items.iter().filter(|item| text::is_prose_prefix(&self.lines[item.0].text)).collect();
            let body: Vec<&Item> = barriers.iter().copied().filter(|(_, b)| geom::width(b) >= 0.5 * width).collect();
            if body.iter().filter(|(id, _)| self.lines[*id].font_coverage < 0.75).count() < 2 {
                continue;
            }
            let em = geom::median(body.iter().map(|item| lanes::row_scale(self.lines.row(item))));
            let left = geom::median(body.iter().map(|(_, b)| b[0]));
            let right = geom::median(body.iter().map(|(_, b)| b[2]));
            let own = right - left;
            barriers.retain(|(id, b)| geom::width(b) >= 0.5 * own || text::count_cjk(&self.lines[*id].text) >= 2);
            barriers.sort_by(|a, b| geom::order(a.1[1], b.1[1]));
            for pair in barriers.windows(2) {
                let [above, below] = pair else { unreachable!() };
                let (top, bottom) = (above.1[3], below.1[1]);
                if !(0.6 * em..=8.0 * em).contains(&(bottom - top)) {
                    continue;
                }
                let is_between = |(id, b): &&Item| {
                    let source = self.lines[*id].source;
                    source != self.lines[above.0].source
                        && source != self.lines[below.0].source
                        && !taken.contains(&source)
                        && b[1] >= top - 0.2 * em
                        && b[3] <= bottom + 0.2 * em
                        && b[0] >= left
                        && b[2] <= right
                };
                let members: Vec<Item> = items.iter().filter(is_between).copied().collect();
                let Some(whole) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
                let texts: Vec<&str> = members.iter().map(|(id, _)| self.lines[*id].text.as_str()).collect();
                let text = texts.join(" ");
                let is_on_table = |(id, _): &Item| {
                    let b = &self.lines[*id].bbox;
                    self.page.tables.iter().any(|t| geom::share_of_smaller(b, t) > 0.0)
                };
                if !text.contains(['=', '∑', '∫', '√', '≤', '≥', '<', '>'])
                    || text::count_cjk(&text) >= 2
                    || re!(r"\b[A-Za-z]{4,}\b").count(&text) >= 2
                    || !(0.15 * own..=0.8 * own).contains(&geom::width(&whole))
                    || (geom::center_x(&whole) - 0.5 * (left + right)).abs() > 0.1 * own
                    || members.iter().any(is_on_table)
                {
                    continue;
                }
                let first = self.lines[members[0].0].source;
                if let Some(new) = equation(self.lines, &members, size, angle, Some(first)) {
                    taken.extend(&new.members);
                    found.push(new);
                }
            }
        }
        self.found.extend(found);
        self.claimed.extend(taken);
    }

    /// Formulas in the middle of the page beside their numbers.
    pub(super) fn find_beside_numbers(&mut self) {
        let size = self.page.size;
        let width = size[0];
        let free = self.free();
        let mut taken: BTreeSet<i64> = BTreeSet::new();
        for id in &free {
            let marker = &self.lines[*id];
            if !marker.is_upright() || !text::is_led_number(&marker.text) {
                continue;
            }
            let em = marker.height.max(1.0);
            let is_left = |other: &Id| {
                let line = &self.lines[*other];
                let gap = marker.bbox[0] - line.bbox[2];
                other != id
                    && line.is_upright()
                    && line.kind.is_none()
                    && !taken.contains(&line.source)
                    && center_gap(&line.bbox, &marker.bbox) <= 0.65 * em
                    && gap > 0.0
                    && gap <= 16.0 * em
            };
            let members: Vec<Item> =
                free.iter().filter(|other| is_left(other)).map(|other| (*other, self.lines[*other].bbox)).collect();
            let Some(whole) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
            let mut sorted = members.clone();
            sorted.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
            let texts: Vec<&str> = sorted.iter().map(|(id, _)| self.lines[*id].text.as_str()).collect();
            let text = texts.join(" ");
            if !text.contains('=')
                || !text.contains(['+', '−', '*', '/', '×', '÷', '-'])
                || re!(r"[\u3400-\u9fff]|[A-Za-z]{4,}").is_match(&text)
                || !(0.08 * width..=0.6 * width).contains(&geom::width(&whole))
                || (geom::center_x(&whole) - 0.5 * width).abs() > 0.2 * width
                || geom::height(&whole) > 2.0 * em
                || self.page.tables.iter().any(|t| geom::intersects(&whole, t))
            {
                continue;
            }
            let first = self.lines[members[0].0].source;
            if let Some(new) = equation(self.lines, &members, size, 0, Some(first)) {
                taken.extend(&new.members);
                self.found.push(new);
            }
        }
        self.claimed.extend(taken);
    }

    /// Finds the formulas beside numbers once more in the columns of the text
    /// and puts them in the place of parts found before.
    pub(super) fn find_bands(&mut self) {
        let mut in_bands: BTreeSet<i64> = BTreeSet::new();
        for band in self.bands() {
            let core = band.core();
            let is_covered = |i: &usize| geom::share_of_smaller(&core, &self.found[*i].core()) >= 0.5;
            let places: Vec<usize> = (0..self.found.len()).filter(is_covered).collect();
            let overlaps: Vec<&Equation> = places.iter().map(|i| &self.found[*i]).collect();
            if is_enclosed(&band, &overlaps) {
                continue;
            }
            let mut sources: BTreeSet<i64> = band.members.iter().copied().collect();
            sources.extend(overlaps.iter().flat_map(|e| &e.members));
            let members = inked(self.lines, self.ids, |source| sources.contains(&source));
            let Some(joined) = equation(self.lines, &members, self.page.size, 0, band.members.last().copied()) else {
                continue;
            };
            self.remove(&places);
            self.found.push(joined);
            self.claimed.extend(&sources);
            in_bands.extend(sources);
        }
        self.text.retain(|id| !in_bands.contains(&self.lines[*id].source));
    }

    fn bands(&self) -> Vec<Equation> {
        let (lines, size) = (&*self.lines, self.page.size);
        let is_text = |id: &Id| {
            let line = &lines[*id];
            line.is_upright() && line.text.chars().count() >= 25 && self.facts.words.contains(id)
        };
        let prose: Vec<Id> = self.ids.iter().copied().filter(is_text).collect();
        let layout = Layout::new(lines, &prose, size, 0, self.page.tables);
        let mut taken: BTreeSet<i64> = BTreeSet::new();
        let mut found = Vec::new();
        for lane in &layout.lanes {
            let em = geom::median(lane.items.iter().map(|item| lanes::row_scale(lines.row(item))));
            let is_local = |id: &Id| {
                let line = &lines[*id];
                line.is_upright()
                    && line.paragraph.is_none()
                    && line.kind.is_none()
                    && lane.left - em <= line.bbox[0]
                    && line.bbox[2] <= lane.right + em
            };
            let local: Vec<Id> = self.ids.iter().copied().filter(is_local).collect();
            let body: Vec<bool> = local.iter().map(|id| self.is_body(*id, lane)).collect();
            let markers: Vec<Id> = local.iter().copied().filter(|id| is_marker(&lines[*id], lane.right, em)).collect();
            for marker in &markers {
                let source = lines[*marker].source;
                if taken.contains(&source) {
                    continue;
                }
                let number = lines[*marker].ink_or_box();
                let is_near = |(id, is_body): &(&Id, &bool)| {
                    let b = lines[**id].ink_or_box();
                    !**is_body
                        && !markers.contains(id)
                        && !taken.contains(&lines[**id].source)
                        && b[3] >= number[1] - 4.5 * em
                        && b[1] <= number[3] + 1.1 * em
                };
                let near: Vec<Item> =
                    local.iter().zip(&body).filter(is_near).map(|(id, _)| (*id, lines[*id].ink_or_box())).collect();
                let joins = |a: usize, b: usize| {
                    let (a, b) = (&near[a].1, &near[b].1);
                    geom::gap_y(a, b) <= 0.8 * em && geom::overlap_x(a, b) > 0.1
                        || geom::gap_x(a, b) <= 3.0 * em && geom::overlap_y(a, b) > 0.15
                };
                let mut candidates: Vec<(f64, Vec<Item>)> = Vec::new();
                for group in grown(near.len(), joins) {
                    let members: Vec<Item> = group.into_iter().map(|i| near[i]).collect();
                    let Some(b) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
                    let gap = (number[1] - b[3]).max(b[1] - number[3]).max(0.0);
                    let is_on_row =
                        |(id, is_body): (&Id, &bool)| *is_body && geom::overlap_y(&b, &lines[*id].ink_or_box()) > 0.1;
                    if b[2] >= number[0] + em && b[3] > number[1]
                        || geom::width(&b) < 3.0 * em
                        || gap > 2.0 * em
                        || geom::height(&b) > 6.0 * em
                        || self.page.tables.iter().any(|t| geom::intersects(&b, t))
                        || local.iter().zip(&body).any(is_on_row)
                        || !self.is_math(&members, &b, em)
                    {
                        continue;
                    }
                    candidates.push((gap, members));
                }
                candidates.sort_by(|a, b| geom::order(a.0, b.0));
                if let [first, second, ..] = &candidates[..]
                    && (first.0 - second.0).abs() < 0.25 * em
                {
                    continue;
                }
                let Some((_, mut members)) = candidates.into_iter().next() else { continue };
                members.push((*marker, number));
                if let Some(new) = equation(lines, &members, size, 0, Some(source)) {
                    taken.extend(&new.members);
                    found.push(new);
                }
            }
        }
        found
    }

    /// Whether the line is part of the text.
    fn is_body(&self, id: Id, lane: &Lane) -> bool {
        let line = &self.lines[id];
        let text = &line.text;
        if !text::has_prose(text) {
            return false;
        }
        let words = re!(r"\b[A-Za-z]{3,}\b").count(text);
        if words >= 2 && line.font_coverage >= 0.75 && !self.facts.operators.contains(&id) {
            return true;
        }
        self.facts.words.contains(&id)
            && (geom::width(&line.bbox) >= 0.6 * lane.width()
                || words >= 3
                || text::count_cjk(text) >= 3
                || re!(r"(?i)\b(?:where|with|when|which|the|this|these|is|are|from|that|then)\b").is_match(text))
    }

    /// Whether the parts look like a formula by their signs or their shape.
    fn is_math(&self, members: &[Item], b: &BBox, em: f64) -> bool {
        let is_symbols = |(id, _): &Item| {
            let line = &self.lines[*id];
            line.font.as_ref().is_some_and(|font| font.flags & 64 != 0 || line.font_coverage < 0.75)
                && !text::has_prose(&line.text)
                && re!(r"\b[A-Za-z]{1,2}\b").count(&line.text) >= 3
        };
        let is_bar = |rule: &Rule| {
            let r = &rule.bbox;
            rule.is_horizontal && b[0] <= r[0] && r[0] < r[2] && r[2] <= b[2] && b[1] < r[1] && r[1] < b[3]
        };
        members.iter().any(|(id, _)| self.facts.operators.contains(id))
            || self.page.rules.iter().any(is_bar)
            || members.iter().any(is_symbols)
            || (members.len() >= 3 || members.iter().any(|(id, _)| self.lines[*id].is_compact_formula))
                && geom::height(b) >= 1.3 * em
    }

    /// Adds what a formula ends with, such as ", n = 1, 2".
    pub(super) fn attach_domains(&mut self) {
        let lines = &*self.lines;
        let is_start = |id: &Id| {
            let line = &lines[*id];
            line.is_upright()
                && line.kind.is_none()
                && !self.claimed.contains(&line.source)
                && pyext::lstrip(&line.text).starts_with(',')
        };
        let starts: Vec<Id> = self.ids.iter().copied().filter(is_start).collect();
        if starts.is_empty() || self.found.is_empty() {
            return;
        }
        let prose: Vec<Id> = self.ids.iter().copied().filter(|id| self.facts.words.contains(id)).collect();
        let barriers = self.page.tables;
        let layout = Layout::new(lines, &prose, self.page.size, 0, barriers);
        for start in starts {
            let first = &lines[start];
            if self.claimed.contains(&first.source) {
                continue;
            }
            let mut parts = vec![first];
            if pyext::strip(&first.text) == "," {
                let is_right = |l: &&Line| l.bbox[0] >= first.bbox[2] && geom::overlap_y(&l.bbox, &first.bbox) >= 0.5;
                let right = self.ids.iter().map(|id| &lines[*id]).filter(is_right);
                let Some(tail) = geom::first_min(right, |l| l.bbox[0]) else { continue };
                if !tail.is_upright()
                    || tail.kind.is_some()
                    || self.claimed.contains(&tail.source)
                    || tail.bbox[0] - first.bbox[2] > 2.0 * geom::height(&tail.bbox)
                {
                    continue;
                }
                parts.push(tail);
            }
            let suffix = parts.iter().map(|l| pyext::strip(&l.text)).collect::<Vec<_>>().join(" ");
            if suffix.chars().count() > 48
                || !re!(r"[=∈≤≥≠…]|\.\.\.").is_match(&suffix)
                || !re!(r"^,\s*[^\W\d_][\w\s=∈≤≥≠….,+\-−()\[\]{}]*\Z").is_match(&suffix)
                || re!(r"[a-zA-Z]{3,}|\b[A-Za-z]+\s+[A-Za-z]+\b").is_match(&suffix)
            {
                continue;
            }
            let Some(bounds) = geom::hull(parts.iter().map(|l| &l.bbox)) else { continue };
            let is_owner = |equation: &Equation| {
                let core = equation.core();
                let gap = bounds[0] - core[2];
                if equation.block.angle != 0
                    || equation.members.is_empty()
                    || text::has_tag(&equation.block.content)
                    || !(-0.1..=geom::height(&bounds)).contains(&gap)
                    || geom::overlap_y(&core, &bounds) < 0.5
                    || layout.separates(&core, &bounds)
                {
                    return false;
                }
                let between = [core[2], bounds[1], bounds[2], bounds[3]];
                let is_other = |id: &Id| {
                    let line = &lines[*id];
                    !equation.holds(line.source)
                        && !parts.iter().any(|part| part.source == line.source)
                        && geom::intersects(&line.ink_or_box(), &between)
                };
                !barriers.iter().any(|b| geom::intersects(&between, b)) && !self.ids.iter().any(is_other)
            };
            let owners: Vec<usize> = (0..self.found.len()).filter(|i| is_owner(&self.found[*i])).collect();
            let [owner] = owners[..] else { continue };
            let equation = &mut self.found[owner];
            equation.block.content += " ";
            equation.block.content += &suffix;
            let inks: Vec<BBox> = parts.iter().map(|l| l.ink_or_box()).collect();
            equation.block.tight = geom::hull(inks.iter().chain([&equation.block.core()]));
            equation.block.bbox = geom::union(&equation.block.bbox, &bounds);
            equation.take(&parts, &mut self.claimed);
        }
    }
}

/// A short number between brackets, or signs read for them, at the column's
/// right side.
fn is_marker(line: &Line, right: f64, em: f64) -> bool {
    let text = pyext::strip(&line.text);
    let is_digit = |c: Option<char>| c.is_some_and(pyext::is_digit);
    (2..=8).contains(&text.chars().count())
        && !text.chars().any(pyext::is_space)
        && re!(r"\d").is_match(text)
        && !is_digit(text.chars().next())
        && !is_digit(text.chars().next_back())
        && (line.bbox[2] - right).abs() < 1.5 * em
        && geom::width(&line.bbox) <= 4.0 * em
        && (text::lone_number(text).is_some()
            || re!(r"^[^A-Za-z0-9][A-Za-z]?[.]?\d+(?:[.\-]\d+)*[^A-Za-z0-9]\Z").is_match(text))
}

/// Whether a line with a product of quantities is part of a paragraph whose
/// rows above and below are alike.
pub(super) fn is_wrapped_quantity(line: &Line, bbox: &BBox, rows: &[Row], em: f64) -> bool {
    if !re!(r"\d\s*×\s*\d").is_match(&line.text)
        || !text::has_words(&line.text)
        || line.text.contains(['=', '∑', '∫', '√', '≤', '≥', '<', '>'])
    {
        return false;
    }
    let y = |row: &&Row| geom::center_y(&row.1);
    let center = geom::center_y(bbox);
    let is_aligned = |row: &&Row| {
        !std::ptr::eq(row.0, line) && (row.1[0] - bbox[0]).abs() < 0.45 * em && (row.1[2] - bbox[2]).abs() < 0.75 * em
    };
    let above = geom::first_max(rows.iter().filter(is_aligned).filter(|row| y(row) < center), y);
    let below = geom::first_min(rows.iter().filter(is_aligned).filter(|row| y(row) > center), y);
    let (Some(above), Some(below)) = (above, below) else { return false };
    let pitches = (center - y(&above), y(&below) - center);
    let (low, high) = (pitches.0.min(pitches.1), pitches.0.max(pitches.1));
    let ends = |text: &str| pyext::rstrip(text).ends_with(['.', '!', '?', ';', ':']);
    0.75 * em < low
        && high < 1.75 * em
        && high < 1.25 * low
        && text::has_words(&above.0.text)
        && text::has_words(&below.0.text)
        && !ends(&above.0.text)
        && !ends(&line.text)
        && pyext::lstrip(&below.0.text).starts_with(|c: char| c.is_ascii_lowercase())
}

/// The rows of a derivation whose equals signs stand below each other, where
/// the file has several rows in one line. Returns their blocks and the lines
/// that are left.
pub fn derivation_rows(
    lines: &Lines,
    ids: &[Id],
    rules: &[Rule],
    barriers: &[BBox],
    size: Size,
) -> (Vec<Block>, Vec<Id>) {
    let none = || (Vec::new(), ids.to_vec());
    let bars: Vec<BBox> = rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox).collect();
    if bars.len() < 3 || ids.iter().filter(|id| lines[**id].text.contains('=')).count() < 3 {
        return none();
    }
    let em = geom::median(ids.iter().map(|id| lanes::scale(&lines[*id], &lines[*id].bbox)));
    let is_tall = |id: &Id| geom::height(&lines[*id].bbox) > 3.0 * em && lines[*id].chars.len() > 1;
    if !ids.iter().any(is_tall) {
        return none();
    }
    type Glyph<'a> = (&'a std::sync::Arc<Char>, BBox);
    let mut math: Vec<(&Line, Vec<Glyph>)> = Vec::new();
    let mut anchors: Vec<BBox> = Vec::new();
    for id in ids {
        let line = &lines[*id];
        if !line.is_upright() || line.kind.is_some() || text::is_prose_line(line) {
            continue;
        }
        let shown = line.chars.iter().filter(|c| c.has_text());
        let glyphs: Option<Vec<Glyph>> = shown.map(|c| Some((c, geom::coerce(c.tight?)?))).collect();
        let Some(glyphs) = glyphs.filter(|glyphs| !glyphs.is_empty()) else { continue };
        for (_, b) in glyphs.iter().filter(|(c, _)| c.text == "=") {
            let is_bar = |bar: &BBox| {
                (0.4 * em..=0.5 * size[0]).contains(&geom::width(bar))
                    && bar[0] > b[2]
                    && center_gap(bar, b) <= 0.4 * em
            };
            if bars.iter().any(is_bar) {
                anchors.push(*b);
            }
        }
        math.push((line, glyphs));
    }
    if anchors.len() < 3 {
        return none();
    }
    let vertical = rules.iter().filter(|r| !r.is_horizontal).map(|r| r.bbox);
    let barriers: Vec<BBox> = barriers.iter().copied().chain(vertical).collect();
    let mut claimed: BTreeSet<i64> = BTreeSet::new();
    let mut blocks = Vec::new();
    let mut sorted = anchors.clone();
    sorted.sort_by(|a, b| geom::order(a[1], b[1]).then(geom::order(a[0], b[0])));
    let mut by_center = anchors;
    by_center.sort_by(|a, b| geom::order(geom::center_y(a), geom::center_y(b)));
    'anchors: for anchor in sorted {
        let mut axis = vec![geom::center_y(&anchor)];
        for other in &by_center {
            let y = geom::center_y(other);
            if (other[0] - anchor[0]).abs() <= 0.5 * em && (2.2 * em..=5.0 * em).contains(&(y - axis[axis.len() - 1])) {
                axis.push(y);
            }
        }
        if axis.len() < 3 {
            continue;
        }
        // Each line's glyphs by the row they are closest to.
        let mut rows: Vec<Vec<(&Line, Vec<Glyph>, BBox)>> = vec![Vec::new(); axis.len()];
        let mut parts: BTreeMap<i64, usize> = BTreeMap::new();
        for (line, glyphs) in math.iter().filter(|(line, _)| !claimed.contains(&line.source)) {
            let mut own: Vec<(usize, Vec<Glyph>)> = Vec::new();
            let is_close = glyphs.iter().all(|glyph| {
                let y = geom::center_y(&glyph.1);
                let Some(k) = geom::first_min(0..axis.len(), |k| (axis[*k] - y).abs()) else { return false };
                match own.iter_mut().find(|(row, _)| *row == k) {
                    Some((_, group)) => group.push(*glyph),
                    None => own.push((k, vec![*glyph])),
                }
                (axis[k] - y).abs() <= 1.8 * em
            });
            if !is_close {
                continue;
            }
            parts.insert(line.source, own.len());
            for (k, group) in own {
                let Some(ink) = geom::hull(group.iter().map(|(_, b)| b)) else { continue };
                rows[k].push((line, group, ink));
            }
        }
        let mut selected = Vec::new();
        for (k, mut row) in rows.into_iter().enumerate() {
            row.sort_by(|a, b| geom::order(a.2[0], b.2[0]));
            let mut chains: Vec<Vec<(&Line, Vec<Glyph>, BBox)>> = Vec::new();
            let mut right = 0.0;
            for item in row {
                let ink = item.2;
                match chains.last_mut().filter(|_| ink[0] - right <= 2.0 * em) {
                    Some(chain) => chain.push(item),
                    None => {
                        chains.push(vec![item]);
                        right = ink[2];
                    }
                }
                right = f64::max(right, ink[2]);
            }
            let is_sign = |(c, b): &Glyph| c.text == "=" && (b[0] - anchor[0]).abs() <= 0.5 * em;
            let Some(chain) =
                chains.into_iter().find(|chain| chain.iter().any(|(_, group, _)| group.iter().any(is_sign)))
            else {
                continue 'anchors;
            };
            let Some(bounds) = geom::hull(chain.iter().map(|(_, _, b)| b)) else { continue 'anchors };
            let is_bar = |bar: &BBox| {
                bounds[0] <= bar[0]
                    && bar[0] < bar[2]
                    && bar[2] <= bounds[2] + 0.2 * em
                    && (geom::center_y(bar) - axis[k]).abs() < 0.4 * em
            };
            if !bars.iter().any(is_bar) {
                continue 'anchors;
            }
            selected.push((chain, bounds));
        }
        if selected.windows(2).any(|w| w[0].1[3] >= w[1].1[1]) {
            continue;
        }
        let mut counts: BTreeMap<i64, usize> = BTreeMap::new();
        for (line, _, _) in selected.iter().flat_map(|(chain, _)| chain) {
            *counts.entry(line.source).or_default() += 1;
        }
        let total: usize = counts.values().sum();
        let Some(union) = geom::hull(selected.iter().map(|(_, b)| b)) else { continue };
        let is_other =
            |id: &Id| !counts.contains_key(&lines[*id].source) && geom::intersects(&union, &lines[*id].ink_or_box());
        let glyphs = selected.iter().flat_map(|(chain, _)| chain).flat_map(|(_, group, _)| group);
        let mut numbers: Vec<usize> = glyphs.map(|(c, _)| c.index).collect();
        let shown = numbers.len();
        numbers.sort_unstable();
        numbers.dedup();
        if total == counts.len()
            || counts.iter().any(|(source, count)| parts.get(source) != Some(count))
            || barriers.iter().any(|b| geom::intersects(&union, b))
            || ids.iter().any(is_other)
            || numbers.len() != shown
        {
            continue;
        }
        let gap = geom::smallest(selected.windows(2).map(|w| w[1].1[1] - w[0].1[3])).unwrap_or(f64::INFINITY);
        let padding = (gap / 3.0).min(0.5);
        for (chain, bounds) in &selected {
            let members: Vec<(Line, BBox)> = chain
                .iter()
                .map(|(line, group, ink)| {
                    let mut part = (*line).clone();
                    if parts.get(&line.source) != Some(&1) {
                        part.text = group.iter().map(|(c, _)| c.text.as_str()).collect();
                    }
                    part.chars = group.iter().map(|(c, _)| std::sync::Arc::clone(c)).collect();
                    part.bbox = *ink;
                    part.ink = Some(*ink);
                    part.read_markers();
                    (part, *ink)
                })
                .collect();
            let rows: Vec<Row> = members.iter().map(|(line, ink)| (line, *ink)).collect();
            if let Some(mut block) = block_of(&rows, size, 0, None) {
                block.bbox = geom::expand(bounds, padding);
                block.tight = Some(block.bbox);
                blocks.push(block);
            }
        }
        claimed.extend(counts.keys());
    }
    let rest = ids.iter().copied().filter(|id| !claimed.contains(&lines[*id].source)).collect();
    (blocks, rest)
}

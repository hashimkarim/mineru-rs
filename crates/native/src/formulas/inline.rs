//! Formulas inside lines of text: what was found as a formula of its own goes
//! back to the line, and split fractions are joined.

use std::collections::{BTreeSet, HashMap, HashSet};

use pyext::re;

use super::fractions::corridor;
use super::{Finder, center_gap, text};
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::layout::Layout;
use crate::merging;
use crate::model::{Id, Item, Kind, Line, Lines, Row, Rule};

/// The text of a row in which numbers above and below a bar become `a/b`.
fn row_text(rows: &[Row], rules: &[Rule], size: Size) -> String {
    let mut row: Vec<(Line, BBox)> = rows.iter().map(|(line, b)| ((*line).clone(), *b)).collect();
    for bar in rules.iter().filter(|r| r.is_horizontal).map(|r| &r.bbox) {
        let (mut above, mut below) = (Vec::new(), Vec::new());
        for (i, (line, b)) in row.iter().enumerate() {
            if !pyext::all(pyext::strip(&line.text), pyext::is_alnum)
                || !(bar[0] - 1.0..=bar[2] + 1.0).contains(&geom::center_x(b))
                || geom::overlap_x(b, bar) < 0.8
            {
                continue;
            }
            let near = 0.0..=lanes::scale(line, b);
            if near.contains(&(geom::center_y(bar) - b[3])) {
                above.push(i);
            } else if near.contains(&(b[1] - geom::center_y(bar))) {
                below.push(i);
            }
        }
        if let ([upper], [lower]) = (&above[..], &below[..]) {
            let (mut line, b) = row[*upper].clone();
            let whole = geom::union(&b, &row[*lower].1);
            line.text = format!("{}/{}", line.text, row[*lower].0.text);
            row.remove(*upper.max(lower));
            row.remove(*upper.min(lower));
            row.push((line, whole));
        }
    }
    let rows: Vec<Row> = row.iter().map(|(line, b)| (line, *b)).collect();
    merging::join_row(&rows, size)
}

/// Joins the parts of a formula and the text around it, row by row.
pub(super) fn joined_paragraph(members: &[Row], size: Size, em: f64) -> Line {
    let mut sorted = members.to_vec();
    sorted.sort_by(|a, b| geom::by_top(&a.1, &b.1));
    let mut rows: Vec<Vec<Row>> = Vec::new();
    for item in sorted {
        match rows.iter_mut().find(|row| row.iter().any(|(_, b)| geom::overlap_y(&item.1, b) >= 0.55)) {
            Some(row) => row.push(item),
            None => rows.push(vec![item]),
        }
    }
    let mut line = merging::join_cluster(members, size, em, false);
    line.text = rows.iter().map(|row| merging::join_row(row, size)).collect::<Vec<_>>().join(" ");
    line.in_formula_paragraph = true;
    line.only_formula = false;
    line
}

impl Finder<'_> {
    /// Gives short formulas in the row of a line of text, or at the start of
    /// the row after it, back to the text.
    pub(super) fn release_to_text(&mut self) {
        if self.found.is_empty() {
            return;
        }
        let size = self.page.size;
        let lines = &*self.lines;
        let is_body = |id: &Id| {
            let line = &lines[*id];
            line.is_upright() && !self.claimed.contains(&line.source) && text::has_solid_prose(&line.text)
        };
        let body: Vec<Id> = self.ids.iter().copied().filter(is_body).collect();
        if body.is_empty() {
            return;
        }
        let barriers = self.page.obstacles();
        let layout = Layout::new(lines, &body, size, 0, &barriers);
        let by_source: HashMap<i64, Id> = self.ids.iter().map(|id| (lines[*id].source, *id)).collect();
        let mut restored: Vec<Line> = Vec::new();
        let mut released: Vec<Id> = Vec::new();
        let mut kept = Vec::new();
        for equation in std::mem::take(&mut self.found) {
            let own: Vec<Id> = equation.members.iter().filter_map(|source| by_source.get(source).copied()).collect();
            if own.is_empty() || equation.block.angle != 0 || text::has_tag(&equation.block.content) {
                kept.push(equation);
                continue;
            }
            let core = equation.core();
            let em = geom::median(own.iter().map(|id| lanes::scale(&lines[*id], &lines[*id].bbox))).max(layout.em);
            let center = geom::center_x(&core);
            let lane = layout.lanes.iter().find(|lane| lane.left - em <= center && center <= lane.right + em);
            let (left, right) = lane.map_or_else(|| corridor(&layout, &core), |lane| (lane.left, lane.right));
            let mut line = None;
            if geom::height(&core) <= 2.2 * em && geom::width(&core) <= 0.45 * (right - left) {
                let place = Place { core, em, left, right, has_lane: lane.is_some() };
                let hosts = body.iter().filter(|id| !self.claimed.contains(&lines[**id].source));
                let host = hosts.copied().find_map(|id| Some((id, place.beside(&lines[id], &layout, &barriers)?)));
                line = host.map(|(id, is_row)| self.host_with(&place, id, is_row, &own, &barriers));
            }
            let Some((line, taken)) = line else {
                kept.push(equation);
                continue;
            };
            self.claimed.extend(taken);
            restored.push(line);
            released.extend(own);
        }
        self.found = kept;
        for id in released {
            let line = &mut self.lines[id];
            line.in_formula_paragraph = true;
            line.cannot_be_title = true;
            line.only_formula = false;
            line.is_compact_formula = false;
        }
        self.text.extend(self.lines.extend(restored));
    }

    /// The line that a formula and its host become, or the formula alone if it
    /// begins the next row, with the sources that it takes besides.
    fn host_with(&self, place: &Place, host: Id, is_row: bool, own: &[Id], barriers: &[BBox]) -> (Line, Vec<i64>) {
        let (lines, size, em) = (&*self.lines, self.page.size, place.em);
        let members: Vec<Line> = own
            .iter()
            .map(|id| {
                let mut line = lines[*id].clone();
                line.in_formula_paragraph = true;
                line.cannot_be_title = true;
                line.only_formula = false;
                line.is_compact_formula = false;
                line
            })
            .collect();
        let rows: Vec<Row> = members.iter().map(|line| (line, line.ink_or_box())).collect();
        let mut joined = merging::join_cluster(&rows, size, em, false);
        joined.text = row_text(&rows, self.page.rules, size);
        let mut taken = Vec::new();
        let host = &lines[host];
        if is_row {
            let rows = [(host, host.ink_or_box()), (&joined, place.core)];
            let mut line = merging::join_cluster(&rows, size, em, false);
            line.text = merging::join_row(&rows, size);
            joined = line;
            taken.push(host.source);
        } else if let Some(marker) = self.end_mark(place, host, own, barriers) {
            joined.text = format!("{} {}", joined.text, pyext::strip(&marker.text));
            joined.bbox = geom::union(&joined.bbox, &marker.bbox);
            joined.ink = Some(geom::union(&joined.ink.unwrap_or(place.core), &marker.ink_or_box()));
            joined.ends_paragraph = true;
            joined.glyphs = crate::glyphs::merge([joined.glyphs, marker.glyphs.clone()]);
            taken.push(marker.source);
        }
        joined.in_formula_paragraph = true;
        joined.cannot_be_title = true;
        joined.kind = None;
        (joined, taken)
    }

    /// The mark at the end of a proof on the formula's row.
    fn end_mark(&self, place: &Place, host: &Line, own: &[Id], barriers: &[BBox]) -> Option<&Line> {
        let lines = &*self.lines;
        let core = &place.core;
        let is_mark = |id: &&Id| {
            let line = &lines[**id];
            !self.claimed.contains(&line.source)
                && pyext::strip(&line.text) == "▲"
                && line.angle == host.angle
                && (line.bbox[2] - place.right).abs() <= place.em
                && line.bbox[0] >= core[2]
                && geom::overlap_y(&line.ink_or_box(), core) >= 0.8
        };
        let marks: Vec<&Id> = self.ids.iter().filter(is_mark).collect();
        let [mark] = marks[..] else { return None };
        let marker = &lines[*mark];
        let own: BTreeSet<i64> = own.iter().map(|id| lines[*id].source).collect();
        let is_between = |id: &Id| {
            let line = &lines[*id];
            id != mark
                && !own.contains(&line.source)
                && core[2] <= line.bbox[0]
                && line.bbox[0] < marker.bbox[0]
                && geom::overlap_y(&line.ink_or_box(), core) >= 0.4
        };
        (!lanes::crosses_table(core, &marker.bbox, barriers) && !self.ids.iter().any(is_between)).then_some(marker)
    }
}

/// Where a formula stands in its column.
struct Place {
    core: BBox,
    em: f64,
    left: f64,
    right: f64,
    has_lane: bool,
}

impl Place {
    /// Whether the formula belongs to the line, in its row (`true`) or after
    /// it.
    fn beside(&self, line: &Line, layout: &Layout, barriers: &[BBox]) -> Option<bool> {
        let (core, em) = (&self.core, self.em);
        let host = line.ink_or_box();
        let is_row = geom::gap_x(core, &host) <= 2.5 * em
            && geom::overlap_y(core, &host) >= 0.45
            && center_gap(core, &host) <= 0.65 * em;
        let gap = core[1] - host[3];
        let is_next = self.has_lane
            && (core[0] - self.left).abs() <= 0.75 * em
            && host[2] >= self.right - 2.0 * em
            && host[0] <= self.left + 2.0 * em
            && gap > 0.0
            && gap <= 1.2 * em
            && !pyext::rstrip(&line.text).ends_with(['.', '!', '?', '。', '！', '？', ':', '：']);
        if !(is_row || is_next) || lanes::crosses_table(&host, core, barriers) {
            return None;
        }
        // Rows of text close by that reach over both.
        let is_wide =
            |(_, b): &Item| center_gap(b, &host) <= 8.0 * em && b[0] <= host[2] - 3.0 * em && b[2] >= core[2] - em;
        if layout.separates(&host, core) && !(is_row && layout.items.iter().any(is_wide)) {
            return None;
        }
        Some(is_row)
    }
}

/// Joins a fraction whose lower part begins a line of text.
pub fn restore_fractions(lines: &mut Lines, ids: &[Id], rules: &[Rule], size: Size) -> Vec<Id> {
    let mut rest = ids.to_vec();
    for upper in ids {
        let numerator = &lines[*upper];
        if !rest.contains(upper)
            || !numerator.is_upright()
            || numerator.kind.is_some()
            || !re!(r"^[\dα-ωΑ-Ω+−-]{1,8}\Z").is_match(pyext::strip(&numerator.text))
            || !re!(r"[α-ωΑ-Ω]").is_match(&numerator.text)
        {
            continue;
        }
        let em = lanes::scale(numerator, &numerator.bbox);
        let top = &numerator.bbox;
        let is_lower = |lower: &&Id| {
            let denominator = &lines[**lower];
            if *lower == upper
                || !denominator.is_upright()
                || denominator.kind.is_some()
                || re!(r"[\u4e00-\u9fff]").count(&denominator.text) < 4
                || !re!(r"^\s*[α-ωΑ-Ω]").is_match(&denominator.text)
            {
                return false;
            }
            let first = denominator.chars.iter().find(|c| c.has_text());
            let Some(ink) = first.and_then(|c| geom::coerce(c.tight.unwrap_or(c.bbox))) else { return false };
            let is_bar = |rule: &Rule| {
                let bar = &rule.bbox;
                let reach = ink[3] - top[1];
                rule.is_horizontal
                    && (0.5 * geom::width(top)..=1.5 * em).contains(&geom::width(bar))
                    && (bar[0]..=bar[2]).contains(&geom::center_x(&ink))
                    && top[1] < bar[1]
                    && bar[1] < ink[3]
                    && geom::overlap_x(bar, top) >= 0.7
                    && reach > 0.0
                    && reach <= 2.5 * em
            };
            let is_above = |id: &Id| {
                let line = &lines[*id];
                id != upper
                    && id != *lower
                    && line.text.chars().count() >= 20
                    && line.bbox[3] <= top[1] + 0.2 * em
                    && top[1] - line.bbox[3] <= em
                    && (line.bbox[0] - denominator.bbox[0]).abs() <= em
            };
            rules.iter().any(is_bar) && rest.iter().any(is_above)
        };
        let Some(lower) = rest.iter().find(is_lower).copied() else { continue };
        let denominator = &lines[lower];
        let rows = [(numerator, numerator.bbox), (denominator, denominator.bbox)];
        let mut line = joined_paragraph(&rows, size, em);
        line.text = format!("{}/{}", pyext::strip(&numerator.text), pyext::lstrip(&denominator.text));
        line.kind = Some(Kind::Text);
        line.cannot_be_title = true;
        rest.retain(|id| id != upper && *id != lower);
        rest.push(lines.push(line));
    }
    rest.sort_by(|a, b| {
        let (a, b) = (&lines[*a], &lines[*b]);
        geom::by_top(&a.bbox, &b.bbox).then(a.source.cmp(&b.source))
    });
    rest
}

/// Joins a line of a statement that ends with an equals sign, the fraction
/// after it and the rest of the line.
pub fn restore_sentences(lines: &mut Lines, ids: &[Id], rules: &[Rule], size: Size) -> Vec<Id> {
    if rules.is_empty() {
        return ids.to_vec();
    }
    let is_plain = |id: &&Id| lines[**id].is_upright() && lines[**id].kind.is_none();
    let items: Vec<Item> = ids.iter().filter(is_plain).map(|id| (*id, lines[*id].ink_or_box())).collect();
    let is_statement = |(id, _): &&Item| lines[*id].leads_run_in && lines[*id].ends_paragraph;
    let statements: Vec<BBox> = items.iter().filter(is_statement).map(|(_, b)| *b).collect();
    let mut taken: HashSet<Id> = HashSet::new();
    let mut joined: HashMap<Id, Line> = HashMap::new();
    for (lead, left) in &items {
        let text = &lines[*lead].text;
        if !pyext::rstrip(text).ends_with('=') || !re!(r"\b[A-Za-z]{3,}\b").is_match(text) {
            continue;
        }
        let em = lanes::scale(&lines[*lead], left);
        let is_above = |b: &BBox| {
            (0.0..=em).contains(&(left[1] - b[3])) && (b[0]..=b[0] + 3.0 * em).contains(&left[0]) && left[2] <= b[2]
        };
        if !statements.iter().any(is_above) {
            continue;
        }
        for rule in rules.iter().filter(|r| r.is_horizontal) {
            let bar = &rule.bbox;
            let own = geom::width(bar);
            if own <= 0.0
                || own > 1.25 * em
                || !(0.0..=em).contains(&(bar[0] - left[2]))
                || !(left[1]..=left[3]).contains(&geom::center_y(bar))
            {
                continue;
            }
            let is_near = |(_, b): &&Item| b[0] >= left[2] && b[0] <= bar[2] + em && center_gap(b, bar) <= em;
            let near: Vec<&Item> = items.iter().filter(is_near).collect();
            let is_tail = |(id, b): &&&Item| {
                bar[2] <= b[0] && text::has_solid_prose(&lines[*id].text) && geom::overlap_y(b, left) >= 0.7
            };
            let tails: Vec<&&Item> = near.iter().filter(is_tail).collect();
            let [tail] = tails[..] else { continue };
            if near.len() != 3 {
                continue;
            }
            let fraction: Vec<Row> = near.iter().filter(|i| i.0 != tail.0).map(|i| lines.row(i)).collect();
            if !fraction.iter().all(|(l, _)| pyext::all(pyext::strip(&l.text), pyext::is_decimal)) {
                continue;
            }
            let value = row_text(&fraction, std::slice::from_ref(rule), size);
            if !value.contains('/') || taken.contains(lead) || near.iter().any(|item| taken.contains(&item.0)) {
                continue;
            }
            let mut members = vec![(&lines[*lead], *left)];
            members.extend(&fraction);
            members.push(lines.row(tail));
            let mut line = merging::join_cluster(&members, size, em, false);
            line.text = [pyext::rstrip(text), &value, pyext::lstrip(&lines[tail.0].text)].join(" ");
            line.cannot_be_title = true;
            joined.insert(*lead, line);
            taken.insert(*lead);
            taken.extend(near.iter().map(|item| item.0));
            break;
        }
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        match joined.remove(id) {
            Some(line) => out.push(lines.push(line)),
            None if !taken.contains(id) => out.push(*id),
            None => {}
        }
    }
    out
}

/// Puts a space before a formula's number if there is one on the page.
pub fn restore_number_spacing(lines: &mut Lines, ids: &[Id]) {
    for id in ids {
        let line = &mut lines[*id];
        if !line.is_upright() || line.chars.is_empty() || !line.text.ends_with([')', '）', '﹚']) {
            continue;
        }
        let Some(number) = text::number_after_bracket(&line.text) else { continue };
        if !text::has_operator(&line.text[..number.start]) {
            continue;
        }
        let marker: String = pyext::split_ws(&line.text[number.clone()]).collect();
        let shown: Vec<_> = line.chars.iter().filter(|c| c.has_text()).collect();
        let Some(at) = shown.len().checked_sub(marker.chars().count()).filter(|at| *at > 0) else { continue };
        if shown[at..].iter().map(|c| c.text.as_str()).collect::<String>() != marker {
            continue;
        }
        let ink = |i: usize| shown[i].tight.and_then(geom::coerce);
        let is_apart =
            ink(at - 1).zip(ink(at)).is_some_and(|(a, b)| b[0] - a[2] >= 0.45 * lanes::scale(line, &line.bbox));
        if is_apart {
            line.text.insert(number.start, ' ');
        }
    }
}

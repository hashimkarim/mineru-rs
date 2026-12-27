//! Formulas put together from parts that no number marks, above all fractions
//! and the parts around their bars.

use std::collections::{BTreeSet, HashSet};

use docvortex_core::rule_text;
use pyext::re;
use unicode_normalization::UnicodeNormalization;

use super::bands::is_wrapped_quantity;
use super::{Finder, center_gap, equation, is_in_margin, text};
use crate::geom::{self, BBox};
use crate::lanes;
use crate::layout::Layout;
use crate::model::{Id, Item, Line, Lines, LocalRule, Row, local_rules};

type Group = BTreeSet<usize>;

/// The item of a list such as "(a)" or "2." at the start of a formula.
pub(super) fn is_list_item(text: &str) -> bool {
    re!(r"(?i)^(?:\([a-zivx]+\)|\d+\.(?:\s|\Z))").is_match(text)
}

fn hull_of(boxes: &[BBox], group: &Group) -> BBox {
    geom::hull(group.iter().map(|i| &boxes[*i])).unwrap_or_default()
}

/// The sides of the column around a box.
pub(super) fn corridor(layout: &Layout, bbox: &BBox) -> (f64, f64) {
    let center = geom::center_x(bbox);
    let lane = layout.lanes.iter().find(|lane| lane.left <= center && center <= lane.right);
    lane.map(|lane| (lane.left, lane.right)).or_else(|| layout.corridor(bbox)).unwrap_or((0.0, layout.width))
}

/// What the fractions of one text direction are put together from.
struct Assembly<'a> {
    lines: &'a Lines,
    items: &'a [Item],
    boxes: Vec<BBox>,
    prose: &'a [BBox],
    layout: &'a Layout<'a>,
    /// Tables, figures and upright rules.
    obstacles: Vec<BBox>,
    em: f64,
    /// The parts that end with a number.
    tags: Group,
}

/// The parts of a fraction and the height of its bar.
type Fraction = (Group, f64);

impl Assembly<'_> {
    fn text(&self, i: usize) -> &str {
        &self.lines[self.items[i].0].text
    }

    /// Whether the joined groups would cover something else.
    fn collides(&self, joined: &Group, parts: &[&Group]) -> bool {
        let parts: Vec<BBox> = parts.iter().map(|group| hull_of(&self.boxes, group)).collect();
        let Some(whole) = geom::hull(&parts) else { return false };
        let is_covered = |(i, b): (usize, &BBox)| {
            !joined.contains(&i)
                && geom::share_in(b, &whole) >= 0.35
                && parts.iter().all(|part| geom::share_in(b, part) < 0.35)
        };
        self.obstacles.iter().chain(self.prose).any(|b| geom::intersects(&whole, b))
            || self.boxes.iter().enumerate().any(is_covered)
    }

    /// Heights at which formulas stand in several columns of a grid.
    fn grid_bands(&self, groups: &[Vec<usize>]) -> Vec<(f64, f64)> {
        let em = self.em;
        let mut panels: Vec<[f64; 3]> = Vec::new();
        let mut bands = Vec::new();
        for group in groups {
            let is_start =
                |b: &(usize, BBox)| pyext::rstrip(self.text(b.0)).ends_with('=') && geom::width(&b.1) >= 3.0 * em;
            // In the order of the group, as the panels depend on it.
            let starts: Vec<BBox> =
                group.iter().map(|i| (*i, self.boxes[*i])).filter(is_start).map(|(_, b)| b).collect();
            for upper in &starts {
                for lower in &starts {
                    let gap = lower[1] - upper[1];
                    if (upper[0] - lower[0]).abs() >= em || gap <= 2.0 * em || gap >= 8.0 * em {
                        continue;
                    }
                    let is_peer = |[x, y, z]: &[f64; 3]| {
                        (x - upper[0]).abs() > 5.0 * em && (y - upper[1]).abs() < em && (z - lower[1]).abs() < em
                    };
                    if panels.iter().any(is_peer) {
                        bands.push((upper[1] - 2.0 * em, lower[3] + 2.0 * em));
                    }
                    panels.push([upper[0], upper[1], lower[1]]);
                }
            }
        }
        bands
    }

    fn fractions(&self, rules: &[LocalRule], bands: &[(f64, f64)]) -> Vec<Fraction> {
        let em = self.em;
        let mut fractions = Vec::new();
        for rule in rules.iter().filter(|r| r.is_horizontal) {
            let bar = &rule.bbox;
            let (left, right) = corridor(self.layout, bar);
            let y = geom::center_y(bar);
            if !(0.4 * em..=0.75 * (right - left)).contains(&geom::width(bar))
                || self.obstacles.iter().any(|b| geom::intersects(bar, b))
                || bands.iter().any(|(top, bottom)| *top <= y && y <= *bottom)
            {
                continue;
            }
            let near = 0.0..=0.85 * em;
            let (mut above, mut below) = (Vec::new(), Vec::new());
            for (i, b) in self.boxes.iter().enumerate() {
                let is_above = near.contains(&(y - b[3]));
                if !is_above && !near.contains(&(b[1] - y))
                    || geom::overlap_x(b, bar) <= 0.0
                    || b[0] < bar[0] - em && b[2] > bar[2] + em
                    || self.layout.separates(b, bar)
                {
                    continue;
                }
                if is_above { &mut above } else { &mut below }.push(i);
            }
            if above.is_empty() || below.is_empty() {
                continue;
            }
            let is_exponent = |i: &usize| {
                let b = &self.boxes[*i];
                let raised = |j: &usize| {
                    let base = &self.boxes[*j];
                    (0.0..=0.45 * em).contains(&(b[0] - base[2]))
                        && (geom::center_y(b) - base[1]).abs() < 0.45 * em
                        && b[3] <= geom::center_y(base)
                };
                !above.contains(i)
                    && (bar[0]..=bar[2]).contains(&geom::center_x(b))
                    && pyext::all(pyext::strip(self.text(*i)), pyext::is_decimal)
                    && above.iter().any(raised)
            };
            let exponents: Vec<usize> = (0..self.boxes.len()).filter(is_exponent).collect();
            fractions.push((above.iter().chain(&below).chain(&exponents).copied().collect(), y));
        }
        fractions
    }

    /// Joins fractions with a sign between them.
    fn join_fractions(&self, fractions: &mut [Fraction], groups: &[Group]) {
        let em = self.em;
        for a in 0..fractions.len() {
            for b in a + 1..fractions.len() {
                let ((first, y), (second, other)) = (&fractions[a], &fractions[b]);
                let is_shared = |group: &Group| !group.is_disjoint(first) && !group.is_disjoint(second);
                if (y - other).abs() > 0.45 * em || !groups.iter().any(is_shared) {
                    continue;
                }
                let mut sides = [hull_of(&self.boxes, first), hull_of(&self.boxes, second)];
                sides.sort_by(|a, b| geom::order(a[0], b[0]));
                let is_between = |i: &usize| {
                    let b = &self.boxes[*i];
                    matches!(pyext::strip(self.text(*i)), "=" | "·" | "×" | "+" | "−")
                        && (sides[0][2]..=sides[1][0]).contains(&geom::center_x(b))
                        && (geom::center_y(b) - y).abs() <= 0.65 * em
                };
                let between: Group = (0..self.boxes.len()).filter(is_between).collect();
                if !between.is_empty() && sides[1][0] - sides[0][2] <= 2.5 * em {
                    let more: Group = second | &between;
                    fractions[a].0.extend(more);
                }
            }
        }
    }

    /// Splits groups in which several rows with fractions stand below each
    /// other.
    fn split_rows(&self, mut groups: Vec<Group>, fractions: &[Fraction]) -> Vec<Group> {
        for group in groups.clone() {
            if !groups.contains(&group) {
                continue;
            }
            let own: Vec<&Fraction> = fractions.iter().filter(|(ids, _)| ids.is_subset(&group)).collect();
            let mut levels: Vec<f64> = own.iter().map(|(_, y)| *y).collect();
            levels.sort_by(|a, b| geom::order(*a, *b));
            levels.dedup();
            if levels.len() < 2 || levels.windows(2).any(|w| w[1] - w[0] < 2.0 * self.em) {
                continue;
            }
            let rows: Option<Vec<Group>> = levels.iter().map(|y| self.fraction_row(*y, &levels, &own)).collect();
            let Some(rows) = rows else { continue };
            let used: Group = rows.iter().flatten().copied().collect();
            if group.is_subset(&used) && groups.iter().all(|old| old.is_subset(&used) || old.is_disjoint(&used)) {
                groups.retain(|old| old.is_disjoint(&used));
                groups.extend(rows);
            }
        }
        groups
    }

    /// The row with the bars at one height if it holds together.
    fn fraction_row(&self, y: f64, levels: &[f64], fractions: &[&Fraction]) -> Option<Group> {
        let em = self.em;
        let boxes = &self.boxes;
        let right: Group = fractions.iter().filter(|(_, bar)| *bar == y).flat_map(|(ids, _)| ids).copied().collect();
        let side = hull_of(boxes, &right);
        let on_row = |i: usize, reach: f64| (geom::center_y(&boxes[i]) - y).abs() <= reach * em;
        let leads = |i: usize| {
            on_row(i, 0.6)
                && (0.0..=2.0 * em).contains(&(side[0] - boxes[i][2]))
                && pyext::rstrip(self.text(i)).ends_with('=')
        };
        if !(0..boxes.len()).any(leads) {
            return None;
        }
        let is_start = |i: &usize| {
            let text = self.text(*i);
            text.split_once('=').is_some_and(|(before, _)| !pyext::strip(before).is_empty())
                && boxes[*i][2] <= side[0]
                && on_row(*i, 0.6)
        };
        let left = geom::largest((0..boxes.len()).filter(is_start).map(|i| boxes[i][0])).unwrap_or(side[0] - 2.0 * em);
        let is_nearest = |i: usize| {
            let center = geom::center_y(&boxes[i]);
            geom::first_min(levels.iter().copied(), |level| (level - center).abs()) == Some(y)
        };
        let is_own =
            |i: &usize| left <= boxes[*i][0] && boxes[*i][2] <= side[2] + 0.2 * em && on_row(*i, 1.4) && is_nearest(*i);
        let row: Group = (0..boxes.len()).filter(is_own).collect();
        if !right.is_subset(&row) || row.is_empty() {
            return None;
        }
        let first = geom::first_min(row.iter().copied(), |i| boxes[*i][0])?;
        let goes_on =
            |i: usize| !row.contains(&i) && (0.0..=2.2 * em).contains(&(boxes[i][0] - side[2])) && on_row(i, 1.0);
        if pyext::lstrip(self.text(first)).starts_with(['·', '×', '÷', '∕', '/']) && (0..boxes.len()).any(goes_on)
        {
            return None;
        }
        let mut sorted: Vec<&BBox> = row.iter().map(|i| &boxes[*i]).collect();
        sorted.sort_by(|a, b| geom::order(a[0], b[0]));
        let mut edge = sorted[0][2];
        for b in &sorted[1..] {
            if b[0] - edge > 2.2 * em {
                return None;
            }
            edge = edge.max(b[2]);
        }
        let bounds = hull_of(boxes, &row);
        let numbers = row.iter().filter(|i| self.tags.contains(i)).count();
        let is_free = !self.obstacles.iter().chain(self.prose).any(|b| geom::intersects(&bounds, b));
        (is_free && numbers <= 1).then_some(row)
    }

    fn assemble(&self, groups: &[Vec<usize>], rules: &[LocalRule]) -> Vec<Vec<usize>> {
        let bands = self.grid_bands(groups);
        let mut fractions = self.fractions(rules, &bands);
        let mut groups: Vec<Group> = groups.iter().map(|group| group.iter().copied().collect()).collect();
        self.join_fractions(&mut fractions, &groups);
        for (ids, _) in &fractions {
            let matched: Vec<&Group> = groups.iter().filter(|group| !group.is_disjoint(ids)).collect();
            if matched.len() <= 1 || matched.iter().filter(|group| !group.is_disjoint(&self.tags)).count() > 1 {
                continue;
            }
            let joined: Group = matched.iter().flat_map(|group| group.iter()).copied().collect();
            if self.collides(&joined, &matched) {
                continue;
            }
            groups.retain(|group| group.is_disjoint(ids));
            groups.push(joined);
        }
        let groups = self.split_rows(groups, &fractions);
        self.join_beside(groups, &fractions, &bands)
    }

    /// Joins what stands beside each other on the row of a bar or a sign.
    fn join_beside(&self, groups: Vec<Group>, fractions: &[Fraction], bands: &[(f64, f64)]) -> Vec<Vec<usize>> {
        let em = self.em;
        let boxes = &self.boxes;
        let mut pieces: Vec<(BBox, Group, Vec<f64>)> = groups
            .into_iter()
            .map(|group| {
                let bars = fractions.iter().filter(|(ids, _)| ids.is_subset(&group)).map(|(_, y)| *y).collect();
                (hull_of(boxes, &group), group, bars)
            })
            .collect();
        pieces.sort_by(|a, b| geom::order(a.0[0], b.0[0]));
        let mut owners: Vec<Group> = pieces.iter().map(|(_, group, _)| group.clone()).collect();
        for (i, (a, first, bars)) in pieces.iter().enumerate() {
            let y = geom::center_y(a);
            if bands.iter().any(|(top, bottom)| *top <= y && y <= *bottom) {
                continue;
            }
            let (left, right) = corridor(self.layout, a);
            for (j, (b, second, other_bars)) in pieces.iter().enumerate().skip(i + 1) {
                let gap = b[0] - a[2];
                if gap > 2.0 * em {
                    break;
                }
                let is_sign = |k: &usize| {
                    let text: String = self.text(*k).nfkc().collect();
                    pyext::rstrip(&text).ends_with('=')
                        && a[2] - boxes[*k][2] <= 0.2 * em
                        && other_bars.iter().any(|y| (geom::center_y(&boxes[*k]) - y).abs() <= 0.3 * em)
                };
                if gap > 0.025 * (right - left) && (gap > em || !first.iter().any(is_sign))
                    || gap < 0.0
                    || !first.is_disjoint(&self.tags) && !second.is_disjoint(&self.tags)
                    || self.layout.separates(a, b)
                {
                    continue;
                }
                let is_first_short = geom::height(a) <= geom::height(b);
                let (short, tall) = if is_first_short { (a, b) } else { (b, a) };
                let tall_bars = if is_first_short { other_bars } else { bars };
                let y = geom::center_y(short);
                if geom::overlap_y(a, b) < 0.25
                    && !(tall[1]..=tall[3]).contains(&y)
                    && !tall_bars.iter().any(|bar| (y - bar).abs() <= 0.75 * em)
                {
                    continue;
                }
                let last = geom::first_max(first.iter().copied(), |k| boxes[*k][2]).unwrap_or(0);
                let next = geom::first_min(second.iter().copied(), |k| boxes[*k][0]).unwrap_or(0);
                let (before, after) = (pyext::rstrip(self.text(last)), pyext::lstrip(self.text(next)));
                let is_link = |text: &str| matches!(&*text.to_lowercase(), "and" | "or" | "where");
                if is_list_item(after) || is_link(before) || is_link(after) {
                    continue;
                }
                let is_facing = |c: Option<char>| c.is_some_and(|c| "=+−-≈≤≥<>·×→∝,".contains(c));
                let has_bars = !bars.is_empty() || !other_bars.is_empty();
                let has_sign = || first.iter().chain(second).any(|k| text::has_operator(self.text(*k)));
                let faces = is_facing(before.chars().next_back()) || is_facing(after.chars().next());
                if !has_bars && (!(faces || gap <= 1.5 * em) || !has_sign()) {
                    continue;
                }
                let (one, two) = (&owners[i], &owners[j]);
                if one == two || !one.is_disjoint(&self.tags) && !two.is_disjoint(&self.tags) {
                    continue;
                }
                let mut joined: Group = one | two;
                let mut parts = vec![one, two];
                let sign = |group: &Group| {
                    let only = group.first().copied().filter(|_| group.len() == 1)?;
                    (pyext::strip(self.text(only)) == "=").then_some(only)
                };
                if parts.iter().any(|group| sign(group).is_some()) {
                    // The other signs of the same column.
                    let bounds = hull_of(boxes, &joined);
                    let equals: Vec<f64> =
                        joined.iter().filter(|k| pyext::strip(self.text(**k)) == "=").map(|k| boxes[*k][0]).collect();
                    for group in &owners {
                        let Some(k) = sign(group).filter(|k| !joined.contains(k)) else { continue };
                        if geom::share_in(&boxes[k], &bounds) >= 0.95
                            && equals.iter().any(|x| (boxes[k][0] - x).abs() <= 0.4 * em)
                        {
                            parts.push(group);
                            joined.insert(k);
                        }
                    }
                }
                if self.collides(&joined, &parts) {
                    continue;
                }
                for group in owners.iter_mut().filter(|group| group.is_subset(&joined)) {
                    group.clone_from(&joined);
                }
            }
        }
        let mut out: Vec<Vec<usize>> = Vec::new();
        for group in owners {
            let group: Vec<usize> = group.into_iter().collect();
            if !out.contains(&group) {
                out.push(group);
            }
        }
        out
    }
}

/// Text that is a formula nevertheless because of the bars in it: after a word
/// such as "hence", and two names with the same words above and below a bar.
fn excused(rows: &[Row], is_prose: &dyn Fn(usize) -> bool, rules: &[LocalRule], em: f64) -> HashSet<usize> {
    let bars: Vec<&BBox> = rules.iter().filter(|r| r.is_horizontal).map(|r| &r.bbox).collect();
    let mut out = HashSet::new();
    let mut labels: Vec<(usize, &BBox, &str)> = Vec::new();
    for (i, (line, b)) in rows.iter().enumerate().filter(|(i, _)| is_prose(*i)) {
        let text = pyext::strip(&line.text);
        let is_bar = |bar: &&&BBox| {
            let y = geom::center_y(bar);
            b[0] <= bar[0] && bar[0] < bar[2] && bar[2] <= b[2] + em && b[1] < y && y < b[3]
        };
        if re!(r"(?i)^(?:implies|iff|hence|thus)\s+[^\s]{1,3}\s*=.+\Z").is_match(text)
            && !text::has_prose(pyext::lstrip(text.trim_start_matches(|c| !pyext::is_space(c))))
            && bars.iter().any(|bar| is_bar(&bar))
        {
            out.insert(i);
        }
        let label = re!(r"(?i)^([A-Za-z]+(?: [A-Za-z]+){0,2}) \[[a-z],\s*[a-z]\]\Z").captures(text);
        if let Some(name) = label.and_then(|c| c.get(1)) {
            labels.push((i, b, name.as_str()));
        }
    }
    for bar in bars {
        let is_aligned =
            |(_, b, _): &&(usize, &BBox, &str)| (b[0] - bar[0]).abs() <= 0.5 * em && (b[2] - bar[2]).abs() <= 0.5 * em;
        let near = 0.0..=em;
        let aligned: Vec<_> = labels.iter().filter(is_aligned).collect();
        let above: Vec<_> = aligned.iter().filter(|(_, b, _)| near.contains(&(bar[1] - b[3]))).collect();
        let below: Vec<_> = aligned.iter().filter(|(_, b, _)| near.contains(&(b[1] - bar[3]))).collect();
        if let ([a], [b]) = (&above[..], &below[..])
            && a.2 == b.2
        {
            out.extend([a.0, b.0]);
        }
    }
    out
}

/// Where the formulas of a search may come from.
struct Search<'a> {
    ids: Vec<Id>,
    /// Whether the rules and figures of the page are known.
    has_rules: bool,
    visuals: &'a [BBox],
}

impl Finder<'_> {
    /// Finds formulas by the distance of their parts: among the lines that are
    /// left, then among all, where bars and signs join more.
    pub(super) fn find_detached(&mut self) {
        let left = self.detached(&Search { ids: self.free(), has_rules: false, visuals: &[] });
        for new in left {
            self.add(Some(new));
        }
        let all = Search { ids: self.ids.to_vec(), has_rules: true, visuals: self.page.visuals };
        for mut whole in self.detached(&all) {
            let members: BTreeSet<i64> = whole.members.iter().copied().collect();
            let is_part = |i: &usize| self.found[*i].members.iter().any(|source| members.contains(source));
            let parts: Vec<usize> = (0..self.found.len()).filter(is_part).collect();
            let own: BTreeSet<i64> = parts.iter().flat_map(|i| &self.found[*i].members).copied().collect();
            let tags = parts.iter().filter(|i| text::has_tag(&self.found[**i].block.content)).count();
            if tags > 1
                || parts.len() == 1 && members.is_subset(&own)
                || !own.is_subset(&members)
                || self.collides(&whole.core(), &parts, 0.25, false)
            {
                continue;
            }
            self.remove(&parts);
            whole.is_whole = true;
            self.add(Some(whole));
        }
    }

    fn detached(&self, search: &Search) -> Vec<super::Equation> {
        let angles: BTreeSet<i32> = search.ids.iter().map(|id| self.lines[*id].angle).collect();
        let mut claimed = BTreeSet::new();
        let mut found = Vec::new();
        for angle in angles {
            self.detached_at(search, angle, &mut claimed, &mut found);
        }
        found
    }

    fn detached_at(&self, search: &Search, angle: i32, claimed: &mut BTreeSet<i64>, found: &mut Vec<super::Equation>) {
        let (lines, size, tables) = (&*self.lines, self.page.size, self.page.tables);
        let own: Vec<Id> = search.ids.iter().copied().filter(|id| lines[*id].angle == angle).collect();
        let rows: Vec<Row> =
            own.iter().map(|id| (&lines[*id], geom::upright(&lines[*id].ink_or_box(), size, angle))).collect();
        let em = geom::median(rows.iter().map(|row| lanes::row_scale(*row)));
        let rules = if search.has_rules { local_rules(self.page.rules, size, angle) } else { Vec::new() };
        let has_prose = |i: usize| self.facts.prose.contains(&own[i]);
        let excused = excused(&rows, &has_prose, &rules, em);
        let is_prose = |i: usize| has_prose(i) && !excused.contains(&i);

        let (prose, rest): (Vec<usize>, Vec<usize>) = (0..own.len()).partition(|i| is_prose(*i));
        let prose_ids: Vec<Id> = prose.iter().map(|i| own[*i]).collect();
        let prose_sources: BTreeSet<i64> = prose_ids.iter().map(|id| lines[*id].source).collect();
        let layout = (angle == 0).then(|| Layout::new(lines, &prose_ids, size, 0, tables));
        let prose: Vec<BBox> = prose.iter().map(|i| rows[*i].1).collect();
        let is_candidate = |i: &usize| {
            let line = rows[*i].0;
            line.kind.is_none()
                && !prose_sources.contains(&line.source)
                && !tables.iter().any(|t| geom::intersects(&line.bbox, t))
        };
        let items: Vec<Item> = rest.iter().filter(|i| is_candidate(i)).map(|i| (own[*i], rows[*i].1)).collect();
        let boxes: Vec<BBox> = items.iter().map(|(_, b)| *b).collect();
        let operators: Vec<bool> = items.iter().map(|(id, _)| self.facts.operators.contains(id)).collect();

        let mut pending: BTreeSet<usize> = (0..items.len()).collect();
        let mut groups: Vec<Vec<usize>> = Vec::new();
        while !pending.is_empty() {
            let available: Vec<usize> = pending.iter().copied().collect();
            let group = rule_text::detached_formula_component(&boxes, &operators, em, &available);
            group.iter().for_each(|i| {
                pending.remove(i);
            });
            groups.push(group);
        }
        let sorted = |group: &[usize]| {
            let mut group = group.to_vec();
            group.sort_unstable();
            group
        };
        let first: Vec<(Vec<usize>, Vec<usize>)> = groups.iter().map(|group| (sorted(group), group.clone())).collect();
        if let Some(layout) = layout.as_ref().filter(|_| search.has_rules && !groups.is_empty()) {
            let is_number = |i: &usize| text::split_number(&lines[items[*i].0].text).is_some();
            let upright = rules.iter().filter(|r| !r.is_horizontal).map(|r| r.bbox);
            let assembly = Assembly {
                lines,
                items: &items,
                boxes: boxes.clone(),
                prose: &prose,
                layout,
                obstacles: tables.iter().chain(search.visuals).copied().chain(upright).collect(),
                em,
                tags: (0..items.len()).filter(is_number).collect(),
            };
            groups = assembly.assemble(&groups, &rules);
            for group in &mut groups {
                if let Some((_, old)) = first.iter().find(|(key, _)| key == group) {
                    group.clone_from(old);
                }
            }
            groups.sort_by_key(|group| group.iter().min().copied());
        }

        let page_height = geom::upright_size(size, angle)[1];
        for group in groups {
            let group: Vec<usize> =
                group.into_iter().filter(|i| !claimed.contains(&lines[items[*i].0].source)).collect();
            let mut members: Vec<Item> = group.iter().map(|i| items[*i]).collect();
            let Some(b) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
            let is_new = !first.iter().any(|(key, _)| *key == sorted(&group));
            let texts = || members.iter().map(|(id, _)| lines[*id].text.as_str());
            if !group.iter().any(|i| operators[*i]) {
                continue;
            }
            let (own_height, center) = (geom::height(&b), geom::center_y(&b));
            let is_calculus = texts().any(|text| text.contains(['∂', '∫', '∑']));
            let is_numbered = texts().any(|text| text::lone_number(text).is_some());
            let is_strong = texts().any(|text| text.chars().filter(|c| pyext::category(*c) == "Sm").count() >= 2);
            let is_typed = members.iter().any(|(id, b)| {
                let line = &lines[*id];
                line.font_coverage < 0.75 && geom::height(b) >= 1.35 * lanes::scale(line, &line.bbox)
            });
            let is_low = own_height < 1.35 * em;
            if !is_numbered && is_low && !(is_calculus || is_strong)
                || !is_numbered && members.len() == 1 && is_wrapped_quantity(&lines[members[0].0], &b, &rows, em)
            {
                continue;
            }
            let is_near = |p: &&BBox| {
                geom::width(p) >= 0.35 * size[0]
                    && (geom::center_y(p) - center).abs() <= 8.0 * em
                    && geom::overlap_x(p, &b) > 0.5
            };
            let near: Vec<&BBox> = prose.iter().filter(is_near).collect();
            if !is_numbered
                && !is_calculus
                && members.len() == 1
                && is_low
                && !near.is_empty()
                && b[0] <= geom::median(near.iter().map(|p| p[0])) + 0.5 * em
            {
                continue;
            }
            let is_touched = |p: &BBox| {
                geom::overlap_x(&b, p) >= 0.2 && geom::overlap_y(&b, p) >= 0.2 && center_gap(&b, p) < 0.7 * em
            };
            if members.len() == 1 && prose.iter().any(is_touched) {
                continue;
            }
            let has_bar = rules.iter().filter(|r| r.is_horizontal).any(|r| {
                let r = &r.bbox;
                geom::width(r) >= 0.7 * em
                    && b[0] <= r[0]
                    && r[0] < r[2]
                    && r[2] <= b[2] + 0.2 * em
                    && b[1] + 0.3 * em < r[1]
                    && r[1] < b[3] - 0.3 * em
                    && members.iter().any(|(_, b)| b[3] <= r[1] + 0.35 * em)
                    && members.iter().any(|(_, b)| b[1] >= r[1] - 0.35 * em)
            });
            let is_stacked = || {
                members.len() >= 3
                    && texts().any(|text| text.contains('='))
                    && members.iter().any(|(id, above)| {
                        members.iter().filter(|(other, _)| other != id).any(|(_, below)| {
                            above[3] - below[1] <= 0.35 * em
                                && (0.6 * em..=2.0 * em).contains(&(geom::center_y(below) - geom::center_y(above)))
                                && geom::overlap_x(above, below) >= 0.7
                                && geom::width(above).max(geom::width(below)) <= 3.0 * em
                        })
                    })
            };
            if !members.iter().any(|(id, _)| lines[*id].ink.is_some())
                && !(is_numbered || is_strong || is_typed || has_bar || is_stacked())
            {
                continue;
            }
            let signs = members.iter().filter(|(id, _)| pyext::strip(&lines[*id].text) == "=");
            let signs: Vec<f64> = signs.map(|item| lanes::row_scale(lines.row(item))).collect();
            let limit = if has_bar && !signs.is_empty() && is_new { em.max(geom::median(signs)) } else { em };
            if own_height > 8.0 * limit || geom::width(&b) < 3.0 * em {
                continue;
            }
            let corridor = layout.as_ref().and_then(|layout| layout.corridor(&b));
            let is_in_row = |p: &BBox| {
                geom::overlap_y(&b, p) >= 0.15
                    && center_gap(&b, p) <= 0.7 * em
                    && (geom::gap_x(&b, p) <= 3.0 * em
                        || corridor.is_some_and(|(left, right)| (left..=right).contains(&geom::center_x(p))))
            };
            if prose.iter().any(is_in_row) || is_in_margin(&b, page_height) {
                continue;
            }
            if !is_numbered && !near.is_empty() {
                let right = geom::median(near.iter().map(|p| p[2]));
                let is_marker = |(id, m): &&Item| {
                    let line: &Line = &lines[*id];
                    !claimed.contains(&line.source)
                        && !members.iter().any(|(member, _)| lines[*member].source == line.source)
                        && m[0] > b[2]
                        && center_gap(m, &b) <= 0.6 * em
                        && (m[2] - right).abs() <= 2.0 * em
                        && text::lone_number(&line.text).is_some()
                        && !prose.iter().any(|p| p[0] >= b[2] && p[2] <= m[0] && geom::overlap_y(p, m) > 0.1)
                };
                let markers: Vec<Item> = items.iter().filter(is_marker).copied().collect();
                if let [marker] = markers[..] {
                    claimed.insert(lines[marker.0].source);
                    members.push(marker);
                }
            }
            let number = members.iter().find(|(id, _)| text::lone_number(&lines[*id].text).is_some());
            let anchor = lines[number.unwrap_or(&members[0]).0].source;
            if let Some(new) = equation(lines, &members, size, angle, Some(anchor)) {
                claimed.extend(&new.members);
                found.push(new);
            }
        }
    }

    /// Finds rows with several fractions of short parts.
    pub(super) fn find_fraction_chains(&mut self) {
        let size = self.page.size;
        let lines = &*self.lines;
        let items: Vec<Item> =
            self.ids.iter().filter(|id| lines[**id].is_upright()).map(|id| (*id, lines[*id].ink_or_box())).collect();
        let is_denominator = |(id, _): &&Item| {
            let text = pyext::strip(&lines[*id].text);
            !self.claimed.contains(&lines[*id].source)
                && (pyext::all(text, pyext::is_decimal) || re!(r"^[a-zα-ω]\Z").is_match(text))
        };
        let mut bars: Vec<(BBox, f64)> = Vec::new();
        for item in items.iter().filter(is_denominator) {
            let (em, b) = (lanes::row_scale(lines.row(item)), &item.1);
            let is_bar = |bar: &BBox| {
                (0.35 * em..=4.0 * em).contains(&geom::width(bar))
                    && (bar[0]..=bar[2]).contains(&geom::center_x(b))
                    && (0.0..=em).contains(&(b[1] - bar[3]))
            };
            let own = self.page.rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox);
            bars.extend(own.filter(is_bar).map(|bar| (bar, em)));
        }
        let obstacles = self.page.obstacles();
        for (bar, em) in &bars {
            let y = geom::center_y(bar);
            let aligned: Vec<BBox> =
                bars.iter().map(|(b, _)| *b).filter(|b| (geom::center_y(b) - y).abs() <= 0.4 * em).collect();
            let are_several = |boxes: &[BBox]| boxes.iter().any(|b| *b != boxes[0]);
            if !are_several(&aligned) {
                continue;
            }
            let is_on_row = |(id, b): &&Item| {
                self.lines[*id].kind.is_none()
                    && !self.claimed.contains(&self.lines[*id].source)
                    && (y - 1.6 * em..=y + 1.3 * em).contains(&geom::center_y(b))
                    && geom::height(b) <= 3.5 * em
            };
            let mut row: Vec<Item> = items.iter().filter(is_on_row).copied().collect();
            row.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
            let mut parts: Vec<Vec<Item>> = Vec::new();
            let mut right = f64::NEG_INFINITY;
            for item in row {
                match parts.last_mut().filter(|_| item.1[0] <= right + 2.0 * em) {
                    Some(part) => {
                        part.push(item);
                        right = right.max(item.1[2]);
                    }
                    None => {
                        parts.push(vec![item]);
                        right = item.1[2];
                    }
                }
            }
            for members in parts {
                let lines = &*self.lines;
                let sources: BTreeSet<i64> = members.iter().map(|(id, _)| lines[*id].source).collect();
                if sources.len() < 5 || sources.iter().any(|source| self.claimed.contains(source)) {
                    continue;
                }
                let last = &lines[members[members.len() - 1].0].text;
                if members.iter().any(|(id, _)| self.facts.words.contains(id))
                    && re!(r"[.。▲A-Za-z]\Z").is_match(pyext::rstrip(last))
                {
                    continue;
                }
                let Some(bounds) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
                let is_local = |b: &BBox| bounds[0] - em <= b[0] && b[0] < b[2] && b[2] <= bounds[2] + em;
                let own: Vec<BBox> = aligned.iter().copied().filter(is_local).collect();
                let has_upper =
                    |bar: &BBox| members.iter().any(|(_, b)| b[1] < bar[1] && geom::overlap_x(b, bar) >= 0.45);
                let is_covered =
                    |(id, b): &Item| !sources.contains(&lines[*id].source) && geom::share_in(b, &bounds) >= 0.25;
                if own.is_empty()
                    || !are_several(&own)
                    || !members.iter().any(|(id, _)| lines[*id].text.nfkc().any(|c| c == '='))
                    || !own.iter().all(has_upper)
                    || obstacles.iter().any(|b| geom::intersects(&bounds, b))
                    || items.iter().any(is_covered)
                    || self.collides(&bounds, &[], 0.15, false)
                {
                    continue;
                }
                let new = equation(lines, &members, size, 0, None);
                self.add(new);
            }
        }
    }
}

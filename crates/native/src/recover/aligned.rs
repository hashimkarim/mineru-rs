//! Tables of numbers that stand under each other: the port of
//! `aligned_numeric.py`.

use std::collections::{BTreeMap, HashMap, HashSet};

use pyext::re;

use super::candidate::{self, Candidate, Options, Origin, Spec};
use super::text::{Glyph, Row, Text, Token, tokenize};
use super::{Input, Stroke, hull};
use crate::geom::{self, BBox};

/// Rows with a stricter sense of level and tokens with less room between
/// them.
pub fn regroup(text: &Text) -> Text {
    let mut sorted: Vec<&Glyph> = text.glyphs.iter().collect();
    sorted.sort_by(|a, b| {
        geom::order(geom::center_y(&a.bbox), geom::center_y(&b.bbox)).then(geom::order(a.bbox[0], b.bbox[0]))
    });
    let mut groups: Vec<Vec<&Glyph>> = Vec::new();
    for glyph in sorted {
        let y = geom::center_y(&glyph.bbox);
        let fits = |group: &&mut Vec<&Glyph>| {
            y - geom::median(group.iter().map(|g| geom::center_y(&g.bbox))) <= f64::max(0.75, 0.3 * text.em)
        };
        match groups.last_mut().filter(fits) {
            Some(group) => group.push(glyph),
            None => groups.push(vec![glyph]),
        }
    }
    let mut output = Text { glyphs: text.glyphs.clone(), rows: Vec::new(), ..*text };
    for (index, mut members) in groups.into_iter().enumerate() {
        members.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        members.iter().for_each(|g| output.glyphs[g.id].row = index);
        output.rows.push(Row {
            index,
            bbox: hull(members.iter().map(|g| &g.bbox)),
            tokens: tokenize(&members, 0.35 * text.width, text.em),
            glyphs: members.iter().map(|g| g.id).collect(),
        });
    }
    output
}

pub fn is_number(token: &Token) -> bool {
    re!(r"^(?:[+−-]?\(?\d+(?:[.,]\d+)*\)?\s*[%‰]?|[-–—])\Z").is_match(pyext::strip(&token.text))
}

fn numbers(row: &Row) -> Vec<&Token> {
    row.tokens.iter().filter(|t| is_number(t)).collect()
}

/// Rows whose numbers end at the same places, with these places.
pub fn row_groups(text: &Text) -> Vec<(Vec<usize>, Vec<f64>)> {
    let em = text.em;
    let mut groups = Vec::new();
    let mut active: Vec<usize> = Vec::new();
    let mut anchors: Vec<f64> = Vec::new();
    for (at, row) in text.rows.iter().enumerate() {
        let values = numbers(row);
        if values.len() < 2 {
            continue;
        }
        let ends: Vec<f64> = values.iter().map(|t| t.bbox[2]).collect();
        let has_label = |row: &Row| row.tokens.iter().any(|t| !is_number(t) && t.bbox[2] < values[0].bbox[0]);
        let is_labelled =
            has_label(row) || at > 0 && row.bbox[1] - text.rows[at - 1].bbox[3] < em && has_label(&text.rows[at - 1]);
        if active.is_empty() && !is_labelled || ends.windows(2).any(|w| w[1] - w[0] < 2.0 * em) {
            continue;
        }
        if let Some(last) = active.last().copied() {
            let is_anchored = |x: &f64| anchors.iter().any(|a| (x - a).abs() <= 0.65 * em);
            let limit = values.iter().map(|t| t.bbox[0]).fold(f64::MAX, f64::min) - 0.5 * em;
            let crosses = |t: &Token| t.bbox[0] < limit && t.bbox[2] > limit + em;
            let has_barrier = text.rows[last + 1..at].iter().any(|r| r.tokens.iter().any(crosses));
            if !ends.iter().all(is_anchored) || has_barrier || row.bbox[1] - text.rows[last].bbox[3] > 22.0 * em {
                groups.push((std::mem::take(&mut active), std::mem::take(&mut anchors)));
            }
        }
        if active.is_empty() || ends.len() > anchors.len() {
            anchors = ends;
        }
        active.push(at);
    }
    if !active.is_empty() {
        groups.push((active, anchors));
    }
    groups
}

/// The box of a table around such rows.
pub fn region(text: &Text, rows: &[usize], anchors: &[f64], strokes: &[Stroke]) -> Option<BBox> {
    let em = text.em;
    let (first, mut last) = (rows[0], rows[rows.len() - 1]);
    let start = rows.iter().flat_map(|i| numbers(&text.rows[*i])).map(|t| t.bbox[0]).fold(f64::MAX, f64::min);
    let labels: Vec<BBox> = text.rows[first..=last]
        .iter()
        .flat_map(|r| &r.tokens)
        .filter(|t| t.bbox[2] < start && !is_number(t))
        .map(|t| t.bbox)
        .collect();
    let labels = geom::hull(&labels).filter(|_| anchors.len() >= 2)?;
    let mut left = labels[0];
    let edge = (labels[2] + start) / 2.0;
    let mut right = geom::largest(anchors.iter().copied())?;
    let mut top = first;
    while top > 0 {
        let prior = &text.rows[top - 1];
        let is_foreign = |t: &Token| {
            t.bbox[0] < left - 3.0 * em || t.bbox[2] > right + em || t.bbox[0] < edge - em && t.bbox[2] > edge + em
        };
        if text.rows[top].bbox[1] - prior.bbox[3] > 5.0 * em
            || prior.tokens.iter().any(is_foreign)
            || prior.tokens.len() == 1 && prior.bbox[0] >= start && geom::width(&prior.bbox) > 8.0 * em
        {
            break;
        }
        top -= 1;
    }
    let head = text.rows[top..first].iter().flat_map(|r| &r.tokens).filter(|t| t.bbox[2] < start);
    left = head.map(|t| t.bbox[0]).fold(left, f64::min);
    let horizontal: Vec<&Stroke> = strokes.iter().filter(|r| r.is_horizontal).collect();
    let spans = |r: &&&Stroke, right: f64| r.start <= start && r.end >= right - em;
    if let Some(row) = text.rows[top..first].iter().find(|r| r.tokens.len() >= 2) {
        let above = horizontal.iter().filter(|r| spans(r, right) && (0.0..=em).contains(&(row.bbox[1] - r.at)));
        if let Some(border) = geom::largest(above.map(|r| r.at)) {
            top += text.rows[top..first].iter().position(|r| r.bbox[3] > border)?;
        }
    }
    let has_head = text.rows[top..first].iter().any(|r| r.tokens.len() >= 2 && r.tokens.iter().any(|t| !is_number(t)));
    let range = text.rows[top].bbox[1] - em..=text.rows[last].bbox[3] + em;
    let is_physical = |r: &&&Stroke| {
        r.length() >= (3.0 * em).max(0.3 * (right - start))
            && r.start <= right
            && r.end >= start
            && range.contains(&r.at)
    };
    if !has_head || horizontal.iter().filter(is_physical).count() < 2 {
        return None;
    }
    while let Some(next) = text.rows.get(last + 1) {
        if next.bbox[1] - text.rows[last].bbox[3] > 0.8 * em || next.tokens.iter().any(|t| t.bbox[2] >= start) {
            break;
        }
        last += 1;
    }
    right = text.rows[top..=last].iter().flat_map(|r| &r.tokens).map(|t| t.bbox[2]).fold(right, f64::max);
    let (upper, lower) = (text.rows[top].bbox[1], text.rows[last].bbox[3]);
    let is_border = |r: &&&Stroke| {
        r.start <= left + em
            && r.end >= right - em
            && (upper - em..=lower + em).contains(&r.at)
            && r.length() <= 1.15 * (right - left) + 2.0 * em
    };
    let borders: Vec<&&Stroke> = horizontal.iter().filter(is_border).collect();
    left = borders.iter().map(|r| r.start).fold(left, f64::min);
    right = borders.iter().map(|r| r.end).fold(right, f64::max);
    let near = |gap: &dyn Fn(f64) -> f64| -> Vec<f64> {
        horizontal.iter().filter(|r| spans(r, right) && (0.0..=em).contains(&gap(r.at))).map(|r| r.at).collect()
    };
    Some([
        left - 0.2 * em,
        geom::smallest(near(&|y| upper - y)).unwrap_or(upper - 0.2 * em),
        right + 0.2 * em,
        geom::largest(near(&|y| y - lower)).unwrap_or(lower + 0.2 * em),
    ])
}

/// The index of the value nearest to this one.
fn nearest(values: impl IntoIterator<Item = f64>, to: f64) -> usize {
    geom::first_min(values.into_iter().enumerate(), |(_, v)| (v - to).abs()).map_or(0, |(i, _)| i)
}

fn right_of(boxes: &[BBox]) -> f64 {
    boxes.iter().map(|b| b[2]).fold(f64::MIN, f64::max)
}

fn left_of(boxes: &[BBox]) -> f64 {
    boxes.iter().map(|b| b[0]).fold(f64::MAX, f64::min)
}

/// Where the columns are parted.
fn tracks(text: &Text, data: &[usize], head: &[Row], width: f64) -> Option<Vec<f64>> {
    let em = text.em;
    let values: Vec<Vec<&Token>> = data.iter().map(|i| numbers(&text.rows[*i])).collect();
    let anchors = values.iter().reduce(|a, b| if b.len() > a.len() { b } else { a })?;
    if anchors.len() < 2 {
        return None;
    }
    let mut buckets: Vec<Vec<BBox>> = vec![Vec::new(); anchors.len()];
    for token in values.iter().flatten() {
        let owner = nearest(anchors.iter().map(|a| a.bbox[2]), token.bbox[2]);
        if (token.bbox[2] - anchors[owner].bbox[2]).abs() > 0.65 * em {
            return None;
        }
        buckets[owner].push(token.bbox);
    }
    if buckets.iter().any(|b| b.len() < 2) {
        return None;
    }
    let start = left_of(&buckets[0]);
    let labels = |rows: &[Row]| {
        let tokens = rows.iter().flat_map(|r| &r.tokens).filter(|t| t.bbox[2] < start && !is_number(t));
        geom::largest(tokens.map(|t| t.bbox[2]))
    };
    let label_end = labels(&text.rows[data[0]..]).or_else(|| labels(&text.rows[data[0].saturating_sub(2)..data[0]]))?;
    let mut tracks = vec![0.0, (label_end + start) / 2.0];
    for pair in buckets.windows(2) {
        let (lower, upper) = (right_of(&pair[0]), left_of(&pair[1]));
        if upper - lower < 0.3 * em {
            return None;
        }
        tracks.push((lower + upper) / 2.0);
    }
    let mut columns = buckets.clone();
    let centers: Vec<f64> = anchors.iter().map(|t| geom::center_x(&t.bbox)).collect();
    for row in head {
        let mut slots: BTreeMap<usize, Vec<BBox>> = BTreeMap::new();
        for token in &row.tokens {
            let center = geom::center_x(&token.bbox);
            if (tracks[1]..=anchors[anchors.len() - 1].bbox[2] + em).contains(&center) {
                slots.entry(nearest(centers.iter().copied(), center)).or_default().push(token.bbox);
            }
        }
        if slots.len() == anchors.len() && slots.values().all(|items| items.len() == 1) {
            slots.into_iter().for_each(|(owner, items)| columns[owner].extend(items));
        }
    }
    for (i, pair) in columns.windows(2).enumerate() {
        let (lower, upper) = (right_of(&pair[0]), left_of(&pair[1]));
        if upper - lower >= 0.3 * em {
            tracks[i + 2] = (lower + upper) / 2.0;
        }
    }
    let end = right_of(&buckets[buckets.len() - 1]);
    let beyond = |rows: &[Row]| -> Vec<BBox> {
        rows.iter().flat_map(|r| &r.tokens).map(|t| t.bbox).filter(|b| b[0] > end + 0.5 * em).collect()
    };
    let mut extra = beyond(head);
    extra.sort_by(|a, b| geom::order(a[0], b[0]));
    let mut extra_centers: Vec<f64> = Vec::new();
    for center in extra.iter().map(geom::center_x) {
        if extra_centers.last().is_none_or(|last| center - last > 2.0 * em) {
            extra_centers.push(center);
        }
    }
    if !extra_centers.is_empty() {
        let found = beyond(&text.rows[head.len()..]);
        tracks.push((end + geom::smallest(found.iter().map(|b| b[0]))?) / 2.0);
        for i in 0..extra_centers.len() - 1 {
            let column = |owner: usize| -> Vec<BBox> {
                let is_own = |b: &&BBox| nearest(extra_centers.iter().copied(), geom::center_x(b)) == owner;
                found.iter().filter(is_own).copied().collect()
            };
            let (a, b) = (column(i), column(i + 1));
            let (lower, upper) = (right_of(&a), left_of(&b));
            if a.is_empty() || b.is_empty() || upper - lower < 0.3 * em {
                return None;
            }
            tracks.push((lower + upper) / 2.0);
        }
    }
    tracks.push(width);
    Some(tracks)
}

fn is_section(row: &Row) -> bool {
    row.tokens.iter().any(|t| re!(r"^(?:[一二三四五六七八九十]+|\d+)[、.]").is_match(&t.text))
}

/// Puts the lines of labels that run over several to their numbers.
fn body_rows<'a>(text: &'a Text, first: usize, label_end: f64) -> Vec<Vec<&'a Row>> {
    let em = text.em;
    let mut groups: Vec<Vec<&Row>> = Vec::new();
    let mut pending: Vec<&Row> = Vec::new();
    let labels = |row: &'a Row| row.tokens.iter().filter(move |t| t.bbox[2] <= label_end);
    for row in &text.rows[first..] {
        let has_numbers = row.tokens.iter().any(|t| is_number(t) && t.bbox[0] >= label_end);
        let has_label = labels(row).next().is_some();
        let is_label = has_label && !has_numbers;
        let gap = |before: &Row| row.bbox[1] - before.bbox[3];
        if let Some(last) = pending.last().copied().filter(|_| !is_label) {
            let is_unit = |t: &Token| {
                re!(r"[（(].+[）)]$").is_match(&t.text)
                    && t.bbox[2] <= label_end
                    && labels(row).map(|t| t.bbox[0]).fold(f64::MAX, f64::min) > t.bbox[0] + 0.5 * em
            };
            let is_unit_section = has_label && pending.len() == 1 && pending[0].tokens.iter().any(is_unit);
            if gap(last) > em
                || has_label && pending.iter().any(|r| is_section(r)) && gap(last) > 0.5 * em
                || is_unit_section && gap(last) > 0.25 * em
            {
                groups.push(std::mem::take(&mut pending));
            }
            pending.push(row);
            groups.push(std::mem::take(&mut pending));
        } else if has_numbers {
            groups.push(vec![row]);
        } else if is_label {
            if let Some(group) = groups.last_mut().filter(|_| pending.is_empty()) {
                let numbers = group.iter().flat_map(|r| numbers(r)).map(|t| t.bbox[3]);
                let bottom = geom::largest(numbers).unwrap_or(-1.0);
                let start = geom::smallest(group.iter().flat_map(|r| labels(r)).map(|t| t.bbox[0]));
                if row.bbox[1] < bottom - 0.1 * em && start.is_some_and(|x| row.bbox[0] > x + 0.5 * em) {
                    group.push(row);
                    continue;
                }
            }
            if let Some(last) = pending.last().copied()
                && (gap(last) > em || pending.iter().any(|r| is_section(r)) && gap(last) > 0.5 * em)
            {
                groups.push(std::mem::take(&mut pending));
            }
            pending.push(row);
        } else if let Some(group) = groups.last_mut() {
            group.push(row);
        }
    }
    if !pending.is_empty() {
        groups.push(pending);
    }
    groups
}

/// The grid of a table of numbers, `text` as [`regroup`] made it.
pub fn build(input: &Input, text: &Text) -> Option<Candidate> {
    let [width, height] = input.size();
    let strokes = input.strokes();
    let horizontal: Vec<&Stroke> = strokes.iter().filter(|r| r.is_horizontal).collect();
    let full = horizontal.iter().filter(|r| r.length() >= 0.8 * width).count();
    let vertical = strokes.iter().filter(|r| !r.is_horizontal && r.length() >= 0.6 * height).count();
    if horizontal.len() < 2 || full >= 4 || full >= 3 && vertical >= 3 {
        return None;
    }
    let groups = row_groups(text);
    let [(data, anchors)] = &groups[..] else { return None };
    let first = data[0];
    let em = text.em;
    let is_raised = |g: &Glyph| g.is_digit() && geom::height(&g.bbox) < 0.65 * em && g.row < first;
    if data.len() < 2 || anchors.len() > 4 || first == 0 || first > 8 || text.glyphs.iter().any(is_raised) {
        return None;
    }
    let head = &text.rows[..first];
    let tracks = tracks(text, data, head, width)?;
    let label_end = tracks[1];
    let has_two_labels = |r: &Row| r.tokens.iter().filter(|t| t.bbox[2] <= label_end).count() >= 2;
    if head.iter().any(has_two_labels) && data.iter().filter(|i| has_two_labels(&text.rows[**i])).count() >= 3 {
        return None;
    }
    let labels: String = text.glyphs.iter().filter(|g| g.bbox[0] < label_end).map(|g| g.text.as_str()).collect();
    if re!(r"\d{1,2}[：:]\d{2}").is_match(&labels) || head.iter().all(|r| r.tokens.len() < 2) {
        return None;
    }
    let is_over_numbers = |r: &Row| r.tokens.iter().any(|t| t.bbox[0] >= label_end);
    let head_end = head.iter().rposition(is_over_numbers).map_or(first, |i| i + 1);
    let body = body_rows(text, head_end, label_end);
    if body.len() < 2 {
        return None;
    }
    let is_label_row = |r: &&Row| r.tokens.iter().all(|t| t.bbox[2] <= label_end);
    let (label_rows, head): (Vec<&Row>, Vec<&Row>) = text.rows[..head_end].iter().partition(is_label_row);
    let head_rows: Vec<Vec<&Row>> = if head.windows(2).any(|w| w[0].bbox[3] > w[1].bbox[1] + 0.4 * em) {
        vec![head.clone()]
    } else {
        head.iter().map(|r| vec![*r]).collect()
    };
    let head_count = head_rows.len();
    let rows: Vec<Vec<&Row>> = head_rows.into_iter().chain(body.iter().cloned()).collect();
    let in_head: HashSet<usize> = head.iter().map(|r| r.index).collect();
    let main_end = tracks[anchors.len() + 1];
    let mut edges = vec![0.0];
    for pair in rows.windows(2) {
        let boxes = |rows: &[&Row]| {
            let tokens = rows.iter().flat_map(|r| r.tokens.iter().map(move |t| (r.index, t.bbox)));
            let own: Vec<BBox> =
                tokens.filter(|(row, b)| in_head.contains(row) || b[2] <= main_end).map(|(_, b)| b).collect();
            geom::hull(&own)
        };
        let (lower, upper) = (boxes(&pair[0])?[3], boxes(&pair[1])?[1]);
        if lower > upper + 0.4 * em {
            return None;
        }
        edges.push((lower + upper) / 2.0);
    }
    edges.push(height);
    let cols = tracks.len() - 1;
    if !(4..=5).contains(&cols) {
        return None;
    }
    let mut spans: HashMap<(usize, usize), (usize, usize)> = HashMap::new();
    if label_rows.iter().any(|r| !r.tokens.is_empty()) {
        spans.insert((0, 0), (head_count, 1));
    }
    for (at, members) in rows[..head_count].iter().enumerate() {
        for b in members.iter().flat_map(|r| &r.tokens).map(|t| &t.bbox) {
            let crossed: Vec<usize> = (0..cols).filter(|c| b[0] < tracks[c + 1] && b[2] > tracks[*c]).collect();
            if crossed.len() == 2 && (geom::center_x(b) - tracks[crossed[1]]).abs() <= 0.65 * em {
                spans.insert((at, crossed[0]), (1, 2));
            }
            let bottom = rows.get(at + 1).map_or(height, |next| next[0].bbox[1] + 0.25 * em);
            let is_under = |r: &&&Stroke| {
                (b[3] - 0.2 * em..=bottom).contains(&r.at)
                    && r.start <= b[0]
                    && r.end >= b[2]
                    && r.length() < 0.85 * width
                    && ((r.start + r.end - b[0] - b[2]) / 2.0).abs() <= 0.75 * em
            };
            let Some(rule) = geom::first_min(horizontal.iter().filter(is_under), |r| r.length()) else { continue };
            let is_covered =
                |c: &usize| (rule.start - em..=rule.end + em).contains(&((tracks[*c] + tracks[c + 1]) / 2.0));
            let covered: Vec<usize> = (1..cols).filter(is_covered).collect();
            if 1 < covered.len() && covered.len() < cols && covered.windows(2).all(|w| w[1] == w[0] + 1) {
                spans.insert((at, covered[0]), (1, covered.len()));
            }
        }
    }
    for col in anchors.len() + 1..cols {
        let range = tracks[col]..=tracks[col + 1];
        if body.iter().flatten().flat_map(|r| &r.tokens).any(|t| range.contains(&geom::center_x(&t.bbox))) {
            spans.insert((head_count, col), (body.len(), 1));
        }
    }
    let mut specs = Vec::new();
    let mut taken: HashSet<(usize, usize)> = HashSet::new();
    for row in 0..rows.len() {
        for col in 0..cols {
            if taken.contains(&(row, col)) {
                continue;
            }
            let (rowspan, colspan) = spans.get(&(row, col)).copied().unwrap_or((1, 1));
            taken.extend((row..row + rowspan).flat_map(|r| (col..col + colspan).map(move |c| (r, c))));
            let bbox = [tracks[col], edges[row], *tracks.get(col + colspan)?, *edges.get(row + rowspan)?];
            specs.push(Spec { row, col, rowspan, colspan, bbox });
        }
    }
    let options = Options { issues: vec!["evidence=aligned_numeric_grid"], uses_index: true, ..Options::default() };
    let found = candidate::build(Origin::SparseMultiline, rows.len(), cols, &specs, text, options)?;
    let is_split =
        |token: &Token| found.cells.iter().filter(|c| c.sources.iter().any(|s| token.sources.contains(s))).count() > 1;
    let is_whole = !head.iter().flat_map(|r| &r.tokens).any(is_split);
    is_whole.then_some(found)
}

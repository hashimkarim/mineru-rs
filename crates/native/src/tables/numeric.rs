//! Tables that columns of numbers show: parts of `table_detection.py`.

use std::collections::BTreeSet;

use docvortex_core::rule_graphics::year_header_groups;
use pyext::{re, re::Re};

use super::rows::{VisualRow, fragments, group};
use super::small::caption_near;
use super::{Annotation, Table, grid, sources, usual_em};
use crate::evidence::is_bold_line;
use crate::geom::{self, BBox};
use crate::model::{Kind, Line, Rule};
use crate::recover::{Input, aligned, text::Text};
use crate::source::Source;

/// Upright text that has no role yet and is no formula.
fn plain(source: &Source) -> Vec<&Line> {
    let is_plain = |l: &&Line| l.is_upright() && l.kind.is_none() && l.height > 0.0 && !l.only_formula;
    source.lines().into_iter().filter(is_plain).collect()
}

fn matches(pattern: &Re, text: &str) -> bool {
    pattern.is_match(pyext::strip(text))
}

fn rows_of(source: &Source, lines: &[&Line], em: f64) -> Vec<VisualRow> {
    group(&fragments(lines.iter().copied(), source.size), em)
}

/// The middles between neighbouring rows.
fn between(rows: &[&VisualRow]) -> Vec<f64> {
    rows.windows(2).map(|w| (w[0].bbox[3] + w[1].bbox[1]) / 2.0).collect()
}

fn centers_between(rows: &[&VisualRow]) -> Vec<f64> {
    rows.windows(2).map(|w| (w[0].center + w[1].center) / 2.0).collect()
}

fn is_taken(bounds: &BBox, boxes: &[BBox]) -> bool {
    boxes.iter().any(|b| geom::share_of_smaller(bounds, b) >= 0.5)
}

fn left_of(boxes: &[BBox]) -> f64 {
    boxes.iter().map(|b| b[0]).fold(f64::MAX, f64::min)
}

fn right_of(boxes: &[BBox]) -> f64 {
    boxes.iter().map(|b| b[2]).fold(f64::MIN, f64::max)
}

/// The lines between columns of boxes; `None` if two columns meet.
fn column_edges(columns: &[Vec<BBox>], margin: f64) -> Option<Vec<f64>> {
    let mut edges = vec![left_of(&columns[0]) - margin];
    for pair in columns.windows(2) {
        let (end, start) = (right_of(&pair[0]), left_of(&pair[1]));
        if end >= start {
            return None;
        }
        edges.push((end + start) / 2.0);
    }
    edges.push(right_of(&columns[columns.len() - 1]) + margin);
    Some(edges)
}

/// Rows of numbers under one bold line that is the head of all columns.
pub fn under_joined_head(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let is_text = |l: &&Line| !l.is_compact_formula && !l.starts_caption;
    let lines: Vec<&Line> = plain(source).into_iter().filter(is_text).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let number = re!(r"^[+−-]?\d+(?:[.,]\d+)*(?:\s*(?:[%‰]|[A-Za-z]{1,8}))?\Z");
    if lines.iter().filter(|l| matches(number, &l.text)).count() < 9 {
        return Vec::new();
    }
    let rows = rows_of(source, &lines, em);
    let is_data =
        |r: &&VisualRow| (3..=8).contains(&r.fragments.len()) && r.fragments.iter().all(|f| matches(number, &f.text));
    let data: Vec<&VisualRow> = rows.iter().filter(is_data).collect();
    let mut output: Vec<Table> = Vec::new();
    let mut taken = excluded.to_vec();
    let mut consumed: BTreeSet<i64> = BTreeSet::new();
    for first in &data {
        let columns: Vec<f64> = first.fragments.iter().map(|f| f.local[0]).collect();
        if first.fragments.iter().any(|f| consumed.contains(&f.line))
            || columns.windows(2).any(|w| w[1] - w[0] < 1.5 * em)
        {
            continue;
        }
        let mut rows = vec![*first];
        for row in data.iter().filter(|r| r.center > first.center) {
            let is_aligned = row.fragments.iter().zip(&columns).all(|(f, x)| (f.local[0] - x).abs() <= 0.3 * em);
            if row.bbox[1] - rows[rows.len() - 1].bbox[3] > 1.5 * em
                || row.fragments.len() != columns.len()
                || !is_aligned
            {
                break;
            }
            rows.push(row);
        }
        if rows.len() < 3 {
            continue;
        }
        let is_head = |l: &&&Line| {
            l.font_coverage >= 0.75
                && is_bold_line(l)
                && (-0.15 * em..=em).contains(&(first.bbox[1] - l.bbox[3]))
                && (l.bbox[0] - columns[0]).abs() <= 0.3 * em
                && (0.8 * em..=1.25 * em).contains(&l.height)
                && l.bbox[2] >= first.bbox[2]
                && !l.ends_paragraph
        };
        let mut heads = lines.iter().filter(is_head);
        let Some(head) = heads.next().filter(|_| heads.next().is_none()) else { continue };
        let starts_word = |x: &f64| {
            let is_letter = |c: &crate::model::Char| pyext::all(&c.text, pyext::is_alpha);
            head.chars.iter().any(|c| is_letter(c) && (c.bbox[0] - x).abs() <= 0.25 * em)
        };
        if !columns.iter().all(starts_word) {
            continue;
        }
        let right = rows.iter().map(|r| r.bbox[2]).fold(head.bbox[2], f64::max);
        let bottom = rows[rows.len() - 1].bbox[3];
        let bounds = [columns[0] - 0.25 * em, head.bbox[1] - 0.25 * em, right + 0.25 * em, bottom + 0.25 * em];
        if is_taken(&bounds, &taken) {
            continue;
        }
        let mut xs = vec![bounds[0]];
        xs.extend(columns[1..].iter().map(|x| x - 0.1 * em));
        xs.push(bounds[2]);
        let mut ys = vec![bounds[1], (head.bbox[3] + first.bbox[1]) / 2.0];
        ys.extend(between(&rows));
        ys.push(bounds[3]);
        let mut members: BTreeSet<i64> = rows.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect();
        members.insert(head.source);
        consumed.extend(&members);
        let mut table = Table::plain(bounds, 12.0, members);
        table.grid = grid(&bounds, &xs, &ys);
        table.keeps_font_styles = true;
        taken.push(bounds);
        output.push(table);
    }
    output
}

/// Tables whose columns are years, over a rule.
pub fn under_years(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let is_text = |l: &&Line| {
        l.is_upright()
            && matches!(l.kind, None | Some(Kind::Header | Kind::Footer))
            && l.height > 0.0
            && !l.only_formula
    };
    let lines: Vec<&Line> = source.lines().into_iter().filter(is_text).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let is_long = |r: &&Rule| r.is_horizontal && geom::width(&r.bbox) >= 12.0 * em;
    let rules: Vec<BBox> = source.rules.iter().filter(is_long).map(|r| r.bbox).collect();
    let boxes: Vec<BBox> = lines.iter().map(|l| l.bbox).collect();
    let mut seeds: Vec<(BBox, Vec<&Line>)> = Vec::new();
    for (rule, ids) in rules.iter().zip(year_header_groups(&boxes, &rules, em)) {
        let mut head: Vec<&Line> = ids.into_iter().map(|i| lines[i]).collect();
        head.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let year = re!(r"^\d{4}[A-Za-z]?\Z");
        if !(4..=10).contains(&head.len())
            || !head[1..].iter().all(|l| matches(year, &l.text))
            || !re!(r"[A-Za-z\u3400-\u9fff]").is_match(&head[0].text)
            || head[0].ends_paragraph
            || pyext::len(&head[0].text) > 30
            || head.windows(2).any(|w| w[0].bbox[2] + 0.3 * em >= w[1].bbox[0])
        {
            continue;
        }
        let number = |l: &&Line| pyext::parse_int(pyext::slice(pyext::strip(&l.text), 0, 4));
        let years: Option<Vec<i64>> = head[1..].iter().map(number).collect();
        if years.is_some_and(|years| years.windows(2).all(|w| (1..=10).contains(&(w[1] - w[0])))) {
            seeds.push((*rule, head));
        }
    }
    let mut output = Vec::new();
    for (rule, head) in &seeds {
        let later = seeds.iter().filter(|(other, _)| other[1] > rule[3] && geom::overlap_x(rule, other) >= 0.9);
        let ceiling = geom::smallest(later.flat_map(|(_, head)| head).map(|l| l.bbox[1])).unwrap_or(source.size[1]);
        let is_inside = |l: &&Line| {
            rule[3] <= l.bbox[1]
                && l.bbox[1] < ceiling
                && rule[0] - 0.3 * em <= l.bbox[0]
                && l.bbox[2] <= rule[2] + 0.3 * em
        };
        let inside: Vec<&Line> = lines.iter().copied().filter(is_inside).collect();
        let value = re!(r"^[+−-]?\(?\d+(?:[.,]\d+)*\)?\s*[%‰]?\Z");
        let numbers: Vec<&Line> = inside
            .iter()
            .copied()
            .filter(|l| l.bbox[0] >= head[0].bbox[2] + 0.3 * em && matches(value, &l.text))
            .collect();
        let all = rows_of(source, &numbers, em);
        let count = head.len() - 1;
        let mut rows: Vec<&VisualRow> = Vec::new();
        for row in &all {
            let is_aligned =
                row.fragments.iter().zip(&head[1..]).all(|(f, l)| (f.local[2] - l.bbox[2]).abs() <= 0.4 * em);
            if row.fragments.len() != count
                || rows.last().is_some_and(|last| row.bbox[1] - last.bbox[3] > 2.0 * em)
                || !is_aligned
            {
                break;
            }
            rows.push(row);
        }
        if rows.len() < 3 || rows[0].bbox[1] - rule[3] > 1.5 * em {
            continue;
        }
        let column = |i: usize| -> Vec<BBox> { rows.iter().map(|r| r.fragments[i].local).collect() };
        let mut xs = vec![rule[0], (head[0].bbox[2] + left_of(&column(0))) / 2.0];
        xs.extend((0..count - 1).map(|i| (right_of(&column(i)) + left_of(&column(i + 1))) / 2.0));
        xs.push(rule[2]);
        let mut ys = vec![head.iter().map(|l| l.bbox[1]).fold(f64::MAX, f64::min), geom::center_y(rule)];
        ys.extend(centers_between(&rows));
        ys.push(rows[rows.len() - 1].bbox[3] + 0.3 * em);
        let bounds = [xs[0], ys[0], xs[xs.len() - 1], ys[ys.len() - 1]];
        if is_taken(&bounds, excluded) {
            continue;
        }
        let is_label =
            |l: &&Line| l.bbox[1] < bounds[3] && l.bbox[2] <= xs[1] && (l.bbox[0] - head[0].bbox[0]).abs() <= 0.4 * em;
        let labels: Vec<&Line> = inside.iter().copied().filter(is_label).collect();
        if labels.len() < rows.len() || labels.iter().any(|l| !(0.7 * em..=1.35 * em).contains(&l.height)) {
            continue;
        }
        let mut members = sources(head);
        members.extend(sources(&labels));
        members.extend(rows.iter().flat_map(|r| &r.fragments).map(|f| f.line));
        let mut table = Table::plain(bounds, 14.0, members);
        table.grid = grid(&bounds, &xs, &ys);
        table.is_grid_authoritative = true;
        table.keeps_font_styles = true;
        output.push(table);
    }
    output
}

/// Names and values under a Chinese heading with a rule beside it.
pub fn metric_pairs(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = plain(source).into_iter().filter(|l| !l.starts_caption).collect();
    let heading = re!(r"^[\u3400-\u9fff]{4,12}\Z");
    let headings = lines.iter().filter(|l| matches(heading, &l.text));
    headings.filter_map(|heading| metric_pair(source, excluded, &lines, heading)).collect()
}

fn metric_pair(source: &Source, excluded: &[BBox], lines: &[&Line], heading: &Line) -> Option<Table> {
    let em = heading.height / 1.5;
    let top = &heading.bbox;
    let is_beside = |r: &&Rule| {
        let b = &r.bbox;
        r.is_horizontal
            && (b[0] - top[2]).abs() <= em
            && (top[1]..=top[3] + 0.5 * em).contains(&b[1])
            && geom::width(b) >= 12.0 * em
    };
    let mut rules = source.rules.iter().filter(is_beside);
    let rule = rules.next().filter(|_| rules.next().is_none())?;
    let is_peer = |l: &&Line| {
        !std::ptr::eq(*l, heading)
            && top[3] <= l.bbox[1]
            && l.bbox[1] < top[3] + 15.0 * em
            && top[0] - 0.4 * em <= l.bbox[0]
            && l.bbox[2] <= rule.bbox[2] + 0.3 * em
            && (0.85 * em..=1.15 * em).contains(&l.height)
    };
    let peers: Vec<&Line> = lines.iter().copied().filter(is_peer).collect();
    let all = rows_of(source, &peers, em);
    let mut rows: Vec<&VisualRow> = Vec::new();
    for row in &all {
        let [name, value] = &row.fragments[..] else { break };
        if rows.last().is_some_and(|last| row.bbox[1] - last.bbox[3] > em)
            || !re!(r"[\u3400-\u9fff]").is_match(&name.text)
            || name.text.chars().filter(|c| !pyext::is_space(*c)).count() > 16
            || value.local[0] - name.local[2] < 2.0 * em
        {
            break;
        }
        rows.push(row);
    }
    if rows.len() < 5 || !(0.0..=1.5 * em).contains(&(rows[0].bbox[1] - top[3])) {
        return None;
    }
    let value = re!(r"^[+−-]?\d+(?:[.,]\d+)*(?:\s*[-/]\s*\d+(?:[.,]\d+)*)?(?:\s*[%‰A-Za-z\u3400-\u9fff]{0,6})?\Z");
    let numbers = rows.iter().filter(|r| matches(value, &r.fragments[1].text)).count();
    let column = |i: usize| -> Vec<BBox> { rows.iter().map(|r| r.fragments[i].local).collect() };
    let (names, values) = (column(0), column(1));
    let spread = |edges: Vec<f64>| {
        edges.iter().copied().fold(f64::MIN, f64::max) - edges.iter().copied().fold(f64::MAX, f64::min)
    };
    if (numbers as f64) < 0.8 * rows.len() as f64
        || spread(values.iter().map(|b| b[2]).collect()) > 0.4 * em
        || spread(names.iter().map(|b| b[0]).collect()) > 0.4 * em
    {
        return None;
    }
    let whole = geom::hull(rows.iter().map(|r| &r.bbox))?;
    let split = (right_of(&names) + left_of(&values)) / 2.0;
    let bounds =
        [whole[0] - 0.2 * em, rows[0].bbox[1] - 0.2 * em, whole[2] + 0.2 * em, rows[rows.len() - 1].bbox[3] + 0.2 * em];
    if is_taken(&bounds, excluded) {
        return None;
    }
    let mut ys = vec![bounds[1]];
    ys.extend(centers_between(&rows));
    ys.push(bounds[3]);
    let members = rows.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect();
    let caption = Annotation { kind: Kind::Caption, bbox: *top, lines: vec![(heading.source, *top)] };
    let mut table = Table::plain(bounds, 14.0, members).annotated(vec![caption]);
    table.grid = grid(&bounds, &[bounds[0], split, bounds[2]], &ys);
    table.is_grid_authoritative = true;
    table.keeps_font_styles = true;
    Some(table)
}

/// The boxes of the years in a head such as "2019 2020 2021", else that of
/// the line.
fn head_parts(line: &Line) -> Vec<BBox> {
    let whole = vec![line.bbox];
    let words: Vec<&str> = pyext::split_ws(&line.text).collect();
    let year = re!(r"^\d{4}(?:[-–]\d{4}|[A-Za-z]\d?)?\Z");
    if words.len() < 3 || !words.iter().all(|w| year.is_match(w)) || line.chars.is_empty() {
        return whole;
    }
    let raw: String = line.chars.iter().map(|c| c.text.as_str()).collect();
    let mut parts = Vec::new();
    let mut start = 0;
    for word in words {
        let Some(at) = raw[start..].find(word).map(|i| start + i) else { return whole };
        let first = pyext::len(&raw[..at]);
        let chars = line.chars.iter().skip(first).take(pyext::len(word)).filter(|c| c.has_text());
        let Some(bbox) = geom::hull(chars.map(|c| &c.bbox)) else { return whole };
        parts.push(bbox);
        start = at + word.len();
    }
    parts
}

const NUMBERED: &str = r"(?i)^\s*(?:table|tab\.?|表)\s*\d";

/// Captioned tables of names and numbers under a head of several lines.
pub fn captioned(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = plain(source).into_iter().filter(|l| !l.starts_caption).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let number = re!(r"^\*?[+−-]?\d+(?:[.,]\d+)*(?:\s*(?:[%‰]|[A-Za-z]{1,8}))?\Z");
    if lines.iter().filter(|l| matches(number, &l.text)).count() < 6
        || !lines.iter().any(|l| re!(NUMBERED).is_match(&l.text))
    {
        return Vec::new();
    }
    let rows = rows_of(source, &lines, em);
    let is_data = |r: &&VisualRow| {
        (3..=10).contains(&r.fragments.len())
            && pyext::split_ws(&r.fragments[0].text).count() <= 5
            && r.fragments[1..].iter().all(|f| matches(number, &f.text))
    };
    let data: Vec<&VisualRow> = rows.iter().filter(is_data).collect();
    let mut used: BTreeSet<i64> = BTreeSet::new();
    let mut output: Vec<Table> = Vec::new();
    let mut known: Vec<Vec<String>> = Vec::new();
    let mut taken = excluded.to_vec();
    for first in &data {
        if first.fragments.iter().any(|f| used.contains(&f.line)) {
            continue;
        }
        let rows = aligned_rows(first, &data, em);
        if rows.len() < 3 {
            continue;
        }
        let Some((table, head)) = captioned_one(source, &lines, em, number, &rows, &taken) else { continue };
        used.extend(&table.lines);
        taken.push(table.core_or_box());
        output.push(table);
        known.extend(head);
    }
    output.extend(repeated_heads(&lines, &rows, &known, &used, em, excluded));
    output
}

/// The rows below that have the same columns.
fn aligned_rows<'a>(first: &'a VisualRow, data: &[&'a VisualRow], em: f64) -> Vec<&'a VisualRow> {
    let mut rows = vec![first];
    for row in data.iter().filter(|r| r.center > first.center) {
        let is_aligned = |(f, seed): (&std::rc::Rc<super::rows::Fragment>, &std::rc::Rc<super::rows::Fragment>)| {
            let (a, b) = (&f.local, &seed.local);
            (a[0] - b[0]).abs().min((a[2] - b[2]).abs()) <= 0.5 * em
                || (geom::center_x(a) - geom::center_x(b)).abs() <= 0.5 * em
        };
        let gap = row.bbox[1] - rows[rows.len() - 1].bbox[3];
        if row.fragments.len() != first.fragments.len()
            || !(-0.15 * em..=1.5 * em).contains(&gap)
            || !row.fragments.iter().zip(&first.fragments).all(is_aligned)
        {
            break;
        }
        rows.push(row);
    }
    rows
}

fn captioned_one(
    source: &Source,
    lines: &[&Line],
    em: f64,
    number: &Re,
    rows: &[&VisualRow],
    taken: &[BBox],
) -> Option<(Table, Option<Vec<String>>)> {
    let first = rows[0];
    let count = first.fragments.len();
    let mut columns: Vec<Vec<BBox>> = (0..count).map(|i| rows.iter().map(|r| r.fragments[i].local).collect()).collect();
    if columns.windows(2).any(|w| left_of(&w[1]) - right_of(&w[0]) < 0.4 * em) {
        return None;
    }
    let anchors: Vec<f64> = columns.iter().map(|c| geom::median(c.iter().map(|b| b[0]))).collect();
    let is_head = |l: &&Line| {
        (0.0..=4.0 * em).contains(&(first.bbox[1] - l.bbox[3]))
            && (0.8..=1.25).contains(&(l.height / em))
            && !l.ends_paragraph
            && (1..=8).contains(&pyext::split_ws(&l.text).count())
            && !re!(NUMBERED).is_match(&l.text)
            && first.bbox[0] - em <= l.bbox[0]
            && l.bbox[2] <= first.bbox[2] + 8.0 * em
    };
    let heads: Vec<&Line> = lines.iter().copied().filter(is_head).collect();
    let is_name = |l: &&&Line| re!(r"[A-Za-z\u3400-\u9fff]").is_match(&l.text) && !matches(number, &l.text);
    if heads.iter().filter(is_name).count() < 2 {
        return None;
    }
    let parts: Vec<BBox> = heads.iter().flat_map(|l| head_parts(l)).collect();
    let nearest = |b: &BBox| {
        let distance = |(_, x): &(usize, &f64)| (geom::center_x(b) - **x).abs();
        geom::first_min(anchors.iter().enumerate(), distance).map_or(0, |(i, _)| i)
    };
    let bottom = heads.iter().map(|l| l.bbox[3]).fold(f64::MIN, f64::max);
    let room = |i: usize| {
        let others = anchors.iter().filter(|x| **x != anchors[i]).map(|x| (x - anchors[i]).abs());
        geom::smallest(others).unwrap_or(em)
    };
    // The heads right above the numbers: their part and their column.
    let leaves: Vec<(usize, usize)> = parts
        .iter()
        .enumerate()
        .map(|(i, b)| (i, nearest(b)))
        .filter(|(i, column)| bottom - parts[*i][3] <= 0.8 * em && geom::width(&parts[*i]) <= 1.8 * room(*column))
        .collect();
    let covered: BTreeSet<usize> = leaves.iter().map(|(_, column)| *column).collect();
    if covered.len() + 1 < count {
        return None;
    }
    leaves.iter().for_each(|(i, column)| columns[*column].push(parts[*i]));
    let mut xs = column_edges(&columns, 0.25 * em)?;
    let top = heads.iter().map(|l| l.bbox[1]).fold(f64::MAX, f64::min);
    let bounds = [xs[0], top, xs[count], rows[rows.len() - 1].bbox[3] + 0.2 * em];
    if is_taken(&bounds, taken) {
        return None;
    }
    let caption = caption_near(&source.lines(), &bounds, em, 2.5)?;
    let start = caption.lines.iter().map(|(id, _)| *id).min()?;
    if !lines.iter().any(|l| l.source == start && re!(NUMBERED).is_match(&l.text)) {
        return None;
    }
    for i in 1..count {
        let (low, high) = (right_of(&columns[i - 1]), left_of(&columns[i]));
        let is_between = |r: &&Rule| {
            let x = geom::center_x(&r.bbox);
            !r.is_horizontal && low < x && x < high && geom::height(&r.bbox) >= 0.7 * (bounds[3] - first.bbox[1])
        };
        let mut drawn = source.rules.iter().filter(is_between);
        if let Some(rule) = drawn.next().filter(|_| drawn.next().is_none()) {
            xs[i] = geom::center_x(&rule.bbox);
        }
    }
    let head_bottom = (bottom + first.bbox[1]) / 2.0;
    let mut ys = vec![bounds[1], head_bottom];
    ys.extend(between(rows));
    ys.push(bounds[3]);
    // Heads over several columns: the first and last of these and the level
    // below the head.
    let mut spans: Vec<(usize, usize, f64)> = Vec::new();
    for (i, upper) in parts.iter().enumerate() {
        let below: Vec<(usize, usize)> =
            leaves.iter().copied().filter(|(j, _)| *j != i && parts[*j][1] >= upper[3] - 0.1 * em).collect();
        if below.len() < 2 {
            continue;
        }
        let mut best: Option<(usize, usize, f64)> = None;
        for start in 0..count - 1 {
            for end in start + 1..count {
                let own: Vec<(usize, usize)> =
                    below.iter().copied().filter(|(_, c)| (start..=end).contains(c)).collect();
                let distinct: BTreeSet<usize> = own.iter().map(|(_, c)| *c).collect();
                if distinct.len() != end - start + 1 {
                    continue;
                }
                let Some(hull) = geom::hull(own.iter().map(|(j, _)| &parts[*j])) else { continue };
                if (geom::center_x(upper) - geom::center_x(&hull)).abs() <= 1.1 * em
                    && geom::width(upper) >= 0.2 * geom::width(&hull)
                    && best.is_none_or(|(a, b, _)| end - start > b - a)
                {
                    best = Some((start, end, (upper[3] + hull[1]) / 2.0));
                }
            }
        }
        spans.extend(best);
    }
    let span = geom::first_min(spans, |s| s.2);
    let mut rules = grid(&bounds, &[xs[0], xs[count]], &[]);
    let inner = &xs[1..count];
    if let Some((start, end, split)) = span {
        for (i, x) in inner.iter().enumerate() {
            let is_under = start < i + 1 && i < end;
            rules.push(Rule::down(*x, if is_under { split } else { bounds[1] }, bounds[3]));
        }
        rules.push(Rule::across(split, xs[start], xs[end + 1]));
        let is_full = |r: &&Rule| {
            r.is_horizontal
                && bounds[1] < r.bbox[1]
                && r.bbox[1] < head_bottom
                && geom::width(&r.bbox) >= 0.9 * geom::width(&bounds)
                && geom::overlap_x(&r.bbox, &bounds) >= 0.9
        };
        rules.extend(source.rules.iter().filter(is_full));
    } else {
        rules.extend(inner.iter().map(|x| Rule::down(*x, bounds[1], bounds[3])));
    }
    rules.extend(ys.iter().map(|y| Rule::across(*y, bounds[0], bounds[2])));
    let mut members = sources(&heads);
    members.extend(rows.iter().flat_map(|r| &r.fragments).map(|f| f.line));
    let annotations = [Some(caption), note_near(lines, &bounds, em)].into_iter().flatten().collect();
    let mut table = Table::plain(bounds, 12.0, members).annotated(annotations);
    table.grid = rules;
    table.is_grid_authoritative = true;
    table.keeps_font_styles = true;
    let is_simple = span.is_none() && heads.len() == count;
    let head = is_simple.then(|| {
        let mut heads = heads.clone();
        heads.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        heads.iter().map(|l| l.text.clone()).collect()
    });
    Some((table, head))
}

/// The one note right below a table.
fn note_near(lines: &[&Line], bounds: &BBox, em: f64) -> Option<Annotation> {
    let start = re!(r"(?i)^(?:\*[A-Za-z]|(?:Source|Notes?|来源|注)\s*[:：])");
    let is_note = |l: &&&Line| {
        matches(start, &l.text)
            && (pyext::split_ws(&l.text).count() >= 4 || re!(r"[\u3400-\u9fff]").count(&l.text) >= 4)
            && (0.0..=2.0 * em).contains(&(l.bbox[1] - bounds[3]))
            && geom::overlap_x(&l.bbox, bounds) >= 0.5
    };
    let mut seeds = lines.iter().filter(is_note);
    let seed = *seeds.next().filter(|_| seeds.next().is_none())?;
    let mut members = vec![seed];
    let mut below: Vec<&Line> = lines.iter().copied().filter(|l| l.bbox[1] > seed.bbox[1]).collect();
    below.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    for line in below {
        let gap = line.bbox[1] - members[members.len() - 1].bbox[3];
        if line.font != seed.font
            || !(-0.25 * em..=0.75 * em).contains(&gap)
            || (line.bbox[0] - seed.bbox[0]).abs() > 0.5 * em
        {
            break;
        }
        members.push(line);
    }
    let bbox = geom::hull(members.iter().map(|l| &l.bbox))?;
    Some(Annotation { kind: Kind::Footnote, bbox, lines: members.iter().map(|l| (l.source, l.bbox)).collect() })
}

/// Tables of one row whose head is that of another table in one line.
fn repeated_heads(
    lines: &[&Line],
    rows: &[VisualRow],
    known: &[Vec<String>],
    used: &BTreeSet<i64>,
    em: f64,
    excluded: &[BBox],
) -> Vec<Table> {
    let without_space = |text: &str| text.chars().filter(|c| !pyext::is_space(*c)).collect::<String>();
    let table = |head: &&Line| -> Option<Table> {
        let chars: Vec<_> = head.chars.iter().filter(|c| c.has_text()).collect();
        let raw: String = chars.iter().map(|c| c.text.as_str()).collect();
        let mut found = known.iter().filter(|labels| raw == without_space(&labels.concat()));
        let labels = found.next().filter(|_| found.next().is_none() && !used.contains(&head.source))?;
        let mut parts = Vec::new();
        let mut at = 0;
        for label in labels {
            let end = at + pyext::len(&without_space(label));
            parts.push(geom::hull(chars.get(at..end)?.iter().map(|c| &c.bbox))?);
            at = end;
        }
        let number = re!(r"^\d+(?:[.,]\d+)*(?:\s*[A-Za-z]{1,8})?\Z");
        let follows = |r: &&VisualRow| {
            r.fragments.len() == parts.len()
                && (0.0..=0.75 * em).contains(&(r.bbox[1] - head.bbox[3]))
                && r.fragments.iter().all(|f| matches(number, &f.text))
        };
        let mut following = rows.iter().filter(follows);
        let row = following.next().filter(|_| following.next().is_none())?;
        let columns: Vec<Vec<BBox>> = parts.iter().zip(&row.fragments).map(|(b, f)| vec![*b, f.local]).collect();
        let xs = column_edges(&columns, 0.2 * em)?;
        let bounds = [xs[0], head.bbox[1] - 0.2 * em, xs[xs.len() - 1], row.bbox[3] + 0.2 * em];
        if is_taken(&bounds, excluded) {
            return None;
        }
        let members = row.fragments.iter().map(|f| f.line).chain([head.source]).collect();
        let mut table = Table::plain(bounds, 12.0, members);
        table.grid = grid(&bounds, &xs, &[bounds[1], (head.bbox[3] + row.bbox[1]) / 2.0, bounds[3]]);
        table.is_grid_authoritative = true;
        table.keeps_font_styles = true;
        Some(table)
    };
    lines.iter().filter_map(table).collect()
}

/// Tables of numbers that end at the same places.
pub fn aligned(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines = source.lines();
    let number = re!(r"^(?:[+−-]?\(?\d+(?:[.,]\d+)*\)?|[-–—])\Z");
    if lines.iter().filter(|l| matches(number, &l.text)).count() < 9 {
        return Vec::new();
    }
    let page = Input {
        bbox: [0.0, 0.0, source.size[0], source.size[1]],
        page: source.size,
        angle: 0,
        chars: &source.chars,
        rules: &source.rules,
        paths: &source.paths,
    };
    let Some(text) = Text::new(&page).map(|text| aligned::regroup(&text)) else { return Vec::new() };
    let strokes = page.strokes();
    let mut output = Vec::new();
    for (rows, anchors) in aligned::row_groups(&text) {
        if rows.len() < 3 || anchors.len() < 3 {
            continue;
        }
        let Some(bbox) = aligned::region(&text, &rows, &anchors, &strokes) else { continue };
        if is_taken(&bbox, excluded) {
            continue;
        }
        let region = Input { bbox, ..page };
        let found = Text::new(&region).and_then(|text| aligned::build(&region, &aligned::regroup(&text)));
        if found.is_some() {
            let members = lines.iter().filter(|l| geom::share_in(&l.bbox, &bbox) >= 0.8).map(|l| l.source);
            let mut table = Table::plain(bbox, 120.0, members.collect());
            table.keeps_font_styles = true;
            output.push(table);
        }
    }
    output
}

/// The area of a box that others cover together.
fn covered(bounds: &BBox, boxes: &[BBox]) -> f64 {
    let part = |b: &BBox| [bounds[0].max(b[0]), bounds[1].max(b[1]), bounds[2].min(b[2]), bounds[3].min(b[3])];
    let pieces: Vec<BBox> = boxes.iter().map(part).collect();
    let mut edges: Vec<f64> = pieces.iter().flat_map(|b| [b[0], b[2]]).collect();
    edges.sort_by(f64::total_cmp);
    edges.dedup();
    let mut area = 0.0;
    for pair in edges.windows(2) {
        let mut spans: Vec<(f64, f64)> =
            pieces.iter().filter(|b| b[0] <= pair[0] && pair[1] <= b[2]).map(|b| (b[1], b[3])).collect();
        spans.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
        let mut end = f64::NEG_INFINITY;
        let mut height = 0.0;
        for (top, bottom) in spans {
            height += (bottom - top.max(end)).max(0.0);
            end = end.max(bottom);
        }
        area += (pair[1] - pair[0]) * height;
    }
    area
}

/// Puts new tables in the place of those they cover, unless they cover only
/// a part of them.
pub fn replace(old: [&mut Vec<Table>; 2], new: &mut Vec<Table>) {
    let meets = |a: &Table, b: &Table| geom::share_of_smaller(&a.core_or_box(), &b.core_or_box()) >= 0.9;
    let mut rejected: BTreeSet<usize> = BTreeSet::new();
    for table in old.iter().flat_map(|tables| tables.iter()) {
        let ids: Vec<usize> = (0..new.len()).filter(|i| meets(table, &new[*i])).collect();
        let bounds = table.core_or_box();
        let boxes: Vec<BBox> = ids.iter().map(|i| new[*i].core_or_box()).collect();
        if !ids.is_empty() && covered(&bounds, &boxes) < 0.9 * geom::width(&bounds) * geom::height(&bounds) {
            rejected.extend(ids);
        }
    }
    let mut at = 0..;
    new.retain(|_| !at.next().is_some_and(|i| rejected.contains(&i)));
    for tables in old {
        tables.retain(|table| !new.iter().any(|n| meets(table, n)));
    }
}

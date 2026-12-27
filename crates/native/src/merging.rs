//! Joins runs of text that one row was split into: the port of
//! `line_merging.py`.

use std::collections::{BTreeMap, HashMap, HashSet};

use pyext::re;
use unicode_normalization::UnicodeNormalization;

use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::layout::Layout;
use crate::model::{Char, Id, Item, Kind, Line, Lines, Row};
use crate::{glyphs, lines, scripts};

/// The text of a row whose runs keep their distances.
pub fn join_row(row: &[Row], size: Size) -> String {
    let mut row = row.to_vec();
    row.sort_by(|(a, x), (b, y)| geom::order(x[0], y[0]).then(geom::order(x[1], y[1])).then(a.source.cmp(&b.source)));
    let mut text = row.first().map_or(String::new(), |(line, _)| pyext::strip(&line.text).to_string());
    for pair in row.windows(2) {
        let [(a, x), (b, y)] = pair else { unreachable!() };
        let gap = y[0] - x[2];
        let height = lanes::scale(a, x).max(lanes::scale(b, y));
        if gap > (0.2 * height).max(0.5) {
            let widths: Vec<f64> = [a, b].iter().filter_map(|l| lines::glyph_width(l, size)).collect();
            let width = if widths.is_empty() { (0.5 * height).max(1.0) } else { geom::median(widths) };
            text.push_str(&" ".repeat(pyext::round0(gap / width).clamp(1.0, 8.0) as usize));
        }
        text.push_str(pyext::strip(&b.text));
    }
    pyext::strip(&text).to_string()
}

/// Groups of the numbers below `count` that are joined, directly or through
/// others, each in order.
pub fn components(count: usize, mut joins: impl FnMut(usize, usize) -> bool) -> Vec<Vec<usize>> {
    let mut group: Vec<usize> = (0..count).collect();
    for a in 0..count {
        for b in a + 1..count {
            if joins(a, b) && group[a] != group[b] {
                let (keep, drop) = (group[a].min(group[b]), group[a].max(group[b]));
                group.iter_mut().filter(|g| **g == drop).for_each(|g| *g = keep);
            }
        }
    }
    let mut out: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (i, g) in group.into_iter().enumerate() {
        out.entry(g).or_default().push(i);
    }
    out.into_values().collect()
}

/// Orders items from left to right.
fn by_left(lines: &Lines, a: &Item, b: &Item) -> std::cmp::Ordering {
    let order = geom::order(a.1[0], b.1[0]).then_with(|| geom::order(a.1[1], b.1[1]));
    order.then_with(|| lines[a.0].source.cmp(&lines[b.0].source))
}

/// The listed lines in reading order.
fn sorted(lines: &Lines, ids: Vec<Id>, size: Size) -> Vec<Id> {
    let mut items = lines.items(&ids, size);
    items.sort_by(|(a, x), (b, y)| {
        let (a, b) = (&lines[*a], &lines[*b]);
        a.angle.cmp(&b.angle).then_with(|| geom::by_top(x, y)).then_with(|| a.source.cmp(&b.source))
    });
    items.into_iter().map(|(id, _)| id).collect()
}

/// Drops the lines whose numbers are taken and adds others.
fn exchanged(lines: &Lines, ids: &[Id], taken: &HashSet<i64>, new: Vec<Id>) -> Vec<Id> {
    ids.iter().copied().filter(|id| !taken.contains(&lines[*id].source)).chain(new).collect()
}

/// The line that several make together, but for its text. Its font and size
/// are those of its characters once `lines::measure` has read them.
fn combined(members: &[&Line], text: String) -> Line {
    let bbox = geom::hull(members.iter().map(|l| &l.bbox)).unwrap_or_default();
    let mut line = Line::new(text, bbox, members[0].angle);
    let median = |values: Vec<f64>| (!values.is_empty()).then(|| geom::median(values));
    let em = |l: &Line| if l.em != 0.0 { l.em } else { l.height };
    let last = members[members.len() - 1];
    let body = bullet_body(members);
    line.source = members.iter().map(|l| l.source).min().unwrap_or(-1);
    line.source_bbox = geom::hull(members.iter().map(|l| &l.source_bbox)).unwrap_or(bbox);
    line.ink = geom::hull(members.iter().filter_map(|l| l.ink.as_ref()));
    line.baseline = median(members.iter().filter_map(|l| l.baseline).collect());
    line.chars = members.iter().flat_map(|l| l.chars.iter().cloned()).collect();
    line.row = members.iter().filter_map(|l| l.row).min();
    line.run = members.iter().map(|l| l.run).min().unwrap_or(0);
    line.height = geom::median(members.iter().map(|l| l.height));
    line.em = geom::median(members.iter().map(|l| em(l)));
    line.font = body.unwrap_or(members[0]).font.clone();
    let coverage = geom::smallest(members.iter().map(|l| l.font_coverage)).unwrap_or(0.0);
    line.font_coverage = body.map_or(coverage, |l| l.font_coverage);
    line.weight = median(members.iter().filter_map(|l| l.weight).collect());
    line.glyph_width = median(members.iter().filter_map(|l| l.glyph_width).collect());
    line.leading_emphasis = members[0].leading_emphasis;
    line.leading_typography = members[0].leading_typography;
    line.ends_paragraph = last.ends_paragraph;
    line.starts_caption = members.iter().any(|l| l.starts_caption);
    line.math_words = members.iter().flat_map(|l| l.math_words.iter().cloned()).collect();
    line.in_formula_paragraph = members.iter().any(|l| l.in_formula_paragraph);
    line.split_from_row = members.iter().any(|l| l.split_from_row);
    line.keeps_split = members.iter().any(|l| l.keeps_split);
    line.kind = members[0].kind;
    line.has_restored_scripts = members.iter().any(|l| l.has_restored_scripts);
    line.is_compact_formula = members.iter().any(|l| l.is_compact_formula);
    line.only_formula = members.iter().all(|l| l.only_formula);
    line.is_scale_repaired = members.iter().any(|l| l.is_scale_repaired);
    line.inline_math = members.iter().flat_map(|l| l.inline_math.iter().copied()).collect();
    inherit(&mut line, members);
    line
}

/// Hands on what all members say about the structure they are part of.
fn inherit(line: &mut Line, members: &[&Line]) {
    if members.iter().any(|l| !l.glyphs.is_empty()) {
        line.glyphs = glyphs::of_lines(members);
    }
    let mut row = members.to_vec();
    row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
    let last = row[row.len() - 1];
    line.edge_fonts = (row[0].edge_fonts.0.clone(), last.edge_fonts.1.clone());
    if let [label, text] = row[..]
        && re!(r"^(?:[A-Za-z]|\d{1,2})[.)]\Z").is_match(pyext::strip(&label.text))
        && label.font == text.font
    {
        line.title_label_left = text.title_label_left;
    }
    let first = members[0];
    if members.iter().all(|l| l.paragraph == first.paragraph) {
        line.paragraph = first.paragraph;
    }
    if first.title_band.is_some() && members.iter().all(|l| l.title_band == first.title_band) {
        line.title_band = first.title_band;
        line.is_structural_title = members.iter().all(|l| l.is_structural_title);
        line.is_section_title = members.iter().all(|l| l.is_section_title);
    }
    line.cannot_be_title = members.iter().all(|l| l.cannot_be_title);
}

/// The longest line after a bullet, whose font then counts for the whole.
fn bullet_body<'a>(members: &[&'a Line]) -> Option<&'a Line> {
    let (first, rest) = members.split_first()?;
    if !matches!(pyext::strip(&first.text), "•" | "●" | "▪")
        || geom::width(&first.bbox) > lanes::scale(first, &first.bbox)
    {
        return None;
    }
    let body = geom::first_max(rest.iter().copied(), |l| pyext::len(pyext::strip(&l.text)) as f64)?;
    (re!(r"[A-Za-z]{2,}|[\u3400-\u9fff]").count(&body.text) >= 2).then_some(body)
}

fn finished(mut line: Line, size: Size) -> Line {
    if !line.chars.is_empty() {
        lines::measure(&mut line, size);
    }
    line
}

/// Joins the runs of a row, which come in order with their upright boxes.
pub fn join_group(row: &[Row], size: Size) -> Line {
    let members: Vec<&Line> = row.iter().map(|(line, _)| *line).collect();
    let mut text = pyext::strip(&members[0].text).to_string();
    for pair in row.windows(2) {
        let [(a, x), (b, y)] = pair else { unreachable!() };
        let widths: Vec<f64> = [a, b].iter().filter_map(|l| lines::glyph_width(l, size)).collect();
        let width = if widths.is_empty() { 1.0 } else { geom::median(widths) };
        if y[0] - x[2] > (0.25 * width).max(0.5) {
            text.push(' ');
        }
        text.push_str(pyext::strip(&b.text));
    }
    finished(combined(&members, pyext::strip(&text).to_string()), size)
}

/// Joins runs that a row was split into, as it was before.
pub fn rejoin(members: &[&Line], size: Size) -> Line {
    let mut row = crate::model::rows(members.iter().copied(), size);
    row.sort_by(|(a, x), (b, y)| geom::order(x[0], y[0]).then(geom::order(x[1], y[1])).then(a.source.cmp(&b.source)));
    let mut text = pyext::strip(&row[0].0.text).to_string();
    for pair in row.windows(2) {
        if pair[1].1[0] > pair[0].1[2] {
            text.push(' ');
        }
        text.push_str(pyext::strip(&pair[1].0.text));
    }
    let members: Vec<&Line> = row.iter().map(|(line, _)| *line).collect();
    let mut line = combined(&members, pyext::strip(&text).to_string());
    line.row = members[0].row;
    line.run = 0;
    line.height = geom::median(row.iter().map(|(l, b)| lanes::scale(l, b)));
    line.em = line.height;
    line.split_from_row = false;
    finished(line, size)
}

/// Whether text stands to the left of where a caption begins.
fn caption_follows_text(members: &[&Line]) -> bool {
    members.iter().enumerate().any(|(i, seed)| {
        let height = lanes::scale(seed, &seed.bbox);
        seed.starts_caption
            && members.iter().enumerate().any(|(k, other)| {
                k != i && other.bbox[2] <= seed.bbox[0] + 0.5 * height && other.bbox[0] < seed.bbox[0] - height
            })
    })
}

fn left_first<'a>(a: &'a BBox, b: &'a BBox) -> (&'a BBox, &'a BBox) {
    if b[0] < a[0] { (b, a) } else { (a, b) }
}

/// The common height as a share of the lower box.
fn common_height(a: &BBox, b: &BBox) -> f64 {
    (a[3].min(b[3]) - a[1].max(b[1])).max(0.0) / geom::height(a).min(geom::height(b)).max(0.1)
}

/// Boxes with the heights of their fonts.
type Sized = (BBox, f64);

/// Whether two runs are beside each other on one baseline, not further apart
/// than the limit or, without one, than words are.
pub fn share_baseline((a, first): Sized, (b, second): Sized, limit: Option<f64>) -> bool {
    let height = first.max(second);
    if first.min(second) <= 0.0 || height / first.min(second) > 1.35 {
        return false;
    }
    if common_height(&a, &b) < 0.7 && (a[3] - b[3]).abs() > 0.25 * height {
        return false;
    }
    let (left, right) = left_first(&a, &b);
    let gap = right[0] - left[2];
    -0.25 * height <= gap && gap <= limit.unwrap_or((0.75 * height).max(3.0))
}

fn touch_on_baseline((a, first): Sized, (b, second): Sized) -> bool {
    let height = first.max(second);
    if common_height(&a, &b) < 0.7 || (geom::center_y(&a) - geom::center_y(&b)).abs() > 0.5 * height {
        return false;
    }
    let (left, right) = left_first(&a, &b);
    (-0.15 * height..=0.75).contains(&(right[0] - left[2]))
}

/// Whether one line goes on where the other ends in the file as well.
fn follow_in_file(first: &Line, second: &Line) -> bool {
    let (Some(a), Some(b)) = (first.baseline, second.baseline) else { return false };
    if !first.is_upright()
        || !second.is_upright()
        || first.keeps_split
        || second.keeps_split
        || first.chars.is_empty()
        || second.chars.is_empty()
    {
        return false;
    }
    let sized = |l: &Line| (l.source_bbox, geom::height(&l.source_bbox));
    let (x, y) = (sized(first), sized(second));
    if (a - b).abs() > 0.25 * x.1.min(y.1) || !share_baseline(x, y, None) {
        return false;
    }
    let (left, right) = if second.bbox[0] < first.bbox[0] { (second, first) } else { (first, second) };
    let places = |line: &Line| line.chars.iter().flat_map(|c| c.sources.to_vec()).collect::<Vec<_>>();
    let (Some(end), Some(start)) = (places(left).into_iter().max(), places(right).into_iter().min()) else {
        return false;
    };
    (1..=2).contains(&(start as i64 - end as i64))
}

fn are_one_row((first, a): Row, (second, b): Row, tables: &[BBox]) -> bool {
    if first.angle != second.angle
        || first.only_formula != second.only_formula
        || first.kind != second.kind
        || caption_follows_text(&[first, second])
        || (first.row == second.row && (first.split_from_row || second.split_from_row))
    {
        return false;
    }
    let (x, y) = ((a, lanes::scale(first, &a)), (b, lanes::scale(second, &b)));
    let share_font = first.font.is_some()
        && first.font == second.font
        && first.font_coverage >= 0.75
        && second.font_coverage >= 0.75;
    (follow_in_file(first, second) || share_font && share_baseline(x, y, None) || touch_on_baseline(x, y))
        && !lanes::crosses_table(&first.bbox, &second.bbox, tables)
}

/// Joins each group from left to right and puts all in reading order.
fn join_groups(lines: &mut Lines, items: &[Item], groups: Vec<Vec<usize>>, size: Size) -> Vec<Id> {
    let mut out = Vec::with_capacity(groups.len());
    for group in groups {
        if let [only] = group[..] {
            out.push(items[only].0);
            continue;
        }
        let mut row: Vec<Item> = group.iter().map(|i| items[*i]).collect();
        row.sort_by(|a, b| by_left(lines, a, b));
        let rows: Vec<Row> = row.iter().map(|item| lines.row(item)).collect();
        let line = join_group(&rows, size);
        out.push(lines.push(line));
    }
    sorted(lines, out, size)
}

/// Joins neighbours on one baseline.
pub fn join_rows(lines: &mut Lines, ids: &[Id], size: Size, tables: &[BBox]) -> Vec<Id> {
    if ids.len() < 2 {
        return ids.to_vec();
    }
    let items = lines.items(ids, size);
    let groups = components(items.len(), |a, b| are_one_row(lines.row(&items[a]), lines.row(&items[b]), tables));
    join_groups(lines, &items, groups, size)
}

/// What a cluster of runs that overlap in height is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Cluster {
    Inline,
    Formula,
}

/// Joins fragments that lie over each other, such as indices, with the text
/// of their row.
pub fn join_clusters(lines: &mut Lines, ids: &[Id], size: Size, tables: &[BBox]) -> Vec<Id> {
    if ids.len() < 2 {
        return ids.to_vec();
    }
    let mut taken = HashSet::new();
    let mut new = Vec::new();
    let mut angles: Vec<i32> = ids.iter().map(|id| lines[*id].angle).collect();
    angles.sort_unstable();
    angles.dedup();
    for angle in angles {
        let mut items = lines.items(ids, size);
        items.retain(|item| lines[item.0].angle == angle);
        if items.len() < 2 {
            continue;
        }
        let median = geom::median(items.iter().map(|item| lanes::row_scale(lines.row(item))));
        let width = geom::upright_size(size, angle)[0];
        for mut lane in lanes::infer(lines, &items, width, median, true) {
            if lane.is_span || lane.items.len() < 2 {
                continue;
            }
            lane.sort(lines);
            let median = geom::median(lane.items.iter().map(|item| lanes::row_scale(lines.row(item))));
            let groups = components(lane.items.len(), |a, b| {
                are_clustered(lines.row(&lane.items[a]), lines.row(&lane.items[b]), median, tables, Some(width))
            });
            for group in groups {
                let members: Vec<Row> = group.iter().map(|i| lines.row(&lane.items[*i])).collect();
                let Some(cluster) = classify_cluster(&members, &lane, median, tables) else { continue };
                let line = join_cluster(&members, size, median, cluster == Cluster::Formula);
                taken.extend(members.iter().map(|(line, _)| line.source));
                new.push(line);
            }
        }
    }
    let new = lines.extend(new);
    sorted(lines, exchanged(lines, ids, &taken, new), size)
}

pub fn are_clustered((first, a): Row, (second, b): Row, median: f64, tables: &[BBox], width: Option<f64>) -> bool {
    if first.angle != second.angle
        || first.only_formula != second.only_formula
        || first.kind != second.kind
        || geom::overlap_y(&a, &b) < 0.55
        || lanes::crosses_table(&first.bbox, &second.bbox, tables)
    {
        return false;
    }
    let (left, right) = left_first(&first.source_bbox, &second.source_bbox);
    if let Some(width) = width
        && (first.is_scale_repaired || second.is_scale_repaired)
        && left[2] <= 0.5 * width
        && right[0] >= 0.5 * width
        && right[0] - left[2] >= 0.02 * width
    {
        return false;
    }
    let gap = geom::gap_x(&a, &b);
    if first.row == second.row && (first.split_from_row || second.split_from_row) {
        return gap <= 3.0 * median;
    }
    geom::overlap_x(&a, &b) > 0.0 || gap <= 1.5 * lanes::scale(first, &a).max(lanes::scale(second, &b))
}

fn classify_cluster(members: &[Row], lane: &Lane, median: f64, tables: &[BBox]) -> Option<Cluster> {
    let lines: Vec<&Line> = members.iter().map(|(line, _)| *line).collect();
    if members.len() < 2 || caption_follows_text(&lines) {
        return None;
    }
    let rows: HashSet<i64> = lines.iter().filter_map(|l| l.row).collect();
    let hull = geom::hull(members.iter().map(|(_, b)| b))?;
    if rows.len() < 2
        || lines.iter().any(|l| tables.iter().any(|t| geom::intersects(&l.bbox, t)))
        || geom::height(&hull) > 3.0 * median
    {
        return None;
    }
    let is_fragment = |(line, b): &Row| lanes::scale(line, b) <= 0.88 * median || line.font_coverage < 0.75;
    if !members.iter().any(is_fragment) {
        return None;
    }
    let is_body = |(line, b): &Row| {
        geom::width(b) >= (4.0 * median).max(0.35 * lane.width())
            && lanes::scale(line, b) >= 0.8 * median
            && line.font_coverage >= 0.75
    };
    if members.iter().any(is_body) || has_paired_scripts(members, median) {
        return Some(Cluster::Inline);
    }
    (members.len() >= 3 && rows.len() >= 3 && geom::width(&hull) <= 0.6 * lane.width()).then_some(Cluster::Formula)
}

/// Whether the two lines are text and an index over one of its letters.
fn has_paired_scripts(members: &[Row], median: f64) -> bool {
    if members.len() != 2 || members.iter().any(|(l, _)| !l.is_upright() || l.keeps_split || l.kind.is_some()) {
        return false;
    }
    let Some((host, bbox)) = geom::first_max(members.iter().copied(), |(_, b)| geom::width(b)) else { return false };
    let is_prose = re!(r"[\u3400-\u9fff]").count(&host.text) >= 2 || re!(r"\b[A-Za-z]{2,}\b").count(&host.text) >= 2;
    if !is_prose || geom::width(&bbox) < 4.0 * median {
        return false;
    }
    let mut chars: Vec<(&Char, i64)> =
        members.iter().flat_map(|(l, _)| l.chars.iter().map(|c| (&**c, l.source))).collect();
    chars.sort_by_key(|(c, _)| c.index);
    let found = scripts::paired(&chars.iter().map(|(c, _)| *c).collect::<Vec<_>>());
    matches!(found[..], [a, b] if chars[a].1 != chars[b].1)
}

/// The line that carries the others of a cluster.
fn cluster_host<'a>(members: &[Row<'a>], median: f64) -> &'a Line {
    let center = geom::hull(members.iter().map(|(_, b)| b)).map_or(0.0, |b| geom::center_y(&b));
    let score = |i: usize| {
        let (line, bbox) = &members[i];
        let others = || members.iter().enumerate().filter(move |(k, _)| *k != i).map(|(_, m)| m);
        let support = pyext::pysum(others().map(|(_, b)| (bbox[3].min(b[3]) - bbox[1].max(b[1])).max(0.0)));
        let same_row = others().filter(|(l, _)| line.row.is_some() && line.row == l.row).count();
        let is_body = lanes::scale(line, bbox) >= 0.8 * median && line.font_coverage >= 0.75;
        let offset = (geom::center_y(bbox) - center).abs();
        [f64::from(is_body), same_row as f64, support, geom::width(bbox), -offset, -(line.source as f64)]
    };
    let best = (0..members.len()).reduce(|a, b| if score(b) > score(a) { b } else { a }).unwrap_or(0);
    members[best].0
}

/// Joins a cluster in the order of the file; it has the font of its host.
pub fn join_cluster(members: &[Row], size: Size, median: f64, is_formula: bool) -> Line {
    let host = cluster_host(members, median);
    let mut row: Vec<&Line> = members.iter().map(|(line, _)| *line).collect();
    row.sort_by_key(|l| l.source);
    let texts: Vec<&str> = row.iter().map(|l| pyext::strip(&l.text)).filter(|t| !t.is_empty()).collect();
    let text = texts.join(if has_paired_scripts(members, median) { "" } else { " " });
    let mut line = combined(&row, text);
    line.angle = host.angle;
    line.baseline = host.baseline;
    line.row = host.row;
    line.run = host.run;
    line.height = host.height;
    line.em = if host.em != 0.0 { host.em } else { host.height };
    line.font = host.font.clone();
    line.font_coverage = host.font_coverage;
    line.weight = host.weight;
    line.glyph_width = host.glyph_width;
    line.kind = host.kind;
    line.has_restored_scripts = true;
    line.is_compact_formula = is_formula;
    line.inline_math.extend(row.iter().filter(|l| is_formula || !std::ptr::eq(**l, host)).map(|l| l.bbox));
    finished(line, size)
}

/// Joins what belongs to one row of text.
pub fn join_all(lines: &mut Lines, ids: &[Id], size: Size, tables: &[BBox]) -> Vec<Id> {
    let ids = join_rows(lines, ids, size, tables);
    let ids = join_clusters(lines, &ids, size, tables);
    join_rows(lines, &ids, size, tables)
}

/// Joins the runs of plain text that are left once titles are known.
pub fn join_plain(lines: &mut Lines, ids: &[Id], size: Size, tables: &[BBox]) -> Vec<Id> {
    if ids.len() < 2 {
        return ids.to_vec();
    }
    let items = lines.items(ids, size);
    let layout = Layout::new(lines, ids, size, 0, tables);
    let row_of = |line: &Line| -> Vec<usize> {
        let is_same = |i: &usize| lines[items[*i].0].angle == line.angle && lines[items[*i].0].row == line.row;
        (0..items.len()).filter(is_same).collect()
    };
    let is_justified = |i: usize, k: usize| {
        let ((first, a), (second, b)) = (lines.row(&items[i]), lines.row(&items[k]));
        let height = lanes::scale(first, &a).min(lanes::scale(second, &b));
        let (left, right) = left_first(&a, &b);
        let gap = right[0] - left[2];
        if first.font != second.font
            || first.paragraph != second.paragraph
            || !first.is_upright()
            || (geom::center_y(&a) - geom::center_y(&b)).abs() >= 0.2 * height
            || !(0.0..=3.0 * height).contains(&gap)
        {
            return false;
        }
        let row = if first.row.is_some() && first.row == second.row { row_of(first) } else { Vec::new() };
        let is_shared = !row.is_empty() && row.iter().all(|i| lines[items[*i].0].text.chars().any(pyext::is_alpha));
        if !is_shared && gap > 2.0 * height || layout.separates(&a, &b) {
            return false;
        }
        let bounds =
            if is_shared { geom::hull(row.iter().map(|i| &items[*i].1)).unwrap_or(a) } else { geom::union(&a, &b) };
        let bottom = a[3].max(b[3]);
        let slack = if is_shared { 1.5 } else { 1.0 };
        items.iter().enumerate().any(|(n, (id, _))| {
            let bbox = &lines[*id].bbox;
            let below = bbox[1] - bottom;
            n != i
                && n != k
                && 0.0 < below
                && below <= height
                && (bbox[0] - bounds[0]).abs() < slack * height
                && bbox[2] >= bounds[2] - height
        })
    };
    let joins = |i: usize, k: usize| {
        let ((first, a), (second, b)) = (lines.row(&items[i]), lines.row(&items[k]));
        let ends = |l: &Line| l.ends_paragraph && l.text.ends_with('▲');
        first.kind.is_none()
            && second.kind.is_none()
            && first.angle == second.angle
            && first.only_formula == second.only_formula
            && !caption_follows_text(&[first, second])
            && !(first.source.abs_diff(second.source) > 1 && (ends(first) || ends(second)))
            && !lanes::crosses_table(&first.bbox, &second.bbox, tables)
            && (are_adjacent((a, lanes::scale(first, &a)), (b, lanes::scale(second, &b))) || is_justified(i, k))
    };
    let groups = components(items.len(), joins);
    join_groups(lines, &items, groups, size)
}

fn are_adjacent((a, first): Sized, (b, second): Sized) -> bool {
    let height = first.max(second);
    if first.min(second) <= 0.0 || height / first.min(second) > 1.6 || common_height(&a, &b) < 0.7 {
        return false;
    }
    let (left, right) = left_first(&a, &b);
    let gap = right[0] - left[2];
    -0.2 * height <= gap && gap <= (0.35 * height).max(2.0)
}

/// Two lines that overlap by the index of one and the power of the other,
/// and the line they may be.
#[derive(Clone, Debug)]
pub struct Seam {
    pub left: (i64, String),
    pub right: (i64, String),
    pub line: Line,
}

pub fn script_seams(lines: &[&Line], size: Size) -> Vec<Seam> {
    let is_plain = |l: &&&Line| l.is_upright() && l.kind.is_none() && !l.only_formula;
    let mut rows: Vec<(&Line, f64)> = lines.iter().filter(is_plain).filter_map(|l| Some((*l, l.baseline?))).collect();
    rows.sort_by(|a, b| geom::order(a.1, b.1));
    let mut out: Vec<Seam> = Vec::new();
    for (i, first) in rows.iter().enumerate() {
        for second in &rows[i + 1..] {
            let delta = second.1 - first.1;
            if delta > 2.0 {
                break;
            }
            let (left, right) = if second.0.bbox[0] < first.0.bbox[0] { (second, first) } else { (first, second) };
            let height = left.0.height.max(right.0.height);
            let (start, end) = (right.0.bbox[0], left.0.bbox[2]);
            if delta >= 0.12 * height || !(0.1 * height < end - start && end - start < 2.0 * height) {
                continue;
            }
            if re!(r"\b[A-Za-z]{3,}\b").count(&left.0.text) < 3
                || re!(r"[A-Za-z]{2,}").count(&right.0.text) < 2
                || !re!(r"\b[A-Za-z]{4,}\b").is_match(&right.0.text)
            {
                continue;
            }
            let shifts = |(line, base): &(&Line, f64)| -> Vec<f64> {
                let origins = line.chars.iter().filter(|c| c.has_text()).filter_map(|c| c.origin);
                origins.filter(|[x, _]| start - 0.1 <= *x && *x < end).map(|[_, y]| y - base).collect()
            };
            let (Some(above), Some(below)) = (geom::largest(shifts(left)), geom::smallest(shifts(right))) else {
                continue;
            };
            if above < -0.18 * height && below > 0.18 * height {
                let key = |l: &Line| (l.source, l.text.clone());
                let line = join_group(&[(left.0, left.0.bbox), (right.0, right.0.bbox)], size);
                let seam = Seam { left: key(left.0), right: key(right.0), line };
                match out.iter_mut().find(|s| s.left == seam.left && s.right == seam.right) {
                    Some(old) => *old = seam,
                    None => out.push(seam),
                }
            }
        }
    }
    out
}

/// Lines by row and angle, in the order they come.
fn by_row(lines: &Lines, ids: &[Id]) -> Vec<Vec<Id>> {
    let mut places: HashMap<(i32, i64), usize> = HashMap::new();
    let mut out: Vec<Vec<Id>> = Vec::new();
    for id in ids {
        let line = &lines[*id];
        let Some(row) = line.row else { continue };
        let at = *places.entry((line.angle, row)).or_insert(out.len());
        if at == out.len() {
            out.push(Vec::new());
        }
        out[at].push(*id);
    }
    out
}

/// Undoes splits of rows whose runs fill them densely.
pub fn restore_rows(lines: &mut Lines, ids: &[Id], size: Size, tables: &[BBox]) -> Vec<Id> {
    if ids.len() < 3 {
        return ids.to_vec();
    }
    // The column of each line by its number.
    let mut columns: HashMap<i64, (i32, usize)> = HashMap::new();
    let mut angles: Vec<i32> = ids.iter().map(|id| lines[*id].angle).collect();
    angles.sort_unstable();
    angles.dedup();
    for angle in angles {
        let mut items = lines.items(ids, size);
        items.retain(|item| lines[item.0].angle == angle);
        let median = geom::median(items.iter().map(|item| lanes::row_scale(lines.row(item))));
        let lanes = lanes::infer(lines, &items, geom::upright_size(size, angle)[0], median, true);
        for (n, lane) in lanes.iter().enumerate().filter(|(_, lane)| !lane.is_span) {
            columns.extend(lane.items.iter().map(|(id, _)| (lines[*id].source, (angle, n))));
        }
    }
    let mut taken = HashSet::new();
    let mut new = Vec::new();
    for row in by_row(lines, ids) {
        let members = lines.view(&row);
        if fills_row(&members, size, tables, &columns) {
            new.push(rejoin(&members, size));
            taken.extend(members.iter().map(|l| l.source));
        }
    }
    let new = lines.extend(new);
    sorted(lines, exchanged(lines, ids, &taken, new), size)
}

/// The runs from left to right with their upright boxes and heights.
fn measured<'a>(members: &[&'a Line], size: Size) -> Vec<(&'a Line, BBox, f64)> {
    let mut row = crate::model::rows(members.iter().copied(), size);
    row.sort_by(|(a, x), (b, y)| geom::order(x[0], y[0]).then(geom::order(x[1], y[1])).then(a.source.cmp(&b.source)));
    row.into_iter().map(|(line, bbox)| (line, bbox, lanes::scale(line, &bbox))).collect()
}

/// The share of the row's width that its runs cover.
fn occupancy(row: &[(&Line, BBox, f64)]) -> f64 {
    let hull = geom::hull(row.iter().map(|(_, b, _)| b)).unwrap_or_default();
    pyext::pysum(row.iter().map(|(_, b, _)| geom::width(b))) / geom::width(&hull).max(0.1)
}

fn have_runs_in_order(members: &[&Line]) -> bool {
    let mut runs: Vec<i64> = members.iter().map(|l| l.run).collect();
    runs.sort_unstable();
    runs.iter().copied().eq(0..members.len() as i64)
}

fn fills_row(members: &[&Line], size: Size, tables: &[BBox], columns: &HashMap<i64, (i32, usize)>) -> bool {
    let first = members[0];
    if members.len() < 2
        || members.iter().any(|l| {
            !l.split_from_row
                || l.keeps_split
                || l.kind != first.kind
                || l.only_formula != first.only_formula
                || l.font != first.font
                || tables.iter().any(|t| geom::intersects(&l.bbox, t))
        })
        || !have_runs_in_order(members)
    {
        return false;
    }
    let column = columns.get(&first.source);
    let is_column = column.is_some() && members.iter().all(|l| columns.get(&l.source) == column);
    let row = measured(members, size);
    if !is_column {
        let widths = || row.iter().map(|(_, b, _)| geom::width(b));
        let (Some(narrow), Some(wide)) = (geom::smallest(widths()), geom::largest(widths())) else { return false };
        if members.len() == 2 && narrow > 0.35 * wide || (3..=6).contains(&members.len()) {
            return false;
        }
    }
    let height = geom::median(row.iter().map(|r| r.2));
    let width = geom::median(members.iter().filter_map(|l| lines::glyph_width(l, size)));
    let limit =
        if is_column { (1.75 * height).max(3.0 * width).max(12.0) } else { (2.0 * height).max(2.5 * width).max(8.0) };
    let share = match (members.len(), is_column) {
        (2, true) => 0.8,
        (2, false) => 0.85,
        _ => 0.65,
    };
    row.windows(2).all(|w| share_baseline((w[0].1, w[0].2), (w[1].1, w[1].2), Some(limit))) && occupancy(&row) >= share
}

/// Bold text at the start of a line is no title if the line goes on.
pub fn demote_run_ins(lines: &mut Lines, ids: &[Id], size: Size) {
    let mut kinds: Vec<Option<Kind>> = ids.iter().map(|id| lines[*id].kind).collect();
    let mut demoted: Vec<(usize, Option<f64>)> = Vec::new();
    let mut prefixes = Vec::new();
    let mut angles: Vec<i32> = ids.iter().map(|id| lines[*id].angle).collect();
    angles.sort_unstable();
    angles.dedup();
    let layouts: HashMap<i32, Layout> =
        angles.into_iter().map(|angle| (angle, Layout::new(lines, ids, size, angle, &[]))).collect();
    let is_title = |kind: Option<Kind>| kind == Some(Kind::ParagraphTitle);
    let ink = |line: &Line| geom::upright(&line.ink_or_box(), size, line.angle);
    let mut sections: Vec<bool> = ids.iter().map(|id| lines[*id].is_section_title).collect();
    for i in 0..ids.len() {
        let line = &lines[ids[i]];
        let was_title = is_title(kinds[i]);
        let looks_bold =
            || kinds[i].is_none() && line.weight.unwrap_or(0.0) >= 550.0 && pyext::split_ws(&line.text).count() <= 8;
        if !was_title && !looks_bold() {
            continue;
        }
        let bbox = ink(line);
        let height = lanes::scale(line, &bbox);
        let goes_on = |k: &usize| {
            let other = &lines[ids[*k]];
            if *k == i
                || other.angle != line.angle
                || kinds[*k].is_some()
                || other.only_formula
                || other.is_compact_formula
                || (!was_title && other.weight.is_none_or(|w| line.weight.unwrap_or(0.0) < w + 100.0))
            {
                return false;
            }
            let next = ink(other);
            let next_height = lanes::scale(other, &next);
            height <= 1.3 * next_height
                && pyext::len(pyext::strip(&other.text)) >= 3
                && (geom::center_y(&bbox) - geom::center_y(&next)).abs() <= 0.45 * height.min(next_height)
                && bbox[2].min(next[2]) - bbox[0].max(next[0]) <= 0.5 * height
                && share_baseline((bbox, height), (next, next_height), Some(5.0 * height.max(next_height)))
                && !layouts[&line.angle].separates(&bbox, &next)
        };
        let Some(other) = (0..ids.len()).find(goes_on) else { continue };
        kinds[i] = None;
        sections[i] = false;
        demoted.push((i, (bbox[0] < ink(&lines[ids[other]])[0]).then(|| geom::width(&bbox))));
        if re!(r"^[a-zA-Z][.)]\Z").is_match(pyext::strip(&line.text)) {
            continue;
        }
        for (k, id) in ids.iter().enumerate() {
            let prefix = &lines[*id];
            if is_title(kinds[k])
                && prefix.angle == line.angle
                && !sections[k]
                && (prefix.bbox[0] - line.bbox[0]).abs() < height
                && (0.0..=height).contains(&(line.bbox[1] - prefix.bbox[3]))
                && prefix.font == line.font
            {
                kinds[k] = None;
                prefixes.push(k);
            }
        }
    }
    for k in prefixes {
        lines[ids[k]].kind = None;
        lines[ids[k]].cannot_be_title = true;
    }
    for (i, lead) in demoted {
        let line = &mut lines[ids[i]];
        line.kind = None;
        if lead.is_some() {
            line.leading_emphasis = lead;
            line.leading_typography = lead;
        }
        line.cannot_be_title = true;
        line.is_structural_title = false;
        line.is_section_title = false;
    }
}

/// Joins a large figure such as "12 %" with the arrow beside it.
pub fn join_metrics(lines: &mut Lines, ids: &[Id], size: Size) -> Vec<Id> {
    let mut taken = HashSet::new();
    let mut new = Vec::new();
    let is_title = |line: &Line| line.is(Kind::ParagraphTitle);
    for value in lines.view(ids) {
        if taken.contains(&value.source)
            || !(value.kind.is_none() || is_title(value))
            || value.starts_caption
            || value.ends_paragraph
            || value.font.is_none()
            || value.font_coverage < 0.75
            || value.only_formula
            || value.is_compact_formula
            || !re!(r"^\d+(?:[.,]\d+)?\s*(?:[A-Za-z]{1,4}|[%×])\Z").is_match(pyext::strip(&value.text))
        {
            continue;
        }
        let bbox = geom::upright(&value.bbox, size, value.angle);
        let height = lanes::scale(value, &bbox);
        let is_kin = |other: &&Line| {
            !std::ptr::eq(*other, value)
                && other.angle == value.angle
                && is_title(other)
                && other.font == value.font
                && !other.starts_caption
        };
        let is_arrow = |other: &&Line| {
            let next = geom::upright(&other.bbox, size, other.angle);
            is_kin(other)
                && !taken.contains(&other.source)
                && !other.only_formula
                && !other.is_compact_formula
                && re!(r"^[↑↓↗↘]\s*\d{0,3}\Z").is_match(pyext::strip(&other.text))
                && (0.45 * height..=1.05 * height).contains(&lanes::scale(other, &next))
                && (0.0..=0.75 * height).contains(&(next[0] - bbox[2]))
                && geom::overlap_y(&bbox, &next) >= 0.7
        };
        let arrows: Vec<&Line> = lines.view(ids).into_iter().filter(is_arrow).collect();
        let [arrow] = arrows[..] else { continue };
        let is_peer = |other: &&Line| {
            is_kin(other)
                && !std::ptr::eq(*other, arrow)
                && (0.8 * height..=1.25 * height).contains(&lanes::scale(other, &other.bbox))
                && (geom::center_y(&other.bbox) - geom::center_y(&value.bbox)).abs() <= 0.35 * height
                && geom::gap_x(&other.bbox, &value.bbox) >= 3.0 * height
        };
        if !lines.view(ids).iter().any(is_peer) {
            continue;
        }
        let mut line = rejoin(&[value, arrow], size);
        line.kind = Some(Kind::ParagraphTitle);
        line.is_structural_title = true;
        line.is_section_title = true;
        line.title_band = Some(value.source);
        line.height = height;
        line.em = height;
        new.push(line);
        taken.extend([value.source, arrow.source]);
    }
    let new = lines.extend(new);
    exchanged(lines, ids, &taken, new)
}

/// Joins the runs of rows that are titles as a whole or plain text.
pub fn join_title_rows(lines: &mut Lines, ids: &[Id], size: Size) -> Vec<Id> {
    let mut taken = HashSet::new();
    let mut new = Vec::new();
    for ids in by_row(lines, ids) {
        let members = lines.view(&ids);
        let first = members[0];
        if members.len() < 2 || members.iter().any(|l| !l.split_from_row || l.keeps_split || l.kind != first.kind) {
            continue;
        }
        let is_sparse = has_short_prefix(&members, size);
        let is_plain = || {
            first.kind.is_none()
                && (members.iter().any(|l| l.font != first.font) || is_dense_pair(&members, size) || is_sparse)
        };
        if !first.is(Kind::ParagraphTitle) && !is_plain() {
            continue;
        }
        let limit = if is_sparse { 5.0 } else { 3.0 };
        let is_row = measured(&members, size)
            .windows(2)
            .all(|w| share_baseline((w[0].1, w[0].2), (w[1].1, w[1].2), Some(limit * w[0].2.max(w[1].2))));
        if is_row {
            new.push(rejoin(&members, size));
            taken.extend(members.iter().map(|l| l.source));
        }
    }
    let new = lines.extend(new);
    let ids = sorted(lines, exchanged(lines, ids, &taken, new), size);
    join_numbered_titles(lines, &ids, size)
}

/// Joins the number of a title with the title.
fn join_numbered_titles(lines: &mut Lines, ids: &[Id], size: Size) -> Vec<Id> {
    let mut titles = lines.items(ids, size);
    titles.retain(|(id, _)| lines[*id].is(Kind::ParagraphTitle));
    let mut taken = HashSet::new();
    let mut new = Vec::new();
    for (marker, bbox) in titles.iter().map(|item| lines.row(item)) {
        let text: String = marker.text.nfkc().collect();
        let text = re!(r"\s+").sub(" ", &text);
        if taken.contains(&marker.source) || !re!(r"^\d+(?:\s*\.\s*\d+)*\.?$").is_match(pyext::strip(&text)) {
            continue;
        }
        let height = lanes::scale(marker, &bbox);
        let follows = |(other, next): &Row| {
            !std::ptr::eq(*other, marker)
                && !taken.contains(&other.source)
                && other.angle == marker.angle
                && next[0] >= bbox[2]
                && next[0] - bbox[2] <= 4.0 * height
                && geom::overlap_y(&bbox, next) >= 0.5
        };
        let next = titles.iter().map(|item| lines.row(item)).filter(follows);
        let is_before = |a: &BBox, b: &BBox| (a[0] - bbox[2], a[1]) < (b[0] - bbox[2], b[1]);
        let Some((title, _)) = next.reduce(|a, b| if is_before(&b.1, &a.1) { b } else { a }) else { continue };
        new.push(rejoin(&[marker, title], size));
        taken.extend([marker.source, title.source]);
    }
    let new = lines.extend(new);
    sorted(lines, exchanged(lines, ids, &taken, new), size)
}

fn are_two_plain_runs(members: &[&Line], coverage: f64) -> bool {
    members.len() == 2
        && members.iter().all(|l| {
            l.split_from_row && !l.keeps_split && l.kind.is_none() && l.font.is_some() && l.font_coverage >= coverage
        })
        && have_runs_in_order(members)
}

fn is_dense_pair(members: &[&Line], size: Size) -> bool {
    if !are_two_plain_runs(members, 0.75) || members[0].font != members[1].font {
        return false;
    }
    let row = measured(members, size);
    let (a, b) = ((row[0].1, row[0].2), (row[1].1, row[1].2));
    share_baseline(a, b, Some(3.0 * a.1.max(b.1))) && occupancy(&row) >= 0.85
}

/// A short label and, some way off, a long run.
fn has_short_prefix(members: &[&Line], size: Size) -> bool {
    if !are_two_plain_runs(members, 0.7) || !lanes::share_family(members[0].font.as_ref(), members[1].font.as_ref()) {
        return false;
    }
    let row = measured(members, size);
    let (a, b) = ((row[0].1, row[0].2), (row[1].1, row[1].2));
    let height = a.1.max(b.1);
    let gap = b.0[0] - a.0[2];
    let first = members.iter().min_by_key(|l| l.run).map_or(0, |l| l.angle);
    geom::width(&a.0) <= 2.0 * height
        && geom::width(&b.0) >= 0.3 * geom::upright_size(size, first)[0]
        && 3.0 * height < gap
        && gap <= 5.0 * height
        && share_baseline(a, b, Some(5.0 * height))
}

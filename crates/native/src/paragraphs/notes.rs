//! Footnotes from their lines: the port of `text_assembly/footnotes.py`.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::join;
use crate::lanes::{self, fonts_agree, row_gap, row_scale};
use crate::model::{Id, Kind, Line, Lines, Row};
use crate::roles;

/// The lines of one angle in reading order.
fn in_order<'a>(lines: &[&'a Line], size: Size) -> Vec<Row<'a>> {
    let mut rows: Vec<Row> = lines.iter().map(|l| (*l, geom::upright(&l.bbox, size, l.angle))).collect();
    rows.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(a.0.source.cmp(&b.0.source)));
    rows
}

/// The boxes of lines, no higher than their rows are apart.
fn tight_boxes(rows: &[Row], size: Size) -> BTreeMap<i64, BBox> {
    let em = geom::median(rows.iter().map(|row| row_scale(*row)));
    let steps: Vec<f64> = rows.windows(2).map(|w| w[1].1[1] - w[0].1[1]).filter(|step| *step > 0.25 * em).collect();
    let step = (!steps.is_empty()).then(|| geom::median(steps));
    let tight = |row: &Row| {
        let (line, b) = *row;
        let mut height = geom::height(&b).min(row_scale(*row));
        if let Some(step) = step {
            height = height.min(0.9 * step);
        }
        let (y, half) = (geom::center_y(&b), 0.5 * height.max(0.1));
        (line.source, geom::turned(&[b[0], y - half, b[2], y + half], size, line.angle))
    };
    rows.iter().map(tight).collect()
}

/// What the rules for splitting notes measure by.
struct Measure {
    em: f64,
    glyph: f64,
    left: f64,
    width: f64,
    indent: f64,
}

type Entry<'a> = Vec<Row<'a>>;

impl Measure {
    fn is_mark(&self, (line, b): &Row) -> bool {
        let mut limit = (1.5 * self.glyph).max(0.75 * self.em);
        if re!(r"^\d{1,3}\Z").is_match(pyext::strip(&line.text)) {
            limit = limit.max(1.25 * self.em).max(2.5 * self.glyph);
        }
        geom::width(b) <= limit && b[0] - self.left <= 0.5 * self.em
    }

    /// Whether the text stands beside its mark. `share` tells how far it is
    /// indented at least, in heights.
    fn belongs(&self, (mark, a): &Row, (body, b): &Row, share: f64) -> bool {
        let is_number = pyext::all(pyext::strip(&mark.text), pyext::is_digit);
        let gap = b[0] - a[2];
        let is_short = || {
            re!(r"^\s*\d{1,3}[.)]?\s*\Z").is_match(&mark.text) && re!(r"[A-Za-z\u3400-\u9fff]").count(&body.text) >= 2
        };
        0.0 <= gap
            && gap <= if is_number { 2.0 } else { 1.5 } * self.em
            && b[0] - self.left >= (1.5 * geom::width(a)).max(share * self.em)
            && (geom::width(b) >= (4.0 * geom::width(a)).max(4.0 * self.glyph) || is_short())
            && (geom::center_y(a) - geom::center_y(b)).abs() <= 0.4 * self.em
    }

    /// Marks that stand apart from their text.
    fn marks<'a>(&self, rows: &[Row<'a>]) -> Vec<(Row<'a>, Row<'a>)> {
        let mut by_row: BTreeMap<i64, Entry> = BTreeMap::new();
        for row in rows.iter().filter(|(line, _)| line.split_from_row) {
            if let Some(number) = row.0.row {
                by_row.entry(number).or_default().push(*row);
            }
        }
        let mut found = Vec::new();
        for mut members in by_row.into_values().filter(|members| members.len() >= 2) {
            members.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
            if self.is_mark(&members[0]) && self.belongs(&members[0], &members[1], 0.75) {
                found.push((members[0], members[1]));
            }
        }
        let top = |(mark, body): &(Row, Row)| mark.1[1].min(body.1[1]);
        found.sort_by(|a, b| geom::order(top(a), top(b)).then(geom::order(a.0.1[0], b.0.1[0])));
        if !found.is_empty() {
            return found;
        }
        for mark in rows.iter().filter(|row| self.is_mark(row)) {
            let is_body = |body: &&Row| {
                !std::ptr::eq(body.0, mark.0) && self.belongs(mark, body, 0.4) && fonts_agree(mark.0, body.0)
            };
            found.extend(rows.iter().filter(is_body).map(|body| (*mark, *body)));
        }
        let gap = |(mark, body): &(Row, Row)| body.1[0] - mark.1[2];
        found.sort_by(|a, b| {
            let sources = |(mark, body): &(Row, Row)| (mark.0.source, body.0.source);
            geom::order(top(a), top(b)).then(geom::order(gap(a), gap(b))).then(sources(a).cmp(&sources(b)))
        });
        let mut used = BTreeSet::new();
        found.retain(|(mark, body)| {
            let is_new = !used.contains(&mark.0.source) && !used.contains(&body.0.source);
            if is_new {
                used.extend([mark.0.source, body.0.source]);
            }
            is_new
        });
        found
    }

    /// Splits by the marks, each with the rows that stand below its text.
    fn by_marks<'a>(&self, rows: &[Row<'a>], marks: &[(Row<'a>, Row<'a>)]) -> Vec<Entry<'a>> {
        let top = |(mark, body): &(Row, Row)| mark.1[1].min(body.1[1]);
        let before: Entry = rows.iter().copied().filter(|(_, b)| b[1] < top(&marks[0])).collect();
        let mut entries = self.by_indent(&before);
        let mut used: BTreeSet<i64> = before.iter().map(|(line, _)| line.source).collect();
        let reach = (0.75 * self.em).max(2.0 * self.glyph);
        for (i, (mark, body)) in marks.iter().enumerate() {
            let end = marks.get(i + 1).map_or(f64::INFINITY, top);
            let mut entry = vec![*mark, *body];
            used.extend([mark.0.source, body.0.source]);
            let mut last = *body;
            for row in rows {
                let (line, b) = row;
                if !used.contains(&line.source)
                    && b[1] >= body.1[1]
                    && b[1] < end
                    && (b[0] - body.1[0]).abs() <= reach
                    && row_gap(last, *row) <= 1.5 * self.em
                {
                    entry.push(*row);
                    used.insert(line.source);
                    last = *row;
                }
            }
            entry.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(a.0.source.cmp(&b.0.source)));
            entries.push(entry);
        }
        let rest: Entry = rows.iter().copied().filter(|(line, _)| !used.contains(&line.source)).collect();
        entries.extend(self.by_indent(&rest));
        let first = |entry: &Entry| geom::smallest(entry.iter().map(|(_, b)| b[1])).unwrap_or(0.0);
        entries.sort_by(|a, b| geom::order(first(a), first(b)));
        entries
    }

    /// Splits where a row begins that does not continue the one above.
    fn by_indent<'a>(&self, rows: &[Row<'a>]) -> Vec<Entry<'a>> {
        let Some(first) = rows.first() else { return Vec::new() };
        let is_indented = |row: &Row| row.1[0] - self.left > self.indent;
        let hangs = !is_indented(first);
        let mut entries = vec![vec![*first]];
        for pair in rows.windows(2) {
            let (previous, current) = (pair[0], pair[1]);
            let width = geom::width(&previous.1);
            let goes_on = || {
                hangs
                    && width >= 0.7 * self.width
                    && (current.1[0] - previous.1[0]).abs() <= 0.5 * self.indent
                    && fonts_agree(previous.0, current.0)
                    && row_gap(previous, current) <= self.indent
            };
            match entries.last_mut() {
                Some(entry) if width >= 0.8 * self.width || goes_on() || is_indented(&current) == hangs => {
                    entry.push(current);
                }
                _ => entries.push(vec![current]),
            }
        }
        entries
    }
}

/// Splits the lines of a note into its entries.
fn split<'a>(rows: &[Row<'a>]) -> Vec<Entry<'a>> {
    if rows.len() < 2 {
        return rows.iter().map(|row| vec![*row]).collect();
    }
    let em = geom::median(rows.iter().map(|row| row_scale(*row)));
    let glyphs: Vec<f64> = rows.iter().filter_map(|(line, _)| line.glyph_width).collect();
    let glyph = if glyphs.is_empty() { 0.5 * em } else { geom::median(glyphs) };
    let left = geom::smallest(rows.iter().map(|(_, b)| b[0])).unwrap_or(0.0);
    let width = geom::largest(rows.iter().map(|(_, b)| geom::width(b))).unwrap_or(0.0);
    let measure = Measure { em, glyph, left, width, indent: (1.5 * em).max(2.0 * glyph) };
    let cut = |starts: &[usize]| -> Vec<Entry<'a>> {
        let ends = starts[1..].iter().copied().chain([rows.len()]);
        starts.iter().zip(ends).map(|(start, end)| rows[*start..end].to_vec()).collect()
    };
    let has_heading = roles::section(&rows[0].0.text) == Some(roles::Section::Affiliations);
    let body = &rows[usize::from(has_heading)..];
    let text = body.iter().map(|(line, _)| &*line.text).collect::<Vec<_>>().join(" ");
    let is_numbered = |(line, b): &Row| re!(r"^\s*\d+[.)]\s+").is_match(&line.text) && (b[0] - left).abs() <= 0.5 * em;
    if body.iter().filter(|row| is_numbered(row)).count() >= 2 {
        let starts: Vec<usize> = (0..rows.len()).filter(|i| is_numbered(&rows[*i])).collect();
        let starts: Vec<usize> = [0].into_iter().chain(starts[1..].iter().copied()).collect();
        return cut(&starts);
    }
    let is_institution = re!(r"(?i)department|university|institute|hospital|centre|center|大学|学院|研究所|医院");
    if is_institution.is_match(&text)
        && body.windows(2).all(|w| row_gap(w[0], w[1]) <= 1.5 * em)
        && (has_heading || re!(r"[;；]\s*\d+\s*\D").is_match(&text))
    {
        return vec![rows.to_vec()];
    }
    let starts: Vec<usize> = (0..rows.len()).filter(|i| rows[*i].0.starts_footnote).collect();
    if starts.len() >= 2 || starts.first().is_some_and(|start| *start > 0) {
        let mut entries = split(&rows[..starts[0]]);
        entries.extend(cut(&starts));
        return entries;
    }
    let marks = measure.marks(rows);
    if marks.is_empty() { measure.by_indent(rows) } else { measure.by_marks(rows, &marks) }
}

/// Lines from the top, those in one row from the left.
fn by_rows<'a>(lines: &[&'a Line], size: Size) -> Vec<&'a Line> {
    let mut items: Vec<Row> = lines.iter().map(|l| (*l, geom::upright(&l.bbox, size, l.angle))).collect();
    items.sort_by(|a, b| geom::by_top(&a.1, &b.1));
    let em = geom::median(items.iter().map(|row| row_scale(*row)));
    let mut rows: Vec<Vec<Row>> = Vec::new();
    for item in items {
        let y = geom::center_y(&item.1);
        match rows.last_mut() {
            Some(row) if (y - geom::median(row.iter().map(|(_, b)| geom::center_y(b)))).abs() <= 0.5 * em => {
                row.push(item);
            }
            _ => rows.push(vec![item]),
        }
    }
    let sorted = rows.into_iter().flat_map(|mut row| {
        row.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
        row
    });
    sorted.map(|(line, _)| line).collect()
}

/// Builds the footnotes of a page. Gives the sources of their lines too.
pub(super) fn build(lines: &Lines, ids: &[Id], groups: &[BTreeSet<i64>], size: Size) -> (Vec<Block>, BTreeSet<i64>) {
    let by_source: BTreeMap<i64, Id> =
        ids.iter().filter(|id| lines[**id].is(Kind::PageFootnote)).map(|id| (lines[*id].source, *id)).collect();
    let is_marker =
        |l: &&Line| l.is_upright() && l.kind.is_none() && re!(r"^\d{1,4}[.)]?\Z").is_match(pyext::strip(&l.text));
    let markers: Vec<&Line> = lines.view(ids).into_iter().filter(is_marker).collect();
    let (mut blocks, mut used) = (Vec::new(), BTreeSet::new());
    for group in groups {
        let members: Vec<&Line> = group.iter().filter_map(|source| Some(&lines[*by_source.get(source)?])).collect();
        let angles: BTreeSet<i32> = members.iter().map(|l| l.angle).collect();
        for angle in angles {
            let own: Vec<&Line> = members.iter().copied().filter(|l| l.angle == angle).collect();
            let rows = in_order(&own, size);
            let mut boxes = tight_boxes(&rows, size);
            for entry in split(&rows) {
                let mut entry: Vec<&Line> = entry.into_iter().map(|(line, _)| line).collect();
                let mut repeated = BTreeSet::new();
                let mut marks = Vec::new();
                let bounds = geom::hull(entry.iter().map(|l| &boxes[&l.source])).unwrap_or_default();
                for marker in markers.iter().filter(|_| angle == 0) {
                    let (b, em) = (marker.ink_or_box(), lanes::scale(marker, &marker.bbox));
                    if used.contains(&marker.source) || geom::width(&b) > 4.0 * em {
                        continue;
                    }
                    let is_in_row = |l: &&&Line| geom::overlap_y(&b, &l.bbox) >= 0.4;
                    let is_beside = entry.iter().filter(is_in_row).any(|l| (b[2] - l.bbox[0]).abs() <= 0.5 * em);
                    if geom::share_in(&b, &bounds) < 0.55 && !(is_beside && b[2] >= bounds[0]) {
                        continue;
                    }
                    let mark = pyext::strip(&marker.text);
                    let begins = |l: &&Line| {
                        let rest = pyext::lstrip(&l.text).strip_prefix(mark);
                        rest.is_some_and(|rest| !rest.chars().next().is_some_and(pyext::is_decimal))
                            && (b[0] - l.bbox[0]).abs() <= 0.5 * em
                    };
                    if entry.iter().filter(is_in_row).any(begins) {
                        repeated.insert(marker.source);
                    }
                    marks.push(*marker);
                    boxes.insert(marker.source, b);
                }
                entry.extend(marks);
                let entry = by_rows(&entry, size);
                let shown = entry.iter().filter(|l| !repeated.contains(&l.source));
                let content = join::raw_lines(shown.map(|l| &*l.text));
                let Some(bbox) = geom::hull(entry.iter().map(|l| &boxes[&l.source])) else { continue };
                if content.is_empty() {
                    continue;
                }
                let mut block = Block::new(Kind::PageFootnote, bbox, angle, content);
                block.place.rows = entry.iter().filter_map(|l| l.row).collect();
                block.place.row = entry[0].row.filter(|_| entry.len() == 1 && entry[0].split_from_row);
                block.math = entry.iter().flat_map(|l| l.inline_math.iter().copied()).collect();
                block.tight = lanes::ink_hull(&entry, size);
                block.retain(&entry);
                used.extend(entry.iter().map(|l| l.source));
                blocks.push(block);
            }
        }
    }
    (blocks, used)
}

//! Blocks inside other blocks, and text that a table took in: the port of
//! `layout_native_conflicts.py`.

use std::collections::BTreeMap;

use blocks::block::{Block, Kind};
use soup::Soup;
use unicode_normalization::UnicodeNormalization;

use super::{Drawings, Proof, collision_kind, is_table_title, is_upright, lines, scaled, squeeze, text};
use crate::geom::{self, BBox, Size};
use crate::glyphs;

const UNIT: Size = [1.0, 1.0];

/// Whether a box is within the usual width of the lines.
fn is_in_lines(child: &BBox, lines: &[BBox], is_partial: bool) -> bool {
    if lines.iter().any(|line| geom::share_in(child, line) >= 0.5) {
        return true;
    }
    let trim = usize::from(is_partial).max((0.1 * (lines.len() - 1) as f64) as usize);
    let sorted = |edge: usize| {
        let mut edges: Vec<f64> = lines.iter().map(|line| line[edge]).collect();
        edges.sort_by(|a, b| geom::order(*a, *b));
        edges
    };
    let (left, right) = (sorted(0)[trim], sorted(2)[lines.len() - 1 - trim]);
    let center = geom::center_x(child);
    left <= center && center <= right
}

fn row_count(boxes: &[BBox]) -> usize {
    let mut boxes = boxes.to_vec();
    boxes.sort_by(|a, b| geom::order(geom::center_y(a), geom::center_y(b)));
    let mut bands: Vec<(f64, f64)> = Vec::new();
    for b in &boxes {
        let (center, height) = (geom::center_y(b), geom::height(b));
        match bands.last_mut() {
            Some(last) if center - last.0 <= 0.5 * height.max(last.1) => last.1 = last.1.max(height),
            _ => bands.push((center, height)),
        }
    }
    bands.len()
}

/// A block of several lines, with its area and its lines as if upright.
struct Parent<'a> {
    at: usize,
    block: &'a Block,
    outer: BBox,
    area: f64,
    angle: i32,
    lines: Vec<BBox>,
}

fn may_nest(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::List | Kind::ParagraphTitle | Kind::Equation)
}

/// Whether a tiny block inside another is a mark that means nothing.
fn is_noise(blocks: &[Block], at: usize, b: &BBox, parent: &Parent) -> bool {
    let child = &blocks[at];
    if geom::area(b) >= 0.012 * parent.area {
        return false;
    }
    if child.kind == Kind::Equation {
        return geom::height(b) < 0.01;
    }
    let all = text(child);
    let text = pyext::strip(&all);
    let is_sign = |c: char| "()[]{}=+-−×÷/∑∫∂√<>≤≥≈≠±∗·".contains(c);
    if !(1..=2).contains(&pyext::len(text)) || text.nfkc().any(is_sign) {
        return false;
    }
    if text.chars().all(|c| matches!(pyext::category(c).as_bytes()[0], b'P' | b'M') || pyext::category(c) == "Sk") {
        return true;
    }
    if text.chars().any(|c| pyext::category(c).starts_with('C') || pyext::category(c) == "Sm") {
        return false;
    }
    let [left, top, right, bottom] = geom::upright(b, UNIT, parent.angle);
    let em = geom::median(parent.lines.iter().map(geom::height));
    let band: Vec<&BBox> = parent.lines.iter().filter(|line| top < line[3] && bottom > line[1]).collect();
    let outer = geom::upright(&parent.outer, UNIT, parent.angle);
    let is_at_edge = |line: &BBox| (left - line[0]).abs().min((right - line[2]).abs()) <= em;
    if band.len() != 1 || !(is_at_edge(band[0]) || is_at_edge(&outer)) {
        return false;
    }
    !blocks.iter().enumerate().any(|(i, other)| {
        let Some(o) = other.bbox.filter(|o| i != at && i != parent.at && geom::area(o) <= 0.1 * parent.area) else {
            return false;
        };
        let o = geom::upright(&o, UNIT, parent.angle);
        may_nest(collision_kind(other))
            && (o[0] - right).max(left - o[2]) <= 2.0 * em
            && (o[1] - bottom).max(top - o[3]) <= em
    })
}

/// The points for blocks inside blocks of several lines.
pub fn nested(blocks: &[Block]) -> i32 {
    let (mut total, mut of_slivers) = (0, 0);
    for (at, block) in blocks.iter().enumerate() {
        if !matches!(collision_kind(block), Kind::Text | Kind::List) || lines(block).len() < 3 {
            continue;
        }
        let Some(outer) = block.bbox else { continue };
        let angle = block.hints.angle;
        let parent = Parent {
            at,
            block,
            outer,
            area: geom::area(&outer),
            angle,
            lines: lines(block).iter().map(|b| geom::upright(b, UNIT, angle)).collect(),
        };
        let rows = row_count(&parent.lines);
        if rows < 3 {
            continue;
        }
        let (points, only_slivers) = children(blocks, &parent, rows);
        if only_slivers {
            of_slivers = of_slivers.max(points);
        } else {
            total += points;
        }
    }
    total.max(of_slivers).min(60)
}

/// The points for the blocks inside one, and whether all are tiny.
fn children(blocks: &[Block], parent: &Parent, rows: usize) -> (i32, bool) {
    let Parent { outer, area, angle, lines, .. } = parent;
    let is_child = |(i, other): &(usize, &Block)| {
        let Some(b) = other.bbox.filter(|_| *i != parent.at && may_nest(collision_kind(other))) else { return false };
        let own = geom::area(&b);
        let coverage = geom::share_in(&b, outer);
        let least = if matches!(other.kind, Kind::Equation | Kind::ParagraphTitle) { 0.55 } else { 0.8 };
        0.0 < own
            && own <= 0.4 * area
            && coverage >= least
            && is_in_lines(&geom::upright(&b, UNIT, *angle), lines, coverage < 0.8)
            && !is_noise(blocks, *i, &b, parent)
    };
    let children: Vec<&Block> = blocks.iter().enumerate().filter(is_child).map(|(_, b)| b).collect();
    debug_assert!(!children.iter().any(|child| std::ptr::eq(*child, parent.block)));
    let (mut points, mut only_slivers) = (0, true);
    for child in &children {
        let Some(b) = child.bbox else { continue };
        let share = geom::area(&b) / area;
        let all = text(child);
        let count = pyext::len(pyext::strip(&all));
        if child.kind == Kind::Equation || share >= 0.1 {
            points += 15;
            only_slivers = false;
        } else if share < 0.025 && (1..=6).contains(&count) {
            let b = geom::upright(&b, UNIT, *angle);
            points += if lines.iter().any(|line| geom::share_in(&b, line) >= 0.5) { 8 } else { 4 };
        } else {
            points += 8;
            only_slivers = false;
        }
    }
    if let [child] = children[..]
        && points == 15
        && let Some(b) = child.bbox
    {
        let b = geom::upright(&b, UNIT, *angle);
        let is_display = child.kind == Kind::Equation && geom::width(&b) >= 0.25 && (rows >= 7 || *area >= 0.2);
        if !is_display && geom::area(&b) <= 0.12 * area && geom::height(&b) <= 0.04 {
            points = 9;
        }
    }
    (points, only_slivers)
}

/// The blocks with the lines of notes that stand among the text. `None` if
/// there are no such notes.
pub fn with_lines_of_notes(blocks: &[Block], proof: &Proof) -> Option<Vec<Block>> {
    let mut out: Option<Vec<Block>> = None;
    for (i, block) in blocks.iter().enumerate() {
        let members = &block.hints.glyphs;
        if block.kind != Kind::PageFootnote
            || collision_kind(block) != Kind::Text
            || !lines(block).is_empty()
            || members.is_empty()
        {
            continue;
        }
        let row = |line: &super::proof::SourceLine| {
            let own = line.chars().filter(|c| glyphs::contains(members, c.index)).map(|c| c.tight.unwrap_or(c.bbox));
            let b = geom::hull(&own.collect::<Vec<_>>())?;
            let [width, height] = proof.size;
            Some([b[0] / width, b[1] / height, b[2] / width, b[3] / height])
        };
        let rows: Vec<BBox> = proof.lines().iter().filter_map(row).collect();
        if !rows.is_empty() {
            out.get_or_insert_with(|| blocks.to_vec())[i].hints.lines = Some(rows);
        }
    }
    out
}

/// A row of characters as the page shows it, cut where wide gaps are.
pub struct Row {
    pub y: f64,
    pub parts: Vec<BBox>,
    pub words: Vec<String>,
    pub em: f64,
}

impl Row {
    fn text(&self) -> String {
        self.words.concat()
    }
}

/// The rows within some bounds, by their baselines or by their centers.
pub fn rows(proof: &Proof, bounds: &BBox, by_baseline: bool) -> Vec<Row> {
    struct Part {
        y: f64,
        bbox: BBox,
        height: f64,
        text: smol_str::SmolStr,
    }
    let mut parts: Vec<Part> = Vec::new();
    for span in proof.lines().iter().flat_map(|line| &line.spans).filter(|span| span.rotation % 360.0 == 0.0) {
        for c in &span.chars {
            let b = c.tight.unwrap_or(c.bbox);
            if pyext::strip(&c.text).is_empty() || geom::share_in(&b, bounds) < 0.9 || b[3] <= b[1] {
                continue;
            }
            let y = if by_baseline { c.origin.map_or(c.bbox[3], |o| o[1]) } else { geom::center_y(&b) };
            let height = geom::height(&b).max(geom::height(&c.bbox));
            parts.push(Part { y, bbox: b, height, text: c.text.clone() });
        }
    }
    if parts.is_empty() {
        return Vec::new();
    }
    let em = geom::median(parts.iter().map(|p| p.height));
    let gap = if by_baseline { 0.4 } else { 0.5 } * em;
    let compare = |a: &Part, b: &Part| (a.bbox, a.height, &a.text).partial_cmp(&(b.bbox, b.height, &b.text));
    let compare = |a: &Part, b: &Part| compare(a, b).unwrap_or(std::cmp::Ordering::Equal);
    parts.sort_by(|a, b| geom::order(a.y, b.y).then_with(|| compare(a, b)));
    let mut bands: Vec<(f64, Vec<Part>)> = Vec::new();
    for part in parts {
        match bands.last_mut() {
            Some((y, band)) if part.y - *y <= gap => band.push(part),
            _ => bands.push((part.y, vec![part])),
        }
    }
    let row = |(y, mut band): (f64, Vec<Part>)| {
        let em = geom::median(band.iter().map(|p| p.height));
        band.sort_by(compare);
        let mut row = Row { y, parts: Vec::new(), words: Vec::new(), em };
        for part in &band {
            match (row.parts.last_mut(), row.words.last_mut()) {
                (Some(last), Some(word)) if part.bbox[0] - last[2] <= em => {
                    *last = geom::union(last, &part.bbox);
                    word.push_str(&part.text);
                }
                _ => {
                    row.parts.push(part.bbox);
                    row.words.push(part.text.to_string());
                }
            }
        }
        row
    };
    bands.into_iter().map(row).collect()
}

/// Whether rules run along all four sides.
fn is_framed(bounds: &BBox, drawings: &Drawings) -> bool {
    let [left, top, right, bottom] = *bounds;
    let (width, height) = (right - left, bottom - top);
    let tolerance = width.min(height) * 0.025;
    let vertical = drawings.vertical().filter(|b| b[3].min(bottom) - b[1].max(top) >= 0.85 * height);
    let horizontal = drawings.horizontal().filter(|b| b[2].min(right) - b[0].max(left) >= 0.85 * width);
    let xs: Vec<f64> = vertical.map(geom::center_x).collect();
    let ys: Vec<f64> = horizontal.map(geom::center_y).collect();
    let is_near = |values: &[f64], edge: f64| values.iter().any(|v| (v - edge).abs() <= tolerance);
    is_near(&xs, left) && is_near(&xs, right) && is_near(&ys, top) && is_near(&ys, bottom)
}

/// The gaps between columns that at least half of the rows have.
fn stable_gutters(rows: &[&Row]) -> Vec<(f64, f64)> {
    let mut events: Vec<(f64, usize, i32)> = Vec::new();
    for (index, row) in rows.iter().enumerate() {
        for pair in row.parts.windows(2).filter(|pair| pair[1][0] > pair[0][2]) {
            events.push((pair[0][2], index, 1));
            events.push((pair[1][0], index, -1));
        }
    }
    let mut edges: Vec<f64> = events.iter().map(|e| e.0).collect();
    edges.sort_by(|a, b| geom::order(*a, *b));
    edges.dedup();
    let mut active: BTreeMap<usize, i32> = BTreeMap::new();
    let required = 2.max(rows.len().div_ceil(2));
    let mut gutters: Vec<(f64, f64)> = Vec::new();
    for pair in edges.windows(2) {
        let (left, right) = (pair[0], pair[1]);
        for (_, index, change) in events.iter().filter(|e| e.0 == left) {
            *active.entry(*index).or_default() += change;
        }
        active.retain(|_, count| *count != 0);
        if active.len() >= required {
            match gutters.last_mut() {
                Some(last) if last.1 == left => last.1 = right,
                _ => gutters.push((left, right)),
            }
        }
    }
    gutters
}

/// The rows of a table and the long lines above and below them.
struct Outside {
    top: f64,
    bottom: f64,
    /// Baseline, box and size.
    lines: Vec<(f64, BBox, f64)>,
}

fn outside(rows: &[Row], width: f64) -> Option<Outside> {
    let is_cells =
        |row: &&Row| row.parts.len() >= 3 && row.parts[row.parts.len() - 1][2] - row.parts[0][0] >= 0.5 * width;
    let cells: Vec<&Row> = rows.iter().filter(is_cells).collect();
    if cells.len() < 2 {
        return None;
    }
    let gutters = stable_gutters(&cells);
    if gutters.len() < 2 {
        return None;
    }
    let all = || cells.iter().flat_map(|row| &row.parts);
    let (top, bottom) = (geom::smallest(all().map(|b| b[1]))?, geom::largest(all().map(|b| b[3]))?);
    let mut lines = Vec::new();
    for row in rows {
        let [line] = row.parts[..] else { continue };
        if geom::width(&line) < 0.55 * width
            || gutters.iter().filter(|(left, right)| line[0] <= *left && line[2] >= *right).count() < 2
        {
            continue;
        }
        if line[3] < top - row.em || line[1] > bottom + row.em {
            lines.push((row.y, line, row.em));
        }
    }
    (lines.len() >= 3).then_some(Outside { top, bottom, lines })
}

/// Whether two framed panels with text between them became one table.
fn are_panels(drawings: &Drawings, bounds: &BBox, rows: &[Row]) -> bool {
    if rows.is_empty() {
        return false;
    }
    let em = geom::median(rows.iter().map(|row| row.em));
    let [left, top, right, bottom] = *bounds;
    let is_stroked = |b: &BBox| {
        drawings.paths.iter().any(|p| p.stroked && p.bbox.iter().zip(b).all(|(a, b)| (a - b).abs() < 0.4 * em))
    };
    let is_frame = |b: &&BBox| {
        left - em <= b[0]
            && b[0] < b[2]
            && b[2] <= right + em
            && top - em <= b[1]
            && b[1] < b[3]
            && b[3] <= bottom + em
            && geom::width(b) >= 0.6 * (right - left)
            && geom::height(b) >= 2.0 * em
            && is_stroked(b)
    };
    let frames: Vec<&BBox> = drawings.paths.iter().flat_map(|p| &p.rectangles).filter(is_frame).collect();
    frames.iter().any(|a| {
        frames.iter().any(|b| {
            let is_between = |row: &&Row| {
                a[3] < row.y
                    && row.y < b[1]
                    && row.parts[0][0] < a[0].min(b[0]) - em
                    && row.parts[row.parts.len() - 1][2] > a[0].max(b[0]) + 3.0 * em
            };
            b[1] - a[3] >= 2.0 * em
                && (b[0] - a[0]).abs() <= em
                && (b[2] - a[2]).abs() <= em
                && rows.iter().filter(is_between).count() >= 2
        })
    })
}

/// The cells that the file itself says a table has.
fn authored_cells(block: &Block) -> Vec<String> {
    let markup = block.plain();
    if block.hints.structure.is_none() || !block.is_plain() || !markup.starts_with("<table") {
        return Vec::new();
    }
    let soup = Soup::parse(&markup);
    let cells = soup.find_all(0, &["td", "th"]).into_iter().map(|cell| squeeze(&soup.text(cell, "", false)));
    let cells: Vec<String> = cells.filter(|text| !text.is_empty()).collect();
    if cells.len() >= 2 { cells } else { Vec::new() }
}

/// Whether a line goes on with the last column of the rows beside it.
fn continues_column(line: &BBox, beside: &[&Row], width: f64, em: f64) -> bool {
    let is_like = |row: &&&Row| {
        let [.., before, last] = row.parts[..] else { return false };
        (last[0] - line[0]).abs() <= em && geom::width(&last) >= 0.35 * width && before[2] + em < line[0]
    };
    beside.iter().filter(is_like).count() >= 2
}

/// From where to where the note of a table goes, if it has a raised mark.
fn note_band(block: &Block, rows: &[Row], proof: &Proof, bounds: &BBox, end: f64) -> Option<(f64, f64)> {
    let content = block.plain();
    let first = pyext::strip(content.split('\n').next().unwrap_or_default());
    if !block.is_plain() || !is_table_title(first) {
        return None;
    }
    let is_note =
        |row: &&Row| row.y > end && row.parts.len() == 1 && geom::width(&row.parts[0]) >= 0.55 * geom::width(bounds);
    let note = rows.iter().find(is_note)?;
    let (baseline, left, em) = (note.y, note.parts[0][0], note.em);
    let is_mark = |line: &&super::proof::SourceLine| {
        let mut chars = line.chars().filter(|c| !pyext::strip(&c.text).is_empty());
        let (Some(c), None) = (chars.next(), chars.next()) else { return false };
        let Some(origin) = c.origin.filter(|_| pyext::len(&c.text) == 1) else { return false };
        let b = c.tight.unwrap_or(c.bbox);
        let raise = baseline - origin[1];
        bounds[0] - em <= b[0]
            && b[0] <= left + em
            && (b[2] - left).abs() <= em
            && 0.2 * em <= raise
            && raise <= em
            && geom::height(&b) < 0.8 * em
    };
    proof.lines().iter().find(is_mark)?;
    let mut last = baseline;
    for row in rows.iter().filter(|row| row.y > baseline) {
        let [line] = row.parts[..] else { break };
        if row.y - last > 1.8 * em.max(row.em) || (line[0] - left).abs() > em {
            break;
        }
        last = row.y;
    }
    Some((baseline, last))
}

/// The points for long lines above and below the rows of a table that are in it.
pub fn outside_rows(blocks: &[Block], proof: &Proof) -> i32 {
    let mut best = 0;
    for block in blocks {
        let Some(b) = block.bbox else { continue };
        if block.kind != Kind::Table || !is_upright(block) || geom::area(&b) < 0.08 {
            continue;
        }
        let bounds = scaled(&b, proof.size);
        let width = geom::width(&bounds);
        if is_framed(&bounds, proof.drawings()) {
            continue;
        }
        let Some(suspect) = outside(&rows(proof, &bounds, false), width) else { continue };
        let rows = rows(proof, &bounds, true);
        if are_panels(proof.drawings(), &bounds, &rows) {
            best = best.max(60.min(10 * suspect.lines.len() as i32));
            continue;
        }
        let Some(verified) = outside(&rows, width) else { continue };
        let authored = authored_cells(block);
        let note = note_band(block, &rows, proof, &bounds, verified.bottom);
        let (upper, lower): (Vec<&Row>, Vec<&Row>) = (
            rows.iter().filter(|row| row.y < verified.top).collect(),
            rows.iter().filter(|row| row.y > verified.bottom).collect(),
        );
        let text_at = |y: f64| rows.iter().rfind(|row| row.y == y).map(Row::text).unwrap_or_default();
        let is_foreign = |(y, line, em): &&(f64, BBox, f64)| {
            let is_note = note.is_some_and(|(from, to)| from <= *y && *y <= to);
            let is_authored = || !authored.is_empty() && authored.iter().any(|cell| cell.contains(&text_at(*y)));
            let beside = if *y < verified.top { &upper } else { &lower };
            !is_note && !is_authored() && !continues_column(line, beside, width, *em)
        };
        let count = verified.lines.iter().filter(is_foreign).count() as i32;
        if count >= 3 {
            best = best.max(60.min(10 * count));
        }
    }
    best
}

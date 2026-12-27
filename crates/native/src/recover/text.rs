//! The text of a table: glyphs, rows, tokens and the content of cells. The
//! port of `text.py`.

use std::collections::{BTreeSet, HashMap};

use docvortex_core::tables;
use pyext::re;
use smol_str::SmolStr;

use super::{Input, hull, ink};
use crate::geom::{self, BBox};
use crate::join;
use crate::spatial::plain;

#[derive(Clone, Debug)]
pub struct Glyph {
    /// Its place in [`Text::glyphs`].
    pub id: usize,
    /// Its character in the page.
    pub source: usize,
    pub text: SmolStr,
    pub bbox: BBox,
    pub row: usize,
    pub follows_space: bool,
    pub follows_break: bool,
    /// Quarter turns against the table in degrees, `None` for other angles.
    pub direction: Option<i32>,
    pub advance: Option<BBox>,
    pub origin: Option<[f64; 2]>,
    /// A low line whose box was fitted to its ink.
    pub is_connector: bool,
}

impl Glyph {
    pub fn is_digit(&self) -> bool {
        pyext::all(&self.text, pyext::is_digit)
    }

    pub fn is_alnum(&self) -> bool {
        pyext::all(&self.text, pyext::is_alnum)
    }
}

#[derive(Clone, Debug)]
pub struct Token {
    pub text: String,
    pub bbox: BBox,
    pub glyphs: Vec<usize>,
    pub sources: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Row {
    pub index: usize,
    pub bbox: BBox,
    pub tokens: Vec<Token>,
    pub glyphs: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Text {
    pub glyphs: Vec<Glyph>,
    pub rows: Vec<Row>,
    /// The usual width and height of a glyph.
    pub width: f64,
    pub em: f64,
}

/// A part of a cell's content with the character it comes from.
pub type Part = (SmolStr, Option<usize>);

pub fn has_ideograph(text: &str) -> bool {
    text.chars().any(|c| matches!(c, '\u{3400}'..='\u{9fff}'))
}

/// The quarter turn of a direction against a table's.
fn relative(direction: f64, angle: i32) -> Option<i32> {
    let turn = (direction.to_degrees().rem_euclid(360.0) - f64::from(angle)).rem_euclid(360.0);
    let quarter = (pyext::round0(turn / 90.0) as i32 * 90) % 360;
    let error = (turn - f64::from(quarter) + 180.0).rem_euclid(360.0) - 180.0;
    (error.abs() <= 0.1).then_some(quarter)
}

fn turn(origin: [f64; 2], angle: i32) -> [f64; 2] {
    let [x, y] = origin;
    match angle {
        90 => [y, -x],
        180 => [-x, -y],
        270 => [-y, x],
        _ => origin,
    }
}

/// A box turned about the table's corner.
pub fn turned(bbox: &BBox, angle: i32) -> BBox {
    geom::upright(bbox, [0.0, 0.0], angle)
}

fn glyphs_of(input: &Input) -> Vec<Glyph> {
    let table = input.bbox;
    let (width, height) = (geom::width(&table), geom::height(&table));
    let origin = |c: &crate::model::Char| {
        let [x, y] = c.origin.filter(|o| o[0].is_finite() && o[1].is_finite())?;
        let (x, y) = (x - table[0], y - table[1]);
        Some(match input.angle {
            90 => [y, width - x],
            180 => [width - x, height - y],
            270 => [height - y, x],
            _ => [x, y],
        })
    };
    let boxes = input.chars.iter().map(|c| Some(c.bbox)).collect();
    let mut selected = tables::select_boxes(boxes, table, input.angle);
    let direction: Vec<Option<i32>> = input.chars.iter().map(|c| relative(c.direction, input.angle)).collect();
    let loose = |(c, turn): (&std::sync::Arc<crate::model::Char>, &Option<i32>)| {
        c.loose.filter(|_| turn.is_some_and(|t| t != 0))
    };
    let advances = input.chars.iter().zip(&direction).map(loose).collect();
    let advances: HashMap<usize, BBox> = tables::select_boxes(advances, table, input.angle)
        .into_iter()
        .filter_map(|(i, _, local)| Some((i, local?)))
        .collect();
    selected.sort_by_key(|(i, _, _)| (input.chars[*i].index, *i));
    let mut output: Vec<Glyph> = Vec::new();
    let (mut follows_space, mut follows_break) = (false, false);
    for (i, _, local) in selected {
        let c = &input.chars[i];
        if matches!(c.text.as_str(), "\r" | "\n") {
            (follows_break, follows_space) = (true, false);
            continue;
        }
        if c.is_space() {
            follows_space |= !follows_break;
            continue;
        }
        let text = plain(&c.text);
        let Some(bbox) = local.filter(|_| text.chars().any(|c| !pyext::is_space(c))) else { continue };
        if geom::height(&bbox) < 0.5 && !has_ideograph(&text) {
            continue;
        }
        output.push(Glyph {
            id: output.len(),
            source: c.index,
            text: text.into(),
            bbox,
            row: 0,
            follows_space,
            follows_break,
            direction: direction[i],
            advance: advances.get(&i).copied(),
            origin: origin(c),
            is_connector: false,
        });
        (follows_space, follows_break) = (false, false);
    }
    output
}

/// Corrects a direction that is upside down by where the baseline is.
fn by_baseline(glyph: &Glyph) -> Option<i32> {
    let angle = glyph.direction?;
    let Some(origin) = glyph.origin.filter(|_| angle != 0) else { return Some(angle) };
    let ink = || glyph.text.chars().any(pyext::is_alnum).then_some(glyph.bbox);
    let Some(reference) = glyph.advance.or_else(ink) else { return Some(angle) };
    let bbox = turned(&reference, angle);
    let y = turn(origin, angle)[1];
    let (above, below) = (y - bbox[1], bbox[3] - y);
    let height = geom::height(&bbox);
    let is_flipped = above >= -0.1 * height && below > 0.0 && below >= 2.0 * above && below - above >= 0.4 * height;
    Some(if is_flipped { (angle + 180) % 360 } else { angle })
}

/// Puts glyphs on rows, from top to bottom and left to right.
pub fn visual_rows(boxes: Vec<BBox>, ids: Vec<usize>, em: f64) -> Vec<Vec<usize>> {
    let every = |count| vec![(0..count).collect()];
    let count = boxes.len();
    tables::visual_rows(boxes, ids, em).unwrap_or_else(|| every(count))
}

fn rows_of(glyphs: &[Glyph], em: f64) -> Vec<Vec<usize>> {
    visual_rows(glyphs.iter().map(|g| g.bbox).collect(), glyphs.iter().map(|g| g.id).collect(), em)
}

/// The text of glyphs on one line, with spaces where there are gaps.
fn line_parts<'a>(glyphs: impl IntoIterator<Item = &'a Glyph>, em: f64, uses_advance: bool) -> Vec<Part> {
    let mut parts: Vec<Part> = Vec::new();
    let mut previous: Option<&Glyph> = None;
    let extent = |g: &Glyph| g.advance.filter(|_| uses_advance).unwrap_or(g.bbox);
    for glyph in glyphs {
        if let Some(previous) = previous {
            let gap = extent(glyph)[0] - extent(previous)[2];
            let edges = [previous.text.chars().next_back(), glyph.text.chars().next()];
            let mut edges = edges.into_iter().flatten();
            let is_gap = !glyph.follows_break
                && gap > f64::max(0.6, em * 0.2)
                && edges.all(|c| pyext::is_printable(c) && !matches!(c, '\u{3400}'..='\u{9fff}'));
            if (glyph.follows_space || is_gap) && !parts.last().is_some_and(|(text, _)| text.ends_with(' ')) {
                parts.push((SmolStr::new_static(" "), None));
            }
        }
        parts.push((glyph.text.clone(), Some(glyph.source)));
        previous = Some(glyph);
    }
    parts
}

fn concat(parts: &[Part]) -> String {
    parts.iter().map(|(text, _)| text.as_str()).collect()
}

/// Splits a row at gaps that are wider than those between words.
pub fn tokenize(glyphs: &[&Glyph], width: f64, em: f64) -> Vec<Token> {
    let gap = (2.0 * width).max(0.7 * em).max(2.0);
    let groups = glyphs.chunk_by(|a, b| b.bbox[0] - a.bbox[2] <= gap);
    let token = |group: &[&Glyph]| {
        let text = concat(&line_parts(group.iter().copied(), em, false));
        (!text.is_empty()).then(|| Token {
            text,
            bbox: hull(group.iter().map(|g| &g.bbox)),
            glyphs: group.iter().map(|g| g.id).collect(),
            sources: group.iter().map(|g| g.source).collect(),
        })
    };
    groups.filter_map(token).collect()
}

impl Text {
    pub fn new(input: &Input) -> Option<Self> {
        let mut glyphs = glyphs_of(input);
        if glyphs.is_empty() {
            return None;
        }
        let usual = |sizes: Vec<f64>| {
            let sizes: Vec<f64> = sizes.into_iter().filter(|s| *s > 0.0).collect();
            if sizes.is_empty() { 1.0 } else { geom::median(sizes).max(0.1) }
        };
        let width = usual(glyphs.iter().map(|g| geom::width(&g.bbox)).collect());
        let mut em = usual(glyphs.iter().map(|g| geom::height(&g.bbox)).collect());
        let mut rows = rows_of(&glyphs, em);
        let fitted = ink::fit(input, &glyphs, &rows, em);
        let is_fitted = fitted.is_some();
        if let Some(fitted) = fitted {
            glyphs = fitted;
            em = geom::median(glyphs.iter().map(|g| geom::height(&g.bbox))).max(0.1);
            rows = rows_of(&glyphs, em);
        }
        for glyph in &mut glyphs {
            glyph.direction = by_baseline(glyph);
            let mut chars = glyph.text.chars();
            let single = chars.next().filter(|_| chars.next().is_none());
            glyph.is_connector = is_fitted && single.is_some_and(|c| pyext::category(c) == "Pc");
        }
        for (index, row) in rows.iter().enumerate() {
            row.iter().for_each(|i| glyphs[*i].row = index);
        }
        let row = |(index, ids): (usize, Vec<usize>)| {
            let members: Vec<&Glyph> = ids.iter().map(|i| &glyphs[*i]).collect();
            let bbox = hull(members.iter().map(|g| &g.bbox));
            Row { index, bbox, tokens: tokenize(&members, width, em), glyphs: ids }
        };
        let rows = rows.into_iter().enumerate().map(row).collect();
        Some(Self { glyphs, rows, width, em })
    }

    /// The glyphs of a row in its order.
    pub fn members(&self, row: &Row) -> Vec<&Glyph> {
        row.glyphs.iter().map(|i| &self.glyphs[*i]).collect()
    }
}

/// What goes between two lines of a cell.
fn separator(content: &str, previous: &str, next: &str) -> &'static str {
    let (_, separator) = join::boundary(content, next);
    if separator.is_empty() {
        return "";
    }
    let (previous, next) = (pyext::strip(previous), pyext::strip(next));
    let is_sign = |text| matches!(text, "-" | "−" | "=" | "＝");
    if is_sign(previous) || is_sign(next) {
        return "";
    }
    let mut tail = previous.chars().rev();
    let (last, before) = (tail.next(), tail.next());
    if let Some(head) = next.chars().next().filter(|c| pyext::is_decimal(*c)) {
        match last {
            Some('~' | '～') => return "",
            Some('.' | '+') if before.is_some_and(pyext::is_decimal) => return "",
            Some(',' | ';') => return if re!(r"[A-Za-z]{3,}").is_match(previous) { separator } else { "" },
            Some(last) if pyext::is_decimal(last) => {
                if !(last.is_ascii() && head.is_ascii()) {
                    return "";
                }
                if next.bytes().all(|b| b.is_ascii_digit())
                    && (next.len() == 1 || re!(r"[0-9]\.[0-9]+$").is_match(previous))
                {
                    return "";
                }
            }
            _ => {}
        }
    }
    if re!(r"[0-9][A-Za-zµμ]+/[A-Za-z]$").is_match(previous) && re!(r"^[a-zµμ]+[0-9²³]+\Z").is_match(next) {
        return "";
    }
    separator
}

/// Whether an identifier such as "AB12C3" was broken at the cell's edge.
fn wraps_identifier(previous: (&str, &[Glyph]), next: (&str, &[Glyph]), cell: &BBox) -> bool {
    if !re!(r"^[A-Z][A-Z0-9]*\Z").is_match(previous.0) || !re!(r"^[A-Z0-9]*[0-9][A-Z0-9]*\Z").is_match(next.0) {
        return false;
    }
    let Some(first) = geom::first_min(next.1, |g| g.bbox[0]) else { return false };
    let width = geom::width(&first.bbox);
    if width <= 0.0 {
        return false;
    }
    let bounds = hull(previous.1.iter().map(|g| &g.bbox));
    let end = hull(next.1.iter().map(|g| &g.bbox))[2];
    (bounds[0] - cell[0]).max(cell[2] - bounds[2]) <= 1.1 * width
        && (first.bbox[0] - bounds[0]).min(bounds[2] - end) >= 0.5 * width
}

/// The direction of a cell's text, `None` if it is not clear.
pub fn direction(glyphs: &[&Glyph]) -> Option<i32> {
    let directions: BTreeSet<Option<i32>> = glyphs.iter().map(|g| g.direction).collect();
    if directions.len() <= 1 {
        return directions.into_iter().next().unwrap_or(Some(0));
    }
    let mut accepted = directions.into_iter().flatten().filter(|angle| baseline_supports(glyphs, *angle));
    let found = accepted.next();
    found.filter(|_| accepted.next().is_none())
}

/// Whether the glyphs that are turned otherwise stand on the baseline of the
/// rest.
fn baseline_supports(glyphs: &[&Glyph], angle: i32) -> bool {
    let anchors: Vec<(BBox, [f64; 2])> = glyphs
        .iter()
        .filter(|g| g.direction == Some(angle))
        .filter_map(|g| Some((turned(&g.bbox, angle), turn(g.origin?, angle))))
        .collect();
    if anchors.len() < 2 {
        return false;
    }
    let scale = geom::median(anchors.iter().map(|(b, _)| geom::height(b)));
    glyphs.iter().filter(|g| g.direction != Some(angle)).all(|glyph| {
        let is_flipped = glyph.direction.is_none_or(|d| (d - angle).rem_euclid(360) == 180);
        let Some(origin) = glyph.origin.filter(|_| is_flipped) else { return false };
        let bbox = turned(&glyph.bbox, angle);
        let origin = turn(origin, angle);
        let is_near = |(peer, at): &&(BBox, [f64; 2])| {
            (origin[1] - at[1]).abs() <= 0.15 * scale && geom::gap_x(peer, &bbox) <= 2.0 * scale
        };
        let near: Vec<&(BBox, [f64; 2])> = anchors.iter().filter(is_near).collect();
        let xs = || near.iter().map(|(_, at)| at[0]);
        let spread = xs().fold(f64::MIN, f64::max) - xs().fold(f64::MAX, f64::min);
        if near.len() < 2 || spread < 0.5 * scale {
            return false;
        }
        let center = geom::center_y(&bbox) - origin[1];
        let side = geom::median(near.iter().map(|(b, at)| geom::center_y(b) - at[1]));
        center * side > 0.0 && (center - side).abs() <= 0.6 * scale
    })
}

/// Gives low lines the height of the letters they connect.
fn raise_connectors(glyphs: &[&Glyph]) -> Vec<Glyph> {
    let mut output: Vec<Glyph> = glyphs.iter().map(|g| (*g).clone()).collect();
    let by_source: HashMap<usize, &Glyph> = glyphs.iter().map(|g| (g.source, *g)).collect();
    for mark in output.iter_mut().filter(|g| g.is_connector) {
        let Some(origin) = mark.origin else { continue };
        for (source, is_before) in [(mark.source.wrapping_sub(1), true), (mark.source + 1, false)] {
            let Some(peer) = by_source.get(&source).filter(|g| g.is_alnum()) else { continue };
            let Some(peer_origin) = peer.origin else { continue };
            let (left, right) = if is_before { (*peer, &*mark) } else { (&*mark, *peer) };
            if right.follows_space || right.follows_break || left.bbox[0] >= right.bbox[0] {
                continue;
            }
            let (top, bottom) = (peer.bbox[1], peer.bbox[3]);
            let height = bottom - top;
            if height > 0.0
                && geom::height(&mark.bbox) < 0.4 * height
                && mark.bbox[1] >= bottom - 0.1 * height
                && mark.bbox[3] <= bottom + 0.5 * height
                && (origin[1] - peer_origin[1]).abs() <= 0.25 * height
                && (-0.4 * height..=0.25 * height).contains(&(right.bbox[0] - left.bbox[2]))
            {
                (mark.bbox[1], mark.bbox[3], mark.row) = (top, bottom, peer.row);
                break;
            }
        }
    }
    output
}

/// Splits a row of a cell that is two lines close to each other.
fn split_bridged(row: Vec<Glyph>, em: f64, cell: Option<&BBox>) -> Vec<Vec<Glyph>> {
    let origins: Vec<f64> = row.iter().filter_map(|g| g.origin).map(|o| o[1]).collect();
    if row.len() < 2 || origins.len() != row.len() || origins.iter().all(|y| *y == origins[0]) {
        return vec![row];
    }
    let lines: Vec<Vec<Glyph>> =
        rows_of(&row, em).iter().map(|ids| ids.iter().map(|i| row[*i].clone()).collect()).collect();
    if lines.len() == 1 {
        return vec![row];
    }
    let mut heights = Vec::new();
    let mut baselines = Vec::new();
    for line in &lines {
        let centers = || line.iter().map(|g| geom::center_y(&g.bbox));
        if centers().fold(f64::MIN, f64::max) - centers().fold(f64::MAX, f64::min) > 0.3 * em {
            return vec![row];
        }
        heights.push(geom::median(line.iter().map(|g| geom::height(&g.bbox))));
        baselines.push(geom::median(line.iter().filter_map(|g| g.origin).map(|o| o[1])));
    }
    let tallest = heights.iter().copied().fold(f64::MIN, f64::max);
    if heights.iter().any(|h| *h < 2.0 / 3.0 * tallest) || baselines.windows(2).any(|w| w[1] - w[0] < 0.8 * tallest) {
        return vec![row];
    }
    for (i, pair) in lines.windows(2).enumerate() {
        let (upper, lower) = (&pair[0], &pair[1]);
        let is_even = heights[i].min(heights[i + 1]) >= 0.85 * tallest;
        if upper.len().min(lower.len()) >= 2 && is_even {
            continue;
        }
        let first = &lower[0].bbox;
        if let Some(cell) = cell.filter(|_| {
            is_even
                && upper.len() >= 2
                && lower.len() == 1
                && first[0] < upper[0].bbox[0]
                && baselines[i + 1] - baselines[i] >= tallest
                && upper.iter().all(|g| first[1] >= g.bbox[3])
        }) {
            let offset = first[0] - cell[0];
            let width = geom::width(first);
            let end = hull(upper.iter().map(|g| &g.bbox))[2];
            if (-0.5 * width..=1.5 * tallest).contains(&offset) && cell[2] - end <= offset.max(0.0) + 1.1 * width {
                continue;
            }
        }
        let (left, right) = if first[0] < upper[0].bbox[0] { (lower, upper) } else { (upper, lower) };
        if geom::center_x(&right[0].bbox) >= hull(left.iter().map(|g| &g.bbox))[2] {
            return vec![row];
        }
    }
    lines
}

/// The lines of a cell and the height of its text. The cell's direction has
/// to be clear.
pub fn cell_rows(glyphs: &[&Glyph], em: f64, cell: Option<&BBox>) -> (Vec<Vec<Glyph>>, f64) {
    let angle = direction(glyphs).unwrap_or(0);
    if angle == 0 {
        let glyphs = raise_connectors(glyphs);
        let boxes = glyphs.iter().map(|g| g.bbox).collect();
        let ids = glyphs.iter().map(|g| g.id).collect();
        let rows = glyphs.iter().map(|g| g.row as i64).collect();
        let groups =
            tables::cell_visual_groups(boxes, ids, rows, em).unwrap_or_else(|| vec![(0..glyphs.len()).collect()]);
        let group = |ids: Vec<usize>| ids.into_iter().map(|i| glyphs[i].clone()).collect();
        return (groups.into_iter().flat_map(|ids| split_bridged(group(ids), em, cell)).collect(), em);
    }
    let upright: Vec<Glyph> = glyphs
        .iter()
        .map(|g| Glyph { bbox: turned(&g.bbox, angle), advance: g.advance.map(|b| turned(&b, angle)), ..(*g).clone() })
        .collect();
    let height = geom::median(upright.iter().map(|g| geom::height(&g.bbox)));
    let row = |(row, ids): (usize, Vec<usize>)| ids.into_iter().map(|i| Glyph { row, ..upright[i].clone() }).collect();
    (rows_of(&upright, height).into_iter().enumerate().map(row).collect(), height)
}

/// The content of a cell in parts.
pub fn cell_parts(glyphs: &[&Glyph], em: f64, cell: Option<&BBox>) -> Vec<Part> {
    if glyphs.is_empty() {
        return Vec::new();
    }
    let angle = direction(glyphs).unwrap_or(0);
    let (rows, em) = cell_rows(glyphs, em, cell);
    let cell = cell.map(|b| if angle != 0 { turned(b, angle) } else { *b });
    let mut parts: Vec<Part> = Vec::new();
    let mut previous: (String, Vec<Glyph>) = Default::default();
    for mut row in rows {
        row.sort_by(|a, b| {
            geom::order(a.bbox[0], b.bbox[0]).then(geom::order(a.bbox[1], b.bbox[1])).then(a.id.cmp(&b.id))
        });
        let row_parts = line_parts(&row, em, angle != 0);
        let text = concat(&row_parts);
        if text.is_empty() {
            continue;
        }
        let content = concat(&parts);
        let is_open = |c: Option<char>| c.is_some_and(|c| !pyext::is_space(c));
        if is_open(content.chars().next_back()) && is_open(text.chars().next()) {
            if content.ends_with('\u{ad}') {
                if let Some((last, _)) = parts.iter_mut().rev().find(|(text, _)| !text.is_empty()) {
                    *last = last.strip_suffix('\u{ad}').unwrap_or(last).into();
                }
            } else {
                let separator = separator(&content, &previous.0, &text);
                let wraps =
                    || cell.is_some_and(|cell| wraps_identifier((&previous.0, &previous.1), (&text, &row), &cell));
                if !separator.is_empty() && !wraps() {
                    parts.push((SmolStr::new_static(separator), None));
                }
            }
        }
        parts.extend(row_parts);
        previous = (text, row);
    }
    parts
}

pub fn cell_text(glyphs: &[&Glyph], em: f64, cell: Option<&BBox>) -> String {
    concat(&cell_parts(glyphs, em, cell))
}

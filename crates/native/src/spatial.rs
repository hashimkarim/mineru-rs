//! Text laid out with spaces as it stands on the page: the port of
//! `spatial_text.py`.

use std::sync::Arc;

use crate::evidence::ligature;
use crate::geom::{self, BBox};
use crate::model::Char;

/// The text with plain quotes, dashes and spaces and without ligatures.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '‘' | '’' | '‚' | '′' => out.push('\''),
            '“' | '”' | '„' | '″' => out.push('"'),
            '‐' | '‑' | '‒' | '–' | '—' | '―' | '−' | '\u{2}' => out.push('-'),
            '\u{a0}' => out.push(' '),
            c => match ligature(c) {
                Some(text) => out.push_str(text),
                None => out.push(c),
            },
        }
    }
    out
}

struct Piece {
    text: String,
    bbox: BBox,
}

/// The characters whose centre lies in the box, in the order of the file.
pub fn within<'a>(chars: &'a [Arc<Char>], bbox: &BBox) -> Vec<&'a Arc<Char>> {
    let is_in = |c: &&Arc<Char>| geom::contains(bbox, geom::center_x(&c.bbox), geom::center_y(&c.bbox));
    let mut found: Vec<&Arc<Char>> = chars.iter().filter(is_in).collect();
    found.sort_by_key(|c| c.index);
    found
}

#[derive(Default)]
struct Segment<'a> {
    text: String,
    bbox: BBox,
    last: BBox,
    widths: Vec<f64>,
    awaits_space: bool,
    source: Option<&'a Arc<Char>>,
}

/// Runs of characters on a line, in the turned region.
fn pieces(chars: &[Arc<Char>], region: &BBox, angle: i32, adds_spaces: bool) -> Vec<Piece> {
    let size = [geom::width(region), geom::height(region)];
    let mut out = Vec::new();
    let mut segment = Segment::default();
    let mut finish = |segment: &mut Segment| {
        let segment = std::mem::take(segment);
        let text = pyext::strip(&plain(&segment.text)).to_string();
        if !text.is_empty() {
            out.push(Piece { text, bbox: geom::upright(&segment.bbox, size, angle) });
        }
    };
    for c in within(chars, region) {
        if matches!(c.text.as_str(), "\r" | "\n") {
            finish(&mut segment);
            continue;
        }
        if c.is_space() {
            segment.awaits_space |= !segment.text.is_empty();
            continue;
        }
        let Some(b) = geom::coerce(c.bbox) else { continue };
        let bbox = [b[0] - region[0], b[1] - region[1], b[2] - region[0], b[3] - region[1]];
        let height = geom::height(&bbox);
        let text = plain(&c.text);
        if height < 0.5 || text.is_empty() {
            continue;
        }
        if !segment.text.is_empty() {
            let (whole, last) = (segment.bbox, segment.last);
            let gap = bbox[0] - last[2];
            let width = geom::width(&whole);
            let overlaps = bbox[1] < whole[3] + 2.0 && bbox[3] > whole[1] - 2.0;
            let is_next_line =
                bbox[1] > last[3] + 2.0 || (bbox[1] > last[3] && gap < -5.0) || (width > 20.0 && gap < -(width * 0.5));
            let average = pyext::pysum(segment.widths.iter().copied()) / segment.widths.len() as f64;
            if !overlaps || is_next_line || gap >= 15.0 || (segment.awaits_space && gap > average * 2.2) {
                finish(&mut segment);
            } else if segment.awaits_space {
                segment.text.push(' ');
                segment.awaits_space = false;
            } else {
                let joins = |c: Option<char>| c.is_some_and(pyext::is_alnum);
                let is_word = joins(segment.text.chars().next_back()) && joins(text.chars().next());
                let is_apart = segment.source.is_some_and(|before| c.needs_space && before.index + 1 == c.index);
                if (is_word && gap > height * 0.35) || (adds_spaces && is_apart) {
                    segment.text.push(' ');
                }
            }
        }
        segment.bbox = if segment.text.is_empty() { bbox } else { geom::union(&segment.bbox, &bbox) };
        segment.text.push_str(&text);
        segment.last = bbox;
        segment.source = Some(c);
        segment.widths.push(geom::width(&bbox));
    }
    finish(&mut segment);
    out
}

fn rows(mut pieces: Vec<Piece>, width: f64, height: f64) -> Vec<Vec<Piece>> {
    let tolerance = f64::max(5.0, height * 0.5);
    pieces.sort_by(|a, b| {
        let row = |p: &Piece| pyext::round0(p.bbox[1] / tolerance);
        geom::order(row(a), row(b)).then_with(|| geom::order(a.bbox[0], b.bbox[0]))
    });
    let mut rows: Vec<Vec<Piece>> = Vec::new();
    for piece in pieces {
        let b = piece.bbox;
        let fits = rows.last().is_some_and(|row| {
            let Some(hull) = geom::hull(row.iter().map(|p| &p.bbox)) else { return false };
            let collides =
                |other: &Piece| other.bbox[2].min(b[2]) - other.bbox[0].max(b[0]) > f64::max(5.0, width / 3.0);
            let middle = (b[1] + b[3]) / 2.0;
            !row.iter().any(collides)
                && ((hull[1] <= middle && middle <= hull[3]) || (hull[1] <= b[1] && b[1] <= hull[3]))
                && hull[3].max(b[3]) - hull[1].min(b[1]) <= height * 1.8
        });
        match rows.last_mut().filter(|_| fits) {
            Some(row) => row.push(piece),
            None => rows.push(vec![piece]),
        }
    }
    let top = |row: &Vec<Piece>| geom::smallest(row.iter().map(|p| p.bbox[1])).unwrap_or(0.0);
    rows.iter_mut().for_each(|row| row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0])));
    rows.sort_by(|a, b| geom::order(top(a), top(b)));
    rows
}

/// Takes away empty lines around the text and what all lines are indented by.
fn trim(lines: Vec<String>) -> String {
    let lines: Vec<&str> = lines.iter().map(|line| pyext::rstrip(line)).collect();
    let indent = |line: &&str| line.len() - line.trim_start_matches(' ').len();
    let common = lines.iter().filter(|line| !line.is_empty()).map(indent).min().unwrap_or(0);
    let Some(first) = lines.iter().position(|line| !line.is_empty()) else { return String::new() };
    let last = lines.iter().rposition(|line| !line.is_empty()).unwrap_or(first);
    let lines: Vec<&str> = lines[first..=last].iter().map(|line| line.get(common..).unwrap_or("")).collect();
    lines.join("\n")
}

/// The text of a region. `keeps_gaps` shows larger gaps as empty lines,
/// `adds_spaces` puts spaces where the file lacks them.
pub fn project(chars: &[Arc<Char>], region: &BBox, angle: i32, keeps_gaps: bool, adds_spaces: bool) -> String {
    let Some(region) = geom::coerce(*region) else { return String::new() };
    lay_out(pieces(chars, &region, angle, adds_spaces), keeps_gaps)
}

/// Texts laid out as on the page.
pub fn project_items(items: &[(&str, BBox)]) -> String {
    let piece = |(text, bbox): &(&str, BBox)| Piece { text: text.to_string(), bbox: *bbox };
    lay_out(items.iter().filter(|(text, _)| !text.is_empty()).map(piece).collect(), false)
}

fn lay_out(mut pieces: Vec<Piece>, keeps_gaps: bool) -> String {
    pieces.retain(|p| p.bbox[2] > p.bbox[0] && p.bbox[3] > p.bbox[1]);
    if pieces.is_empty() {
        return String::new();
    }
    let widths = pieces.iter().map(|p| geom::width(&p.bbox) / pyext::len(&p.text) as f64);
    let width = geom::median(widths).max(0.1);
    let height = geom::median(pieces.iter().map(|p| geom::height(&p.bbox))).max(0.1);
    let mut lines: Vec<String> = Vec::new();
    let mut bottom: Option<f64> = None;
    for row in rows(pieces, width, height) {
        let Some(hull) = geom::hull(row.iter().map(|p| &p.bbox)) else { continue };
        if let Some(gap) = bottom.map(|bottom| hull[1] - bottom).filter(|gap| keeps_gaps && *gap > 1.25 * height) {
            let count = (pyext::round0(gap / height) - 1.0).max(1.0) as usize;
            lines.extend(std::iter::repeat_n(String::new(), count));
        }
        let mut line = String::new();
        let mut length = 0;
        for piece in row {
            let column = pyext::round0(piece.bbox[0] / width).max(0.0) as usize;
            let column = column.max(length + usize::from(!line.is_empty() && !line.ends_with(' ')));
            line.extend(std::iter::repeat_n(' ', column - length));
            line.push_str(&piece.text);
            length = column + pyext::len(&piece.text);
        }
        lines.push(line);
        bottom = Some(hull[3]);
    }
    trim(lines)
}

pub fn table_text(chars: &[Arc<Char>], region: &BBox, angle: i32) -> String {
    project(chars, region, angle, false, true)
}

//! Captions and notes of tables: the port of `table_annotations.py`.

use std::collections::{BTreeSet, HashMap};

use pyext::re;
use unicode_normalization::UnicodeNormalization;

use super::Annotation;
use super::rows::VisualRow;
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::model::{Kind, Line, Signature};

/// Lines that start like the caption of a table, with their upright boxes.
pub fn captions<'a>(lines: &[&'a Line], size: Size, angle: i32, em: f64) -> Vec<(&'a Line, BBox)> {
    let start =
        re!(r"(?i)^(?:table|tab\.?|表格?)[\s:.–—-]*(?:\d+|[ivxlcdm]+|[一二三四五六七八九十]+)\b(?P<suffix>.*)$");
    let is_caption = |line: &&&Line| {
        let text = pyext::strip(&line.text);
        let label = text.to_lowercase();
        let is_label = matches!(label.trim_end_matches('.'), "table" | "tab" | "表" | "表格");
        match start.captures(text) {
            Some(found) => {
                let suffix = found.name("suffix").map_or("", |m| m.as_str());
                let suffix = suffix.trim_matches([' ', '.', ':', '–', '—', '-']);
                if suffix.chars().next().is_some_and(pyext::is_lower) {
                    return false;
                }
            }
            None if !is_label => return false,
            None => {}
        }
        !is_label || !number_peers(line, lines, size, angle, em).is_empty()
    };
    lines.iter().filter(is_caption).map(|l| (*l, geom::upright(&l.bbox, size, angle))).collect()
}

/// The numbers right of a caption that is nothing but "Table".
pub fn number_peers<'a>(caption: &Line, lines: &[&'a Line], size: Size, angle: i32, em: f64) -> Vec<&'a Line> {
    let own = geom::upright(&caption.bbox, size, angle);
    let number = re!(r"(?i)^(?:\d+|[ivxlcdm]+|[一二三四五六七八九十]+)[.:：]?$");
    let mut peers: Vec<(f64, &Line)> = Vec::new();
    for line in lines.iter().filter(|l| l.source != caption.source && number.is_match(pyext::strip(&l.text))) {
        let bbox = geom::upright(&line.bbox, size, angle);
        if geom::overlap_y(&own, &bbox) >= 0.5 && (0.0..=4.0 * em).contains(&(bbox[0] - own[2])) {
            peers.push((bbox[0], line));
        }
    }
    peers.sort_by(|a, b| geom::order(a.0, b.0));
    peers.into_iter().map(|(_, line)| line).collect()
}

/// The caption nearest to a table below it.
pub fn caption_of<'a>(captions: &[(&'a Line, BBox)], core: &BBox, em: f64) -> Option<&'a Line> {
    let mut best: Option<(f64, &Line)> = None;
    for (line, bbox) in captions {
        let gap = core[1] - bbox[3];
        if geom::overlap_x(bbox, core) >= 0.05
            && (-em..=12.0 * em).contains(&gap)
            && best.is_none_or(|(least, _)| gap.abs() < least)
        {
            best = Some((gap.abs(), line));
        }
    }
    best.map(|(_, line)| line)
}

/// Joins the fragments of rows by line. Leaves out lines of the table, and
/// for captions also what reaches into its box.
pub fn build(kind: Kind, rows: &[VisualRow], excluded: &BTreeSet<i64>, core: Option<&BBox>) -> Option<Annotation> {
    let mut lines: Vec<(i64, BBox)> = Vec::new();
    for fragment in rows.iter().flat_map(|row| &row.fragments) {
        let reaches = |core: &BBox| fragment.local[3] > core[1] && geom::overlap_x(&fragment.local, core) >= 0.05;
        if excluded.contains(&fragment.line) || core.is_some_and(reaches) {
            continue;
        }
        match lines.iter_mut().find(|(id, _)| *id == fragment.line) {
            Some((_, bbox)) => *bbox = geom::union(bbox, &fragment.bbox),
            None => lines.push((fragment.line, fragment.bbox)),
        }
    }
    let bbox = geom::hull(lines.iter().map(|(_, b)| b))?;
    Some(Annotation { kind, bbox, lines })
}

/// The rows from the caption down to the table.
pub fn caption_rows(rows: &[VisualRow], caption: Option<&Line>, rule: &BBox, em: f64) -> Vec<VisualRow> {
    let Some(caption) = caption else { return Vec::new() };
    let holds = |row: &VisualRow| row.fragments.iter().any(|f| f.line == caption.source);
    let Some(start) = rows.iter().position(holds) else { return Vec::new() };
    let mut output: Vec<VisualRow> = Vec::new();
    for (i, row) in rows.iter().enumerate().skip(start) {
        let Some(row) = row.clip(rule, 2.0 * em) else { continue };
        let is_apart = |last: &VisualRow| (row.bbox[1] - last.bbox[3]).max(0.0) > 2.0 * em;
        if i > start && row.center >= rule[1] || output.last().is_some_and(is_apart) {
            break;
        }
        output.push(row);
    }
    if output.last().is_none_or(|last| rule[1] - last.bbox[3] > 2.0 * em) {
        output.clear();
    }
    output
}

/// A row that may be a note below a table.
#[derive(Debug)]
pub struct NoteRow {
    row: VisualRow,
    lines: BTreeSet<i64>,
    height: f64,
    fonts: Vec<Signature>,
    is_note: bool,
    /// The mark the note starts with, such as "a".
    marker: Option<String>,
}

impl NoteRow {
    pub fn is_possible(&self) -> bool {
        self.is_note || self.marker.is_some()
    }
}

/// "Table 3 …", with or without a colon.
pub fn starts_caption(text: &str) -> bool {
    re!(r"(?i)^(?:table|tab\.?|表格?)[\s:.–—-]*(?:\d+|[ivxlcdm]+|[一二三四五六七八九十]+)\b").is_match(text)
}

pub fn is_note(text: &str) -> bool {
    re!(r"(?i)^(?:notes?|sources?)\b|^(?:注释?|说明)\s*[:：]?|^for\s+[*†‡]|^[*†‡]\s*\S").is_match(pyext::strip(text))
}

/// Letters, numbers and symbols.
fn is_token(c: char) -> bool {
    pyext::category(c).starts_with(['L', 'N', 'S'])
}

fn marker_of(text: &str) -> Option<String> {
    let start = re!(r"^\s*[([{（［【]?(?P<marker>[^\s)\]}）］】.:：、]{1,3})[)\]}）］】]?[.:：、)]*\s+(?P<body>\S.*)$");
    let found = start.captures(text)?;
    let marker = pyext::casefold(&found.name("marker")?.as_str().nfkc().collect::<String>());
    (!marker.is_empty() && marker.chars().all(is_token)).then_some(marker)
}

pub fn note_rows(rows: &[VisualRow], lines: &[&Line], rule: &BBox, em: f64, size: Size, angle: i32) -> Vec<NoteRow> {
    let by_source: HashMap<i64, &Line> = lines.iter().map(|l| (l.source, *l)).collect();
    let note = |row: &VisualRow| {
        let row = row.clip(rule, 2.0 * em)?;
        let ids: BTreeSet<i64> = row.fragments.iter().map(|f| f.line).collect();
        let own: Vec<&Line> = ids.iter().filter_map(|id| by_source.get(id).copied()).collect();
        let height = if own.is_empty() {
            geom::height(&row.bbox)
        } else {
            geom::median(own.iter().map(|l| lanes::scale(l, &geom::upright(&l.bbox, size, angle))))
        };
        let fonts = own.iter().filter(|l| l.font_coverage >= 0.75).filter_map(|l| l.font.clone()).collect();
        let text = row.text();
        Some(NoteRow { lines: ids, height, fonts, is_note: is_note(&text), marker: marker_of(&text), row })
    };
    rows.iter().filter_map(note).collect()
}

/// The table whose notes are looked for.
pub struct Core<'a> {
    /// All lines of the page.
    pub all: &'a [&'a Line],
    /// The box between its rules.
    pub rule: &'a BBox,
    pub em: f64,
    pub size: Size,
    pub angle: i32,
    pub lines: &'a BTreeSet<i64>,
}

/// The rows below a table that are notes on it.
pub fn footnote_rows(core: &Core, rows: &[NoteRow]) -> Vec<VisualRow> {
    let (rule, em) = (core.rule, core.em);
    let mut selected = core.lines.clone();
    let mut bottom = rule[3];
    let mut first: Option<&NoteRow> = None;
    let mut output = Vec::new();
    for note in rows {
        let bbox = note.row.bbox;
        if bbox[3] <= bottom {
            continue;
        }
        if note.lines.is_subset(&selected) {
            bottom = bottom.max(bbox[3]);
            continue;
        }
        if first.is_some() && bbox[3] - rule[3] > 10.0 * em {
            break;
        }
        let is_marked = note.marker.as_ref().is_some_and(|marker| refers_to(core, marker));
        let limit = match first {
            Some(_) => 1.0,
            None if is_marked && !note.is_note => 0.75,
            None => 1.25,
        };
        if (bbox[1] - bottom).max(0.0) > limit * em {
            break;
        }
        let overlap = geom::overlap_x(&bbox, rule);
        let offset = (bbox[0] - rule[0]).abs();
        let fits = match first {
            None if note.is_note => overlap >= 0.35 && offset <= 2.0 * em && note.height <= 1.15 * em,
            None if is_marked => {
                overlap >= 0.5
                    && offset <= 3.0 * em
                    && note.height <= 1.05 * em
                    && note.height <= 0.9 * body_height(core)
            }
            None => false,
            Some(first) => {
                let shares_font = first.fonts.iter().any(|f| note.fonts.contains(f));
                (bbox[0] - first.row.bbox[0]).abs() <= 1.5 * em
                    && (0.75..=1.25).contains(&(note.height / first.height.max(0.1)))
                    && (first.fonts.is_empty() || note.fonts.is_empty() || shares_font)
                    && overlap >= 0.35
            }
        };
        if !fits {
            break;
        }
        first = first.or(Some(note));
        output.push(note.row.clone());
        selected.extend(&note.lines);
        bottom = bottom.max(bbox[3]);
    }
    output
}

/// Whether a cell shows the mark, raised or by itself.
fn refers_to(core: &Core, marker: &str) -> bool {
    let is_reference = |l: &&&Line| {
        core.lines.contains(&l.source)
            && (has_superscript(l, marker, core.size, core.angle) || has_token(&l.text, marker))
    };
    core.all.iter().any(|l| is_reference(&l))
}

fn has_token(text: &str, marker: &str) -> bool {
    let text = pyext::casefold(&text.nfkc().collect::<String>());
    if text.chars().filter(|c| !pyext::is_space(*c)).count() > 12 {
        return false;
    }
    let tokens: Vec<&str> = text.split(|c| !is_token(c)).filter(|t| !t.is_empty()).collect();
    tokens.len() <= 4 && tokens.contains(&marker)
}

fn has_superscript(line: &Line, marker: &str, size: Size, angle: i32) -> bool {
    let glyphs: Vec<(String, BBox)> = line
        .chars
        .iter()
        .filter(|c| c.is_visible())
        .filter_map(|c| {
            let bbox = geom::upright(&geom::coerce(c.bbox)?, size, angle);
            Some((pyext::casefold(&c.text.nfkc().collect::<String>()), bbox))
        })
        .collect();
    if glyphs.len() < 2 {
        return false;
    }
    let heights = |boxes: &[BBox]| geom::median(boxes.iter().map(geom::height));
    let centers = |boxes: &[BBox]| geom::median(boxes.iter().map(geom::center_y));
    for start in 0..glyphs.len() {
        let mut text = String::new();
        for end in start..glyphs.len() {
            text.push_str(&glyphs[end].0);
            if !marker.starts_with(&text) {
                break;
            }
            if text != marker {
                continue;
            }
            let own: Vec<BBox> = glyphs[start..=end].iter().map(|g| g.1).collect();
            let rest: Vec<BBox> = glyphs[..start].iter().chain(&glyphs[end + 1..]).map(|g| g.1).collect();
            let height = heights(&rest);
            if rest.is_empty() || height <= 0.0 {
                continue;
            }
            let full: Vec<BBox> = rest.iter().filter(|b| geom::height(b) >= 0.9 * height).copied().collect();
            if heights(&own) <= 0.85 * height && centers(&full) - centers(&own) >= 0.12 * height {
                return true;
            }
        }
    }
    false
}

/// The height of the larger text away from the table.
fn body_height(core: &Core) -> f64 {
    let range = core.rule[1] - 3.0 * core.em..=core.rule[3] + 10.0 * core.em;
    let mut heights: Vec<f64> = Vec::new();
    for line in core.all.iter().filter(|l| l.angle == core.angle && !core.lines.contains(&l.source)) {
        let bbox = geom::upright(&line.bbox, core.size, core.angle);
        if !range.contains(&geom::center_y(&bbox)) {
            heights.push(lanes::scale(line, &bbox));
        }
    }
    if heights.len() < 4 {
        return 1.25 * core.em;
    }
    heights.sort_by(|a, b| geom::order(*b, *a));
    heights.truncate(heights.len().div_ceil(4));
    geom::median(heights)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers_of_notes() {
        assert_eq!(marker_of("a) Estimated"), Some("a".into()));
        assert_eq!(marker_of("Total 3"), None);
        assert!(is_note("Source: census") && is_note("* p < 0.05") && !is_note("Notable"));
        assert!(has_token("12.5 a", "a") && !has_token("a long line of text", "a"));
    }
}

//! The lines on the page that the text of one element makes, and whether its
//! paragraphs were lost: the port of `tagged_paragraph.py`.

use std::sync::Arc;

use native::evidence::states_bold;
use native::geom::{self, BBox};
use native::model::Char;
use native::risk::are_stacked;
use pyext::re;

use crate::page::Object;

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub bbox: BBox,
    pub baseline: f64,
    pub em: f64,
    pub text: String,
    pub is_bold: bool,
}

pub fn ink(c: &Char) -> BBox {
    c.tight.unwrap_or(c.bbox)
}

pub fn letters(text: &str) -> usize {
    text.chars().filter(|c| pyext::is_alpha(*c)).count()
}

fn line(chars: &[&Arc<Char>]) -> Line {
    let mut text = String::new();
    let (mut boxes, mut sizes, mut baselines) = (Vec::new(), Vec::new(), Vec::new());
    let (mut bold, mut regular) = (0, 0);
    let mut right = None;
    for c in chars {
        if !c.has_text() {
            if !text.is_empty() && !text.ends_with(' ') {
                text.push(' ');
            }
            continue;
        }
        let loose = c.loose.unwrap_or(c.bbox);
        let em = geom::height(&loose);
        if right.is_some_and(|right| loose[0] - right > 0.18 * em) && !text.ends_with(' ') {
            text.push(' ');
        }
        text.push_str(&c.text);
        right = Some(loose[2]);
        boxes.push(ink(c));
        sizes.push(em);
        baselines.push(c.origin.map_or(loose[3], |o| o[1]));
        if states_bold(c.font.name(), c.font.flags, Some(f64::from(c.font.weight))) {
            bold += 1;
        } else if c.text.chars().all(pyext::is_alpha) {
            regular += 1;
        }
    }
    Line {
        bbox: geom::hull(&boxes).unwrap_or_default(),
        baseline: geom::median(baselines),
        em: geom::median(sizes),
        text: pyext::strip(&text).to_string(),
        is_bold: f64::from(bold) >= 0.85 * boxes.len() as f64 && regular < 4,
    }
}

/// Splits the text at each new row and at gaps between columns.
pub fn lines(members: &[Arc<Object>]) -> Vec<Line> {
    let mut out = Vec::new();
    let mut chars: Vec<&Arc<Char>> = Vec::new();
    let (mut left, mut right, mut baseline, mut line_em) = (0.0, 0.0, 0.0, 0.0);
    for c in members.iter().flat_map(|object| &object.chars) {
        if !c.has_text() {
            if !chars.is_empty() && c.text == " " {
                chars.push(c);
            }
            continue;
        }
        let bbox = c.loose.unwrap_or(c.bbox);
        if bbox[3] <= bbox[1] {
            continue;
        }
        let em = geom::height(&bbox);
        let y = c.origin.map_or(bbox[3], |o| o[1]);
        // Small raised or lowered characters belong to the line that they stand at.
        let is_script = em < 0.85 * line_em && f64::abs(y - baseline) <= 0.65 * line_em;
        let is_new = !is_script && f64::abs(y - baseline) > 0.45 * em
            || bbox[0] < left - 0.5 * em
            || bbox[0] - right > 1.5 * em;
        if !chars.is_empty() && is_new {
            out.push(line(&chars));
            chars.clear();
        }
        if chars.is_empty() {
            (baseline, line_em) = (y, em);
        }
        chars.push(c);
        (left, right) = (bbox[0], bbox[2]);
    }
    if !chars.is_empty() {
        out.push(line(&chars));
    }
    out
}

fn columns(lines: &[Line]) -> Vec<Vec<&Line>> {
    let mut sorted: Vec<&Line> = lines.iter().collect();
    sorted.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
    let mut columns: Vec<Vec<&Line>> = Vec::new();
    let mut right = f64::NEG_INFINITY;
    for line in sorted {
        if line.bbox[0] >= right {
            columns.push(Vec::new());
            right = line.bbox[2];
        }
        columns.last_mut().expect("a column was begun").push(line);
        right = right.max(line.bbox[2]);
    }
    columns.iter_mut().for_each(|column| column.sort_by(|a, b| geom::order(a.baseline, b.baseline)));
    columns
}

fn is_column_collapsed(lines: &[&Line], page_height: f64) -> bool {
    let is_leader = |line: &&&Line| re!(r"(?:\.{4,}|…{2,}|·{4,})\s*\d+\s*$").is_match(&line.text);
    if are_stacked(lines.iter().map(|l| (l.bbox[0], l.baseline, l.em, &*l.text)))
        || lines.iter().filter(is_leader).count() >= 3
    {
        return true;
    }
    if lines.len() < 4 {
        return false;
    }
    let em = geom::median(lines.iter().map(|l| l.em));
    let steps: Vec<f64> =
        lines.windows(2).map(|p| p[1].baseline - p[0].baseline).filter(|step| *step > 0.5 * em).collect();
    if steps.is_empty() {
        return false;
    }
    let step = geom::median(steps);
    let body: Vec<bool> = lines.iter().map(|l| !l.is_bold && l.em < 1.15 * em && letters(&l.text) >= 4).collect();
    if body.iter().filter(|b| **b).count() >= 3 {
        for (i, pair) in lines.windows(2).enumerate() {
            let (row, gap) = (pair[0], pair[1].baseline - pair[0].baseline);
            if !body[i + 1] || letters(&row.text) == 0 || gap < 0.75 * em {
                continue;
            }
            let is_heading = || re!(r"(?i)^(?:Chapter\s+\d+\b|\d+(?:\.\d+)+\s+\S)").is_match(&row.text);
            if row.is_bold || row.em >= 1.15 * em || gap >= 1.25 * step && is_heading() {
                return true;
            }
        }
    }
    if lines.len() < 6 || lines[lines.len() - 1].bbox[3] - lines[0].bbox[1] < 0.25 * page_height {
        return false;
    }
    let left = geom::smallest(lines.iter().map(|l| l.bbox[0])).unwrap_or(0.0);
    let width = geom::largest(lines.iter().map(|l| l.bbox[2])).unwrap_or(0.0) - left;
    let is_break = |(i, pair): (usize, &[&Line])| {
        let (a, b) = (pair[0], pair[1]);
        let gap = b.baseline - a.baseline;
        let starts = |c: char| pyext::is_upper(c) || pyext::is_digit(c) || ('\u{3400}'..='\u{9fff}').contains(&c);
        let is_start = b.text.chars().next().is_some_and(starts) || b.bbox[0] - left >= 0.6 * em;
        body[i]
            && body[i + 1]
            && (gap >= 1.65 * step
                || geom::width(&a.bbox) <= 0.78 * width
                    && a.text.ends_with(['.', '。', '!', '！', '?', '？'])
                    && (is_start || gap >= 1.25 * step))
    };
    lines.windows(2).enumerate().filter(|item| is_break(*item)).count() >= 2
}

/// Whether one paragraph holds what are several on the page.
pub fn is_collapsed(lines: &[Line], page_height: f64) -> bool {
    columns(lines).iter().any(|column| is_column_collapsed(column, page_height))
}

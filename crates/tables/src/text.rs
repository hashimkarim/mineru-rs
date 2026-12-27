//! Joins the text of a cell: the port of `integrations/table_text.py`, and of
//! the order of words in `lynxtsr/grid.py`.

use std::borrow::Cow;

use blocks::text::boundary;
use pyext::{is_space, re, strip};

use crate::{BBox, Kind};

/// Joins lines of HTML in a cell, with a space where words end.
pub fn join_lines(lines: impl IntoIterator<Item = String>) -> String {
    let mut lines: Vec<String> = lines.into_iter().filter(|line| !line.is_empty()).collect();
    if lines.len() < 2 {
        return lines.pop().unwrap_or_default();
    }
    let mut out = String::new();
    let mut context = String::new();
    let mut previous = String::new();
    // where the last text that can still be changed is
    let mut last: Option<(usize, usize)> = None;
    for line in &lines {
        let runs = Runs::read(line);
        let first = &runs.texts[0];
        if !context.is_empty() && !first.is_empty() {
            let (kept, separator) = line_boundary(&context, &previous, first);
            if kept.len() < context.len()
                && let Some((from, to)) = last
            {
                // The soft hyphen may be written as a character reference.
                let raw = &out[from..to];
                let sign = context.chars().next_back().map(String::from).unwrap_or_default();
                let reference = raw.rfind('&').filter(|at| soup::unescape(&raw[*at..]) == sign);
                let end = from + reference.unwrap_or(raw.len() - raw.chars().next_back().map_or(0, char::len_utf8));
                out.replace_range(end..to, "");
            }
            out += separator;
            context = kept.to_owned() + separator;
        }
        if let Some((from, to)) = runs.last {
            last = Some((out.len() + from, out.len() + to));
        }
        out += line;
        let end = &runs.texts[runs.texts.len() - 1];
        if runs.texts.len() > 1 {
            context.clone_from(end);
            previous.clone_from(end);
        } else if !end.is_empty() {
            context += end;
            previous.clone_from(end);
        }
    }
    out
}

/// The visible text of a line, in pieces between formulas and pictures.
struct Runs {
    texts: Vec<String>,
    /// The last text in the last piece.
    last: Option<(usize, usize)>,
}

impl Runs {
    fn read(line: &str) -> Self {
        let mut out = Self { texts: vec![String::new()], last: None };
        let mut from = 0;
        let markup = if line.contains('<') {
            re!(r#"(?si)<eq>.*?</eq>|<(?:[^<>"']|"[^"]*"|'[^']*')+>"#).captures_all(line)
        } else {
            vec![]
        };
        for tag in &markup {
            let tag = tag.get(0).expect("a match has a range");
            out.add(line, from, tag.start());
            if !re!(r"(?i)^</?(?:b|strong|i|em|u|s|del|strike|sub|sup)\b").is_match(tag.as_str()) {
                out.texts.push(String::new());
                out.last = None;
            }
            from = tag.end();
        }
        out.add(line, from, line.len());
        out
    }

    fn add(&mut self, line: &str, from: usize, to: usize) {
        if from < to {
            *self.texts.last_mut().expect("there is always one") += &soup::unescape(&line[from..to]);
            self.last = Some((from, to));
        }
    }
}

/// What to keep of the text so far, and what to put before the next line.
fn line_boundary<'a>(context: &'a str, previous: &str, next: &str) -> (&'a str, &'static str) {
    let (Some(end), Some(start)) = (context.chars().next_back(), next.chars().next()) else { return (context, "") };
    if is_space(end) || is_space(start) {
        return (context, "");
    }
    // Other hyphens may be part of a name.
    if let Some(kept) = context.strip_suffix('\u{ad}') {
        return (kept, "");
    }
    let (_, separator) = boundary(context, next);
    if separator.is_empty() || !pyext::is_digit(start) {
        return (context, separator);
    }
    let tail = previous.chars().next_back().unwrap_or(' ');
    if pyext::is_digit(tail) && !(tail.is_ascii() && start.is_ascii()) {
        return (context, "");
    }
    let rest = strip(next);
    if !rest.is_empty() && rest.bytes().all(|c| c.is_ascii_digit()) {
        // the rest of a number
        if re!(r"(?:[0-9][0-9,]*\.[0-9]*|\.[0-9]+)$").is_match(previous) || rest.len() == 1 && tail.is_ascii_digit() {
            return (context, "");
        }
    }
    let is_open = matches!(tail, ',' | ';') && !re!(r"[A-Za-z]{3,}").is_match(previous);
    if matches!(strip(previous), "+" | "-" | "−") || is_open {
        return (context, "");
    }
    (context, separator)
}

/// A piece of the text of a cell.
#[derive(Clone, Copy)]
pub(crate) struct Part<'a> {
    pub bbox: BBox,
    pub text: &'a str,
    pub kind: Kind,
}

pub(crate) enum Side {
    Left,
    Right,
}

/// The only picture of a cell, if it stands beside several lines of text.
pub(crate) fn side_picture(parts: &[Part]) -> Option<(usize, Side)> {
    if parts.len() < 3 {
        return None;
    }
    let mut objects = parts.iter().enumerate().filter(|(_, p)| p.kind != Kind::Text);
    let (index, object) = objects.next()?;
    let (Kind::Picture([left, top, right, bottom]), None) = (object.kind, objects.next()) else { return None };
    let text = || parts.iter().enumerate().filter(|(i, _)| *i != index).map(|(_, p)| p.bbox);
    let covered: Vec<f64> = text().map(|b| (b[1] + b[3]) / 2.0).filter(|y| (top..=bottom).contains(y)).collect();
    let least = covered.iter().copied().fold(f64::INFINITY, f64::min);
    let most = covered.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    let heights: Vec<f64> = text().map(|b| b[3] - b[1]).collect();
    if covered.len() < 2 || most - least < pyext::median(&heights) {
        return None;
    }
    if text().all(|b| right <= b[0]) {
        return Some((index, Side::Left));
    }
    text().all(|b| left >= b[2]).then_some((index, Side::Right))
}

/// The text of a cell in reading order.
pub(crate) fn order(parts: &[Part]) -> String {
    let Some((index, side)) = side_picture(parts) else { return order_lines(parts) };
    let text = order_lines(&[&parts[..index], &parts[index + 1..]].concat());
    let picture = parts[index].text;
    match side {
        Side::Left => format!("{picture}{text}"),
        Side::Right => format!("{text}{picture}"),
    }
}

fn order_lines(parts: &[Part]) -> String {
    let mut words: Vec<([f64; 3], &str)> = parts
        .iter()
        .map(|p| ([(p.bbox[1] + p.bbox[3]) / 2.0, p.bbox[0], (p.bbox[3] - p.bbox[1]).abs()], p.text))
        .collect();
    words.sort_by(|(a, s), (b, t)| a.partial_cmp(b).expect("places are numbers").then_with(|| s.cmp(t)));
    let mut lines: Vec<Vec<(f64, &str)>> = Vec::new();
    let (mut top, mut height) = (0.0, 0.0);
    for ([middle, left, h], text) in words {
        if lines.is_empty() || middle - top > 0.5 * f64::max(height, h).max(1e-6) {
            lines.push(Vec::new());
            (top, height) = (middle, h);
        }
        lines.last_mut().expect("there is a line").push((left, text));
    }
    join_lines(lines.into_iter().map(|mut line| {
        line.sort_by(|a, b| a.partial_cmp(b).expect("places are numbers"));
        join_words(line.into_iter().map(|(_, text)| text))
    }))
}

fn is_cjk(c: char) -> bool {
    matches!(c, '\u{3040}'..='\u{30ff}' | '\u{3400}'..='\u{9fff}' | '\u{ac00}'..='\u{d7a3}' | '\u{20000}'..='\u{323af}')
}

/// Joins the parts of a line, with spaces except in Chinese and numbers.
fn join_words<'a>(parts: impl Iterator<Item = &'a str>) -> String {
    let mut out = String::new();
    let mut before: Cow<str> = "".into();
    for part in parts.filter(|part| !part.is_empty()) {
        let mut ends = before.chars().rev();
        if let Some(left) = ends.next() {
            let right = part.chars().next().expect("it is not empty");
            let goes_on = |c: char| left == '.' && c.is_ascii_digit() || left == '-' && c.is_ascii_alphanumeric();
            let is_close = is_space(left)
                || is_space(right)
                || is_cjk(left) && is_cjk(right)
                || right.is_ascii_digit() && ends.next().is_some_and(goes_on);
            if !is_close {
                out.push(' ');
            }
        }
        out += part;
        before = part.into();
    }
    out
}

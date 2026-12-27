//! Finds the cell of each word: `match_ocr_cell` of
//! `unet_table/utils_table_recover.py`.

use pyext::{is_alpha, is_digit, is_space, re, strip, sum};

use crate::{BBox, Kind, Quad, Word, corners};

/// Text in a cell.
#[derive(Clone)]
pub struct Entry {
    pub quad: Quad,
    pub text: String,
    pub kind: Kind,
}

impl Entry {
    /// From the first to the third corner.
    pub fn bbox(&self) -> BBox {
        diagonal(&self.quad)
    }
}

pub fn diagonal([a, _, c, _]: &Quad) -> BBox {
    [a[0], a[1], c[0], c[1]]
}

pub fn text_height(words: &[Word]) -> Option<f64> {
    let long = words.iter().filter(|w| pyext::len(&w.text) > 1);
    let heights: Vec<f64> = long.map(|w| f64::from((w.quad[2][1] as f32 - w.quad[0][1] as f32).abs())).collect();
    (heights.len() >= 3).then(|| pyext::median(&heights))
}

/// About how wide a character is.
fn weight(c: char) -> f64 {
    match c {
        '\u{4e00}'..='\u{9fff}' => 1.8,
        _ if is_digit(c) || is_alpha(c) => 1.0,
        _ if is_space(c) => 0.35,
        ',' | '.' | '-' | '+' | '%' | '/' | ':' | ';' | '\'' | '"' => 0.45,
        _ => 0.8,
    }
}

fn ratio(part: f64, whole: f64) -> f64 {
    if whole > 0.0 { part / whole } else { 0.0 }
}

/// How a word and a cell overlap.
struct Overlap {
    width: f64,
    coverage: f64,
    iou: f64,
    is_match: bool,
    /// Whether the cell is in the line of the word.
    is_level: bool,
}

fn overlap(a: &BBox, b: &BBox) -> Overlap {
    let touches = !(a[2] < b[0] || a[0] > b[2] || a[3] < b[1] || a[1] > b[3]);
    let width = (a[2].min(b[2]) - a[0].max(b[0])).max(0.0);
    let height = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
    let shared = width * height;
    let area = |b: &BBox| (b[2] - b[0]) * (b[3] - b[1]);
    let all = area(a) + area(b) - shared;
    let iou = match touches {
        true if all != 0.0 => shared / all,
        true => 1.0,
        false => 0.0,
    };
    Overlap {
        width,
        coverage: ratio(shared, area(a)),
        iou,
        is_match: touches && ratio(area(a) - shared, area(a)) < 0.6 || iou > 0.8,
        is_level: touches && ratio(height, a[3] - a[1]) >= 0.6 && width > 0.0,
    }
}

/// The least width of a part of a word that can be split off.
fn least_width(text: &str, bbox: &BBox) -> f64 {
    let width = bbox[2] - bbox[0];
    let weights: Vec<f64> = strip(text).chars().map(weight).collect();
    if weights.is_empty() || width <= 0.0 {
        return f64::INFINITY;
    }
    let least = weights.iter().copied().fold(f64::INFINITY, f64::min);
    (width * least / sum(weights) * 0.7).max(width * 0.04)
}

/// Whether cells follow each other in a row.
fn are_neighbours(cells: &[BBox]) -> bool {
    cells.windows(2).all(|pair| {
        let (a, b) = (&pair[0], &pair[1]);
        let shared = a[3].min(b[3]) - a[1].max(b[1]);
        let height = (a[3] - a[1]).min(b[3] - b[1]);
        let width = (a[2] - a[0]).min(b[2] - b[0]);
        height > 0.0 && shared / height >= 0.6 && (b[0] - a[2]).abs() <= (width * 0.3).max(2.0)
    })
}

/// Splits text that is one number, date or word for each cell.
fn tokens(text: &str, count: usize) -> Option<Vec<String>> {
    let pattern = re!(
        r"\d{4}[-/]\d{1,2}[-/]\d{1,2}|[-+]?\d{1,3}(?:,\d{3})+(?:\.\d{2})?%?|[-+]?\d+(?:\.\d+)?%?|[A-Za-z]+|[\x{4e00}-\x{9fff}]+"
    );
    let text = strip(text);
    let found = pattern.find_all(text);
    let is_all = found.len() == count && strip(&pattern.sub("", text)).is_empty();
    is_all.then(|| found.into_iter().map(Into::into).collect())
}

/// Splits text where the edges of the cells are.
fn cut(text: &str, bbox: &BBox, cells: &[BBox]) -> Option<Vec<String>> {
    let text: Vec<char> = strip(text).chars().collect();
    let width = bbox[2] - bbox[0];
    if text.len() < cells.len() || width <= 0.0 {
        return None;
    }
    let total = sum(text.iter().map(|c| weight(*c)));
    let mut ends = Vec::new();
    let mut end = 0.0;
    for c in &text {
        end += weight(*c);
        ends.push(end);
    }
    let mut cuts = vec![0];
    let mut places = vec![bbox[0]];
    for (i, pair) in cells.windows(2).enumerate() {
        let edge = (pair[0][2] + pair[1][0]) / 2.0;
        let target = total * ((edge - bbox[0]) / width).clamp(0.0, 1.0);
        let at = ends.partition_point(|e| *e < target) + 1;
        let most = text.len() - (cells.len() - i - 1);
        let at = at.max(cuts[i] + 1).min(most);
        if at <= cuts[i] {
            return None;
        }
        cuts.push(at);
        places.push(edge.clamp(bbox[0], bbox[2]));
    }
    cuts.push(text.len());
    places.push(bbox[2]);
    let mut out = Vec::new();
    for (cut, place) in cuts.windows(2).zip(places.windows(2)) {
        let part: String = text[cut[0]..cut[1]].iter().collect();
        let part = strip(&part);
        // The box may only be a little too large.
        if part.is_empty() || place[1] - place[0] < width * sum(part.chars().map(weight)) / total * 0.6 {
            return None;
        }
        out.push(part.to_owned());
    }
    Some(out)
}

/// Splits a word over cells that are next to each other.
fn split(word: &Word, bbox: &BBox, cells: &[BBox], mut among: Vec<usize>) -> Option<Vec<(usize, Entry)>> {
    if among.len() < 2 {
        return None;
    }
    among.sort_by(|a, b| cells[*a][0].total_cmp(&cells[*b][0]));
    let places: Vec<BBox> = among.iter().map(|i| cells[*i]).collect();
    if !are_neighbours(&places) {
        return None;
    }
    let texts = tokens(&word.text, among.len()).or_else(|| cut(&word.text, bbox, &places))?;
    let part = |((i, cell), text): ((usize, &BBox), String)| {
        let [mut x0, mut y0, mut x1, mut y1] =
            [bbox[0].max(cell[0]), bbox[1].max(cell[1]), bbox[2].min(cell[2]), bbox[3].min(cell[3])];
        if x1 <= x0 {
            (x0, x1) = (cell[0], cell[2]);
        }
        if y1 <= y0 {
            (y0, y1) = (bbox[1], bbox[3]);
        }
        (i, Entry { quad: corners([x0, y0, x1, y1]), text, kind: Kind::Text })
    };
    Some(among.into_iter().zip(&places).zip(texts).map(part).collect())
}

/// The cell that is clearly better than the others.
fn best(bbox: &BBox, cells: &[BBox], among: &[usize], overlaps: &[Overlap]) -> Option<usize> {
    if let [only] = among {
        return Some(*only);
    }
    let mut ranked = among.to_vec();
    let score = |i: usize| (overlaps[i].coverage, overlaps[i].iou);
    ranked.sort_by(|a, b| score(*b).partial_cmp(&score(*a)).expect("they are numbers"));
    let first = ranked[0];
    let (most, second) = (overlaps[first].coverage, overlaps[ranked[1]].coverage);
    let (x, y) = ((bbox[0] + bbox[2]) / 2.0, (bbox[1] + bbox[3]) / 2.0);
    let holds = |i: &&usize| {
        let [x0, y0, x1, y1] = cells[**i];
        x0 <= x && x < x1 && y0 <= y && y <= y1
    };
    let mut hits = among.iter().filter(holds);
    let is_only = hits.next() == Some(&first) && hits.next().is_none();
    (is_only && most >= 0.55 && most - second >= 0.15 || most >= 0.65 && most - second >= 0.2).then_some(first)
}

/// The cell of a formula or picture, which is never split.
fn whole(bbox: &BBox, cells: &[BBox], overlaps: &[Overlap]) -> Option<usize> {
    let valid = |b: &BBox| b.iter().all(|v| v.is_finite()) && b[2] > b[0] && b[3] > b[1];
    let valid: Vec<usize> = (0..cells.len()).filter(|i| valid(&cells[*i])).collect();
    let center = [(bbox[0] + bbox[2]) / 2.0, (bbox[1] + bbox[3]) / 2.0];
    let holds = |b: &BBox| (0..2).all(|k| b[k] <= center[k] && center[k] < b[k + 2]);
    let squares = |d: [f64; 2]| d[0] * d[0] + d[1] * d[1];
    let away = |b: &BBox| squares([0, 1].map(|k| (b[k] + b[k + 2]) / 2.0 - center[k]));
    let outside = |b: &BBox| squares([0, 1].map(|k| (b[k] - center[k]).max(center[k] - b[k + 2]).max(0.0)));
    let least = |among: Vec<usize>, score: &dyn Fn(usize) -> f64| {
        let rank = |i: usize| [score(i), away(&cells[i]), cells[i][0], cells[i][1], cells[i][2], cells[i][3]];
        among.into_iter().min_by(|a, b| rank(*a).partial_cmp(&rank(*b)).expect("they are numbers"))
    };
    let within: Vec<usize> = valid.iter().copied().filter(|i| holds(&cells[*i])).collect();
    let touched: Vec<usize> = valid.iter().copied().filter(|i| overlaps[*i].coverage > 0.0).collect();
    match (within.is_empty(), touched.is_empty()) {
        (false, _) => least(within, &|i| -overlaps[i].coverage),
        (true, false) => least(touched, &|i| -overlaps[i].coverage),
        (true, true) => least(valid, &|i| outside(&cells[i])),
    }
}

/// The text of each cell, and the words without a cell.
pub fn assign<'w>(words: &'w [Word], cells: &[BBox]) -> (Vec<Vec<Entry>>, Vec<&'w Word>) {
    let mut out: Vec<Vec<Entry>> = vec![Vec::new(); cells.len()];
    let mut left = Vec::new();
    for word in words {
        let bbox = diagonal(&word.quad);
        let overlaps: Vec<Overlap> = cells.iter().map(|cell| overlap(&bbox, cell)).collect();
        let entry = || Entry { quad: word.quad, text: word.text.clone(), kind: word.kind };
        if word.kind != Kind::Text {
            match whole(&bbox, cells, &overlaps) {
                Some(i) => out[i].push(entry()),
                None => left.push(word),
            }
            continue;
        }
        let which = |test: &dyn Fn(&Overlap) -> bool| -> Vec<usize> {
            (0..cells.len()).filter(|i| test(&overlaps[*i])).collect()
        };
        let level = which(&|o| o.is_level);
        let mut parts = None;
        if level.len() > 1 {
            let least = least_width(&word.text, &bbox);
            let wide = level.into_iter().filter(|i| overlaps[*i].width >= least).collect();
            parts = split(word, &bbox, cells, wide);
        }
        if parts.is_none() {
            let matches = which(&|o| o.is_match);
            if matches.is_empty() {
                left.push(word);
                continue;
            }
            if let Some(i) = best(&bbox, cells, &matches, &overlaps) {
                out[i].push(entry());
                continue;
            }
            parts = split(word, &bbox, cells, matches);
        }
        match parts {
            Some(parts) => parts.into_iter().for_each(|(i, part)| out[i].push(part)),
            None => left.push(word),
        }
    }
    (out, left)
}

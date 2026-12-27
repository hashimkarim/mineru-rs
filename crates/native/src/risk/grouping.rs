//! Lines that went to the wrong paragraph, and paragraphs, programs and
//! tables without their breaks: the port of `layout_paragraph_risk.py` and
//! `layout_grouping_risk.py`.

use blocks::block::{Block, Content, Kind};
use blocks::span::{Span, Styles};
use pyext::re;

use super::{Proof, is_crop, is_table_title, is_upright, letters, lines, squeeze, text};
use crate::captions;
use crate::geom::{self, BBox};

/// The points for the last line of a paragraph at the start of the next.
pub fn paragraphs(blocks: &[Block]) -> i32 {
    let mut previous: Option<(f64, f64)> = None;
    for pair in blocks.windows(2) {
        let [before, after] = pair else { continue };
        if pair.iter().any(|b| b.kind != Kind::Text || !is_upright(b)) {
            continue;
        }
        let (Some(last), [tail, start, ..]) = (lines(before).last(), lines(after)) else { continue };
        let width = last[2].max(start[2]) - tail[0];
        let indent = last[0] - tail[0];
        if width <= 0.0
            || !(0.025 * width <= indent && indent <= 0.18 * width)
            || (last[0] - start[0]).abs() > 0.02 * width
            || (last[2] - start[2]).abs() > 0.1 * width
            || tail[2] > last[2].min(start[2]) - 0.18 * width
        {
            continue;
        }
        let height = geom::height(last);
        let (step, next) = (tail[1] - last[1], start[1] - tail[1]);
        if !(0.7 * height <= step && step <= 2.6 * height) || step <= 0.0 || !(0.7 * step <= next && next <= 1.4 * step)
        {
            continue;
        }
        let content = before.plain();
        let content = pyext::rstrip(&content);
        let ends = ['.', '。', '!', '！', '?', '？', ':', '：', ';', '；', '”', '»'];
        if content.is_empty() || content.ends_with(ends) {
            continue;
        }
        let is_same = |(left, right): (f64, f64)| (last[0] - left).abs().max((last[2] - right).abs()) <= 0.04 * width;
        if previous.is_some_and(is_same) {
            return 22;
        }
        previous = Some((last[0], last[2]));
    }
    if previous.is_some() { 8 } else { 0 }
}

/// How an entry of a list begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Bullet,
    Parentheses(u32),
    Dot(u32),
    Parenthesis(u32),
}

impl Item {
    pub fn of(text: &str) -> Option<Self> {
        let found = re!(r"^\s*(?:([•▪◦●‣])|\((\d{1,4})\)|(\d{1,4})([.)])(?![.\d]))").captures(text)?;
        if letters(text) < 4 {
            return None;
        }
        let number = |i: usize| found.get(i).and_then(|m| pyext::parse_int(m.as_str())).map(|n| n as u32);
        Some(match (number(2), number(3)) {
            (Some(n), _) => Self::Parentheses(n),
            (_, Some(n)) if &found[4] == "." => Self::Dot(n),
            (_, Some(n)) => Self::Parenthesis(n),
            _ => Self::Bullet,
        })
    }

    pub fn follows(self, before: Self) -> bool {
        match (before, self) {
            (Self::Bullet, Self::Bullet) => true,
            (Self::Parentheses(a), Self::Parentheses(b))
            | (Self::Dot(a), Self::Dot(b))
            | (Self::Parenthesis(a), Self::Parenthesis(b)) => b == a + 1,
            _ => false,
        }
    }
}

/// Whether an entry of a list stands below the one before it. The rows are
/// left edge, top, height and text.
pub fn are_stacked<'a>(rows: impl IntoIterator<Item = (f64, f64, f64, &'a str)>) -> bool {
    let mut previous: Vec<(f64, f64, Item)> = Vec::new();
    for (x, y, em, text) in rows {
        let Some(item) = Item::of(text) else { continue };
        let goes_on = |(left, top, before): &(f64, f64, Item)| {
            item.follows(*before) && (x - left).abs() <= 0.6 * em && y - top >= 0.75 * em
        };
        if previous.iter().any(goes_on) {
            return true;
        }
        previous.push((x, y, item));
    }
    false
}

/// Whether a list became one paragraph.
fn is_list_collapsed(blocks: &[Block], proof: &Proof) -> bool {
    let is_candidate = |block: &&Block| {
        block.kind == Kind::Text
            && block.hints.structure.is_some()
            && block.bbox.is_some_and(|b| geom::height(&b) >= 0.1)
            && lines(block).len() == 1
    };
    let texts = blocks.iter().filter(is_candidate).map(text);
    let is_list = |text: &String| !text.contains('\n') && re!(r"[•▪◦●‣]|\(?\d{1,4}[.)]").count(text) >= 2;
    let candidates: Vec<String> = texts.filter(is_list).map(|text| squeeze(&text)).collect();
    if candidates.is_empty() {
        return false;
    }
    let mut starts = Vec::new();
    for line in proof.lines() {
        let all = line.text();
        let text = pyext::strip(&all);
        if Item::of(text).is_some() {
            starts.push((line.bbox[0], line.bbox[1], geom::height(&line.bbox), text.to_string()));
        }
    }
    starts.sort_by(|a, b| geom::order(a.1, b.1));
    candidates.iter().any(|whole| {
        let own = starts.iter().filter(|row| whole.contains(&squeeze(&row.3)));
        are_stacked(own.map(|(x, y, em, text)| (*x, *y, *em, &**text)))
    })
}

/// The lines of a program that became titles.
fn lost_code_lines(blocks: &[Block]) -> usize {
    let is_heading = |b: &&Block| b.kind.is_title() && is_upright(b) && re!(r"\{[^{}]*;\s*$").is_match(&text(b));
    let is_closer = |b: &&Block| b.kind == Kind::Text && is_upright(b) && matches!(pyext::strip(&text(b)), "}" | "};");
    let closers: Vec<BBox> = blocks.iter().filter(is_closer).filter_map(|b| b.bbox).collect();
    let closes = |head: &BBox, b: &BBox| {
        let em = geom::height(b);
        let gap = b[1] - head[3];
        (b[0] - head[0]).abs() <= 1.1 * em && -0.3 * em <= gap && gap <= 1.6 * em
    };
    let is_closed = |b: &&Block| b.bbox.is_some_and(|head| closers.iter().any(|b| closes(&head, b)));
    blocks.iter().filter(is_heading).filter(is_closed).map(|b| lines(b).len().max(1) + 1).sum()
}

/// A cell and whether it holds a number.
type Cell = (BBox, bool);

fn rows_at_caption<'a>(
    rows: impl Iterator<Item = &'a (f64, Vec<Cell>)>,
    mut edge: f64,
    direction: f64,
    em: f64,
) -> usize {
    let mut tracks: Option<Vec<f64>> = None;
    let mut count = 0;
    for (center, row) in rows {
        let distance = direction * (center - edge);
        if distance < 0.0 {
            continue;
        }
        if distance > if count > 0 { 2.3 } else { 3.0 } * em {
            break;
        }
        let numbers = row.iter().filter(|(_, is_number)| *is_number).count();
        if row.len() < 4 || numbers < 2 || numbers == row.len() {
            if count == 0 && row.len() >= 3 {
                continue;
            }
            break;
        }
        let mut ordered = row.clone();
        ordered.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        if ordered.windows(2).any(|pair| pair[0].0[2] > pair[1].0[0] + 0.1 * em) {
            break;
        }
        let edges: Vec<f64> =
            ordered.iter().map(|(b, is_number)| if *is_number { geom::center_x(b) } else { b[0] }).collect();
        let shared = match tracks.take() {
            None => edges,
            Some(old) => old.into_iter().filter(|x| edges.iter().any(|y| (x - y).abs() <= em)).collect(),
        };
        if shared.len() < 3 {
            break;
        }
        tracks = Some(shared);
        edge = *center;
        count += 1;
    }
    if count >= 3 { count } else { 0 }
}

/// The rows below or above the caption of a table that is not there.
fn lost_table_rows(blocks: &[Block]) -> usize {
    if blocks.len() < 13 {
        return 0;
    }
    let is_caption = |b: &&Block| {
        let kind = matches!(b.kind, Kind::Text | Kind::Caption | Kind::TableCaption | Kind::ParagraphTitle);
        kind && is_upright(b) && {
            let text = text(b);
            is_table_title(&text) && captions::is_caption(&text)
        }
    };
    let captions: Vec<BBox> = blocks.iter().filter(is_caption).filter_map(|b| b.bbox).collect();
    if captions.is_empty() {
        return 0;
    }
    let is_container = |b: &&Block| is_crop(b.kind) || matches!(b.kind, Kind::Table | Kind::Code);
    let containers: Vec<BBox> = blocks.iter().filter(is_container).filter_map(|b| b.bbox).collect();
    let mut cells: Vec<Cell> = Vec::new();
    for block in blocks {
        let is_text = matches!(block.kind, Kind::Text | Kind::ParagraphTitle);
        if !is_text || !is_upright(block) || lines(block).len() > 1 {
            continue;
        }
        let Some(b) = block.bbox else { continue };
        let all = text(block);
        let text = pyext::strip(&all);
        if (1..=38).contains(&pyext::len(text)) && !containers.iter().any(|c| geom::share_in(&b, c) >= 0.5) {
            cells.push((b, re!(r"^(?:[+−–—-]?\d+(?:[.,]\d+)*(?:[%*∗])?|[−–—-])\Z").is_match(text)));
        }
    }
    let rows_of = |caption: &BBox| {
        let [left, top, right, bottom] = *caption;
        let is_own =
            |(b, _): &&Cell| left - 0.008 <= b[0] && b[2] <= right + 0.008 && geom::width(b) <= 0.45 * (right - left);
        let mut own: Vec<Cell> = cells.iter().filter(is_own).copied().collect();
        if own.len() < 12 {
            return 0;
        }
        let em = geom::median(own.iter().map(|(b, _)| geom::height(b)));
        own.sort_by(|a, b| geom::order(geom::center_y(&a.0), geom::center_y(&b.0)));
        let mut rows: Vec<(f64, Vec<Cell>)> = Vec::new();
        for cell in own {
            let center = geom::center_y(&cell.0);
            match rows.last_mut() {
                Some((y, row)) if center - *y <= 0.45 * em => row.push(cell),
                _ => rows.push((center, vec![cell])),
            }
        }
        rows_at_caption(rows.iter(), bottom, 1.0, em).max(rows_at_caption(rows.iter().rev(), top, -1.0, em))
    };
    captions.iter().map(rows_of).max().unwrap_or(0)
}

/// The points for breaks that got lost.
pub fn losses(blocks: &[Block], proof: Option<&Proof>) -> i32 {
    let list = if proof.is_some_and(|proof| is_list_collapsed(blocks, proof)) { 25 } else { 0 };
    list.max(3 * lost_code_lines(blocks) as i32).max(9 * lost_table_rows(blocks) as i32).min(30)
}

/// The points for notes that interrupt the paragraph they belong to.
pub fn displaced_notes(blocks: &[Block]) -> i32 {
    let mut points = 0;
    for three in blocks.windows(3) {
        let node = |i: usize| three[i].hints.structure.as_ref().map(|s| &*s.node).filter(|node| !node.is_empty());
        let (Some(owner), Some(note)) = (node(0), node(1)) else { continue };
        if node(2) != Some(owner) || note == owner || three.iter().any(|b| b.kind != Kind::Text || !is_upright(b)) {
            continue;
        }
        let (Some(a), Some(n), Some(c)) = (three[0].bbox, three[1].bbox, three[2].bbox) else { continue };
        if a[3].min(c[3]) <= a[1].max(c[1])
            || n[1] <= a[3].max(c[3]) + 0.025
            || a[2].min(c[2]).min(n[2]) <= a[0].max(c[0]).max(n[0])
        {
            continue;
        }
        let Content::Spans(spans) = &three[0].content else { continue };
        let Some(Span::Text { content, styles }) = spans.last() else { continue };
        let all = text(&three[1]);
        let number = re!(r"^([0-9]{1,3})\s+").captures(pyext::lstrip(&all));
        if styles.has(Styles::SUPERSCRIPT) && number.is_some_and(|n| &n[1] == pyext::strip(content)) {
            points += 3;
        }
    }
    points.min(9)
}

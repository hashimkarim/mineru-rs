//! Where paragraphs begin: the port of `text_assembly/rows.py`. Lines are
//! named by their sources.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::{BULLET, LIST_ITEM, REFERENCE, URL};
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane, fonts_agree, row_scale};
use crate::model::{ITALIC, Id, Item, Line, Lines, LocalRule, Row, Signature};

pub(super) type Sources = BTreeSet<i64>;

/// The rows of a column with the usual gap between them.
pub(super) struct Column<'a> {
    pub lines: &'a Lines,
    /// The column, in reading order.
    pub lane: &'a Lane,
    pub usual: f64,
    /// How much the gaps vary.
    pub spread: f64,
}

/// The end of a sentence, with what may close it.
fn ends_sentence(text: &str) -> bool {
    re!(r#"[.!?。！？][\])’"']*$"#).is_match(pyext::rstrip(text))
}

fn words(text: &str) -> usize {
    re!(r"[A-Za-z]{2,}|[\u3400-\u9fff]").count(text)
}

fn is_free(line: &Line) -> bool {
    line.kind.is_none() && line.paragraph.is_none() && !line.starts_caption
}

/// Whether the line is made of text alone.
fn is_plain(line: &Line) -> bool {
    !line.only_formula && !line.is_compact_formula
}

fn is_italic(font: Option<&Signature>) -> bool {
    font.is_some_and(|f| f.flags & ITALIC != 0)
}

fn is_similar(a: f64, b: f64) -> bool {
    a.min(b) >= 0.85 * a.max(b)
}

impl<'a> Column<'a> {
    fn rows(&self) -> Vec<Row<'a>> {
        self.lane.items.iter().map(|item| self.lines.row(item)).collect()
    }

    /// The rows whose role is still open.
    fn open(&self) -> Vec<Row<'a>> {
        self.rows().into_iter().filter(|(line, _)| line.kind.is_none()).collect()
    }

    fn center(&self) -> f64 {
        (self.lane.left + self.lane.right) / 2.0
    }

    fn inset(&self, b: &BBox) -> f64 {
        (b[0] - self.lane.left).abs()
    }

    /// Text below smaller print or a page number at the top of the page.
    pub fn below_top(&self, page_height: f64) -> Sources {
        let rows = self.rows();
        for i in 1..rows.len().saturating_sub(2) {
            let (band, body) = (&rows[..i], &rows[i..i + 3]);
            if band.iter().any(|(_, b)| b[3] > 0.08 * page_height) {
                break;
            }
            let height = geom::median(body.iter().map(|row| row_scale(*row)));
            let (left, top) = (body[0].1[0], body[0].1[1]);
            let is_even = |pair: &[Row]| (-0.4 * height..=height).contains(&(pair[1].1[1] - pair[0].1[3]));
            let is_small = |row: &Row| {
                re!(r"^\d{1,4}\Z").is_match(pyext::strip(&row.0.text)) && geom::width(&row.1) <= 4.0 * height
                    || row_scale(*row) <= 0.95 * height
            };
            if rows[..i + 3].iter().all(|(line, _)| line.kind.is_none() && !line.starts_caption)
                && height > 0.0
                && top <= 0.16 * page_height
                && body.iter().all(|row| (0.85 * height..=1.15 * height).contains(&row_scale(*row)))
                && body.iter().all(|(_, b)| (b[0] - left).abs() <= height)
                && body[..2].iter().all(|(line, _)| re!(r"[A-Za-z]+|[\u4e00-\u9fff]").count(&line.text) >= 4)
                && body.windows(2).all(is_even)
                && geom::largest(band.iter().map(|(_, b)| b[3])).is_some_and(|bottom| top - bottom >= 0.5 * height)
                && band.iter().all(is_small)
            {
                return Sources::from([body[0].0.source]);
            }
        }
        Sources::new()
    }

    /// Text after a quotation in italics.
    pub fn after_quote(&self) -> Sources {
        let rows = self.rows();
        let starts = |four: &&[Row]| {
            let [(before, a), (last, b), (line, c), (next, _)] = **four else { return false };
            let height = geom::median(four.iter().map(|row| row_scale(*row)));
            four.iter().all(|(l, _)| is_free(l) && l.font.is_some() && !l.only_formula)
                && [before, last].iter().all(|l| is_italic(l.font.as_ref()))
                && ![line, next].iter().any(|l| is_italic(l.font.as_ref()))
                && height > 0.0
                && four.iter().all(|row| (0.85 * height..=1.15 * height).contains(&row_scale(*row)))
                && fonts_agree(before, last)
                && fonts_agree(line, next)
                && (last.ends_paragraph || ends_sentence(&last.text))
                && (a[0] - b[0]).abs() <= 0.25 * height
                && (0.65 * height..=3.0 * height).contains(&(b[0] - c[0]))
                && geom::width(&c) >= 0.75 * (self.lane.right - self.lane.left)
                && re!(r"\b[A-Za-z]{2,}\b").count(&line.text) >= 6
                && four.windows(2).all(|w| (-0.1 * height..=0.8 * height).contains(&lanes::row_gap(w[0], w[1])))
        };
        rows.windows(4).filter(starts).map(|four| four[2].0.source).collect()
    }

    /// Captions between text, and text after captions.
    pub fn around_captions(&self) -> Sources {
        let mut found = Sources::new();
        let rows = self.rows();
        let (left, right) = (self.lane.left, self.lane.right);
        let width = right - left;
        // The left edge and the middle of the caption that the rows are in.
        let mut caption: Option<(f64, f64)> = None;
        for (i, pair) in rows.windows(2).enumerate() {
            let ((line, b), (next, c)) = (pair[0], pair[1]);
            let (height, next_height) = (row_scale(pair[0]), row_scale(pair[1]));
            let goes_on = geom::width(&b) >= 0.75 * width
                && !line.starts_caption
                && !pyext::rstrip(&line.text).ends_with(['.', ':', '。', '：', '!', '?', '！', '？'])
                && (0.85..=1.15).contains(&(height / next_height));
            if next.starts_caption && !goes_on && lanes::row_gap(pair[0], pair[1]) >= 0.5 * height.max(next_height) {
                found.insert(next.source);
            }
            let middle = |b: &BBox| (b[0] + b[2]) / 2.0;
            if line.starts_caption {
                caption = Some((b[0], middle(&b)));
            }
            if line.kind.is_some() || next.kind.is_some() || next.starts_caption {
                caption = None;
                continue;
            }
            let Some((mut edge, center)) = caption else { continue };
            let gap = c[1] - b[3];
            let is_similar = (0.85..=1.15).contains(&(next_height / height));
            if (middle(&c) - center).abs() <= 0.5 * height && gap <= 0.75 * height && is_similar {
                edge = edge.min(c[0]);
                caption = Some((edge, center));
            }
            let is_full = |row: &Row| {
                (row.1[0] - left).abs() <= 0.3 * height
                    && (row.1[2] - right).abs() <= 0.3 * height
                    && (0.85..=1.15).contains(&(row_scale(*row) / height))
            };
            let after_credit = pyext::rstrip(&line.text).ends_with([')', '）'])
                && geom::width(&b) <= 0.6 * width
                && (middle(&b) - self.center()).abs() <= 0.08 * width
                && (0.4 * height..=2.0 * height).contains(&(c[0] - left))
                && geom::width(&c) >= 0.85 * width
                && (c[2] - right).abs() <= 0.3 * height
                && is_similar
                && i + 4 <= rows.len()
                && rows[i + 2..i + 4].iter().all(is_full);
            if after_credit {
                found.insert(next.source);
                caption = None;
            } else if c[0] < edge - height || gap > 3.0 * height {
                caption = None;
            } else if next_height >= 1.15 * height && gap >= 0.5 * height {
                found.insert(next.source);
                caption = None;
            }
        }
        found
    }

    /// Paragraphs that begin in bold again and again and end early.
    pub fn at_emphasis(&self) -> Sources {
        let mut found = Sources::new();
        let (left, width) = (self.lane.left, self.lane.width());
        for region in self.rows().split(|(line, _)| line.kind.is_some()) {
            let is_start = |i: &usize| {
                let (line, b) = region[*i];
                line.leading_emphasis.is_some_and(|w| w <= 0.2 * width)
                    && geom::width(&b) >= 0.95 * width
                    && self.inset(&b) <= 0.75 * row_scale(region[*i])
            };
            let starts: Vec<usize> = (0..region.len()).filter(is_start).collect();
            if starts.len() < 3 {
                continue;
            }
            for i in starts.into_iter().filter(|i| *i > 0) {
                let (previous, current) = (region[i - 1], region[i]);
                let em = row_scale(previous).max(row_scale(current));
                let gap = lanes::row_gap(previous, current);
                if (previous.1[2] - left) / width <= 0.8 && -0.25 * em <= gap && gap <= self.loose(em) {
                    found.insert(current.0.source);
                }
            }
        }
        found
    }

    /// The largest gap between rows of one paragraph.
    fn loose(&self, em: f64) -> f64 {
        self.usual + (0.75 * em).max(3.0 * self.spread)
    }

    fn follows(&self, gap: f64, em: f64) -> bool {
        -0.25 * em <= gap && gap <= self.loose(em)
    }

    /// Paragraphs that are set apart by their gap, an indent or a short row.
    pub fn between_paragraphs(&self) -> Sources {
        let mut found = Sources::new();
        let rows = self.rows();
        let (left, width) = (self.lane.left, self.lane.width());
        let is_body =
            |row: &&Row| row.0.kind.is_none() && row.0.paragraph.is_none() && geom::width(&row.1) >= 0.7 * width;
        let body: Vec<&Row> = rows.iter().filter(is_body).collect();
        if body.len() < 3 {
            return found;
        }
        let em = geom::median(body.iter().map(|row| row_scale(**row)));
        let is_indent = |x: f64| (0.65 * em..=3.0 * em).contains(&(x - left));
        let indents: Vec<f64> = body.iter().map(|row| row.1[0]).filter(|x| is_indent(*x)).collect();
        let (mut in_item, mut caption) = (false, None::<f64>);
        for (i, pair) in rows.windows(2).enumerate() {
            let ((first, a), (line, b)) = (pair[0], pair[1]);
            let (height, own) = (row_scale(pair[0]), row_scale(pair[1]));
            let gap = lanes::body_gap(pair[0], pair[1]);
            let next = rows.get(i + 2);
            if first.kind.is_some() || b[1] - a[3] > 3.0 * em {
                (in_item, caption) = (false, None);
            }
            if first.starts_caption {
                caption = Some(a[0]);
            }
            caption = caption.filter(|edge| (b[0] - edge).abs() <= em);
            if let Some((other, c)) = next
                && caption.is_some()
                && first.ends_paragraph
                && [first, line, *other].iter().all(|l| l.kind.is_none())
                && !line.starts_caption
                && !other.starts_caption
                && (0.7 * height..=3.0 * height).contains(&gap)
                && (1.05 * height..=1.25 * height).contains(&own)
                && (0.95 * own..=1.05 * own).contains(&lanes::scale(other, c))
                && geom::width(&b) >= 0.7 * width
                && geom::width(c) >= 0.7 * width
                && fonts_agree(line, other)
            {
                caption = None;
            }
            if re!(r"^\s*(?:[•●▪]|\d+[.)](?:\s|$))").is_match(&first.text) || re!(REFERENCE).is_match(&first.text)
            {
                in_item = true;
            }
            let is_text = |l: &Line| l.is_upright() && l.kind.is_none() && l.paragraph.is_none() && is_plain(l);
            let text = pyext::strip(&line.text);
            if !is_text(first)
                || !is_text(line)
                || in_item
                || caption.is_some()
                || !(first.ends_paragraph || ends_sentence(&first.text))
                || !re!(r"^[A-Z][A-Za-z]+\b").is_match(text)
                || geom::width(&b) < 0.7 * width
                || line.ink.unwrap_or(b)[1] < first.ink.unwrap_or(a)[3] - 0.15 * em
            {
                continue;
            }
            let are_left = self.inset(&b) <= 0.35 * em && self.inset(&a) <= 0.35 * em;
            let agree = fonts_agree(first, line);
            let least = (1.15 * em).max(self.usual + 0.85 * em + 3.0 * self.spread);
            if least <= gap && gap <= 3.0 * em && are_left && agree && height.max(own) <= 1.2 * height.min(own) {
                found.insert(line.source);
                continue;
            }
            if !self.follows(gap, em) {
                continue;
            }
            let returns = || {
                next.is_some_and(|(other, c)| {
                    other.kind.is_none()
                        && self.inset(c) <= 0.35 * em
                        && geom::width(c) >= 0.65 * width
                        && fonts_agree(line, other)
                })
            };
            let is_repeated = || indents.iter().filter(|x| (**x - b[0]).abs() <= 0.25 * em).count() >= 2;
            let word = pyext::split_ws(text).next().map_or(0, pyext::len) as f64;
            let word = word * line.glyph_width.filter(|w| *w != 0.0).unwrap_or(0.5 * em);
            let is_short =
                || are_left && geom::width(&a) <= 0.8 * width && self.lane.right - a[2] >= word + 2.0 * em && agree;
            if is_indent(b[0]) && (returns() || is_repeated()) || is_short() {
                found.insert(line.source);
            }
        }
        found
    }

    /// Chinese paragraphs that are set apart by their gap.
    pub fn between_cjk(&self) -> Sources {
        let ideographs = |text: &str| re!(r"[\u3400-\u9fff]").count(text);
        let starts = |pair: &&[Row]| {
            let ((first, a), (line, b)) = (pair[0], pair[1]);
            let (height, own) = (row_scale(pair[0]), row_scale(pair[1]));
            let em = height.max(own);
            let text = pyext::strip(&line.text);
            let is_text = |l: &Line| is_free(l) && is_plain(l) && l.is_upright();
            if !is_text(first)
                || !is_text(line)
                || em <= 0.0
                || first.font.is_none()
                || !fonts_agree(first, line)
                || !is_similar(height, own)
                || (b[0] - a[0]).abs() > 0.25 * em
                || !re!(r"[。！？][”’）]*$").is_match(pyext::rstrip(&first.text))
                || ideographs(&first.text) < 4
                || ideographs(&line.text) < 8
            {
                return false;
            }
            let has_label = re!(r"^[\u3400-\u9fff]{1,8}[：:]").is_match(text);
            if !re!(r"^[\u3400-\u9fff]").is_match(text) || geom::width(&b) < 0.65 * self.lane.width() && !has_label {
                return false;
            }
            let gap = lanes::body_gap(pair[0], pair[1]);
            let (share, more) = if has_label { (0.5, 0.2) } else { (0.65, 0.3) };
            let least = (share * em).max(self.usual + more * em + 3.0 * self.spread);
            let is_indented = has_label
                && (0.8 * em..=3.0 * em).contains(&(b[0] - self.lane.left))
                && a[2] <= self.lane.right - 0.6 * em;
            (least <= gap || is_indented && -0.2 * em <= gap) && gap <= 3.0 * em
        };
        self.rows().windows(2).filter(starts).map(|pair| pair[1].0.source).collect()
    }

    /// Entries of Chinese lists that are numbered, or begin with a title and
    /// end with a date.
    pub fn at_cjk_entries(&self) -> Sources {
        let mut found = Sources::new();
        let rows: Vec<Row> = self.rows().into_iter().filter(|(line, _)| is_free(line)).collect();
        let number = |(i, row): (usize, &Row)| {
            let start = re!(r"^\s*(\d{1,2})、\s*[\u3400-\u9fff]").captures(&row.0.text)?;
            Some((i, pyext::parse_int(start.get(1)?.as_str())?))
        };
        let numbered: Vec<(usize, i64)> = rows.iter().enumerate().filter_map(number).collect();
        for three in numbered.windows(3) {
            let em = three.iter().map(|(i, _)| row_scale(rows[*i])).fold(0.0, f64::max);
            let (first, a) = rows[three[0].0];
            let is_like = |(i, _): &(usize, i64)| {
                fonts_agree(first, rows[*i].0)
                    && (rows[*i].1[0] - a[0]).abs() <= 0.3 * em
                    && 0.85 * em <= row_scale(rows[*i])
            };
            let follows = |pair: &[(usize, i64)]| {
                let gap = rows[pair[1].0].1[1] - rows[pair[0].0].1[3];
                pair[1].1 == pair[0].1 + 1
                    && (1..=8).contains(&(pair[1].0 - pair[0].0))
                    && 0.0 < gap
                    && gap <= 10.0 * em
            };
            if first.font.is_some() && three[1..].iter().all(is_like) && three.windows(2).all(follows) {
                found.extend(three.iter().map(|(i, _)| rows[*i].0.source));
            }
        }
        let is_title = |i: &usize| re!(r"^《[\u3400-\u9fff]").is_match(pyext::strip(&rows[*i].0.text));
        let titles: Vec<usize> = (0..rows.len()).filter(is_title).collect();
        for pair in titles.windows(2).filter(|_| titles.len() >= 3) {
            let ((first, a), (second, b), (tail, c)) = (rows[pair[0]], rows[pair[1]], rows[pair[1] - 1]);
            let em = lanes::scale(first, &a).max(lanes::scale(second, &b));
            if pair[1] - pair[0] <= 4
                && first.font.is_some()
                && fonts_agree(first, second)
                && (a[0] - b[0]).abs() <= 0.3 * em
                && 0.85 * em <= lanes::scale(second, &b)
                && re!(r"[—–-]+\s*\d{4}[-./]\d{1,2}[-./]\d{1,2}\s*$").is_match(&tail.text)
                && (-0.1 * em..=em).contains(&(b[1] - c[3]))
            {
                found.extend([first.source, second.source]);
            }
        }
        found
    }

    /// An indented row after a very short one.
    pub fn at_indents(&self) -> Sources {
        let width = self.lane.width();
        let starts = |three: &&[Row]| {
            let [(first, a), (line, b), (next, c)] = **three else { return false };
            let em = three.iter().map(|row| row_scale(*row)).fold(0.0, f64::max);
            let indent = b[0] - self.lane.left;
            geom::width(&a) <= 0.3 * width
                && re!(r#"[.!?。！？:：;；][\]\)}）】》”’'"]*$"#).is_match(pyext::rstrip(&first.text))
                && f64::max(5.0, 0.65 * em) <= indent
                && indent <= 3.0 * em
                && geom::width(&b) >= 0.75 * width
                && self.inset(&c) <= 0.75 * em
                && geom::width(&c) >= 0.65 * width
                && fonts_agree(line, next)
                && self.follows(lanes::body_gap(three[0], three[1]), em)
                && self.follows(lanes::body_gap(three[1], three[2]), em)
        };
        self.open().windows(3).filter(starts).map(|three| three[1].0.source).collect()
    }

    /// Text after a narrow centered row below a figure.
    pub fn below_visuals(&self, visuals: &[BBox], page_height: f64) -> Sources {
        let starts = |pair: &&[Row]| {
            let ((_, a), (_, b)) = (pair[0], pair[1]);
            let width = geom::width(&b);
            let em = row_scale(pair[0]).max(row_scale(pair[1]));
            let is_below = |v: &BBox| {
                let gap = a[1] - v[3];
                -0.25 * em <= gap
                    && gap <= (2.0 * em).max(0.03 * page_height)
                    && geom::overlap_x(&b, v) >= 0.8
                    && (geom::center_x(&b) - geom::center_x(v)).abs() <= 0.12 * width.max(geom::width(v))
            };
            geom::width(&a) <= 0.7 * width
                && b[0] <= a[0] - 0.25 * em
                && b[2] >= a[2] + 0.25 * em
                && (geom::center_x(&a) - geom::center_x(&b)).abs() <= 0.1 * width
                && (-0.25 * em..=0.75 * em).contains(&lanes::row_gap(pair[0], pair[1]))
                && visuals.iter().any(is_below)
        };
        if visuals.is_empty() {
            return Sources::new();
        }
        self.open().windows(2).filter(starts).map(|pair| pair[1].0.source).collect()
    }

    /// Paragraphs that begin in another font or in bold.
    pub fn at_typography(&self) -> Sources {
        let rows = self.open();
        let width = self.lane.width();
        let share = |value: Option<f64>, low: f64, high: f64| {
            value.is_some_and(|value| low * width <= value && value <= high * width)
        };
        let has_emphasis = rows.iter().filter(|(l, _)| share(l.leading_emphasis, 0.03, 0.65)).count() >= 3;
        let has_starts = rows.iter().filter(|(l, _)| share(l.leading_typography, 0.02, 0.2)).count() >= 3;
        let ends = |line: &Line| re!(r#"[.!?。！？][\])’"'*]*$"#).is_match(pyext::rstrip(&line.text));
        let starts = |i: &usize| {
            let (previous, current, next) = (rows[*i], rows[i + 1], rows.get(i + 2));
            let ((first, a), (line, b)) = (previous, current);
            let (a_width, b_width) = (geom::width(&a), geom::width(&b));
            let (height, own) = (row_scale(previous), row_scale(current));
            let em = height.max(own);
            let gap = lanes::body_gap(previous, current);
            let are_plain = || {
                [first, line].iter().all(|l| l.paragraph.is_none() && !l.starts_caption && is_plain(l))
                    && line.inline_math.is_empty()
            };
            let is_centered = || {
                a_width <= 0.65 * width
                    && (0.4 * width..=0.85 * width).contains(&b_width)
                    && self.inset(&a) <= 0.35 * em
                    && (b[0] - self.lane.left).min(self.lane.right - b[2]) >= 2.0 * em
                    && (geom::center_x(&b) - 0.5 * (self.lane.left + self.lane.right)).abs() <= 0.5 * em
                    && is_similar(height, own)
                    && ends(first)
                    && ends(line)
                    && (0.75 * em).max(self.usual + 0.5 * em + 3.0 * self.spread) <= gap
                    && gap <= 2.0 * em
                    && are_plain()
            };
            let is_spaced = || {
                has_starts
                    && share(line.leading_typography, 0.02, 0.2)
                    && b_width >= 0.75 * width
                    && self.inset(&a) <= 0.35 * em
                    && self.inset(&b) <= 0.35 * em
                    && (0.9 * em).max(self.usual + 0.55 * em + 3.0 * self.spread) <= gap
                    && gap <= 3.0 * em
                    && fonts_agree(first, line)
                    && is_similar(height, own)
                    && are_plain()
            };
            if is_centered() || is_spaced() || next.is_some_and(|next| self.is_run_in(previous, current, *next)) {
                return true;
            }
            let is_local = || {
                a_width <= 0.45 * width
                    && next.is_some_and(|(other, c)| {
                        let weights = line.weight.zip(other.weight);
                        weights.is_some_and(|(own, usual)| own >= 550.0 && own >= usual + 100.0)
                            && other.leading_emphasis.is_none()
                            && geom::width(c) >= 0.75 * width
                            && self.inset(c) <= 0.5 * em
                            && (0.85 * em..=1.15 * em).contains(&lanes::scale(other, c))
                    })
            };
            let is_emphasized = (has_emphasis || is_local())
                && line.leading_emphasis.is_some_and(|w| w <= 0.65 * width)
                && ends_sentence(&first.text);
            let is_change = line.leading_typography.is_some_and(|w| w <= 0.2 * width) && a_width <= 0.45 * width;
            (is_change || is_emphasized)
                && b_width >= 0.75 * width
                && self.inset(&a) <= 0.75 * em
                && self.inset(&b) <= 0.75 * em
                && is_plain(line)
                && line.inline_math.is_empty()
                && self.follows(gap, em)
        };
        (0..rows.len().saturating_sub(1)).filter(starts).map(|i| rows[i + 1].0.source).collect()
    }

    /// Whether a row begins with its title in another font.
    fn is_run_in(&self, previous: Row, current: Row, next: Row) -> bool {
        let ((first, a), (lead, b), (tail, c)) = (previous, current, next);
        let width = self.lane.right - self.lane.left;
        let Some(emphasis) = lead.leading_emphasis.filter(|w| width > 0.0 && (0.2 * width..=0.65 * width).contains(w))
        else {
            return false;
        };
        let (start, end) = (&lead.edge_fonts.0, &lead.edge_fonts.1);
        let is_text = |l: &Line| {
            l.is_upright()
                && l.paragraph.is_none()
                && !l.starts_caption
                && is_plain(l)
                && !l.in_formula_paragraph
                && l.inline_math.is_empty()
        };
        if start.is_none()
            || end.is_none()
            || start == end
            || *end != first.edge_fonts.1
            || *end != tail.edge_fonts.0
            || tail.leading_emphasis.is_some()
            || ![first, lead, tail].iter().all(|l| is_text(l))
        {
            return false;
        }
        let text = pyext::strip(&lead.text);
        let title = re!(r"^([A-Z][A-Za-z-]+(?: [A-Z][A-Za-z-]+){1,6}\.) [A-Z][a-z]").captures(text);
        let Some(title) = title.and_then(|found| found.get(1)) else { return false };
        let (Some(before), Some(own), Some(after)) = (first.weight, lead.weight, tail.weight) else { return false };
        let expected = title.as_str().len() as f64 / pyext::len(text) as f64 * geom::width(&b);
        let em = row_scale(previous);
        let gap = lanes::body_gap(previous, current);
        let next_gap = lanes::body_gap(current, next);
        first.ends_paragraph
            && re!(r#"[.!?][\])’"']*$"#).is_match(pyext::rstrip(&first.text))
            && own >= before.min(after) + 100.0
            && (expected - emphasis).abs() <= 0.1 * width
            && em > 0.0
            && (0.55 * width..=0.88 * width).contains(&geom::width(&a))
            && geom::width(&b).min(geom::width(&c)) >= 0.82 * width
            && [a, b, c].iter().all(|b| self.inset(b) <= 0.4 * em)
            && [current, next].iter().all(|row| (0.85 * em..=1.15 * em).contains(&row_scale(*row)))
            && self.usual + (0.08 * em).max(3.0 * self.spread) <= gap
            && gap <= self.usual + 0.6 * em
            && -0.25 * em <= next_gap
            && next_gap <= self.usual + 0.1 * em + 3.0 * self.spread
    }

    /// Centered rows of formulas in words.
    pub fn at_formulas(&self) -> Sources {
        let rows = self.open();
        let (width, center) = (self.lane.width(), 0.5 * (self.lane.left + self.lane.right));
        let mut found = Sources::new();
        for (i, pair) in rows.windows(2).enumerate() {
            let ((first, a), (line, b)) = (pair[0], pair[1]);
            let (height, own) = (row_scale(pair[0]), row_scale(pair[1]));
            let (low, high) = (geom::width(&a).min(geom::width(&b)), geom::width(&a).max(geom::width(&b)));
            let common = (a[3].min(b[3]) - a[1].max(b[1])).max(0.0);
            let em = geom::median([height, own]);
            if first.in_formula_paragraph
                && line.in_formula_paragraph
                && height.min(own) >= 0.75 * height.max(own)
                && low >= 0.45 * width
                && high <= 0.95 * width
                && [a, b].iter().all(|b| (geom::center_x(b) - center).abs() <= 0.15 * width)
                && common <= 0.2 * height.min(own)
                && (0.9 * em..=2.0 * em).contains(&(b[1] - a[1]))
            {
                found.extend(rows[i..].iter().take(3).map(|(line, _)| line.source));
            }
        }
        found
    }

    /// Keywords and the like on the first page.
    pub fn at_fields(&self, page_height: f64) -> Sources {
        let field = re!(r"(?i)^\s*(?:keywords?|key\s+words?|关键词|中图分类号|文献标识码|文章编号)\s*[:：]");
        let is_field = |(line, b): &Row| b[1] <= 0.65 * page_height && field.is_match(&line.text);
        self.open().iter().filter(|row| is_field(row)).map(|(line, _)| line.source).collect()
    }

    /// Rows that begin like an entry of its own: with a number, a bullet or a
    /// label.
    pub fn at_marks(&self) -> Sources {
        let rows = self.open();
        let (left, width) = (self.lane.left, self.lane.width());
        let is_mark = |(line, b): &&Row| {
            re!(r"(?i)^\s*(?:abstract|摘\s*要)\s*[:：]").is_match(&line.text)
                || line.starts_run_in
                || re!(BULLET).is_match(&line.text) && geom::width(b) >= 0.8 * width
        };
        let mut found: Sources = rows.iter().filter(is_mark).map(|(line, _)| line.source).collect();
        let number = |row: &Row<'a>| {
            let start = re!(r"^(\d{1,2})[.]\s+\D").captures(&row.0.text)?;
            Some((*row, pyext::parse_int(start.get(1)?.as_str())?))
        };
        let numbered: Vec<(Row, i64)> = rows.iter().filter_map(number).collect();
        for pair in numbered.windows(2) {
            let ((first, a), (second, b)) = (pair[0], pair[1]);
            let em = row_scale(first).max(row_scale(second));
            if b == a + 1 && (first.1[0] - second.1[0]).abs() <= em {
                found.extend([first.0.source, second.0.source]);
            }
        }
        for (i, pair) in rows.windows(2).enumerate() {
            let ((first, a), (line, b)) = (pair[0], pair[1]);
            let em = row_scale(pair[0]).max(row_scale(pair[1]));
            let is_mail = re!(r"(?i)^\s*e[\s-]*mail\s*[:：]").is_match(&line.text);
            let label = |text: &str| {
                let found = re!(super::LABEL).captures(text)?;
                let label = found.name("label")?.as_str().to_string();
                let is_long = pyext::len(&label) >= 4 && re!(r"[\u3400-\u9fff]").is_match(&label);
                is_long.then(|| pyext::casefold(&label))
            };
            let are_labels = || {
                label(&first.text).zip(label(&line.text)).is_some_and(|(a, b)| a != b)
                    && !re!(URL).is_match(&line.text)
                    && b[1] - a[1] <= 2.0 * em
                    && geom::width(&a) <= 0.75 * width
                    && geom::width(&b) <= 0.75 * width
            };
            let returns = || {
                rows.get(i + 2)
                    .is_some_and(|(_, c)| c[0] - left <= 0.5 * em && (0.5 * em..=2.25 * em).contains(&(c[1] - b[1])))
            };
            let is_item = || {
                re!(LIST_ITEM).is_match(&line.text)
                    && pyext::rstrip(&first.text).ends_with([':', '：'])
                    && geom::width(&a) <= 0.8 * width
                    && b[0] - left >= f64::max(5.0, 0.65 * em)
                    && returns()
            };
            if is_mail && (b[0] - a[0]).abs() <= 0.75 * em || are_labels() || is_item() {
                found.insert(line.source);
            }
        }
        found
    }

    /// Rows after which the slant changes across a wide gap, in columns whose
    /// boxes are too high.
    pub fn at_slants(&self) -> Sources {
        let rows = self.rows();
        let Some(pitch) = lanes::inflated_pitch(&rows).filter(|p| *p != 0.0) else { return Sources::new() };
        let starts = |pair: &&[Row]| {
            let (a, b) = (pair[0].0, pair[1].0);
            a.baseline.zip(b.baseline).is_some_and(|(a, b)| b - a > 1.6 * pitch)
                && a.edge_fonts.1.is_some()
                && !is_italic(a.edge_fonts.1.as_ref())
                && is_italic(b.edge_fonts.0.as_ref())
        };
        rows.windows(2).filter(starts).map(|pair| pair[1].0.source).collect()
    }

    /// Entries whose later rows are indented alike, by the sources of their
    /// lines.
    pub fn hanging(&self, tables: &[BBox], rules: &[LocalRule]) -> BTreeMap<i64, i64> {
        let mut groups = BTreeMap::new();
        let rows = self.open();
        if rows.len() < 4 {
            return groups;
        }
        let em = geom::median(rows.iter().map(|row| row_scale(*row)));
        let entries = Entries { rows: &rows, lane: self.lane, em, tables, rules };
        let mut group = 0;
        let mut i = 0;
        while i + 3 < rows.len() {
            let start = rows[i].1[0];
            let Some((_, edge)) = entries.read(i, start, None, true) else {
                i += 1;
                continue;
            };
            let mut starts = vec![i];
            let mut current = i;
            let end = loop {
                let Some((next, _)) = entries.read(current, start, Some(edge), true) else {
                    break entries.read(current, start, Some(edge), false).map(|(end, _)| end);
                };
                if entries.read(next, start, Some(edge), false).is_none() {
                    break Some(next);
                }
                starts.push(next);
                current = next;
            };
            let Some(end) = end.filter(|_| starts.len() >= 2) else {
                i += 1;
                continue;
            };
            starts.push(end);
            for pair in starts.windows(2) {
                for (line, _) in &rows[pair[0]..pair[1]] {
                    groups.insert(line.source, group);
                }
                group += 1;
            }
            i = end;
        }
        groups
    }
}

/// Reads entries whose later rows are indented.
struct Entries<'a> {
    rows: &'a [Row<'a>],
    lane: &'a Lane,
    em: f64,
    tables: &'a [BBox],
    rules: &'a [LocalRule],
}

impl Entries<'_> {
    fn are_adjacent(&self, i: usize) -> bool {
        let (previous, current) = (self.rows[i], self.rows[i + 1]);
        let em = self.em;
        let step = current.1[1] - previous.1[1];
        ((-0.6 * em..=1.3 * em).contains(&lanes::row_gap(previous, current)) || (0.5 * em..=1.8 * em).contains(&step))
            && !lanes::crosses_table(&previous.0.bbox, &current.0.bbox, self.tables)
            && !lanes::rule_separates(&previous.1, &current.1, self.lane, self.rules)
    }

    /// Where the entry ends that begins with a row, and the left edge of its
    /// later rows. `edge` is that of the entries before; `needs_next` asks for
    /// another entry after it.
    fn read(&self, start: usize, left: f64, edge: Option<f64>, needs_next: bool) -> Option<(usize, f64)> {
        let (rows, em) = (self.rows, self.em);
        let (reach, indent, slack) = (f64::max(5.0, 0.65 * em), f64::max(7.0, 0.8 * em), f64::max(4.0, 0.55 * em));
        let width = self.lane.width();
        if start > 0 && self.are_adjacent(start - 1) {
            let is_full = geom::width(&rows[start].1) >= 0.8 * width
                && rows.get(start + 1).is_some_and(|(_, b)| geom::width(b) <= 0.75 * width);
            let (line, b) = rows[start - 1];
            if (b[0] - left).abs() <= reach && !is_full || crate::join::ends_with_hyphen(&line.text) {
                return None;
            }
        }
        let mut end = start + 1;
        if end >= rows.len() || !self.are_adjacent(start) {
            return None;
        }
        let own = rows[end].1[0];
        if own < left + indent || edge.is_some_and(|edge| (own - edge).abs() > slack) {
            return None;
        }
        end += 1;
        while end < rows.len()
            && self.are_adjacent(end - 1)
            && rows[end].1[0] >= left + indent
            && (rows[end].1[0] - own).abs() <= slack
        {
            end += 1;
        }
        let has_next = || end < rows.len() && self.are_adjacent(end - 1) && (rows[end].1[0] - left).abs() <= reach;
        (!needs_next || has_next()).then_some((end, own))
    }
}

/// Bullets that come again below each other, with the text beside them.
pub(super) fn repeated_bullets(lines: &Lines, items: &[Item]) -> Sources {
    let rows: Vec<Row> = items.iter().map(|item| lines.row(item)).collect();
    let is_mark = |row: &&Row| {
        let line = row.0;
        is_free(line) && re!(BULLET).is_match(&line.text)
    };
    let mut marks: Vec<(Row, Option<&Line>)> = Vec::new();
    for mark in rows.iter().filter(is_mark) {
        let (line, b) = *mark;
        let height = row_scale(*mark);
        if !matches!(pyext::strip(&line.text), "•" | "●" | "▪") {
            if words(&line.text) >= 2 {
                marks.push((*mark, None));
            }
            continue;
        }
        let is_text = |(other, c): &&Row| {
            !std::ptr::eq(*other, line)
                && is_free(other)
                && !other.only_formula
                && (0.0..=3.5 * height).contains(&(c[0] - b[2]))
                && geom::overlap_y(&b, c) >= 0.5
                && (0.7 * height..=1.5 * height).contains(&lanes::scale(other, c))
                && words(&other.text) >= 2
        };
        let mut hosts = rows.iter().filter(is_text);
        if let (true, Some(host), None) = (geom::width(&b) <= height, hosts.next(), hosts.next()) {
            marks.push((*mark, Some(host.0)));
        }
    }
    let mut found = Sources::new();
    for (i, (mark, body)) in marks.iter().enumerate() {
        let (line, b) = *mark;
        let height = row_scale(*mark);
        let others = || marks.iter().enumerate().filter(move |(j, _)| *j != i).map(|(_, (row, _))| *row);
        let are_aligned = |a: &BBox, b: &BBox, em: f64| {
            let step = (geom::center_y(a) - geom::center_y(b)).abs();
            (a[0] - b[0]).abs() <= 0.5 * em && (0.7 * em..=8.0 * em).contains(&step)
        };
        let is_peer = |other: Row| {
            let own = row_scale(other);
            let em = height.max(own);
            em <= 1.35 * height.min(own) && are_aligned(&b, &other.1, em)
        };
        let mut is_start = others().any(is_peer);
        if !is_start && !found.contains(&line.source) {
            let is_beside = |other: &Row| {
                other.0.font == line.font
                    && (0.85..=1.15).contains(&(row_scale(*other) / height))
                    && other.1[0] >= b[2] + height
            };
            let peers: Vec<BBox> = others().filter(is_beside).map(|row| row.1).collect();
            let has_column = || peers.iter().any(|a| peers.iter().any(|b| are_aligned(a, b, height)));
            let is_intro = |(other, c): &Row| {
                other.kind.is_none()
                    && other.paragraph.is_none()
                    && pyext::rstrip(&other.text).ends_with([':', '：'])
                    && words(&other.text) >= 2
                    && (0.0..=3.0 * height).contains(&(b[1] - c[3]))
                    && (0.0..=2.0 * height).contains(&(b[0] - c[0]))
            };
            is_start = has_column() && rows.iter().any(is_intro);
        }
        if is_start {
            found.insert(line.source);
            found.extend(body.map(|body| body.source));
        }
    }
    found
}

/// Whether an entry with a number in brackets stands left of the row above.
pub(super) fn starts_reference(previous: Row, current: Row) -> bool {
    let (height, own) = (row_scale(previous), row_scale(current));
    let em = height.max(own);
    re!(REFERENCE).is_match(pyext::strip(&current.0.text))
        && current.1[0] <= previous.1[0] - f64::max(5.0, 0.6 * height.min(own))
        && (-0.75 * em..=1.5 * em).contains(&lanes::row_gap(previous, current))
}

/// Narrower columns inside a column, and which of them holds a line.
pub(super) fn local_lanes(lines: &Lines, lane: &Lane) -> (Vec<Lane>, BTreeMap<i64, usize>) {
    let (mut lanes, mut by_source) = (Vec::new(), BTreeMap::new());
    if lane.is_span || lane.items.len() < 3 {
        return (lanes, by_source);
    }
    let em = geom::median(lane.items.iter().map(|item| row_scale(lines.row(item))));
    let reach = f64::max(3.0, 0.75 * em);
    let mut runs: Vec<Vec<Item>> = vec![Vec::new()];
    for item in &lane.items {
        let last = runs.len() - 1;
        if lines[item.0].kind.is_some() {
            runs.push(Vec::new());
            continue;
        }
        let run = &runs[last];
        let heights = || run.iter().chain([item]).map(|item| row_scale(lines.row(item)));
        let is_member = run.is_empty()
            || (item.1[0] - geom::median(run.iter().map(|(_, b)| b[0]))).abs() <= reach
                && heights().fold(0.0, f64::max) / heights().fold(f64::INFINITY, f64::min) <= 1.25;
        if !is_member {
            runs.push(Vec::new());
        }
        let last = runs.len() - 1;
        runs[last].push(*item);
    }
    for run in runs.into_iter().filter(|run| run.len() >= 3) {
        let left = geom::median(run.iter().map(|(_, b)| b[0]));
        let right = geom::largest(run.iter().map(|(_, b)| b[2])).unwrap_or(left);
        let local = Lane { left, right, items: run, is_span: false };
        let width = local.width();
        let wide = local.items.iter().filter(|(_, b)| geom::width(b) >= 0.7 * width).count();
        if lane.width() < 1.4 * width || wide < 3 {
            continue;
        }
        by_source.extend(local.items.iter().map(|item| (lines[item.0].source, lanes.len())));
        lanes.push(local);
    }
    (lanes, by_source)
}

/// The boxes of the ink of lines, turned upright, and whether any is known.
pub(super) fn local_inks(lines: &[&Line], size: Size, angle: i32) -> (Vec<BBox>, bool) {
    let inks: Vec<Option<BBox>> = lines.iter().map(|line| lanes::ink_box(line, size)).collect();
    let boxes = inks.iter().zip(lines).map(|(ink, line)| geom::upright(&ink.unwrap_or(line.bbox), size, angle));
    (boxes.collect(), inks.iter().any(Option::is_some))
}

/// Whether the first line is bold, at least at its start, and the rest is not.
pub(super) fn starts_bold(lines: &Lines, ids: &[Id]) -> bool {
    let Some((first, rest)) = ids.split_first() else { return false };
    let first = &lines[*first];
    if first.leading_emphasis.is_some() {
        return true;
    }
    let weights: Vec<f64> = rest.iter().filter_map(|id| lines[*id].weight).collect();
    let Some(own) = first.weight.filter(|_| !weights.is_empty()) else { return false };
    let usual = geom::median(weights);
    own - usual >= 100.0 && own >= 1.15 * usual.max(1.0)
}

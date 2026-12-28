//! Reads pages with the large model, for the tiers `standard` and `advanced`:
//! the port of the efforts `high` and `xhigh` in
//! `backend/analysis/pdf/{window,layout,tables,inline_recognition,wide_text}.py`.

use std::ops::Range;
use std::sync::Arc;

use blocks::block::{BBox, Block, Content, Kind};
use blocks::span;
use cores::timed;
use imgops::Rgb;
use native::geom;
use pdfdoc::Document;
use pyext::log::Logger;
use pyext::re;
use vision::formula::Place;
use vision::layout::Label;
use vlm::{Ask, Reader, Unavailable};

use crate::basic::{self, Formula, Steps, Work};
use crate::error::Result;
use crate::found::{is_natural, natural_language};
use crate::lines::Form;
use crate::models::Models;
use crate::native_text::MAX_CHARS;
use crate::window::{Found, Options, Page};
use crate::{ocr, review, seals};

const LOG: Logger = Logger("mineru");

/// What the large model does not read if the file has text.
const WRITTEN: &[Kind] = &[
    Kind::Text,
    Kind::Title,
    Kind::DocTitle,
    Kind::ParagraphTitle,
    Kind::Header,
    Kind::Footer,
    Kind::PageNumber,
    Kind::PageFootnote,
    Kind::RefText,
    Kind::TableCaption,
    Kind::ImageCaption,
    Kind::Caption,
    Kind::TableFootnote,
    Kind::ImageFootnote,
    Kind::Footnote,
    Kind::CodeCaption,
    Kind::Phonetic,
];

fn is_written(kind: Kind) -> bool {
    WRITTEN.contains(&kind)
}

/// Text of scans whose lines say how it goes on.
fn has_lines(kind: Kind) -> bool {
    use Kind::*;
    matches!(kind, Text | RefText | DocTitle | ParagraphTitle | Caption | Footnote)
}

/// What the large model shall do.
#[derive(Clone, Copy)]
pub struct Task {
    /// It finds the blocks of pages, and does not only read them.
    pub finds_blocks: bool,
    /// It describes pictures.
    pub describes: bool,
    /// The document has no other page.
    pub is_only_page: bool,
}

/// Text outside formulas in which the model escaped dollars.
pub fn escaped_dollars(blocks: &[Block]) -> Vec<usize> {
    let has_some = |b: &Block| {
        let text = b.plain();
        is_natural(b.kind) && b.is_plain() && text.contains(r"\$") && !text.contains(r"\[")
    };
    (0..blocks.len()).filter(|at| has_some(&blocks[*at])).collect()
}

/// `\$` as `$`, unless the backslash itself is escaped.
fn unescaped(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut slashes = 0;
    for c in text.chars() {
        if c == '$' && slashes % 2 == 1 {
            out.pop();
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    out
}

pub fn unescape_dollars(block: &mut Block) {
    let spans = match std::mem::take(&mut block.content) {
        Content::Plain(text) => natural_language(&text, false),
        Content::Spans(spans) => spans,
        blocks => {
            block.content = blocks;
            return;
        }
    };
    block.content = Content::Spans(span::map_text(spans, &unescaped));
}

fn to_model(blocks: &[(usize, Block)]) -> Vec<vlm::Block> {
    let block = |(number, block): &(usize, Block)| {
        let mut out = vlm::Block::new(block.kind, block.bbox?);
        out.angle = Some(block.hints.angle);
        out.content = Some(block.plain()).filter(|text| !text.is_empty());
        out.sub_type = block.sub_type.clone();
        out.number = Some(*number);
        Some(out)
    };
    blocks.iter().filter_map(block).collect()
}

/// A formula in which the model repeats itself without end, up to the last
/// good line: the port of `model/vlm/formula.py`.
fn without_repetition(latex: &str) -> Option<String> {
    const WINDOW: usize = 512;
    const LEAST: usize = 96;
    if pyext::len(latex) < WINDOW || latex.contains(r"\end") || latex.matches(r"\begin").count() != 1 {
        return None;
    }
    let body = pyext::strip(latex);
    let body = body.strip_prefix(r"\[").unwrap_or(body);
    let body = pyext::strip(body.strip_suffix(r"\]").unwrap_or(body));
    let start = re!(r"\A\\begin\{array\}\s*\{[lcr |]+\}").find(body)?.end;
    let text: Vec<char> = body.chars().collect();
    let last = &text[text.len().saturating_sub(WINDOW)..];
    let last_row = last.windows(2).rposition(|pair| pair == ['\\', '\\']).map_or(last, |at| &last[at + 2..]);
    if !repetitions(last_row, 0).any(|(from, to)| to - from >= LEAST) {
        return None;
    }
    let start = pyext::len(&body[..start]);
    for (from, to) in repetitions(&text, start) {
        if to - from < LEAST {
            continue;
        }
        let window = &text[from..text.len().min(from + WINDOW)];
        if window.len() < WINDOW {
            break;
        }
        let as_text: String = window.iter().collect();
        let parts: std::collections::HashSet<&[char]> = window.windows(8).collect();
        if as_text.matches(r"\\").count() > 2 || parts.len() > 64 {
            continue;
        }
        let before: String = text[start..from].iter().collect();
        let end = before.rfind(r"\\").filter(|end| !pyext::strip(&before[..*end]).is_empty())?;
        let kept: String = text[..start].iter().collect::<String>() + &before[..end];
        let kept = pyext::rstrip(&kept);
        let is_even = |a: &str, b: &str| kept.matches(a).count() == kept.matches(b).count();
        return (is_even("{", "}") && is_even(r"\left", r"\right")).then(|| format!(r"{kept} \end{{array}}"));
    }
    None
}

/// Where the same up to 24 characters, not all blank, stand at least ten times
/// in a row. The shortest such part counts at each place.
fn repetitions(text: &[char], start: usize) -> impl Iterator<Item = (usize, usize)> {
    let mut at = start;
    std::iter::from_fn(move || {
        while at < text.len() {
            let from = at;
            let can_be = text[from..].iter().take(24).take_while(|c| !matches!(c, '\\' | '&' | '\n')).count();
            let run = |size: usize| {
                let same = text[from + size..].iter().zip(&text[from..]).take_while(|(a, b)| a == b).count();
                (same / size >= 9).then_some((size, from + size + same / size * size))
            };
            let Some((size, to)) = (1..=can_be).find_map(run) else {
                at += 1;
                continue;
            };
            at = to;
            if !text[from..from + size].iter().all(|c| pyext::is_space(*c)) {
                return Some((from, to));
            }
        }
        None
    })
}

fn from_model(block: vlm::Block) -> Block {
    let mut content = block.content.unwrap_or_default();
    if block.kind == Kind::Equation
        && let Some(short) = without_repetition(&content)
    {
        content = short;
    }
    let mut out = Block::new(block.kind, Some(block.bbox), Content::Plain(content));
    out.sub_type = block.sub_type;
    out.hints.angle = block.angle.unwrap_or(0);
    out
}

/// Puts the blocks that the model did not see back to their places.
fn restore(read: Vec<vlm::Block>, kept: Vec<(usize, Block)>) -> Vec<Block> {
    let mut out: Vec<(Option<usize>, Block)> = read.into_iter().map(|b| (b.number, from_model(b))).collect();
    for (number, block) in kept {
        let at = out.iter().position(|(other, _)| other.is_some_and(|other| other > number)).unwrap_or(out.len());
        out.insert(at, (Some(number), block));
    }
    out.into_iter().map(|(_, block)| block).collect()
}

/// The page without the light red of seals on tables that are still to be
/// read. `None` if there is none.
fn without_seals(page: &Page) -> Option<Rgb> {
    if !page.blocks.iter().any(seals::is_seal) {
        return None;
    }
    let mut out: Option<Rgb> = None;
    for table in page.blocks.iter().filter(|b| b.kind == Kind::Table && b.plain().is_empty()) {
        let Some(own) = page.place(table) else { continue };
        let Some(place) = ocr::whole(&own, Some((page.image.w, page.image.h))) else { continue };
        let old = ocr::crop(&page.image, place);
        let mut new = old.clone();
        if !seals::bleach(&mut new, place, &own, &page.image, &page.blocks, &|b| page.place(b)) {
            continue;
        }
        let out = out.get_or_insert_with(|| page.image.clone());
        for y in 0..new.h {
            let row = &mut out.row_mut(place[1] as usize + y)[place[0] as usize..];
            for ((to, new), old) in row.iter_mut().zip(new.row(y)).zip(old.row(y)) {
                if new != old {
                    *to = *new;
                }
            }
        }
    }
    out
}

/// The text of a wide picture that is drawn much smaller than it is, read from
/// the picture itself. Whether that worked.
fn read_wide(document: &Document, page: &Rgb, blocks: &mut [(usize, Block)], reader: &Reader) -> Result<bool> {
    const MOST_SOURCE: usize = 32_000_000;
    const MOST_IN_ALL: i64 = 16_000_000;
    const MOST_IN_ONE: f64 = 512_000.0;
    if (page.w as f64) < 1.8 * page.h as f64 {
        return Ok(false);
    }
    let texts: Vec<usize> = (0..blocks.len()).filter(|at| blocks[*at].1.kind == Kind::Text).collect();
    if texts.is_empty() || texts.len() > 512 || texts.iter().any(|at| blocks[*at].1.hints.angle != 0) {
        return Ok(false);
    }
    let least = pyext::round0(page.w as f64 * 1.3) as usize;
    let Some(source) = paginate::read_single_picture(document, least, MOST_SOURCE) else { return Ok(false) };
    let (mut left, mut has_large) = (MOST_IN_ALL, false);
    let mut images = Vec::new();
    for at in &texts {
        let Some([x0, y0, x1, y1]) = blocks[*at].1.bbox else { return Ok(false) };
        let is_small = (x1 - x0) * source.w as f64 * (y1 - y0) * source.h as f64 <= MOST_IN_ONE;
        let image = if is_small { &source } else { page };
        has_large |= is_small;
        let (w, h) = (image.w as f64, image.h as f64);
        let b = [x0 * w, y0 * h, x1 * w, y1 * h].map(|v| pyext::round0(v) as i64);
        left -= (b[2] - b[0]) * (b[3] - b[1]);
        if b[2] <= b[0] || b[3] <= b[1] || left < 0 {
            return Ok(false);
        }
        images.push(image.crop_padded(b[0], b[1], b[2], b[3], [0; 3]));
    }
    if !has_large {
        return Ok(false);
    }
    let read = read_texts(reader, &images)?;
    if read.iter().any(|text| text.as_deref().unwrap_or_default().is_empty()) {
        LOG.warning("text of a wide picture is read from the page, as a part of it could not be read");
        return Ok(false);
    }
    for (at, text) in texts.into_iter().zip(read) {
        blocks[at].1.content = Content::Plain(text.unwrap_or_default());
    }
    Ok(true)
}

/// Reads pictures of text. If they cannot be read together, each is tried
/// alone, and those that fail have no text.
fn read_texts(reader: &Reader, images: &[Rgb]) -> Result<Vec<Option<String>>> {
    let why = match reader.read_texts(images) {
        Ok(read) => return Ok(read),
        // no picture can be read any more
        Err(why) if why.is::<Unavailable>() => return Err(why.into()),
        Err(why) => why,
    };
    LOG.warning(&format!("pictures of text are read one by one: {why}"));
    let alone = |image| match reader.read_texts(std::slice::from_ref(image)) {
        Ok(mut read) => Ok(read.pop().flatten()),
        Err(why) if why.is::<Unavailable>() => Err(why.into()),
        Err(_) => Ok(None),
    };
    images.iter().map(alone).collect()
}

/// Text with formulas in it as the model writes it, in the form of a line.
/// `None` if there is none or its delimiters do not match.
fn normalized(text: &str) -> Option<String> {
    if matches!(pyext::strip(text), "" | "[Non-Text]") {
        return None;
    }
    let mut out = String::new();
    let mut at = 0;
    let mut open: Option<(usize, u8)> = None;
    let bytes = text.as_bytes();
    for start in 0..bytes.len().saturating_sub(1) {
        let mark = bytes[start + 1];
        if bytes[start] != b'\\' || !matches!(mark, b'(' | b')' | b'[' | b']') {
            continue;
        }
        let before = bytes[..start].iter().rev().take_while(|b| **b == b'\\').count();
        if before % 2 == 1 {
            continue;
        }
        match (mark, open) {
            (b'(' | b'[', None) => open = Some((start, mark)),
            (b')', Some((begin, b'('))) | (b']', Some((begin, b'['))) => {
                let latex = pyext::strip(&text[begin + 2..start]);
                if latex.is_empty() {
                    return None;
                }
                out += &unescaped(&text[at..begin]);
                out += &format!(r"\({latex}\)");
                at = start + 2;
                open = None;
            }
            _ => return None,
        }
    }
    if open.is_some() {
        return None;
    }
    out += &unescaped(&text[at..]);
    Some(pyext::strip(&out).to_string())
}

/// The formulas in the text of the pages. Those outside tables are read if the
/// file has text.
fn read_formulas(work: &mut [Work], reader: &Reader, models: &Models, is_scan: bool) -> Result<()> {
    let mut places = Vec::new();
    let mut images = Vec::new();
    for (page, w) in work.iter_mut().enumerate() {
        let is_formula = |label| matches!(label, Label::InlineFormula | Label::DisplayFormula);
        let regions = || w.page.regions.iter().filter(|r| is_formula(r.label));
        w.masks = regions().map(|r| r.bbox.map(|v| v as f64)).collect();
        let tables: Vec<BBox> =
            w.page.blocks.iter().filter(|b| b.kind == Kind::Table).filter_map(|b| w.page.place(b)).collect();
        let image = &w.page.image;
        for region in regions().filter(|r| r.label == Label::InlineFormula) {
            let bbox = region.bbox.map(|v| v as f64);
            if !is_scan {
                if basic::owner(&bbox, &tables).is_some() || geom::valid(bbox).is_none() {
                    continue;
                }
                let within = |v: f64, most: usize| v.clamp(0.0, most as f64) as usize;
                let (x0, y0) = (within(bbox[0].floor(), image.w), within(bbox[1].floor(), image.h));
                let (x1, y1) = (within(bbox[2].ceil(), image.w), within(bbox[3].ceil(), image.h));
                if x1 <= x0 || y1 <= y0 {
                    continue;
                }
                places.push((page, w.formulas.len()));
                images.push(image.crop(x0, y0, x1, y1));
            }
            w.formulas.push(Formula { place: Place::Inline, bbox, latex: String::new(), form: Some(Form::Formula) });
        }
    }
    if images.is_empty() {
        return Ok(());
    }
    let read = timed("reading formulas in text", || read_texts(reader, &images))?;
    let mut left = Vec::new();
    for ((page, at), text) in places.into_iter().zip(read) {
        let formula = &mut work[page].formulas[at];
        match text.as_deref().and_then(normalized) {
            Some(text) => (formula.latex, formula.form) = (text, Some(Form::Mixed)),
            None => left.push((page, at)),
        }
    }
    if !left.is_empty() {
        LOG.warning(&format!("{} formulas are left to the small model", left.len()));
        basic::read_latex(work, left.clone(), models)?;
        for (page, at) in left {
            let formula = &mut work[page].formulas[at];
            formula.latex = pyext::strip(&formula.latex).to_string();
            if formula.latex.is_empty() {
                return Err(crate::error::Error::failed("a formula in the text cannot be read"));
            }
        }
    }
    Ok(())
}

/// What stands on the pages, as the large model reads it. `local` are those
/// whose blocks are those of the small model.
fn read_blocks(
    document: &Document,
    work: &mut [Work],
    local: &[bool],
    reader: &Reader,
    task: Task,
    is_scan: bool,
) -> Result<()> {
    let mut skips = if is_scan { &[][..] } else { WRITTEN };
    let mut kept = Vec::new();
    let mut asked: Vec<Vec<(usize, Block)>> = Vec::new();
    let mut clean = Vec::new();
    for w in work.iter_mut().zip(local).filter(|(_, is_local)| **is_local).map(|(w, _)| w) {
        let is_kept = |b: &Block| b.kind == Kind::Table && !pyext::strip(&b.plain()).is_empty() || seals::is_seal(b);
        clean.push(if task.finds_blocks { None } else { without_seals(&w.page) });
        let blocks = std::mem::take(&mut w.page.blocks).into_iter().enumerate();
        let (own, others): (Vec<_>, Vec<_>) = blocks.partition(|(_, b)| is_kept(b));
        kept.push(own);
        asked.push(others);
    }
    if is_scan
        && task.is_only_page
        && !task.finds_blocks
        && let ([w], [blocks]) = (&*work, &mut asked[..])
        && w.page.straightened.is_none()
        && read_wide(document, &w.page.image, blocks, reader)?
    {
        skips = &[Kind::Text];
    }
    let ask = Ask { skips, figures: task.finds_blocks && task.describes };
    let pages = |is_wanted: bool| work.iter().zip(local).filter(move |(_, is)| **is == is_wanted).map(|(w, _)| w);
    let mut read_local = Vec::new();
    if !asked.is_empty() {
        let images: Vec<&Rgb> =
            pages(true).zip(&clean).map(|(w, clean)| clean.as_ref().unwrap_or(&w.page.image)).collect();
        read_local = reader.read(&images, asked.iter().map(|blocks| to_model(blocks)).collect(), &ask)?;
    }
    let mut read_whole = Vec::new();
    let images: Vec<&Rgb> = pages(false).map(|w| &w.page.image).collect();
    if !images.is_empty() {
        read_whole = reader.read_pages(&images, &ask)?;
    }
    let mut read_local = read_local.into_iter().zip(kept);
    let mut read_whole = read_whole.into_iter();
    let missing = || crate::error::Error::failed("a page is missing");
    for (w, is_local) in work.iter_mut().zip(local) {
        w.page.blocks = if *is_local {
            let (read, kept) = read_local.next().ok_or_else(missing)?;
            restore(read, kept)
        } else {
            read_whole.next().ok_or_else(missing)?.into_iter().map(from_model).collect()
        };
    }
    Ok(())
}

/// Reads the pages of a window.
pub fn read(
    data: &Arc<[u8]>,
    window: Range<usize>,
    models: &Models,
    reader: &Reader,
    options: &Options,
    task: Task,
    is_scan: bool,
) -> Result<Vec<Found>> {
    let mut work = basic::look(data, &window, models, options, is_scan)?;
    let is_bent = |w: &Work| w.page.straightened.as_ref().is_some_and(|s| s.is_bent);
    let local: Vec<bool> = work.iter().map(|w| !task.finds_blocks || is_bent(w)).collect();
    timed("turning tables", || {
        let mut own: Vec<&mut Work> = work.iter_mut().zip(&local).filter(|(_, is)| **is).map(|(w, _)| w).collect();
        basic::stand_tables(&mut own, models, &Page::exact_place)
    })?;
    let mut work = basic::each(work, |mut w| {
        w.page.build_blocks(false);
        if !task.finds_blocks
            && let Some(source) = &w.source
        {
            basic::recover_tables(&mut w.page, source);
        }
        Ok(w)
    })?;
    // What the small model found on the pages that the large one lays out.
    let found: Vec<Vec<Block>> = work
        .iter()
        .zip(&local)
        .map(|(w, is_local)| if *is_local { Vec::new() } else { w.page.blocks.clone() })
        .collect();
    let document = Document::open(data.clone())?;
    timed("reading blocks", || read_blocks(&document, &mut work, &local, reader, task, is_scan))?;
    for ((w, found), _) in work.iter_mut().zip(&found).zip(&local).filter(|(_, is_local)| !**is_local) {
        let source = w.source.as_ref();
        let has_text = |boxes: &[BBox]| {
            let Some(source) = source.filter(|s| (1..=MAX_CHARS).contains(&s.raw_count)) else { return false };
            let [width, height] = source.size;
            boxes.iter().all(|b| {
                let place = geom::coerce([b[0] * width, b[1] * height, b[2] * width, b[3] * height]);
                place.is_some_and(|place| {
                    let mut chars = source.chars.iter().filter(|c| !pyext::strip(&c.text).is_empty());
                    chars.any(|c| {
                        let own = c.tight.unwrap_or(c.bbox);
                        geom::contains(&place, geom::center_x(&own), geom::center_y(&own))
                    })
                })
            })
        };
        review::review(&mut w.page.blocks, found, if is_scan { None } else { Some(&has_text) });
        let mut blocks = std::mem::take(&mut w.page.blocks);
        review::name_kinds(&mut blocks, &w.page);
        w.page.blocks = blocks;
    }
    read_formulas(&mut work, reader, models, is_scan)?;
    let last = |at: usize, page: &mut Page| {
        if local[at] {
            basic::read_seals(page, models)?;
        } else {
            review::add_groups(&mut page.blocks, &found[at]);
        }
        Ok(())
    };
    let steps = Steps {
        is_scan,
        reads_lines: false,
        has_escapes: true,
        has_text: if is_scan { has_lines } else { is_written },
        holds_lines: if is_scan { |kind| has_lines(kind) || kind == Kind::Title } else { is_written },
        last: &last,
    };
    basic::finish(work, models, &steps)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn dollars() {
        assert_eq!(unescaped(r"\$5 \\$ \\\$ $"), r"$5 \\$ \\$ $");
    }

    #[test]
    fn delimiters() {
        assert_eq!(normalized(r" for \[ x \] and \(y\)").as_deref(), Some(r"for \(x\) and \(y\)"));
        for text in [r"\( \[x\] \)", r"\(x", r"x\)", r"\(\)", " ", "[Non-Text]"] {
            assert_eq!(normalized(text), None);
        }
        assert_eq!(normalized(r"a \\(b").as_deref(), Some(r"a \\(b"));
    }

    #[test]
    fn repeated_formulas_are_cut() {
        let row = r"\[\begin{array}{l} a = b \\ c = d \\ ";
        let long = format!("{row}{}", "x+".repeat(400));
        assert_eq!(without_repetition(&long).as_deref(), Some(r"\begin{array}{l} a = b \\ c = d \end{array}"));
        assert_eq!(without_repetition(&format!(r"{long}\end{{array}}")), None);
        assert_eq!(without_repetition(&format!("{row}{}", "x+".repeat(40))), None);
    }
}

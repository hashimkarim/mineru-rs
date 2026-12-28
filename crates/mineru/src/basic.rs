//! Reads pages with the small models, for the tier `basic`: the port of the
//! effort `medium` in `backend/analysis/pdf/{window,tables,formulas,ocr}.py`.

use std::collections::HashMap;
use std::ops::Range;
use std::sync::{Mutex, PoisonError};

use blocks::block::{BBox, Block, Content, Kind};
use cores::timed;
use imgops::Rgb;
use native::geom;
use native::output::Output;
use native::text::{PageSource, PageText, Run};
use pdfdoc::Document;
use pyext::log::Logger;
use pyext::re;
use tables::Word;
use vision::formula::{Place, cut_out};
use vision::layout::{Label, Region};
use vision::shapes::{Quad, cut, lay_down};
use vision::spread;

use crate::error::Result;
use crate::lines::{self, Form, Line, Piece};
use crate::models::Models;
use crate::native_text::{self, MAX_CHARS};
use crate::ocr::{self, Area, Pixels, Strip};
use crate::window::{self, Found, Options, Page};
use crate::{high, seals, visuals};

const LOG: Logger = Logger("mineru");

/// A table of which this much is covered by another is left to the models.
const SAME_TABLE: f64 = 0.8;
/// So much of a text in a table must lie in it to be a part of it.
const TABLE_TEXT: f64 = 0.9;
/// Formulas in tables that are smaller, against the page, and less certain are
/// read as text.
const SMALL_FORMULA: f64 = 0.035;
const CERTAIN_FORMULA: f64 = 0.90;

pub(crate) struct Formula {
    pub place: Place,
    /// In pixels.
    pub bbox: BBox,
    pub latex: String,
    /// How `latex` is to be taken, if that is known.
    pub form: Option<Form>,
}

/// A page with what this tier needs besides.
pub(crate) struct Work {
    pub page: Page,
    /// What the file says, if that is to be used.
    pub source: Option<PageSource>,
    pub formulas: Vec<Formula>,
    /// Where no text is to be looked for.
    pub masks: Vec<BBox>,
}

fn is_blank(block: &Block) -> bool {
    block.is_plain() && pyext::strip(&block.plain()).is_empty()
}

/// The table that holds the middle of `item`; of several the one that covers
/// most of it.
pub(crate) fn owner(item: &BBox, tables: &[BBox]) -> Option<usize> {
    let (x, y) = (geom::center_x(item), geom::center_y(item));
    let common = |t: &BBox| {
        let w = item[2].min(t[2]) - item[0].max(t[0]);
        let h = item[3].min(t[3]) - item[1].max(t[1]);
        (geom::contains(t, x, y) && w > 0.0 && h > 0.0).then_some(w * h)
    };
    let found = tables.iter().enumerate().filter_map(|(i, t)| Some((i, common(t)?)));
    geom::first_max(found, |(_, area)| *area).map(|(i, _)| i)
}

impl Page {
    /// The pixels of a block, not rounded.
    pub fn place(&self, block: &Block) -> Option<BBox> {
        let (b, [w, h]) = (block.bbox?, self.pixels());
        geom::coerce([b[0] * w, b[1] * h, b[2] * w, b[3] * h])
    }

    /// The pixels of a region. As in Python, what lies in the first pixel is
    /// the whole page.
    pub fn place_of(&self, region: &Region) -> Option<BBox> {
        let (b, [w, h]) = (region.bbox.map(|v| v as f64), self.pixels());
        if b.iter().all(|v| (0.0..=1.0).contains(v)) {
            return geom::coerce([b[0] * w, b[1] * h, b[2] * w, b[3] * h]);
        }
        geom::coerce(b)
    }

    fn points(&self, block: &Block) -> Option<BBox> {
        let (b, [w, h]) = (block.bbox?, self.size);
        geom::valid([b[0] * w, b[1] * h, b[2] * w, b[3] * h])
    }

    /// Where the tables are that have no content yet.
    fn open_tables(&self) -> Vec<(usize, Pixels)> {
        let is_open = |(_, b): &(usize, &Block)| b.kind == Kind::Table && is_blank(b);
        let place = |(i, b): (usize, &Block)| Some((i, self.on_image(&b.bbox?)?));
        self.blocks.iter().enumerate().filter(is_open).filter_map(place).collect()
    }
}

/// How the text in a table runs, if enough of its lines agree.
fn common_angle(runs: &[Run], table: &BBox, rotation: i32) -> Option<i32> {
    let mut counts = [0usize; 4];
    for run in runs {
        let is_member = geom::valid(run.bbox).is_some()
            && !pyext::strip(&run.text).is_empty()
            && geom::share_in(&run.bbox, table) > 0.5;
        if !is_member {
            continue;
        }
        // The boxes are those of the page as it is seen, but not the angle.
        let angle = (run.rotation.to_degrees() + f64::from(rotation)).rem_euclid(360.0);
        let whole = pyext::round0(angle) as i64 % 360;
        if whole % 90 == 0 && ((angle - whole as f64 + 180.0).rem_euclid(360.0) - 180.0).abs() < 0.1 {
            counts[whole as usize / 90] += 1;
        }
    }
    let (sum, most) = (counts.iter().sum::<usize>(), *counts.iter().max()?);
    let mut best = (0..4).filter(|i| counts[*i] == most);
    let angle = best.next()? as i32 * 90;
    (sum >= 3 && best.next().is_none() && most as f64 / sum as f64 >= 0.6).then_some(angle)
}

/// Turns tables as the text of the file runs in them, and as they look where
/// that says too little.
pub(crate) fn stand_tables(
    work: &mut [&mut Work],
    models: &Models,
    place: &dyn Fn(&Page, &Region) -> Option<Pixels>,
) -> vision::Result<()> {
    let angles = |work: &Work| -> HashMap<Pixels, i32> {
        let page = &work.page;
        let mut tables = page.regions.iter().filter(|r| r.label == Label::Table).peekable();
        let (Some(source), Some(_)) = (&work.source, tables.peek()) else { return HashMap::new() };
        let runs = source.runs();
        let angle = |region: &Region| {
            let bbox = lines::in_points(region.bbox.map(|v| v as f64), page.size, page.scale)?;
            Some((region.bbox, common_angle(&runs, &bbox, source.rotation)?))
        };
        tables.filter_map(angle).collect()
    };
    let known: Vec<HashMap<Pixels, i32>> = work.iter().map(|w| angles(w)).collect();
    let mut pages: Vec<&mut Page> = work.iter_mut().map(|w| &mut w.page).collect();
    window::stand_tables(&mut pages, models, &|page, region| known[page].get(&region.bbox).copied(), place)
}

/// Fills tables whose cells are certain from the file, and removes what was
/// found in them.
pub(crate) fn recover_tables(page: &mut Page, source: &PageSource) {
    use Kind::*;
    let is_table = |b: &(usize, &Block)| b.1.kind == Table;
    let place = |(i, b): (usize, &Block)| Some((i, page.place(b)?));
    let (at, places): (Vec<usize>, Vec<BBox>) =
        page.blocks.iter().enumerate().filter(is_table).filter_map(place).unzip();
    let mut is_complex = vec![false; at.len()];
    for block in page.blocks.iter().filter(|b| matches!(b.kind, Image | Chart | Code | Algorithm)) {
        if let Some(owner) = page.place(block).and_then(|b| owner(&b, &places)) {
            is_complex[owner] = true;
        }
    }
    for i in 0..places.len() {
        for j in i + 1..places.len() {
            if geom::share_of_smaller(&places[i], &places[j]) >= SAME_TABLE {
                (is_complex[i], is_complex[j]) = (true, true);
            }
        }
    }
    let mut done = Vec::new();
    for (i, at) in at.into_iter().enumerate().filter(|(i, _)| !is_complex[*i]) {
        let bbox = page.blocks[at].bbox.and_then(|b| lines::in_points(b, page.size, page.scale));
        if let Some(html) = bbox.and_then(|bbox| source.recover(bbox, page.blocks[at].hints.angle)) {
            page.blocks[at].content = Content::Plain(html);
            done.push(places[i]);
        }
    }
    if done.is_empty() {
        return;
    }
    let mut regions = std::mem::take(&mut page.regions);
    regions.retain(|r| {
        let is_formula = matches!(r.label, Label::InlineFormula | Label::DisplayFormula | Label::FormulaNumber);
        !is_formula || page.place_of(r).is_none_or(|b| owner(&b, &done).is_none())
    });
    page.regions = regions;
    let mut blocks = std::mem::take(&mut page.blocks);
    blocks.retain(|block| {
        let least = match block.kind {
            Equation | FormulaNumber => 0.0,
            Text | DocTitle | ParagraphTitle | AsideText | RefText | List | Index | Phonetic => TABLE_TEXT,
            _ => return true,
        };
        let Some(bbox) = page.place(block) else { return true };
        owner(&bbox, &done).is_none_or(|i| geom::share_in(&bbox, &done[i]) < least)
    });
    page.blocks = blocks;
}

/// The formulas that the layout model found, without the small ones in tables.
fn formulas(page: &Page) -> Vec<Formula> {
    let tables: Vec<BBox> = page.open_tables().iter().map(|(_, b)| b.map(|v| v as f64)).collect();
    let [w, h] = page.pixels();
    let formula = |region: &Region| {
        let place = match region.label {
            Label::InlineFormula => Place::Inline,
            Label::DisplayFormula => Place::Display,
            _ => return None,
        };
        let bbox = region.bbox.map(|v| v as f64);
        let is_small = geom::width(&bbox).max(geom::height(&bbox)) <= w.min(h) * SMALL_FORMULA;
        let is_text =
            place == Place::Inline && region.score < CERTAIN_FORMULA && is_small && owner(&bbox, &tables).is_some();
        (!is_text).then(|| Formula { place, bbox, latex: String::new(), form: None })
    };
    page.regions.iter().filter_map(formula).collect()
}

/// Reads the formulas of a window.
fn read_formulas(work: &mut [Work], models: &Models) -> vision::Result<()> {
    let mut places = Vec::new();
    for (page, w) in work.iter_mut().enumerate() {
        w.formulas = formulas(&w.page);
        w.masks = w.formulas.iter().map(|f| f.bbox).collect();
        places.extend((0..w.formulas.len()).map(|at| (page, at)));
    }
    read_latex(work, places, models)
}

/// Reads some formulas, given by their page and number.
pub(crate) fn read_latex(work: &mut [Work], wanted: Vec<(usize, usize)>, models: &Models) -> vision::Result<()> {
    let mut crops = Vec::new();
    let mut places = Vec::new();
    for (page, at) in wanted {
        let (image, formula) = (&work[page].page.image, &work[page].formulas[at]);
        {
            let within = |v: f64, most: usize| v.clamp(0.0, most as f64) as usize;
            let [x0, y0, x1, y1] = formula.bbox;
            let corners = [within(x0, image.w), within(y0, image.h), within(x1, image.w), within(y1, image.h)];
            if corners[2] > corners[0] && corners[3] > corners[1] {
                places.push((page, at));
                crops.push(cut_out(image, corners, formula.place));
            }
        }
    }
    if crops.is_empty() {
        return Ok(());
    }
    for ((page, at), latex) in places.into_iter().zip(models.formulas()?.read(&crops)?) {
        work[page].formulas[at].latex = latex;
    }
    Ok(())
}

/// Text that has its formulas between single dollars, in parts: every other
/// one is a formula. `None` if that is not certain.
fn dollar_parts(latex: &str) -> Option<Vec<String>> {
    let is_marked = latex.starts_with('$') || latex.ends_with('$');
    let others = ["$$", r"\$", r"\(", r"\)", r"\[", r"\]", "\n", "\r"];
    if !is_marked || others.iter().any(|token| latex.contains(token)) {
        return None;
    }
    let mut parts: Vec<String> = latex.split('$').map(String::from).collect();
    if parts.len().is_multiple_of(2) || parts.iter().step_by(2).any(|text| text.contains(['\\', '{', '}'])) {
        return None;
    }
    for i in (1..parts.len()).step_by(2) {
        let formula = pyext::strip(&parts[i]).to_string();
        let is_amount = pyext::lstrip(&parts[i + 1]).chars().next().is_some_and(pyext::is_digit);
        if formula.is_empty() || formula.matches('{').count() != formula.matches('}').count() || is_amount {
            return None;
        }
        let is_symbol = pyext::len(&formula) == 1 && formula.chars().all(pyext::is_alnum);
        if !is_symbol && !re!(r"\\[a-zA-Z]|[=<>^_]|[a-zA-Z]\s*[-+*/]\s*\w").is_match(&formula) {
            return None;
        }
        parts[i] = formula;
    }
    Some(parts)
}

/// A formula in the text of a page.
fn piece(formula: &Formula, page: &Page) -> Option<Piece> {
    let bbox = lines::in_points(formula.bbox, page.size, page.scale)?;
    let latex = pyext::strip(&formula.latex);
    if let Some(form) = formula.form {
        return Some(Piece::new(bbox, latex.into(), form));
    }
    let Some(parts) = dollar_parts(latex) else { return Some(Piece::new(bbox, latex.into(), Form::Formula)) };
    let shown = |(i, part): (usize, &String)| if i % 2 == 1 { format!(r"\({part}\)") } else { part.clone() };
    let text: String = parts.iter().enumerate().map(shown).collect();
    Some(Piece::new(bbox, pyext::strip(&text).into(), Form::Mixed))
}

/// A table that is to be read from its picture.
struct Task {
    page: usize,
    block: usize,
    /// Upright.
    image: Rgb,
    /// Its lines if they are known.
    quads: Option<Vec<Quad>>,
    /// Where pictures and formulas are, and what stands for them.
    masks: Vec<BBox>,
    objects: Vec<Word>,
}

fn corners(b: BBox) -> [[f64; 2]; 4] {
    let [x0, y0, x1, y1] = b.map(|v| f64::from(v as f32));
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

/// The tables of a page that have no content yet. Takes the pictures and
/// formulas that stand in them from the page.
fn tasks(work: &mut Work, index: usize) -> Vec<Task> {
    let page = &mut work.page;
    let open = page.open_tables();
    if open.is_empty() {
        return Vec::new();
    }
    let places: Vec<BBox> = open.iter().map(|(_, b)| b.map(|v| v as f64)).collect();
    let mut images: Vec<(Rgb, bool)> = Vec::new();
    for (at, place) in &open {
        let mut image = ocr::crop(&page.image, *place);
        let own = page.place(&page.blocks[*at]).unwrap_or_default();
        let on_page = |b: &Block| page.place(b);
        let is_changed = seals::bleach(&mut image, *place, &own, &page.image, &page.blocks, &on_page);
        images.push((image, is_changed));
    }
    enum Object {
        Picture,
        Formula(String),
    }
    let mut objects: Vec<Vec<(BBox, Object)>> = open.iter().map(|_| Vec::new()).collect();
    let mut keeps = vec![true; page.blocks.len()];
    for (at, block) in page.blocks.iter().enumerate().filter(|(_, b)| b.kind == Kind::Image && !seals::is_seal(b)) {
        let Some(bbox) = page.place(block) else { continue };
        if let Some(owner) = owner(&bbox, &places) {
            objects[owner].push((bbox, Object::Picture));
            keeps[at] = false;
        }
    }
    work.formulas.retain(|formula| {
        let owner = (formula.place == Place::Inline).then(|| owner(&formula.bbox, &places)).flatten();
        if let Some(owner) = owner {
            objects[owner].push((formula.bbox, Object::Formula(pyext::strip(&formula.latex).into())));
        }
        owner.is_none()
    });
    let mut out = Vec::new();
    for ((((at, place), own), (image, is_changed)), objects) in open.into_iter().zip(&places).zip(images).zip(objects) {
        let angle = page.blocks[at].hints.angle;
        let size = [image.w as f64, image.h as f64];
        let image = image.rot90(angle / 90);
        let mut task = Task {
            page: index,
            block: keeps[..at].iter().filter(|k| **k).count(),
            quads: None,
            masks: Vec::new(),
            objects: Vec::new(),
            image,
        };
        for (bbox, object) in objects {
            let common = [
                bbox[0].max(own[0]) - own[0],
                bbox[1].max(own[1]) - own[1],
                bbox[2].min(own[2]) - own[0],
                bbox[3].min(own[3]) - own[1],
            ];
            let mask = geom::upright(&common, size, angle);
            task.masks.push(mask);
            let word = match object {
                Object::Formula(latex) => {
                    let alone = dollar_parts(&latex).filter(|p| p.len() == 3 && p[0].is_empty() && p[2].is_empty());
                    let latex = alone.map_or(latex, |mut parts| parts.swap_remove(1));
                    let text = format!("<eq>{}</eq>", pyext::html_escape(&latex));
                    (!latex.is_empty()).then(|| Word { quad: corners(mask), text, kind: tables::Kind::Formula })
                }
                Object::Picture => visuals::crop(&page.image, bbox, angle).map(|picture| {
                    let (x, y) = (geom::center_x(&mask), geom::center_y(&mask));
                    let [w, h] = [task.image.w as f64, task.image.h as f64];
                    let place = [(x - 5.0).max(0.0), (y - 5.0).max(0.0), (x + 5.0).min(w), (y + 5.0).min(h)];
                    let text = format!("<img src=\"{}\"/>", picture.uri());
                    Word { quad: corners(place), text, kind: tables::Kind::Picture(mask) }
                }),
            };
            task.objects.extend(word);
        }
        // The lines were looked for in the image as it was.
        if task.masks.is_empty() && !is_changed {
            let known = page.tables.iter().find(|t| t.bbox == place && t.angle == angle);
            task.quads = known.and_then(|t| t.quads.clone());
        }
        out.push(task);
    }
    let mut keeps = keeps.into_iter();
    page.blocks.retain(|_| keeps.next() == Some(true));
    out
}

/// The table itself, without what stands around it.
fn trim(html: &str) -> &str {
    let html = pyext::strip(html);
    let lower = html.to_ascii_lowercase();
    match (lower.find("<table"), lower.rfind("</table>")) {
        (Some(start), Some(end)) if end >= start => &html[start..end + "</table>".len()],
        _ => html,
    }
}

fn read_table(task: &Task, models: &Models) -> vision::Result<String> {
    let mut masked = task.image.clone();
    ocr::mask(&mut masked, &task.masks);
    let entries =
        ocr::read_table(models.cells()?, models.text()?, &masked, task.quads.as_deref()).unwrap_or_else(|e| {
            LOG.warning(&format!("the text of a table cannot be read: {e}"));
            Vec::new()
        });
    let word = |entry: ocr::Entry| {
        let text = pyext::html_escape(pyext::strip(&entry.text)).to_string();
        let quad = entry.quad.map(|p| p.map(f64::from));
        (!text.is_empty()).then_some(Word { quad, text, kind: tables::Kind::Text })
    };
    let mut words: Vec<Word> = entries.into_iter().filter_map(word).collect();
    words.extend(task.objects.iter().cloned());
    let least = |w: &Word, axis: usize| w.quad.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
    words.sort_by(|a, b| least(a, 1).total_cmp(&least(b, 1)).then(least(a, 0).total_cmp(&least(b, 0))));
    let html = tables::read(models.tables()?, models.text()?, &task.image, &words)?;
    Ok(trim(&html).to_string())
}

fn read_tables(work: &mut [Work], models: &Models) -> vision::Result<()> {
    let all: Vec<Task> = work.iter_mut().enumerate().flat_map(|(index, w)| tasks(w, index)).collect();
    let read = spread(all.len(), |at| read_table(&all[at], models))?;
    for (task, html) in all.iter().zip(read) {
        if !html.is_empty() {
            work[task.page].page.blocks[task.block].content = Content::Plain(html);
        }
    }
    Ok(())
}

/// Writes the formulas that stand alone into their blocks.
fn fill_formulas(work: &mut Work) {
    let size = work.page.pixels();
    for formula in work.formulas.iter().filter(|f| f.place == Place::Display) {
        let Some(bbox) = lines::in_shares(&formula.bbox, size) else { continue };
        for block in work.page.blocks.iter_mut().filter(|b| b.kind == Kind::Equation && b.bbox == Some(bbox)) {
            block.content = Content::Plain(formula.latex.clone());
        }
    }
}

/// Reads the numbers of formulas.
fn read_numbers(work: &mut [Work], models: &Models) -> vision::Result<()> {
    let mut places = Vec::new();
    let mut images = Vec::new();
    for (index, w) in work.iter().enumerate() {
        for (at, block) in w.page.blocks.iter().enumerate().filter(|(_, b)| b.kind == Kind::FormulaNumber) {
            let Some(bbox) = block.bbox.and_then(|b| w.page.on_image(&b)) else { continue };
            let [x0, y0, x1, y1] = bbox.map(|v| v as f32);
            if let Some(image) = cut(&w.page.image, &[[x0, y0], [x1, y0], [x1, y1], [x0, y1]]) {
                places.push((index, at));
                images.push(lay_down(image, false));
            }
        }
    }
    if images.is_empty() {
        return Ok(());
    }
    for ((index, at), reading) in places.into_iter().zip(models.text()?.read(&images, false)?) {
        let text = pyext::strip(&reading.text);
        if !text.is_empty() {
            work[index].page.blocks[at].content = Content::Plain(text.into());
        }
    }
    Ok(())
}

/// A page whose lines are found, before the last of them are read.
struct Filled {
    lines: Vec<(usize, Vec<Line>)>,
    text: PageText,
}

/// Puts text and formulas into lines, and these into blocks. `strips` are the
/// lines on the picture, which hold `read` if the page is a scan.
fn fill(work: &mut Work, strips: Vec<Strip>, read: Option<Vec<ocr::Line>>, holds_lines: fn(Kind) -> bool) -> Filled {
    let page = &work.page;
    let inline = || work.formulas.iter().filter(|f| f.place == Place::Inline);
    let mut pieces: Vec<Piece> = inline().filter_map(|f| piece(f, page)).collect();
    let found =
        read.unwrap_or_else(|| strips.iter().map(|s| ocr::Line { bbox: s.bbox, text: String::new() }).collect());
    pieces.extend(window::pieces(page, found));
    let Some(source) = work.source.take() else {
        let lines = lines::assign(&page.blocks, pieces, page.size, holds_lines);
        return Filled { lines, text: PageText::silent(PageSource::empty(page.size)) };
    };
    let places = |kind: Kind| page.blocks.iter().filter(move |b| b.kind == kind).filter_map(|b| page.points(b));
    let code: Vec<BBox> = places(Kind::Code).chain(places(Kind::Algorithm)).collect();
    for piece in &mut pieces {
        let (x, y) = (geom::center_x(&piece.bbox), geom::center_y(&piece.bbox));
        piece.is_code = code.iter().any(|b| geom::contains(b, x, y));
    }
    let formulas: Vec<BBox> = inline().filter_map(|f| lines::in_points(f.bbox, page.size, page.scale)).collect();
    let tables: Vec<BBox> = places(Kind::Table).collect();
    let is_readable = source.raw_count <= MAX_CHARS;
    let text = if is_readable {
        let mut text = source.into_text(&tables, &[0.0]);
        text.drop_scripts(&formulas);
        text
    } else {
        PageText::silent(source)
    };
    let pieces = native_text::fill(pieces, &text.source, &page.image, page.scale);
    let mut lines = lines::assign(&page.blocks, pieces, page.size, holds_lines);
    if is_readable {
        let bodies = page.blocks.iter().enumerate().filter(|(_, b)| b.kind == Kind::Text);
        let bodies = bodies.filter_map(|(i, b)| Some((i, page.points(b)?))).collect();
        let others: Vec<BBox> = formulas.into_iter().chain(tables).collect();
        native_text::add_initials(&mut lines, &bodies, &text.source.chars, &others);
    }
    Filled { lines, text }
}

fn native_kind(kind: Kind) -> Option<native::model::Kind> {
    use native::model::Kind as To;
    Some(match kind {
        Kind::Text => To::Text,
        Kind::DocTitle => To::DocTitle,
        Kind::ParagraphTitle => To::ParagraphTitle,
        Kind::RefText => To::RefText,
        Kind::Header => To::Header,
        Kind::Footer => To::Footer,
        Kind::PageNumber => To::PageNumber,
        Kind::Caption => To::Caption,
        Kind::Footnote => To::Footnote,
        Kind::PageFootnote => To::PageFootnote,
        Kind::AsideText => To::AsideText,
        Kind::Index => To::Index,
        Kind::Table => To::Table,
        Kind::Image => To::Image,
        Kind::Chart => To::Chart,
        Kind::Equation => To::Equation,
        Kind::Code => To::Code,
        Kind::List => To::List,
        _ => return None,
    })
}

/// Reads the text on seals.
pub(crate) fn read_seals(page: &mut Page, models: &Models) -> vision::Result<()> {
    if !page.blocks.iter().any(seals::is_seal) {
        return Ok(());
    }
    let tables: Vec<BBox> =
        page.blocks.iter().filter(|b| b.kind == Kind::Table).filter_map(|b| page.place(b)).collect();
    for at in 0..page.blocks.len() {
        let block = &page.blocks[at];
        let Some(bbox) = seals::is_seal(block).then(|| page.place(block)).flatten() else { continue };
        let Some(place) = ocr::whole(&bbox, Some((page.image.w, page.image.h))) else { continue };
        let image = seals::isolate(ocr::crop(&page.image, place), &bbox, &tables);
        let content = seals::read(&image, models)?;
        if !content.is_empty() {
            page.blocks[at].content = Content::Plain(content);
        }
    }
    Ok(())
}

/// Puts links and styles into the text of blocks.
fn style(blocks: &mut [Block], text: &PageText) {
    let output = |(at, block): (usize, &mut Block)| {
        // The items of a list say what it holds, and lines belong to them.
        if block.kind == Kind::List && matches!(&block.content, Content::Plain(text) if text.is_empty()) {
            return None;
        }
        let content = std::mem::take(&mut block.content);
        let (Some(kind), Some(bbox)) = (native_kind(block.kind), block.bbox) else {
            block.content = content;
            return None;
        };
        Some((at, Output { angle: block.hints.angle, content, ..Output::new(kind, bbox) }))
    };
    let (places, mut outputs): (Vec<usize>, Vec<Output>) = blocks.iter_mut().enumerate().filter_map(output).unzip();
    text.apply(&mut outputs);
    for (at, output) in places.into_iter().zip(outputs) {
        blocks[at].content = output.content;
    }
}

/// Runs over the pages of a window, several at a time.
pub(crate) fn each<A: Send, B: Send>(
    items: Vec<A>,
    f: impl Fn(A) -> vision::Result<B> + Sync,
) -> vision::Result<Vec<B>> {
    let items: Vec<Mutex<Option<A>>> = items.into_iter().map(|item| Mutex::new(Some(item))).collect();
    spread(items.len(), |at| {
        let item = items[at].lock().unwrap_or_else(PoisonError::into_inner).take();
        f(item.ok_or("an item is taken once")?)
    })
}

/// Draws the pages of a window, finds what is on them, and reads the text of
/// the file if it has some.
pub(crate) fn look(
    document: &Document,
    window: &Range<usize>,
    models: &Models,
    options: &Options,
    is_scan: bool,
) -> Result<Vec<Work>> {
    let data = document.data();
    let look = || window::look(data, window, models, options);
    // Drawing changes the fonts that text is measured with.
    let pages = timed("layout", || if document.is_ordered() { pdfdoc::apart(look) } else { look() })?;
    let mut sources = if is_scan {
        Vec::new()
    } else {
        timed("text", || document.each(window.len(), 1, |document, at| PageSource::read(document, window.start + at)))?
    }
    .into_iter();
    let work = |page| Work { page, source: sources.next(), formulas: Vec::new(), masks: Vec::new() };
    Ok(pages.into_iter().map(work).collect())
}

/// Reads the pages of a window. The text of files that have it is taken from
/// them.
pub fn read(
    document: &Document,
    window: Range<usize>,
    models: &Models,
    options: &Options,
    is_scan: bool,
) -> Result<Vec<Found>> {
    let mut work = look(document, &window, models, options, is_scan)?;
    timed("turning tables", || stand_tables(&mut work.iter_mut().collect::<Vec<_>>(), models, &Page::crop_place))?;
    let mut work = each(work, |mut w| {
        w.page.build_blocks(is_scan);
        if let Some(source) = &w.source {
            recover_tables(&mut w.page, source);
        }
        Ok(w)
    })?;
    timed("formulas", || read_formulas(&mut work, models))?;
    timed("tables", || read_tables(&mut work, models))?;
    work.iter_mut().for_each(fill_formulas);
    read_numbers(&mut work, models)?;
    let steps = Steps {
        is_scan,
        reads_lines: true,
        has_escapes: false,
        has_text: lines::has_text,
        holds_lines: lines::has_text,
        last: &|_, page| read_seals(page, models),
    };
    finish(work, models, &steps)
}

/// How the text gets into the blocks.
pub(crate) struct Steps<'a> {
    pub is_scan: bool,
    /// Whether the lines of scans are read, or only looked for.
    pub reads_lines: bool,
    /// Whether blocks have text of the large model, which escapes dollars.
    pub has_escapes: bool,
    /// In which blocks lines are looked for.
    pub has_text: fn(Kind) -> bool,
    /// Which blocks can have lines.
    pub holds_lines: fn(Kind) -> bool,
    /// What is done with each page at the end.
    pub last: &'a (dyn Fn(usize, &mut Page) -> vision::Result<()> + Sync),
}

/// Puts the lines of the pages into their blocks, and gives these their
/// pictures.
pub(crate) fn finish(mut work: Vec<Work>, models: &Models, steps: &Steps) -> Result<Vec<Found>> {
    let is_scan = steps.is_scan;
    let reads_lines = is_scan && steps.reads_lines;
    work.iter_mut().for_each(|w| window::join_numbers(&mut w.page.blocks));
    let mut strips = timed("finding lines", || {
        spread(work.len(), |at| {
            let how = Area {
                masks: work[at].masks.clone(),
                looks_twice: is_scan,
                only_places: !reads_lines,
                ..Area::default()
            };
            window::find_lines(&work[at].page, models.lines()?, &how, steps.has_text)
        })
    })?;
    let read = if reads_lines {
        timed("reading lines", || ocr::read(models.text()?, std::mem::take(&mut strips)))?
            .into_iter()
            .map(Some)
            .collect()
    } else {
        work.iter().map(|_| None).collect::<Vec<_>>()
    };
    strips.resize_with(work.len(), Vec::new);
    let parts: Vec<_> = work.into_iter().zip(strips).zip(read).collect();
    let mut filled = each(parts, |((mut w, strips), read)| {
        let filled = fill(&mut w, strips, read, steps.holds_lines);
        Ok((w.page, filled))
    })?;
    if !is_scan {
        let lines = filled.iter_mut().flat_map(|(_, f)| &mut f.lines).flat_map(|(_, lines)| lines);
        let pieces = lines.flat_map(|line| &mut line.pieces).collect();
        timed("reading lines", || native_text::read_pending(models.text()?, pieces))?;
    }
    let done = timed("finishing pages", || {
        each(filled.into_iter().enumerate().collect(), |(at, (mut page, Filled { mut lines, text }))| {
            if !is_scan {
                native_text::drop_private(&mut lines);
            }
            let escaped = if steps.has_escapes { high::escaped_dollars(&page.blocks) } else { Vec::new() };
            window::fill(&mut page, lines, reads_lines.then_some(models))?;
            style(&mut page.blocks, &text);
            escaped.into_iter().for_each(|at| high::unescape_dollars(&mut page.blocks[at]));
            (steps.last)(at, &mut page)?;
            visuals::attach(&mut page.blocks, &page.image).ok_or("a picture cannot be cut out")?;
            Ok(Found { blocks: page.blocks, straightened: page.straightened })
        })
    })?;
    Ok(done)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_between_dollars() {
        let parts = |latex: &str| dollar_parts(latex).map(|p| p.join("|"));
        assert_eq!(parts("$ x $").as_deref(), Some("|x|"));
        assert_eq!(parts("for $a=b$").as_deref(), Some("for |a=b|"));
        assert_eq!(parts("$19.99 and $29.99"), None);
        assert_eq!(parts(r"\frac{a}{b}$"), None);
    }

    #[test]
    fn trims_tables() {
        assert_eq!(trim("<html><TABLE a><tr></tr></TABLE></html>"), "<TABLE a><tr></tr></TABLE>");
        assert_eq!(trim(" x "), "x");
    }
}

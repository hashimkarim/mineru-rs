//! The text of a Word file as paragraphs, tables and sections.

use std::collections::HashMap;
use std::rc::Rc;

use blocks::span::Styles;
use pyext::log::Logger;

use super::front::{Front, Part, Text};
use super::lists::{Item, Lists};
use super::looks::{Looks, Memory, RowLook, plc, symbol};
use super::pictures::{Shown, Store};
use super::tables::{self, Table};
use crate::legacy::{Counter, bytes_at, part, u16_at};
use crate::{Result, rich, symbols};

const LOG: Logger = Logger("office");

/// Text that looks the same, or a formula.
#[derive(Clone, PartialEq)]
pub struct Run {
    pub text: String,
    pub styles: Styles,
    pub link: Option<Rc<str>>,
    pub is_formula: bool,
}

impl Run {
    pub fn new(text: String, styles: Styles) -> Self {
        Self { text, styles, link: None, is_formula: false }
    }
}

/// What is shown between the lines of a paragraph.
#[derive(Clone)]
pub enum Visual {
    Picture(Rc<Shown>),
    /// The data of a chart as HTML, and its picture.
    Chart(Rc<str>, Option<Rc<Shown>>),
}

#[derive(Clone, Default)]
pub struct Paragraph {
    pub start: usize,
    pub runs: Vec<Run>,
    pub visuals: Vec<Visual>,
    pub heading: Option<i64>,
    pub is_title: bool,
    /// It is in a table of contents, on this level.
    pub contents: Option<usize>,
    pub is_caption: bool,
    pub is_code: bool,
    pub anchor: Option<Rc<str>>,
    pub item: Option<Item>,
    /// How many tables it is in.
    pub depth: i64,
    pub ends_cell: bool,
    pub ends_row: bool,
    pub row: Option<Rc<RowLook>>,
}

impl Paragraph {
    pub fn is_visible(&self) -> bool {
        !self.runs.is_empty() || !self.visuals.is_empty()
    }

    pub fn is_heading(&self) -> bool {
        self.is_title || self.heading.is_some()
    }
}

pub enum Element {
    Paragraph(Paragraph),
    Picture(Rc<Shown>),
    Table(Table),
}

/// A part of the document, with what is around its text.
#[derive(Default)]
pub struct Section {
    start: usize,
    end: usize,
    pub elements: Vec<Element>,
    pub headers: Vec<Paragraph>,
    pub footers: Vec<Paragraph>,
    pub notes: Vec<Paragraph>,
}

/// What embedded objects show, by the numbers of their storages.
#[derive(Default)]
pub struct Objects {
    pub formulas: HashMap<u32, String>,
    pub charts: HashMap<u32, Rc<str>>,
}

/// A field that is open: its instruction, and then its result.
#[derive(Default)]
struct Field {
    instruction: String,
    is_result: bool,
    /// Its result belongs to the paragraphs as it is.
    is_contents: bool,
    runs: Vec<Run>,
    has_formula: bool,
    chart: Option<Rc<str>>,
    has_shown_chart: bool,
}

fn tokens(instruction: &str) -> Vec<&str> {
    pyext::re!(r#""(?:\\.|[^"\\])*"|\\\S|\S+"#).find_all(pyext::strip(instruction))
}

fn unquoted(token: &str) -> String {
    let inner = token.strip_prefix('"').and_then(|rest| rest.strip_suffix('"'));
    inner.unwrap_or(token).replace("\\\"", "\"").replace("\\\\", "\\")
}

fn keyword(instruction: &str) -> String {
    tokens(instruction).first().map_or(String::new(), |token| token.trim_matches('"').to_uppercase())
}

fn is_chart(instruction: &str) -> bool {
    let tokens: Vec<String> = tokens(instruction).iter().map(|token| unquoted(token).to_lowercase()).collect();
    let is_kind = |kind: &String| kind.starts_with("excel.chart") || kind.starts_with("msgraph.chart");
    tokens.first().is_some_and(|word| word == "embed") && tokens.get(1).is_some_and(is_kind)
}

/// Where a field with a link leads.
fn target(instruction: &str) -> Option<String> {
    let tokens = tokens(instruction);
    if unquoted(tokens.first()?).to_lowercase() != "hyperlink" {
        return None;
    }
    let (mut address, mut place) = (None, String::new());
    let mut rest = &tokens[1..];
    while let [token, tail @ ..] = rest {
        rest = tail;
        if let Some(switch) = token.strip_prefix('\\') {
            let switch = switch.to_lowercase();
            if ["l", "o", "t"].contains(&switch.as_str())
                && let [value, tail @ ..] = tail
                && !value.starts_with('\\')
            {
                rest = tail;
                let value = pyext::strip(&unquoted(value)).to_string();
                if switch == "l" && !value.is_empty() {
                    place = value;
                }
            }
        } else if address.is_none() {
            address = Some(pyext::strip(&unquoted(token)).to_string());
        }
    }
    let mut out = address.unwrap_or_default();
    if !place.is_empty() {
        out += &format!("#{place}");
    }
    let safe = rich::link(&out);
    if safe.is_none() && !out.is_empty() {
        LOG.warning(&format!("a link to {out:?} is left out"));
    }
    safe
}

fn push(runs: &mut Vec<Run>, run: Run) {
    match runs.last_mut() {
        _ if run.text.is_empty() => {}
        Some(last) if last.styles == run.styles && last.link == run.link && last.is_formula == run.is_formula => {
            last.text += &run.text;
        }
        _ => runs.push(run),
    }
}

/// Bookmarks by their places, with their order in the file.
struct Bookmarks(Vec<(u32, (usize, usize), Rc<str>)>);

/// The texts of a table of them.
fn strings(data: &[u8], counter: &Counter) -> Result<Vec<String>> {
    let is_wide = u16_at(data, 0) == Some(0xffff);
    let from = if is_wide { 2 } else { 0 };
    let (Some(count), Some(more)) = (u16_at(data, from), u16_at(data, from + 2)) else { return Ok(Vec::new()) };
    let mut at = from + 4;
    let mut out = Vec::new();
    for _ in 0..count {
        let size = if is_wide { u16_at(data, at) } else { data.get(at).map(|size| u16::from(*size)) };
        let width = if is_wide { 2 } else { 1 };
        at += width;
        let Some(size) = size.filter(|size| *size != 0xffff) else {
            out.push(String::new());
            continue;
        };
        let Some(text) = part(data, at, usize::from(size) * width) else { break };
        out.push(if is_wide { codec::utf16_lossy(text) } else { codec::CodePage::WESTERN.decode_lossy(text) });
        at += text.len() + usize::from(more);
        counter.count()?;
    }
    Ok(out)
}

impl Bookmarks {
    fn read(table: &[u8], front: &Front, counter: &Counter) -> Result<Self> {
        let parts =
            [Part::BookmarkNames, Part::BookmarkStarts, Part::BookmarkEnds].map(|which| front.part(table, which));
        let [Some(names), Some(starts), Some(ends)] = parts else { return Ok(Self(Vec::new())) };
        let names = strings(names, counter)?;
        let (starts, items) = plc(starts, 4, counter)?.unwrap_or_default();
        let ends = plc(ends, 0, counter)?.unwrap_or_default().0;
        let mut out = Vec::new();
        // Bookmarks at one place come together, in the order of the first.
        let mut order = HashMap::new();
        for (i, ((name, item), start)) in names.into_iter().zip(items).zip(starts).enumerate() {
            let end = u16_at(item, 0).map(usize::from).filter(|end| end + 1 < ends.len()).map(|end| ends[end]);
            if name.is_empty() || name.starts_with("_GoBack") || end.is_none_or(|end| end < start) {
                continue;
            }
            out.push((start, (*order.entry(start).or_insert(i), i), Rc::from(name)));
        }
        out.sort_by_key(|(start, ..)| *start);
        Ok(Self(out))
    }

    /// The one that a paragraph is known by.
    fn within(&self, start: usize, end: usize) -> Option<Rc<str>> {
        let from = self.0.partition_point(|(at, ..)| (*at as usize) < start);
        let found = self.0[from..].iter().take_while(|(at, ..)| (*at as usize) < end);
        found.min_by_key(|(_, order, name)| (!name.starts_with("_Toc"), *order)).map(|(.., name)| name.clone())
    }
}

/// Where the notes are.
struct Notes {
    /// The places in the main text that name them, and their numbers.
    marks: Vec<(u32, usize)>,
    /// Those places and the text of each note.
    ranges: Vec<(usize, usize, usize)>,
}

impl Notes {
    fn read(table: &[u8], front: &Front, [marks, texts]: [Part; 2], story: usize, counter: &Counter) -> Result<Self> {
        let mut out = Self { marks: Vec::new(), ranges: Vec::new() };
        let (Some(marks), Some(texts)) = (front.part(table, marks), front.part(table, texts)) else { return Ok(out) };
        let (marks, items) = plc(marks, 2, counter)?.unwrap_or_default();
        let texts = plc(texts, 0, counter)?.unwrap_or_default().0;
        for (i, (mark, ends)) in marks.iter().take(items.len()).zip(texts.windows(2)).enumerate() {
            out.marks.push((*mark, i + 1));
            out.ranges.push((*mark as usize, story + ends[0] as usize, story + ends[1] as usize));
        }
        Ok(out)
    }
}

/// A paragraph that is not finished.
#[derive(Default)]
struct Open {
    start: usize,
    runs: Vec<Run>,
    visuals: Vec<Visual>,
    is_caption: bool,
}

struct Parser<'a> {
    text: Text,
    looks: Looks,
    lists: Lists,
    bookmarks: Bookmarks,
    fonts: Vec<(String, u8)>,
    data: &'a [u8],
    objects: &'a Objects,
    store: Store,
    counter: Counter,
    fields: Vec<Field>,
}

/// The names of the fonts, and their character sets.
fn fonts(data: &[u8], counter: &Counter) -> Result<Vec<(String, u8)>> {
    let mut out = Vec::new();
    let count = u16_at(data, 0).filter(|_| u16_at(data, 2) == Some(0)).unwrap_or(0);
    let mut at = 4;
    for _ in 0..count {
        counter.count()?;
        let size = data.get(at).map(|size| usize::from(*size) + 1);
        let Some(entry) = size.filter(|size| *size >= 42).and_then(|size| part(data, at, size)) else { break };
        let name = codec::utf16_lossy(&entry[40..]);
        out.push((name.split('\0').next().unwrap_or_default().to_string(), entry[4]));
        at += entry.len();
    }
    Ok(out)
}

impl Parser<'_> {
    /// Adds a run to the field that is open, or else to the paragraph.
    fn push(&mut self, open: &mut Open, run: Run) {
        match self.fields.last_mut() {
            Some(field) if !field.is_result => field.instruction += &run.text,
            Some(field) if !field.is_contents => push(&mut field.runs, run),
            _ => push(&mut open.runs, run),
        }
    }

    fn separate_field(&mut self, fc: u32, open: &mut Open) {
        let place = self.looks.changes(fc).picture();
        let Some(field) = self.fields.last_mut() else { return };
        field.is_result = true;
        let keyword = keyword(&field.instruction);
        open.is_caption |= keyword == "SEQ";
        field.is_contents = keyword == "TOC";
        let Some(place) = place else { return };
        if let Some(chart) = self.objects.charts.get(&place).filter(|_| is_chart(&field.instruction)) {
            field.chart = Some(chart.clone());
        }
        if let Some(latex) = self.objects.formulas.get(&place) {
            field.has_formula = true;
            let run = Run { is_formula: true, ..Run::new(latex.clone(), Styles::NONE) };
            self.push(open, run);
        }
    }

    fn end_field(&mut self, open: &mut Open) {
        let Some(field) = self.fields.pop() else { return };
        let keyword = keyword(&field.instruction);
        open.is_caption |= keyword == "SEQ";
        if field.is_contents {
            return;
        }
        if let Some(chart) = field.chart {
            if !field.has_shown_chart {
                open.visuals.push(Visual::Chart(chart, None));
            }
            return;
        }
        let link = if keyword == "HYPERLINK" { target(&field.instruction) } else { None };
        let link: Option<Rc<str>> = link.map(Rc::from);
        for run in field.runs {
            self.push(open, Run { link: link.clone().or(run.link), ..run });
        }
    }

    /// What the character for a picture stands for.
    fn visual(&mut self, fc: u32, open: &mut Open) -> Result<()> {
        if self.fields.last().is_some_and(|field| field.has_formula) {
            return Ok(());
        }
        let place = self.looks.changes(fc).picture();
        let shown = match place {
            Some(place) => self.store.in_text(self.data, place as usize, &self.counter)?,
            None => None,
        };
        let of_chart = self.fields.iter_mut().rev().find_map(|field| Some((field.chart.clone()?, field)));
        match (of_chart, shown) {
            (Some((chart, field)), shown) => {
                field.has_shown_chart = true;
                open.visuals.push(Visual::Chart(chart, shown));
            }
            (None, Some(shown)) => {
                let is_same = |visual: &Visual| matches!(visual, Visual::Picture(own) if Rc::ptr_eq(own, &shown));
                if !open.visuals.iter().any(is_same) {
                    open.visuals.push(Visual::Picture(shown));
                }
            }
            (None, None) => {}
        }
        Ok(())
    }

    /// Finishes a paragraph with the look of its last character.
    fn finish(&mut self, open: Open, i: usize, end: usize, ends_cell: bool) -> Result<Option<Paragraph>> {
        let (style, look) = self.looks.paragraph(self.text.chars[i].fc, self.text.change(i), &self.counter)?;
        let is_on = |value: Option<bool>| value == Some(true);
        let ends_cell = ends_cell || is_on(look.ends_inner_cell);
        let ends_row = is_on(look.ends_row) || is_on(look.ends_inner_row);
        let in_table = is_on(look.in_table) || ends_cell || ends_row;
        let is_in_contents = self.fields.iter().any(|field| field.is_contents);
        let mut out = Paragraph {
            start: open.start,
            runs: open.runs,
            visuals: open.visuals,
            heading: style.heading.or(look.outline.filter(|level| *level > 0)),
            is_title: style.is_title,
            contents: style.contents_level.or(is_in_contents.then_some(0)),
            is_caption: open.is_caption,
            is_code: style.is_code,
            ends_cell,
            ends_row,
            ..Paragraph::default()
        };
        if !out.is_visible() && !in_table {
            return Ok(None);
        }
        out.item = look.list.and_then(|list| self.lists.item(list, look.level.unwrap_or(0)));
        out.anchor = self.bookmarks.within(open.start, end);
        if in_table {
            out.depth = look.depth.filter(|depth| *depth != 0).unwrap_or(1).max(0);
        }
        out.row = look.row;
        Ok(Some(out))
    }

    /// The character as it is shown. `None` if it is not.
    fn shown(&self, i: usize) -> Result<Option<char>> {
        let c = match self.text.chars[i].c {
            '\x0b' => '\n',
            '\x1e' => '-',
            c if c < ' ' && c != '\t' => return Ok(None),
            c => c,
        };
        // Word writes symbols as `(` and keeps what they are in their look.
        if c == '(' && !self.fonts.is_empty() && self.fields.last().is_none_or(|field| field.is_result) {
            let changes = self.looks.changes(self.text.chars[i].fc);
            if let Some((font, code)) = symbol(changes, self.text.change(i), &self.counter)?
                && let Some((name, set)) = self.fonts.get(font)
            {
                return Ok(Some(symbols::decode(name, code, *set != 2).unwrap_or(c)));
            }
        }
        Ok(Some(c))
    }

    fn paragraphs(&mut self, start: usize, end: usize, notes: &HashMap<u32, usize>) -> Result<Vec<Paragraph>> {
        self.fields.clear();
        let mut out = Vec::new();
        let mut open = Open { start, ..Open::default() };
        let mut memory = Memory::default();
        let range = self.text.index_of(start)..self.text.index_of(end);
        for i in range.clone() {
            let char = self.text.chars[i];
            match char.c {
                '\x13' => self.fields.push(Field::default()),
                '\x14' => self.separate_field(char.fc, &mut open),
                '\x15' => self.end_field(&mut open),
                _ if notes.contains_key(&char.cp) => {
                    let mark = format!("[{}]", notes[&char.cp]);
                    self.push(&mut open, Run::new(mark, Styles::SUPERSCRIPT));
                }
                '\r' | '\x07' | '\x0c' | '\x0e' => {
                    let end = char.cp as usize + 1;
                    let done = std::mem::replace(&mut open, Open { start: end, ..Open::default() });
                    out.extend(self.finish(done, i, end, char.c == '\x07')?);
                }
                '\x01' => self.visual(char.fc, &mut open)?,
                _ => {
                    let Some(c) = self.shown(i)? else { continue };
                    let look = self.looks.of(char.fc, self.text.change(i), &mut memory, &self.counter)?;
                    let in_instruction = self.fields.last().is_some_and(|field| !field.is_result);
                    if in_instruction || !look.is_hidden && !look.is_deleted {
                        self.push(&mut open, Run::new(c.into(), look.styles));
                    }
                }
            }
        }
        if !open.runs.is_empty() || !open.visuals.is_empty() {
            out.extend(self.finish(open, range.end - 1, end, false)?);
        }
        Ok(out)
    }

    /// The elements of the main text with their places.
    fn elements(&mut self, paragraphs: Vec<Paragraph>) -> Result<Vec<(usize, Element)>> {
        let mut out = Vec::new();
        let mut rest = paragraphs.into_iter().peekable();
        while let Some(next) = rest.peek() {
            let start = next.start;
            if next.depth > 0 {
                let table = tables::read(&mut rest, 1, 0, &self.counter)?;
                if !table.rows.is_empty() {
                    out.push((start, Element::Table(table)));
                }
            } else {
                out.extend(rest.next().map(|paragraph| (start, Element::Paragraph(paragraph))));
            }
        }
        Ok(out)
    }
}

/// The sections by their places. There is always one.
fn sections(table: &[u8], front: &Front, counter: &Counter) -> Result<Vec<Section>> {
    let end = front.main_end();
    let section = |start, end| Section { start, end, ..Section::default() };
    let found = front.part(table, Part::Sections).map(|data| plc(data, 12, counter)).transpose()?.flatten();
    let places = found.map(|(places, _)| places).unwrap_or_default();
    let is_good = |ends: &[u32]| ends[0] <= ends[1] && ends[0] as usize <= end;
    if places.len() < 2 || !places.windows(2).all(is_good) {
        return Ok(vec![section(0, end)]);
    }
    Ok(places.windows(2).map(|ends| section(ends[0] as usize, end.min(ends[1] as usize))).collect())
}

fn section_at(sections: &[Section], place: usize) -> usize {
    sections.iter().position(|section| (section.start..section.end).contains(&place)).unwrap_or(sections.len() - 1)
}

/// Reads the headers and footers of the sections.
fn margins(parser: &mut Parser, sections: &mut [Section], places: &[u8], story: usize) -> Result<()> {
    if places.len() < 8 || !places.len().is_multiple_of(4) {
        return Ok(());
    }
    parser.counter.add(places.len() / 4)?;
    let places: Vec<usize> = (0..places.len() / 4)
        .filter_map(|i| bytes_at(places, i * 4))
        .map(|place| u32::from_le_bytes(place) as usize)
        .collect();
    let ranges: Vec<&[usize]> = places.windows(2).filter(|ends| ends[0] <= ends[1]).collect();
    // The first six are about notes.
    for (section, own) in sections.iter_mut().zip(ranges.get(6..).unwrap_or_default().as_chunks::<6>().0) {
        for (which, to) in [([0, 1, 4], &mut section.headers), ([2, 3, 5], &mut section.footers)] {
            for i in which {
                to.extend(parser.paragraphs(story + own[i][0], story + own[i][1], &HashMap::new())?);
            }
        }
    }
    // A section without headers has the one before it.
    let mut last: Option<Paragraph> = None;
    for section in sections {
        match section.headers.first() {
            Some(first) => last = Some(first.clone()),
            None => section.headers.extend(last.clone()),
        }
    }
    Ok(())
}

/// Reads the text of a file: `document`, `table` and `data` are its streams.
pub fn read(document: &[u8], table: &[u8], data: &[u8], front: &Front, objects: &Objects) -> Result<Vec<Section>> {
    let counter = Counter::default();
    let text = Text::read(document, table, front, &counter)?;
    let looks = Looks::read(document, table, data, front, &counter)?;
    let lists = Lists::read(table, front, &counter)?;
    let bookmarks = Bookmarks::read(table, front, &counter)?;
    let [footnotes, headers, endnotes] = front.story_starts();
    let notes = [
        Notes::read(table, front, [Part::FootnoteMarks, Part::Footnotes], footnotes, &counter)?,
        Notes::read(table, front, [Part::EndnoteMarks, Part::Endnotes], endnotes, &counter)?,
    ];
    let marks: HashMap<u32, usize> = notes.iter().flat_map(|notes| notes.marks.iter().copied()).collect();
    let fonts = fonts(front.part(table, Part::Fonts).unwrap_or_default(), &counter)?;
    let (store, fields) = (Store::default(), Vec::new());
    let mut parser = Parser { text, looks, lists, bookmarks, fonts, data, objects, store, counter, fields };

    let paragraphs = parser.paragraphs(0, front.main_end(), &marks)?;
    let floating = parser.store.floating(document, table, front, &parser.counter)?;
    let mut elements = parser.elements(paragraphs)?;
    elements.extend(floating.into_iter().map(|(at, shown)| (at, Element::Picture(shown))));
    elements.sort_by_key(|(at, element)| (*at, matches!(element, Element::Picture(_))));
    let mut sections = sections(table, front, &parser.counter)?;
    for (at, element) in elements {
        let i = section_at(&sections, at);
        sections[i].elements.push(element);
    }
    margins(&mut parser, &mut sections, front.part(table, Part::Headers).unwrap_or_default(), headers)?;
    let last = sections.len() - 1;
    for (notes, is_footnote) in notes.iter().zip([true, false]) {
        for (i, (mark, start, end)) in notes.ranges.iter().enumerate() {
            let mut paragraphs = parser.paragraphs(*start, *end, &HashMap::new())?;
            if let Some(first) = paragraphs.first_mut() {
                first.runs.insert(0, Run::new(format!("[{}] ", i + 1), Styles::NONE));
            }
            let section = if is_footnote { section_at(&sections, *mark) } else { last };
            sections[section].notes.extend(paragraphs);
        }
    }
    Ok(sections)
}

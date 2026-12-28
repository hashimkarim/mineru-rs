//! The look of characters and paragraphs: lists of changes, styles, and which
//! part of the file has which.

use std::collections::HashMap;
use std::rc::Rc;

use blocks::span::Styles;
use pyext::log::Logger;

use super::front::{Front, Part};
use crate::Result;
use crate::legacy::{Counter, bytes_at, i32_at, part, u16_at, u32_at};

const LOG: Logger = Logger("office");

/// Places in a text, and one item between each two of them.
type Plc<'a> = (Vec<u32>, Vec<&'a [u8]>);

/// Reads such a table. `None` if it is wrong.
pub fn plc<'a>(data: &'a [u8], size: usize, counter: &Counter) -> Result<Option<Plc<'a>>> {
    let Some(rest) = data.len().checked_sub(4).filter(|rest| rest.is_multiple_of(4 + size)) else { return Ok(None) };
    let count = rest / (4 + size);
    counter.add(count + 1)?;
    let (places, items) = data.split_at((count + 1) * 4);
    let places = places.as_chunks().0.iter().map(|place| u32::from_le_bytes(*place)).collect();
    let items = if size == 0 { Vec::new() } else { items.chunks(size).collect() };
    Ok(Some((places, items)))
}

/// A list of changes to a look, each with a code.
#[derive(Clone, Default)]
pub struct Prms(Rc<[u8]>);

impl From<&[u8]> for Prms {
    fn from(data: &[u8]) -> Self {
        Self(data.into())
    }
}

impl Prms {
    pub fn iter(&self) -> Changes<'_> {
        Changes(&self.0)
    }

    /// The number after the last change with this code.
    fn last(&self, code: u16) -> Option<&[u8]> {
        self.iter().filter(|(own, _)| *own == code).last().map(|(_, data)| data)
    }

    /// Where the picture of a character is.
    pub fn picture(&self) -> Option<u32> {
        u32_at(self.last(0x6a03)?, 0)
    }

    fn style(&self) -> Option<u16> {
        u16_at(self.last(0x4a30)?, 0)
    }
}

pub struct Changes<'a>(&'a [u8]);

impl<'a> Iterator for Changes<'a> {
    type Item = (u16, &'a [u8]);

    fn next(&mut self) -> Option<Self::Item> {
        let code = u16_at(self.0, 0)?;
        let rest = &self.0[2..];
        let size = match code >> 13 {
            0 | 1 => 1,
            2 | 4 | 5 => 2,
            3 => 4,
            7 => 3,
            _ if code == TABLE => usize::from(u16_at(rest, 0).filter(|size| *size > 0)?) + 1,
            _ => usize::from(*rest.first()?) + 1,
        };
        let (found, rest) = rest.split_at_checked(size)?;
        self.0 = rest;
        Some((code, found))
    }
}

/// The change that says how a table looks.
const TABLE: u16 = 0xd608;

/// The look of characters.
#[derive(Clone, Copy, Default, PartialEq)]
pub struct Look {
    pub styles: Styles,
    pub is_hidden: bool,
    pub is_deleted: bool,
}

impl Look {
    fn set(&mut self, style: Styles, is_on: bool) {
        self.styles = if is_on { self.styles.with(style) } else { self.styles.without(style) };
    }

    /// Applies changes. Some of them turn around what `base` has.
    fn apply(mut self, changes: &Prms, base: Self, counter: &Counter) -> Result<Self> {
        for (code, data) in changes.iter() {
            counter.count()?;
            let toggled = |own: bool| match data[0] {
                0 => Some(false),
                1 => Some(true),
                128 => Some(own),
                129 => Some(!own),
                _ => None,
            };
            let style = match code {
                0x0800 => {
                    self.is_deleted = toggled(base.is_deleted).unwrap_or(self.is_deleted);
                    continue;
                }
                0x0802 | 0x083c => {
                    self.is_hidden = toggled(base.is_hidden).unwrap_or(self.is_hidden);
                    continue;
                }
                0x0835 => Styles::BOLD,
                0x0836 => Styles::ITALIC,
                0x0837 => Styles::STRIKETHROUGH,
                0x2a3e => {
                    self.set(Styles::UNDERLINE, !matches!(data[0], 0 | 5));
                    continue;
                }
                0x2a48 => {
                    self.set(Styles::SUPERSCRIPT, data[0] == 1);
                    self.set(Styles::SUBSCRIPT, data[0] == 2);
                    continue;
                }
                0x2a53 => {
                    self.set(Styles::STRIKETHROUGH, data[0] != 0);
                    continue;
                }
                0x2a54 => {
                    self.set(Styles::EMPHASIS, data[0] != 0);
                    continue;
                }
                _ => continue,
            };
            if let Some(is_on) = toggled(base.styles.has(style)) {
                self.set(style, is_on);
            }
        }
        Ok(self)
    }
}

/// How a cell is merged with its neighbours.
#[derive(Clone, Copy, Default)]
pub struct CellLook {
    pub continues_left: bool,
    pub begins_down: bool,
    pub continues_up: bool,
}

/// How a row of a table looks.
#[derive(Clone, Default)]
pub struct RowLook {
    /// The left edge of the first cell, and the right ones of all.
    pub edges: Vec<i16>,
    pub cells: Vec<CellLook>,
    pub is_header: bool,
}

fn row_look(data: &[u8], is_header: bool) -> Option<RowLook> {
    let count = usize::from(*data.get(2)?);
    let edge = |i: usize| bytes_at(data, 3 + i * 2).map(i16::from_le_bytes);
    let edges = (0..=count).map(edge).collect::<Option<Vec<_>>>().filter(|_| count <= 63)?;
    let cell = |i: usize| {
        let flags = u16_at(data, 3 + (count + 1) * 2 + i * 20).unwrap_or(0);
        let down = flags >> 5 & 3;
        CellLook { continues_left: flags & 3 == 1, begins_down: down == 3, continues_up: down == 1 }
    };
    Some(RowLook { edges, cells: (0..count).map(cell).collect(), is_header })
}

/// What a paragraph sets.
#[derive(Clone, Default)]
pub struct ParagraphLook {
    pub in_table: Option<bool>,
    pub ends_row: Option<bool>,
    /// From 1, or -1 for plain text.
    pub outline: Option<i64>,
    pub list: Option<u16>,
    pub level: Option<u8>,
    pub depth: Option<i64>,
    pub ends_inner_cell: Option<bool>,
    pub ends_inner_row: Option<bool>,
    pub row: Option<Rc<RowLook>>,
}

impl ParagraphLook {
    /// The same with what `over` sets.
    pub fn with(&self, over: &Self) -> Self {
        Self {
            in_table: over.in_table.or(self.in_table),
            ends_row: over.ends_row.or(self.ends_row),
            outline: over.outline.or(self.outline),
            list: over.list.or(self.list),
            level: over.level.or(self.level),
            depth: over.depth.or(self.depth),
            ends_inner_cell: over.ends_inner_cell.or(self.ends_inner_cell),
            ends_inner_row: over.ends_inner_row.or(self.ends_inner_row),
            row: over.row.clone().or(self.row.clone()),
        }
    }

    /// Applies changes. Long ones are in the stream `Data`.
    pub fn apply(mut self, changes: Changes, data: &[u8], counter: &Counter) -> Result<Self> {
        for (code, value) in changes {
            counter.count()?;
            let is_on = Some(value[0] != 0);
            match code {
                0x2416 => self.in_table = is_on,
                0x2417 => self.ends_row = is_on,
                0x6646 => {
                    let at = u32_at(value, 0).unwrap_or(0) as usize;
                    if let Some(found) = u16_at(data, at).and_then(|size| part(data, at + 2, size.into())) {
                        self = self.apply(Changes(found), &[], counter)?;
                    }
                }
                0x2640 => self.outline = Some(if value[0] < 9 { i64::from(value[0]) + 1 } else { -1 }),
                0x260a => self.level = Some(value[0]),
                0x460b => self.list = u16_at(value, 0),
                0x6649 => self.depth = u32_at(value, 0).map(i64::from),
                0x664a => {
                    let more = i64::from(i32_at(value, 0).unwrap_or(0));
                    self.depth = Some((self.depth.unwrap_or(0) + more).max(0));
                }
                0x244b => self.ends_inner_cell = is_on,
                0x244c => self.ends_inner_row = is_on,
                TABLE => {
                    let is_header = self.row.as_ref().is_some_and(|row| row.is_header);
                    self.row = row_look(value, is_header).map(Rc::new).or(self.row);
                }
                0x3404 => Rc::make_mut(self.row.get_or_insert_default()).is_header = value[0] != 0,
                0xd62b if value.len() >= 3 => {
                    if let Some(row) = &mut self.row
                        && let Some(cell) = Rc::make_mut(row).cells.get_mut(usize::from(value[1]))
                    {
                        (cell.continues_up, cell.begins_down) = (value[2] == 1, value[2] == 3);
                    }
                }
                _ => {}
            }
        }
        Ok(self)
    }
}

/// A style with all that it takes from others.
#[derive(Clone, Default)]
pub struct Style {
    look: Look,
    pub paragraph: ParagraphLook,
    pub heading: Option<i64>,
    pub is_title: bool,
    /// The level of an entry in a table of contents.
    pub contents_level: Option<usize>,
    pub is_code: bool,
}

/// A style as it is in the file.
struct RawStyle<'a> {
    id: u16,
    name: String,
    base: u16,
    paragraph: &'a [u8],
    characters: &'a [u8],
}

impl<'a> RawStyle<'a> {
    fn read(data: &'a [u8], base_size: usize) -> Option<Self> {
        let base_size = base_size.max(10);
        let [id, second, third] = [0, 2, 4].map(|at| u16_at(data, at).unwrap_or(0));
        let count = usize::from(u16_at(data, base_size)?);
        let name = codec::utf16_lossy(part(data, base_size + 2, count * 2)?);
        let mut at = base_size + 4 + count * 2;
        let mut parts: Vec<&[u8]> = Vec::new();
        for _ in 0..third & 15 {
            at += at % 2;
            let Some(found) = u16_at(data, at).and_then(|size| part(data, at + 2, size.into())) else { break };
            parts.push(found);
            at += 2 + found.len();
        }
        let part = |i: usize| parts.get(i).copied().unwrap_or_default();
        let (paragraph, characters) = match second & 15 {
            1 => (part(0).get(2..).unwrap_or_default(), part(1)),
            2 => (&[][..], part(0)),
            _ => (&[][..], &[][..]),
        };
        Some(Self { id: id & 4095, name, base: second >> 4, paragraph, characters })
    }

    /// The style on top of its base.
    fn on(&self, base: &Style, counter: &Counter) -> Result<Style> {
        let name = pyext::re!(r"\s+").sub(" ", pyext::strip(&self.name)).to_lowercase();
        let level = |found: Option<pyext::re::Captures>| -> Option<i64> { found?.get(1)?.as_str().parse().ok() };
        let heading = match self.id {
            1..=9 => Some(self.id.into()),
            _ => level(pyext::re!(r"^(?:heading|标题)\s*([1-9])$").captures(&name)),
        };
        let contents = level(pyext::re!(r"^(?:toc|目录)\s*([1-9])$").captures(&name));
        let is_title = ["title", "标题", "文档标题"].contains(&name.as_str()) || self.id == 15;
        let is_code = ["code", "preformatted", "代码"].iter().any(|word| name.contains(word));
        Ok(Style {
            look: base.look.apply(&self.characters.into(), base.look, counter)?,
            paragraph: base.paragraph.clone().apply(Changes(self.paragraph), &[], counter)?,
            heading: heading.or(base.heading),
            is_title: is_title || base.is_title,
            contents_level: contents.map(|level| level as usize - 1).or(base.contents_level),
            is_code: is_code || base.is_code,
        })
    }
}

/// The styles of a file by their numbers.
#[derive(Default)]
pub struct Stylesheet {
    styles: HashMap<u16, Style>,
    none: Style,
}

impl Stylesheet {
    pub fn read(data: &[u8], counter: &Counter) -> Result<Self> {
        let mut out = Self::default();
        let [Some(header), Some(count), Some(base_size)] = [0, 2, 4].map(|at| u16_at(data, at)) else {
            return Ok(out);
        };
        if data.len() < 8 {
            return Ok(out);
        }
        let mut raw = HashMap::new();
        let mut at = 2 + usize::from(header);
        for id in 0..count {
            let Some(size) = u16_at(data, at) else { break };
            at += 2;
            if size == 0 {
                continue;
            }
            let Some(found) = part(data, at, size.into()) else { break };
            at += found.len();
            counter.count()?;
            raw.extend(RawStyle::read(found, base_size.into()).map(|style| (id, style)));
        }
        let mut ids: Vec<u16> = raw.keys().copied().collect();
        ids.sort_unstable();
        for id in ids {
            // The style, its base, the base of that and so on.
            let mut chain: Vec<u16> = Vec::new();
            let mut next = Some(id);
            let mut base = Style::default();
            while let Some(id) = next {
                if let Some(known) = out.styles.get(&id) {
                    base = known.clone();
                    break;
                }
                if chain.contains(&id) {
                    LOG.warning("styles are based on each other");
                    break;
                }
                let Some(style) = raw.get(&id) else { break };
                chain.push(id);
                next = Some(style.base).filter(|base| *base != 0xfff && *base != id);
            }
            for id in chain.iter().rev() {
                base = raw[id].on(&base, counter)?;
                out.styles.insert(*id, base.clone());
            }
        }
        Ok(out)
    }

    pub fn get(&self, id: u16) -> &Style {
        self.styles.get(&id).unwrap_or(&self.none)
    }
}

/// A part of the file with one look.
struct Run<T> {
    start: u32,
    end: u32,
    look: T,
}

/// Runs in the order of their starts.
struct Runs<T>(Vec<Run<T>>);

impl<T> Runs<T> {
    fn new(mut runs: Vec<Run<T>>) -> Self {
        runs.sort_by_key(|run| run.start);
        Self(runs)
    }

    /// The number of the run with this place.
    fn find(&self, fc: u32) -> Option<usize> {
        let i = self.0.partition_point(|run| run.start <= fc).checked_sub(1)?;
        (fc < self.0[i].end).then_some(i)
    }
}

/// The look of each part of the file.
pub struct Looks {
    characters: Runs<Prms>,
    paragraphs: Runs<(u16, ParagraphLook)>,
    styles: Stylesheet,
    none: Prms,
}

/// What the look of a character depends on, the look, and how many changes led
/// to it.
type Known = ([Option<usize>; 2], *const Prms, Look, usize);

/// Remembers the last look, which mostly holds for the next character too.
#[derive(Default)]
pub struct Memory(Option<Known>);

/// The pages with runs, each of 512 bytes.
fn pages<'a>(document: &'a [u8], places: Option<&'a [u8]>) -> impl Iterator<Item = &'a [u8; 512]> {
    let places = places.filter(|places| places.len() >= 8 && places.len() % 8 == 4).unwrap_or_default();
    let numbers = places.len().saturating_sub(4) / 8;
    let page = move |i: usize| {
        let number = u32_at(places, (numbers + 1 + i) * 4)? & 0x3f_ffff;
        let page = bytes_page(document, number as usize * 512);
        if page.is_none() {
            LOG.warning("a page with looks is cut");
        }
        page
    };
    (0..numbers).filter_map(page)
}

fn bytes_page(document: &[u8], at: usize) -> Option<&[u8; 512]> {
    document.get(at..)?.first_chunk()
}

/// The runs of a page: their starts, their ends, and where their looks are.
fn runs_of(page: &[u8; 512], size: usize) -> impl Iterator<Item = (u32, u32, usize)> {
    let count = usize::from(page[511]);
    let count = if (count + 1) * 4 + count * size > 511 { 0 } else { count };
    let run = move |i: usize| {
        let (start, end) = (u32_at(page, i * 4)?, u32_at(page, i * 4 + 4)?);
        (start < end).then(|| (start, end, usize::from(page[(count + 1) * 4 + i * size]) * 2))
    };
    (0..count).filter_map(run)
}

impl Looks {
    pub fn read(document: &[u8], table: &[u8], data: &[u8], front: &Front, counter: &Counter) -> Result<Self> {
        let mut characters = Vec::new();
        for page in pages(document, front.part(table, Part::CharacterRuns)) {
            for (start, end, at) in runs_of(page, 1) {
                counter.count()?;
                let size = usize::from(page[at.min(511)]);
                let found = if at == 0 || at >= 511 { &[] } else { &page[at + 1..(at + 1 + size).min(512)] };
                characters.push(Run { start, end, look: found.into() });
            }
        }
        let mut paragraphs = Vec::new();
        for page in pages(document, front.part(table, Part::ParagraphRuns)) {
            for (start, end, at) in runs_of(page, 13) {
                counter.count()?;
                let mut look = (0, ParagraphLook::default());
                if at > 0 && at < 511 {
                    let (from, size) = match usize::from(page[at]) {
                        0 if at + 1 < 511 => (at + 2, usize::from(page[at + 1]) * 2),
                        0 => (511, 0),
                        size => (at + 1, size * 2 - 1),
                    };
                    let found = page.get(from..(from + size).min(511)).unwrap_or_default();
                    if let Some(style) = u16_at(found, 0) {
                        look = (style, look.1.apply(Changes(&found[2..]), data, counter)?);
                    }
                }
                paragraphs.push(Run { start, end, look });
            }
        }
        let styles = Stylesheet::read(front.part(table, Part::Styles).unwrap_or_default(), counter)?;
        Ok(Self { characters: Runs::new(characters), paragraphs: Runs::new(paragraphs), styles, none: Prms::default() })
    }

    /// The changes to the characters at a place.
    pub fn changes(&self, fc: u32) -> &Prms {
        self.characters.find(fc).map_or(&self.none, |i| &self.characters.0[i].look)
    }

    /// The look of a character; `more` are the changes of its piece.
    pub fn of(&self, fc: u32, more: &Prms, memory: &mut Memory, counter: &Counter) -> Result<Look> {
        let runs = [self.characters.find(fc), self.paragraphs.find(fc)];
        if let Memory(Some((known, piece, look, count))) = memory
            && *known == runs
            && std::ptr::eq(*piece, more)
        {
            counter.add(*count)?;
            return Ok(*look);
        }
        let changes = self.changes(fc);
        let style = changes.style().or(runs[1].map(|i| self.paragraphs.0[i].look.0)).unwrap_or(0);
        let base = self.styles.get(style).look;
        let look = base.apply(changes, base, counter)?.apply(more, base, counter)?;
        memory.0 = Some((runs, more, look, changes.iter().count() + more.iter().count()));
        Ok(look)
    }

    /// The style of a paragraph, and what it sets itself.
    pub fn paragraph(&self, fc: u32, more: &Prms, counter: &Counter) -> Result<(&Style, ParagraphLook)> {
        let run = self.paragraphs.find(fc).map(|i| &self.paragraphs.0[i].look);
        let style = self.styles.get(run.map_or(0, |(style, _)| *style));
        let look = run.map_or_else(|| style.paragraph.clone(), |(_, own)| style.paragraph.with(own));
        Ok((style, look.apply(more.iter(), &[], counter)?))
    }
}

/// The font and the code of a symbol, if the character is one.
pub fn symbol(changes: &Prms, more: &Prms, counter: &Counter) -> Result<Option<(usize, u32)>> {
    let mut found = None;
    let mut is_special = false;
    for (code, data) in changes.iter().chain(more.iter()) {
        counter.count()?;
        match code {
            0x6a09 => {
                found = u16_at(data, 0).map(usize::from).zip(u16_at(data, 2).map(u32::from));
                is_special = true;
            }
            0x0855 if data[0] < 2 => is_special = data[0] == 1,
            _ => {}
        }
    }
    Ok(found.filter(|_| is_special))
}

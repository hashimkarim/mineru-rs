//! Workbooks of Excel 5 to 2003, record by record.

use std::collections::{BTreeMap, HashMap, HashSet};

use blocks::block::Picture;
use equations::picture::Pictures;
use pyext::log::Logger;

use super::records::{Decoded, END, Encoding, Reader, Record, START, box_text, continued, counted, record, records};
use super::{RichText, Style, charts, formats};
use crate::grid::Place;
use crate::legacy::art::{self, Blip, Budget, Shape};
use crate::legacy::{Counter, clean, f64_at, part, u16_at, u32_at};
use crate::sheet::dates::Epoch;
use crate::{Result, rich, wrong};

const LOG: Logger = Logger("office");

const LAST_COLUMN: u16 = 255;

/// The kinds of substreams.
const GLOBALS: u16 = 5;
const WORKSHEET: u16 = 16;
const CHART: u16 = 32;

pub struct Cell {
    pub text: RichText,
    pub link: Option<String>,
}

pub struct Chart {
    pub at: Place,
    /// The rows and columns that it shows, if they are in its own sheet.
    pub source: Option<[Vec<i64>; 2]>,
    pub preview: Option<Picture>,
}

#[derive(Default)]
pub struct Sheet {
    pub name: String,
    pub is_visible: bool,
    pub order: i64,
    pub cells: BTreeMap<Place, Cell>,
    /// First and last rows, first and last columns.
    pub merged: Vec<[i64; 4]>,
    pub pictures: Vec<(Place, Picture)>,
    /// LaTeX.
    pub formulas: Vec<(Place, String)>,
    pub charts: Vec<Chart>,
}

/// A sheet that is only a chart.
pub struct ChartSheet {
    pub is_visible: bool,
    pub name: String,
    pub order: i64,
    /// The sheet with its data, and the rows and columns there.
    pub source: Option<(String, Vec<i64>, Vec<i64>)>,
}

pub struct Workbook {
    pub sheets: Vec<Sheet>,
    pub charts: Vec<ChartSheet>,
    pub active: Option<u16>,
}

/// A sheet as the front of the workbook names it.
struct Entry {
    name: String,
    at: usize,
    is_visible: bool,
    kind: u8,
}

/// The front of a workbook.
struct Globals {
    is_unicode: bool,
    epoch: Epoch,
    encoding: Encoding,
    sheets: Vec<Entry>,
    strings: Vec<Decoded>,
    fonts: Vec<Style>,
    /// The number formats of cells by the numbers of their styles.
    formats: Vec<Option<String>>,
    pictures: HashMap<u32, Blip>,
    /// The sheets that references to other sheets lead to.
    others: Vec<Option<usize>>,
    active: Option<u16>,
}

impl Globals {
    fn read(&self, reader: &mut Reader, is_short: bool) -> Option<Decoded> {
        if self.is_unicode { reader.unicode(is_short, false) } else { reader.bytes(is_short, self.encoding) }
    }

    fn format(&self, style: u16) -> Option<&str> {
        self.formats.get(usize::from(style))?.as_deref()
    }

    fn number(&self, value: f64, style: u16) -> Result<RichText> {
        formats::number(value, self.format(style), self.epoch).map(RichText::from)
    }

    fn text(&self, text: &Decoded, style: u16) -> RichText {
        let shown = formats::text(&text.text, self.format(style));
        if shown == text.text { text.rich(&self.fonts) } else { shown.into() }
    }
}

fn font(data: &[u8]) -> Style {
    let number = |at| u16_at(data, at).filter(|_| data.len() >= 11).unwrap_or(0);
    Style {
        is_bold: number(6) >= 700,
        is_italic: number(2) & 2 != 0,
        is_struck: number(2) & 8 != 0,
        is_underlined: data.get(10).is_some_and(|line| *line != 0),
        script: match number(8) {
            1 => Some("sup"),
            2 => Some("sub"),
            _ => None,
        },
    }
}

fn entry(data: &[u8], globals: &Globals) -> Option<Entry> {
    let at = u32_at(data, 0).filter(|_| data.len() >= 8)? as usize;
    let name = globals.read(&mut Reader::new(&[&data[6..]]), true)?.text;
    let name = if name.is_empty() { "Sheet".into() } else { name };
    Some(Entry { name, at, is_visible: data[4] & 3 == 0, kind: data[5] })
}

fn strings(parts: &[&[u8]]) -> Vec<Decoded> {
    let mut reader = Reader::new(parts);
    let (Some(_), Some(count)) = (reader.u32(), reader.u32()) else { return Vec::new() };
    let mut out = Vec::new();
    while out.len() < count as usize {
        let Some(text) = reader.unicode(false, true) else {
            LOG.warning(&format!("the strings of the workbook end after {}", out.len()));
            break;
        };
        out.push(text);
    }
    out
}

/// The sheets that a table of references names; `own` says which books are
/// this one.
fn references(data: &[u8], own: &[bool]) -> Vec<Option<usize>> {
    let count = u16_at(data, 0).unwrap_or(0).into();
    let entries = data.get(2..).unwrap_or_default().as_chunks::<6>().0.iter().take(count);
    let sheet = |entry: &[u8; 6]| {
        let [book, first, last] = [0, 2, 4].map(|at| u16_at(entry, at).unwrap_or(0));
        let is_own = own.get(usize::from(book)).copied().unwrap_or(false);
        (is_own && first == last && first < 0xfffe).then_some(first.into())
    };
    entries.map(sheet).collect()
}

fn globals(data: &[u8], counter: &Counter, pictures: &mut Pictures) -> Result<Globals> {
    let Some(first) = counted(data, 0, counter)?.filter(|record| record.kind == START) else {
        return wrong("the workbook has no beginning");
    };
    if !matches!(u16_at(first.data, 2), Some(GLOBALS) | None) {
        return wrong("the workbook has no front");
    }
    let is_unicode = match u16_at(first.data, 0) {
        Some(1280) => false,
        Some(1536) => true,
        version => return wrong(format!("the version {version:?} of the workbook is not known")),
    };
    let mut out = Globals {
        is_unicode,
        epoch: Epoch::Windows,
        encoding: Encoding::new(1252),
        sheets: Vec::new(),
        strings: Vec::new(),
        fonts: Vec::new(),
        formats: Vec::new(),
        pictures: HashMap::new(),
        others: Vec::new(),
        active: None,
    };
    let mut formats_by_id = HashMap::new();
    let mut styles = Vec::new();
    let mut drawing = Vec::new();
    let (mut own_books, mut tables) = (Vec::new(), Vec::new());
    let (mut at, mut depth) = (first.next, 1);
    while let Some(record) = counted(data, at, counter)? {
        at = record.next;
        let content = record.data;
        match record.kind {
            START => depth += 1,
            END => {
                depth -= 1;
                if depth == 0 {
                    break;
                }
            }
            _ if depth != 1 => {}
            0x2f => return wrong("the workbook has a password"),
            0x42 => {
                let page = u16_at(content, 0).filter(|page| *page != 0);
                out.encoding = Encoding::new(page.unwrap_or(1252));
            }
            0x22 => out.epoch = if u16_at(content, 0) == Some(1) { Epoch::Mac } else { Epoch::Windows },
            0x31 => out.fonts.push(font(content)),
            0x85 => {
                let entry = entry(content, &out).filter(|entry| entry.kind != 6);
                out.sheets.extend(entry);
            }
            0x41e => {
                if let Some(id) = u16_at(content, 0)
                    && let Some(format) = out.read(&mut Reader::new(&[&content[2..]]), !is_unicode)
                {
                    formats_by_id.insert(id, format.text);
                }
            }
            0xe0 => styles.push(u16_at(content, 2).unwrap_or(0)),
            0xfc if is_unicode => {
                let parts;
                (parts, at) = continued(data, &record, counter)?;
                out.strings = strings(&parts);
            }
            0xeb => {
                let parts;
                (parts, at) = continued(data, &record, counter)?;
                drawing.extend(parts);
            }
            0x1ae => own_books.push(u16_at(content, 2) == Some(1025)),
            0x17 => tables.push(content),
            0x3d if content.len() >= 12 => out.active = u16_at(content, 10),
            _ => {}
        }
    }
    let format = |id: &u16| {
        let own = formats_by_id.get(id).filter(|format| !format.is_empty());
        own.cloned().or_else(|| formats::builtin(*id).map(String::from))
    };
    out.formats = styles.iter().map(format).collect();
    out.others = tables.iter().flat_map(|table| references(table, &own_books)).collect();
    if !drawing.is_empty() {
        out.pictures = art::store(&drawing.concat(), None, counter, &mut Budget::default(), Some(pictures))?;
    }
    Ok(out)
}

/// The place of a cell, and the number of its style.
fn cell_at(data: &[u8]) -> Option<(Place, u16)> {
    let [row, column, style] = [0, 2, 4].map(|at| u16_at(data, at));
    let column = column.filter(|column| *column <= LAST_COLUMN)?;
    Some(((row?.into(), column.into()), style?))
}

fn error_name(code: u8) -> Option<&'static str> {
    Some(match code {
        0 => "#NULL!",
        7 => "#DIV/0!",
        15 => "#VALUE!",
        23 => "#REF!",
        29 => "#NAME?",
        36 => "#NUM!",
        42 => "#N/A",
        43 => "#GETTING_DATA",
        _ => return None,
    })
}

fn bool_name(value: u8) -> &'static str {
    if value == 0 { "FALSE" } else { "TRUE" }
}

/// A number that Excel packed in four bytes.
fn packed_number(value: u32) -> f64 {
    let number = match value & 2 {
        0 => f64::from_bits(u64::from(value & !3) << 32),
        _ => f64::from(value as i32 >> 2),
    };
    if value & 1 == 0 { number } else { number / 100.0 }
}

/// The text of a cell that has it in its own record.
fn label(parts: &[&[u8]], globals: &Globals, is_rich: bool) -> Option<Decoded> {
    let mut parts = parts.to_vec();
    parts[0] = parts[0].get(6..)?;
    let mut reader = Reader::new(&parts);
    let mut out = globals.read(&mut reader, false)?;
    if is_rich && let Some(count) = reader.u16() {
        out.fonts = reader.fonts(count);
    }
    Some(out)
}

#[derive(Clone, Copy, PartialEq)]
enum ObjectKind {
    Chart,
    TextBox,
    Picture,
    CheckBox,
    Other,
}

/// Something over the cells of a sheet.
struct Object {
    kind: ObjectKind,
    is_checked: Option<bool>,
    /// The storage in the file with what is embedded, in small letters.
    storage: Option<String>,
    text: Option<RichText>,
    shape: Option<Shape>,
}

/// The storage of an embedded object, by the formula of its picture.
fn storage(data: &[u8], flags: u16) -> Option<String> {
    let size = usize::from(u16_at(data, 0).filter(|_| flags & 0xb2 == 0 && data.len() >= 10)?);
    let formula = part(data, 2, size).filter(|_| size.is_multiple_of(2))?;
    let is_table = |at| formula.len() >= 7 && formula[at] == 2;
    let is_known = u16_at(formula, 0)? & 0x7fff == 5 && ((is_table(6) && formula.len() >= 11) || is_table(2));
    let place = u32_at(data, 2 + size).filter(|_| is_known)?;
    Some(format!("mbd{place:08x}"))
}

fn object(data: &[u8]) -> Option<Object> {
    let mut kind = None;
    let (mut is_checked, mut flags, mut formula) = (None, None, None);
    let mut at = 0;
    while let (Some(id), Some(size)) = (u16_at(data, at), u16_at(data, at + 2)) {
        let Some(body) = part(data, at + 4, size.into()) else { break };
        at += 4 + body.len();
        let value = u16_at(body, 0);
        match id {
            0 => break,
            21 if body.len() >= 4 => kind = value,
            18 => is_checked = value.map_or(is_checked, |state| (state < 2).then_some(state == 1)),
            8 => flags = value.or(flags),
            9 => formula = Some(body),
            _ => {}
        }
    }
    let kind = match kind? {
        5 => ObjectKind::Chart,
        6 => ObjectKind::TextBox,
        8 => ObjectKind::Picture,
        11 => ObjectKind::CheckBox,
        _ => ObjectKind::Other,
    };
    let storage = formula.zip(flags).and_then(|(formula, flags)| storage(formula, flags));
    Some(Object { kind, is_checked, storage, text: None, shape: None })
}

/// Reads parts of a link one after the other. What is cut has no text, and
/// nothing after it.
struct LinkReader<'a> {
    data: &'a [u8],
}

impl<'a> LinkReader<'a> {
    fn take(&mut self, size: usize) -> Option<&'a [u8]> {
        let found = self.data.split_at_checked(size);
        self.data = found.map_or(&[], |(_, rest)| rest);
        found.map(|(found, _)| found)
    }

    fn size(&mut self) -> Option<usize> {
        self.take(4).and_then(|size| u32_at(size, 0)).map(|size| size as usize)
    }

    fn text(&mut self) -> Option<String> {
        let size = self.size()?.saturating_mul(2);
        Some(clean(&codec::utf16_lossy(self.take(size)?)))
    }

    fn address(&mut self) -> Option<String> {
        let size = self.size()?;
        let data = self.take(size)?;
        let text = codec::utf16_lossy(&data[..data.len() / 2 * 2]);
        Some(clean(text.split('\0').next().unwrap_or_default()))
    }

    fn skip_file(&mut self) {
        let size = self.take(6).and_then(|header| u32_at(header, 2));
        self.take(size.map_or(usize::MAX, |size| size as usize));
    }
}

/// The target of a link, if it is safe to keep.
fn link(data: &[u8]) -> Option<String> {
    if u32_at(data, 24)? != 2 {
        return None;
    }
    let flags = u32_at(data, 28)?;
    let mut rest = LinkReader { data: &data[32..] };
    for flag in [16, 128] {
        if flags & flag != 0 {
            rest.text();
        }
    }
    let mut target = None;
    let mut is_file = false;
    if flags & 1 != 0 {
        if flags & 256 != 0 {
            target = rest.text();
        } else if rest.data.len() >= 16 {
            match rest.take(16)? {
                b"\xe0\xc9\xea\x79\xf9\xba\xce\x11\x8c\x82\x00\xaa\x00\x4b\xa9\x0b" => target = rest.address(),
                b"\x03\x03\0\0\0\0\0\0\xc0\0\0\0\0\0\0\x46" => {
                    rest.skip_file();
                    is_file = true;
                }
                _ => {}
            }
        }
    }
    let place = if flags & 8 != 0 { rest.text() } else { None };
    if let Some(place) = place.filter(|place| !place.is_empty()) {
        target = Some(format!("{}#{place}", target.unwrap_or_default()));
    }
    if is_file {
        LOG.warning("a link to a file on this computer is left out");
        return None;
    }
    rich::link(&target?)
}

struct Parser<'a> {
    data: &'a [u8],
    globals: Globals,
    counter: Counter,
    pictures: Pictures,
    /// The formulas in embedded objects by their storages.
    natives: &'a HashMap<String, String>,
    /// The pictures that were read, by their numbers.
    made: HashMap<u32, Option<Picture>>,
}

/// What is left to be put together at the end of a sheet.
#[derive(Default)]
struct Parts<'a> {
    objects: Vec<Object>,
    drawing: Vec<&'a [u8]>,
    /// The records of each chart.
    charts: Vec<Vec<Record<'a>>>,
    /// Links and their areas.
    links: Vec<([u16; 4], String)>,
}

impl Sheet {
    fn put(&mut self, at: Place, text: impl Into<RichText>) {
        let text = text.into();
        if !text.text.is_empty() {
            self.cells.insert(at, Cell { text, link: None });
        }
    }

    /// Adds a line to a cell.
    fn add(&mut self, at: Place, text: RichText) {
        match self.cells.get_mut(&at) {
            _ if text.text.is_empty() => {}
            None => self.put(at, text),
            Some(cell) => {
                let shift = pyext::len(&cell.text.text) + 1;
                cell.text.text += "\n";
                cell.text.text += &text.text;
                cell.text.runs.extend(text.runs.iter().map(|(from, to, style)| (from + shift, to + shift, *style)));
            }
        }
    }

    fn merge(&mut self, data: &[u8]) {
        let count = u16_at(data, 0).unwrap_or(0).into();
        for area in data.get(2..).unwrap_or_default().as_chunks::<8>().0.iter().take(count) {
            let [a, b, c, d] = [0, 2, 4, 6].map(|at| u16_at(area, at).unwrap_or(0));
            let (left, right) = (c.min(d), c.max(d));
            if left <= LAST_COLUMN && (a != b || left != right) {
                self.merged.push([a.min(b), a.max(b), left, right.min(LAST_COLUMN)].map(i64::from));
            }
        }
    }

    fn set_links(&mut self, links: Vec<([u16; 4], String)>) {
        for ([top, bottom, left, right], target) in links {
            let [top, bottom, left, right] = [top, bottom, left, right].map(i64::from);
            for ((_, column), cell) in self.cells.range_mut((top, left)..=(bottom, right)) {
                if (left..=right).contains(column) {
                    cell.link = Some(target.clone());
                }
            }
        }
    }
}

impl<'a> Parser<'a> {
    fn start_of(&self, at: usize, kind: u16) -> Option<Record<'a>> {
        record(self.data, at).filter(|record| record.kind == START && u16_at(record.data, 2) == Some(kind))
    }

    fn picture(&mut self, number: u32) -> Result<Option<Picture>> {
        if let Some(made) = self.made.get(&number) {
            return Ok(made.clone());
        }
        let made = match self.globals.pictures.get(&number) {
            Some(blip) => blip.picture(Some(&mut self.pictures))?,
            None => None,
        };
        self.made.insert(number, made.clone());
        Ok(made)
    }

    fn sheet(&mut self, entry: &Entry, at: usize, order: usize) -> Result<Sheet> {
        let mut sheet =
            Sheet { name: entry.name.clone(), is_visible: entry.is_visible, order: order as i64, ..Sheet::default() };
        let mut parts = Parts::default();
        let (mut depth, mut chart) = (1, None::<Vec<Record>>);
        // The cell with a formula whose text comes in the next record.
        let mut waiting = None;
        let first = counted(self.data, at, &self.counter)?;
        let mut at = first.map_or(self.data.len(), |first| first.next);
        while let Some(record) = counted(self.data, at, &self.counter)? {
            at = record.next;
            match (record.kind, &mut chart) {
                (kind, Some(records)) => {
                    records.push(record);
                    depth += i32::from(kind == START) - i32::from(kind == END);
                    if depth == 1 {
                        parts.charts.extend(chart.take());
                    }
                }
                (START, None) => {
                    depth += 1;
                    if depth == 2 && u16_at(record.data, 2) == Some(CHART) {
                        chart = Some(vec![record]);
                    }
                }
                (END, None) => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                _ if depth != 1 => {}
                // Records that others may continue.
                (0x204 | 0xd6 | 0x207 | 0xec | 0x1b6, None) => {
                    let (all, next) = continued(self.data, &record, &self.counter)?;
                    at = next;
                    self.long_record(&record, &all, &mut sheet, &mut parts, &mut waiting);
                }
                _ => self.record(&record, &mut sheet, &mut parts, &mut waiting)?,
            }
        }
        sheet.set_links(std::mem::take(&mut parts.links));
        self.bind(&mut sheet, parts, order)?;
        Ok(sheet)
    }

    fn long_record(
        &self,
        record: &Record,
        all: &[&'a [u8]],
        sheet: &mut Sheet,
        parts: &mut Parts<'a>,
        waiting: &mut Option<(Place, u16)>,
    ) {
        match record.kind {
            0xec => parts.drawing.extend(all),
            0x1b6 => {
                if let Some(object) = parts.objects.last_mut() {
                    object.text = box_text(all, &self.globals.fonts);
                }
            }
            0x207 => {
                let text = self.globals.read(&mut Reader::new(all), false);
                if let (Some((at, style)), Some(mut text)) = (waiting.take(), text) {
                    let formula = pyext::lstrip(&text.text).to_uppercase();
                    if formula.starts_with("=DISPIMG(") || formula.starts_with("=_XLFN.DISPIMG(") {
                        text = Decoded { text: "#NAME?".into(), fonts: Vec::new() };
                    }
                    sheet.put(at, self.globals.text(&text, style));
                }
            }
            kind => {
                if let (Some((at, style)), Some(text)) = (cell_at(record.data), label(all, &self.globals, kind == 0xd6))
                {
                    sheet.put(at, self.globals.text(&text, style));
                }
            }
        }
    }

    fn record(
        &self,
        record: &Record,
        sheet: &mut Sheet,
        parts: &mut Parts,
        waiting: &mut Option<(Place, u16)>,
    ) -> Result<()> {
        let (data, globals) = (record.data, &self.globals);
        let cell = cell_at(data);
        match (record.kind, cell) {
            (0xe5, _) => sheet.merge(data),
            (0xfd, Some((at, style))) => {
                if let Some(text) = u32_at(data, 6).and_then(|i| globals.strings.get(i as usize)) {
                    sheet.put(at, globals.text(text, style));
                }
            }
            (0x203, Some((at, style))) => {
                if let Some(value) = f64_at(data, 6) {
                    sheet.put(at, globals.number(value, style)?);
                }
            }
            (0x27e, Some((at, style))) => {
                if let Some(value) = u32_at(data, 6) {
                    sheet.put(at, globals.number(packed_number(value), style)?);
                }
            }
            (0xbd, _) => {
                let (Some(row), Some(first)) = (u16_at(data, 0), u16_at(data, 2)) else { return Ok(()) };
                let count = data.len().saturating_sub(6) / 6;
                for (column, pair) in (i64::from(first)..=LAST_COLUMN.into()).zip(data[4..].as_chunks::<6>().0) {
                    if column - i64::from(first) >= count as i64 {
                        break;
                    }
                    let value = packed_number(u32_at(pair, 2).unwrap_or(0));
                    sheet.put((row.into(), column), globals.number(value, u16_at(pair, 0).unwrap_or(0))?);
                }
            }
            (0x205, Some((at, _))) if data.len() >= 8 => {
                let text = if data[7] == 1 { error_name(data[6]) } else { Some(bool_name(data[6])) };
                sheet.put(at, text.unwrap_or_default());
            }
            (6, Some((at, style))) if data.len() >= 14 => match (&data[12..14], data[6]) {
                (b"\xff\xff", 0) => *waiting = Some((at, style)),
                (b"\xff\xff", 1) => sheet.put(at, bool_name(data[8])),
                (b"\xff\xff", 2) => sheet.put(at, error_name(data[8]).unwrap_or_default()),
                (b"\xff\xff", _) => {}
                _ => sheet.put(at, globals.number(f64_at(data, 6).unwrap_or(0.0), style)?),
            },
            (0x5d, _) => parts.objects.extend(object(data)),
            (0x1b8, _) => {
                if let Some(target) = link(data) {
                    let [a, b, c, d] = [0, 2, 4, 6].map(|at| u16_at(data, at).unwrap_or(0));
                    parts.links.push(([a.min(b), a.max(b), c.min(d), c.max(d).min(LAST_COLUMN)], target));
                }
            }
            _ => {}
        }
        Ok(())
    }

    /// Puts objects, their shapes and what they show together.
    fn bind(&mut self, sheet: &mut Sheet, mut parts: Parts, order: usize) -> Result<()> {
        let shapes = art::shapes(&parts.drawing.concat(), &self.counter)?;
        for (object, shape) in parts.objects.iter_mut().zip(shapes) {
            object.shape = Some(shape);
        }
        // Objects that are shown, with their places.
        let seen = |object: &Object| {
            let shape = object.shape.filter(|shape| !shape.is_hidden)?;
            shape.at.map(|(row, column)| (shape, (i64::from(row), i64::from(column))))
        };
        for object in &parts.objects {
            let Some((shape, at)) = seen(object) else { continue };
            let is_picture = object.kind == ObjectKind::Picture;
            let mut latex =
                object.storage.as_ref().filter(|_| is_picture).and_then(|name| self.natives.get(name)).cloned();
            if latex.is_none() && is_picture {
                let blip = shape.picture.and_then(|number| self.globals.pictures.get(&number));
                latex = blip.and_then(|blip| blip.formula(&mut self.pictures));
            }
            if let Some(latex) = latex {
                sheet.formulas.push((at, latex));
                continue;
            }
            match (object.kind, &object.text, object.is_checked) {
                (ObjectKind::TextBox, Some(text), _) => sheet.add(at, text.clone()),
                (ObjectKind::CheckBox, text, Some(is_checked)) => {
                    let text = text.as_ref().map_or("", |text| pyext::strip(&text.text));
                    let text = format!("{} {text}", if is_checked { "[x]" } else { "[ ]" });
                    sheet.add(at, pyext::rstrip(&text).to_string().into());
                }
                _ => {}
            }
            if let Some(number) = shape.picture
                && let Some(picture) = self.picture(number)?
                && object.kind != ObjectKind::Chart
            {
                sheet.pictures.push((at, picture));
            }
        }
        let mut streams = parts.charts.into_iter();
        for object in parts.objects.iter().filter(|object| object.kind == ObjectKind::Chart) {
            let records = streams.next();
            let Some((shape, at)) = seen(object) else { continue };
            let source =
                records.and_then(|records| charts::selection(records.into_iter(), order, &self.globals.others));
            let source = source.filter(|source| source.sheet == order).map(|source| [source.rows, source.columns]);
            let preview = shape.picture.map_or(Ok(None), |number| self.picture(number))?;
            if source.is_some() || preview.is_some() {
                sheet.charts.push(Chart { at, source, preview });
            } else {
                LOG.warning("the data of a chart is not known");
            }
        }
        Ok(())
    }

    fn chart_sheet(&self, entry: &Entry, order: usize) -> Result<ChartSheet> {
        let mut source = None;
        if self.start_of(entry.at, CHART).is_some() {
            let mut found = Vec::new();
            for record in records(self.data, entry.at) {
                self.counter.count()?;
                found.push(record);
                if record.kind == END {
                    break;
                }
            }
            source = charts::selection(found.into_iter(), order, &self.globals.others);
        }
        let source = source.and_then(|source| {
            let sheet = self.globals.sheets.get(source.sheet).filter(|sheet| sheet.kind == 0)?;
            Some((sheet.name.clone(), source.rows, source.columns))
        });
        Ok(ChartSheet { is_visible: entry.is_visible, name: entry.name.clone(), order: order as i64, source })
    }
}

/// Reads a workbook. `natives` are the formulas in its embedded objects, by the
/// names of their storages in small letters.
pub fn parse(data: &[u8], natives: &HashMap<String, String>) -> Result<Workbook> {
    if data.is_empty() {
        return wrong("the workbook is empty");
    }
    let counter = Counter::default();
    let mut pictures = Pictures::default();
    let globals = globals(data, &counter, &mut pictures)?;
    let is_sheet = |record: &Record| record.kind == START && u16_at(record.data, 2) == Some(WORKSHEET);
    let starts: Vec<usize> = records(data, 0).filter(is_sheet).map(|record| record.at).collect();
    let mut parser = Parser { data, globals, counter, pictures, natives, made: HashMap::new() };

    let entries = std::mem::take(&mut parser.globals.sheets);
    let mut chosen: Vec<(usize, &Entry)> = entries.iter().enumerate().filter(|(_, entry)| entry.kind == 0).collect();
    // The front may not name any sheet.
    let found = |(i, at): (usize, &usize)| Entry {
        name: format!("Recovered Sheet {}", i + 1),
        at: *at,
        is_visible: true,
        kind: 0,
    };
    let recovered: Vec<Entry> = starts.iter().enumerate().map(found).collect();
    if chosen.is_empty() {
        chosen = recovered.iter().enumerate().collect();
    }
    if chosen.is_empty() {
        return wrong("the workbook has no sheets");
    }
    let mut used = HashSet::new();
    let mut sheets = Vec::new();
    for (order, entry) in chosen {
        let is_good = parser.start_of(entry.at, WORKSHEET).is_some() && !used.contains(&entry.at);
        let at = is_good.then_some(entry.at).or_else(|| starts.iter().find(|at| !used.contains(*at)).copied());
        let Some(at) = at else {
            LOG.warning(&format!("the sheet {:?} cannot be read", entry.name));
            let (name, is_visible) = (entry.name.clone(), entry.is_visible);
            sheets.push(Sheet { name, is_visible, order: order as i64, ..Sheet::default() });
            continue;
        };
        used.insert(at);
        sheets.push(parser.sheet(entry, at, order)?);
    }
    parser.globals.sheets = entries;
    let of_charts = parser.globals.sheets.iter().enumerate().filter(|(_, entry)| entry.kind == 2);
    let charts = of_charts.map(|(order, entry)| parser.chart_sheet(entry, order)).collect::<Result<_>>()?;
    Ok(Workbook { sheets, charts, active: parser.globals.active })
}

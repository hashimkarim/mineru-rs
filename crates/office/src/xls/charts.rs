//! The cells that charts show, and the data of charts in other files.

use std::collections::BTreeSet;

use pack::ole::Ole;
use pyext::log::Logger;

use super::parser::{self, Sheet, Workbook};
use super::records::{END, Record, START, record, records};
use super::{Book, RichText, formats};
use crate::grid::MAX_LEGACY_CELLS;
use crate::legacy::{clean, f64_at, limit, part, u16_at};
use crate::sheet::dates::Epoch;
use crate::{Error, Result};

const LOG: Logger = Logger("office");
const FORMULA: u16 = 4177;

/// Some rows and columns of a sheet.
pub struct Selection {
    pub sheet: usize,
    pub rows: Vec<i64>,
    pub columns: Vec<i64>,
}

/// The cells that a formula names.
struct Area {
    sheet: usize,
    rows: [u16; 2],
    columns: [u16; 2],
}

/// Reads a formula that is only a reference. `others` are the sheets that
/// references to other sheets lead to.
fn area(tokens: &[u8], current: usize, others: &[Option<usize>]) -> Option<Area> {
    let number = |i: usize| u16_at(tokens, 1 + 2 * i);
    let column = |i: usize| number(i).map(|column| column & 255);
    let sorted = |[a, b]: [u16; 2]| [a.min(b), a.max(b)];
    let other = || others.get(usize::from(number(0)?)).copied().flatten();
    Some(match tokens.first()? & 31 {
        4 => Area { sheet: current, rows: [number(0)?; 2], columns: [column(1)?; 2] },
        5 => Area { sheet: current, rows: sorted([number(0)?, number(1)?]), columns: [column(2)?, column(3)?] },
        26 => Area { rows: [number(1)?; 2], columns: [column(2)?; 2], sheet: other()? },
        27 => {
            let (rows, columns) = ([number(1)?, number(2)?], [column(3)?, column(4)?]);
            Area { rows: sorted(rows), columns: sorted(columns), sheet: other()? }
        }
        _ => return None,
    })
}

/// The cells that the formulas of a chart name. `None` if they are not all in
/// one sheet, or if some are not only references.
pub fn selection<'a>(
    records: impl Iterator<Item = Record<'a>>,
    current: usize,
    others: &[Option<usize>],
) -> Option<Selection> {
    let (mut rows, mut columns, mut sheets) = (BTreeSet::new(), BTreeSet::new(), BTreeSet::new());
    for record in records.filter(|record| record.kind == FORMULA) {
        let size = u16_at(record.data, 6).unwrap_or(0);
        if size > 0 {
            let area = area(part(record.data, 8, size.into())?, current, others)?;
            sheets.insert(area.sheet);
            rows.extend((area.rows[0]..=area.rows[1]).map(i64::from));
            columns.extend((area.columns[0]..=area.columns[1]).map(i64::from));
        }
    }
    let sheet = sheets.pop_first().filter(|_| sheets.is_empty() && !rows.is_empty() && !columns.is_empty())?;
    Some(Selection { sheet, rows: rows.into_iter().collect(), columns: columns.into_iter().collect() })
}

/// The rows and columns that have cells.
fn filled(sheet: &Sheet) -> Result<Option<[Vec<i64>; 2]>> {
    let rows: BTreeSet<i64> = sheet.cells.keys().map(|(row, _)| *row).collect();
    let columns: BTreeSet<i64> = sheet.cells.keys().map(|(_, column)| *column).collect();
    if (rows.len() * columns.len()) as i64 > MAX_LEGACY_CELLS {
        return limit("the data of a chart has too many cells");
    }
    Ok((!rows.is_empty()).then(|| [rows, columns].map(|all| all.into_iter().collect())))
}

/// A workbook, and the sheet, rows and columns that its chart shows.
type Shown = (Workbook, String, [Vec<i64>; 2]);

fn of_excel(data: &[u8]) -> Result<Option<Shown>> {
    let mut book = parser::parse(data, &Default::default())?;
    let visible: Vec<usize> = (0..book.charts.len()).filter(|i| book.charts[*i].is_visible).collect();
    let active = visible.iter().find(|i| Some(book.charts[**i].order) == book.active.map(|at| at as i64));
    let chosen = active.or(visible.first().filter(|_| visible.len() == 1)).copied();
    if let Some((name, rows, columns)) = chosen.and_then(|i| book.charts[i].source.take()) {
        return Ok(Some((book, name, [rows, columns])));
    }
    let mut sheets = book.sheets.iter().filter(|sheet| sheet.is_visible && !sheet.cells.is_empty());
    let (Some(sheet), None) = (sheets.next(), sheets.next()) else { return Ok(None) };
    let (name, found) = (sheet.name.clone(), filled(sheet)?);
    Ok(found.map(|found| (book, name, found)))
}

/// A text with a number of one or two bytes for its length.
fn short_text(data: &[u8], at: usize, is_long: bool) -> Option<String> {
    let (count, at) = if is_long { (u16_at(data, at)?.into(), at + 2) } else { (usize::from(*data.get(at)?), at + 1) };
    let text = match data.get(at)? {
        0 => codec::CodePage::WESTERN.decode(part(data, at + 1, count)?)?,
        1 => {
            let units = part(data, at + 1, count * 2)?.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit));
            char::decode_utf16(units).collect::<std::result::Result<String, _>>().ok()?
        }
        _ => return None,
    };
    Some(clean(&text))
}

/// The rows or columns within the ranges that Microsoft Graph names.
fn included(all: Vec<i64>, ranges: Option<&[u8]>) -> Vec<i64> {
    let Some(ranges) = ranges.filter(|ranges| ranges.len().is_multiple_of(4)) else { return all };
    let ranges: Vec<[i64; 2]> =
        ranges.as_chunks::<4>().0.iter().map(|r| [0, 2].map(|at| u16_at(r, at).unwrap_or(0).into())).collect();
    let is_inside = |at: &&i64| ranges.iter().any(|[start, end]| (start..end).contains(at));
    let found: Vec<i64> = all.iter().filter(is_inside).copied().collect();
    if found.is_empty() { all } else { found }
}

/// Reads the data of Microsoft Graph.
fn of_graph(data: &[u8]) -> Result<Option<Shown>> {
    let starts: Vec<Record> = records(data, 0).filter(|record| record.kind == START).collect();
    let is_kind = |record: &Record, kind| u16_at(record.data, 0) == Some(1664) && u16_at(record.data, 2) == Some(kind);
    let [first, second] = &starts[..] else { return Ok(None) };
    if !is_kind(first, 5) || !is_kind(second, 0x8000) {
        return Ok(None);
    }
    let mut epoch = Epoch::Windows;
    let mut own_formats = std::collections::HashMap::new();
    for record in records(data, 0).take_while(|record| record.at < second.at) {
        match record.kind {
            34 => epoch = if u16_at(record.data, 0) == Some(1) { Epoch::Mac } else { Epoch::Windows },
            1054 => {
                let format = short_text(record.data, 2, true).filter(|format| !format.is_empty());
                own_formats.extend(u16_at(record.data, 0).zip(format));
            }
            _ => {}
        }
    }
    let mut sheet = Sheet { name: "Data".into(), is_visible: true, ..Sheet::default() };
    let (mut rows, mut columns) = (None, None);
    let mut is_data = false;
    for record in records(data, second.next).take_while(|record| record.kind != END) {
        match record.kind {
            4178 => is_data = true,
            4179 => rows = Some(record.data),
            4180 => columns = Some(record.data),
            1 | 3 | 516 if is_data => {
                let numbers = [0, 2, 5].map(|at| u16_at(record.data, at));
                let [Some(row), Some(column), Some(format)] = numbers else { continue };
                if row >= 4000 || column >= 256 {
                    continue;
                }
                let text = match record.kind {
                    516 => short_text(record.data, 7, false),
                    3 => {
                        let format = own_formats.get(&format).map(String::as_str).or(formats::builtin(format));
                        f64_at(record.data, 7).map(|value| formats::number(value, format, epoch)).transpose()?
                    }
                    _ => Some(String::new()),
                };
                if let Some(text) = text {
                    let cell = parser::Cell { text: RichText { text, runs: Vec::new() }, link: None };
                    sheet.cells.insert((row.into(), column.into()), cell);
                }
            }
            _ => {}
        }
    }
    let Some([all_rows, all_columns]) = filled(&sheet)? else { return Ok(None) };
    let shown = [included(all_rows, rows), included(all_columns, columns)];
    let book = Workbook { sheets: vec![sheet], charts: Vec::new(), active: None };
    Ok(Some((book, "Data".into(), shown)))
}

/// The data of a chart in the workbook that a document has for it, as a table
/// in HTML.
pub fn embedded(data: &[u8]) -> Result<Option<String>> {
    let Some(first) = record(data, 0).filter(|record| record.kind == START) else { return Ok(None) };
    let found = match u16_at(first.data, 0) {
        Some(1280 | 1536) => of_excel(data),
        Some(1664) => of_graph(data),
        _ => return Ok(None),
    };
    match found {
        Ok(None) => Ok(None),
        Ok(Some((book, name, [rows, columns]))) => Book::new(book)?.selection(&name, &rows, &columns),
        Err(e @ Error::Limit(_)) => Err(e),
        Err(e) => {
            LOG.warning(&format!("the data of a chart cannot be read: {e}"));
            Ok(None)
        }
    }
}

/// The same for a compound file with such a workbook.
pub fn embedded_in(storage: &[u8]) -> Result<Option<String>> {
    let Ok(file) = Ole::open(storage) else { return Ok(None) };
    let name = ["Workbook", "Book"].into_iter().find(|name| file.has(name));
    match name.and_then(|name| file.read(name).ok().flatten()) {
        Some(data) => embedded(&data),
        None => Ok(None),
    }
}

//! The values in the cells of an Excel file, the way openpyxl reads them: from
//! marker-rs. [`Workbook`] is what it does when it only looks at values
//! (`cell/read_only.py`).

pub mod dates;

use std::cell::OnceCell;

use pack::{Zip, path};
use xml::Element;

use crate::{Error, Result};
use dates::{Epoch, Moment};

pub const MAIN: &str = "http://schemas.openxmlformats.org/spreadsheetml/2006/main";
pub const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const RELATIONSHIPS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const CONTENT_TYPES: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
const STRINGS: &str = "application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml";
pub const WORKBOOKS: [&str; 4] = [
    "application/vnd.ms-excel.template.macroEnabled.main+xml",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.template.main+xml",
    "application/vnd.ms-excel.sheet.macroEnabled.main+xml",
    "application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml",
];

#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Text(String),
    Int(i128),
    Float(f64),
    Bool(bool),
    Moment(Moment),
}

/// The cells of a row by their columns, which are counted from 1.
type Row = Vec<(i64, Option<Value>)>;

struct Sheet {
    name: String,
    part: String,
    /// The last column and row that the file says it has.
    size: [Option<i64>; 2],
    /// The rows with their numbers, up to one that cannot be read.
    rows: OnceCell<Vec<Result<(i64, Row)>>>,
}

pub struct Workbook<'a> {
    zip: &'a Zip<'a>,
    strings: Vec<String>,
    epoch: Epoch,
    /// For each cell style, whether it shows dates and whether durations.
    styles: Vec<(bool, bool)>,
    sheets: Vec<Sheet>,
}

fn wrong<T>(what: impl Into<String>) -> Result<T> {
    Err(Error::Unusable(what.into()))
}

pub fn int(text: &str) -> Result<i128> {
    let digits = pyext::strip(text);
    digits.parse().or_else(|_| wrong(format!("{text:?} is not a whole number")))
}

pub struct Relationship {
    pub id: String,
    pub kind: String,
    /// The part, or the address if it is outside of the file.
    pub target: String,
}

pub fn part(zip: &Zip, name: &str) -> Result<Element> {
    xml::parse(&zip.read(name)?).map_err(Error::Corrupted)
}

pub fn relations_of(name: &str) -> String {
    let (folder, file) = path::split(name);
    path::join(&path::join(folder, "_rels"), &format!("{file}.rels"))
}

pub fn relationships(zip: &Zip, name: &str) -> Result<Vec<Relationship>> {
    let folder = path::folder(name);
    let root = part(zip, &relations_of(name))?;
    let read = |e: &Element| {
        let [id, kind, target] = ["Id", "Type", "Target"].map(|n| e.attr(n).unwrap_or_default().to_string());
        let target = match target.strip_prefix('/') {
            _ if e.attr("TargetMode") == Some("External") => target,
            Some(absolute) => absolute.to_string(),
            None => path::normalize(&path::join(folder, &target)),
        };
        Relationship { id, kind, target }
    };
    Ok(root.all(RELATIONSHIPS, "Relationship").map(read).collect())
}

/// The number of a column from its letters.
pub fn column_number(letters: &str) -> Option<i64> {
    let is_column = (1..=3).contains(&letters.len()) && letters.bytes().all(|b| b.is_ascii_alphabetic());
    let digit = |b: u8| i64::from(b.to_ascii_uppercase() - b'A') + 1;
    is_column.then(|| letters.bytes().fold(0, |n, b| n * 26 + digit(b)))
}

/// The column of a cell like `A1`.
fn column_of(place: &str) -> Result<i64> {
    let at = place.find(|c: char| c.is_ascii_digit()).unwrap_or(place.len().saturating_sub(1));
    let (column, row) = place.split_at_checked(at).unwrap_or((place, ""));
    int(row)?;
    column_number(column).map_or_else(|| wrong(format!("{place:?} is not the place of a cell")), Ok)
}

/// An area of cells: the first and last column and row, as far as given.
pub struct Area {
    pub columns: [Option<i64>; 2],
    pub rows: [Option<i64>; 2],
}

pub fn area(text: &str) -> Option<Area> {
    let found = pyext::re!(r"^[$]?([A-Za-z]{1,3})?[$]?(\d+)?(:[$]?([A-Za-z]{1,3})?[$]?(\d+)?)?$").captures(text)?;
    let column = |i| found.get(i).and_then(|m| column_number(m.as_str()));
    let row = |i| found.get(i).and_then(|m| pyext::parse_int(m.as_str()));
    let (columns, rows) = ([column(1), column(4)], [row(2), row(5)]);
    if found.get(3).is_some() {
        let is_whole = |side: &[Option<i64>; 2]| side.iter().all(Option::is_some);
        let is_missing = |side: &[Option<i64>; 2]| side.iter().all(Option::is_none);
        let is_good =
            is_whole(&columns) && (is_whole(&rows) || is_missing(&rows)) || is_whole(&rows) && is_missing(&columns);
        if !is_good {
            return None;
        }
    }
    let both = |side: [Option<i64>; 2]| [side[0], side[1].or(side[0])];
    Some(Area { columns: both(columns), rows: both(rows) })
}

/// For each cell style, whether its number format shows dates or durations.
pub fn read_styles(root: &Element) -> Result<Vec<(bool, bool)>> {
    let mut custom = std::collections::HashMap::new();
    for e in root.child(MAIN, "numFmts").iter().flat_map(|e| e.all(MAIN, "numFmt")) {
        custom.insert(int(e.attr("numFmtId").unwrap_or_default())?, e.attr("formatCode").unwrap_or_default());
    }
    let read = |e: &Element| {
        let id = e.attr("numFmtId").map_or(Ok(0), int)?;
        Ok(match custom.get(&id) {
            Some(format) => (dates::is_date_format(format), dates::is_duration_format(format)),
            None => (dates::is_date_id(id as i64), id == 46),
        })
    };
    root.child(MAIN, "cellXfs").iter().flat_map(|e| e.all(MAIN, "xf")).map(read).collect()
}

/// The text of a string, without how it looks or is pronounced.
fn rich_text(e: &Element) -> String {
    let plain = e.all(MAIN, "t").last().and_then(Element::text);
    let runs = e.all(MAIN, "r").filter_map(|r| r.all(MAIN, "t").last()?.text());
    plain.into_iter().chain(runs).collect()
}

/// Finds the workbook and the texts of a file.
pub struct Front {
    pub strings: Option<String>,
    pub workbook: String,
}

impl Front {
    pub fn read(zip: &Zip) -> Result<Self> {
        let manifest = part(zip, "[Content_Types].xml")?;
        let part_of_type = |kind: &str| {
            let mut parts = manifest.all(CONTENT_TYPES, "Override");
            let name = parts.find(|e| e.attr("ContentType") == Some(kind))?.attr("PartName")?;
            Some(name.get(1..).unwrap_or_default().to_string())
        };
        let mut defaults = manifest.all(CONTENT_TYPES, "Default").filter_map(|e| e.attr("ContentType"));
        let name = WORKBOOKS.iter().find_map(|kind| part_of_type(kind));
        let name = name.or_else(|| defaults.any(|t| WORKBOOKS.contains(&t)).then(|| "xl/workbook.xml".to_string()));
        let Some(workbook) = name else { return wrong("File contains no valid workbook part") };
        Ok(Self { strings: part_of_type(STRINGS), workbook })
    }
}

pub fn epoch(workbook: &Element) -> Epoch {
    let since_1904 = workbook.child(MAIN, "workbookPr").and_then(|e| e.attr("date1904"));
    let is_mac = since_1904.is_some_and(|v| !matches!(v, "false" | "f" | "0"));
    if is_mac { Epoch::Mac } else { Epoch::Windows }
}

/// The last relation with this name.
pub fn related<'b>(all: &'b Result<Vec<Relationship>>, id: &str) -> Result<&'b Relationship> {
    let found = all.as_ref().map_err(Clone::clone)?.iter().rfind(|r| r.id == id);
    found.map_or_else(|| wrong(format!("there is no relation {id:?}")), Ok)
}

/// Other files that a workbook refers to have to be described.
pub fn check_links(zip: &Zip, workbook: &Element, all: &Result<Vec<Relationship>>) -> Result<()> {
    let links = workbook.child(MAIN, "externalReferences");
    for e in links.iter().flat_map(|e| e.all(MAIN, "externalReference")) {
        let link = &related(all, e.attr_ns(R, "id").unwrap_or_default())?.target;
        zip.read(link)?;
        relationships(zip, link)?;
    }
    Ok(())
}

/// The number that a cell holds, or the moment that it stands for.
pub fn number(text: &str, look: (bool, bool), epoch: Epoch) -> Result<Value> {
    let (is_date, is_duration) = look;
    let number = if text.contains(['.', 'E', 'e']) {
        let number = pyext::parse_float(text);
        Value::Float(number.map_or_else(|| wrong(format!("{text:?} is not a number")), Ok)?)
    } else {
        Value::Int(int(text)?)
    };
    let serial = match number {
        Value::Float(value) => value,
        Value::Int(value) => value as f64,
        _ => return Ok(number),
    };
    if !is_date {
        return Ok(number);
    }
    let moment = if is_duration { dates::duration_from_serial(serial) } else { dates::from_serial(serial, epoch) };
    Ok(moment.map_or_else(|| Value::Text("#VALUE!".into()), Value::Moment))
}

/// The number of a row, which some programs write as `1.0`.
pub fn row_number(text: &str) -> Result<i64> {
    let whole = || pyext::parse_float(text).filter(|r| r.fract() == 0.0).map(|r| r as i64);
    int(text).ok().map(|r| r as i64).or_else(whole).map_or_else(|| wrong("a row has a wrong number"), Ok)
}

impl<'a> Workbook<'a> {
    pub fn open(zip: &'a Zip<'a>) -> Result<Self> {
        let front = Front::read(zip)?;
        let mut strings = Vec::new();
        if let Some(name) = &front.strings {
            strings.extend(part(zip, name)?.all(MAIN, "si").map(|e| rich_text(e).replace("x005F_", "")));
        }
        let root = part(zip, &front.workbook)?;
        let relations = relationships(zip, &front.workbook);
        check_links(zip, &root, &relations)?;
        let styles = match zip.has("xl/styles.xml") {
            true => read_styles(&part(zip, "xl/styles.xml")?)?,
            false => Vec::new(),
        };
        let mut sheets = Vec::new();
        for e in root.child(MAIN, "sheets").iter().flat_map(|e| e.all(MAIN, "sheet")) {
            let Some(id) = e.attr_ns(R, "id").filter(|id| !id.is_empty()) else { continue };
            let target = &related(&relations, id)?.target;
            if !zip.has(target) {
                continue;
            }
            let size = match part(zip, target)?.child(MAIN, "dimension") {
                Some(e) => match area(e.attr("ref").unwrap_or_default()) {
                    Some(area) => [area.columns[1], area.rows[1]],
                    None => return wrong("a sheet has a wrong size"),
                },
                None => [None, None],
            };
            let name = e.attr("name").unwrap_or_default().to_string();
            sheets.push(Sheet { name, part: target.clone(), size, rows: OnceCell::new() });
        }
        Ok(Self { zip, strings, epoch: epoch(&root), styles, sheets })
    }

    fn read_row(&self, e: &Element) -> Result<Row> {
        let mut column = 0;
        let read = |e: &Element| {
            column = match e.attr("r").filter(|r| !r.is_empty()) {
                Some(place) => column_of(place)?,
                None => column + 1,
            };
            Ok((column, self.value(e)?))
        };
        e.elements().map(read).collect()
    }

    fn rows<'b>(&self, sheet: &'b Sheet) -> &'b [Result<(i64, Row)>] {
        sheet.rows.get_or_init(|| {
            let root = match part(self.zip, &sheet.part) {
                Ok(root) => root,
                Err(e) => return vec![Err(e)],
            };
            let mut out = Vec::new();
            let mut number = 0;
            for e in root.child(MAIN, "sheetData").iter().flat_map(|e| e.all(MAIN, "row")) {
                let row = e.attr("r").map_or(Ok(number + 1), row_number);
                let row = row.and_then(|own| {
                    number = own;
                    Ok((own, self.read_row(e)?))
                });
                let is_wrong = row.is_err();
                out.push(row);
                if is_wrong {
                    break;
                }
            }
            out
        })
    }

    /// The value of a cell, without the formula that gives it.
    fn value(&self, e: &Element) -> Result<Option<Value>> {
        let kind = e.attr("t").unwrap_or("n");
        let style = e.attr("s").filter(|s| !s.is_empty()).map_or(Ok(0), int)?;
        let look = usize::try_from(style).ok().and_then(|s| self.styles.get(s));
        if kind == "inlineStr" {
            return Ok(e.child(MAIN, "is").map(|e| Value::Text(rich_text(e))));
        }
        let Some(text) = e.child(MAIN, "v").and_then(Element::text).filter(|v| !v.is_empty()) else {
            return Ok(None);
        };
        Ok(Some(match kind {
            "n" => number(&text, look.copied().unwrap_or_default(), self.epoch)?,
            "s" => {
                let found = usize::try_from(int(&text)?).ok().and_then(|at| self.strings.get(at));
                Value::Text(found.cloned().map_or_else(|| wrong("there is no such string"), Ok)?)
            }
            "b" => Value::Bool(int(&text)? != 0),
            "d" => Value::Moment(dates::from_iso(&text).map_or_else(|| wrong("a cell has a wrong date"), Ok)?),
            _ => Value::Text(text),
        }))
    }

    /// The values from one cell to another in a sheet. `None` if there is no
    /// such sheet.
    pub fn cells(&self, sheet: &str, columns: [i64; 2], rows: [i64; 2]) -> Option<Result<Vec<Option<Value>>>> {
        let sheet = self.sheets.iter().find(|known| known.name == sheet)?;
        let read = |row: i64, column: i64| {
            if row < 1 || column < 1 {
                return wrong("Row or column values must be at least 1");
            }
            for found in self.rows(sheet) {
                let (number, cells) = found.as_ref().map_err(Clone::clone)?;
                if *number == row {
                    return Ok(cells.iter().rfind(|(at, _)| *at == column).and_then(|(_, value)| value.clone()));
                }
                if *number > row {
                    break;
                }
            }
            Ok(None)
        };
        let places = (rows[0]..=rows[1]).flat_map(|row| (columns[0]..=columns[1]).map(move |column| (row, column)));
        Some(places.map(|(row, column)| read(row, column)).collect())
    }

    /// All rows of each sheet, without what lies beyond the size that the file
    /// says it has.
    pub fn sheets(&self) -> impl Iterator<Item = Result<Vec<Vec<Option<Value>>>>> {
        self.sheets.iter().map(|sheet| {
            let [last_column, last_row] = sheet.size;
            let mut out: Vec<Vec<Option<Value>>> = Vec::new();
            for found in self.rows(sheet) {
                let (number, cells) = found.as_ref().map_err(Clone::clone)?;
                if last_row.is_some_and(|last| *number > last) {
                    break;
                }
                let Some(at) = usize::try_from(*number - 1).ok().filter(|at| *at >= out.len()) else { continue };
                out.resize(at + 1, Vec::new());
                let width = last_column.or(cells.last().map(|(column, _)| *column)).unwrap_or(0);
                for (column, value) in cells.iter().filter(|(column, _)| (1..=width).contains(column)) {
                    let place = *column as usize;
                    if out[at].len() < place {
                        out[at].resize(place, None);
                    }
                    out[at][place - 1] = value.clone();
                }
            }
            Ok(out)
        })
    }
}
/// The title of a new sheet: names that are taken get a number.
pub fn free_title(titles: &[String], name: &str) -> Result<String> {
    if name.is_empty() || name.contains(['\\', '*', '?', ':', '/', '[', ']']) {
        return wrong(format!("a sheet cannot have the name {name:?}"));
    }
    let lower = name.to_lowercase();
    if !titles.iter().any(|title| title.to_lowercase() == lower) {
        return Ok(name.to_string());
    }
    let names = titles.join(",").to_lowercase();
    let mut highest = 0;
    let mut rest = &names[..];
    while let Some(at) = rest.find(&lower) {
        rest = &rest[at + lower.len()..];
        let digits = rest.len() - rest.trim_start_matches(|c: char| c.is_ascii_digit()).len();
        highest = highest.max(rest[..digits].parse::<u64>().unwrap_or(0));
        rest = &rest[digits..];
    }
    Ok(format!("{name}{}", highest + 1))
}

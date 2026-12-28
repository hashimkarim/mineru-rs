//! Excel files as openpyxl reads them: the sheets with their cells, links,
//! merged cells, charts and pictures.
//!
//! openpyxl checks much that is not used here, such as the looks of cells and
//! the settings for printing, and refuses files that are wrong there. This
//! reader takes them.

use std::collections::HashSet;
use std::rc::Rc;

use pack::Zip;
use xml::Element;

use super::drawings::{self, Drawings};
use crate::grid::{Area, Cell, Look, Place, Run, Sheet, Text};
use crate::sheet::dates::Epoch;
use crate::sheet::{self, Front, MAIN, R, Relationship, Value, part, relationships};
use crate::{Result, wrong};

const LAST_ROW: i64 = 1_048_576;
/// More of a text does not fit in a cell.
const MAX_TEXT: usize = 32_767;

/// A sheet with what lies over its cells.
pub struct Page {
    pub title: String,
    pub is_visible: bool,
    pub sheet: Sheet,
    /// The part with the first drawing, by its relation.
    pub drawing: Option<String>,
    pub drawings: Drawings,
}

pub struct Book<'a> {
    zip: &'a Zip<'a>,
    strings: Vec<Rc<Text>>,
    styles: Vec<(bool, bool)>,
    epoch: Epoch,
    root: Element,
    relations: Result<Vec<Relationship>>,
    /// The names that are taken.
    titles: Vec<String>,
    tables: HashSet<String>,
}

/// Whether an element that is there switches something on.
fn is_on(font: &Element, name: &str) -> bool {
    let value = font.all(MAIN, name).last().map(|e| e.attr("val").unwrap_or("1"));
    value.is_some_and(|value| !matches!(value, "false" | "f" | "0"))
}

fn look(font: &Element, is_repaired: bool) -> Result<Look> {
    let is_underlined = match font.all(MAIN, "u").last().map(|e| e.attr("val").unwrap_or("single")) {
        None | Some("none") => false,
        Some("single" | "double" | "singleAccounting" | "doubleAccounting") => true,
        // The repair makes these count as if they had no value.
        Some(value) if is_repaired && pyext::strip(value).is_empty() => true,
        Some(value) => return wrong(format!("there is no underline {value:?}")),
    };
    let script = match font.all(MAIN, "vertAlign").last().and_then(|e| e.attr("val")) {
        None | Some("none" | "baseline") => None,
        Some("superscript") => Some("sup"),
        Some("subscript") => Some("sub"),
        Some(value) => return wrong(format!("a text cannot stand at {value:?}")),
    };
    Ok(Look {
        is_bold: is_on(font, "b"),
        is_italic: is_on(font, "i"),
        is_struck: is_on(font, "strike"),
        is_underlined,
        script,
    })
}

fn text(e: &Element, is_repaired: bool) -> Result<Text> {
    let own = |e: &Element| {
        let text = e.all(MAIN, "t").last().and_then(Element::text).unwrap_or_default();
        text.replace("x005F_", "")
    };
    let plain = e.all(MAIN, "t").last().and_then(Element::text).filter(|text| !text.is_empty());
    if plain.is_some() {
        return Ok(Text::Plain(own(e)));
    }
    let mut runs = Vec::new();
    let mut is_plain = true;
    for run in e.all(MAIN, "r") {
        let font = run.all(MAIN, "rPr").last();
        is_plain &= font.is_none();
        let look = font.map_or(Ok(Look::default()), |font| look(font, is_repaired))?;
        runs.push(Run { text: own(run), look });
    }
    Ok(match runs.len() {
        0 => Text::Plain(String::new()),
        1 if is_plain => Text::Plain(runs.remove(0).text),
        _ => Text::Rich(runs),
    })
}

/// `str()` of a number, however large.
fn number(text: &str, look: (bool, bool), epoch: Epoch) -> Result<String> {
    let value = sheet::number(text, look, epoch);
    let digits = pyext::strip(text);
    let is_large = value.is_err() && digits.len() < 4300;
    if is_large && !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit()) {
        return Ok(digits.trim_start_matches('0').to_string());
    }
    Ok(match value? {
        Value::Int(value) => value.to_string(),
        Value::Float(value) => pyext::float_repr(value),
        Value::Moment(value) => value.to_string(),
        Value::Text(value) => value,
        Value::Bool(value) => bool_text(value),
    })
}

fn bool_text(value: bool) -> String {
    if value { "True" } else { "False" }.to_string()
}

/// `A1` as a row and a column, counted from 0.
fn place(text: &str) -> Result<Place> {
    let at = text.find(|c: char| c.is_ascii_digit()).unwrap_or(text.len().saturating_sub(1));
    let (letters, row) = text.split_at_checked(at).unwrap_or((text, ""));
    match sheet::column_number(letters) {
        Some(column) => Ok((sheet::int(row)? as i64 - 1, column - 1)),
        None => wrong(format!("{text:?} is not the place of a cell")),
    }
}

/// The text that a link gives to an empty cell.
fn link_text(link: &str) -> Result<Text> {
    let text: String = link.chars().take(MAX_TEXT).collect();
    if text.contains(|c: char| c < ' ' && !matches!(c, '\t' | '\n' | '\r')) {
        return wrong("a link has characters that do not fit in a cell");
    }
    Ok(Text::Plain(text))
}

impl<'a> Book<'a> {
    pub fn open(zip: &'a Zip<'a>) -> Result<Self> {
        let front = Front::read(zip)?;
        let mut strings = Vec::new();
        if let Some(name) = &front.strings {
            let is_repaired = name == "xl/sharedStrings.xml";
            for e in part(zip, name)?.all(MAIN, "si") {
                strings.push(Rc::new(text(e, is_repaired)?));
            }
        }
        let root = part(zip, &front.workbook)?;
        let relations = relationships(zip, &front.workbook);
        sheet::check_links(zip, &root, &relations)?;
        for name in ["docProps/core.xml", "docProps/custom.xml"] {
            if zip.has(name) {
                part(zip, name)?;
            }
        }
        let mut styles = match zip.has("xl/styles.xml") {
            true => sheet::read_styles(&part(zip, "xl/styles.xml")?)?,
            false => Vec::new(),
        };
        if styles.is_empty() {
            styles.push((false, false));
        }
        let epoch = sheet::epoch(&root);
        Ok(Self { zip, strings, styles, epoch, root, relations, titles: Vec::new(), tables: HashSet::new() })
    }

    /// Reads the sheets one after the other.
    pub fn each(mut self, mut then: impl FnMut(Page) -> Result<()>) -> Result<()> {
        let root = std::mem::replace(&mut self.root, xml::parse(b"<a/>").expect("this is XML"));
        for e in root.child(MAIN, "sheets").iter().flat_map(|e| e.all(MAIN, "sheet")) {
            let Some(id) = e.attr_ns(R, "id").filter(|id| !id.is_empty()) else { continue };
            let relation = sheet::related(&self.relations, id)?;
            let (name, kind) = (relation.target.clone(), relation.kind.clone());
            if !self.zip.has(&name) {
                continue;
            }
            let title = self.title(e.attr("name").unwrap_or_default())?;
            self.titles.push(title.clone());
            if kind.contains("chartsheet") {
                part(self.zip, &name)?;
                for relation in self.relations(&name)?.iter().filter(|r| r.kind == drawings::DRAWING) {
                    drawings::read(self.zip, &relation.target)?;
                }
                continue;
            }
            let is_visible = match e.attr("state") {
                None | Some("visible") => true,
                Some("hidden" | "veryHidden" | "none") => false,
                Some(state) => return wrong(format!("a sheet cannot be {state:?}")),
            };
            then(self.page(&name, title, is_visible)?)?;
        }
        Ok(())
    }

    fn relations(&self, name: &str) -> Result<Vec<Relationship>> {
        match self.zip.has(&sheet::relations_of(name)) {
            true => relationships(self.zip, name),
            false => Ok(Vec::new()),
        }
    }

    /// The title of a new sheet: names that are taken get a number.
    fn title(&self, name: &str) -> Result<String> {
        if name.is_empty() || name.contains(['\\', '*', '?', ':', '/', '[', ']']) {
            return wrong(format!("a sheet cannot have the name {name:?}"));
        }
        let lower = name.to_lowercase();
        if !self.titles.iter().any(|title| title.to_lowercase() == lower) {
            return Ok(name.to_string());
        }
        let names = self.titles.join(",").to_lowercase();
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

    fn page(&mut self, name: &str, title: String, is_visible: bool) -> Result<Page> {
        let relations = self.relations(name)?;
        let root = part(self.zip, name)?;
        let mut sheet = Sheet::default();
        self.cells(&root, &mut sheet)?;
        let mut last = [-1, -1];
        for place in sheet.cells.keys() {
            last = [last[0].max(place.0), last[1].max(place.1)];
        }
        let covered = merge(&root, &mut sheet)?;
        link(&root, &relations, &mut sheet, &covered, last)?;
        let find = |id: &str| {
            let found = relations.iter().find(|r| r.id == id);
            found.map_or_else(|| wrong(format!("Unknown relationship: {id}")), Ok)
        };
        let mut tables = Vec::new();
        if let Some(parts) = root.all(MAIN, "tableParts").last() {
            for e in parts.all(MAIN, "tablePart") {
                tables.push(find(e.attr_ns(R, "id").unwrap_or_default())?);
            }
        }
        for relation in relations.iter().filter(|r| r.kind == format!("{R}/comments")) {
            part(self.zip, &relation.target)?;
        }
        for table in tables {
            let root = part(self.zip, &table.target)?;
            let name = root.attr("name").or(root.attr("displayName")).unwrap_or_default().to_lowercase();
            if !self.tables.insert(name) {
                return wrong("two tables have the same name");
            }
        }
        let mut drawings = Drawings::default();
        for relation in relations.iter().filter(|r| r.kind == drawings::DRAWING) {
            drawings.extend(drawings::read(self.zip, &relation.target)?);
        }
        let drawing = relations.iter().find(|r| r.kind.ends_with("/relationships/drawing"));
        let drawing = drawing.map(|relation| relation.target.clone());
        Ok(Page { title, is_visible, sheet, drawing, drawings })
    }

    fn cells(&self, root: &Element, sheet: &mut Sheet) -> Result<()> {
        let mut row = -1;
        for e in root.child(MAIN, "sheetData").iter().flat_map(|e| e.all(MAIN, "row")) {
            row = e.attr("r").map_or(Ok(row + 1), |r| Ok(sheet::row_number(r)? - 1))?;
            let mut column = -1;
            for e in e.elements() {
                let at = match e.attr("r").filter(|r| !r.is_empty()) {
                    Some(r) => place(r)?,
                    None => (row, column + 1),
                };
                column = at.1;
                match self.value(e)? {
                    Some(text) => sheet.cells.insert(at, Cell { text, link: None }),
                    None => sheet.cells.remove(&at),
                };
            }
        }
        Ok(())
    }

    /// The value of a cell, without the formula that gives it.
    fn value(&self, e: &Element) -> Result<Option<Rc<Text>>> {
        let style = e.attr("s").filter(|s| !s.is_empty()).map_or(Ok(0), sheet::int)?;
        let look = usize::try_from(style).ok().and_then(|style| self.styles.get(style));
        let Some(look) = look else { return wrong("a cell has a style that there is not") };
        let kind = e.attr("t").unwrap_or("n");
        if kind == "inlineStr" {
            return e.child(MAIN, "is").map(|e| Ok(Rc::new(text(e, false)?))).transpose();
        }
        let Some(value) = e.child(MAIN, "v").and_then(Element::text).filter(|value| !value.is_empty()) else {
            return Ok(None);
        };
        Ok(Some(Rc::new(Text::Plain(match kind {
            "n" => number(&value, *look, self.epoch)?,
            "s" => {
                let found = usize::try_from(sheet::int(&value)?).ok().and_then(|at| self.strings.get(at));
                return found.map_or_else(|| wrong("there is no such string"), |text| Ok(Some(text.clone())));
            }
            "b" => bool_text(sheet::int(&value)? != 0),
            "d" => match sheet::dates::from_iso(&value) {
                Some(moment) => moment.to_string(),
                None => return wrong("a cell has a wrong date"),
            },
            _ => value,
        }))))
    }
}

/// Reads the merged cells. The cells that they cover lose their values.
fn merge(root: &Element, sheet: &mut Sheet) -> Result<HashSet<Place>> {
    let mut covered = HashSet::new();
    let Some(areas) = root.all(MAIN, "mergeCells").last() else { return Ok(covered) };
    for e in areas.all(MAIN, "mergeCell") {
        let area = sheet::area(e.attr("ref").unwrap_or_default());
        let area = area.map(|area| [area.rows[0], area.rows[1], area.columns[0], area.columns[1]]);
        let Some([Some(top), Some(bottom), Some(left), Some(right)]) = area else {
            return wrong("merged cells have a wrong place");
        };
        let [top, bottom, left, right]: Area = [top - 1, bottom - 1, left - 1, right - 1];
        if left > right || top > bottom || top < 0 || bottom >= LAST_ROW {
            return wrong("merged cells have a wrong place");
        }
        for place in (top..=bottom).flat_map(|row| (left..=right).map(move |column| (row, column))).skip(1) {
            sheet.cells.remove(&place);
            covered.insert(place);
        }
        sheet.merged.push([top, bottom, left, right]);
    }
    Ok(covered)
}

/// Cells without a value show where their link goes.
fn link(
    root: &Element,
    relations: &[Relationship],
    sheet: &mut Sheet,
    covered: &HashSet<Place>,
    last: [i64; 2],
) -> Result<()> {
    let Some(links) = root.all(MAIN, "hyperlinks").last() else { return Ok(()) };
    for e in links.all(MAIN, "hyperlink") {
        let target = match e.attr_ns(R, "id").filter(|id| !id.is_empty()) {
            Some(id) => match relations.iter().find(|r| r.id == id) {
                Some(relation) => Some(relation.target.as_str()),
                None => return wrong(format!("Unknown relationship: {id}")),
            },
            None => None,
        };
        let target = target.filter(|target| !target.is_empty());
        let location = e.attr("location");
        let value = target.or(location);
        let address = target.map(String::from).or(location.filter(|at| !at.is_empty()).map(|at| format!("#{at}")));
        let address: Option<Rc<str>> = address.map(Rc::from);
        let reference = e.attr("ref").unwrap_or_default();
        let Some(area) = sheet::area(reference) else { return wrong("a link has a wrong place") };
        let is_single = !reference.contains(':');
        // Whole columns and rows go as far as there are cells.
        let side = |[first, end]: [Option<i64>; 2], last: i64| match (first, end) {
            (Some(first), Some(end)) => Some([first - 1, end - 1]),
            _ if is_single || last < 0 => None,
            _ => Some([0, last]),
        };
        let is_line = |[first, end]: [Option<i64>; 2]| first.is_some() && first == end;
        let is_whole = area.rows[0].is_none() || area.columns[0].is_none();
        let (Some(rows), Some(columns)) = (side(area.rows, last[0]), side(area.columns, last[1])) else {
            return wrong("a link has a wrong place");
        };
        if is_whole && (is_line(area.rows) || is_line(area.columns)) || rows[0] < 0 || rows[1] >= LAST_ROW {
            return wrong("a link has a wrong place");
        }
        let size = |[first, end]: [i64; 2]| usize::try_from(end - first + 1).unwrap_or(0);
        let bytes = size(rows).saturating_mul(size(columns)).saturating_mul(size_of::<(Place, Cell)>());
        cores::memory::check(bytes).map_err(crate::Error::Limit)?;
        for mut at in (rows[0]..=rows[1]).flat_map(|row| (columns[0]..=columns[1]).map(move |x| (row, x))) {
            if covered.contains(&at) {
                if !is_single {
                    continue;
                }
                let is_inside =
                    |area: &&Area| (area[0]..=area[1]).contains(&at.0) && (area[2]..=area[3]).contains(&at.1);
                at = sheet.merged.iter().find(is_inside).map_or(at, |area| (area[0], area[2]));
                if covered.contains(&at) {
                    return wrong("a link belongs to a cell that others cover");
                }
            }
            if let Some(cell) = sheet.cells.get_mut(&at) {
                cell.link = address.clone();
            } else if let Some(value) = value {
                let text = Rc::new(link_text(value)?);
                sheet.cells.insert(at, Cell { text, link: address.clone() });
            }
        }
    }
    Ok(())
}

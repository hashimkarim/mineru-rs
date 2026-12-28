//! Tables of OpenDocument files, with repeated rows and columns and cells over
//! several of them, as HTML.

use std::collections::HashSet;
use std::rc::Rc;

use docvortex_core::spreadsheet_regions::{RegionInput, select_regions};
use pyext::{casefold, html_escape, strip};
use xml::Element;

use super::{OFFICE, TABLE};
use crate::{Error, Result, wrong};

/// The most cells that a document may have, and the most bytes of text that
/// only repeat others.
const MAX_CELLS: usize = 4_000_000;
const MAX_COPIES: usize = 64 << 20;

fn too_large<T>() -> Result<T> {
    wrong("a table of the document is too large")
}

/// What the tables of a document have used of what they may.
#[derive(Default)]
pub struct Budget {
    cells: usize,
    copied: usize,
}

impl Budget {
    fn copy(&mut self, bytes: usize) -> Result<()> {
        self.copied = self.copied.saturating_add(bytes);
        if self.copied > MAX_COPIES { too_large() } else { Ok(()) }
    }
}

#[derive(Debug)]
pub struct Cell {
    pub html: String,
    pub rows: usize,
    pub columns: usize,
}

impl Cell {
    fn has_content(&self) -> bool {
        !strip(&self.html).is_empty()
    }

    fn is_large(&self) -> bool {
        self.rows > 1 || self.columns > 1
    }

    fn is_used(&self) -> bool {
        self.has_content() || self.is_large()
    }
}

/// First and last row, first and last column.
pub type Bounds = [usize; 4];

#[derive(Default)]
pub struct Grid {
    pub rows: Vec<Vec<Option<Rc<Cell>>>>,
    width: usize,
    header_rows: usize,
    /// The places that belong to a cell above or to the left.
    covered: HashSet<(usize, usize)>,
}

/// A number that says how often something is there.
fn count(value: Option<&str>) -> Result<usize> {
    let Some(value) = value else { return Ok(1) };
    let value = strip(value);
    let value = value.strip_prefix('+').unwrap_or(value);
    if value.is_empty() || !value.bytes().all(|c| c.is_ascii_digit()) {
        return Ok(1);
    }
    match value.parse::<usize>() {
        Ok(count) if value.len() <= MAX_CELLS.to_string().len() && count <= MAX_CELLS => Ok(count.max(1)),
        _ => too_large(),
    }
}

/// The rows of a table, and whether they are its head.
fn rows<'e>(table: &'e Element, is_head: bool, out: &mut Vec<(&'e Element, bool)>) {
    for e in table.elements().filter(|e| e.ns.as_deref() == Some(TABLE)) {
        match &*e.name {
            "table-row" => out.push((e, is_head)),
            "table-header-rows" => rows(e, true, out),
            "table-rows" | "table-row-group" => rows(e, is_head, out),
            _ => {}
        }
    }
}

/// What a cell without text shows of its value.
fn value(cell: &Element) -> String {
    let get = |name| cell.attr_ns(OFFICE, name).unwrap_or_default();
    let number = || pyext::parse_float(cell.attr_ns(OFFICE, "value").unwrap_or("0"));
    match get("value-type") {
        "percentage" => number().map(|n| format!("{}%", pyext::general(n * 100.0))).unwrap_or_default(),
        "currency" => strip(&format!("{} {}", get("value"), get("currency"))).to_string(),
        "float" => pyext::parse_float(get("value")).map_or_else(|| get("value").to_string(), pyext::general),
        "date" => get("date-value").to_string(),
        "time" => get("time-value").to_string(),
        "boolean" => if casefold(get("boolean-value")) == "true" { "TRUE" } else { "FALSE" }.to_string(),
        "string" => get("string-value").to_string(),
        _ => String::new(),
    }
}

fn is_visible(html: &str) -> bool {
    let folded = casefold(html);
    ["<img", "<eq", "<table", "<ul", "<ol"].iter().any(|tag| folded.contains(tag))
        || !strip(&soup::unescape(&pyext::re!("<[^>]+>").sub("", html))).is_empty()
}

/// A cell of a row and how often it is there. `None` for one that belongs to
/// another.
type Template = (usize, Option<Rc<Cell>>);

/// What a table is made of while it is read.
struct Builder<'b> {
    grid: Grid,
    /// The cells that the budget has given for this table.
    reserved: usize,
    budget: &'b mut Budget,
}

impl Builder<'_> {
    /// Makes room for a row with so many columns.
    fn reach(&mut self, row: usize, width: usize) -> Result<&mut Vec<Option<Rc<Cell>>>> {
        let rows = self.grid.rows.len().max(row + 1);
        let needed = rows.saturating_mul(self.grid.width.max(width).max(1));
        if needed > MAX_CELLS {
            return too_large();
        }
        if needed > self.reserved {
            self.budget.cells += needed - self.reserved;
            self.reserved = needed;
            if self.budget.cells > MAX_CELLS {
                return too_large();
            }
        }
        self.grid.rows.resize_with(rows, Vec::new);
        self.grid.width = self.grid.width.max(width);
        let cells = &mut self.grid.rows[row];
        if cells.len() < width {
            cells.resize(width, None);
        }
        Ok(cells)
    }

    fn row(&mut self, row: usize, templates: &[Template]) -> Result<()> {
        self.reach(row, 0)?;
        let (mut column, mut empty) = (0, 0);
        for (repeat, cell) in templates {
            if let Some(cell) = cell
                && !cell.is_used()
            {
                empty += repeat;
                continue;
            }
            if empty > 0 {
                column += std::mem::take(&mut empty);
                self.reach(row, column)?;
            }
            for _ in 0..*repeat {
                let Some(cell) = cell else {
                    if !self.grid.covered.contains(&(row, column)) {
                        break;
                    }
                    column += 1;
                    self.reach(row, column)?;
                    continue;
                };
                while self.grid.covered.contains(&(row, column)) {
                    column += 1;
                }
                let end = column + cell.columns;
                if (row + cell.rows).saturating_mul(self.grid.width.max(end)) > MAX_CELLS {
                    return too_large();
                }
                for below in 0..cell.rows {
                    self.reach(row + below, end)?[column..end].fill(None);
                    let first = column + usize::from(below == 0);
                    self.grid.covered.extend((first..end).map(|at| (row + below, at)));
                }
                self.grid.rows[row][column] = Some(cell.clone());
                column = end;
            }
        }
        Ok(())
    }
}

impl Grid {
    /// Reads a table. `show` gives what stands in a cell.
    pub fn read<R>(
        table: &Element,
        reader: &mut R,
        budget: fn(&mut R) -> &mut Budget,
        show: fn(&mut R, &Element) -> Result<String>,
    ) -> Result<Self> {
        let mut all = Vec::new();
        rows(table, false, &mut all);
        let mut grid = Grid::default();
        let (mut reserved, mut next, mut empty_rows) = (0, 0, 0);
        for (row, is_head) in all {
            let get = |e: &Element, name: &str| count(e.attr_ns(TABLE, name));
            let repeat = get(row, "number-rows-repeated")?;
            let mut templates: Vec<Template> = Vec::new();
            for e in row.elements() {
                if e.is(TABLE, "covered-table-cell") {
                    templates.push((get(e, "number-columns-repeated")?, None));
                } else if e.is(TABLE, "table-cell") {
                    let columns = get(e, "number-columns-repeated")?;
                    let size = [get(e, "number-rows-spanned")?, get(e, "number-columns-spanned")?];
                    if size[0].saturating_mul(size[1]) > MAX_CELLS {
                        return too_large();
                    }
                    let mut html = show(reader, e)?;
                    if !is_visible(&html) {
                        html = html_escape(&value(e));
                    }
                    budget(reader).copy(html.len().saturating_mul(repeat * columns - 1))?;
                    templates.push((columns, Some(Rc::new(Cell { html, rows: size[0], columns: size[1] }))));
                }
            }
            if !is_head && !templates.iter().any(|(_, cell)| cell.as_ref().is_some_and(|cell| cell.is_used())) {
                empty_rows += repeat;
                continue;
            }
            let mut builder = Builder { grid, reserved, budget: budget(reader) };
            for _ in 0..std::mem::take(&mut empty_rows) {
                let width = builder.grid.width;
                builder.reach(next, width)?;
                next += 1;
            }
            for _ in 0..repeat {
                builder.row(next, &templates)?;
                next += 1;
                if is_head {
                    builder.grid.header_rows = next;
                }
            }
            (grid, reserved) = (builder.grid, builder.reserved);
        }
        Ok(grid.trimmed())
    }

    /// The table without empty rows and columns at its end.
    fn trimmed(mut self) -> Self {
        let mut end = [0, 0];
        for (i, row) in self.rows.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                if let Some(cell) = cell.as_ref().filter(|cell| cell.is_used()) {
                    end = [end[0].max(i + cell.rows), end[1].max(j + cell.columns)];
                }
            }
        }
        let [rows, width] = end;
        if rows == 0 {
            return Self::default();
        }
        self.rows.truncate(rows);
        self.rows.iter_mut().for_each(|row| row.resize(width, None));
        self.covered.retain(|(row, column)| *row < rows && *column < width);
        self.header_rows = self.header_rows.min(self.rows.len());
        self.width = width;
        self
    }

    pub fn cropped(&self, [top, bottom, left, right]: Bounds) -> Self {
        let rows = self.rows.iter().take(bottom + 1).skip(top);
        let cells = |row: &Vec<Option<Rc<Cell>>>| {
            let mut row: Vec<_> = row.iter().take(right + 1).skip(left).cloned().collect();
            row.resize(right + 1 - left, None);
            row
        };
        let rows: Vec<_> = rows.map(cells).collect();
        let is_inside =
            |place: &&(usize, usize)| (top..=bottom).contains(&place.0) && (left..=right).contains(&place.1);
        let covered = self.covered.iter().filter(is_inside).map(|(row, column)| (row - top, column - left)).collect();
        let header_rows = self.header_rows.saturating_sub(top).min(rows.len());
        Self { rows, width: right + 1 - left, header_rows, covered }.trimmed()
    }

    /// The tables that a sheet has.
    pub fn regions(&self) -> Result<Vec<Self>> {
        let place = |row: usize, column: usize| (row as i64, column as i64);
        let mut starts = Vec::new();
        let mut content: Vec<(i64, i64)> = Vec::new();
        let mut spans = Vec::new();
        for (i, row) in self.rows.iter().enumerate() {
            for (j, cell) in row.iter().enumerate() {
                let Some(cell) = cell else { continue };
                if cell.has_content() {
                    starts.push(place(i, j));
                }
                if cell.is_used() {
                    content.push(place(i, j));
                }
                if cell.is_large() {
                    spans.push((i as i64, j as i64, cell.rows as i64, cell.columns as i64));
                }
            }
        }
        if starts.is_empty() {
            return Ok(Vec::new());
        }
        content.extend(self.covered.iter().filter(|(row, _)| *row < self.rows.len()).map(|(i, j)| place(*i, *j)));
        let (max_row, max_col) = place(self.rows.len() - 1, self.width - 1);
        let semantic_positions = starts.clone();
        let input = RegionInput {
            starts,
            content_points: content,
            content_rectangles: Vec::new(),
            semantic_positions,
            spans,
            max_row,
            max_col,
        };
        let found = select_regions(input, None, true, false).map_err(|e| Error::Unusable(e.into()))?;
        let kept = found.kept_indices.iter().map(|i| &found.regions[*i]);
        let bounds = kept.map(|r| [r.row_start, r.row_end, r.col_start, r.col_end].map(|n| n as usize));
        Ok(bounds.map(|bounds| self.cropped(bounds)).filter(|grid| !grid.rows.is_empty()).collect())
    }

    /// The text of a table that is just one cell with text.
    pub fn single_text(&self) -> Option<String> {
        let [row] = &self.rows[..] else { return None };
        let [Some(cell)] = &row[..] else { return None };
        if cell.is_large() || self.covered.contains(&(0, 0)) {
            return None;
        }
        let text = pyext::re!(r"\s*</p>\s*<p>\s*").sub("\n", &cell.html);
        let text = pyext::re!(r"<br\s*/?>").sub("\n", &text).replace("<p>", "").replace("</p>", "");
        if text.contains('<') {
            return None;
        }
        Some(strip(&soup::unescape(&text)).to_string()).filter(|text| !text.is_empty())
    }

    /// Empty if the table is.
    pub fn html(&self) -> String {
        if self.rows.is_empty() {
            return String::new();
        }
        let mut out = String::from("<table>");
        for (part, tag, rows) in
            [("thead", "th", 0..self.header_rows), ("tbody", "td", self.header_rows..self.rows.len())]
        {
            if rows.is_empty() {
                continue;
            }
            out += &format!("<{part}>");
            for i in rows {
                out += "<tr>";
                for (j, cell) in self.rows[i].iter().enumerate() {
                    if self.covered.contains(&(i, j)) {
                        continue;
                    }
                    out += &format!("<{tag}");
                    if let Some(cell) = cell {
                        if cell.rows > 1 {
                            out += &format!(" rowspan=\"{}\"", cell.rows);
                        }
                        if cell.columns > 1 {
                            out += &format!(" colspan=\"{}\"", cell.columns);
                        }
                        out += &format!(">{}</{tag}>", cell.html);
                    } else {
                        out += &format!("></{tag}>");
                    }
                }
                out += "</tr>";
            }
            out += &format!("</{part}>");
        }
        out + "</table>"
    }
}

/// The number of a column by its letters.
fn column(letters: &str) -> Option<usize> {
    let number = letters.bytes().take(8).fold(0, |n, c| n * 26 + usize::from(c.to_ascii_uppercase() - b'A') + 1);
    (letters.len() <= 5 && number <= MAX_CELLS).then(|| number - 1)
}

fn row(digits: &str) -> Option<usize> {
    digits.parse::<usize>().ok().filter(|n| *n <= MAX_CELLS).map(|n| n - 1)
}

/// The cells that an address like `Sheet.$A$1:.B2` names.
pub fn bounds(address: &str) -> Option<Bounds> {
    let all = pyext::re!(r"\$?([A-Za-z]+)\$?([1-9][0-9]*)").captures_all(address);
    let place = |found: Option<&_>| {
        let found: &pyext::re::Captures = found?;
        Some((row(&found[2])?, column(&found[1])?))
    };
    let ((top, left), (bottom, right)) = (place(all.first())?, place(all.last())?);
    Some([top.min(bottom), top.max(bottom), left.min(right), left.max(right)])
}

/// The cells around all of these.
pub fn union(all: impl Iterator<Item = Bounds>) -> Option<Bounds> {
    all.reduce(|a, b| [a[0].min(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].max(b[3])])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(rows: &str) -> Grid {
        let data = format!(r#"<t:table xmlns:t="{TABLE}" xmlns:o="{OFFICE}">{rows}</t:table>"#);
        let table = xml::parse(data.as_bytes()).unwrap();
        Grid::read(&table, &mut Budget::default(), |budget| budget, |_, cell| Ok(cell.full_text())).unwrap()
    }

    #[test]
    fn repeated_and_large_cells() {
        let grid = read(
            r#"<t:table-header-rows><t:table-row><t:table-cell t:number-columns-spanned="2">a</t:table-cell>
            <t:covered-table-cell/><t:table-cell t:number-columns-repeated="2">b</t:table-cell></t:table-row>
            </t:table-header-rows><t:table-row t:number-rows-repeated="2"><t:table-cell o:value-type="float"
            o:value="1234567"/><t:table-cell t:number-columns-repeated="1000"/></t:table-row>
            <t:table-row t:number-rows-repeated="1000000"><t:table-cell/></t:table-row>"#,
        );
        let row = "<tr><td>1.23457e+06</td><td></td><td></td><td></td></tr>";
        let head = "<thead><tr><th colspan=\"2\">a</th><th>b</th><th>b</th></tr></thead>";
        assert_eq!(grid.html(), format!("<table>{head}<tbody>{row}{row}</tbody></table>"));
        assert_eq!(grid.cropped([0, 0, 2, 2]).html(), "<table><thead><tr><th>b</th></tr></thead></table>");
    }

    #[test]
    fn addresses() {
        assert_eq!(bounds("Sheet.$B$3:.A1"), Some([0, 2, 0, 1]));
        assert_eq!(bounds("x"), None);
        assert_eq!(bounds("AAAAAA1"), None);
    }
}

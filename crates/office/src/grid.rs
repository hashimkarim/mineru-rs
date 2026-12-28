//! The tables in the sheets of a workbook: the port of `spreadsheet/`.
//!
//! Rows and columns are counted from 0.

mod content;
mod html;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use blocks::block::{Block, Content, Kind};
use blocks::span::push_text;
use docvortex_core::spreadsheet_regions::{
    ConnectedRegion, RegionInput, keep_maximal_by_semantic_sets, select_regions,
};

use crate::{Error, Result};
use content::{Bounds, Contents, Merged};
pub use html::Look;

/// How much text is added before the memory for it is checked again.
const TEXT_STEP: usize = 1 << 26;

/// All cells of tables that a workbook may have.
const MAX_CELLS: i64 = 1_000_000;

/// The same for a workbook of Excel 97.
pub const MAX_LEGACY_CELLS: i64 = 4_000_000;

/// The row and the column of a cell.
pub type Place = (i64, i64);

/// The first and last row, and the first and last column.
pub type Area = [i64; 4];

/// Tables, and the places where they begin.
pub type Tables = Vec<(Place, Block)>;

/// A part of a text with its look, if it has one of its own.
pub struct Run {
    pub text: String,
    pub look: Look,
}

pub enum Text {
    Plain(String),
    Rich(Vec<Run>),
}

impl Text {
    pub fn plain(&self) -> std::borrow::Cow<'_, str> {
        match self {
            Self::Plain(text) => text.into(),
            Self::Rich(runs) => runs.iter().map(|run| run.text.as_str()).collect::<String>().into(),
        }
    }
}

pub struct Cell {
    pub text: Rc<Text>,
    pub link: Option<Rc<str>>,
}

#[derive(Default)]
pub struct Sheet {
    /// The cells that have a value.
    pub cells: BTreeMap<Place, Cell>,
    pub merged: Vec<Area>,
    /// What stands in the place of cells whose value names a picture.
    pub pictures: HashMap<Place, String>,
    /// Pictures and formulas over cells, as HTML.
    pub media: BTreeMap<Place, Vec<String>>,
    /// LaTeX.
    pub formulas: BTreeMap<Place, Vec<String>>,
}

fn is_blank(text: &str) -> bool {
    pyext::strip(text).is_empty()
}

impl Sheet {
    /// Whether a cell shows anything.
    fn is_shown(&self, place: Place) -> bool {
        let has_text = match self.pictures.get(&place) {
            Some(picture) => !is_blank(picture),
            None => self.cells.get(&place).is_some_and(|cell| !is_blank(&cell.text.plain())),
        };
        has_text
            || self.media.get(&place).is_some_and(|media| media.iter().any(|media| !is_blank(media)))
            || self.formulas.contains_key(&place)
    }
}

/// A cell of a table.
struct Shown {
    row: i64,
    column: i64,
    rows: i64,
    columns: i64,
    text: String,
    is_html: bool,
    media: Vec<String>,
    formulas: Vec<String>,
    source: Place,
}

impl Shown {
    fn new(sheet: &Sheet, at: Place, source: Place, [rows, columns]: [i64; 2]) -> Self {
        let (mut text, mut is_html) = (String::new(), false);
        let mut media = Vec::new();
        match (sheet.pictures.get(&source), sheet.cells.get(&source)) {
            (Some(picture), _) => media.extend(Some(picture.clone()).filter(|picture| !picture.is_empty())),
            (None, Some(cell)) => (text, is_html) = cell.html(),
            (None, None) => {}
        }
        media.extend(sheet.media.get(&source).into_iter().flatten().cloned());
        let formulas = sheet.formulas.get(&source).cloned().unwrap_or_default();
        Self { row: at.0, column: at.1, rows, columns, text, is_html, media, formulas, source }
    }

    fn has_content(&self) -> bool {
        !is_blank(&self.text) || self.media.iter().any(|media| !is_blank(media)) || !self.formulas.is_empty()
    }

    fn is_plain(&self) -> bool {
        self.rows == 1 && self.columns == 1 && self.media.is_empty() && !self.is_html && self.formulas.is_empty()
    }
}

struct Table {
    /// Its first cell in the sheet.
    at: Place,
    rows: i64,
    columns: i64,
    cells: Vec<Shown>,
}

impl Table {
    fn block(&self) -> Block {
        if let [cell] = &self.cells[..]
            && cell.is_plain()
        {
            let mut spans = Vec::new();
            push_text(&mut spans, &cell.text, Default::default());
            return Block::new(Kind::Text, None, Content::Spans(spans));
        }
        Block::new(Kind::Table, None, Content::Plain(self.html()))
    }
}

/// Finds tables in the sheets of a workbook, up to a number of cells in all.
pub struct Projector {
    limit: i64,
    used: i64,
    /// The bytes of all texts, and up to where there was room for them.
    bytes: usize,
    checked: usize,
}

impl Default for Projector {
    fn default() -> Self {
        Self::up_to(MAX_CELLS)
    }
}

impl Projector {
    pub fn up_to(limit: i64) -> Self {
        Self { limit, used: 0, bytes: 0, checked: 0 }
    }

    pub fn check(&self, cells: i64) -> Result<()> {
        if self.used > self.limit - cells {
            return Err(Error::Limit(format!("the tables have more than {} cells", self.limit)));
        }
        Ok(())
    }

    fn charge(&mut self, cells: i64) -> Result<()> {
        self.check(cells)?;
        self.used += cells;
        Ok(())
    }

    /// A long text that many cells share takes room in each of them.
    fn weigh(&mut self, cell: &Shown) -> Result<()> {
        self.bytes += cell.text.len() + cell.media.iter().map(String::len).sum::<usize>();
        if self.bytes > self.checked {
            self.checked = self.bytes + TEXT_STEP;
            cores::memory::check(self.checked).map_err(Error::Limit)?;
        }
        Ok(())
    }

    /// The tables, and all cells in them.
    pub fn tables(&mut self, sheet: &Sheet) -> Result<(Tables, HashSet<Place>)> {
        let contents = Contents::new(sheet);
        if contents.rows.is_empty() {
            return Ok(Default::default());
        }
        let bounds = contents.bounds();
        let merged = Merged::new(contents.merged.iter().copied());
        let regions = regions(sheet, &bounds, &merged)?;
        let mut tables = Vec::new();
        for region in &regions {
            tables.push(self.table(sheet, &contents, &merged, region)?);
        }
        let places = |table: &Table| -> Vec<Place> {
            table.cells.iter().filter(|cell| cell.has_content()).map(|cell| cell.source).collect()
        };
        let kept = keep_maximal_by_semantic_sets(&tables.iter().map(places).collect::<Vec<_>>());
        let kept: Vec<&Table> = kept.iter().map(|i| &tables[*i]).collect();
        let used = kept.iter().flat_map(|table| table.cells.iter().map(|cell| cell.source)).collect();
        Ok((kept.iter().map(|table| (table.at, table.block())).collect(), used))
    }

    fn table(
        &mut self,
        sheet: &Sheet,
        contents: &Contents,
        merged: &Merged,
        region: &ConnectedRegion,
    ) -> Result<Table> {
        let [bottom, right] = contents.end_of(region, merged);
        let merged = contents.merged_until(bottom, right).unwrap_or(merged);
        let (top, left) = (region.row_start, region.col_start);
        let [rows, columns] = [bottom - top + 1, right - left + 1];
        self.charge(rows.saturating_mul(columns))?;
        let mut cells = Vec::new();
        for row in top..=bottom {
            for column in left..=right {
                if merged.is_hidden(row, column) {
                    continue;
                }
                let [down, across] = merged.span(row, column);
                let size = [down.min(bottom - row + 1), across.min(right - column + 1)];
                let cell = Shown::new(sheet, (row - top, column - left), (row, column), size);
                self.weigh(&cell)?;
                cells.push(cell);
            }
        }
        Ok(Table { at: (top, left), rows, columns, cells })
    }

    /// The HTML of a table of only these rows and columns.
    pub fn selection(&mut self, sheet: &Sheet, rows: &[i64], columns: &[i64]) -> Result<String> {
        self.charge((rows.len() as i64).saturating_mul(columns.len() as i64))?;
        let within = |all: &[i64], first: i64, last: i64| {
            let from = all.partition_point(|at| *at < first);
            all[from..].partition_point(|at| *at <= last) + from
        };
        let mut hidden = HashSet::new();
        let mut spans = HashMap::new();
        for &[top, bottom, left, right] in &sheet.merged {
            let (Ok(row), Ok(column)) = (rows.binary_search(&top), columns.binary_search(&left)) else { continue };
            let below = &rows[row..within(rows, top, bottom)];
            let beside = &columns[column..within(columns, left, right)];
            spans.insert((top, left), [below.len() as i64, beside.len() as i64]);
            let places = below.iter().flat_map(|row| beside.iter().map(move |column| (*row, *column)));
            hidden.extend(places.skip(1));
        }
        let mut cells = Vec::new();
        for (y, row) in rows.iter().enumerate() {
            for (x, column) in columns.iter().enumerate() {
                let source = (*row, *column);
                if !hidden.contains(&source) {
                    let size = spans.get(&source).copied().unwrap_or([1, 1]);
                    let cell = Shown::new(sheet, (y as i64, x as i64), source, size);
                    self.weigh(&cell)?;
                    cells.push(cell);
                }
            }
        }
        let at = (rows[0], columns[0]);
        Ok(Table { at, rows: rows.len() as i64, columns: columns.len() as i64, cells }.html())
    }
}

/// The parts of a sheet that belong together.
fn regions(sheet: &Sheet, bounds: &Bounds, merged: &Merged) -> Result<Vec<ConnectedRegion>> {
    let [last_row, last_column] = [bounds.bottom, bounds.right];
    let is_inside = |place: &Place| (0..=last_row).contains(&place.0) && (0..=last_column).contains(&place.1);
    let points: Vec<Place> = sheet.cells.keys().copied().filter(is_inside).collect();
    let is_after = |place: &Place| place.0 >= bounds.top && place.1 >= bounds.left;
    let mut shown: HashSet<Place> = points.iter().copied().collect();
    shown.extend(sheet.media.keys().chain(sheet.formulas.keys()).copied().filter(is_inside));
    let input = RegionInput {
        starts: points.iter().copied().filter(is_after).collect(),
        content_rectangles: merged.rectangles(last_row, last_column),
        semantic_positions: shown.into_iter().filter(|place| sheet.is_shown(*place)).collect(),
        spans: merged.spans().filter(|(row, column, ..)| is_inside(&(*row, *column))).collect(),
        content_points: points,
        max_row: last_row,
        max_col: last_column,
    };
    let selection = select_regions(input, None, false, false).map_err(|e| Error::Unusable(e.into()))?;
    Ok(selection.regions)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sheet(cells: &[(Place, &str)], merged: &[Area]) -> Sheet {
        let cell = |text: &str| Cell { text: Rc::new(Text::Plain(text.into())), link: None };
        let cells = cells.iter().map(|(place, text)| (*place, cell(text))).collect();
        Sheet { cells, merged: merged.to_vec(), ..Sheet::default() }
    }

    #[test]
    fn tables_and_single_cells() {
        let sheet = sheet(&[((0, 0), "a"), ((0, 1), "b<"), ((1, 0), "c"), ((9, 9), "alone")], &[[1, 1, 0, 1]]);
        let (tables, used) = Projector::default().tables(&sheet).unwrap();
        assert_eq!(tables.len(), 2);
        assert_eq!(tables[0].0, (0, 0));
        assert_eq!(
            tables[0].1.plain(),
            "<table>\n  <tr>\n    <th><p>a</p></th>\n    <th><p>b&lt;</p></th>\n  </tr>\n  <tr>\n    \
             <td colspan=\"2\"><p>c</p></td>\n  </tr>\n</table>"
        );
        assert_eq!((tables[1].1.kind, tables[1].1.plain().as_str()), (Kind::Text, "alone"));
        assert_eq!(used.len(), 4);
    }

    #[test]
    fn long_merged_cells_are_cut() {
        let sheet = sheet(&[((0, 0), "a"), ((0, 1), "b"), ((1, 1), "c")], &[[0, 5000, 0, 0]]);
        let (tables, _) = Projector::default().tables(&sheet).unwrap();
        assert!(tables[0].1.plain().contains("<th rowspan=\"2\"><p>a</p></th>"));
    }

    #[test]
    fn too_many_cells() {
        let mut projector = Projector::default();
        assert!(projector.charge(MAX_CELLS).is_ok());
        assert!(matches!(projector.charge(1), Err(Error::Limit(_))));
    }
}

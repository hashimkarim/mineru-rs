//! Excel files of 1993 to 2003 (XLS): the port of `xls/`.

pub mod charts;
mod formats;
mod parser;
mod records;

use std::collections::{BTreeMap, HashMap};
use std::rc::Rc;

use blocks::block::{Block, Content, Image, Kind, Picture};
use blocks::span::Span;
use pack::ole::Ole;
use pyext::log::Logger;

use crate::grid::{self, Area, Look as Style, MAX_LEGACY_CELLS, Projector, Run, Text};
use crate::legacy::limit;
use crate::{Error, Pages, Result, sheet, wrong};
use parser::{Sheet, Workbook};

const LOG: Logger = Logger("office");

/// The most characters that openpyxl puts in a cell.
const MAX_TEXT: usize = 32_767;

/// A text, and the parts of it with a look of their own: their first and last
/// characters.
#[derive(Clone, Default)]
struct RichText {
    text: String,
    runs: Vec<(usize, usize, Style)>,
}

impl From<String> for RichText {
    fn from(text: String) -> Self {
        Self { text, runs: Vec::new() }
    }
}

impl From<&str> for RichText {
    fn from(text: &str) -> Self {
        text.to_string().into()
    }
}

impl From<RichText> for Text {
    fn from(from: RichText) -> Self {
        if from.runs.is_empty() {
            return Self::Plain(pyext::slice(&from.text, 0, MAX_TEXT).to_string());
        }
        let count = pyext::len(&from.text);
        let ends = from.runs.iter().flat_map(|(start, end, _)| [*start, *end]);
        let mut places: Vec<usize> = ends.map(|at| at.min(count)).chain([0, count]).collect();
        places.sort_unstable();
        places.dedup();
        let mut chars = from.text.chars();
        let run = |ends: &[usize]| {
            let own = from.runs.iter().find(|(start, end, _)| (*start..*end).contains(&ends[0]));
            let text = chars.by_ref().take(ends[1] - ends[0]).collect();
            Run { text, look: own.map(|(.., look)| *look).unwrap_or_default() }
        };
        Self::Rich(places.windows(2).map(run).collect())
    }
}

/// A sheet as openpyxl would have it.
struct Page {
    title: String,
    is_visible: bool,
    sheet: grid::Sheet,
    pictures: Vec<(grid::Place, Picture)>,
    formulas: Vec<(grid::Place, String)>,
    charts: Vec<parser::Chart>,
}

/// The sheets of a workbook with their final titles.
struct Book {
    pages: Vec<Page>,
    projector: Projector,
}

fn merge(sheet: &mut grid::Sheet, area: Area) {
    let [top, bottom, left, right] = area;
    for row in top..=bottom {
        let covered: Vec<grid::Place> = sheet.cells.range((row, left)..=(row, right)).map(|(at, _)| *at).collect();
        for at in covered.iter().filter(|at| **at != (top, left)) {
            sheet.cells.remove(at);
        }
    }
    let is_inside = |[a, b, c, d]: &Area| *a <= top && bottom <= *b && *c <= left && right <= *d;
    if !sheet.merged.iter().any(is_inside) {
        sheet.merged.push(area);
    }
}

impl Book {
    fn new(book: Workbook) -> Result<Self> {
        let mut titles = Vec::new();
        let mut pages = Vec::new();
        let mut covered = 0;
        for from in book.sheets {
            let title = sheet::free_title(&titles, &from.name)?;
            titles.push(title.clone());
            let Sheet { is_visible, cells, merged, pictures, formulas, charts, .. } = from;
            let cell = |(at, cell): (grid::Place, parser::Cell)| {
                (at, grid::Cell { text: Rc::new(cell.text.into()), link: cell.link.map(Rc::from) })
            };
            let mut sheet = grid::Sheet { cells: cells.into_iter().map(cell).collect(), ..grid::Sheet::default() };
            for area in merged {
                covered += (area[1] - area[0] + 1) * (area[3] - area[2] + 1);
                if covered > MAX_LEGACY_CELLS {
                    return limit("the merged cells of a workbook are too large");
                }
                merge(&mut sheet, area);
            }
            let named = sheet.cells.iter().filter(|(_, cell)| cell.text.plain().contains("DISPIMG"));
            sheet.pictures = named.map(|(at, _)| (*at, String::new())).collect();
            pages.push(Page { title, is_visible, sheet, pictures, formulas, charts });
        }
        Ok(Self { pages, projector: Projector::up_to(MAX_LEGACY_CELLS) })
    }

    /// Some rows and columns of a sheet as HTML.
    fn selection(&mut self, title: &str, rows: &[i64], columns: &[i64]) -> Result<Option<String>> {
        match self.pages.iter().find(|page| page.title == title) {
            Some(page) if !rows.is_empty() && !columns.is_empty() => {
                self.projector.selection(&page.sheet, rows, columns).map(Some)
            }
            _ => Ok(None),
        }
    }

    /// The blocks of a sheet.
    fn blocks(&mut self, i: usize) -> Result<Vec<Block>> {
        let page = &mut self.pages[i];
        let mut media: BTreeMap<_, Vec<String>> = BTreeMap::new();
        for (at, picture) in &page.pictures {
            media.entry(*at).or_default().push(format!("<img src=\"{}\" />", picture.uri()));
        }
        page.sheet.media = media;
        for (at, latex) in &page.formulas {
            page.sheet.formulas.entry(*at).or_default().push(latex.clone());
        }
        let page = &self.pages[i];
        let (tables, used) = self.projector.tables(&page.sheet)?;
        let mut out: Vec<(grid::Place, usize, Block)> =
            tables.into_iter().enumerate().map(|(i, (at, block))| (at, i, block)).collect();
        for (i, chart) in page.charts.iter().enumerate() {
            let html = match &chart.source {
                Some([rows, columns]) => self.projector.selection(&page.sheet, rows, columns)?,
                None => String::new(),
            };
            let mut block = Block::new(Kind::Chart, None, Content::Plain(html));
            block.image = Image { inline: chart.preview.clone(), ..Image::default() };
            out.push((chart.at, 10_000 + i, block));
        }
        for (i, (at, latex)) in page.formulas.iter().enumerate().filter(|(_, (at, _))| !used.contains(at)) {
            out.push((*at, 20_000 + i, Block::new(Kind::Equation, None, Content::Plain(latex.clone()))));
        }
        out.sort_by_key(|(at, order, _)| (*at, *order));
        let mut out: Vec<Block> = out.into_iter().map(|(.., block)| block).collect();
        for (_, picture) in page.pictures.iter().filter(|(at, _)| !used.contains(at)) {
            let mut block = Block::new(Kind::Image, None, Content::Plain(String::new()));
            block.image = Image { inline: Some(picture.clone()), ..Image::default() };
            out.push(block);
        }
        Ok(out)
    }
}

/// The formulas in embedded objects, by their storages in small letters.
fn natives(file: &Ole) -> Result<HashMap<String, String>> {
    let mut out = HashMap::new();
    for name in file.names() {
        let lower = name.to_lowercase();
        let Some(storage) = lower.strip_suffix("/equation native") else { continue };
        if !pyext::re!(r"^mbd[0-9a-f]{8}$").is_match(storage) {
            continue;
        }
        let data = file.read(name)?.unwrap_or_default();
        match equations::from_native(&data).map_err(|e| Error::Limit(e.0))? {
            Some(latex) => drop(out.insert(storage.to_string(), latex)),
            None => LOG.warning(&format!("the formula in {storage} cannot be read")),
        }
    }
    Ok(out)
}

fn read(data: &[u8]) -> Result<Pages> {
    let file = Ole::open(data)?;
    if file.has("EncryptionInfo") || file.has("EncryptedPackage") {
        return wrong("the workbook has a password");
    }
    let name = if file.has("Workbook") { "Workbook" } else { "Book" };
    let Some(stream) = file.read(name)? else { return wrong("the file has no workbook") };
    let mut model = parser::parse(&stream, &natives(&file)?)?;

    let charts = std::mem::take(&mut model.charts);
    // Where each sheet comes, and its first name: its title may be another one.
    let places: Vec<(i64, String)> =
        model.sheets.iter().filter(|sheet| sheet.is_visible).map(|sheet| (sheet.order, sheet.name.clone())).collect();
    let mut book = Book::new(model)?;
    let mut by_title = HashMap::new();
    let mut last = None;
    for i in (0..book.pages.len()).filter(|i| book.pages[*i].is_visible).collect::<Vec<_>>() {
        by_title.insert(book.pages[i].title.clone(), book.blocks(i)?);
        last = Some(i);
    }
    // Python shows what is over the last sheet in all sheets of charts.
    let last = last.map(|i| (book.pages[i].sheet.media.clone(), book.pages[i].sheet.formulas.clone()));
    let (media, formulas) = last.unwrap_or_default();
    let mut pages = Vec::new();
    for (order, name) in places {
        // Sheets with the same name all show the first one.
        let blocks = by_title.get(&name).cloned().unwrap_or_default();
        pages.push((order, false, name, blocks));
    }
    for chart in charts.into_iter().filter(|chart| chart.is_visible) {
        let mut blocks = Vec::new();
        if let Some((source, rows, columns)) = &chart.source {
            for page in book.pages.iter_mut().filter(|page| page.title == *source) {
                (page.sheet.media, page.sheet.formulas) = (media.clone(), formulas.clone());
            }
            let html = book.selection(source, rows, columns)?;
            blocks.extend(html.map(|html| Block::new(Kind::Chart, None, Content::Plain(html))));
        }
        pages.push((chart.order, true, chart.name, blocks));
    }
    pages.sort_by_key(|(order, is_chart, ..)| (*order, *is_chart));

    let has_titles = pages.iter().filter(|(.., blocks)| !blocks.is_empty()).count() > 1;
    let mut counts: HashMap<String, usize> = HashMap::new();
    for (_, _, name, _) in pages.iter().filter(|(_, is_chart, ..)| !is_chart) {
        *counts.entry(name.clone()).or_default() += 1;
    }
    let finish = |(_, is_chart, name, mut blocks): (i64, bool, String, Vec<Block>)| {
        if has_titles && !blocks.is_empty() {
            // Such sheets get the titles of all of them.
            let count = if is_chart { 1 } else { counts[&name] };
            let mut title = Block::new(Kind::ParagraphTitle, None, Content::Spans(vec![Span::text(name)]));
            title.level = Some(2);
            blocks.splice(0..0, std::iter::repeat_n(title, count));
        }
        blocks
    };
    Ok(pages.into_iter().map(finish).collect())
}

/// The blocks of each visible sheet.
pub fn convert(data: &[u8]) -> Result<Pages> {
    read(data).map_err(|e| Error::Unusable(e.to_string()))
}

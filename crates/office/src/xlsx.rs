//! Excel files (XLSX): the port of `xlsx/`.

mod book;
mod budget;
mod drawings;
mod parts;

use std::collections::{BTreeMap, HashMap, HashSet};

use blocks::block::{Block, Content, Image, Kind, Picture};
use blocks::span::Span;
use equations::Objects;
use equations::picture::Pictures;
use pack::{Zip, path};
use pyext::log::Logger;
use xml::tree::Tree;

use crate::grid::{Place, Projector};
use crate::sheet::{R, area};
use crate::{Error, Pages, Result, formulas_of, image, int};
use book::{Book, Page};
use drawings::Chart;

const LOG: Logger = Logger("office");
const DRAWING: &str = "http://schemas.openxmlformats.org/drawingml/2006/spreadsheetDrawing";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
/// Pictures inside of cells, a feature of WPS Office.
const CELL_IMAGES: &str = "http://www.wps.cn/officeDocument/2017/etCustomData";
const RELATIONS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";

/// What is not at any cell comes last.
const NOWHERE: Place = (1_000_000_000, 1_000_000_000);

/// A picture over a sheet, or the formula that it shows.
struct Shown {
    at: Option<Place>,
    latex: Option<String>,
    picture: Option<Picture>,
    order: usize,
}

/// The formulas in the drawing of a sheet, and the shapes that they are in.
#[derive(Default)]
struct Written {
    formulas: Vec<(Place, String)>,
    shapes: HashSet<String>,
}

fn plain(kind: Kind, text: String) -> Block {
    Block::new(kind, None, Content::Plain(text))
}

fn picture_block(picture: Picture) -> Block {
    let mut block = plain(Kind::Image, String::new());
    block.image = Image { inline: Some(picture), ..Image::default() };
    block
}

fn img(picture: &Picture) -> String {
    format!("<img src=\"{}\" />", picture.uri())
}

/// Ranges of rows or columns that overlap or touch as one.
fn joined(mut ranges: Vec<[i64; 2]>) -> Vec<[i64; 2]> {
    ranges.sort_unstable();
    let mut out: Vec<[i64; 2]> = Vec::new();
    for [start, end] in ranges {
        match out.last_mut().filter(|last| start <= last[1] + 1) {
            Some(last) => last[1] = last[1].max(end),
            None => out.push([start, end]),
        }
    }
    out
}

/// The rows and columns of the areas that a chart shows, counted from 0.
/// `None` if some are not in this sheet.
fn axes(chart: &Chart, title: &str) -> Option<[Vec<[i64; 2]>; 2]> {
    let pattern = pyext::re!(
        r"^(?:'((?:[^']|'')*)'|([^'^ !]*))!([$]?(?:[A-Za-z]{1,3})?[$]?(?:\d+)?(?::[$]?(?:[A-Za-z]{1,3})?[$]?(?:\d+)?)?)"
    );
    let (mut rows, mut columns) = (Vec::new(), Vec::new());
    for formula in &chart.formulas {
        let found = pattern.captures(formula)?;
        let text = |i| found.get(i).map_or("", |m| m.as_str());
        let name = Some(text(1)).filter(|name| !name.is_empty()).unwrap_or(text(2));
        let area = area(text(3)).filter(|_| name == title)?;
        let ([Some(top), Some(bottom)], [Some(left), Some(right)]) = (area.rows, area.columns) else { return None };
        if !(1 <= top && top <= bottom && bottom <= 1_048_576 && left <= right && right <= 16_384) {
            return None;
        }
        rows.push([top - 1, bottom - 1]);
        columns.push([left - 1, right - 1]);
    }
    (!rows.is_empty()).then(|| [joined(rows), joined(columns)])
}

struct Reader<'a> {
    zip: &'a Zip<'a>,
    parts: Vec<(String, String)>,
    projector: Projector,
    objects: Objects,
    pictures: Pictures,
    /// The parts of the pictures in cells by their names, once they are known.
    cell_images: Option<HashMap<String, String>>,
    made: HashMap<String, String>,
}

impl Reader<'_> {
    fn written(&self, page: &Page) -> Result<Written> {
        let mut out = Written::default();
        let Some(target) = &page.drawing else { return Ok(out) };
        let own = match target.strip_prefix('/') {
            Some(target) => target.to_string(),
            None if target.starts_with("../") => target.replace("../", "xl/"),
            None => format!("xl/worksheets/{target}"),
        };
        let other = format!("xl/drawings/{}", target.rsplit('/').next().unwrap_or_default());
        let Some(name) = [own, other].into_iter().find(|name| self.zip.has(name)) else { return Ok(out) };
        let Some(tree) = self.zip.read(&name).ok().and_then(|data| xml::parse(&data).ok()).map(Tree::from) else {
            return Ok(out);
        };
        for kind in ["twoCellAnchor", "oneCellAnchor"] {
            for anchor in tree.root().below().filter(|node| node.is(DRAWING, kind)) {
                let Some(from) = anchor.child(DRAWING, "from") else { continue };
                let (Some(column), Some(row)) = (from.child(DRAWING, "col"), from.child(DRAWING, "row")) else {
                    continue;
                };
                let (Some(row), Some(column)) = (int(row.text()), int(column.text())) else {
                    LOG.warning("a formula of a sheet has no place");
                    return Ok(out);
                };
                let found = formulas_of(anchor);
                if !found.is_empty() {
                    let names = anchor.below().filter(|node| node.is(DRAWING, "cNvPr"));
                    out.shapes.extend(names.filter_map(|node| node.attr("id")).map(String::from));
                }
                out.formulas.extend(found.into_iter().map(|latex| ((row, column), latex)));
            }
        }
        Ok(out)
    }

    fn show(&mut self, data: &[u8], name: &str, kind: &str) -> Result<Option<(Option<String>, Option<Picture>)>> {
        let latex = self.pictures.formula(data, name, kind).ok().flatten();
        let picture = image::convert(data, name, kind, &mut self.pictures)?;
        Ok((latex.is_some() || picture.is_some()).then_some((latex, picture)))
    }

    /// The pictures over a sheet, from the package itself and then as
    /// openpyxl finds them.
    fn shown(&mut self, page: &mut Page, part: Option<&str>) -> Result<Vec<Shown>> {
        let mut out = Vec::new();
        let mut known: HashSet<(Option<Place>, Vec<u8>)> = HashSet::new();
        for found in part.map_or(Ok(Vec::new()), |part| parts::pictures(self.zip, part))? {
            if known.contains(&(found.at, found.data.clone())) {
                continue;
            }
            if let Some((latex, picture)) = self.show(&found.data, &found.part, "")? {
                out.push(Shown { at: found.at, latex, picture, order: found.order });
            }
            known.insert((found.at, found.data));
        }
        for (i, found) in std::mem::take(&mut page.drawings.pictures).into_iter().enumerate() {
            let key = (found.at, found.data);
            if known.contains(&key) {
                continue;
            }
            let kind = pictures::format(&key.1).map(|kind| format!("image/{}", kind.to_lowercase()));
            if let Ok(Some((latex, picture))) = self.show(&key.1, "", &kind.unwrap_or_default()) {
                out.push(Shown { at: found.at, latex, picture, order: 10_000 + i });
            }
            known.insert(key);
        }
        Ok(out)
    }

    fn cell_images(&self) -> Option<HashMap<String, String>> {
        let read = |name: &str| xml::parse(&self.zip.read(name).ok()?).ok();
        let (names, relations) = (read("xl/cellimages.xml")?, read("xl/_rels/cellimages.xml.rels")?);
        let mut by_id = HashMap::new();
        for e in names.descendants().filter(|e| e.is(CELL_IMAGES, "cellImage")) {
            let find = |ns: &str, name: &str| e.descendants().find(|e| e.is(ns, name));
            let name = find(DRAWING, "cNvPr").and_then(|e| e.attr("name")).filter(|name| !name.is_empty());
            let id = find(A, "blip").and_then(|e| e.attr_ns(R, "embed")).filter(|id| !id.is_empty());
            if let (Some(name), Some(id)) = (name, id) {
                by_id.insert(id, name);
            }
        }
        let mut out = HashMap::new();
        for e in relations.all(RELATIONS, "Relationship") {
            let target = e.attr("Target").filter(|target| !target.is_empty());
            if let (Some(name), Some(target)) = (e.attr("Id").and_then(|id| by_id.get(id)), target) {
                out.insert(name.to_string(), target.to_string());
            }
        }
        Some(out)
    }

    /// What stands in a cell with the formula `DISPIMG`. Empty if its picture
    /// is not there.
    fn cell_image(&mut self, text: &str) -> String {
        let Some(id) = pyext::re!(r#""([^"]+)""#).captures(text).and_then(|found| found.get(1)) else {
            return String::new();
        };
        if self.cell_images.is_none() {
            self.cell_images = Some(self.cell_images().unwrap_or_default());
        }
        let target = self.cell_images.as_ref().and_then(|known| known.get(id.as_str()));
        let name = path::normalize(&path::join("xl", target.map_or("", String::as_str)));
        if let Some(known) = self.made.get(&name) {
            return known.clone();
        }
        let Some(data) = Some(&name).filter(|name| self.zip.has(name)).and_then(|name| self.zip.read(name).ok()) else {
            LOG.warning("the picture of a cell is lost");
            return String::new();
        };
        let out = match self.show(&data, &name, "") {
            Ok(Some((Some(latex), _))) if !latex.is_empty() => format!("<eq>{latex}</eq>"),
            Ok(Some((_, Some(picture)))) => img(&picture),
            _ => String::new(),
        };
        self.made.insert(name, out.clone());
        out
    }

    fn page(&mut self, mut page: Page) -> Result<Vec<Block>> {
        let written = self.written(&page)?;
        let part = self.parts.iter().find(|(title, _)| *title == page.title).map(|(_, part)| part.clone());
        let part = part.as_deref();
        let formulas =
            part.map(|part| parts::formulas(self.zip, part, &mut self.objects, &mut self.pictures)).transpose()?;
        // Shapes with a formula of their own do not need the object too.
        let is_double = |formula: &parts::Formula| formula.shape.as_ref().is_some_and(|id| written.shapes.contains(id));
        let formulas = formulas.unwrap_or_default();
        let mut shown = self.shown(&mut page, part)?;
        shown.retain(|shown| {
            let is_same =
                |formula: &parts::Formula| formula.at.is_some() && formula.at == shown.at && formula.preview.is_some();
            !formulas.iter().any(|formula| is_same(formula) && formula.preview == shown.picture)
        });
        let formulas: Vec<parts::Formula> = formulas.into_iter().filter(|formula| !is_double(formula)).collect();

        let sheet = &mut page.sheet;
        for (at, latex) in &written.formulas {
            sheet.formulas.entry(*at).or_default().push(latex.clone());
        }
        let mut media: BTreeMap<Place, Vec<String>> = BTreeMap::new();
        for shown in &shown {
            let latex = shown.latex.as_ref().filter(|latex| !latex.is_empty());
            let html = latex.map(|latex| format!("<eq>{latex}</eq>")).or(shown.picture.as_ref().map(img));
            if let (Some(at), Some(html)) = (shown.at, html) {
                media.entry(at).or_default().push(html);
            }
        }
        for formula in &formulas {
            let Some(at) = formula.at else { continue };
            match (&formula.latex, &formula.preview) {
                (Some(latex), _) => sheet.formulas.entry(at).or_default().push(latex.clone()),
                (None, Some(preview)) => media.entry(at).or_default().push(img(preview)),
                (None, None) => {}
            }
        }
        sheet.media = media;
        let named: Vec<(Place, String)> = {
            let texts = sheet.cells.iter().map(|(at, cell)| (*at, cell.text.plain()));
            texts.filter(|(_, text)| text.contains("DISPIMG")).map(|(at, text)| (at, text.into_owned())).collect()
        };
        for (at, text) in named {
            sheet.pictures.insert(at, self.cell_image(&text));
        }

        let sheet = &page.sheet;
        let (tables, used) = self.projector.tables(sheet)?;
        let mut out: Vec<(Place, usize, Block)> =
            tables.into_iter().enumerate().map(|(i, (at, block))| (at, i, block)).collect();
        for (i, chart) in page.drawings.charts.iter().enumerate() {
            let Some([rows, columns]) = axes(chart, &page.title) else { continue };
            let count = |ranges: &[[i64; 2]]| ranges.iter().map(|[start, end]| end - start + 1).sum::<i64>();
            self.projector.check(count(&rows).saturating_mul(count(&columns)))?;
            let [rows, columns] =
                [rows, columns].map(|all| all.into_iter().flat_map(|[a, b]| a..=b).collect::<Vec<_>>());
            let html = self.projector.selection(sheet, &rows, &columns)?;
            out.push((chart.at.unwrap_or(NOWHERE), 10_000 + i, plain(Kind::Chart, html)));
        }
        let is_free = |at: Option<Place>| at.is_none_or(|at| !used.contains(&at));
        for (i, (at, latex)) in written.formulas.into_iter().enumerate().filter(|(_, (at, _))| is_free(Some(*at))) {
            out.push((at, 15_000 + i, plain(Kind::Equation, latex)));
        }
        for formula in formulas.into_iter().filter(|formula| is_free(formula.at)) {
            let block = formula.latex.map(|latex| plain(Kind::Equation, latex));
            let block = block.or(formula.preview.map(picture_block));
            out.extend(block.map(|block| (formula.at.unwrap_or(NOWHERE), 20_000 + formula.order, block)));
        }
        let mut last = Vec::new();
        for shown in shown.into_iter().filter(|shown| is_free(shown.at)) {
            match shown.latex.filter(|latex| !latex.is_empty()) {
                Some(latex) => {
                    let block = plain(Kind::Equation, latex);
                    out.push((shown.at.unwrap_or(NOWHERE), 25_000 + shown.order, block));
                }
                None => last.extend(shown.picture.map(picture_block)),
            }
        }
        out.sort_by_key(|(at, order, _)| (*at, *order));
        Ok(out.into_iter().map(|(.., block)| block).chain(last).collect())
    }
}

/// Whether every member of a package can be read.
fn check_members(zip: &Zip) -> Result<()> {
    zip.entries.iter().try_for_each(|entry| zip.read_entry(entry).map(drop)).map_err(unusable)
}

fn unusable(e: Error) -> Error {
    if let Error::Limit(_) = e { e } else { Error::Unusable(e.to_string()) }
}

fn read(zip: &Zip) -> Result<Pages> {
    let parts = parts::sheets(zip)?;
    for (_, part) in &parts {
        // Python writes such a file again before openpyxl reads it.
        if parts::has_objects(zip, part)? {
            check_members(zip)?;
            break;
        }
    }
    let mut reader = Reader {
        zip,
        parts,
        projector: Projector::default(),
        objects: Objects::default(),
        pictures: Pictures::default(),
        cell_images: None,
        made: HashMap::new(),
    };
    let mut pages = Vec::new();
    Book::open(zip)?.each(|page| {
        if page.is_visible {
            let title = page.title.clone();
            pages.push((title, reader.page(page)?));
        }
        Ok(())
    })?;
    let has_titles = pages.iter().filter(|(_, blocks)| !blocks.is_empty()).count() > 1;
    let finish = |(title, mut blocks): (String, Vec<Block>)| {
        if has_titles && !blocks.is_empty() {
            let mut block = Block::new(Kind::ParagraphTitle, None, Content::Spans(vec![Span::text(title)]));
            block.level = Some(2);
            blocks.insert(0, block);
        }
        blocks
    };
    Ok(pages.into_iter().map(finish).collect())
}

/// The blocks of each visible sheet.
pub fn convert(data: &[u8]) -> Result<Pages> {
    let zip = Zip::open(data).map_err(unusable)?;
    budget::check(&zip)?;
    // Python tries to repair the file then, and reads all of it for that.
    read(&zip).map_err(|e| match e {
        Error::Limit(_) => e,
        e => check_members(&zip).err().unwrap_or(e),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn areas_of_charts() {
        let chart = |formulas: &[&str]| Chart { at: None, formulas: formulas.iter().map(|f| f.to_string()).collect() };
        let found = axes(&chart(&["Data!$A$2:$A$4", "'Data'!$C$5", "Data!B2:B4"]), "Data");
        assert_eq!(found, Some([vec![[1, 4]], vec![[0, 2]]]));
        assert_eq!(axes(&chart(&["Data!$A$2", "Other!$A$1"]), "Data"), None);
        assert_eq!(axes(&chart(&["Data!$A:$B"]), "Data"), None);
        assert_eq!(axes(&chart(&[]), "Data"), None);
    }
}

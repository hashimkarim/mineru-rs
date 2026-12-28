//! Tables in HTML: the port of `docx/table.py` and of the parts of
//! `docx/renderer.py` that fill the cells.

use blocks::span::{self, Span, Styles};
use pyext::url::{Local, OFFICE_LINK_SCHEMES, picture_link, safe_link};
use soup::{Id, Soup};

use super::inline::Paragraph;
use super::{Error, Result, WIDTH_TWIPS, Writer, picture};
use crate::grid::{self, Grid, Size};
use crate::prepared;

/// The empty space at the left and the right in a cell, together.
const MARGINS: i64 = 240;

/// Adds the tables in HTML. What a table brought is forgotten if it cannot be
/// written.
pub fn write(writer: &mut Writer, html: &str) -> Result<()> {
    let (length, relations, shown) = (writer.body.len(), writer.package.relations(), writer.shown);
    let soup = Soup::parse(html);
    let written = Tables { soup: &soup, writer }.tables(0, WIDTH_TWIPS, 1);
    match written {
        Ok(tables) => writer.body += &tables,
        Err(error) => {
            writer.body.truncate(length);
            writer.package.forget(relations);
            writer.shown = shown;
            return Err(error);
        }
    }
    Ok(())
}

struct Tables<'a, 'b> {
    soup: &'a Soup,
    writer: &'a mut Writer<'b>,
}

/// What a cell has so far.
struct Cell {
    written: String,
    paragraph: Paragraph,
    /// How wide pictures may be.
    width: i64,
    /// The width of the whole cell in twips.
    twips: i64,
    depth: usize,
}

impl Cell {
    fn next_paragraph(&mut self) {
        std::mem::replace(&mut self.paragraph, Paragraph::cell()).write(&mut self.written);
    }
}

impl Tables<'_, '_> {
    fn tables(&mut self, root: Id, width: i64, depth: usize) -> Result<String> {
        if depth > grid::MAX_DEPTH {
            return Err(Error::Refused(format!("Nested table depth exceeds {}", grid::MAX_DEPTH)));
        }
        let grids = grid::grids(self.soup, root, Size::Any).map_err(Error::Refused)?;
        grids.iter().map(|grid| self.table(grid, width, depth)).collect()
    }

    fn table(&mut self, grid: &Grid, width: i64, depth: usize) -> Result<String> {
        let columns = grid.columns as i64;
        if width < columns {
            return Err(Error::Refused("the table is too narrow for its columns".into()));
        }
        // What is left goes to the first columns.
        let edge = |column: usize| width / columns * column as i64 + (width % columns).min(column as i64);
        let mut out = format!(
            "<w:tbl><w:tblPr><w:tblStyle w:val=\"TableGrid\"/><w:tblW w:type=\"dxa\" w:w=\"{width}\"/>\
             <w:tblLayout w:type=\"fixed\"/><w:tblLook w:firstColumn=\"1\" w:firstRow=\"1\" w:lastColumn=\"0\" \
             w:lastRow=\"0\" w:noHBand=\"0\" w:noVBand=\"1\" w:val=\"04A0\"/></w:tblPr><w:tblGrid>"
        );
        for column in 0..grid.columns {
            out += &format!("<w:gridCol w:w=\"{}\"/>", edge(column + 1) - edge(column));
        }
        out += "</w:tblGrid>";
        let places = grid.places();
        for row in 0..grid.rows {
            out += "<w:tr>";
            if grid.headers.binary_search(&row).is_ok() {
                out += "<w:trPr><w:tblHeader w:val=\"1\"/></w:trPr>";
            }
            let mut column = 0;
            while column < grid.columns {
                let cell = &grid.cells[places[row * grid.columns + column]];
                column += cell.columns;
                let width = edge(column) - edge(cell.column);
                out += &format!("<w:tc><w:tcPr><w:tcW w:type=\"dxa\" w:w=\"{width}\"/>");
                if cell.columns > 1 {
                    out += &format!("<w:gridSpan w:val=\"{}\"/>", cell.columns);
                }
                if cell.row != row {
                    out += "<w:vMerge/></w:tcPr><w:p/></w:tc>";
                    continue;
                }
                if cell.rows > 1 {
                    out += "<w:vMerge w:val=\"restart\"/>";
                }
                out += "<w:vAlign w:val=\"center\"/><w:tcMar>";
                for (side, size) in [("top", 100), ("start", 120), ("bottom", 100), ("end", 120)] {
                    out += &format!("<w:{side} w:w=\"{size}\" w:type=\"dxa\"/>");
                }
                out += "</w:tcMar></w:tcPr>";
                out += &self.cell(cell.id, width, depth)?;
                out += "</w:tc>";
            }
            out += "</w:tr>";
        }
        Ok(out + "</w:tbl>")
    }

    fn cell(&mut self, id: Id, twips: i64, depth: usize) -> Result<String> {
        let width = ((twips - MARGINS).max(1) * 635).min(picture::WIDTH);
        let mut cell = Cell { written: String::new(), paragraph: Paragraph::cell(), width, twips, depth };
        cell.paragraph.plain("");
        let styles = if self.soup.name(id) == Some("th") { Styles::BOLD } else { Styles::NONE };
        for &child in self.soup.children(id) {
            if matches!(self.soup.name(child), Some("p" | "div")) && !cell.paragraph.content.is_empty() {
                cell.next_paragraph();
            }
            self.node(child, styles, &mut cell)?;
        }
        cell.next_paragraph();
        Ok(cell.written)
    }

    fn spans(&mut self, spans: &[Span], cell: &mut Cell) {
        cell.paragraph.spans(spans, &self.writer.bookmarks, &mut self.writer.package);
    }

    /// Adds a node to the cell. Says whether it shows anything.
    fn node(&mut self, id: Id, styles: Styles, cell: &mut Cell) -> Result<bool> {
        let Some(name) = self.soup.name(id) else {
            let content = self.soup.string(id).unwrap_or_default();
            if content.is_empty() {
                return Ok(false);
            }
            self.spans(&[text(content, styles)?], cell);
            return Ok(!pyext::strip(content).is_empty());
        };
        let attr = |name| self.soup.attr(id, name).map(|value| value.joined());
        match name {
            "table" => {
                let table = self.tables(id, cell.twips, cell.depth + 1)?;
                cell.next_paragraph();
                cell.written += &table;
                return Ok(true);
            }
            "img" => {
                let (source, name) = (attr("src").unwrap_or_default(), attr("alt").unwrap_or_default());
                self.picture(&source, &name, cell)?;
                return Ok(true);
            }
            "br" => {
                cell.paragraph.plain("\n");
                return Ok(true);
            }
            "eq" => {
                let mut spans = Vec::new();
                span::push_equation(&mut spans, &self.soup.text(id, "", false));
                self.spans(&spans, cell);
                return Ok(!spans.is_empty());
            }
            "a" => {
                let spans = self.inline(id, styles)?;
                let is_shown = !spans.is_empty();
                let spans = self.link(id, spans);
                self.spans(&spans, cell);
                return Ok(is_shown);
            }
            "ul" | "ol" => {
                let mut number = attr("start").as_deref().and_then(whole_number).unwrap_or(1);
                let mut is_shown = false;
                for &item in self.soup.children(id).iter().filter(|id| self.soup.name(**id) == Some("li")) {
                    if !cell.paragraph.content.is_empty() || is_shown {
                        cell.paragraph.plain("\n");
                    }
                    if name == "ol" {
                        cell.paragraph.plain(&format!("{number}. "));
                        number += 1;
                    } else {
                        cell.paragraph.plain("- ");
                    }
                    is_shown |= self.nodes(item, styles, cell)?;
                }
                return Ok(is_shown);
            }
            _ => {}
        }
        self.nodes(id, styles.with(style(name)), cell)
    }

    fn nodes(&mut self, parent: Id, styles: Styles, cell: &mut Cell) -> Result<bool> {
        let mut is_shown = false;
        for &child in self.soup.children(parent) {
            is_shown |= self.node(child, styles, cell)?;
        }
        Ok(is_shown)
    }

    fn picture(&mut self, address: &str, name: &str, cell: &mut Cell) -> Result<()> {
        if let Some(url) = picture_link(address) {
            let name = Some(pyext::strip(name)).filter(|name| !name.is_empty()).unwrap_or("remote image");
            self.spans(&[Span::Link { url, content: vec![Span::text(name)] }], cell);
            return Ok(());
        }
        let prepared = prepared::at(address, self.writer.files)?;
        cell.paragraph.is_centered = true;
        let name = if name.is_empty() { "table image" } else { name };
        cell.paragraph.content += &self.writer.show(prepared, None, cell.width, name)?;
        Ok(())
    }

    /// The text in an element, without its pictures and tables.
    fn inline(&self, parent: Id, styles: Styles) -> Result<Vec<Span>> {
        let mut out = Vec::new();
        for &id in self.soup.children(parent) {
            let Some(name) = self.soup.name(id) else {
                let content = self.soup.string(id).unwrap_or_default();
                if !content.is_empty() {
                    out.push(text(content, styles)?);
                }
                continue;
            };
            match name {
                "eq" => span::push_equation(&mut out, &self.soup.text(id, "", false)),
                "br" => out.push(text("\n", styles)?),
                _ => {
                    let inner = self.inline(id, styles.with(style(name)))?;
                    match name {
                        "a" => out.extend(self.link(id, inner)),
                        "img" | "table" => {}
                        _ => out.extend(inner),
                    }
                }
            }
        }
        Ok(span::normalize(out))
    }

    /// The text of a link, as a link if it leads anywhere.
    fn link(&self, id: Id, mut spans: Vec<Span>) -> Vec<Span> {
        spans.retain(|span| !matches!(span, Span::Link { .. }));
        let address = self.soup.attr(id, "href").map(|value| value.joined());
        match address.and_then(|address| safe_link(&address, OFFICE_LINK_SCHEMES, Local::BELOW)) {
            Some(url) if !spans.is_empty() => vec![Span::Link { url, content: spans }],
            _ => spans,
        }
    }
}

/// Python stops at text that is both raised and lowered.
fn text(content: &str, styles: Styles) -> Result<Span> {
    if styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT)) {
        return Err(Error::Broken("text span cannot be both superscript and subscript".into()));
    }
    Ok(Span::Text { content: content.into(), styles })
}

fn style(name: &str) -> Styles {
    match name {
        "strong" | "b" => Styles::BOLD,
        "em" | "i" => Styles::ITALIC,
        "u" => Styles::UNDERLINE,
        "s" => Styles::STRIKETHROUGH,
        "sup" => Styles::SUPERSCRIPT,
        "sub" => Styles::SUBSCRIPT,
        _ => Styles::NONE,
    }
}

fn whole_number(text: &str) -> Option<i64> {
    let text = pyext::strip(text);
    match text.strip_prefix('-') {
        Some(digits) => pyext::parse_int(digits).map(|number| -number),
        None => pyext::parse_int(text.strip_prefix('+').unwrap_or(text)),
    }
}

//! Tables in HTML: the port of `pdf/{table,table_content}.py`.

use std::collections::HashMap;
use std::rc::Rc;

use blocks::span::{self, Span, Styles as Looks};
use pyext::url::{Local, OFFICE_LINK_SCHEMES, safe_link};
use soup::{Id, Soup};
use typeset::{Area, Cell, ENDLESS, Flow, Image, Paragraph, Style, Table};

use super::style::grid as frame;
use super::{Place, Writer};
use crate::grid::{self, Grid, Size};
use crate::prepared::{self, Error, Result};

/// The width of a line that is never full.
const NATURAL: f64 = 1e6;

/// How tables are made.
#[derive(Clone, Copy, PartialEq)]
pub enum Form {
    /// Columns of the same width, split over pages.
    Flowing(Size),
    /// Columns as wide as their content needs, with letters of a size.
    Fitted(f64),
}

/// The width of columns together: the least there may be and the best.
#[derive(Clone, Copy)]
struct Widths {
    least: f64,
    best: f64,
}

/// What a cell shows.
struct Content {
    spans: Vec<Span>,
    images: Vec<(String, String)>,
    tables: Vec<Id>,
}

struct Maker<'a, 'b> {
    writer: &'a mut Writer<'b>,
    soup: &'a Soup,
    place: Place,
    form: Form,
    cell: Rc<Style>,
    header: Rc<Style>,
}

/// The tables in HTML.
pub fn tables(writer: &mut Writer, soup: &Soup, place: Place, width: f64, form: Form) -> Result<Vec<Flow>> {
    let (mut cell, mut header) = (writer.styles.cell.clone(), writer.styles.header.clone());
    if let Form::Fitted(size) = form {
        for style in [&mut cell, &mut header] {
            *style = Rc::new(Style { size, leading: size * 11.0 / 8.5, has_high_lines: true, ..(**style).clone() });
        }
    }
    let mut maker = Maker { writer, soup, place, form, cell, header };
    Ok(maker.tables(0, width, 1)?.into_iter().map(|(flow, _)| flow).collect())
}

/// Whether HTML has tables that can be shown.
pub fn check(soup: &Soup) -> Result<()> {
    grid::grids(soup, 0, Size::Small).map(|_| ()).map_err(Error::Refused)
}

impl Maker<'_, '_> {
    fn tables(&mut self, root: Id, width: f64, depth: usize) -> Result<Vec<(Flow, Option<Widths>)>> {
        if depth > grid::MAX_DEPTH {
            return Err(Error::Refused(format!("Nested table depth exceeds {}", grid::MAX_DEPTH)));
        }
        if width <= 0.0 {
            return Err(Error::Refused("there is no room for the table".into()));
        }
        let size = match self.form {
            Form::Flowing(size) if depth == 1 => size,
            _ => Size::Small,
        };
        let grids = grid::grids(self.soup, root, size).map_err(Error::Refused)?;
        let mut parts: HashMap<Id, usize> = HashMap::new();
        grids.iter().for_each(|grid| *parts.entry(grid.table).or_default() += 1);
        grids.iter().map(|grid| self.table(grid, width, depth, parts[&grid.table] > 1)).collect()
    }

    fn style(&self, cell: &grid::Cell) -> Rc<Style> {
        if cell.is_header { self.header.clone() } else { self.cell.clone() }
    }

    fn table(&mut self, grid: &Grid, width: f64, depth: usize, is_part: bool) -> Result<(Flow, Option<Widths>)> {
        let (columns, widths) = match self.form {
            Form::Flowing(_) => (vec![width / grid.columns as f64; grid.columns], None),
            Form::Fitted(size) => {
                let (columns, widths) = self.columns(grid, width, depth, size)?;
                (columns, Some(widths))
            }
        };
        let (across, along) = if widths.is_some() || is_part { (2.0, 1.0) } else { (5.0, 4.0) };
        let mut rows = vec![vec![Cell::Blank; grid.columns]; grid.rows];
        let mut spans = Vec::new();
        for cell in &grid.cells {
            let own = &columns[cell.column..cell.column + cell.columns];
            let width = pyext::pysum(own.iter().copied()) - across * 2.0;
            if width <= 0.0 {
                return Err(Error::Refused("Merged table cannot fit within the available column width".into()));
            }
            let flows = self.flows(cell, width.max(1.0), depth)?;
            rows[cell.row][cell.column] = Cell::Flows(flows.into_iter().map(|(flow, _)| flow).collect());
            if cell.rows > 1 || cell.columns > 1 {
                let (right, bottom) = (cell.column + cell.columns - 1, cell.row + cell.rows - 1);
                spans.push(Area { left: cell.column, top: cell.row, right, bottom });
            }
        }
        let repeated = (0..).take_while(|row| grid.headers.contains(row)).count();
        let shades = grid.headers.iter().map(|&row| Area { left: 0, top: row, right: grid.columns - 1, bottom: row });
        let table = Table::new(columns, rows, repeated, spans, shades.collect(), frame(across, along));
        let is_long = widths.is_none() && depth == 1;
        Ok((if is_long { table.long() } else { table }.into(), widths))
    }

    /// What is in a cell. Tables have the widths that they need with them.
    fn flows(&mut self, cell: &grid::Cell, width: f64, depth: usize) -> Result<Vec<(Flow, Option<Widths>)>> {
        let style = self.style(cell);
        let content = content(self.soup, cell.id)?;
        let mut flows: Vec<(Flow, Option<Widths>)> = Vec::new();
        if !content.spans.is_empty() {
            flows.push((self.paragraph(&content.spans, &style, width).into(), None));
        }
        for (address, name) in &content.images {
            flows.push((self.image(address, name, width)?, None));
        }
        for &table in &content.tables {
            flows.extend(self.tables(table, width, depth + 1)?);
        }
        if flows.is_empty() {
            flows.push((self.paragraph(&[Span::text(" ")], &style, width).into(), None));
        }
        Ok(flows)
    }

    fn paragraph(&mut self, spans: &[Span], style: &Rc<Style>, width: f64) -> Paragraph {
        let width = if matches!(self.form, Form::Fitted(_)) { f64::INFINITY } else { width };
        self.writer.lines(spans, style, self.place, width)
    }

    fn image(&mut self, address: &str, name: &str, width: f64) -> Result<Flow> {
        let prepared = match prepared::at(address, self.writer.files) {
            Ok(prepared) => prepared,
            Err(Error::Refused(why)) => {
                super::LOG.warning(&why);
                let lower = pyext::casefold(pyext::strip(address));
                let is_remote = lower.starts_with("http://") || lower.starts_with("https://");
                let url = is_remote.then_some(address);
                return Ok(self.writer.placeholder(
                    &format!("image unavailable: {name}"),
                    self.place,
                    Some(width),
                    url,
                ));
            }
            Err(error) => return Err(error),
        };
        if matches!(self.form, Form::Fitted(_)) {
            let (across, down) = (f64::from(prepared.width), f64::from(prepared.height));
            let width = width.min(across * 0.75);
            return Ok(Image { file: prepared.data, width, height: width * down / across, space: 0.0 }.into());
        }
        Ok(self.writer.picture(prepared, None, Some(width)))
    }

    /// The widths of columns: between what their longest words and what their
    /// longest lines need.
    fn columns(&mut self, grid: &Grid, width: f64, depth: usize, size: f64) -> Result<(Vec<f64>, Widths)> {
        let mut least = vec![size + 4.0; grid.columns];
        let mut best = least.clone();
        let mut cells: Vec<&grid::Cell> = grid.cells.iter().collect();
        cells.sort_by_key(|cell| cell.columns);
        for cell in cells {
            let need = self.cell_widths(cell, width, depth)?;
            for (widths, need) in [(&mut least, need.least + 4.0), (&mut best, need.best + 4.0)] {
                let own = &mut widths[cell.column..cell.column + cell.columns];
                let more = (need - pyext::pysum(own.iter().copied())).max(0.0) / cell.columns as f64;
                own.iter_mut().for_each(|width| *width += more);
            }
        }
        let best: Vec<f64> = least.iter().zip(&best).map(|(least, best)| least.max(*best)).collect();
        let widths = Widths { least: pyext::pysum(least.iter().copied()), best: pyext::pysum(best.iter().copied()) };
        let columns = if width <= widths.least {
            least
        } else if width >= widths.best {
            best.iter().map(|best| best + (width - widths.best) / grid.columns as f64).collect()
        } else {
            let ratio = (width - widths.least) / (widths.best - widths.least);
            least.iter().zip(&best).map(|(least, best)| least + ratio * (best - least)).collect()
        };
        Ok((columns, widths))
    }

    fn cell_widths(&mut self, cell: &grid::Cell, width: f64, depth: usize) -> Result<Widths> {
        let mut most = Widths { least: 0.0, best: 0.0 };
        for (mut flow, widths) in self.flows(cell, (width - 4.0).max(1.0), depth)? {
            let need = match (widths, flow.as_paragraph()) {
                (Some(widths), _) => widths,
                (_, Some(paragraph)) => {
                    let least = paragraph.min_width();
                    flow.wrap(NATURAL, ENDLESS).map_err(|_| broken())?;
                    let widths = flow.as_paragraph().map(Paragraph::line_widths).unwrap_or_default();
                    Widths { least, best: widths.into_iter().fold(0.0, f64::max) }
                }
                _ => {
                    let (width, _) = flow.wrap(width, ENDLESS).map_err(|_| broken())?;
                    Widths { least: width, best: width }
                }
            };
            most = Widths { least: most.least.max(need.least), best: most.best.max(need.best) };
        }
        Ok(most)
    }
}

pub fn broken() -> Error {
    Error::Broken("something cannot be set".into())
}

fn content(soup: &Soup, cell: Id) -> Result<Content> {
    let table = grid::parent_table(soup, cell);
    let attr = |id, name| soup.attr(id, name).map(|value| value.joined());
    let images = soup.find_all(cell, &["img"]).into_iter().filter(|id| grid::parent_table(soup, *id) == table);
    let images = images.map(|id| {
        // Python takes no address from one that is a list, which none is.
        (attr(id, "src").unwrap_or_default(), attr(id, "alt").unwrap_or_else(|| "image".into()))
    });
    let is_own = |id: &Id| {
        let mut around = std::iter::successors(soup.parent(*id), |id| soup.parent(*id));
        around.find(|id| matches!(soup.name(*id), Some("td" | "th"))) == Some(cell)
    };
    let mut spans = Vec::new();
    for &child in soup.children(cell) {
        read(soup, child, Looks::NONE, true, &mut spans)?;
    }
    Ok(Content {
        spans: span::normalize(spans),
        images: images.collect(),
        tables: soup.find_all(cell, &["table"]).into_iter().filter(is_own).collect(),
    })
}

/// Adds the text of a node.
fn read(soup: &Soup, id: Id, looks: Looks, may_link: bool, out: &mut Vec<Span>) -> Result<()> {
    let text = |content: &str| {
        // Python stops at text that is both raised and lowered.
        if looks.has(Looks::SUPERSCRIPT.with(Looks::SUBSCRIPT)) {
            return Err(Error::Broken("text span cannot be both superscript and subscript".into()));
        }
        Ok(Span::Text { content: content.into(), styles: looks })
    };
    let Some(name) = soup.name(id) else {
        let content = soup.string(id).unwrap_or_default();
        if !content.is_empty() {
            out.push(text(content)?);
        }
        return Ok(());
    };
    let own = match name {
        "script" | "style" | "template" | "noscript" | "img" | "table" => return Ok(()),
        "br" => {
            out.push(text("\n")?);
            return Ok(());
        }
        "eq" | "code" => {
            let content = soup.text(id, "", false);
            if name == "code" && !content.is_empty() {
                out.push(Span::Code { content });
            } else if name == "eq" && !pyext::strip(&content).is_empty() {
                out.push(Span::Equation { content });
            }
            return Ok(());
        }
        "b" | "strong" => Looks::BOLD,
        "i" | "em" => Looks::ITALIC,
        "u" => Looks::UNDERLINE,
        "s" | "del" => Looks::STRIKETHROUGH,
        "sup" => Looks::SUPERSCRIPT,
        "sub" => Looks::SUBSCRIPT,
        _ => Looks::NONE,
    };
    let is_link = name == "a" && may_link;
    let mut inner = Vec::new();
    for &child in soup.children(id) {
        read(soup, child, looks.with(own), may_link && !is_link, &mut inner)?;
    }
    if is_link {
        let address = soup.attr(id, "href").map(|value| value.joined());
        let to = address.and_then(|address| safe_link(&address, OFFICE_LINK_SCHEMES, Local::BELOW));
        match to {
            Some(url) if !inner.is_empty() => out.push(Span::Link { url, content: inner }),
            _ => out.extend(inner),
        }
        return Ok(());
    }
    const BLOCKS: [&str; 10] =
        ["address", "article", "blockquote", "div", "figcaption", "footer", "header", "li", "p", "section"];
    let ends_line = |span: &Span| matches!(span, Span::Text { content, .. } if content.ends_with('\n'));
    if BLOCKS.contains(&name) && inner.last().is_some_and(|last| !ends_line(last)) {
        inner.push(Span::text("\n"));
    }
    out.extend(inner);
    Ok(())
}

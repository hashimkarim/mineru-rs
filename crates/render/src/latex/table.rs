//! Tables: the port of `latex/table.py`.

use blocks::span::{self, Span, Styles};
use pyext::url::{Local, OFFICE_LINK_SCHEMES, Url, safe_link};
use soup::{Id, Soup};

use super::inline::{self, Targets, escape, escape_url};
use super::picture_path;
use crate::grid::{self, Cell, Grid, Size};

pub enum Error {
    /// The table is written in another way.
    Table(String),
    /// Python stops here.
    Document(String),
}

type Result<T> = std::result::Result<T, Error>;

/// What stands in a cell: text, or the number of a picture or table.
enum Piece {
    Text(Span),
    Element(Id),
}

struct Writer<'a> {
    soup: &'a Soup,
    base: &'a str,
    targets: &'a Targets,
}

pub fn render(html: &str, base: &str, targets: &Targets) -> Result<String> {
    let soup = Soup::parse(html);
    Writer { soup: &soup, base, targets }.tables(0, 1)
}

fn width(columns: usize, all: usize) -> String {
    format!("{:.6}\\linewidth", 0.94 * columns as f64 / all as f64)
}

impl Writer<'_> {
    fn tables(&self, root: Id, depth: usize) -> Result<String> {
        if depth > grid::MAX_DEPTH {
            return Err(Error::Table(format!("Nested table depth exceeds {}", grid::MAX_DEPTH)));
        }
        let size = if depth == 1 { Size::Divided } else { Size::Small };
        let grids = grid::grids(self.soup, root, size).map_err(Error::Table)?;
        let written = grids.iter().map(|grid| self.table(grid, depth)).collect::<Result<Vec<_>>>()?.join("\n\n");
        let columns = grids.iter().map(|grid| grid.columns).max().unwrap_or_default();
        if depth > 1 || columns <= 2 {
            return Ok(written);
        }
        let gap = format!("\\setlength{{\\tabcolsep}}{{{:.6}\\linewidth}}", 0.02 / columns as f64);
        Ok(format!("\\begingroup\n{gap}\n{written}\n\\endgroup"))
    }

    fn table(&self, grid: &Grid, depth: usize) -> Result<String> {
        let name = if depth == 1 { "longtable" } else { "tabular" };
        let column = format!(">{{\\raggedright\\arraybackslash}}p{{{}}}|", width(1, grid.columns));
        let mut lines = vec![format!("\\begin{{{name}}}{{|{}}}", column.repeat(grid.columns)), "\\hline".into()];
        let places = grid.places();
        for row in 0..grid.rows {
            let mut cells = Vec::new();
            let mut column = 0;
            while column < grid.columns {
                let cell = &grid.cells[places[row * grid.columns + column]];
                cells.push(if cell.row == row {
                    self.cell(cell, grid.columns, depth)?
                } else if cell.columns > 1 {
                    format!("\\multicolumn{{{}}}{{|l|}}{{}}", cell.columns)
                } else {
                    String::new()
                });
                column += cell.columns;
            }
            lines.push(cells.join(" & ") + " \\\\");
            lines.extend(rules(grid, &places, row));
        }
        lines.push(format!("\\end{{{name}}}"));
        Ok(lines.join("\n"))
    }

    fn cell(&self, cell: &Cell, columns: usize, depth: usize) -> Result<String> {
        let mut content = self.parts(cell.id, depth)?.join("\\par ");
        if content.is_empty() {
            content.push('~');
        }
        if cell.is_header {
            content = format!("\\cellcolor{{DocVortexTableHeader}}\\textbf{{{content}}}");
        }
        let width = width(cell.columns, columns);
        if cell.rows > 1 {
            content = format!("\\multirow{{{}}}{{*}}{{\\parbox[t]{{{width}}}{{{content}}}}}", cell.rows);
        }
        if cell.columns > 1 {
            content = format!("\\multicolumn{{{}}}{{|p{{{width}}}|}}{{{content}}}", cell.columns);
        }
        Ok(content)
    }

    fn parts(&self, cell: Id, depth: usize) -> Result<Vec<String>> {
        let mut parts = Vec::new();
        let mut spans = Vec::new();
        let mut flush = |spans: &mut Vec<Span>, more: Option<String>| {
            let text = inline::render(&span::normalize(std::mem::take(spans)), self.targets);
            parts.extend([Some(text), more].into_iter().flatten().filter(|part| !part.is_empty()));
        };
        for piece in self.pieces(cell, Styles::NONE, true)? {
            match piece {
                Piece::Text(span) => spans.push(span),
                Piece::Element(id) => {
                    let is_table = self.soup.name(id) == Some("table");
                    let written = if is_table { self.tables(id, depth + 1)? } else { self.picture(id)? };
                    flush(&mut spans, Some(written));
                }
            }
        }
        flush(&mut spans, None);
        Ok(parts)
    }

    fn picture(&self, id: Id) -> Result<String> {
        let source = self.soup.attr(id, "src").map(|value| value.joined()).unwrap_or_default();
        let source = pyext::strip(&source);
        if !source.is_empty() {
            let Some(url) = Url::split(source) else { return Err(Error::Document("a wrong address".into())) };
            let is_own = url.scheme.is_empty() && url.place.is_empty() && blocks::read::is_safe_path(source);
            if let Some(path) = picture_path(source, self.base).filter(|_| is_own) {
                const LOOK: &str = "width=.85\\linewidth,height=.25\\textheight,keepaspectratio";
                return Ok(format!("\\includegraphics[{LOOK}]{{\\detokenize{{{path}}}}}"));
            }
        }
        let name = self.soup.attr(id, "alt").map_or_else(|| "image".into(), |value| value.joined());
        let label = format!("\\textit{{{}}}", escape(&format!("image unavailable: {name}"), true));
        if source.starts_with("http://") || source.starts_with("https://") {
            return Ok(format!("\\href{{{}}}{{{label}}}", escape_url(source)));
        }
        Ok(label)
    }

    /// What is in an element.
    fn pieces(&self, parent: Id, styles: Styles, has_links: bool) -> Result<Vec<Piece>> {
        let mut out = Vec::new();
        for &id in self.soup.children(parent) {
            self.collect(id, styles, has_links, &mut out)?;
        }
        Ok(out)
    }

    fn collect(&self, id: Id, styles: Styles, has_links: bool, out: &mut Vec<Piece>) -> Result<()> {
        let text = |content: &str| {
            if styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT)) {
                return Err(Error::Document("text span cannot be both superscript and subscript".into()));
            }
            Ok(Piece::Text(Span::Text { content: content.into(), styles }))
        };
        let Some(name) = self.soup.name(id) else {
            let content = self.soup.string(id).unwrap_or_default();
            if !content.is_empty() {
                out.push(text(content)?);
            }
            return Ok(());
        };
        let style = match name {
            "script" | "style" | "template" | "noscript" => return Ok(()),
            "img" | "table" => {
                out.push(Piece::Element(id));
                return Ok(());
            }
            "br" => {
                out.push(text("\n")?);
                return Ok(());
            }
            "eq" => {
                let content = self.soup.text(id, "", false);
                let is_shown = !pyext::strip(&content).is_empty();
                out.extend(is_shown.then_some(Piece::Text(Span::Equation { content })));
                return Ok(());
            }
            "code" => {
                let content = self.soup.text(id, "", false);
                out.extend((!content.is_empty()).then_some(Piece::Text(Span::Code { content })));
                return Ok(());
            }
            "b" | "strong" => Styles::BOLD,
            "i" | "em" => Styles::ITALIC,
            "u" => Styles::UNDERLINE,
            "s" | "del" => Styles::STRIKETHROUGH,
            "sup" => Styles::SUPERSCRIPT,
            "sub" => Styles::SUBSCRIPT,
            _ => Styles::NONE,
        };
        let is_link = name == "a" && has_links;
        let pieces = self.pieces(id, styles.with(style), has_links && !is_link)?;
        if is_link {
            let address = self.soup.attr(id, "href").map(|value| value.joined());
            let address = address.and_then(|address| safe_link(&address, OFFICE_LINK_SCHEMES, Local::BELOW));
            out.extend(address.map_or(pieces.iter().map(Piece::copy).collect(), |address| link(&pieces, &address)));
            return Ok(());
        }
        let ends_line =
            matches!(pieces.last(), Some(Piece::Text(Span::Text { content, .. })) if content.ends_with('\n'));
        let is_block = matches!(
            name,
            "address" | "article" | "blockquote" | "div" | "figcaption" | "footer" | "header" | "li" | "p" | "section"
        );
        let needs_end = is_block && !pieces.is_empty() && !ends_line;
        out.extend(pieces);
        out.extend(needs_end.then(|| Piece::Text(Span::text("\n"))));
        Ok(())
    }
}

impl Piece {
    fn copy(&self) -> Self {
        match self {
            Self::Text(span) => Self::Text(span.clone()),
            Self::Element(id) => Self::Element(*id),
        }
    }
}

/// Makes links of the text between pictures and tables.
fn link(pieces: &[Piece], address: &str) -> Vec<Piece> {
    let mut out = Vec::new();
    for run in pieces.chunk_by(|a, b| matches!((a, b), (Piece::Text(_), Piece::Text(_)))) {
        if let [Piece::Element(id)] = run {
            out.push(Piece::Element(*id));
            continue;
        }
        let spans =
            run.iter().filter_map(|piece| if let Piece::Text(span) = piece { Some(span.clone()) } else { None });
        out.push(Piece::Text(Span::Link { url: address.into(), content: spans.collect() }));
    }
    out
}

/// The lines below a row, but not through cells that go on.
fn rules(grid: &Grid, places: &[usize], row: usize) -> Vec<String> {
    let ends = |column: &usize| {
        let cell = &grid.cells[places[row * grid.columns + column]];
        cell.row + cell.rows == row + 1
    };
    let columns: Vec<usize> = (0..grid.columns).filter(ends).collect();
    if columns.len() == grid.columns {
        return vec!["\\hline".into()];
    }
    let runs = columns.chunk_by(|a, b| a + 1 == *b);
    runs.map(|run| format!("\\cline{{{}-{}}}", run[0] + 1, run[run.len() - 1] + 1)).collect()
}

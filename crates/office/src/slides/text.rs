//! Paragraphs of slides, their styles and links, and tables: the port of
//! `text_styles.py`.

use blocks::span::{self, Span, Styles};
use xml::tree::Node;

use super::shapes::{Placeholder, layout_place};
use super::{A, P, Page, R};
use crate::rich::{self, Segment, is_blank};
use crate::{Result, int, wrong};

const INK: &str = "http://schemas.microsoft.com/office/drawing/2010/main";

/// What of a presentation gives the text of a shape its look.
pub struct Frame<'a> {
    pub shape: Node<'a>,
    pub place: Option<Placeholder<'a>>,
    /// Whether a layout has the same place.
    pub has_layout: bool,
    /// The styles of lists in the shape and in the layout.
    own: Option<Node<'a>>,
    layout: Option<Node<'a>>,
    /// The styles of the master for such text.
    master: Option<Node<'a>>,
}

/// A piece of a paragraph.
#[derive(Clone, Copy, PartialEq)]
enum Piece {
    Run,
    Field,
    Break,
    Math,
}

fn pieces(paragraph: Node) -> impl Iterator<Item = (Node, Piece)> {
    paragraph.elements().filter_map(|node| {
        let piece = match node.name() {
            "r" if node.ns() == A => Piece::Run,
            "fld" if node.ns() == A => Piece::Field,
            "br" if node.ns() == A => Piece::Break,
            "m" if node.ns() == INK => Piece::Math,
            _ => return None,
        };
        Some((node, piece))
    })
}

/// A formula as LaTeX.
fn latex(node: Node) -> Option<String> {
    let math = if node.is(equations::OMML, "oMath") { node } else { node.find(equations::OMML, "oMath")? };
    let latex = equations::omml(math)?;
    Some(pyext::strip(&latex).to_string()).filter(|latex| !latex.is_empty())
}

/// All formulas inside a shape.
pub fn formulas_of(shape: Node) -> Vec<String> {
    shape.below().filter(|node| node.is(equations::OMML, "oMath")).filter_map(latex).collect()
}

/// The text of a piece that is no formula.
fn text(node: Node, piece: Piece) -> Result<String> {
    match (node.child(A, "t"), piece) {
        (Some(text), _) => Ok(text.text().to_string()),
        (None, Piece::Run) => wrong("a run has no text"),
        (None, _) => Ok(String::new()),
    }
}

fn level_name(level: i64) -> String {
    format!("lvl{}pPr", level.saturating_add(1))
}

pub fn level_of(paragraph: Node) -> i64 {
    paragraph.child(A, "pPr").and_then(|own| own.attr("lvl")).and_then(int).unwrap_or(0)
}

/// The properties of text at a level in a style, and those of all levels.
fn looks<'a>(style: Option<Node<'a>>, level: i64, out: &mut Vec<Node<'a>>) {
    let Some(style) = style else { return };
    let levels = [style.child(A, &level_name(level)), style.child(A, "defPPr")];
    out.extend(levels.into_iter().flatten().filter_map(|level| level.child(A, "defRPr")));
}

/// `sz` in points, with one decimal.
fn font_size(look: Node) -> Option<f64> {
    Some(pyext::round_n(int(look.attr("sz")?)? as f64 / 100.0, 1))
}

fn is_no(value: &str) -> bool {
    ["0", "false", "f", "off", "none"].contains(&value)
}

fn normal(value: &str) -> String {
    pyext::strip(value).to_lowercase()
}

/// What an attribute says about a style, if anything.
fn flag(look: Node, name: &str) -> Option<bool> {
    let value = normal(look.attr(name)?);
    match name {
        "u" => Some(!is_no(&value)),
        "strike" => Some(!is_no(&value) && value != "nostrike"),
        _ if is_no(&value) => Some(false),
        _ => ["1", "true", "t", "on"].contains(&value.as_str()).then_some(true),
    }
}

/// The properties that say how a run looks, the nearest first.
struct Looks<'a> {
    run: Option<Node<'a>>,
    paragraph: &'a [Node<'a>],
}

impl Looks<'_> {
    fn first<T>(&self, read: impl Fn(Node) -> Option<T>) -> Option<T> {
        self.run.iter().chain(self.paragraph).find_map(|look| read(*look))
    }

    fn has(&self, name: &str) -> bool {
        self.first(|look| flag(look, name)).unwrap_or(false)
    }

    fn styles(&self) -> Styles {
        let all =
            [("b", Styles::BOLD), ("i", Styles::ITALIC), ("u", Styles::UNDERLINE), ("strike", Styles::STRIKETHROUGH)];
        all.into_iter().filter(|(name, _)| self.has(name)).fold(Styles::NONE, |out, (_, style)| out.with(style))
    }
}

/// Where the link of a run leads to.
fn link(page: &Page, run: Node) -> Option<String> {
    page.address(run.child(A, "rPr")?.child(A, "hlinkClick")?.attr_ns(R, "id")?)
}

impl<'a> Frame<'a> {
    pub fn new(page: &Page<'a>, shape: Node<'a>) -> Self {
        let list_style = |shape: Node<'a>| shape.find(P, "txBody")?.child(A, "lstStyle");
        let place = Placeholder::of(shape);
        let layout = place.and_then(|place| layout_place(page, place));
        let master = place.and_then(|place| {
            let kind = place.kind().ok()?;
            let name = match kind {
                "body" | "obj" => "bodyStyle",
                "title" | "ctrTitle" | "subTitle" => "titleStyle",
                _ => "otherStyle",
            };
            page.master?.find(P, "txStyles")?.child(P, name)
        });
        Self {
            shape,
            place,
            has_layout: layout.is_some(),
            own: list_style(shape),
            layout: layout.and_then(list_style),
            master,
        }
    }

    pub fn paragraphs(&self) -> impl Iterator<Item = Node<'a>> {
        self.shape.child(P, "txBody").into_iter().flat_map(|body| body.elements().filter(|node| node.is(A, "p")))
    }

    /// The properties of a level in the styles of the shape, the layout and
    /// the master.
    pub fn levels(&self, level: i64) -> [Option<Node<'a>>; 3] {
        let name = level_name(level);
        [
            self.own.and_then(|style| style.child(A, &name)),
            self.layout.and_then(|style| style.child(A, &name)),
            self.master.and_then(|style| style.find(A, &name)),
        ]
    }

    fn looks(&self, paragraph: Node<'a>) -> Vec<Node<'a>> {
        let level = level_of(paragraph);
        let mut out = Vec::new();
        out.extend(paragraph.child(A, "pPr").and_then(|own| own.child(A, "defRPr")));
        out.extend(paragraph.child(A, "endParaRPr"));
        for style in [self.own, self.layout, self.master] {
            looks(style, level, &mut out);
        }
        out
    }

    pub fn spans(&self, page: &Page, paragraph: Node<'a>) -> Result<Vec<Span>> {
        let looks = self.looks(paragraph);
        let mut out = Vec::new();
        let mut segments = Vec::new();
        for (node, piece) in pieces(paragraph) {
            let text = match piece {
                Piece::Break => {
                    segments.push(Segment { text: " ".into(), styles: Styles::NONE, link: None });
                    continue;
                }
                Piece::Math => match latex(node) {
                    Some(latex) => {
                        span::extend(&mut out, rich::spans(std::mem::take(&mut segments), false));
                        span::push_equation(&mut out, &latex);
                        continue;
                    }
                    None if ["oMath", "oMathPara"].iter().any(|name| node.child(equations::OMML, name).is_some()) => {
                        // Blank formulas stay as the other library writes them.
                        let blank = node.below().filter(|node| node.is(equations::OMML, "t")).map(Node::text);
                        format!("${}$", blank.collect::<String>())
                    }
                    None => return wrong("a formula is empty"),
                },
                _ => text(node, piece)?,
            };
            if !text.is_empty() {
                let own = Looks { run: node.child(A, "rPr"), paragraph: &looks };
                segments.push(Segment { text, styles: own.styles(), link: link(page, node) });
            }
        }
        span::extend(&mut out, rich::spans(segments, false));
        Ok(span::strip(&out))
    }

    /// The size of the largest letters of a paragraph, and whether all of it
    /// is bold.
    pub fn weight(&self, paragraph: Node<'a>) -> (Option<f64>, bool) {
        let looks = self.looks(paragraph);
        let is_text = |node: &Node| node.is(A, "t") || node.is(equations::OMML, "t");
        let is_seen = |run: &Node| run.below().filter(is_text).any(|node| !is_blank(node.text()));
        let runs = pieces(paragraph).map(|(node, _)| node).filter(is_seen);
        let mut size: Option<f64> = None;
        let mut weights = Vec::new();
        for run in runs {
            let own = Looks { run: run.child(A, "rPr"), paragraph: &looks };
            size = own.first(font_size).map(|new| size.map_or(new, |size| size.max(new))).or(size);
            weights.push(own.has("b"));
        }
        (size, !weights.is_empty() && weights.iter().all(|is_bold| *is_bold))
    }

    fn html(&self, page: &Page, paragraph: Node<'a>) -> Result<String> {
        let looks = self.looks(paragraph);
        let mut out = String::new();
        for (node, piece) in pieces(paragraph) {
            match piece {
                Piece::Break => out += "<br>",
                Piece::Math => {
                    if let Some(latex) = latex(node) {
                        out += &format!("<eq>{latex}</eq>");
                    }
                }
                _ => {
                    let own = Looks { run: node.child(A, "rPr"), paragraph: &looks };
                    let (text, link) = (text(node, piece)?, link(page, node));
                    out += &rich::html(vec![Segment { text, styles: own.styles(), link }], false);
                }
            }
        }
        Ok(out)
    }
}

/// How many rows or columns a cell takes.
fn cells(cell: Node, name: &str) -> Result<i64> {
    match cell.attr(name).filter(|value| !value.is_empty()).map(int) {
        None => Ok(1),
        Some(Some(count)) => Ok(count),
        Some(None) => wrong(format!("{name} of a cell is no number")),
    }
}

/// The HTML of a table.
pub fn table<'a>(page: &Page, frame: &Frame<'a>, shape: Node<'a>) -> Result<String> {
    let data = shape.child(A, "graphic").and_then(|graphic| graphic.child(A, "graphicData"));
    let Some(table) = data.and_then(|data| data.child(A, "tbl")) else { return wrong("a table is missing") };
    let mut lines = vec!["<table border=\"1\">".to_string()];
    // The cells that reach further: until which row, and over which columns.
    let mut taken: Vec<(i64, i64, i64)> = Vec::new();
    for (row, node) in (0..).zip(table.all(A, "tr")) {
        lines.push("  <tr>".into());
        taken.retain(|(end, ..)| *end > row);
        for (column, cell) in (0..).zip(node.all(A, "tc")) {
            if taken.iter().any(|(_, from, to)| (*from..*to).contains(&column)) {
                continue;
            }
            let (rows, columns) = (cells(cell, "rowSpan")?, cells(cell, "gridSpan")?);
            if rows > 0 {
                taken.push((row.saturating_add(rows), column, column.saturating_add(columns)));
            }
            let mut tag = if row == 0 { "th" } else { "td" }.to_string();
            let mut start = tag.clone();
            for (name, count) in [("rowspan", rows), ("colspan", columns)] {
                if count > 1 {
                    start += &format!(" {name}=\"{count}\"");
                }
            }
            tag.insert(0, '/');
            let body = cell.child(A, "txBody").into_iter().flat_map(|body| body.elements());
            let paragraphs = body.filter(|node| node.is(A, "p")).map(|paragraph| frame.html(page, paragraph));
            let text = paragraphs.collect::<Result<Vec<_>>>()?.join("<br>");
            lines.push(format!("    <{start}>{}<{tag}>", pyext::strip(&text)));
        }
        lines.push("  </tr>".into());
    }
    lines.push("</table>".into());
    Ok(lines.join("\n"))
}

//! Texts, sheets and slides in OpenDocument files (ODT, ODS, ODP) as blocks:
//! the port of `analyzers/native/office/odf`.

mod package;
mod styles;
mod table;
mod text;

use blocks::block::{Block, Content, Kind};
use blocks::document::{Properties, text, values};
use pyext::strip;
use xml::Element;

use crate::{Pages, Result, int, wrong};
use package::{Package, body};
use styles::StyleSheet;
use text::{Flow, Reader, Shared, anchors, block, text_of, unstyled};

const OFFICE: &str = "urn:oasis:names:tc:opendocument:xmlns:office:1.0";
const MANIFEST: &str = "urn:oasis:names:tc:opendocument:xmlns:manifest:1.0";
const STYLE: &str = "urn:oasis:names:tc:opendocument:xmlns:style:1.0";
const TEXT: &str = "urn:oasis:names:tc:opendocument:xmlns:text:1.0";
const TABLE: &str = "urn:oasis:names:tc:opendocument:xmlns:table:1.0";
const DRAW: &str = "urn:oasis:names:tc:opendocument:xmlns:drawing:1.0";
const CHART: &str = "urn:oasis:names:tc:opendocument:xmlns:chart:1.0";
const PRESENTATION: &str = "urn:oasis:names:tc:opendocument:xmlns:presentation:1.0";
const META: &str = "urn:oasis:names:tc:opendocument:xmlns:meta:1.0";
const FO: &str = "urn:oasis:names:tc:opendocument:xmlns:xsl-fo-compatible:1.0";
const SVG: &str = "urn:oasis:names:tc:opendocument:xmlns:svg-compatible:1.0";
const MATH: &str = "http://www.w3.org/1998/Math/MathML";
const XLINK: &str = "http://www.w3.org/1999/xlink";
const DC: &str = "http://purl.org/dc/elements/1.1/";

/// The most pages that a text is believed to have.
const MAX_PAGES: usize = 10_000;

/// The kinds of documents, by the usual ends of their names.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Suffix {
    Odt,
    Ods,
    Odp,
}

impl Suffix {
    pub fn named(name: &str) -> Option<Self> {
        Some(match name {
            "odt" => Self::Odt,
            "ods" => Self::Ods,
            "odp" => Self::Odp,
            _ => return None,
        })
    }

    fn of_type(name: &str) -> Option<Self> {
        Some(match name.strip_prefix("application/vnd.oasis.opendocument.")? {
            "text" => Self::Odt,
            "spreadsheet" => Self::Ods,
            "presentation" => Self::Odp,
            _ => return None,
        })
    }

    /// The element with the document itself.
    fn body(self) -> &'static str {
        match self {
            Self::Odt => "text",
            Self::Ods => "spreadsheet",
            Self::Odp => "presentation",
        }
    }
}

/// A length in points. 0 if there is none.
fn points(length: Option<&str>) -> f64 {
    let re = pyext::re!(r"^\s*([+-]?(?:\d+(?:\.\d*)?|\.\d+))(cm|mm|in|pt|pc|px)?\s*$");
    let Some(found) = re.captures(length.unwrap_or_default()) else { return 0.0 };
    let unit = match found.get(2).map_or("", |unit| unit.as_str()) {
        "pc" => 12.0,
        "in" => 72.0,
        "cm" => 72.0 / 2.54,
        "mm" => 72.0 / 25.4,
        "px" => 0.75,
        _ => 1.0,
    };
    pyext::parse_float(&found[1]).unwrap_or(0.0) * unit
}

fn footnote(text: &str) -> Block {
    block(Kind::PageFootnote, unstyled(text))
}

fn title(kind: Kind, level: i64, text: &str) -> Block {
    let mut out = block(kind, unstyled(text));
    out.level = Some(level);
    out
}

/// The headers and footers of a kind of page.
fn marginals(master: Option<&Element>, reader: &mut Reader) -> Result<Vec<Block>> {
    let mut out = Vec::new();
    for (name, kind) in [("header", Kind::Header), ("footer", Kind::Footer)] {
        let find = |name: &str| master.and_then(|master| master.child(STYLE, name));
        let Some(part) = find(name).or_else(|| find(&format!("{name}-left"))) else { continue };
        for found in reader.container(part)? {
            // Python takes an index with plain text in it for a line, and stops
            // at that in the end.
            let has_plain = |block: &Block| block.kind == Kind::Text && block.is_plain();
            if found.children().iter().any(|child| has_plain(child) && !strip(&child.plain()).is_empty()) {
                return wrong("a header holds what is no text");
            }
            if matches!(found.content, Content::Spans(_)) && !strip(&found.plain()).is_empty() {
                out.push(block(kind, found.content));
            }
        }
    }
    Ok(out)
}

/// The pages of a text, as far as their kinds tell where they end.
struct Text<'a> {
    reader: Reader<'a>,
    pages: Vec<(Option<String>, Vec<Block>)>,
    master: Option<String>,
}

impl Text<'_> {
    fn page(&mut self) -> &mut Vec<Block> {
        if self.pages.is_empty() {
            self.pages.push((None, Vec::new()));
        }
        let last = self.pages.len() - 1;
        &mut self.pages[last].1
    }

    fn put_notes(&mut self) {
        let notes: Vec<Block> = self.reader.notes.drain(..).map(|note| footnote(&note)).collect();
        self.page().extend(notes);
    }

    fn turn(&mut self, wanted: Option<String>) {
        if wanted.is_none() {
            return;
        }
        if self.master.is_some() && self.master != wanted && !self.page().is_empty() {
            self.put_notes();
            self.pages.push((None, Vec::new()));
        }
        self.page();
        if let Some((master, _)) = self.pages.last_mut() {
            master.clone_from(&wanted);
        }
        self.master = wanted;
    }

    fn put(&mut self, flow: Vec<Flow>) {
        for part in flow {
            match part {
                Flow::Block(block) => self.page().push(*block),
                Flow::Note(note) => self.reader.notes.push(note),
                Flow::Master(name) => self.turn(Some(name)),
            }
        }
    }

    fn walk(&mut self, e: &Element) -> Result<()> {
        for child in e.elements() {
            let name = if child.ns.as_deref() == Some(TEXT) { &*child.name } else { "" };
            match name {
                "p" | "h" => {
                    self.turn(self.reader.styles.master_name(child));
                    let flow = self.reader.paragraph(child)?;
                    self.put(flow);
                }
                "section" | "index-body" | "index-title" => self.walk(child)?,
                "list" => {
                    let flow = self.reader.list(child, 0, None, true)?;
                    self.put(flow);
                }
                _ => {
                    let blocks = self.reader.element(child)?;
                    self.page().extend(blocks);
                }
            }
        }
        Ok(())
    }
}

fn text_pages(reader: Reader, body: &Element) -> Result<Pages> {
    let mut text = Text { reader, pages: Vec::new(), master: None };
    text.walk(body)?;
    text.put_notes();
    let Text { reader, mut pages, .. } = text;
    while pages.len() > 1 && pages.last().is_some_and(|(_, blocks)| blocks.is_empty()) {
        pages.pop();
    }
    let Reader { package, styles, anchors, mut shared, .. } = reader;
    let mut out = Vec::new();
    for (master, mut blocks) in pages {
        let mut reader = Reader::new(package, styles, shared);
        reader.anchors = anchors.clone();
        blocks.extend(marginals(styles.master(master.as_deref()), &mut reader)?);
        shared = reader.shared;
        out.push(blocks);
    }
    Ok(out)
}

/// A shape of a slide and its place.
struct Placed<'e> {
    shape: &'e Element,
    x: f64,
    y: f64,
}

fn shapes<'e>(around: &'e Element, x: f64, y: f64, out: &mut Vec<Placed<'e>>) {
    for e in around.elements().filter(|e| e.ns.as_deref() == Some(DRAW)) {
        let (x, y) = (x + points(e.attr_ns(SVG, "x")), y + points(e.attr_ns(SVG, "y")));
        match &*e.name {
            "g" => shapes(e, x, y, out),
            "frame" | "custom-shape" | "rect" | "ellipse" | "caption" => out.push(Placed { shape: e, x, y }),
            _ => {}
        }
    }
}

fn slide(page: &Element, reader: &mut Reader, has_title: &mut bool) -> Result<Vec<Block>> {
    let mut placed = Vec::new();
    shapes(page, 0.0, 0.0, &mut placed);
    let [mut titles, mut others] = [Vec::new(), Vec::new()];
    for Placed { shape, x, y } in placed {
        let class = shape.attr_ns(PRESENTATION, "class").unwrap_or_default();
        if ["page-number", "date-time", "footer", "header"].contains(&class) {
            continue;
        }
        let blocks = if shape.is(DRAW, "frame") { reader.frame_blocks(shape)? } else { reader.container(shape)? };
        if !blocks.is_empty() {
            if ["title", "subtitle"].contains(&class) { &mut titles } else { &mut others }.push((y, x, blocks));
        }
    }
    let mut out = Vec::new();
    for found in [&mut titles, &mut others] {
        found.sort_by(|a, b| (a.0, a.1).partial_cmp(&(b.0, b.1)).unwrap_or(std::cmp::Ordering::Equal));
    }
    for (_, _, blocks) in titles {
        let text = text_of(&blocks).replace('\n', " ");
        if !text.is_empty() {
            let is_first = !std::mem::replace(has_title, true);
            out.push(if is_first { title(Kind::DocTitle, 1, &text) } else { title(Kind::ParagraphTitle, 2, &text) });
        }
        out.extend(blocks.into_iter().filter(|block| matches!(block.kind, Kind::Image | Kind::Table | Kind::Chart)));
    }
    out.extend(others.into_iter().flat_map(|(_, _, blocks)| blocks));
    out.extend(reader.notes.drain(..).map(|note| footnote(&note)));
    if let Some(notes) = page.child(PRESENTATION, "notes") {
        let mut blocks = Vec::new();
        for frame in notes.descendants().filter(|e| e.is(DRAW, "frame")) {
            blocks.extend(reader.frame_blocks(frame)?);
        }
        let text = text_of(&blocks);
        if !text.is_empty() {
            out.push(footnote(&text));
        }
    }
    out.extend(reader.notes.drain(..).map(|note| footnote(&note)));
    Ok(out)
}

fn sheet(sheet: &Element, reader: &mut Reader) -> Result<Vec<Block>> {
    let mut out = Vec::new();
    for region in reader.grid(sheet)?.regions()? {
        out.push(match region.single_text() {
            Some(text) => block(Kind::Text, unstyled(&text)),
            None => block(Kind::Table, Content::Plain(region.html())),
        });
    }
    out.extend(reader.cell_blocks.iter_mut().flat_map(std::mem::take));
    for shapes in sheet.descendants().filter(|e| e.is(TABLE, "shapes")) {
        for frame in shapes.descendants().filter(|e| e.is(DRAW, "frame")) {
            let blocks = reader.frame_blocks(frame)?.into_iter();
            out.extend(blocks.filter(|block| matches!(block.kind, Kind::Image | Kind::Chart | Kind::Equation)));
        }
    }
    out.extend(reader.notes.drain(..).map(|note| footnote(&note)));
    Ok(out)
}

fn sheets(mut reader: Reader, body: &Element) -> Result<Pages> {
    reader.cell_blocks = Some(Vec::new());
    let mut pages = Vec::new();
    for e in body.all(TABLE, "table").filter(|e| reader.styles.shows_table(e)).collect::<Vec<_>>() {
        pages.push((e.attr_ns(TABLE, "name").unwrap_or("Sheet"), sheet(e, &mut reader)?));
    }
    let has_several = pages.iter().filter(|(_, blocks)| !blocks.is_empty()).count() > 1;
    let with_name = |(name, mut blocks): (&str, Vec<Block>)| {
        if has_several && !blocks.is_empty() {
            blocks.insert(0, title(Kind::ParagraphTitle, 2, name));
        }
        blocks
    };
    Ok(pages.into_iter().map(with_name).collect())
}

/// Whether a text is none. An index takes the content of all blocks in it, and
/// Python stops at the end if that was, say, a table.
fn is_unfit(block: &Block) -> bool {
    block.kind == Kind::Text && !matches!(block.content, Content::Spans(_)) || block.children().iter().any(is_unfit)
}

pub fn convert(data: &[u8], suffix: Suffix) -> Result<Pages> {
    let (package, content) = Package::open(data, suffix)?;
    let common = package.xml("styles.xml")?;
    let mut styles = StyleSheet::default();
    common.iter().chain([&content]).for_each(|root| styles.add(root));
    let body = body(&content, suffix)?;
    let mut reader = Reader::new(&package, &styles, Shared::default());
    let mut pages = match suffix {
        Suffix::Odt => {
            reader.anchors = anchors(&content, &styles).into();
            text_pages(reader, body)?
        }
        Suffix::Ods => sheets(reader, body)?,
        Suffix::Odp => {
            let mut has_title = false;
            let slides = body.all(DRAW, "page").filter(|page| styles.shows_page(page));
            slides.map(|page| slide(page, &mut reader, &mut has_title)).collect::<Result<Pages>>()?
        }
    };
    if pages.iter().flatten().any(is_unfit) {
        return wrong("an index holds what is no text");
    }
    if pages.is_empty() {
        pages.push(Vec::new());
    }
    Ok(pages)
}

/// What a document says about itself.
pub fn properties(data: &[u8], suffix: Suffix) -> Result<Properties> {
    let (package, content) = Package::open(data, suffix)?;
    let common = package.xml("styles.xml")?;
    let mut styles = StyleSheet::default();
    common.iter().chain([&content]).for_each(|root| styles.add(root));
    let body = body(&content, suffix)?;
    let mut out = Properties::default();
    let meta = package.xml("meta.xml").unwrap_or_else(|e| {
        out.damage.push(format!("meta.xml: {e}"));
        None
    });
    let all = |ns: &str, name: &str| -> Vec<String> {
        let found = meta.iter().flat_map(Element::descendants).filter(|e| e.is(ns, name));
        values(found.map(|e| e.full_text()).collect::<Vec<_>>().iter().map(String::as_str))
    };
    let first = |ns: &str, name: &str| {
        let found = meta.iter().flat_map(Element::descendants).find(|e| e.is(ns, name));
        found.and_then(|e| text(&e.full_text()))
    };
    let (page_count, unit) = match suffix {
        Suffix::Odt => {
            let mut found = meta.iter().flat_map(Element::descendants);
            let count = found.find(|e| e.is(META, "document-statistic"));
            let count = count.and_then(|e| int(e.attr_ns(META, "page-count")?)).filter(|count| *count >= 1);
            (count.map(|count| MAX_PAGES.min(count as usize)), "declared")
        }
        Suffix::Odp => (Some(body.all(DRAW, "page").filter(|page| styles.shows_page(page)).count()), "slide"),
        Suffix::Ods => (Some(body.all(TABLE, "table").filter(|sheet| styles.shows_table(sheet)).count()), "sheet"),
    };
    let authors = all(DC, "creator");
    let created_at = first(META, "creation-date").and_then(|value| out.date(&value));
    let modified_at = first(DC, "date").and_then(|value| out.date(&value));
    Ok(Properties {
        title: first(DC, "title"),
        authors: if authors.is_empty() { all(META, "initial-creator") } else { authors },
        subject: first(DC, "subject"),
        keywords: all(META, "keyword"),
        description: first(DC, "description"),
        languages: all(DC, "language"),
        identifiers: all(DC, "identifier"),
        publisher: first(DC, "publisher"),
        created_at,
        modified_at,
        creator_application: first(META, "generator"),
        producer_application: None,
        page_count,
        page_count_kind: page_count.map(|_| unit),
        damage: out.damage,
    })
}

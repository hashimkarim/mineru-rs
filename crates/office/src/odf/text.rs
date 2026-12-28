//! The paragraphs, lists, tables and frames of OpenDocument files as blocks.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
use blocks::block::{Block, Content, Kind, Picture};
use blocks::span::{Span, Styles, extend, plain, push_equation, push_text, strip};
use pyext::html_escape;
use pyext::url::{LINK_SCHEMES, Local, safe_link};
use xml::{Element, Node};

use super::package::{Package, resolve, resolve_object};
use super::styles::StyleSheet;
use super::table::{Budget, Grid, bounds, union};
use super::{CHART, DRAW, MATH, OFFICE, SVG, TABLE, TEXT, XLINK, points};
use crate::rich::{Segment, spans};
use crate::{Result, image, int, wrong};

const XML: &str = "http://www.w3.org/XML/1998/namespace";
/// How many spaces one element may stand for, and all of a document.
const MAX_SPACES: usize = 10_000;
const MAX_ALL_SPACES: usize = 64 << 20;
/// What stands for pictures that cannot be shown. Pillow drew them.
const SVG_LOST: &[u8] = include_bytes!("../placeholders/svg.jpg");
const VECTOR: &[u8] = include_bytes!("../placeholders/vector.jpg");

/// A part of a paragraph.
enum Atom {
    Text(Segment),
    Math(String),
    Break,
    Note(String),
    Image(Picture, String),
    /// Blocks that do not fit into a line, and whether the picture in them is
    /// one of the parts too.
    Blocks(Vec<Block>, bool),
}

/// What a part of a document gives.
pub enum Flow {
    Block(Box<Block>),
    Note(String),
    /// The page after this is of another kind.
    Master(String),
}

/// What all parts of a document share.
#[derive(Default)]
pub struct Shared {
    spaces: usize,
    tables: Budget,
}

pub struct Reader<'a> {
    pub package: &'a Package<'a>,
    pub styles: &'a StyleSheet<'a>,
    /// The part that is read.
    base: String,
    pub notes: Vec<String>,
    /// The next number of the lists by their style and depth, and by their name.
    counters: HashMap<(String, usize), i64>,
    lists: HashMap<String, i64>,
    /// The pictures, charts and formulas in cells, if they are kept apart.
    pub cell_blocks: Option<Vec<Block>>,
    /// The places that a link inside the document can lead to.
    pub anchors: Rc<HashSet<String>>,
    pub shared: Shared,
}

fn is_paragraph(e: &Element) -> bool {
    e.is(TEXT, "p") || e.is(TEXT, "h")
}

fn is_item(e: &Element) -> bool {
    e.is(TEXT, "list-item") || e.is(TEXT, "list-header")
}

/// The element itself, or the first one of the name in it.
fn first<'e>(e: &'e Element, ns: &str, name: &str) -> Option<&'e Element> {
    std::iter::once(e).chain(e.descendants()).find(|e| e.is(ns, name))
}

/// The first element of the name, with the one around it.
fn first_inside<'e>(e: &'e Element, ns: &str, name: &str) -> Option<(&'e Element, &'e Element)> {
    e.elements().find_map(|child| if child.is(ns, name) { Some((e, child)) } else { first_inside(child, ns, name) })
}

fn trimmed(e: Option<&Element>) -> String {
    e.map(|e| pyext::strip(&e.full_text()).to_string()).unwrap_or_default()
}

fn style_name(e: &Element) -> Option<&str> {
    e.attr_ns(TEXT, "style-name")
}

pub fn block(kind: Kind, content: Content) -> Block {
    Block::new(kind, None, content)
}

fn plain_block(kind: Kind, text: impl Into<String>) -> Block {
    block(kind, Content::Plain(text.into()))
}

fn image_block(picture: Picture, description: String) -> Block {
    let mut out = plain_block(Kind::Image, description);
    out.image.inline = Some(picture);
    out
}

/// Text without styles.
pub fn unstyled(text: &str) -> Content {
    let mut out = Vec::new();
    push_text(&mut out, text, Styles::NONE);
    Content::Spans(out)
}

/// The place that a title is known by.
fn anchor(paragraph: &Element) -> Option<String> {
    ["bookmark", "bookmark-start"].iter().find_map(|name| {
        let name = first(paragraph, TEXT, name)?.attr_ns(TEXT, "name")?;
        (!name.is_empty()).then(|| name.to_string())
    })
}

/// The places of a document that links can lead to.
pub fn anchors(root: &Element, styles: &StyleSheet) -> HashSet<String> {
    let titles = root.descendants().filter(|e| e.is(TEXT, "h") || e.is(TEXT, "p") && styles.is_title(e));
    titles.filter_map(anchor).collect()
}

fn space_count(value: Option<&str>) -> usize {
    let value = pyext::strip(value.unwrap_or_default());
    let digits = value.strip_prefix('+').unwrap_or(value);
    if !digits.bytes().all(|c| c.is_ascii_digit()) {
        return 1;
    }
    let digits = digits.trim_start_matches('0');
    match digits.parse() {
        Ok(count) => MAX_SPACES.min(count),
        Err(_) if digits.is_empty() => 1,
        Err(_) => MAX_SPACES,
    }
}

/// The text of blocks, one line for each.
pub fn text_of(blocks: &[Block]) -> String {
    let mut out = Vec::new();
    for block in blocks {
        match &block.content {
            Content::Plain(text) if pyext::strip(text).is_empty() => {}
            Content::Plain(text) => {
                let text = soup::unescape(&pyext::re!("<[^>]+>").sub("", text));
                out.push(pyext::strip(&text).to_string());
            }
            content => {
                let text = match content {
                    Content::Spans(spans) => plain(spans),
                    // Python takes these for the pieces of a line, which have
                    // no pieces themselves.
                    Content::Blocks(blocks) if blocks.iter().all(|block| block.kind == Kind::Text) => {
                        blocks.iter().filter(|block| block.is_plain()).map(Block::plain).collect()
                    }
                    _ => text_of(block.children()),
                };
                if !text.is_empty() {
                    out.push(text);
                }
            }
        }
    }
    out.join("\n")
}

fn atoms_html(atoms: &[Atom], shows_images: bool) -> String {
    let mut out = String::new();
    for atom in atoms {
        match atom {
            Atom::Text(Segment { text, styles, link }) => {
                let mut text = html_escape(text);
                let tags = [
                    (Styles::BOLD, "strong"),
                    (Styles::ITALIC, "em"),
                    (Styles::UNDERLINE, "u"),
                    (Styles::STRIKETHROUGH, "s"),
                    (Styles::SUPERSCRIPT, "sup"),
                    (Styles::SUBSCRIPT, "sub"),
                ];
                for (_, tag) in tags.into_iter().filter(|(style, _)| styles.has(*style)) {
                    text = format!("<{tag}>{text}</{tag}>");
                }
                match link {
                    Some(link) => out += &format!("<a href=\"{}\">{text}</a>", html_escape(link)),
                    None => out += &text,
                }
            }
            Atom::Math(latex) => out += &format!("<eq>{}</eq>", html_escape(latex)),
            Atom::Break => out += "<br/>",
            Atom::Image(picture, description) if shows_images => {
                out += &format!("<img src=\"{}\" alt=\"{}\"/>", picture.uri(), html_escape(description));
            }
            Atom::Image(..) | Atom::Note(_) | Atom::Blocks(..) => {}
        }
    }
    out
}

fn atoms_spans(atoms: &[Atom]) -> Vec<Span> {
    let mut out = Vec::new();
    let mut texts = Vec::new();
    let flush = |texts: &mut Vec<Segment>, out: &mut Vec<Span>| {
        if !texts.is_empty() {
            let trims = out.is_empty();
            extend(out, spans(std::mem::take(texts), trims));
        }
    };
    for atom in atoms {
        if let Atom::Text(segment) = atom {
            texts.push(segment.clone());
            continue;
        }
        flush(&mut texts, &mut out);
        match atom {
            Atom::Math(latex) => push_equation(&mut out, latex),
            Atom::Break => push_text(&mut out, "\n", Styles::NONE),
            Atom::Image(_, description) => push_text(&mut out, description, Styles::NONE),
            _ => {}
        }
    }
    flush(&mut texts, &mut out);
    strip(&out)
}

/// `base64.b64decode(…, validate=True)`.
fn decode_base64(text: &str) -> Option<Vec<u8>> {
    let text: String = pyext::split_ws(text).collect();
    let data = text.trim_end_matches('=');
    let padding = text.len() - data.len();
    if padding > 2 || !data.len().is_multiple_of(4) && data.len() % 4 + padding < 4 {
        return None;
    }
    let config = GeneralPurposeConfig::new()
        .with_decode_allow_trailing_bits(true)
        .with_decode_padding_mode(DecodePaddingMode::Indifferent);
    GeneralPurpose::new(&STANDARD, config).decode(data).ok()
}

/// A picture in a form that every reader knows.
fn convert(data: &[u8], name: &str, kind: &str, frame: &Element) -> Result<Option<Picture>> {
    let kind = pyext::casefold(pyext::strip(kind.split(';').next().unwrap_or_default()));
    let suffix = name.rsplit_once('.').map(|(_, suffix)| pyext::casefold(suffix)).unwrap_or_default();
    let lost = |data: &'static [u8]| Some(Picture { format: "jpeg".into(), data: data.into() });
    if kind == "image/svg+xml" || suffix == "svg" {
        let size = ["width", "height"].map(|side| points(frame.attr_ns(SVG, side)));
        let size = (size[0] > 0.0 && size[1] > 0.0).then(|| {
            let [w, h] = size.map(|side| (pyext::round0(side / 72.0 * 200.0) as i64).max(1));
            (w, h)
        });
        return Ok(media::svg_to_png(data, size).or_else(|| lost(SVG_LOST)));
    }
    if suffix == "svm" || kind.contains("gdimetafile") || data.starts_with(b"VCLMTF") {
        return Ok(lost(VECTOR));
    }
    image::convert_checked(data, name, &kind)
}

impl From<Block> for Flow {
    fn from(block: Block) -> Self {
        Self::Block(block.into())
    }
}

impl<'a> Reader<'a> {
    pub fn new(package: &'a Package<'a>, styles: &'a StyleSheet<'a>, shared: Shared) -> Self {
        Self {
            package,
            styles,
            base: "content.xml".into(),
            notes: Vec::new(),
            counters: HashMap::new(),
            lists: HashMap::new(),
            cell_blocks: None,
            anchors: Rc::default(),
            shared,
        }
    }

    fn inside(&mut self, e: &Element, look: Styles, link: Option<&str>, out: &mut Vec<Atom>) -> Result<()> {
        // The text up to the next element or remark.
        let mut run = String::new();
        let flush = |run: &mut String, out: &mut Vec<Atom>| {
            if !run.is_empty() {
                let text = pyext::re!(r"[\t\r\n ]+").sub(" ", run).into_owned();
                out.push(Atom::Text(Segment { text, styles: look, link: link.map(Into::into) }));
                run.clear();
            }
        };
        for part in &e.children {
            match part {
                Node::Text(text) | Node::CData(text) => run += text,
                Node::Element(child) => {
                    flush(&mut run, out);
                    self.inline(child, look, link, out)?;
                }
                Node::Entity(_) | Node::Other => flush(&mut run, out),
            }
        }
        flush(&mut run, out);
        Ok(())
    }

    fn inline(&mut self, e: &Element, look: Styles, link: Option<&str>, out: &mut Vec<Atom>) -> Result<()> {
        let mut text = |text: String| out.push(Atom::Text(Segment { text, styles: look, link: link.map(Into::into) }));
        match (e.ns.as_deref().unwrap_or_default(), &*e.name) {
            (TEXT, "span") => {
                let look = self.styles.look("text", style_name(e), look);
                self.inside(e, look, link, out)?;
            }
            (TEXT, "a") => {
                let target = safe_link(e.attr_ns(XLINK, "href").unwrap_or_default(), LINK_SCHEMES, Local::BELOW);
                let is_known =
                    |target: &String| target.strip_prefix('#').is_none_or(|name| self.anchors.contains(name));
                let target = target.filter(is_known);
                self.inside(e, look, target.as_deref().or(link), out)?;
            }
            (TEXT, "s") => {
                let count = space_count(e.attr_ns(TEXT, "c"));
                self.shared.spaces += count;
                if self.shared.spaces > MAX_ALL_SPACES {
                    return wrong("the document has too many spaces");
                }
                text(" ".repeat(count));
            }
            (TEXT, "tab") => text(" ".into()),
            (TEXT, "line-break") => out.push(Atom::Break),
            (TEXT, "soft-page-break" | "bookmark" | "bookmark-start" | "bookmark-end") | (OFFICE, "annotation-end") => {
            }
            (TEXT, "note") => {
                let citation = match e.child(TEXT, "note-citation") {
                    Some(e) => trimmed(Some(e)),
                    None => {
                        let pending = out.iter().filter(|atom| matches!(atom, Atom::Note(_))).count();
                        (self.notes.len() + pending + 1).to_string()
                    }
                };
                let text = format!("[{citation}]");
                let text = pyext::re!(r"[\t\r\n ]+").sub(" ", &text).into_owned();
                out.push(Atom::Text(Segment { text, styles: look, link: link.map(Into::into) }));
                if let Some(body) = e.child(TEXT, "note-body") {
                    let note = text_of(&self.container(body)?);
                    if !note.is_empty() {
                        out.push(Atom::Note(format!("[{citation}] {note}")));
                    }
                }
            }
            (OFFICE, "annotation") => {
                let note = self.annotation(e)?;
                if !note.is_empty() {
                    out.push(Atom::Note(note));
                }
            }
            (DRAW, "frame") => {
                let (atom, blocks) = self.frame(e)?;
                let is_image = matches!(atom, Some(Atom::Image(..)));
                out.extend(atom);
                if !blocks.is_empty() {
                    out.push(Atom::Blocks(blocks, is_image));
                }
            }
            (MATH, "math") => out.extend(math(e).map(Atom::Math)),
            _ => self.inside(e, look, link, out)?,
        }
        Ok(())
    }

    fn annotation(&mut self, e: &Element) -> Result<String> {
        Ok(pyext::strip(&text_of(&self.container(e)?)).to_string())
    }

    fn atoms(&mut self, paragraph: &Element) -> Result<Vec<Atom>> {
        let look = self.styles.look("paragraph", style_name(paragraph), Styles::NONE);
        let mut out = Vec::new();
        self.inside(paragraph, look, None, &mut out)?;
        Ok(out)
    }

    pub fn paragraph(&mut self, e: &Element) -> Result<Vec<Flow>> {
        let atoms = self.atoms(e)?;
        let (apart, inline): (Vec<Atom>, Vec<Atom>) =
            atoms.into_iter().partition(|atom| matches!(atom, Atom::Blocks(..) | Atom::Note(_)));
        let content = atoms_spans(&inline);
        let mut out = Vec::new();
        if let [Atom::Math(latex)] = &inline[..]
            && !content.is_empty()
        {
            out.push(Flow::from(plain_block(Kind::Equation, latex)));
        } else if !content.is_empty() {
            let mut made = block(Kind::Text, Content::Spans(content));
            if self.styles.is_title(e) {
                (made.kind, made.level) = (Kind::DocTitle, Some(1));
                made.anchor = anchor(e);
            } else if e.is(TEXT, "h") {
                let level = e.attr_ns(TEXT, "outline-level").map_or(Some(1), int).unwrap_or(1);
                (made.kind, made.level) = (Kind::ParagraphTitle, Some(level.saturating_add(1).clamp(2, 6)));
                made.hints.is_numbered = Some(false);
                made.anchor = anchor(e);
            }
            out.push(made.into());
        }
        for atom in apart {
            match atom {
                Atom::Blocks(blocks, _) => out.extend(blocks.into_iter().map(Flow::from)),
                Atom::Note(note) => out.push(Flow::Note(note)),
                _ => {}
            }
        }
        Ok(out)
    }

    /// Blocks alone. Their notes wait for the end of the page.
    fn blocks(&mut self, flow: Vec<Flow>) -> Vec<Block> {
        let mut out = Vec::new();
        for part in flow {
            match part {
                Flow::Block(block) => out.push(*block),
                Flow::Note(note) => self.notes.push(note),
                Flow::Master(_) => {}
            }
        }
        out
    }

    /// A list. Headings in it are not items but stand by themselves. If
    /// `is_main`, notes and changes of the kind of page are told.
    pub fn list(&mut self, e: &Element, depth: usize, outside: Option<&str>, is_main: bool) -> Result<Vec<Flow>> {
        let has_heading = |e: &Element| first(e, TEXT, "h").is_some();
        let items: Vec<&Element> = e.elements().filter(|e| is_item(e)).collect();
        if !has_heading(e) {
            return self.items(e, &items, depth, outside, is_main);
        }
        let mut out = Vec::new();
        let mut master = None;
        for items in items.chunk_by(|a, b| !has_heading(a) && !has_heading(b)) {
            if !has_heading(items[0]) {
                out.extend(self.items(e, items, depth, outside, is_main)?);
                continue;
            }
            for child in items[0].elements() {
                if is_paragraph(child) {
                    let wanted = self.styles.master_name(child).filter(|_| is_main);
                    if wanted.is_some() && wanted != master {
                        out.extend(wanted.clone().map(Flow::Master));
                        master = wanted;
                    }
                    for mut part in self.paragraph(child)? {
                        match &mut part {
                            Flow::Note(note) if !is_main => {
                                self.notes.push(std::mem::take(note));
                                continue;
                            }
                            Flow::Block(block) if child.is(TEXT, "h") && block.kind == Kind::ParagraphTitle => {
                                block.hints.is_numbered = Some(true);
                            }
                            _ => {}
                        }
                        out.push(part);
                    }
                } else if child.is(TEXT, "list") {
                    out.extend(self.list(child, depth + 1, named(e, outside), is_main)?);
                } else {
                    out.extend(self.element(child)?.into_iter().map(Flow::from));
                }
            }
        }
        Ok(out)
    }

    fn items(
        &mut self,
        e: &Element,
        items: &[&Element],
        depth: usize,
        outside: Option<&str>,
        is_main: bool,
    ) -> Result<Vec<Flow>> {
        let name = named(e, outside);
        let level = self.styles.list_level(name, depth);
        let key = (name.unwrap_or_default().to_string(), depth);
        let mut start = level.map_or(1, |level| level.start);
        let before = e.attr_ns(TEXT, "continue-list").filter(|name| !name.is_empty());
        if let Some(next) = before.and_then(|name| self.lists.get(name)) {
            start = *next;
        } else if e.attr_ns(TEXT, "continue-numbering") == Some("true")
            && let Some(next) = self.counters.get(&key)
        {
            start = *next;
        }
        let mut list = List { level, start, out: Vec::new(), content: Vec::new(), notes: Vec::new() };
        let mut count = 0;
        let mut master = None;
        for item in items {
            let is_header = item.is(TEXT, "list-header");
            if !is_header {
                if count == 0
                    && let Some(first) = item.attr_ns(TEXT, "start-value").and_then(int)
                {
                    start = first.max(0);
                    list.start = start;
                }
                count += 1;
            }
            let wanted = item.elements().find(|e| is_paragraph(e)).filter(|_| is_main);
            let wanted = wanted.and_then(|e| self.styles.master_name(e));
            if wanted.is_some() && wanted != master {
                list.flush();
                list.out.extend(wanted.clone().map(Flow::Master));
                master = wanted;
                list.start = start + count - i64::from(!is_header);
            }
            let mut found = Item::default();
            for child in item.elements() {
                if is_paragraph(child) {
                    let flow = self.paragraph(child)?;
                    self.sort(flow, is_main, &mut list, &mut found);
                } else if child.is(TEXT, "list") {
                    let flow = self.list(child, depth + 1, name, is_main)?;
                    let is_plain = |part: &Flow| match part {
                        Flow::Block(block) => block.kind == Kind::List,
                        Flow::Note(_) => true,
                        Flow::Master(_) => false,
                    };
                    if !flow.iter().all(is_plain) {
                        found.lifted.extend(flow);
                        continue;
                    }
                    for part in flow {
                        match part {
                            Flow::Block(block) => found.lists.push(*block),
                            Flow::Note(note) => list.notes.push(note),
                            Flow::Master(_) => {}
                        }
                    }
                } else {
                    let flow = self.container(child)?.into_iter().map(Flow::from).collect();
                    self.sort(flow, is_main, &mut list, &mut found);
                }
            }
            if !found.text.is_empty() {
                list.content.push(block(Kind::Text, Content::Spans(found.text)));
            }
            list.content.extend(found.lists);
            if !found.lifted.is_empty() {
                list.flush();
                list.out.extend(found.lifted);
                list.start = start + count;
            }
        }
        list.flush();
        let next = start + count;
        self.counters.insert(key, next);
        if let Some(name) = e.attr_ns(XML, "id").filter(|name| !name.is_empty()) {
            self.lists.insert(name.into(), next);
        }
        Ok(list.out)
    }

    /// Sorts what stands in an item of a list.
    fn sort(&mut self, flow: Vec<Flow>, is_main: bool, list: &mut List, item: &mut Item) {
        for part in flow {
            let mut block = match part {
                Flow::Note(note) => {
                    if is_main { &mut list.notes } else { &mut self.notes }.push(note);
                    continue;
                }
                Flow::Block(block) => block,
                Flow::Master(_) => continue,
            };
            let is_text = matches!(block.kind, Kind::Text | Kind::RefText | Kind::DocTitle | Kind::ParagraphTitle);
            match &mut block.content {
                Content::Spans(spans) if is_text => {
                    if !spans.is_empty() {
                        if !item.text.is_empty() {
                            push_text(&mut item.text, "\n", Styles::NONE);
                        }
                        extend(&mut item.text, std::mem::take(spans));
                    }
                }
                _ if block.kind == Kind::List => item.lists.push(*block),
                _ => item.lifted.push(Flow::Block(block)),
            }
        }
    }

    fn index(&mut self, e: &Element) -> Result<Option<Block>> {
        let mut out = Vec::new();
        for paragraph in e.descendants().filter(|e| is_paragraph(e)) {
            let flow = self.paragraph(paragraph)?;
            for found in self.blocks(flow) {
                let is_empty = match &found.content {
                    Content::Plain(text) => text.is_empty(),
                    Content::Spans(spans) => spans.is_empty(),
                    Content::Blocks(blocks) => blocks.is_empty(),
                };
                if !is_empty {
                    out.push(block(Kind::Text, found.content));
                }
            }
        }
        Ok((!out.is_empty()).then(|| block(Kind::Index, Content::Blocks(out))))
    }

    pub fn grid(&mut self, table: &Element) -> Result<Grid> {
        Grid::read(table, self, |reader| &mut reader.shared.tables, Self::cell)
    }

    fn table(&mut self, table: &Element) -> Result<Option<Block>> {
        let html = self.grid(table)?.html();
        Ok((!html.is_empty()).then(|| plain_block(Kind::Table, html)))
    }

    /// A picture in the element around it, and its description.
    fn picture(&mut self, frame: &Element, image: &Element) -> Result<(Option<Picture>, String)> {
        let name = resolve(image.attr_ns(XLINK, "href").unwrap_or_default(), &self.base);
        let mut data = name.as_ref().map(|name| self.package.picture(name)).transpose()?.flatten();
        if data.is_none() {
            let own = image.descendants().find(|e| e.is(OFFICE, "binary-data")).and_then(Element::text);
            data = own.and_then(|text| decode_base64(&text));
        }
        let parts = ["title", "desc"].map(|name| trimmed(frame.child(SVG, name)));
        let description = parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join(" ");
        let picture = match data.filter(|data| !data.is_empty()) {
            Some(data) => {
                let kind = name.as_ref().and_then(|name| self.package.kind_of(name)).unwrap_or_default();
                convert(&data, name.as_deref().unwrap_or_default(), kind, frame)?
            }
            None => None,
        };
        Ok((picture, description))
    }

    /// The chart in a part of the document that is an object.
    fn chart(&mut self, root: &Element, base: String, preview: Option<Picture>) -> Result<Option<Block>> {
        let Some(chart) = first(root, CHART, "chart") else { return Ok(None) };
        let outside = std::mem::replace(&mut self.base, base);
        let tables = std::iter::once(root).chain(root.descendants()).filter(|e| e.is(TABLE, "table"));
        let grids = tables.map(|table| self.grid(table)).collect::<Result<Vec<Grid>>>();
        self.base = outside;
        let grids = grids?;
        let places =
            [(CHART, "values-cell-range-address"), (CHART, "label-cell-address"), (TABLE, "cell-range-address")];
        let parts = std::iter::once(chart).chain(chart.descendants());
        let used = parts.flat_map(|e| places.map(|(ns, name)| bounds(e.attr_ns(ns, name)?)));
        let shown = union(used.flatten()).zip(grids.first()).map(|(bounds, grid)| grid.cropped(bounds));
        let shown = shown.filter(|grid| !grid.rows.is_empty()).or_else(|| {
            let mut all = grids.into_iter().filter(|grid| !grid.rows.is_empty());
            all.next().filter(|_| all.next().is_none())
        });
        Ok(shown.map(|grid| {
            let mut out = plain_block(Kind::Chart, grid.html());
            out.image.inline = preview;
            out
        }))
    }

    /// What a frame shows: as a part of a line, and as blocks.
    fn frame(&mut self, frame: &Element) -> Result<(Option<Atom>, Vec<Block>)> {
        let image = first_inside(frame, DRAW, "image");
        let mut preview = None;
        if let Some(object) = frame.descendants().find(|e| e.is(DRAW, "object")) {
            let part = resolve_object(object.attr_ns(XLINK, "href").unwrap_or_default(), &self.base);
            let (own, name) = match (object.descendants().find(|e| e.is(MATH, "math")), part) {
                (Some(math), _) => return self.object(math, self.base.clone(), image, frame, &mut preview),
                (None, Some(part)) => (self.package.xml(&part)?, part),
                (None, None) => (None, String::new()),
            };
            if let Some(root) = own {
                return self.object(&root, name, image, frame, &mut preview);
            }
        }
        self.frame_without_object(frame, image, preview)
    }

    fn object<'e>(
        &mut self,
        root: &Element,
        name: String,
        image: Option<(&'e Element, &'e Element)>,
        frame: &Element,
        preview: &mut Option<(Option<Picture>, String)>,
    ) -> Result<(Option<Atom>, Vec<Block>)> {
        if let Some(latex) = first(root, MATH, "math").and_then(math) {
            return Ok((Some(Atom::Math(latex)), Vec::new()));
        }
        let shown = image.map(|(around, image)| self.picture(around, image)).transpose()?;
        let picture = shown.as_ref().and_then(|(picture, _)| picture.clone());
        *preview = shown;
        if let Some(chart) = self.chart(root, name, picture)? {
            return Ok((None, vec![chart]));
        }
        self.frame_without_object(frame, image, preview.take())
    }

    fn frame_without_object<'e>(
        &mut self,
        frame: &Element,
        image: Option<(&'e Element, &'e Element)>,
        preview: Option<(Option<Picture>, String)>,
    ) -> Result<(Option<Atom>, Vec<Block>)> {
        if let Some(text) = frame.descendants().find(|e| e.is(DRAW, "text-box")) {
            return Ok((None, self.container(text)?));
        }
        if let Some(table) = frame.descendants().find(|e| e.is(TABLE, "table"))
            && let Some(table) = self.table(table)?
        {
            return Ok((None, vec![table]));
        }
        let shown = match (preview, image) {
            (Some(shown), _) => Some(shown),
            (None, Some((around, image))) => Some(self.picture(around, image)?),
            (None, None) => None,
        };
        Ok(match shown {
            Some((Some(picture), text)) => {
                (Some(Atom::Image(picture.clone(), text.clone())), vec![image_block(picture, text)])
            }
            Some((None, text)) if !text.is_empty() => {
                (Some(Atom::Text(Segment { text, styles: Styles::NONE, link: None })), Vec::new())
            }
            _ => (None, Vec::new()),
        })
    }

    pub fn frame_blocks(&mut self, frame: &Element) -> Result<Vec<Block>> {
        let (atom, blocks) = self.frame(frame)?;
        if !blocks.is_empty() {
            return Ok(blocks);
        }
        Ok(match atom {
            Some(Atom::Math(latex)) => vec![plain_block(Kind::Equation, latex)],
            Some(atom @ Atom::Text(_)) => {
                let content = atoms_spans(&[atom]);
                if content.is_empty() { Vec::new() } else { vec![block(Kind::Text, Content::Spans(content))] }
            }
            _ => Vec::new(),
        })
    }

    pub fn element(&mut self, e: &Element) -> Result<Vec<Block>> {
        match (e.ns.as_deref().unwrap_or_default(), &*e.name) {
            (TEXT, "p" | "h") => {
                let flow = self.paragraph(e)?;
                Ok(self.blocks(flow))
            }
            (TEXT, "list") => {
                let flow = self.list(e, 0, None, false)?;
                Ok(self.blocks(flow))
            }
            (OFFICE, "annotation") => {
                let note = self.annotation(e)?;
                if !note.is_empty() {
                    self.notes.push(note);
                }
                Ok(Vec::new())
            }
            (TABLE, "table") => Ok(self.table(e)?.into_iter().collect()),
            (DRAW, "frame") => self.frame_blocks(e),
            (TEXT, "section" | "index-body" | "index-title") | (DRAW, "g" | "custom-shape") => self.container(e),
            (TEXT, "table-of-content" | "alphabetical-index" | "bibliography" | "illustration-index") => {
                Ok(self.index(e)?.into_iter().collect())
            }
            _ => Ok(Vec::new()),
        }
    }

    pub fn container(&mut self, e: &Element) -> Result<Vec<Block>> {
        let mut out = Vec::new();
        for child in e.elements() {
            out.extend(self.element(child)?);
        }
        Ok(out)
    }

    /// Adds blocks to a cell, those that can be there.
    fn put_blocks(&mut self, blocks: Vec<Block>, is_image_shown: bool, out: &mut String) {
        for block in blocks {
            if let Some(apart) = &mut self.cell_blocks
                && matches!(block.kind, Kind::Image | Kind::Chart | Kind::Equation)
            {
                apart.push(block);
                continue;
            }
            if is_image_shown && block.kind == Kind::Image {
                continue;
            }
            match (&block.content, &block.image.inline) {
                (Content::Plain(html), _) if matches!(block.kind, Kind::Table | Kind::Chart) && !html.is_empty() => {
                    *out += html;
                }
                (_, Some(picture)) => *out += &format!("<img src=\"{}\"/>", picture.uri()),
                _ => {}
            }
        }
    }

    fn cell_paragraph(&mut self, e: &Element, out: &mut String) -> Result<()> {
        let atoms = self.noted_atoms(e)?;
        let keeps_images = self.cell_blocks.is_none();
        *out += &format!("<p>{}</p>", atoms_html(&atoms, keeps_images));
        for atom in atoms {
            if let Atom::Blocks(blocks, is_image) = atom {
                self.put_blocks(blocks, is_image && keeps_images, out);
            }
        }
        Ok(())
    }

    fn noted_atoms(&mut self, e: &Element) -> Result<Vec<Atom>> {
        let atoms = self.atoms(e)?;
        self.notes.extend(atoms.iter().filter_map(|atom| match atom {
            Atom::Note(note) => Some(note.clone()),
            _ => None,
        }));
        Ok(atoms)
    }

    /// What stands in a cell, as HTML.
    fn cell(&mut self, cell: &Element) -> Result<String> {
        let mut out = String::new();
        for child in cell.elements() {
            if is_paragraph(child) {
                self.cell_paragraph(child, &mut out)?;
            } else if child.is(TEXT, "list") {
                out += &self.list_html(child, 0, None)?;
            } else if child.is(TABLE, "table") {
                out += &self.grid(child)?.html();
            } else if child.is(DRAW, "frame") {
                let keeps_images = self.cell_blocks.is_none();
                let (atom, blocks) = self.frame(child)?;
                let is_image = matches!(atom, Some(Atom::Image(..)));
                out += &atoms_html(atom.as_slice(), keeps_images);
                self.put_blocks(blocks, is_image && keeps_images, &mut out);
            }
        }
        Ok(out)
    }

    fn list_html(&mut self, e: &Element, depth: usize, outside: Option<&str>) -> Result<String> {
        let name = named(e, outside);
        let mut out = String::new();
        let Some(level) = self.styles.list_level(name, depth) else {
            for child in e.elements().filter(|e| is_item(e)).flat_map(Element::elements) {
                if is_paragraph(child) {
                    self.cell_paragraph(child, &mut out)?;
                } else if child.is(TEXT, "list") {
                    out += &self.list_html(child, depth + 1, name)?;
                }
            }
            return Ok(out);
        };
        let tag = if level.is_ordered { "ol" } else { "ul" };
        out += &match level.start {
            1 => format!("<{tag}>"),
            start if level.is_ordered => format!("<{tag} start=\"{start}\">"),
            _ => format!("<{tag}>"),
        };
        for item in e.elements().filter(|e| is_item(e)) {
            let is_header = item.is(TEXT, "list-header");
            if !is_header {
                out += "<li>";
            }
            for child in item.elements() {
                if is_paragraph(child) {
                    let html = atoms_html(&self.noted_atoms(child)?, true);
                    out += &if is_header { format!("<li>{html}</li>") } else { html };
                } else if child.is(TEXT, "list") && !is_header {
                    out += &self.list_html(child, depth + 1, name)?;
                }
            }
            if !is_header {
                out += "</li>";
            }
        }
        Ok(out + &format!("</{tag}>"))
    }
}

/// The style of a list, or that of the one around it.
fn named<'e>(list: &'e Element, outside: Option<&'e str>) -> Option<&'e str> {
    style_name(list).filter(|name| !name.is_empty()).or(outside)
}

fn math(e: &Element) -> Option<String> {
    mathml::Math::from_xml(e).latex().filter(|latex| !latex.is_empty())
}

/// What an item of a list holds.
#[derive(Default)]
struct Item {
    text: Vec<Span>,
    lists: Vec<Block>,
    /// What cannot stand in a list.
    lifted: Vec<Flow>,
}

/// A list while it is read. It may be cut into several ones.
struct List {
    level: Option<super::styles::Level>,
    start: i64,
    out: Vec<Flow>,
    content: Vec<Block>,
    notes: Vec<String>,
}

impl List {
    fn flush(&mut self) {
        let content = std::mem::take(&mut self.content);
        match self.level {
            None => self.out.extend(content.into_iter().map(Flow::from)),
            Some(level) if !content.is_empty() => {
                let mut list = block(Kind::List, Content::Blocks(content));
                list.hints.is_ordered = level.is_ordered;
                list.hints.start = level.is_ordered.then_some(self.start);
                self.out.push(list.into());
            }
            Some(_) => {}
        }
        self.out.extend(self.notes.drain(..).map(Flow::Note));
    }
}

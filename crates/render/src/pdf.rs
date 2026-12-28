//! PDF files: the port of `render/_internal/pdf`.
//!
//! Text flows over pages of its own, or stands in the boxes of the pages that
//! the document was made from.

mod boxes;
mod fonts;
mod inline;
mod keep;
mod spatial;
mod style;
mod table;

use blocks::block::{Block, Kind};
use blocks::document::Document;
use blocks::span::{self, Span};
use pyext::url::{Local, OFFICE_LINK_SCHEMES, safe_link};
use pyext::{log, re};
use soup::Soup;
use typeset::{Body, Display, Failed, Flow, Font, Fragment, Image, Info, Link, Look, Paragraph, Sheet, Style, Table};

use crate::Mode;
use crate::anchors::{self, anchor, is_annotation};
use crate::files::Files;
use crate::grid::Size;
use crate::items;
use crate::plan::{Planned, plan};
use crate::prepared::{self, Error, Prepared, Result};
use inline::{Inline, Text};
use keep::Room;
use std::rc::Rc;
use style::{ACCENT, MUTED, Styles};
use table::{Form, broken};

const LOG: log::Logger = log::Logger("pdf");

/// Where the text of a file stands.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Layout {
    /// As in the source if it was a PDF file whose page sizes are known.
    #[default]
    Auto,
    Reflow,
    Original,
}

const A4: (f64, f64) = (210.0 * MILLIMETRE, 297.0 * MILLIMETRE);
const MILLIMETRE: f64 = 72.0 / 2.54 * 0.1;
const SHEET: Sheet = Sheet { width: A4.0, height: A4.1, margin: 20.0 * MILLIMETRE, padding: 6.0 };

/// The place of a block in the document, for messages.
#[derive(Clone, Copy)]
struct Place {
    page: usize,
    index: Option<usize>,
    kind: Kind,
}

impl Place {
    fn of(page: usize, block: &Block) -> Place {
        Place { page, index: block.index, kind: block.kind }
    }

    fn describe(self) -> String {
        let index = self.index.map_or("None".into(), |index| index.to_string());
        format!("page_idx={}, block_index={index}, block_type={}", self.page, self.kind.name())
    }
}

struct Writer<'a> {
    files: Option<&'a Files>,
    styles: Styles,
    inline: Inline,
    /// The room for a block.
    width: f64,
    height: f64,
    /// Whether blocks stand in the boxes of the source.
    is_original: bool,
    /// How the pictures on this page are turned.
    turns: Vec<(usize, i32)>,
}

/// Fails if a document can be written in no way, as Python does. `files` are
/// the pictures that are not in the document itself.
pub fn render(
    document: &Document,
    files: Option<&Files>,
    title: Option<&str>,
    layout: Layout,
) -> std::result::Result<Vec<u8>, String> {
    let title = title_of(document, title);
    let info = |subject: &'static str| Info {
        title: title.clone(),
        author: "DocVortex",
        subject,
        creator: "DocVortex PDF Renderer",
        keywords: "DocVortex, MiddleJson, PDF",
    };
    if document.suffix != "pdf" && layout == Layout::Original {
        return Err(format!("the pages of a {} file are not known", document.suffix));
    }
    if document.suffix == "pdf" && layout != Layout::Reflow {
        match boxes::sizes(document) {
            Ok(sizes) => {
                let info = info("Original block layout rendering from MiddleJson");
                return boxes::render(document, files, &sizes, &info).map_err(why);
            }
            Err(why) if layout == Layout::Original => return Err(why),
            Err(why) => LOG.warning(&why),
        }
    }
    let info = info("Semantic document rendering from MiddleJson");
    flowing(document, files, &info).map_err(why)
}

fn why((Error::Refused(why) | Error::Broken(why)): Error) -> String {
    why
}

impl From<Failed> for Error {
    fn from(_: Failed) -> Error {
        broken()
    }
}

fn title_of(document: &Document, title: Option<&str>) -> String {
    let clean = |text: &str| {
        let text = inline::clean(text).replace('\x7f', "\u{fffd}");
        pyext::strip(&re!(r"\s+").sub(" ", &text)).to_string()
    };
    let blocks = document.pages.iter().flat_map(|page| &page.blocks);
    let title = match title {
        Some(title) => clean(title),
        None => blocks
            .filter(|block| block.kind == Kind::DocTitle)
            .map(|block| clean(&block.plain()))
            .find(|title| !title.is_empty())
            .unwrap_or_default(),
    };
    if title.is_empty() { "DocVortex Document".into() } else { title }
}

fn flowing(document: &Document, files: Option<&Files>, info: &Info) -> Result<Vec<u8>> {
    let room = Room {
        width: A4.0 - 2.0 * (SHEET.margin + SHEET.padding),
        height: A4.1 - 2.0 * (SHEET.margin + SHEET.padding),
    };
    let mut writer = Writer {
        files,
        styles: Styles::new(),
        inline: Inline::new(&anchors::all(&document.pages)),
        width: room.width,
        height: room.height,
        is_original: false,
        turns: Vec::new(),
    };
    let mut story: Vec<Flow> = Vec::new();
    for planned in plan(&document.pages, Mode::Default).iter().flatten() {
        let kind = planned.block.kind;
        if planned.is_removed || kind.is_auxiliary() {
            continue;
        }
        let mut flows = writer.block(planned)?;
        if matches!(kind, Kind::Image | Kind::Table | Kind::Chart) {
            while story.last().is_some_and(Flow::keeps_with_next) {
                flows.splice(..0, story.pop());
            }
        }
        let has_images = flows.iter().any(|flow| matches!(flow.body, Body::Image(_)));
        story.extend(match kind {
            Kind::Text | Kind::RefText | Kind::List => keep::paragraphs(flows, room)?,
            Kind::Image => keep::images(flows, room)?,
            Kind::Table | Kind::Chart if has_images => keep::images(flows, room)?,
            Kind::Table | Kind::Chart => keep::tables(flows, room)?,
            _ => flows,
        });
    }
    if story.is_empty() {
        story.push(Body::Space(1.0, 1.0).into());
    }
    Ok(typeset::build(story, SHEET, info)?)
}

fn has_picture(block: &Block) -> bool {
    !block.image.is_empty()
}

fn has_table(html: &str) -> bool {
    re!(r"(?i)<table\b").is_match(html)
}

/// The text of HTML, or the text itself if it is none.
fn plain_text(content: &str) -> String {
    const SHOWN: [&str; 20] = [
        "a",
        "b",
        "blockquote",
        "br",
        "code",
        "div",
        "em",
        "eq",
        "i",
        "li",
        "ol",
        "p",
        "pre",
        "span",
        "strong",
        "sub",
        "sup",
        "table",
        "u",
        "ul",
    ];
    if content.is_empty() {
        return String::new();
    }
    let soup = Soup::parse(content);
    let text = if soup.find_all(0, &SHOWN).is_empty() { content.to_string() } else { soup.text(0, "\n", false) };
    pyext::strip(&re!(r"[ \t]+").sub(" ", &text)).to_string()
}

fn without_links(spans: &[Span]) -> Vec<Span> {
    let flat = |span: &Span| match span {
        Span::Link { content, .. } => content.clone(),
        other => vec![other.clone()],
    };
    spans.iter().flat_map(flat).collect()
}

/// The text of HTML as a span. Python stops if there is none.
fn shown_text(html: &str) -> Result<Span> {
    Some(plain_text(html)).filter(|text| !text.is_empty()).map(Span::text).ok_or_else(broken)
}

/// A link to a place in the document. Python stops at one that is not safe.
fn link_to(place: &str, content: &[Span]) -> Result<Span> {
    let url = safe_link(&format!("#{place}"), OFFICE_LINK_SCHEMES, Local::BELOW).ok_or_else(broken)?;
    Ok(Span::Link { url, content: without_links(content) })
}

impl Writer<'_> {
    fn paragraph(&mut self, spans: &[Span], style: &Rc<Style>, place: Place, anchor: Option<&str>) -> Flow {
        let width = self.width;
        self.inline.paragraph(Text { spans, style, kind: place.kind, anchor, keeps_lines: false, width }).into()
    }

    /// A paragraph in which lines end where they do in the text.
    fn lines(&mut self, spans: &[Span], style: &Rc<Style>, place: Place, width: f64) -> Paragraph {
        self.inline.paragraph(Text { spans, style, kind: place.kind, anchor: None, keeps_lines: true, width })
    }

    fn plain(&mut self, text: &str, style: &Rc<Style>, place: Place) -> Flow {
        let width = self.width;
        self.lines(&[Span::text(if text.is_empty() { " " } else { text })], style, place, width).into()
    }

    fn block(&mut self, planned: &Planned) -> Result<Vec<Flow>> {
        let block = &*planned.block;
        let place = Place::of(planned.page, block);
        Ok(match block.kind {
            Kind::Text | Kind::RefText => {
                let spans = span::join(planned.parts.iter().copied());
                let anchor = anchor(block).filter(|_| block.kind == Kind::Text);
                vec![self.paragraph(&spans, &self.styles.body.clone(), place, anchor)]
            }
            Kind::DocTitle | Kind::ParagraphTitle => {
                let style = self.styles.heading(block.level.unwrap_or(1)).clone();
                vec![self.paragraph(block.spans(), &style, place, anchor(block))]
            }
            Kind::PageFootnote => {
                vec![self.paragraph(block.spans(), &self.styles.footnote.clone(), place, anchor(block))]
            }
            Kind::Equation => vec![self.equation(block, place)?],
            Kind::List => self.list(block, planned.page, 0),
            Kind::Index => self.contents(block, planned.page, 0)?,
            Kind::Image => self.figure(block, planned.page)?,
            Kind::Table => self.table(block, planned.page)?,
            Kind::Chart => self.chart(block, planned.page)?,
            Kind::Code => self.code(block, planned.page),
            _ => return Err(Error::Broken(format!("a block of the kind {}", block.kind.name()))),
        })
    }

    fn equation(&mut self, block: &Block, place: Place) -> Result<Flow> {
        let latex = block.plain();
        let latex = pyext::strip(&latex);
        if !latex.is_empty() {
            let (formula, tag) = texmath::split_tag(latex);
            let size = self.styles.body.size;
            let formula = if formula.is_empty() { latex } else { formula };
            let drawn = self.inline.formulas.draw(formula, true, size).and_then(|formula| {
                let Some(tag) = tag.filter(|tag| !tag.is_empty()) else { return Some((formula, None)) };
                let is_plain = re!(r"\A[\w .,:+\-/]+\z").is_match(tag);
                let tag = if is_plain { format!("\\mathrm{{({tag})}}") } else { format!("({tag})") };
                let tag = self.inline.formulas.draw(&tag, false, size)?;
                Some((formula, Some(tag)))
            });
            if let Some((formula, tag)) = drawn {
                return Ok(Display::new(formula, tag, size).into());
            }
            LOG.warning(&format!("cannot draw a formula ({})", place.describe()));
        }
        if has_picture(block)
            && let Some(prepared) = self.prepare(block, place)?
        {
            return Ok(self.picture(prepared, Some(block), None));
        }
        if !latex.is_empty() {
            return Ok(self.plain(&pyext::expand_tabs(latex, 4), &self.styles.formula.clone(), place));
        }
        Ok(self.placeholder("formula unavailable", place, None, None))
    }

    fn list(&mut self, block: &Block, page: usize, depth: usize) -> Vec<Flow> {
        let mut flows = Vec::new();
        let needs_bullets = items::needs_bullets(block);
        for child in block.children() {
            if child.kind == Kind::List {
                flows.extend(self.list(child, page, depth + 1));
                continue;
            }
            let mut spans = child.spans().to_vec();
            let mut has_mark = items::parse(&spans).mark != items::Mark::None;
            if needs_bullets && !has_mark && !pyext::strip(&span::plain(&spans)).is_empty() {
                spans.insert(0, Span::text("- "));
                has_mark = items::parse(&spans).mark != items::Mark::None;
            }
            let style = Style {
                left: (depth + usize::from(has_mark)) as f64 * 14.0,
                first_left: if has_mark { -14.0 } else { 0.0 },
                space_after: 3.0,
                ..(*self.styles.body).clone()
            };
            flows.push(self.paragraph(&spans, &Rc::new(style), Place::of(page, child), None));
        }
        flows
    }

    fn contents(&mut self, block: &Block, page: usize, depth: usize) -> Result<Vec<Flow>> {
        let mut flows = Vec::new();
        for child in block.children() {
            if child.kind == Kind::Index {
                flows.extend(self.contents(child, page, depth + 1)?);
                continue;
            }
            let content = items::without_page(child.spans());
            if content.is_empty() {
                continue;
            }
            let mut spans = vec![Span::text("• ")];
            match child.anchor.as_deref().filter(|anchor| !anchor.is_empty()) {
                Some(anchor) => spans.push(link_to(anchor, &content)?),
                None => spans.extend(content),
            }
            let style = Style {
                left: (depth + 1) as f64 * 14.0,
                first_left: -10.0,
                space_after: 3.0,
                ..(*self.styles.body).clone()
            };
            flows.push(self.paragraph(&spans, &Rc::new(style), Place::of(page, child), None));
        }
        Ok(flows)
    }

    /// The text above or below a figure or table.
    fn note(&mut self, block: &Block, page: usize) -> Flow {
        let is_caption = block.kind.name().ends_with("caption");
        let style = if is_caption { &self.styles.caption } else { &self.styles.footnote };
        self.paragraph(block.spans(), &style.clone(), Place::of(page, block), anchor(block))
    }

    fn figure(&mut self, block: &Block, page: usize) -> Result<Vec<Flow>> {
        let mut flows = Vec::new();
        for child in block.children() {
            if is_annotation(child.kind) {
                flows.push(self.note(child, page));
                continue;
            }
            let text = plain_text(&child.plain());
            let name = Some(text.as_str()).filter(|text| !text.is_empty()).or(block.sub_type.as_deref());
            let name = name.filter(|name| !name.is_empty()).unwrap_or("image");
            let (flow, is_shown) = self.picture_or_box(child, page, name)?;
            flows.push(flow);
            if !is_shown && !pyext::strip(&child.plain()).is_empty() {
                let style = self.styles.footnote.clone();
                flows.push(self.paragraph(&[shown_text(&child.plain())?], &style, Place::of(page, child), None));
            }
        }
        Ok(flows)
    }

    fn table(&mut self, block: &Block, page: usize) -> Result<Vec<Flow>> {
        let mut flows = Vec::new();
        for child in block.children() {
            if is_annotation(child.kind) {
                flows.push(self.note(child, page));
                continue;
            }
            let place = Place::of(page, child);
            let content = child.plain();
            let html = pyext::strip(&content);
            let style = self.styles.plain_table.clone();
            if html.is_empty() {
                flows.push(self.picture_or_box(child, page, "table")?.0);
            } else if has_table(html) {
                match self.tables(html, place) {
                    Ok(tables) => {
                        flows.extend(tables);
                        continue;
                    }
                    Err(Error::Refused(why)) => LOG.warning(&format!("{why} ({})", place.describe())),
                    Err(error) => return Err(error),
                }
                if has_picture(child)
                    && let Some(prepared) = self.prepare(child, place)?
                {
                    flows.push(self.picture(prepared, Some(child), None));
                    continue;
                }
                let text = plain_text(html);
                if !text.is_empty() {
                    flows.push(self.plain(&text, &style, place));
                }
                flows.push(self.placeholder("table unavailable", place, None, None));
            } else {
                flows.push(self.plain(&content, &style, place));
            }
        }
        Ok(flows)
    }

    fn chart(&mut self, block: &Block, page: usize) -> Result<Vec<Flow>> {
        let mut flows = Vec::new();
        for child in block.children() {
            if is_annotation(child.kind) {
                flows.push(self.note(child, page));
                continue;
            }
            let place = Place::of(page, child);
            let has_picture = has_picture(child);
            let mut is_shown = false;
            if has_picture {
                let kind = block.sub_type.as_deref().filter(|kind| !kind.is_empty()).unwrap_or("chart");
                let (flow, done) = self.picture_or_box(child, page, kind)?;
                flows.push(flow);
                is_shown = done;
            }
            let content = child.plain();
            let html = pyext::strip(&content);
            let style = self.styles.body.clone();
            if has_table(html) {
                match self.tables(html, place) {
                    Ok(tables) => flows.extend(tables),
                    Err(Error::Refused(why)) => {
                        LOG.warning(&format!("{why} ({})", place.describe()));
                        if !is_shown {
                            flows.push(self.plain(&plain_text(html), &style, place));
                        }
                    }
                    Err(error) => return Err(error),
                }
            } else if !html.is_empty() && !is_shown {
                flows.push(self.paragraph(&[shown_text(html)?], &style, place, None));
            } else if html.is_empty() && !has_picture {
                flows.push(self.placeholder("chart unavailable", place, None, None));
            }
        }
        Ok(flows)
    }

    fn code(&mut self, block: &Block, page: usize) -> Vec<Flow> {
        let mut flows = Vec::new();
        for child in block.children() {
            let place = Place::of(page, child);
            let style = self.styles.code.clone();
            flows.push(match child.kind {
                Kind::CodeBody => self.plain(&child.plain(), &style, place),
                Kind::AlgorithmBody => self.lines(child.spans(), &style, place, self.width).into(),
                _ => self.note(child, page),
            });
        }
        flows
    }

    fn tables(&mut self, html: &str, place: Place) -> Result<Vec<Flow>> {
        let (soup, width) = (Soup::parse(html), self.width);
        let size = if self.is_original { Size::Small } else { Size::Divided };
        table::tables(self, &soup, place, width, Form::Flowing(size))
    }

    /// The picture of a block, or what stands for it, and whether it is shown.
    fn picture_or_box(&mut self, block: &Block, page: usize, name: &str) -> Result<(Flow, bool)> {
        let place = Place::of(page, block);
        if let Some(prepared) = self.prepare(block, place)? {
            return Ok((self.picture(prepared, Some(block), None), true));
        }
        let image = &block.image;
        let url = image.url.as_deref().filter(|_| image.path.is_none() && image.inline.is_none());
        Ok((self.placeholder(&format!("image unavailable: {name}"), place, None, url), false))
    }

    fn prepare(&self, block: &Block, place: Place) -> Result<Option<Prepared>> {
        match prepared::of_block(&block.image, self.files) {
            Ok(prepared) => Ok(Some(prepared)),
            Err(Error::Refused(why)) => {
                LOG.warning(&format!("{why} ({})", place.describe()));
                Ok(None)
            }
            Err(error) => Err(error),
        }
    }

    /// A picture as wide as it was on its page, or as its number of pixels.
    fn picture(&self, picture: Prepared, block: Option<&Block>, most: Option<f64>) -> Flow {
        let (across, down) = (f64::from(picture.width), f64::from(picture.height));
        if self.is_original {
            return self.boxed_picture(picture, block, most);
        }
        let room = most.map_or(self.width, |most| most.max(1.0));
        let share = block.and_then(|block| block.bbox).map(|bbox| room * (bbox[2] - bbox[0]));
        let mut width = share.unwrap_or(across / 96.0 * 72.0).min(room).max(room.min(5.0 * MILLIMETRE));
        let mut height = width * down / across.max(1.0);
        let most = self.height - 10.0;
        if height > most {
            let scale = most / height;
            width *= scale;
            height *= scale;
        }
        Image { file: picture.data, width, height, space: 5.0 }.into()
    }

    /// A box with a text for something that cannot be shown.
    fn placeholder(&mut self, label: &str, place: Place, width: Option<f64>, url: Option<&str>) -> Flow {
        const HEIGHT: f64 = 18.0 * MILLIMETRE;
        const LONGEST: usize = 320;
        LOG.warning(&format!("{label} ({})", place.describe()));
        let url = url.filter(|url| !url.is_empty());
        if self.is_original {
            return self.boxed_placeholder(label, place, width, url);
        }
        let label = re!(r"\s+").sub(" ", label);
        let label = pyext::slice(pyext::strip(&label), 0, LONGEST);
        let label = if label.is_empty() { "content unavailable" } else { label };
        let style = self.styles.placeholder.clone();
        let mut fragments = inline::pieces(label, &style);
        let plain = |size, color| Look::new(Font::HELVETICA, size, color);
        let line_end = Fragment::line_end(Rc::new(plain(style.size, MUTED)));
        if let Some(url) = url {
            let mut look = plain(style.size, ACCENT);
            look.links.push(Link { number: 0, to: pyext::strip(url).into() });
            fragments.push(line_end.clone());
            fragments.extend(inline::split_signs(url, &Rc::new(look)));
        }
        fragments.push(line_end);
        fragments.extend(inline::split_signs(&place.describe(), &Rc::new(plain(7.0, MUTED))));
        let width = width.map_or(self.width, |width| width.min(self.width).max(1.0));
        Table::boxed(Paragraph::new(style, fragments).into(), width, HEIGHT, 5.0, style::BOX).into()
    }
}

//! Books: the port of `render/_internal/epub`.

mod anchors;
mod element;
mod identifier;
mod markup;
mod pictures;

use blocks::block::{Block, Kind};
use blocks::document::Document;
use blocks::post::Page;
use blocks::span::{self, Span, Styles};
use pyext::date::Time;
use pyext::re;
use pyext::url::Url;

use crate::Mode;
use crate::anchors::is_annotation;
use crate::assets;
use crate::files::Files;
use crate::html::blocks::Marks;
use crate::html::inline::quote;
use crate::html::visible;
use crate::items::{self, Item, Mark, Numerals};
use crate::plan::{Planned, plan};
use anchors::Anchors;
use element::Element;
use pictures::Pictures;

/// The facts about a book. Those that are not given are found or made.
#[derive(Clone, Debug, Default)]
pub struct Options {
    pub title: Option<String>,
    pub authors: Vec<String>,
    /// A tag such as `en` or `zh-CN`.
    pub language: Option<String>,
    pub identifier: Option<String>,
    /// When it was last changed: now, if not given.
    pub modified: Option<Time>,
}

struct Facts {
    title: String,
    authors: Vec<String>,
    language: String,
    identifier: String,
    modified: Time,
}

impl Facts {
    fn new(document: &Document, options: &Options) -> Result<Self, String> {
        let is_blank = |text: &String| pyext::strip(text).is_empty();
        let mut texts = options.title.iter().chain(&options.identifier).chain(&options.authors);
        if texts.any(is_blank) {
            return Err("the title, the identifier and the authors must not be empty".into());
        }
        let language = pyext::strip(options.language.as_deref().unwrap_or("und")).to_string();
        if !re!(r"^[A-Za-z]{2,8}(?:-[A-Za-z0-9]{1,8})*\Z").is_match(&language) {
            return Err("the language must be a tag as in BCP 47".into());
        }
        let clean = |text: &String| pyext::strip(&visible(text)).to_string();
        let modified = options.modified.unwrap_or_else(Time::now);
        if modified.year < 1000 {
            return Err("the year must have four digits".into());
        }
        let blocks = document.pages.iter().flat_map(|page| &page.blocks);
        let titles = blocks.filter(|block| block.kind == Kind::DocTitle).map(Block::plain);
        let title = options.title.as_ref().map(clean);
        let title = title.or_else(|| titles.map(|title| clean(&title)).find(|title| !title.is_empty()));
        let title = title.unwrap_or_else(|| "DocVortex Document".into());
        let authors: Vec<String> = options.authors.iter().map(clean).collect();
        let given = options.identifier.as_ref().map(|name| visible(pyext::strip(name)));
        let identifier = given.unwrap_or_else(|| identifier::of(document, &title, &authors, &language));
        Ok(Self { title, authors, language, identifier, modified })
    }
}

/// `files` are the pictures that are not in the document itself.
pub fn render(document: &Document, options: &Options, files: Option<&Files>) -> Result<Vec<u8>, String> {
    let facts = Facts::new(document, options)?;
    let pages = &document.pages;
    let anchors = Anchors::new(pages);
    let entries = navigation(pages, &anchors, &facts.title);
    let mut writer = Writer { anchors, pictures: Pictures::new(files), has_math: false };
    let content = writer.book(pages, &facts);
    let mut zip = pack::Writer::new(Some(facts.modified));
    zip.store("mimetype", b"application/epub+zip");
    let mut add = |name: &str, text: String| {
        // XML cannot have these, and Python stops at them.
        let is_wrong = |c| matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}');
        if text.contains(is_wrong) {
            return Err("the text has signs that XML cannot have".to_string());
        }
        zip.add(name, text.as_bytes());
        Ok(())
    };
    add("META-INF/container.xml", container())?;
    add("EPUB/package.opf", package(&facts, &writer.pictures, writer.has_math))?;
    add("EPUB/nav.xhtml", contents(&facts, entries))?;
    add("EPUB/text/content.xhtml", content)?;
    zip.add("EPUB/styles/docvortex.css", include_bytes!("epub/docvortex.css"));
    for (name, (_, data)) in &writer.pictures.all {
        zip.add(&format!("EPUB/assets/{name}"), data);
    }
    Ok(zip.finish())
}

/// Text with ends of lines as XML has them.
fn clean(text: &str) -> String {
    visible(text).replace("\r\n", "\n").replace('\r', "\n")
}

const DOCTYPE: &str = "<!DOCTYPE html>\n";
const HTML: &str = "application/xhtml+xml";

fn html(facts: &Facts) -> Element {
    let html = Element::new("html").set("xmlns", "http://www.w3.org/1999/xhtml");
    let html = html.set("xmlns:epub", "http://www.idpf.org/2007/ops");
    html.set("xml:lang", &facts.language).set("lang", &facts.language)
}

fn head(title: &str, style: &str) -> Element {
    let style = Element::new("link").set("rel", "stylesheet").set("href", style).set("type", "text/css");
    let charset = Element::new("meta").set("charset", "utf-8");
    Element::new("head").with(charset).with(Element::new("title").with_text(title)).with(style)
}

fn container() -> String {
    let file = Element::new("rootfile").set("full-path", "EPUB/package.opf");
    let file = file.set("media-type", "application/oebps-package+xml");
    let root = Element::new("container").set("xmlns", "urn:oasis:names:tc:opendocument:xmlns:container");
    root.set("version", "1.0").with(Element::new("rootfiles").with(file)).document("", true)
}

fn package(facts: &Facts, pictures: &Pictures, has_math: bool) -> String {
    let text = |name: &str, text: &str| Element::new(name).with_text(text);
    let mut metadata = Element::new("metadata")
        .with(text("dc:identifier", &facts.identifier).set("id", "pub-id"))
        .with(text("dc:title", &facts.title))
        .with(text("dc:language", &facts.language));
    facts.authors.iter().for_each(|author| metadata.push(text("dc:creator", author)));
    metadata.push(text("meta", &facts.modified.to_string()).set("property", "dcterms:modified"));
    let item =
        |id: &str, href: &str, kind: &str| Element::new("item").set("id", id).set("href", href).set("media-type", kind);
    let mut content = item("content", "text/content.xhtml", HTML);
    if has_math {
        content.put("properties", "mathml");
    }
    let mut manifest = Element::new("manifest")
        .with(item("nav", "nav.xhtml", HTML).set("properties", "nav"))
        .with(content)
        .with(item("style", "styles/docvortex.css", "text/css"));
    for (number, (name, (kind, _))) in (1..).zip(&pictures.all) {
        manifest.push(item(&format!("asset-{number}"), &format!("assets/{name}"), kind));
    }
    Element::new("package")
        .set("xmlns", "http://www.idpf.org/2007/opf")
        .set("xmlns:dc", "http://purl.org/dc/elements/1.1/")
        .set("version", "3.0")
        .set("unique-identifier", "pub-id")
        .set("xml:lang", &facts.language)
        .with(metadata)
        .with(manifest)
        .with(Element::new("spine").with(Element::new("itemref").set("idref", "content")))
        .document("", true)
}

/// A line of the table of contents.
struct Entry {
    title: String,
    href: String,
    below: Vec<Entry>,
}

impl Entry {
    fn new(title: &str, id: &str) -> Self {
        Self { title: title.into(), href: format!("text/content.xhtml#{}", quote(id)), below: Vec::new() }
    }

    fn write(self) -> Element {
        let link = Element::new("a").set("href", self.href).with_text(self.title);
        let item = Element::new("li").with(link);
        if self.below.is_empty() { item } else { item.with(entries("ol", self.below)) }
    }
}

fn entries(name: &str, all: Vec<Entry>) -> Element {
    all.into_iter().map(Entry::write).fold(Element::new(name), Element::with)
}

/// The contents that the document itself has, or those that its titles make.
fn navigation(pages: &[Page], anchors: &Anchors, title: &str) -> Vec<Entry> {
    fn of_index(block: &Block, anchors: &Anchors) -> Vec<Entry> {
        let mut out: Vec<Entry> = Vec::new();
        // The first entries may be those of a list in the list.
        let mut has_own = false;
        for child in block.children() {
            if child.kind == Kind::Index {
                let below = of_index(child, anchors);
                match out.last_mut().filter(|_| has_own) {
                    Some(last) => last.below.extend(below),
                    None => out.extend(below),
                }
                continue;
            }
            let title = span::plain(&items::without_page(child.spans()));
            let title = pyext::strip(&title);
            if let Some(id) = anchors.get(child.anchor.as_deref()).filter(|_| !title.is_empty()) {
                out.push(Entry::new(title, id));
                has_own = true;
            }
        }
        out
    }
    let blocks = pages.iter().flat_map(|page| &page.blocks);
    let mut found = blocks.filter(|block| block.kind == Kind::Index).map(|block| of_index(block, anchors));
    if let Some(entries) = found.find(|entries| !entries.is_empty()) {
        return entries;
    }
    if anchors.titles.is_empty() {
        return vec![Entry::new(title, "content-start")];
    }
    // Those that are open, with the outermost one first.
    let mut open: Vec<(i64, Entry)> = vec![(i64::MIN, Entry::new("", ""))];
    let close = |open: &mut Vec<(i64, Entry)>, level: i64| {
        while open.len() > 1 && open.last().is_some_and(|(own, _)| *own >= level) {
            let (_, entry) = open.pop().expect("there is one");
            open.last_mut().expect("the outermost one stays").1.below.push(entry);
        }
    };
    for title in &anchors.titles {
        close(&mut open, title.level);
        open.push((title.level, Entry::new(&title.text, &title.id)));
    }
    close(&mut open, i64::MIN);
    open.swap_remove(0).1.below
}

fn contents(facts: &Facts, all: Vec<Entry>) -> String {
    let title = |name: &str, text: &str| Element::new(name).with_text(text);
    let list = Element::new("nav").set("id", "toc").set("role", "doc-toc").set("epub:type", "toc");
    let list = list.with(title("h1", "Table of Contents")).with(entries("ol", all));
    let start = Element::new("a").set("href", "text/content.xhtml#content-start").set("epub:type", "bodymatter");
    let start = Element::new("li").with(start.with_text("Start of Content"));
    let marks = Element::new("nav").set("id", "landmarks").set("hidden", "hidden").set("epub:type", "landmarks");
    let marks = marks.with(title("h2", "Landmarks")).with(Element::new("ol").with(start));
    let head = head(&format!("{} — Table of Contents", facts.title), "styles/docvortex.css");
    html(facts).with(head).with(Element::new("body").with(list).with(marks)).document(DOCTYPE, true)
}

struct Writer<'a> {
    anchors: Anchors,
    pictures: Pictures<'a>,
    has_math: bool,
}

/// Whether readers would drop some of the spaces.
fn has_wide_spaces(text: &str) -> bool {
    text.trim_matches([' ', '\t', '\n']).len() < text.len() || text.contains("  ") || text.contains(['\t', '\n'])
}

fn some(element: Element) -> Option<Element> {
    element.is_visible().then_some(element)
}

/// An element that is only there if it has others in it.
fn filled(element: Element) -> Option<Element> {
    element.has_elements().then_some(element)
}

impl Writer<'_> {
    fn book(&mut self, pages: &[Page], facts: &Facts) -> String {
        let mut article = Element::new("article").set("id", "content-start").set("class", "docvortex-document");
        for planned in plan(pages, Mode::Default).iter().flatten() {
            if planned.is_removed || planned.block.kind.is_auxiliary() {
                continue;
            }
            let Some(content) = self.block(planned) else { continue };
            let mut wrapper = Element::with_class("div", "docvortex-block")
                .set("data-page-idx", planned.page.to_string())
                .set("data-block-type", planned.block.kind.name());
            if let Some(index) = planned.block.index {
                wrapper.put("data-block-index", index.to_string());
            }
            article.push(wrapper.with(content));
        }
        let body = Element::with_class("body", "docvortex-epub-body").with(article);
        html(facts).with(head(&facts.title, "../styles/docvortex.css")).with(body).document(DOCTYPE, false)
    }

    fn block(&mut self, planned: &Planned) -> Option<Element> {
        let block = &*planned.block;
        let id = self.anchors.of_block(planned.page, block).map(str::to_string);
        let with_id = |element: Element| match id {
            Some(id) => element.set("id", id),
            None => element,
        };
        match block.kind {
            Kind::Text | Kind::RefText => {
                let is_text = block.kind == Kind::Text;
                let class = if is_text { "docvortex-text" } else { "docvortex-ref-text" };
                let mut paragraph = with_id(Element::with_class("p", class));
                self.spans(&mut paragraph, &span::join(planned.parts.iter().copied()), false);
                some(paragraph)
            }
            Kind::DocTitle | Kind::ParagraphTitle => {
                if pyext::strip(&block.plain()).is_empty() {
                    return None;
                }
                let level = block.level.unwrap_or(1).clamp(1, 6);
                let class = format!("docvortex-heading docvortex-heading--{level}");
                let mut title = with_id(Element::with_class(&format!("h{level}"), &class));
                self.spans(&mut title, block.spans(), false);
                Some(title)
            }
            Kind::PageFootnote => {
                let note = Element::with_class("aside", "docvortex-page-footnote").set("epub:type", "footnote");
                let mut note = with_id(note.set("role", "doc-footnote"));
                self.spans(&mut note, block.spans(), false);
                some(note)
            }
            Kind::Equation => {
                let mut formula = Element::with_class("div", "docvortex-equation");
                let latex = block.plain();
                if !pyext::strip(&latex).is_empty() {
                    self.formula(&mut formula, &latex, true);
                } else if let Some(source) = self.pictures.of_block(&block.image) {
                    formula.push(Element::new("img").set("src", source).set("alt", "formula"));
                }
                some(formula)
            }
            Kind::List => self.list(block),
            Kind::Index => {
                let list = self.contents(block)?;
                let contents = Element::with_class("nav", "docvortex-index");
                Some(contents.set("aria-label", "Table of contents").with(list))
            }
            _ => {
                let class = format!("docvortex-figure docvortex-figure--{}", block.kind.name());
                let mut figure = Element::with_class("figure", &class);
                for child in block.children() {
                    let part = if is_annotation(child.kind) { self.annotation(child) } else { self.body(block, child) };
                    part.into_iter().for_each(|part| figure.push(part));
                }
                filled(figure)
            }
        }
    }

    fn list(&mut self, block: &Block) -> Option<Element> {
        let leaves = block.children().iter().filter(|child| child.kind != Kind::List);
        let shown = leaves.filter(|child| !pyext::strip(&child.plain()).is_empty());
        let parsed: Vec<Item> = shown.map(|child| items::parse(child.spans())).collect();
        let marks = Marks::of(&parsed, items::needs_bullets(block));
        let is_numbered = matches!(marks, Marks::Numbers(_));
        let class = format!("docvortex-list {}", marks.class());
        let mut list = Element::with_class(if is_numbered { "ol" } else { "ul" }, &class);
        if let Marks::Numbers(numerals) = marks {
            let kind = match numerals {
                Numerals::Decimal => None,
                Numerals::LowerAlpha => Some("a"),
                Numerals::UpperAlpha => Some("A"),
                Numerals::LowerRoman => Some("i"),
                Numerals::UpperRoman => Some("I"),
            };
            kind.into_iter().for_each(|kind| list.put("type", kind));
            if let Some(Mark::Number(first, _)) = parsed.first().map(|item| item.mark).filter(|mark| !is_one(*mark)) {
                list.put("start", first.to_string());
            }
        }
        let mut last: Option<Element> = None;
        let mut next = None;
        for child in block.children() {
            if child.kind == Kind::List {
                let Some(inner) = self.list(child) else { continue };
                last.get_or_insert_with(|| Element::with_class("li", "docvortex-list-item--orphan")).push(inner);
                continue;
            }
            last.take().into_iter().for_each(|item| list.push(item));
            let parsed = items::parse(child.spans());
            let is_written = marks == Marks::Written;
            let mut item = Element::new("li");
            if is_written {
                item.put("class", "docvortex-list-item--explicit");
            }
            if let (true, Mark::Number(number, _)) = (is_numbered, parsed.mark) {
                if *next.get_or_insert(number) != number {
                    item.put("value", number.to_string());
                }
                next = Some(number + 1);
            }
            if is_written {
                item.push(Element::with_class("span", "docvortex-list-marker").with_text(&*parsed.sign));
            }
            let mut content = Element::with_class("span", "docvortex-list-content");
            if marks == Marks::References && parsed.mark != Mark::Bullet {
                let start = Span::text([&*parsed.before, &*parsed.sign, &*parsed.after].concat());
                let whole = std::iter::once(start).chain(parsed.body).collect();
                self.spans(&mut content, &span::normalize(whole), false);
            } else {
                self.spans(&mut content, &parsed.body, false);
            }
            last = Some(item.with(content));
        }
        last.into_iter().for_each(|item| list.push(item));
        filled(list)
    }

    fn contents(&mut self, block: &Block) -> Option<Element> {
        let mut list = Element::new("ul");
        let mut last: Option<Element> = None;
        for child in block.children() {
            if child.kind == Kind::Index {
                let Some(inner) = self.contents(child) else { continue };
                last.get_or_insert_with(|| Element::with_class("li", "docvortex-list-item--orphan")).push(inner);
                continue;
            }
            let spans = items::without_page(child.spans());
            if pyext::strip(&span::plain(&spans)).is_empty() {
                continue;
            }
            last.take().into_iter().for_each(|item| list.push(item));
            let mut item = Element::new("li");
            if let Some(id) = self.anchors.get(child.anchor.as_deref()) {
                let mut link = Element::new("a").set("href", format!("#{}", quote(id)));
                self.spans(&mut link, &spans, false);
                item.push(link);
            } else {
                self.spans(&mut item, &spans, false);
            }
            last = Some(item);
        }
        last.into_iter().for_each(|item| list.push(item));
        filled(list)
    }

    fn annotation(&mut self, block: &Block) -> Option<Element> {
        let kind = block.kind.name();
        let role = if kind.ends_with("caption") { "docvortex-caption" } else { "docvortex-footnote" };
        let mut text = Element::with_class("p", &format!("{role} {role}--{}", kind.replace('_', "-")));
        self.spans(&mut text, block.spans(), false);
        let mut text = some(text)?;
        if let Some(id) = self.anchors.take_annotation(block.anchor.as_deref()) {
            text.put("id", id);
        }
        Some(text)
    }

    fn body(&mut self, block: &Block, body: &Block) -> Option<Element> {
        let class = |part: &str| format!("docvortex-visual-body docvortex-visual-body--{part}");
        let mut out = Element::with_class("div", &class(block.kind.name()));
        let content = body.plain();
        let is_blank = pyext::strip(&content).is_empty();
        let kind = block.sub_type.as_deref().filter(|kind| !kind.is_empty());
        let picture = |writer: &mut Self, name: &str, class: &str| {
            let source = writer.pictures.of_block(&body.image)?;
            Some(Element::new("img").set("src", source).set("alt", name).set("class", class))
        };
        match body.kind {
            Kind::ImageBody => {
                let text = markup::plain(&content);
                let name = if text.is_empty() { kind.unwrap_or("image") } else { &text };
                picture(self, name, "docvortex-image").into_iter().for_each(|image| out.push(image));
                if !is_blank {
                    let mut inner = Element::with_class("div", "docvortex-image-content");
                    if markup::is_markup(&content) {
                        self.markup(&mut inner, &content);
                    } else {
                        inner.push_lines(&clean(&content));
                    }
                    some(inner).into_iter().for_each(|inner| out.push(inner));
                }
            }
            Kind::TableBody => {
                if !is_blank && markup::is_markup(&content) {
                    self.markup(&mut out, &content);
                } else if !is_blank {
                    out.push(Element::with_class("pre", "docvortex-table-text").with_text(visible(&content)));
                }
                if !out.is_visible() {
                    let image = picture(self, "table", "docvortex-table-image");
                    image.into_iter().for_each(|image| out.push(image));
                }
            }
            Kind::ChartBody => {
                let image = picture(self, kind.unwrap_or("chart"), "docvortex-chart-image");
                image.into_iter().for_each(|image| out.push(image));
                if !is_blank {
                    let mut inner = Element::with_class("div", "docvortex-chart-content");
                    if markup::is_markup(&content) {
                        self.markup(&mut inner, &content);
                    } else {
                        inner.push(Element::new("pre").with_text(visible(&content)));
                    }
                    some(inner).into_iter().for_each(|inner| out.push(inner));
                }
            }
            Kind::AlgorithmBody => {
                let mut text = Element::with_class("div", "docvortex-algorithm");
                self.spans(&mut text, body.spans(), true);
                return Some(out.with(text));
            }
            _ => {
                let language = markup::language(block.language.as_deref().unwrap_or_default());
                let mut code = Element::new("code").with_text(visible(&content));
                language.into_iter().for_each(|name| code.put("class", format!("language-{name}")));
                return Some(out.with(Element::with_class("pre", "docvortex-code").with(code)));
            }
        }
        some(out)
    }

    /// Adds text with its styles. An algorithm keeps the ends of its lines, and
    /// its formulas stand apart.
    fn spans(&mut self, parent: &mut Element, spans: &[Span], is_algorithm: bool) {
        let is_formula = |span: &Span| matches!(span, Span::Equation { .. });
        for (at, span) in spans.iter().enumerate() {
            if is_algorithm && at > 0 && is_formula(span) && is_formula(&spans[at - 1]) {
                parent.push_text(" ");
            }
            self.span(parent, span, is_algorithm);
        }
    }

    fn span(&mut self, parent: &mut Element, span: &Span, is_algorithm: bool) {
        let text = |parent: &mut Element, content: &str| match is_algorithm {
            true => parent.push_text(&clean(content)),
            false => parent.push_lines(&clean(content)),
        };
        match span {
            Span::Text { content, styles } => {
                let mut around = Vec::new();
                if has_wide_spaces(content) {
                    around.push(Element::with_class("span", "docvortex-preserve-whitespace"));
                }
                if styles.has(Styles::EMPHASIS) {
                    around.push(Element::with_class("span", "docvortex-text-emphasis"));
                }
                const NAMES: [(Styles, &str); 6] = [
                    (Styles::STRIKETHROUGH, "s"),
                    (Styles::ITALIC, "em"),
                    (Styles::BOLD, "strong"),
                    (Styles::UNDERLINE, "u"),
                    (Styles::SUPERSCRIPT, "sup"),
                    (Styles::SUBSCRIPT, "sub"),
                ];
                let own = NAMES.iter().filter(|(style, _)| styles.has(*style));
                around.extend(own.map(|(_, name)| Element::new(name)));
                let Some(mut inner) = around.pop() else { return text(parent, content) };
                text(&mut inner, content);
                parent.push(around.into_iter().rfold(inner, |inner, outer| outer.with(inner)));
            }
            Span::Code { content } => {
                let mut code = Element::new("code");
                text(&mut code, content);
                parent.push(code);
            }
            Span::Equation { content } => self.formula(parent, content, false),
            Span::Link { url, content } => match self.link(url) {
                Some(mut link) => {
                    content.iter().for_each(|span| self.span(&mut link, span, is_algorithm));
                    parent.push(link);
                }
                None => content.iter().for_each(|span| self.span(parent, span, is_algorithm)),
            },
        }
    }

    fn formula(&mut self, parent: &mut Element, latex: &str, is_block: bool) {
        let latex = pyext::strip(latex);
        if latex.is_empty() {
            return;
        }
        if let Some(math) = texmath::mathml(latex, is_block).ok().and_then(|math| read_math(&math)) {
            parent.push(math);
            self.has_math = true;
            return;
        }
        let look = if is_block { "block" } else { "inline" };
        let class = format!("docvortex-latex-fallback docvortex-latex-fallback--{look}");
        parent.push(Element::with_class("code", &class).with_text(visible(latex)));
    }

    /// The start of a link, if the address leads anywhere.
    fn link(&self, address: &str) -> Option<Element> {
        let address = visible(address);
        let address = pyext::strip(&address);
        if address.is_empty() || address.starts_with("//") || address.starts_with('\\') {
            return None;
        }
        let link = Element::new("a");
        if let Some(name) = address.strip_prefix('#') {
            let id = self.anchors.get(Some(&pyext::unquote(name)))?;
            let link = link.set("href", format!("#{}", quote(id)));
            let is_note = self.anchors.is_note(id);
            return Some(if is_note { link.set("epub:type", "noteref").set("role", "doc-noteref") } else { link });
        }
        let url = Url::split(address).filter(Url::is_port_valid)?;
        let is_good = match url.scheme.as_str() {
            "http" | "https" => url.has_host() && !url.has_user(),
            "mailto" | "tel" => !url.path.is_empty(),
            _ => false,
        };
        is_good.then(|| link.set("href", assets::escape(address)))
    }
}

fn is_one(mark: Mark) -> bool {
    matches!(mark, Mark::Number(1, _))
}

/// MathML as elements; `None` if it is not whole.
fn read_math(text: &str) -> Option<Element> {
    /// As deep as libxml2 reads.
    const MAX_DEPTH: usize = 256;
    fn read(element: &xml::Element, depth: usize) -> Option<Element> {
        let mut out = Element::new(&element.name);
        if depth == 1 {
            out.put("xmlns", element.ns.as_deref()?);
        }
        for attribute in &element.attrs {
            out.put(&attribute.name, &*attribute.value);
        }
        for node in &element.children {
            match node {
                xml::Node::Element(inner) if depth < MAX_DEPTH => out.push(read(inner, depth + 1)?),
                xml::Node::Text(text) | xml::Node::CData(text) => out.push_text(text),
                xml::Node::Other => {}
                _ => return None,
            }
        }
        Some(out)
    }
    let root = xml::parse(text.as_bytes()).ok()?;
    if !root.is("http://www.w3.org/1998/Math/MathML", "math") { None } else { read(&root, 1) }
}

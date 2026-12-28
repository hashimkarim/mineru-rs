//! The body of a Word file, block by block: the port of `docx_converter.py`.

use std::collections::HashSet;

use blocks::block::{Block, Content, Kind};
use blocks::span::{self, Span};
use pyext::log::Logger;
use xml::tree::Node;

use super::index::{Anchors, Index, is_flat, level_by_number};
use super::lists::{self, Lists};
use super::pictures::{Resources, is_picture};
use super::styles::Flag;
use super::tables::Tables;
use super::text::{Paragraph, Piece, Token, spans_with};
use super::{File, R, V, W, wrong};
use crate::rich::is_blank;
use crate::{Error, Pages, Result, chart};

const LOG: Logger = Logger("office");
const PLACED: &str = "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing";

pub fn convert(file: &File) -> Result<Pages> {
    let part = file.parts.main.as_str();
    let root = file.trees[part].root();
    let Some(body) = root.child(W, "body") else { return wrong("the document has no body") };
    let mut resources = Resources::new(file);
    let tables = Tables::read(file, body, &mut resources);
    let mut walk = Walk {
        file,
        part,
        resources,
        tables,
        anchors: Anchors::read(body),
        headings: lists::heading_lists(file, body),
        lists: Lists::new(),
        index: Index::new(),
        pages: vec![Vec::new()],
    };
    for node in body.elements() {
        walk.element(node)?;
    }
    walk.margins(body)?;
    Ok(walk.pages)
}

struct Walk<'a> {
    file: &'a File<'a>,
    part: &'a str,
    resources: Resources<'a>,
    tables: Tables<'a>,
    anchors: Anchors,
    /// The lists whose items are headings.
    headings: HashSet<i64>,
    lists: Lists,
    index: Index,
    pages: Pages,
}

/// What a paragraph says.
struct Said<'a> {
    pieces: Vec<Piece<'a>>,
    tokens: Vec<Token>,
}

impl Said<'_> {
    fn spans(&self) -> Vec<Span> {
        spans_with(&self.pieces, &self.tokens)
    }
}

impl<'a> Walk<'a> {
    fn push(&mut self, block: Block) {
        self.pages.last_mut().expect("there is a page").push(block);
    }

    fn paragraph(&self, node: Node<'a>) -> Paragraph<'a> {
        Paragraph { file: self.file, part: self.part, node }
    }

    /// Reads one element of the body.
    fn element(&mut self, node: Node<'a>) -> Result<()> {
        let pictures: Vec<Node> = node.below().filter(|node| is_picture(*node)).collect();
        for drawing in node.below().filter(|node| node.is(W, "drawing")) {
            if let Some(found) = drawing.find(chart::NS, "chart") {
                let html = self.resources.chart(found, self.part)?;
                self.push(Block::new(Kind::Chart, None, Content::Plain(html)));
            }
        }
        self.text_boxes(node)?;
        match node.name() {
            "tbl" => {
                if self.lists.list != -1 {
                    self.lists.close();
                }
                match self.tables.convert(node, &mut self.resources) {
                    Ok(html) => self.push(Block::new(Kind::Table, None, Content::Plain(html))),
                    Err(e) => LOG.warning(&format!("a table cannot be read: {e}")),
                }
            }
            name if !pictures.is_empty() => {
                let is_text = name == "p";
                // Text goes before a picture that floats.
                let is_first = is_text && node.find(PLACED, "anchor").is_some();
                if is_first {
                    self.text(node)?;
                }
                let page = self.pages.last_mut().expect("there is a page");
                self.resources.picture_blocks(&pictures, self.part, page)?;
                if is_text && !is_first {
                    self.text(node)?;
                }
            }
            "sdt" => {
                let Some(content) = node.find(W, "sdtContent") else { return Ok(()) };
                let paragraphs = content.below().filter(|node| node.is(W, "p"));
                if self.is_index(node) {
                    self.read_index(paragraphs);
                } else {
                    for node in paragraphs {
                        self.text(node)?;
                    }
                }
            }
            "p" => self.text(node)?,
            _ => {}
        }
        Ok(())
    }

    fn text_boxes(&mut self, node: Node<'a>) -> Result<()> {
        // The paragraphs of each box.
        let mut boxes: Vec<(Option<u32>, Vec<Node>)> = Vec::new();
        let mut seen: HashSet<u32> = HashSet::new();
        let mut add = |owner: Option<Node<'a>>, node: Node<'a>| {
            if seen.insert(node.id) {
                let owner = owner.map(|owner| owner.id);
                match boxes.iter_mut().find(|(known, _)| *known == owner) {
                    Some((_, paragraphs)) => paragraphs.push(node),
                    None => boxes.push((owner, vec![node])),
                }
            }
        };
        for node in node.below() {
            if node.is(W, "txbxContent") {
                node.below().filter(|inner| inner.is(W, "p")).for_each(|inner| add(Some(node), inner));
            } else if node.is(W, "p") && node.ancestors().any(|outer| outer.is(V, "textbox")) {
                let holds = |text: &str| ["textbox", "shape", "txbx"].iter().any(|part| text.contains(part));
                add(node.ancestors().find(|outer| holds(outer.name()) || holds(outer.ns())), node);
            }
        }
        let place = |node: &Node| {
            let siblings = node.parent().into_iter().flat_map(Node::elements);
            siblings.filter(|other| other.name() == "p").position(|other| other == *node)
        };
        let mut known: HashSet<(String, Option<usize>)> = HashSet::new();
        for (_, paragraphs) in boxes {
            let mut placed: Vec<(Option<usize>, Node)> = paragraphs.iter().map(|node| (place(node), *node)).collect();
            placed.sort_by_key(|(place, _)| *place);
            for (place, node) in placed {
                // The same box can be there in two formats.
                if known.insert((self.paragraph(node).text(), place)) {
                    self.text(node)?;
                }
            }
        }
        Ok(())
    }

    /// Whether the end of a section only changes how the page looks.
    fn is_plain_break(&self, node: Node<'a>) -> bool {
        let Some(section) = node.child(W, "pPr").and_then(|own| own.child(W, "sectPr")) else { return false };
        if !is_blank(&self.paragraph(node).text()) || node.below().any(is_picture) {
            return false;
        }
        let kind = section.child(W, "type").and_then(|kind| kind.attr_ns(W, "val")).unwrap_or("continuous");
        let sides = ["header", "footer", "top", "bottom", "left", "right"];
        let has_none = |edges: Node| sides.iter().all(|side| edges.attr_ns(W, side).is_none_or(|width| width == "0"));
        kind == "continuous" && section.child(W, "pgMar").is_some_and(has_none)
    }

    fn read(&mut self, paragraph: &Paragraph<'a>, text: &str) -> Result<Said<'a>> {
        let pieces = paragraph.pieces()?;
        let tokens = self.resources.formulas(paragraph.node, paragraph.part, text)?;
        Ok(Said { pieces, tokens })
    }

    fn text(&mut self, node: Node<'a>) -> Result<()> {
        let paragraph = self.paragraph(node);
        let text = paragraph.text();
        let mut ends_section = false;
        if node.find(W, "sectPr").is_some() && !self.is_plain_break(node) {
            if text.is_empty() {
                self.pages.push(Vec::new());
            } else {
                ends_section = true;
            }
        }
        let said = self.read(&paragraph, &text)?;
        self.block(&paragraph, &text, &said, ends_section)?;
        if ends_section {
            self.pages.push(Vec::new());
        }
        Ok(())
    }

    fn block(&mut self, paragraph: &Paragraph<'a>, text: &str, said: &Said, ends_section: bool) -> Result<()> {
        let node = paragraph.node;
        let anchor = self.anchors.of(node);
        if self.index_entry(node, text, said)? {
            if self.lists.list != -1 {
                self.lists.close();
            }
            return Ok(());
        }
        self.index = Index::new();

        let (label, level) = self.file.styles.label(node)?;
        let (list, depth) = lists::place(paragraph)?;
        let list = list.filter(|list| *list != 0);
        let place = list.zip(depth);
        let is_title = matches!(label.as_str(), "Title" | "Heading");
        let mut heading = |level: i64, is_numbered: Option<bool>, kind: Kind| {
            let content = said.spans();
            if !content.is_empty() {
                let mut block = Block::new(kind, None, Content::Spans(content));
                block.level = Some(level);
                block.hints.is_numbered = is_numbered;
                block.anchor.clone_from(&anchor);
                self.pages.last_mut().expect("there is a page").push(block);
            }
        };
        if let Some((list, depth)) = place.filter(|_| !is_title) {
            if self.headings.contains(&list) {
                if self.lists.list != -1 {
                    self.lists.close();
                }
                heading(depth + 2, Some(Lists::is_numbered(self.file, list, depth)), Kind::ParagraphTitle);
            } else {
                let content = span::strip(&said.spans());
                self.lists.add(self.file, &mut self.pages, list, depth, content)?;
            }
            if ends_section {
                self.lists.close();
            }
            return Ok(());
        }
        if list.is_none() && self.lists.list != -1 && !is_title {
            self.lists.close();
        }
        if label == "Title" {
            heading(1, None, Kind::DocTitle);
            return Ok(());
        }
        if label.contains("Heading") {
            let is_numbered = place.is_some_and(|(list, depth)| Lists::is_numbered(self.file, list, depth));
            heading(level.map_or(2, |level| (level + 1).max(2)), Some(is_numbered), Kind::ParagraphTitle);
            return Ok(());
        }
        if !said.tokens.is_empty() && is_blank(text) {
            let formulas = said.tokens.iter().filter_map(|token| match token {
                Token::Formula(latex) => Some(latex.as_str()),
                Token::Text(_) => None,
            });
            let latex = formulas.collect::<Vec<_>>().join("\n");
            self.push(Block::new(Kind::Equation, None, Content::Plain(latex)));
            return Ok(());
        }
        let is_usual = matches!(
            label.as_str(),
            "Paragraph" | "Normal" | "Subtitle" | "Author" | "DefaultText" | "ListParagraph" | "ListBullet" | "Quote"
        );
        let is_caption = said.tokens.is_empty() && !is_usual && is_caption(node);
        let content = said.spans();
        let content = if is_caption { content } else { span::strip(&content) };
        if !content.is_empty() {
            let kind = if is_caption { Kind::Caption } else { Kind::Text };
            let mut block = Block::new(kind, None, Content::Spans(content));
            block.anchor = anchor;
            self.push(block);
        }
        Ok(())
    }

    /// Whether something with its own controls is a table of contents.
    fn is_index(&self, node: Node<'a>) -> bool {
        if let Some(own) = node.child(W, "sdtPr") {
            let value = |node: Option<Node<'a>>| node.and_then(|node| node.attr_ns(W, "val")).unwrap_or_default();
            let gallery = value(own.find(W, "docPartGallery"));
            if gallery.contains("Table of Contents") || gallery.to_lowercase().contains("toc") {
                return true;
            }
            let tag = value(own.child(W, "tag")).to_lowercase().replace(' ', "");
            if tag.contains("toc") || tag.contains("contents") {
                return true;
            }
        }
        let paragraphs = node.child(W, "sdtContent").into_iter().flat_map(|content| content.all(W, "p"));
        let is_entry = |node: Node<'a>| {
            let style = self.file.styles.of_paragraph(node).ok().flatten();
            let name = style.and_then(|style| style.name.as_deref()).unwrap_or_default();
            pyext::re!(r"(?i)^(?:TOC|目录)\s*\d+$").is_match(name)
        };
        paragraphs.take(5).any(is_entry)
    }

    fn read_index(&mut self, paragraphs: impl Iterator<Item = Node<'a>>) {
        let mut entries = Vec::new();
        for node in paragraphs {
            let paragraph = self.paragraph(node);
            let text = paragraph.text();
            // Python leaves out an entry that it cannot read.
            let Ok(said) = self.read(&paragraph, &text) else { continue };
            let target = self.anchors.target(node);
            if is_blank(&text) {
                continue;
            }
            let Ok(level) = self.file.styles.index_level(node) else { continue };
            entries.push((level.unwrap_or(0), text, said, target));
        }
        let is_flat = is_flat(entries.iter().map(|(_, text, ..)| text.as_str()));
        self.index = Index::new();
        for (level, text, said, target) in entries {
            let level = if is_flat { 0 } else { level_by_number(level, &text) };
            self.index.add(&mut self.pages, level, span::strip(&said.spans()), target);
        }
        self.index = Index::new();
    }

    /// Adds a paragraph to a table of contents, if its style says that it is
    /// in one.
    fn index_entry(&mut self, node: Node<'a>, text: &str, said: &Said) -> Result<bool> {
        let Some(level) = self.file.styles.index_level(node)? else { return Ok(false) };
        if is_blank(text) {
            return Ok(true);
        }
        let target = self.anchors.target(node);
        // Only a link shows that the first one is an entry.
        if target.is_none() && !self.index.is_started() {
            return Ok(false);
        }
        let base = *self.index.base.get_or_insert(level);
        let level = level_by_number((level - base).max(0), text);
        self.index.add(&mut self.pages, level, span::strip(&said.spans()), target);
        Ok(true)
    }

    /// Adds the headers and footers to the pages of their sections.
    fn margins(&mut self, body: Node<'a>) -> Result<()> {
        const KINDS: [&str; 3] = ["default", "even", "first"];
        let direct = body.elements().filter_map(|node| {
            let own = if node.is(W, "p") { node.child(W, "pPr") } else { None };
            if node.is(W, "sectPr") { Some(node) } else { own.and_then(|own| own.child(W, "sectPr")) }
        });
        let numbers: Vec<u32> = direct.map(|node| node.id).collect();
        let sides = [(Kind::Header, "headerReference"), (Kind::Footer, "footerReference")];
        // What the last sections before had, and its text.
        let mut defined: [[Option<Node>; 3]; 2] = Default::default();
        let mut read: [[Option<Vec<Span>>; 3]; 2] = Default::default();
        for section in body.below().filter(|node| node.is(W, "sectPr")) {
            let page = numbers.iter().position(|id| *id == section.id);
            let has_first = Flag::read(section, "titlePg").get()? == Some(true);
            let is_used = [true, self.file.has_even_pages, has_first];
            for (side, (kind, name)) in sides.iter().enumerate() {
                let mut seen: Vec<String> = Vec::new();
                for at in 0..KINDS.len() {
                    let own = section.all(W, name).find(|node| node.attr_ns(W, "type") == Some(KINDS[at]));
                    if own.is_some() {
                        defined[side][at] = own;
                        read[side][at] = None;
                    }
                    let (Some(page), true, Some(reference)) = (page, is_used[at], defined[side][at]) else { continue };
                    let spans = match &read[side][at] {
                        Some(spans) => spans,
                        None => {
                            let spans = self.margin(reference)?;
                            read[side][at].insert(spans)
                        }
                    };
                    let text = span::plain(spans);
                    let is_number = !text.is_empty() && text.chars().all(pyext::is_digit);
                    if spans.is_empty() || is_number || seen.contains(&text) {
                        continue;
                    }
                    seen.push(text);
                    match self.pages.get_mut(page) {
                        Some(blocks) => blocks.push(Block::new(*kind, None, Content::Spans(spans.clone()))),
                        None => LOG.error("a section with a header or footer has no page"),
                    }
                }
            }
        }
        Ok(())
    }

    /// The text of a header or footer.
    fn margin(&mut self, reference: Node) -> Result<Vec<Span>> {
        let id = reference.attr_ns(R, "id").unwrap_or_default();
        let part = self.file.relations(self.part).and_then(|all| all.part(id));
        let Some((part, tree)) = part.and_then(|part| Some((part, self.file.trees.get(part)?))) else {
            return Err(Error::Unusable("a header or footer is missing".into()));
        };
        let mut out = Vec::new();
        for node in tree.root().all(W, "p") {
            let paragraph = Paragraph { file: self.file, part, node };
            let text = paragraph.text();
            let said = self.read(&paragraph, &text)?;
            if is_blank(&text) && said.tokens.is_empty() {
                continue;
            }
            let content = said.spans();
            if !content.is_empty() {
                if !out.is_empty() {
                    span::push_text(&mut out, " ", span::Styles::NONE);
                }
                span::extend(&mut out, content);
            }
        }
        Ok(out)
    }
}

/// Whether a paragraph has a number that Word counts up.
fn is_caption(node: Node) -> bool {
    node.below().any(|node| node.is(W, "instrText") && node.text().contains("SEQ"))
}

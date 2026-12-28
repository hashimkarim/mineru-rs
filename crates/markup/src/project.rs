//! From the elements of a document to blocks.

mod list;
mod table;

pub(crate) use list::whole_number;

use std::cell::Cell;

use blocks::block::{Block, Content, Hints, Image, Kind, Picture};
use blocks::span::{self, Span, Styles};

use crate::formula::{self, Formula, words};
use crate::style::{Look, Stylesheet};
use crate::tree::{Id, Tree};

pub const BLOCKS: &[&str] = &[
    "address",
    "article",
    "aside",
    "blockquote",
    "body",
    "dd",
    "details",
    "div",
    "dl",
    "dt",
    "figcaption",
    "figure",
    "footer",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
    "header",
    "hr",
    "main",
    "math",
    "nav",
    "ol",
    "p",
    "pre",
    "section",
    "summary",
    "svg",
    "table",
    "ul",
];
pub const SKIPPED: &[&str] = &[
    "audio", "button", "canvas", "embed", "form", "head", "iframe", "input", "noscript", "object", "script", "select",
    "style", "template", "textarea", "video",
];
pub const HEADINGS: &[&str] = &["h1", "h2", "h3", "h4", "h5", "h6"];
const VISUALS: &[&str] = &["img", "image", "pre", "svg", "table"];
pub const XLINK: &str = "{http://www.w3.org/1999/xlink}href";
pub const XML_LANG: &str = "{http://www.w3.org/XML/1998/namespace}lang";
pub const XML_ID: &str = "{http://www.w3.org/XML/1998/namespace}id";

/// Spaces of all kinds that HTML knows as one space.
pub fn one_space(text: &str) -> String {
    pyext::re!(r"[\t\r\n\f ]+").sub(" ", text).into_owned()
}

/// The text of an element on one line, with hidden parts.
pub fn line_text(tree: &Tree, id: Id) -> String {
    pyext::strip(&one_space(&soup::unescape(&tree.full_text(id)))).to_string()
}

/// A picture, or the text in its place.
#[derive(Clone, Debug, Default)]
pub struct Found {
    pub picture: Option<Picture>,
    pub url: Option<String>,
    pub alt: String,
}

/// What a kind of document knows about links, pictures and places in it.
pub trait Context {
    fn link(&self, href: &str) -> Option<String>;
    fn picture(&self, source: &str, alt: &str) -> Option<Found>;
    fn heading_anchor(&self, id: Id) -> Option<&str>;
    /// The text of the heading with this anchor.
    fn heading_label(&self, anchor: &str) -> Option<&str>;
    fn note_anchor(&self, id: Id) -> Option<&str>;
}

/// A piece of text with the elements that it comes from.
#[derive(Clone, Debug, Default)]
struct Run {
    spans: Vec<Span>,
    sources: Vec<Id>,
}

impl Run {
    fn text(text: &str) -> Self {
        let mut spans = Vec::new();
        span::push_text(&mut spans, text, Styles::NONE);
        Self { spans, sources: Vec::new() }
    }

    fn extend(&mut self, other: Self) {
        span::extend(&mut self.spans, other.spans);
        for source in other.sources {
            if !self.sources.contains(&source) {
                self.sources.push(source);
            }
        }
    }

    /// Without spaces around it. `None` if nothing is left.
    fn strip(self) -> Option<Self> {
        let spans = span::strip(&self.spans);
        (!spans.is_empty()).then_some(Self { spans, sources: self.sources })
    }

    fn block(self, kind: Kind) -> Block {
        let sources = self.sources.into_iter().map(Id::number).collect();
        Block { hints: Hints { sources, ..Hints::default() }, ..Block::new(kind, None, Content::Spans(self.spans)) }
    }
}

enum Piece {
    Run(Run),
    Block(Box<Block>),
}

/// Adds a piece, text to text before it.
fn push_piece(pieces: &mut Vec<Piece>, piece: Piece) {
    match (piece, pieces.last_mut()) {
        (Piece::Run(run), Some(Piece::Run(last))) => last.extend(run),
        (Piece::Run(run), _) if run.spans.is_empty() => {}
        (piece, _) => pieces.push(piece),
    }
}

/// The text of the pieces, and the blocks among them.
fn divide(pieces: Vec<Piece>) -> (Run, Vec<Block>) {
    let (mut text, mut blocks) = (Run::default(), Vec::new());
    for piece in pieces {
        match piece {
            Piece::Run(run) => text.extend(run),
            Piece::Block(block) => blocks.push(*block),
        }
    }
    (text, blocks)
}

/// Collects blocks, with text between them as blocks of its own.
#[derive(Default)]
struct Flow {
    blocks: Vec<Block>,
    text: Run,
}

impl Flow {
    fn end_text(&mut self) {
        self.blocks.extend(std::mem::take(&mut self.text).strip().map(|run| run.block(Kind::Text)));
    }

    fn add(&mut self, pieces: Vec<Piece>) {
        for piece in pieces {
            match piece {
                Piece::Run(run) => self.text.extend(run),
                Piece::Block(block) => {
                    self.end_text();
                    self.blocks.push(*block);
                }
            }
        }
    }

    fn add_blocks(&mut self, blocks: Vec<Block>) {
        self.end_text();
        self.blocks.extend(blocks);
    }
}

fn plain(kind: Kind, text: String) -> Block {
    Block::new(kind, None, Content::Plain(text))
}

fn line(kind: Kind, text: &str) -> Block {
    Run::text(text).block(kind)
}

/// Whether a block is a picture, a table, a chart or a listing.
fn is_visual(block: &Block) -> bool {
    matches!(block.kind, Kind::Image | Kind::Table | Kind::Chart | Kind::Code | Kind::Algorithm)
}

#[derive(Clone, Copy, PartialEq)]
enum Note {
    Caption,
    Footnote,
}

/// Whether an element explains a figure, by its name, role or class.
fn note_kind(tree: &Tree, id: Id) -> Option<Note> {
    const CAPTIONS: &[&str] = &[
        "caption",
        "figure-caption",
        "image-caption",
        "table-caption",
        "chart-caption",
        "code-caption",
        "docvortex-caption",
    ];
    const FOOTNOTES: &[&str] = &[
        "footnote",
        "figure-footnote",
        "image-footnote",
        "table-footnote",
        "chart-footnote",
        "code-footnote",
        "docvortex-footnote",
    ];
    if tree.name(id) == "figcaption" {
        return Some(Note::Caption);
    }
    let names = [words(tree, id, "class"), words(tree, id, "id")].concat();
    let roles = words(tree, id, "role");
    let has = |words: &[String], known: &[&str]| words.iter().any(|word| known.contains(&word.as_str()));
    if has(&names, CAPTIONS) || has(&roles, &["caption", "doc-subtitle"]) {
        Some(Note::Caption)
    } else if has(&names, FOOTNOTES) || has(&roles, &["doc-footnote", "note"]) {
        Some(Note::Footnote)
    } else {
        None
    }
}

pub struct Projector<'a, C> {
    pub tree: &'a Tree,
    pub context: &'a C,
    pub sheet: &'a Stylesheet,
    /// Only the first `h1` is the title of the document.
    pub has_one_title: bool,
    pub is_title_done: bool,
    /// Whether blocks note the elements their text comes from.
    pub notes_sources: bool,
    /// Some text is raised and lowered at once, which Python refuses.
    pub has_wrong_styles: Cell<bool>,
}

impl<'a, C: Context> Projector<'a, C> {
    pub fn new(tree: &'a Tree, context: &'a C, sheet: &'a Stylesheet) -> Self {
        Self {
            tree,
            context,
            sheet,
            has_one_title: false,
            is_title_done: false,
            notes_sources: false,
            has_wrong_styles: Cell::new(false),
        }
    }

    fn look(&self, id: Id, outer: Look) -> Look {
        self.sheet.look(self.tree, id, outer)
    }

    fn visible_line(&self, id: Id, look: Look) -> String {
        let text = self.sheet.visible_text(self.tree, id, look);
        pyext::strip(&one_space(&soup::unescape(&text))).to_string()
    }

    fn formula(&self, id: Id) -> Option<Formula> {
        formula::read(self.tree, id)
    }

    fn has_id(&self, id: Id) -> bool {
        let is_set = |name: &str| self.tree.attr(id, name).is_some_and(|value| !value.is_empty());
        self.notes_sources && (is_set("id") || is_set(XML_ID))
    }

    /// The blocks of an element and all in it.
    pub fn convert(&mut self, root: Id) -> Vec<Block> {
        let look = self.look(root, Look::default());
        if look.is_gone {
            return Vec::new();
        }
        let mut blocks = if self.is_figure(root) { self.figure(root, look) } else { self.contents(root, look) };
        self.note_container(root, &mut blocks, look);
        blocks
    }

    /// The text in an element, or `None` if there are blocks in it.
    pub fn line(&mut self, id: Id) -> Option<Vec<Span>> {
        let look = self.look(id, Look::default());
        if look.is_gone {
            return Some(Vec::new());
        }
        let (text, blocks) = divide(self.inline_contents(id, look));
        blocks.is_empty().then(|| span::strip(&text.spans))
    }

    /// The text and pictures of a file that is a drawing.
    pub fn convert_svg(&mut self, root: Id) -> Vec<Block> {
        let look = self.look(root, Look::default());
        if look.is_gone { Vec::new() } else { self.svg(root, look) }
    }

    fn is_figure(&self, id: Id) -> bool {
        match self.tree.name(id) {
            "figure" => true,
            "aside" | "div" | "section" => self.has_explained_visual(id),
            _ => false,
        }
    }

    /// Whether an element holds a figure and, right in it, a text about it.
    fn has_explained_visual(&self, id: Id) -> bool {
        let (notes, others): (Vec<Id>, Vec<Id>) =
            self.tree.children(id).partition(|child| note_kind(self.tree, *child).is_some());
        let is_visual = |id: Id| VISUALS.contains(&self.tree.name(id));
        !notes.is_empty() && others.into_iter().any(|child| self.tree.all(child).any(is_visual))
    }

    fn text_run(&self, text: &str, look: Look) -> Piece {
        let mut spans = Vec::new();
        if !look.is_hidden {
            span::push_text(&mut spans, &one_space(text), look.styles);
            if !text.is_empty() && look.styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT)) {
                self.has_wrong_styles.set(true);
            }
        }
        Piece::Run(Run { spans, sources: Vec::new() })
    }

    /// Text and blocks in an element, in their order.
    fn contents(&mut self, id: Id, look: Look) -> Vec<Block> {
        let mut flow = Flow::default();
        flow.add(vec![self.text_run(self.tree.text(id), look)]);
        let nodes: Vec<Id> = self.tree.nodes(id).collect();
        for child in nodes {
            self.add_child(&mut flow, child, look);
            flow.add(vec![self.text_run(self.tree.tail(child), look)]);
        }
        flow.end_text();
        flow.blocks
    }

    fn add_child(&mut self, flow: &mut Flow, child: Id, look: Look) {
        if !self.tree.is_element(child) {
            flow.add(vec![self.text_run(&self.tree.entity(child), look)]);
        } else if BLOCKS.contains(&self.tree.name(child)) {
            flow.end_text();
            let blocks = self.block(child, look);
            flow.add_blocks(blocks);
        } else {
            let pieces = self.inline(child, look);
            flow.add(pieces);
        }
    }

    /// The first text in a container has its place.
    fn note_container(&self, id: Id, blocks: &mut [Block], look: Look) {
        if look.is_hidden || !self.has_id(id) {
            return;
        }
        let first = blocks.iter_mut().find(|block| block.kind == Kind::Text && !block.spans().is_empty());
        if let Some(block) = first
            && !block.hints.sources.contains(&id.number())
        {
            block.hints.sources.push(id.number());
        }
    }

    pub fn block(&mut self, id: Id, outer: Look) -> Vec<Block> {
        let look = self.look(id, outer);
        if look.is_gone {
            return Vec::new();
        }
        let mut blocks = self.block_contents(id, look);
        self.note_container(id, &mut blocks, look);
        blocks
    }

    fn block_contents(&mut self, id: Id, look: Look) -> Vec<Block> {
        let name = self.tree.name(id);
        if SKIPPED.contains(&name) || name == "hr" {
            return Vec::new();
        }
        if self.context.note_anchor(id).is_some() {
            return self.note(id, look);
        }
        match name {
            "h1" | "h2" | "h3" | "h4" | "h5" | "h6" | "p" => self.paragraph(id, look),
            "ul" | "ol" => {
                let (mut lists, others) = self.list(id, look);
                lists.extend(others);
                lists
            }
            "table" => self.table(id, look),
            "pre" => {
                let text = self.sheet.visible_text(self.tree, id, look);
                if pyext::strip(&text).is_empty() {
                    return Vec::new();
                }
                vec![Block { language: self.language(id), ..plain(Kind::Code, text) }]
            }
            "math" if look.is_hidden => Vec::new(),
            "math" => match self.formula(id) {
                Some(formula) => vec![plain(Kind::Equation, formula.latex)],
                None => {
                    let text = self.visible_line(id, look);
                    if text.is_empty() { Vec::new() } else { vec![line(Kind::Text, &text)] }
                }
            },
            "svg" => self.svg(id, look),
            _ if self.is_figure(id) => self.figure(id, look),
            _ => self.contents(id, look),
        }
    }

    /// A heading or paragraph; pictures in it stand for themselves.
    fn paragraph(&mut self, id: Id, look: Look) -> Vec<Block> {
        let mut blocks: Vec<Block> = Vec::new();
        let mut has_text = false;
        for piece in self.inline_contents(id, look) {
            let run = match piece {
                Piece::Block(block) => {
                    blocks.push(*block);
                    continue;
                }
                Piece::Run(run) => run,
            };
            let Some(mut run) = run.strip() else { continue };
            if has_text {
                blocks.push(run.block(Kind::Text));
                continue;
            }
            has_text = true;
            if !look.is_hidden && self.has_id(id) && !run.sources.contains(&id) {
                run.sources.push(id);
            }
            let name = self.tree.name(id);
            let Some(level) = name.strip_prefix('h').and_then(|level| level.parse::<i64>().ok()) else {
                blocks.push(run.block(Kind::Text));
                continue;
            };
            let mut block = if level == 1 && !(self.has_one_title && self.is_title_done) {
                self.is_title_done = true;
                Block { level: Some(1), ..run.block(Kind::DocTitle) }
            } else {
                let mut block = Block { level: Some(level.clamp(2, 6)), ..run.block(Kind::ParagraphTitle) };
                block.hints.is_numbered = Some(false);
                block
            };
            block.anchor = self.context.heading_anchor(id).map(str::to_string);
            blocks.push(block);
        }
        blocks
    }

    /// A footnote; its first text has the anchor.
    fn note(&mut self, id: Id, look: Look) -> Vec<Block> {
        let mut blocks = self.contents(id, look);
        let mut anchor = self.context.note_anchor(id).map(str::to_string);
        for block in &mut blocks {
            if block.kind == Kind::Text && !block.spans().is_empty() {
                block.kind = Kind::PageFootnote;
                if let Some(anchor) = anchor.take() {
                    block.anchor = Some(anchor);
                }
            }
        }
        blocks
    }

    fn inline_contents(&mut self, id: Id, look: Look) -> Vec<Piece> {
        let mut pieces = Vec::new();
        push_piece(&mut pieces, self.text_run(self.tree.text(id), look));
        let nodes: Vec<Id> = self.tree.nodes(id).collect();
        for child in nodes {
            if self.tree.is_element(child) {
                for piece in self.inline(child, look) {
                    push_piece(&mut pieces, piece);
                }
            } else {
                push_piece(&mut pieces, self.text_run(&self.tree.entity(child), look));
            }
            push_piece(&mut pieces, self.text_run(self.tree.tail(child), look));
        }
        pieces
    }

    /// An element in a line; the first text in it has its place.
    fn inline(&mut self, id: Id, outer: Look) -> Vec<Piece> {
        let mut pieces = self.inline_pieces(id, outer);
        if self.has_id(id) {
            let look = self.look(id, outer);
            let shows = |piece: &&mut Piece| matches!(piece, Piece::Run(run) if !pyext::strip(&span::plain(&run.spans)).is_empty());
            if !look.is_gone
                && !look.is_hidden
                && let Some(Piece::Run(run)) = pieces.iter_mut().find(shows)
                && !run.sources.contains(&id)
            {
                run.sources.push(id);
            }
        }
        pieces
    }

    fn inline_pieces(&mut self, id: Id, outer: Look) -> Vec<Piece> {
        let look = self.look(id, outer);
        let name = self.tree.name(id);
        if look.is_gone || SKIPPED.contains(&name) {
            return Vec::new();
        }
        let boxed = |blocks: Vec<Block>| blocks.into_iter().map(|block| Piece::Block(Box::new(block))).collect();
        match name {
            "br" | "img" | "image" | "math" | "code" if look.is_hidden => return Vec::new(),
            "br" => return vec![Piece::Run(Run::text("\n"))],
            "img" | "image" => return boxed(self.pictures(id, true)),
            "math" => {
                return match self.formula(id) {
                    Some(formula) if formula.is_block => boxed(vec![plain(Kind::Equation, formula.latex)]),
                    Some(formula) => {
                        let mut run = Run::default();
                        span::push_equation(&mut run.spans, &formula.latex);
                        vec![Piece::Run(run)]
                    }
                    None => {
                        let run = Run::text(&self.visible_line(id, look));
                        if run.spans.is_empty() { Vec::new() } else { vec![Piece::Run(run)] }
                    }
                };
            }
            "code" => {
                let content = self.sheet.visible_text(self.tree, id, look);
                if content.is_empty() {
                    return Vec::new();
                }
                return vec![Piece::Run(Run { spans: vec![Span::Code { content }], sources: Vec::new() })];
            }
            name if BLOCKS.contains(&name) => return boxed(self.block(id, outer)),
            _ => {}
        }
        let mut pieces = self.inline_contents(id, look);
        if name == "a" {
            let href = [self.tree.attr(id, "href"), self.tree.attr(id, XLINK)].into_iter().flatten();
            let href = href.into_iter().find(|href| !href.is_empty()).unwrap_or_default();
            if let Some(target) = self.context.link(href) {
                for piece in &mut pieces {
                    if let Piece::Run(run) = piece {
                        let spans = std::mem::take(&mut run.spans);
                        span::push_link(&mut run.spans, spans, &target);
                    }
                }
            }
        }
        pieces
    }

    /// A picture with the text about it, or that text alone.
    fn pictures(&self, id: Id, has_caption: bool) -> Vec<Block> {
        let attr = |names: &[&str]| {
            let values = names.iter().filter_map(|name| self.tree.attr(id, name));
            values.into_iter().find(|value| !value.is_empty()).unwrap_or_default()
        };
        let wanted = pyext::strip(attr(&["alt", "title"]));
        let found = self.context.picture(attr(&["src", "href", XLINK]), wanted);
        let alt = found.as_ref().map_or(wanted, |found| pyext::strip(&found.alt)).to_string();
        let image = found.map_or(Image::default(), |found| Image { inline: found.picture, url: found.url, path: None });
        if image.is_empty() {
            return if alt.is_empty() { Vec::new() } else { vec![line(Kind::Text, &alt)] };
        }
        let mut blocks = vec![Block { image, ..plain(Kind::Image, String::new()) }];
        if has_caption && !alt.is_empty() {
            blocks.push(line(Kind::ImageCaption, &alt));
        }
        blocks
    }

    /// A figure: what it shows, each followed by the texts about it.
    fn figure(&mut self, id: Id, look: Look) -> Vec<Block> {
        let children: Vec<Id> = self.tree.children(id).collect();
        let notes: Vec<(Id, Note)> =
            children.iter().filter_map(|child| note_kind(self.tree, *child).map(|kind| (*child, kind))).collect();
        let is_own = words(self.tree, id, "class").iter().any(|word| word == "docvortex-figure");
        let has_alt_caption = !is_own && notes.is_empty();
        let mut flow = Flow::default();
        flow.add(vec![self.text_run(self.tree.text(id), look)]);
        // For each child the first and the last visual block that it gives.
        let mut shown: Vec<(Id, usize, usize)> = Vec::new();
        let nodes: Vec<Id> = self.tree.nodes(id).collect();
        for child in nodes {
            if !notes.iter().any(|(note, _)| *note == child) {
                let first = flow.blocks.len();
                if ["img", "image"].contains(&self.tree.name(child)) {
                    flow.end_text();
                    let look = self.look(child, look);
                    if !look.is_gone && !look.is_hidden {
                        flow.add_blocks(self.pictures(child, has_alt_caption));
                    }
                } else {
                    self.add_child(&mut flow, child, look);
                }
                flow.add(vec![self.text_run(self.tree.tail(child), look)]);
                let visual: Vec<usize> = (first..flow.blocks.len()).filter(|at| is_visual(&flow.blocks[*at])).collect();
                if let (Some(first), Some(last)) = (visual.first(), visual.last()) {
                    shown.push((child, *first, *last));
                }
            } else {
                flow.add(vec![self.text_run(self.tree.tail(child), look)]);
            }
        }
        flow.end_text();

        // Each text belongs to what stands before it, else to what follows.
        let place = |child: Id| children.iter().position(|other| *other == child);
        let target = |note: Id| {
            let before = shown.iter().rev().find(|(child, ..)| place(*child) < place(note)).map(|(_, _, last)| *last);
            before.or_else(|| shown.iter().find(|(child, ..)| place(*child) > place(note)).map(|(_, first, _)| *first))
        };
        let mut added: Vec<Vec<Block>> = flow.blocks.iter().map(|_| Vec::new()).collect();
        let mut rest = Vec::new();
        for (note, kind) in notes {
            let look = self.look(note, look);
            if look.is_gone {
                continue;
            }
            let target = target(note);
            let parts = target.and_then(|at| match flow.blocks[at].kind {
                Kind::Algorithm => Kind::Code.parts(),
                kind => kind.parts(),
            });
            let kind = parts
                .map_or(Kind::Text, |[_, caption, footnote]| if kind == Note::Caption { caption } else { footnote });
            let out = target.map_or(&mut rest, |at| &mut added[at]);
            for piece in self.inline_contents(note, look) {
                match piece {
                    Piece::Run(run) => out.extend(run.strip().map(|run| run.block(kind))),
                    Piece::Block(block) if block.kind == Kind::Text => out.push(Block { kind, ..*block }),
                    Piece::Block(block) => out.push(*block),
                }
            }
        }
        let mut out = Vec::new();
        for (block, about) in flow.blocks.into_iter().zip(added) {
            out.push(block);
            out.extend(about);
        }
        out.extend(rest);
        out
    }

    /// The texts and pictures in a drawing.
    fn svg(&mut self, id: Id, look: Look) -> Vec<Block> {
        let (mut texts, mut blocks) = (Vec::new(), Vec::new());
        self.visit_svg(id, look, &mut texts, &mut blocks);
        if !texts.is_empty() {
            blocks.insert(0, line(Kind::Text, &texts.join("\n")));
        }
        blocks
    }

    fn visit_svg(&self, id: Id, look: Look, texts: &mut Vec<String>, blocks: &mut Vec<Block>) {
        for child in self.tree.children(id) {
            let look = self.look(child, look);
            if look.is_gone {
                continue;
            }
            match self.tree.name(child) {
                "title" | "desc" | "text" => {
                    let text = self.visible_line(child, look);
                    if !text.is_empty() && !texts.contains(&text) {
                        texts.push(text);
                    }
                }
                "image" if look.is_hidden => {}
                "image" => blocks.extend(self.pictures(child, true)),
                _ => self.visit_svg(child, look, texts, blocks),
            }
        }
    }

    /// The language that a listing names.
    fn language(&self, id: Id) -> Option<String> {
        let is_name = |name: &str| pyext::re!(r"\A[A-Za-z0-9_.+#-]+\Z").is_match(name);
        let codes = self.tree.children(id).filter(|child| self.tree.name(*child) == "code");
        std::iter::once(id).chain(codes).find_map(|id| {
            let named = ["data-language", "data-lang"].into_iter().filter_map(|name| self.tree.attr(id, name));
            if let Some(name) = named.map(pyext::strip).find(|name| is_name(name)) {
                return Some(name.to_string());
            }
            let classes = pyext::split_ws(self.tree.attr(id, "class").unwrap_or_default());
            let named = classes.flat_map(|class| {
                let lower = pyext::casefold(class);
                let prefixes = ["language-", "lang-"].into_iter();
                prefixes.filter(move |prefix| lower.starts_with(prefix)).filter_map(|prefix| class.get(prefix.len()..))
            });
            named.into_iter().find(|name| is_name(name)).map(str::to_string)
        })
    }
}

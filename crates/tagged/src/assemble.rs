//! From the elements of the structure to blocks: the port of the page
//! assembler in `tagged.py`. An element whose content is damaged is left to
//! the analysis that needs no structure.

mod notes;
mod paragraph;
mod raster;
mod spans;
mod table;

use std::cell::OnceCell;
use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use blocks::block::{BBox, Block, Content, Kind, Structure};
use blocks::span::{Span, plain};
use native::glyphs;
use pdfdoc::Document;
use pdfdoc::marks::Stream;
use pdfdoc::paths::{Line as Rule, PathInfo};

use crate::page::{self, Object, Page};
use crate::tree::{Child, Node, NodeId, Tree};

/// The element cannot be made into blocks as a whole.
pub struct Rejected;
type Kept<T> = Result<T, Rejected>;

pub type Members = Arc<[Arc<Object>]>;

/// A block with what is known of it by the structure.
#[derive(Clone, Debug, PartialEq)]
pub struct Tagged {
    pub block: Block,
    /// `None` for a block that the structure does not have.
    pub node: Option<NodeId>,
    /// Of a picture or formula: the objects that draw it.
    pub members: Vec<usize>,
    /// Where a picture leads.
    pub link: Option<String>,
    /// It covers a panel that is drawn before it.
    pub is_on_panel: bool,
    /// The paragraphs that take its place in the end.
    pub parts: Vec<Tagged>,
}

impl Tagged {
    /// A block that was found without the structure.
    pub fn untagged(block: Block) -> Self {
        Self { block, node: None, members: Vec::new(), link: None, is_on_panel: false, parts: Vec::new() }
    }

    /// The name of its element.
    pub fn name(&self) -> Option<&str> {
        self.node.and(self.block.hints.structure.as_ref()).map(|structure| &*structure.node)
    }

    /// The name of the figure or table that it belongs to.
    pub fn owner(&self) -> Option<&str> {
        let structure = self.block.hints.structure.as_ref()?;
        structure.parent.as_deref().or(structure.inferred_parent.as_deref())
    }

    fn structure(&mut self) -> &mut Structure {
        self.block.hints.structure.get_or_insert_default()
    }
}

/// What the structure gives for a page.
#[derive(Clone, Debug, Default)]
pub struct Assembled {
    pub blocks: Vec<Tagged>,
    /// The objects that are taken care of.
    pub claimed: BTreeSet<usize>,
    /// Text beside a linked picture that the structure has inside the link.
    pub released: BTreeSet<usize>,
    /// Text of elements that hold what are several paragraphs on the page.
    pub flattened: BTreeSet<usize>,
    /// Characters that the author replaced with nothing.
    pub suppressed: BTreeSet<usize>,
    /// Characters of plain paragraphs.
    pub body: BTreeSet<usize>,
}

/// One use of a mark with text of its own.
type Instance = (usize, Vec<usize>);

/// What takes effect once the element is accepted.
#[derive(Default)]
struct Pending {
    flattened: BTreeSet<usize>,
    groups: HashSet<Instance>,
    replaced: BTreeSet<usize>,
    punctuation: BTreeSet<usize>,
}

pub struct Assembler<'a> {
    tree: &'a Tree,
    page: &'a Page,
    document: &'a Document,
    drawings: OnceCell<(Vec<Rule>, Vec<PathInfo>)>,
    by_mark: HashMap<(&'a Stream, i64), Vec<Arc<Object>>>,
    members: HashMap<NodeId, Members>,
    formulas: HashMap<NodeId, Option<String>>,
    /// Spaces that PDFium made up and that are not to be read.
    skipped: HashSet<usize>,
    /// A mark behind the text of an object that the structure forgot.
    punctuation: HashMap<usize, Arc<Object>>,
    groups: HashSet<Instance>,
    pending: Pending,
    out: Assembled,
}

/// A piece of a paragraph, or something that interrupts it.
enum Part {
    Text(Vec<Span>, Vec<Arc<Object>>),
    Block(Box<Tagged>),
}

fn is_text(role: &str) -> bool {
    const ROLES: [&str; 14] = [
        "P",
        "Span",
        "H",
        "Title",
        "Caption",
        "Note",
        "FENote",
        "Code",
        "BibEntry",
        "Link",
        "Quote",
        "BlockQuote",
        "Aside",
        "TOCI",
    ];
    ROLES.contains(&role)
}

fn all_glyphs<'a>(members: impl IntoIterator<Item = &'a Arc<Object>>) -> glyphs::Glyphs {
    glyphs::of_chars(members.into_iter().flat_map(|object| &object.chars).map(|c| &**c))
}

fn indices<'a>(members: impl IntoIterator<Item = &'a Arc<Object>>) -> impl Iterator<Item = usize> {
    members.into_iter().flat_map(|object| &object.chars).map(|c| c.index)
}

impl<'a> Assembler<'a> {
    pub fn new(tree: &'a Tree, page: &'a Page, document: &'a Document) -> Self {
        let mut by_mark: HashMap<(&Stream, i64), Vec<Arc<Object>>> = HashMap::new();
        for object in page.objects.iter().filter(|o| o.mcid >= 0 && !o.is_artifact) {
            by_mark.entry((&object.stream, object.mcid)).or_default().push(object.clone());
        }
        let last = page.chars.len().saturating_sub(1);
        let inner = page.chars.iter().enumerate().filter(|(i, _)| 0 < *i && *i < last);
        let is_skipped = |c: &native::model::Char| c.is_generated && (c.is_cjk_space || c.ligature > 0);
        let behind = page
            .objects
            .windows(2)
            .filter(|pair| pair[1].mcid == -1 && pair[0].mcid >= 0 && spans::is_punctuation_of(&pair[0], &pair[1]));
        Self {
            tree,
            page,
            document,
            drawings: OnceCell::new(),
            by_mark,
            members: HashMap::new(),
            formulas: HashMap::new(),
            skipped: inner.filter(|(_, c)| is_skipped(c)).map(|(_, c)| c.index).collect(),
            punctuation: behind.map(|pair| (pair[0].index, pair[1].clone())).collect(),
            groups: HashSet::new(),
            pending: Pending::default(),
            out: Assembled::default(),
        }
    }

    pub fn run(mut self) -> Assembled {
        let roots: Vec<Child> = self.tree.roots.iter().map(|id| Child::Node(*id)).collect();
        let mut blocks = self.visit_all(&roots);
        self.promote_notes(&mut blocks);
        self.out.blocks = blocks;
        self.out
    }

    fn node(&self, id: NodeId) -> &'a Node {
        &self.tree.nodes[id]
    }

    fn drawings(&self) -> &(Vec<Rule>, Vec<PathInfo>) {
        self.drawings.get_or_init(|| self.document.read_drawings(self.page.index).unwrap_or_default())
    }

    /// The objects of marked content on this page.
    fn content(&self, child: &'a Child) -> Option<Vec<Arc<Object>>> {
        let Child::Content { page: Some(page), stream, mcid } = child else { return None };
        let found = || self.by_mark.get(&(stream, *mcid)).cloned().unwrap_or_default();
        (*page == self.page.index).then(found)
    }

    /// All objects of an element on this page, in the element's order.
    fn objects(&mut self, id: NodeId) -> Kept<Members> {
        let node = self.node(id);
        let is_replaced = node.actual_text.is_some() || node.role == "Formula";
        if !node.is_valid || is_replaced && self.tree.pages[id].len() > 1 {
            return Err(Rejected);
        }
        if let Some(members) = self.members.get(&id) {
            return Ok(members.clone());
        }
        let mut out: Vec<Arc<Object>> = Vec::new();
        let mut seen = HashSet::new();
        for child in &node.children {
            let found = match child {
                Child::Node(id) => self.objects(*id)?,
                child => match self.content(child) {
                    Some(found) if found.is_empty() => return Err(Rejected),
                    found => found.unwrap_or_default().into(),
                },
            };
            for object in found.iter() {
                if !seen.insert(object.index) {
                    return Err(Rejected);
                }
                out.push(object.clone());
            }
        }
        let members: Members = out.into();
        self.members.insert(id, members.clone());
        Ok(members)
    }

    fn block(&mut self, id: NodeId, kind: Kind, content: Content) -> Kept<Tagged> {
        let members = self.objects(id)?;
        self.block_of(id, kind, content, &members)
    }

    /// A block of these objects of an element.
    fn block_of(&mut self, id: NodeId, kind: Kind, content: Content, members: &[Arc<Object>]) -> Kept<Tagged> {
        let node = self.node(id);
        let mut notes = HashSet::new();
        if matches!(kind, Kind::Image | Kind::Table) {
            for child in node.child_nodes() {
                if matches!(&*self.node(child).role, "Caption" | "Note" | "FENote") {
                    notes.extend(self.objects(child)?.iter().map(|object| object.index));
                }
            }
        }
        let members: Vec<&Arc<Object>> = members.iter().filter(|o| !notes.contains(&o.index)).collect();
        let bbox = page::hull(members.iter().copied()).and_then(|b| page::normalized(&b, self.page.size));
        let bbox = bbox.ok_or(Rejected)?;
        let mut block = Block::new(kind, Some(bbox), content);
        block.hints.starts_paragraph = true;
        block.hints.structure = Some(Box::new(Structure {
            node: node.name.clone(),
            logical: Some(node.name.clone()),
            ..Structure::default()
        }));
        let is_text =
            matches!(kind, Kind::Text | Kind::ParagraphTitle | Kind::DocTitle | Kind::PageFootnote | Kind::RefText);
        if is_text {
            block.hints.lines = Some(vec![bbox]);
        }
        if !matches!(kind, Kind::List | Kind::Index | Kind::Table) {
            block.hints.glyphs = all_glyphs(members.iter().copied());
        }
        if kind == Kind::Text && matches!(&*node.role, "P" | "BlockQuote" | "Quote") {
            self.out.body.extend(indices(members.iter().copied()));
        }
        let mut tagged = Tagged::untagged(block);
        tagged.node = Some(id);
        if matches!(kind, Kind::Image | Kind::Equation) {
            tagged.members = members.iter().map(|object| object.index).collect();
        }
        Ok(tagged)
    }

    fn list(&mut self, id: NodeId) -> Kept<Vec<Tagged>> {
        let (mut out, mut items) = (Vec::new(), Vec::new());
        let node = self.node(id);
        for item in node.child_nodes() {
            let role = &*self.node(item).role;
            if role == "L" {
                items.extend(self.list(item)?);
                continue;
            }
            if role != "LI" || self.objects(item)?.is_empty() {
                continue;
            }
            let mut parts: Vec<&Child> = Vec::new();
            for child in &self.node(item).children {
                match child {
                    Child::Node(body) if self.node(*body).role == "LBody" => parts.extend(&self.node(*body).children),
                    child => parts.push(child),
                }
            }
            let mut spans: Vec<Span> = Vec::new();
            for part in parts {
                let Child::Node(child) = part else {
                    if let Some(objects) = self.content(part) {
                        spans.extend(self.spans_of(&objects, None));
                    }
                    continue;
                };
                let role = &*self.node(*child).role;
                if matches!(role, "Figure" | "Table" | "L") {
                    if !spans.is_empty() {
                        let text = Content::Spans(spans::fold(&std::mem::take(&mut spans))?);
                        items.push(self.block(item, Kind::Text, text)?);
                    }
                    if role == "L" {
                        items.extend(self.list(*child)?);
                        continue;
                    }
                    if !items.is_empty() {
                        out.push(self.block_with(id, Kind::List, std::mem::take(&mut items))?);
                    }
                    out.extend(self.emit(*child)?);
                    continue;
                }
                let new = self.spans(*child)?;
                let ends_apart = plain(&spans).ends_with([' ', '\n']);
                if !spans.is_empty() && !new.is_empty() && role != "Lbl" && !ends_apart {
                    blocks::span::push_text(&mut spans, " ", blocks::span::Styles::NONE);
                }
                spans.extend(new);
            }
            if !spans.is_empty() {
                items.push(self.block(item, Kind::Text, Content::Spans(spans::fold(&spans)?))?);
            }
        }
        if !items.is_empty() {
            out.push(self.block_with(id, Kind::List, items)?);
        }
        Ok(out)
    }

    /// A block that holds others.
    fn block_with(&mut self, id: NodeId, kind: Kind, items: Vec<Tagged>) -> Kept<Tagged> {
        self.block(id, kind, Content::Blocks(items.into_iter().map(|item| item.block).collect()))
    }

    /// The blocks of an element. Nothing is claimed yet.
    fn emit(&mut self, id: NodeId) -> Kept<Vec<Tagged>> {
        let node = self.node(id);
        let objects = self.objects(id)?;
        if objects.is_empty() {
            return Ok(Vec::new());
        }
        let mut out = match &*node.role {
            "L" => return self.list(id),
            "TOC" | "Index" => {
                let mut children = Vec::new();
                for child in node.child_nodes() {
                    children.extend(self.emit(child)?);
                }
                if children.is_empty() {
                    return Ok(children);
                }
                return Ok(vec![self.block_with(id, Kind::Index, children)?]);
            }
            "Table" => vec![self.table(id)?],
            "Figure" => {
                let alt = pyext::html_escape(node.alt.as_deref().unwrap_or(""));
                vec![self.block(id, Kind::Image, Content::Plain(alt))?]
            }
            "Formula" => {
                let latex = self.formula(id)?.unwrap_or_default();
                vec![self.block(id, Kind::Equation, Content::Plain(latex))?]
            }
            "Code" => {
                let text = plain(&self.spans(id)?);
                let mut code = self.block(id, Kind::Code, Content::Plain(text))?;
                code.block.language = Some(node.attributes.language.clone().unwrap_or_else(|| "txt".into()));
                vec![code]
            }
            _ => self.text(id, &objects)?,
        };
        if matches!(&*node.role, "Figure" | "Table") {
            let kind = if node.role == "Figure" { Kind::ImageCaption } else { Kind::TableCaption };
            for child in node.child_nodes() {
                if self.node(child).role != "Caption" || self.objects(child)?.is_empty() {
                    continue;
                }
                let spans = spans::fold(&self.spans(child)?)?;
                let mut caption = self.block(child, kind, Content::Spans(spans))?;
                caption.structure().parent = Some(node.name.clone());
                out.push(caption);
            }
        }
        Ok(out)
    }

    fn text(&mut self, id: NodeId, objects: &Members) -> Kept<Vec<Tagged>> {
        let node = self.node(id);
        let is_figure = |id: &NodeId| matches!(&*self.node(*id).role, "Figure" | "Table");
        let owner = node.references.iter().flatten().copied().find(is_figure).filter(|_| node.role == "Caption");
        let mut level = None;
        let kind = match (&*node.role, owner) {
            ("Title", _) => Kind::DocTitle,
            ("Note" | "FENote", _) => Kind::PageFootnote,
            ("BibEntry", _) => Kind::RefText,
            ("Aside", _) => Kind::AsideText,
            ("Caption", Some(owner)) if self.node(owner).role == "Figure" => Kind::ImageCaption,
            ("Caption", Some(_)) => Kind::TableCaption,
            (role, _) => {
                let number = if role == "H" { Some(node.depth.max(1)) } else { node.heading() };
                level = number.map(|n| n.saturating_add(1).min(6));
                if level.is_some() { Kind::ParagraphTitle } else { Kind::Text }
            }
        };
        let mut blocks = self.paragraph(id, kind)?;
        if blocks.is_empty() {
            let Pending { replaced, flattened, .. } = &self.pending;
            let is_done = |o: &Arc<Object>| replaced.contains(&o.index) || flattened.contains(&o.index);
            let is_nothing = node.actual_text.as_deref() == Some("") || objects.iter().all(is_done);
            return if is_nothing { Ok(blocks) } else { Err(Rejected) };
        }
        for tagged in &mut blocks {
            if tagged.block.kind == kind && level.is_some() {
                tagged.block.level = level;
            }
            if tagged.block.kind == Kind::DocTitle {
                tagged.block.level = Some(1);
            }
            if let Some(owner) = owner {
                tagged.structure().parent = Some(self.tree.nodes[owner].name.clone());
            }
        }
        Ok(blocks)
    }

    /// The blocks of neighbours. A paragraph that ends another one's last line
    /// is joined with it.
    fn visit_all(&mut self, children: &[Child]) -> Vec<Tagged> {
        let mut out: Vec<Tagged> = Vec::new();
        let mut previous = None;
        for child in children {
            let Child::Node(id) = child else {
                previous = None;
                continue;
            };
            let node = self.node(*id);
            let mut blocks = self.visit(*id);
            let is_paragraph = node.raw_role == "P"
                && node.role == "P"
                && self.tree.pages[*id].len() == 1
                && matches!(&blocks[..], [b] if b.block.kind == Kind::Text && b.node == Some(*id));
            if is_paragraph
                && let (Some(before), Some(last)) = (previous, out.last_mut())
                && self.join_tail(before, last, *id, &blocks[0])
            {
                previous = None;
                continue;
            }
            out.append(&mut blocks);
            previous = is_paragraph.then_some(*id);
        }
        out
    }

    /// The blocks of an element, whose objects are taken if all goes well.
    fn visit(&mut self, id: NodeId) -> Vec<Tagged> {
        let node = self.node(id);
        let role = &*node.role;
        if role == "Artifact" {
            if let Ok(objects) = self.objects(id) {
                self.out.claimed.extend(objects.iter().map(|object| object.index));
            }
            return Vec::new();
        }
        let is_known = is_text(role)
            || matches!(role, "L" | "Table" | "Figure" | "Formula" | "TOC" | "Index")
            || node.heading().is_some();
        if !is_known {
            return self.visit_all(&node.children);
        }
        let blocks = self.accept(id).unwrap_or_default();
        self.pending = Pending::default();
        blocks
    }

    fn accept(&mut self, id: NodeId) -> Kept<Vec<Tagged>> {
        let node = self.node(id);
        let members = self.objects(id)?;
        let is_taken = |o: &Arc<Object>| self.out.claimed.contains(&o.index) || self.out.flattened.contains(&o.index);
        if members.iter().any(is_taken) {
            return Err(Rejected);
        }
        if let Some((picture, claim)) = self.linked_raster(id, &members)? {
            let outside = members.iter().map(|object| object.index).filter(|i| !claim.contains(i));
            self.out.released.extend(outside);
            self.out.claimed.extend(claim);
            return Ok(picture);
        }
        let blocks = self.emit(id)?;
        let Pending { flattened, groups, replaced, punctuation } = std::mem::take(&mut self.pending);
        let kept: Vec<&Arc<Object>> = members.iter().filter(|o| !flattened.contains(&o.index)).collect();
        self.out.flattened.extend(flattened);
        let is_replaced = node.actual_text.as_deref() == Some("") || kept.iter().all(|o| replaced.contains(&o.index));
        if !blocks.is_empty() || is_replaced {
            self.out.claimed.extend(punctuation);
            self.out.claimed.extend(kept.iter().map(|object| object.index));
            self.groups.extend(groups);
            if blocks.is_empty() {
                self.out.suppressed.extend(indices(kept));
            }
        }
        Ok(blocks)
    }
}

/// The box of a block, which all blocks of the structure have.
fn bbox(tagged: &Tagged) -> BBox {
    tagged.block.bbox.unwrap_or_default()
}

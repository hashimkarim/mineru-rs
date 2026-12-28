//! HTML that MinerU wrote itself. Its marks say what each block is, so that
//! the blocks come back as they were. Any page that is not exactly as MinerU
//! writes it is read like every other page.

use std::collections::{BTreeSet, HashMap, HashSet};

use blocks::block::{Block, Content, Image, Kind};
use blocks::span::{self, Span, Styles};

use crate::formula::{self, words};
use crate::page::put_in_place;
use crate::project::{BLOCKS, Context, Projector, whole_number};
use crate::tree::{Id, Tree};
use crate::{Error, Result, html};

const VERSION: &str = "data-docvortex-html-version";

/// The blocks of a page as they are marked.
pub struct Page {
    blocks: Vec<Mark>,
    /// The anchor at each name in the page.
    pub targets: HashMap<String, String>,
}

enum Mark {
    Text { kind: Kind, content: Id, level: Option<i64>, anchor: Option<String> },
    Equation(Id),
    Visual { sub_type: Option<String>, language: Option<String>, parts: Vec<Part> },
    List(List),
    Index(Index),
}

/// A part of a figure.
enum Part {
    Note { kind: Kind, content: Id, anchor: Option<String> },
    Body { kind: Kind, content: Body, picture: Option<Id> },
}

enum Body {
    Plain(String),
    Line(Id),
}

struct List {
    is_ordered: bool,
    start: usize,
    sub_type: Option<String>,
    /// The marks of the items belong to their text.
    has_own_marks: bool,
    items: Vec<ListItem>,
}

enum ListItem {
    Text { kind: Kind, index: Option<usize>, content: Option<Id>, mark: String },
    List(List),
}

struct Index {
    index: Option<usize>,
    items: Vec<IndexItem>,
}

enum IndexItem {
    Text { kind: Kind, index: Option<usize>, content: Id, anchor: Option<String>, level: Option<i64> },
    Index(Index),
}

/// The blocks of a page by MinerU, or `None` if it is another page.
pub fn read(tree: &mut Tree, body: Id) -> Option<Page> {
    let mut roots = tree.all(body).filter(|id| tree.attr(*id, VERSION).is_some());
    let root = roots.next().filter(|_| roots.next().is_none())?;
    drop(roots);
    let mut reader = Reader { tree, targets: HashMap::new() };
    if reader.value(root, VERSION) != "1" || !reader.stands_alone(root, body) {
        return None;
    }
    let blocks = reader.page(root)?;
    let targets = targets(reader.tree, &blocks);
    Some(Page { blocks, targets })
}

fn is_blank(text: &str) -> bool {
    pyext::strip(text).is_empty()
}

fn ensure(is_so: bool) -> Option<()> {
    is_so.then_some(())
}

/// A number from zero as Python writes it, with spaces around it.
fn plain_number(value: &str) -> Option<usize> {
    let value = pyext::strip(value);
    let is_plain = value.bytes().all(|c| c.is_ascii_digit()) && (value == "0" || !value.starts_with('0'));
    if is_plain { value.parse().ok() } else { None }
}

fn some(text: &str) -> Option<String> {
    (!text.is_empty()).then(|| text.to_string())
}

fn is_list_text(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::RefText)
}

fn can_have_anchor(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::DocTitle | Kind::ParagraphTitle | Kind::PageFootnote)
}

/// What the names in the page lead to.
fn targets(tree: &Tree, blocks: &[Mark]) -> HashMap<String, String> {
    let mut out: HashMap<String, String> = HashMap::new();
    let mut add = |anchor: &str, ids: &mut dyn Iterator<Item = Id>| {
        out.entry(anchor.into()).or_insert_with(|| anchor.into());
        for id in ids {
            let name = pyext::strip(tree.attr(id, "id").unwrap_or_default());
            if !name.is_empty() && !out.contains_key(name) {
                out.insert(name.into(), anchor.into());
            }
        }
    };
    for block in blocks {
        match block {
            Mark::Text { content, anchor: Some(anchor), .. } => add(anchor, &mut tree.all(*content)),
            Mark::Visual { parts, .. } => {
                for part in parts {
                    if let Part::Note { content, anchor: Some(anchor), .. } = part {
                        add(anchor, &mut std::iter::once(*content));
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Reads the marks. `None` always means that the page is not as MinerU
/// writes it.
struct Reader<'a> {
    tree: &'a mut Tree,
    /// The names at which each anchor stands.
    targets: HashMap<String, HashSet<String>>,
}

impl Reader<'_> {
    /// An attribute without spaces around it; empty if there is none.
    fn value(&self, id: Id, name: &str) -> &str {
        pyext::strip(self.tree.attr(id, name).unwrap_or_default())
    }

    fn kind(&self, id: Id) -> Option<Kind> {
        Kind::named(self.value(id, "data-block-type"))
    }

    /// Whether an element has this name and exactly these classes.
    fn is(&self, id: Id, name: &str, classes: &[&str]) -> bool {
        self.tree.name(id) == name && self.has_classes(id, classes)
    }

    fn has_classes(&self, id: Id, classes: &[&str]) -> bool {
        let own = words(self.tree, id, "class");
        own.iter().all(|class| classes.contains(&class.as_str()))
            && classes.iter().all(|class| own.iter().any(|own| own == class))
    }

    fn has_class(&self, id: Id, class: &str) -> bool {
        words(self.tree, id, "class").iter().any(|own| own == class)
    }

    fn children(&self, id: Id) -> Vec<Id> {
        self.tree.children(id).collect()
    }

    fn only_child(&self, id: Id) -> Option<Id> {
        let mut children = self.tree.children(id);
        children.next().filter(|_| children.next().is_none())
    }

    fn is_childless(&self, id: Id) -> bool {
        self.tree.children(id).next().is_none()
    }

    /// The elements in one that has no text of its own.
    fn parts(&self, id: Id) -> Option<Vec<Id>> {
        self.has_no_text(id)?;
        Some(self.children(id))
    }

    fn has_no_text(&self, id: Id) -> Option<()> {
        ensure(is_blank(self.tree.text(id)) && self.tree.nodes(id).all(|child| is_blank(self.tree.tail(child))))
    }

    /// The outer `None` stands for a wrong number.
    fn number(&self, id: Id, name: &str) -> Option<Option<usize>> {
        self.tree.attr(id, name).map_or(Some(None), |value| plain_number(value).map(Some))
    }

    fn index(&self, id: Id) -> Option<Option<usize>> {
        self.number(id, "data-block-index")
    }

    fn level(&self, id: Id) -> Option<Option<i64>> {
        self.tree.attr(id, "data-level").map_or(Some(None), |value| whole_number(value).map(Some))
    }

    /// Whether there is nothing in the page but this element.
    fn stands_alone(&self, root: Id, body: Id) -> bool {
        let mut at = root;
        while at != body {
            let Some(parent) = self.tree.parent(at) else { return false };
            let is_nothing = |node: Id| node == at || !self.tree.is_element(node);
            if !is_blank(self.tree.text(parent))
                || !self.tree.nodes(parent).all(|node| is_nothing(node) && is_blank(self.tree.tail(node)))
            {
                return false;
            }
            at = parent;
        }
        true
    }

    fn page(&mut self, root: Id) -> Option<Vec<Mark>> {
        const BLOCK: &str = "docvortex-block";
        let mode = self.value(root, "data-render-mode");
        ensure(["default", "full"].contains(&mode))?;
        let class = format!("docvortex-document--{mode}");
        ensure(self.is(root, "article", &["docvortex-document", &class]))?;
        let has_pages = mode == "full";
        let mut wrappers: Vec<(Id, Option<usize>)> = Vec::new();
        for child in self.parts(root)? {
            if !has_pages {
                wrappers.push((child, None));
            } else if !self.is(child, "hr", &["docvortex-page-break"]) {
                ensure(self.is(child, "section", &["docvortex-page"]))?;
                let blocks = self.parts(child)?;
                let page = self.number(child, "data-page-idx")??;
                wrappers.extend(blocks.into_iter().map(|block| (block, Some(page))));
            }
        }
        ensure(wrappers.iter().all(|(id, _)| self.is(*id, "div", &[BLOCK])))?;
        ensure(self.tree.inner(root).filter(|id| self.has_class(*id, BLOCK)).count() == wrappers.len())?;
        for (id, _) in &wrappers {
            self.collect_targets(*id);
        }
        wrappers.into_iter().map(|(id, page)| self.block(id, page)).collect()
    }

    fn collect_targets(&mut self, wrapper: Id) {
        let (Some(kind), Some(content)) = (self.kind(wrapper), self.only_child(wrapper)) else { return };
        let mut found: Vec<(String, String)> = Vec::new();
        let mut add = |anchor: &str, id: Id| {
            let name = self.value(id, "id");
            if !anchor.is_empty() && !name.is_empty() {
                found.push((anchor.into(), name.into()));
            }
        };
        if can_have_anchor(kind) {
            let anchor = self.value(wrapper, "data-anchor");
            self.tree.all(content).for_each(|id| add(anchor, id));
        } else if let Some([_, caption, footnote]) = kind.parts() {
            for child in self.tree.children(content) {
                if self.kind(child).is_some_and(|kind| kind == caption || kind == footnote) {
                    add(self.value(child, "data-anchor"), child);
                }
            }
        }
        for (anchor, name) in found {
            self.targets.entry(anchor).or_default().insert(name);
        }
    }

    fn block(&mut self, wrapper: Id, page: Option<usize>) -> Option<Mark> {
        let parts = self.parts(wrapper)?;
        let kind = self.kind(wrapper)?;
        let own_page = self.number(wrapper, "data-page-idx")??;
        ensure(page.is_none_or(|page| page == own_page))?;
        let index = self.index(wrapper)?;
        let level = self.traits(wrapper, kind)?;
        let [content] = parts[..] else { return None };
        let anchor = some(self.value(wrapper, "data-anchor"));
        let name = self.tree.name(content);
        match kind {
            Kind::Text | Kind::RefText => ensure(name == "p")?,
            Kind::DocTitle => ensure(name == "h1")?,
            Kind::ParagraphTitle => ensure(["h2", "h3", "h4", "h5", "h6"].contains(&name))?,
            Kind::Header | Kind::Footer | Kind::PageNumber | Kind::AsideText | Kind::PageFootnote => {
                ensure(name == "div")?;
            }
            Kind::Equation => {
                if name == "math" {
                    self.formula(content, "block")?;
                } else {
                    ensure(self.is(content, "img", &["docvortex-equation-image"]))?;
                }
                return Some(Mark::Equation(content));
            }
            Kind::List => return self.list(content, Some(wrapper)).map(Mark::List),
            Kind::Index => return self.index_root(content, index).map(Mark::Index),
            Kind::Image | Kind::Table | Kind::Chart | Kind::Code => return self.visual(wrapper, content, kind, index),
            _ => return None,
        }
        self.line(content)?;
        Some(Mark::Text { kind, content, level, anchor })
    }

    /// Checks what is said about a block. Gives its level.
    fn traits(&self, id: Id, kind: Kind) -> Option<Option<i64>> {
        let sub_type = self.value(id, "data-block-sub-type");
        let has_language = !self.value(id, "data-guess-lang").is_empty();
        ensure(match kind {
            Kind::Code => sub_type == "code" && has_language || sub_type == "algorithm" && !has_language,
            Kind::List => self.is_list_sub_type(sub_type) && !has_language,
            Kind::Image | Kind::Chart => !has_language,
            _ => sub_type.is_empty() && !has_language,
        })?;
        let level = self.level(id)?;
        ensure(match kind {
            Kind::DocTitle => level == Some(1),
            Kind::ParagraphTitle => level.is_some_and(|level| (2..=6).contains(&level)),
            _ => level.is_none(),
        })?;
        ensure(can_have_anchor(kind) || self.value(id, "data-anchor").is_empty())?;
        Some(level)
    }

    fn is_list_sub_type(&self, name: &str) -> bool {
        name.is_empty() || Kind::named(name).is_some_and(is_list_text)
    }

    /// Checks a formula that is shown in this way.
    fn formula(&self, id: Id, display: &str) -> Option<()> {
        ensure(self.kind(id) == Some(Kind::Equation) && self.value(id, "data-formula-display") == display)?;
        ensure(!formula::read(self.tree, id)?.latex.is_empty())
    }

    /// Checks that there are only text and formulas in an element.
    fn line(&self, id: Id) -> Option<()> {
        self.tree.inner(id).try_for_each(|id| match self.tree.name(id) {
            "math" if self.kind(id) == Some(Kind::Equation) => self.formula(id, "inline"),
            name => ensure(!BLOCKS.contains(&name) && !["image", "img"].contains(&name)),
        })
    }

    fn visual(&mut self, wrapper: Id, figure: Id, kind: Kind, index: Option<usize>) -> Option<Mark> {
        ensure(self.tree.name(figure) == "figure")?;
        let children = self.parts(figure)?;
        let sub_type = self.value(wrapper, "data-block-sub-type").to_string();
        let language = some(self.value(wrapper, "data-guess-lang"));
        let [mut body, caption, footnote] = kind.parts()?;
        if sub_type == "algorithm" && kind == Kind::Code {
            body = Kind::AlgorithmBody;
        }
        let mut parts = Vec::new();
        let mut bodies = 0;
        for child in children {
            let part = self.kind(child)?;
            let child_index = self.index(child)?;
            if part == body {
                bodies += 1;
                ensure(self.tree.name(child) == "div" && (index.is_none() || child_index == index))?;
                parts.push(self.body(child, kind, &sub_type)?);
            } else {
                ensure((part == caption || part == footnote) && self.tree.name(child) == "p")?;
                self.line(child)?;
                parts.push(Part::Note { kind: part, content: child, anchor: some(self.value(child, "data-anchor")) });
            }
        }
        ensure(bodies == 1)?;
        Some(Mark::Visual { sub_type: some(&sub_type), language, parts })
    }

    fn body(&mut self, id: Id, kind: Kind, sub_type: &str) -> Option<Part> {
        let class = format!("docvortex-visual-body--{}", kind.name());
        ensure(self.has_classes(id, &["docvortex-visual-body", &class]))?;
        match kind {
            Kind::Code => self.code(id, sub_type),
            Kind::Table => self.table(id),
            _ => {
                let children = self.children(id);
                let is_shown = |id: &Id| self.tree.name(*id) == "div" && self.has_class(*id, "docvortex-flowchart");
                let is_told =
                    |id: &Id| self.tree.name(*id) == "details" && self.has_class(*id, "docvortex-flowchart-details");
                if kind != Kind::Image {
                    self.picture(id, kind, sub_type)
                } else if children.first().is_some_and(is_shown) {
                    self.old_flowchart(id)
                } else if children.iter().any(is_told) {
                    self.flowchart(id)
                } else {
                    self.picture(id, kind, sub_type)
                }
            }
        }
    }

    fn code(&mut self, id: Id, sub_type: &str) -> Option<Part> {
        let children = self.parts(id)?;
        if sub_type == "code" {
            let [pre] = children[..] else { return None };
            ensure(self.tree.name(pre) == "pre")?;
            let text = Body::Plain(self.source(pre)?);
            return Some(Part::Body { kind: Kind::Code, content: text, picture: None });
        }
        let content = match children[..] {
            [] => self.tree.element("div"),
            [text] => {
                ensure(self.is(text, "div", &["docvortex-algorithm"]))?;
                self.line(text)?;
                self.fragment(text, None, &[])
            }
            _ => return None,
        };
        Some(Part::Body { kind: Kind::Algorithm, content: Body::Line(content), picture: None })
    }

    /// The text of a `pre` with one `code` in it.
    fn source(&self, pre: Id) -> Option<String> {
        self.has_no_text(pre)?;
        let code = self.only_child(pre)?;
        ensure(self.tree.name(code) == "code" && self.is_childless(code))?;
        Some(self.tree.full_text(code))
    }

    fn table(&mut self, id: Id) -> Option<Part> {
        let children = self.parts(id)?;
        let (text, picture) = match children[..] {
            [] => (String::new(), None),
            [table] if self.tree.name(table) == "table" => {
                let fragment = self.fragment(id, None, &[]);
                (self.restore(fragment), None)
            }
            [text]
                if ["docvortex-table-text", "docvortex-raw-fallback"]
                    .into_iter()
                    .any(|class| self.is(text, "pre", &[class]))
                    && self.is_childless(text) =>
            {
                (self.tree.full_text(text), None)
            }
            [picture] if self.is(picture, "img", &["docvortex-table-image"]) => (String::new(), Some(picture)),
            _ => return None,
        };
        Some(Part::Body { kind: Kind::Table, content: Body::Plain(text), picture })
    }

    /// Checks the parts of the details and gives those after the title.
    fn flowchart_details(&self, id: Id) -> Option<Vec<Id>> {
        ensure(self.is(id, "details", &["docvortex-details", "docvortex-flowchart-details"]))?;
        let mut parts = self.parts(id)?;
        let title = *parts.first()?;
        ensure(self.tree.name(title) == "summary" && self.is_childless(title))?;
        ensure(["flowchart", "flowchart source"].contains(&self.title(title).as_str()))?;
        parts.remove(0);
        Some(parts)
    }

    fn title(&self, id: Id) -> String {
        pyext::strip(&self.tree.texts(id).join(" ")).to_string()
    }

    fn canvas(&self, id: Id) -> Option<()> {
        ensure(self.is(id, "div", &["docvortex-flowchart-canvas"]) && self.parts(id)?.is_empty())
    }

    fn mermaid(&self, id: Id, picture: Option<Id>) -> Option<Part> {
        ensure(self.is(id, "pre", &["docvortex-flowchart-source"]))?;
        let source = self.source(id)?;
        let source = source.trim_matches('\n');
        let text = if source.is_empty() { String::new() } else { format!("```mermaid\n{source}\n```") };
        Some(Part::Body { kind: Kind::Image, content: Body::Plain(text), picture })
    }

    fn flowchart(&self, id: Id) -> Option<Part> {
        let (picture, details) = match self.parts(id)?[..] {
            [details] => (None, details),
            [picture, details] => {
                ensure(self.is(picture, "img", &["docvortex-image"]))?;
                (Some(picture), details)
            }
            _ => return None,
        };
        let [host, source] = self.flowchart_details(details)?[..] else { return None };
        ensure(self.is(host, "div", &["docvortex-flowchart"]))?;
        let [canvas] = self.parts(host)?[..] else { return None };
        self.canvas(canvas)?;
        self.mermaid(source, picture)
    }

    /// The form that earlier versions wrote.
    fn old_flowchart(&self, id: Id) -> Option<Part> {
        let [shown, details] = self.parts(id)?[..] else { return None };
        let (canvas, picture) = match self.parts(shown)?[..] {
            [canvas] => (canvas, None),
            [canvas, picture] => {
                ensure(self.is(picture, "img", &["docvortex-flowchart-fallback"]))?;
                (canvas, Some(picture))
            }
            _ => return None,
        };
        self.canvas(canvas)?;
        let [source] = self.flowchart_details(details)?[..] else { return None };
        self.mermaid(source, picture)
    }

    /// A picture or a chart, and what was read from it.
    fn picture(&mut self, id: Id, kind: Kind, sub_type: &str) -> Option<Part> {
        const OWN: [&str; 4] =
            ["docvortex-chart-image", "docvortex-flowchart-fallback", "docvortex-image", "docvortex-table-image"];
        let class = if kind == Kind::Image { "docvortex-image" } else { "docvortex-chart-image" };
        let children = self.children(id);
        let picture = children.first().copied();
        let picture = picture.filter(|id| self.tree.name(*id) == "img" && self.has_class(*id, class));
        ensure(picture.is_none_or(|id| self.has_classes(id, &[class])))?;
        let is_own = |id: Id| OWN.into_iter().any(|class| self.has_class(id, class));
        ensure(!self.tree.inner(id).any(|id| Some(id) != picture && is_own(id)))?;
        let text = match (picture, children.get(1..).unwrap_or_default()) {
            (None, _) => {
                let fragment = self.fragment(id, None, &[]);
                self.restore(fragment)
            }
            (Some(picture), rest) => {
                ensure(is_blank(self.tree.text(id)) && is_blank(self.tree.tail(picture)))?;
                match *rest {
                    [] => String::new(),
                    [details] => {
                        ensure(self.is(details, "details", &["docvortex-details"]))?;
                        ensure(is_blank(self.tree.text(details)) && is_blank(self.tree.tail(details)))?;
                        let title = self.tree.children(details).next()?;
                        ensure(self.tree.name(title) == "summary" && self.is_childless(title))?;
                        let wanted = match kind {
                            _ if !sub_type.is_empty() => sub_type,
                            Kind::Image => "image content",
                            _ => "chart content",
                        };
                        ensure(self.title(title) == wanted)?;
                        let fragment = self.fragment(details, Some(title), &[]);
                        self.restore(fragment)
                    }
                    _ => return None,
                }
            }
        };
        Some(Part::Body { kind, content: Body::Plain(text), picture })
    }

    /// A copy of what is in an element: from the start or from after a child,
    /// and without some of its children.
    fn fragment(&mut self, id: Id, after: Option<Id>, without: &[Id]) -> Id {
        let out = self.tree.element("div");
        let text = after.map_or(self.tree.text(id), |child| self.tree.tail(child)).to_string();
        self.tree.set_text(out, text);
        let children = self.children(id);
        let start = after.and_then(|after| children.iter().position(|child| *child == after)).map_or(0, |at| at + 1);
        for child in children.into_iter().skip(start).filter(|child| !without.contains(child)) {
            let child = self.tree.copy(child);
            self.tree.append(out, child);
        }
        out
    }

    /// What a figure said: its text, or HTML if it has more than text.
    fn restore(&mut self, fragment: Id) -> String {
        let is_rich = |id: Id| {
            let name = self.tree.name(id);
            BLOCKS.contains(&name) || ["image", "img"].contains(&name)
        };
        if !self.tree.inner(fragment).any(is_rich) {
            return pyext::strip(&self.tree.full_text(fragment)).to_string();
        }
        let formulas = self.tree.inner(fragment);
        let formulas = formulas.filter(|id| self.tree.name(*id) == "math" && self.kind(*id) == Some(Kind::Equation));
        for id in formulas.collect::<Vec<_>>() {
            if let Some(formula) = formula::read(self.tree, id).filter(|formula| !formula.latex.is_empty()) {
                let eq = self.tree.element("eq");
                self.tree.set_text(eq, formula.latex);
                put_in_place(self.tree, id, eq);
            }
        }
        let mut out = pyext::html_escape_text(self.tree.text(fragment)).to_string();
        self.tree.children(fragment).for_each(|child| html::write(self.tree, child, &[], &mut out));
        pyext::strip(&out).to_string()
    }

    fn list(&mut self, id: Id, wrapper: Option<Id>) -> Option<List> {
        let name = self.tree.name(id);
        ensure(["ol", "ul"].contains(&name) && self.kind(id) == Some(Kind::List))?;
        let is_ordered = name == "ol";
        let children = self.parts(id)?;
        self.index(id)?;
        let sub_type = self.value(id, "data-block-sub-type").to_string();
        ensure(self.is_list_sub_type(&sub_type))?;
        ensure(wrapper.is_none_or(|wrapper| self.value(wrapper, "data-block-sub-type") == sub_type))?;
        let classes: BTreeSet<String> = words(self.tree, id, "class").into_iter().collect();
        ensure(classes.contains("docvortex-list") && classes.len() == 2)?;
        let mut items = Vec::new();
        for item in children {
            ensure(self.tree.name(item) == "li")?;
            let (lists, others): (Vec<Id>, Vec<Id>) =
                self.children(item).into_iter().partition(|child| ["ol", "ul"].contains(&self.tree.name(*child)));
            if self.value(item, "data-block-type").is_empty() {
                ensure(others.is_empty() && !lists.is_empty())?;
            } else {
                items.push(self.list_text(item, &others)?);
            }
            for list in lists {
                items.push(ListItem::List(self.list(list, None)?));
            }
        }
        let start = self.number(id, "start")?.unwrap_or(1);
        let has_own_marks =
            ["docvortex-list--reference", "docvortex-list--explicit"].into_iter().any(|class| classes.contains(class));
        Some(List { is_ordered, start, sub_type: some(&sub_type), has_own_marks, items })
    }

    fn list_text(&self, item: Id, parts: &[Id]) -> Option<ListItem> {
        let kind = self.kind(item).filter(|kind| is_list_text(*kind))?;
        let index = self.index(item)?;
        let (mut content, mut mark) = (None, None);
        for part in parts {
            let slot = if self.has_classes(*part, &["docvortex-list-content"]) {
                &mut content
            } else if self.has_classes(*part, &["docvortex-list-marker"]) {
                &mut mark
            } else {
                return None;
            };
            ensure(slot.replace(*part).is_none() && self.tree.name(*part) == "span")?;
        }
        self.has_no_text(item)?;
        match content {
            Some(content) => self.line(content)?,
            None => ensure(mark.is_none())?,
        }
        ensure(mark.is_none_or(|mark| self.is_childless(mark)))?;
        let mark = mark.map_or(String::new(), |mark| pyext::strip(&self.tree.full_text(mark)).to_string());
        Some(ListItem::Text { kind, index, content, mark })
    }

    fn index_root(&mut self, id: Id, wrapper_index: Option<usize>) -> Option<Index> {
        ensure(self.is(id, "nav", &["docvortex-index"]) && self.kind(id) == Some(Kind::Index))?;
        let children = self.parts(id)?;
        let index = self.index(id)?;
        ensure(wrapper_index.is_none() || index == wrapper_index)?;
        let [list] = children[..] else { return None };
        ensure(self.tree.name(list) == "ul")?;
        self.index_list(list, index)
    }

    fn index_list(&mut self, id: Id, index: Option<usize>) -> Option<Index> {
        let mut items = Vec::new();
        for item in self.parts(id)? {
            ensure(self.tree.name(item) == "li")?;
            let (lists, others): (Vec<Id>, Vec<Id>) =
                self.children(item).into_iter().partition(|child| self.tree.name(*child) == "ul");
            if self.value(item, "data-block-type").is_empty() {
                ensure(others.is_empty() && !lists.is_empty())?;
            } else {
                items.push(self.index_text(item, &lists, &others)?);
            }
            for list in lists {
                ensure(self.kind(list) == Some(Kind::Index))?;
                let index = self.index(list)?;
                items.push(IndexItem::Index(self.index_list(list, index)?));
            }
        }
        Some(Index { index, items })
    }

    fn index_text(&mut self, item: Id, lists: &[Id], parts: &[Id]) -> Option<IndexItem> {
        let kind = self.kind(item)?;
        let index = self.index(item)?;
        let anchor = some(self.value(item, "data-anchor"));
        let level = self.level(item)?;
        ensure(match kind {
            Kind::Text => level.is_none(),
            Kind::DocTitle => anchor.is_some() && level == Some(1),
            Kind::ParagraphTitle => anchor.is_some() && level.is_some_and(|level| (2..=6).contains(&level)),
            _ => false,
        })?;
        let names = self.targets.get(anchor.as_deref().unwrap_or_default());
        let is_link = |id: &&Id| {
            let place = self.value(**id, "href").strip_prefix('#').map(pyext::unquote);
            let leads_there = |place: String| names.is_some_and(|names| names.contains(pyext::strip(&place)));
            self.tree.name(**id) == "a" && place.is_some_and(leads_there)
        };
        let content = match parts.iter().find(is_link) {
            Some(link) => {
                ensure(parts.len() == 1)?;
                self.has_no_text(item)?;
                *link
            }
            None => self.fragment(item, None, lists),
        };
        self.line(content)?;
        Some(IndexItem::Text { kind, index, content, anchor, level })
    }
}

/// Makes the blocks.
struct Maker<'a, 'b, C> {
    projector: &'a mut Projector<'b, C>,
}

impl Page {
    pub fn blocks<C: Context>(self, projector: &mut Projector<'_, C>) -> Result<Vec<Block>> {
        let mut maker = Maker { projector };
        let mut out = Vec::new();
        for mark in self.blocks {
            maker.block(mark, &mut out)?;
        }
        Ok(out)
    }
}

impl<C: Context> Maker<'_, '_, C> {
    fn line(&mut self, id: Id) -> Result<Vec<Span>> {
        let wrong = || Error::Unusable("there are blocks in a line".into());
        self.projector.line(id).ok_or_else(wrong)
    }

    fn image(&self, id: Id) -> Image {
        let attr = |name: &str| self.projector.tree.attr(id, name).unwrap_or_default();
        let found = self.projector.context.picture(attr("src"), attr("alt")).unwrap_or_default();
        let url = found.url.filter(|url| found.picture.is_none() && !url.is_empty());
        Image { inline: found.picture, url, path: None }
    }

    fn block(&mut self, mark: Mark, out: &mut Vec<Block>) -> Result<()> {
        let block = match mark {
            Mark::Text { kind, content, level, anchor } => {
                let content = Content::Spans(self.line(content)?);
                Block { level, anchor, ..Block::new(kind, None, content) }
            }
            Mark::Equation(id) => match formula::read(self.projector.tree, id) {
                Some(formula) => Block::new(Kind::Equation, None, Content::Plain(formula.latex)),
                None => {
                    Block { image: self.image(id), ..Block::new(Kind::Equation, None, Content::Plain(String::new())) }
                }
            },
            Mark::List(list) => self.list(list)?,
            Mark::Index(index) => self.index(index)?,
            Mark::Visual { sub_type, language, parts } => {
                for part in parts {
                    out.push(match part {
                        Part::Note { kind, content, anchor } => {
                            Block { anchor, ..Block::new(kind, None, Content::Spans(self.line(content)?)) }
                        }
                        Part::Body { kind, content, picture } => {
                            let content = match content {
                                Body::Plain(text) => Content::Plain(text),
                                Body::Line(id) => Content::Spans(self.line(id)?),
                            };
                            let language = language.clone().filter(|_| kind == Kind::Code);
                            let image = picture.map_or(Image::default(), |id| self.image(id));
                            Block { sub_type: sub_type.clone(), language, image, ..Block::new(kind, None, content) }
                        }
                    });
                }
                return Ok(());
            }
        };
        out.push(block);
        Ok(())
    }

    fn list(&mut self, list: List) -> Result<Block> {
        let mut items = Vec::new();
        for item in list.items {
            items.push(match item {
                ListItem::List(list) => self.list(list)?,
                ListItem::Text { kind, index, content, mark } => {
                    let mut spans = Vec::new();
                    if list.has_own_marks && !mark.is_empty() {
                        span::push_text(&mut spans, &format!("{mark} "), Styles::NONE);
                    }
                    if let Some(content) = content {
                        spans.extend(self.line(content)?);
                    }
                    Block { index, ..Block::new(kind, None, Content::Spans(spans)) }
                }
            });
        }
        let mut block = Block { sub_type: list.sub_type, ..Block::new(Kind::List, None, Content::Blocks(items)) };
        block.hints.is_ordered = list.is_ordered;
        block.hints.start = list.is_ordered.then_some(list.start as i64);
        Ok(block)
    }

    fn index(&mut self, index: Index) -> Result<Block> {
        let mut items = Vec::new();
        for item in index.items {
            items.push(match item {
                IndexItem::Index(index) => {
                    let number = index.index;
                    Block { index: number, ..self.index(index)? }
                }
                IndexItem::Text { kind, index, content, anchor, level } => {
                    let content = Content::Spans(self.line(content)?);
                    Block { index, anchor, level, ..Block::new(kind, None, content) }
                }
            });
        }
        Ok(Block::new(Kind::Index, None, Content::Blocks(items)))
    }
}

//! HTML files.

use std::collections::HashMap;
use std::path::{Path, PathBuf};

use blocks::block::{Block, Content, Kind};
use blocks::document::{Properties, text};
use blocks::span::{self, Styles};

use crate::anchors::{Anchors, Html};
use crate::encoding::Coding;
use crate::formula::{self, Formula, is_tex_script, words};
use crate::mhtml::Archive;
use crate::project::{Context, Projector, XML_LANG};
use crate::resources::Resources;
use crate::style::Stylesheet;
use crate::tree::{Id, Kind as Node, Tree, is_text};
use crate::{Error, Result, html, select, wire};

const MAX_BYTES: usize = 128 << 20;
const MAX_NODES: usize = 2_000_000;
const MAX_DEPTH: usize = 256;
const MAX_OUTPUT: usize = 256 << 20;

/// Elements that do something, or whose text is not text of the page.
const ACTIVE: &[&str] = &[
    "applet", "audio", "button", "canvas", "embed", "form", "iframe", "input", "object", "script", "select", "style",
    "template", "textarea", "video",
];

/// Where a page is from.
#[derive(Clone, Debug, Default)]
pub struct Source {
    pub uri: Option<String>,
    /// The folder whose files the page may use.
    pub folder: Option<PathBuf>,
    /// The encoding by what came with the page.
    pub encoding: Option<String>,
}

impl Source {
    pub fn file(path: &Path) -> std::io::Result<Self> {
        let path = path.canonicalize()?;
        let uri = format!("file://{}", pyext::quote(path.as_os_str().as_encoded_bytes()));
        Ok(Self { uri: Some(uri), folder: path.parent().map(Path::to_path_buf), encoding: None })
    }
}

/// Whether the beginning of a file names its encoding.
fn names_encoding(data: &[u8]) -> bool {
    let start = &data[..data.len().min(4096)];
    let chars: String = start.iter().map(|byte| *byte as char).collect();
    let sign = pyext::re!(r"(?is)<(?:meta\b[^>]*\bcharset\s*=|\?xml\b[^>]*\bencoding\s*=)");
    if !sign.is_match(&chars) {
        return false;
    }
    if pyext::re!(r"(?is)^<\?xml\b[^>]*\bencoding\s*=").is_match(&chars) {
        return true;
    }
    let Some((tree, root)) = html::parse(start, Some(Coding::Latin1)) else { return false };
    let attr = |id: Id, name: &str| pyext::strip(tree.attr(id, name).unwrap_or_default());
    tree.all(root).filter(|id| tree.name(*id) == "meta").any(|id| {
        !attr(id, "charset").is_empty()
            || pyext::casefold(attr(id, "http-equiv")) == "content-type"
                && pyext::re!(r"(?i)\bcharset\s*=").is_match(attr(id, "content"))
    })
}

fn parse(data: &[u8], encoding: Option<&str>) -> Result<(Tree, Id)> {
    const MARKS: [&[u8]; 5] =
        [&[0, 0, 0xfe, 0xff], &[0xff, 0xfe, 0, 0], &[0xef, 0xbb, 0xbf], &[0xfe, 0xff], &[0xff, 0xfe]];
    if data.len() > MAX_BYTES {
        return Err(Error::Unusable("the page is too large".into()));
    }
    if data.iter().all(|byte| byte.is_ascii_whitespace() || *byte == 0x0b) {
        let mut tree = Tree::default();
        let (root, body) = (tree.element("html"), tree.element("body"));
        tree.append(root, body);
        return Ok((tree, root));
    }
    let coding = encoding.and_then(Coding::named).or_else(|| {
        let is_plain = !MARKS.iter().any(|mark| data.starts_with(mark)) && !names_encoding(data);
        (is_plain && std::str::from_utf8(data).is_ok()).then_some(Coding::Utf8)
    });
    let (tree, root) = html::parse(data, coding).ok_or_else(|| Error::Unusable("the page is empty".into()))?;
    let mut depth = 1;
    let mut last = root;
    for (count, id) in tree.all_nodes(root).enumerate() {
        if count >= MAX_NODES {
            return Err(Error::Unusable("the page has too many elements".into()));
        }
        if id != root {
            // Down by one, or up to an element next to one around the last.
            let parent = tree.parent(id);
            depth += 1;
            let mut at = Some(last);
            while at != parent {
                depth -= 1;
                at = at.and_then(|at| tree.parent(at));
            }
        }
        if depth > MAX_DEPTH && tree.is_element(id) {
            return Err(Error::Unusable("the elements of the page are too deep".into()));
        }
        last = id;
    }
    Ok((tree, root))
}

fn properties(tree: &Tree, root: Id) -> Properties {
    let mut values: HashMap<String, Vec<String>> = HashMap::new();
    let mut title = None;
    let is_out = |id: Id| ["body", "script", "template", "noscript"].contains(&tree.name(id));
    let mut stack = vec![root];
    while let Some(id) = stack.pop() {
        match tree.name(id) {
            "title" => title = title.or_else(|| text(&tree.texts(id).join(" "))),
            "meta" => {
                let names = ["name", "property", "http-equiv"].into_iter().filter_map(|name| tree.attr(id, name));
                let name = pyext::casefold(names.into_iter().find(|name| !name.is_empty()).unwrap_or_default());
                if let Some(value) = tree.attr(id, "content").and_then(text) {
                    values.entry(name).or_default().push(value);
                }
            }
            _ => {}
        }
        if !is_out(id) {
            let from = stack.len();
            stack.extend(tree.children(id));
            stack[from..].reverse();
        }
    }
    let all = |names: &[&str]| names.iter().find_map(|name| values.get(*name)).cloned().unwrap_or_default();
    let first = |names: &[&str]| all(names).into_iter().next();
    let language = ["lang", XML_LANG].into_iter().filter_map(|name| tree.attr(root, name));
    let language = language.into_iter().find(|language| !language.is_empty());
    let mut out = Properties::default();
    let mut when = |names: &[&str]| first(names).and_then(|value| out.date(&value));
    let created_at = when(&["dcterms.created", "dc.date.created"]);
    let modified_at = when(&["dcterms.modified", "dc.date.modified", "article:modified_time"]);
    Properties {
        title: title.or_else(|| first(&["dc.title", "dcterms.title", "og:title"])),
        authors: all(&["author", "dc.creator", "dcterms.creator", "article:author"]),
        subject: first(&["subject", "dc.subject", "dcterms.subject"]),
        keywords: all(&["keywords", "dc.subject", "article:tag"]),
        description: first(&["description", "dc.description", "dcterms.description", "og:description"]),
        languages: language.map_or_else(
            || all(&["language", "content-language", "dc.language", "og:locale"]),
            |language| vec![language.to_string()],
        ),
        identifiers: all(&["dc.identifier", "dcterms.identifier", "og:url"]),
        publisher: first(&["publisher", "dc.publisher", "dcterms.publisher"]),
        created_at,
        modified_at,
        creator_application: first(&["generator"]),
        page_count: Some(1),
        page_count_kind: Some("logical"),
        ..out
    }
}

enum Css {
    Text(String),
    Link(String),
}

/// What the head of a page says, read before the tree is changed.
struct Head {
    css: Vec<Css>,
    base: Option<String>,
    title: Option<String>,
    shared_title: Option<String>,
    site: Option<String>,
}

fn one_line(text: &str) -> String {
    pyext::split_ws(text).collect::<Vec<_>>().join(" ")
}

impl Head {
    fn read(tree: &Tree, root: Id) -> Self {
        let mut out = Self { css: Vec::new(), base: None, title: None, shared_title: None, site: None };
        let is_active = |id: Id| tree.ancestors(id).any(|id| ACTIVE.contains(&tree.name(id)));
        let attr = |id: Id, name: &str| pyext::strip(tree.attr(id, name).unwrap_or_default());
        for id in tree.all(root) {
            let href = || Some(attr(id, "href").to_string()).filter(|href| !href.is_empty());
            match tree.name(id) {
                "style" if !is_active(id) => out.css.push(Css::Text(tree.full_text(id))),
                "link" if words(tree, id, "rel").iter().any(|word| word == "stylesheet") && !is_active(id) => {
                    out.css.extend(href().map(Css::Link));
                }
                "base" if out.base.is_none() && !is_active(id) => out.base = href(),
                "title" if out.title.is_none() => {
                    out.title = Some(one_line(&tree.full_text(id))).filter(|title| !title.is_empty());
                }
                "meta" => {
                    let content = attr(id, "content");
                    let names = ["property", "name"].into_iter().filter_map(|name| tree.attr(id, name));
                    let name = names.into_iter().find(|name| !name.is_empty()).unwrap_or_default();
                    let slot = match pyext::casefold(pyext::strip(name)).as_str() {
                        "og:title" => &mut out.shared_title,
                        "og:site_name" => &mut out.site,
                        _ => continue,
                    };
                    if slot.is_none() && !content.is_empty() {
                        *slot = Some(content.into());
                    }
                }
                _ => {}
            }
        }
        out
    }

    /// The title without the name of the site.
    fn page_title(&self) -> Option<String> {
        let mut title: Vec<char> = self.shared_title.as_ref().or(self.title.as_ref())?.chars().collect();
        let site = self.site.as_deref().unwrap_or_default();
        let folded = |text: &[char]| pyext::casefold(&text.iter().collect::<String>());
        for sign in [" - ", " | ", " · ", " — ", " _ "].into_iter().filter(|_| !site.is_empty()) {
            let len = pyext::len(site) + 3;
            let whole = folded(&title);
            if whole.ends_with(&pyext::casefold(&format!("{sign}{site}"))) {
                title.truncate(title.len().saturating_sub(len));
                break;
            }
            if whole.starts_with(&pyext::casefold(&format!("{site}{sign}"))) {
                title.drain(..len.min(title.len()));
                break;
            }
        }
        Some(one_line(&title.into_iter().collect::<String>())).filter(|title| !title.is_empty())
    }
}

/// Whether an element itself has a formula.
fn is_formula(tree: &Tree, id: Id) -> bool {
    let has = |name: &str| !pyext::strip(tree.attr(id, name).unwrap_or_default()).is_empty();
    tree.name(id) == "math"
        || is_tex_script(tree, id)
        || ["data-docvortex-latex", "data-tex", "data-expr"].into_iter().any(has)
        || words(tree, id, "class").iter().any(|word| ["katex", "mathjax", "docvortex-math"].contains(&word.as_str()))
}

/// Whether there is one formula in an element and nothing else to see.
fn holds_only_formula(tree: &Tree, id: Id) -> bool {
    const SEEN: &[&str] =
        &["audio", "br", "canvas", "figure", "hr", "iframe", "image", "img", "object", "svg", "table", "video"];
    let mut found: Option<Id> = None;
    for inner in tree.inner(id).filter(|id| is_formula(tree, *id)) {
        match found {
            None => found = Some(inner),
            Some(formula) if tree.is_inside(inner, formula) => {}
            Some(_) => return false,
        }
    }
    let Some(formula) = found else { return false };
    let is_blank = |text: &str| pyext::strip(text).is_empty();
    fn rest(tree: &Tree, id: Id, formula: Id, is_blank: &dyn Fn(&str) -> bool) -> bool {
        is_blank(tree.text(id))
            && tree.nodes(id).all(|child| {
                let is_fine = child == formula
                    || !tree.is_element(child)
                    || !SEEN.contains(&tree.name(child)) && rest(tree, child, formula, is_blank);
                is_fine && is_blank(tree.tail(child))
            })
    }
    rest(tree, id, formula, &is_blank)
}

/// Makes each formula an element `math` with its LaTeX. As in Python, a page
/// with a formula that XML cannot hold is an error.
fn mark_formulas(tree: &mut Tree, root: Id) -> Result<()> {
    let checked = |text: String| {
        if is_text(&text) { Ok(text) } else { Err(Error::Unusable("a formula has control characters".into())) }
    };
    let ids: Vec<Id> = tree.all(root).collect();
    for id in ids {
        let is_asciimath = tree.name(id) == "script"
            && pyext::re!(r"(?i)^math/asciimath(?:\s*;.*)?\Z")
                .is_match(pyext::strip(tree.attr(id, "type").unwrap_or_default()));
        let text = pyext::strip(&tree.full_text(id)).to_string();
        if is_asciimath && !text.is_empty() {
            let span = tree.element("span");
            tree.set(span, "class", "docvortex-formula-fallback");
            tree.set_text(span, checked(text)?);
            put_in_place(tree, id, span);
        }
    }
    let ids: Vec<Id> = tree.all(root).collect();
    for id in ids {
        // Those in a formula that was replaced are gone.
        if id == root || !tree.is_inside(id, root) {
            continue;
        }
        let is_wrapper =
            words(tree, id, "class").iter().any(|word| ["formula", "math", "tex"].contains(&word.as_str()));
        if !(is_formula(tree, id) || is_wrapper && holds_only_formula(tree, id)) {
            continue;
        }
        let Some(Formula { latex, is_block }) = formula::read(tree, id) else { continue };
        let math = tree.element("math");
        tree.set(math, "data-docvortex-latex", checked(latex)?);
        tree.set(math, "data-formula-display", if is_block { "block" } else { "inline" });
        for name in ["hidden", "aria-hidden", "style", "class"] {
            if let Some(value) = tree.attr(id, name).map(str::to_string) {
                tree.set(math, name, checked(value)?);
            }
        }
        if is_block {
            tree.set(math, "display", "block");
        }
        if pyext::strip(tree.attr(id, "data-block-type").unwrap_or_default()) == "equation" {
            tree.set(math, "data-block-type", "equation");
        }
        put_in_place(tree, id, math);
    }
    Ok(())
}

pub(crate) fn put_in_place(tree: &mut Tree, old: Id, new: Id) {
    if tree.parent(old).is_some() {
        let tail = tree.tail(old).to_string();
        tree.set_tail(new, tail);
        tree.replace(old, new);
    }
}

fn remove_active(tree: &mut Tree, root: Id) -> Result<()> {
    let ids: Vec<Id> = tree.all_nodes(root).collect();
    for id in ids {
        match tree.kind(id) {
            Node::Comment(_) => tree.remove(id)?,
            Node::Element(tag) if *tag.name == *"noscript" => tree.rename(id, "div"),
            Node::Element(tag) if ACTIVE.contains(&&*tag.name) => tree.remove(id)?,
            _ => {}
        }
    }
    Ok(())
}

/// About how large the blocks are as JSON.
fn output_size(blocks: &[Block]) -> usize {
    let size = |block: &Block| {
        let content = match &block.content {
            Content::Plain(text) => text.len(),
            Content::Spans(spans) => span::plain(spans).len(),
            Content::Blocks(blocks) => output_size(blocks),
        };
        content + block.image.inline.as_ref().map_or(0, |picture| picture.data.len().div_ceil(3) * 4)
    };
    blocks.iter().map(size).sum()
}

/// What a page says about itself.
pub fn describe(data: &[u8], source: &Source) -> Result<Properties> {
    let (tree, root) = parse(data, source.encoding.as_deref())?;
    Ok(properties(&tree, root))
}

/// Reads a page: what it says about itself and its blocks.
pub fn convert(data: &[u8], source: &Source) -> Result<(Properties, Vec<Block>)> {
    convert_saved(data, source, None, None)
}

/// Reads a page that may have been saved with its files and a title.
pub(crate) fn convert_saved(
    data: &[u8],
    source: &Source,
    archive: Option<&Archive>,
    subject: Option<String>,
) -> Result<(Properties, Vec<Block>)> {
    let (mut tree, root) = parse(data, source.encoding.as_deref())?;
    let mut properties = properties(&tree, root);
    let mut head = Head::read(&tree, root);
    if let Some(subject) = subject {
        properties.title.get_or_insert_with(|| subject.clone());
        head.title.get_or_insert(subject);
    }
    mark_formulas(&mut tree, root)?;
    remove_active(&mut tree, root)?;
    let body = tree.all(root).find(|id| tree.name(*id) == "body");
    let body = body.unwrap_or_else(|| {
        let (page, body) = (tree.element("html"), tree.element("body"));
        tree.append(page, body);
        tree.append(body, root);
        body
    });
    let mut resources = Resources::new(source, head.base.as_deref(), archive);
    if let Some(archive) = archive {
        archive.choose_pictures(&mut tree, body, head.base.as_deref().unwrap_or_default());
    }
    let blocks = match wire::read(&mut tree, body) {
        Some(mut page) => {
            resources.set_anchors(Anchors::known(std::mem::take(&mut page.targets)));
            let sheet = Stylesheet::default();
            let mut projector = Projector::new(&tree, &resources, &sheet);
            let blocks = page.blocks(&mut projector)?;
            check_styles(&projector)?;
            blocks
        }
        None => page_blocks(&mut tree, body, &head, source, &mut resources)?,
    };
    resources.check()?;
    if output_size(&blocks) > MAX_OUTPUT {
        return Err(Error::Unusable("the blocks of the page are too large".into()));
    }
    Ok((properties, blocks))
}

fn check_styles<C: Context>(projector: &Projector<'_, C>) -> Result<()> {
    if projector.has_wrong_styles.get() {
        return Err(Error::Unusable("text cannot be both superscript and subscript".into()));
    }
    Ok(())
}

/// The blocks of a page that someone else made.
fn page_blocks(
    tree: &mut Tree,
    body: Id,
    head: &Head,
    source: &Source,
    resources: &mut Resources<'_>,
) -> Result<Vec<Block>> {
    let mut sheet = Stylesheet::default();
    for css in &head.css {
        match css {
            Css::Text(css) => {
                resources.charge_css(css.len())?;
                sheet.add(css);
            }
            Css::Link(href) => resources.stylesheet(href)?.iter().for_each(|css| sheet.add(css)),
        }
    }
    let selected = select::main_text(tree, body, &sheet)?;
    let selected = select::with_notes(tree, selected, body, &sheet, |href| resources.fragment(href));
    tree.detach(selected);
    let key = source.uri.as_deref().filter(|uri| !uri.is_empty()).unwrap_or("html");
    resources.set_anchors(Anchors::new::<Html>(tree, selected, &sheet, key));
    let mut projector = Projector::new(tree, resources, &sheet);
    projector.has_one_title = true;
    let mut blocks = projector.convert(selected);
    check_styles(&projector)?;
    if !blocks.iter().any(|block| block.kind == Kind::DocTitle)
        && let Some(title) = head.page_title()
    {
        let mut spans = Vec::new();
        span::push_text(&mut spans, &title, Styles::NONE);
        blocks.insert(0, Block { level: Some(1), ..Block::new(Kind::DocTitle, None, Content::Spans(spans)) });
    }
    Ok(blocks)
}

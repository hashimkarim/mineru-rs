//! A small XML reader: a tree of elements with resolved namespaces.

pub mod tree;

use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

/// Errors carry the text that Python's exceptions have.
pub type Result<T> = std::result::Result<T, String>;

pub enum Node {
    Element(Element),
    Text(String),
    CData(String),
    /// A reference to an entity that was not replaced, by its name.
    Entity(String),
    /// A comment or a processing instruction.
    Other,
}

/// A document with what is known of its type.
pub struct Document {
    pub root: Element,
    pub has_doctype: bool,
    /// Whether the document itself declares entities.
    pub has_entities: bool,
    pub has_comments: bool,
}

pub struct Element {
    pub ns: Option<Rc<str>>,
    pub name: Rc<str>,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    /// The namespaces that apply inside the element.
    scope: Rc<Scope>,
}

#[derive(Clone)]
pub struct Attr {
    pub ns: Option<Rc<str>>,
    pub name: Rc<str>,
    pub value: String,
}

struct Scope {
    prefix: Option<Rc<str>>,
    uri: Option<Rc<str>>,
    outer: Option<Rc<Scope>>,
}

impl Scope {
    fn find(&self, prefix: Option<&str>) -> Option<&Rc<str>> {
        if self.prefix.as_deref() == prefix { self.uri.as_ref() } else { self.outer.as_ref()?.find(prefix) }
    }
}

impl Element {
    /// An element that is not read from a file.
    pub fn new(ns: &Rc<str>, name: &str) -> Element {
        let scope = Rc::new(Scope { prefix: None, uri: None, outer: None });
        Element { ns: Some(ns.clone()), name: name.into(), attrs: Vec::new(), children: Vec::new(), scope }
    }

    /// An element of the same name and attributes with other content.
    pub fn with(&self, children: Vec<Node>) -> Element {
        let (ns, name, scope) = (self.ns.clone(), self.name.clone(), self.scope.clone());
        Element { ns, name, attrs: self.attrs.clone(), children, scope }
    }

    /// The same element again, without comments and instructions.
    pub fn copy(&self) -> Element {
        let copy = |node: &Node| match node {
            Node::Element(e) => Some(Node::Element(e.copy())),
            Node::Text(text) => Some(Node::Text(text.clone())),
            Node::CData(text) => Some(Node::CData(text.clone())),
            Node::Entity(name) => Some(Node::Entity(name.clone())),
            Node::Other => None,
        };
        self.with(self.children.iter().filter_map(copy).collect())
    }

    pub fn is(&self, ns: &str, name: &str) -> bool {
        &*self.name == name && self.ns.as_deref() == Some(ns)
    }

    pub fn elements(&self) -> impl Iterator<Item = &Element> {
        self.children.iter().filter_map(|n| if let Node::Element(e) = n { Some(e) } else { None })
    }

    pub fn all<'a>(&'a self, ns: &'a str, name: &'a str) -> impl Iterator<Item = &'a Element> {
        self.elements().filter(move |e| e.is(ns, name))
    }

    pub fn child(&self, ns: &str, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.is(ns, name))
    }

    /// Whether an element of this name is anywhere inside.
    pub fn has_descendant(&self, ns: &str, name: &str) -> bool {
        self.elements().any(|e| e.is(ns, name) || e.has_descendant(ns, name))
    }

    /// The element and all elements in it, in order.
    pub fn descendants(&self) -> impl Iterator<Item = &Element> {
        let mut stack = vec![self];
        std::iter::from_fn(move || {
            let next = stack.pop()?;
            let from = stack.len();
            stack.extend(next.elements());
            stack[from..].reverse();
            Some(next)
        })
    }

    /// All text in the element.
    pub fn full_text(&self) -> String {
        fn collect(element: &Element, out: &mut String) {
            for node in &element.children {
                match node {
                    Node::Element(e) => collect(e, out),
                    Node::Text(t) | Node::CData(t) => out.push_str(t),
                    Node::Entity(name) => out.extend(["&", name, ";"]),
                    Node::Other => {}
                }
            }
        }
        let mut out = String::new();
        collect(self, &mut out);
        out
    }

    /// The value of an attribute without a namespace.
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.ns.is_none() && &*a.name == name).map(|a| a.value.as_str())
    }

    pub fn attr_ns(&self, ns: &str, name: &str) -> Option<&str> {
        self.attrs.iter().find(|a| a.ns.as_deref() == Some(ns) && &*a.name == name).map(|a| a.value.as_str())
    }

    /// The text before the first child element, comment or instruction.
    pub fn text(&self) -> Option<String> {
        let mut out: Option<String> = None;
        for node in &self.children {
            match node {
                Node::Text(t) | Node::CData(t) => out.get_or_insert_default().push_str(t),
                _ => break,
            }
        }
        out
    }

    /// Whether a prefix for the namespace is declared, or it is the default.
    pub fn knows(&self, ns: &str) -> bool {
        let mut scope = Some(&self.scope);
        while let Some(s) = scope {
            if s.uri.as_deref() == Some(ns) {
                return true;
            }
            scope = s.outer.as_ref();
        }
        false
    }

    /// The namespace a prefix stands for inside the element.
    pub fn namespace(&self, prefix: &str) -> Option<&str> {
        self.scope.find(Some(prefix)).map(|s| &**s)
    }
}

/// The text of a document, without its declaration.
pub fn text(data: &[u8]) -> Result<String> {
    let text = decode(data)?;
    let rest = text.strip_prefix("<?xml").and_then(|rest| rest.split_once("?>"));
    Ok(rest.map_or(text.clone(), |(_, rest)| rest.to_string()))
}

/// Decodes a document by its byte order mark or its declaration.
fn decode(data: &[u8]) -> Result<String> {
    let wide = |unit: fn([u8; 2]) -> u16, data: &[u8]| {
        let units: Vec<u16> = data.as_chunks().0.iter().map(|c| unit(*c)).collect();
        String::from_utf16(&units).map_err(|_| "not well-formed (invalid token): line 1, column 0".to_string())
    };
    match data {
        [0xef, 0xbb, 0xbf, rest @ ..] => return utf8(rest),
        [0xff, 0xfe, rest @ ..] => return wide(u16::from_le_bytes, rest),
        [0xfe, 0xff, rest @ ..] => return wide(u16::from_be_bytes, rest),
        [b'<', 0, ..] => return wide(u16::from_le_bytes, data),
        [0, b'<', ..] => return wide(u16::from_be_bytes, data),
        _ => {}
    }
    let start = String::from_utf8_lossy(&data[..data.len().min(200)]);
    let declaration = start.strip_prefix("<?xml").and_then(|rest| rest.split("?>").next()).unwrap_or_default();
    let name = declaration.split_once("encoding").map_or("", |(_, rest)| rest.trim_ascii_start());
    let name = name.strip_prefix('=').unwrap_or_default().trim_ascii_start();
    let name = name.get(1..).and_then(|rest| rest.split(['"', '\'']).next()).unwrap_or_default();
    if name.is_empty() || name.eq_ignore_ascii_case("utf-8") {
        return utf8(data);
    }
    let encoding = encoding_rs::Encoding::for_label(name.as_bytes()).ok_or("unknown encoding: line 1, column 0")?;
    match encoding.decode_without_bom_handling_and_without_replacement(data) {
        Some(text) => Ok(text.into_owned()),
        None => Err("not well-formed (invalid token): line 1, column 0".into()),
    }
}

fn utf8(data: &[u8]) -> Result<String> {
    match std::str::from_utf8(data) {
        Ok(text) => Ok(text.to_string()),
        Err(e) => Err(malformed("not well-formed (invalid token)", &data[..e.valid_up_to()])),
    }
}

fn malformed(what: &str, before: &[u8]) -> String {
    let line = before.iter().filter(|b| **b == b'\n').count() + 1;
    let column = before.iter().rev().take_while(|b| **b != b'\n').count();
    format!("{what}: line {line}, column {column}")
}

struct Open {
    element: Element,
    qualified: String,
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    names: HashMap<&'a str, Rc<str>>,
    entities: HashMap<String, Entity>,
    /// Entities whose text is in another file, which is never read.
    outer_entities: HashSet<String>,
    /// The values of `xml:id` so far.
    ids: HashSet<String>,
    /// The bytes that had to be read for entities so far.
    expanded: Cell<usize>,
    /// Whether this is the text of an entity, which counts where it is used.
    is_declaring: bool,
    options: Options,
    has_doctype: bool,
    has_entities: bool,
    has_comments: bool,
    /// Whether entities may be declared elsewhere.
    has_outer_type: bool,
}

/// Entities may make a document larger than this only up to this factor, like
/// in Expat.
const MAX_EXPANDED: usize = 8 << 20;
const MAX_GROWTH: usize = 100;

/// The entities that every document has.
const USUAL: [&str; 5] = ["lt", "gt", "amp", "quot", "apos"];

/// The text of an entity, and how much has to be read for it.
struct Entity {
    text: String,
    cost: usize,
    /// The text as it is written, with the references in it.
    raw: String,
    /// What `libxml2` counts for it, once it was used.
    size: Cell<Option<usize>>,
}

/// The same for `libxml2`, which also counts something for each reference, and
/// how many entities may be in each other there.
const MAX_COPIED: usize = 1_000_000;
const MAX_COPIES: usize = 5;
const REFERENCE: usize = 20;
const MAX_NESTED: usize = 20;

/// How a document is read.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options {
    /// Whether to go on after mistakes, as far as possible.
    pub is_lenient: bool,
    /// Whether entities stay as they are, like in `lxml` without
    /// `resolve_entities`. `libxml2` also takes each `xml:id` only once, and only
    /// if it is a name.
    pub keeps_entities: bool,
}

/// Reads a document. Mistakes are errors.
pub fn parse(data: &[u8]) -> Result<Element> {
    Ok(read(data, Options::default())?.root)
}

/// Reads a document and repairs what it can.
pub fn parse_lenient(data: &[u8]) -> Result<Element> {
    Ok(read(data, Options { is_lenient: true, ..Options::default() })?.root)
}

/// The namespace and the name of the outermost element, even if there are
/// mistakes in what follows.
pub fn root(data: &[u8]) -> Result<(Option<Rc<str>>, Rc<str>)> {
    let text = decode(data)?;
    let mut end = 0;
    // A document of just the first start tag that is no declaration.
    while let Some(at) = text[end..].find('<').map(|at| end + at) {
        end = at + 1;
        let rest = &text[end..];
        let close =
            ["!--", "?", "!DOCTYPE"].into_iter().zip(["-->", "?>", ">"]).find(|(open, _)| rest.starts_with(open));
        if let Some((_, close)) = close {
            end += rest.find(close).map_or(rest.len(), |n| n + close.len());
            continue;
        }
        let tag = &text[at..end + rest.find('>').map_or(rest.len(), |n| n + 1)];
        let tag = if tag.ends_with("/>") { tag.to_string() } else { format!("{}/>", tag.trim_end_matches('>')) };
        let element = parse(tag.as_bytes())?;
        return Ok((element.ns, element.name));
    }
    Err("no element found: line 1, column 0".into())
}

pub fn read(data: &[u8], options: Options) -> Result<Document> {
    let text = decode(data)?;
    let mut parser = Parser {
        text: &text,
        at: 0,
        names: HashMap::new(),
        entities: HashMap::new(),
        outer_entities: HashSet::new(),
        ids: HashSet::new(),
        expanded: Cell::default(),
        is_declaring: false,
        options,
        has_doctype: false,
        has_entities: false,
        has_comments: false,
        has_outer_type: false,
    };
    let root = parser.document()?;
    Ok(Document {
        root,
        has_doctype: parser.has_doctype,
        has_entities: parser.has_entities,
        has_comments: parser.has_comments,
    })
}

/// How many elements may be in each other. What reads the tree calls itself for
/// each of them. Python reads fewer: 256 with lxml, and some hundred where it
/// calls itself.
const MAX_DEPTH: usize = 10_000;

fn is_name_end(c: char) -> bool {
    c.is_ascii_whitespace() || matches!(c, '/' | '>' | '=' | '<' | '"' | '\'' | '&' | '?')
}

/// Whether this is a name without a colon.
fn is_plain_name(text: &str) -> bool {
    text.starts_with(|c: char| c.is_alphabetic() || c == '_')
        && text.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | '-' | '_' | '\u{b7}' | '\u{300}'..='\u{36f}'))
}

/// Characters that no document may have.
fn is_forbidden(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\u{fffe}' | '\u{ffff}')
}

impl<'a> Parser<'a> {
    fn error<T>(&self, what: &str) -> Result<T> {
        Err(malformed(what, &self.text.as_bytes()[..self.at.min(self.text.len())]))
    }

    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn name(&mut self, name: &'a str) -> Rc<str> {
        self.names.entry(name).or_insert_with(|| name.into()).clone()
    }

    /// Goes past `end` and returns what is before it.
    fn until(&mut self, end: &str) -> Result<&'a str> {
        let rest = self.rest();
        match rest.find(end) {
            Some(n) => {
                self.at += n + end.len();
                Ok(&rest[..n])
            }
            None if self.options.is_lenient => {
                self.at = self.text.len();
                Ok(rest)
            }
            None => self.error("unclosed token"),
        }
    }

    fn skip_space(&mut self) {
        let rest = self.rest();
        self.at += rest.len() - rest.trim_start_matches([' ', '\t', '\r', '\n']).len();
    }

    fn document(&mut self) -> Result<Element> {
        let mut stack: Vec<Open> = Vec::new();
        let mut root = None;
        let base: Rc<Scope> = Rc::new(Scope {
            prefix: Some("xml".into()),
            uri: Some("http://www.w3.org/XML/1998/namespace".into()),
            outer: None,
        });
        while self.at < self.text.len() {
            let rest = self.rest();
            let Some(markup) = rest.strip_prefix('<') else {
                let end = rest.find('<').unwrap_or(rest.len());
                let Some(open) = stack.last_mut() else {
                    if !rest[..end].trim_ascii().is_empty() && !self.options.is_lenient {
                        return self.error(if root.is_some() { "junk after document element" } else { "syntax error" });
                    }
                    self.at += end;
                    continue;
                };
                let mut raw = &rest[..end];
                while let Some((before, name)) = self.kept_entity(raw) {
                    let after = self.at + end - raw.len() + before.len() + name.len() + 2;
                    self.count_entity(name, after, 1)?;
                    let text = self.unescape(before, false)?;
                    if !text.is_empty() {
                        open.element.children.push(Node::Text(text));
                    }
                    open.element.children.push(Node::Entity(name.to_string()));
                    raw = &raw[before.len() + name.len() + 2..];
                }
                let text = self.unescape(raw, false)?;
                self.at += end;
                match open.element.children.last_mut() {
                    Some(Node::Text(last)) => last.push_str(&text),
                    _ if text.is_empty() => {}
                    _ => open.element.children.push(Node::Text(text)),
                }
                continue;
            };
            if markup.starts_with("!--") {
                self.has_comments = true;
                self.at += 4;
                self.until("-->")?;
                push(&mut stack, Node::Other);
            } else if markup.starts_with("![CDATA[") {
                self.at += 9;
                let text = self.until("]]>")?.replace("\r\n", "\n").replace('\r', "\n");
                push(&mut stack, Node::CData(text));
            } else if markup.starts_with('?') {
                self.at += 2;
                let is_declaration = self.until("?>")?.starts_with("xml ");
                if !is_declaration {
                    push(&mut stack, Node::Other);
                }
            } else if markup.starts_with("!DOCTYPE") {
                self.doctype()?;
            } else if markup.starts_with('/') {
                self.at += 2;
                let name = self.until(">")?.trim_ascii_end();
                if self.options.is_lenient && !stack.iter().any(|o| o.qualified == name) {
                    continue;
                }
                while let Some(open) = stack.pop() {
                    let is_match = open.qualified == name;
                    if !is_match && !self.options.is_lenient {
                        return self.error("mismatched tag");
                    }
                    if stack.is_empty() {
                        root.get_or_insert(open.element);
                    } else {
                        push(&mut stack, Node::Element(open.element));
                    }
                    if is_match {
                        break;
                    }
                }
            } else {
                if stack.is_empty() && root.is_some() {
                    if self.options.is_lenient {
                        break;
                    }
                    return self.error("junk after document element");
                }
                let outer = stack.last().map_or(&base, |o| &o.element.scope).clone();
                let (open, is_empty) = self.start_tag(outer)?;
                if stack.len() == MAX_DEPTH {
                    return self.error("elements are nested too deeply");
                }
                if !is_empty {
                    stack.push(open);
                } else if stack.is_empty() {
                    root.get_or_insert(open.element);
                } else {
                    push(&mut stack, Node::Element(open.element));
                }
            }
        }
        if !stack.is_empty() && !self.options.is_lenient {
            return self.error("no element found");
        }
        while let Some(open) = stack.pop() {
            if stack.is_empty() {
                root.get_or_insert(open.element);
            } else {
                push(&mut stack, Node::Element(open.element));
            }
        }
        match root {
            Some(root) => Ok(root),
            None => self.error("no element found"),
        }
    }

    /// Reads a start tag; the second value is whether it also ends there.
    fn start_tag(&mut self, outer: Rc<Scope>) -> Result<(Open, bool)> {
        self.at += 1;
        let rest = self.rest();
        let qualified = &rest[..rest.find(is_name_end).unwrap_or(rest.len())];
        if qualified.is_empty() {
            return self.error("not well-formed (invalid token)");
        }
        self.at += qualified.len();
        let mut raw: Vec<(&'a str, String)> = Vec::new();
        let is_empty = loop {
            self.skip_space();
            let rest = self.rest();
            if rest.starts_with('>') {
                self.at += 1;
                break false;
            }
            if rest.starts_with("/>") {
                self.at += 2;
                break true;
            }
            let name = &rest[..rest.find(is_name_end).unwrap_or(rest.len())];
            self.at += name.len();
            self.skip_space();
            let has_value = !name.is_empty() && self.rest().starts_with('=');
            if has_value {
                self.at += 1;
                self.skip_space();
            }
            let quote = self.rest().chars().next().filter(|c| matches!(c, '"' | '\''));
            match quote {
                Some(quote) if has_value => {
                    self.at += 1;
                    let start = self.at;
                    let value = self.until(if quote == '"' { "\"" } else { "'" })?;
                    let end = std::mem::replace(&mut self.at, start);
                    let value = self.unescape(value, true)?;
                    self.at = end;
                    if raw.iter().any(|(n, _)| *n == name) {
                        if !self.options.is_lenient {
                            return self.error("duplicate attribute");
                        }
                    } else {
                        raw.push((name, value));
                    }
                }
                _ if self.options.is_lenient && self.at < self.text.len() => {
                    self.at += self.rest().chars().next().map_or(0, char::len_utf8);
                }
                _ => return self.error("not well-formed (invalid token)"),
            }
        };
        let mut scope = outer;
        for (name, value) in &raw {
            let prefix = match name.strip_prefix("xmlns") {
                Some("") => None,
                Some(rest) if rest.starts_with(':') => Some(self.name(&rest[1..])),
                _ => continue,
            };
            let uri = Some(value.as_str()).filter(|v| !v.is_empty()).map(Rc::from);
            scope = Rc::new(Scope { prefix, uri, outer: Some(scope) });
        }
        let mut attrs = Vec::with_capacity(raw.len());
        for (name, value) in raw {
            if name == "xmlns" || name.starts_with("xmlns:") {
                continue;
            }
            let (ns, name) = self.resolve(name, &scope, false)?;
            attrs.push(Attr { ns, name, value });
        }
        if self.options.keeps_entities && !self.options.is_lenient {
            const XML: &str = "http://www.w3.org/XML/1998/namespace";
            for id in attrs.iter().filter(|a| &*a.name == "id" && a.ns.as_deref() == Some(XML)) {
                let id = id.value.trim_matches(' ');
                if !is_plain_name(id) || !self.ids.insert(id.to_string()) {
                    return self.error("an ID that is no name, or that is there twice");
                }
            }
        }
        let (ns, name) = self.resolve(qualified, &scope, true)?;
        let element = Element { ns, name, attrs, children: Vec::new(), scope };
        Ok((Open { element, qualified: qualified.to_string() }, is_empty))
    }

    fn resolve(&mut self, qualified: &'a str, scope: &Scope, is_element: bool) -> Result<(Option<Rc<str>>, Rc<str>)> {
        let Some((prefix, local)) = qualified.split_once(':') else {
            let ns = if is_element { scope.find(None).cloned() } else { None };
            return Ok((ns, self.name(qualified)));
        };
        match scope.find(Some(prefix)).cloned() {
            Some(ns) => Ok((Some(ns), self.name(local))),
            None if self.options.is_lenient => Ok((None, self.name(qualified))),
            None => self.error("unbound prefix"),
        }
    }

    /// The first reference to an entity that is to stay as it is, and the text
    /// before it.
    fn kept_entity<'t>(&self, raw: &'t str) -> Option<(&'t str, &'t str)> {
        if !self.options.keeps_entities {
            return None;
        }
        let is_kept = |name: &str| {
            let is_named = !name.is_empty() && !name.contains(|c: char| is_name_end(c) || c == '#');
            let is_usual = USUAL.contains(&name);
            is_named
                && !is_usual
                && (self.has_outer_type || self.entities.contains_key(name) || self.outer_entities.contains(name))
        };
        raw.match_indices('&').find_map(|(at, _)| {
            let name = raw[at + 1..].split(';').next()?;
            (at + 1 + name.len() < raw.len() && is_kept(name)).then_some((&raw[..at], name))
        })
    }

    /// Counts a reference to an entity as `libxml2` does, also where it stays as
    /// it is. An error if that is too much for what was read up to `at`: a few
    /// lines can stand for billions of letters.
    fn count_entity(&self, name: &str, at: usize, depth: usize) -> Result<()> {
        let Some(entity) = self.entities.get(name) else { return Ok(()) };
        if depth >= MAX_NESTED {
            return self.error("entities are nested too deeply, or in themselves");
        }
        let before = self.expanded.get();
        let size = match entity.size.get() {
            Some(size) => size,
            None => {
                for (start, _) in entity.raw.match_indices('&') {
                    if let Some((name, _)) = entity.raw[start + 1..].split_once(';') {
                        let is_known = name.starts_with('#')
                            || USUAL.contains(&name)
                            || self.has_outer_type
                            || self.entities.contains_key(name)
                            || self.outer_entities.contains(name);
                        if !is_known {
                            return self.error("undefined entity");
                        }
                        self.count_entity(name, start + name.len() + 2, depth + 1)?;
                    }
                }
                let size = self.expanded.get().saturating_sub(before).saturating_add(entity.raw.len());
                entity.size.set(Some(size));
                size
            }
        };
        let copied = before.saturating_add(size).saturating_add(REFERENCE);
        self.expanded.set(copied);
        if copied > MAX_COPIED && copied / MAX_COPIES > at {
            return self.error("maximum entity amplification factor exceeded");
        }
        Ok(())
    }

    /// Reads the document type and the entities it declares.
    fn doctype(&mut self) -> Result<()> {
        self.has_doctype = true;
        let rest = self.rest();
        let end = rest.find('>').unwrap_or(rest.len());
        let head = rest[..end].split('[').next().unwrap_or_default();
        self.has_outer_type = head.contains("SYSTEM") || head.contains("PUBLIC");
        let Some(open) = rest[..end].find('[') else {
            self.at = (self.at + end + 1).min(self.text.len());
            return Ok(());
        };
        self.at += open + 1;
        let subset = self.until("]")?;
        let mut declarations = subset;
        while let Some(at) = declarations.find("<!ENTITY") {
            declarations = declarations[at + 8..].trim_ascii_start();
            let name_end = declarations.find(|c: char| c.is_ascii_whitespace()).unwrap_or(declarations.len());
            let (name, rest) = declarations.split_at(name_end);
            let rest = rest.trim_ascii_start();
            if let Some(quote) = rest.chars().next().filter(|c| matches!(c, '"' | '\''))
                && let Some(end) = rest[1..].find(quote)
            {
                let raw = &rest[1..1 + end];
                let before = self.expanded.replace(0);
                self.is_declaring = true;
                let text = self.unescape(raw, false);
                self.is_declaring = false;
                let cost = self.expanded.replace(before).saturating_add(raw.len());
                self.has_entities = true;
                self.entities.entry(name.to_string()).or_insert(Entity {
                    // Where it stays as it is, it may name others that come later.
                    text: if self.options.keeps_entities { text.unwrap_or_default() } else { text? },
                    cost,
                    raw: raw.into(),
                    size: Cell::default(),
                });
            } else if rest.starts_with("SYSTEM") || rest.starts_with("PUBLIC") {
                self.outer_entities.insert(name.to_string());
            }
            declarations = rest;
        }
        self.until(">")?;
        Ok(())
    }

    /// Resolves references and normalises line ends (and, in attributes, all
    /// white space).
    fn unescape(&self, raw: &str, is_attribute: bool) -> Result<String> {
        if !self.options.is_lenient && (raw.contains(is_forbidden) || !is_attribute && raw.contains("]]>")) {
            return self.error("not well-formed (invalid token)");
        }
        if !raw.contains(['&', '\r', '\n', '\t']) {
            return Ok(raw.to_string());
        }
        let mut out = String::with_capacity(raw.len());
        let mut chars = raw.char_indices().peekable();
        while let Some((i, c)) = chars.next() {
            match c {
                '\r' => {
                    chars.next_if(|(_, c)| *c == '\n');
                    out.push(if is_attribute { ' ' } else { '\n' });
                }
                '\n' | '\t' if is_attribute => out.push(' '),
                '&' => {
                    let rest = &raw[i + 1..];
                    let name = rest.find(';').map(|n| &rest[..n]);
                    let Some(value) = name.and_then(|n| self.reference(n)) else {
                        if self.options.is_lenient {
                            if let Some(name) = name.filter(|n| n.len() < 32 && !n.contains(['<', ' ', '&'])) {
                                chars.by_ref().take(name.chars().count() + 1).for_each(drop);
                            }
                            continue;
                        }
                        let is_named = name.is_some_and(|n| {
                            !n.is_empty() && n.chars().all(|c| c.is_alphanumeric() || "_.-:".contains(c))
                        });
                        return self.error(if is_named {
                            "undefined entity"
                        } else {
                            "not well-formed (invalid token)"
                        });
                    };
                    let is_counted_apart = self.options.keeps_entities && !self.is_declaring;
                    if let (true, Some(name)) = (is_counted_apart, name) {
                        self.count_entity(name, self.at, 1)?;
                    }
                    let cost = name.and_then(|name| self.entities.get(name)).map_or(0, |entity| entity.cost);
                    let expanded = self.expanded.get().saturating_add(if is_counted_apart { 0 } else { cost });
                    self.expanded.set(expanded);
                    if !is_counted_apart && expanded > MAX_EXPANDED && expanded / MAX_GROWTH > self.text.len() {
                        if self.is_declaring {
                            self.expanded.set(usize::MAX);
                            return Ok(String::new());
                        }
                        return self.error("limit on input amplification factor (from DTD and entities) breached");
                    }
                    out.push_str(&value);
                    let skip = name.map_or(0, |n| n.chars().count() + 1);
                    chars.by_ref().take(skip).for_each(drop);
                }
                c => out.push(c),
            }
        }
        Ok(out)
    }

    fn reference(&self, name: &str) -> Option<String> {
        if let Some(number) = name.strip_prefix('#') {
            let code = match number.strip_prefix('x') {
                Some(hex) => u32::from_str_radix(hex, 16),
                None => number.parse(),
            };
            return char::from_u32(code.ok()?).filter(|c| !is_forbidden(*c)).map(String::from);
        }
        let known = match name {
            "lt" => "<",
            "gt" => ">",
            "amp" => "&",
            "quot" => "\"",
            "apos" => "'",
            _ => return self.entities.get(name).map(|entity| entity.text.clone()),
        };
        Some(known.to_string())
    }
}

fn push(stack: &mut [Open], node: Node) {
    if let Some(open) = stack.last_mut() {
        open.element.children.push(node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ids() {
        let options = Options { keeps_entities: true, ..Options::default() };
        for (data, is_good) in [
            (r#"<a xml:id="b"><c xml:id="d"/></a>"#, true),
            (r#"<a xml:id="b"><c xml:id="b"/></a>"#, false),
            (r#"<a xml:id="1"/>"#, false),
        ] {
            assert_eq!(read(data.as_bytes(), options).is_ok(), is_good);
            assert!(parse(data.as_bytes()).is_ok());
        }
    }

    #[test]
    fn entities_that_grow() {
        let mut data = String::from("<!DOCTYPE a [<!ENTITY e0 \"0123456789\">");
        for i in 1..12 {
            data += &format!("<!ENTITY e{i} \"{}\">", format!("&e{};", i - 1).repeat(10));
        }
        assert!(parse((data.clone() + "]><a>&e11;</a>").as_bytes()).is_err());
        let nothing = data.replace("0123456789", "");
        assert!(parse((nothing + "]><a>&e11;</a>").as_bytes()).is_err());
        assert!(parse((data + "]><a>&e2;</a>").as_bytes()).is_ok());
        assert!(parse(b"<!DOCTYPE a [<!ENTITY b \"c\">]><a>&b;</a>").is_ok());
    }

    #[test]
    fn namespaces_text_and_references() {
        let doc = br#"<?xml version="1.0"?><!DOCTYPE a [<!ENTITY co "Q&#65;">]>
<a xmlns="u" xmlns:p="v" p:x="1&#10;2
3">t&co;&lt;<!-- c -->u<p:b y='&quot;'/><![CDATA[<&]]></a>"#;
        let a = parse(doc).unwrap();
        assert!(a.is("u", "a"));
        assert_eq!(root(doc).unwrap(), (Some("u".into()), "a".into()));
        assert_eq!(a.attr_ns("v", "x"), Some("1\n2 3"));
        assert_eq!(a.text().as_deref(), Some("tQA<"));
        assert_eq!(a.child("v", "b").unwrap().attr("y"), Some("\""));
        assert_eq!(a.namespace("p"), Some("v"));
        assert!(matches!(a.children.last(), Some(Node::CData(t)) if t == "<&"));
    }

    #[test]
    fn deep_documents() {
        let nested = |depth| parse(format!("{}{}", "<a>".repeat(depth), "</a>".repeat(depth)).as_bytes());
        assert!(nested(5000).is_ok());
        assert!(nested(MAX_DEPTH + 1).err().unwrap().starts_with("elements are nested too deeply"));
    }

    #[test]
    fn mistakes() {
        assert_eq!(parse(b"<a><b></a>").err().unwrap(), "mismatched tag: line 1, column 10");
        assert!(parse(b"<a>&x;</a>").err().unwrap().starts_with("undefined entity"));
        let a = parse_lenient(b"<a>x&nbsp;y<b></a>").unwrap();
        assert_eq!(a.text().as_deref(), Some("xy"));
        assert_eq!(a.elements().count(), 1);
        for bad in ["<a>\u{1}</a>", "<a>&#1;</a>", "<a>]]></a>", "<a x='1' x='2'/>"] {
            assert!(parse(bad.as_bytes()).is_err(), "{bad}");
        }
    }

    #[test]
    fn entities_that_stay() {
        let options = Options { keeps_entities: true, ..Options::default() };
        let read = |text: &[u8]| read(text, options);
        let a = read(b"<!DOCTYPE a [<!ENTITY e SYSTEM 'x'>]><a>1&e;2</a>").unwrap();
        assert!(matches!(&a.root.children[1], Node::Entity(name) if name == "e"));
        let a = read(b"<!DOCTYPE a SYSTEM 'x'><a>1&nbsp;2&amp;<!--c-->3</a>").unwrap();
        assert!(a.has_doctype && !a.has_entities);
        assert_eq!(a.root.full_text(), "1&nbsp;2&3");
        assert_eq!(a.root.text().as_deref(), Some("1"));
        assert!(read(b"<a>1&nbsp;2</a>").is_err());
    }

    #[test]
    fn encodings() {
        let a = parse(b"<?xml version='1.0' encoding = 'GB2312'?><a>\xc4\xe3</a>").unwrap();
        assert_eq!(a.full_text(), "\u{4f60}");
        assert!(parse(b"<?xml version='1.0' encoding='foo'?><a/>").is_err());
    }

    /// The limits are those at which `lxml` 6 stops.
    #[test]
    fn entities_that_stay_are_counted() {
        let options = Options { keeps_entities: true, ..Options::default() };
        let is_read = |text: String| read(text.as_bytes(), options).is_ok();
        let two = |length: usize, uses: usize, before: usize, count: usize| {
            let (a, b) = ("x".repeat(length), "&a;".repeat(count));
            let (space, uses) = (" ".repeat(before), "&b;".repeat(uses));
            is_read(format!("<!DOCTYPE d [<!ENTITY a \"{a}\"><!ENTITY b \"{b}\">]><d>{space}{uses}</d>"))
        };
        for (length, uses, before, least) in [
            (100, 1, 0, 8130),
            (1000, 1, 0, 978),
            (100, 2, 0, 4065),
            (100, 3, 0, 2710),
            (100, 1, 400_000, 8334),
            (3, 1, 0, 38461),
        ] {
            assert!(
                two(length, uses, before, least - 1) && !two(length, uses, before, least),
                "{length} {uses} {before}"
            );
        }
        let chain = |count: usize| {
            let all: String = (1..count).map(|i| format!("<!ENTITY e{} \"&e{i};\">", i - 1)).collect();
            is_read(format!("<!DOCTYPE d [{all}<!ENTITY e{} \"x\">]><d>&e0;</d>", count - 1))
        };
        assert!(chain(19) && !chain(20));
        assert!(!is_read("<!DOCTYPE d [<!ENTITY a \"&b;\"><!ENTITY b \"&a;\">]><d>&a;</d>".into()));
    }
}

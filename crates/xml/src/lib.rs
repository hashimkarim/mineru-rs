//! A small XML reader: a tree of elements with resolved namespaces.

use std::collections::HashMap;
use std::rc::Rc;

/// Errors carry the text that Python's exceptions have.
pub type Result<T> = std::result::Result<T, String>;

pub enum Node {
    Element(Element),
    Text(String),
    CData(String),
    /// A comment or a processing instruction.
    Other,
}

pub struct Element {
    pub ns: Option<Rc<str>>,
    pub name: Rc<str>,
    pub attrs: Vec<Attr>,
    pub children: Vec<Node>,
    /// The namespaces that apply inside the element.
    scope: Rc<Scope>,
}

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
    let start = &data[..data.len().min(200)];
    let declaration = String::from_utf8_lossy(start).to_lowercase();
    let declaration = declaration.split("?>").next().unwrap_or_default();
    let is_latin = declaration.starts_with("<?xml")
        && declaration.contains("encoding")
        && ["iso-8859-1", "latin", "windows-1252"].iter().any(|n| declaration.contains(n));
    if is_latin { Ok(data.iter().map(|b| *b as char).collect()) } else { utf8(data) }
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
    entities: HashMap<String, String>,
    /// Whether to go on after mistakes, as far as possible.
    is_lenient: bool,
}

/// Reads a document. Mistakes are errors.
pub fn parse(data: &[u8]) -> Result<Element> {
    parse_with(data, false)
}

/// Reads a document and repairs what it can.
pub fn parse_lenient(data: &[u8]) -> Result<Element> {
    parse_with(data, true)
}

fn parse_with(data: &[u8], is_lenient: bool) -> Result<Element> {
    let text = decode(data)?;
    let mut parser = Parser { text: &text, at: 0, names: HashMap::new(), entities: HashMap::new(), is_lenient };
    parser.document()
}

/// How many elements may be in each other. What reads the tree calls itself for
/// each of them. Python reads fewer: 256 with lxml, and some hundred where it
/// calls itself.
const MAX_DEPTH: usize = 10_000;

fn is_name_end(c: char) -> bool {
    c.is_ascii_whitespace() || matches!(c, '/' | '>' | '=' | '<' | '"' | '\'' | '&' | '?')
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
            None if self.is_lenient => {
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
                    if !rest[..end].trim_ascii().is_empty() && !self.is_lenient {
                        return self.error(if root.is_some() { "junk after document element" } else { "syntax error" });
                    }
                    self.at += end;
                    continue;
                };
                let text = self.unescape(&rest[..end], false)?;
                self.at += end;
                match open.element.children.last_mut() {
                    Some(Node::Text(last)) => last.push_str(&text),
                    _ if text.is_empty() => {}
                    _ => open.element.children.push(Node::Text(text)),
                }
                continue;
            };
            if markup.starts_with("!--") {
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
                if self.is_lenient && !stack.iter().any(|o| o.qualified == name) {
                    continue;
                }
                while let Some(open) = stack.pop() {
                    let is_match = open.qualified == name;
                    if !is_match && !self.is_lenient {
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
                    if self.is_lenient {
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
        if !stack.is_empty() && !self.is_lenient {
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
                        if !self.is_lenient {
                            return self.error("duplicate attribute");
                        }
                    } else {
                        raw.push((name, value));
                    }
                }
                _ if self.is_lenient && self.at < self.text.len() => {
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
            None if self.is_lenient => Ok((None, self.name(qualified))),
            None => self.error("unbound prefix"),
        }
    }

    /// Reads the document type and the entities it declares.
    fn doctype(&mut self) -> Result<()> {
        let rest = self.rest();
        let end = rest.find('>').unwrap_or(rest.len());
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
                let value = self.unescape(&rest[1..1 + end], false)?;
                self.entities.entry(name.to_string()).or_insert(value);
            }
            declarations = rest;
        }
        self.until(">")?;
        Ok(())
    }

    /// Resolves references and normalises line ends (and, in attributes, all
    /// white space).
    fn unescape(&self, raw: &str, is_attribute: bool) -> Result<String> {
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
                        if self.is_lenient {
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
            return char::from_u32(code.ok()?).map(String::from);
        }
        let known = match name {
            "lt" => "<",
            "gt" => ">",
            "amp" => "&",
            "quot" => "\"",
            "apos" => "'",
            _ => return self.entities.get(name).cloned(),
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
    fn namespaces_text_and_references() {
        let doc = br#"<?xml version="1.0"?><!DOCTYPE a [<!ENTITY co "Q&#65;">]>
<a xmlns="u" xmlns:p="v" p:x="1&#10;2
3">t&co;&lt;<!-- c -->u<p:b y='&quot;'/><![CDATA[<&]]></a>"#;
        let a = parse(doc).unwrap();
        assert!(a.is("u", "a"));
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
    }
}

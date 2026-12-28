//! A tree of elements that can be changed. As in `lxml`, text belongs to the
//! element that it stands in, or to the one that it follows.

use std::sync::Arc;

use crate::{Error, Result};

/// The number of a node.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Id(u32);

#[derive(Clone, Debug)]
pub struct Tag {
    /// The whole name, with its namespace in braces or its prefix.
    pub full: Arc<str>,
    /// The lower-case name without them.
    pub name: Arc<str>,
    /// Attributes, named in the same way.
    pub attrs: Vec<(Arc<str>, String)>,
    /// Attributes that stand there without a value, not even an empty one.
    pub bare: Vec<Arc<str>>,
}

impl Tag {
    pub fn new(full: impl Into<Arc<str>>) -> Self {
        let full = full.into();
        let bare = match full.strip_prefix('{').and_then(|rest| rest.split_once('}')) {
            Some((_, name)) => name,
            None => full.rsplit_once(':').map_or(&*full, |(_, name)| name),
        };
        let folded = pyext::casefold(bare);
        let name = if folded == *full { full.clone() } else { folded.into() };
        Self { full, name, attrs: Vec::new(), bare: Vec::new() }
    }
}

#[derive(Clone, Debug)]
pub enum Kind {
    Element(Tag),
    Comment(String),
    Instruction,
    /// A reference that was not replaced.
    Entity(String),
}

#[derive(Clone, Debug)]
struct Node {
    kind: Kind,
    parent: Option<Id>,
    first: Option<Id>,
    last: Option<Id>,
    previous: Option<Id>,
    next: Option<Id>,
    text: String,
    tail: String,
}

#[derive(Clone, Debug, Default)]
pub struct Tree {
    nodes: Vec<Node>,
}

impl Id {
    pub fn from_number(number: usize) -> Self {
        Self(number as u32)
    }

    pub fn number(self) -> usize {
        self.0 as usize
    }
}

/// Whether XML allows an element or attribute to have this name, in no
/// namespace.
pub fn is_name(name: &str) -> bool {
    pyext::re!(r"\A[^\W\d][\w.\-\u{b7}]*\Z").is_match(name)
}

/// Whether XML allows the text.
pub fn is_text(text: &str) -> bool {
    !text.contains(|c: char| c < ' ' && !matches!(c, '\t' | '\n' | '\r') || matches!(c, '\u{fffe}' | '\u{ffff}'))
}

impl Tree {
    fn at(&self, id: Id) -> &Node {
        &self.nodes[id.0 as usize]
    }

    fn at_mut(&mut self, id: Id) -> &mut Node {
        &mut self.nodes[id.0 as usize]
    }

    pub fn add(&mut self, kind: Kind) -> Id {
        let id = Id(u32::try_from(self.nodes.len()).expect("documents have limits"));
        let (text, tail) = (String::new(), String::new());
        self.nodes.push(Node { kind, parent: None, first: None, last: None, previous: None, next: None, text, tail });
        id
    }

    /// How many nodes there are, in the tree or out of it.
    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// Forgets the newest nodes. None of those left may be next to them.
    pub fn truncate(&mut self, len: usize) {
        self.nodes.truncate(len);
    }

    pub fn element(&mut self, name: &str) -> Id {
        self.add(Kind::Element(Tag::new(name)))
    }

    pub fn kind(&self, id: Id) -> &Kind {
        &self.at(id).kind
    }

    pub fn tag(&self, id: Id) -> Option<&Tag> {
        if let Kind::Element(tag) = self.kind(id) { Some(tag) } else { None }
    }

    pub fn is_element(&self, id: Id) -> bool {
        self.tag(id).is_some()
    }

    /// The lower-case name of an element without its namespace.
    pub fn name(&self, id: Id) -> &str {
        self.tag(id).map_or("", |tag| &tag.name)
    }

    pub fn rename(&mut self, id: Id, name: &str) {
        if let Kind::Element(tag) = &mut self.at_mut(id).kind {
            let (attrs, bare) = (std::mem::take(&mut tag.attrs), std::mem::take(&mut tag.bare));
            *tag = Tag { attrs, bare, ..Tag::new(name) };
        }
    }

    pub fn attr(&self, id: Id, name: &str) -> Option<&str> {
        self.attrs(id).iter().find(|(known, _)| **known == *name).map(|(_, value)| value.as_str())
    }

    pub fn attrs(&self, id: Id) -> &[(Arc<str>, String)] {
        self.tag(id).map_or(&[], |tag| &tag.attrs)
    }

    pub fn set(&mut self, id: Id, name: &str, value: impl Into<String>) {
        let Kind::Element(tag) = &mut self.at_mut(id).kind else { return };
        tag.bare.retain(|known| **known != *name);
        match tag.attrs.iter_mut().find(|(known, _)| **known == *name) {
            Some((_, old)) => *old = value.into(),
            None => tag.attrs.push((name.into(), value.into())),
        }
    }

    /// The text before the first node inside.
    pub fn text(&self, id: Id) -> &str {
        &self.at(id).text
    }

    pub fn set_text(&mut self, id: Id, text: impl Into<String>) {
        self.at_mut(id).text = text.into();
    }

    /// The text after the node.
    pub fn tail(&self, id: Id) -> &str {
        &self.at(id).tail
    }

    pub fn set_tail(&mut self, id: Id, text: impl Into<String>) {
        self.at_mut(id).tail = text.into();
    }

    /// The text of a reference that was not replaced.
    pub fn entity(&self, id: Id) -> String {
        if let Kind::Entity(name) = self.kind(id) { soup::unescape(&format!("&{name};")) } else { String::new() }
    }

    /// Adds text at the end of an element.
    pub fn push_text(&mut self, id: Id, text: &str) {
        match self.at(id).last {
            Some(last) => self.at_mut(last).tail.push_str(text),
            None => self.at_mut(id).text.push_str(text),
        }
    }

    pub fn parent(&self, id: Id) -> Option<Id> {
        self.at(id).parent
    }

    /// Its parent, the parent of that, and so on.
    pub fn ancestors(&self, id: Id) -> impl Iterator<Item = Id> {
        std::iter::successors(self.parent(id), |id| self.parent(*id))
    }

    /// The nodes in an element, elements and others.
    pub fn nodes(&self, id: Id) -> impl Iterator<Item = Id> {
        std::iter::successors(self.at(id).first, |id| self.at(*id).next)
    }

    pub fn children(&self, id: Id) -> impl Iterator<Item = Id> {
        self.nodes(id).filter(|id| self.is_element(*id))
    }

    /// The node and all nodes in it, in the order of the document.
    pub fn all_nodes(&self, root: Id) -> impl Iterator<Item = Id> {
        std::iter::successors(Some(root), move |id| {
            if let Some(first) = self.at(*id).first {
                return Some(first);
            }
            let mut at = *id;
            while at != root {
                if let Some(next) = self.at(at).next {
                    return Some(next);
                }
                at = self.parent(at)?;
            }
            None
        })
    }

    /// The element and all elements in it, in the order of the document.
    pub fn all(&self, root: Id) -> impl Iterator<Item = Id> {
        self.all_nodes(root).filter(|id| self.is_element(*id))
    }

    /// The elements in it, without itself.
    pub fn inner(&self, root: Id) -> impl Iterator<Item = Id> {
        self.all(root).filter(move |id| *id != root)
    }

    pub fn is_inside(&self, id: Id, outer: Id) -> bool {
        self.ancestors(id).any(|parent| parent == outer)
    }

    /// The pieces of text in an element, without comments.
    pub fn texts(&self, root: Id) -> Vec<&str> {
        let mut out = Vec::new();
        self.collect_texts(root, &mut out);
        out
    }

    fn collect_texts<'a>(&'a self, id: Id, out: &mut Vec<&'a str>) {
        match self.kind(id) {
            Kind::Element(_) => out.push(self.text(id)),
            Kind::Entity(name) => out.extend(["&", name, ";"]),
            Kind::Comment(_) | Kind::Instruction => {}
        }
        for child in self.nodes(id) {
            self.collect_texts(child, out);
            out.push(self.tail(child));
        }
    }

    pub fn full_text(&self, id: Id) -> String {
        self.texts(id).concat()
    }

    pub fn append(&mut self, parent: Id, child: Id) {
        self.detach(child);
        let last = self.at_mut(parent).last.replace(child);
        match last {
            Some(last) => self.at_mut(last).next = Some(child),
            None => self.at_mut(parent).first = Some(child),
        }
        let node = self.at_mut(child);
        (node.parent, node.previous) = (Some(parent), last);
    }

    /// Takes a node out, with the text after it.
    pub fn detach(&mut self, id: Id) {
        let node = self.at_mut(id);
        let (parent, previous, next) = (node.parent.take(), node.previous.take(), node.next.take());
        let Some(parent) = parent else { return };
        match previous {
            Some(previous) => self.at_mut(previous).next = next,
            None => self.at_mut(parent).first = next,
        }
        match next {
            Some(next) => self.at_mut(next).previous = previous,
            None => self.at_mut(parent).last = previous,
        }
    }

    /// Takes a node out and leaves the text after it where it was. As in
    /// Python, it is an error if XML does not allow that text.
    pub fn remove(&mut self, id: Id) -> Result<()> {
        let Some(parent) = self.parent(id) else { return Ok(()) };
        let tail = std::mem::take(&mut self.at_mut(id).tail);
        if !tail.is_empty() {
            let text = match self.at(id).previous {
                Some(previous) => &mut self.at_mut(previous).tail,
                None => &mut self.at_mut(parent).text,
            };
            text.push_str(&tail);
            if !is_text(text) {
                return Err(Error::Unusable("the text has control characters".into()));
            }
        }
        self.detach(id);
        Ok(())
    }

    /// Puts a node in the place of another, which keeps its text after it.
    pub fn replace(&mut self, old: Id, new: Id) {
        let node = self.at_mut(old);
        let (parent, previous, next) = (node.parent.take(), node.previous.take(), node.next.take());
        let Some(parent) = parent else { return };
        match previous {
            Some(previous) => self.at_mut(previous).next = Some(new),
            None => self.at_mut(parent).first = Some(new),
        }
        match next {
            Some(next) => self.at_mut(next).previous = Some(new),
            None => self.at_mut(parent).last = Some(new),
        }
        let node = self.at_mut(new);
        (node.parent, node.previous, node.next) = (Some(parent), previous, next);
    }

    /// A copy of a node with all that is in it and the text after it.
    pub fn copy(&mut self, id: Id) -> Id {
        let out = self.add(self.kind(id).clone());
        let (text, tail) = (self.text(id).to_string(), self.tail(id).to_string());
        self.set_text(out, text);
        self.set_tail(out, tail);
        let children: Vec<Id> = self.nodes(id).collect();
        for child in children {
            let child = self.copy(child);
            self.append(out, child);
        }
        out
    }

    /// Reads an XML element into the tree.
    pub fn import(&mut self, element: &xml::Element) -> Id {
        let full = |ns: Option<&str>, name: &str| ns.map_or(name.to_string(), |ns| format!("{{{ns}}}{name}"));
        let id = self.element(&full(element.ns.as_deref(), &element.name));
        for attr in &element.attrs {
            self.set(id, &full(attr.ns.as_deref(), &attr.name), attr.value.as_str());
        }
        for node in &element.children {
            let child = match node {
                xml::Node::Text(text) | xml::Node::CData(text) => {
                    self.push_text(id, text);
                    continue;
                }
                xml::Node::Element(child) => self.import(child),
                xml::Node::Entity(name) => self.add(Kind::Entity(name.clone())),
                xml::Node::Other => self.add(Kind::Instruction),
            };
            self.append(id, child);
        }
        id
    }
}

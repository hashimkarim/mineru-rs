//! A document in which every element knows the one around it.

use crate::{Attr, Element, Node as Part, Rc, Scope};

struct Entry {
    ns: Option<Rc<str>>,
    name: Rc<str>,
    attrs: Vec<Attr>,
    scope: Rc<Scope>,
    parent: u32,
    /// The first element after this one and all in it.
    end: u32,
    /// The text before the first child.
    text: Option<Box<str>>,
    /// Whether a comment, an instruction or an entity is directly inside.
    has_others: bool,
}

/// The elements of a document, in order.
pub struct Tree(Vec<Entry>);

/// An element of a [`Tree`].
#[derive(Clone, Copy)]
pub struct Node<'a> {
    tree: &'a Tree,
    pub id: u32,
}

impl PartialEq for Node<'_> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id && std::ptr::eq(self.tree, other.tree)
    }
}

impl From<Element> for Tree {
    fn from(root: Element) -> Self {
        let mut out = Self(Vec::new());
        out.add(root, u32::MAX);
        out
    }
}

impl Tree {
    fn add(&mut self, element: Element, parent: u32) {
        let id = self.0.len() as u32;
        let text = element.text().map(String::into_boxed_str);
        let has_others = element.children.iter().any(|part| matches!(part, Part::Other | Part::Entity(_)));
        let Element { ns, name, attrs, children, scope } = element;
        self.0.push(Entry { ns, name, attrs, scope, parent, end: 0, text, has_others });
        for part in children {
            if let Part::Element(child) = part {
                self.add(child, id);
            }
        }
        self.0[id as usize].end = self.0.len() as u32;
    }

    pub fn root(&self) -> Node<'_> {
        Node { tree: self, id: 0 }
    }

    pub fn node(&self, id: u32) -> Node<'_> {
        Node { tree: self, id }
    }
}

impl<'a> Node<'a> {
    /// The element by itself, with only the text that each element starts with.
    pub fn element(self) -> Element {
        let Entry { ns, name, attrs, scope, .. } = self.entry();
        let text = self.entry().text.as_ref().map(|text| Part::Text(text.to_string()));
        let children = text.into_iter().chain(self.elements().map(|node| Part::Element(node.element())));
        let (ns, name, attrs, children) = (ns.clone(), name.clone(), attrs.clone(), children.collect());
        Element { ns, name, attrs, children, scope: scope.clone() }
    }

    fn entry(self) -> &'a Entry {
        &self.tree.0[self.id as usize]
    }

    fn at(self, id: u32) -> Self {
        Self { tree: self.tree, id }
    }

    pub fn ns(self) -> &'a str {
        self.entry().ns.as_deref().unwrap_or_default()
    }

    pub fn name(self) -> &'a str {
        &self.entry().name
    }

    pub fn is(self, ns: &str, name: &str) -> bool {
        self.name() == name && self.ns() == ns
    }

    pub fn text(self) -> &'a str {
        self.entry().text.as_deref().unwrap_or_default()
    }

    /// Whether there is any text before the first child.
    pub fn has_text(self) -> bool {
        self.entry().text.is_some()
    }

    pub fn has_others(self) -> bool {
        self.entry().has_others
    }

    pub fn attrs(self) -> &'a [Attr] {
        &self.entry().attrs
    }

    /// The value of an attribute without a namespace.
    pub fn attr(self, name: &str) -> Option<&'a str> {
        self.attrs().iter().find(|a| a.ns.is_none() && &*a.name == name).map(|a| a.value.as_str())
    }

    pub fn attr_ns(self, ns: &str, name: &str) -> Option<&'a str> {
        self.attrs().iter().find(|a| a.ns.as_deref() == Some(ns) && &*a.name == name).map(|a| a.value.as_str())
    }

    /// The namespace a prefix stands for inside the element.
    pub fn namespace(self, prefix: &str) -> Option<&'a str> {
        self.entry().scope.find(Some(prefix)).map(|uri| &**uri)
    }

    pub fn parent(self) -> Option<Self> {
        Some(self.entry().parent).filter(|id| *id != u32::MAX).map(|id| self.at(id))
    }

    pub fn ancestors(self) -> impl Iterator<Item = Self> {
        std::iter::successors(self.parent(), |node| node.parent())
    }

    /// The elements directly inside.
    pub fn elements(self) -> impl Iterator<Item = Self> {
        let end = self.entry().end;
        let mut next = self.id + 1;
        std::iter::from_fn(move || {
            let node = (next < end).then(|| self.at(next))?;
            next = node.entry().end;
            Some(node)
        })
    }

    pub fn all(self, ns: &str, name: &str) -> impl Iterator<Item = Self> {
        self.elements().filter(move |node| node.is(ns, name))
    }

    pub fn child(self, ns: &str, name: &str) -> Option<Self> {
        self.elements().find(|node| node.is(ns, name))
    }

    /// All elements inside, in order.
    pub fn below(self) -> impl Iterator<Item = Self> {
        (self.id + 1..self.entry().end).map(move |id| self.at(id))
    }

    /// The first element of this name anywhere inside.
    pub fn find(self, ns: &str, name: &str) -> Option<Self> {
        self.below().find(|node| node.is(ns, name))
    }

    /// Whether the other is this element or inside it.
    pub fn holds(self, other: Self) -> bool {
        (self.id..self.entry().end).contains(&other.id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn walks() {
        let tree = Tree::from(crate::parse(b"<a><b>x<c/><!-- --></b><d><c n='1'/></d></a>").unwrap());
        let names = |nodes: &mut dyn Iterator<Item = Node>| nodes.map(Node::name).collect::<String>();
        assert_eq!(names(&mut tree.root().below()), "bcdc");
        assert_eq!(names(&mut tree.root().elements()), "bd");
        let last = tree.root().below().last().unwrap();
        assert_eq!(names(&mut last.ancestors()), "da");
        assert_eq!(last.attr("n"), Some("1"));
        let first = tree.root().elements().next().unwrap();
        assert!(first.text() == "x" && first.has_others() && !first.holds(last));
    }
}

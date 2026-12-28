use std::fmt;

/// A node of a [`Soup`]; the document itself is node 0.
pub type Id = usize;

/// The class of a string, which decides whether it counts as text and how it
/// is written.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum StrKind {
    Text,
    Comment,
    CData,
    Doctype,
    Declaration,
    Instruction,
    /// Text inside `rt`, `rp`, `style`, `script` or `template`, which only
    /// counts as text when asked of that tag itself.
    Special(&'static str),
}

/// Attributes such as `class` hold a list; the rest hold a string.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum AttrValue {
    Text(String),
    List(Vec<String>),
}

impl AttrValue {
    /// The value as it is written out.
    pub fn joined(&self) -> String {
        match self {
            AttrValue::Text(s) => s.clone(),
            AttrValue::List(items) => items.join(" "),
        }
    }
}

#[derive(Clone, Debug)]
pub enum NodeKind {
    Tag { name: String, attrs: Vec<(String, AttrValue)>, children: Vec<Id> },
    Str { kind: StrKind, text: String },
}

#[derive(Clone, Debug)]
pub struct Node {
    parent: Option<Id>,
    kind: NodeKind,
}

/// A parsed document.
#[derive(Clone, Debug, Default)]
pub struct Soup {
    nodes: Vec<Node>,
}

const VOID: &[&str] = &[
    "area", "base", "basefont", "bgsound", "br", "col", "command", "embed", "frame", "hr", "image", "img", "input",
    "isindex", "keygen", "link", "menuitem", "meta", "nextid", "param", "source", "spacer", "track", "wbr",
];

pub(crate) fn special(tag: &str) -> Option<&'static str> {
    ["rt", "rp", "style", "script", "template"].into_iter().find(|t| *t == tag)
}

pub(crate) fn is_void(tag: &str) -> bool {
    VOID.contains(&tag)
}

fn is_list(tag: &str, attr: &str) -> bool {
    matches!(attr, "class" | "accesskey" | "dropzone")
        || matches!(
            (tag, attr),
            ("a" | "link", "rel" | "rev")
                | ("td" | "th", "headers")
                | ("form", "accept-charset")
                | ("object", "archive")
                | ("area", "rel")
                | ("icon", "sizes")
                | ("iframe", "sandbox")
                | ("output", "for")
        )
}

/// `EntitySubstitution.substitute_xml`.
fn push_escaped(out: &mut String, s: &str) {
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            c => out.push(c),
        }
    }
}

impl Soup {
    pub(crate) fn empty() -> Soup {
        let kind = NodeKind::Tag { name: "[document]".into(), attrs: Vec::new(), children: Vec::new() };
        Soup { nodes: vec![Node { parent: None, kind }] }
    }

    pub fn new_tag(&mut self, name: &str, attrs: Vec<(String, String)>) -> Id {
        let attrs = attrs
            .into_iter()
            .map(|(k, v)| {
                let value = if is_list(name, &k) {
                    AttrValue::List(pyext::split_ws(&v).map(str::to_owned).collect())
                } else {
                    AttrValue::Text(v)
                };
                (k, value)
            })
            .collect();
        self.nodes.push(Node { parent: None, kind: NodeKind::Tag { name: name.into(), attrs, children: Vec::new() } });
        self.nodes.len() - 1
    }

    pub fn new_string(&mut self, kind: StrKind, text: String) -> Id {
        self.nodes.push(Node { parent: None, kind: NodeKind::Str { kind, text } });
        self.nodes.len() - 1
    }

    /// The tag name, or `None` for a string.
    pub fn name(&self, id: Id) -> Option<&str> {
        match &self.nodes[id].kind {
            NodeKind::Tag { name, .. } => Some(name),
            NodeKind::Str { .. } => None,
        }
    }

    /// The raw text of a string node.
    pub fn string(&self, id: Id) -> Option<&str> {
        match &self.nodes[id].kind {
            NodeKind::Str { text, .. } => Some(text),
            NodeKind::Tag { .. } => None,
        }
    }

    pub fn string_kind(&self, id: Id) -> Option<StrKind> {
        match &self.nodes[id].kind {
            NodeKind::Str { kind, .. } => Some(*kind),
            NodeKind::Tag { .. } => None,
        }
    }

    pub fn children(&self, id: Id) -> &[Id] {
        match &self.nodes[id].kind {
            NodeKind::Tag { children, .. } => children,
            NodeKind::Str { .. } => &[],
        }
    }

    fn children_mut(&mut self, id: Id) -> &mut Vec<Id> {
        match &mut self.nodes[id].kind {
            NodeKind::Tag { children, .. } => children,
            NodeKind::Str { .. } => panic!("a string has no children"),
        }
    }

    pub fn parent(&self, id: Id) -> Option<Id> {
        self.nodes[id].parent
    }

    /// `find_parent(names) is not None`.
    pub fn has_ancestor(&self, id: Id, names: &[&str]) -> bool {
        std::iter::successors(self.parent(id), |p| self.parent(*p))
            .any(|p| self.name(p).is_some_and(|n| names.contains(&n)))
    }

    fn index(&self, id: Id) -> Option<(Id, usize)> {
        let parent = self.parent(id)?;
        let i = self.children(parent).iter().position(|c| *c == id);
        Some((parent, i.expect("a child is listed by its parent")))
    }

    pub fn previous_sibling(&self, id: Id) -> Option<Id> {
        let (parent, i) = self.index(id)?;
        Some(self.children(parent)[i.checked_sub(1)?])
    }

    pub fn next_sibling(&self, id: Id) -> Option<Id> {
        let (parent, i) = self.index(id)?;
        self.children(parent).get(i + 1).copied()
    }

    pub fn attrs(&self, id: Id) -> &[(String, AttrValue)] {
        match &self.nodes[id].kind {
            NodeKind::Tag { attrs, .. } => attrs,
            NodeKind::Str { .. } => &[],
        }
    }

    pub fn attr(&self, id: Id, name: &str) -> Option<&AttrValue> {
        self.attrs(id).iter().find(|(k, _)| k == name).map(|(_, v)| v)
    }

    /// The value of an attribute that is not a list.
    pub fn attr_str(&self, id: Id, name: &str) -> Option<&str> {
        match self.attr(id, name)? {
            AttrValue::Text(s) => Some(s),
            AttrValue::List(_) => None,
        }
    }

    pub fn set_attr(&mut self, id: Id, name: &str, value: &str) {
        let NodeKind::Tag { attrs, .. } = &mut self.nodes[id].kind else { panic!("a string has no attributes") };
        let value = AttrValue::Text(value.into());
        match attrs.iter_mut().find(|(k, _)| k == name) {
            Some((_, v)) => *v = value,
            None => attrs.push((name.into(), value)),
        }
    }

    pub fn remove_attr(&mut self, id: Id, name: &str) {
        if let NodeKind::Tag { attrs, .. } = &mut self.nodes[id].kind {
            attrs.retain(|(k, _)| k != name);
        }
    }

    /// Gives a tag these attributes and no others.
    pub fn set_attrs(&mut self, id: Id, new: Vec<(String, String)>) {
        if let NodeKind::Tag { attrs, .. } = &mut self.nodes[id].kind {
            *attrs = new.into_iter().map(|(name, value)| (name, AttrValue::Text(value))).collect();
        }
    }

    pub fn rename(&mut self, id: Id, new: &str) {
        if let NodeKind::Tag { name, .. } = &mut self.nodes[id].kind {
            *name = new.into();
        }
    }

    pub fn append(&mut self, parent: Id, child: Id) {
        self.insert(parent, usize::MAX, child);
    }

    /// Moves `child` to position `at` of `parent`, counted without `child`.
    pub fn insert(&mut self, parent: Id, at: usize, child: Id) {
        self.extract(child);
        self.nodes[child].parent = Some(parent);
        let children = self.children_mut(parent);
        children.insert(at.min(children.len()), child);
    }

    pub fn insert_before(&mut self, next: Id, new: Id) {
        self.extract(new);
        let Some((parent, at)) = self.index(next) else { return };
        self.insert(parent, at, new);
    }

    /// Takes over the nodes of `other` without giving them a place yet. Their
    /// new ids are the old ones plus the returned number.
    pub fn absorb(&mut self, other: Soup) -> usize {
        let offset = self.nodes.len();
        self.nodes.extend(other.nodes.into_iter().map(|mut node| {
            node.parent = node.parent.map(|p| p + offset);
            if let NodeKind::Tag { children, .. } = &mut node.kind {
                children.iter_mut().for_each(|c| *c += offset);
            }
            node
        }));
        offset
    }

    /// Puts all of another tree in the place of a node.
    pub fn replace_with_all(&mut self, id: Id, other: Soup) {
        let tops: Vec<Id> = other.children(0).to_vec();
        let offset = self.absorb(other);
        for top in tops {
            self.insert_before(id, top + offset);
        }
        self.extract(id);
    }

    pub fn extract(&mut self, id: Id) {
        if let Some((parent, i)) = self.index(id) {
            self.children_mut(parent).remove(i);
            self.nodes[id].parent = None;
        }
    }

    /// A copy of a node and everything below it, without a place yet.
    pub fn copy(&mut self, id: Id) -> Id {
        let mut node = self.nodes[id].clone();
        node.parent = None;
        self.nodes.push(node);
        let new = self.nodes.len() - 1;
        let children: Vec<Id> = self.children(new).to_vec().into_iter().map(|child| self.copy(child)).collect();
        for child in &children {
            self.nodes[*child].parent = Some(new);
        }
        if let NodeKind::Tag { children: own, .. } = &mut self.nodes[new].kind {
            *own = children;
        }
        new
    }

    /// Replaces a tag with its children.
    pub fn unwrap(&mut self, id: Id) {
        let Some((parent, i)) = self.index(id) else { return };
        self.extract(id);
        for child in self.children(id).to_vec().into_iter().rev() {
            self.insert(parent, i, child);
        }
    }

    pub fn replace_with(&mut self, id: Id, new: Id) {
        let Some((parent, i)) = self.index(id) else { return };
        self.extract(id);
        self.insert(parent, i, new);
    }

    /// Everything below `id`, in document order.
    pub fn descendants(&self, id: Id) -> impl Iterator<Item = Id> + '_ {
        let mut stack: Vec<Id> = self.children(id).iter().rev().copied().collect();
        std::iter::from_fn(move || {
            let next = stack.pop()?;
            stack.extend(self.children(next).iter().rev());
            Some(next)
        })
    }

    /// `find_all(names)`; no names means every tag.
    pub fn find_all(&self, id: Id, names: &[&str]) -> Vec<Id> {
        self.descendants(id).filter(|d| self.name(*d).is_some_and(|n| names.is_empty() || names.contains(&n))).collect()
    }

    pub fn find(&self, id: Id, name: &str) -> Option<Id> {
        self.descendants(id).find(|d| self.name(*d) == Some(name))
    }

    /// The strings that `get_text` joins.
    fn strings(&self, id: Id) -> impl Iterator<Item = &str> {
        let own = self.name(id).and_then(special);
        self.descendants(id).filter_map(move |d| match &self.nodes[d].kind {
            NodeKind::Str { kind, text } => match (own, kind) {
                (None, StrKind::Text | StrKind::CData) => Some(text.as_str()),
                (Some(own), StrKind::Special(k)) if own == *k => Some(text.as_str()),
                _ => None,
            },
            NodeKind::Tag { .. } => None,
        })
    }

    /// `get_text(separator, strip=strip)`.
    pub fn text(&self, id: Id, separator: &str, strip: bool) -> String {
        let parts = self.strings(id).map(|s| if strip { pyext::strip(s) } else { s });
        parts.filter(|s| !(strip && s.is_empty())).collect::<Vec<_>>().join(separator)
    }

    /// `str(tag)`.
    pub fn html(&self, id: Id) -> String {
        let mut out = String::new();
        self.write(id, &mut out);
        out
    }

    fn write(&self, id: Id, out: &mut String) {
        // An explicit stack, because broken markup can nest thousands deep.
        enum Step {
            Open(Id),
            Close(Id),
        }
        let mut stack = vec![Step::Open(id)];
        while let Some(step) = stack.pop() {
            match step {
                Step::Close(id) => {
                    out.push_str("</");
                    out.push_str(self.name(id).unwrap());
                    out.push('>');
                }
                Step::Open(id) => match &self.nodes[id].kind {
                    NodeKind::Str { kind, text } => self.write_string(id, *kind, text, out),
                    NodeKind::Tag { name, attrs, children } => {
                        if id != 0 {
                            write_open(name, attrs, out);
                            if children.is_empty() && is_void(name) {
                                out.push_str("/>");
                                continue;
                            }
                            out.push('>');
                            stack.push(Step::Close(id));
                        }
                        stack.extend(children.iter().rev().map(|c| Step::Open(*c)));
                    }
                },
            }
        }
    }

    fn write_string(&self, id: Id, kind: StrKind, text: &str, out: &mut String) {
        let (prefix, suffix) = match kind {
            StrKind::Text | StrKind::Special(_) => {
                let raw = self.parent(id).and_then(|p| self.name(p)).is_some_and(|n| n == "script" || n == "style");
                return if raw { out.push_str(text) } else { push_escaped(out, text) };
            }
            StrKind::Comment => ("<!--", "-->"),
            StrKind::CData => ("<![CDATA[", "]]>"),
            StrKind::Doctype => ("<!DOCTYPE ", ">\n"),
            StrKind::Declaration => ("<?", "?>"),
            StrKind::Instruction => ("<?", ">"),
        };
        out.push_str(prefix);
        out.push_str(text);
        out.push_str(suffix);
    }
}

fn write_open(name: &str, attrs: &[(String, AttrValue)], out: &mut String) {
    out.push('<');
    out.push_str(name);
    let mut sorted: Vec<_> = attrs.iter().collect();
    sorted.sort_by(|a, b| a.0.cmp(&b.0));
    for (key, value) in sorted {
        let value = value.joined();
        // The charset of a <meta> tag always becomes that of the output.
        let mut text = String::new();
        push_escaped(&mut text, if name == "meta" && key == "charset" { "utf-8" } else { &value });
        let quote = match (text.contains('"'), text.contains('\'')) {
            (true, true) => {
                text = text.replace('"', "&quot;");
                '"'
            }
            (true, false) => '\'',
            _ => '"',
        };
        out.push(' ');
        out.push_str(key);
        out.push('=');
        out.push(quote);
        out.push_str(&text);
        out.push(quote);
    }
}

impl fmt::Display for Soup {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.html(0))
    }
}

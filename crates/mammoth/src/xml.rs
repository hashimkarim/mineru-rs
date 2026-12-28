//! Word's XML with short, fixed prefixes.

use std::collections::HashMap;
use std::rc::Rc;

use crate::Result;
use ::xml;

const NAMESPACES: &[(&str, &str)] = &[
    ("w", "http://schemas.openxmlformats.org/wordprocessingml/2006/main"),
    ("r", "http://schemas.openxmlformats.org/officeDocument/2006/relationships"),
    ("wp", "http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing"),
    ("a", "http://schemas.openxmlformats.org/drawingml/2006/main"),
    ("pic", "http://schemas.openxmlformats.org/drawingml/2006/picture"),
    ("w", "http://purl.oclc.org/ooxml/wordprocessingml/main"),
    ("r", "http://purl.oclc.org/ooxml/officeDocument/relationships"),
    ("wp", "http://purl.oclc.org/ooxml/drawingml/wordprocessingDrawing"),
    ("a", "http://purl.oclc.org/ooxml/drawingml/main"),
    ("pic", "http://purl.oclc.org/ooxml/drawingml/picture"),
    ("content-types", "http://schemas.openxmlformats.org/package/2006/content-types"),
    ("relationships", "http://schemas.openxmlformats.org/package/2006/relationships"),
    ("mc", "http://schemas.openxmlformats.org/markup-compatibility/2006"),
    ("v", "urn:schemas-microsoft-com:vml"),
    ("office-word", "urn:schemas-microsoft-com:office:word"),
    ("wordml", "http://schemas.microsoft.com/office/word/2010/wordml"),
];

pub enum Node {
    Element(Rc<Element>),
    Text(String),
}

pub struct Element {
    pub name: String,
    attrs: HashMap<String, String>,
    pub children: Vec<Rc<Node>>,
}

/// An element, or none, whose parts are then missing as well.
#[derive(Clone, Copy)]
pub struct Maybe<'a>(pub Option<&'a Element>);

impl<'a> Maybe<'a> {
    pub fn child(self, name: &str) -> Maybe<'a> {
        Maybe(self.0.and_then(|e| e.find(name)))
    }

    pub fn attr(self, name: &str) -> Option<&'a str> {
        self.0.and_then(|e| e.attr(name))
    }

    pub fn children(self) -> &'a [Rc<Node>] {
        self.0.map_or(&[], |e| &e.children)
    }
}

impl Element {
    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.get(name).map(String::as_str)
    }

    /// An attribute that has to be there.
    pub fn required(&self, name: &str) -> Result<&str> {
        self.attr(name).ok_or_else(|| pyext::str_repr(name))
    }

    pub fn elements(&self) -> impl Iterator<Item = &Rc<Element>> {
        self.children.iter().filter_map(|n| if let Node::Element(e) = &**n { Some(e) } else { None })
    }

    pub fn find_all<'a>(&'a self, name: &'a str) -> impl Iterator<Item = &'a Rc<Element>> {
        self.elements().filter(move |e| e.name == name)
    }

    pub fn find(&self, name: &str) -> Option<&Element> {
        self.elements().find(|e| e.name == name).map(|e| &**e)
    }

    pub fn child(&self, name: &str) -> Maybe<'_> {
        Maybe(self.find(name))
    }

    pub fn inner_text(&self) -> String {
        let text = |n: &Rc<Node>| match &**n {
            Node::Text(t) => t.clone(),
            Node::Element(e) => e.inner_text(),
        };
        self.children.iter().map(text).collect()
    }
}

/// Takes over a part. Of alternative contents only the fallback is kept.
pub fn from(root: xml::Element) -> Result<Rc<Element>> {
    let short = NAMESPACES.iter().map(|(prefix, uri)| (*uri, *prefix)).collect();
    let mut out = Vec::new();
    convert(root, &short, true, &mut out);
    match out.into_iter().next().as_deref() {
        Some(Node::Element(e)) => Ok(e.clone()),
        _ => Err("list index out of range".to_string()),
    }
}

fn qualified(ns: Option<&str>, name: &str, short: &HashMap<&str, &str>) -> String {
    match ns {
        None => name.to_string(),
        Some(ns) => match short.get(ns) {
            Some(prefix) => format!("{prefix}:{name}"),
            None => format!("{{{ns}}}{name}"),
        },
    }
}

/// `is_collapsing` ends inside alternative contents: what is there stays as
/// it is, and further alternatives are up to the reader of the body.
fn convert(element: xml::Element, short: &HashMap<&str, &str>, is_collapsing: bool, out: &mut Vec<Rc<Node>>) {
    let name = qualified(element.ns.as_deref(), &element.name, short);
    let is_alternative = is_collapsing && name == "mc:AlternateContent";
    let attrs = element.attrs.into_iter().map(|a| (qualified(a.ns.as_deref(), &a.name, short), a.value)).collect();
    let mut children = Vec::new();
    for child in element.children {
        match child {
            xml::Node::Element(e) => convert(e, short, is_collapsing && !is_alternative, &mut children),
            xml::Node::Text(t) => children.push(Rc::new(Node::Text(t))),
            _ => {}
        }
    }
    let element = Element { name, attrs, children };
    if is_alternative {
        out.extend(element.child("mc:Fallback").children().iter().cloned());
    } else {
        out.push(Rc::new(Node::Element(Rc::new(element))));
    }
}

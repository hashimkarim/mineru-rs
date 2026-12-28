//! Elements of XML that are being written.

use std::fmt::Write;

pub enum Node {
    Element(Element),
    Text(String),
}

#[derive(Default)]
pub struct Element {
    /// With its prefix.
    pub name: String,
    attributes: Vec<(String, String)>,
    pub nodes: Vec<Node>,
}

impl Element {
    pub fn new(name: &str) -> Self {
        Self { name: name.into(), ..Self::default() }
    }

    pub fn with_class(name: &str, class: &str) -> Self {
        Self::new(name).set("class", class)
    }

    pub fn set(mut self, name: &str, value: impl Into<String>) -> Self {
        self.put(name, value);
        self
    }

    pub fn put(&mut self, name: &str, value: impl Into<String>) {
        self.attributes.push((name.into(), value.into()));
    }

    /// Adds an attribute after the first one.
    pub fn put_second(&mut self, name: &str, value: impl Into<String>) {
        self.attributes.insert(1, (name.into(), value.into()));
    }

    /// With an element in it.
    pub fn with(mut self, child: Element) -> Self {
        self.push(child);
        self
    }

    /// With exactly this text, which may be empty.
    pub fn with_text(mut self, text: impl Into<String>) -> Self {
        self.nodes = vec![Node::Text(text.into())];
        self
    }

    pub fn push(&mut self, child: Element) {
        self.nodes.push(Node::Element(child));
    }

    pub fn push_text(&mut self, text: &str) {
        match self.nodes.last_mut() {
            _ if text.is_empty() => {}
            Some(Node::Text(before)) => before.push_str(text),
            _ => self.nodes.push(Node::Text(text.into())),
        }
    }

    /// Adds text with elements for the ends of its lines.
    pub fn push_lines(&mut self, text: &str) {
        for (number, line) in text.split('\n').enumerate() {
            if number > 0 {
                self.push(Element::new("br"));
            }
            self.push_text(line);
        }
    }

    pub fn has_elements(&self) -> bool {
        self.nodes.iter().any(|node| matches!(node, Node::Element(_)))
    }

    /// Whether there is anything to see in it.
    pub fn is_visible(&self) -> bool {
        self.nodes.iter().any(|node| match node {
            Node::Element(_) => true,
            Node::Text(text) => !pyext::strip(text).is_empty(),
        })
    }

    /// The whole document. With `is_spaced`, elements without text stand in
    /// lines of their own.
    pub fn document(&self, doctype: &str, is_spaced: bool) -> String {
        let mut out = format!("<?xml version='1.0' encoding='utf-8'?>\n{doctype}");
        self.write(&mut out, is_spaced.then_some(0));
        if is_spaced {
            out.push('\n');
        }
        out
    }

    fn write(&self, out: &mut String, depth: Option<usize>) {
        let _ = write!(out, "<{}", self.name);
        for (name, value) in &self.attributes {
            let _ = write!(out, " {name}=\"{}\"", crate::docx::escape(value));
        }
        if self.nodes.is_empty() {
            out.push_str("/>");
            return;
        }
        out.push('>');
        let inner = depth.filter(|_| self.has_elements()).map(|depth| depth + 1);
        for node in &self.nodes {
            if let Some(inner) = inner {
                let _ = write!(out, "\n{}", "  ".repeat(inner));
            }
            match node {
                Node::Element(element) => element.write(out, inner),
                Node::Text(text) => *out += &crate::docx::escape_text(text).replace('\r', "&#13;"),
            }
        }
        if let Some(inner) = inner {
            let _ = write!(out, "\n{}", "  ".repeat(inner - 1));
        }
        let _ = write!(out, "</{}>", self.name);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaced() {
        let mut item = Element::new("p").set("title", "\"\n");
        item.push_lines("a\nb<");
        let list = Element::new("li").with(Element::new("a").with_text("")).with(Element::new("b"));
        assert_eq!(list.document("", true).split_once('\n').unwrap().1, "<li>\n  <a></a>\n  <b/>\n</li>\n");
        assert!(item.document("", false).ends_with("<p title=\"&quot;&#10;\">a<br/>b&lt;</p>"));
    }
}

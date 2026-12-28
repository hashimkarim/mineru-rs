//! The HTML that a document becomes: a tree in which neighbouring elements
//! can merge.

use std::collections::BTreeMap;

#[derive(Clone, PartialEq, Debug, Default)]
pub struct Tag {
    /// The first name is the one to write; the others can be merged with.
    pub names: Vec<String>,
    pub attrs: BTreeMap<String, String>,
    pub is_collapsible: bool,
    pub separator: Option<String>,
}

#[derive(Clone, PartialEq, Debug)]
pub enum Html {
    Text(String),
    Element(Tag, Vec<Html>),
    /// Keeps the element it is in, even if there is nothing else in it.
    ForceWrite,
}

pub fn element(name: &str, attrs: &[(&str, String)], children: Vec<Html>) -> Html {
    let attrs = attrs.iter().map(|(k, v)| (k.to_string(), v.clone())).collect();
    Html::Element(Tag { names: vec![name.to_string()], attrs, ..Tag::default() }, children)
}

pub fn collapsible(name: &str, attrs: &[(&str, String)], children: Vec<Html>) -> Html {
    let mut out = element(name, attrs, children);
    if let Html::Element(tag, _) = &mut out {
        tag.is_collapsible = true;
    }
    out
}

fn is_void(tag: &Tag, children: &[Html]) -> bool {
    children.is_empty() && ["br", "hr", "img", "input"].contains(&tag.names[0].as_str())
}

pub fn strip_empty(nodes: Vec<Html>) -> Vec<Html> {
    nodes
        .into_iter()
        .filter_map(|node| match node {
            Html::Text(text) if text.is_empty() => None,
            Html::Element(tag, children) => {
                let children = strip_empty(children);
                let is_kept = !children.is_empty() || is_void(&tag, &children);
                is_kept.then_some(Html::Element(tag, children))
            }
            other => Some(other),
        })
        .collect()
}

pub fn collapse(nodes: Vec<Html>) -> Vec<Html> {
    let mut out = Vec::new();
    for node in nodes {
        add(&mut out, node);
    }
    out
}

fn add(out: &mut Vec<Html>, node: Html) {
    let node = match node {
        Html::Element(tag, children) => Html::Element(tag, collapse(children)),
        other => other,
    };
    match (out.last_mut(), node) {
        (Some(Html::Element(last, into)), Html::Element(tag, children))
            if tag.is_collapsible && tag.names.contains(&last.names[0]) && last.attrs == tag.attrs =>
        {
            if let Some(separator) = tag.separator.filter(|s| !s.is_empty()) {
                into.push(Html::Text(separator));
            }
            for child in children {
                add(into, child);
            }
        }
        (_, node) => out.push(node),
    }
}

fn escape(text: &str, out: &mut String) {
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            c => out.push(c),
        }
    }
}

pub fn write(nodes: &[Html], out: &mut String) {
    for node in nodes {
        match node {
            Html::Text(text) => escape(text, out),
            Html::ForceWrite => {}
            Html::Element(tag, children) => {
                out.push('<');
                out.push_str(&tag.names[0]);
                for (key, value) in &tag.attrs {
                    out.push(' ');
                    out.push_str(key);
                    out.push_str("=\"");
                    escape(value, out);
                    out.push('"');
                }
                if is_void(tag, children) {
                    out.push_str(" />");
                    continue;
                }
                out.push('>');
                write(children, out);
                out.push_str("</");
                out.push_str(&tag.names[0]);
                out.push('>');
            }
        }
    }
}

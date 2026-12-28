//! Word files as blocks: the port of `analyzers/native/office/docx`.

mod index;
mod lists;
mod pictures;
mod styles;
mod tables;
mod text;
mod walk;

use std::collections::{HashMap, HashSet};

use pack::Zip;
use pack::path;
use xml::tree::Tree;
use xml::{Element, Node};

use crate::package::{Package, Parts, Relations, Rules, Target};
use crate::{Error, Pages, Result};
use styles::Styles;

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const V: &str = "urn:schemas-microsoft-com:vml";
const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";

macro_rules! kind {
    ($name:literal) => {
        concat!("application/vnd.openxmlformats-officedocument.wordprocessingml.", $name, "+xml")
    };
}

const MAIN: &str = kind!("document.main");
/// The parts that are read as XML when the file is opened.
const READ: &[&str] = &[
    "application/vnd.openxmlformats-package.core-properties+xml",
    kind!("comments"),
    MAIN,
    kind!("footer"),
    kind!("header"),
    kind!("numbering"),
    kind!("settings"),
    kind!("styles"),
];

static RULES: Rules = Rules {
    strict: &[("http://purl.oclc.org/ooxml/wordprocessingml/main", W)],
    types: &[
        ("officeDocument", MAIN),
        ("styles", kind!("styles")),
        ("numbering", kind!("numbering")),
        ("footnotes", kind!("footnotes")),
        ("endnotes", kind!("endnotes")),
        ("comments", kind!("comments")),
        ("settings", kind!("settings")),
        ("webSettings", kind!("webSettings")),
        ("fontTable", kind!("fontTable")),
        ("theme", "application/vnd.openxmlformats-officedocument.theme+xml"),
    ],
    repair: without_ruby,
    is_optional,
};

fn is_optional(name: &str, known: Option<&HashSet<String>>) -> bool {
    name.starts_with("word/media/")
        || name.replace('\\', "/").starts_with("word/embeddings/")
        || known.is_some_and(|known| !known.contains(name))
}

fn wrong<T>(what: impl Into<String>) -> Result<T> {
    Err(Error::Unusable(what.into()))
}

fn int(text: &str) -> Option<i64> {
    pyext::strip(text).parse().ok()
}

/// Puts text with its pronunciation above it (`w:ruby`) in place as normal
/// text.
fn without_ruby(root: Element) -> Element {
    if root.has_descendant(W, "ruby") { unwrap_ruby(root) } else { root }
}

fn unwrap_ruby(mut element: Element) -> Element {
    let mut children = Vec::with_capacity(element.children.len());
    for child in std::mem::take(&mut element.children) {
        match child {
            Node::Element(run) if run.is(W, "r") && run.child(W, "ruby").is_some() => split_run(run, &mut children),
            Node::Element(child) => children.push(Node::Element(unwrap_ruby(child))),
            other => children.push(other),
        }
    }
    element.children = children;
    element
}

fn split_run(mut run: Element, out: &mut Vec<Node>) {
    let mut parts = std::mem::take(&mut run.children);
    let is_look = |node: &Node| matches!(node, Node::Element(e) if e.is(W, "rPr"));
    let look = parts.iter().position(is_look).map(|at| parts.remove(at));
    let mut current: Vec<Node> = Vec::new();
    let close = |current: &mut Vec<Node>, out: &mut Vec<Node>| {
        if current.iter().any(|node| matches!(node, Node::Element(_) | Node::Other)) {
            let look = if let Some(Node::Element(look)) = &look { Some(Node::Element(look.copy())) } else { None };
            out.push(Node::Element(run.with(look.into_iter().chain(current.drain(..)).collect())));
        }
        current.clear();
    };
    for part in parts {
        match part {
            Node::Element(ruby) if ruby.is(W, "ruby") => {
                close(&mut current, out);
                let bases = ruby.children.into_iter().filter_map(|node| match node {
                    Node::Element(base) if base.is(W, "rubyBase") => Some(base.children),
                    _ => None,
                });
                // Runs in it may have such text themselves.
                let inner = run.with(bases.flatten().collect());
                out.extend(unwrap_ruby(inner).children.into_iter().filter(|node| !matches!(node, Node::Text(_))));
            }
            other => current.push(other),
        }
    }
    close(&mut current, out);
}

/// What is read of a file before its text.
struct File<'a> {
    package: &'a Package<'a>,
    parts: Parts,
    trees: HashMap<String, Tree>,
    styles: Styles,
    /// The part with the definitions of lists.
    numbering: Option<String>,
    has_even_pages: bool,
}

impl<'a> File<'a> {
    fn open(package: &'a Package<'a>) -> Result<Self> {
        let parts = Parts::read(package)?;
        let main = parts.get(&parts.main).filter(|part| part.kind == MAIN);
        let Some(main) = main else { return wrong("the main part is no document of Word") };
        let mut trees = HashMap::new();
        for (name, part) in parts.iter().filter(|(_, part)| READ.contains(&part.kind.as_str())) {
            let root = package.xml(&name[1..])?;
            if [MAIN, kind!("header"), kind!("footer"), kind!("numbering")].contains(&part.kind.as_str()) {
                trees.insert(name.to_string(), Tree::from(root));
            }
        }
        let own = |kind| main.relations.only(kind)?.map(|name| package.xml(&name[1..])).transpose();
        let styles = Styles::new(own("styles")?)?;
        let has_even_pages = match own("settings")? {
            Some(settings) => styles::Flag::read(Tree::from(settings).root(), "evenAndOddHeaders").get()? == Some(true),
            None => false,
        };
        let numbering = parts.iter().map(|(name, _)| name).find(|name| name.contains("numbering"));
        let numbering = numbering.filter(|name| trees.contains_key(*name)).map(str::to_string);
        Ok(Self { package, parts, trees, styles, numbering, has_even_pages })
    }

    fn relations(&self, part: &str) -> Option<&Relations> {
        self.parts.get(part).map(|part| &part.relations)
    }

    /// What a relation of a part says that it leads to.
    fn address(&self, part: &str, id: &str) -> Option<String> {
        Some(match &self.relations(part)?.get(id)?.target {
            Target::External(address) => address.clone().unwrap_or_else(|| "None".into()),
            Target::Part(name) => {
                let folder = path::folder(part);
                if folder == "/" { name[1..].to_string() } else { relative(name, folder) }
            }
        })
    }
}

/// `posixpath.relpath` for whole paths.
fn relative(name: &str, folder: &str) -> String {
    let parts = |path: &'_ str| path.split('/').filter(|part| !part.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let (name, folder) = (parts(name), parts(folder));
    let common = name.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let up = folder[common..].iter().map(|_| "..".to_string());
    let out: Vec<String> = up.chain(name[common..].iter().cloned()).collect();
    if out.is_empty() { ".".into() } else { out.join("/") }
}

/// The blocks of each section.
pub fn convert(data: &[u8]) -> Result<Pages> {
    let zip = Zip::open(data)?;
    let package = Package::open(&zip, &RULES)?;
    let file = File::open(&package)?;
    walk::convert(&file)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ruby_becomes_text() {
        let root = xml::parse(
            format!(
                "<w:p xmlns:w='{W}'><w:r><w:rPr><w:b/></w:rPr><w:t>a</w:t><w:ruby><w:rt><w:r><w:t>x</w:t></w:r></w:rt>\
                 <w:rubyBase><w:r><w:t>b</w:t></w:r></w:rubyBase></w:ruby><w:t>c</w:t></w:r></w:p>"
            )
            .as_bytes(),
        );
        let root = without_ruby(root.unwrap());
        assert_eq!((root.elements().count(), root.full_text().as_str()), (3, "abc"));
        assert!(root.elements().last().unwrap().child(W, "rPr").is_some());
    }

    #[test]
    fn relative_paths() {
        assert_eq!(relative("/word/media/a.png", "/word"), "media/a.png");
        assert_eq!(relative("/docs/a.xml", "/word"), "../docs/a.xml");
    }
}

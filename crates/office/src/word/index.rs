//! Tables of contents and the places they lead to: the port of the second half
//! of `fields.py`.

use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Content, Kind};
use blocks::span::Span;
use xml::tree::Node;

use super::W;
use super::lists::Open;
use super::text::field_target;
use crate::Pages;

/// Places that Word makes for headings start with this.
const HEADING: &str = "_Toc";

/// The instructions of the fields in an element, the pieces of each joined.
fn instructions(node: Node) -> Vec<String> {
    let mut out = Vec::new();
    // The instruction of each open field, or `None` once its result began.
    let mut open: Vec<Option<String>> = Vec::new();
    let close = |field: Option<String>, out: &mut Vec<String>| {
        out.extend(field.map(|text| pyext::strip(&text).to_string()).filter(|text| !text.is_empty()));
    };
    for node in std::iter::once(node).chain(node.below()) {
        if node.is(W, "fldChar") {
            match node.attr_ns(W, "fldCharType") {
                Some("begin") => open.push(Some(String::new())),
                Some("separate") => close(open.last_mut().and_then(Option::take), &mut out),
                Some("end") => close(open.pop().flatten(), &mut out),
                _ => {}
            }
        } else if node.is(W, "instrText") {
            match open.last_mut() {
                Some(Some(text)) => *text += node.text(),
                _ => close(Some(node.text().to_string()), &mut out),
            }
        }
    }
    for field in open {
        close(field, &mut out);
    }
    out
}

/// The names of the places in an element that links lead to.
fn targets(node: Node) -> (Vec<String>, Vec<String>) {
    let links = node.below().filter(|node| node.is(W, "hyperlink"));
    let places = links.map(|link| pyext::strip(link.attr_ns(W, "anchor").unwrap_or_default()).to_string());
    let fields = instructions(node).into_iter().filter_map(|text| {
        let (target, _) = field_target(&text).filter(|(_, is_place)| *is_place)?;
        Some(target.strip_prefix('#').unwrap_or(&target).to_string())
    });
    let is_named = |name: &String| !name.is_empty();
    (places.filter(is_named).collect(), fields.filter(is_named).collect())
}

/// The names of the places in a paragraph.
fn names(paragraph: Node<'_>) -> Vec<&str> {
    let marks = paragraph.below().filter(|node| node.is(W, "bookmarkStart"));
    let names = marks.map(|mark| pyext::strip(mark.attr_ns(W, "name").unwrap_or_default()));
    names.filter(|name| !name.is_empty() && !name.starts_with("_GoBack")).collect()
}

/// The places that tables of contents lead to.
pub struct Anchors {
    used: HashSet<String>,
    /// The one name for each place that has several.
    main: HashMap<String, String>,
}

impl Anchors {
    pub fn read(body: Node) -> Self {
        let mut used: HashSet<String> = HashSet::new();
        let paragraphs = || body.below().filter(|node| node.is(W, "p"));
        used.extend(targets(body).0);
        used.extend(paragraphs().flat_map(|node| targets(node).1));
        used.retain(|name| name.starts_with(HEADING));
        let mut main = HashMap::new();
        for paragraph in paragraphs() {
            let names: Vec<&str> = names(paragraph).into_iter().filter(|name| name.starts_with(HEADING)).collect();
            let Some(best) = names.iter().find(|name| used.contains(**name)).or(names.first()) else { continue };
            for name in &names {
                main.entry((*name).to_string()).or_insert_with(|| (*best).to_string());
            }
        }
        Self { used, main }
    }

    fn main(&self, name: &str) -> String {
        self.main.get(name).map_or(name, String::as_str).to_string()
    }

    /// The name of a paragraph.
    pub fn of(&self, paragraph: Node) -> Option<String> {
        let names = names(paragraph);
        let mut headings = names.iter().filter(|name| name.starts_with(HEADING));
        let first = headings.clone().next();
        match headings.find(|name| self.used.contains(**name)).or(first) {
            Some(name) => Some(self.main(name)),
            None => names.first().map(|name| (*name).to_string()),
        }
    }

    /// Where an entry of a table of contents leads to.
    pub fn target(&mut self, paragraph: Node) -> Option<String> {
        let (links, fields) = targets(paragraph);
        let names = if links.is_empty() { fields } else { links };
        let found = match names.iter().find(|name| name.starts_with(HEADING)) {
            Some(name) => self.main(name),
            None => names.into_iter().next()?,
        };
        if found.starts_with(HEADING) {
            self.used.insert(found.clone());
        }
        Some(found)
    }
}

/// Whether most entries are figures or tables: such a list has one level.
pub fn is_flat<'a>(entries: impl Iterator<Item = &'a str>) -> bool {
    let (mut all, mut named) = (0, 0);
    for text in entries.map(pyext::strip).filter(|text| !text.is_empty()) {
        all += 1;
        let is_named =
            pyext::re!(r"^[图表][\d\s.]").is_match(text) || pyext::re!(r"(?i)^(Figure|Table)\s+\d").is_match(text);
        named += usize::from(is_named);
    }
    all > 0 && named * 2 > all
}

/// The level of an entry, less if its number has fewer parts.
pub fn level_by_number(level: i64, text: &str) -> i64 {
    if level == 0 {
        return 0;
    }
    match pyext::re!(r"^(\d+(?:\.\d+)+)(?![\d.])").captures(pyext::strip(text)) {
        Some(found) => level.min(found[1].matches('.').count() as i64),
        None => level,
    }
}

/// A table of contents that is being read.
pub struct Index {
    open: Open,
    /// The level of the last entry, or -1.
    level: i64,
    /// The level of the first entry that is no part of a real table.
    pub base: Option<i64>,
}

impl Index {
    pub fn new() -> Self {
        Self { open: Open::default(), level: -1, base: None }
    }

    pub fn is_started(&self) -> bool {
        self.level != -1
    }

    pub fn add(&mut self, pages: &mut Pages, level: i64, content: Vec<Span>, anchor: Option<String>) {
        if content.is_empty() {
            return;
        }
        if self.level == -1 || self.level < level {
            if self.level == -1 || self.open.is_empty() {
                self.open = Open::default();
            }
            self.open.push(pages, Block::new(Kind::Index, None, Content::Blocks(Vec::new())), level);
        } else if level < self.level {
            self.open.close_to(level);
        }
        self.level = level;
        if !self.open.is_empty() {
            let mut entry = Block::new(Kind::Text, None, Content::Spans(content));
            entry.anchor = anchor;
            self.open.items(pages).push(entry);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels() {
        assert_eq!((level_by_number(2, "1.1 x"), level_by_number(2, "1.1.1.1 x"), level_by_number(2, "x")), (1, 2, 2));
        assert!(is_flat(["Table 1 a", "Figure 2 b", "c"].into_iter()));
        assert!(!is_flat(["Table 1 a", "b"].into_iter()));
    }

    #[test]
    fn fields_in_fields() {
        let text = format!(
            "<w:p xmlns:w='{W}'><w:fldChar w:fldCharType='begin'/><w:instrText>HYPERLINK </w:instrText>\
             <w:instrText>\\l \"_Toc1\"</w:instrText><w:fldChar w:fldCharType='separate'/>\
             <w:fldChar w:fldCharType='begin'/><w:instrText> PAGE</w:instrText><w:fldChar w:fldCharType='end'/>\
             <w:instrText>x</w:instrText><w:fldChar w:fldCharType='end'/></w:p>"
        );
        let tree = xml::tree::Tree::from(xml::parse(text.as_bytes()).unwrap());
        assert_eq!(instructions(tree.root()), ["HYPERLINK \\l \"_Toc1\"", "PAGE", "x"]);
        assert_eq!(targets(tree.root()).1, ["_Toc1"]);
    }
}

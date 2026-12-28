//! The styles of a Word file, as python-docx finds them.

use std::cell::OnceCell;
use std::collections::HashMap;

use blocks::span::Styles as Look;
use xml::tree::{Node, Tree};

use super::{W, wrong};
use crate::Result;

/// More styles than this between a paragraph and what it inherits are not
/// looked at. Python means to look at all of them, but takes a new style for
/// one it has seen when both had the same place in memory.
const HEADING_DEPTH: usize = 4;
const PROPERTY_DEPTH: usize = 3;

const DEFAULTS: &[u8] = include_bytes!("default-styles.xml");

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Paragraph,
    Character,
    Table,
    Numbering,
    Missing,
    Unknown,
}

/// Something that can be on, off, not said or said wrongly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Flag {
    Unset,
    Set(bool),
    Wrong,
}

impl Flag {
    /// The value of a child: `None` if it is not there.
    pub fn read(parent: Node, name: &str) -> Self {
        let Some(node) = parent.child(W, name) else { return Self::Unset };
        match node.attr_ns(W, "val") {
            None | Some("1" | "true" | "on") => Self::Set(true),
            Some("0" | "false" | "off") => Self::Set(false),
            Some(_) => Self::Wrong,
        }
    }

    fn underline(parent: Node) -> Self {
        match parent.child(W, "u").and_then(|node| node.attr_ns(W, "val")) {
            None => Self::Unset,
            Some("none") => Self::Set(false),
            Some(
                "single" | "words" | "double" | "dotted" | "thick" | "dash" | "dotDash" | "dotDotDash" | "wave"
                | "dottedHeavy" | "dashedHeavy" | "dashDotHeavy" | "dashDotDotHeavy" | "wavyHeavy" | "dashLong"
                | "wavyDouble" | "dashLongHeavy",
            ) => Self::Set(true),
            Some(_) => Self::Wrong,
        }
    }

    pub fn get(self) -> Result<Option<bool>> {
        match self {
            Self::Unset => Ok(None),
            Self::Set(value) => Ok(Some(value)),
            Self::Wrong => wrong("a style is set in a wrong way"),
        }
    }
}

/// The styles that are inherited.
pub const LOOKS: [Look; 4] = [Look::BOLD, Look::ITALIC, Look::UNDERLINE, Look::STRIKETHROUGH];

/// Those that text has by itself, in the order of `LOOKS`.
pub fn flags(properties: Option<Node>) -> [Flag; 4] {
    properties.map_or([Flag::Unset; 4], |p| {
        [Flag::read(p, "b"), Flag::read(p, "i"), Flag::underline(p), Flag::read(p, "strike")]
    })
}

/// The number and level of a list, as they are written.
#[derive(Clone, Default)]
pub struct Numbering {
    pub list: Option<String>,
    pub level: Option<String>,
}

/// The properties of a paragraph that styles hand down. An error if the usual
/// prefix is not known there.
#[derive(Clone, Default)]
pub struct Properties {
    pub numbering: Option<Numbering>,
    pub outline: Option<Option<String>>,
}

impl Properties {
    pub fn read(node: Node) -> Result<Self> {
        let Some(ns) = node.namespace("w") else { return wrong("the prefix w is not known") };
        let Some(own) = node.child(ns, "pPr") else { return Ok(Self::default()) };
        let value = |parent: Node, name| Some(parent.child(ns, name)?.attr_ns(W, "val")?.to_string());
        let numbering = own.child(ns, "numPr");
        Ok(Self {
            numbering: numbering.map(|n| Numbering { list: value(n, "numId"), level: value(n, "ilvl") }),
            outline: own.child(ns, "outlineLvl").map(|node| node.attr_ns(W, "val").map(str::to_string)),
        })
    }
}

pub struct Style {
    pub id: Option<String>,
    pub name: Option<String>,
    kind: Kind,
    default: Flag,
    base: Option<String>,
    flags: [Flag; 4],
    properties: Result<Properties>,
    /// The flags with those that are inherited.
    looks: [OnceCell<Result<Option<bool>>>; 4],
}

impl Style {
    fn read(node: Node) -> Self {
        let value = |name| Some(node.child(W, name)?.attr_ns(W, "val")?.to_string());
        let shown = |name: String| match name.as_str() {
            "caption" => "Caption".into(),
            "footer" => "Footer".into(),
            "header" => "Header".into(),
            _ => match name.strip_prefix("heading ") {
                Some(level @ ("1" | "2" | "3" | "4" | "5" | "6" | "7" | "8" | "9")) => format!("Heading {level}"),
                _ => name,
            },
        };
        let default = match node.attr_ns(W, "default") {
            Some("1" | "true" | "on") => Flag::Set(true),
            None | Some("0" | "false" | "off") => Flag::Set(false),
            Some(_) => Flag::Wrong,
        };
        Self {
            id: node.attr_ns(W, "styleId").map(str::to_string),
            name: value("name").map(shown),
            kind: match node.attr_ns(W, "type") {
                Some("paragraph") => Kind::Paragraph,
                Some("character") => Kind::Character,
                Some("table") => Kind::Table,
                Some("numbering") => Kind::Numbering,
                None => Kind::Missing,
                Some(_) => Kind::Unknown,
            },
            default,
            base: value("basedOn"),
            flags: flags(node.child(W, "rPr")),
            properties: Properties::read(node),
            looks: Default::default(),
        }
    }
}

pub struct Styles {
    all: Vec<Style>,
    by_id: HashMap<String, usize>,
    defaults: [OnceCell<Result<Option<usize>>>; 2],
}

impl Styles {
    /// The styles of a part, or those that a file has which has no such part.
    pub fn new(part: Option<xml::Element>) -> Result<Self> {
        let root = match part {
            Some(root) => root,
            None => xml::parse(DEFAULTS).map_err(crate::Error::Corrupted)?,
        };
        let tree = Tree::from(root);
        let all: Vec<Style> = tree.root().all(W, "style").map(Style::read).collect();
        let mut by_id = HashMap::new();
        for (at, style) in all.iter().enumerate() {
            if let Some(id) = &style.id {
                by_id.entry(id.clone()).or_insert(at);
            }
        }
        Ok(Self { all, by_id, defaults: Default::default() })
    }

    fn default(&self, kind: Kind) -> Result<Option<usize>> {
        let find = || {
            let mut found = None;
            for (at, style) in self.all.iter().enumerate() {
                if style.kind == Kind::Unknown {
                    return wrong("a style has an unknown type");
                }
                if style.kind == kind && style.default.get()? == Some(true) {
                    found = Some(at);
                }
            }
            Ok(found)
        };
        self.defaults[usize::from(kind == Kind::Character)].get_or_init(find).clone()
    }

    /// The style of an element, given by a child of its properties.
    pub fn of(&self, node: Node, properties: &str, name: &str, kind: Kind) -> Result<Option<&Style>> {
        let id = node.child(W, properties).and_then(|p| p.child(W, name)).and_then(|s| s.attr_ns(W, "val"));
        let found = id.filter(|id| !id.is_empty()).and_then(|id| self.by_id.get(id));
        let at = match found.filter(|at| self.all[**at].kind == kind) {
            Some(at) => Some(*at),
            None => self.default(kind)?,
        };
        Ok(at.map(|at| &self.all[at]))
    }

    pub fn of_paragraph(&self, node: Node) -> Result<Option<&Style>> {
        self.of(node, "pPr", "pStyle", Kind::Paragraph)
    }

    fn base(&self, style: &Style) -> Result<Option<&Style>> {
        if style.kind == Kind::Numbering {
            return Ok(None);
        }
        let base = style.base.as_ref().and_then(|id| self.by_id.get(id)).map(|at| &self.all[*at]);
        match base {
            Some(Style { kind: Kind::Missing | Kind::Unknown, .. }) => wrong("a style has no known type"),
            base => Ok(base),
        }
    }

    /// Whether text has a look by its style and those below it.
    pub fn look(&self, style: Option<&Style>, look: usize) -> Result<Option<bool>> {
        let Some(style) = style else { return Ok(None) };
        let find = || {
            let mut seen: Vec<*const Style> = Vec::new();
            let mut current = Some(style);
            while let Some(style) = current.filter(|style| !seen.contains(&std::ptr::from_ref(*style))) {
                seen.push(style);
                if style.kind != Kind::Numbering
                    && let Some(value) = style.flags[look].get()?
                {
                    return Ok(Some(value));
                }
                current = self.base(style)?;
            }
            Ok(None)
        };
        style.looks[look].get_or_init(find).clone()
    }

    /// The first thing that a style or one below it has.
    fn first<T>(
        &self,
        style: Option<&Style>,
        depth: usize,
        find: impl Fn(&Style) -> Result<Option<T>>,
    ) -> Result<Option<T>> {
        let mut current = style;
        for _ in 0..depth {
            let Some(style) = current else { break };
            if let Some(found) = find(style)? {
                return Ok(Some(found));
            }
            current = self.base(style)?;
        }
        Ok(None)
    }

    /// The names of a style and of those below it.
    pub fn ids(&self, style: Option<&Style>) -> Result<Vec<String>> {
        let ids = std::cell::RefCell::new(Vec::new());
        self.first(style, HEADING_DEPTH, |style| {
            ids.borrow_mut().extend(style.id.clone().filter(|id| !id.is_empty()));
            Ok(None::<()>)
        })?;
        Ok(ids.into_inner())
    }

    pub fn numbering(&self, node: Node) -> Result<Option<Numbering>> {
        if let Some(own) = Properties::read(node)?.numbering {
            return Ok(Some(own));
        }
        let read = |style: &Style| style.properties.clone().map(|properties| properties.numbering);
        self.first(self.of_paragraph(node)?, PROPERTY_DEPTH, read)
    }

    fn outline(&self, node: Node) -> Result<Option<i64>> {
        let own = Properties::read(node)?.outline;
        let found = match own {
            Some(own) => Some(own),
            None => {
                let read = |style: &Style| style.properties.clone().map(|properties| properties.outline);
                self.first(self.of_paragraph(node)?, PROPERTY_DEPTH, read)?
            }
        };
        Ok(found.flatten().and_then(|level| super::int(&level)))
    }

    /// What a paragraph is by its style, and the level of a heading.
    pub fn label(&self, node: Node) -> Result<(String, Option<i64>)> {
        let normal = || Ok(("Normal".to_string(), None));
        let Some(style) = self.of_paragraph(node)? else { return normal() };
        let Some(id) = &style.id else { return normal() };
        let heading = self.first(Some(style), HEADING_DEPTH, |style| {
            if let Some((label, level)) = style.id.as_deref().and_then(|id| id.split_once(':'))
                && !level.contains(':')
            {
                return Ok(Some((label.to_string(), super::int(level))));
            }
            let names = [&style.id, &style.name].into_iter().flatten();
            Ok(names.into_iter().find(|name| name.to_lowercase().contains("heading")).map(|name| heading(name)))
        })?;
        if let Some((label, level)) = heading {
            return Ok((if label.is_empty() { "Normal".into() } else { label }, level));
        }
        if let Some(level) = self.outline(node)? {
            return Ok(("Heading".into(), Some(level + 1)));
        }
        let name = style.name.as_ref().filter(|name| !name.is_empty()).unwrap_or(id);
        Ok((if name.is_empty() { "Normal".into() } else { name.clone() }, None))
    }

    /// The level of an entry in a table of contents, from 0.
    pub fn index_level(&self, node: Node) -> Result<Option<i64>> {
        let name = self.of_paragraph(node)?.and_then(|style| style.name.as_deref()).unwrap_or_default();
        let found = pyext::re!(r"(?i)^(?:TOC|目录)\s*(\d+)$").captures(name);
        Ok(found.and_then(|found| pyext::parse_int(&found[1])).map(|level| level - 1))
    }
}

/// A name like `heading 2` or `2nd heading` as a label and a level.
fn heading(name: &str) -> (String, Option<i64>) {
    let Some(found) = pyext::re!(r"^(?:(\D+)(\d+)$|(\d+)(\D+))").captures(name) else {
        return (name.to_string(), None);
    };
    let get = |i| found.get(i).map(|m| m.as_str());
    let (Some(text), Some(number)) = (get(1).or(get(4)), get(2).or(get(3))) else { return (name.to_string(), None) };
    match pyext::strip(text).to_lowercase().as_str() {
        "heading" => ("Heading".into(), pyext::parse_int(number)),
        _ => (String::new(), Some(0)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headings() {
        assert_eq!(heading("Heading 2"), ("Heading".into(), Some(2)));
        assert_eq!(heading("3heading"), ("Heading".into(), Some(3)));
        assert_eq!(heading("MyHeading2"), (String::new(), Some(0)));
        assert_eq!(heading("Heading"), ("Heading".into(), None));
    }

    #[test]
    fn default_styles() {
        let styles = Styles::new(None).unwrap();
        let tree = Tree::from(xml::parse(format!("<w:p xmlns:w='{W}'/>").as_bytes()).unwrap());
        assert_eq!(styles.label(tree.root()).unwrap(), ("Normal".into(), None));
    }
}

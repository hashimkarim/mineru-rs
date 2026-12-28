//! The packages of Office since 2007, with the repairs that DocVortex makes
//! before other libraries read them: the port of `opc.py` and of the
//! `package_normalizer.py` of each format.

use std::collections::{HashMap, HashSet};

use pack::{Zip, path};
use xml::{Element, Node};

use crate::{Error, Result};

pub const TYPES: &str = "[Content_Types].xml";
const TYPES_NS: &str = "http://schemas.openxmlformats.org/package/2006/content-types";
pub const RELATIONS_NS: &str = "http://schemas.openxmlformats.org/package/2006/relationships";
const OFFICE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/";

/// The namespaces of the strict form of the format, and the usual ones.
const STRICT: &[(&str, &str)] = &[
    (
        "http://purl.oclc.org/ooxml/officeDocument/relationships/metadata/thumbnail",
        "http://schemas.openxmlformats.org/package/2006/relationships/metadata/thumbnail",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/relationships/customProperties",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/custom-properties",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/relationships/extendedProperties",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships/extended-properties",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/relationships",
        "http://schemas.openxmlformats.org/officeDocument/2006/relationships",
    ),
    ("http://purl.oclc.org/ooxml/drawingml/main", "http://schemas.openxmlformats.org/drawingml/2006/main"),
    ("http://purl.oclc.org/ooxml/officeDocument/math", "http://schemas.openxmlformats.org/officeDocument/2006/math"),
    (
        "http://purl.oclc.org/ooxml/officeDocument/customProperties",
        "http://schemas.openxmlformats.org/officeDocument/2006/custom-properties",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/extendedProperties",
        "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/docPropsVTypes",
        "http://schemas.openxmlformats.org/officeDocument/2006/docPropsVTypes",
    ),
    (
        "http://purl.oclc.org/ooxml/officeDocument/oleObject",
        "http://schemas.openxmlformats.org/officeDocument/2006/oleObject",
    ),
];

/// What is repaired in the packages of a format.
pub struct Rules {
    /// Whether the strict form is turned into the usual one.
    pub translates: bool,
    /// Whether relations to parts that are not there are left out, where the
    /// reader of the format would stop.
    pub drops_lost: bool,
    /// Changes the text of a part before it is read.
    pub prepare: fn(Vec<u8>) -> Vec<u8>,
    /// More namespaces of the strict form.
    pub strict: &'static [(&'static str, &'static str)],
    /// The type of a part by the last word of the relation to it.
    pub types: &'static [(&'static str, &'static str)],
    /// Changes a part before it is used.
    pub repair: fn(Element) -> Element,
    /// Whether a part that cannot be read for this reason is left out. The set
    /// has the parts that something refers to, if this is known for all.
    pub is_optional: fn(&str, &Error, Option<&HashSet<String>>) -> bool,
}

/// Where a relation leads to.
#[derive(Clone, Debug, PartialEq)]
pub enum Target {
    /// The name of a part, with a slash at its start.
    Part(String),
    /// An address outside of the package.
    External(Option<String>),
}

#[derive(Clone, Debug)]
pub struct Relation {
    pub id: String,
    pub kind: String,
    pub target: Target,
}

pub struct Package<'a> {
    zip: &'a Zip<'a>,
    rules: &'static Rules,
    /// Members that cannot be read and are not needed.
    skipped: HashSet<String>,
}

fn replace(data: Vec<u8>, from: &str, to: &str) -> Vec<u8> {
    let from = from.as_bytes();
    let Some(mut at) = find(&data, from) else { return data };
    let mut out = Vec::with_capacity(data.len());
    let mut rest = &data[..];
    loop {
        out.extend_from_slice(&rest[..at]);
        out.extend_from_slice(to.as_bytes());
        rest = &rest[at + from.len()..];
        match find(rest, from) {
            Some(next) => at = next,
            None => break,
        }
    }
    out.extend_from_slice(rest);
    out
}

fn find(data: &[u8], part: &[u8]) -> Option<usize> {
    // All of them start in the same way, which is rare elsewhere.
    data.windows(part.len()).position(|window| window == part)
}

pub fn is_relation(element: &Element) -> bool {
    &*element.name == "Relationship"
}

/// The name of the part that has the relations of a part.
pub fn relations_of(part: &str) -> Option<String> {
    let part = part.replace('\\', "/");
    if part == "." || part.starts_with("../") {
        return None;
    }
    match path::split(&part) {
        (_, "") => None,
        ("", name) => Some(format!("_rels/{name}.rels")),
        (folder, name) => Some(format!("{folder}/_rels/{name}.rels")),
    }
}

/// The folder of the part whose relations a part has.
fn base_of(relations: &str) -> Option<String> {
    if relations == "_rels/.rels" {
        return Some(String::new());
    }
    let (folder, name) = relations.rsplit_once("/_rels/")?;
    let name = name.strip_suffix(".rels")?;
    Some(path::folder(&path::normalize(&path::join(folder, name))).to_string())
}

/// The member that the target of an internal relation stands for.
pub fn resolve(relations: &str, target: Option<&str>) -> Option<String> {
    let target = target.filter(|target| !target.is_empty())?.replace('\\', "/");
    let out = if target.starts_with('/') {
        path::normalize(target.trim_start_matches('/'))
    } else {
        path::normalize(&path::join(&base_of(&relations.replace('\\', "/"))?, &target))
    };
    (out != "." && !out.starts_with("../")).then_some(out)
}

fn is_external(relation: &Element) -> bool {
    relation.attr("TargetMode") == Some("External")
}

impl<'a> Package<'a> {
    /// Reads every member once, to know which cannot be used.
    pub fn open(zip: &'a Zip<'a>, rules: &'static Rules) -> Result<Self> {
        let mut out = Self { zip, rules, skipped: HashSet::new() };
        let known = out.connected()?;
        for entry in &zip.entries {
            if let Err(error) = zip.read_entry(entry) {
                if matches!(error, Error::Limit(_)) || !(rules.is_optional)(&entry.name, &error, known.as_ref()) {
                    return Err(error);
                }
                out.skipped.insert(entry.name.clone());
            }
        }
        Ok(out)
    }

    /// The parts that relations lead to. `None` if some relations cannot be
    /// read.
    fn connected(&self) -> Result<Option<HashSet<String>>> {
        let mut out = HashSet::from([TYPES.to_string()]);
        let mut is_complete = self.zip.has("_rels/.rels");
        let mut queue = if is_complete { vec!["_rels/.rels".to_string()] } else { Vec::new() };
        let mut done = HashSet::new();
        while let Some(name) = queue.pop() {
            if !done.insert(name.clone()) {
                continue;
            }
            out.insert(name.clone());
            let data = self.zip.read(&name)?;
            let Ok(root) = parse(&data) else {
                is_complete = false;
                continue;
            };
            let relations = root.elements().filter(|e| is_relation(e) && !is_external(e));
            for target in relations.filter_map(|e| resolve(&name, e.attr("Target"))) {
                if self.zip.has(&target) {
                    queue.extend(relations_of(&target).filter(|own| self.zip.has(own) && !done.contains(own)));
                    out.insert(target);
                }
            }
        }
        Ok(is_complete.then_some(out))
    }

    pub fn has(&self, name: &str) -> bool {
        self.zip.has(name) && !self.skipped.contains(name)
    }

    /// The content of a member.
    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        if self.skipped.contains(name) {
            return Err(Error::Unusable(format!("There is no item named {name:?}")));
        }
        let mut data = self.zip.read(name)?;
        let is_xml = name.ends_with(".xml") || name.ends_with(".rels");
        if is_xml && self.rules.translates && find(&data, b"http://purl.oclc.org/ooxml/").is_some() {
            for (from, to) in STRICT.iter().chain(self.rules.strict) {
                data = replace(data, from, to);
            }
        }
        Ok(data)
    }

    /// A member as XML, repaired.
    pub fn xml(&self, name: &str) -> Result<Element> {
        self.xml_with(name, true)
    }

    /// The same, with or without entities in place of their values.
    pub fn xml_with(&self, name: &str, keeps_entities: bool) -> Result<Element> {
        let options = xml::Options { keeps_entities, ..xml::Options::default() };
        let mut data = self.read(name)?;
        if name.ends_with(".xml") {
            data = (self.rules.prepare)(data);
        }
        let mut root = xml::read(&data, options).map_err(Error::Corrupted)?.root;
        if name.ends_with(".xml") {
            root = (self.rules.repair)(root);
        }
        if name.ends_with(".rels") {
            // Relations that lead nowhere would stop those who follow them.
            root.children.retain(|node| match node {
                Node::Element(e) if is_relation(e) && !is_external(e) => {
                    resolve(name, e.attr("Target")).is_some_and(|target| self.has(&target))
                }
                _ => true,
            });
        }
        Ok(root)
    }

    /// The relations of a part, whose name has a slash at its start. Those of
    /// the package have the name "/".
    pub fn relations(&self, part: &str) -> Result<Vec<Relation>> {
        let (folder, file) = path::split(part);
        let name = path::join(&path::join(folder, "_rels"), &format!("{file}.rels"));
        if !self.has(&name[1..]) {
            return Ok(Vec::new());
        }
        let root = self.xml(&name[1..])?;
        if !root.is(RELATIONS_NS, "Relationships") {
            return Err(Error::Unusable(format!("{name:?} has no relations")));
        }
        let read = |e: &Element| {
            let text = |name| e.attr(name).unwrap_or_default().to_string();
            let target = e.attr("Target").map(str::to_string);
            let target = match target {
                Some(target) if !is_external(e) => Target::Part(path::normalize(&path::join(folder, &target))),
                target => Target::External(target),
            };
            Relation { id: text("Id"), kind: text("Type"), target }
        };
        let mut out: Vec<Relation> = root.all(RELATIONS_NS, "Relationship").map(read).collect();
        if self.rules.drops_lost {
            out.retain(|relation| relation.part().is_none_or(|part| self.has(&part[1..])));
        }
        Ok(out)
    }

    /// The types that parts should have by the relations to them.
    fn expected_types(&self) -> Option<Vec<(String, &'static str)>> {
        let expected = |relation: &Element| {
            let word = relation.attr("Type").unwrap_or_default().rsplit('/').next()?;
            self.rules.types.iter().find(|(known, _)| *known == word)
        };
        let targets = |name: &str, root: &Element, is_first: bool| {
            let relations = root.elements().filter(|e| is_relation(e));
            let typed = relations.filter_map(|e| Some((e, expected(e)?)));
            typed
                .filter(|(_, (word, _))| !is_first || *word == "officeDocument")
                .filter_map(|(e, (_, kind))| Some((resolve(name, e.attr("Target"))?, *kind)))
                .filter(|(target, _)| self.has(target))
                .collect::<Vec<_>>()
        };
        let read = |name: &str| self.has(name).then(|| self.xml(name));
        let mut queue = targets("_rels/.rels", &read("_rels/.rels")?.ok()?, true);
        let mut out: Vec<(String, &'static str)> = Vec::new();
        while let Some((part, kind)) = queue.pop() {
            if out.iter().any(|(known, _)| *known == part) {
                continue;
            }
            if let Some(name) = relations_of(&part)
                && let Some(root) = read(&name)
            {
                queue.extend(targets(&name, &root.ok()?, false));
            }
            out.push((part, kind));
        }
        Some(out)
    }

    /// The types of parts.
    pub fn types(&self) -> Result<Types> {
        let root = self.xml(TYPES)?;
        if !root.is(TYPES_NS, "Types") {
            return Err(Error::Unusable("the package has no types".into()));
        }
        let read = |e: &Element, name: &str| match (e.attr(name), e.attr("ContentType")) {
            (Some(name), Some(kind)) => Ok((name.to_string(), kind.to_string())),
            _ => Err(Error::Unusable("a type of the package is incomplete".into())),
        };
        let mut parts: Vec<(String, String)> =
            root.all(TYPES_NS, "Override").map(|e| read(e, "PartName")).collect::<Result<_>>()?;
        for (part, kind) in self.expected_types().unwrap_or_default() {
            // The last of several counts.
            let known = parts.iter_mut().rfind(|(name, _)| name.replace('\\', "/").trim_start_matches('/') == part);
            match known {
                Some(known) => known.1 = kind.to_string(),
                None => parts.push((format!("/{part}"), kind.to_string())),
            }
        }
        let mut out = Types::default();
        out.parts.extend(parts.into_iter().map(|(name, kind)| (name.to_lowercase(), kind)));
        for e in root.all(TYPES_NS, "Default") {
            let (name, kind) = read(e, "Extension")?;
            out.extensions.insert(name.to_lowercase(), kind);
        }
        Ok(out)
    }
}

fn parse(data: &[u8]) -> std::result::Result<Element, String> {
    let options = xml::Options { keeps_entities: true, ..xml::Options::default() };
    Ok(xml::read(data, options)?.root)
}

#[derive(Default)]
pub struct Types {
    parts: HashMap<String, String>,
    extensions: HashMap<String, String>,
}

impl Types {
    /// The type of a part, whose name has a slash at its start.
    pub fn of(&self, part: &str) -> Option<&str> {
        let part = part.to_lowercase();
        let name = path::split(&part).1;
        let extension = name.trim_start_matches('.').rsplit_once('.').map_or("", |(_, extension)| extension);
        self.parts.get(&part).or_else(|| self.extensions.get(extension)).map(String::as_str)
    }
}

/// The relations of a part, each with its own ID.
#[derive(Default)]
pub struct Relations(Vec<Relation>);

impl From<Vec<Relation>> for Relations {
    /// The last of several with the same ID counts, in the place of the first.
    fn from(all: Vec<Relation>) -> Self {
        let mut places = HashMap::new();
        let mut out: Vec<Relation> = Vec::new();
        for relation in all {
            match places.get(&relation.id) {
                Some(at) => out[*at] = relation,
                None => {
                    places.insert(relation.id.clone(), out.len());
                    out.push(relation);
                }
            }
        }
        Self(out)
    }
}

impl Relations {
    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Relation> {
        self.0.iter()
    }

    pub fn get(&self, id: &str) -> Option<&Relation> {
        self.0.iter().find(|relation| relation.id == id)
    }

    /// The part that a relation leads to.
    pub fn part(&self, id: &str) -> Option<&str> {
        self.get(id)?.part()
    }

    /// The only part of a kind, if there is one.
    pub fn only(&self, kind: &str) -> Result<Option<&str>> {
        let mut found = self.iter().filter(|relation| relation.is(kind));
        match (found.next(), found.next()) {
            (_, Some(_)) => Err(Error::Unusable(format!("the package has several parts for {kind}"))),
            (Some(Relation { target: Target::External(_), .. }), None) => {
                Err(Error::Unusable(format!("the part for {kind} is not in the package")))
            }
            (found, None) => Ok(found.and_then(Relation::part)),
        }
    }
}

/// A part that others refer to.
pub struct Part {
    pub kind: String,
    pub relations: Relations,
}

/// All parts that relations lead to.
pub struct Parts {
    pub main: String,
    parts: HashMap<String, Part>,
    /// Their names in the order that they are met, each before those that it
    /// refers to.
    names: Vec<String>,
}

impl Parts {
    /// Follows all relations. Every part must have a type.
    pub fn read(package: &Package) -> Result<Self> {
        let types = package.types()?;
        let first = Relations::from(package.relations("/")?);
        let main = first.only("officeDocument")?.ok_or_else(|| Error::Unusable("there is no main part".into()))?;
        let mut out = Self { main: main.to_string(), parts: HashMap::new(), names: Vec::new() };
        let below = |relations: &Relations| -> Vec<String> {
            relations.iter().rev().filter_map(|r| r.part().map(str::to_string)).collect()
        };
        let mut stack = below(&first);
        while let Some(name) = stack.pop() {
            if out.parts.contains_key(&name) {
                continue;
            }
            if !package.has(&name[1..]) {
                return Err(Error::Unusable(format!("There is no item named {:?}", &name[1..])));
            }
            let kind = types.of(&name).ok_or_else(|| Error::Unusable(format!("{name:?} has no type")))?.to_string();
            let relations = Relations::from(package.relations(&name)?);
            stack.extend(below(&relations));
            out.names.push(name.clone());
            out.parts.insert(name, Part { kind, relations });
        }
        Ok(out)
    }

    pub fn get(&self, name: &str) -> Option<&Part> {
        self.parts.get(name)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&str, &Part)> {
        self.names.iter().map(|name| (name.as_str(), &self.parts[name]))
    }
}

/// `posixpath.relpath` for whole paths.
pub fn relative(name: &str, folder: &str) -> String {
    if folder == "/" {
        return name[1..].to_string();
    }
    let parts = |path: &'_ str| path.split('/').filter(|part| !part.is_empty()).map(str::to_string).collect::<Vec<_>>();
    let (name, folder) = (parts(name), parts(folder));
    let common = name.iter().zip(&folder).take_while(|(a, b)| a == b).count();
    let up = folder[common..].iter().map(|_| "..".to_string());
    let out: Vec<String> = up.chain(name[common..].iter().cloned()).collect();
    if out.is_empty() { ".".into() } else { out.join("/") }
}

impl Relation {
    pub fn is(&self, kind: &str) -> bool {
        self.kind.strip_prefix(OFFICE) == Some(kind)
    }

    pub fn part(&self) -> Option<&str> {
        if let Target::Part(name) = &self.target { Some(name) } else { None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn relative_paths() {
        assert_eq!(relative("/word/media/a.png", "/word"), "media/a.png");
        assert_eq!(relative("/docs/a.xml", "/word"), "../docs/a.xml");
        assert_eq!(relative("/docs/a.xml", "/"), "docs/a.xml");
    }
}

//! The files in an OFD file, and the documents that it lists: the port of
//! `package.py`.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;

use pack::{Zip, path};
use pyext::url::Url;
use xml::{Element, Node};

use crate::{Result, limit, wrong};

const NAMESPACES: [&str; 2] = ["http://www.ofdspec.org/2016", "http://www.ofdspec.org"];
const MAX_ENTRY: u64 = 128 << 20;
const MAX_TOTAL: u64 = 512 << 20;
const MAX_ENTRIES: usize = 100_000;
const MAX_XML_DEPTH: usize = 256;
const MAX_XML_NODES: usize = 2_000_000;
const MAX_DOCUMENTS: usize = 10_000;
/// All pictures and fonts together.
const MAX_ASSETS: usize = 128 << 20;

pub fn child<'a>(element: &'a Element, name: &str) -> Option<&'a Element> {
    element.elements().find(|child| &*child.name == name)
}

/// The first of this name, which may be the element itself.
pub fn find<'a>(element: &'a Element, name: &str) -> Option<&'a Element> {
    element.descendants().find(|child| &*child.name == name)
}

pub fn text(element: Option<&Element>) -> String {
    element.map_or_else(String::new, |element| pyext::strip(&element.full_text()).to_string())
}

/// The elements in one, with their places among all but text.
pub fn children(element: &Element) -> impl Iterator<Item = (usize, &Element)> {
    let nodes = element.children.iter().filter(|node| matches!(node, Node::Element(_) | Node::Other));
    nodes.enumerate().filter_map(|(i, node)| if let Node::Element(child) = node { Some((i, child)) } else { None })
}

/// A number that is not negative, as in `ID`.
pub fn number(value: Option<&str>) -> Option<u64> {
    let value = pyext::strip(value?);
    let digits = value.strip_prefix('+').unwrap_or(value);
    if value.strip_prefix('-').is_some_and(|zeros| !zeros.is_empty() && zeros.chars().all(|c| c == '0')) {
        return Some(0);
    }
    let digits = if pyext::re!(r"\A\d+(?:_\d+)+\Z").is_match(digits) { &digits.replace('_', "") } else { digits };
    if digits.starts_with(pyext::is_space) {
        return None;
    }
    pyext::parse_int(digits).and_then(|number| number.try_into().ok())
}

pub fn is_false(value: &str) -> bool {
    matches!(pyext::casefold(value).as_str(), "false" | "0")
}

pub fn is_true(value: &str) -> bool {
    matches!(pyext::casefold(value).as_str(), "true" | "1")
}

/// The part that a location in another one points to.
pub fn resolve(base: &str, location: &str) -> Option<String> {
    let raw = pyext::unquote(pyext::strip(location)).replace('\\', "/");
    let url = Url::split(&raw).filter(|_| !raw.is_empty())?;
    if !url.scheme.is_empty() || !url.place.is_empty() || !url.query.is_empty() {
        return None;
    }
    let resolved = if url.path.starts_with('/') {
        path::normalize(&url.path).trim_start_matches('/').to_string()
    } else {
        path::normalize(&path::join(path::folder(base), &url.path))
    };
    let is_outside = matches!(resolved.as_str(), "" | "." | "..") || resolved.starts_with("../");
    (!is_outside && !resolved.starts_with('/')).then_some(resolved)
}

pub struct Package<'a> {
    zip: Zip<'a>,
    /// The sizes of the pictures and fonts that were read.
    assets: RefCell<HashMap<String, usize>>,
    asset_bytes: Cell<usize>,
}

/// A document in the file.
pub struct Listed<'a> {
    pub part: String,
    pub info: Option<&'a Element>,
}

impl<'a> Package<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self> {
        if data.len() as u64 > MAX_TOTAL {
            return limit("max_total_bytes");
        }
        let zip = Zip::open(data).or_else(|e| wrong(e.to_string()))?;
        pack::check_entries(&zip, MAX_ENTRY, MAX_TOTAL, MAX_ENTRIES)?;
        if !zip.has("OFD.xml") {
            return wrong("there is no OFD.xml");
        }
        Ok(Self { zip, assets: RefCell::default(), asset_bytes: Cell::new(0) })
    }

    pub fn has(&self, part: &str) -> bool {
        self.zip.has(part)
    }

    /// Counts a picture or a font against the limit for all of them.
    pub fn charge(&self, bytes: usize) -> Result<()> {
        self.asset_bytes.set(self.asset_bytes.get().saturating_add(bytes));
        if self.asset_bytes.get() > MAX_ASSETS { limit("max_asset_total_bytes") } else { Ok(()) }
    }

    /// A picture or a font.
    pub fn asset(&self, part: &str) -> Result<Vec<u8>> {
        let data = self.zip.read(part)?;
        let is_new = self.assets.borrow_mut().insert(part.to_string(), data.len()).is_none();
        if is_new {
            self.charge(data.len())?;
        }
        Ok(data)
    }

    /// The outermost element of a part.
    pub fn xml(&self, part: &str) -> Result<Element> {
        fn check(element: &Element, depth: usize, count: &mut usize) -> Result<()> {
            *count += 1;
            if *count > MAX_XML_NODES || depth > MAX_XML_DEPTH {
                return limit("max_xml_nodes or max_xml_depth");
            }
            element.elements().try_for_each(|child| check(child, depth + 1, count))
        }
        let data = self.zip.read(part).or_else(|e| wrong(format!("{part:?} cannot be read: {e}")))?;
        let options = xml::Options { keeps_entities: true, ..Default::default() };
        let document = xml::read(&data, options).or_else(|e| wrong(format!("{part:?} is no XML: {e}")))?;
        if document.has_doctype {
            return wrong(format!("{part:?} has a document type"));
        }
        check(&document.root, 1, &mut 0)?;
        Ok(document.root)
    }

    /// The same for the parts that must have a namespace of OFD.
    pub fn ofd_xml(&self, part: &str) -> Result<Element> {
        let root = self.xml(part)?;
        if !NAMESPACES.contains(&root.ns.as_deref().unwrap_or_default()) {
            return wrong(format!("{part:?} has an unknown namespace"));
        }
        Ok(root)
    }

    /// `OFD.xml`, which lists the documents.
    pub fn root(&self) -> Result<Element> {
        let root = self.ofd_xml("OFD.xml")?;
        let version = pyext::strip(root.attr("Version").unwrap_or_default());
        let kind = root.attr("DocType").filter(|kind| !kind.is_empty()).unwrap_or("OFD");
        if &*root.name != "OFD" || !pyext::re!(r"\A1(?:\.\d+)?\Z").is_match(version) {
            return wrong(format!("this version of OFD is not known: {version:?}"));
        }
        if !matches!(pyext::strip(kind).to_uppercase().as_str(), "OFD" | "OFD-A") {
            return wrong(format!("this kind of OFD is not known: {kind:?}"));
        }
        if child(&root, "DocBody").is_none() {
            return wrong("OFD.xml lists no document");
        }
        Ok(root)
    }

    /// The documents that `OFD.xml` lists.
    pub fn documents<'r>(&self, root: &'r Element) -> Result<Vec<Listed<'r>>> {
        let bodies = root.elements().filter(|body| &*body.name == "DocBody");
        let listed = bodies.enumerate().map(|(i, body)| {
            if i >= MAX_DOCUMENTS {
                return limit("max_document_count");
            }
            let Some(part) = resolve("OFD.xml", &text(child(body, "DocRoot"))) else {
                return wrong("a DocBody has no usable DocRoot");
            };
            Ok(Listed { part, info: child(body, "DocInfo") })
        });
        listed.collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let read = |text| number(Some(text));
        assert_eq!([" 12 ", "+3", "-0", "1_000", "٣"].map(read), [Some(12), Some(3), Some(0), Some(1000), Some(3)]);
        assert_eq!(["-1", "", "1.0", "+ 1", "1__0", "_1"].map(read), [None; 6]);
    }

    #[test]
    fn references() {
        let resolve = |location| resolve("Doc_0/Pages/Content.xml", location);
        assert_eq!(resolve("../Res\\a%20b.png").as_deref(), Some("Doc_0/Res/a b.png"));
        assert_eq!(resolve("/Doc_1/./x.xml").as_deref(), Some("Doc_1/x.xml"));
        assert_eq!(["", "../../..", "http://a/b", "a?b", "../../../b"].map(resolve), [const { None }; 5]);
    }
}

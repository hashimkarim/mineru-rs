//! The files that an OpenDocument file is packed of.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use pack::{Zip, path};
use pyext::url::Url;
use xml::{Element, Node};

use super::{MANIFEST, OFFICE, Suffix};
use crate::{Error, Result, wrong};

const MAX_ENTRY: u64 = 128 << 20;
const MAX_TOTAL: u64 = 512 << 20;
const MAX_ENTRIES: usize = 100_000;
const MAX_ASSETS: usize = 128 << 20;
const MAX_NODES: usize = 2_000_000;
/// What `libxml2` takes.
const MAX_DEPTH: usize = 256;
const MAX_TEXT: usize = 10_000_000;

fn limit<T>(what: String) -> Result<T> {
    wrong(format!("the document needs too much: {what}"))
}

/// Whether lxml takes a document this deep and with texts this long.
fn is_usual(element: &Element, depth: usize) -> bool {
    depth <= MAX_DEPTH
        && element.children.iter().all(|part| match part {
            Node::Element(child) => is_usual(child, depth + 1),
            Node::Text(text) | Node::CData(text) => text.len() <= MAX_TEXT,
            _ => true,
        })
}

pub struct Package<'a> {
    zip: Zip<'a>,
    /// The types of the files by the manifest.
    types: HashMap<String, String>,
    /// The pictures that were read, and their size together.
    assets: RefCell<HashSet<String>>,
    asset_bytes: Cell<usize>,
}

impl<'a> Package<'a> {
    /// Opens a document and gives its main part.
    pub fn open(data: &'a [u8], suffix: Suffix) -> Result<(Self, Element)> {
        let zip = Zip::open(data).or_else(|e| wrong(e.to_string()))?;
        if zip.entries.len() > MAX_ENTRIES {
            return limit(format!("{} files", zip.entries.len()));
        }
        let mut names = HashSet::new();
        let mut total = 0;
        for entry in &zip.entries {
            if !path::is_safe(&entry.name) || !names.insert(&entry.name) {
                return wrong(format!("the file {:?} may not be in a document", entry.name));
            }
            total += entry.size;
            if entry.size > MAX_ENTRY || total > MAX_TOTAL {
                return limit(format!("the file {:?}", entry.name));
            }
        }
        let mut package = Self { zip, types: HashMap::new(), assets: RefCell::default(), asset_bytes: Cell::default() };
        let known =
            package.read("mimetype")?.and_then(|name| Suffix::of_type(pyext::strip(str::from_utf8(&name).ok()?)));
        let manifest = package.xml("META-INF/manifest.xml")?;
        let entries = manifest.iter().flat_map(Element::descendants).filter(|e| e.is(MANIFEST, "file-entry"));
        for entry in entries {
            let get = |name| entry.attr_ns(MANIFEST, name).filter(|value| !value.is_empty());
            if let (Some(name), Some(kind)) = (get("full-path"), get("media-type")) {
                package.types.insert(name.into(), kind.into());
            }
        }
        let known = known.or_else(|| Suffix::of_type(package.types.get("/")?));
        if known.is_some_and(|known| known != suffix) {
            return wrong("the document is of another kind");
        }
        if manifest.is_some_and(|root| root.has_descendant(MANIFEST, "encryption-data")) {
            return wrong("Encrypted ODF documents are not supported");
        }
        let Some(content) = package.xml("content.xml")? else { return wrong("the document has no content") };
        Ok((package, content))
    }

    /// Reads a file. `None` if there is none, or it is damaged.
    fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
        if !self.zip.has(name) {
            return Ok(None);
        }
        match self.zip.read(name) {
            Ok(data) => Ok(Some(data)),
            Err(Error::Limit(why)) => limit(why),
            Err(e @ Error::Packing(_)) => Err(e),
            Err(_) => Ok(None),
        }
    }

    pub fn picture(&self, name: &str) -> Result<Option<Vec<u8>>> {
        let data = self.read(name)?;
        if let Some(data) = &data
            && self.assets.borrow_mut().insert(name.into())
        {
            self.asset_bytes.set(self.asset_bytes.get() + data.len());
            if self.asset_bytes.get() > MAX_ASSETS {
                return limit("its pictures".into());
            }
        }
        Ok(data)
    }

    /// Reads a file as XML. `None` if there is none, or it is damaged.
    pub fn xml(&self, name: &str) -> Result<Option<Element>> {
        let Some(data) = self.read(name)? else { return Ok(None) };
        let options = xml::Options { keeps_entities: true, ..xml::Options::default() };
        let Ok(document) = xml::read(&data, options) else { return Ok(None) };
        if !is_usual(&document.root, 1) {
            return Ok(None);
        }
        if document.has_doctype {
            return wrong(format!("DTD is not allowed in {name:?}"));
        }
        if document.root.descendants().count() >= MAX_NODES {
            return limit(format!("the elements of {name:?}"));
        }
        Ok(Some(document.root))
    }

    pub fn kind_of(&self, name: &str) -> Option<&str> {
        self.types.get(name).map(String::as_str)
    }
}

/// The element with what the document itself says.
pub fn body(content: &Element, suffix: Suffix) -> Result<&Element> {
    let body = content.descendants().find(|e| e.is(OFFICE, "body"));
    match body.and_then(|body| body.child(OFFICE, suffix.body())) {
        Some(body) => Ok(body),
        None => wrong(format!("content.xml has no office:{} body", suffix.body())),
    }
}

/// The file in the package that a link in another one leads to.
pub fn resolve(link: &str, from: &str) -> Option<String> {
    let link = pyext::unquote(pyext::strip(link));
    if link.is_empty() || link.starts_with('#') {
        return None;
    }
    let url = Url::split(&link).filter(|url| url.scheme.is_empty() && url.place.is_empty())?;
    let name = path::normalize(&path::join(path::folder(from), &url.path.replace('\\', "/")));
    let is_inside = !["", ".", ".."].contains(&name.as_str()) && !name.starts_with("../") && !name.starts_with('/');
    is_inside.then_some(name)
}

/// The main part of an object that is a document of its own.
pub fn resolve_object(link: &str, from: &str) -> Option<String> {
    let name = resolve(link, from)?;
    Some(if name.ends_with(".xml") { name } else { format!("{name}/content.xml") })
}

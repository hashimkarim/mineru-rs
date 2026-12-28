//! The files of a book: which there are, and in what order they are read.

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use pack::{Zip, path};
use pyext::unquote;
use pyext::url::Url;
use xml::Element;

use crate::tree::{Id, Tree};
use crate::{Error, Result, html};

const MIME: &str = "application/epub+zip";
const MAX_TOTAL: usize = 512 << 20;
const MAX_ENTRY: u64 = 128 << 20;
const MAX_ENTRIES: usize = 100_000;
const MAX_ASSETS: usize = 128 << 20;
const MAX_NODES: usize = 2_000_000;
const MAX_DEPTH: usize = 256;

/// A file in the order of reading.
pub struct Item {
    pub path: String,
    pub is_svg: bool,
}

struct Listed {
    path: Option<String>,
    media_type: String,
    fallback: Option<String>,
}

struct Files<'a> {
    zip: Zip<'a>,
    encrypted: HashSet<String>,
}

pub struct Package<'a> {
    files: Files<'a>,
    pub opf: Element,
    items: Vec<Listed>,
    /// `None` for a file of a kind that cannot be read.
    pub spine: Vec<Option<Item>>,
    /// The pictures that were read, and their size together.
    assets: RefCell<HashSet<String>>,
    asset_bytes: Cell<usize>,
}

fn wrong<T>(why: &str) -> Result<T> {
    Err(Error::Unusable(format!("the book is damaged: {why}")))
}

/// The name of the first element, whatever follows, and whether the document
/// declares entities. `None` if something else stands before it.
fn first_tag(data: &[u8]) -> Option<(String, bool)> {
    let text = match data {
        [0xff, 0xfe, ..] | [b'<', 0, ..] => encoding_rs::UTF_16LE.decode(data).0,
        [0xfe, 0xff, ..] | [0, b'<', ..] => encoding_rs::UTF_16BE.decode(data).0,
        _ => encoding_rs::UTF_8.decode(data).0,
    };
    let mut rest = text.trim_start_matches([' ', '\t', '\r', '\n']);
    let mut has_entities = false;
    loop {
        let after = if let Some(comment) = rest.strip_prefix("<!--") {
            comment.split_once("-->")?.1
        } else if let Some(instruction) = rest.strip_prefix("<?") {
            instruction.split_once("?>")?.1
        } else if let Some(doctype) = rest.strip_prefix("<!DOCTYPE") {
            let end = doctype.find('>')?;
            if doctype[..end].contains('[') {
                let (inner, after) = doctype.split_once(']')?;
                has_entities = inner.contains("<!ENTITY");
                after.split_once('>')?.1
            } else {
                &doctype[end + 1..]
            }
        } else {
            break;
        };
        rest = after.trim_start_matches([' ', '\t', '\r', '\n']);
    }
    let name = pyext::re!(r"\A<(?:[^\W\d][\w.\-]*:)?([^\W\d][\w.\-]*)").captures(rest)?;
    Some((name[1].to_string(), has_entities))
}

/// Reads XML. The depth is what `lxml` allows.
fn parse(data: &[u8]) -> Option<xml::Document> {
    fn is_deep(element: &Element, left: usize) -> bool {
        left == 0 || element.elements().any(|child| is_deep(child, left - 1))
    }
    let document = xml::read(data, xml::Options { keeps_entities: true, ..xml::Options::default() }).ok()?;
    (!is_deep(&document.root, MAX_DEPTH)).then_some(document)
}

/// The file that a link leads to, and the place in it. Such names cannot lead
/// out of the book.
fn resolve(zip: &Zip, href: &str, from: &str) -> Option<(String, Option<String>)> {
    let href = pyext::strip(href);
    let url = Url::split(href).filter(|url| !href.is_empty() && url.scheme.is_empty() && url.place.is_empty())?;
    let start = if url.path.starts_with('/') { "" } else { path::folder(from) };
    let mut parts: Vec<String> = start.split('/').filter(|part| !part.is_empty()).map(str::to_string).collect();
    for part in url.path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop()?;
            }
            _ => {
                let part = unquote(part);
                if ["", ".", ".."].contains(&part.as_str()) || part.contains(['/', '\\', '\0']) {
                    return None;
                }
                parts.push(part);
            }
        }
    }
    let name = if url.path.is_empty() { from.to_string() } else { parts.join("/") };
    let fragment = (!url.fragment.is_empty()).then(|| unquote(&url.fragment));
    zip.has(&name).then_some((name, fragment))
}

fn encrypted_files(zip: &Zip) -> Result<HashSet<String>> {
    const NAME: &str = "META-INF/encryption.xml";
    if !zip.has(NAME) {
        return Ok(HashSet::new());
    }
    let Some(document) = parse(&zip.read(NAME)?).filter(|document| !document.has_doctype) else {
        return wrong("which files are encrypted is not clear");
    };
    let names = document.root.descendants().filter(|e| &*e.name == "CipherReference");
    let names = names.filter_map(|e| resolve(zip, e.attr("URI")?, ""));
    Ok(names.map(|(name, _)| name).collect())
}

impl Files<'_> {
    fn read_needed(&self, name: &str) -> Result<Vec<u8>> {
        if self.encrypted.contains(name) {
            return wrong(&format!("{name:?} is encrypted"));
        }
        self.zip.read(name).map_err(|e| Error::Unusable(e.to_string()))
    }

    /// Reads a file of the package itself, which must be right.
    fn read_xml(&self, name: &str) -> Result<Element> {
        let document = parse(&self.read_needed(name)?).filter(|document| !document.has_doctype);
        match document {
            Some(document) if document.root.descendants().count() <= MAX_NODES => Ok(document.root),
            _ => wrong(&format!("{name:?} cannot be used")),
        }
    }
}

impl<'a> Package<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self> {
        if data.len() > MAX_TOTAL {
            return wrong("it is too large");
        }
        let zip = Zip::open(data).map_err(|e| Error::Unusable(e.to_string()))?;
        pack::check_entries(&zip, MAX_ENTRY, MAX_TOTAL as u64, MAX_ENTRIES)?;
        let files = Files { encrypted: encrypted_files(&zip)?, zip };
        if files.zip.has("mimetype") {
            let mime = files.read_needed("mimetype")?;
            if !mime.is_ascii() || pyext::strip(&String::from_utf8_lossy(&mime)) != MIME {
                return wrong("it names another format");
            }
        }
        let container = files.read_xml("META-INF/container.xml")?;
        let lists = container.descendants().filter(|e| &*e.name == "rootfile");
        let mut lists = lists.filter_map(|e| resolve(&files.zip, e.attr("full-path")?, ""));
        let Some((name, _)) = lists.next() else { return wrong("its list of files is missing") };
        let mut out = Self {
            opf: files.read_xml(&name)?,
            files,
            items: Vec::new(),
            spine: Vec::new(),
            assets: RefCell::default(),
            asset_bytes: Cell::new(0),
        };
        out.read_lists(&name)?;
        Ok(out)
    }

    fn read_lists(&mut self, name: &str) -> Result<()> {
        let attr = |element: &Element, name: &str| pyext::strip(element.attr(name).unwrap_or_default()).to_string();
        let mut by_id: HashMap<String, usize> = HashMap::new();
        for element in self.opf.descendants().filter(|e| &*e.name == "item") {
            let (id, href) = (attr(element, "id"), attr(element, "href"));
            let fallback = Some(attr(element, "fallback")).filter(|id| !id.is_empty());
            if id.is_empty() || href.is_empty() || by_id.contains_key(&id) {
                continue;
            }
            let path = resolve(&self.files.zip, &href, name).map(|(path, _)| path);
            if path.is_some() || fallback.is_some() {
                by_id.insert(id, self.items.len());
                self.items.push(Listed { path, media_type: pyext::casefold(&attr(element, "media-type")), fallback });
            }
        }
        let Some(spine) = self.opf.descendants().find(|e| &*e.name == "spine") else {
            return wrong("the order of reading is missing");
        };
        for element in spine.elements().filter(|e| &*e.name == "itemref") {
            let mut id = Some(attr(element, "idref"));
            let mut seen = HashSet::new();
            let mut found = None;
            while let Some(at) = id.take().filter(|id| !id.is_empty()).and_then(|id| by_id.get(&id)) {
                let item = &self.items[*at];
                let is_svg = item.media_type == "image/svg+xml";
                let is_text = ["application/xhtml+xml", "text/html"].contains(&item.media_type.as_str());
                if let Some(path) = item.path.as_ref().filter(|_| is_svg || is_text) {
                    found = Some(Item { path: path.clone(), is_svg });
                } else if seen.insert(at) {
                    id = item.fallback.clone();
                }
            }
            self.spine.push(found);
        }
        if self.spine.is_empty() { wrong("the order of reading is empty") } else { Ok(()) }
    }

    pub fn resolve(&self, href: &str, from: &str) -> Option<(String, Option<String>)> {
        resolve(&self.files.zip, href, from)
    }

    /// Reads a file, unless it is damaged. Encrypted ones are an error.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
        if self.files.encrypted.contains(name) {
            return wrong(&format!("{name:?} is encrypted"));
        }
        match self.files.zip.read(name) {
            Ok(data) => Ok(Some(data)),
            Err(e @ Error::Packing(_)) => Err(e),
            Err(_) => Ok(None),
        }
    }

    pub fn read_asset(&self, name: &str) -> Result<Option<Vec<u8>>> {
        let data = self.read(name)?;
        if let Some(data) = &data
            && self.assets.borrow_mut().insert(name.into())
        {
            self.asset_bytes.set(self.asset_bytes.get() + data.len());
            if self.asset_bytes.get() > MAX_ASSETS {
                return wrong("its pictures are too large");
            }
        }
        Ok(data)
    }

    /// The kind of a file by the book's list.
    pub fn media_type(&self, name: &str) -> Option<&str> {
        let item = self.items.iter().find(|item| item.path.as_deref() == Some(name))?;
        Some(item.media_type.as_str()).filter(|media_type| !media_type.is_empty())
    }

    pub fn read_xml(&self, name: &str) -> Result<Option<(Tree, Id)>> {
        let Some(data) = self.read(name)? else { return Ok(None) };
        let Some(document) = parse(&data).filter(|document| !document.has_entities) else { return Ok(None) };
        let mut tree = Tree::default();
        let root = tree.import(&document.root);
        check_size(&tree, root)?;
        Ok(Some((tree, root)))
    }

    /// Reads a file with text. What is wrong as XML is read as HTML.
    pub fn read_xhtml(&self, name: &str) -> Result<Option<(Tree, Id)>> {
        let Some(data) = self.read(name)? else { return Ok(None) };
        let is_usable =
            |document: &xml::Document| pyext::casefold(&document.root.name) == "html" && !document.has_entities;
        if let Some(document) = parse(&data) {
            if !is_usable(&document) {
                return Ok(None);
            }
            let mut tree = Tree::default();
            let root = tree.import(&document.root);
            check_size(&tree, root)?;
            return Ok(Some((tree, root)));
        }
        match first_tag(&data) {
            Some((name, has_entities)) if pyext::casefold(&name) == "html" && !has_entities => {}
            Some(_) => return Ok(None),
            None if data.is_empty() || data[0] == 0 => return Ok(None),
            // Python fails for the whole book if a file has no element at all.
            None => return wrong(&format!("{name:?} has no elements")),
        }
        let Some((tree, root)) = html::parse(&data, None) else { return Ok(None) };
        check_size(&tree, root)?;
        Ok((tree.name(root) == "html").then_some((tree, root)))
    }
}

fn check_size(tree: &Tree, root: Id) -> Result<()> {
    fn is_deep(tree: &Tree, id: Id, left: usize) -> bool {
        left == 0 || tree.children(id).any(|child| is_deep(tree, child, left - 1))
    }
    if tree.len() > MAX_NODES && tree.all(root).count() > MAX_NODES || is_deep(tree, root, MAX_DEPTH) {
        return wrong("a file has too many elements");
    }
    Ok(())
}

//! Web pages saved with their pictures and styles in one file (MHTML).

use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Picture};
use blocks::document::Properties;
use pyext::unquote;
use pyext::url::{self, Url};

use crate::mime::{self, Body, Message};
use crate::page::{self, Source};
use crate::tree::{Id, Tree};
use crate::{Error, Result};

pub use crate::mime::is_archive;

const MAX_BYTES: usize = 256 << 20;
const MAX_DECODED: usize = 256 << 20;
const MAX_PARTS: usize = 4096;
const MAX_DEPTH: usize = 32;
const PAGES: &[&str] = &["text/html", "application/xhtml+xml"];

fn wrong<T>(why: &str) -> Result<T> {
    Err(Error::Unusable(format!("the web archive is damaged: {why}")))
}

/// The parts that a page in a container can see; `outer` is the container
/// around it.
#[derive(Default)]
struct Scope {
    outer: Option<usize>,
    places: HashMap<String, usize>,
    ids: HashMap<String, usize>,
}

pub struct Archive<'a> {
    parts: Vec<&'a Message<'a>>,
    scopes: Vec<Scope>,
    /// The scope of the page.
    scope: usize,
    root: &'a Message<'a>,
    uri: String,
    decoded: RefCell<HashSet<usize>>,
    decoded_bytes: Cell<usize>,
    pictures: RefCell<HashMap<usize, Option<Picture>>>,
    sheets: RefCell<HashMap<usize, Option<String>>>,
}

fn content_id(text: &str) -> &str {
    let text = pyext::strip(text);
    let text = text.strip_prefix('<').unwrap_or(text);
    text.strip_suffix('>').unwrap_or(text)
}

/// Joins addresses. Pages without one get one that is only used here.
fn resolve(base: &str, reference: &str) -> Option<String> {
    url::join(if base.is_empty() { "https://mhtml.invalid/" } else { base }, pyext::strip(reference))
}

fn check(message: &Message, depth: usize, count: &mut usize) -> Result<()> {
    *count += 1;
    if *count > MAX_PARTS || depth > MAX_DEPTH {
        return Err(Error::Limit("the web archive has too many parts".into()));
    }
    let is_container = message.media_type().starts_with("multipart/");
    match &message.body {
        Body::Parts(parts) if !message.is_damaged => parts.iter().try_for_each(|part| check(part, depth + 1, count)),
        Body::Message => wrong("it holds messages"),
        _ if is_container => wrong("a boundary is missing"),
        _ => Ok(()),
    }
}

/// The page itself, below the containers that lead to it.
fn find_root<'a>(message: &'a Message<'a>, path: &mut Vec<&'a Message<'a>>) -> Result<()> {
    path.push(message);
    let kind = message.media_type();
    if PAGES.contains(&kind.as_str()) {
        return Ok(());
    }
    let Body::Parts(parts) = &message.body else { return wrong("it holds no page") };
    let next = match kind.as_str() {
        "multipart/related" => match message.parameter("start") {
            None => parts.first(),
            Some(start) => {
                let mut found = parts.iter().filter(|part| content_id(&part.text("content-id")) == content_id(&start));
                found.next().filter(|_| found.next().is_none())
            }
        },
        "multipart/alternative" => parts.iter().rev().find(|part| {
            let kind = part.media_type();
            PAGES.contains(&kind.as_str()) || kind == "multipart/related" || kind == "multipart/alternative"
        }),
        _ => None,
    };
    next.map_or_else(|| wrong("it holds no page"), |part| find_root(part, path))
}

impl<'a> Archive<'a> {
    fn new(message: &'a Message<'a>) -> Result<Self> {
        if message.media_type() != "multipart/related" {
            return wrong("it is not of the kind multipart/related");
        }
        check(message, 1, &mut 0)?;
        let mut path = Vec::new();
        find_root(message, &mut path)?;
        let outer = message.text("snapshot-content-location");
        let uri = path.iter().map(|part| part.text("content-location")).filter(|place| !place.is_empty());
        let uri = uri.into_iter().try_fold(outer.clone(), |uri, place| url::join(&uri, &place));
        let Some(uri) = uri else { return wrong("its address is wrong") };
        let mut out = Self {
            parts: Vec::new(),
            scopes: vec![Scope::default()],
            scope: 0,
            root: path[path.len() - 1],
            uri,
            decoded: RefCell::default(),
            decoded_bytes: Cell::new(0),
            pictures: RefCell::default(),
            sheets: RefCell::default(),
        };
        out.index(message, 0, &outer, true)?;
        Ok(out)
    }

    fn index(&mut self, message: &'a Message<'a>, mut scope: usize, base: &str, is_outermost: bool) -> Result<()> {
        let mut place = message.text("content-location");
        let is_root = std::ptr::eq(message, self.root);
        let mut uri = base.to_string();
        if !place.is_empty() {
            match url::join(base, &place) {
                Some(joined) => uri = joined,
                None => place.clear(),
            }
        }
        if is_root {
            uri = self.uri.clone();
        }
        if let Body::Parts(parts) = &message.body {
            if message.media_type() == "multipart/related" {
                let outer = (!is_outermost).then_some(scope);
                scope = self.scopes.len();
                self.scopes.push(Scope { outer, ..Scope::default() });
            }
            return parts.iter().try_for_each(|part| self.index(part, scope, &uri, false));
        }
        if !place.is_empty() {
            let joined = match is_root {
                true => resolve("", &uri),
                false => resolve(if base.is_empty() { &self.uri } else { base }, &place),
            };
            let Some(joined) = joined else { return wrong("the address of a part is wrong") };
            uri = joined;
        } else {
            uri.clear();
        }
        if is_root {
            self.scope = scope;
        }
        let number = self.parts.len();
        self.parts.push(message);
        let id = content_id(&message.text("content-id")).to_string();
        let scope = &mut self.scopes[scope];
        for (names, name) in [(&mut scope.places, uri), (&mut scope.ids, id)] {
            if !name.is_empty() && names.insert(name, number).is_some() {
                return wrong("two parts have the same name");
            }
        }
        Ok(())
    }

    /// The part that a link in the page means.
    pub fn find(&self, reference: &str, base: &str) -> Option<usize> {
        let reference = pyext::strip(reference);
        let id = (Url::split(reference)?.scheme == "cid").then(|| content_id(&unquote(&reference[4..])).to_string());
        let base = if base.is_empty() { self.uri.clone() } else { resolve(&self.uri, base)? };
        let place = resolve(&base, reference)?;
        let whole = place.split('#').next().unwrap_or_default();
        let mut scope = Some(&self.scopes[self.scope]);
        while let Some(now) = scope {
            let found = match &id {
                Some(id) => now.ids.get(id).or_else(|| now.places.get(reference)),
                None => now.places.get(&place).or_else(|| now.places.get(whole)),
            };
            if found.is_some() {
                return found.copied();
            }
            scope = now.outer.map(|outer| &self.scopes[outer]);
        }
        None
    }

    /// The content of a part. `None` if it is damaged.
    fn decode(&self, number: usize) -> Result<Option<Vec<u8>>> {
        let Ok(data) = self.parts[number].decode() else { return Ok(None) };
        if self.decoded.borrow_mut().insert(number) {
            self.decoded_bytes.set(self.decoded_bytes.get() + data.len());
            if self.decoded_bytes.get() > MAX_DECODED {
                return Err(Error::Limit("the parts of the web archive are too large".into()));
            }
        }
        Ok(Some(data))
    }

    /// The picture in a part, made by `read` when it is first needed.
    pub fn picture(&self, number: usize, read: impl Fn(&[u8]) -> Result<Option<Picture>>) -> Result<Option<Picture>> {
        if let Some(known) = self.pictures.borrow().get(&number) {
            return Ok(known.clone());
        }
        let picture = self.decode(number)?.map_or(Ok(None), |data| read(&data))?;
        self.pictures.borrow_mut().insert(number, picture.clone());
        Ok(picture)
    }

    /// The stylesheet in a part. `charge` counts its bytes.
    pub fn stylesheet(&self, number: usize, charge: impl Fn(usize) -> Result<()>) -> Result<Option<String>> {
        if let Some(known) = self.sheets.borrow().get(&number) {
            return Ok(known.clone());
        }
        let part = self.parts[number];
        let mut css = None;
        if let Some(data) = self.decode(number)?.filter(|_| part.media_type() == "text/css") {
            charge(data.len())?;
            let charset = part.charset();
            let data = match charset {
                None => data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&data),
                Some(_) => &data,
            };
            css = Some(mime::decode_text(data, charset.as_deref()));
        }
        self.sheets.borrow_mut().insert(number, css.clone());
        Ok(css)
    }

    /// Gives pictures whose file is not here another one that is, from the
    /// choice that the page offers.
    pub fn choose_pictures(&self, tree: &mut Tree, body: Id, base: &str) {
        let images: Vec<Id> = tree.all(body).filter(|id| tree.name(*id) == "img").collect();
        for image in images {
            let source = tree.attr(image, "src").unwrap_or_default();
            let is_data = pyext::casefold(pyext::strip(source)).starts_with("data:");
            if is_data || self.find(source, base).is_some() {
                continue;
            }
            let around = tree.ancestors(image).find(|id| tree.name(*id) == "picture");
            let mut sources: Vec<Id> =
                around.iter().flat_map(|id| tree.all(*id)).filter(|id| tree.name(*id) == "source").collect();
            sources.push(image);
            let chosen = sources.into_iter().find_map(|id| {
                let names = tree.attr(id, "srcset").unwrap_or_default().split(',');
                let mut names = names.filter_map(|name| pyext::split_ws(name).next());
                names.find(|name| self.find(name, base).is_some()).map(str::to_string)
            });
            if let Some(chosen) = chosen {
                tree.set(image, "src", chosen);
            }
        }
    }
}

/// Reads a saved page: what it says about itself and its blocks.
pub fn convert(data: &[u8]) -> Result<(Properties, Vec<Block>)> {
    with_page(data, |page, source, archive, subject| page::convert_saved(page, source, Some(archive), subject))
}

/// What the page says about itself, and the subject of the message.
pub fn describe(data: &[u8]) -> Result<Properties> {
    with_page(data, |page, source, _, subject| {
        let mut out = page::describe(page, source)?;
        out.title = out.title.or(subject);
        Ok(out)
    })
}

fn with_page<T>(data: &[u8], act: impl Fn(&[u8], &Source, &Archive, Option<String>) -> Result<T>) -> Result<T> {
    if data.len() > MAX_BYTES {
        return Err(Error::Limit("the web archive is too large".into()));
    }
    let message = mime::parse(data)?;
    let archive = Archive::new(&message)?;
    let number = archive.parts.iter().position(|part| std::ptr::eq(*part, archive.root));
    let Some(page) = number.map_or(Ok(None), |number| archive.decode(number))? else {
        return wrong("the page cannot be read");
    };
    let subject = pyext::strip(&message.text("subject")).to_string();
    let uri = Some(archive.uri.clone()).filter(|uri| !uri.is_empty());
    let source = Source { uri, folder: None, encoding: archive.root.charset() };
    act(&page, &source, &archive, Some(subject).filter(|subject| !subject.is_empty()))
}

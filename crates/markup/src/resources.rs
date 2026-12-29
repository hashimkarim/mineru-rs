//! Links, pictures and stylesheets of an HTML file. Files are only read from
//! the folder of the page and below; nothing is loaded from elsewhere.

use std::cell::RefCell;
use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::path::{Component, Path, PathBuf};

use blocks::block::Picture;
use pyext::unquote;
use pyext::url::{self, LINK_SCHEMES, Local, Url, safe_link};

use crate::anchors::Anchors;
use crate::mhtml::Archive;
use crate::page::Source;
use crate::project::{Context, Found};
use crate::tree::Id;
use crate::{Error, Result};

const MAX_IMAGE: usize = 20 << 20;
const MAX_IMAGES: usize = 128 << 20;
const MAX_CSS: usize = 5 << 20;
const MAX_ALL_CSS: usize = 20 << 20;

#[derive(Default)]
struct State {
    image_bytes: usize,
    css_bytes: usize,
    files: HashMap<PathBuf, Picture>,
    uris: HashMap<String, Picture>,
    /// The first limit that was passed.
    limit: Option<Error>,
}

pub struct Resources<'a> {
    /// The files that were saved with the page.
    archive: Option<&'a Archive<'a>>,
    /// Where the page is from.
    uri: String,
    /// What the page says that links start from.
    base: String,
    /// The same, if it is on the web.
    web_base: Option<String>,
    /// The folder with files and the one that names start from.
    folders: Option<(PathBuf, PathBuf)>,
    anchors: Anchors,
    state: RefCell<State>,
}

/// The path without `..` and links to other folders. It need not exist.
fn real_path(path: &Path) -> PathBuf {
    let mut out = PathBuf::from("/");
    for part in path.components() {
        match part {
            // A drive of Windows
            Component::Prefix(_) => out = part.as_os_str().into(),
            Component::RootDir => out.push(part),
            Component::Normal(name) => {
                out.push(name);
                if let Ok(real) = pyext::path::real(&out) {
                    out = real;
                }
            }
            Component::ParentDir => {
                out.pop();
            }
            _ => {}
        }
    }
    out
}

fn is_local(url: &Url) -> bool {
    url.scheme.is_empty() && url.place.is_empty() && !url.path.starts_with('/') && !url.path.contains('\\')
}

fn web_base(uri: &str, base: &str) -> Option<String> {
    let is_web = |url: &str| Url::split(url).map(|url| ["http", "https"].contains(&url.scheme.as_str()));
    let out = if is_web(base)? {
        base.to_string()
    } else if is_web(uri)? {
        url::join(uri, base)?
    } else {
        return None;
    };
    (is_web(&out)? && Url::split(&out)?.has_host()).then_some(out)
}

fn local_base(root: &Path, base: &str) -> PathBuf {
    let find = || {
        let url = Url::split(base).filter(is_local)?;
        let path = unquote(&url.path);
        if path.is_empty() {
            return None;
        }
        let path = real_path(&root.join(path));
        let folder = if base.ends_with('/') { path } else { path.parent()?.to_path_buf() };
        folder.starts_with(root).then_some(folder)
    };
    find().unwrap_or_else(|| root.to_path_buf())
}

/// What makes two addresses the same page.
fn identity(url: &Url) -> (String, String, String, String) {
    let path = if url.path.is_empty() && ["http", "https"].contains(&url.scheme.as_str()) { "/" } else { &url.path };
    (url.scheme.clone(), pyext::casefold(&url.place), unquote(path), url.query.clone())
}

/// Reads a file, but not much more than `limit` bytes.
fn read_start(path: &Path, limit: usize) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    File::open(path).ok()?.take(limit as u64 + 1).read_to_end(&mut out).ok()?;
    Some(out)
}

impl<'a> Resources<'a> {
    pub fn new(source: &Source, base: Option<&str>, archive: Option<&'a Archive<'a>>) -> Self {
        let uri = pyext::strip(source.uri.as_deref().unwrap_or_default()).to_string();
        let base = pyext::strip(base.unwrap_or_default()).to_string();
        let folders = source.folder.as_ref().map(|folder| {
            let root = real_path(folder);
            let start = local_base(&root, &base);
            (root, start)
        });
        let web_base = web_base(&uri, &base);
        Self { archive, uri, base, web_base, folders, anchors: Anchors::default(), state: RefCell::default() }
    }

    pub fn set_anchors(&mut self, anchors: Anchors) {
        self.anchors = anchors;
    }

    /// The first limit that a picture or a stylesheet passed.
    pub fn check(&self) -> Result<()> {
        self.state.borrow().limit.clone().map_or(Ok(()), Err)
    }

    fn stop(&self, why: &str) {
        self.state.borrow_mut().limit.get_or_insert_with(|| Error::Unusable(why.into()));
    }

    /// The place in this page that a link leads to.
    pub fn fragment(&self, href: &str) -> Option<String> {
        let href = safe_link(href, &["file", "http", "https"], Local::ALL)?;
        let place = |fragment: &str| {
            let fragment = pyext::strip(&unquote(fragment)).to_string();
            (!fragment.is_empty()).then_some(fragment)
        };
        if let Some(fragment) = href.strip_prefix('#')
            && (self.base.is_empty() || self.base.starts_with('#'))
        {
            return place(fragment);
        }
        if self.uri.is_empty() {
            return None;
        }
        let source = Url::split(&self.uri)?;
        let target = Url::split(&url::join(&url::join(&self.uri, &self.base)?, &href)?)?;
        place(&target.fragment).filter(|_| identity(&target) == identity(&source))
    }

    fn internal(&self, fragment: &str) -> Option<String> {
        let fragment = pyext::strip(fragment.strip_prefix('#').unwrap_or(fragment));
        self.anchors.target(fragment).map(|anchor| format!("#{anchor}"))
    }

    /// The path of a file that a page may use.
    fn local_path(&self, source: &str) -> Option<PathBuf> {
        let (root, base) = self.folders.as_ref()?;
        let path = unquote(&Url::split(source).filter(is_local)?.path);
        let goes_up = Path::new(&path).components().any(|part| part == Component::ParentDir);
        if path.is_empty() || path.contains('\0') || goes_up {
            return None;
        }
        Some(real_path(&base.join(path))).filter(|path| path.starts_with(root))
    }

    fn web_picture(&self, source: &str) -> Option<String> {
        if !Url::split(source)?.scheme.is_empty() {
            return url::picture_link(source);
        }
        url::picture_link(&url::join(self.web_base.as_ref()?, source)?)
    }

    fn charge(&self, bytes: usize) {
        let mut state = self.state.borrow_mut();
        state.image_bytes += bytes;
        if state.image_bytes > MAX_IMAGES {
            state.limit.get_or_insert_with(|| Error::Unusable("the pictures are too large together".into()));
        }
    }

    fn file_picture(&self, source: &str) -> Option<Picture> {
        let path = self.local_path(source).filter(|path| path.is_file())?;
        if let Some(picture) = self.state.borrow().files.get(&path) {
            return Some(picture.clone());
        }
        let data = read_start(&path, MAX_IMAGE)?;
        if data.len() > MAX_IMAGE {
            self.stop("a picture is too large");
            return None;
        }
        let is_svg = path.extension().is_some_and(|extension| extension.eq_ignore_ascii_case("svg"));
        let picture = if is_svg || media::looks_like_svg(&data) {
            media::svg_to_png(&data, None)?
        } else {
            media::recognize(&data)?
        };
        self.charge(data.len());
        self.state.borrow_mut().files.insert(path, picture.clone());
        Some(picture)
    }

    fn saved_picture(&self, source: &str) -> Option<Picture> {
        let archive = self.archive?;
        let read = |data: &[u8]| {
            if data.len() > MAX_IMAGE {
                return Err(Error::Unusable("a picture is too large".into()));
            }
            let is_svg = media::looks_like_svg(data);
            let picture = if is_svg { media::svg_to_png(data, None) } else { media::recognize(data) };
            if picture.is_some() {
                self.charge(data.len());
            }
            Ok(picture)
        };
        archive.picture(archive.find(source, &self.base)?, read).unwrap_or_else(|e| {
            self.state.borrow_mut().limit.get_or_insert(e);
            None
        })
    }

    fn uri_picture(&self, uri: &str) -> Option<Picture> {
        if let Some(picture) = self.state.borrow().uris.get(uri) {
            return Some(picture.clone());
        }
        let is_too_large = |len: usize, limit: usize| {
            if len > limit {
                self.stop("a picture is too large");
            }
            len > limit
        };
        if is_too_large(pyext::len(uri), MAX_IMAGE * 2) {
            return None;
        }
        let read = media::read_uri(uri)?;
        if is_too_large(read.data.len(), MAX_IMAGE) {
            return None;
        }
        let bytes = read.data.len();
        let picture = if media::extension(&read.format) == "svg" { media::svg_to_png(&read.data, None)? } else { read };
        self.charge(bytes);
        self.state.borrow_mut().uris.insert(uri.into(), picture.clone());
        Some(picture)
    }

    pub fn charge_css(&self, bytes: usize) -> Result<()> {
        let mut state = self.state.borrow_mut();
        state.css_bytes += bytes;
        if bytes > MAX_CSS || state.css_bytes > MAX_ALL_CSS {
            return Err(Error::Unusable("the stylesheets are too large".into()));
        }
        Ok(())
    }

    pub fn stylesheet(&self, href: &str) -> Result<Option<String>> {
        if let Some(archive) = self.archive {
            let part = archive.find(href, &self.base);
            return part.map_or(Ok(None), |part| archive.stylesheet(part, |bytes| self.charge_css(bytes)));
        }
        let Some(path) = self.local_path(href).filter(|path| path.is_file()) else { return Ok(None) };
        let Some(data) = read_start(&path, MAX_CSS) else { return Ok(None) };
        self.charge_css(data.len())?;
        let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&data);
        Ok(Some(String::from_utf8_lossy(data).into_owned()))
    }
}

impl Context for Resources<'_> {
    fn link(&self, href: &str) -> Option<String> {
        let mut href = pyext::strip(href).to_string();
        if let Some(base) = &self.web_base
            && href.starts_with("//")
        {
            href = url::join(base, &href)?;
        }
        if let Some(internal) = self.fragment(&href).and_then(|fragment| self.internal(&fragment)) {
            return Some(internal);
        }
        let href = safe_link(&href, LINK_SCHEMES, Local::ALL)?;
        if href.starts_with('#') {
            if self.base.is_empty() {
                return self.internal(&href);
            }
            let target = url::join(&url::join(&self.uri, &self.base)?, &href)?;
            return safe_link(&target, LINK_SCHEMES, Local::ALL);
        }
        let url = Url::split(&href)?;
        if !url.scheme.is_empty() {
            return Some(href);
        }
        if let Some(base) = &self.web_base {
            return safe_link(&url::join(base, &href)?, LINK_SCHEMES, Local::NONE);
        }
        if let Some((root, _)) = &self.folders
            && !url.path.is_empty()
            && !url.path.starts_with('/')
        {
            let path = self.local_path(&href)?;
            let below = path.strip_prefix(root).ok()?.to_str()?;
            let path = if below.is_empty() { "." } else { below }.to_string();
            let url = Url { path, query: url.query, fragment: url.fragment, ..Url::default() };
            return safe_link(&url.join_parts(), LINK_SCHEMES, Local::BELOW);
        }
        safe_link(&href, LINK_SCHEMES, Local::BELOW)
    }

    fn picture(&self, source: &str, alt: &str) -> Option<Found> {
        let source = pyext::strip(source);
        let mut found = Found { alt: alt.into(), ..Found::default() };
        if source.is_empty() {
        } else if pyext::casefold(source).starts_with("data:") {
            found.picture = self.uri_picture(source);
        } else if let Some(picture) = self.saved_picture(source) {
            found.picture = Some(picture);
        } else {
            found.url = self.web_picture(source);
            if found.url.is_none() {
                found.picture = self.file_picture(source);
            }
        }
        Some(found)
    }

    fn heading_anchor(&self, id: Id) -> Option<&str> {
        self.anchors.heading(id)
    }

    fn heading_label(&self, anchor: &str) -> Option<&str> {
        self.anchors.label(anchor)
    }

    fn note_anchor(&self, id: Id) -> Option<&str> {
        self.anchors.note(id)
    }
}

//! OFD files, the Chinese format for documents with fixed pages, as blocks: the
//! port of `analyzers/native/ofd` of DocVortex.

mod font;
mod geometry;
mod image;
mod lines;
mod order;
mod package;
mod path;
mod resources;
mod scene;
mod table;
mod text;
mod vector;

use blocks::block::{Block, Picture};
use blocks::document::{Properties, values};
use pyext::log::Logger;

pub use pack::{Error, Result};
use package::{Package, child, find, text as text_of};

const LOG: Logger = Logger("ofd");
const MAX_PAGES: usize = 10_000;

fn wrong<T>(why: impl Into<String>) -> Result<T> {
    Err(Error::Unusable(why.into()))
}

/// Python has no special error for files with more than it reads.
fn limit<T>(what: &str) -> Result<T> {
    wrong(format!("OFD resource limit exceeded: {what}"))
}

/// The blocks of each page.
pub fn convert(data: &[u8]) -> Result<Vec<Vec<Block>>> {
    let package = Package::open(data)?;
    let mut scenes = scene::Builder::new(&package).build()?;
    for scene in scenes.iter_mut().filter(|scene| scene.is_drawing) {
        match vector::draw(scene) {
            Ok(Some(png)) => {
                package.charge(png.len())?;
                let picture = Some(Picture { format: "png".into(), data: png.into() });
                scene.images.push(image::Image { bbox: scene.page, picture, order: 0 });
            }
            Ok(None) => {}
            Err(vector::Error::Unsupported(why)) => LOG.warning(&format!("a page cannot be drawn: {why}")),
            Err(vector::Error::Fatal(e)) => return Err(e),
        }
        scene.paths = Vec::new();
    }
    order::pages(scenes)
}

/// What the file says about its documents. The first that says anything counts.
pub fn properties(data: &[u8]) -> Result<Properties> {
    let package = Package::open(data)?;
    let root = package.root()?;
    let documents = package.documents(&root)?;
    let first = |name: &str| {
        let found = documents.iter().filter_map(|document| child(document.info?, name));
        found.map(|element| text_of(Some(element))).find(|value| !value.is_empty())
    };
    let mut keywords = Vec::new();
    let mut page_count = 0;
    for document in &documents {
        if keywords.is_empty()
            && let Some(listed) = document.info.and_then(|info| child(info, "Keywords"))
        {
            let each = listed.elements().filter(|element| &*element.name == "Keyword");
            let each: Vec<String> = each.map(|element| text_of(Some(element))).collect();
            keywords = values(each.iter().map(String::as_str));
            if keywords.is_empty() {
                keywords = values([text_of(Some(listed)).as_str()]);
            }
        }
        let root = package.xml(&document.part)?;
        let pages = find(&root, "Pages").into_iter().flat_map(|pages| pages.elements());
        page_count += pages.filter(|page| &*page.name == "Page").count();
        if page_count > MAX_PAGES {
            return limit("max_page_count");
        }
    }
    let all = |value: Option<String>| values(value.as_deref());
    let mut out = Properties::default();
    let mut when = |name| first(name).and_then(|value| out.date(&value));
    let clean = |name| first(name).and_then(|value| blocks::document::text(&value));
    let creator = first("Creator").map(|creator| match first("CreatorVersion") {
        Some(version) => format!("{creator} {version}"),
        None => creator,
    });
    let (created_at, modified_at) = (when("CreationDate"), when("ModDate"));
    Ok(Properties {
        page_count: Some(page_count),
        page_count_kind: Some("physical"),
        title: clean("Title"),
        authors: all(first("Author")),
        subject: clean("Subject"),
        keywords,
        description: clean("Abstract"),
        identifiers: all(first("DocID")),
        creator_application: creator.and_then(|creator| blocks::document::text(&creator)),
        created_at,
        modified_at,
        ..out
    })
}

//! Books in the format EPUB: each file in the order of reading is a page.

mod package;

use std::cell::RefCell;
use std::collections::HashMap;

use blocks::block::{Block, Content, Kind, Picture};
use blocks::document::{Properties, text};
use blocks::span::{self, Span};
use pyext::log::Logger;
use pyext::url::{LINK_SCHEMES, Local, safe_link};

use self::package::Package;
use crate::anchors::{self, Anchors, Policy, element_id, visible_line};
use crate::project::{BLOCKS, Context, Found, HEADINGS, Projector, SKIPPED};
use crate::style::Stylesheet;
use crate::tree::{Id, Tree};
use crate::{Error, Result, html};

const LOG: Logger = Logger("epub");
const NOTE_TYPES: [&str; 3] = ["footnote", "endnote", "rearnote"];
const NOTE_ROLES: [&str; 2] = ["doc-footnote", "doc-endnote"];
/// What stands for a link until all places in the book are known.
const PENDING: &str = "#epub-pending-";

/// Without the quotation marks that some books have around a type.
fn unquoted(text: &str) -> &str {
    let text = pyext::strip(text);
    let mut chars = text.chars();
    let (Some(first), Some(last)) = (chars.next(), chars.next_back()) else { return text };
    let inner = chars.as_str();
    let is_pair = matches!((first, last), ('"', '"') | ('\'', '\'') | ('“', '”') | ('‘', '’'));
    if is_pair && !inner.contains([first, last]) { pyext::strip(inner) } else { text }
}

/// What kind of note an element is by its type or role.
fn note_kind(tree: &Tree, id: Id) -> Option<&'static str> {
    if tree.name(id) != "li" && !BLOCKS.contains(&tree.name(id)) {
        return None;
    }
    let mut types = Vec::new();
    for value in anchors::types(tree, id) {
        let value = pyext::casefold(unquoted(value));
        types.extend(pyext::split_ws(&value).map(|word| unquoted(word).to_string()));
    }
    let roles = crate::formula::words(tree, id, "role");
    let of_type = NOTE_TYPES.into_iter().find(|kind| types.iter().any(|word| word == kind));
    of_type.or_else(|| NOTE_ROLES.into_iter().find(|kind| roles.iter().any(|word| word == kind)))
}

fn has_text(tree: &Tree, id: Id) -> bool {
    const OTHERS: &[&str] = &["figure", "math", "ol", "pre", "svg", "table", "ul", "img", "image"];
    let shows = |text: &str| !pyext::strip(text).is_empty();
    shows(tree.text(id))
        || tree.nodes(id).any(|child| {
            let name = tree.name(child);
            let is_other = SKIPPED.contains(&name) || OTHERS.contains(&name) || HEADINGS.contains(&name);
            shows(tree.tail(child))
                || if tree.is_element(child) {
                    !is_other && has_text(tree, child)
                } else {
                    !tree.entity(child).is_empty()
                }
        })
}

/// Names in books.
struct Book;

impl Policy for Book {
    const PREFIX: &'static str = "epub";
    const IS_XHTML: bool = true;

    fn heading_identity(tree: &Tree, id: Id, number: usize) -> String {
        format!("{}-{number}", element_id(tree, id).unwrap_or("heading"))
    }

    fn note_identity(tree: &Tree, id: Id, number: usize) -> String {
        let kind = note_kind(tree, id).unwrap_or("note");
        format!("note-{kind}-{}-{number}", element_id(tree, id).unwrap_or("anonymous"))
    }

    fn is_note(tree: &Tree, id: Id, sheet: &Stylesheet) -> bool {
        note_kind(tree, id).is_some() && has_text(tree, id) && !visible_line::<Self>(tree, id, sheet).is_empty()
    }
}

/// A file with text, read and searched for names.
struct Chapter {
    tree: Tree,
    root: Id,
    sheet: Stylesheet,
    anchors: Anchors,
}

impl Chapter {
    fn new(package: &Package, path: &str, tree: Tree, root: Id, has_names: bool) -> Result<Self> {
        let mut sheet = Stylesheet::default();
        for id in tree.all(root) {
            if tree.name(id) == "style" {
                sheet.add(&tree.full_text(id));
            } else if tree.name(id) == "link"
                && crate::formula::words(&tree, id, "rel").iter().any(|word| word == "stylesheet")
                && let Some((path, _)) = package.resolve(tree.attr(id, "href").unwrap_or_default(), path)
                && let Some(css) = package.read(&path)?
            {
                sheet.add(&String::from_utf8_lossy(css.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&css)));
            }
        }
        let anchors = if has_names { Anchors::new::<Book>(&tree, root, &sheet, path) } else { Anchors::default() };
        Ok(Self { tree, root, sheet, anchors })
    }
}

/// Where a link in the book leads: a file, and an `id` in it.
type Place = (String, Option<String>);

#[derive(Default)]
struct State {
    /// The names of places that are neither headings nor notes.
    texts: HashMap<(String, String), String>,
    pending: Vec<Place>,
    pictures: HashMap<String, Option<Picture>>,
    /// Why the book cannot be converted.
    error: Option<Error>,
}

struct Reader<'a> {
    package: &'a Package<'a>,
    chapters: HashMap<(String, bool), Chapter>,
    state: RefCell<State>,
}

impl Reader<'_> {
    fn target(&self, (path, fragment): &Place) -> Option<String> {
        let chapter = self.chapters.get(&(path.clone(), false))?;
        let Some(fragment) = fragment else { return chapter.anchors.start.clone() };
        let known = chapter.anchors.target(fragment).map(str::to_string);
        known.or_else(|| self.state.borrow().texts.get(&(path.clone(), fragment.clone())).cloned())
    }

    /// Names the blocks where an `id` stands that has no name yet.
    fn name_texts(&self, path: &str, chapter: &Chapter, blocks: &mut [Block]) {
        let mut places: HashMap<usize, usize> = HashMap::new();
        for (at, block) in blocks.iter().enumerate().filter(|(_, block)| block.kind == Kind::Text) {
            for source in &block.hints.sources {
                places.entry(*source).or_insert(at);
            }
        }
        for id in chapter.tree.all(chapter.root) {
            let Some(at) = places.get(&id.number()) else { continue };
            let Some(fragment) = element_id(&chapter.tree, id) else { continue };
            if self.target(&(path.into(), Some(fragment.into()))).is_none() {
                let anchor = &mut blocks[*at].anchor;
                let anchor =
                    anchor.get_or_insert_with(|| anchors::name(Book::PREFIX, path, &format!("text-{fragment}")));
                self.state.borrow_mut().texts.insert((path.into(), fragment.into()), anchor.clone());
            }
        }
    }

    fn convert(&self, path: &str, is_svg: bool) -> Vec<Block> {
        let Some(chapter) = self.chapters.get(&(path.into(), is_svg)) else { return Vec::new() };
        let context = InBook { reader: self, path, chapter };
        let mut projector = Projector::new(&chapter.tree, &context, &chapter.sheet);
        if is_svg {
            return projector.convert_svg(chapter.root);
        }
        projector.notes_sources = true;
        let Some(body) = chapter.tree.all(chapter.root).find(|id| chapter.tree.name(*id) == "body") else {
            return Vec::new();
        };
        let mut blocks = projector.convert(body);
        if projector.has_wrong_styles.get() {
            LOG.warning(&format!("{path:?} has text that is both raised and lowered, so it is left out"));
            return Vec::new();
        }
        self.name_texts(path, chapter, &mut blocks);
        blocks
    }

    fn read_picture(&self, path: &str) -> Result<Option<Picture>> {
        let extension = path.rsplit_once('.').map(|(_, extension)| pyext::casefold(extension));
        let own = || match extension.unwrap_or_default().as_str() {
            "bmp" => "image/bmp",
            "gif" => "image/gif",
            "jpeg" | "jpg" => "image/jpeg",
            "png" => "image/png",
            "tif" | "tiff" => "image/tiff",
            "webp" => "image/webp",
            "svg" => "image/svg+xml",
            _ => "",
        };
        let kind = self.package.media_type(path).unwrap_or_else(own);
        let Some(format) = kind.strip_prefix("image/") else { return Ok(None) };
        let Some(data) = self.package.read_asset(path)? else { return Ok(None) };
        Ok(if format == "svg+xml" { media::svg_to_png(&data, None) } else { media::named(format, data) })
    }

    fn picture(&self, path: &str) -> Option<Picture> {
        if let Some(known) = self.state.borrow().pictures.get(path) {
            return known.clone();
        }
        let read = self.read_picture(path);
        let mut state = self.state.borrow_mut();
        let picture = read.unwrap_or_else(|e| {
            state.error.get_or_insert(e);
            None
        });
        state.pictures.insert(path.into(), picture.clone());
        picture
    }
}

/// What a file of a book knows about the others.
struct InBook<'a> {
    reader: &'a Reader<'a>,
    path: &'a str,
    chapter: &'a Chapter,
}

impl Context for InBook<'_> {
    fn link(&self, href: &str) -> Option<String> {
        let outside = safe_link(href, LINK_SCHEMES, Local::NONE);
        if outside.is_some() {
            return outside;
        }
        let place = self.reader.package.resolve(&safe_link(href, &[], Local::BELOW)?, self.path)?;
        if let Some(anchor) = self.reader.target(&place) {
            return Some(format!("#{anchor}"));
        }
        let mut state = self.reader.state.borrow_mut();
        state.pending.push(place);
        Some(format!("{PENDING}{}", state.pending.len() - 1))
    }

    fn picture(&self, source: &str, alt: &str) -> Option<Found> {
        let place = self.reader.package.resolve(source, self.path);
        let picture = place.and_then(|(path, _)| self.reader.picture(&path));
        Some(Found { picture, url: None, alt: alt.into() })
    }

    fn heading_anchor(&self, id: Id) -> Option<&str> {
        self.chapter.anchors.heading(id)
    }

    fn heading_label(&self, anchor: &str) -> Option<&str> {
        self.reader.chapters.values().find_map(|chapter| chapter.anchors.label(anchor))
    }

    fn note_anchor(&self, id: Id) -> Option<&str> {
        self.chapter.anchors.note(id)
    }
}

/// Where links lead that were met before the place had a name.
struct Links(HashMap<String, Option<String>>);

impl Links {
    fn finish_spans(&self, spans: &mut Vec<Span>) {
        let mut is_changed = false;
        for span in std::mem::take(spans) {
            match span {
                Span::Link { url, content } => match self.0.get(&url) {
                    Some(Some(target)) => spans.push(Span::Link { url: target.clone(), content }),
                    Some(None) => {
                        spans.extend(content);
                        is_changed = true;
                    }
                    None => spans.push(Span::Link { url, content }),
                },
                span => spans.push(span),
            }
        }
        if is_changed {
            *spans = span::normalize(std::mem::take(spans));
        }
    }

    fn finish_table(&self, table: &mut String) {
        if !table.contains(PENDING) {
            return;
        }
        let page = format!("<html><body>{table}</body></html>");
        let Some((mut tree, root)) = html::parse(page.as_bytes(), Some(crate::encoding::Coding::Utf8)) else { return };
        let Some(body) = tree.all(root).find(|id| tree.name(*id) == "body") else { return };
        let mut opened = Vec::new();
        let links: Vec<Id> = tree.all(body).filter(|id| tree.name(*id) == "a").collect();
        for id in links {
            match self.0.get(tree.attr(id, "href").unwrap_or_default()) {
                Some(Some(target)) => tree.set(id, "href", target.as_str()),
                Some(None) => opened.push(id),
                None => {}
            }
        }
        table.clear();
        tree.nodes(body).for_each(|id| html::write(&tree, id, &opened, table));
    }

    fn finish(&self, blocks: &mut [Block]) {
        for block in blocks {
            match &mut block.content {
                Content::Spans(spans) => self.finish_spans(spans),
                Content::Blocks(blocks) => self.finish(blocks),
                Content::Plain(text) if block.kind == Kind::Table => self.finish_table(text),
                Content::Plain(_) => {}
            }
        }
    }
}

fn properties(package: &Package) -> Properties {
    const DC: &str = "http://purl.org/dc/elements/1.1/";
    let mut out =
        Properties { page_count: Some(package.spine.len()), page_count_kind: Some("spine"), ..Properties::default() };
    let mut damage = Properties::default();
    let mut read_date = |value: Option<String>| value.and_then(|value| damage.date(&value));
    for element in package.opf.descendants() {
        let value = text(&element.full_text());
        if element.ns.as_deref() == Some(DC) {
            match &*element.name {
                "title" => out.title = out.title.or(value),
                "description" => out.description = out.description.or(value),
                "publisher" => out.publisher = out.publisher.or(value),
                "creator" => out.authors.extend(value),
                "language" => out.languages.extend(value),
                "identifier" => out.identifiers.extend(value),
                "subject" => {
                    out.keywords.extend(value.clone());
                    out.subject = out.subject.or(value);
                }
                "date" => match element.attr_ns("http://www.idpf.org/2007/opf", "event") {
                    Some("creation") => out.created_at = out.created_at.or_else(|| read_date(value)),
                    Some("modification") => out.modified_at = out.modified_at.or_else(|| read_date(value)),
                    _ => {}
                },
                _ => {}
            }
        }
        if &*element.name == "meta" {
            let names = ["property", "name"].into_iter().filter_map(|name| element.attr(name));
            let name = names.into_iter().find(|name| !name.is_empty()).unwrap_or_default();
            let value = element.attr("content").and_then(text).or_else(|| text(&element.full_text()));
            match pyext::casefold(name).as_str() {
                "keywords" | "keyword" => out.keywords.extend(value),
                "dcterms:modified" => out.modified_at = read_date(value).or(out.modified_at),
                "dcterms:created" => out.created_at = read_date(value).or(out.created_at),
                "generator" => out.creator_application = out.creator_application.or(value),
                _ => {}
            }
        }
    }
    out.damage = damage.damage;
    out
}

/// What a book says about itself.
pub fn describe(data: &[u8]) -> Result<Properties> {
    Ok(properties(&Package::open(data)?))
}

/// Reads a book: what it says about itself, and the blocks of each file.
pub fn convert(data: &[u8]) -> Result<(Properties, Vec<Vec<Block>>)> {
    let package = Package::open(data)?;
    let mut reader = Reader { package: &package, chapters: HashMap::new(), state: RefCell::default() };
    // Python reads a file each time that it stands in the order of reading.
    for item in package.spine.iter().flatten() {
        let key = (item.path.clone(), item.is_svg);
        if reader.chapters.contains_key(&key) {
            continue;
        }
        let read = if item.is_svg { package.read_xml(&item.path)? } else { package.read_xhtml(&item.path)? };
        match read {
            Some((tree, root)) => {
                let chapter = Chapter::new(&package, &item.path, tree, root, !item.is_svg)?;
                reader.chapters.insert(key, chapter);
            }
            None => LOG.warning(&format!("{:?} cannot be read, so it is left out", item.path)),
        }
    }
    if reader.chapters.is_empty() {
        return Err(Error::Unusable("no file of the book can be read".into()));
    }
    let mut pages: Vec<Vec<Block>> = Vec::new();
    for item in &package.spine {
        pages.push(item.as_ref().map_or_else(Vec::new, |item| reader.convert(&item.path, item.is_svg)));
        if let Some(error) = reader.state.borrow_mut().error.take() {
            return Err(error);
        }
    }
    let pending = std::mem::take(&mut reader.state.borrow_mut().pending);
    let links = pending
        .iter()
        .enumerate()
        .map(|(number, place)| (format!("{PENDING}{number}"), reader.target(place).map(|anchor| format!("#{anchor}"))));
    let links = Links(links.collect());
    pages.iter_mut().for_each(|blocks| links.finish(blocks));
    Ok((properties(&package), pages))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn types_may_have_quotation_marks() {
        assert_eq!(unquoted(" “footnote” "), "footnote");
        assert_eq!(unquoted("\"a\" \"b\""), "\"a\" \"b\"");
        assert_eq!(unquoted("'"), "'");
    }
}

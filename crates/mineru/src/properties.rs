//! What a PDF says about itself: the port of DocVortex's
//! `document/pdf/metadata.py`.

use blocks::document::{Properties, text, values};
use pdfdoc::Document;
use pdfobj::Object;
use pyext::log::Logger;
use xml::{Element, Node};

const LOG: Logger = Logger("mineru");

const RDF: &str = "http://www.w3.org/1999/02/22-rdf-syntax-ns#";
const DC: &str = "http://purl.org/dc/elements/1.1/";
const PDF: &str = "http://ns.adobe.com/pdf/1.3/";
const XMP: &str = "http://ns.adobe.com/xap/1.0/";
const XML: &str = "http://www.w3.org/XML/1998/namespace";
/// XMP longer than this is not read.
const MOST_XMP: usize = 5_000_000;

/// The entries of the document information and, for what is missing there,
/// the XMP of the file.
pub fn read(document: &Document) -> Properties {
    let info = |key: &str| document.info(key);
    let mut properties = Properties {
        title: text(&info("Title")),
        authors: values([info("Author").as_str()]),
        subject: text(&info("Subject")),
        keywords: values([info("Keywords").as_str()]),
        creator_application: text(&info("Creator")),
        producer_application: text(&info("Producer")),
        page_count: Some(document.page_count()),
        page_count_kind: Some("physical"),
        ..Properties::default()
    };
    properties.created_at = properties.date(&info("CreationDate"));
    properties.modified_at = properties.date(&info("ModDate"));
    let Some(file) = document.file() else {
        properties.damage.push("the objects of the file cannot be read".into());
        return properties;
    };
    let Some(root) = file.get_dict(&file.trailer, "Root") else { return properties };
    properties.languages = match root.raw("Lang") {
        Some(Object::Array(items)) => {
            let items: Vec<String> = items.iter().filter_map(string).collect();
            values(items.iter().map(String::as_str))
        }
        Some(value) => values(string(value).as_deref()),
        None => Vec::new(),
    };
    let Some(Object::Stream(stream)) = file.get(&root, "Metadata") else { return properties };
    let Some(data) = file.decode(&stream).filter(|data| data.len() <= MOST_XMP) else { return properties };
    match xml::parse(&data) {
        Ok(xmp) => fill(&mut properties, &xmp),
        Err(e) => {
            LOG.warning(&format!("the XMP of the file cannot be read: {e}"));
            properties.damage.push(format!("XMP: {e}"));
        }
    }
    properties
}

/// A string or a name of a PDF as text.
fn string(value: &Object) -> Option<String> {
    let wide = |unit: fn([u8; 2]) -> u16, data: &[u8]| {
        let units: Vec<u16> = data.as_chunks().0.iter().map(|c| unit(*c)).collect();
        String::from_utf16_lossy(&units)
    };
    match value {
        Object::Name(name) => Some(format!("/{}", String::from_utf8_lossy(name))),
        Object::Str(data) => Some(match &data[..] {
            [0xfe, 0xff, rest @ ..] => wide(u16::from_be_bytes, rest),
            [0xff, 0xfe, rest @ ..] => wide(u16::from_le_bytes, rest),
            [0xef, 0xbb, 0xbf, rest @ ..] => String::from_utf8_lossy(rest).into_owned(),
            data => String::from_utf8_lossy(data).into_owned(),
        }),
        _ => None,
    }
}

/// The elements in an element, in the order of the text.
fn inside(element: &Element) -> Vec<&Element> {
    let mut out = Vec::new();
    let mut open: Vec<&Element> = element.elements().collect();
    open.reverse();
    while let Some(next) = open.pop() {
        out.push(next);
        let at = open.len();
        open.extend(next.elements());
        open[at..].reverse();
    }
    out
}

fn find<'a>(element: &'a Element, ns: &str, name: &str) -> Vec<&'a Element> {
    inside(element).into_iter().filter(|e| e.is(ns, name)).collect()
}

fn own_text(element: &Element) -> String {
    element.children.iter().filter_map(|n| if let Node::Text(t) = n { Some(t.as_str()) } else { None }).collect()
}

/// Something that XMP says about the file itself: its value as an attribute,
/// or the element that holds it.
enum Entry<'a> {
    Value(&'a str),
    Element(&'a Element),
}

struct Xmp<'a>(Vec<&'a Element>);

impl<'a> Xmp<'a> {
    fn entries(&self, ns: &str, name: &str) -> Vec<Entry<'a>> {
        let mut out = Vec::new();
        for description in &self.0 {
            out.extend(description.attr_ns(ns, name).map(Entry::Value));
            out.extend(find(description, ns, name).into_iter().map(Entry::Element));
        }
        out
    }

    fn single(&self, ns: &str, name: &str) -> Option<String> {
        self.entries(ns, name).first().map(|entry| match entry {
            Entry::Value(value) => value.to_string(),
            Entry::Element(element) => own_text(element),
        })
    }

    /// The items of lists of the first of these kinds that there is.
    fn list(&self, name: &str, kinds: &[&str]) -> Vec<String> {
        let mut out = Vec::new();
        for entry in self.entries(DC, name) {
            // Python reads nothing if one of them is an attribute.
            let Entry::Element(element) = entry else { return Vec::new() };
            let lists = kinds.iter().map(|kind| find(element, RDF, kind)).find(|lists| !lists.is_empty());
            match lists {
                Some(lists) => out.extend(lists.into_iter().flat_map(|l| find(l, RDF, "li")).map(own_text)),
                None => out.push(own_text(element)),
            }
        }
        out
    }

    /// The text in the main language, or else in the first one.
    fn text(&self, name: &str) -> Option<String> {
        let mut found: Vec<(String, String)> = Vec::new();
        let mut put = |language: &str, value: String| match found.iter_mut().find(|(l, _)| l == language) {
            Some(entry) => entry.1 = value,
            None => found.push((language.to_string(), value)),
        };
        for entry in self.entries(DC, name) {
            let Entry::Element(element) = entry else { return None };
            let choices = find(element, RDF, "Alt");
            for item in choices.iter().flat_map(|choice| find(choice, RDF, "li")) {
                put(item.attr_ns(XML, "lang").unwrap_or_default(), own_text(item));
            }
            if choices.is_empty() {
                put("x-default", own_text(element));
            }
        }
        let main = found.iter().find(|(l, value)| l == "x-default" && !value.is_empty());
        main.or(found.first()).and_then(|(_, value)| text(value))
    }
}

fn fill(properties: &mut Properties, root: &Element) {
    let mut all = inside(root);
    all.insert(0, root);
    let Some(rdf) = all.iter().find(|e| e.is(RDF, "RDF")) else { return };
    let descriptions = find(rdf, RDF, "Description");
    let xmp =
        Xmp(descriptions.into_iter().filter(|d| d.attr_ns(RDF, "about").unwrap_or_default().is_empty()).collect());
    let list = |name: &str, kinds: &[&str]| values(xmp.list(name, kinds).iter().map(String::as_str));
    let single = |ns: &str, name: &str| xmp.single(ns, name).and_then(|value| text(&value));
    let p = properties;
    p.title = p.title.take().or_else(|| xmp.text("title"));
    if p.authors.is_empty() {
        p.authors = list("creator", &["Seq", "Bag"]);
    }
    p.subject = p.subject.take().or_else(|| list("subject", &["Bag"]).into_iter().next());
    if p.keywords.is_empty() {
        p.keywords = single(PDF, "Keywords").map_or_else(|| list("subject", &["Bag"]), |value| vec![value]);
    }
    p.description = xmp.text("description");
    if p.languages.is_empty() {
        p.languages = list("language", &["Bag"]);
    }
    p.identifiers = single(DC, "identifier").into_iter().collect();
    p.publisher = list("publisher", &["Bag"]).into_iter().next();
    p.creator_application = p.creator_application.take().or_else(|| single(XMP, "CreatorTool"));
    p.producer_application = p.producer_application.take().or_else(|| single(PDF, "Producer"));
    let first_date = |p: &mut Properties, name: &str| {
        all.iter().find_map(|element| {
            let value = if element.is(XMP, name) { element.text() } else { None };
            p.date(value.as_deref().or(element.attr_ns(XMP, name))?)
        })
    };
    if p.created_at.is_none() {
        p.created_at = first_date(p, "CreateDate");
    }
    if p.modified_at.is_none() {
        p.modified_at = first_date(p, "ModifyDate");
    }
}

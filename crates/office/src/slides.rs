//! PowerPoint files as blocks: the port of `analyzers/native/office/pptx`.

mod lists;
mod pictures;
mod shapes;
mod text;
mod titles;

use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Content, Kind};
use blocks::span::Span;
use pack::{Zip, path};
use pyext::log::Logger;
use xml::tree::{Node, Tree};
use xml::{Element, Node as Item};

use crate::package::{Package, Parts, Relations, Rules, Target, relative};
use crate::{Error, Pages, Result, int, wrong};
use pictures::Resources;
use shapes::{Flat, Form, Shape, Transform};
use text::Frame;
use titles::Made;

const LOG: Logger = Logger("office");
const P: &str = "http://schemas.openxmlformats.org/presentationml/2006/main";
const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
const A: &str = "http://schemas.openxmlformats.org/drawingml/2006/main";
const C: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const MC: &str = "http://schemas.openxmlformats.org/markup-compatibility/2006";
const WORD: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";

macro_rules! kind {
    ($name:literal) => {
        concat!("application/vnd.openxmlformats-officedocument.presentationml.", $name, "+xml")
    };
}

const MAIN: &str = kind!("presentation.main");
const MACRO: &str = "application/vnd.ms-powerpoint.presentation.macroEnabled.main+xml";
const SLIDE: &str = kind!("slide");
const LAYOUT: &str = kind!("slideLayout");
const MASTER: &str = kind!("slideMaster");
const NOTES: &str = kind!("notesSlide");
const CHART: &str = "application/vnd.openxmlformats-officedocument.drawingml.chart+xml";
/// The parts that are read as XML when the file is opened.
const READ: &[&str] = &[
    MAIN,
    MACRO,
    kind!("template.main"),
    kind!("slideshow.main"),
    "application/vnd.openxmlformats-package.core-properties+xml",
    kind!("notesMaster"),
    NOTES,
    SLIDE,
    LAYOUT,
    MASTER,
    CHART,
];

/// A file is first read as it is.
static AS_IS: Rules = Rules {
    translates: false,
    drops_lost: true,
    prepare: std::convert::identity,
    strict: &[],
    types: &[],
    repair: std::convert::identity,
    is_optional: |_, _, _| false,
};

static REPAIRED: Rules = Rules {
    translates: true,
    drops_lost: true,
    prepare: with_word_namespace,
    strict: &[("http://purl.oclc.org/ooxml/drawingml/chart", C), ("http://purl.oclc.org/ooxml/presentationml/main", P)],
    types: &[
        ("officeDocument", MAIN),
        ("slide", SLIDE),
        ("slideMaster", MASTER),
        ("slideLayout", LAYOUT),
        ("notesSlide", NOTES),
        ("notesMaster", kind!("notesMaster")),
        ("theme", "application/vnd.openxmlformats-officedocument.theme+xml"),
    ],
    repair: without_content_parts,
    is_optional: |name, error, _: Option<&HashSet<String>>| {
        name.starts_with("ppt/media/") && matches!(error, Error::Corrupted(_))
    },
};

/// Declares the prefix `w` if it is only used.
fn with_word_namespace(data: Vec<u8>) -> Vec<u8> {
    let has = |part: &[u8]| data.windows(part.len()).any(|window| window == part);
    if !has(b"w:") || has(b"xmlns:w=") {
        return data;
    }
    let is_start =
        |at: &usize| data[*at] == b'<' && matches!(data.get(at + 1), Some(c) if c.is_ascii_alphabetic() || *c == b'_');
    let Some(root) = (0..data.len()).find(is_start) else { return data };
    let Some(end) = data[root..].iter().position(|c| *c == b'>') else { return data };
    let end = root + end;
    let at = if data[end - 1] == b'/' { end - 1 } else { end };
    let mut out = data[..at].to_vec();
    out.extend_from_slice(format!(" xmlns:w=\"{WORD}\"").as_bytes());
    out.extend_from_slice(&data[at..]);
    out
}

fn is_shape(node: &Item) -> bool {
    let names = ["sp", "grpSp", "graphicFrame", "cxnSp", "pic"];
    matches!(node, Item::Element(e) if names.iter().any(|name| e.is(P, name)))
}

/// Puts the usual shapes in place of ink, which few programs know.
fn without_content_parts(root: Element) -> Element {
    if root.has_descendant(P, "contentPart") { replace_content_parts(root) } else { root }
}

fn replace_content_parts(mut element: Element) -> Element {
    let mut children = Vec::with_capacity(element.children.len());
    for child in std::mem::take(&mut element.children) {
        let Item::Element(child) = child else {
            children.push(child);
            continue;
        };
        let is_ink = child.is(MC, "AlternateContent")
            && child.child(MC, "Choice").is_some_and(|choice| choice.child(P, "contentPart").is_some())
            && child.child(MC, "Fallback").is_some_and(|other| other.children.iter().any(is_shape));
        if !is_ink {
            children.push(Item::Element(replace_content_parts(child)));
            continue;
        }
        let other = child.children.into_iter().find_map(|node| match node {
            Item::Element(e) if e.is(MC, "Fallback") => Some(e.children),
            _ => None,
        });
        let shapes = other.unwrap_or_default().into_iter().filter(is_shape);
        children.extend(shapes.map(|node| match node {
            Item::Element(e) => Item::Element(replace_content_parts(e)),
            other => other,
        }));
    }
    element.children = children;
    element
}

/// The parts of a file that slides are made of.
struct File<'a> {
    package: &'a Package<'a>,
    parts: Parts,
    trees: HashMap<String, Tree>,
}

/// The shapes that a slide, a layout or a master shows.
fn tree(root: Node) -> Option<Node> {
    root.child(P, "cSld")?.child(P, "spTree")
}

impl<'a> File<'a> {
    fn open(package: &'a Package<'a>) -> Result<Self> {
        let parts = Parts::read(package)?;
        let mut trees = HashMap::new();
        for (name, _) in parts.iter().filter(|(_, part)| READ.contains(&part.kind.as_str())) {
            trees.insert(name.to_string(), Tree::from(package.xml(&name[1..])?));
        }
        if !parts.get(&parts.main).is_some_and(|main| [MAIN, MACRO].contains(&main.kind.as_str())) {
            return wrong("the main part is no presentation");
        }
        Ok(Self { package, parts, trees })
    }

    fn relations(&self, part: &str) -> &Relations {
        &self.parts.get(part).expect("the part is known").relations
    }

    fn kind(&self, part: &str) -> &str {
        self.parts.get(part).map_or("", |part| part.kind.as_str())
    }

    /// The only part of a kind that a part belongs to.
    fn upper(&self, part: &str, name: &str, kind: &str) -> Result<(&str, Node<'_>)> {
        match self.relations(part).only(name)? {
            Some(upper) if self.kind(upper) == kind => Ok((upper, self.trees[upper].root())),
            _ => wrong(format!("{part:?} has no {name}")),
        }
    }
}

/// A slide or its notes.
struct Page<'a> {
    file: &'a File<'a>,
    part: &'a str,
    is_notes: bool,
    layout: Option<Node<'a>>,
    master: Option<Node<'a>>,
    /// Slides get new names when a file is opened, which links to them show.
    names: &'a HashMap<&'a str, String>,
}

impl<'a> Page<'a> {
    fn root(&self) -> Node<'a> {
        self.file.trees[self.part].root()
    }

    fn relations(&self) -> &'a Relations {
        self.file.relations(self.part)
    }

    /// The part that a relation leads to.
    fn related(&self, id: &str) -> Option<&'a str> {
        self.relations().part(id)
    }

    /// Where a link leads to.
    fn address(&self, id: &str) -> Option<String> {
        let address = match &self.relations().get(id)?.target {
            Target::External(address) => address.clone()?,
            Target::Part(name) => relative(self.names.get(name.as_str()).unwrap_or(name), path::folder(self.part)),
        };
        Some(pyext::strip(&address).to_string()).filter(|address| !address.is_empty())
    }
}

/// The width and the height of the slides.
fn size(root: Node) -> Result<[f64; 2]> {
    let usual = [("cx", 9_144_000), ("cy", 6_858_000)];
    let Some(own) = root.child(P, "sldSz") else { return Ok(usual.map(|(_, usual)| usual as f64)) };
    let mut out = [0.0; 2];
    for (out, (name, usual)) in out.iter_mut().zip(usual) {
        let Some(value) = own.attr(name).and_then(int) else { return wrong("the slides have no size") };
        *out = if value == 0 { usual } else { value } as f64;
    }
    Ok(out)
}

/// Turns slides into blocks.
struct Reader<'a> {
    forms: shapes::Forms<'a>,
    resources: Resources<'a>,
    size: [f64; 2],
}

fn read(package: &Package) -> Result<Pages> {
    let file = File::open(package)?;
    let main = file.parts.main.as_str();
    let root = file.trees[main].root();
    if !root.is(P, "presentation") {
        return wrong("the main part has no presentation");
    }
    let size = size(root)?;
    let mut slides = Vec::new();
    for node in root.child(P, "sldIdLst").into_iter().flat_map(Node::elements) {
        let id = node.attr_ns(R, "id").filter(|_| node.is(P, "sldId"));
        let Some(part) = id.and_then(|id| file.relations(main).part(id)) else { return wrong("a slide is lost") };
        if file.kind(part) != SLIDE {
            return wrong(format!("{part:?} is no slide"));
        }
        slides.push(part);
    }
    let names = slides.iter().enumerate().map(|(i, part)| (*part, format!("/ppt/slides/slide{}.xml", i + 1)));
    let names: HashMap<&str, String> = names.collect();
    let mut reader = Reader { forms: shapes::Forms::default(), resources: Resources::new(&file), size };
    let mut has_begun = false;
    let mut pages = Vec::new();
    for part in slides {
        let layout = file.upper(part, "slideLayout", LAYOUT).ok();
        let master = layout.and_then(|(layout, _)| file.upper(layout, "slideMaster", MASTER).ok());
        let (layout, master) = (layout.map(|(_, root)| root), master.map(|(_, root)| root));
        let page = Page { file: &file, part, is_notes: false, layout, master, names: &names };
        let mut made = reader.slide(&page)?;
        let is_first = !made.is_empty() && !has_begun;
        has_begun |= !made.is_empty();
        if let Some(notes) = file.relations(part).only("notesSlide")? {
            if file.kind(notes) == NOTES {
                let page = Page { part: notes, is_notes: true, layout: None, master: None, ..page };
                reader.notes(&page, &mut made)?;
            } else {
                LOG.warning("the notes of a slide cannot be read");
            }
        }
        titles::find(&mut made);
        pages.push(made.into_iter().map(|made| made.finish(is_first)).collect());
    }
    Ok(pages)
}

impl<'a> Reader<'a> {
    fn slide(&mut self, page: &Page<'a>) -> Result<Vec<Made>> {
        let Some(tree) = tree(page.root()) else { return wrong("a slide has no shapes") };
        let mut shapes = Vec::new();
        self.flatten(page, shapes::inside(page, tree, true)?, Transform::default(), &mut shapes)?;
        let mut sorted = Vec::new();
        let mut tail = Vec::new();
        for (i, shape) in shapes.iter().enumerate() {
            let blocks = self.blocks(page, shape, &shapes[i + 1..])?;
            match shape.bbox {
                _ if blocks.is_empty() => {}
                Some(bbox) => sorted.push((bbox, blocks)),
                None => tail.extend(blocks),
            }
        }
        let boxes: Vec<_> = sorted.iter().map(|(bbox, _)| *bbox).collect();
        let mut out = Vec::new();
        for i in native::order::sort_shapes(&boxes) {
            out.append(&mut sorted[i].1);
        }
        out.extend(tail);
        Ok(out)
    }

    /// All shapes, those of groups in place of the groups.
    fn flatten(
        &mut self,
        page: &Page<'a>,
        shapes: Vec<Shape<'a>>,
        transform: Transform,
        out: &mut Vec<Flat<'a>>,
    ) -> Result<()> {
        for shape in shapes {
            if self.forms.of(page, &shape)? == Form::Group {
                let inner = transform.then(Transform::of_group(shape.node)?);
                self.flatten(page, shapes::inside(page, shape.node, false)?, inner, out)?;
            } else {
                out.push(Flat { bbox: shape.bbox(page).map(|bbox| transform.apply(bbox)), shape });
            }
        }
        Ok(())
    }

    fn blocks(&mut self, page: &Page<'a>, flat: &Flat<'a>, later: &[Flat<'a>]) -> Result<Vec<Made>> {
        let shape = &flat.shape;
        let plain = |kind, text| Made::from(Block::new(kind, None, Content::Plain(text)));
        let mut out = Vec::new();
        let form = self.forms.of(page, shape)?;
        if let Form::Embedded | Form::Linked = form {
            if shape.is_equation_object()? {
                let mut found = crate::formulas_of(shape.node);
                if found.is_empty() {
                    found.extend(self.resources.object_formula(page, shape, form == Form::Embedded)?);
                }
                out.extend(found.into_iter().map(|latex| plain(Kind::Equation, latex)));
                if out.is_empty() {
                    out.extend(self.resources.picture(page, shape)?.map(Made::from));
                }
            }
            return Ok(out);
        }
        let frame = Frame::new(page, shape.node);
        if shape.has(shapes::TABLE)? {
            out.push(plain(Kind::Table, text::table(page, &frame, shape.node)?));
        }
        if shape.has(shapes::CHART)? {
            let html = self.resources.chart(page, shape.node)?;
            out.extend(html.map(|html| plain(Kind::Chart, html)));
        }
        if form == Form::Picture {
            if let Some(latex) = self.resources.picture_formula(page, shape)? {
                out.push(plain(Kind::Equation, latex));
                return Ok(out);
            }
            if !flat.is_decoration(later, self.size) {
                out.extend(self.resources.picture(page, shape)?.map(Made::from));
            }
        }
        if shape.has_text_frame() {
            lists::text(page, &frame, shape, &mut out)?;
        }
        Ok(out)
    }

    fn notes(&mut self, page: &Page<'a>, out: &mut Vec<Made>) -> Result<()> {
        let Some(tree) = tree(page.root()) else { return wrong("notes have no shapes") };
        for shape in shapes::inside(page, tree, true)? {
            self.note(page, shape, out)?;
        }
        Ok(())
    }

    fn note(&mut self, page: &Page<'a>, shape: Shape<'a>, out: &mut Vec<Made>) -> Result<()> {
        let note = |spans| Made::from(Block::new(Kind::PageFootnote, None, Content::Spans(spans)));
        let formula = |latex| note(vec![Span::Equation { content: latex }]);
        match self.forms.of(page, &shape)? {
            Form::Group => {
                for shape in shapes::inside(page, shape.node, false)? {
                    self.note(page, shape, out)?;
                }
                return Ok(());
            }
            form @ (Form::Embedded | Form::Linked) => {
                if shape.is_equation_object()? {
                    let mut found = crate::formulas_of(shape.node);
                    if found.is_empty() {
                        found.extend(self.resources.object_formula(page, &shape, form == Form::Embedded)?);
                    }
                    if found.is_empty() {
                        found.extend(self.resources.picture_formula(page, &shape)?);
                    }
                    out.extend(found.into_iter().map(formula));
                }
                return Ok(());
            }
            Form::Picture => {
                if let Some(latex) = self.resources.picture_formula(page, &shape)? {
                    out.push(formula(latex));
                    return Ok(());
                }
            }
            Form::Other => {}
        }
        let is_marginal = |kind| ["sldImg", "sldNum", "dt", "ftr"].contains(&kind);
        if !shape.has_text() || shape.placeholder().is_some_and(|ph| ph.kind().is_ok_and(is_marginal)) {
            return Ok(());
        }
        let frame = Frame::new(page, shape.node);
        for paragraph in frame.paragraphs() {
            let spans = frame.spans(page, paragraph)?;
            if !spans.is_empty() {
                out.push(note(spans));
            }
        }
        Ok(())
    }
}

/// Python does not say that a file is damaged once it tried to repair it.
fn unusable(e: Error) -> Error {
    if let Error::Corrupted(why) = e { Error::Unusable(why) } else { e }
}

/// The blocks of each slide.
pub fn convert(data: &[u8]) -> Result<Pages> {
    let zip = Zip::open(data).map_err(unusable)?;
    match Package::open(&zip, &AS_IS).and_then(|package| read(&package)) {
        Err(e) if !matches!(e, Error::Limit(_)) => {
            LOG.warning(&format!("the file is repaired and read again: {e}"));
            read(&Package::open(&zip, &REPAIRED).map_err(unusable)?)
        }
        read => read,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repairs() {
        let data = b"<?xml version='1.0'?><!-- a --><p:a xmlns:p='x'/>".to_vec();
        assert_eq!(with_word_namespace(data.clone()), data);
        let data = b"<?xml version='1.0'?><!-- a --><p:a xmlns:p='x'><w:b/></p:a>".to_vec();
        let made = String::from_utf8(with_word_namespace(data)).unwrap();
        assert!(made.contains(&format!("<p:a xmlns:p='x' xmlns:w=\"{WORD}\"><w:b/>")), "{made}");
        let ink = format!(
            "<p:t xmlns:p='{P}' xmlns:m='{MC}'><m:AlternateContent><m:Choice><p:contentPart/></m:Choice>\
             <m:Fallback><p:pic/><p:sp/></m:Fallback></m:AlternateContent></p:t>"
        );
        let root = without_content_parts(xml::parse(ink.as_bytes()).unwrap());
        assert_eq!(root.elements().map(|e| e.name.to_string()).collect::<Vec<_>>(), ["pic", "sp"]);
    }
}

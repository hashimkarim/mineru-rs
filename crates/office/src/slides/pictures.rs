//! Pictures, charts and formulas of other programs in slides: the port of
//! `resources.py`.

use std::collections::HashMap;

use blocks::block::{Block, Content, Image, Kind, Picture};
use equations::Objects;
use equations::picture::Pictures;
use pyext::log::Logger;
use xml::tree::Node;

use super::shapes::Shape;
use super::{A, C, CHART, File, P, Page, R};
use crate::{Error, Result, chart, image, wrong};

const LOG: Logger = Logger("office");
const SVG: &str = "http://schemas.microsoft.com/office/drawing/2016/SVG/main";
const SVG_TYPE: &str = "image/svg+xml";
/// The types of parts that count as pictures without a relation of their own.
const PICTURES: &[&str] = &[
    "image/bmp",
    "image/gif",
    "image/jpeg",
    "image/jpg",
    "image/png",
    "image/tif",
    "image/tiff",
    "image/vnd.ms-photo",
    "image/x-emf",
    "image/x-tiff",
    "image/x-wmf",
];

/// A part that a shape shows, and its type.
type Source<'a> = (&'a str, &'a str);

/// Reads pictures and objects, and remembers what they were.
pub struct Resources<'a> {
    file: &'a File<'a>,
    objects: Objects,
    pictures: Pictures,
    made: HashMap<Source<'a>, Option<Picture>>,
}

fn blips<'a>(shape: Node<'a>, ns: &'static str, name: &'static str) -> impl Iterator<Item = Node<'a>> {
    shape.below().filter(move |node| node.is(ns, name))
}

fn relation<'a>(blip: Node<'a>, name: &str) -> Option<&'a str> {
    blip.attr_ns(R, name).filter(|id| !id.is_empty())
}

fn description(shape: Node) -> String {
    let texts = std::iter::once(shape).chain(shape.below()).filter(|node| node.name() == "cNvPr");
    let texts = texts.map(|node| pyext::strip(node.attr("descr").unwrap_or_default()));
    texts.into_iter().find(|text| !text.is_empty()).unwrap_or_default().to_string()
}

impl<'a> Resources<'a> {
    pub fn new(file: &'a File<'a>) -> Self {
        Self { file, objects: Objects::default(), pictures: Pictures::default(), made: HashMap::new() }
    }

    fn read(&self, part: &str) -> Result<Vec<u8>> {
        self.file.package.read(&part[1..])
    }

    /// The formula that an object of another program holds.
    pub fn object_formula(&mut self, page: &Page<'a>, shape: &Shape<'a>, is_embedded: bool) -> Result<Option<String>> {
        let Some(object) = shape.object() else { return Ok(None) };
        let is_icon = match object.attr("showAsIcon").map(str::to_lowercase).as_deref() {
            None | Some("0" | "false" | "off") => false,
            Some("1" | "true" | "on") => true,
            Some(_) => return wrong("an object is neither an icon nor none"),
        };
        if is_icon || !is_embedded {
            return Ok(None);
        }
        let mut latex = None;
        if let Some(part) = object.attr_ns(R, "id").and_then(|id| page.related(id)) {
            let program = object.attr("progId").unwrap_or_default();
            latex = self.objects.formula(&self.read(part)?, program).map_err(|limit| Error::Unusable(limit.0))?;
        }
        // Python names the shape where it says that it cannot be read.
        if latex.is_none() && shape.number().is_none() {
            return wrong("a shape has no number");
        }
        Ok(latex.filter(|latex| !latex.is_empty()))
    }

    /// The part with the picture of a shape.
    fn source(&self, page: &Page<'a>, shape: &Shape<'a>, with_svg: bool) -> Result<Option<Source<'a>>> {
        let svg = blips(shape.node, SVG, "svgBlip").filter(|_| with_svg);
        let id = svg.chain(blips(shape.node, A, "blip")).find_map(|blip| relation(blip, "embed"));
        if let Some(id) = id {
            if let Some(part) = page.related(id) {
                return Ok(Some((part, self.file.kind(part))));
            }
            LOG.warning(&format!("the picture {id} of a slide is lost"));
        }
        let mut all = blips(shape.node, SVG, "svgBlip").chain(blips(shape.node, A, "blip")).peekable();
        let has_any = all.peek().is_some();
        let has_relation = all.any(|blip| relation(blip, "embed").or(relation(blip, "link")).is_some());
        if has_any && !has_relation || shape.node.name() != "pic" {
            return Ok(None);
        }
        let Some(fill) = shape.node.child(P, "blipFill") else { return wrong("a picture is empty") };
        let part = fill.child(A, "blip").and_then(|blip| page.related(blip.attr_ns(R, "embed")?));
        Ok(part.filter(|part| PICTURES.contains(&self.file.kind(part))).map(|part| (part, "")))
    }

    fn formula(&mut self, (part, kind): Source) -> Result<Option<String>> {
        let found = self.pictures.formula(&self.read(part)?, "", kind);
        Ok(found.ok().flatten().filter(|latex| !latex.is_empty()))
    }

    /// The formula that the picture of a shape shows.
    pub fn picture_formula(&mut self, page: &Page<'a>, shape: &Shape<'a>) -> Result<Option<String>> {
        match self.source(page, shape, true)? {
            Some(source) => self.formula(source),
            None => Ok(None),
        }
    }

    fn convert(&mut self, source: Source<'a>) -> Result<Option<Picture>> {
        if let Some(known) = self.made.get(&source) {
            return Ok(known.clone());
        }
        let made = image::convert(&self.read(source.0)?, "", source.1, &mut self.pictures)?;
        self.made.insert(source, made.clone());
        Ok(made)
    }

    /// What a shape shows, as a picture or as a formula.
    pub fn picture(&mut self, page: &Page<'a>, shape: &Shape<'a>) -> Result<Option<Block>> {
        let Some(source) = self.source(page, shape, true)? else { return Ok(None) };
        if let Some(latex) = self.formula(source)? {
            return Ok(Some(Block::new(Kind::Equation, None, Content::Plain(latex))));
        }
        let mut picture = self.convert(source)?;
        if picture.is_none()
            && source.1 == SVG_TYPE
            && let Some(other) = self.source(page, shape, false)?.filter(|other| other.1 != SVG_TYPE)
        {
            picture = self.convert(other)?;
        }
        Ok(picture.map(|picture| {
            let mut block = Block::new(Kind::Image, None, Content::Plain(description(shape.node)));
            block.image = Image { inline: Some(picture), ..Image::default() };
            block
        }))
    }

    /// The table of a chart, if it has one.
    pub fn chart(&self, page: &Page<'a>, shape: Node<'a>) -> Result<Option<String>> {
        let read = || {
            let data = shape.child(A, "graphic")?.child(A, "graphicData")?;
            let part = page.related(data.child(C, "chart")?.attr_ns(R, "id")?)?;
            let root = self.file.trees.get(part).filter(|_| self.file.kind(part) == CHART)?.root();
            let book = root.child(C, "externalData").and_then(|book| book.attr_ns(R, "id"));
            let book = book.and_then(|id| self.read(self.file.relations(part).part(id)?).ok());
            Some(chart::html(&self.read(part).ok()?, book.as_deref()))
        };
        match read() {
            Some(Err(e @ Error::Limit(_))) => Err(e),
            Some(Ok(html)) => Ok(Some(html).filter(|html| !html.is_empty())),
            Some(Err(_)) | None => {
                LOG.warning("a chart of a slide cannot be read");
                Ok(None)
            }
        }
    }
}

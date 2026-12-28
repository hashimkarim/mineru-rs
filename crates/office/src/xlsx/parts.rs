//! Pictures and formulas over the cells of a sheet, read from the package
//! itself: the port of `ooxml_ole.py`.

use blocks::block::Picture;
use equations::picture::Pictures;
use equations::{Objects, is_equation};
use pack::{Zip, path};
use pyext::log::Logger;
use xml::Element;

use crate::grid::Place;
use crate::sheet::relations_of;
use crate::{Error, Result, image, int};

const LOG: Logger = Logger("office");
const WORKBOOK: &str = "xl/workbook.xml";

struct Relation {
    id: String,
    /// The part, if it is one of the package.
    target: Option<String>,
    kind: String,
    is_external: bool,
}

impl Relation {
    fn is(&self, kind: &str) -> bool {
        pyext::casefold(self.kind.trim_end_matches('/')).ends_with(kind)
    }
}

/// A picture over a sheet.
pub struct Found {
    pub at: Option<Place>,
    pub part: String,
    pub data: Vec<u8>,
    pub order: usize,
}

/// A formula made by another program.
pub struct Formula {
    pub at: Option<Place>,
    pub latex: Option<String>,
    pub preview: Option<Picture>,
    pub order: usize,
    /// The number of the shape that shows it.
    pub shape: Option<String>,
}

/// The value of an attribute from a namespace for relations.
fn relation_id<'a>(e: &'a Element, name: &str) -> Option<&'a str> {
    let is_relation = |ns: &str| ns.trim_end_matches('/').ends_with("/relationships");
    let mut attrs = e.attrs.iter().filter(|attr| &*attr.name == name);
    Some(&attrs.find(|attr| attr.ns.as_deref().is_some_and(is_relation))?.value)
}

fn resolve(part: &str, target: &str) -> Option<String> {
    let target = pyext::strip(target);
    if target.is_empty() || target.contains('\\') {
        return None;
    }
    let out = match target.starts_with('/') {
        true => path::normalize(target.trim_start_matches('/')),
        false => path::normalize(&path::join(path::folder(part), target)),
    };
    (out != "." && out != ".." && !out.starts_with("../")).then_some(out)
}

/// A part as XML. `None` if there is none that can be read.
fn read(zip: &Zip, name: &str) -> Result<Option<Element>> {
    if !zip.has(name) {
        return Ok(None);
    }
    match zip.read(name) {
        Ok(data) => Ok(xml::parse(&data).ok()),
        Err(Error::Unusable(_)) => Ok(None),
        Err(e) => Err(e),
    }
}

fn relations(zip: &Zip, part: &str) -> Result<Vec<Relation>> {
    let mut out: Vec<Relation> = Vec::new();
    let Some(root) = read(zip, &relations_of(part))? else { return Ok(out) };
    for e in std::iter::once(&root).chain(root.descendants()).filter(|e| &*e.name == "Relationship") {
        let Some(id) = e.attr("Id").filter(|id| !id.is_empty()) else { continue };
        let is_external = pyext::casefold(e.attr("TargetMode").unwrap_or_default()) == "external";
        let target = if is_external { None } else { resolve(part, e.attr("Target").unwrap_or_default()) };
        let relation = Relation { id: id.into(), target, kind: e.attr("Type").unwrap_or_default().into(), is_external };
        match out.iter_mut().find(|known| known.id == id) {
            Some(known) => *known = relation,
            None => out.push(relation),
        }
    }
    Ok(out)
}

fn find<'a>(all: &'a [Relation], id: Option<&str>) -> Option<&'a Relation> {
    all.iter().find(|relation| Some(relation.id.as_str()) == id)
}

fn payload(zip: &Zip, part: Option<&str>) -> Result<Option<Vec<u8>>> {
    part.filter(|part| zip.has(part)).map(|part| zip.read(part)).transpose()
}

/// The part of each sheet by its name.
pub fn sheets(zip: &Zip) -> Result<Vec<(String, String)>> {
    let mut out: Vec<(String, String)> = Vec::new();
    let Some(workbook) = read(zip, WORKBOOK)? else { return Ok(out) };
    let all = relations(zip, WORKBOOK)?;
    for sheet in workbook.descendants().filter(|e| &*e.name == "sheet") {
        let Some(name) = sheet.attr("name").filter(|name| !name.is_empty()) else { continue };
        let relation = find(&all, relation_id(sheet, "id")).filter(|relation| relation.is("/worksheet"));
        let Some(part) = relation.and_then(|relation| relation.target.clone()) else { continue };
        match out.iter_mut().find(|known| known.0 == name) {
            Some(known) => known.1 = part,
            None => out.push((name.into(), part)),
        }
    }
    Ok(out)
}

/// Whether a sheet has objects of other programs.
pub fn has_objects(zip: &Zip, part: &str) -> Result<bool> {
    let root = read(zip, part)?;
    Ok(root.is_some_and(|root| root.elements().any(|e| &*e.name == "oleObjects")))
}

fn number(e: &Element, name: &str) -> Option<i64> {
    let mut all = std::iter::once(e).chain(e.descendants()).filter(|e| &*e.name == name);
    int(&all.find_map(Element::text)?)
}

/// The place that a `from` or a note names.
fn place(e: &Element, column: &str, row: &str) -> Option<Place> {
    let (row, column) = (number(e, row)?, number(e, column)?);
    (row >= 0 && column >= 0).then_some((row, column))
}

fn begin(anchor: &Element) -> Option<Place> {
    place(anchor.elements().find(|e| &*e.name == "from")?, "col", "row")
}

fn is_anchor(e: &Element) -> bool {
    matches!(&*e.name, "oneCellAnchor" | "twoCellAnchor" | "absoluteAnchor")
}

/// The pictures of all drawings over a sheet.
pub fn pictures(zip: &Zip, sheet: &str) -> Result<Vec<Found>> {
    let mut out = Vec::new();
    for part in relations(zip, sheet)?.iter().filter(|r| r.is("/drawing")).filter_map(|r| r.target.as_deref()) {
        let Some(root) = read(zip, part)? else { continue };
        let all = relations(zip, part)?;
        for anchor in root.elements().filter(|e| is_anchor(e)) {
            let at = begin(anchor);
            for blip in anchor.descendants().filter(|e| &*e.name == "blip") {
                let part = find(&all, relation_id(blip, "embed")).and_then(|relation| relation.target.clone());
                let Some(data) = payload(zip, part.as_deref())? else { continue };
                out.push(Found { at, part: part.unwrap_or_default(), data, order: out.len() });
            }
        }
    }
    Ok(out)
}

fn is_shape(id: Option<&str>, shape: &str) -> bool {
    let number = |id: &str| Some(pyext::re!(r"(?:^|[_s])(\d+)$").captures(id)?.get(1)?.as_str().to_string());
    id.is_some_and(|id| id == shape || number(id).as_deref() == Some(shape))
}

/// The place and the picture of a shape in a drawing.
fn drawn(zip: &Zip, part: &str, shape: &str) -> Result<(Option<Place>, Option<String>)> {
    let Some(root) = read(zip, part)? else { return Ok((None, None)) };
    let has_shape =
        |anchor: &&Element| anchor.descendants().any(|e| &*e.name == "cNvPr" && is_shape(e.attr("id"), shape));
    let Some(anchor) = root.elements().filter(|e| is_anchor(e)).find(has_shape) else { return Ok((None, None)) };
    let all = relations(zip, part)?;
    let blips = anchor.descendants().filter(|e| &*e.name == "blip");
    let mut found = blips.filter_map(|blip| find(&all, relation_id(blip, "embed")));
    let picture = found.find(|relation| !relation.is_external).and_then(|relation| relation.target.clone());
    Ok((begin(anchor), picture))
}

/// The same for the older kind of drawings.
fn drawn_in_vml(zip: &Zip, part: &str, id: &str) -> Result<(Option<Place>, Option<String>)> {
    let Some(root) = read(zip, part)? else { return Ok((None, None)) };
    let mut shapes = root.descendants().filter(|e| &*e.name == "shape");
    let Some(shape) = shapes.find(|e| is_shape(e.attr("id"), id)) else { return Ok((None, None)) };
    let client = shape.descendants().find(|e| &*e.name == "ClientData");
    let at = client.and_then(|client| {
        let mut anchors = client.elements().filter(|e| &*e.name == "Anchor").filter_map(Element::text);
        let anchor = anchors.find(|text| !text.is_empty());
        let values: Option<Vec<i64>> = anchor.and_then(|text| text.split(',').map(int).collect());
        match values.as_deref() {
            Some([column, _, row, _, ..]) if *column >= 0 && *row >= 0 => Some((*row, *column)),
            _ => place(client, "Column", "Row"),
        }
    });
    let all = relations(zip, part)?;
    let images = shape.descendants().filter(|e| &*e.name == "imagedata");
    let mut found = images.filter_map(|e| find(&all, relation_id(e, "id")));
    let picture = found.find(|relation| !relation.is_external).and_then(|relation| relation.target.clone());
    Ok((at, picture))
}

fn shape(zip: &Zip, all: &[Relation], id: &str) -> Result<(Option<Place>, Option<String>)> {
    type Read = fn(&Zip, &str, &str) -> Result<(Option<Place>, Option<String>)>;
    let kinds: [(&str, Read); 2] = [("/drawing", drawn), ("/vmldrawing", drawn_in_vml)];
    for (kind, read) in kinds {
        for part in all.iter().filter(|relation| relation.is(kind)).filter_map(|r| r.target.as_deref()) {
            let found = read(zip, part, id)?;
            if found.0.is_some() || found.1.is_some() {
                return Ok(found);
            }
        }
    }
    Ok((None, None))
}

/// The formulas that other programs made.
pub fn formulas(zip: &Zip, sheet: &str, objects: &mut Objects, pictures: &mut Pictures) -> Result<Vec<Formula>> {
    let mut out = Vec::new();
    let Some(root) = read(zip, sheet)? else { return Ok(out) };
    let all = relations(zip, sheet)?;
    for (order, object) in root.descendants().filter(|e| &*e.name == "oleObject").enumerate() {
        let program = object.attr("progId").filter(|id| !id.is_empty()).or(object.attr("ProgID"));
        let Some(program) = program.filter(|program| is_equation(program)) else { continue };
        let relation = find(&all, relation_id(object, "id"));
        let is_linked = object.attr("link").is_some_and(|link| !link.is_empty())
            || relation.is_some_and(|relation| relation.is_external);
        let is_icon = pyext::casefold(object.attr("dvAspect").unwrap_or_default()).contains("icon");
        let mut latex = None;
        let source = relation.filter(|relation| !is_linked && relation.is("/oleobject"));
        let data = payload(zip, source.and_then(|relation| relation.target.as_deref()))?;
        if let Some(data) = data.filter(|_| !is_icon) {
            latex = objects.formula(&data, program).map_err(|limit| Error::Unusable(limit.0))?;
        }
        let settings: Vec<&Element> = object.elements().filter(|e| &*e.name == "objectPr").collect();
        let at = settings.iter().flat_map(|e| e.elements().filter(|e| &*e.name == "anchor")).find_map(begin);
        let preview = settings.first().and_then(|e| find(&all, relation_id(e, "id")));
        let preview = preview.and_then(|relation| relation.target.clone());
        let id = object.attr("shapeId");
        let (drawn_at, drawn) = shape(zip, &all, id.unwrap_or_default())?;
        let preview = preview.or(drawn);
        let data = payload(zip, preview.as_deref())?;
        let name = preview.unwrap_or_default();
        if let Some(data) = data.as_ref().filter(|_| latex.is_none() && !is_icon) {
            latex = pictures.formula(data, &name, "").ok().flatten();
        }
        if latex.is_none() && !is_icon && !is_linked {
            LOG.warning("a formula of another program cannot be read");
        }
        let preview = data.map(|data| image::convert(&data, &name, "", pictures)).transpose()?.flatten();
        if latex.is_some() || preview.is_some() {
            out.push(Formula { at: at.or(drawn_at), latex, preview, order, shape: id.map(Into::into) });
        }
    }
    Ok(out)
}

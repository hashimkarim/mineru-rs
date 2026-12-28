//! The charts and pictures over a sheet, as openpyxl finds them.

use pack::Zip;
use xml::Element;

use crate::grid::Place;
use crate::sheet::{R, Relationship, int, part, relations_of, relationships};
use crate::{Result, wrong};

pub const DRAWING: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/drawing";
const IMAGE: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships/image";
const CHARTS: &[&str] = &[
    "areaChart",
    "area3DChart",
    "lineChart",
    "line3DChart",
    "stockChart",
    "radarChart",
    "scatterChart",
    "pieChart",
    "pie3DChart",
    "doughnutChart",
    "barChart",
    "bar3DChart",
    "ofPieChart",
    "surfaceChart",
    "surface3DChart",
    "bubbleChart",
];

pub struct Chart {
    /// The cell over which it begins.
    pub at: Option<Place>,
    /// The areas with its data, as formulas.
    pub formulas: Vec<String>,
}

pub struct Picture {
    pub at: Option<Place>,
    pub data: Vec<u8>,
}

#[derive(Default)]
pub struct Drawings {
    pub charts: Vec<Chart>,
    pub pictures: Vec<Picture>,
}

impl Drawings {
    pub fn extend(&mut self, other: Self) {
        self.charts.extend(other.charts);
        self.pictures.extend(other.pictures);
    }
}

/// The children with a name in any namespace.
fn named<'a>(e: &'a Element, name: &'a str) -> impl Iterator<Item = &'a Element> {
    e.elements().filter(move |e| &*e.name == name)
}

/// Follows names inwards. Of several elements with a name the last one counts.
fn inner<'a>(e: &'a Element, names: &[&'a str]) -> Option<&'a Element> {
    names.iter().try_fold(e, |e, name| named(e, name).last())
}

fn begin(anchor: &Element) -> Result<Option<Place>> {
    if &*anchor.name == "absoluteAnchor" {
        return Ok(None);
    }
    let number = |name| match inner(anchor, &["from", name]) {
        Some(e) => int(&e.text().unwrap_or_default()).map(|n| n as i64),
        None => Ok(0),
    };
    Ok(Some((number("row")?, number("col")?)))
}

/// The areas that the first chart of a part shows. `None` if openpyxl leaves
/// the chart out.
fn formulas(root: &Element) -> Result<Option<Vec<String>>> {
    let charts = inner(root, &["chart", "plotArea"]);
    let mut charts = charts.iter().flat_map(|e| e.elements()).filter(|e| CHARTS.contains(&&*e.name)).peekable();
    let Some(first) = charts.peek().copied() else { return wrong("a chart shows nothing") };
    const ANY: &[&str] = &["numRef", "strRef", "multiLvlStrRef"];
    let sources = |series: &Element, name: &'static str| {
        let e = inner(series, &[name])?;
        let kinds = if matches!(name, "cat" | "xVal") { ANY } else { &ANY[..1] };
        kinds.iter().find_map(|kind| inner(e, &[*kind, "f"])?.text().filter(|text| !text.is_empty()))
    };
    let is_empty =
        |e: &Element| !e.elements().any(|e| ANY.contains(&&*e.name) || matches!(&*e.name, "numLit" | "strLit"));
    for series in charts.flat_map(|chart| named(chart, "ser")) {
        if named(series, "cat").chain(named(series, "xVal")).any(is_empty) {
            return Ok(None);
        }
    }
    let mut out = Vec::new();
    for series in named(first, "ser") {
        out.extend(["cat", "val", "xVal", "yVal", "bubbleSize"].into_iter().filter_map(|name| sources(series, name)));
        let name = inner(series, &["tx", "strRef", "f"]).and_then(Element::text);
        out.extend(name.filter(|text| !text.is_empty()));
    }
    Ok(Some(out))
}

/// Reads a part with drawings. Python stops if a part that it refers to is not
/// there.
pub fn read(zip: &Zip, name: &str) -> Result<Drawings> {
    let root = part(zip, name)?;
    let relations = match zip.has(&relations_of(name)) {
        true => relationships(zip, name)?,
        false => Vec::new(),
    };
    let find = |id: &str| -> Result<&Relationship> {
        let found = relations.iter().find(|r| r.id == id);
        found.map_or_else(|| wrong(format!("Unknown relationship: {id}")), Ok)
    };
    let kinds = ["absoluteAnchor", "oneCellAnchor", "twoCellAnchor"];
    let anchors: Vec<&Element> = kinds.iter().flat_map(|kind| named(&root, kind)).collect();
    let mut out = Drawings::default();
    for anchor in &anchors {
        let at = begin(anchor)?;
        if let Some(chart) = inner(anchor, &["graphicFrame", "graphic", "graphicData", "chart"]) {
            let relation = find(chart.attr_ns(R, "id").unwrap_or_default())?;
            if let Some(formulas) = formulas(&part(zip, &relation.target)?)? {
                out.charts.push(Chart { at, formulas });
            }
        }
    }
    for anchor in &anchors {
        let picture = inner(anchor, &["pic"]).or_else(|| inner(anchor, &["grpSp", "pic"]));
        let blip = picture.and_then(|picture| inner(picture, &["blipFill", "blip"]));
        let Some(id) = blip.and_then(|blip| blip.attr_ns(R, "embed")).filter(|id| !id.is_empty()) else { continue };
        let relation = find(id)?;
        if relation.kind != IMAGE {
            continue;
        }
        let data = zip.read(&relation.target)?;
        // Pillow stops at a drawing (WMF) without a scale.
        if data.starts_with(b"\xd7\xcd\xc6\x9a\0\0") && data.get(14..16) == Some(&[0, 0]) {
            return wrong("a drawing has no scale");
        }
        let is_known = !equations::picture::is_wmf(&data)
            && (pictures::format(&data).is_some() || crate::image::is_drawing(&data));
        if is_known {
            out.pictures.push(Picture { at: begin(anchor)?, data });
        }
    }
    Ok(out)
}

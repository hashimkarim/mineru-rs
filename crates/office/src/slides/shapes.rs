//! The shapes of slides, what they are and where they stand: the port of
//! `shapes.py`.

use std::collections::HashMap;

use xml::tree::Node;

use super::{A, MC, P, Page, tree};
use crate::rich::is_blank;
use crate::{Result, int, wrong};

pub const TABLE: &str = "http://schemas.openxmlformats.org/drawingml/2006/table";
pub const CHART: &str = "http://schemas.openxmlformats.org/drawingml/2006/chart";
const OBJECT: &str = "http://schemas.openxmlformats.org/presentationml/2006/ole";

/// Left, top, right and bottom.
pub type Bounds = [f64; 4];

/// What shapes are, as far as they are read in different ways.
#[derive(Clone, Copy, PartialEq)]
pub enum Form {
    Group,
    /// An object of another program that the file holds.
    Embedded,
    /// The same, but it is elsewhere.
    Linked,
    Picture,
    Other,
}

/// What the shapes of parts are, by their numbers and names. Python takes
/// shapes with the same number for the same.
#[derive(Default)]
pub struct Forms<'a>(HashMap<(&'a str, Option<i64>, &'a str), Form>);

/// Makes a place in the file one that text, a picture or something else is
/// for.
#[derive(Clone, Copy)]
pub struct Placeholder<'a>(Node<'a>);

impl<'a> Placeholder<'a> {
    pub fn of(shape: Node<'a>) -> Option<Self> {
        shape.elements().next()?.all(P, "nvPr").find_map(|own| own.child(P, "ph")).map(Self)
    }

    pub fn kind(self) -> Result<&'a str> {
        let known = [
            "clipArt", "body", "ctrTitle", "chart", "dt", "ftr", "hdr", "media", "obj", "dgm", "pic", "sldImg",
            "sldNum", "subTitle", "tbl", "title",
        ];
        match self.0.attr("type").unwrap_or("obj") {
            kind if known.contains(&kind) => Ok(kind),
            kind => wrong(format!("nothing is known about places for {kind:?}")),
        }
    }

    fn index(self) -> Option<i64> {
        self.0.attr("idx").map_or(Some(0), int)
    }
}

/// The nodes of the shapes that stand in a group, a slide or a layout.
fn members(group: Node) -> impl Iterator<Item = Node> {
    let names = ["sp", "grpSp", "graphicFrame", "cxnSp", "pic", "contentPart"];
    let is_shape = move |node: &Node| node.ns() == P && names.contains(&node.name());
    group.elements().filter_map(move |node| {
        if !node.is(MC, "AlternateContent") {
            return Some(node).filter(is_shape);
        }
        match (node.child(MC, "Choice"), node.child(MC, "Fallback")) {
            (Some(choice), _) => choice.elements().find(is_shape),
            (None, Some(other)) => other.elements().next().filter(is_shape),
            (None, None) => None,
        }
    })
}

/// The places of a layout. An error if one of its shapes is not known.
fn places(root: Node) -> Option<Vec<(Node, Placeholder)>> {
    let mut out = Vec::new();
    for node in members(tree(root)?) {
        if node.name() == "contentPart" {
            return None;
        }
        out.extend(Placeholder::of(node).map(|place| (node, place)));
    }
    Some(out)
}

/// The place of the layout that a place of a slide has its look from.
pub fn layout_place<'a>(page: &Page<'a>, place: Placeholder<'a>) -> Option<Node<'a>> {
    let places = places(page.layout?)?;
    if let Some(found) = find_place(&places, place) {
        return Some(found);
    }
    let kind = place.kind().ok()?;
    for (node, place) in places {
        if place.kind().ok()? == kind {
            return Some(node);
        }
    }
    None
}

/// The place with the same number.
fn find_place<'a>(places: &[(Node<'a>, Placeholder<'a>)], wanted: Placeholder) -> Option<Node<'a>> {
    let wanted = wanted.index()?;
    for (node, place) in places {
        if place.index()? == wanted {
            return Some(*node);
        }
    }
    None
}

/// A length in EMU, as a number or with a unit.
fn length(text: &str) -> Option<f64> {
    if !text.contains(['i', 'm', 'p']) {
        return int(text).map(|value| value as f64);
    }
    let at = text.char_indices().rev().nth(1)?.0;
    let unit = match &text[at..] {
        "mm" => 36_000.0,
        "cm" => 360_000.0,
        "in" => 914_400.0,
        "pt" => 12_700.0,
        "pc" | "pi" => 152_400.0,
        _ => return None,
    };
    Some(pyext::round0(pyext::parse_float(&text[..at])? * unit)).filter(|value| value.is_finite())
}

#[derive(Clone, Copy)]
enum Side {
    Left,
    Top,
    Width,
    Height,
}

/// A side that a shape has itself. An error (`None`) if it cannot be read.
fn own_side(shape: Node, side: Side) -> Option<Option<f64>> {
    let place = match shape.name() {
        "graphicFrame" => Some(shape.child(P, "xfrm")?),
        "grpSp" => shape.child(P, "grpSpPr")?.child(A, "xfrm"),
        _ => shape.child(P, "spPr")?.child(A, "xfrm"),
    };
    let (name, key) = match side {
        Side::Left => ("off", "x"),
        Side::Top => ("off", "y"),
        Side::Width => ("ext", "cx"),
        Side::Height => ("ext", "cy"),
    };
    let Some(node) = place.and_then(|place| place.child(A, name)) else { return Some(None) };
    let text = node.attr(key)?;
    Some(Some(if name == "off" { length(text)? } else { int(text)? as f64 }))
}

/// The side of a place in a layout, which may have it from the master.
fn layout_side(page: &Page, shape: Node, side: Side) -> Option<f64> {
    if let Some(own) = own_side(shape, side)? {
        return Some(own);
    }
    if shape.name() != "sp" {
        return None;
    }
    let wanted = match Placeholder::of(shape)?.kind().ok()? {
        "body" | "chart" | "clipArt" | "dgm" | "media" | "obj" | "pic" | "subTitle" | "tbl" => "body",
        "ctrTitle" | "title" => "title",
        kind @ ("dt" | "ftr" | "sldNum") => kind,
        _ => return None,
    };
    for (node, place) in places(page.master?)? {
        if node.name() != "sp" {
            return None;
        }
        if place.kind().ok()? == wanted {
            return own_side(node, side)?;
        }
    }
    None
}

pub struct Shape<'a> {
    pub node: Node<'a>,
    /// Whether it stands on the slide itself, not in a group or in notes. Only
    /// then a place is where the layout says.
    is_direct: bool,
}

/// The shapes that stand in a group or directly on a slide.
pub fn inside<'a>(page: &Page<'a>, group: Node<'a>, is_top: bool) -> Result<Vec<Shape<'a>>> {
    let is_direct = is_top && !page.is_notes;
    let mut out = Vec::new();
    for node in members(group) {
        if is_direct {
            if node.name() == "contentPart" {
                return wrong("a slide has ink");
            }
            if let Some(place) = Placeholder::of(node).filter(|_| node.name() == "sp") {
                place.kind()?;
            }
        }
        out.push(Shape { node, is_direct });
    }
    Ok(out)
}

impl<'a> Shape<'a> {
    pub fn placeholder(&self) -> Option<Placeholder<'a>> {
        Placeholder::of(self.node)
    }

    pub fn number(&self) -> Option<i64> {
        self.node.elements().next()?.child(P, "cNvPr")?.attr("id").and_then(int)
    }

    /// What the frame of a graphic holds, and what it is.
    pub fn graphic(&self) -> Result<(Node<'a>, &'a str)> {
        let data = self.node.child(A, "graphic").and_then(|graphic| graphic.child(A, "graphicData"));
        match data.and_then(|data| Some((data, data.attr("uri")?))) {
            Some(found) => Ok(found),
            None => wrong("a frame holds nothing"),
        }
    }

    pub fn has(&self, kind: &str) -> Result<bool> {
        Ok(self.node.name() == "graphicFrame" && self.graphic()?.1 == kind)
    }

    pub fn has_text_frame(&self) -> bool {
        self.node.name() == "sp"
    }

    /// Whether any text can be seen.
    pub fn has_text(&self) -> bool {
        let is_text = |node: &Node| node.is(A, "t") || node.is(equations::OMML, "t");
        self.has_text_frame() && self.node.below().filter(is_text).any(|node| !is_blank(node.text()))
    }

    /// The object of another program.
    pub fn object(&self) -> Option<Node<'a>> {
        self.graphic().ok()?.0.below().filter(|node| node.is(P, "oleObj")).last()
    }

    pub fn is_equation_object(&self) -> Result<bool> {
        Ok(self.object().and_then(|object| object.attr("progId")).is_some_and(equations::is_equation))
    }

    fn form(&self) -> Result<Form> {
        Ok(match self.node.name() {
            "grpSp" => Form::Group,
            "pic" if self.is_direct && self.placeholder().is_some() => Form::Other,
            "pic" => {
                let own = self.node.all(P, "nvPicPr").flat_map(|own| own.all(P, "nvPr"));
                let is_film = own.flat_map(|own| own.all(A, "videoFile")).next().is_some();
                if is_film { Form::Other } else { Form::Picture }
            }
            "graphicFrame" if self.graphic()?.1 == OBJECT => {
                let is_embedded = self.object().is_some_and(|object| object.child(P, "embed").is_some());
                if is_embedded { Form::Embedded } else { Form::Linked }
            }
            _ => Form::Other,
        })
    }

    fn side(&self, page: &Page, side: Side) -> Option<f64> {
        if let Some(own) = own_side(self.node, side)? {
            return Some(own);
        }
        let place = self.placeholder().filter(|_| self.is_direct && matches!(self.node.name(), "sp" | "pic"))?;
        layout_side(page, find_place(&places(page.layout?)?, place)?, side)
    }

    pub fn bbox(&self, page: &Page) -> Option<Bounds> {
        let sides = [Side::Left, Side::Top, Side::Width, Side::Height];
        let [Some(x), Some(y), Some(w), Some(h)] = sides.map(|side| self.side(page, side)) else { return None };
        (w > 0.0 && h > 0.0).then_some([x, y, x + w, y + h])
    }
}

impl<'a> Forms<'a> {
    pub fn of(&mut self, page: &Page<'a>, shape: &Shape<'a>) -> Result<Form> {
        let key = (page.part, shape.number(), shape.node.name());
        if let Some(known) = self.0.get(&key) {
            return Ok(*known);
        }
        let form = shape.form()?;
        self.0.insert(key, form);
        Ok(form)
    }
}

/// From the places in a group to those on the slide.
#[derive(Clone, Copy)]
pub struct Transform {
    scale: [f64; 2],
    shift: [f64; 2],
}

impl Default for Transform {
    fn default() -> Self {
        Self { scale: [1.0; 2], shift: [0.0; 2] }
    }
}

impl Transform {
    pub fn of_group(group: Node) -> Result<Self> {
        let Some(own) = group.child(P, "grpSpPr") else { return wrong("a group has no properties") };
        let read = || {
            let place = own.child(A, "xfrm")?;
            let (from, extent) = (place.child(A, "chOff")?, place.child(A, "chExt")?);
            let axis = |side, offset: &str, size, key: &str| {
                let to = own_side(group, side)??;
                let size = own_side(group, size)??;
                let (from, inner) = (length(from.attr(offset)?)?, int(extent.attr(key)?)? as f64);
                (size > 0.0 && inner > 0.0).then_some((size / inner, to - from * (size / inner)))
            };
            let (x, y) = (axis(Side::Left, "x", Side::Width, "cx")?, axis(Side::Top, "y", Side::Height, "cy")?);
            Some(Self { scale: [x.0, y.0], shift: [x.1, y.1] })
        };
        Ok(read().unwrap_or_default())
    }

    /// This one after another.
    pub fn then(self, inner: Self) -> Self {
        let axis = |i: usize| inner.shift[i] * self.scale[i] + self.shift[i];
        let scale = [self.scale[0] * inner.scale[0], self.scale[1] * inner.scale[1]];
        Self { scale, shift: [axis(0), axis(1)] }
    }

    pub fn apply(self, b: Bounds) -> Bounds {
        let at = |i: usize| b[i] * self.scale[i % 2] + self.shift[i % 2];
        [at(0), at(1), at(2), at(3)]
    }
}

/// A shape with its place on the slide.
pub struct Flat<'a> {
    pub shape: Shape<'a>,
    pub bbox: Option<Bounds>,
}

fn area(b: &Bounds) -> f64 {
    (b[2] - b[0]).max(0.0) * (b[3] - b[1]).max(0.0)
}

/// The area that boxes cover together.
fn covered(boxes: &[Bounds]) -> f64 {
    let mut xs: Vec<f64> = boxes.iter().flat_map(|b| [b[0], b[2]]).collect();
    xs.sort_by(f64::total_cmp);
    xs.dedup();
    let mut total = 0.0;
    for x in xs.windows(2) {
        let within = boxes.iter().filter(|b| b[0] < x[1] && b[2] > x[0]);
        let mut spans: Vec<(f64, f64)> = within.map(|b| (b[1], b[3])).collect();
        spans.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
        let mut spans = spans.into_iter();
        let Some(mut last) = spans.next() else { continue };
        let mut height = 0.0;
        for span in spans {
            if span.0 <= last.1 {
                last.1 = last.1.max(span.1);
            } else {
                height += last.1 - last.0;
                last = span;
            }
        }
        height += last.1 - last.0;
        total += (x[1] - x[0]) * height;
    }
    total
}

impl Flat<'_> {
    /// Whether a picture is only an ornament: it is small, or text stands on
    /// it.
    pub fn is_decoration(&self, later: &[Flat], size: [f64; 2]) -> bool {
        let Some(own) = self.bbox else { return false };
        let (w, h) = (own[2] - own[0], own[3] - own[1]);
        let whole = size[0] * size[1];
        if w > 0.0 && h > 0.0 && whole > 0.0 && (w < 0.1 * size[0] || h < 0.1 * size[1] || w * h / whole < 0.01) {
            return true;
        }
        if area(&own) <= 0.0 {
            return false;
        }
        let shared = |b: Bounds| {
            let b = [own[0].max(b[0]), own[1].max(b[1]), own[2].min(b[2]), own[3].min(b[3])];
            (b[2] > b[0] && b[3] > b[1]).then_some(b)
        };
        let texts = later.iter().filter(|other| other.shape.has_text());
        let shared: Vec<Bounds> = texts.filter_map(|other| shared(other.bbox?)).collect();
        !shared.is_empty() && covered(&shared) / area(&own) >= 0.1
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lengths_and_areas() {
        assert_eq!(length("1in"), Some(914_400.0));
        assert_eq!(length(" 12 "), Some(12.0));
        assert_eq!(length("1x"), None);
        assert_eq!(length("m"), None);
        let boxes = [[0.0, 0.0, 2.0, 2.0], [1.0, 1.0, 3.0, 3.0], [0.0, 5.0, 1.0, 6.0]];
        assert_eq!(covered(&boxes), 8.0);
    }

    #[test]
    fn transforms() {
        let outer = Transform { scale: [2.0, 1.0], shift: [10.0, 0.0] };
        let inner = Transform { scale: [1.0, 3.0], shift: [1.0, 1.0] };
        assert_eq!(outer.then(inner).apply([1.0, 1.0, 2.0, 2.0]), [14.0, 4.0, 16.0, 7.0]);
    }
}

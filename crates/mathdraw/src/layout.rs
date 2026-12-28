//! Where the parts of a formula go.

use std::cell::Cell;
use std::collections::HashMap;
use std::rc::Rc;
use std::sync::LazyLock;

use crate::font::{Bounds, Font, Glyph, Length, Outline, Point, Stroke, UNITS};
use crate::style::{self, Style};
use crate::{Failed, Paint, Result, Shape, Step, short};

/// An element of MathML.
#[derive(Clone, Debug, Default)]
pub struct Element {
    tag: String,
    attrs: Vec<(String, String)>,
    text: String,
    children: Vec<Element>,
}

impl Element {
    pub fn read(xml: &xml::Element) -> Element {
        Element {
            tag: xml.name.to_string(),
            attrs: xml.attrs.iter().filter(|a| a.ns.is_none()).map(|a| (a.name.to_string(), a.value.clone())).collect(),
            text: xml.text().unwrap_or_default(),
            children: xml.elements().map(Element::read).collect(),
        }
    }

    fn row(children: Vec<Element>) -> Element {
        Element { tag: "mrow".into(), children, ..Element::default() }
    }

    pub fn attr(&self, name: &str) -> Option<&str> {
        self.attrs.iter().find(|(own, _)| own == name).map(|(_, value)| value.as_str())
    }

    pub fn set(&mut self, name: &str, value: &str) {
        match self.attrs.iter_mut().find(|(own, _)| own == name) {
            Some((_, old)) => *old = value.to_owned(),
            None => self.attrs.push((name.to_owned(), value.to_owned())),
        }
    }

    fn set_default(&mut self, name: &str, value: &str) {
        if self.attr(name).is_none() {
            self.set(name, value);
        }
    }

    fn text(&self) -> &str {
        pyext::strip(&self.text)
    }

    /// Fractions in a formula on its own have small parts, and sums within
    /// them do not grow.
    pub fn show_small_parts(&mut self, is_display: bool) {
        let is_display = self.attr("displaystyle").map_or(is_display, |value| value == "true");
        if self.tag == "mo" && self.text == "∑" && !is_display {
            self.set_default("stretchy", "false");
        }
        let is_fraction = self.tag == "mfrac";
        for child in &mut self.children {
            if is_fraction {
                child.set_default("displaystyle", "false");
            }
            child.show_small_parts(is_display);
        }
    }

    /// Gives what `mstyle` says to its children, which take its place.
    pub fn spread_styles(&mut self) {
        let mut children = Vec::new();
        for mut child in std::mem::take(&mut self.children) {
            if self.tag == "mstyle" {
                self.attrs.iter().for_each(|(name, value)| child.set_default(name, value));
            }
            child.spread_styles();
            if child.tag == "mstyle" { children.append(&mut child.children) } else { children.push(child) }
        }
        self.children = children;
    }

    fn deepen(&mut self, level: i64) {
        self.set_default("scriptlevel", &level.to_string());
    }

    fn is_single_sign(&self) -> bool {
        self.tag == "mo" && pyext::len(self.text()) == 1
    }
}

/// How an operator behaves.
#[derive(Clone, Debug, Default)]
struct Operator {
    left: String,
    right: String,
    is_large: bool,
    has_limits: bool,
    is_stretchy: bool,
    has_size: bool,
}

/// The operators by name and form.
static OPERATORS: LazyLock<HashMap<(&str, &str), Operator>> = LazyLock::new(|| {
    let lines = include_str!("data/operators.tsv").lines();
    let read = |line: &'static str| {
        let mut fields = line.split('\t');
        let mut next = || fields.next().unwrap_or("");
        let (name, form, left, right, flags) = (next(), next(), next(), next(), next());
        let operator = Operator {
            left: left.into(),
            right: right.into(),
            is_large: flags.contains('l'),
            has_limits: flags.contains('m'),
            is_stretchy: flags.contains('s'),
            has_size: flags.contains('z'),
        };
        ((name, form), operator)
    };
    lines.map(read).collect()
});

fn is_operator(name: &str) -> bool {
    ["infix", "postfix", "prefix"].iter().any(|form| OPERATORS.contains_key(&(name, *form)))
}

impl Operator {
    fn read(element: &Element) -> Operator {
        let form = element.attr("form").unwrap_or("infix");
        let forms = if form == "none" { &[][..] } else { &[form, "infix", "postfix", "prefix"][..] };
        let mut operator =
            forms.iter().find_map(|form| OPERATORS.get(&(element.text(), *form))).cloned().unwrap_or_default();
        for (name, value) in &element.attrs {
            match name.as_str() {
                "lspace" => operator.left = value.clone(),
                "rspace" => operator.right = value.clone(),
                "largeop" => operator.is_large = value == "true",
                "movablelimits" => operator.has_limits = value == "true",
                "stretchy" => operator.is_stretchy = value != "false",
                "minsize" | "maxsize" => operator.has_size = true,
                _ => {}
            }
        }
        operator
    }
}

/// What parts are told by those around them.
#[derive(Clone, Copy, Debug, Default)]
struct Given {
    is_super: bool,
    is_sub: bool,
    is_in_fraction: bool,
    is_hidden: bool,
    /// Stretchy signs do not count for the height.
    is_measured: bool,
    /// The lowest and highest point of the row.
    row: Option<(f64, f64)>,
    width: Option<f64>,
}

impl Given {
    fn is_script(self) -> bool {
        self.is_super || self.is_sub
    }
}

enum Kind {
    Glyph(Rc<Glyph>, char),
    Horizontal(f64),
    Vertical(f64),
    Box(f64),
    Diagonal(f64),
    /// Shapes that the PDF writer does not take.
    Unsupported,
    Row,
    /// A row that says how large it is, or that is not drawn.
    Padded,
    Fraction,
    Space,
    Table,
    Number,
    Identifier,
    Text,
    Operator(Operator),
    Script,
    Over {
        is_accent: bool,
        base_advance: f64,
    },
    Under,
    Other,
}

struct Node {
    kind: Kind,
    bounds: Bounds,
    advance: f64,
    parts: Vec<Node>,
    places: Vec<Point>,
    is_display: bool,
    color: String,
    background: String,
    /// The size of its characters.
    size: f64,
    is_hidden: bool,
    text: Option<String>,
    /// How many elements it was made from.
    len: usize,
}

const NONE: Bounds = Bounds::new(0.0, 0.0, 0.0, 0.0);

impl Node {
    fn units(&self, value: f64) -> f64 {
        value * (self.size / UNITS)
    }

    fn to_units(&self, value: f64) -> f64 {
        value / (self.size / UNITS)
    }

    fn push(&mut self, part: Node, at: Point) {
        self.parts.push(part);
        self.places.push(at);
    }

    fn first_glyph(&self) -> Option<Rc<Glyph>> {
        match &self.kind {
            Kind::Glyph(glyph, _) => Some(glyph.clone()),
            Kind::Row | Kind::Padded => {
                let is_gap = |part: &&Node| matches!(part.kind, Kind::Space) && part.bounds.xmax <= 0.0;
                self.parts.iter().find(|part| !is_gap(part))?.first_glyph()
            }
            _ => self.parts.first()?.first_glyph(),
        }
    }

    fn last_glyph(&self) -> Option<Rc<Glyph>> {
        match &self.kind {
            Kind::Glyph(glyph, _) => Some(glyph.clone()),
            Kind::Over { .. } | Kind::Under => self.parts.first()?.last_glyph(),
            _ => self.parts.last()?.last_glyph(),
        }
    }

    fn last_char(&self) -> Option<char> {
        match &self.kind {
            Kind::Glyph(_, c) => Some(*c),
            _ => self.parts.last()?.last_char(),
        }
    }

    fn is_single_char(&self) -> Result<bool> {
        if matches!(self.kind, Kind::Row) {
            return if self.len > 1 { Ok(false) } else { self.parts.first().ok_or(Failed)?.is_single_char() };
        }
        Ok(self.text.as_ref().is_some_and(|text| pyext::len(text) == 1))
    }

    fn is_line(&self) -> bool {
        matches!(self.kind, Kind::Horizontal(_))
    }

    fn has_limits(&self) -> bool {
        matches!(&self.kind, Kind::Operator(operator) if operator.has_limits)
    }

    fn right_space(&self) -> f64 {
        let Kind::Operator(operator) = &self.kind else { return 0.0 };
        length(&operator.right, self.size)
    }
}

/// An element whose parts are being laid out.
struct Open<'a> {
    parent: Option<&'a Open<'a>>,
    style: &'a Style,
    tag: &'a str,
    len: usize,
    parts: &'a [Node],
    size: f64,
}

impl Open<'_> {
    /// The part before the one that comes next.
    fn last(&self) -> Option<&Node> {
        let last = self.parts.last()?;
        if matches!(last.kind, Kind::Row) { last.parts.last().or(Some(last)) } else { Some(last) }
    }
}

/// A length such as `0.3em` in points.
fn length(text: &str, size: f64) -> f64 {
    let ems = match text {
        "veryverythinmathspace" => Some(1.0),
        "verythinmathspace" => Some(2.0),
        "thinmathspace" => Some(3.0),
        "mediummathspace" => Some(4.0),
        "thickmathspace" => Some(5.0),
        "verythickmathspace" => Some(6.0),
        "veryverythickmathspace" => Some(7.0),
        "negativeveryverythinmathspace" => Some(-1.0),
        "negativeverythinmathspace" => Some(-2.0),
        "negativethinmathspace" => Some(-3.0),
        "negativemediummathspace" => Some(-4.0),
        "negativethickmathspace" => Some(-5.0),
        "negativeverythickmathspace" => Some(-6.0),
        "negativeveryverythickmathspace" => Some(-7.0),
        _ => None,
    };
    if ems.is_none()
        && let Some(value) = pyext::parse_float(text.trim_end_matches(['p', 'x']))
    {
        return value;
    }
    let (value, unit) = match (ems, text.char_indices().rev().nth(1)) {
        (Some(ems), _) => (Some(ems / 18.0), "em"),
        (None, Some((at, _))) => (pyext::parse_float(&text[..at]), &text[at..]),
        (None, None) => (None, ""),
    };
    let points = match unit {
        "pt" => 1.0,
        "mm" => 2.84526,
        "cm" => 28.45274,
        "ex" => 4.30554,
        "em" => 10.00002,
        "bp" => 1.00374,
        "dd" => 1.07,
        "pc" => 12.0,
        "in" => 72.27,
        "mu" => 0.5555,
        _ => 0.0,
    };
    let Some(value) = value else { return 0.0 };
    let points = value * points * 1.333;
    if matches!(unit, "em" | "ex" | "mu") { points * (size / 10.0) } else { points }
}

const LEFT_FENCES: [&str; 7] = ["(", "[", "{", "⟨", "⌊", "⌈", "⟪"];
const INTEGRALS: [char; 8] = ['∫', '∬', '∭', '∲', '∮', '∳', '∯', '∰'];

/// Says where in its row an operator is, if it does not say so itself.
fn infer_form(place: usize, child: &mut Element, tag: &str, len: usize) {
    let form = match () {
        () if matches!(tag, "msub" | "msup" | "msubsup") => "prefix",
        () if len == 1 => "none",
        () if place == 0 => "prefix",
        () if Some(place) == len.checked_sub(1) => "postfix",
        () => "infix",
    };
    child.set_default("form", form);
}

pub fn lay_out(font: &Font, mut math: Element, size: f64) -> Result<(Bounds, Vec<Shape>)> {
    let style = Style::read(&math, None)?;
    math.tag = "mrow".into();
    let layout = Layout { font, size, made: Cell::new(0) };
    let root = Open { parent: None, style: &style, tag: "math", len: math.children.len(), parts: &[], size };
    let node = layout.node(&mut math, &root, Given::default())?;
    let mut shapes = Vec::new();
    layout.draw(&node, 0.0, 0.0, &mut shapes)?;
    const MAX_SHAPES: usize = 20_000;
    let count = |shape: &Shape| if let Shape::Group(parts) = shape { 1 + parts.len() } else { 1 };
    if shapes.iter().map(count).sum::<usize>() > MAX_SHAPES {
        return Err(Failed);
    }
    Ok((node.bounds, shapes))
}

struct Layout<'a> {
    font: &'a Font,
    size: f64,
    /// Rows are laid out twice, and so are the rows in them each time.
    made: Cell<usize>,
}

impl Layout<'_> {
    fn unit(&self, node: &Node, length: Length) -> f64 {
        node.units(self.font.length(length))
    }

    /// An element without parts.
    fn empty(&self, element: &Element, parent: &Open, kind: Kind) -> Result<(Node, Style)> {
        const MAX_MADE: usize = 3_000_000;
        self.made.set(self.made.get() + 1);
        if self.made.get() > MAX_MADE {
            return Err(Failed);
        }
        let style = Style::read(element, Some(parent.style))?;
        let shrink = self.font.length(Length::ScriptPercent) / 100.0;
        let mut size = (self.size * shrink.powf(style.level as f64)).max(24.0 * 0.3);
        if !style.size.is_empty() {
            size = length(&style.size, size);
        }
        let node = Node {
            kind,
            bounds: NONE,
            advance: 0.0,
            parts: Vec::new(),
            places: Vec::new(),
            is_display: style.is_display,
            color: style.color.clone(),
            background: style.background.clone(),
            size,
            is_hidden: false,
            text: None,
            len: element.children.len(),
        };
        Ok((node, style))
    }

    fn node(&self, element: &mut Element, parent: &Open, given: Given) -> Result<Node> {
        match element.tag.as_str() {
            "math" | "mtd" | "mtr" | "none" => element.tag = "mrow".into(),
            "ms" => element.tag = "mtext".into(),
            "mi" if is_operator(element.text()) => element.tag = "mo".into(),
            _ => {}
        }
        if element.tag == "mo" {
            infer_form(0, element, parent.tag, parent.len);
        }
        let node = match element.tag.as_str() {
            "mn" | "mi" => self.characters(element, parent, given),
            "mtext" => self.text(element, parent, given),
            "mo" => self.operator(element, parent, given),
            "mspace" => self.space(element, parent),
            "mfrac" => self.fraction(element, parent, given),
            "msqrt" | "mroot" => self.root(element, parent, given),
            "msup" | "msub" | "msubsup" => self.scripts(element, parent, given),
            "mover" | "munder" | "munderover" => self.limits(element, parent, given),
            "mtable" => self.table(element, parent, given),
            "menclose" => self.enclosed(element, parent, given),
            "mpadded" => self.padded(element, parent, given),
            "mphantom" => self.row(element, parent, Given { is_hidden: true, ..given }),
            // These are not made from LaTeX.
            "mfenced" | "merror" | "mmultiscripts" => Err(Failed),
            _ => self.row(element, parent, given),
        }?;
        Ok(node)
    }

    fn glyph(&self, glyph: Rc<Glyph>, c: char, node: &Node, given: Given) -> Result<Node> {
        let Bounds { xmin, xmax, ymin, ymax } = glyph.bounds;
        let bounds = Bounds::new(node.units(xmin), node.units(xmax), node.units(ymin), node.units(ymax));
        let mut part = self.shape(Kind::Other, bounds, &node.color, given);
        part.advance = node.units(self.font.advance(&glyph, None)?);
        part.kind = Kind::Glyph(glyph, c);
        part.size = node.size;
        Ok(part)
    }

    fn shape(&self, kind: Kind, bounds: Bounds, color: &str, given: Given) -> Node {
        Node {
            kind,
            bounds,
            advance: bounds.xmax,
            parts: Vec::new(),
            places: Vec::new(),
            is_display: true,
            color: color.to_owned(),
            background: "none".into(),
            size: self.size,
            is_hidden: given.is_hidden,
            text: None,
            len: 0,
        }
    }

    fn line(&self, length: f64, width: f64, color: &str, given: Given) -> Node {
        self.shape(Kind::Horizontal(width), Bounds::new(0.0, length, -width / 2.0, width / 2.0), color, given)
    }

    fn find(&self, c: char, style: &Style) -> Result<Rc<Glyph>> {
        self.font.glyph(style::styled(c, style.variant))
    }

    /// Numbers and names.
    fn characters(&self, element: &Element, parent: &Open, given: Given) -> Result<Node> {
        let is_name = element.tag == "mi";
        let (mut node, mut style) =
            self.empty(element, parent, if is_name { Kind::Identifier } else { Kind::Number })?;
        let mut text = element.text().to_owned();
        if is_name {
            if pyext::len(&text) == 1 {
                style.variant.is_italic |= !style.variant.is_normal && text.chars().all(style::is_letter);
            } else if !text.is_empty() {
                text.insert(0, '\u{2009}');
                if !matches!(parent.tag, "msub" | "msup" | "msubsup") {
                    text.push('\u{2009}');
                }
            }
        } else {
            style.variant.is_italic |= !style.variant.is_normal;
        }
        let (mut x, mut ymin, mut ymax) = (0.0, 9999.0f64, -9999.0f64);
        let chars: Vec<char> = text.chars().collect();
        let mut last_advance = 0.0;
        for (i, c) in chars.iter().enumerate() {
            let mut glyph = self.find(*c, &style)?;
            if given.is_script() {
                glyph = self.font.small(glyph)?;
            }
            let part = self.glyph(glyph.clone(), *c, &node, given)?;
            if part.bounds.xmin < 0.0 {
                x -= part.bounds.xmin;
            }
            (ymin, ymax) = (ymin.min(part.bounds.ymin), ymax.max(part.bounds.ymax));
            node.push(part, (x, 0.0));
            let next = chars.get(i + 1).map(|next| self.find(*next, &style)).transpose()?;
            x += node.units(self.font.advance(&glyph, next.as_deref())?);
            last_advance = node.units(self.font.advance(&glyph, None)?);
        }
        node.bounds = match (node.parts.first(), node.parts.last(), node.places.last()) {
            (Some(first), Some(last), Some(place)) => {
                Bounds::new(first.bounds.xmin, place.0 + last.bounds.xmax.max(last_advance), ymin, ymax)
            }
            _ => Bounds::new(0.0, x, ymin, ymax),
        };
        node.advance = node.bounds.xmax;
        node.text = Some(text);
        Ok(node)
    }

    fn text(&self, element: &Element, parent: &Open, given: Given) -> Result<Node> {
        let (mut node, style) = self.empty(element, parent, Kind::Text)?;
        let text = element.text.replace('\n', "").replace('\t', "    ");
        self.font.is_text.set(true);
        let (mut x, mut ymin, mut ymax) = (0.0, 9999.0f64, -9999.0f64);
        let chars: Vec<char> = text.chars().collect();
        let mut i = 0;
        while let Some(c) = chars.get(i).copied() {
            if c == '-' {
                let dashes = chars[i..].iter().take_while(|c| **c == '-').count();
                i += dashes;
                let width = node.units(dashes as f64 * self.font.glyph('-')?.bounds.xmax);
                let rule = self.font.length(Length::FractionRule);
                let line = self.line(width, node.units(rule), &node.color, given);
                let y = -node.units(self.font.length(Length::Axis) + rule / 2.0);
                node.push(line, (x, y));
                x += width;
                continue;
            }
            let mut glyph = self.find(c, &style)?;
            if given.is_script() {
                glyph = self.font.small(glyph)?;
            }
            let part = self.glyph(glyph.clone(), c, &node, given)?;
            (ymin, ymax) = (ymin.min(part.bounds.ymin), ymax.max(part.bounds.ymax));
            node.push(part, (x, 0.0));
            let next = chars.get(i + 1).map(|next| self.find(*next, &style)).transpose()?;
            x += node.units(self.font.advance(&glyph, next.as_deref())?);
            i += 1;
        }
        let first = node.parts.first().ok_or(Failed)?;
        node.bounds = Bounds::new(first.bounds.xmin, x, ymin, ymax);
        node.advance = x;
        node.text = Some(text);
        self.font.is_text.set(false);
        Ok(node)
    }

    fn operator(&self, element: &Element, parent: &Open, given: Given) -> Result<Node> {
        let operator = Operator::read(element);
        let (mut node, style) = self.empty(element, parent, Kind::Other)?;
        let size = |name: &str| length(element.attr(name).unwrap_or("0"), node.size);
        let sizes = [length(&style.size, node.size), size("minsize"), size("maxsize")];
        let height = sizes.into_iter().find(|size| *size != 0.0);
        let mut glyphs = Vec::new();
        for c in element.text().chars() {
            let glyph = self.find(c, &style)?;
            glyphs.push((if given.is_script() { self.font.small(glyph)? } else { glyph }, c));
        }
        let has_space = !given.is_script();
        let (mut x, mut xmax) = (0.0, 0.0f64);
        if has_space {
            x += length(&operator.left, node.size);
        }
        let (mut ymin, mut ymax) = (999.0f64, -999.0f64);
        let xmin = glyphs.first().map_or(0.0, |(glyph, _)| node.units(glyph.bounds.xmin));
        for (mut glyph, c) in glyphs {
            if operator.is_large && style.is_display {
                glyph = self.font.variant(glyph.index, self.font.length(Length::LargeOperator), true)?;
            }
            if let Some(width) = given.width.filter(|width| *width != 0.0) {
                glyph = self.font.variant(glyph.index, node.to_units(width), false)?;
            } else if let Some(height) = height.filter(|_| operator.is_stretchy || operator.has_size) {
                glyph = self.font.variant(glyph.index, node.to_units(height), true)?;
            } else if let Some((low, high)) = given.row.filter(|_| operator.is_stretchy) {
                glyph = self.font.variant_between(glyph.index, node.to_units(low), node.to_units(high))?;
                let is_fence = LEFT_FENCES.contains(&&*c.encode_utf8(&mut [0; 4]));
                if is_fence && parent.parent.is_some_and(|above| above.last().is_some()) {
                    x += length("verythinmathspace", node.size);
                }
            }
            let part = self.glyph(glyph, c, &node, given)?;
            xmax = xmax.max(x + part.bounds.xmax);
            if !given.is_measured || !operator.is_stretchy {
                (ymin, ymax) = (ymin.min(part.bounds.ymin), ymax.max(part.bounds.ymax));
            }
            let advance = part.advance;
            node.push(part, (x, 0.0));
            x += advance;
        }
        if has_space {
            x += length(&operator.right, node.size);
            xmax = xmax.max(x);
        }
        node.bounds = Bounds::new(xmin, xmax, ymin, ymax);
        node.advance = xmax;
        node.text = Some(element.text().to_owned());
        node.kind = Kind::Operator(operator);
        Ok(node)
    }

    fn space(&self, element: &Element, parent: &Open) -> Result<Node> {
        let (mut node, _) = self.empty(element, parent, Kind::Space)?;
        let size = |name: &str| length(element.attr(name).unwrap_or("0"), node.size);
        node.bounds = Bounds::new(0.0, size("width"), -size("depth"), size("height"));
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    fn row(&self, element: &mut Element, parent: &Open, mut given: Given) -> Result<Node> {
        let kind = if matches!(element.tag.as_str(), "mpadded" | "mphantom") { Kind::Padded } else { Kind::Row };
        let (mut node, style) = self.empty(element, parent, kind)?;
        let len = element.children.len();
        for (place, child) in element.children.iter_mut().enumerate() {
            if child.tag == "mi" && is_operator(child.text()) {
                child.tag = "mo".into();
            }
            if child.tag == "mo" {
                infer_form(place, child, &element.tag, len);
            }
        }
        let is_break = |child: &Element| child.tag == "mspace" && child.attr("linebreak") == Some("newline");
        let tag = element.tag.clone();
        if element.children.iter().any(is_break) {
            let mut lines = vec![Vec::new()];
            for child in std::mem::take(&mut element.children) {
                if is_break(&child) {
                    lines.push(Vec::new())
                } else {
                    lines.last_mut().expect("starts with one").push(child)
                }
            }
            return self.lines(lines, node, &style, &tag, len, parent);
        }
        let is_nothing = |child: &Element| child.tag == "mo" && child.text().is_empty();
        let (mut ymin, mut ymax) = (9999.0f64, -9999.0f64);
        for child in element.children.iter().filter(|child| !is_nothing(child)) {
            let open = Open { parent: Some(parent), style: &style, tag: &tag, len, parts: &[], size: node.size };
            let part = self.node(&mut child.clone(), &open, Given { is_measured: true, ..given })?;
            (ymin, ymax) = (ymin.min(part.bounds.ymin), ymax.max(part.bounds.ymax));
        }
        given.row = Some((ymin, ymax));
        (ymin, ymax) = (9999.0, -9999.0);
        let (mut x, mut xmin, mut xmax) = (0.0, f64::INFINITY, 0.0f64);
        for child in element.children.iter_mut().filter(|child| !is_nothing(child)) {
            let open =
                Open { parent: Some(parent), style: &style, tag: &tag, len, parts: &node.parts, size: node.size };
            let part = self.node(child, &open, given)?;
            let bounds = part.bounds;
            (xmin, xmax) = (xmin.min(x + bounds.xmin), xmax.max(x + bounds.xmax));
            (ymin, ymax) = (ymin.min(bounds.ymin), ymax.max(bounds.ymax));
            let advance = part.advance;
            node.push(part, (x, 0.0));
            x += advance;
        }
        if node.parts.is_empty() {
            xmin = 0.0;
        }
        node.bounds = Bounds::new(xmin, xmax, ymin, ymax);
        node.advance = x;
        Ok(node)
    }

    /// A row with line breaks.
    fn lines(
        &self,
        lines: Vec<Vec<Element>>,
        mut node: Node,
        style: &Style,
        tag: &str,
        len: usize,
        parent: &Open,
    ) -> Result<Node> {
        for line in lines {
            let open = Open { parent: Some(parent), style, tag, len, parts: &node.parts, size: node.size };
            let row = self.row(&mut Element::row(line), &open, Given::default())?;
            node.parts.push(row);
        }
        let gap = 2.0 * self.unit(&node, Length::Leading);
        let is_whole = parent.parent.ok_or(Failed)?.tag == "math";
        let heights = node.parts[1..].iter().map(|line| line.bounds.ymax - line.bounds.ymin + gap);
        let shift = if is_whole { 0.0 } else { pyext::sum(heights) / 2.0 };
        let mut y = 0.0;
        for i in 0..node.parts.len() {
            if i > 0 {
                y += node.parts[i].bounds.ymax - node.parts[i - 1].bounds.ymin + gap;
            }
            node.places.push((0.0, y - shift));
        }
        let (first, last) = (&node.parts[0], &node.parts[node.parts.len() - 1]);
        let (ymin, ymax) = (-y + last.bounds.ymin + shift, first.bounds.ymax + shift);
        let xmin = node.parts.iter().map(|line| line.bounds.xmin).fold(f64::INFINITY, f64::min);
        let xmax = node.parts.iter().map(|line| line.bounds.xmax).fold(f64::NEG_INFINITY, f64::max);
        node.advance = node.parts.iter().map(|line| line.advance).fold(f64::NEG_INFINITY, f64::max);
        node.bounds = Bounds::new(xmin, xmax, ymin, ymax);
        Ok(node)
    }

    fn padded(&self, element: &mut Element, parent: &Open, given: Given) -> Result<Node> {
        let mut node = self.row(element, parent, given)?;
        let size = node.size;
        let adjust = |text: &str, value: f64| -> Result<f64> {
            Ok(match (text.chars().next(), text.strip_suffix('%')) {
                (Some('+'), _) => value + length(&text[1..], size),
                (Some('-'), _) => value - length(&text[1..], size),
                (_, Some(percent)) => value * (pyext::parse_float(percent).ok_or(Failed)? / 100.0),
                _ => length(text, size),
            })
        };
        let given = |name: &str| element.attr(name).filter(|text| !text.is_empty());
        if let Some(space) = given("lspace") {
            let shift = adjust(space, 0.0)?;
            node.places.iter_mut().for_each(|place| place.0 += shift);
        }
        if let Some(offset) = given("voffset") {
            let shift = adjust(offset, 0.0)?;
            node.places.iter_mut().for_each(|place| place.1 -= shift);
        }
        let bounds = &mut node.bounds;
        if let Some(width) = given("width") {
            bounds.xmax = bounds.xmin + adjust(width, bounds.xmax - bounds.xmin)?;
        }
        if let Some(height) = given("height") {
            bounds.ymax = adjust(height, bounds.ymax)?;
        }
        if let Some(depth) = given("depth") {
            bounds.ymin = -adjust(depth, bounds.ymin)?;
        }
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    fn fraction(&self, element: &mut Element, parent: &Open, mut given: Given) -> Result<Node> {
        let before = Style::read(element, Some(parent.style))?;
        let is_small = given.is_script() || given.is_in_fraction || !before.is_display;
        if element.attr("displaystyle") != Some("true") && is_small {
            element.set("scriptlevel", &(before.level + 1).to_string());
        }
        let (mut node, style) = self.empty(element, parent, Kind::Fraction)?;
        let [above, below] = element.children.as_mut_slice() else { return Err(Failed) };
        (given.is_in_fraction, given.is_super) = (true, false);
        let open = Open { parent: Some(parent), style: &style, tag: "mfrac", len: 2, parts: &[], size: node.size };
        let (above, below) = (self.node(above, &open, given)?, self.node(below, &open, given)?);
        let shrink = self.font.length(Length::ScriptPercent) / 100.0;
        let levels = (style.level - 1).max(0) as f64;
        let bar = (self.size * shrink.powf(levels)).max(24.0 * 0.3) / UNITS * self.font.length(Length::FractionRule);
        let bar = match element.attr("linethickness") {
            Some(text) => length(text, node.size),
            None => bar,
        };
        let (up, down, gap_above, gap_below) = if style.is_display {
            (
                Length::NumeratorUpDisplay,
                Length::DenominatorDownDisplay,
                Length::NumeratorGapDisplay,
                Length::DenominatorGapDisplay,
            )
        } else {
            (Length::NumeratorUp, Length::DenominatorDown, Length::NumeratorGap, Length::DenominatorGap)
        };
        let axis = self.font.length(Length::Axis);
        let axis = if parent.tag == "mrow" { axis * (parent.size / UNITS) } else { node.units(axis) };
        let up = node
            .units(-self.font.length(up))
            .min(-(axis + self.unit(&node, gap_above) - above.bounds.ymin + bar / 2.0));
        let down = self.unit(&node, down).max(-axis + self.unit(&node, gap_below) + below.bounds.ymax + bar / 2.0);
        let thin = length("thinmathspace", node.size);
        let x = match parent.last().map(|last| matches!(last.kind, Kind::Fraction)) {
            Some(true) => length("verythinmathspace", node.size),
            Some(false) => thin,
            None => 0.0,
        };
        let width = above.bounds.xmax.max(below.bounds.xmax);
        let middle = |part: &Node| x + (width - part.bounds.width()) / 2.0;
        node.bounds = Bounds::new(0.0, x + width + thin, -down + below.bounds.ymin, -up + above.bounds.ymax);
        node.advance = node.bounds.xmax;
        let places = [(middle(&above), up), (middle(&below), down)];
        node.push(above, places[0]);
        node.push(below, places[1]);
        let line = self.line(width, bar, &node.color, given);
        node.push(line, (x, -axis - bar / 2.0));
        Ok(node)
    }

    fn root(&self, element: &mut Element, parent: &Open, given: Given) -> Result<Node> {
        let (mut node, style) = self.empty(element, parent, Kind::Other)?;
        let (tag, len) = (element.tag.clone(), element.children.len());
        let open = Open { parent: Some(parent), style: &style, tag: &tag, len, parts: &[], size: node.size };
        let (base, degree) = if tag == "msqrt" {
            (self.together(element, &open, given)?, None)
        } else {
            let [base, degree, ..] = element.children.as_mut_slice() else { return Err(Failed) };
            let base = self.node(base, &open, given)?;
            degree.deepen(style.level + 2);
            (base, Some(self.node(degree, &open, given)?))
        };
        let sign = self.font.variant(self.font.index('√'), node.to_units(base.bounds.ymax - base.bounds.ymin), true)?;
        let gap = self.unit(&node, if style.is_display { Length::RadicalGapDisplay } else { Length::RadicalGap });
        let rule = self.font.length(Length::RadicalRule);
        let (raise, bounds) = (self.font.length(Length::DegreeRaise), sign.bounds);
        let is_low =
            base.bounds.ymax > node.units(bounds.ymax) - gap || base.bounds.ymin <= node.units(bounds.ymin + rule);
        let (y, mut degree_y) = if is_low {
            let y = -(base.bounds.ymax + gap + node.units(rule) - node.units(bounds.ymax));
            let bottom = y - node.units(bounds.ymin);
            (y, bottom - node.units(bounds.ymax - bounds.ymin) * raise / 100.0)
        } else {
            (0.0, 0.0 - node.units(bounds.ymax) * raise / 100.0)
        };
        let mut x = 0.0;
        let mut ymax = -y + node.units(bounds.ymax);
        if let Some(degree) = degree {
            x += self.unit(&node, Length::KernBeforeDegree);
            degree_y += degree.bounds.ymin;
            let advance = degree.advance;
            ymax = ymax.max(-degree_y + degree.bounds.ymax);
            node.push(degree, (x, degree_y));
            x += advance;
            x += self.unit(&node, Length::KernAfterDegree);
        }
        let sign = self.glyph(sign, '√', &node, given)?;
        let advance = sign.advance;
        node.push(sign, (x, y));
        x += advance;
        let mut width = base.bounds.xmax;
        if let Some(italics) = base.last_glyph().and_then(|glyph| self.font.italics(glyph.index)) {
            width += node.units(italics);
        }
        let ymin = (-y + node.units(bounds.ymin)).min(base.bounds.ymin);
        node.push(base, (x, 0.0));
        let line = self.line(width, node.units(rule), &node.color, given);
        node.push(line, (x, y - node.units(bounds.ymax)));
        node.bounds = Bounds::new(node.units(bounds.xmin), x + width, ymin, ymax);
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    /// The children as one part.
    fn together(&self, element: &mut Element, open: &Open, given: Given) -> Result<Node> {
        match element.children.as_mut_slice() {
            [] => Err(Failed),
            [child] => self.node(child, open, given),
            children => self.node(&mut Element::row(children.to_vec()), open, given),
        }
    }

    /// Where a superscript goes, and how far it moves what follows.
    fn place_super(&self, base: &Node, script: &Node) -> (f64, f64, f64) {
        let has_limits = base.has_limits();
        if has_limits && base.is_display {
            let x = -base.bounds.width() / 2.0 - script.bounds.width() / 2.0;
            return (x, -base.bounds.ymax - self.unit(base, Length::UpperGap) + script.bounds.ymin, 0.0);
        }
        let mut x = if has_limits { -base.right_space() } else { 0.0 };
        let (last, first) = (base.last_glyph(), script.first_glyph());
        if let Some(italics) = last.as_ref().and_then(|glyph| self.font.italics(glyph.index))
            && !base.last_char().is_some_and(|c| INTEGRALS.contains(&c))
        {
            x += base.units(italics);
        }
        let bottom = first.as_ref().map_or(0.0, |g| -g.bounds.ymin + self.font.length(Length::SuperBottomMin));
        let top = base.to_units(base.bounds.ymax) - self.font.length(Length::SuperDropMax);
        let mut up = self.font.length(Length::SuperUp).max(bottom).max(top);
        if matches!(script.kind, Kind::Identifier | Kind::Number)
            && let (Some(first), Some(last)) = (&first, &last)
            && last.index >= 0
        {
            let (kern, shift) = self.font.super_kern(last, first);
            up = shift;
            x += base.units(kern);
        }
        let mut advance = x + script.bounds.xmax;
        // The text has the spaces that were put around it.
        if matches!(base.kind, Kind::Identifier) && base.text.as_ref().is_some_and(|text| pyext::len(text) > 1) {
            advance += length("verythinmathspace", base.size);
        }
        (x, base.units(-up), advance)
    }

    fn place_sub(&self, base: &Node, script: &Node) -> (f64, f64, f64) {
        let has_limits = base.has_limits();
        if has_limits && base.is_display {
            let x = -base.bounds.width() / 2.0 - script.bounds.width() / 2.0;
            return (x, -base.bounds.ymin + self.unit(base, Length::LowerGap) + script.bounds.ymax, 0.0);
        }
        let mut x = if has_limits { -base.right_space() } else { 0.0 };
        let (last, first) = (base.last_glyph(), script.first_glyph());
        if let Some(italics) = last.as_ref().and_then(|glyph| self.font.italics(glyph.index))
            && base.last_char().is_some_and(|c| INTEGRALS.contains(&c))
        {
            x -= base.units(italics);
        }
        if let (Some(last), Some(first)) = (&last, &first)
            && last.index > 0
        {
            x += base.units(self.font.sub_kern(last, first));
        }
        let mut down = self.font.length(Length::SubDown);
        let is_plain = match &base.kind {
            Kind::Identifier | Kind::Number => true,
            Kind::Operator(_) => base.text.as_deref() == Some(""),
            Kind::Over { is_accent, .. } => *is_accent,
            _ => false,
        };
        if !is_plain {
            let top = first.as_ref().map_or(0.0, |g| g.bounds.ymax - self.font.length(Length::SubTopMax));
            down = down.max(top).max(self.font.length(Length::SubDropMin) - base.to_units(base.bounds.ymin));
        }
        (x, base.units(down), x + script.advance)
    }

    fn scripts(&self, element: &mut Element, parent: &Open, mut given: Given) -> Result<Node> {
        let (mut node, style) = self.empty(element, parent, Kind::Script)?;
        let tag = element.tag.clone();
        let (has_sub, has_super) = (tag != "msup", tag != "msub");
        if element.children.len() != 1 + usize::from(has_sub) + usize::from(has_super) {
            return Err(Failed);
        }
        let open = Open {
            parent: Some(parent),
            style: &style,
            tag: &tag,
            len: element.children.len(),
            parts: &[],
            size: node.size,
        };
        let mut children = element.children.iter_mut();
        let mut next = || children.next().ok_or(Failed);
        let base = self.node(next()?, &open, given)?;
        (given.is_sub, given.is_super) = (given.is_sub || has_sub, given.is_super || has_super);
        let mut script = |is_there: bool| -> Result<Option<Node>> {
            if !is_there {
                return Ok(None);
            }
            let child = next()?;
            child.deepen(style.level + 1);
            self.node(child, &open, given).map(Some)
        };
        let (sub, sup) = (script(has_sub)?, script(has_super)?);
        let bounds = base.bounds;
        let is_empty = bounds.ymax <= bounds.ymin;
        let mut x = base.advance;
        match (sub, sup) {
            (None, Some(sup)) => {
                let (dx, y, advance) = self.place_super(&base, &sup);
                node.bounds = if is_empty {
                    Bounds::new(sup.bounds.xmin, x + advance, -y, -y + sup.bounds.ymax)
                } else {
                    Bounds::new(
                        bounds.xmin.min(x + dx + sup.bounds.xmin),
                        (x + advance).max(bounds.xmax).max(x + dx + sup.bounds.xmax),
                        bounds.ymin.min(-y + sup.bounds.ymin),
                        bounds.ymax.max(-y + sup.bounds.ymax),
                    )
                };
                node.push(base, (0.0, 0.0));
                node.push(sup, (x + dx, y));
            }
            (Some(sub), None) => {
                if let Kind::Over { is_accent: true, base_advance } = base.kind {
                    x = base_advance;
                }
                let (dx, y, advance) = self.place_sub(&base, &sub);
                node.bounds = Bounds::new(
                    bounds.xmin.min(x + dx + sub.bounds.xmin),
                    (x + advance).max(bounds.xmax).max(x + dx + sub.bounds.xmax),
                    bounds.ymin.min(-y + sub.bounds.ymin),
                    bounds.ymax.max(-y + sub.bounds.ymax),
                );
                node.push(base, (0.0, 0.0));
                node.push(sub, (x + dx, y));
            }
            (Some(sub), Some(sup)) => {
                let (sub_x, mut sub_y, sub_advance) = self.place_sub(&base, &sub);
                let (sup_x, mut sup_y, sup_advance) = self.place_super(&base, &sup);
                let gap = self.unit(&node, Length::ScriptGap);
                if sub_y - sub.bounds.ymax - (sup_y - sup.bounds.ymin) < gap {
                    let more = gap - (sub_y - sub.bounds.ymax) + (sup_y - sup.bounds.ymin);
                    sub_y += more / 2.0;
                    sup_y -= more / 2.0;
                }
                let top = -sup_y + sup.bounds.ymax;
                node.bounds = if is_empty {
                    Bounds::new(0.0, x + sub_advance.max(sup_advance), -sub_y, top)
                } else {
                    // The sign of the lowest point of the base is as in Python.
                    let bottom = (-bounds.ymin).min(-sub_y + sub.bounds.ymin);
                    Bounds::new(bounds.xmin, (x + sup_advance).max(x + sub_advance), bottom, bounds.ymax.max(top))
                };
                node.push(base, (0.0, 0.0));
                node.push(sub, (x + sub_x, sub_y));
                node.push(sup, (x + sup_x, sup_y));
            }
            (None, None) => return Err(Failed),
        }
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    /// Where something above a part goes.
    fn place_over(&self, base: &Node, over: &Node) -> Result<Point> {
        let mut x = (base.bounds.width() - over.bounds.width()) / 2.0 - over.bounds.xmin;
        if let Some(last) = base.last_glyph()
            && base.is_single_char()?
            && !over.is_line()
        {
            if let Some(italics) = self.font.italics(last.index) {
                x += base.units(italics);
            }
            if let Some(place) = self.font.accent_place(last.index) {
                x = base.units(place);
                let own = if over.is_single_char()? {
                    self.font.accent_place(over.last_glyph().ok_or(Failed)?.index)
                } else {
                    None
                };
                x -= match own {
                    Some(own) => over.units(own),
                    None => over.bounds.width() / 2.0 + over.bounds.xmin / 2.0,
                };
            }
        }
        Ok((x, -base.bounds.ymax - self.unit(base, Length::OverGap) + over.bounds.ymin))
    }

    fn place_under(&self, base: &Node, under: &Node) -> Result<Point> {
        let mut x = (base.bounds.width() - under.bounds.width()) / 2.0 - under.bounds.xmin;
        if let Some(last) = base.last_glyph()
            && base.is_single_char()?
            && !under.is_line()
            && let Some(italics) = self.font.italics(last.index)
        {
            x -= base.units(italics);
        }
        Ok((x, -base.bounds.ymin + self.unit(base, Length::UnderGap) + under.bounds.ymax))
    }

    fn limits(&self, element: &mut Element, parent: &Open, mut given: Given) -> Result<Node> {
        const BAR: &str = "―";
        let (mut node, style) = self.empty(element, parent, Kind::Under)?;
        let (tag, len) = (element.tag.clone(), element.children.len());
        let is_true = |name: &str| element.attr(name).unwrap_or("false").to_lowercase() != "false";
        let (is_over_accent, is_under_accent) = (is_true("accent"), is_true("accentunder"));
        let (has_under, has_over) = (tag != "mover", tag != "munder");
        if len != 1 + usize::from(has_under) + usize::from(has_over) {
            return Err(Failed);
        }
        let open = Open { parent: Some(parent), style: &style, tag: &tag, len, parts: &[], size: node.size };
        let mut children = element.children.iter_mut();
        let mut next = || children.next().ok_or(Failed);
        let base = self.node(next()?, &open, given)?;
        let width = Some(base.bounds.width());
        let unstretched = |child: &mut Element| {
            if child.attr("stretchy") == Some("true") {
                child.set("lspace", "0");
                child.set("rspace", "0");
            }
        };
        let is_wide = |child: &Element, tags: &[&str]| tags.contains(&child.tag.as_str()) || child.is_single_sign();
        let level = style.level + 1;
        let mut under = None;
        if has_under {
            let child = next()?;
            given.is_sub = true;
            if is_wide(child, &["mover", "munder", "munderover"]) {
                given.width = width;
            }
            under = Some(if !has_over && child.text() == BAR {
                let width = given.width.ok_or(Failed)?;
                self.line(width, self.unit(&node, Length::UnderRule), "black", Given::default())
            } else {
                if !has_over {
                    unstretched(child);
                }
                if !is_under_accent {
                    child.deepen(level);
                }
                self.node(child, &open, given)?
            });
        }
        let (mut over, mut is_accent) = (None, false);
        if has_over {
            let child = next()?;
            if has_under {
                (given.width, given.is_sub) = (None, false);
            }
            if is_wide(child, &["mover", "munder"]) {
                given.width = width;
            }
            const ACCENTS: [char; 13] = ['^', '˙', 'ˆ', 'ˇ', '~', '´', '`', '¨', '⃛', '⃜', '˘', '¯', '˚'];
            let text = child.text().to_owned();
            let mut chars = text.chars();
            let is_mark = matches!((chars.next(), chars.next()), (Some(c), None) if ACCENTS.contains(&c));
            let is_line = text == BAR || (text == "¯" && self.font.index('¯') == 0);
            if has_under && !is_mark {
                unstretched(child);
            }
            if !is_mark {
                if !is_over_accent {
                    child.deepen(level);
                }
                is_accent = !has_under;
            }
            over = Some(if !has_under && is_line {
                let width = given.width.ok_or(Failed)?;
                self.line(width, self.unit(&node, Length::OverRule), "black", Given::default())
            } else {
                if !has_under {
                    unstretched(child);
                }
                self.node(child, &open, given)?
            });
        }
        let over_at = over.as_ref().map(|over| self.place_over(&base, over)).transpose()?;
        let under_at = under.as_ref().map(|under| self.place_under(&base, under)).transpose()?;
        let left = [over_at, under_at].into_iter().flatten().map(|at| at.0).fold(f64::INFINITY, f64::min);
        let base_x = if left < 0.0 { -left } else { 0.0 };
        let shifted = |x: f64| if left < 0.0 { x - left } else { x };
        let mut bounds =
            Bounds::new(base_x + base.bounds.xmin, base_x + base.bounds.xmax, base.bounds.ymin, base.bounds.ymax);
        let advance = base_x + base.advance;
        node.push(base, (base_x, 0.0));
        if let (Some(over), Some((x, y))) = (over, over_at) {
            let x = shifted(x);
            bounds.xmin = bounds.xmin.min(if has_under { x } else { x + over.bounds.xmin });
            bounds.xmax = bounds.xmax.max(x + over.bounds.xmax);
            bounds.ymax = -y + over.bounds.ymax;
            node.push(over, (x, y));
        }
        if let (Some(under), Some((x, y))) = (under, under_at) {
            let x = shifted(x);
            bounds.xmin = bounds.xmin.min(if has_over { x } else { x + under.bounds.xmin });
            bounds.xmax = bounds.xmax.max(x + under.bounds.xmax);
            bounds.ymin = -y + under.bounds.ymin;
            node.push(under, (x, y));
        }
        node.bounds = bounds;
        node.advance = bounds.xmax;
        if !has_under {
            node.kind = Kind::Over { is_accent, base_advance: advance };
            if !is_accent {
                node.advance = advance;
            }
        }
        Ok(node)
    }

    fn table(&self, element: &mut Element, parent: &Open, given: Given) -> Result<Node> {
        let (mut node, style) = self.empty(element, parent, Kind::Table)?;
        let spaces = |name: &str| -> Vec<f64> {
            let text = element.attr(name).unwrap_or("0.3em");
            let spaces: Vec<f64> = pyext::split_ws(text).map(|space| length(space, node.size)).collect();
            if spaces.is_empty() { vec![length("0.3em", node.size)] } else { spaces }
        };
        let (row_spaces, column_spaces) = (spaces("rowspacing"), spaces("columnspacing"));
        let has_places = element
            .children
            .first()
            .ok_or(Failed)?
            .children
            .first()
            .is_some_and(|cell| cell.attr("columnalign").is_some());
        let is_display = element.attr("displaystyle") == Some("true");
        let (equal_rows, equal_columns) =
            (element.attr("equalrows") == Some("true"), element.attr("equalcolumns") == Some("true"));
        let usual = element.attr("columnalign").unwrap_or("center").to_owned();
        let len = element.children.len();
        let open = Open { parent: Some(parent), style: &style, tag: "mtable", len, parts: &[], size: node.size };
        let mut rows = Vec::new();
        for row in &mut element.children {
            let places = row.attr("columnalign").unwrap_or(&usual).to_owned();
            let places: Vec<&str> = pyext::split_ws(&places).collect();
            let mut cells = Vec::new();
            for (i, cell) in row.children.iter_mut().enumerate() {
                let place = match cell.attr("columnalign") {
                    Some(place) => place.to_owned(),
                    None => (*places.get(i).or(places.last()).ok_or(Failed)?).to_owned(),
                };
                cells.push((self.node(cell, &open, given)?, place));
            }
            if cells.is_empty() {
                return Err(Failed);
            }
            rows.push(cells);
        }
        let most = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::NEG_INFINITY, f64::max);
        let least = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
        let mut tops: Vec<f64> = rows.iter().map(|row| most(&mut row.iter().map(|cell| cell.0.bounds.ymax))).collect();
        let mut bottoms: Vec<f64> =
            rows.iter().map(|row| least(&mut row.iter().map(|cell| cell.0.bounds.ymin))).collect();
        let gaps: Vec<f64> = (0..rows.len()).map(|i| row_spaces[i % row_spaces.len()]).collect();
        let mut widths = vec![0.0f64; rows.iter().map(Vec::len).max().unwrap_or(0)];
        for (c, (cell, _)) in rows.iter().flat_map(|row| row.iter().enumerate()) {
            widths[c] = widths[c].max(cell.bounds.xmax);
        }
        if equal_rows {
            tops = vec![most(&mut tops.iter().copied()); rows.len()];
            bottoms = vec![least(&mut bottoms.iter().copied()); rows.len()];
        }
        if equal_columns {
            widths = vec![most(&mut widths.iter().copied()); widths.len()];
        }
        let sum = |values: &[f64]| pyext::sum(values.iter().copied());
        let height = sum(&tops) - sum(&bottoms) + sum(&gaps[..gaps.len() - 1]);
        let gap = |c: usize| column_spaces[c % column_spaces.len()];
        let width = sum(&widths) + pyext::sum((0..widths.len() - 1).map(gap));
        let mut y = -height / 2.0 - self.unit(&node, Length::Axis);
        let mut lines = Vec::new();
        for ((top, bottom), gap) in tops.iter().zip(&bottoms).zip(&gaps) {
            lines.push(y + top);
            y += top - bottom + gap;
        }
        let is_after_fence =
            parent.last().and_then(|last| last.text.as_deref()).is_some_and(|text| LEFT_FENCES.contains(&text));
        let indent =
            if is_after_fence && !is_display && has_places { length("mediummathspace", node.size) } else { 0.0 };
        let last = lines[lines.len() - 1];
        let ymin = least(&mut rows[rows.len() - 1].iter().map(|cell| cell.0.bounds.ymin - last));
        let ymax = most(&mut rows[0].iter().map(|cell| -lines[0] + cell.0.bounds.ymax));
        for (row, y) in rows.into_iter().zip(&lines) {
            let mut x = indent;
            for (c, (cell, place)) in row.into_iter().enumerate() {
                let own = cell.bounds.width();
                let at = match place.as_str() {
                    "center" => x + widths[c] / 2.0 - own / 2.0,
                    "right" => x + widths[c] - own,
                    _ => x,
                };
                node.push(cell, (at, *y));
                x += widths[c] + gap(c);
            }
        }
        node.bounds = Bounds::new(0.0, width + indent * 2.0, ymin, ymax);
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    /// Something with lines around it or through it.
    fn enclosed(&self, element: &mut Element, parent: &Open, given: Given) -> Result<Node> {
        let (mut node, style) = self.empty(element, parent, Kind::Other)?;
        let len = element.children.len();
        let open = Open { parent: Some(parent), style: &style, tag: "menclose", len, parts: &[], size: node.size };
        let base = self.together(element, &open, given)?;
        let lines: Vec<&str> = pyext::split_ws(element.attr("notation").unwrap_or("box")).collect();
        let has = |names: &[&str]| names.iter().any(|name| lines.contains(name));
        let line = self.unit(&node, Length::RadicalRule);
        let pad = 2.0 * line;
        let Bounds { ymin, ymax, xmax, .. } = base.bounds;
        let (height, width) = (ymax - ymin + pad * 2.0, base.bounds.width() + pad * 2.0);
        let color = node.color.clone();
        let shape = |kind, width, height| self.shape(kind, Bounds::new(0.0, width, 0.0, height), &color, given);
        let horizontal = || self.line(width, line, &color, given);
        let vertical = || shape(Kind::Vertical(line), line, height);
        let bottom = -ymax + height - pad;
        let mut x = pad;
        // These lines cannot be made within something that says how wide it is.
        let is_sized = has(&[
            "box",
            "circle",
            "roundedbox",
            "updiagonalstrike",
            "downdiagonalstrike",
            "phasorangle",
            "updiagonalarrow",
        ]);
        if is_sized && given.width.is_some() {
            return Err(Failed);
        }
        if has(&["box"]) {
            let mut frame = shape(Kind::Box(line), width, height);
            frame.background = node.background.clone();
            node.push(frame, (0.0, bottom));
        }
        if has(&["circle", "roundedbox"]) {
            node.push(shape(Kind::Unsupported, width, height), (0.0, bottom));
        }
        if has(&["top", "longdiv", "actuarial"]) {
            node.push(horizontal(), (0.0, -ymax - pad));
        }
        if has(&["bottom", "madruwb", "phasorangle"]) {
            node.push(horizontal(), (0.0, -ymin + pad));
        }
        if has(&["right", "madruwb", "actuarial"]) {
            node.push(vertical(), (xmax + pad * 2.0, -ymax - pad));
        }
        if has(&["left", "longdiv"]) {
            node.push(vertical(), (0.0, -ymax - pad));
        }
        if has(&["verticalstrike"]) {
            node.push(vertical(), (width / 2.0, -ymax - pad));
        }
        if has(&["horizontalstrike"]) {
            node.push(horizontal(), (0.0, -ymin - height / 2.0));
        }
        if has(&["updiagonalstrike"]) {
            node.push(shape(Kind::Diagonal(line), width, -height), (0.0, -ymin - height + pad));
        }
        if has(&["downdiagonalstrike"]) {
            node.push(shape(Kind::Diagonal(line), width, height), (0.0, -ymin + pad));
        }
        if has(&["phasorangle"]) {
            node.push(shape(Kind::Diagonal(line), height / 3.0, -height), (0.0, -ymin - height + pad));
            x += height / 4.0;
        }
        let mut arrow = (0.0, 0.0);
        if has(&["updiagonalarrow"]) {
            let angle = height.atan2(width);
            arrow = ((10.0 + line * 2.0) * angle.cos(), (10.0 + line * 2.0) * angle.sin());
            node.push(shape(Kind::Unsupported, width, -height), (0.0, -ymin - height + pad));
        }
        node.push(base, (x, 0.0));
        node.bounds = Bounds::new(0.0, x + width + arrow.0, ymin - pad, height - pad + arrow.1);
        node.advance = node.bounds.xmax;
        Ok(node)
    }

    fn draw(&self, node: &Node, x: f64, y: f64, out: &mut Vec<Shape>) -> Result<()> {
        // A shape without a colour is black.
        let color = if node.color.is_empty() { "black" } else { &node.color };
        let filled = |color: &str| Paint { fill: Some(color.to_owned()), stroke: None, width: 1.0 };
        let rect = |x: f64, y: f64, width: f64, height: f64, paint: Paint| -> Result<Shape> {
            let [x, y, width, height] = [x, y, width, height].map(short);
            let is_there = [x, y, width, height].iter().all(|value| value.is_finite()) && width >= 0.0 && height >= 0.0;
            if is_there { Ok(Shape::Rect([x, y, width, height], paint)) } else { Err(Failed) }
        };
        let (width, height) = (node.bounds.width(), node.bounds.ymax - node.bounds.ymin);
        match &node.kind {
            _ if node.is_hidden => {}
            Kind::Glyph(glyph, _) => {
                let scale = 12.0 / UNITS * (node.size / 12.0);
                match &glyph.outline {
                    Outline::Simple(strokes) => out.extend(path(strokes.iter().copied(), x, y, scale, color)?),
                    Outline::Built { parts, is_vertical, .. } => {
                        let mut shapes = Vec::new();
                        for (part, offset) in parts {
                            let Outline::Simple(strokes) = &part.outline else { return Err(Failed) };
                            let moved = |(x, y): Point| if *is_vertical { (x, y + offset) } else { (x + offset, y) };
                            shapes.extend(path(strokes.iter().map(|stroke| stroke.map(moved)), x, y, scale, color)?);
                        }
                        out.push(Shape::Group(shapes));
                    }
                }
                // A space gives its colour to the shape before it.
                if !node.color.is_empty()
                    && let Some(last) = out.last_mut()
                {
                    last.fill(color);
                }
            }
            Kind::Horizontal(line) => out.push(rect(x, y, width, *line, filled(color))?),
            Kind::Vertical(line) => out.push(rect(x - line / 2.0, y, *line, height, filled(color))?),
            Kind::Box(line) => {
                let paint = Paint {
                    fill: Some(node.background.clone()),
                    stroke: Some(node.color.clone()),
                    width: short(*line),
                };
                out.push(rect(x, y - height, width, height, paint)?);
            }
            Kind::Diagonal(line) => {
                let steps = [x, y - height, x + width, y].map(short);
                if steps.iter().any(|value| !value.is_finite()) {
                    return Err(Failed);
                }
                let paint = Paint { fill: Some("black".into()), stroke: Some(node.color.clone()), width: short(*line) };
                out.push(Shape::Path(vec![Step::Move(steps[0], steps[1]), Step::Line(steps[2], steps[3])], paint));
            }
            Kind::Unsupported => return Err(Failed),
            _ => {}
        }
        if matches!(
            node.kind,
            Kind::Glyph(..)
                | Kind::Horizontal(_)
                | Kind::Vertical(_)
                | Kind::Box(_)
                | Kind::Diagonal(_)
                | Kind::Unsupported
        ) {
            return Ok(());
        }
        if node.background != "none" {
            out.push(rect(x + node.bounds.xmin, y - node.bounds.ymax, width, height, filled(&node.background))?);
        }
        node.parts.iter().zip(&node.places).try_for_each(|(part, at)| self.draw(part, x + at.0, y + at.1, out))
    }
}

impl Shape {
    fn fill(&mut self, color: &str) {
        match self {
            Shape::Group(shapes) => shapes.iter_mut().for_each(|shape| shape.fill(color)),
            Shape::Path(_, paint) | Shape::Rect(_, paint) => paint.fill = Some(color.to_owned()),
        }
    }
}

/// An outline in its place; nothing if it is empty.
fn path(strokes: impl Iterator<Item = Stroke>, x: f64, y: f64, scale: f64, color: &str) -> Result<Option<Shape>> {
    // Python makes a complex number of a point, which decides the sign of a zero.
    let at = |p: Point| {
        let (x, y) = (short(x + p.0 * scale), short(y - p.1 * scale));
        (x + (y * 0.0 - 0.0), y + 0.0)
    };
    let (mut steps, mut start, mut current) = (Vec::new(), (0.0, 0.0), (0.0, 0.0));
    let close = |steps: &mut Vec<Step>, start: Point, current: Point| {
        if start != current {
            steps.push(Step::Line(start.0, start.1));
        }
        steps.push(Step::Close);
    };
    for stroke in strokes {
        match stroke {
            Stroke::Move(p) => {
                if !steps.is_empty() {
                    close(&mut steps, start, current);
                }
                start = at(p);
                current = start;
                steps.push(Step::Move(start.0, start.1));
            }
            Stroke::Line(p) => {
                current = at(p);
                steps.push(Step::Line(current.0, current.1));
            }
            Stroke::Curve(p, q) => {
                let (p, q) = (at(p), at(q));
                const PART: f64 = 2.0 / 3.0;
                let near = |from: Point| (from.0 + PART * (p.0 - from.0), from.1 + PART * (p.1 - from.1));
                let (first, second) = (near(current), near(q));
                steps.push(Step::Curve([first.0, first.1, second.0, second.1, q.0, q.1]));
                current = q;
            }
        }
        if !(current.0.is_finite() && current.1.is_finite()) {
            return Err(Failed);
        }
    }
    if steps.is_empty() {
        return Ok(None);
    }
    close(&mut steps, start, current);
    Ok(Some(Shape::Path(steps, Paint { fill: Some(color.to_owned()), stroke: None, width: 1.0 })))
}

//! Pages that only have paths are kept as a picture: the port of `vector.py`.

use std::fmt::Write;
use std::rc::Rc;

use xml::Element;

use crate::geometry::{Affine, BBox, common, parse_box, transformed};
use crate::package::{child, is_false, is_true, text};
use crate::path::{Budget, Command, parse};
use crate::resources::{Color, Style};
use crate::scene::{Context, Scene};
use crate::{Error as FileError, limit};

const MAX_SIDE: f64 = 8192.0;
const MAX_PIXELS: f64 = 16_000_000.0;
/// Pixels per millimetre, for 200 dots per inch.
const SCALE: f64 = 200.0 / 25.4;
const MAX_SVG: usize = 128 << 20;

pub enum Error {
    /// The page cannot be kept as a picture.
    Unsupported(String),
    /// The file cannot be read.
    Fatal(FileError),
}

impl From<FileError> for Error {
    fn from(e: FileError) -> Self {
        Self::Fatal(e)
    }
}

type Result<T> = std::result::Result<T, Error>;

fn refuse<T>(why: &str) -> Result<T> {
    Err(Error::Unsupported(why.to_string()))
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Rule {
    NonZero,
    EvenOdd,
}

impl Rule {
    fn new(name: Option<&str>) -> Result<Self> {
        match name {
            None | Some("NonZero") => Ok(Self::NonZero),
            Some("Even-Odd") => Ok(Self::EvenOdd),
            Some(_) => refuse("an unknown fill rule"),
        }
    }

    fn name(self) -> &'static str {
        if self == Self::NonZero { "nonzero" } else { "evenodd" }
    }
}

/// An area that something can be seen in.
pub struct Clip {
    commands: Vec<Command>,
    transform: Affine,
    rule: Rule,
}

pub struct VectorPath {
    pub commands: Vec<Command>,
    pub transform: Affine,
    pub boundary: BBox,
    pub style: Style,
    clips: Vec<Rc<[Clip]>>,
}

fn number(value: Option<&str>, usual: f64) -> Result<f64> {
    match value.map_or(Some(usual), pyext::parse_float).filter(|value| value.is_finite()) {
        Some(value) => Ok(value),
        None => refuse("a drawing parameter is no number"),
    }
}

fn affine(value: Option<&str>) -> Result<Affine> {
    match (value, Affine::parse(value)) {
        (Some(_), None) => refuse("an invalid matrix"),
        (_, matrix) => Ok(matrix.unwrap_or(Affine::NONE)),
    }
}

/// A path as it is drawn. `None` if it cannot be seen.
pub fn path(element: &Element, context: &Context, style: Style, budget: &mut Budget) -> Result<Option<VectorPath>> {
    if is_false(style.visible.as_deref().unwrap_or("true")) || number(style.alpha.as_deref(), 255.0)? == 0.0 {
        return Ok(None);
    }
    let Some(place) = element.attr("Boundary").and_then(parse_box) else {
        return refuse("a path without a place");
    };
    let boundary = transformed(place, &context.transform).and_then(|bbox| common(bbox, context.clip));
    let Some(boundary) = boundary else { return Ok(None) };
    let transform = context.transform.compose(&Affine::moving(place[0], place[1]));
    let transform = transform.compose(&affine(element.attr("CTM"))?);
    let commands = drawn(element, budget)?;
    let mut all = context.clips.clone();
    all.extend(clips(element, &transform, budget)?);
    Ok(Some(VectorPath { commands, transform, boundary, style, clips: all }))
}

/// The commands of a path, which must begin somewhere.
fn drawn(element: &Element, budget: &mut Budget) -> Result<Vec<Command>> {
    let commands = parse(&text(child(element, "AbbreviatedData")), budget)?;
    match commands.filter(|commands| matches!(commands[0], Command::Move(_))) {
        Some(commands) => Ok(commands),
        None => refuse("invalid path commands"),
    }
}

/// The areas that an element can be seen in.
pub fn clips(element: &Element, base: &Affine, budget: &mut Budget) -> Result<Vec<Rc<[Clip]>>> {
    let mut out = Vec::new();
    for clip in child(element, "Clips").iter().flat_map(|clips| clips.elements()) {
        let mut areas = Vec::new();
        for area in clip.elements().filter(|area| &*area.name == "Area") {
            let mut objects = area.elements();
            let Some(path) = objects.next().filter(|path| &*path.name == "Path" && objects.next().is_none()) else {
                return refuse("only paths can be clips");
            };
            if !is_false(path.attr("Stroke").unwrap_or("true")) && !is_true(path.attr("Fill").unwrap_or("false")) {
                return refuse("a line cannot be a clip");
            }
            let commands = drawn(path, budget)?;
            let mut transform = affine(area.attr("CTM"))?;
            if let Some([x, y, ..]) = path.attr("Boundary").and_then(parse_box) {
                transform = transform.compose(&Affine::moving(x, y));
            }
            let transform = base.compose(&transform.compose(&affine(path.attr("CTM"))?));
            areas.push(Clip { commands, transform, rule: Rule::new(path.attr("Rule"))? });
        }
        if areas.is_empty() {
            return refuse("an empty clip");
        }
        out.push(areas.into());
    }
    Ok(out)
}

fn matrix(transform: &Affine) -> String {
    let values = transform.values().map(|value| pyext::general_to(value, 12));
    format!("matrix({})", values.join(" "))
}

fn data(commands: &[Command]) -> String {
    let part = |command: &Command| {
        let (name, values): (_, &[f64]) = match command {
            Command::Move(values) => ("M", values),
            Command::Line(values) => ("L", values),
            Command::Quadratic(values) => ("Q", values),
            Command::Cubic(values) => ("C", values),
            Command::Arc(values) => ("A", values),
            Command::Close => ("Z", &[]),
        };
        let values: Vec<String> = values.iter().map(|value| pyext::general_to(*value, 12)).collect();
        format!("{name}{}", values.join(" "))
    };
    commands.iter().map(part).collect::<Vec<_>>().join(" ")
}

/// A colour and how far it covers.
fn color(color: Option<&Color>) -> Result<(String, f64)> {
    let usual = Color::default();
    let color = color.unwrap_or(&usual);
    if color.is_special {
        return refuse("an unsupported colour");
    }
    let values = pyext::split_ws(color.value.as_deref().unwrap_or("0 0 0")).map(|value| number(Some(value), 0.0));
    let values = values.collect::<Result<Vec<f64>>>()?;
    if !values.iter().all(|value| (0.0..=255.0).contains(value)) {
        return refuse("a colour out of range");
    }
    let values = match values[..] {
        [gray] => [gray; 3],
        [red, green, blue] => [red, green, blue],
        [c, m, y, k] => [c, m, y].map(|ink| 255.0 * (1.0 - ink / 255.0) * (1.0 - k / 255.0)),
        _ => return refuse("unsupported parts of a colour"),
    };
    let alpha = number(color.alpha.as_deref(), 255.0)?;
    if !(0.0..=255.0).contains(&alpha) {
        return refuse("a colour out of range");
    }
    let [red, green, blue] = values.map(|value| pyext::round0(value) as i64);
    Ok((format!("rgb({red},{green},{blue})"), alpha / 255.0))
}

/// The attributes for the way that a path is drawn.
fn paint(style: &Style) -> Result<String> {
    let alpha = number(style.alpha.as_deref(), 255.0)?;
    if !(0.0..=255.0).contains(&alpha) {
        return refuse("a colour out of range");
    }
    let mut out = String::new();
    let mut put = |name: &str, value: &str| {
        // Writing to a text cannot fail.
        let _ = write!(out, " {name}=\"{value}\"");
    };
    let real = pyext::float_repr;
    put("opacity", &real(alpha / 255.0));
    put("fill-rule", Rule::new(style.rule.as_deref())?.name());
    let is_filled = is_true(style.fill.as_deref().unwrap_or("false"));
    let is_stroked = is_true(style.stroke.as_deref().unwrap_or("true"));
    for (name, is_used, own) in [("fill", is_filled, &style.fill_color), ("stroke", is_stroked, &style.stroke_color)] {
        if is_used {
            let (color, opacity) = color(own.as_ref())?;
            put(name, &color);
            put(&format!("{name}-opacity"), &real(opacity));
        } else {
            put(name, "none");
        }
    }
    let width = number(style.width.as_deref(), 0.353)?;
    if width < 0.0 {
        return refuse("a line of negative width");
    }
    put("stroke-width", &real(width));
    let (cap, join) = (style.cap.as_deref().unwrap_or("Butt"), style.join.as_deref().unwrap_or("Miter"));
    if !["Butt", "Round", "Square"].contains(&cap) || !["Miter", "Round", "Bevel"].contains(&join) {
        return refuse("an unknown kind of line");
    }
    put("stroke-linecap", &cap.to_lowercase());
    put("stroke-linejoin", &join.to_lowercase());
    let miter = number(style.miter.as_deref(), 3.528)?;
    if miter < 1.0 {
        return refuse("an invalid miter limit");
    }
    put("stroke-miterlimit", &real(miter));
    if let Some(dash) = &style.dash {
        if pyext::len(dash) > 4096 {
            return Ok(limit("the pattern of a line is too long")?);
        }
        let dash = pyext::split_ws(dash).map(|value| number(Some(value), 0.0)).collect::<Result<Vec<f64>>>()?;
        if dash.iter().any(|value| *value < 0.0) || dash.iter().all(|value| *value == 0.0) {
            return refuse("an invalid pattern of a line");
        }
        put("stroke-dasharray", &dash.into_iter().map(real).collect::<Vec<_>>().join(" "));
        put("stroke-dashoffset", &real(number(style.dash_offset.as_deref(), 0.0)?));
    }
    Ok(out)
}

/// The paths of a page as SVG.
fn svg(scene: &Scene) -> Result<String> {
    let [x, y, x1, y1] = scene.page;
    let (width, height) = (x1 - x, y1 - y);
    let scale = SCALE.min(MAX_SIDE / width).min(MAX_SIDE / height).min((MAX_PIXELS / width / height).sqrt());
    let pixels = |size: f64| ((size * scale) as i64).max(1);
    let real = pyext::float_repr;
    let (mut definitions, mut body) = (String::new(), String::new());
    let mut known: Vec<*const Clip> = Vec::new();
    let clip_start = |out: &mut String, name: &str| {
        *out += &format!("<clipPath id=\"{name}\" clipPathUnits=\"userSpaceOnUse\">");
    };
    for (i, path) in scene.paths.iter().enumerate() {
        let [x0, y0, x1, y1] = path.boundary;
        let sizes = [x0, y0, x1 - x0, y1 - y0].map(real);
        clip_start(&mut definitions, &format!("boundary{i}"));
        definitions += &format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"/></clipPath>",
            sizes[0], sizes[1], sizes[2], sizes[3]
        );
        body += &format!("<g clip-path=\"url(#boundary{i})\">");
        for areas in &path.clips {
            let at = known.iter().position(|known| *known == areas.as_ptr()).unwrap_or_else(|| {
                clip_start(&mut definitions, &format!("clip{}", known.len()));
                for area in areas.iter() {
                    let (data, matrix, rule) = (data(&area.commands), matrix(&area.transform), area.rule.name());
                    definitions += &format!("<path d=\"{data}\" transform=\"{matrix}\" clip-rule=\"{rule}\"/>");
                }
                definitions += "</clipPath>";
                known.push(areas.as_ptr());
                known.len() - 1
            });
            body += &format!("<g clip-path=\"url(#clip{at})\">");
        }
        let (data, matrix) = (data(&path.commands), matrix(&path.transform));
        body += &format!("<path d=\"{data}\" transform=\"{matrix}\"{}/>", paint(&path.style)?);
        body += &"</g>".repeat(path.clips.len() + 1);
    }
    let view = [x, y, width, height].map(real).join(" ");
    let (width, height) = (pixels(width), pixels(height));
    Ok(format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"{view}\">\
         <defs>{definitions}</defs>{body}</svg>"
    ))
}

/// The paths of a page as PNG. `None` if they leave the page white.
pub fn draw(scene: &Scene) -> Result<Option<Vec<u8>>> {
    let svg = svg(scene)?;
    if svg.len() > MAX_SVG {
        return Ok(limit("max_entry_bytes")?);
    }
    media::draw_page(&svg).map_err(Error::Unsupported)
}

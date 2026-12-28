//! Lines of text with the box of each character: the port of `text.py`.

use std::collections::HashMap;
use std::rc::Rc;

use blocks::span::Styles;
use docvortex_core::ofd_text_geometry::glyph_geometries;
use pyext::log::Logger;
use xml::Element;

use crate::font::Font;
use crate::geometry::{Affine, BBox, Point, common, full_angle, hull, parse_box, transformed};
use crate::package::{Package, child, is_false, is_true, number, text};
use crate::resources::{self, Resources, Style};
use crate::scene::Context;
use crate::{Error, Result, limit, wrong};

const LOG: Logger = Logger("ofd");
/// For all text of a file together.
const MAX_CHARACTERS: usize = 2_000_000;
const MAX_BYTES: usize = 64 << 20;
const MAX_FONT: usize = 32 << 20;
/// How many characters are placed at once.
const BATCH: usize = 256;

#[derive(Default)]
pub struct Budget {
    bytes: usize,
    characters: usize,
    mapped: usize,
    glyphs: usize,
    distances: usize,
}

fn charge(count: &mut usize, by: usize, most: usize) -> Result<()> {
    *count += by;
    if *count > most { limit("the text of the file is too long") } else { Ok(()) }
}

/// The fonts that were read, by part. `None` for those that cannot be used.
pub struct Fonts<'a> {
    package: &'a Package<'a>,
    known: HashMap<String, Option<Rc<Font>>>,
}

impl<'a> Fonts<'a> {
    pub fn new(package: &'a Package<'a>) -> Self {
        Self { package, known: HashMap::new() }
    }

    fn get(&mut self, part: &str) -> Result<Option<Rc<Font>>> {
        if let Some(font) = self.known.get(part) {
            return Ok(font.clone());
        }
        let data = match self.package.asset(part) {
            Ok(data) => Some(data).filter(|data| data.len() <= MAX_FONT),
            Err(e @ (Error::Limit(_) | Error::Packing(_))) => return Err(e),
            Err(_) => None,
        };
        let font = data.and_then(|data| Font::read(&data)).map(Rc::new);
        if font.is_none() {
            LOG.warning(&format!("the font {part:?} cannot be used"));
        }
        self.known.insert(part.to_string(), font.clone());
        Ok(font)
    }
}

/// A character on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Glyph {
    pub bbox: BBox,
    pub origin: Point,
}

/// Where a line stands among the objects around it: what holds it, and the
/// first and the last place in that.
pub type Place = (usize, usize, usize);

#[derive(Clone, Debug)]
pub struct Line {
    pub text: String,
    /// The same text in pieces that look alike.
    pub runs: Vec<(String, Styles)>,
    pub bbox: BBox,
    pub glyphs: Vec<Glyph>,
    /// In full degrees.
    pub angle: i32,
    pub size: f64,
    pub order: usize,
    pub layer: Rc<str>,
    pub template: Option<u64>,
    /// The box that the file gives, if it is of use.
    pub given: Option<BBox>,
    pub place: Option<Place>,
}

/// The text of a `TextCode`, in which `\` and four digits stand for a character.
fn decode(code: &Element, budget: &mut Budget) -> Result<String> {
    let raw = code.full_text();
    let mut is_wrong = false;
    let decoded = pyext::re!(r"\\([0-9A-Fa-f]{4})").sub_with(&raw, |found| {
        let code = found.get(1).and_then(|digits| u32::from_str_radix(digits.as_str(), 16).ok());
        let character = code.and_then(char::from_u32);
        // Halves of characters stop Python when it counts the bytes.
        is_wrong |= character.is_none();
        character.map_or_else(String::new, String::from)
    });
    if is_wrong {
        return wrong("text with half of a character");
    }
    charge(&mut budget.characters, pyext::len(&decoded), MAX_CHARACTERS)?;
    charge(&mut budget.bytes, decoded.len(), MAX_BYTES)?;
    Ok(decoded.into_owned())
}

/// The distances between characters, where `g n x` stands for `n` times `x`.
fn distances(value: Option<&str>, count: usize, budget: &mut Budget) -> Result<Vec<f64>> {
    let mut out: Vec<f64> = Vec::new();
    let parts = value.unwrap_or_default().split(|c: char| c == ',' || pyext::is_space(c));
    let parts: Vec<&str> = parts.filter(|part| !part.is_empty()).collect();
    // How many parts were looked at, and how many are done with.
    let (mut seen, mut at) = (0, 0);
    while out.len() < count && at < parts.len() {
        let is_repeat = pyext::casefold(parts[at]) == "g";
        let last = (at + if is_repeat { 3 } else { 1 }).min(parts.len());
        charge(&mut budget.distances, last.saturating_sub(seen), MAX_CHARACTERS)?;
        seen = seen.max(last);
        at += 1;
        if !is_repeat {
            out.extend(pyext::parse_float(parts[at - 1]).filter(|value| value.is_finite()));
        } else if let [times, value, ..] = parts[at..]
            && let (Some(times), Some(value)) = (signed(times), pyext::parse_float(value))
        {
            // Without two numbers after it, `g` alone is left out.
            at += 2;
            if value.is_finite() {
                let times = (times.max(0) as usize).min(count - out.len());
                out.extend(std::iter::repeat_n(value, times));
            }
        }
    }
    let last = out.last().copied().unwrap_or(0.0);
    out.resize(count, last);
    Ok(out)
}

/// `int(text)`
fn signed(text: &str) -> Option<i64> {
    match text.strip_prefix('-') {
        Some(digits) if !digits.starts_with(['+', '-']) => number(Some(digits)).map(|n| -(n.min(1 << 40) as i64)),
        Some(_) => None,
        None => number(Some(text)).map(|n| n.min(1 << 40) as i64),
    }
}

/// The glyphs that the file names for characters by their places.
fn glyph_map(object: &Element, count: usize, budget: &mut Budget) -> Result<HashMap<usize, u64>> {
    let mut out = HashMap::new();
    for element in object.elements().filter(|element| &*element.name == "CGTransform") {
        let (position, length) = (number(element.attr("CodePosition")), number(element.attr("CodeCount")));
        let (Some(position), Some(length), Some(glyphs)) = (position, length, child(element, "Glyphs")) else {
            continue;
        };
        let length = length.min((count as u64).saturating_sub(position)) as usize;
        let mut ids = Vec::new();
        let listed = text(Some(glyphs));
        for id in pyext::split_ws(&listed) {
            if ids.len() >= length {
                break;
            }
            charge(&mut budget.glyphs, 1, MAX_CHARACTERS)?;
            ids.extend(number(Some(id)));
        }
        let Some(last) = ids.last() else { continue };
        charge(&mut budget.mapped, length, MAX_CHARACTERS)?;
        out.extend((0..length).map(|i| (position as usize + i, *ids.get(i).unwrap_or(last))));
    }
    Ok(out)
}

fn styles(font: Option<&resources::Font>, style: &Style) -> Styles {
    let is_heavy = number(style.weight.as_deref()).is_some_and(|weight| weight >= 600);
    let mut out = Styles::NONE;
    if is_heavy || font.is_some_and(|font| font.is_bold) {
        out = out.with(Styles::BOLD);
    }
    if font.is_some_and(|font| font.is_italic) || is_true(style.italic.as_deref().unwrap_or_default()) {
        out = out.with(Styles::ITALIC);
    }
    out
}

/// How characters of an object are drawn.
struct Look<'a> {
    font: Option<&'a Font>,
    size: f64,
    stretch: f64,
}

impl Look<'_> {
    /// The box of a character around its origin. `room` is the distance to the
    /// next one.
    fn bbox(&self, glyph: Option<u64>, character: char, room: Option<f64>) -> BBox {
        let Self { size, stretch, .. } = *self;
        let room = room.filter(|room| *room > 0.0);
        let around = |width: f64| [0.0, -0.85 * size, width, 0.2 * size];
        let own = glyph.filter(|glyph| self.font.is_some_and(|font| font.has(*glyph))).map(|glyph| glyph as u32);
        let found = self.font.and_then(|font| Some((font, own.or_else(|| font.glyph(character))?)));
        let Some((font, glyph)) = found.filter(|(font, glyph)| font.is_drawn(*glyph)) else {
            return around(room.unwrap_or((0.5 * size * stretch).max(0.2 * size)));
        };
        let scale = size / font.units;
        if let Some([x0, y0, x1, y1]) = font.bounds(glyph) {
            let bbox = [x0 * scale * stretch, -y1 * scale, x1 * scale * stretch, -y0 * scale];
            if bbox[2] > bbox[0] && bbox[3] > bbox[1] {
                return bbox;
            }
        }
        around(room.unwrap_or(font.width(glyph) * scale * stretch).max(0.2 * size))
    }
}

/// The lines that an object of text shows, and whether each of them has
/// characters above others.
pub fn lines(
    object: &Element,
    context: &Context,
    resources: &Resources,
    fonts: &mut Fonts,
    budget: &mut Budget,
    order: usize,
    style: &Style,
) -> Result<Vec<(Line, bool)>> {
    let or = |value: &Option<Rc<str>>, usual: &str| {
        value.as_deref().filter(|value| !value.is_empty()).unwrap_or(usual).to_string()
    };
    if is_false(&or(&style.visible, "true")) || pyext::strip(&or(&style.alpha, "255")) == "0" {
        return Ok(Vec::new());
    }
    let Some(boundary) = object.attr("Boundary").and_then(parse_box) else {
        LOG.warning("a text has no usable place");
        return Ok(Vec::new());
    };
    let clip = transformed(boundary, &context.transform).and_then(|bbox| common(context.clip, bbox));
    let Some(clip) = clip else { return Ok(Vec::new()) };
    let own = Affine::parse(object.attr("CTM")).unwrap_or(Affine::NONE);
    let turned = |name| Affine::turning(number(object.attr(name)).unwrap_or(0) as f64);
    let transform = context.transform.compose(&Affine::moving(boundary[0], boundary[1])).compose(&own);
    let transform = transform.compose(&turned("ReadDirection"));
    let turn = turned("CharDirection");
    let resource = resources.font(number(object.attr("Font")));
    let size = |name| match object.attr(name) {
        None | Some("") => Some(1.0),
        Some(value) => pyext::parse_float(value),
    };
    let (size, stretch) = match (size("Size"), size("HScale")) {
        (Some(size), Some(stretch)) => (size.max(0.1), stretch.max(0.01)),
        _ => (1.0, 1.0),
    };
    let styles = styles(resource.as_deref(), style);
    let codes = object.elements().filter(|element| &*element.name == "TextCode");
    let codes = codes.map(|code| Ok((code, decode(code, budget)?))).collect::<Result<Vec<_>>>()?;
    let count = codes.iter().map(|(_, text)| pyext::len(text)).sum();
    let glyphs = glyph_map(object, count, budget)?;
    let mut font = None;
    let mut position = 0;
    let (mut x, mut y) = (None, None);
    let mut out = Vec::new();
    for (i, (code, text)) in codes.iter().enumerate().filter(|(_, (_, text))| !text.is_empty()) {
        // Python goes on with the next text without counting this one.
        let place = |name, value: &mut Option<f64>| {
            code.attr(name).is_none_or(|text| {
                let read = pyext::parse_float(text);
                *value = read.or(*value);
                read.is_some()
            })
        };
        if !place("X", &mut x) || !place("Y", &mut y) {
            continue;
        }
        let characters: Vec<char> = text.chars().collect();
        let first = position;
        position += characters.len();
        let (Some(x), Some(y)) = (x, y) else {
            LOG.warning("a text has no place to begin");
            continue;
        };
        let right = distances(code.attr("DeltaX"), characters.len() - 1, budget)?;
        let down = distances(code.attr("DeltaY"), characters.len() - 1, budget)?;
        let mut origins = vec![[x, y]];
        for (dx, dy) in right.iter().zip(&down) {
            let [x, y] = origins[origins.len() - 1];
            origins.push([x + dx, y + dy]);
        }
        if let (None, Some(part)) = (&font, resource.as_ref().and_then(|font| font.part.as_deref())) {
            font = Some(fonts.get(part)?);
        }
        let look = Look { font: font.as_ref().and_then(Option::as_deref), size, stretch };
        let mut shown = String::new();
        let mut placed = Vec::new();
        for start in (0..characters.len()).step_by(BATCH) {
            let range = start..(start + BATCH).min(characters.len());
            let (mut texts, mut boxes) = (Vec::new(), Vec::new());
            for i in range.clone() {
                let glyph = glyphs.get(&(first + i)).copied();
                let mut character = characters[i];
                if let ('¤', Some(glyph), Some(font)) = (character, glyph, look.font) {
                    character = font.character(glyph).unwrap_or(character);
                }
                let [x, y] = origins[i];
                let room = origins.get(i + 1).map(|next| pyext::hypot(x - next[0], y - next[1]));
                boxes.push(look.bbox(glyph, character, room));
                texts.push(character);
            }
            let found = glyph_geometries(transform.values(), turn.values(), &origins[range], &boxes, clip);
            for (character, glyph) in texts.into_iter().zip(found.map_err(Error::Unusable)?) {
                if let Some(glyph) = glyph {
                    shown.push(character);
                    placed.push(Glyph { bbox: glyph.bbox, origin: glyph.origin });
                }
            }
        }
        let Some(bbox) = hull(placed.iter().map(|glyph| glyph.bbox)) else { continue };
        let line = Line {
            runs: vec![(shown.clone(), styles)],
            text: shown,
            bbox,
            glyphs: placed,
            angle: full_angle(transform.angle()),
            size: size * pyext::hypot(transform.a, transform.b),
            order: order + i,
            layer: context.layer.clone(),
            template: context.template,
            given: None,
            place: None,
        };
        out.push((line, down.iter().any(|value| *value != 0.0)));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repeated_distances() {
        let read = |text, count| distances(Some(text), count, &mut Budget::default()).unwrap();
        assert_eq!(read("1,2 g 3 4", 6), [1.0, 2.0, 4.0, 4.0, 4.0, 4.0]);
        assert_eq!(read("g x 3 5", 3), [3.0, 5.0, 5.0]);
        assert_eq!(read("1 g 2", 4), [1.0, 2.0, 2.0, 2.0]);
        assert_eq!(read("g 9 1.5", 2), [1.5, 1.5]);
        assert_eq!(read("", 2), [0.0, 0.0]);
    }

    #[test]
    fn escaped_characters() {
        let code = xml::parse(br"<T>a\4e2D\12</T>").unwrap();
        assert_eq!(decode(&code, &mut Budget::default()).unwrap(), "a中\\12");
        let code = xml::parse(br"<T>\D83D\DE00</T>").unwrap();
        assert!(decode(&code, &mut Budget::default()).is_err());
    }
}

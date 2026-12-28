//! Writes a document as SVG.

use std::fmt::Write;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use pyext::html_escape;

use crate::draw::{Across, Along, Command, Document, Picture, Shape, Text};
use crate::limits::MAX_SVG_BYTES;
use crate::raster::{Canvas, Drawer, aligned, background, cropped, draw, mapped, matrix, placed, png, smooth};
use crate::shape::{
    Brush, Cap, Clip, Clips, Color, Fill, Join, Matrix, Mix, Path, Pen, Rect, Rule, Segment, transform,
};
use crate::{Error, Result, fonts};

/// Four digits at most.
fn number(v: f64) -> String {
    let v = pyext::round_n(v, 4);
    if v == v.trunc() {
        return format!("{:.0}", v + 0.0);
    }
    format!("{v:.4}").trim_end_matches('0').trim_end_matches('.').to_owned()
}

fn check(size: usize) -> Result<()> {
    if size > MAX_SVG_BYTES { Err(Error::Limit("the SVG file is too large")) } else { Ok(()) }
}

fn path_data(path: &Path, matrix: &Matrix) -> Result<String> {
    let mut out = String::new();
    for segment in transform(path, matrix) {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push(match segment {
            Segment::Move(_) => 'M',
            Segment::Line(_) => 'L',
            Segment::Cubic(_) => 'C',
            Segment::Close => 'Z',
        });
        for v in segment.points().as_flattened() {
            if !v.is_finite() {
                return Err(Error::Limit("a place is too far away"));
            }
            out.push(' ');
            out.push_str(&number(*v));
        }
        check(out.len())?;
    }
    Ok(out)
}

/// An attribute for a colour that is partly clear.
fn opacity(name: &str, color: Color) -> String {
    if color.alpha == 255 { String::new() } else { format!(" {name}=\"{}\"", number(f64::from(color.alpha) / 255.0)) }
}

fn pen(pen: &Pen, matrix: &Matrix, miter_limit: f64) -> String {
    if pen.is_null {
        return "stroke=\"none\"".to_owned();
    }
    let scale = (matrix.a.abs() + matrix.d.abs()) / 2.0;
    let width = if pen.is_cosmetic { pen.width } else { pen.width * scale.max(1e-9) };
    let cap = match pen.cap {
        Cap::Round => "round",
        Cap::Square => "square",
        Cap::Flat => "flat",
    };
    let join = match pen.join {
        Join::Round => "round",
        Join::Bevel => "bevel",
        Join::Miter => "miter",
    };
    let mut out = format!(
        "stroke=\"{}\" stroke-width=\"{}\" stroke-linecap=\"{cap}\" stroke-linejoin=\"{join}\" stroke-miterlimit=\"{}\"{}",
        pen.color.svg(),
        number(width.max(1.0)),
        number(miter_limit.max(1.0)),
        opacity("stroke-opacity", pen.color),
    );
    if !pen.dashes.is_empty() {
        let scale = if pen.is_cosmetic { 1.0 } else { scale };
        let dashes: Vec<String> = pen.dashes.iter().map(|v| number(v * scale)).collect();
        let _ = write!(out, " stroke-dasharray=\"{}\"", dashes.join(" "));
    }
    out
}

fn brush(brush: &Brush) -> String {
    if brush.fill == Fill::Null {
        return "fill=\"none\"".to_owned();
    }
    format!("fill=\"{}\"{}", brush.color.svg(), opacity("fill-opacity", brush.color))
}

fn rule(rule: Rule) -> &'static str {
    match rule {
        Rule::EvenOdd => "evenodd",
        Rule::NonZero => "nonzero",
    }
}

fn shape(shape: &Shape, matrix: &Matrix) -> Result<String> {
    let none = |name: &str| format!("{name}=\"none\"");
    let stroke = if shape.is_stroked { pen(&shape.pen, matrix, shape.miter_limit) } else { none("stroke") };
    let fill = if shape.is_filled { brush(&shape.brush) } else { none("fill") };
    let data = path_data(&shape.path, matrix)?;
    Ok(format!("<path d=\"{data}\" {stroke} {fill} fill-rule=\"{}\"/>", rule(shape.rule)))
}

/// Clipping regions with their numbers, each only once.
struct Regions<'a> {
    known: Vec<&'a Clip>,
    definitions: String,
}

impl<'a> Regions<'a> {
    fn new(document: &'a Document, matrix: &Matrix) -> Result<Self> {
        let mut out = Self { known: Vec::new(), definitions: String::new() };
        let mut before: Option<&Clips> = None;
        for command in &document.commands {
            let clips = command.clips();
            // Most shapes have the same region as the one before.
            if before.is_some_and(|before| std::rc::Rc::ptr_eq(before, clips)) {
                continue;
            }
            before = Some(clips);
            for clip in clips.iter() {
                if out.known.contains(&clip) {
                    continue;
                }
                out.known.push(clip);
                let data = path_data(&clip.path, matrix)?;
                let _ = write!(
                    out.definitions,
                    "<clipPath id=\"metafile-render-clip-{}\"><path d=\"{data}\" fill-rule=\"{}\"/></clipPath>",
                    out.known.len(),
                    rule(clip.rule),
                );
                check(out.definitions.len())?;
            }
        }
        Ok(out)
    }

    fn wrap(&self, element: String, clips: &Clips) -> String {
        let start = clips.iter().rposition(|clip| clip.mix == Mix::Copy).unwrap_or(0);
        let active = &clips[start..];
        if active.is_empty() {
            return element;
        }
        let mut out = String::with_capacity(element.len() + active.len() * 64);
        for clip in active {
            let place = self.known.iter().position(|known| *known == clip).map_or(0, |at| at + 1);
            let _ = write!(out, "<g clip-path=\"url(#metafile-render-clip-{place})\">");
        }
        out.push_str(&element);
        out.push_str(&"</g>".repeat(active.len()));
        out
    }
}

fn text_background(text: &Text, rect: &Rect) -> String {
    format!(
        "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"{}\"{}/>",
        number(rect.left),
        number(rect.top),
        number(rect.width()),
        number(rect.height()),
        text.background.svg(),
        opacity("opacity", text.background),
    )
}

/// `None` if no font can show it.
fn letters(text: &Text, matrix: &Matrix) -> Option<String> {
    let size = (text.height * matrix.d.abs().max(1e-9)).max(1.0);
    let (pieces, across) = aligned(text, matrix);
    let mut out = String::new();
    if text.is_opaque {
        let face = fonts::load(&text.font, pyext::round0(size).max(1.0));
        out = text_background(text, &background(text, matrix, &face, &pieces, across).ok()?);
    }
    let across = match across {
        Across::Left => "start",
        Across::Center => "middle",
        Across::Right => "end",
    };
    let along = match text.along {
        Along::Top => "hanging",
        Along::Bottom => "text-after-edge",
        Along::Baseline => "alphabetic",
    };
    let lines = match (text.font.is_underlined, text.font.is_struck) {
        (true, true) => " text-decoration=\"underline line-through\"",
        (true, false) => " text-decoration=\"underline\"",
        (false, true) => " text-decoration=\"line-through\"",
        (false, false) => "",
    };
    let look = format!(
        "fill=\"{}\"{} font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-style=\"{}\" \
         text-anchor=\"{across}\" dominant-baseline=\"{along}\"{lines}",
        text.color.svg(),
        opacity("opacity", text.color),
        html_escape(&text.font.name),
        number(size),
        text.font.weight,
        if text.font.is_italic { "italic" } else { "normal" },
    );
    for ([x, y], piece) in pieces {
        let (x, y) = (number(x), number(y));
        let _ = write!(out, "<text x=\"{x}\" y=\"{y}\" {look}");
        if text.rotation.abs() > 1e-6 {
            let _ = write!(out, " transform=\"rotate({} {x} {y})\"", number(text.rotation));
        }
        let _ = write!(out, ">{}</text>", html_escape(piece));
    }
    Some(out)
}

fn text(text: &Text, matrix: &Matrix) -> String {
    let letters = if text.text.is_empty() { None } else { letters(text, matrix) };
    letters.unwrap_or_else(|| match &text.bounds {
        Some(bounds) if text.is_opaque => text_background(text, &mapped(bounds, matrix)),
        _ => String::new(),
    })
}

fn picture(picture: &Picture, matrix: &Matrix) -> Result<String> {
    let Some((image, corners)) = cropped(picture)? else {
        return Ok(String::new());
    };
    let [first, across, down] = placed(&corners, matrix);
    let (w, h) = (image.w as f64, image.h as f64);
    let places = [across[0] / w, across[1] / w, down[0] / h, down[1] / h, first[0], first[1]].map(number);
    Ok(format!(
        "<image width=\"{}\" height=\"{}\" transform=\"matrix({})\" href=\"data:image/png;base64,{}\"/>",
        image.w,
        image.h,
        places.join(" "),
        STANDARD.encode(png(&image, None)?),
    ))
}

/// Something in it is mixed in a way that SVG does not know.
fn needs_pixels(document: &Document) -> bool {
    document.commands.iter().enumerate().any(|(i, command)| {
        let is_mixed = match command {
            Command::Clear { clips, .. } => i > 0 || !clips.is_empty(),
            Command::Shape(shape) => shape.rop2 != 13,
            Command::Picture(picture) => !matches!(picture.rop, 0x00cc_0020 | 0),
            Command::Text(_) => false,
        };
        is_mixed || command.clips().iter().any(|clip| !matches!(clip.mix, Mix::Copy | Mix::And))
    })
}

fn encoded(image: &Canvas, scale: usize) -> Result<String> {
    let out = STANDARD.encode(png(image, Some(96 * scale as u32))?);
    check(out.len())?;
    Ok(out)
}

pub fn write(document: &Document) -> Result<String> {
    let mut drawer = Drawer::default();
    let Document { w, h, .. } = document;
    let head = format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{w}\" height=\"{h}\" viewBox=\"0 0 {w} {h}\" \
         data-metafile-render=\"wmf-emf\">"
    );
    let fallback = "<metadata id=\"metafile-render-raster-fallback\" data-mime=\"image/png\">";
    if needs_pixels(document) {
        let image = encoded(&smooth(document, &mut drawer)?, 1)?;
        check(image.len() * 2)?;
        let out = format!(
            "{head}{fallback}{image}</metadata><image width=\"{w}\" height=\"{h}\" \
             href=\"data:image/png;base64,{image}\"/></svg>"
        );
        check(out.len())?;
        return Ok(out);
    }
    let matrix = matrix(document, 1);
    let regions = Regions::new(document, &matrix)?;
    let scale = document.scale(2);
    let image = if scale == 1 { smooth(document, &mut drawer)? } else { draw(document, scale, &mut drawer)? };
    let mut out = format!("{head}{fallback}{}</metadata>", encoded(&image, scale)?);
    drop(image);
    if !regions.definitions.is_empty() {
        let _ = write!(out, "<defs>{}</defs>", regions.definitions);
    }
    for command in &document.commands {
        let element = match command {
            Command::Clear { color, .. } => {
                let opacity = opacity("opacity", *color);
                format!("<rect x=\"0\" y=\"0\" width=\"{w}\" height=\"{h}\" fill=\"{}\"{opacity}/>", color.svg())
            }
            Command::Shape(own) => shape(own, &matrix)?,
            Command::Text(own) => text(own, &matrix),
            Command::Picture(own) => picture(own, &matrix)?,
        };
        out.push_str(&regions.wrap(element, command.clips()));
        check(out.len())?;
    }
    out.push_str("</svg>");
    check(out.len())?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        let made = [1.0, -0.00001, 0.12345, 2.5, -3.10004, 1e15].map(number);
        assert_eq!(made, ["1", "0", "0.1235", "2.5", "-3.1", "1000000000000000"]);
    }
}

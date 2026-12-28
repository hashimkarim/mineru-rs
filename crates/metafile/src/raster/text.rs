//! Texts in a drawing.

use glyphs::{Broken, Face};
use pyext::{hypot, round0};

use super::picture::smooth;
use super::pixels::{ink, over};
use super::surface::whole;
use super::{Canvas, Surface, mapped};
use crate::draw::{Across, Along, Text, check_size};
use crate::fonts;
use crate::shape::{Matrix, Point, Rect};
use crate::{Error, Result};

/// The pieces of a text that are drawn by themselves, where, and how each is
/// put around its place.
pub fn aligned<'a>(text: &'a Text, matrix: &Matrix) -> (Vec<(Point, &'a str)>, Across) {
    let origin = matrix.point(text.origin);
    if text.positions.is_empty() {
        return (vec![(origin, &text.text)], text.across);
    }
    let ends = text.text.char_indices().map(|(at, c)| (at, at + c.len_utf8()));
    let letters = ends.map(|(start, end)| &text.text[start..end]);
    let positions = text.positions.iter().map(|position| matrix.point(*position));
    let Some(end) = text.end else {
        return (positions.zip(letters).collect(), text.across);
    };
    // The text as a whole is moved, not each character.
    let end = matrix.point(end);
    let part = match text.across {
        Across::Left => 0.0,
        Across::Center => 0.5,
        Across::Right => 1.0,
    };
    let [x, y] = [0, 1].map(|i| (end[i] - origin[i]) * part);
    (positions.map(|position| [position[0] - x, position[1] - y]).zip(letters).collect(), Across::Left)
}

fn anchor(across: Across, along: Along) -> glyphs::Anchor {
    let across = match across {
        Across::Left => glyphs::Across::Left,
        Across::Center => glyphs::Across::Middle,
        Across::Right => glyphs::Across::Right,
    };
    let along = match along {
        Along::Top => glyphs::Along::Ascender,
        Along::Bottom => glyphs::Along::Descender,
        Along::Baseline => glyphs::Along::Baseline,
    };
    (across, along)
}

/// The box behind a text.
pub fn background(
    text: &Text,
    matrix: &Matrix,
    face: &Face,
    pieces: &[(Point, &str)],
    across: Across,
) -> std::result::Result<Rect, Broken> {
    if let Some(bounds) = &text.bounds {
        return Ok(mapped(bounds, matrix));
    }
    let anchor = anchor(across, text.along);
    let mut out: Option<Rect> = None;
    for ([x, y], piece) in pieces {
        let [left, top, right, bottom] = face.bbox(piece, anchor)?.map(f64::from);
        let own = Rect::new(x + left, y + top, x + right, y + bottom);
        out = Some(out.map_or(own, |out| out.union(own)));
    }
    out.ok_or(Broken)
}

/// Draws letters and the lines at them.
struct Writer<'a> {
    face: &'a Face,
    anchor: glyphs::Anchor,
    text: &'a Text,
}

/// What stops a text: only that itself, or the whole drawing.
enum Stop {
    Broken,
    Failed(Error),
}

impl From<Broken> for Stop {
    fn from(_: Broken) -> Self {
        Self::Broken
    }
}

impl Writer<'_> {
    fn write(
        &self,
        piece: &str,
        [x, y]: Point,
        bbox: [i32; 4],
        out: &mut Surface<[u8; 4]>,
    ) -> std::result::Result<(), Broken> {
        let color = self.text.color.rgba();
        let drawn = self.face.draw(piece, self.anchor, [x.fract() as f32, y.fract() as f32])?;
        let (left, top) = (i64::from(whole(x)) + i64::from(drawn.x), i64::from(whole(y)) + i64::from(drawn.y));
        let (w, h) = (out.image.w as i64, out.image.h as i64);
        let (from, to) = (left.clamp(0, w), (left + drawn.mask.w as i64).clamp(0, w));
        for line in 0..drawn.mask.h {
            let y = top + line as i64;
            if from >= to || !(0..h).contains(&y) {
                continue;
            }
            let covers = &drawn.mask.row(line)[(from - left) as usize..(to - left) as usize];
            let (y, from, to) = (y as usize, from as usize, to as usize);
            let row = &mut out.image.row_mut(y)[from..to];
            row.iter_mut().zip(covers).for_each(|(to, cover)| ink(to, color, *cover));
            out.touch(y, from, to);
        }
        let width = line_width(bbox);
        let [left, top, right, bottom] = bbox.map(f64::from);
        let mut line = |y: f64| out.line([x + left, y], [x + right, y], width, color);
        if self.text.font.is_underlined {
            line(y + bottom + f64::from(width));
        }
        if self.text.font.is_struck {
            line(y + (top + bottom) / 2.0);
        }
        Ok(())
    }

    fn turned(
        &self,
        piece: &str,
        [x, y]: Point,
        bbox: [i32; 4],
        out: &mut Surface<[u8; 4]>,
    ) -> std::result::Result<(), Stop> {
        let [left, top, right, bottom] = bbox;
        let size = (right - left).max(bottom - top).max(1);
        let padding = (f64::from(size) * 0.1).ceil().max(4.0);
        let bottom = if self.text.font.is_underlined { bottom + line_width(bbox) * 2 } else { bottom };
        let corners = [(left, top), (left, bottom), (right, top), (right, bottom)];
        let farthest = corners.map(|(x, y)| hypot(x.into(), y.into())).into_iter().fold(0.0, f64::max);
        let radius = farthest.ceil() + padding;
        let side = radius as usize * 2 + 1;
        check_size(side, side, 1).map_err(Stop::Failed)?;
        let mut patch = Surface::new(side, side);
        self.write(piece, [radius; 2], bbox, &mut patch)?;
        let patch = rotated(patch.image, -self.text.rotation, radius);
        let (w, h) = (out.image.w as f64, out.image.h as f64);
        let (left, top) = (round0(x - radius), round0(y - radius));
        let side = side as f64;
        if left >= w || top >= h || left + side <= 0.0 || top + side <= 0.0 {
            return Ok(());
        }
        let (left, top) = (left as i64, top as i64);
        for y in top.max(0)..(top + patch.h as i64).min(out.image.h as i64) {
            let (from, to) = (left.max(0), (left + patch.w as i64).min(out.image.w as i64));
            let pixels = &patch.row((y - top) as usize)[(from - left) as usize..(to - left) as usize];
            let (y, from, to) = (y as usize, from as usize, to as usize);
            let row = &mut out.image.row_mut(y)[from..to];
            row.iter_mut().zip(pixels).for_each(|(to, pixel)| *to = over(*to, *pixel));
            out.touch(y, from, to);
        }
        Ok(())
    }

    fn piece(&self, piece: &str, at: Point, out: &mut Surface<[u8; 4]>) -> std::result::Result<(), Stop> {
        let bbox = self.face.bbox(piece, self.anchor)?;
        if self.text.rotation.abs() < 1e-6 {
            Ok(self.write(piece, at, bbox, out)?)
        } else {
            self.turned(piece, at, bbox, out)
        }
    }
}

fn line_width([_, top, _, bottom]: [i32; 4]) -> i32 {
    round0(f64::from((bottom - top).max(1)) / 14.0).max(1.0) as i32
}

/// `Image.rotate` around the point at `center` on both sides, with `BICUBIC`
fn rotated(image: Canvas, degrees: f64, center: f64) -> Canvas {
    let angle = -degrees.rem_euclid(360.0).to_radians();
    let (sin, cos) = (pyext::round_n(angle.sin(), 15), pyext::round_n(angle.cos(), 15));
    let x = cos * -center + sin * -center + 0.0 + center;
    let y = -sin * -center + cos * -center + 0.0 + center;
    let mut out = Surface::new(image.w, image.h);
    smooth(&image, &[cos, sin, x, -sin, cos, y], &mut out);
    out.image
}

fn pieces(text: &Text, matrix: &Matrix, layer: &mut Surface<[u8; 4]>) -> std::result::Result<(), Stop> {
    let size = round0(text.height * matrix.d.abs().max(1e-9)).max(1.0);
    let face = fonts::load(&text.font, size);
    let (pieces, across) = aligned(text, matrix);
    if text.is_opaque {
        let Rect { left, top, right, bottom } = background(text, matrix, &face, &pieces, across)?;
        layer.rectangle([left, top, right, bottom], text.background.rgba());
    }
    let writer = Writer { face: &face, anchor: anchor(across, text.along), text };
    pieces.iter().try_for_each(|(at, piece)| writer.piece(piece, *at, layer))
}

/// Draws a text on an empty layer. Of one that no font can show, only the
/// background is left.
pub fn draw(text: &Text, matrix: &Matrix, layer: &mut Surface<[u8; 4]>) -> Result<()> {
    if !text.text.is_empty() {
        match pieces(text, matrix, layer) {
            Ok(()) => return Ok(()),
            Err(Stop::Failed(error)) => return Err(error),
            Err(Stop::Broken) => layer.clear(),
        }
    }
    if text.is_opaque
        && let Some(bounds) = &text.bounds
    {
        let Rect { left, top, right, bottom } = mapped(bounds, matrix);
        layer.rectangle([left, top, right, bottom], text.background.rgba());
    }
    Ok(())
}

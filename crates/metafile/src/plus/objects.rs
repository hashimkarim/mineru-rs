//! Brushes, pens, paths, pictures and fonts of EMF+, which records define
//! before others draw with them.

use std::collections::HashMap;
use std::rc::Rc;

use imgops::Image;
use pictures::Pixels;

use super::{Cursor, argb, finite};
use crate::draw::Drawing;
use crate::limits::{MAX_FILE_BYTES, MAX_PICTURE_BYTES, MAX_PIXELS, MAX_SIDE};
use crate::read::Reader;
use crate::shape::{Builder, Cap, Color, Font, Join, Path, Pen};
use crate::{Error, Result, malformed};

/// `None` is a brush that cannot be shown.
pub type Brush = Option<Color>;

pub struct PlusPen {
    pub pen: Pen,
    /// What its width is counted in.
    pub unit: u32,
    pub miter_limit: f64,
}

pub struct PlusFont {
    pub font: Font,
    pub unit: u32,
}

#[derive(Clone, Copy, Default)]
pub struct Format {
    pub flags: u32,
    /// 0 at the beginning, 1 in the middle and 2 at the end.
    pub across: u32,
    pub along: u32,
}

#[derive(Clone)]
pub enum Object {
    Brush(Brush),
    Pen(Rc<PlusPen>),
    Path(Rc<Path>),
    Picture(Rc<Image<[u8; 4]>>),
    Font(Rc<PlusFont>),
    Format(Format),
    /// How pictures are repeated and coloured: not used.
    Attributes,
    /// Something that is not known here. What uses it is left out.
    Unknown,
}

fn brush(cursor: &mut Cursor, drawing: &mut Drawing) -> Result<Brush> {
    cursor.version()?;
    let kind = cursor.u32()?;
    if kind == 0 {
        return cursor.u32().map(|v| Some(argb(v)));
    }
    // Others become one colour that is typical for them.
    drawing.skip();
    Ok(Some(match kind {
        1 => {
            cursor.u32()?;
            let color = argb(cursor.u32()?);
            cursor.u32()?;
            color
        }
        3 => {
            cursor.take(8)?;
            let color = argb(cursor.u32()?);
            cursor.point(false)?;
            let count = cursor.count()?;
            cursor.take(count * 4)?;
            color
        }
        4 => {
            cursor.take(8)?;
            cursor.rect(false)?;
            let color = argb(cursor.u32()?);
            cursor.take(12)?;
            color
        }
        _ => return Ok(None),
    }))
}

fn path(cursor: &mut Cursor) -> Result<Path> {
    let (count, flags) = (cursor.count()?, cursor.u32()?);
    let points = cursor.points(count, flags)?;
    let mut kinds = Vec::new();
    if flags & 0x800 != 0 {
        while kinds.len() < count {
            let (run, kind) = (cursor.u8()?, cursor.u8()?);
            let times = usize::from(run & 63);
            if times == 0 || kinds.len() + times > count || run & 64 == 0 {
                return malformed("the kinds of the points of a path are wrong");
            }
            kinds.resize(kinds.len() + times, kind);
        }
    } else {
        kinds = cursor.take(count)?.to_vec();
    }
    let mut out = Builder::default();
    let mut at = 0;
    while at < count {
        let mut last = kinds[at];
        match last & 7 {
            0 => out.move_to(points[at]),
            1 if out.current.is_some() => out.line_to(points[at]),
            3 if out.current.is_some() => {
                let Some([a, b, c]) = kinds.get(at..at + 3) else {
                    return malformed("a curve is cut off");
                };
                if [a, b, c].iter().any(|kind| *kind & 7 != 3) {
                    return malformed("a curve is cut off");
                }
                out.cubic_to([points[at], points[at + 1], points[at + 2]]);
                last = *c;
                at += 2;
            }
            _ => return malformed("a path has no beginning"),
        }
        if last & 128 != 0 {
            out.close();
        }
        at += 1;
    }
    cursor.finish()?;
    Ok(out.build())
}

fn pen(cursor: &mut Cursor, drawing: &mut Drawing) -> Result<PlusPen> {
    if cursor.u32()? != 0 {
        return malformed("the kind of a pen is wrong");
    }
    let (flags, unit, width) = (cursor.u32()?, cursor.u32()?, cursor.f32()?);
    if flags & !0x1fff != 0 || width < 0.0 || unit > 6 {
        return malformed("a pen is wrong");
    }
    let has = |bit: u32| flags & 1 << bit != 0;
    if has(0) {
        cursor.matrix()?;
    }
    let start = if has(1) { cursor.u32()? } else { 0 };
    if has(2) {
        cursor.u32()?;
    }
    let join = if has(3) { cursor.u32()? } else { 0 };
    let miter_limit = if has(4) { cursor.f32()?.max(1.0) } else { 10.0 };
    let style = if has(5) { cursor.u32()? } else { 0 };
    if has(6) {
        cursor.u32()?;
    }
    if has(7) {
        cursor.f32()?;
    }
    let mut dashes = Vec::new();
    if has(8) {
        for _ in 0..cursor.count()? {
            dashes.push(cursor.f32()?);
        }
        if dashes.iter().any(|v| *v <= 0.0) {
            return malformed("a dash has no length");
        }
    }
    if has(9) {
        cursor.u32()?;
    }
    if has(10) {
        let count = cursor.count()?;
        cursor.take(count * 4)?;
    }
    for _ in [11, 12].into_iter().filter(|bit| has(*bit)) {
        let size = cursor.u32()? as usize;
        cursor.take(size)?;
    }
    let color = brush(cursor, drawing)?;
    if dashes.is_empty() {
        dashes = match style {
            1 => vec![3.0, 1.0],
            2 => vec![1.0, 1.0],
            3 => vec![3.0, 1.0, 1.0, 1.0],
            4 => vec![3.0, 1.0, 1.0, 1.0, 1.0, 1.0],
            _ => Vec::new(),
        };
    }
    let pen = Pen {
        color: color.unwrap_or(Color::CLEAR),
        width,
        is_cosmetic: false,
        is_null: color.is_none(),
        cap: match start {
            1 => Cap::Square,
            2 => Cap::Round,
            _ => Cap::Flat,
        },
        join: match join {
            1 => Join::Bevel,
            2 => Join::Round,
            _ => Join::Miter,
        },
        dashes,
    };
    Ok(PlusPen { pen, unit, miter_limit })
}

fn check_size(w: i64, h: i64) -> Result<(usize, usize)> {
    if w <= 0 || h <= 0 {
        return malformed("a picture has no size");
    }
    if w.max(h) > MAX_SIDE as i64 || w * h > MAX_PIXELS as i64 {
        return Err(Error::Limit("a picture is too large"));
    }
    Ok((w as usize, h as usize))
}

/// Pixels as `Image.convert("RGBA")` gives them.
fn rgba(data: &[u8], pixels: Pixels) -> Image<[u8; 4]> {
    if let Some(image) = pictures::transparent(data, &pixels) {
        return image;
    }
    match pixels {
        Pixels::Rgba(image) => image,
        Pixels::GrayAlpha(image) => {
            Image::from_vec(image.w, image.h, image.data.iter().map(|[v, a]| [*v, *v, *v, *a]).collect())
        }
        other => {
            let image = other.to_rgb();
            Image::from_vec(image.w, image.h, image.data.iter().map(|[r, g, b]| [*r, *g, *b, 255]).collect())
        }
    }
}

/// `None` for kinds of pictures that are left out.
fn picture(cursor: &mut Cursor) -> Result<Option<Image<[u8; 4]>>> {
    if cursor.u32()? != 1 {
        return Ok(None);
    }
    let (w, h, stride) = (cursor.i32()?, cursor.i32()?, i64::from(cursor.i32()?));
    let (format, packing) = (cursor.u32()?, cursor.u32()?);
    let data = cursor.rest();
    if data.len() > MAX_PICTURE_BYTES {
        return Err(Error::Limit("a picture is too large"));
    }
    if packing == 1 {
        if !matches!(pictures::format(data), Some("PNG" | "JPEG")) {
            return if pictures::format(data).is_some() { Ok(None) } else { malformed("a picture cannot be read") };
        }
        let picture = pictures::open(data).or(malformed("a picture cannot be read"))?;
        let (w, h) = picture.size();
        check_size(w as i64, h as i64)?;
        return Ok(Some(rgba(data, picture.pixels)));
    }
    if packing != 0 {
        return malformed("the kind of a picture is wrong");
    }
    let (w, h) = check_size(w.into(), h.into())?;
    let depth = (format >> 8 & 255) as usize;
    if format & 0x10000 != 0 || !matches!(depth, 24 | 32) {
        return Ok(None);
    }
    let bytes = depth / 8;
    let line = stride.unsigned_abs() as usize;
    if line < w * bytes || line * h > data.len() {
        return malformed("the pixels of a picture are cut off");
    }
    let (has_alpha, is_multiplied) = (depth == 32 && format & 0x40000 != 0, format & 0x80000 != 0);
    let mut out = Image::new(w, h, [0; 4]);
    for y in 0..h {
        let from = &data[line * if stride > 0 { y } else { h - 1 - y }..];
        for (to, pixel) in out.row_mut(y).iter_mut().zip(from.chunks_exact(bytes)) {
            let alpha = if has_alpha { pixel[3] } else { 255 };
            *to = [pixel[2], pixel[1], pixel[0], alpha];
            if is_multiplied && has_alpha {
                *to = pictures::divide_alpha(*to);
            }
        }
    }
    Ok(Some(out))
}

fn font(cursor: &mut Cursor) -> Result<PlusFont> {
    let (size, unit, style) = (cursor.f32()?, cursor.u32()?, cursor.u32()?);
    cursor.u32()?;
    let count = cursor.count()?;
    let name = cursor.text(count)?.trim_end_matches('\0').to_owned();
    if size <= 0.0 || unit > 6 {
        return malformed("the size of a font is wrong");
    }
    cursor.finish()?;
    let font = Font {
        name,
        height: -size,
        weight: if style & 1 != 0 { 700 } else { 400 },
        is_italic: style & 2 != 0,
        is_underlined: style & 4 != 0,
        is_struck: style & 8 != 0,
        ..Font::default()
    };
    Ok(PlusFont { font, unit })
}

fn format(cursor: &mut Cursor) -> Result<Format> {
    let flags = cursor.u32()?;
    cursor.u32()?;
    let (across, along) = (cursor.u32()?, cursor.u32()?);
    cursor.take(16)?;
    for _ in 0..3 {
        cursor.f32()?;
    }
    cursor.u32()?;
    let (tabs, ranges) = (cursor.count()?, cursor.count()?);
    cursor.take(tabs * 4 + ranges * 8)?;
    cursor.finish()?;
    if across > 2 || along > 2 {
        return malformed("the place of a text is wrong");
    }
    Ok(Format { flags, across, along })
}

fn object(kind: u32, data: &[u8], drawing: &mut Drawing) -> Result<Object> {
    let mut cursor = Cursor::new(Reader(data));
    if kind == 1 {
        return brush(&mut cursor, drawing).map(Object::Brush);
    }
    cursor.version()?;
    Ok(match kind {
        2 => Object::Pen(Rc::new(pen(&mut cursor, drawing)?)),
        3 => {
            let path = path(&mut cursor)?;
            drawing.budget.points(path.iter().map(|segment| segment.points().len()).sum())?;
            Object::Path(Rc::new(path))
        }
        5 => match picture(&mut cursor)? {
            Some(image) => {
                drawing.budget.picture_bytes(image.data.len() * 4)?;
                Object::Picture(Rc::new(image))
            }
            None => {
                drawing.skip();
                Object::Unknown
            }
        },
        6 => Object::Font(Rc::new(font(&mut cursor)?)),
        7 => Object::Format(format(&mut cursor)?),
        8 => {
            cursor.take(20)?;
            cursor.finish()?;
            Object::Attributes
        }
        _ => {
            drawing.skip();
            Object::Unknown
        }
    })
}

/// An object of which more parts follow.
struct Started {
    place: u32,
    kind: u32,
    size: usize,
    data: Vec<u8>,
}

/// The 64 places for objects.
#[derive(Default)]
pub struct Table {
    objects: HashMap<u32, Object>,
    started: Option<Started>,
}

impl Table {
    pub fn is_waiting(&self) -> bool {
        self.started.is_some()
    }

    pub fn get(&self, place: u32) -> Result<&Object> {
        self.objects.get(&place).ok_or(Error::Malformed("an object is missing"))
    }

    /// Reads a record with an object or a part of one.
    pub fn define(&mut self, flags: u32, cursor: &mut Cursor, drawing: &mut Drawing) -> Result<()> {
        let (place, kind, has_more) = (flags & 255, flags >> 8 & 127, flags & 0x8000 != 0);
        if place >= 64 || kind == 0 {
            return malformed("the place of an object is wrong");
        }
        let all = if has_more { Some(cursor.u32()? as usize) } else { None };
        if all.is_some_and(|all| all == 0 || all > MAX_FILE_BYTES) {
            return Err(Error::Limit("an object is too large"));
        }
        let mut data = cursor.rest();
        drawing.budget.object_bytes(data.len())?;
        if let Some(started) = &self.started {
            if (place, kind) != (started.place, started.kind) || all.is_some_and(|all| all != started.size) {
                return malformed("the parts of an object do not fit");
            }
        } else {
            self.objects.insert(place, Object::Unknown);
            self.started = all.map(|size| Started { place, kind, size, data: Vec::new() });
        }
        let whole;
        if let Some(mut started) = self.started.take() {
            let left = started.size - started.data.len();
            if data.len() > left {
                if has_more || data.len() - left > 3 {
                    return malformed("an object is too long");
                }
                data = &data[..left];
            }
            started.data.extend_from_slice(data);
            if has_more {
                self.started = Some(started);
                return Ok(());
            }
            if started.data.len() != started.size {
                return malformed("an object is cut off");
            }
            whole = started.data;
            data = &whole;
        }
        let object = object(kind, data, drawing)?;
        self.objects.insert(place, object);
        Ok(())
    }
}

/// The scale of a pen's width, which may not be too large.
pub fn wide(width: f64, scale: f64) -> Result<f64> {
    finite(width * scale).map(|width| width.max(1.0))
}

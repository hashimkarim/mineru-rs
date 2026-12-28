//! The newer kind of records (EMF+), which are inside of comments of EMF files.

mod objects;
mod play;

pub use play::Player;

use crate::limits::MAX_POINTS_PER_RECORD;
use crate::read::Reader;
use crate::shape::{Color, Matrix, Point, Rect};
use crate::{Error, Result, malformed};

/// The numbers of the records.
pub mod kind {
    pub const HEADER: u16 = 0x4001;
    pub const END_OF_FILE: u16 = 0x4002;
    pub const COMMENT: u16 = 0x4003;
    pub const GET_DC: u16 = 0x4004;
    pub const OBJECT: u16 = 0x4008;
    pub const CLEAR: u16 = 0x4009;
    pub const FILL_RECTS: u16 = 0x400a;
    pub const DRAW_RECTS: u16 = 0x400b;
    pub const FILL_POLYGON: u16 = 0x400c;
    pub const FILL_ELLIPSE: u16 = 0x400e;
    pub const DRAW_ELLIPSE: u16 = 0x400f;
    pub const FILL_PIE: u16 = 0x4010;
    pub const DRAW_PIE: u16 = 0x4011;
    pub const DRAW_ARC: u16 = 0x4012;
    pub const FILL_REGION: u16 = 0x4013;
    pub const FILL_PATH: u16 = 0x4014;
    pub const DRAW_PATH: u16 = 0x4015;
    pub const FILL_CLOSED_CURVE: u16 = 0x4016;
    pub const DRAW_CLOSED_CURVE: u16 = 0x4017;
    pub const DRAW_CURVE: u16 = 0x4018;
    pub const DRAW_BEZIERS: u16 = 0x4019;
    pub const DRAW_IMAGE: u16 = 0x401a;
    pub const DRAW_IMAGE_POINTS: u16 = 0x401b;
    pub const DRAW_STRING: u16 = 0x401c;
    pub const SET_RENDERING_ORIGIN: u16 = 0x401d;
    pub const SET_ANTI_ALIAS_MODE: u16 = 0x401e;
    pub const SET_COMPOSITING_QUALITY: u16 = 0x4024;
    pub const SAVE: u16 = 0x4025;
    pub const RESTORE: u16 = 0x4026;
    pub const BEGIN_CONTAINER: u16 = 0x4027;
    pub const BEGIN_CONTAINER_NO_PARAMS: u16 = 0x4028;
    pub const END_CONTAINER: u16 = 0x4029;
    pub const SET_WORLD_TRANSFORM: u16 = 0x402a;
    pub const RESET_WORLD_TRANSFORM: u16 = 0x402b;
    pub const MULTIPLY_WORLD_TRANSFORM: u16 = 0x402c;
    pub const TRANSLATE_WORLD_TRANSFORM: u16 = 0x402d;
    pub const SCALE_WORLD_TRANSFORM: u16 = 0x402e;
    pub const ROTATE_WORLD_TRANSFORM: u16 = 0x402f;
    pub const SET_PAGE_TRANSFORM: u16 = 0x4030;
    pub const RESET_CLIP: u16 = 0x4031;
    pub const SET_CLIP_RECT: u16 = 0x4032;
    pub const SET_CLIP_PATH: u16 = 0x4033;
    pub const SET_CLIP_REGION: u16 = 0x4034;
    pub const OFFSET_CLIP: u16 = 0x4035;
    pub const DRAW_DRIVER_STRING: u16 = 0x4036;
    pub const STROKE_FILL_PATH: u16 = 0x4037;
    pub const SERIALIZABLE_OBJECT: u16 = 0x4038;
}

/// Refuses what is no number or a place too far away.
fn finite(v: f64) -> Result<f64> {
    if v.abs() <= 1e12 { Ok(v) } else { malformed("a place is too far away") }
}

fn finite_point([x, y]: Point) -> Result<Point> {
    Ok([finite(x)?, finite(y)?])
}

fn argb(v: u32) -> Color {
    let [blue, green, red, alpha] = v.to_le_bytes();
    Color { red, green, blue, alpha }
}

/// Reads the parts of a record one after the other.
#[derive(Clone)]
pub struct Cursor<'a> {
    data: Reader<'a>,
    at: usize,
}

impl<'a> Cursor<'a> {
    pub fn new(data: Reader<'a>) -> Self {
        Self { data, at: 0 }
    }

    fn take(&mut self, size: usize) -> Result<&'a [u8]> {
        let bytes = self.data.bytes(self.at, size)?;
        self.at += size;
        Ok(bytes)
    }

    /// All that is left.
    fn rest(&mut self) -> &'a [u8] {
        let bytes = &self.data.0[self.at..];
        self.at = self.data.len();
        bytes
    }

    fn u8(&mut self) -> Result<u8> {
        self.take(1).map(|bytes| bytes[0])
    }

    pub fn u32(&mut self) -> Result<u32> {
        let v = self.data.u32(self.at)?;
        self.at += 4;
        Ok(v)
    }

    fn i32(&mut self) -> Result<i32> {
        self.u32().map(u32::cast_signed)
    }

    fn f32(&mut self) -> Result<f64> {
        let v = finite(self.data.f32(self.at)?)?;
        self.at += 4;
        Ok(v)
    }

    fn count(&mut self) -> Result<usize> {
        let count = self.u32()? as usize;
        if count > MAX_POINTS_PER_RECORD { Err(Error::Limit("too many parts")) } else { Ok(count) }
    }

    /// A step to the next point, in one or two bytes.
    fn step(&mut self) -> Result<f64> {
        let first = i32::from(self.u8()?);
        let v = if first & 128 != 0 {
            let v = (first & 127) << 8 | i32::from(self.u8()?);
            if v & 0x4000 != 0 { v - 0x8000 } else { v }
        } else if first & 64 != 0 {
            first - 128
        } else {
            first
        };
        Ok(v.into())
    }

    fn point(&mut self, is_short: bool) -> Result<Point> {
        if is_short {
            let point = [self.data.i16(self.at)?.into(), self.data.i16(self.at + 2)?.into()];
            self.at += 4;
            return Ok(point);
        }
        Ok([self.f32()?, self.f32()?])
    }

    /// Points as the flags of their record say.
    fn points(&mut self, count: usize, flags: u32) -> Result<Vec<Point>> {
        if count > MAX_POINTS_PER_RECORD {
            return Err(Error::Limit("a line has too many points"));
        }
        if flags & 0x800 == 0 {
            let is_short = flags & 0x4000 != 0;
            self.data.part(self.at, count * if is_short { 4 } else { 8 })?;
            return (0..count).map(|_| self.point(is_short)).collect();
        }
        let mut out = Vec::new();
        let mut last = [0.0; 2];
        for _ in 0..count {
            last = [finite(last[0] + self.step()?)?, finite(last[1] + self.step()?)?];
            out.push(last);
        }
        Ok(out)
    }

    fn rect(&mut self, is_short: bool) -> Result<Rect> {
        let ([x, y], [w, h]) = (self.point(is_short)?, self.point(is_short)?);
        Ok(Rect { left: x, top: y, right: finite(x + w)?, bottom: finite(y + h)? })
    }

    fn matrix(&mut self) -> Result<Matrix> {
        let mut out = [0.0; 6];
        for v in &mut out {
            *v = self.f32()?;
        }
        Ok(Matrix::new(out))
    }

    /// The sign with which headers and objects begin.
    pub fn version(&mut self) -> Result<()> {
        if self.u32()? >> 12 == 0xdbc01 { Ok(()) } else { malformed("the version is wrong") }
    }

    fn text(&mut self, count: usize) -> Result<String> {
        let units = self.take(count * 2)?.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit));
        char::decode_utf16(units).collect::<std::result::Result<_, _>>().or(malformed("a text is no UTF-16"))
    }

    /// Records are filled up to four bytes.
    fn finish(&self) -> Result<()> {
        if self.data.rest(self.at)? > 3 { malformed("a record is too long") } else { Ok(()) }
    }
}

/// One record of the newer kind.
pub struct Item<'a> {
    pub kind: u16,
    pub flags: u32,
    pub data: Reader<'a>,
}

/// The records inside of a comment, none if it is another one.
pub fn comment_records<'a>(record: Reader<'a>) -> Result<impl Iterator<Item = Result<Item<'a>>>> {
    let comment = record.part(12, record.size(8)?)?;
    let is_plus = comment.u32(0) == Ok(0x2b46_4d45);
    let mut at = if is_plus { 4 } else { comment.len() };
    let mut read = move || -> Result<Item<'a>> {
        let head = comment.part(at, 12)?;
        let (length, size) = (head.size(4)?, head.size(8)?);
        if length < 12 || length % 4 != 0 || size > length - 12 || length - 12 - size > 3 {
            return malformed("a record has a wrong length");
        }
        let entry = comment.part(at, length)?;
        at += length;
        Ok(Item { kind: head.u16(0)?, flags: head.u16(2)?.into(), data: entry.part(12, size)? })
    };
    let (mut left, mut is_broken) = (if is_plus { comment.len() - 4 } else { 0 }, false);
    Ok(std::iter::from_fn(move || {
        if left == 0 || is_broken {
            return None;
        }
        let item = read();
        match &item {
            Ok(item) => left -= (item.data.len().next_multiple_of(4) + 12).min(left),
            Err(_) => is_broken = true,
        }
        Some(item)
    }))
}

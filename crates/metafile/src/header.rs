//! What the beginning of a file says about it.

use crate::limits::{MAX_FILE_BYTES, MAX_OBJECTS, MAX_RECORDS};
use crate::plus::{Cursor, comment_records, kind};
use crate::read::{Reader, Records};
use crate::shape::{Point, Rect};
use crate::{DPI, Error, Result, malformed};

/// Whether an EMF file has records of its newer kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plus {
    None,
    /// All is there in the older kind too.
    Dual,
    Only,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Wmf,
    Emf(Plus),
}

pub struct Header {
    pub kind: Kind,
    /// Where the records are.
    pub start: usize,
    pub end: usize,
    pub bounds: Option<Rect>,
    /// How large it is in pixels.
    pub size: Option<(f64, f64)>,
    /// Pixels of the device in a millimetre.
    pub density: Point,
    /// How many objects a WMF file has at the same time.
    pub objects: usize,
}

const EMF: u32 = 0x464d_4520;
const PLACEABLE: u32 = 0x9ac6_cdd7;

pub fn is_metafile(data: &[u8]) -> bool {
    is_emf(data) || is_wmf(data)
}

fn is_emf(data: &[u8]) -> bool {
    let reader = Reader(data);
    reader.u32(0) == Ok(1) && reader.u32(40) == Ok(EMF)
}

fn is_wmf(data: &[u8]) -> bool {
    let reader = Reader(data);
    let at = if data.len() >= 22 && reader.u32(0) == Ok(PLACEABLE) { 22 } else { 0 };
    data.len() >= at + 18 && matches!(reader.u16(at), Ok(1 | 2)) && reader.u16(at + 2) == Ok(9)
}

fn rect(reader: &Reader, at: usize) -> Result<Rect> {
    Ok(Rect::new(reader.i32(at)?, reader.i32(at + 4)?, reader.i32(at + 8)?, reader.i32(at + 12)?))
}

/// At least one whole pixel each.
fn pixels(w: f64, h: f64) -> (f64, f64) {
    (pyext::round0(w.abs()).max(1.0), pyext::round0(h.abs()).max(1.0))
}

pub fn header(data: &[u8], size: Option<(usize, usize)>) -> Result<Header> {
    if data.len() > MAX_FILE_BYTES {
        return Err(Error::Limit("the file is too large"));
    }
    let size = size.map(|(w, h)| (w as f64, h as f64));
    if is_emf(data) {
        emf(data, size)
    } else if is_wmf(data) {
        wmf(data, size)
    } else {
        malformed("the file is neither WMF nor EMF")
    }
}

/// Reads all records of the newer kind once, as nothing may be wrong with them.
fn plus(data: &[u8], end: usize) -> Result<Plus> {
    let mut plus = Plus::None;
    let mut count = 0;
    let mut is_done = false;
    for record in Records::new(data, 0, end, true)? {
        let record = record?;
        if record.kind != 70 {
            continue;
        }
        for item in comment_records(record.data)? {
            let item = item?;
            count += 1;
            if count > MAX_RECORDS {
                return Err(Error::Limit("too many records"));
            }
            if is_done || plus == Plus::None && item.kind != kind::HEADER {
                return malformed("a record is not between the first and the last one");
            }
            match item.kind {
                kind::HEADER => {
                    if plus != Plus::None || item.data.len() != 16 {
                        return malformed("the first record is wrong");
                    }
                    let mut cursor = Cursor::new(item.data);
                    cursor.version()?;
                    cursor.u32()?;
                    let (x, y) = (cursor.u32()?, cursor.u32()?);
                    if x == 0 || y == 0 || x.max(y) > 100_000 {
                        return malformed("the resolution is wrong");
                    }
                    plus = if item.flags & 1 != 0 { Plus::Dual } else { Plus::Only };
                }
                kind::END_OF_FILE => {
                    if item.data.len() != 0 {
                        return malformed("the last record is not empty");
                    }
                    is_done = true;
                }
                _ => {}
            }
        }
    }
    if plus != Plus::None && !is_done {
        return malformed("the last record is missing");
    }
    Ok(plus)
}

fn emf(data: &[u8], size: Option<(f64, f64)>) -> Result<Header> {
    let reader = Reader(data);
    let head = reader.size(4)?;
    if data.len() < 88 || head < 88 || head % 4 != 0 || head > data.len() {
        return malformed("the header has a wrong length");
    }
    let end = reader.size(48)?;
    if end < head || end > data.len() {
        return malformed("the file has a wrong length");
    }
    if !(1..=MAX_RECORDS).contains(&reader.size(52)?) {
        return Err(Error::Limit("too many records"));
    }
    let bounds = rect(&reader, 8)?;
    let frame = rect(&reader, 24)?;
    let device = [reader.i32(72)?, reader.i32(76)?];
    let millimetres = [reader.i32(80)?, reader.i32(84)?];
    let density = if device.iter().chain(&millimetres).all(|v| *v > 0) {
        [0, 1].map(|i| f64::from(device[i]) / f64::from(millimetres[i]))
    } else {
        [DPI / 25.4; 2]
    };
    let has_area = |rect: &Rect| rect.width() != 0.0 && rect.height() != 0.0;
    let size = size
        .or_else(|| has_area(&frame).then(|| pixels(frame.width() * DPI / 2540.0, frame.height() * DPI / 2540.0)))
        .or_else(|| has_area(&bounds).then(|| pixels(bounds.width(), bounds.height())));
    let plus = plus(data, end)?;
    let bounds = if plus == Plus::Only && frame.width() > 0.0 && frame.height() > 0.0 {
        Rect {
            left: frame.left * density[0] / 100.0,
            top: frame.top * density[1] / 100.0,
            right: frame.right * density[0] / 100.0,
            bottom: frame.bottom * density[1] / 100.0,
        }
    } else {
        bounds
    };
    Ok(Header { kind: Kind::Emf(plus), start: 0, end, bounds: Some(bounds), size, density, objects: 0 })
}

fn wmf(data: &[u8], mut size: Option<(f64, f64)>) -> Result<Header> {
    let reader = Reader(data);
    let (mut start, mut bounds) = (0, None);
    if data.len() >= 22 && reader.u32(0)? == PLACEABLE {
        let sum = (0..20).step_by(2).try_fold(0, |sum, at| reader.u16(at).map(|v| sum ^ v))?;
        if sum != reader.u16(20)? {
            return malformed("the checksum is wrong");
        }
        let rect = Rect::new(reader.i16(6)?, reader.i16(8)?, reader.i16(10)?, reader.i16(12)?);
        let units = f64::from(reader.u16(14)?);
        if units == 0.0 {
            return malformed("an inch has no units");
        }
        size = size.or_else(|| Some(pixels(rect.width() * DPI / units, rect.height() * DPI / units)));
        (start, bounds) = (22, Some(rect));
    }
    let head = reader.part(start, 18)?;
    let length = head.size(6)? * 2;
    if length < 18 || length > data.len() - start {
        return malformed("the file has a wrong length");
    }
    let objects = usize::from(head.u16(10)?);
    if objects > MAX_OBJECTS {
        return Err(Error::Limit("too many objects"));
    }
    let density = [DPI / 25.4; 2];
    Ok(Header { kind: Kind::Wmf, start: start + 18, end: start + length, bounds, size, density, objects })
}

//! Pens, brushes and fonts as files describe them.

use codec::CodePage;

use crate::Result;
use crate::read::Reader;
use crate::shape::{Brush, Cap, Color, Fill, Font, Join, Pen};

#[derive(Clone)]
pub enum Object {
    Pen(Pen),
    Brush(Brush),
    Font(Font),
}

fn dashes(style: u32, width: f64) -> Vec<f64> {
    let unit = width.max(1.0);
    let parts: &[f64] = match style & 0xf {
        1 => &[6.0, 3.0],
        2 => &[1.0, 2.0],
        3 => &[6.0, 2.0, 1.0, 2.0],
        4 => &[6.0, 2.0, 1.0, 2.0, 1.0, 2.0],
        8 => &[1.0, 1.0],
        _ => &[],
    };
    parts.iter().map(|part| part * unit).collect()
}

pub fn pen(style: u32, width: f64, color: u32, is_extended: bool) -> Pen {
    let is_geometric = if is_extended { style & 0x10000 != 0 } else { width.abs() > 1.0 };
    let width = width.abs().max(1.0);
    let either = |first, second| (style & first != 0, style & second != 0);
    Pen {
        color: Color::from_gdi(color),
        width,
        is_cosmetic: !is_geometric,
        is_null: style & 0xf == 5,
        cap: match either(0x100, 0x200) {
            (true, _) => Cap::Square,
            (_, true) => Cap::Flat,
            _ => Cap::Round,
        },
        join: match either(0x1000, 0x2000) {
            (true, _) => Join::Bevel,
            (_, true) => Join::Miter,
            _ => Join::Round,
        },
        dashes: dashes(style, width),
    }
}

pub fn brush(style: u32, color: u32, hatch: u32) -> Brush {
    let fill = match style {
        1 => return Brush::NULL,
        2 => Fill::Hatch,
        3 | 5..=8 => Fill::Pattern,
        _ => Fill::Solid,
    };
    Brush { fill, color: Color::from_gdi(color), hatch }
}

fn name(text: &str) -> String {
    let name = pyext::strip(text.split('\0').next().unwrap_or_default());
    if name.is_empty() { "Arial".to_owned() } else { name.to_owned() }
}

pub fn emf_font(record: &Reader) -> Result<Font> {
    Ok(Font {
        name: name(&codec::utf16_lossy(record.bytes(40, 64)?)),
        height: record.i32(12)?.into(),
        width: record.i32(16)?.into(),
        escapement: record.i32(20)?.into(),
        weight: record.i32(28)?,
        is_italic: record.u8(32)? != 0,
        is_underlined: record.u8(33)? != 0,
        is_struck: record.u8(34)? != 0,
        charset: record.u8(35)?.into(),
    })
}

pub fn wmf_font(record: &Reader) -> Result<Font> {
    let length = record.rest(18)?.min(32);
    Ok(Font {
        name: name(&CodePage::WESTERN.decode_lossy(record.bytes(18, length)?)),
        height: record.i16(0)?.into(),
        width: record.i16(2)?.into(),
        escapement: record.i16(4)?.into(),
        weight: record.i16(8)?.into(),
        is_italic: record.u8(10)? != 0,
        is_underlined: record.u8(11)? != 0,
        is_struck: record.u8(12)? != 0,
        charset: record.u8(13)?.into(),
    })
}

/// A text in the letters that go with a font.
pub fn decode(text: &[u8], charset: i32) -> String {
    let number = match charset {
        128 => return CodePage::SHIFT_JIS.decode_lossy(text),
        134 => return CodePage::GB18030.decode_lossy(text),
        136 => return CodePage::BIG5.decode_lossy(text),
        129 => 949,
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        255 => 437,
        _ => 1252,
    };
    CodePage::new(number).unwrap_or(CodePage::WESTERN).decode_lossy(text)
}

/// What Windows always has.
pub fn stock(number: u32) -> Option<Object> {
    let brush = |v| Object::Brush(Brush::solid(Color::solid(v, v, v)));
    let pen = |color| Object::Pen(Pen { color, ..Pen::default() });
    let font = |name: &str| Object::Font(Font { name: name.to_owned(), ..Font::default() });
    Some(match number {
        0 | 18 => brush(255),
        1 => brush(192),
        2 => brush(128),
        3 => brush(64),
        4 => brush(0),
        5 | 6 => Object::Brush(Brush::NULL),
        7 => pen(Color::WHITE),
        8 | 19 => pen(Color::BLACK),
        9 => Object::Pen(Pen { is_null: true, ..Pen::default() }),
        10 | 11 | 16 => font("Courier New"),
        12..=17 => font("Arial"),
        _ => return None,
    })
}

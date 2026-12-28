//! Pictures inside of drawings.

use std::rc::Rc;

use super::Player;
use crate::draw::{Command, Picture, Pixels};
use crate::limits::MAX_PICTURE_BYTES;
use crate::read::Reader;
use crate::shape::{Point, Rect};
use crate::{Error, Result, malformed};

/// Pixels replace those below them.
const COPY: u32 = 0x00cc_0020;
/// How pixels can be mixed: others are only laid over.
const KNOWN: [u32; 7] = [COPY, 0x0088_00c6, 0x00ee_0086, 0x0066_0046, 0x0055_0009, 0x0000_0042, 0x00ff_0062];

pub enum Kind {
    BitBlt,
    StretchBlt,
    ToDevice,
    StretchDib,
    AlphaBlend,
}

pub fn emf(player: &mut Player, kind: &Kind, record: &Reader) -> Result<()> {
    let number = |at| record.i32(at).map(i64::from);
    let rect = |x: usize, y: usize, w: usize, h: usize| -> Result<Rect> {
        let (x, y, w, h) = (number(x)?, number(y)?, number(w)?, number(h)?);
        Ok(Rect { left: x as f64, top: y as f64, right: (x + w) as f64, bottom: (y + h) as f64 })
    };
    let is_blt = matches!(kind, Kind::BitBlt | Kind::StretchBlt | Kind::AlphaBlend);
    let has_own_size = matches!(kind, Kind::AlphaBlend) || matches!(kind, Kind::StretchBlt) && record.len() >= 108;
    let to = match kind {
        Kind::ToDevice => rect(24, 28, 40, 44)?,
        Kind::StretchDib => rect(24, 28, 72, 76)?,
        _ => rect(24, 28, 32, 36)?,
    };
    let from = if !is_blt {
        rect(32, 36, 40, 44)?
    } else if has_own_size {
        rect(44, 48, 100, 104)?
    } else {
        rect(44, 48, 32, 36)?
    };
    let parts = if is_blt { 84 } else { 48 };
    let [header_at, header_size, bits_at, bits_size] = [0, 4, 8, 12].map(|at| record.size(parts + at));
    let (header_size, bits_size) = (header_size?, bits_size?);
    let rop = match kind {
        Kind::BitBlt | Kind::StretchBlt => record.u32(40)?,
        Kind::StretchDib => record.u32(68)?,
        _ => COPY,
    };
    let (alpha, has_alpha) = match kind {
        Kind::AlphaBlend => (record.u8(42)?, record.u8(43)? & 1 != 0),
        _ => (255, false),
    };
    if header_size == 0 || bits_size == 0 {
        player.drawing.skip();
        return Ok(());
    }
    if !KNOWN.contains(&rop) {
        player.drawing.skip();
    }
    if header_size + bits_size > MAX_PICTURE_BYTES {
        return Err(Error::Limit("a picture is too large"));
    }
    let header = record.bytes(header_at?, header_size)?.to_vec();
    let bits = record.bytes(bits_at?, bits_size)?.to_vec();
    let corners = player.map_rect(to)?;
    add(player, Pixels::Dib { header, bits, has_alpha }, corners, from, rop, alpha)
}

fn add(player: &mut Player, pixels: Pixels, corners: [Point; 4], from: Rect, rop: u32, alpha: u8) -> Result<()> {
    let (stretch_mode, clips) = (player.state.stretch_mode, Rc::clone(&player.state.clips));
    player.drawing.add(Command::Picture(Picture {
        pixels,
        corners,
        source: Some(from),
        rop,
        stretch_mode,
        alpha,
        clips,
    }))
}

/// Where the pixels begin after a header with its colours.
fn bits_at(dib: &Reader) -> Result<usize> {
    let size = dib.size(0)?;
    let colors = |depth: u16| if depth <= 8 { 1 << depth } else { 0 };
    if size == 12 {
        return Ok(size + colors(dib.u16(10)?) * 3);
    }
    if size < 40 {
        return Ok(size);
    }
    let masks = match dib.u32(16)? {
        3 if size == 40 => 12,
        6 if size == 40 => 16,
        _ => 0,
    };
    let used = dib.size(32)?;
    Ok(size + masks + if used != 0 { used } else { colors(dib.u16(14)?) } * 4)
}

pub fn wmf(player: &mut Player, record: &Reader) -> Result<()> {
    let number = |at| record.i16(at).map(i32::from);
    let rect = |at| -> Result<Rect> {
        let (h, w, y, x) = (number(at)?, number(at + 2)?, number(at + 4)?, number(at + 6)?);
        Ok(Rect::new(x, y, x + w, y + h))
    };
    let (from, to) = (rect(6)?, rect(14)?);
    let dib = record.part(22, record.rest(22)?)?;
    if dib.len() < 12 || !(12..=dib.len()).contains(&dib.size(0)?) {
        return malformed("a picture has no header");
    }
    let at = bits_at(&dib)?;
    let header = dib.bytes(0, at)?.to_vec();
    let corners = player.map_rect(to)?;
    let pixels = Pixels::Dib { header, bits: dib.0[at..].to_vec(), has_alpha: false };
    add(player, pixels, corners, from, record.u32(0)?, 255)
}

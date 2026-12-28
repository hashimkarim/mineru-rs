use imgops::Gray;
use weezl::{BitOrder, LzwStatus, decode::Decoder};

use crate::bytes::Reader;
use crate::{Error, Picture, Pixels, Result, broken};

/// A colour table that is more than the numbers of its colours as grays.
fn table(bytes: &[u8]) -> Option<Vec<[u8; 3]>> {
    let colors: Vec<[u8; 3]> = bytes.as_chunks().0.to_vec();
    let is_needed = colors.iter().enumerate().any(|(i, c)| *c != [i as u8; 3]);
    is_needed.then_some(colors)
}

struct Frame {
    x: usize,
    y: usize,
    w: usize,
    h: usize,
    is_interlaced: bool,
    /// `None` without a table of its own.
    table: Option<Option<Vec<[u8; 3]>>>,
    transparent: Option<u8>,
    /// All remarks before it, one in each line.
    comment: Vec<u8>,
    bits: u8,
    data: Vec<u8>,
}

/// The parts of a picture's data, joined. One that the file does not hold in
/// full is of no use to the decoder.
fn whole_blocks(reader: &mut Reader) -> Vec<u8> {
    let mut out = Vec::new();
    while let Ok(len) = reader.u8()
        && len > 0
    {
        let Ok(block) = reader.take(usize::from(len)) else {
            reader.at = reader.data.len();
            break;
        };
        out.extend(block);
    }
    out
}

/// The data blocks up to an empty one, joined. The file may end before it.
fn blocks(reader: &mut Reader) -> Vec<u8> {
    let mut out = Vec::new();
    while let Ok(len) = reader.u8()
        && len > 0
    {
        let end = (reader.at + usize::from(len)).min(reader.data.len());
        out.extend(&reader.data[reader.at..end]);
        reader.at = end;
    }
    out
}

fn next_frame(reader: &mut Reader) -> Option<Frame> {
    let mut transparent = None;
    let mut comment = Vec::new();
    loop {
        match reader.u8().ok()? {
            b';' => return None,
            b'!' => {
                let label = reader.u8().ok()?;
                let start = reader.at;
                let text = blocks(reader);
                if label == 254 && !text.is_empty() {
                    if !comment.is_empty() {
                        comment.push(b'\n');
                    }
                    comment.extend(text);
                }
                if label == 249
                    && let Some(&[_, flags, _, _, color]) = reader.data.get(start..start + 5)
                    && flags & 1 != 0
                {
                    transparent = Some(color);
                }
            }
            b',' => {
                let mut side = || reader.u16().ok().map(usize::from);
                let (x, y, w, h) = (side()?, side()?, side()?, side()?);
                let flags = reader.u8().ok()?;
                let table = if flags & 128 != 0 { Some(table(reader.take(6 << (flags & 7)).ok()?)) } else { None };
                let bits = reader.u8().ok()?;
                let data = whole_blocks(reader);
                return Some(Frame {
                    x,
                    y,
                    w,
                    h,
                    is_interlaced: flags & 64 != 0,
                    table,
                    transparent,
                    comment,
                    bits,
                    data,
                });
            }
            _ => {}
        }
    }
}

fn first_frame(data: &[u8]) -> Option<Frame> {
    let mut reader = Reader::little(data);
    reader.at = 10;
    let flags = reader.u8().ok()?;
    reader.take(2 + if flags & 128 != 0 { 6 << (flags & 7) } else { 0 }).ok()?;
    next_frame(&mut reader)
}

/// The transparent colour of the first frame.
pub fn transparent(data: &[u8]) -> Option<u8> {
    first_frame(data)?.transparent
}

pub fn comment(data: &[u8]) -> Option<Vec<u8>> {
    Some(first_frame(data)?.comment)
}

pub fn open(data: &[u8]) -> Result<Picture> {
    let mut reader = Reader::little(data);
    reader.at = 6;
    let (w, h) = (usize::from(reader.u16()?), usize::from(reader.u16()?));
    let flags = reader.u8()?;
    reader.take(2)?;
    let global = if flags & 128 != 0 { table(reader.take(6 << (flags & 7))?) } else { None };
    let frame = next_frame(&mut reader).ok_or(Error::Unknown)?;
    let mut frames = 1;
    while next_frame(&mut reader).is_some() {
        frames += 1;
    }
    let (w, h) = (w.max(frame.x + frame.w), h.max(frame.y + frame.h));
    if w == 0 || h == 0 {
        return Err(Error::Unknown);
    }
    crate::check_size(w, h)?;
    if frame.w == 0 || frame.h == 0 {
        return Err(Error::Unforeseen("tile cannot extend outside image".into()));
    }
    let indexes = decode(&frame)?;
    let mut image = Gray::new(w, h, frame.transparent.unwrap_or(0));
    for (i, row) in indexes.chunks(frame.w).enumerate() {
        let y = if frame.is_interlaced { interlaced(i, frame.h) } else { i };
        image.row_mut(frame.y + y)[frame.x..frame.x + frame.w].copy_from_slice(row);
    }
    let pixels = match frame.table.unwrap_or(global) {
        Some(table) => Pixels::Indexed(image, table),
        None => Pixels::Gray(image),
    };
    Ok(Picture { pixels, frames })
}

/// The place of the `i`th stored row of an interlaced picture.
fn interlaced(i: usize, h: usize) -> usize {
    let mut i = i;
    for (first, step) in [(0, 8), (4, 8), (2, 4), (1, 2)] {
        let count = h.saturating_sub(first).div_ceil(step);
        if i < count {
            return first + i * step;
        }
        i -= count;
    }
    h - 1
}

fn decode(frame: &Frame) -> Result<Vec<u8>> {
    if !(1..=8).contains(&frame.bits) {
        return if frame.bits > 12 {
            broken("decoder error -8")
        } else {
            broken("broken data stream when reading image file")
        };
    }
    let mut out = vec![0; frame.w * frame.h];
    let mut decoder = Decoder::new(BitOrder::Lsb, frame.bits);
    let (mut read, mut written) = (0, 0);
    while written < out.len() {
        let step = decoder.decode_bytes(&frame.data[read..], &mut out[written..]);
        read += step.consumed_in;
        written += step.consumed_out;
        match step.status {
            Ok(LzwStatus::Ok) if step.consumed_in + step.consumed_out > 0 => {}
            Ok(_) if written < out.len() => return broken("image file is truncated"),
            Ok(_) => {}
            Err(_) => return broken("broken data stream when reading image file"),
        }
    }
    Ok(out)
}

use imgops::Image;

use crate::bytes::{Reader, unpack};
use crate::{Error, Picture, Pixels, Result, broken};

/// Photoshop files: the flat picture all of them carry.
pub fn open(data: &[u8]) -> Result<Picture> {
    let mut reader = Reader::big(data);
    reader.at = 4;
    if reader.u16()? != 1 {
        return Err(Error::Unknown);
    }
    reader.take(6)?;
    let stored = usize::from(reader.u16()?);
    let (h, w) = (reader.u32()? as usize, reader.u32()? as usize);
    let (bits, mode) = (reader.u16()?, reader.u16()?);
    let mut channels = match (mode, bits) {
        (0, 1) | (0..=2 | 7 | 8, 8) => 1,
        (3 | 9, 8) => 3,
        (4, 8) => 4,
        _ => return Err(Error::Unknown),
    };
    if channels > stored {
        return broken("not enough channels");
    }
    if mode == 3 && stored == 4 {
        channels = 4;
    }
    if w == 0 || h == 0 {
        return Err(Error::Unknown);
    }
    crate::check_size(w, h)?;
    let len = reader.u32()? as usize;
    let table = reader.take(len)?;
    let len = reader.u32()? as usize;
    reader.take(len)?;
    let layers = {
        let len = reader.u32()? as usize;
        let start = reader.at;
        // The number is negative if the first alpha channel is the picture's.
        let count = if len >= 6 {
            let mut inner = Reader { at: start, ..reader.clone() };
            if inner.u32()? > 0 { (inner.u16()? as i16).unsigned_abs() } else { 0 }
        } else {
            0
        };
        reader.take(len)?;
        usize::from(count)
    };
    let compression = reader.u16()?;
    let stride = if bits == 1 { w.div_ceil(8) } else { w };
    let size = stride * h;
    let planes: Vec<Vec<u8>> = match compression {
        0 => {
            let rest = &data[reader.at..];
            if rest.len() < size * channels {
                return broken("image file is truncated");
            }
            rest[..size * channels].chunks(size).map(<[u8]>::to_vec).collect()
        }
        1 => {
            let mut lengths = Vec::new();
            for _ in 0..stored * h {
                lengths.push(usize::from(reader.u16()?));
            }
            let mut planes = Vec::new();
            for rows in lengths.chunks(h).take(channels) {
                let mut plane = Vec::with_capacity(size);
                for &len in rows {
                    let rest = &data[reader.at.min(data.len())..];
                    plane.extend(pack_bits(&rest[..len.min(rest.len())], stride));
                    reader.at += len;
                }
                planes.push(plane);
            }
            planes
        }
        _ => return broken("cannot load this image"),
    };
    fn join<const N: usize>(planes: &[Vec<u8>], w: usize, h: usize) -> Image<[u8; N]> {
        Image::from_vec(w, h, (0..w * h).map(|i| std::array::from_fn(|c| planes[c][i])).collect())
    }
    let one = || Image::from_vec(w, h, planes[0].clone());
    let pixels = match mode {
        0 if bits == 1 => {
            // Bitmaps are stored as ink.
            let bits = planes[0].chunks(stride).flat_map(|row| unpack(row, 1, w));
            Pixels::Bits(Image::from_vec(w, h, bits.map(|v| v * 255).collect()))
        }
        2 if table.len() == 768 => {
            Pixels::Indexed(one(), (0..256).map(|i| [table[i], table[256 + i], table[512 + i]]).collect())
        }
        2 => Pixels::Indexed(one(), (0..=255).map(|v| [v; 3]).collect()),
        3 if channels == 4 => Pixels::Rgba(join(&planes, w, h)),
        3 => Pixels::Rgb(join(&planes, w, h)),
        4 => Pixels::Cmyk(crate::map(&join::<4>(&planes, w, h), |p| p.map(|v| 255 - v))),
        9 => Pixels::Lab(join(&planes, w, h)),
        _ => Pixels::Gray(one()),
    };
    Ok(Picture { pixels, frames: layers })
}

/// One PackBits row of `len` bytes; what is missing is 0.
pub fn pack_bits(data: &[u8], len: usize) -> Vec<u8> {
    let mut out = Vec::with_capacity(len);
    let mut at = 0;
    while out.len() < len {
        let Some(&code) = data.get(at) else { break };
        at += 1;
        match code {
            128 => {}
            0..=127 => {
                let end = (at + usize::from(code) + 1).min(data.len());
                out.extend(&data[at..end]);
                at = end;
            }
            _ => {
                let Some(&value) = data.get(at) else { break };
                at += 1;
                out.extend(std::iter::repeat_n(value, 257 - usize::from(code)));
            }
        }
    }
    out.resize(len, 0);
    out
}

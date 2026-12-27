use crate::bmp::Bitmap;
use crate::bytes::{Reader, unpack};
use crate::{Error, Picture, Pixels, Result, map};

struct Entry {
    size: (usize, usize),
    bits: u32,
    /// The depth used to choose between entries of one size.
    depth: u32,
    len: usize,
    offset: usize,
}

/// The largest picture of an icon file.
pub fn open(data: &[u8]) -> Result<Picture> {
    let mut reader = Reader::little(data);
    reader.at = 4;
    let count = reader.u16()?;
    let mut entries = Vec::new();
    for _ in 0..count {
        let side = |v: u8| if v == 0 { 256 } else { usize::from(v) };
        let size = (side(reader.u8()?), side(reader.u8()?));
        let colors = u32::from(reader.u8()?);
        reader.take(3)?;
        let bits = u32::from(reader.u16()?);
        let by_colors = if colors == 0 { 0 } else { colors.next_power_of_two().trailing_zeros() };
        let depth = [bits, by_colors, 256].into_iter().find(|d| *d != 0).unwrap_or(256);
        entries.push(Entry { size, bits, depth, len: reader.u32()? as usize, offset: reader.u32()? as usize });
    }
    entries.sort_by_key(|e| e.depth);
    entries.sort_by_key(|e| std::cmp::Reverse(e.size.0 * e.size.1));
    let entry = entries.first().ok_or(Error::Unknown)?;
    let rest = data.get(entry.offset..).ok_or(Error::Unknown)?;
    let pixels =
        if rest.starts_with(b"\x89PNG\r\n\x1a\n") { crate::png::open(rest)?.pixels } else { bitmap(data, entry)? };
    Ok(Picture { pixels, frames: 1 })
}

/// A bitmap with its mask below it.
fn bitmap(data: &[u8], entry: &Entry) -> Result<Pixels> {
    let mut reader = Reader::little(data);
    reader.at = entry.offset;
    let mut bitmap = Bitmap::read(&mut reader, 0, true)?;
    bitmap.h /= 2;
    let (w, h) = (bitmap.w, bitmap.h);
    let rgb = bitmap.pixels(data)?.to_rgb();
    let mut image = map(&rgb, |[r, g, b]| [r, g, b, 255]);
    if entry.bits == 32 {
        let bytes = data.get(bitmap.offset..).filter(|b| b.len() >= w * h * 4).ok_or(Error::Unknown)?;
        for y in 0..h {
            let row = &bytes[(h - 1 - y) * w * 4..];
            for (x, pixel) in image.row_mut(y).iter_mut().enumerate() {
                pixel[3] = row[x * 4 + 3];
            }
        }
    } else {
        let stride = w.div_ceil(32) * 4;
        let start = (entry.offset + entry.len).checked_sub(stride * h).ok_or(Error::Unknown)?;
        let bytes = data.get(start..start + stride * h).ok_or(Error::Unknown)?;
        for y in 0..h {
            let row = unpack(&bytes[(h - 1 - y) * stride..], 1, w);
            for (pixel, bit) in image.row_mut(y).iter_mut().zip(row) {
                pixel[3] = if bit == 0 { 255 } else { 0 };
            }
        }
    }
    Ok(Pixels::Rgba(image))
}

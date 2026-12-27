//! Pictures that were taken with the camera on its side.

use imgops::Image;

use crate::Pixels;
use crate::bytes::Reader;

/// The orientation that Exif data in a file give, if Pillow finds them.
pub fn exif_orientation(data: &[u8]) -> Option<u8> {
    if data.get(4..8) == Some(b"ftyp") {
        return crate::avif::orientation(data);
    }
    let exif = exif(data)?;
    let tiff = exif.strip_prefix(b"Exif\0\0").unwrap_or(exif);
    let mut reader = Reader { data: tiff, at: 4, is_big: tiff.starts_with(b"MM") };
    reader.at = reader.u32().ok()? as usize;
    for _ in 0..reader.u16().ok()? {
        let (tag, kind, _count) = (reader.u16().ok()?, reader.u16().ok()?, reader.u32().ok()?);
        let start = reader.at;
        if tag == 0x112 {
            let value = if kind == 3 { u32::from(reader.u16().ok()?) } else { reader.u32().ok()? };
            return u8::try_from(value).ok();
        }
        reader.at = start + 4;
    }
    None
}

/// The Exif data of a file.
pub fn exif(data: &[u8]) -> Option<&[u8]> {
    if data.starts_with(b"\xff\xd8") { from_jpeg(data) } else { from_chunks(data) }
}

fn from_jpeg(data: &[u8]) -> Option<&[u8]> {
    let mut reader = Reader::big(data);
    reader.at = 2;
    loop {
        while reader.u8().ok()? != 0xff {}
        let mut code = reader.u8().ok()?;
        while code == 0xff {
            code = reader.u8().ok()?;
        }
        if matches!(code, 0 | 0xd0..=0xd9) {
            continue;
        }
        if code == 0xda {
            return None;
        }
        let len = usize::from(reader.u16().ok()?).checked_sub(2)?;
        let body = reader.take(len).ok()?;
        if code == 0xe1 && body.starts_with(b"Exif\0") {
            return Some(body);
        }
    }
}

/// From PNG and WebP files.
fn from_chunks(data: &[u8]) -> Option<&[u8]> {
    let is_png = data.starts_with(b"\x89PNG");
    if !is_png && !(data.starts_with(b"RIFF") && data.get(8..12) == Some(b"WEBP")) {
        return None;
    }
    let mut reader = if is_png { Reader::big(data) } else { Reader::little(data) };
    reader.at = if is_png { 8 } else { 12 };
    loop {
        let mut len = if is_png { reader.u32().ok()? as usize } else { 0 };
        let name = reader.take(4).ok()?;
        if !is_png {
            len = reader.u32().ok()? as usize;
        }
        let body = reader.take(len).ok()?;
        if name == b"eXIf" || name == b"EXIF" {
            return Some(body);
        }
        reader.at += if is_png { 4 } else { len % 2 };
    }
}

fn turned<T: Copy>(image: &Image<T>, turn: u8) -> Image<T> {
    let (w, h) = (image.w, image.h);
    let (new_w, new_h) = if turn >= 5 { (h, w) } else { (w, h) };
    let mut data = Vec::with_capacity(image.data.len());
    for y in 0..new_h {
        for x in 0..new_w {
            let (from_x, from_y) = match turn {
                2 => (w - 1 - x, y),
                3 => (w - 1 - x, h - 1 - y),
                4 => (x, h - 1 - y),
                5 => (y, x),
                6 => (y, h - 1 - x),
                7 => (w - 1 - y, h - 1 - x),
                8 => (w - 1 - y, x),
                _ => (x, y),
            };
            data.push(image.data[from_y * w + from_x]);
        }
    }
    Image { w: new_w, h: new_h, data }
}

impl Pixels {
    /// The picture as it should be seen if it has this orientation of Exif.
    pub fn turned(&self, turn: u8) -> Pixels {
        match self {
            Pixels::Bits(i) => Pixels::Bits(turned(i, turn)),
            Pixels::Gray(i) => Pixels::Gray(turned(i, turn)),
            Pixels::GrayAlpha(i) => Pixels::GrayAlpha(turned(i, turn)),
            Pixels::Indexed(i, table) => Pixels::Indexed(turned(i, turn), table.clone()),
            Pixels::Rgb(i) => Pixels::Rgb(turned(i, turn)),
            Pixels::Rgba(i) => Pixels::Rgba(turned(i, turn)),
            Pixels::Cmyk(i) => Pixels::Cmyk(turned(i, turn)),
            Pixels::YCbCr(i) => Pixels::YCbCr(turned(i, turn)),
            Pixels::Lab(i) => Pixels::Lab(turned(i, turn)),
            Pixels::Gray16(i) => Pixels::Gray16(turned(i, turn)),
            Pixels::Int(i) => Pixels::Int(turned(i, turn)),
            Pixels::Float(i) => Pixels::Float(turned(i, turn)),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn turns_like_pillow() {
        // 0 1 2
        // 3 4 5
        let image = Image { w: 3, h: 2, data: vec![0u8, 1, 2, 3, 4, 5] };
        assert_eq!(turned(&image, 8).data, [2, 5, 1, 4, 0, 3]);
        assert_eq!(turned(&image, 6).data, [3, 0, 4, 1, 5, 2]);
        assert_eq!(turned(&image, 5).data, [0, 3, 1, 4, 2, 5]);
        assert_eq!(turned(&image, 7).data, [5, 2, 4, 1, 3, 0]);
    }
}

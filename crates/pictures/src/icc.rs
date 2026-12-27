//! Colour profiles in image files.

use std::io::Read;

use crate::bytes::Reader;

/// What a file says about its colours.
#[derive(Clone, Debug, PartialEq)]
pub enum Profile {
    None,
    /// There is one, but it cannot be read.
    Damaged,
    Icc(Vec<u8>),
}

/// The profile of a PNG, JPEG, TIFF or WebP file. Pillow knows none for the
/// other formats that are used here.
pub fn profile(data: &[u8]) -> Profile {
    let found = if data.starts_with(b"\xff\xd8") {
        of_jpeg(data)
    } else if data.starts_with(b"\x89PNG") {
        of_png(data)
    } else if data.starts_with(b"RIFF") {
        of_webp(data)
    } else {
        crate::tiff::profile(data).map(Profile::Icc)
    };
    found.unwrap_or(Profile::None)
}

/// It can be spread over several segments, which are numbered from 1.
fn of_jpeg(data: &[u8]) -> Option<Profile> {
    let mut reader = Reader::big(data);
    reader.at = 2;
    let mut parts = Vec::new();
    loop {
        while reader.u8().ok()? != 0xff {}
        let mut code = reader.u8().ok()?;
        while code == 0xff {
            code = reader.u8().ok()?;
        }
        if matches!(code, 0 | 0xd0..=0xd9) {
            continue;
        }
        let len = usize::from(reader.u16().ok()?).checked_sub(2)?;
        let body = reader.take(len).ok()?;
        if code == 0xda {
            break;
        }
        if code == 0xe2 && body.starts_with(b"ICC_PROFILE\0") {
            parts.push(body);
        }
    }
    parts.sort_unstable();
    let count = parts.first()?.get(13)?;
    if usize::from(*count) != parts.len() {
        return Some(Profile::Damaged);
    }
    Some(Profile::Icc(parts.iter().flat_map(|part| &part[14..]).copied().collect()))
}

fn of_png(data: &[u8]) -> Option<Profile> {
    let mut reader = Reader::big(data);
    reader.at = 8;
    loop {
        let len = reader.u32().ok()? as usize;
        let name = reader.take(4).ok()?;
        let body = reader.take(len).ok()?;
        if name == b"IDAT" {
            return None;
        }
        if name == b"iCCP" {
            let end = body.iter().position(|b| *b == 0)?;
            let mut out = Vec::new();
            let mut packed = flate2::read::ZlibDecoder::new(body.get(end + 2..)?).take(64 << 20);
            return Some(packed.read_to_end(&mut out).map_or(Profile::Damaged, |_| Profile::Icc(out)));
        }
        reader.at += 4;
    }
}

fn of_webp(data: &[u8]) -> Option<Profile> {
    let mut reader = Reader::little(data);
    reader.at = 12;
    loop {
        let name = reader.take(4).ok()?;
        let len = reader.u32().ok()? as usize;
        let body = reader.take(len).ok()?;
        if name == b"ICCP" {
            return Some(Profile::Icc(body.to_vec()));
        }
        reader.at += len % 2;
    }
}

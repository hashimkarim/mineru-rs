//! Remarks inside of pictures, which Pillow keeps when it saves them as JPEG.

use std::io::Read;

use crate::bytes::Reader;
use crate::gif;

/// The last one before the pixels.
fn of_jpeg(data: &[u8]) -> Option<Vec<u8>> {
    let mut reader = Reader::big(data);
    reader.at = 2;
    let mut out = None;
    loop {
        while reader.u8().ok()? != 0xff {}
        let mut code = 0xff;
        while code == 0xff {
            code = reader.u8().ok()?;
        }
        match code {
            0x00 | 0x01 | 0xd0..=0xd8 => {}
            0xda | 0xd9 => return out,
            _ => {
                let length = usize::from(reader.u16().ok()?).checked_sub(2)?;
                let content = reader.take(length).ok()?;
                if code == 0xfe {
                    out = Some(content.to_vec());
                }
            }
        }
    }
}

fn unpacked(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data).take(1 << 20).read_to_end(&mut out).ok()?;
    Some(out)
}

/// The text with the name `comment` in one of the chunks for texts.
fn of_chunk(kind: &[u8], content: &[u8]) -> Option<Vec<u8>> {
    let text = content.strip_prefix(b"comment\0")?;
    let western = |text: &[u8]| text.iter().map(|b| char::from(*b)).collect::<String>().into_bytes();
    match kind {
        b"tEXt" => Some(western(text)),
        b"zTXt" => Some(western(&unpacked(text.get(1..)?).unwrap_or_default())),
        b"iTXt" => {
            let [is_packed, method, rest @ ..] = text else {
                return None;
            };
            let text = rest.splitn(3, |b| *b == 0).nth(2)?;
            let text = match (is_packed, method) {
                (0, _) => text.to_vec(),
                (_, 0) => unpacked(text)?,
                _ => return None,
            };
            String::from_utf8(text).ok().map(String::into_bytes)
        }
        _ => None,
    }
}

fn of_png(data: &[u8]) -> Option<Vec<u8>> {
    let mut rest = data.get(8..)?;
    let mut out = None;
    while let Some((head, tail)) = rest.split_first_chunk::<8>() {
        let length = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let Some(content) = tail.get(..length) else {
            break;
        };
        out = of_chunk(&head[4..], content).or(out);
        rest = tail.get(length + 4..).unwrap_or_default();
    }
    out
}

/// The remark in a picture (`image.info["comment"]`).
pub fn comment(data: &[u8]) -> Option<Vec<u8>> {
    let found = match crate::format(data)? {
        "JPEG" | "MPO" => of_jpeg(data),
        "GIF" => gif::comment(data),
        "PNG" => of_png(data),
        _ => None,
    };
    found.filter(|text| !text.is_empty())
}

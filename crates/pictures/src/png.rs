use std::io::Cursor;

use imgops::Image;

use crate::{Error, Picture, Pixels, Result, broken};

use crate::bytes::unpack;

/// Where the first frame of an animation is, if it is not the whole picture:
/// left, top, width and height, and how many frames there are. The format does not allow this, but there are
/// programs that write it.
fn first_frame(data: &[u8]) -> Option<([usize; 4], usize)> {
    let number = |at: usize| Some(u32::from_be_bytes(data.get(at..at + 4)?.try_into().ok()?) as usize);
    let (w, h) = (number(16)?, number(20)?);
    let mut at = 8;
    let mut frames = 1;
    loop {
        let body = at + 8;
        let kind = data.get(at + 4..body)?;
        if kind == b"acTL" {
            frames = number(body)?;
        }
        match kind {
            b"fcTL" => {
                let [fw, fh, x, y] = [number(body + 4)?, number(body + 8)?, number(body + 12)?, number(body + 16)?];
                let is_inside = fw > 0 && fh > 0 && x + fw <= w && y + fh <= h;
                return (is_inside && [fw, fh] != [w, h]).then_some(([x, y, fw, fh], frames));
            }
            b"IDAT" | b"IEND" => return None,
            _ => at = body + number(at)? + 4,
        }
    }
}

/// The file with that frame as its only picture.
fn only_frame(data: &[u8], size: [usize; 2]) -> Vec<u8> {
    let mut out = data[..8].to_vec();
    let mut at = 8;
    while let Some(head) = data.get(at..at + 8) {
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let end = (at + 12).saturating_add(len).min(data.len());
        if ![&b"acTL"[..], b"fcTL", b"fdAT"].contains(&&head[4..]) {
            out.extend(&data[at..end]);
        }
        at = end;
    }
    let size = size.map(|side| (side as u32).to_be_bytes()).concat();
    out[16..24].copy_from_slice(&size);
    out
}

/// Puts a picture on an empty one, which is black or transparent.
fn placed(picture: Pixels, [x, y]: [usize; 2], (w, h): (usize, usize)) -> Pixels {
    fn place<P: Copy + Default>(image: Image<P>, [x, y]: [usize; 2], w: usize, h: usize) -> Image<P> {
        let mut out = vec![P::default(); w * h];
        for (row, line) in image.data.chunks_exact(image.w).enumerate() {
            out[(y + row) * w + x..][..image.w].copy_from_slice(line);
        }
        Image::from_vec(w, h, out)
    }
    match picture {
        Pixels::Bits(image) => Pixels::Bits(place(image, [x, y], w, h)),
        Pixels::Gray(image) => Pixels::Gray(place(image, [x, y], w, h)),
        Pixels::Gray16(image) => Pixels::Gray16(place(image, [x, y], w, h)),
        Pixels::GrayAlpha(image) => Pixels::GrayAlpha(place(image, [x, y], w, h)),
        Pixels::Indexed(image, table) => Pixels::Indexed(place(image, [x, y], w, h), table),
        Pixels::Rgb(image) => Pixels::Rgb(place(image, [x, y], w, h)),
        Pixels::Rgba(image) => Pixels::Rgba(place(image, [x, y], w, h)),
        other => other,
    }
}

pub fn open(data: &[u8]) -> Result<Picture> {
    let Some(([x, y, w, h], frames)) = first_frame(data) else { return read(data, false) };
    let side = |at: usize| u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    let size = (side(16), side(20));
    crate::check_size(size.0, size.1)?;
    let picture = read(&only_frame(data, [w, h]), true)?;
    Ok(Picture { pixels: placed(picture.pixels, [x, y], size), frames })
}

fn read(data: &[u8], is_changed: bool) -> Result<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.ignore_checksums(is_changed);
    // Pillow does not check the checksums of what it does not need either.
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    let mut reader = decoder.read_info().map_err(|e| match e {
        png::DecodingError::IoError(_) => Error::Broken("Truncated File Read".into()),
        _ => Error::Unknown,
    })?;
    let info = reader.info();
    let (w, h) = (info.width as usize, info.height as usize);
    crate::check_size(w, h)?;
    let (color, depth) = (info.color_type, info.bit_depth as u32);
    let table: Vec<[u8; 3]> = info.palette.as_deref().unwrap_or(&[]).as_chunks().0.to_vec();
    // The default image is a frame of its own if the first one comes later.
    let frames =
        info.animation_control.map_or(1, |a| a.num_frames as usize + usize::from(info.frame_control.is_none()));
    let Some(size) = reader.output_buffer_size() else { return broken("broken PNG file") };
    let mut bytes = vec![0; size];
    let frame = match reader.next_frame(&mut bytes) {
        Ok(frame) => frame,
        Err(png::DecodingError::IoError(_)) => return broken("image file is truncated"),
        Err(_) => return broken("broken data stream when reading image file"),
    };
    let rows = |bits: u32| bytes.chunks(frame.line_size).flat_map(move |row| unpack(row, bits, w)).collect::<Vec<u8>>();
    // Every second byte is the low half of a 16-bit sample.
    let step = if depth == 16 { 2 } else { 1 };
    fn pixels<const N: usize>(bytes: &[u8], step: usize) -> Vec<[u8; N]> {
        bytes.chunks_exact(N * step).map(|p| std::array::from_fn(|i| p[i * step])).collect()
    }
    use png::ColorType::*;
    let pixels = match (color, depth) {
        (Grayscale, 1) => Pixels::Bits(Image::from_vec(w, h, rows(1).into_iter().map(|v| v * 255).collect())),
        (Grayscale, 16) => {
            let values = bytes.as_chunks().0.iter().map(|b| u16::from_be_bytes(*b)).collect();
            Pixels::Gray16(Image::from_vec(w, h, values))
        }
        (Grayscale, bits) => {
            let full = 255 / ((1u32 << bits) - 1) as u8;
            Pixels::Gray(Image::from_vec(w, h, rows(bits).into_iter().map(|v| v * full).collect()))
        }
        (Rgb, _) => Pixels::Rgb(Image::from_vec(w, h, pixels(&bytes, step))),
        (Indexed, bits) => Pixels::Indexed(Image::from_vec(w, h, rows(bits)), table),
        (GrayscaleAlpha, 8) => Pixels::GrayAlpha(Image::from_vec(w, h, pixels(&bytes, 1))),
        (GrayscaleAlpha, _) => {
            let gray: Vec<[u8; 2]> = pixels(&bytes, 2);
            Pixels::Rgba(Image::from_vec(w, h, gray.into_iter().map(|[v, a]| [v, v, v, a]).collect()))
        }
        (Rgba, _) => Pixels::Rgba(Image::from_vec(w, h, pixels(&bytes, step))),
    };
    Ok(Picture { pixels, frames })
}

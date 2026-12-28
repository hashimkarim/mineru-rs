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

/// What of a line belongs to each pass of an interlaced picture: the first
/// column and line, and how far the next ones are.
const PASSES: [[usize; 4]; 7] =
    [[0, 0, 8, 8], [4, 0, 8, 8], [0, 4, 4, 8], [2, 0, 4, 4], [0, 2, 2, 4], [1, 0, 2, 2], [0, 1, 1, 2]];

/// Reads the pixels as Pillow does. It stops once it has all, whatever comes
/// after them, and takes a picture whose data ends early as black there.
struct Lines<'a> {
    data: &'a [u8],
    /// Where the next chunk starts.
    at: usize,
}

impl<'a> Lines<'a> {
    /// The kind and the content of the next chunk. The content may be cut off.
    fn chunk(&mut self) -> Option<(&'a [u8], &'a [u8], bool)> {
        let head = self.data.get(self.at..self.at + 8)?;
        let len = u32::from_be_bytes([head[0], head[1], head[2], head[3]]) as usize;
        let from = self.at + 8;
        let end = from.saturating_add(len);
        self.at = end.saturating_add(4);
        let content = &self.data[from..end.min(self.data.len())];
        head[4..].iter().all(u8::is_ascii_alphabetic).then_some((&head[4..], content, content.len() == len))
    }

    /// The unpacked data, with the length of each line in it.
    fn unpack(&mut self, lengths: &[usize]) -> Result<Vec<u8>> {
        let mut out = vec![0; lengths.iter().sum()];
        let mut unpacker = flate2::Decompress::new(true);
        let mut done = 0;
        while let Some((b"IDAT", content, _)) = self.chunk() {
            for mut block in content.chunks(1 << 16) {
                while !block.is_empty() && done < out.len() {
                    let before = unpacker.total_in();
                    let state = unpacker.decompress(block, &mut out[done..], flate2::FlushDecompress::None);
                    let Ok(state) = state else { return broken("broken data stream when reading image file") };
                    let used = (unpacker.total_in() - before) as usize;
                    let made = unpacker.total_out() as usize - done;
                    (block, done) = (&block[used..], done + made);
                    if state == flate2::Status::StreamEnd {
                        let is_whole =
                            lengths.iter().scan(0, |end, len| (*end < done).then(|| *end += len).map(|()| *end));
                        return if is_whole.last() == Some(done) { Ok(out) } else { broken("image file is truncated") };
                    }
                    if used == 0 && made == 0 {
                        break;
                    }
                }
                if done == out.len() {
                    return Ok(out);
                }
            }
        }
        broken("image file is truncated")
    }

    /// Whether the chunks after the pixels are whole, as far as they can be
    /// told apart.
    fn is_whole_after(&mut self) -> bool {
        while let Some((kind, _, is_whole)) = self.chunk() {
            if kind == b"IEND" {
                break;
            }
            if !is_whole {
                return false;
            }
        }
        true
    }
}

/// Undoes the filter of a line.
fn unfilter(kind: u8, line: &mut [u8], above: &[u8], step: usize) -> bool {
    let left = |line: &[u8], i: usize| if i < step { 0 } else { line[i - step] };
    for i in 0..line.len() {
        let add = match kind {
            0 => return true,
            1 => left(line, i),
            2 => above[i],
            3 => ((u16::from(left(line, i)) + u16::from(above[i])) / 2) as u8,
            4 => {
                let [a, b, c] = [left(line, i), above[i], left(above, i)].map(i16::from);
                let [pa, pb, pc] = [b - c, a - c, a + b - 2 * c].map(i16::abs);
                (if pa <= pb && pa <= pc {
                    a
                } else if pb <= pc {
                    b
                } else {
                    c
                }) as u8
            }
            _ => return false,
        };
        line[i] = line[i].wrapping_add(add);
    }
    kind <= 4
}

/// The bytes of all lines, each starting at a new byte.
fn lines(data: &[u8], w: usize, h: usize, bits: usize, is_interlaced: bool) -> Result<Vec<u8>> {
    let bytes = |pixels: usize| (pixels * bits).div_ceil(8);
    let passes: &[[usize; 4]] = if is_interlaced { &PASSES } else { &[[0, 0, 1, 1]] };
    let size = |[x, y, dx, dy]: [usize; 4]| ((w + dx - 1 - x.min(w)) / dx, (h + dy - 1 - y.min(h)) / dy);
    let size = |pass: [usize; 4]| if pass[0] >= w || pass[1] >= h { (0, 0) } else { size(pass) };
    let lengths: Vec<usize> =
        passes.iter().flat_map(|pass| std::iter::repeat_n(bytes(size(*pass).0) + 1, size(*pass).1)).collect();
    let mut chunks = Lines { data, at: 8 };
    loop {
        let start = chunks.at;
        match chunks.chunk() {
            Some((b"IDAT", ..)) => {
                chunks.at = start;
                break;
            }
            Some(_) => {}
            None => return broken("image file is truncated"),
        }
    }
    let mut raw = chunks.unpack(&lengths)?;
    if !chunks.is_whole_after() {
        return broken("Truncated File Read");
    }
    let mut out = vec![0; bytes(w) * h];
    let mut rest = &mut raw[..];
    for pass in passes {
        let (columns, rows) = size(*pass);
        let mut above = vec![0; bytes(columns)];
        for row in 0..rows {
            let (line, next) = std::mem::take(&mut rest).split_at_mut(bytes(columns) + 1);
            rest = next;
            let (kind, line) = line.split_at_mut(1);
            if !unfilter(kind[0], line, &above, bits.div_ceil(8)) {
                return broken("unrecognized data stream contents when reading image file");
            }
            above.copy_from_slice(line);
            let target = &mut out[(pass[1] + row * pass[3]) * bytes(w)..][..bytes(w)];
            if !is_interlaced {
                target.copy_from_slice(line);
                continue;
            }
            for column in 0..columns {
                let to = pass[0] + column * pass[2];
                if bits >= 8 {
                    let step = bits / 8;
                    target[to * step..][..step].copy_from_slice(&line[column * step..][..step]);
                } else {
                    let value = (line[column * bits / 8] << (column * bits % 8)) >> (8 - bits);
                    target[to * bits / 8] |= value << (8 - bits - to * bits % 8);
                }
            }
        }
    }
    Ok(out)
}

fn read(data: &[u8], is_changed: bool) -> Result<Picture> {
    let mut decoder = png::Decoder::new(Cursor::new(data));
    decoder.ignore_checksums(is_changed);
    // Pillow does not check the checksums of what it does not need either.
    decoder.set_ignore_text_chunk(true);
    decoder.set_ignore_iccp_chunk(true);
    let reader = decoder.read_info().map_err(|e| match e {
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
    let bits = color.samples() * depth as usize;
    let bytes = lines(data, w, h, bits, info.interlaced)?;
    let line_size = (w * bits).div_ceil(8);
    let rows = |bits: u32| bytes.chunks(line_size).flat_map(move |row| unpack(row, bits, w)).collect::<Vec<u8>>();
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

#[cfg(test)]
mod tests {
    use super::*;

    fn picture(is_interlaced: bool) -> Vec<u8> {
        // A black and a white pixel, with the filter "left" and without.
        let raw: &[u8] = if is_interlaced { &[0, 0x00, 0, 0x80] } else { &[1, 0x40] };
        let mut packed = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        std::io::Write::write_all(&mut packed, raw).unwrap();
        let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
        let head = [0, 0, 0, 2, 0, 0, 0, 1, 1, 0, 0, 0, u8::from(is_interlaced)];
        for (kind, data) in [(b"IHDR", head.to_vec()), (b"IDAT", packed.finish().unwrap()), (b"IEND", vec![])] {
            out.extend((data.len() as u32).to_be_bytes());
            let start = out.len();
            out.extend(kind);
            out.extend(data);
            let mut sum = flate2::Crc::new();
            sum.update(&out[start..]);
            out.extend(sum.sum().to_be_bytes());
        }
        out
    }

    #[test]
    fn cut_off() {
        for is_interlaced in [false, true] {
            let data = picture(is_interlaced);
            let whole = open(&data).unwrap().pixels;
            assert!(matches!(&whole, Pixels::Bits(image) if image.data == [0, 255]), "{whole:?}");
            // Without the last chunk and most of the checksum before it.
            assert_eq!(open(&data[..data.len() - 15]).unwrap().pixels, whole);
            assert!(open(&data[..data.len() - 24]).is_err());
        }
    }
}

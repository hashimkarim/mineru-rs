use std::borrow::Cow;
use std::collections::HashMap;
use std::io::Read;

use imgops::Image;
use weezl::{BitOrder, LzwStatus};

use crate::bytes::{Reader, unpack};
use crate::fax_lines::{self, Coding};
use crate::jpeg::{self, Colors};
use crate::psd::pack_bits;
use crate::resize::divide_alpha;
use crate::{Error, Picture, Pixels, Result, broken, map};

const WIDTH: u16 = 256;
const HEIGHT: u16 = 257;
const BITS: u16 = 258;
const COMPRESSION: u16 = 259;
const PHOTOMETRIC: u16 = 262;
const FILL_ORDER: u16 = 266;
const STRIP_OFFSETS: u16 = 273;
const ORIENTATION: u16 = 274;
const SAMPLES: u16 = 277;
const ROWS_PER_STRIP: u16 = 278;
const STRIP_SIZES: u16 = 279;
const PLANAR: u16 = 284;
const T4_OPTIONS: u16 = 292;
const PREDICTOR: u16 = 317;
const COLORS: u16 = 320;
const TILE_WIDTH: u16 = 322;
const TILE_HEIGHT: u16 = 323;
const TILE_OFFSETS: u16 = 324;
const TILE_SIZES: u16 = 325;
const EXTRA: u16 = 338;
const FORMAT: u16 = 339;
const PROFILE: u16 = 34675;
const JPEG_TABLES: u16 = 347;
const YCBCR_WEIGHTS: u16 = 529;
const YCBCR_SUBSAMPLING: u16 = 530;
const YCBCR_RANGE: u16 = 532;

/// The values of a page's tags, as numbers.
type Tags = HashMap<u16, Vec<f64>>;

fn directory(reader: &mut Reader, is_big: bool) -> Result<(Tags, usize)> {
    let mut tags = Tags::new();
    let count = if is_big { reader.u64()? as usize } else { usize::from(reader.u16()?) };
    for _ in 0..count {
        let (tag, kind) = (reader.u16()?, reader.u16()?);
        let count = if is_big { reader.u64()? } else { u64::from(reader.u32()?) } as usize;
        let place = reader.at;
        let room = if is_big { 8 } else { 4 };
        reader.take(room)?;
        let size = match kind {
            1 | 2 | 6 | 7 => 1,
            3 | 8 => 2,
            4 | 9 | 11 | 13 => 4,
            5 | 10 | 12 | 16..=18 => 8,
            _ => continue,
        };
        let mut value = Reader { at: place, ..reader.clone() };
        if count.saturating_mul(size) > room {
            value.at = if is_big { value.u64()? as usize } else { value.u32()? as usize };
        }
        // A tag that is cut off is left out, as Pillow does.
        if value.data.len().saturating_sub(value.at) < count.saturating_mul(size) {
            continue;
        }
        let mut values = Vec::with_capacity(count);
        for _ in 0..count {
            values.push(match kind {
                1 | 2 | 7 => f64::from(value.u8()?),
                6 => f64::from(value.u8()? as i8),
                3 => f64::from(value.u16()?),
                8 => f64::from(value.u16()? as i16),
                4 | 13 => f64::from(value.u32()?),
                9 => f64::from(value.u32()? as i32),
                5 => f64::from(value.u32()?) / f64::from(value.u32()?),
                10 => f64::from(value.u32()? as i32) / f64::from(value.u32()? as i32),
                11 => f64::from(f32::from_bits(value.u32()?)),
                12 => f64::from_bits(value.u64()?),
                _ => value.u64()? as f64,
            });
        }
        tags.insert(tag, values);
    }
    // A missing link is the end.
    let next = if is_big { reader.u64().unwrap_or(0) as usize } else { reader.u32().unwrap_or(0) as usize };
    Ok((tags, next))
}

/// The tags of the first page, where they are, and where the next ones are.
fn first<'a>(data: &'a [u8]) -> Result<(Reader<'a>, bool, Tags, [usize; 2])> {
    let mut reader = Reader { data, at: 4, is_big: data.starts_with(b"MM") };
    let is_big = data.get(2..4).is_some_and(|v| v.contains(&43));
    let start = if is_big {
        reader.take(4)?;
        reader.u64()? as usize
    } else {
        reader.u32()? as usize
    };
    reader.at = start;
    let (tags, next) = directory(&mut reader, is_big)?;
    Ok((reader, is_big, tags, [start, next]))
}

fn is_tiff(data: &[u8]) -> bool {
    data.starts_with(b"II") || data.starts_with(b"MM")
}

pub fn profile(data: &[u8]) -> Option<Vec<u8>> {
    let (_, _, tags, _) = first(data).ok().filter(|_| is_tiff(data))?;
    tags.get(&PROFILE).map(|values| values.iter().map(|v| *v as u8).collect())
}

/// How the first page is turned, before [`open`] puts it right.
pub fn orientation(data: &[u8]) -> Option<u8> {
    let (_, _, tags, _) = first(data).ok().filter(|_| is_tiff(data))?;
    tags.get(&ORIENTATION)?.first().map(|v| *v as u8)
}

pub fn open(data: &[u8]) -> Result<Picture> {
    let (mut reader, is_big, tags, [first, mut next]) = first(data)?;
    let mut seen = vec![first];
    while next != 0 && !seen.contains(&next) {
        seen.push(next);
        reader.at = next;
        let Ok((_, after)) = directory(&mut reader, is_big) else { break };
        next = after;
    }
    let page = Page::new(data, reader.is_big, &tags)?;
    let pixels = page.pixels()?;
    Ok(Picture { pixels: turn(pixels, page.number(ORIENTATION, 1)), frames: seen.len() })
}

/// The picture upright.
fn turn(pixels: Pixels, orientation: usize) -> Pixels {
    fn one<T: Copy>(image: &Image<T>, orientation: usize) -> Image<T> {
        match orientation {
            2 => image.flip_horizontal(),
            3 => image.rot90(2),
            4 => image.rot90(2).flip_horizontal(),
            5 => image.rot90(3).flip_horizontal(),
            6 => image.rot90(3),
            7 => image.rot90(1).flip_horizontal(),
            _ => image.rot90(1),
        }
    }
    if !(2..=8).contains(&orientation) {
        return pixels;
    }
    let n = orientation;
    match pixels {
        Pixels::Bits(i) => Pixels::Bits(one(&i, n)),
        Pixels::Gray(i) => Pixels::Gray(one(&i, n)),
        Pixels::GrayAlpha(i) => Pixels::GrayAlpha(one(&i, n)),
        Pixels::Indexed(i, table) => Pixels::Indexed(one(&i, n), table),
        Pixels::Rgb(i) => Pixels::Rgb(one(&i, n)),
        Pixels::Rgba(i) => Pixels::Rgba(one(&i, n)),
        Pixels::Cmyk(i) => Pixels::Cmyk(one(&i, n)),
        Pixels::YCbCr(i) => Pixels::YCbCr(one(&i, n)),
        Pixels::Lab(i) => Pixels::Lab(one(&i, n)),
        Pixels::Gray16(i) => Pixels::Gray16(one(&i, n)),
        Pixels::Int(i) => Pixels::Int(one(&i, n)),
        Pixels::Float(i) => Pixels::Float(one(&i, n)),
    }
}

struct Page<'a> {
    data: &'a [u8],
    is_big_endian: bool,
    tags: &'a Tags,
    w: usize,
    h: usize,
    compression: usize,
    photometric: usize,
    is_planar: bool,
    /// Bits in each sample of a pixel.
    bits: usize,
    /// Samples in a pixel.
    samples: usize,
    extra: Vec<usize>,
    format: usize,
    is_reversed: bool,
}

impl<'a> Page<'a> {
    fn new(data: &'a [u8], is_big_endian: bool, tags: &'a Tags) -> Result<Self> {
        let get = |tag: u16| tags.get(&tag).filter(|v| !v.is_empty());
        let number = |tag: u16, default: usize| get(tag).map_or(default, |v| v[0] as usize);
        let (w, h) = (number(WIDTH, 0), number(HEIGHT, 0));
        if w == 0 || h == 0 {
            return Err(Error::Unknown);
        }
        crate::check_size(w, h)?;
        let compression = number(COMPRESSION, 1);
        let photometric = if compression == 6 { 6 } else { number(PHOTOMETRIC, 0) };
        let format = get(FORMAT).map_or(vec![1], |v| v.iter().map(|f| *f as usize).collect());
        let mut extra: Vec<usize> = get(EXTRA).map_or(vec![], |v| v.iter().map(|f| *f as usize).collect());
        let mut bits: Vec<usize> = get(BITS).map_or(vec![1], |v| v.iter().map(|f| *f as usize).collect());
        let mut samples = number(SAMPLES, if compression == 6 { 3 } else { 1 });
        let is_planar = number(PLANAR, 1) == 2;
        if is_planar && !extra.is_empty() && extra.iter().all(|e| *e == 0) {
            bits.truncate(bits.len().saturating_sub(extra.len()));
            samples = samples.saturating_sub(extra.len());
            extra.clear();
        }
        if !(1..=6).contains(&samples) {
            return Err(Error::Unknown);
        }
        if bits.len() == 1 {
            bits = vec![bits[0]; samples];
        }
        bits.truncate(samples);
        let is_same = |v: &[usize]| v.iter().all(|x| *x == v[0]);
        let colors = match photometric {
            2 | 6 | 8 if samples >= 3 => 3,
            5 => 4,
            _ => 1,
        };
        // An RGB file may leave out that its fourth sample is alpha.
        let is_known = colors + extra.len() == samples || (photometric == 2 && samples == 4 && extra.is_empty());
        if bits.len() != samples || !is_same(&bits) || !is_same(&format) || !is_known {
            return Err(Error::Unknown);
        }
        let page = Page {
            data,
            is_big_endian,
            tags,
            w,
            h,
            compression,
            photometric,
            is_planar,
            bits: bits[0],
            samples,
            extra,
            format: format[0],
            is_reversed: number(FILL_ORDER, 1) == 2,
        };
        if page.is_supported() { Ok(page) } else { Err(Error::Unknown) }
    }

    /// The combinations Pillow has a mode for.
    fn is_supported(&self) -> bool {
        let has_order = self.is_reversed;
        match (self.photometric, self.format, self.bits, self.samples) {
            (0 | 1, 1, 1 | 2 | 4 | 8, 1) => true,
            (1, 2, 8, 1) => !has_order,
            (1, 1, 12, 1) => !self.is_big_endian && !has_order,
            (0, 1, 16, 1) => !self.is_big_endian && !has_order,
            (1, 1, 16, 1) => !self.is_big_endian || !has_order,
            (1, 2, 16 | 32, 1) | (0 | 1, 3, 32, 1) => !has_order,
            (1, 1, 32, 1) => !self.is_big_endian && !has_order,
            (1, 1, 8, 2) => !has_order && self.extra[0] <= 2,
            (2, 1, 8, 3) => true,
            (2, 1, 8, 4..=6) | (2, 1, 16, 3 | 4) => {
                let rest = self.extra.get(1..).unwrap_or(&[]);
                let first = self.extra.first().copied().unwrap_or(2);
                let is_alpha = first <= 2 || (first == 999 && self.bits == 8 && self.samples == 4);
                !has_order && is_alpha && rest.iter().all(|e| *e == 0)
            }
            (3, 1, 1 | 2 | 4 | 8, 1) => true,
            (3, 1, 8, 2) => !has_order && [0, 2].contains(&self.extra[0]),
            (5, 1, 8, 4..=6) => !has_order && self.extra.iter().all(|e| *e == 0),
            (5, 1, 16, 4) => !has_order,
            (6, 1, 8, 1 | 3) | (8, 1, 8, 3) => !has_order,
            _ => false,
        }
    }

    fn values(&self, tag: u16) -> &[f64] {
        self.tags.get(&tag).map_or(&[], |v| v)
    }

    fn number(&self, tag: u16, default: usize) -> usize {
        self.values(tag).first().map_or(default, |v| *v as usize)
    }

    /// Whether compressed colour differences are returned as RGB.
    fn is_ycbcr(&self) -> bool {
        self.photometric == 6 && self.samples == 3 && self.compression != 1
    }

    /// The samples of the whole picture, rows starting on bytes, pixel by
    /// pixel whatever the order in the file.
    fn samples(&self) -> Result<Vec<u8>> {
        let is_tiled = self.tags.contains_key(&TILE_OFFSETS);
        let (offsets, sizes) = if is_tiled { (TILE_OFFSETS, TILE_SIZES) } else { (STRIP_OFFSETS, STRIP_SIZES) };
        let (offsets, sizes) = (self.values(offsets), self.values(sizes));
        if offsets.is_empty() {
            return Err(Error::Unknown);
        }
        let (part_w, part_h) = if is_tiled {
            (self.number(TILE_WIDTH, 0), self.number(TILE_HEIGHT, 0))
        } else {
            (self.w, self.number(ROWS_PER_STRIP, self.h).min(self.h))
        };
        if part_w == 0 || part_h == 0 {
            return broken("Invalid tile dimensions");
        }
        // A tile may be larger than the picture.
        crate::check_size(part_w, part_h)?;
        let planes = if self.is_planar { self.samples } else { 1 };
        let in_plane = self.samples / planes;
        let stride = |w: usize| (w * in_plane * self.bits).div_ceil(8);
        let (across, down) = (self.w.div_ceil(part_w), self.h.div_ceil(part_h));
        let mut out = vec![vec![0u8; stride(self.w) * self.h]; planes];
        for (i, &offset) in offsets.iter().enumerate().take(planes * across * down) {
            let (plane, i) = (i / (across * down), i % (across * down));
            let (x, y) = (i % across * part_w, i / across * part_h);
            let rows = if is_tiled { part_h } else { part_h.min(self.h - y) };
            let rest = self.data.get(offset as usize..).unwrap_or(&[]);
            let size = sizes.get(plane * across * down + i).map_or(rest.len(), |s| *s as usize);
            let part = self.part(&rest[..size.min(rest.len())], part_w, rows, in_plane)?;
            let len = stride(part_w).min(stride(self.w - x));
            for row in 0..rows.min(self.h - y) {
                let to = (y + row) * stride(self.w) + stride(x);
                out[plane][to..to + len].copy_from_slice(&part[row * stride(part_w)..][..len]);
            }
        }
        if planes == 1 {
            return Ok(out.remove(0));
        }
        let bytes = self.bits / 8;
        if bytes == 0 {
            return broken("unknown data organization");
        }
        Ok((0..self.w * self.h)
            .flat_map(|i| out.iter().flat_map(move |p| p[i * bytes..][..bytes].iter().copied()))
            .collect())
    }

    /// One strip or tile, decompressed.
    fn part(&self, raw: &[u8], w: usize, h: usize, samples: usize) -> Result<Vec<u8>> {
        let stride = (w * samples * self.bits).div_ceil(8);
        let len = stride * h;
        if self.compression == 7 {
            return self.jpeg(raw, w, h, samples);
        }
        let is_ycbcr = self.is_ycbcr() && samples == 3;
        let [across, down] = self.subsampling();
        let stored = if is_ycbcr { w.div_ceil(across) * h.div_ceil(down) * (across * down + 2) } else { len };
        let raw: Cow<[u8]> =
            if self.is_reversed { raw.iter().map(|b| b.reverse_bits()).collect::<Vec<_>>().into() } else { raw.into() };
        let mut out = match self.compression {
            1 => {
                if raw.len() < len {
                    return broken("image file is truncated");
                }
                raw[..len].to_vec()
            }
            2 => fax_lines::decode(&raw, w, h, Coding::Rle),
            3 => {
                let is_2d = self.number(T4_OPTIONS, 0) & 1 != 0;
                fax_lines::decode(&raw, w, h, Coding::Group3 { is_2d })
            }
            4 => fax_lines::decode(&raw, w, h, Coding::Group4),
            5 => {
                // Not more than is needed: a few bytes can stand for thousands.
                let mut out = vec![0; stored];
                let mut decoder = weezl::decode::Decoder::with_tiff_size_switch(BitOrder::Msb, 8);
                let (mut read, mut written) = (0, 0);
                while written < stored {
                    let step = decoder.decode_bytes(&raw[read..], &mut out[written..]);
                    read += step.consumed_in;
                    written += step.consumed_out;
                    if !matches!(step.status, Ok(LzwStatus::Ok)) || step.consumed_in + step.consumed_out == 0 {
                        break;
                    }
                }
                out.truncate(written);
                out
            }
            8 | 32946 => unpacked(flate2::read::ZlibDecoder::new(&raw[..]), stored),
            34925 => unpacked(lzma_rust2::XzReader::new(&raw[..], false), stored),
            50000 => match ruzstd::decoding::StreamingDecoder::new(&raw[..]) {
                Ok(decoder) => unpacked(decoder, stored),
                Err(_) => Vec::new(),
            },
            32773 => pack_bits(&raw, stored),
            other => return broken(format!("TIFF compression {other} is not supported")),
        };
        if out.len() < stored {
            return broken("decoder error -2");
        }
        match self.number(PREDICTOR, 1) {
            1 => {}
            _ if [1, 2, 3, 4, 32773].contains(&self.compression) => {}
            2 => self.undo_differences(&mut out, if is_ycbcr { out_stride(w, across, down) } else { stride }, samples),
            _ => return broken("decoder error -2"),
        }
        if is_ycbcr {
            return Ok(self.ycbcr(&out, w, h));
        }
        Ok(out)
    }

    fn undo_differences(&self, out: &mut [u8], stride: usize, samples: usize) {
        let is_big = self.is_big_endian;
        for row in out.chunks_mut(stride) {
            match self.bits {
                8 => (samples..row.len()).for_each(|i| row[i] = row[i].wrapping_add(row[i - samples])),
                16 => {
                    let get = |r: &[u8], i: usize| {
                        let b = [r[i * 2], r[i * 2 + 1]];
                        if is_big { u16::from_be_bytes(b) } else { u16::from_le_bytes(b) }
                    };
                    for i in samples..row.len() / 2 {
                        let v = get(row, i).wrapping_add(get(row, i - samples));
                        let bytes = if is_big { v.to_be_bytes() } else { v.to_le_bytes() };
                        row[i * 2..i * 2 + 2].copy_from_slice(&bytes);
                    }
                }
                32 => {
                    let get = |r: &[u8], i: usize| {
                        let b = [r[i * 4], r[i * 4 + 1], r[i * 4 + 2], r[i * 4 + 3]];
                        if is_big { u32::from_be_bytes(b) } else { u32::from_le_bytes(b) }
                    };
                    for i in samples..row.len() / 4 {
                        let v = get(row, i).wrapping_add(get(row, i - samples));
                        let bytes = if is_big { v.to_be_bytes() } else { v.to_le_bytes() };
                        row[i * 4..i * 4 + 4].copy_from_slice(&bytes);
                    }
                }
                _ => {}
            }
        }
    }

    fn jpeg(&self, raw: &[u8], w: usize, h: usize, samples: usize) -> Result<Vec<u8>> {
        let tables: Vec<u8> = self.values(JPEG_TABLES).iter().map(|v| *v as u8).collect();
        let streams = if tables.is_empty() { vec![raw] } else { vec![&tables[..], raw] };
        let colors = if self.is_ycbcr() { Colors::YCbCr } else { Colors::Plain };
        let decoded = jpeg::decode(&streams, colors)?;
        if decoded.parts != samples || decoded.w < w || self.bits != 8 {
            return broken("decoder error -2");
        }
        let mut out = vec![0; w * h * samples];
        for (to, from) in out.chunks_mut(w * samples).zip(decoded.data.chunks(decoded.w * samples)) {
            to.copy_from_slice(&from[..w * samples]);
        }
        Ok(out)
    }

    fn subsampling(&self) -> [usize; 2] {
        match self.values(YCBCR_SUBSAMPLING) {
            [across, down, ..] if *across >= 1.0 && *down >= 1.0 => [*across as usize, *down as usize],
            _ => [2, 2],
        }
    }

    /// libtiff's conversion of blocks of brightness with one pair of colour
    /// differences to RGB.
    fn ycbcr(&self, data: &[u8], w: usize, h: usize) -> Vec<u8> {
        let [across, down] = self.subsampling();
        let weights = match self.values(YCBCR_WEIGHTS) {
            [r, g, b] => [*r as f32, *g as f32, *b as f32],
            _ => [0.299, 0.587, 0.114],
        };
        let range: [f32; 6] = match self.values(YCBCR_RANGE) {
            v @ [_, _, _, _, _, _] => std::array::from_fn(|i| v[i] as f32),
            _ => [0.0, 255.0, 128.0, 255.0, 128.0, 255.0],
        };
        let fix = |x: f32| (f64::from(x.clamp(0.0, 2.0)) * 65536.0 + 0.5) as i32;
        let scale = |c: i32, low: f32, high: f32, full: f32| {
            let span = if high - low != 0.0 { high - low } else { 1.0 };
            ((c - low as i32) as f32 * full / span) as i32
        };
        let red = 2.0 - 2.0 * weights[0];
        let blue = 2.0 - 2.0 * weights[2];
        let (d1, d3) = (fix(red), fix(blue));
        let (d2, d4) = (-fix(weights[0] * red / weights[1]), -fix(weights[2] * blue / weights[1]));
        let limit = |v: i32| v.clamp(-128 * 32, 128 * 32);
        let color = |y: u8, cb: u8, cr: u8| {
            let y = limit(scale(i32::from(y), range[0], range[1], 255.0));
            let cb = limit(scale(i32::from(cb) - 128, range[2] - 128.0, range[3] - 128.0, 127.0));
            let cr = limit(scale(i32::from(cr) - 128, range[4] - 128.0, range[5] - 128.0, 127.0));
            [y + ((d1 * cr + 0x8000) >> 16), y + ((d4 * cb + d2 * cr + 0x8000) >> 16), y + ((d3 * cb + 0x8000) >> 16)]
                .map(|v| v.clamp(0, 255) as u8)
        };
        let mut out = vec![0; w * h * 3];
        let size = across * down + 2;
        for (i, block) in data.chunks_exact(size).enumerate() {
            let (left, top) = (i % w.div_ceil(across) * across, i / w.div_ceil(across) * down);
            for n in 0..across * down {
                let (x, y) = (left + n % across, top + n / across);
                if x < w && y < h {
                    out[(y * w + x) * 3..][..3].copy_from_slice(&color(block[n], block[size - 2], block[size - 1]));
                }
            }
        }
        out
    }

    fn pixels(&self) -> Result<Pixels> {
        let (w, h) = (self.w, self.h);
        let bytes = self.samples()?;
        let is_big = self.is_big_endian;
        let stride = (w * self.samples * self.bits).div_ceil(8);
        // 16-bit samples count by their high byte.
        let (step, high) = if self.bits == 16 { (2, usize::from(!is_big)) } else { (1, 0) };
        let pixel = |i: usize, part: usize| bytes[(i * self.samples + part) * step + high];
        fn image<const N: usize>(w: usize, h: usize, at: impl Fn(usize, usize) -> u8) -> Image<[u8; N]> {
            Image::from_vec(w, h, (0..w * h).map(|i| std::array::from_fn(|part| at(i, part))).collect())
        }
        let small = || -> Vec<u8> {
            bytes.chunks(stride).flat_map(|row| unpack(row, self.bits as u32, w).collect::<Vec<_>>()).collect()
        };
        let order = |i: usize, len: usize| if is_big { i } else { len - 1 - i };
        let words = || bytes.as_chunks::<2>().0.iter().map(|b| u16::from_be_bytes([b[order(0, 2)], b[order(1, 2)]]));
        let longs =
            || bytes.as_chunks::<4>().0.iter().map(|b| u32::from_be_bytes(std::array::from_fn(|i| b[order(i, 4)])));
        // Alpha that is already in the colours is taken out again.
        let plain = |i: Image<[u8; 4]>| map(&i, |p| if p[3] == 0 { [0; 4] } else { divide_alpha(p) });
        Ok(match (self.photometric, self.bits, self.samples) {
            (photometric @ (0 | 1), bits @ (1 | 2 | 4 | 8), 1) => {
                let full = (255 / ((1u32 << bits) - 1)) as u8;
                let level = |v: u8| if photometric == 0 { 255 - v * full } else { v * full };
                let values = Image::from_vec(w, h, small().into_iter().map(level).collect());
                if bits == 1 { Pixels::Bits(values) } else { Pixels::Gray(values) }
            }
            (6, _, 1) => Pixels::Gray(Image::from_vec(w, h, bytes)),
            (_, 12, 1) => {
                let row = |row: &[u8]| -> Vec<u16> {
                    let at = |i: usize| u16::from(row.get(i).copied().unwrap_or(0));
                    let one = |x: usize| {
                        let i = x / 2 * 3;
                        if x.is_multiple_of(2) {
                            at(i) << 4 | at(i + 1) >> 4
                        } else {
                            (at(i + 1) & 15) << 8 | at(i + 2)
                        }
                    };
                    (0..w).map(one).collect()
                };
                Pixels::Gray16(Image::from_vec(w, h, bytes.chunks(stride).flat_map(row).collect()))
            }
            (_, 16, 1) if self.format == 2 => {
                Pixels::Int(Image::from_vec(w, h, words().map(|v| i32::from(v as i16)).collect()))
            }
            (_, 16, 1) => Pixels::Gray16(Image::from_vec(w, h, words().collect())),
            (_, 32, 1) if self.format == 3 => {
                Pixels::Float(Image::from_vec(w, h, longs().map(f32::from_bits).collect()))
            }
            (_, 32, 1) => Pixels::Int(Image::from_vec(w, h, longs().map(|v| v as i32).collect())),
            (1, _, 2) => match self.extra[0] {
                0 => Pixels::Gray(map(&image::<1>(w, h, pixel), |[v]| v)),
                1 => return broken("conversion from La to RGB not supported"),
                _ => Pixels::GrayAlpha(image(w, h, pixel)),
            },
            (2, _, 3) => Pixels::Rgb(image(w, h, pixel)),
            (2, ..) => match self.extra.first() {
                Some(0) => Pixels::Rgb(image(w, h, pixel)),
                Some(1) => Pixels::Rgba(plain(image(w, h, pixel))),
                _ => Pixels::Rgba(image(w, h, pixel)),
            },
            (3, _, 2) if self.extra[0] == 2 => return broken("image has wrong mode"),
            (3, _, samples) => {
                let values = if samples == 2 { image::<1>(w, h, pixel).data.concat() } else { small() };
                let colors = self.values(COLORS);
                let count = colors.len() / 3;
                let level = |i: usize| (colors[i] / 256.0) as u8;
                let table = (0..count).map(|i| [level(i), level(count + i), level(2 * count + i)]).collect();
                Pixels::Indexed(Image::from_vec(w, h, values), table)
            }
            (5, ..) => Pixels::Cmyk(image(w, h, pixel)),
            (6, ..) if self.is_ycbcr() => Pixels::Rgb(image(w, h, pixel)),
            (6, ..) => Pixels::YCbCr(image(w, h, pixel)),
            // Colours are signed in the file.
            _ => Pixels::Lab(map(&image(w, h, pixel), |[l, a, b]| [l, a ^ 128, b ^ 128])),
        })
    }
}

/// The first bytes of what was packed, fewer if it is damaged.
fn unpacked(packed: impl Read, most: usize) -> Vec<u8> {
    let mut out = Vec::new();
    // What came before an error counts.
    let _ = packed.take(most as u64).read_to_end(&mut out);
    out
}

/// The bytes in a row of blocks of colour differences.
fn out_stride(w: usize, across: usize, down: usize) -> usize {
    w.div_ceil(across) * (across * down + 2)
}

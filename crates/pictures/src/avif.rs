//! AVIF files: the container, and libavif's conversion to RGB with libyuv.

use std::collections::HashMap;
use std::ffi::{c_int, c_uint};
use std::ptr::NonNull;

use imgops::Image;
use rav1d::include::dav1d::data::Dav1dData;
use rav1d::include::dav1d::dav1d::{Dav1dContext, Dav1dLogger, Dav1dSettings};
use rav1d::include::dav1d::picture::Dav1dPicture;
use rav1d::src::lib::{
    dav1d_close, dav1d_data_create, dav1d_data_unref, dav1d_default_settings, dav1d_get_picture, dav1d_open,
    dav1d_picture_unref, dav1d_send_data,
};

use crate::bytes::Reader;
use crate::{Picture, Pixels, Result, broken};

/// A box: its kind and content.
type Part<'a> = ([u8; 4], &'a [u8]);

fn parts(data: &[u8]) -> Result<Vec<Part<'_>>> {
    let mut reader = Reader::big(data);
    let mut parts = Vec::new();
    while reader.at < data.len() {
        let start = reader.at;
        let mut size = reader.u32()? as usize;
        let kind = name(&mut reader)?;
        if size == 1 {
            size = (reader.u32()? as usize) << 32 | reader.u32()? as usize;
        } else if size == 0 {
            size = data.len() - start;
        }
        if kind == *b"uuid" {
            reader.take(16)?;
        }
        let Some(rest) = size.checked_sub(reader.at - start) else { return broken("Failed to decode image") };
        parts.push((kind, reader.take(rest)?));
    }
    Ok(parts)
}

fn name(reader: &mut Reader) -> Result<[u8; 4]> {
    let bytes = reader.take(4)?;
    Ok([bytes[0], bytes[1], bytes[2], bytes[3]])
}

fn find<'a>(parts: &[Part<'a>], kind: &[u8; 4]) -> Option<&'a [u8]> {
    parts.iter().find(|(k, _)| k == kind).map(|(_, data)| *data)
}

/// A number of `size` bytes.
fn number(reader: &mut Reader, size: usize) -> Result<usize> {
    Ok(reader.take(size)?.iter().fold(0, |sum, byte| sum << 8 | usize::from(*byte)))
}

/// Skips the version and flags of a full box, and returns both.
fn version(reader: &mut Reader) -> Result<(u8, u32)> {
    let value = reader.u32()?;
    Ok(((value >> 24) as u8, value & 0xff_ffff))
}

#[derive(Default)]
struct Item<'a> {
    kind: [u8; 4],
    data: Vec<u8>,
    properties: Vec<Part<'a>>,
    /// Kinds of links to other items.
    links: Vec<([u8; 4], u32)>,
}

impl Item<'_> {
    fn property(&self, kind: &[u8; 4]) -> Option<&[u8]> {
        self.properties.iter().find(|(k, _)| k == kind).map(|(_, data)| *data)
    }

    fn is_alpha_of(&self, id: u32) -> bool {
        let is_alpha = self.property(b"auxC").is_some_and(|data| {
            let kind = data.get(4..).unwrap_or_default().split(|byte| *byte == 0).next().unwrap_or_default();
            kind == b"urn:mpeg:mpegB:cicp:systems:auxiliary:alpha" || kind == b"urn:mpeg:hevc:2015:auxid:1"
        });
        // libavif only remembers the last one.
        is_alpha && self.linked(b"auxl").last() == Some(&id)
    }

    fn linked(&self, kind: &[u8; 4]) -> Vec<u32> {
        self.links.iter().filter(|(k, _)| k == kind).map(|(_, id)| *id).collect()
    }
}

struct File<'a> {
    primary: u32,
    items: HashMap<u32, Item<'a>>,
}

fn items<'a>(file: &'a [u8], meta: &'a [u8]) -> Result<File<'a>> {
    let Some(meta) = meta.get(4..) else { return broken("Failed to decode image") };
    let meta = parts(meta)?;
    let mut items: HashMap<u32, Item> = HashMap::new();
    let get = |kind: &[u8; 4]| match find(&meta, kind) {
        Some(data) => Ok(Reader::big(data)),
        None => broken("Failed to decode image: Missing or empty image items"),
    };

    let mut reader = get(b"pitm")?;
    let size = if version(&mut reader)?.0 == 0 { 2 } else { 4 };
    let primary = number(&mut reader, size)? as u32;

    let mut reader = get(b"iinf")?;
    let size = if version(&mut reader)?.0 == 0 { 2 } else { 4 };
    number(&mut reader, size)?;
    for (kind, data) in parts(&reader.data[reader.at..])? {
        let mut reader = Reader::big(data);
        let (version, _) = version(&mut reader)?;
        if &kind == b"infe" && version >= 2 {
            let id = number(&mut reader, if version == 2 { 2 } else { 4 })? as u32;
            reader.u16()?;
            items.entry(id).or_default().kind = name(&mut reader)?;
        }
    }

    let mut reader = get(b"iloc")?;
    let (version_, _) = version(&mut reader)?;
    let (sizes, more) = (reader.u8()?, reader.u8()?);
    let sizes = [sizes >> 4, sizes & 15, more >> 4, if version_ == 0 { 0 } else { more & 15 }].map(usize::from);
    let id_size = if version_ < 2 { 2 } else { 4 };
    for _ in 0..number(&mut reader, id_size)? {
        let id = number(&mut reader, id_size)? as u32;
        let is_inside = version_ > 0 && reader.u16()? & 15 == 1;
        reader.u16()?;
        let base = number(&mut reader, sizes[2])?;
        let mut data = Vec::new();
        for _ in 0..reader.u16()? {
            number(&mut reader, sizes[3])?;
            let start = base + number(&mut reader, sizes[0])?;
            let size = number(&mut reader, sizes[1])?;
            let source = if is_inside { find(&meta, b"idat").unwrap_or_default() } else { file };
            let end = if size == 0 { source.len() } else { start.saturating_add(size) };
            match source.get(start..end) {
                Some(extent) => data.extend(extent),
                None => return broken("Failed to decode image: Truncated data"),
            }
        }
        items.entry(id).or_default().data = data;
    }

    let mut reader = get(b"iprp")?;
    let groups = parts(reader.take(reader.data.len())?)?;
    let properties = parts(find(&groups, b"ipco").unwrap_or_default())?;
    for (_, data) in groups.iter().filter(|(kind, _)| kind == b"ipma") {
        let mut reader = Reader::big(data);
        let (version, flags) = version(&mut reader)?;
        for _ in 0..reader.u32()? {
            let id = number(&mut reader, if version == 0 { 2 } else { 4 })? as u32;
            for _ in 0..reader.u8()? {
                let index = if flags & 1 != 0 { reader.u16()? & 0x7fff } else { u16::from(reader.u8()? & 0x7f) };
                if let Some(property) = usize::from(index).checked_sub(1).and_then(|i| properties.get(i)) {
                    items.entry(id).or_default().properties.push(*property);
                }
            }
        }
    }

    if let Ok(mut reader) = get(b"iref") {
        let size = if version(&mut reader)?.0 == 0 { 2 } else { 4 };
        for (kind, data) in parts(&reader.data[reader.at..])? {
            let mut reader = Reader::big(data);
            let from = number(&mut reader, size)? as u32;
            for _ in 0..reader.u16()? {
                let to = number(&mut reader, size)? as u32;
                items.entry(from).or_default().links.push((kind, to));
            }
        }
    }
    Ok(File { primary, items })
}

/// The first frames of the tracks of a sequence.
struct Sequence {
    color: Vec<u8>,
    alpha: Option<Vec<u8>>,
    /// The content of a `colr` box.
    space: Option<Vec<u8>>,
    frames: usize,
}

fn tracks(file: &[u8], movie: &[u8]) -> Result<Option<Sequence>> {
    let (mut color, mut alpha) = (None, None);
    for (_, track) in parts(movie)?.iter().filter(|(kind, _)| kind == b"trak") {
        let track = parts(track)?;
        let inside = |data: &'_ [u8], kind: &[u8; 4]| -> Result<Vec<u8>> {
            Ok(find(&parts(data)?, kind).unwrap_or_default().to_vec())
        };
        let table = inside(&inside(find(&track, b"mdia").unwrap_or_default(), b"minf")?, b"stbl")?;
        let table = parts(&table)?;
        if !find(&table, b"stsd").is_some_and(|data| data.get(12..16) == Some(b"av01")) {
            continue;
        }
        let (Some(sizes), Some(starts)) =
            (find(&table, b"stsz"), find(&table, b"stco").or_else(|| find(&table, b"co64")))
        else {
            continue;
        };
        let mut reader = Reader::big(sizes);
        reader.at = 4;
        let (all, count) = (reader.u32()? as usize, reader.u32()? as usize);
        let size = if all != 0 { all } else { reader.u32()? as usize };
        let mut reader = Reader::big(starts);
        reader.at = 8;
        let start = number(&mut reader, if find(&table, b"stco").is_some() { 4 } else { 8 })?;
        let Some(data) = file.get(start..start.saturating_add(size)) else {
            return broken("Failed to decode image: Truncated data");
        };
        let references = parts(find(&track, b"tref").unwrap_or_default())?;
        if find(&references, b"auxl").is_some() {
            alpha.get_or_insert(data.to_vec());
        } else {
            let boxes = find(&table, b"stsd").and_then(|data| data.get(94..)).unwrap_or_default();
            let boxes = parts(boxes).unwrap_or_default();
            let space = color_space(&boxes).map(<[u8]>::to_vec);
            color.get_or_insert((data.to_vec(), space, count));
        }
    }
    Ok(color.map(|(color, space, frames)| Sequence { color, alpha, space, frames }))
}

fn color_space<'a>(properties: &[Part<'a>]) -> Option<&'a [u8]> {
    properties.iter().find(|(kind, data)| kind == b"colr" && data.starts_with(b"nclx")).map(|(_, data)| *data)
}

/// Brightness and colour planes with numbers of any depth.
#[derive(Clone, Default)]
struct Planes {
    w: usize,
    h: usize,
    depth: u32,
    /// How much smaller the colour planes are, as powers of two; `None` without
    /// colour.
    shift: Option<(usize, usize)>,
    planes: [Vec<u16>; 3],
    is_full: bool,
    matrix: u32,
    primaries: u32,
}

/// Ends the decoder when its work is done.
struct Decoder(Option<Dav1dContext>);

impl Drop for Decoder {
    fn drop(&mut self) {
        // SAFETY: the context came from `dav1d_open` and is closed only here.
        unsafe { dav1d_close(Some(NonNull::from(&mut self.0))) };
    }
}

/// Decodes one frame; `point` and `layer` pick one of several qualities.
fn decode(data: &[u8], point: u8, layer: Option<u16>) -> Result<Planes> {
    let failure = || crate::Error::Broken("Failed to decode frame 0: Decoding of color planes failed".to_owned());
    const AGAIN: c_int = -11;
    // SAFETY: the structures are used as dav1d's interface asks: made by its
    // own functions, passed by valid pointers, and given back once. Planes have
    // `h` rows of `stride` bytes.
    unsafe {
        let mut settings = std::mem::MaybeUninit::<Dav1dSettings>::uninit();
        dav1d_default_settings(NonNull::from(&mut settings).cast());
        let mut settings = settings.assume_init();
        settings.n_threads = 1;
        settings.frame_size_limit = crate::MOST_PIXELS as c_uint;
        settings.max_frame_delay = 1;
        settings.operating_point = c_int::from(point);
        settings.all_layers = c_int::from(layer.is_some());
        settings.logger = Dav1dLogger::new(None, None);
        let mut decoder = Decoder(None);
        if dav1d_open(Some(NonNull::from(&mut decoder.0)), Some(NonNull::from(&mut settings))).0 != 0 {
            return Err(failure());
        }
        let mut input = Dav1dData::default();
        let target = dav1d_data_create(Some(NonNull::from(&mut input)), data.len());
        if data.is_empty() || target.is_null() {
            return Err(failure());
        }
        std::ptr::copy_nonoverlapping(data.as_ptr(), target, data.len());
        let mut found = None;
        while found.is_none() {
            let has_input = input.sz > 0;
            if has_input {
                let result = dav1d_send_data(decoder.0, Some(NonNull::from(&mut input))).0;
                if result < 0 && result != AGAIN {
                    break;
                }
            }
            let mut picture = Dav1dPicture::default();
            let result = dav1d_get_picture(decoder.0, Some(NonNull::from(&mut picture))).0;
            if result == 0 {
                let is_wanted = layer.is_none_or(|layer| {
                    picture.frame_hdr.is_some_and(|header| u16::from(header.as_ref().spatial_id) == layer)
                });
                if is_wanted {
                    found = Some(planes(&picture));
                }
                dav1d_picture_unref(Some(NonNull::from(&mut picture)));
            } else if result != AGAIN || !has_input {
                break;
            }
        }
        if input.sz > 0 {
            dav1d_data_unref(Some(NonNull::from(&mut input)));
        }
        found.flatten().ok_or_else(failure)
    }
}

/// Copies the planes of a decoded picture.
///
/// # Safety
/// `picture` must hold a picture of the decoder.
unsafe fn planes(picture: &Dav1dPicture) -> Option<Planes> {
    // SAFETY: the decoder keeps the header as long as the picture.
    let header = unsafe { picture.seq_hdr?.as_ref() };
    let (w, h) = (picture.p.w as usize, picture.p.h as usize);
    let shift = [None, Some((1, 1)), Some((1, 0)), Some((0, 0))][picture.p.layout as usize];
    let mut result = Planes {
        w,
        h,
        depth: picture.p.bpc as u32,
        shift,
        is_full: header.color_range != 0,
        matrix: header.mtrx,
        primaries: header.pri,
        ..Planes::default()
    };
    for i in 0..if shift.is_some() { 3 } else { 1 } {
        let (w, h) = result.plane_size(i);
        let start = picture.data[i]?.as_ptr().cast::<u8>().cast_const();
        for y in 0..h {
            // SAFETY: the caller's promise; rows of deeper pictures are aligned.
            unsafe {
                let row = start.offset(picture.stride[usize::from(i > 0)] * y as isize);
                if result.depth == 8 {
                    result.planes[i].extend(std::slice::from_raw_parts(row, w).iter().map(|v| u16::from(*v)));
                } else {
                    result.planes[i].extend(std::slice::from_raw_parts(row.cast::<u16>(), w));
                }
            }
        }
    }
    Some(result)
}

impl Planes {
    fn plane_size(&self, i: usize) -> (usize, usize) {
        let (x, y) = if i == 0 { (0, 0) } else { self.shift.unwrap_or_default() };
        ((self.w + x) >> x, (self.h + y) >> y)
    }

    /// A `colr` box counts more than what the pictures themselves say.
    fn set_space(&mut self, space: Option<&[u8]>) -> Result<()> {
        let Some(space) = space else { return Ok(()) };
        let mut reader = Reader::big(space);
        reader.at = 4;
        self.primaries = u32::from(reader.u16()?);
        reader.u16()?;
        self.matrix = u32::from(reader.u16()?);
        self.is_full = reader.u8()? & 0x80 != 0;
        Ok(())
    }

    /// Puts equal tiles side by side.
    fn from_tiles(tiles: &[Planes], columns: usize, w: usize, h: usize) -> Result<Planes> {
        let Some(first) = tiles.first() else { return broken("Failed to decode image: Invalid image grid") };
        let is_equal = |t: &Planes| (t.w, t.h, t.depth, t.shift) == (first.w, first.h, first.depth, first.shift);
        let rows = tiles.len() / columns;
        if !tiles.iter().all(is_equal) || first.w * columns < w || first.h * rows < h {
            return broken("Failed to decode image: Invalid image grid");
        }
        crate::check_size(w, h)?;
        let mut result = Planes { w, h, planes: Default::default(), ..first.clone() };
        for i in 0..if first.shift.is_some() { 3 } else { 1 } {
            let (w, h) = result.plane_size(i);
            let (tile_w, tile_h) = first.plane_size(i);
            for y in 0..h {
                for (column, x) in (0..w).step_by(tile_w).enumerate() {
                    let plane = &tiles[y / tile_h * columns + column].planes[i];
                    let start = y % tile_h * tile_w;
                    result.planes[i].extend(&plane[start..start + tile_w.min(w - x)]);
                }
            }
        }
        Ok(result)
    }

    /// Drops the lowest bits.
    fn to_8_bits(&self) -> Planes {
        let shift = self.depth - 8;
        let planes = self.planes.each_ref().map(|plane| plane.iter().map(|v| (v >> shift).min(255)).collect());
        Planes { depth: 8, planes, ..self.clone() }
    }
}

/// libyuv's factors for a colour matrix: brightness and its offset, blue from
/// U, green from U and V, red from V.
fn factors(planes: &Planes) -> Option<[i32; 6]> {
    let matrix = if planes.shift.is_none() && planes.matrix == 0 { 6 } else { planes.matrix };
    let matrix = match (matrix, planes.primaries) {
        (5 | 6 | 2, _) | (12, 5 | 6) => 6,
        (1, _) | (12, 1 | 2) => 1,
        (9, _) | (12, 9) => 9,
        _ => return None,
    };
    Some(match (planes.is_full, matrix) {
        (true, 6) => [16320, 32, 113, 22, 46, 90],
        (true, 1) => [16320, 32, 119, 12, 30, 101],
        (true, _) => [16320, 32, 120, 11, 37, 94],
        (false, 6) => [18997, -1160, 128, 25, 52, 102],
        (false, 1) => [18997, -1160, 128, 14, 34, 115],
        (false, _) => [19003, -1160, 128, 12, 42, 107],
    })
}

/// A colour plane in full size, as libyuv enlarges it.
fn enlarged(planes: &Planes, i: usize) -> Vec<u16> {
    let (x_shift, y_shift) = planes.shift.unwrap_or_default();
    let (w, h) = (planes.w, planes.h);
    let small_w = planes.plane_size(i).0;
    let plane = &planes.planes[i];
    if x_shift == 0 {
        return plane.clone();
    }
    let near = |at: usize, size: usize| {
        // The nearest value, and the one on the other side.
        let nearest = at / 2;
        let other =
            if at.is_multiple_of(2) { nearest.saturating_sub(1) } else { (nearest + 1).min(nearest_last(size)) };
        (nearest, other)
    };
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        let (row, other_row) = if y_shift == 0 { (y, y) } else { near(y, h) };
        let (row, other_row) = (&plane[row * small_w..], &plane[other_row * small_w..]);
        let is_edge_row = y_shift == 0 || y == 0 || (y == h - 1 && h.is_multiple_of(2));
        for x in 0..w {
            let (at, other) = near(x, w);
            let is_edge = x == 0 || x == w - 1;
            let value = |row: &[u16], at: usize| u32::from(row[at]);
            out.push(match (is_edge_row, is_edge) {
                (true, true) => row[at],
                (true, false) => ((value(row, at) * 3 + value(row, other) + 2) >> 2) as u16,
                (false, true) => ((value(row, at) * 3 + value(other_row, at) + 2) >> 2) as u16,
                (false, false) => {
                    let near = value(row, at) * 9 + value(row, other) * 3;
                    ((near + value(other_row, at) * 3 + value(other_row, other) + 8) >> 4) as u16
                }
            });
        }
    }
    out
}

fn nearest_last(size: usize) -> usize {
    size.div_ceil(2) - 1
}

/// libyuv's conversion.
fn to_rgb(planes: &Planes, [yg, yb, ub, ug, vg, vr]: [i32; 6]) -> Vec<[u8; 3]> {
    let depth = planes.depth;
    let color = planes.shift.map(|_| (enlarged(planes, 1), enlarged(planes, 2)));
    let signed = |v: u16| i32::from((v >> (depth - 8)).min(255)) - 128;
    let mut out = Vec::with_capacity(planes.w * planes.h);
    for (i, y) in planes.planes[0].iter().enumerate() {
        let (u, v) = color.as_ref().map_or((0, 0), |(u, v)| (signed(u[i]), signed(v[i])));
        let y = u32::from(*y);
        let y = if depth == 8 { y * 0x0101 } else { y << (16 - depth) | y >> (2 * depth - 16) };
        let y = ((y * yg as u32) >> 16) as i32 + yb;
        let clip = |v: i32| (v >> 6).clamp(0, 255) as u8;
        out.push([clip(y + v * vr), clip(y - (u * ug + v * vg)), clip(y + u * ub)]);
    }
    out
}

/// The share of red and blue in the brightness.
fn shares(planes: &Planes) -> (f32, f32) {
    match planes.matrix {
        1 => (0.2126, 0.0722),
        4 => (0.30, 0.11),
        7 => (0.212, 0.087),
        9 => (0.2627, 0.0593),
        12 => from_primaries(planes.primaries),
        _ => (0.299, 0.114),
    }
}

/// The shares that follow from the corners of the colour space.
fn from_primaries(primaries: u32) -> (f32, f32) {
    let [rx, ry, gx, gy, bx, by, wx, wy]: [f32; 8] = match primaries {
        4 => [0.67, 0.33, 0.21, 0.71, 0.14, 0.08, 0.310, 0.316],
        5 => [0.64, 0.33, 0.29, 0.60, 0.15, 0.06, 0.3127, 0.3290],
        6 | 7 => [0.630, 0.340, 0.310, 0.595, 0.155, 0.070, 0.3127, 0.3290],
        8 => [0.681, 0.319, 0.243, 0.692, 0.145, 0.049, 0.310, 0.316],
        9 => [0.708, 0.292, 0.170, 0.797, 0.131, 0.046, 0.3127, 0.3290],
        10 => [1.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.3333, 0.3333],
        11 => [0.680, 0.320, 0.265, 0.690, 0.150, 0.060, 0.314, 0.351],
        12 => [0.680, 0.320, 0.265, 0.690, 0.150, 0.060, 0.3127, 0.3290],
        22 => [0.630, 0.340, 0.295, 0.605, 0.155, 0.077, 0.3127, 0.3290],
        _ => [0.64, 0.33, 0.3, 0.6, 0.15, 0.06, 0.3127, 0.3290],
    };
    let z = |x: f32, y: f32| 1.0 - (x + y);
    let (rz, gz, bz, wz) = (z(rx, ry), z(gx, gy), z(bx, by), z(wx, wy));
    let below = wy * (rx * (gy * bz - by * gz) + gx * (by * rz - ry * bz) + bx * (ry * gz - gy * rz));
    let red = ry * (wx * (gy * bz - by * gz) + wy * (bx * gz - gx * bz) + wz * (gx * by - bx * gy)) / below;
    let blue = by * (wx * (ry * gz - gy * rz) + wy * (gx * rz - rx * gz) + wz * (rx * gy - gx * ry)) / below;
    (red, blue)
}

/// libavif's own conversion, for what libyuv does not know. Gray pictures get
/// their brightness in all three.
fn to_rgb_slowly(planes: &Planes) -> Result<Vec<[u8; 3]>> {
    const IDENTITY: u32 = 0;
    const YCGCO: u32 = 8;
    let depth = planes.depth;
    let max = ((1u32 << depth) - 1) as f32;
    let scaled = |v: u32| (v << (depth - 8)) as f32;
    let (y_start, y_range, c_start, c_range) = if planes.is_full {
        (0.0, max, (1u32 << (depth - 1)) as f32, max)
    } else {
        (scaled(16), scaled(219), scaled(128), scaled(224))
    };
    // 16 and 17 keep one or two bits more than the result has.
    let lossless = matches!(planes.matrix, 16 | 17);
    if lossless && depth != [10, 9][planes.matrix as usize - 16] {
        return broken("Conversion from YUV failed: Reformat failed");
    }
    let brightness = |v: u16| (f32::from(v) - y_start) / y_range;
    let color = |v: u16| if planes.matrix == IDENTITY { brightness(v) } else { (f32::from(v) - c_start) / c_range };
    let (kr, kb) = shares(planes);
    let kg = 1.0 - kr - kb;
    let (w, h) = (planes.w, planes.h);
    let (x_shift, y_shift) = planes.shift.unwrap_or_default();
    let small_w = planes.plane_size(1).0;
    let sample = |i: usize, x: usize, y: usize| {
        let plane = &planes.planes[i];
        if x_shift == 0 {
            return color(plane[y * w + x]);
        }
        let near = |at: usize, size: usize, shift: usize| {
            if shift == 0 {
                (at, at)
            } else if at == 0 || (at == size - 1 && !at.is_multiple_of(2)) {
                (at / 2, at / 2)
            } else if at.is_multiple_of(2) {
                (at / 2, at / 2 - 1)
            } else {
                (at / 2, at / 2 + 1)
            }
        };
        let ((column, other_column), (row, other_row)) = (near(x, w, x_shift), near(y, h, y_shift));
        let value = |row: usize, column: usize| color(plane[row * small_w + column]);
        value(row, column) * (9.0 / 16.0)
            + value(row, other_column) * (3.0 / 16.0)
            + value(other_row, column) * (3.0 / 16.0)
            + value(other_row, other_column) * (1.0 / 16.0)
    };
    let store = |v: f32| (0.5 + v.clamp(0.0, 1.0) * 255.0) as u8;
    let mut out = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let raw = planes.planes[0][y * w + x];
            let bright = brightness(raw);
            if planes.shift.is_none() {
                out.push([store(bright); 3]);
                continue;
            }
            let (cb, cr) = (sample(1, x, y), sample(2, x, y));
            out.push(match planes.matrix {
                IDENTITY => [store(cr), store(bright), store(cb)],
                YCGCO => [store(bright - cb + cr), store(bright + cb), store(bright - cb - cr)],
                16 | 17 => {
                    let (green, orange) = ((cb * max).round() as i32, (cr * max).round() as i32);
                    let t = i32::from(raw) - (green >> 1);
                    let blue = (t - (orange >> 1)).clamp(0, 255);
                    [(blue + orange).clamp(0, 255) as u8, (t + green).clamp(0, 255) as u8, blue as u8]
                }
                _ => [
                    store(bright + (2.0 * (1.0 - kr)) * cr),
                    store(bright - ((2.0 * ((kr * (1.0 - kr) * cr) + (kb * (1.0 - kb) * cb))) / kg)),
                    store(bright + (2.0 * (1.0 - kb)) * cb),
                ],
            });
        }
    }
    Ok(out)
}

/// Decodes an item, which may be a grid of others.
fn item_planes(file: &File, id: u32) -> Result<Planes> {
    let Some(item) = file.items.get(&id) else { return broken("Failed to decode image: Missing or empty image items") };
    if &item.kind != b"grid" {
        let layer = item.property(b"lsel").and_then(|data| Some(u16::from_be_bytes([*data.first()?, *data.get(1)?])));
        let point = item.property(b"a1op").and_then(|data| data.first().copied()).unwrap_or_default();
        return decode(&item.data, point, layer.filter(|layer| *layer != 0xffff));
    }
    let mut reader = Reader::big(&item.data);
    reader.u8()?;
    let size = if reader.u8()? & 1 == 0 { 2 } else { 4 };
    let (rows, columns) = (usize::from(reader.u8()?) + 1, usize::from(reader.u8()?) + 1);
    let (w, h) = (number(&mut reader, size)?, number(&mut reader, size)?);
    let tiles = item.linked(b"dimg");
    if tiles.len() != rows * columns {
        return broken("Failed to decode image: Invalid image grid");
    }
    // A grid of grids is not allowed, and could contain itself.
    if tiles.iter().any(|id| file.items.get(id).is_some_and(|tile| &tile.kind == b"grid")) {
        return broken("Failed to decode image: Invalid image grid");
    }
    let mut planes: Vec<Planes> = Vec::with_capacity(tiles.len());
    for id in tiles {
        planes.push(item_planes(file, id)?);
        // The same tile can stand in many places.
        crate::check_size(planes[0].w.saturating_mul(columns), planes[0].h.saturating_mul(rows))?;
    }
    Planes::from_tiles(&planes, columns, w, h)
}

/// The box with this kind at the top of a file.
fn top<'a>(data: &'a [u8], kind: &[u8; 4]) -> Option<&'a [u8]> {
    find(&parts(data).ok()?, kind)
}

pub fn open(data: &[u8]) -> Result<Picture> {
    let is_sequence = data.get(8..12) == Some(b"avis");
    if is_sequence
        && let Some(movie) = top(data, b"moov")
        && let Some(sequence) = tracks(data, movie)?
    {
        let mut color = decode(&sequence.color, 0, None)?;
        color.set_space(sequence.space.as_deref())?;
        let alpha = sequence.alpha.map(|data| decode(&data, 0, None)).transpose()?;
        return Ok(Picture { pixels: pixels(color, alpha, false)?, frames: sequence.frames });
    }
    let Some(meta) = top(data, b"meta") else { return Err(crate::Error::Unknown) };
    let file = items(data, meta).map_err(|_| crate::Error::Unknown)?;
    let is_picture = |item: &Item| &item.kind == b"av01" || &item.kind == b"grid";
    let Some(item) = file.items.get(&file.primary).filter(|item| is_picture(item)) else {
        return Err(crate::Error::Unknown);
    };
    let mut color = item_planes(&file, file.primary)?;
    color.set_space(color_space(&item.properties))?;
    let alpha_of = |id: u32| file.items.iter().find(|(_, item)| item.is_alpha_of(id)).map(|(id, _)| *id);
    let mut is_multiplied = false;
    let alpha = if let Some(id) = alpha_of(file.primary) {
        is_multiplied = item.links.contains(&(*b"prem", id));
        Some(item_planes(&file, id)?)
    } else {
        // Each tile of a grid can have its own.
        let tiles: Option<Vec<u32>> = item.linked(b"dimg").into_iter().map(alpha_of).collect();
        match tiles.filter(|tiles| !tiles.is_empty()) {
            Some(tiles) => {
                let columns = usize::from(item.data.get(3).copied().unwrap_or_default()) + 1;
                let tiles = tiles.into_iter().map(|id| item_planes(&file, id)).collect::<Result<Vec<_>>>()?;
                Some(Planes::from_tiles(&tiles, columns, color.w, color.h)?)
            }
            None => None,
        }
    };
    Ok(Picture { pixels: pixels(color, alpha, is_multiplied)?, frames: 1 })
}

/// Colour matrices that libavif refuses.
fn is_unknown(planes: &Planes) -> bool {
    match planes.matrix {
        0 => matches!(planes.shift, Some((1, _))),
        8 | 16 | 17 => !planes.is_full,
        matrix => matches!(matrix, 3 | 10 | 11 | 13 | 14) || matrix > 17,
    }
}

fn pixels(color: Planes, alpha: Option<Planes>, is_multiplied: bool) -> Result<Pixels> {
    let (w, h) = (color.w, color.h);
    if is_unknown(&color) {
        return broken("Conversion from YUV failed: Reformat failed");
    }
    if color.shift.is_none() && alpha.is_none() {
        let gray = to_rgb_slowly(&color)?;
        return Ok(Pixels::Gray(Image { w, h, data: gray.into_iter().map(|[v, ..]| v).collect() }));
    }
    // libyuv takes pictures of 10 bits only with transparency.
    let is_deep = alpha.is_some() && color.depth == 10 && color.shift.is_some();
    let rgb = match factors(&color) {
        Some(factors) if color.depth == 8 || is_deep => to_rgb(&color, factors),
        Some(factors) => to_rgb(&color.to_8_bits(), factors),
        None => to_rgb_slowly(&color)?,
    };
    let Some(alpha) = alpha else { return Ok(Pixels::Rgb(Image { w, h, data: rgb })) };
    if (alpha.w, alpha.h) != (w, h) {
        return broken("Failed to decode frame 0: Color and alpha planes size mismatch");
    }
    let max = (1i32 << alpha.depth) - 1;
    let is_shifted = factors(&color).is_some() && color.shift.is_some();
    let opacity = alpha.planes[0].iter().map(|v| {
        let mut v = i32::from(*v);
        if !alpha.is_full {
            // libavif's `avifLimitedToFull`
            let (low, high) = (16 << (alpha.depth - 8), 235 << (alpha.depth - 8));
            v = (((v - low) * max + (high - low) / 2) / (high - low)).clamp(0, max);
        }
        if alpha.depth == 8 {
            v as u8
        } else if is_shifted {
            (v >> (alpha.depth - 8)).min(255) as u8
        } else {
            (0.5 + v as f32 / max as f32 * 255.0) as u8
        }
    });
    let whole = |[r, g, b]: [u8; 3], a: u8| {
        if !is_multiplied {
            return [r, g, b, a];
        }
        // libyuv's `ARGBUnattenuate`
        let factor = if a == 0 { 0 } else { (0x10000 / u32::from(a)).min(0xffff) };
        let divided = |v: u8| ((u32::from(v) * 0x0101 * factor) >> 16).min(255) as u8;
        [divided(r), divided(g), divided(b), a]
    };
    let data = rgb.into_iter().zip(opacity).map(|(rgb, a)| whole(rgb, a)).collect();
    Ok(Pixels::Rgba(Image { w, h, data }))
}

/// The orientation of Exif that turns the picture as the file asks for.
pub fn orientation(data: &[u8]) -> Option<u8> {
    let file = items(data, top(data, b"meta")?).ok()?;
    let item = file.items.get(&file.primary)?;
    let first = |kind| item.property(kind).and_then(|data| data.first());
    let angle = first(b"irot").map_or(0, |angle| angle & 3);
    let axis = first(b"imir").map(|axis| axis & 1);
    Some(match (angle, axis) {
        (0, None) => 1,
        (0, Some(0)) => 4,
        (0, Some(_)) => 2,
        (1, None) => 8,
        (1, Some(0)) => 5,
        (1, Some(_)) => 7,
        (2, None) => 3,
        (2, Some(0)) => 2,
        (2, Some(_)) => 4,
        (_, None) => 6,
        (_, Some(0)) => 7,
        (_, Some(_)) => 5,
    })
}

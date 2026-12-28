//! Pictures in a drawing.

use imgops::Image;
use pictures::{Pixels as Opened, divide_alpha, multiply_alpha};

use super::{Canvas, Surface};
use crate::draw::{Picture, Pixels, dib_size};
use crate::read::Reader;
use crate::shape::{Matrix, Point, Rect};
use crate::{Error, Result};

/// Windows keeps clear pictures with colours that are multiplied by their
/// alpha. `None` if this is no such picture.
fn clear_dib(header: &[u8], bits: &[u8]) -> Result<Option<Canvas>> {
    if header.len() < 40 {
        return Ok(None);
    }
    let reader = Reader(header);
    let is_plain = reader.u32(0)? >= 40 && reader.u16(14)? == 32 && matches!(reader.u32(16)?, 0 | 3 | 6);
    if !is_plain || reader.i32(4)? <= 0 || reader.i32(8)? == 0 {
        return Ok(None);
    }
    let (w, h) = dib_size(header)?;
    let pixels = bits.get(..w * h * 4).ok_or(Error::Limit("the pixels of a picture are cut off"))?;
    let mut out = Canvas::new(w, h, [0; 4]);
    for (i, row) in pixels.chunks_exact(w * 4).enumerate() {
        let y = if reader.i32(8)? > 0 { h - 1 - i } else { i };
        for (to, [blue, green, red, alpha]) in out.row_mut(y).iter_mut().zip(row.as_chunks().0) {
            *to = divide_alpha([*red, *green, *blue, *alpha]);
        }
    }
    Ok(Some(out))
}

fn dib(header: &[u8], bits: &[u8], has_alpha: bool) -> Result<Canvas> {
    if has_alpha && let Some(image) = clear_dib(header, bits)? {
        return Ok(image);
    }
    let start = 14 + header.len();
    let mut file = Vec::with_capacity(start + bits.len());
    file.extend_from_slice(b"BM");
    file.extend_from_slice(&((start + bits.len()) as u32).to_le_bytes());
    file.extend_from_slice(&[0; 4]);
    file.extend_from_slice(&(start as u32).to_le_bytes());
    file.extend_from_slice(header);
    file.extend_from_slice(bits);
    let opened = pictures::open(&file).map_err(|_| Error::Malformed("a picture cannot be read"))?;
    if let Opened::Rgba(mut image) = opened.pixels {
        if !has_alpha {
            image.data.iter_mut().for_each(|pixel| pixel[3] = 255);
        }
        return Ok(image);
    }
    let image = opened.pixels.to_rgb();
    let data = image.data.iter().map(|[red, green, blue]| [*red, *green, *blue, 255]).collect();
    Ok(Image::from_vec(image.w, image.h, data))
}

/// The part of a picture that is shown, and where. `None` if that is nothing.
pub fn cropped(picture: &Picture) -> Result<Option<(Canvas, [Point; 4])>> {
    let image = match &picture.pixels {
        Pixels::Dib { header, bits, has_alpha } => &dib(header, bits, *has_alpha)?,
        Pixels::Ready(image) => &**image,
    };
    let (mut image, corners) = match &picture.source {
        None => (image.clone(), picture.corners),
        Some(source) => match crop(image, source) {
            Some((image, part)) => (image, part_of(&picture.corners, &part)),
            None => return Ok(None),
        },
    };
    if picture.alpha < 255 {
        let part = u32::from(picture.alpha);
        image.data.iter_mut().for_each(|pixel| pixel[3] = (u32::from(pixel[3]) * part / 255) as u8);
    }
    Ok(Some((image, corners)))
}

/// Cuts out what `source` and the picture share, and says which part of
/// `source` that is. Negative sizes turn the picture over.
fn crop(image: &Canvas, source: &Rect) -> Option<(Canvas, Rect)> {
    let (w, h) = (source.width(), source.height());
    if w.abs() <= 1e-9 || h.abs() <= 1e-9 {
        return None;
    }
    let sorted = source.sorted();
    let (left, top) = (sorted.left.floor().max(0.0), sorted.top.floor().max(0.0));
    let (right, bottom) = (sorted.right.ceil().min(image.w as f64), sorted.bottom.ceil().min(image.h as f64));
    if right <= left || bottom <= top {
        return None;
    }
    let across = [(left - source.left) / w, (right - source.left) / w];
    let down = [(top - source.top) / h, (bottom - source.top) / h];
    let part = Rect::new(across[0], down[0], across[1], down[1]).sorted();
    let part = Rect::new(part.left.max(0.0), part.top.max(0.0), part.right.min(1.0), part.bottom.min(1.0));
    let mut out = Canvas::new((right - left) as usize, (bottom - top) as usize, [0; 4]);
    for y in 0..out.h {
        let from = &image.row(top as usize + if h < 0.0 { out.h - 1 - y } else { y })[left as usize..right as usize];
        let to = out.row_mut(y);
        to.copy_from_slice(from);
        if w < 0.0 {
            to.reverse();
        }
    }
    Some((out, part))
}

/// The corners of a part of the place where a picture is.
fn part_of([first, second, _, fourth]: &[Point; 4], part: &Rect) -> [Point; 4] {
    let across = [second[0] - first[0], second[1] - first[1]];
    let down = [fourth[0] - first[0], fourth[1] - first[1]];
    part.corners().map(|[u, v]| [0, 1].map(|i| first[i] + across[i] * u + down[i] * v))
}

/// Where the first corner is, and the ways to the second and the fourth.
pub fn placed(corners: &[Point; 4], matrix: &Matrix) -> [Point; 3] {
    let [first, second, _, fourth] = corners.map(|point| matrix.point(point));
    [first, [second[0] - first[0], second[1] - first[1]], [fourth[0] - first[0], fourth[1] - first[1]]]
}

/// Draws a picture on an empty layer.
pub fn draw(image: &Canvas, corners: [Point; 4], matrix: &Matrix, stretch_mode: u32, layer: &mut Surface<[u8; 4]>) {
    let [first, across, down] = placed(&corners, matrix);
    let determinant = across[0] * down[1] - across[1] * down[0];
    if determinant.abs() < 1e-9 {
        return;
    }
    let (x0, x1) = (down[1] / determinant, -down[0] / determinant);
    let (y0, y1) = (-across[1] / determinant, across[0] / determinant);
    let (w, h) = (image.w as f64, image.h as f64);
    let map =
        [x0 * w, x1 * w, -(x0 * first[0] + x1 * first[1]) * w, y0 * h, y1 * h, -(y0 * first[0] + y1 * first[1]) * h];
    if stretch_mode == 4 {
        smooth(image, &map, layer);
    } else {
        nearest(image, &map, layer);
    }
}

/// Runs for each pixel of a layer the place that it is taken from.
fn copy(image: &Canvas, layer: &mut Surface<[u8; 4]>, mut place: impl FnMut(usize, usize) -> Option<(usize, usize)>) {
    for y in 0..layer.image.h {
        let mut touched: Option<(usize, usize)> = None;
        for (x, out) in layer.image.row_mut(y).iter_mut().enumerate() {
            if let Some((from_x, from_y)) = place(x, y) {
                *out = image.row(from_y)[from_x];
                touched = Some((touched.map_or(x, |(first, _)| first), x + 1));
            }
        }
        if let Some((left, right)) = touched {
            layer.touch(y, left, right);
        }
    }
}

/// `Image.transform` with `NEAREST`: which sums it uses depends on the map.
fn nearest(image: &Canvas, map: &[f64; 6], layer: &mut Surface<[u8; 4]>) {
    let (w, h) = (layer.image.w, layer.image.h);
    let inside = |v: f64, size: usize| (v >= 0.0 && v < size as f64).then_some(v as usize);
    if map[1] == 0.0 && map[3] == 0.0 {
        let places = |start: f64, step: f64, count: usize, size: usize| -> Vec<Option<usize>> {
            let mut at = start + step * 0.5;
            let next = |_| {
                let place = inside(at, size);
                at += step;
                place
            };
            (0..count).map(next).collect()
        };
        let across = places(map[2], map[0], w, image.w);
        let down = places(map[5], map[4], h, image.h);
        return copy(image, layer, |x, y| across[x].zip(down[y]));
    }
    let is_near = |x: usize, y: usize| {
        let (x, y) = (x as f64, y as f64);
        (x * map[0] + y * map[1] + map[2]).abs() < 32768.0 && (x * map[3] + y * map[4] + map[5]).abs() < 32768.0
    };
    if is_near(0, 0) && is_near(w, h) && is_near(0, h) && is_near(w, 0) {
        let fixed = |v: f64| (v * 65536.0 + 0.5).floor() as i64;
        let start = [map[2] + map[0] * 0.5 + map[1] * 0.5, map[5] + map[3] * 0.5 + map[4] * 0.5].map(fixed);
        let steps = [map[0], map[1], map[3], map[4]].map(fixed);
        let inside = |v: i64, size: usize| usize::try_from(v >> 16).ok().filter(|v| *v < size);
        return copy(image, layer, |x, y| {
            let (x, y) = (x as i64, y as i64);
            let from_x = inside(start[0] + x * steps[0] + y * steps[1], image.w);
            from_x.zip(inside(start[1] + x * steps[2] + y * steps[3], image.h))
        });
    }
    let mut start = [map[2] + map[1] * 0.5 + map[0] * 0.5, map[5] + map[4] * 0.5 + map[3] * 0.5];
    let (mut line, mut at) = (0, start);
    copy(image, layer, |_, y| {
        if y != line {
            start = [start[0] + map[1], start[1] + map[4]];
            (line, at) = (y, start);
        }
        let place = inside(at[0], image.w).zip(inside(at[1], image.h));
        at = [at[0] + map[0], at[1] + map[3]];
        place
    });
}

/// Pillow's curve through four values.
fn cubic([a, b, c, d]: [f64; 4], at: f64) -> f64 {
    let (p1, p2) = (b, c - a);
    let p3 = 2.0 * (a - b) + c - d;
    let p4 = -a + b - c + d;
    p1 + at * (p2 + at * (p3 + at * p4))
}

/// `Image.transform` with `BICUBIC`
pub fn smooth(image: &Canvas, map: &[f64; 6], layer: &mut Surface<[u8; 4]>) {
    let mut image = image.clone();
    image.data.iter_mut().for_each(|pixel| *pixel = multiply_alpha(*pixel));
    let (w, h) = (image.w as i64, image.h as i64);
    for y in 0..layer.image.h {
        let mut touched: Option<(usize, usize)> = None;
        for (x, out) in layer.image.row_mut(y).iter_mut().enumerate() {
            let (in_x, in_y) = (x as f64 + 0.5, y as f64 + 0.5);
            let from_x = map[0] * in_x + map[1] * in_y + map[2];
            let from_y = map[3] * in_x + map[4] * in_y + map[5];
            if !(from_x >= 0.0 && from_x < w as f64 && from_y >= 0.0 && from_y < h as f64) {
                continue;
            }
            let (from_x, from_y) = (from_x - 0.5, from_y - 0.5);
            let (part_x, part_y) = (from_x - from_x.floor(), from_y - from_y.floor());
            let (left, top) = (from_x.floor() as i64 - 1, from_y.floor() as i64 - 1);
            let columns = [0, 1, 2, 3].map(|i| (left + i).clamp(0, w - 1) as usize);
            let first = image.row(top.clamp(0, h - 1) as usize);
            // Lines outside of the picture are the same as the one before.
            let mut rows = [first; 4];
            for i in 1..4 {
                let row = top + i as i64;
                rows[i] = if (0..h).contains(&row) { image.row(row as usize) } else { rows[i - 1] };
            }
            let pixel = std::array::from_fn(|band| {
                let lines = rows.map(|row| cubic(columns.map(|x| f64::from(row[x][band])), part_x));
                cubic(lines, part_y) as u8
            });
            *out = divide_alpha(pixel);
            touched = Some((touched.map_or(x, |(first, _)| first), x + 1));
        }
        if let Some((left, right)) = touched {
            layer.touch(y, left, right);
        }
    }
}

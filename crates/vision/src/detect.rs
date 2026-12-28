//! Finds lines of text on images with PP-OCR's detectors: the port of
//! `TextDetectorONNX` in `model/ocr/pp_ocr_v6_onnx.py` and of
//! `model/ocr/db_postprocess.py`.

use std::path::Path;

use imgops::{Image, Rgb};

use crate::sample::resize_linear;
use crate::shapes::{self, Point, Quad, Rect};
use crate::{Input, Result, Session, Tensor};

const MEAN: [f64; 3] = [0.485, 0.456, 0.406];
const DEVIATION: [f64; 3] = [0.229, 0.224, 0.225];
/// Outlines of one image that are looked at.
const MAX_OUTLINES: usize = 1000;
/// The least height of a box on the map of the model.
const MIN_SIDE: f32 = 3.0;
const MAX_IMAGE_SIDE: usize = 4000;

/// How an image is prepared and what counts as text.
#[derive(Clone, Copy, Debug)]
pub struct Settings {
    /// The longest side at most, or the shortest at least.
    limit: Limit,
    /// The least probability of a pixel, and the least mean of a box.
    pixel: f32,
    least: f64,
    /// How much boxes grow, since the model marks only the core of the lines.
    growth: f64,
}

#[derive(Clone, Copy, Debug)]
enum Limit {
    Longest(usize),
    Shortest(usize),
}

/// For the lines of pages and tables.
pub const LINES: Settings = Settings { limit: Limit::Longest(960), pixel: 0.3, least: 0.5, growth: 1.5 };
/// For the bent text of seals.
/// For the lines in tables.
pub const TABLES: Settings = Settings { growth: 1.6, ..LINES };

pub const SEALS: Settings = Settings { limit: Limit::Shortest(736), pixel: 0.2, least: 0.6, growth: 0.5 };

/// The size that an image gets for the model.
fn model_size(settings: &Settings, w: usize, h: usize) -> (usize, usize) {
    let ratio = match settings.limit {
        Limit::Longest(limit) if w.max(h) > limit => limit as f64 / w.max(h) as f64,
        Limit::Shortest(limit) if w.min(h) < limit => limit as f64 / w.min(h) as f64,
        _ => 1.0,
    };
    let (mut w, mut h) = ((w as f64 * ratio) as usize, (h as f64 * ratio) as usize);
    if w.max(h) > MAX_IMAGE_SIDE {
        let ratio = MAX_IMAGE_SIDE as f64 / w.max(h) as f64;
        (w, h) = ((w as f64 * ratio) as usize, (h as f64 * ratio) as usize);
    }
    let whole = |side: usize| ((pyext::round0(side as f64 / 32.0) * 32.0) as usize).max(32);
    (whole(w), whole(h))
}

/// How probably each pixel belongs to text.
struct Map<'a> {
    w: usize,
    h: usize,
    values: &'a [f32],
}

impl Map<'_> {
    /// The mean within a polygon.
    fn mean(&self, polygon: &[Point]) -> f64 {
        let bound = |axis: usize, limit: usize| {
            let least = polygon.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min).floor();
            let most = polygon.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max).ceil();
            let within = |v: f32| (v as i64).clamp(0, limit as i64 - 1) as usize;
            (within(least), within(most))
        };
        let ((x0, x1), (y0, y1)) = (bound(0, self.w), bound(1, self.h));
        let (w, h) = (x1 - x0 + 1, y1 - y0 + 1);
        let local = polygon.iter().map(|p| [(p[0] - x0 as f32) as i32, (p[1] - y0 as f32) as i32]).collect();
        let mask = shapes::fill(w, h, local);
        let (mut sum, mut count) = (0.0, 0);
        for (y, row) in mask.chunks_exact(w).enumerate() {
            let values = &self.values[(y0 + y) * self.w + x0..][..w];
            for (value, _) in values.iter().zip(row).filter(|(_, on)| **on != 0) {
                sum += f64::from(*value);
                count += 1;
            }
        }
        if count > 0 { sum / f64::from(count) } else { 0.0 }
    }

    /// The place on the image of a place on the map.
    fn on_image(&self, [x, y]: Point, (w, h): (usize, usize)) -> Point {
        let place = |v: f32, own: usize, size: usize| {
            let size = size as f32;
            (v / own as f32 * size).round_ties_even().clamp(0.0, size)
        };
        [place(x, self.w, w), place(y, self.h, h)]
    }
}

/// Grows a polygon by as much as its area and length say. `None` if that
/// gives several.
fn grow(polygon: &[Point], growth: f64) -> Option<Vec<Point>> {
    let points: Vec<[f64; 2]> = polygon.iter().map(|p| p.map(f64::from)).collect();
    let sides = || points.iter().zip(points.iter().cycle().skip(1));
    // From the first point, so that the products are small.
    let [ox, _] = points[0];
    let twice: f64 = sides().map(|(a, b)| (a[0] - ox) * b[1] - (b[0] - ox) * a[1]).sum();
    let length: f64 = sides().map(|(a, b)| ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2)).sqrt()).sum();
    let whole: Vec<[i64; 2]> = polygon.iter().map(|p| p.map(|v| v as i64)).collect();
    let grown = clipper::grow(&whole, twice.abs() / 2.0 * growth / length);
    match <[_; 1]>::try_from(grown) {
        Ok([one]) => Some(one.iter().map(|p| p.map(|v| v as f32)).collect()),
        Err(_) => None,
    }
}

/// The boxes of the lines on a map. `by_outline` measures the text itself and
/// not the box around it.
fn quads(map: &Map, settings: &Settings, size: (usize, usize), by_outline: bool) -> Vec<Quad> {
    let mask: Vec<bool> = map.values.iter().map(|v| *v > settings.pixel).collect();
    let mut out = Vec::new();
    for outline in shapes::outlines(&mask, map.w, map.h).iter().take(MAX_OUTLINES) {
        let outline: Vec<Point> = outline.iter().map(|p| p.map(|v| v as f32)).collect();
        let rect = Rect::around(&outline);
        if rect.short_side() < MIN_SIDE {
            continue;
        }
        let quad = rect.quad();
        if settings.least > map.mean(if by_outline { &outline } else { &quad }) {
            continue;
        }
        let Some(grown) = grow(&quad, settings.growth) else { continue };
        let rect = Rect::around(&grown);
        if rect.short_side() < MIN_SIDE + 2.0 {
            continue;
        }
        out.extend(tidy(rect.quad().map(|p| map.on_image(p, size)), size));
    }
    out
}

/// The corners in order and on the image. `None` for very small boxes.
fn tidy(quad: Quad, (w, h): (usize, usize)) -> Option<Quad> {
    let mut by_x = quad.map(|p| p.map(|v| v as i16));
    by_x.sort_by_key(|p| p[0]);
    let [mut left, mut right] = [[by_x[0], by_x[1]], [by_x[2], by_x[3]]];
    left.sort_by_key(|p| p[1]);
    right.sort_by_key(|p| p[1]);
    let within = |[x, y]: [i16; 2]| {
        let limit = |v: i16, size: usize| f32::from(v).clamp(0.0, size as f32 - 1.0) as i16 as f32;
        [limit(x, w), limit(y, h)]
    };
    let quad = [left[0], right[0], right[1], left[1]].map(within);
    let is_large = |other: usize| shapes::distance(quad[0], quad[other]) as i32 > 3;
    (is_large(1) && is_large(3)).then_some(quad)
}

/// The outlines of bent lines on a map.
fn polygons(map: &Map, settings: &Settings, size: (usize, usize)) -> Vec<Vec<[i32; 2]>> {
    let mask: Vec<bool> = map.values.iter().map(|v| *v > settings.pixel).collect();
    let mut out = Vec::new();
    for outline in shapes::outlines(&mask, map.w, map.h).iter().take(MAX_OUTLINES) {
        let points = shapes::simplify(outline, 0.002 * shapes::length(outline));
        if points.len() < 4 {
            continue;
        }
        let points: Vec<Point> = points.iter().map(|p| p.map(|v| v as f32)).collect();
        if settings.least > map.mean(&points) {
            continue;
        }
        let Some(grown) = grow(&points, settings.growth).filter(|grown| !grown.is_empty()) else { continue };
        if Rect::around(&grown).short_side() < MIN_SIDE + 2.0 {
            continue;
        }
        let place = |p: &Point| {
            let [x, y] = map.on_image(*p, size);
            [x.min(size.0 as f32 - 1.0) as i32, y.min(size.1 as f32 - 1.0) as i32]
        };
        out.push(grown.iter().map(place).collect());
    }
    out
}

/// The lines on an image.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Lines {
    pub quads: Vec<Quad>,
    /// They only count by a second, more lenient measure.
    pub is_second: bool,
}

pub struct Model {
    session: Session,
    settings: Settings,
    input: &'static str,
}

impl Model {
    /// A model for the lines of tables.
    pub fn open_for_tables(path: &Path) -> Result<Self> {
        Ok(Self { settings: TABLES, ..Self::open(path)? })
    }

    /// A model for the lines of pages.
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { session: Session::open(path)?.on_any_card(), settings: LINES, input: "x" })
    }

    /// The model for the text of seals.
    pub fn open_for_seals(path: &Path) -> Result<Self> {
        Ok(Self { session: Session::open(path)?.on_any_card(), settings: SEALS, input: "image" })
    }

    fn map(&self, image: &Rgb) -> Result<(Tensor<f32>, usize, usize)> {
        let (w, h) = model_size(&self.settings, image.w, image.h);
        // The model takes blue first, and rounding depends on the order.
        let image = Image::from_vec(image.w, image.h, image.data.iter().map(|[r, g, b]| [*b, *g, *r]).collect());
        let small = resize_linear(&image, w, h);
        let mut input = Tensor::zeros(&[1, 3, h, w]);
        for (channel, plane) in input.data.chunks_exact_mut(w * h).enumerate() {
            let deviation = DEVIATION[channel] as f32;
            let (scale, mean) = ((1.0 / 255.0) as f32 / deviation, MEAN[channel] as f32 / deviation);
            for (value, pixel) in plane.iter_mut().zip(&small.data) {
                *value = f32::from(pixel[channel]) * scale - mean;
            }
        }
        let map = self.session.run(&[(self.input, Input::F32(&input))])?.f32(0);
        if map.shape != [1, 1, h, w] {
            return Err("the text detector gives a map of another size".into());
        }
        Ok((map, w, h))
    }

    /// The lines on an image. `looks_twice` measures the text more leniently
    /// if there are none.
    pub fn lines(&self, image: &Rgb, looks_twice: bool) -> Result<Lines> {
        if image.w == 0 || image.h == 0 {
            return Ok(Lines::default());
        }
        let (map, w, h) = self.map(image)?;
        let map = Map { w, h, values: &map.data };
        let quads = |by_outline: bool| quads(&map, &self.settings, (image.w, image.h), by_outline);
        let first = quads(false);
        if !first.is_empty() || !looks_twice {
            return Ok(Lines { quads: first, is_second: false });
        }
        let second = quads(true);
        Ok(Lines { is_second: !second.is_empty(), quads: second })
    }

    /// The outlines of bent lines.
    pub fn polygons(&self, image: &Rgb) -> Result<Vec<Vec<[i32; 2]>>> {
        let (map, w, h) = self.map(image)?;
        Ok(polygons(&Map { w, h, values: &map.data }, &self.settings, (image.w, image.h)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_for_the_model() {
        assert_eq!(model_size(&LINES, 1000, 300), (960, 288));
        assert_eq!(model_size(&LINES, 300, 20), (288, 32));
        assert_eq!(model_size(&SEALS, 100, 200), (736, 1472));
        assert_eq!(model_size(&SEALS, 100, 2000), (192, 4000));
    }

    #[test]
    fn finds_a_line() {
        let (w, h) = (64, 32);
        let mut values = vec![0.0; w * h];
        for y in 10..18 {
            values[y * w + 8..y * w + 50].fill(0.9);
        }
        let map = Map { w, h, values: &values };
        let found = quads(&map, &LINES, (128, 64), false);
        // `DBPostProcess` and `_filter_det_res` give the same.
        assert_eq!(found, [[[8.0, 10.0], [104.0, 10.0], [104.0, 40.0], [8.0, 40.0]]]);
    }
}

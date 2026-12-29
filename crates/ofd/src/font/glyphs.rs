//! The boxes around glyphs, with the exact extremes of their curves.

use std::cell::RefCell;
use std::collections::HashSet;

use ttf_parser::{GlyphId, OutlineBuilder, cff};

use super::{i16_at, u16_at};
use crate::geometry::{Affine, BBox, Point, union};

/// How deep glyphs may consist of others.
const MAX_DEPTH: usize = 60;

/// The box around what was drawn (`BoundsPen`).
#[derive(Default)]
struct Pen {
    bounds: Option<BBox>,
    at: Point,
}

impl Pen {
    fn add(&mut self, [x, y]: Point) -> BBox {
        let point = [x, y, x, y];
        *self.bounds.insert(self.bounds.map_or(point, |bounds| union(bounds, point)))
    }

    fn go(&mut self, to: Point) {
        self.add(to);
        self.at = to;
    }

    fn is_outside(bounds: BBox, [x, y]: Point) -> bool {
        !(bounds[0] <= x && x <= bounds[2] && bounds[1] <= y && y <= bounds[3])
    }

    fn quadratic(&mut self, by: Point, to: Point) {
        let bounds = self.add(to);
        if Self::is_outside(bounds, by) {
            let b = [0, 1].map(|i| (by[i] - self.at[i]) * 2.0);
            let a = [0, 1].map(|i| to[i] - self.at[i] - b[i]);
            for i in 0..2 {
                let t = -b[i] / (a[i] * 2.0);
                if a[i] * 2.0 != 0.0 && (0.0..1.0).contains(&t) {
                    self.add([0, 1].map(|i| a[i] * t * t + b[i] * t + self.at[i]));
                }
            }
        }
        self.at = to;
    }

    fn cubic(&mut self, first: Point, second: Point, to: Point) {
        let bounds = self.add(to);
        if Self::is_outside(bounds, first) || Self::is_outside(bounds, second) {
            let d = self.at;
            let c = [0, 1].map(|i| (first[i] - d[i]) * 3.0);
            let b = [0, 1].map(|i| (second[i] - first[i]) * 3.0 - c[i]);
            let a = [0, 1].map(|i| to[i] - d[i] - c[i] - b[i]);
            for i in 0..2 {
                for t in roots(a[i] * 3.0, b[i] * 2.0, c[i]).into_iter().flatten() {
                    if (0.0..1.0).contains(&t) {
                        self.add([0, 1].map(|i| a[i] * t * t * t + b[i] * t * t + c[i] * t + d[i]));
                    }
                }
            }
        }
        self.at = to;
    }
}

/// Where `a x² + b x + c` is zero.
fn roots(a: f64, b: f64, c: f64) -> [Option<f64>; 2] {
    if a.abs() < f64::EPSILON {
        return [(b.abs() >= f64::EPSILON).then_some(-c / b), None];
    }
    let square = b * b - 4.0 * a * c;
    if square < 0.0 {
        return [None, None];
    }
    let root = square.sqrt();
    [Some((-b + root) / 2.0 / a), Some((-b - root) / 2.0 / a)]
}

fn point(x: f32, y: f32) -> Point {
    [f64::from(x), f64::from(y)]
}

impl OutlineBuilder for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.go(point(x, y));
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.go(point(x, y));
    }

    fn quad_to(&mut self, x1: f32, y1: f32, x: f32, y: f32) {
        self.quadratic(point(x1, y1), point(x, y));
    }

    fn curve_to(&mut self, x1: f32, y1: f32, x2: f32, y2: f32, x: f32, y: f32) {
        self.cubic(point(x1, y1), point(x2, y2), point(x, y));
    }

    fn close(&mut self) {}
}

/// The box of a glyph in a table `CFF `.
pub fn compact(data: &[u8], glyph: u32) -> Option<BBox> {
    let mut pen = Pen::default();
    let drawn = cff::Table::parse(data)?.outline(GlyphId(glyph.try_into().ok()?), &mut pen);
    // Outlines without an area are no mistake here.
    let is_whole = drawn.err().is_none_or(|e| format!("{e:?}") == "ZeroBBox");
    pen.bounds.filter(|_| is_whole)
}

/// The tables with outlines of TrueType.
pub struct TrueType<'a> {
    pub data: &'a [u8],
    pub starts: &'a [usize],
    pub metrics: &'a [(u16, i16)],
    pub count: u32,
    /// Damaged glyphs that were met before.
    pub damaged: &'a RefCell<HashSet<u32>>,
}

/// The points of a glyph with whether they are on the curve, by contour.
fn contours(data: &[u8], count: usize) -> Option<Vec<Vec<(Point, bool)>>> {
    let ends = (0..count).map(|i| u16_at(data, 2 * i).map(usize::from)).collect::<Option<Vec<_>>>()?;
    let total = ends.last()? + 1;
    let mut at = 2 * count + 2 + usize::from(u16_at(data, 2 * count)?);
    let mut flags = Vec::with_capacity(total);
    while flags.len() < total {
        let flag = *data.get(at)?;
        at += 1;
        let mut times = 1;
        if flag & 8 != 0 {
            times += usize::from(*data.get(at)?);
            at += 1;
        }
        flags.extend(std::iter::repeat_n(flag, times));
    }
    if flags.len() != total {
        return None;
    }
    let mut axis = |short: u8, same: u8| {
        let mut value = 0i64;
        let mut values = Vec::with_capacity(total);
        for flag in &flags {
            if flag & short != 0 {
                let step = i64::from(*data.get(at)?);
                value += if flag & same != 0 { step } else { -step };
                at += 1;
            } else if flag & same == 0 {
                value += i64::from(i16_at(data, at)?);
                at += 2;
            }
            values.push(value as f64);
        }
        Some(values)
    };
    let (xs, ys) = (axis(2, 16)?, axis(4, 32)?);
    let mut start = 0;
    let contour = |end: &usize| {
        let range = start..(end + 1).min(total);
        start = end + 1;
        // Python cannot draw an outline without points.
        (!range.is_empty()).then(|| range.map(|i| ([xs[i], ys[i]], flags[i] & 1 != 0)).collect())
    };
    ends.iter().map(contour).collect()
}

fn middle(a: Point, b: Point) -> Point {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

fn draw(points: &[(Point, bool)], pen: &mut Pen) {
    let on = points.iter().position(|(_, is_on)| *is_on);
    // From the first point on the curve, or one between the last and the first.
    let (start, first) = match on {
        Some(i) => (points[i].0, i + 1),
        None => (middle(points[points.len() - 1].0, points[0].0), 0),
    };
    pen.go(start);
    let rest = points[first..].iter().chain(&points[..first]);
    let last = points.len() - 1;
    let mut off: Option<Point> = None;
    for (i, (point, is_on)) in rest.enumerate() {
        match (off, is_on) {
            (None, true) if i == last => {}
            (None, true) => pen.go(*point),
            (Some(by), true) => {
                pen.quadratic(by, *point);
                off = None;
            }
            (None, false) => off = Some(*point),
            (Some(by), false) => {
                pen.quadratic(by, middle(by, *point));
                off = Some(*point);
            }
        }
    }
    if let Some(by) = off {
        pen.quadratic(by, start);
    }
}

impl TrueType<'_> {
    pub fn bounds(&self, glyph: u32) -> Option<BBox> {
        let data = self.of(glyph)?;
        let shift = match i16_at(data, 2) {
            Some(left) => f64::from(self.metrics.get(glyph as usize)?.1) - f64::from(left),
            None => 0.0,
        };
        let mut pen = Pen::default();
        self.draw(glyph, &Affine::moving(shift, 0.0), true, 0, &mut pen)?;
        pen.bounds
    }

    fn of(&self, glyph: u32) -> Option<&[u8]> {
        let i = glyph as usize;
        self.data.get(*self.starts.get(i)?..*self.starts.get(i + 1)?)
    }

    fn draw(&self, glyph: u32, by: &Affine, is_outer: bool, depth: usize, pen: &mut Pen) -> Option<()> {
        let data = self.of(glyph)?;
        if data.is_empty() {
            return Some(());
        }
        let count = i16_at(data, 0)?;
        let body = data.get(10..)?;
        if count == 0 {
            return Some(());
        }
        if count != -1 {
            for mut points in contours(body, usize::try_from(count).ok()?)? {
                points.iter_mut().for_each(|(point, _)| *point = by.apply(*point));
                draw(&points, pen);
            }
            return Some(());
        }
        if depth > MAX_DEPTH {
            return None;
        }
        // Only the points of a glyph itself are moved to where it begins.
        let by = if is_outer { &Affine::NONE } else { by };
        let (parts, is_whole) = parts(body, self.count);
        // Python fails when it reads a damaged glyph, but from then on draws the
        // parts before the mistake.
        if !is_whole && self.damaged.borrow_mut().insert(glyph) {
            return None;
        }
        for (part, own) in parts {
            let by = by.compose(&own?);
            if (part as usize) < self.starts.len() - 1 {
                self.draw(part, &by, false, depth + 1, pen)?;
            }
        }
        Some(())
    }
}

/// The glyphs that one consists of, and how each is moved. `None` for those that
/// are placed by their points, which cannot be drawn. And whether that is all,
/// or there is a mistake after them.
fn parts(data: &[u8], count: u32) -> (Vec<(u32, Option<Affine>)>, bool) {
    let mut out = Vec::new();
    let is_whole = read_parts(data, count, &mut out).is_some();
    (out, is_whole)
}

fn read_parts(data: &[u8], count: u32, out: &mut Vec<(u32, Option<Affine>)>) -> Option<()> {
    let mut at = 0;
    loop {
        let (flags, glyph) = (u16_at(data, at)?, u16_at(data, at + 2)?);
        at += 4;
        if u32::from(glyph) >= count {
            return None;
        }
        let has = |flag: u16| flags & flag != 0;
        let place = if has(1) {
            at += 4;
            [i16_at(data, at - 4)?, i16_at(data, at - 2)?]
        } else {
            at += 2;
            [at - 2, at - 1]
                .map(|i| data.get(i).map(|b| i16::from(*b as i8)))
                .into_iter()
                .collect::<Option<Vec<_>>>()?[..]
                .try_into()
                .ok()?
        };
        let mut scale = || {
            at += 2;
            i16_at(data, at - 2).map(|value| f64::from(value) / 16384.0)
        };
        let [a, b, c, d] = if has(8) {
            let scale = scale()?;
            [scale, 0.0, 0.0, scale]
        } else if has(0x40) {
            [scale()?, 0.0, 0.0, scale()?]
        } else if has(0x80) {
            [scale()?, scale()?, scale()?, scale()?]
        } else {
            [1.0, 0.0, 0.0, 1.0]
        };
        let own = Affine { a, b, c, d, e: f64::from(place[0]), f: f64::from(place[1]) };
        out.push((u32::from(glyph), has(2).then_some(own)));
        if !has(0x20) {
            if has(0x100) {
                u16_at(data, at)?;
            }
            return Some(());
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn curves() {
        let mut pen = Pen::default();
        pen.go([0.0, 0.0]);
        pen.quadratic([1.0, 2.0], [2.0, 0.0]);
        assert_eq!(pen.bounds, Some([0.0, 0.0, 2.0, 1.0]));
        pen.cubic([2.0, -4.0], [4.0, -4.0], [4.0, 0.0]);
        assert_eq!(pen.bounds, Some([0.0, -3.0, 4.0, 1.0]));
    }

    #[test]
    fn outlines_without_points_on_the_curve() {
        let mut pen = Pen::default();
        let points = [[0.0, 0.0], [4.0, 0.0], [4.0, 4.0], [0.0, 4.0]].map(|point| (point, false));
        draw(&points, &mut pen);
        assert_eq!((pen.bounds, pen.at), (Some([0.0, 0.0, 4.0, 4.0]), [0.0, 2.0]));
    }
}

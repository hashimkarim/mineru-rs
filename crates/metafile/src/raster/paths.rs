//! Shapes: Clipper finds what they cover, and Pillow's polygons fill it.

use std::collections::HashMap;
use std::collections::hash_map::Entry;

use clipper::{End, Polygon, Ring};
use pyext::{hypot, round0};

use super::pixels::over;
use super::surface::{Surface, whole};
use super::{Canvas, Mask};
use crate::draw::Shape;
use crate::limits::Flattening;
use crate::shape::{Cap, Fill, Join, Line, Matrix, Pen, Point, Rule, Segment, flatten, transform};
use crate::{Error, Result};

/// Clipper's whole numbers in a pixel.
const PARTS: f64 = 256.0;
const FARTHEST: f64 = (1_u64 << 61) as f64 / PARTS;

/// Clipper's points for a line, each different from the one before.
fn quantized(points: &[Point]) -> Result<Polygon> {
    let mut out = Polygon::with_capacity(points.len());
    for point in points {
        if point.iter().any(|v| v.abs() > FARTHEST) {
            return Err(Error::Limit("a place is too far away"));
        }
        let point = point.map(|v| round0(v * PARTS) as i64);
        if out.last() != Some(&point) {
            out.push(point);
        }
    }
    Ok(out)
}

/// The visible parts of a line.
fn dashed(line: &Line, dashes: &[f64]) -> Vec<Vec<Point>> {
    let points = &line.points;
    if points.len() < 2 {
        return Vec::new();
    }
    if dashes.is_empty() {
        return vec![points.clone()];
    }
    let mut pattern = dashes.iter().map(|v| v.max(0.5)).cycle();
    let mut left = pattern.next().unwrap_or(f64::INFINITY);
    let mut is_visible = true;
    let mut out: Vec<Vec<Point>> = Vec::new();
    let mut current: Vec<Point> = Vec::new();
    for [start, end] in points.array_windows() {
        let [dx, dy] = [end[0] - start[0], end[1] - start[1]];
        let length = hypot(dx, dy);
        if length <= 1e-9 {
            continue;
        }
        let at = |way: f64| [start[0] + dx * way / length, start[1] + dy * way / length];
        let mut done = 0.0;
        while done < length {
            let step = left.min(length - done);
            if is_visible && step > 0.0 {
                let first = at(done);
                if current.last() != Some(&first) {
                    current.push(first);
                }
                current.push(at(done + step));
            }
            done += step;
            left -= step;
            if left <= 1e-9 {
                if is_visible && !current.is_empty() {
                    out.push(std::mem::take(&mut current));
                }
                left = pattern.next().unwrap_or(f64::INFINITY);
                is_visible = !is_visible;
            }
        }
    }
    if !current.is_empty() {
        out.push(current);
    }
    // A closed line may be visible where it begins and ends.
    if line.is_closed
        && out.len() > 1
        && out[0].first() == points.first()
        && out.last().and_then(|last| last.last()) == points.last()
        && let Some(mut last) = out.pop()
    {
        last.pop();
        last.append(&mut out[0]);
        out[0] = last;
    }
    out
}

/// The lines of one of Windows' patterns, on the whole canvas.
fn hatch(number: u32, w: usize, h: usize) -> Mask {
    const SPACING: usize = 8;
    let mut out = Mask::new(w, h);
    let (wide, high) = (w as f64, h as f64);
    if matches!(number, 0 | 4 | 5) {
        (0..h + SPACING).step_by(SPACING).for_each(|y| out.line([0.0, y as f64], [wide, y as f64], 1, 255));
    }
    if matches!(number, 1 | 4 | 5) {
        (0..w + SPACING).step_by(SPACING).for_each(|x| out.line([x as f64, 0.0], [x as f64, high], 1, 255));
    }
    if matches!(number, 2 | 4) {
        for x in (0..w + 2 * h).step_by(SPACING).map(|x| x as f64 - high) {
            out.line([x, 0.0], [x + high, high], 1, 255);
        }
    }
    if matches!(number, 3 | 5) {
        for x in (0..w + 2 * h).step_by(SPACING).map(|x| x as f64) {
            out.line([x, 0.0], [x - high, high], 1, 255);
        }
    }
    out
}

/// Lays one colour over a layer where a mask, and a pattern if there is one,
/// let it through.
fn lay(layer: &mut Surface<[u8; 4]>, mask: &Mask, pattern: Option<&Mask>, color: [u8; 4]) {
    let area = mask.area;
    for y in area.top..area.bottom {
        let through = &mask.image.row(y)[area.left..area.right];
        let row = &mut layer.image.row_mut(y)[area.left..area.right];
        let pattern = pattern.map(|pattern| &pattern.image.row(y)[area.left..area.right]);
        for (x, (to, through)) in row.iter_mut().zip(through).enumerate() {
            if *through != 0 && pattern.is_none_or(|pattern| pattern[x] != 0) {
                *to = over(*to, color);
            }
        }
        layer.touch(y, area.left, area.right);
    }
}

/// Draws shapes, as long as they have not too many points.
#[derive(Default)]
pub struct Drawer {
    budget: Flattening,
}

impl Drawer {
    /// Outer rings are filled, and holes emptied again.
    fn paint(&mut self, rings: &[Ring], out: &mut Mask) -> Result<()> {
        for ring in rings {
            self.budget.charge_all(ring.points.len())?;
            if ring.points.len() >= 3 {
                let points: Vec<_> = ring.points.iter().map(|point| point.map(|v| whole(v as f64 / PARTS))).collect();
                out.polygon(&points, if ring.is_hole { 0 } else { 255 });
            }
        }
        Ok(())
    }

    fn cover(&mut self, lines: &[Line], rule: Rule, out: &mut Mask) -> Result<()> {
        let mut polygons = Vec::with_capacity(lines.len());
        for line in lines {
            let mut points = quantized(&line.points)?;
            if points.first() == points.last() {
                points.pop();
            }
            if points.len() >= 3 {
                polygons.push(points);
            }
        }
        if polygons.is_empty() {
            return Ok(());
        }
        let rings = clipper::union(&polygons, rule == Rule::NonZero);
        self.paint(&rings.ok_or(Error::Malformed("a shape cannot be resolved"))?, out)
    }

    /// Marks what a path covers.
    pub fn fill(&mut self, path: &[Segment], matrix: &Matrix, rule: Rule, out: &mut Mask) -> Result<()> {
        let lines = flatten(&transform(path, matrix), &mut self.budget)?;
        self.cover(&lines, rule, out)
    }

    /// Marks what a pen of this width covers.
    fn stroke(&mut self, lines: &[Line], shape: &Shape, width: f64, dashes: &[f64], out: &mut Mask) -> Result<()> {
        let pen = &shape.pen;
        let join = match pen.join {
            Join::Round => clipper::Join::Round,
            Join::Bevel => clipper::Join::Square,
            Join::Miter => clipper::Join::Miter,
        };
        // Holes in one line must not remove what others cover.
        let mut own = Mask::new(out.image.w, out.image.h);
        for line in lines {
            let is_closed = line.is_closed && dashes.is_empty();
            let end = match pen.cap {
                _ if is_closed => End::Closed,
                Cap::Round => End::Round,
                Cap::Square => End::Square,
                Cap::Flat => End::Butt,
            };
            for part in dashed(line, dashes) {
                let mut points = quantized(&part)?;
                if is_closed && points.len() > 1 && points.first() == points.last() {
                    points.pop();
                }
                if points.len() < if is_closed { 3 } else { 2 } {
                    continue;
                }
                let miter = shape.miter_limit.max(1.0);
                let rings = clipper::stroke(&points, (join, end), miter, PARTS * 0.1, width.max(1.0) * PARTS / 2.0);
                self.paint(&rings.ok_or(Error::Malformed("a line cannot be widened"))?, &mut own)?;
                let area = own.area;
                for y in area.top..area.bottom {
                    let from = &own.image.row(y)[area.left..area.right];
                    let to = &mut out.image.row_mut(y)[area.left..area.right];
                    to.iter_mut().zip(from).for_each(|(to, from)| *to |= from);
                    out.touch(y, area.left, area.right);
                }
                own.clear();
            }
        }
        Ok(())
    }

    /// Draws a shape on an empty layer.
    pub fn shape(
        &mut self,
        shape: &Shape,
        matrix: &Matrix,
        scale: usize,
        layer: &mut Surface<[u8; 4]>,
        hatches: &mut HashMap<u32, Mask>,
    ) -> Result<()> {
        let Canvas { w, h, .. } = layer.image;
        let lines = flatten(&transform(&shape.path, matrix), &mut self.budget)?;
        let brush = &shape.brush;
        if shape.is_filled && brush.fill != Fill::Null {
            let mut mask = Mask::new(w, h);
            self.cover(&lines, shape.rule, &mut mask)?;
            let pattern = (brush.fill == Fill::Hatch).then(|| match hatches.entry(brush.hatch) {
                Entry::Occupied(known) => &*known.into_mut(),
                Entry::Vacant(place) => &*place.insert(hatch(brush.hatch, w, h)),
            });
            lay(layer, &mask, pattern, brush.color.rgba());
        }
        if shape.is_stroked && !shape.pen.is_null {
            let Pen { width, is_cosmetic, dashes, color, .. } = &shape.pen;
            let size = (matrix.a.abs() + matrix.d.abs()) / 2.0;
            let width = if *is_cosmetic { width * scale as f64 } else { width * size.max(1e-9) };
            let width = width.min(w.max(h) as f64 * 2.0).max(1.0);
            let size = if *is_cosmetic { scale as f64 } else { size };
            let dashes: Vec<f64> = dashes.iter().map(|v| v * size).collect();
            let mut mask = Mask::new(w, h);
            self.stroke(&lines, shape, width, &dashes, &mut mask)?;
            lay(layer, &mask, None, color.rgba());
        }
        Ok(())
    }
}

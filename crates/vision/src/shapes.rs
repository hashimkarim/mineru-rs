//! Outlines, rectangles and perspective on images: the set-up in
//! `foundation/_image_numeric.py` of DocVortex around the functions of its core.

use docvortex_core::{image_drawing, image_numeric};
use imgops::{Image, Rgb};

use crate::sample::Pixel;

pub type Point = [f32; 2];
/// Top left, top right, bottom right, bottom left of what stands upright.
pub type Quad = [Point; 4];
/// By rows.
pub type Matrix = [f64; 9];
/// The first two rows of a matrix whose last one is 0, 0, 1.
pub type Affine = [[f64; 3]; 2];
/// Whole pixels: left, top, right, bottom.
pub type Pixels = [i64; 4];

/// The outlines of the parts of a mask.
pub fn outlines(mask: &[bool], w: usize, h: usize) -> Vec<Vec<[i32; 2]>> {
    trace(mask, w, h, false)
}

/// The outlines of the parts of a mask, without those of holes.
pub fn outer_outlines(mask: &[bool], w: usize, h: usize) -> Vec<Vec<[i32; 2]>> {
    trace(mask, w, h, true)
}

fn trace(mask: &[bool], w: usize, h: usize, is_outer: bool) -> Vec<Vec<[i32; 2]>> {
    let bytes: Vec<u8> = mask.iter().map(|on| u8::from(*on)).collect();
    image_numeric::contours(&bytes, w, h, is_outer).expect("the mask has this size")
}

/// The smallest rectangle around points.
#[derive(Clone, Copy, Debug)]
pub struct Rect {
    pub center: Point,
    pub size: [f32; 2],
    /// In degrees, from -90 up to 0.
    pub angle: f32,
}

impl Rect {
    pub fn around(points: &[Point]) -> Self {
        let [x, y, w, h, angle] = image_numeric::minimum_rectangle(&image_numeric::convex_hull(points));
        Self { center: [x, y], size: [w, h], angle }
    }

    pub fn short_side(&self) -> f32 {
        self.size[0].min(self.size[1])
    }

    /// The corners as the angle gives them.
    pub fn corners(&self) -> Quad {
        let radians = f64::from(self.angle) * std::f64::consts::PI / 180.0;
        let (b, a) = ((radians.cos() * 0.5) as f32, (radians.sin() * 0.5) as f32);
        let ([x, y], [w, h]) = (self.center, self.size);
        let (ah, aw, bh, bw) = (a * h, a * w, b * h, b * w);
        [[x - ah - bw, y + bh - aw], [x + ah - bw, y - bh - aw], [x + ah + bw, y - bh + aw], [x - ah + bw, y + bh + aw]]
    }

    /// The corners from the top left one clockwise.
    pub fn quad(&self) -> Quad {
        let mut corners = self.corners();
        corners.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let [l, m, r, s] = corners;
        let (top_left, bottom_left) = if m[1] > l[1] { (l, m) } else { (m, l) };
        let (top_right, bottom_right) = if s[1] > r[1] { (r, s) } else { (s, r) };
        [top_left, top_right, bottom_right, bottom_left]
    }
}

pub fn distance(a: Point, b: Point) -> f32 {
    let (x, y) = (a[0] - b[0], a[1] - b[1]);
    (x * x + y * y).sqrt()
}

/// The length of a closed outline.
pub fn length(outline: &[[i32; 2]]) -> f64 {
    if outline.len() < 2 {
        return 0.0;
    }
    let before = outline.iter().cycle().skip(outline.len() - 1);
    let side = |(a, b): (&[i32; 2], &[i32; 2])| f64::from(distance(a.map(|v| v as f32), b.map(|v| v as f32)));
    pyext::pairwise_sum(&outline.iter().zip(before).map(side).collect::<Vec<_>>())
}

/// A closed outline with fewer points that stays within `epsilon` of them
/// all (Douglas and Peucker).
pub fn simplify(outline: &[[i32; 2]], epsilon: f64) -> Vec<[i32; 2]> {
    let n = outline.len();
    if n == 0 {
        return Vec::new();
    }
    let less = |a: [i32; 2], b: [i32; 2]| [f64::from(a[0]) - f64::from(b[0]), f64::from(a[1]) - f64::from(b[1])];
    let dot = |a: [f64; 2], b: [f64; 2]| a[0] * b[0] + a[1] * b[1];
    let eps = epsilon * epsilon;
    // Two points far from each other to begin with.
    let (mut at, mut far, mut most) = (0, 0, 0.0);
    let mut start = outline[0];
    for _ in 0..3 {
        at = (at + far) % n;
        start = outline[at];
        at = (at + 1) % n;
        most = 0.0;
        for j in 1..n {
            let d = less(outline[at], start);
            at = (at + 1) % n;
            if dot(d, d) > most {
                (most, far) = (dot(d, d), j);
            }
        }
    }
    let (mut stack, mut out) = (Vec::new(), Vec::new());
    if most <= eps {
        out.push(start);
    } else {
        let right = (far + at) % n;
        stack.extend([(right, at), (at, right)]);
    }
    while let Some((left, right)) = stack.pop() {
        let (start, end) = (outline[left], outline[right]);
        let side = less(end, start);
        let long = dot(side, side);
        let (mut farthest, mut most) = (left, 0.0);
        let mut at = (left + 1) % n;
        while at != right {
            let from = less(outline[at], start);
            let along = dot(from, side);
            let d = if along < 0.0 {
                dot(from, from) * long
            } else if along > long {
                let to = less(outline[at], end);
                dot(to, to) * long
            } else {
                (from[1] * side[0] - from[0] * side[1]).powi(2)
            };
            if d > most {
                (most, farthest) = (d, at);
            }
            at = (at + 1) % n;
        }
        if most <= eps * long {
            out.push(start);
        } else {
            stack.extend([(farthest, right), (left, farthest)]);
        }
    }
    // Points that are nearly on the line between their neighbours go.
    let count = out.len();
    let mut kept = count;
    let mut at = count - 1;
    let mut next = || {
        let now = at;
        at = (at + 1) % count;
        now
    };
    let mut start = out[next()];
    let first = next();
    let (mut write, mut point) = (first, out[first]);
    let mut index = 0;
    while index < count && kept > 2 {
        let end = out[next()];
        let (side, from) = (less(end, start), less(point, start));
        let d = (from[0] * side[1] - from[1] * side[0]).abs();
        let is_near = d * d <= 0.5 * eps * dot(side, side);
        if is_near && side[0] != 0.0 && side[1] != 0.0 && dot(from, less(end, point)) >= 0.0 {
            kept -= 1;
            start = end;
            out[write] = end;
            write = (write + 1) % count;
            point = out[next()];
            index += 2;
            continue;
        }
        start = point;
        out[write] = point;
        write = (write + 1) % count;
        point = end;
        index += 1;
    }
    out.truncate(kept);
    out
}

/// Which pixels a polygon covers.
pub fn fill(w: usize, h: usize, polygon: Vec<[i32; 2]>) -> Vec<u8> {
    image_drawing::polygons(w, h, &[polygon], 1).expect("the mask is not too large")
}

/// The matrix that takes each corner of `from` to that of `to`.
pub fn perspective(from: &Quad, to: &Quad) -> Matrix {
    let mut rows = vec![vec![0.0; 8]; 8];
    let mut right = vec![0.0; 8];
    for (i, (a, b)) in from.iter().zip(to).enumerate() {
        let ([x, y], [u, v]) = (*a, *b);
        // The products are made in single precision.
        rows[i] = [x, y, 1.0, 0.0, 0.0, 0.0, -x * u, -y * u].map(f64::from).to_vec();
        rows[i + 4] = [0.0, 0.0, 0.0, x, y, 1.0, -x * v, -y * v].map(f64::from).to_vec();
        (right[i], right[i + 4]) = (f64::from(u), f64::from(v));
    }
    let mut out = [0.0; 9];
    if let Some(found) = image_numeric::linear_solve(&rows, &right) {
        out[..8].copy_from_slice(&found);
    }
    out[8] = 1.0;
    out
}

/// Turns by some degrees around a point.
pub fn rotation(center: [f64; 2], angle: f64) -> Affine {
    let radians = angle * std::f64::consts::PI / 180.0;
    let ([x, y], (sin, cos)) = (center, radians.sin_cos());
    [[cos, sin, (1.0 - cos) * x - sin * y], [-sin, cos, sin * x + (1.0 - cos) * y]]
}

/// Moves a point in single precision.
pub fn transform([x, y]: Point, matrix: &Affine) -> Point {
    matrix.map(|row| {
        let [a, b, c] = row.map(|v| v as f32);
        x.mul_add(a, y * b) + c
    })
}

pub fn multiply(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| (0..3).map(|k| a[i / 3 * 3 + k] * b[k * 3 + i % 3]).sum())
}

/// The inverse to the last bit as OpenBLAS computes it, since places that fall
/// just between two pixels are common. `None` if there is none.
pub fn invert(m: &Matrix) -> Option<Matrix> {
    let mut a: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|c| m[r * 3 + c]));
    let mut out: [[f64; 3]; 3] = std::array::from_fn(|r| std::array::from_fn(|c| f64::from(u8::from(r == c))));
    // Into a lower and an upper triangle.
    let mut scale = [0.0; 3];
    for i in 0..3 {
        let pivot = (i..3).reduce(|best, r| if a[r][i].abs() > a[best][i].abs() { r } else { best })?;
        if a[pivot][i] == 0.0 {
            return None;
        }
        a.swap(i, pivot);
        out.swap(i, pivot);
        scale[i] = 1.0 / a[i][i];
        for r in i + 1..3 {
            a[r][i] *= scale[i];
        }
        match i {
            0 => (1..3).for_each(|r| a[r][1] -= a[r][0] * a[0][1]),
            1 => {
                a[1][2] -= a[1][0] * a[0][2];
                a[2][2] -= a[2][0] * a[0][2] + a[2][1] * a[1][2];
            }
            _ => {}
        }
    }
    for c in 0..3 {
        let [mut x, mut y, mut z] = out.map(|row| row[c]);
        y -= a[1][0] * x;
        z -= a[2][1].mul_add(y, a[2][0] * x);
        z *= scale[2];
        y = (y - a[1][2] * z) * scale[1];
        x = (x - a[0][2] * z - a[0][1] * y) * scale[0];
        (out[0][c], out[1][c], out[2][c]) = (x, y, z);
    }
    Some(std::array::from_fn(|i| out[i / 3][i % 3]))
}

#[derive(Clone, Copy, Debug)]
pub enum Sampling {
    Nearest = 0,
    Linear = 1,
    Cubic = 2,
}

#[derive(Clone, Copy, Debug)]
pub enum Beyond {
    /// The nearest pixel of the image.
    Edge,
    Value(u8),
}

/// The image after `matrix`, which takes places on it to places on the result.
pub fn warp<P: Pixel>(
    image: &Image<P>,
    matrix: &Matrix,
    (w, h): (usize, usize),
    sampling: Sampling,
    beyond: Beyond,
) -> Image<P> {
    project(image, matrix, (w, h), sampling, beyond, false)
}

/// The same for a matrix without perspective.
pub fn warp_affine<P: Pixel>(
    image: &Image<P>,
    matrix: &Affine,
    size: (usize, usize),
    sampling: Sampling,
    beyond: Beyond,
) -> Image<P> {
    let [[a, b, c], [d, e, f]] = *matrix;
    project(image, &[a, b, c, d, e, f, 0.0, 0.0, 1.0], size, sampling, beyond, true)
}

fn project<P: Pixel>(
    image: &Image<P>,
    matrix: &Matrix,
    (w, h): (usize, usize),
    sampling: Sampling,
    beyond: Beyond,
    is_affine: bool,
) -> Image<P> {
    let inverse = invert(matrix).unwrap_or([0.0; 9]);
    let (is_edge, value) = match beyond {
        Beyond::Edge => (true, 0.0),
        Beyond::Value(value) => (false, f32::from(value)),
    };
    let bytes = image_numeric::warp(
        &P::to_bytes(&image.data),
        image.w,
        image.h,
        P::CHANNELS,
        P::DEPTH,
        w,
        h,
        sampling as u8,
        is_edge,
        value,
        &inverse,
        is_affine,
    );
    Image::from_vec(w, h, P::from_bytes(bytes.expect("the image is not empty")))
}

/// The pixels that a box touches, within an image of this size if one is given.
pub fn whole(b: &[f64; 4], within: Option<(usize, usize)>) -> Option<Pixels> {
    let mut out = [b[0].floor() as i64, b[1].floor() as i64, b[2].ceil() as i64, b[3].ceil() as i64];
    if let Some((w, h)) = within {
        out.iter_mut().zip([w, h, w, h]).for_each(|(v, most)| *v = (*v).clamp(0, most as i64));
    }
    (out[2] > out[0] && out[3] > out[1]).then_some(out)
}

/// Paints boxes white.
pub fn mask(image: &mut Rgb, boxes: &[[f64; 4]]) {
    for bbox in boxes {
        let Some([x0, y0, x1, y1]) = whole(bbox, Some((image.w, image.h))) else { continue };
        (y0..y1).for_each(|y| image.row_mut(y as usize)[x0 as usize..x1 as usize].fill([255; 3]));
    }
}

/// A crop that is this much higher than wide is turned for reading.
pub const UPRIGHT_RATIO: f64 = 1.5;

/// What a quadrilateral covers, made level. `None` if that is less than a
/// pixel.
pub fn cut<P: Pixel>(image: &Image<P>, quad: &Quad) -> Option<Image<P>> {
    level_size(quad)?;
    let distinct = |axis: usize| {
        let mut values = quad.map(|p| p[axis]);
        values.sort_by(f32::total_cmp);
        1 + values.windows(2).filter(|pair| pair[0] != pair[1]).count()
    };
    if distinct(0) == 2 && distinct(1) == 2 {
        let least = |axis: usize| quad.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min) as usize;
        let most = |axis: usize| quad.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max) as usize;
        let part = image.crop(least(0), least(1), most(0), most(1));
        if part.w > 0 && part.h > 0 {
            return Some(part);
        }
    }
    cut_warped(image, quad)
}

/// The same, always by sampling, even where whole pixels could be copied.
pub fn cut_warped<P: Pixel>(image: &Image<P>, quad: &Quad) -> Option<Image<P>> {
    let (w, h) = level_size(quad)?;
    let (right, bottom) = (w as f32, h as f32);
    let level = [[0.0, 0.0], [right, 0.0], [right, bottom], [0.0, bottom]];
    Some(warp(image, &perspective(quad, &level), (w, h), Sampling::Cubic, Beyond::Edge))
}

fn level_size([a, b, c, d]: &Quad) -> Option<(usize, usize)> {
    let w = distance(*a, *b).max(distance(*c, *d)) as usize;
    let h = distance(*a, *d).max(distance(*b, *c)) as usize;
    (w > 0 && h > 0).then_some((w, h))
}

/// Turns the crop of an upright line so that it can be read.
pub fn lay_down<P: Copy>(line: Image<P>, is_clockwise: bool) -> Image<P> {
    if line.w > 0 && line.h as f64 / line.w as f64 >= UPRIGHT_RATIO {
        line.rot90(if is_clockwise { -1 } else { 1 })
    } else {
        line
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn perspective_and_back() {
        let from = [[10.0, 12.0], [90.0, 8.0], [95.0, 40.0], [7.0, 44.0]];
        let to = [[0.0, 0.0], [80.0, 0.0], [80.0, 32.0], [0.0, 32.0]];
        let matrix = perspective(&from, &to);
        let unit = multiply(&matrix, &invert(&matrix).unwrap());
        let is_near = |(i, v): (usize, &f64)| (v - f64::from(u8::from(i % 4 == 0))).abs() < 1e-9;
        assert!(unit.iter().enumerate().all(is_near), "{unit:?}");
        assert!(invert(&[0.0; 9]).is_none());
    }
}

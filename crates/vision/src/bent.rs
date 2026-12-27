//! Cuts bent lines of text, as on seals, out of an image and makes them
//! level: `seal_crop.py` and `seal_det_warp.py` of `mineru/model/ocr`, which
//! come from PaddleOCR.

use std::f64::consts::PI;

use imgops::Rgb;

use crate::shapes::{self, Beyond, Point, Quad, Rect, Sampling, distance, perspective};

type Place = [f64; 2];

/// An outline that fills this much of the rectangle around it is not bent.
const STRAIGHT: f64 = 0.7;
/// Parts per long side of a bent line.
const PARTS: usize = 15;
/// A side of fewer points is cut out without being bent back.
const LEAST_POINTS: usize = 10;

fn minus(a: Place, b: Place) -> Place {
    [a[0] - b[0], a[1] - b[1]]
}

fn norm([x, y]: Place) -> f64 {
    (x * x + y * y).sqrt()
}

fn cross([ax, ay]: [i64; 2], [bx, by]: [i64; 2]) -> i64 {
    ax * by - ay * bx
}

/// Whether the outline does not touch or cross itself.
fn is_simple(outline: &[[i32; 2]]) -> bool {
    let mut points: Vec<[i64; 2]> = outline.iter().map(|p| p.map(i64::from)).collect();
    points.dedup();
    while points.len() > 1 && points.first() == points.last() {
        points.pop();
    }
    let n = points.len();
    if n < 3 {
        return false;
    }
    let from = |a: [i64; 2], b: [i64; 2]| [b[0] - a[0], b[1] - a[1]];
    let side = |a, b, c| cross(from(a, b), from(a, c)).signum();
    let is_within =
        |a: [i64; 2], b: [i64; 2], c: [i64; 2]| (0..2).all(|i| a[i].min(b[i]) <= c[i] && c[i] <= a[i].max(b[i]));
    let meets = |a, b, c, d| {
        let (at_c, at_d, at_a, at_b) = (side(a, b, c), side(a, b, d), side(c, d, a), side(c, d, b));
        (at_c != at_d && at_a != at_b)
            || (at_c == 0 && is_within(a, b, c))
            || (at_d == 0 && is_within(a, b, d))
            || (at_a == 0 && is_within(c, d, a))
            || (at_b == 0 && is_within(c, d, b))
    };
    let edge = |i: usize| (points[i], points[(i + 1) % n]);
    (0..n).all(|i| {
        let (a, b) = edge(i);
        let (_, next) = edge((i + 1) % n);
        // The next edge must not lead back along this one.
        let ([x, y], [u, v]) = (from(a, b), from(b, next));
        let turns_back = side(a, b, next) == 0 && x * u + y * v < 0;
        let apart = (i + 2..n).filter(|j| (j + 1) % n != i);
        !turns_back && apart.map(edge).all(|(c, d)| !meets(a, b, c, d))
    })
}

/// Twice the area, positive in one direction of turning.
fn doubled_area(polygon: &[Place]) -> f64 {
    let next = polygon.iter().cycle().skip(1);
    polygon.iter().zip(next).map(|(a, b)| a[0] * b[1] - a[1] * b[0]).sum()
}

/// The part of a polygon inside a convex quadrilateral. Parts that hang
/// together by edges without area are fine for measuring.
fn clip(polygon: Vec<Place>, frame: &[Place; 4]) -> Vec<Place> {
    let turn = doubled_area(frame).signum();
    (0..4).fold(polygon, |polygon, i| {
        let (a, b) = (frame[i], frame[(i + 1) % 4]);
        let ([x, y], depth) = (minus(b, a), |p: Place| minus(p, a));
        let depth = |p: Place| {
            let [u, v] = depth(p);
            turn * (x * v - y * u)
        };
        let mut kept = Vec::with_capacity(polygon.len() + 2);
        for (p, q) in polygon.iter().zip(polygon.iter().cycle().skip(1)) {
            let (at_p, at_q) = (depth(*p), depth(*q));
            if at_p >= 0.0 {
                kept.push(*p);
            }
            if (at_p > 0.0 && at_q < 0.0) || (at_p < 0.0 && at_q > 0.0) {
                let share = at_p / (at_p - at_q);
                kept.push([p[0] + (q[0] - p[0]) * share, p[1] + (q[1] - p[1]) * share]);
            }
        }
        kept
    })
}

/// How much an outline and the rectangle around it have in common.
fn likeness(outline: &[[i32; 2]], frame: &Quad) -> f64 {
    let area = |polygon: &[Place]| doubled_area(polygon).abs() / 2.0;
    let outline: Vec<Place> = outline.iter().map(|p| p.map(f64::from)).collect();
    let frame = frame.map(|p| p.map(f64::from));
    let sum = area(&outline) + area(&frame);
    let shared = area(&clip(outline, &frame));
    shared / (sum - shared + 1e-10)
}

/// Joins points that are close together.
fn thin(outline: &[[i32; 2]]) -> Vec<[i32; 2]> {
    let line: Vec<Place> = outline.iter().map(|p| p.map(f64::from)).collect();
    let steps: Vec<f64> = line.windows(2).map(|p| norm(minus(p[1], p[0]))).collect();
    let near = 0.9 * (steps.iter().sum::<f64>() / (steps.len() as f64 + 1e-8));
    let mut groups = vec![vec![line[0]]];
    for (step, point) in steps.iter().zip(&line[1..]) {
        match groups.last_mut() {
            Some(group) if *step < near => group.push(*point),
            _ => groups.push(vec![*point]),
        }
    }
    if norm(minus(line[0], line[line.len() - 1])) < near {
        // The last group belongs to the first; a single one gives nothing.
        let last = groups.pop().unwrap_or_default();
        let Some(first) = groups.first_mut() else { return Vec::new() };
        first.extend(last);
    }
    let middle =
        |group: Vec<Place>| [0, 1].map(|axis| (group.iter().map(|p| p[axis]).sum::<f64>() / group.len() as f64) as i32);
    groups.into_iter().map(middle).collect()
}

fn angle(a: Place, b: Place) -> f64 {
    let unit = |v: Place| v.map(|c| c / (norm(v) + 1e-8));
    let (a, b) = (unit(a), unit(b));
    (a[0] * b[0] + a[1] * b[1]).clamp(-1.0, 1.0).acos()
}

/// Which two edges are the ends of a line; an edge has the index of its first
/// point.
fn ends(points: &[Place]) -> [usize; 2] {
    let n = points.len();
    let edges: Vec<Place> = (0..n).map(|i| minus(points[(i + 1) % n], points[i])).collect();
    if n == 4 {
        let slope = |i: usize| (edges[i][1] / (edges[i][0] + 1e-8)).abs();
        let (level, upright) =
            if slope(0) + slope(2) < slope(1) + slope(3) { ([0, 2], [3, 1]) } else { ([3, 1], [0, 2]) };
        let length = |pair: [usize; 2]| norm(edges[pair[0]]) + norm(edges[pair[1]]);
        return if length(upright) > length(level) * 2.0 { level } else { upright };
    }
    let mut center = [0, 1].map(|axis| points.iter().map(|p| p[axis]).sum::<f64>());
    center = center.map(|sum| sum / n as f64);
    let far: Vec<f64> =
        (0..n).map(|i| norm(minus(points[(i + 1) % n], center)).max(norm(minus(points[i], center)))).collect();
    let farthest = far.iter().copied().fold(0.0, f64::max);
    let score = |i: usize| {
        let (before, after) = (edges[(i + n - 1) % n], edges[(i + 1) % n]);
        let bends = (angle(edges[i], before) + angle(edges[i], after)) / PI;
        let is_opposite = n.is_multiple_of(2) && (i == n / 2 - 1 || i == n - 1);
        0.5 * bends
            + 0.15 * (angle(before, after) / PI)
            + 0.35 * (far[i] / farthest)
            + 0.1 * f64::from(u8::from(is_opposite))
    };
    let scores: Vec<f64> = (0..n).map(score).collect();
    // Ends that lie opposite each other are likelier.
    let bell = |i: usize| {
        let x = (i as f64 / (n - 4) as f64 - 0.5) / 0.5;
        1.0 / ((2.0 * PI).sqrt() * 0.5) * (-(x * x) / 2.0).exp()
    };
    let bells: Vec<f64> = (0..n - 3).map(bell).collect();
    let highest = bells.iter().copied().fold(0.0, f64::max);
    let mut best = (f64::NEG_INFINITY, [0, 0]);
    for head in 0..n {
        for (gap, bell) in bells.iter().enumerate() {
            let tail = (head + gap + 2) % n;
            let total = scores[head] + scores[tail] * (bell / highest) * 0.3;
            if total > best.0 {
                best = (total, [head, tail]);
            }
        }
    }
    let [head, tail] = best.1;
    if (head + 1) % n > (tail + 1) % n { [tail, head] } else { [head, tail] }
}

/// Points at equal distances along a line.
fn resample(line: &[Place]) -> Vec<Place> {
    let steps: Vec<f64> = line.windows(2).map(|p| norm(minus(p[1], p[0]))).collect();
    let mut so_far = vec![0.0];
    for step in &steps {
        so_far.push(so_far[so_far.len() - 1] + step);
    }
    let part = so_far[steps.len()] / (PARTS as f64 + 1e-8);
    let mut out = vec![line[0]];
    let mut at = 0;
    for i in 1..PARTS {
        let length = i as f64 * part;
        while at < steps.len() && length >= so_far[at + 1] {
            at += 1;
        }
        if at >= steps.len() {
            break;
        }
        let share = (length - so_far[at]) / steps[at];
        let [x, y] = minus(line[at + 1], line[at]);
        out.push([line[at][0] + x * share, line[at][1] + y * share]);
    }
    out.push(line[line.len() - 1]);
    out
}

/// Where the points of a bent line, forth along the top and back along the
/// bottom, lie once it is level. `is_single`: in single precision.
fn level(points: &[Place], is_single: bool) -> Vec<Place> {
    let r = |v: f64| if is_single { f64::from(v as f32) } else { v };
    // NumPy squares single numbers with `powf`, which is not always the nearest
    // number. The compiler must not see the 2 and multiply instead.
    let square = |v: f64| if is_single { f64::from((v as f32).powf(std::hint::black_box(2.0))) } else { v * v };
    let apart = |a: Place, b: Place| {
        let [x, y] = minus(a, b).map(r).map(square);
        r(r(x + y).sqrt())
    };
    let n = points.len();
    let steps: Vec<f64> = points.windows(2).map(|p| apart(p[1], p[0])).collect();
    let heights: Vec<f64> = (0..n / 2).map(|i| apart(points[i], points[n - 1 - i])).collect();
    let mean = if is_single {
        f64::from(pyext::mean_f32(&heights.iter().map(|v| *v as f32).collect::<Vec<_>>()))
    } else {
        pyext::mean(&heights)
    };
    let height = pyext::round0(mean);
    let mut along = vec![0.0];
    for i in 0..n / 2 - 1 {
        let step = r(r(steps[i] + steps[steps.len() - 1 - i]) / 2.0);
        along.push(r(along[i] + step));
    }
    let middle = [along[n / 2 - 1] / 2.0, height / 2.0];
    let top = along.iter().map(|x| [*x, 0.0]);
    let bottom = along.iter().rev().map(|x| [*x, height]);
    top.chain(bottom).map(|p| minus(p, middle)).collect()
}

fn single(p: Place) -> Point {
    p.map(|v| v as f32)
}

fn project(image: &Rgb, from: &Quad, w: f32, h: f32) -> Option<Rgb> {
    let size = (w as usize, h as usize);
    let to = [[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]];
    let matrix = perspective(from, &to);
    (size.0 > 0 && size.1 > 0).then(|| shapes::warp(image, &matrix, size, Sampling::Linear, Beyond::Value(0)))
}

/// Bends a line back piece by piece. `None` if a piece has no pixels.
fn unbend(image: &Rgb, points: &[Point]) -> Option<Rgb> {
    let extent = |axis: usize| {
        let values = || points.iter().map(|p| p[axis]);
        values().fold(f32::NEG_INFINITY, f32::max) as i64 - values().fold(f32::INFINITY, f32::min) as i64
    };
    let (w, h) = (extent(0), extent(1));
    if w == 0 {
        return None;
    }
    let is_level = h as f64 / w as f64 <= 1.5;
    let mut points: Vec<Place> = points.iter().map(|p| p.map(f64::from)).collect();
    let flat: Vec<Point> = if is_level {
        level(&points, false).into_iter().map(single).collect()
    } else {
        points.rotate_left(1);
        let turned = |[x, y]: Place| [y, image.h as f64 - x - 1.0].map(|v| f64::from(v as f32));
        let turned: Vec<Place> = points.iter().copied().map(turned).collect();
        level(&turned, true).into_iter().map(|[x, y]| single([-y, x])).collect()
    };
    let n = points.len();
    let piece = |i: usize| {
        let corners = [i, i + 1, n - 2 - i, n - 1 - i];
        let (from, to) = (corners.map(|c| single(points[c])), corners.map(|c| flat[c]));
        let (along, across) = if is_level { (0, 1) } else { (1, 0) };
        project(image, &from, (to[1][along] - to[0][along]).abs(), (to[3][across] - to[0][across]).abs())
    };
    let pieces: Vec<Rgb> = (0..n / 2 - 1).map(piece).collect::<Option<_>>()?;
    let mut out = Rgb::new(pieces.iter().map(|p| p.w).sum(), pieces.iter().map(|p| p.h).max()?, [0; 3]);
    let mut left = 0;
    for piece in &pieces {
        for y in 0..piece.h {
            out.row_mut(y)[left..left + piece.w].copy_from_slice(piece.row(y));
        }
        left += piece.w;
    }
    Some(if is_level { out } else { out.rot90(3) })
}

/// What lies in the upright box around points.
fn box_around(image: &Rgb, points: &[Point]) -> Rgb {
    let bound = |axis: usize, most: usize, pick: fn(f32, f32) -> f32| {
        let value = points.iter().map(|p| p[axis]).reduce(pick).unwrap_or_default();
        (value as i64).clamp(0, most as i64 - 1) as usize
    };
    let (w, h) = (image.w, image.h);
    image.crop(bound(0, w, f32::min), bound(1, h, f32::min), bound(0, w, f32::max), bound(1, h, f32::max))
}

/// The line of text within an outline, made level. `None` if it has no
/// pixels.
pub fn cut(image: &Rgb, outline: &[[i32; 2]]) -> Option<Rgb> {
    let corners: Vec<Point> = outline.iter().map(|p| p.map(|v| v as f32)).collect();
    let frame = Rect::around(&corners).quad();
    let straight = shapes::lay_down(shapes::cut_warped(image, &frame)?, false);
    if !is_simple(outline) || likeness(outline, &frame) >= STRAIGHT {
        return Some(straight);
    }
    let points = thin(outline);
    let mut distinct = points.clone();
    distinct.sort_unstable();
    distinct.dedup();
    if distinct.len() < 4 {
        return Some(straight);
    }
    let points: Vec<Place> = points.iter().map(|p| p.map(f64::from)).collect();
    let n = points.len();
    let [head, tail] = ends(&points).map(|edge| (edge + 1) % n);
    let tail = if tail == 0 { n } else { tail };
    let side = |from: usize, to: usize| resample(&(from..to).map(|i| points[i % n]).collect::<Vec<_>>());
    let (mut top, mut bottom) = (side(head, tail), side(tail, head + n));
    let height = |line: &[Place]| line.iter().map(|p| p[1]).sum::<f64>() / line.len() as f64;
    if height(&top) - height(&bottom) > 0.0 {
        std::mem::swap(&mut top, &mut bottom);
    }
    let around: Vec<Point> = top.into_iter().chain(bottom).map(single).collect();
    let cut = if around.len() >= LEAST_POINTS && around.len().is_multiple_of(2) {
        unbend(image, &around).unwrap_or_else(|| box_around(image, &around))
    } else if let [a, b, c, d] = around[..] {
        let (w, h) = (distance(a, b).max(distance(c, d)), distance(a, d).max(distance(b, c)));
        project(image, &[a, b, c, d], w.trunc(), h.trunc())?
    } else {
        box_around(image, &around)
    };
    (cut.w > 0 && cut.h > 0).then_some(cut)
}

/// The order in which lines are read: from the top down.
pub fn order(outlines: &[Vec<[i32; 2]>]) -> Vec<usize> {
    let tops: Vec<f64> = outlines.iter().map(|o| o.iter().map(|p| p[1]).min().map_or(0.0, f64::from)).collect();
    pyext::argsort(&tops)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn outlines_that_cross_themselves() {
        assert!(is_simple(&[[0, 0], [10, 0], [10, 10], [0, 10]]));
        assert!(is_simple(&[[0, 0], [5, 0], [10, 0], [10, 10], [0, 10], [0, 10]]));
        assert!(!is_simple(&[[0, 0], [10, 10], [10, 0], [0, 10]]));
        assert!(!is_simple(&[[0, 0], [10, 0], [5, 0], [5, 9]]));
        assert!(!is_simple(&[[0, 0], [10, 0], [10, 10], [5, 0], [0, 10]]));
        assert!(!is_simple(&[[0, 0], [10, 0], [20, 0]]));
    }

    #[test]
    fn shares_of_a_corner() {
        let corner = [[0, 0], [10, 0], [10, 2], [2, 2], [2, 10], [0, 10]];
        let frame = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];
        assert!((likeness(&corner, &frame) - 0.36).abs() < 1e-9);
        let half = [[5.0, 0.0], [10.0, 0.0], [10.0, 10.0], [5.0, 10.0]];
        assert!((likeness(&corner, &half) - 10.0 / 76.0).abs() < 1e-9);
    }
}

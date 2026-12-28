//! Straightens the pictures of pages that were turned or photographed at an
//! angle: the port of `backend/analysis/pdf/rectify.py`.

use imgops::Rgb;
use vision::layout::{Label, Quad, Shape};
use vision::shapes::{Beyond, Matrix, Sampling, warp};

/// The model must be this certain of how a page is bent.
const MIN_CERTAINTY: f64 = 0.9;
/// Degrees from which a page counts as turned, sheared or tilted.
const MIN_DEGREES: f64 = 2.0;
const MIN_DEPTH: f64 = 0.15;
const MAX_TILT: f64 = 1.5;
const MAX_SIDE: f64 = 4096.0;
/// Regions this level need no straightening.
const LEVEL_DEGREES: f64 = 0.5;
/// Shorter edges, in shares of the page, say little about angles.
const MIN_EDGE: f64 = 0.08;
const MIN_PERSPECTIVE: f64 = 1.0;

const UNIT: Matrix = [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0];

/// The product with the rounding of OpenBLAS.
fn product(a: &Matrix, b: &Matrix) -> Matrix {
    std::array::from_fn(|i| (0..3).fold(0.0, |sum, k| a[i / 3 * 3 + k].mul_add(b[k * 3 + i % 3], sum)))
}

/// The inverse as LAPACK's `gesv` finds it: columns of the factors from left
/// to right, each value less one sum of products.
fn inverse(m: &Matrix) -> Option<Matrix> {
    let (mut a, mut b) = (*m, UNIT);
    for j in 0..3 {
        for i in 1..3 {
            let sum = (0..i.min(j)).fold(0.0, |sum, k| sum + a[i * 3 + k] * a[k * 3 + j]);
            a[i * 3 + j] -= sum;
        }
        let pivot = (j..3).rev().max_by(|p, q| a[p * 3 + j].abs().total_cmp(&a[q * 3 + j].abs()))?;
        if a[pivot * 3 + j] == 0.0 {
            return None;
        }
        if pivot != j {
            (0..3).for_each(|c| {
                a.swap(j * 3 + c, pivot * 3 + c);
                b.swap(j * 3 + c, pivot * 3 + c);
            });
        }
        let inverse = 1.0 / a[j * 3 + j];
        (j + 1..3).for_each(|i| a[i * 3 + j] *= inverse);
    }
    for c in 0..3 {
        for i in 0..3 {
            for k in i + 1..3 {
                b[k * 3 + c] = (-b[i * 3 + c]).mul_add(a[k * 3 + i], b[k * 3 + c]);
            }
        }
        for i in (0..3).rev() {
            b[i * 3 + c] *= 1.0 / a[i * 3 + i];
            for k in 0..i {
                b[k * 3 + c] -= b[i * 3 + c] * a[k * 3 + i];
            }
        }
    }
    Some(b)
}

fn diagonal(x: f64, y: f64) -> Matrix {
    [x, 0.0, 0.0, 0.0, y, 0.0, 0.0, 0.0, 1.0]
}

fn shift(x: f64, y: f64) -> Matrix {
    [1.0, 0.0, x, 0.0, 1.0, y, 0.0, 0.0, 1.0]
}

/// Where the corners of a region come to lie; `None` if one lies behind the
/// viewer.
pub fn place(quad: &Quad, m: &Matrix) -> Option<Quad> {
    let mut out = *quad;
    for (to, [x, y]) in out.iter_mut().zip(quad) {
        let [u, v, w] = std::array::from_fn(|i| y.mul_add(m[i * 3 + 1], x * m[i * 3]) + m[i * 3 + 2]);
        *to = [u / w, v / w];
        if !(w > 1e-6 && w.is_finite() && to.iter().all(|v| v.is_finite())) {
            return None;
        }
    }
    Some(out)
}

/// The quarter turns in an angle, and what is left.
fn quarters(degrees: f64) -> (i32, f64) {
    let n = pyext::round0(degrees / 90.0);
    ((n as i64).rem_euclid(4) as i32, degrees - 90.0 * n)
}

/// The largest angle by which a tilt turns the edges of a page.
fn keystone((w, h): (f64, f64), x: f64, y: f64) -> f64 {
    (x.abs() * h / (2.0 * w)).atan().max((y.abs() * w / (2.0 * h)).atan()).to_degrees()
}

/// Tilts, turns and shears a page around its middle.
fn homography((w, h): (f64, f64), [turn, _, shear, mut x, mut y]: [f64; 5]) -> Option<Matrix> {
    let side = w.max(h);
    let mut m = UNIT;
    if x.abs().max(y.abs()) <= MAX_TILT {
        let half = 0.5 * (x.abs() + y.abs());
        if 1.0 - half < MIN_DEPTH {
            let factor = (1.0 - MIN_DEPTH) / half;
            (x, y) = (x * factor, y * factor);
        }
        (m[6], m[7]) = (x / side, y / side);
    }
    let (s, c) = turn.to_radians().sin_cos();
    m = product(&[c, -s, 0.0, s, c, 0.0, 0.0, 0.0, 1.0], &m);
    m = product(&[1.0, shear.to_radians().tan(), 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], &m);
    if m.iter().zip(&UNIT).all(|(a, b)| (a - b).abs() <= 1e-8 + 1e-5 * b.abs()) {
        return None;
    }
    let (out_w, out_h) = if quarters(turn).0 % 2 == 1 { (h, w) } else { (w, h) };
    let from_square = diagonal(1.0 / (side / out_w), 1.0 / (side / out_h));
    let back = shift(side / 2.0, side / 2.0);
    let center = shift(-side / 2.0, -side / 2.0);
    let whole = product(&product(&from_square, &back), &m);
    Some(product(&product(&whole, &center), &diagonal(side / w, side / h)))
}

/// What to do with a page.
struct Plan {
    homography: Option<Matrix>,
    /// Quarter turns counter-clockwise, if the homography cannot be used.
    turns: i32,
    /// The page is sheared, but neither turned nor tilted.
    is_only_sheared: bool,
}

fn plan(size: (f64, f64), bend: [f64; 5]) -> Option<Plan> {
    let [turn, certainty, shear, x, y] = bend;
    if certainty < MIN_CERTAINTY {
        return None;
    }
    let (n, rest) = quarters(turn);
    let turns = (-n).rem_euclid(4);
    let is_turned = rest.abs() >= MIN_DEGREES || keystone(size, x, y) >= MIN_DEGREES;
    if (is_turned || shear.abs() >= MIN_DEGREES)
        && let Some(matrix) = homography(size, bend)
    {
        return Some(Plan { homography: Some(matrix), turns, is_only_sheared: !is_turned });
    }
    (n != 0).then_some(Plan { homography: None, turns, is_only_sheared: false })
}

type Edge = [f64; 2];

fn edges(quad: &Quad) -> [Edge; 4] {
    std::array::from_fn(|i| [quad[(i + 1) % 4][0] - quad[i][0], quad[(i + 1) % 4][1] - quad[i][1]])
}

fn length([x, y]: Edge) -> f64 {
    (x * x + y * y).sqrt()
}

/// The mean angle, in degrees, between edges and the nearer axis.
fn tilt(edges: impl IntoIterator<Item = (Edge, f64)>) -> f64 {
    let (mut sum, mut weight) = (0.0, 0.0);
    for ([x, y], w) in edges {
        let (x, y) = (x.abs(), y.abs());
        sum += x.min(y).atan2(x.max(y)) * w;
        weight += w;
    }
    (sum / weight).to_degrees()
}

fn area(quad: &Quad) -> f64 {
    let sum: f64 = (0..4).map(|i| quad[i][0] * quad[(i + 1) % 4][1] - quad[i][1] * quad[(i + 1) % 4][0]).sum();
    0.5 * sum.abs()
}

/// Whether regions that are level would be so no more.
fn skews(pairs: &[(Quad, Quad)], (w, h): (f64, f64), is_only_sheared: bool) -> bool {
    let all: Vec<(Edge, Edge, f64)> = pairs
        .iter()
        .flat_map(|(old, new)| edges(old).into_iter().zip(edges(new)))
        .map(|(old, new)| (old, new, length(old)))
        .collect();
    let before = tilt(all.iter().map(|(old, _, w)| (*old, *w)));
    if before > LEVEL_DEGREES || tilt(all.iter().map(|(_, new, w)| (*new, *w))) <= before {
        return false;
    }
    if is_only_sheared {
        // A shear leaves level lines as they are, so upright ones decide.
        let is_upright = |(old, new, _): &&(Edge, Edge, f64)| {
            new[1].abs() > new[0].abs() && length([old[0] / w, old[1] / h]) >= MIN_EDGE
        };
        let upright: Vec<_> = all.iter().filter(is_upright).collect();
        if !upright.is_empty() {
            let after = tilt(upright.iter().map(|(_, new, w)| (*new, *w)));
            return after >= tilt(upright.iter().map(|(old, _, w)| (*old, *w)));
        }
    }
    true
}

/// A weaker change where it makes the regions more level than the whole one.
fn weaker((w, h): (f64, f64), full: &Matrix, turns: i32, shape: &Shape) -> Option<Matrix> {
    if shape.corners().count() < 2 || keystone((w, h), full[6] * w, full[7] * h) < MIN_PERSPECTIVE {
        return None;
    }
    // Pictures need not stand as the page does, and formulas are in the text.
    let counts = |label: Label| {
        use Label::*;
        !matches!(label, Image | Chart | HeaderImage | FooterImage | Seal | InlineFormula)
    };
    let quads: Vec<&Quad> = shape.corners().filter(|(label, _)| counts(*label)).map(|(_, quad)| quad).collect();
    let span = |edge: Edge| length([edge[0] / w, edge[1] / h]);
    let long: Vec<[bool; 4]> = quads.iter().map(|q| edges(q).map(|e| span(e) >= MIN_EDGE)).collect();
    let with_long = quads.iter().zip(&long).filter(|(_, long)| long.contains(&true));
    let centers: Vec<[f64; 2]> = with_long
        .map(|(q, _)| [q.iter().map(|p| p[0]).sum::<f64>() / 4.0 / w, q.iter().map(|p| p[1]).sum::<f64>() / 4.0 / h])
        .collect();
    let spread = |axis: usize| {
        let values = || centers.iter().map(|c| c[axis]);
        values().fold(f64::NEG_INFINITY, f64::max) - values().fold(f64::INFINITY, f64::min)
    };
    if centers.len() < 2 || spread(0).max(spread(1)) < 0.25 {
        return None;
    }
    let tilt_of = |place: &dyn Fn(&Quad) -> Option<Quad>| {
        let mut all = Vec::new();
        for (quad, long) in quads.iter().zip(&long) {
            let Some(new) = place(quad) else { return f64::INFINITY };
            let pairs = edges(&new).into_iter().zip(edges(quad)).zip(long);
            all.extend(pairs.filter(|(_, long)| **long).map(|((new, old), _)| (new, span(old))));
        }
        tilt(all)
    };
    let angle = tilt_of(&|q| place(q, full));
    if !angle.is_finite() || angle < MIN_PERSPECTIVE {
        return None;
    }
    let upright = homography((w, h), [f64::from(90 * (-turns).rem_euclid(4)), 1.0, 0.0, 0.0, 0.0]).unwrap_or(UNIT);
    let half: Matrix = std::array::from_fn(|i| (upright[i] + full[i]) * 0.5);
    let best = tilt_of(&|q| Some(*q)).min(angle);
    let reduced = tilt_of(&|q| place(q, &half));
    if !(reduced < 0.8 * best && best - reduced > 0.1) {
        return None;
    }
    if reduced >= MIN_PERSPECTIVE {
        // Without the tilt, but the same around the middle of the page.
        let center = if turns % 2 == 1 { [h / 2.0, w / 2.0, 1.0] } else { [w / 2.0, h / 2.0, 1.0] };
        let tilt = [half[6], half[7], half[8] - 1.0];
        let affine: Matrix = std::array::from_fn(|i| half[i] - center[i / 3] * tilt[i % 3]);
        let linear = tilt_of(&|q| place(q, &affine));
        if linear < best && reduced >= 0.8 * linear {
            return Some(affine);
        }
    }
    Some(half)
}

/// A change of the page with the size of the new image, and how much larger
/// its text is.
struct Frame {
    matrix: Matrix,
    size: (usize, usize),
    scale: f64,
}

/// Moves and enlarges the changed page so that the image holds it. `None` if
/// it should not be changed so.
fn frame((w, h): (f64, f64), matrix: &Matrix, shape: &Shape, is_only_sheared: bool) -> Option<Frame> {
    let side = w.max(h);
    let corners = place(&[[0.0, 0.0], [w, 0.0], [w, h], [0.0, h]], matrix)?;
    let least = |axis: usize| corners.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
    let most = |axis: usize| corners.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
    let (left, top) = (least(0), least(1));
    let (new_w, new_h) = (most(0) - left, most(1) - top);
    if new_w.min(new_h) < 2.0 || new_w.max(new_h) > 2.5 * side {
        return None;
    }
    let mut scale: f64 = 1.0;
    let pairs = shape.corners().filter_map(|(_, quad)| Some((*quad, place(quad, matrix)?)));
    let pairs: Vec<(Quad, Quad)> = pairs.filter(|(old, new)| area(old) > 0.0 && area(new) > 0.0).collect();
    if !pairs.is_empty() {
        if skews(&pairs, (w, h), is_only_sheared) {
            return None;
        }
        let ratios: Vec<f64> = pairs.iter().map(|(old, new)| (area(old) / area(new)).sqrt()).collect();
        let ratio = pyext::median(&ratios);
        if ratio > 1.05 {
            scale = ratio.min(1.5);
        }
    }
    let longest = MAX_SIDE.min(pyext::round0(side * 1.5).max(2400.0));
    scale = scale.min(longest / new_w.max(new_h));
    let pixels = |length: f64| pyext::round0(length * scale).max(2.0) as usize;
    let to_frame = [scale, 0.0, -left * scale, 0.0, scale, -top * scale, 0.0, 0.0, 1.0];
    Some(Frame { matrix: product(&to_frame, matrix), size: (pixels(new_w), pixels(new_h)), scale })
}

/// A page made straight.
pub struct Straight {
    pub image: Rgb,
    /// Pixels per point.
    pub scale: f64,
    /// From pixels of the old image to those of the new one.
    pub matrix: Matrix,
    /// From shares of the new page to shares of the old one, by rows.
    pub to_source: [[f64; 3]; 3],
    /// It was bent, and not only turned by right angles.
    pub is_bent: bool,
}

/// Straightens a page that the layout model found to be turned or bent.
pub fn straighten(page: &Rgb, scale: f64, shape: &Shape) -> Option<Straight> {
    let size = (page.w as f64, page.h as f64);
    let (w, h) = size;
    let plan = plan(size, shape.bend?)?;
    let framed = plan.homography.and_then(|full| {
        let whole = frame(size, &full, shape, plan.is_only_sheared)?;
        let weak = weaker(size, &full, plan.turns, shape);
        Some(weak.and_then(|weak| frame(size, &weak, shape, plan.is_only_sheared)).unwrap_or(whole))
    });
    let is_bent = framed.is_some();
    let (image, matrix, scale) = match framed {
        Some(Frame { matrix, size, scale: more }) => {
            // Pixels are at their middles.
            let sampled = product(&product(&shift(-0.5, -0.5), &matrix), &shift(0.5, 0.5));
            (warp(page, &sampled, size, Sampling::Linear, Beyond::Value(255)), matrix, scale * more)
        }
        None => {
            let matrix = match plan.turns {
                1 => [0.0, 1.0, 0.0, -1.0, 0.0, w, 0.0, 0.0, 1.0],
                2 => [-1.0, 0.0, w, 0.0, -1.0, h, 0.0, 0.0, 1.0],
                3 => [0.0, -1.0, h, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0],
                _ => return None,
            };
            (page.rot90(plan.turns), matrix, scale)
        }
    };
    let back = product(&diagonal(1.0 / w, 1.0 / h), &inverse(&matrix)?);
    let back = product(&back, &diagonal(image.w as f64, image.h as f64));
    let to_source = std::array::from_fn(|r| std::array::from_fn(|c| back[r * 3 + c]));
    Some(Straight { image, scale, matrix, to_source, is_bent })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inverse_undoes_a_homography() {
        let m = homography((1700.0, 2200.0), [3.0, 1.0, 0.5, 0.05, -0.02]).unwrap();
        let unit = product(&m, &inverse(&m).unwrap());
        assert!(unit.iter().zip(&UNIT).all(|(a, b)| (a - b).abs() < 1e-9), "{unit:?}");
    }

    #[test]
    fn quarter_turns() {
        assert_eq!(quarters(91.0), (1, 1.0));
        assert_eq!(quarters(-92.0), (3, -2.0));
        assert!(plan((100.0, 200.0), [1.0, 1.0, 0.0, 0.0, 0.0]).is_none());
        assert_eq!(plan((100.0, 200.0), [90.5, 0.95, 0.0, 0.0, 0.0]).unwrap().turns, 3);
    }
}

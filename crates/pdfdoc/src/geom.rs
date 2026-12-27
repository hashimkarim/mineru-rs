//! Boxes, matrices and the turn from PDF coordinates to those of the page as
//! it is seen, with the origin at the top left.

/// Left, top, right, bottom.
pub type BBox = [f64; 4];
pub type Point = (f64, f64);
/// `x' = a x + c y + e`, `y' = b x + d y + f`.
pub type Matrix = [f64; 6];

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// The visible part of a page in PDF coordinates (left, bottom, right, top)
/// and how it is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Frame {
    pub bbox: BBox,
    pub rotation: i32,
}

impl Frame {
    pub fn new(bbox: [f64; 4], rotation: i32) -> Self {
        let [x0, y0, x1, y1] = bbox;
        Self { bbox: [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)], rotation }
    }

    pub fn size(&self) -> [f64; 2] {
        let (w, h) = (self.bbox[2] - self.bbox[0], self.bbox[3] - self.bbox[1]);
        if matches!(self.rotation, 90 | 270) { [h, w] } else { [w, h] }
    }

    pub fn point(&self, (x, y): Point) -> Point {
        let [left, bottom, right, top] = self.bbox;
        match self.rotation {
            90 => (y - bottom, x - left),
            180 => (right - x, y - bottom),
            270 => (top - y, right - x),
            _ => (x - left, top - y),
        }
    }

    /// A box of PDF coordinates as it is seen.
    pub fn visual(&self, bbox: BBox) -> BBox {
        turned(bbox, |p| self.point(p))
    }

    /// The part of a visual box on the page, `None` if nothing is left.
    pub fn clamp(&self, bbox: BBox) -> Option<BBox> {
        let [w, h] = self.size();
        solid([bbox[0].max(0.0), bbox[1].max(0.0), bbox[2].min(w), bbox[3].min(h)])
    }
}

pub fn bounds(points: impl IntoIterator<Item = Point>) -> BBox {
    points.into_iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |b, (x, y)| {
        [
            if x < b[0] { x } else { b[0] },
            if y < b[1] { y } else { b[1] },
            if x > b[2] { x } else { b[2] },
            if y > b[3] { y } else { b[3] },
        ]
    })
}

pub fn corners(b: BBox) -> [Point; 4] {
    [(b[0], b[1]), (b[0], b[3]), (b[2], b[1]), (b[2], b[3])]
}

pub fn turned(bbox: BBox, turn: impl Fn(Point) -> Point) -> BBox {
    bounds(corners(bbox).map(turn))
}

pub fn finite(points: &[Point]) -> bool {
    points.iter().all(|p| p.0.is_finite() && p.1.is_finite())
}

/// The box if it covers anything.
pub fn solid(b: BBox) -> Option<BBox> {
    (b[2] > b[0] && b[3] > b[1]).then_some(b)
}

pub fn intersect(a: BBox, b: BBox) -> BBox {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}

pub fn area(b: BBox) -> f64 {
    (b[2] - b[0]) * (b[3] - b[1])
}

/// `first`, then `second`.
pub fn multiply(first: &Matrix, second: &Matrix) -> Matrix {
    let [a1, b1, c1, d1, e1, f1] = *first;
    let [a2, b2, c2, d2, e2, f2] = *second;
    [
        a1 * a2 + b1 * c2,
        a1 * b2 + b1 * d2,
        c1 * a2 + d1 * c2,
        c1 * b2 + d1 * d2,
        e1 * a2 + f1 * c2 + e2,
        e1 * b2 + f1 * d2 + f2,
    ]
}

pub fn apply((x, y): Point, m: &Matrix) -> Point {
    (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5])
}

/// From top to bottom, then from left to right.
pub fn reading_order(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    let key = |b: &BBox| [b[1], b[0], b[3], b[2]];
    key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
}

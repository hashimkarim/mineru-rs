//! Points, boxes and transformations on a page, in millimetres: the port of
//! `geometry.py`.

pub use blocks::block::BBox;

pub type Point = [f64; 2];

/// `x' = a x + c y + e`, `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Affine {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Affine {
    pub const NONE: Self = Self { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

    pub fn apply(&self, [x, y]: Point) -> Point {
        [self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f]
    }

    /// What does `inner` first, then this.
    pub fn compose(&self, inner: &Self) -> Self {
        Self {
            a: self.a * inner.a + self.c * inner.b,
            b: self.b * inner.a + self.d * inner.b,
            c: self.a * inner.c + self.c * inner.d,
            d: self.b * inner.c + self.d * inner.d,
            e: self.a * inner.e + self.c * inner.f + self.e,
            f: self.b * inner.e + self.d * inner.f + self.f,
        }
    }

    pub fn moving(x: f64, y: f64) -> Self {
        Self { e: x, f: y, ..Self::NONE }
    }

    pub fn turning(degrees: f64) -> Self {
        let (sine, cosine) = (degrees.to_radians().sin(), degrees.to_radians().cos());
        Self { a: cosine, b: sine, c: -sine, d: cosine, e: 0.0, f: 0.0 }
    }

    /// `None` if these are not six numbers.
    pub fn parse(value: Option<&str>) -> Option<Self> {
        let [a, b, c, d, e, f] = numbers(value?)?;
        Some(Self { a, b, c, d, e, f })
    }

    pub fn values(&self) -> [f64; 6] {
        [self.a, self.b, self.c, self.d, self.e, self.f]
    }

    /// Where a level line points to, in degrees.
    pub fn angle(&self) -> f64 {
        self.b.atan2(self.a).to_degrees().rem_euclid(360.0)
    }
}

/// `N` finite numbers with blanks or commas between them.
pub fn numbers<const N: usize>(value: &str) -> Option<[f64; N]> {
    let value = value.replace(',', " ");
    let numbers = pyext::split_ws(&value).map(|part| pyext::parse_float(part).filter(|n| n.is_finite()));
    numbers.collect::<Option<Vec<f64>>>()?.try_into().ok()
}

/// A place with its size (`ST_Box`) as a box.
pub fn parse_box(value: &str) -> Option<BBox> {
    let [x, y, w, h] = numbers(value)?;
    (w > 0.0 && h > 0.0).then_some([x, y, x + w, y + h])
}

/// The box around transformed corners, unless it is flat.
pub fn transformed([x0, y0, x1, y1]: BBox, by: &Affine) -> Option<BBox> {
    let corners = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]].map(|point| by.apply(point));
    if !corners.as_flattened().iter().all(|value| value.is_finite()) {
        return None;
    }
    let out = corners.iter().fold([f64::MAX, f64::MAX, f64::MIN, f64::MIN], |b, p| {
        [b[0].min(p[0]), b[1].min(p[1]), b[2].max(p[0]), b[3].max(p[1])]
    });
    (out[2] > out[0] && out[3] > out[1]).then_some(out)
}

pub fn union(a: BBox, b: BBox) -> BBox {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// The box around several.
pub fn hull(boxes: impl IntoIterator<Item = BBox>) -> Option<BBox> {
    boxes.into_iter().reduce(union)
}

/// What two boxes have in common, unless that is flat.
pub fn common(a: BBox, b: BBox) -> Option<BBox> {
    let out = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (out[2] > out[0] && out[3] > out[1]).then_some(out)
}

pub fn center([x0, y0, x1, y1]: BBox) -> Point {
    [(x0 + x1) / 2.0, (y0 + y1) / 2.0]
}

pub fn area([x0, y0, x1, y1]: BBox) -> f64 {
    (x1 - x0).max(0.0) * (y1 - y0).max(0.0)
}

/// An angle in full degrees; those close to a quarter turn are taken for it.
pub fn full_angle(angle: f64) -> i32 {
    let angle = angle.rem_euclid(360.0);
    let distance = |quarter: i32| (angle - f64::from(quarter)).abs();
    let nearest = [90, 180, 270, 360].into_iter().fold(0, |a, b| if distance(b) < distance(a) { b } else { a });
    let full = if distance(nearest) <= 5.0 { nearest } else { pyext::round0(angle) as i32 };
    full % 360
}

/// A box as parts of the page, to three decimals.
pub fn relative(bbox: BBox, page: BBox) -> Option<BBox> {
    let clipped = common(bbox, page)?;
    let size = [page[2] - page[0], page[3] - page[1]];
    let out = std::array::from_fn(|i| pyext::round_n((clipped[i] - page[i % 2]) / size[i % 2], 3).clamp(0.0, 1.0));
    let [x0, y0, x1, y1] = out;
    (x1 > x0 && y1 > y0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn angles() {
        let angles = [-2.0, 94.9, 95.1, 359.0, 12.5, 13.5].map(full_angle);
        assert_eq!(angles, [0, 90, 95, 0, 12, 14]);
        assert_eq!(full_angle(Affine::turning(270.0).angle()), 270);
    }

    #[test]
    fn boxes() {
        assert_eq!(parse_box("1, 2 3 4"), Some([1.0, 2.0, 4.0, 6.0]));
        assert_eq!(parse_box("1 2 0 4"), None);
        let turned = transformed([0.0, 0.0, 2.0, 1.0], &Affine { a: 0.0, b: 1.0, c: -1.0, d: 0.0, e: 5.0, f: 0.0 });
        assert_eq!(turned, Some([4.0, 0.0, 5.0, 2.0]));
        assert_eq!(relative([-5.0, 5.0, 5.0, 20.0], [0.0, 0.0, 10.0, 10.0]), Some([0.0, 0.5, 0.5, 1.0]));
    }
}

//! How much of regions with four corners lies in others. Written from the
//! definitions: PaddleOCR uses shapely for this, whose GEOS is not read here.

use super::Quad;

type Point = [f64; 2];

/// What a region covers, as parts without dents, and its size.
pub struct Cover {
    parts: Vec<Vec<Point>>,
    pub area: f64,
    /// Left, top, right, bottom.
    extent: [f64; 4],
}

/// On which side of the line from `a` to `b` a point lies, and how far.
fn side(a: Point, b: Point, p: Point) -> f64 {
    (b[0] - a[0]) * (p[1] - a[1]) - (b[1] - a[1]) * (p[0] - a[0])
}

/// The size with its sign, which tells the direction of the corners.
fn signed_area(points: &[Point]) -> f64 {
    let Some(first) = points.first() else { return 0.0 };
    points.windows(2).map(|pair| side(*first, pair[0], pair[1])).sum::<f64>() / 2.0
}

/// Where the sides `a` to `b` and `c` to `d` cross, if they do.
fn crossing(a: Point, b: Point, c: Point, d: Point) -> Option<Point> {
    let (from, to) = (side(c, d, a), side(c, d, b));
    if from * to >= 0.0 || side(a, b, c) * side(a, b, d) >= 0.0 {
        return None;
    }
    let share = from / (from - to);
    Some([a[0] + share * (b[0] - a[0]), a[1] + share * (b[1] - a[1])])
}

impl Cover {
    /// Of a region whose sides cross, only the larger of the two halves
    /// counts.
    pub fn of(quad: &Quad) -> Self {
        let [a, b, c, d] = *quad;
        let halves = |p: Option<Point>, one: [Point; 2], other: [Point; 2]| {
            p.map(|p| [vec![p, one[0], one[1]], vec![p, other[0], other[1]]])
        };
        let crossed =
            halves(crossing(a, b, c, d), [b, c], [d, a]).or_else(|| halves(crossing(b, c, d, a), [c, d], [a, b]));
        let mut parts = if let Some([one, other]) = crossed {
            vec![if signed_area(&one).abs() >= signed_area(&other).abs() { one } else { other }]
        } else {
            let whole = signed_area(quad);
            let is_dent = |at: usize| side(quad[(at + 3) % 4], quad[at], quad[(at + 1) % 4]) * whole < 0.0;
            match (0..4).find(|at| is_dent(*at)) {
                Some(at) => {
                    let corner = |i: usize| quad[(at + i) % 4];
                    vec![vec![corner(0), corner(1), corner(2)], vec![corner(0), corner(2), corner(3)]]
                }
                None => vec![quad.to_vec()],
            }
        };
        for part in &mut parts {
            if signed_area(part) < 0.0 {
                part.reverse();
            }
        }
        parts.retain(|part| signed_area(part) > 0.0);
        let least = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::INFINITY, f64::min);
        let most = |axis: usize| quad.iter().map(|p| p[axis]).fold(f64::NEG_INFINITY, f64::max);
        let area = parts.iter().map(|part| signed_area(part)).sum();
        Self { parts, area, extent: [least(0), least(1), most(0), most(1)] }
    }

    /// The size of what both cover.
    pub fn shared(&self, other: &Self) -> f64 {
        let (a, b) = (&self.extent, &other.extent);
        if a[2] <= b[0] || b[2] <= a[0] || a[3] <= b[1] || b[3] <= a[1] {
            return 0.0;
        }
        let pairs = self.parts.iter().flat_map(|one| other.parts.iter().map(move |other| (one, other)));
        pairs.map(|(one, other)| signed_area(&cut(one, other)).max(0.0)).sum()
    }
}

/// What of `shape` lies in `within`, side by side. Neither has dents.
fn cut(shape: &[Point], within: &[Point]) -> Vec<Point> {
    let mut left = shape.to_vec();
    for (at, a) in within.iter().enumerate() {
        let b = within[(at + 1) % within.len()];
        let mut kept = Vec::with_capacity(left.len() + 1);
        for (i, to) in left.iter().enumerate() {
            let from = left[(i + left.len() - 1) % left.len()];
            let (before, now) = (side(*a, b, from), side(*a, b, *to));
            if before * now < 0.0 {
                let share = before / (before - now);
                kept.push([from[0] + share * (to[0] - from[0]), from[1] + share * (to[1] - from[1])]);
            }
            if now >= 0.0 {
                kept.push(*to);
            }
        }
        left = kept;
    }
    left
}

/// The size of a region from its corners alone, whether its sides cross or
/// not.
pub fn plain_area(quad: &Quad) -> f64 {
    let next = quad.iter().cycle().skip(1);
    quad.iter().zip(next).map(|(a, b)| a[0] * b[1] - b[0] * a[1]).sum::<f64>().abs() / 2.0
}

#[cfg(test)]
mod tests {
    use super::*;

    const SQUARE: Quad = [[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]];

    fn shared(a: Quad, b: Quad) -> f64 {
        Cover::of(&a).shared(&Cover::of(&b))
    }

    #[test]
    fn usual_regions() {
        assert_eq!(Cover::of(&SQUARE).area, 100.0);
        assert_eq!(shared(SQUARE, SQUARE.map(|[x, y]| [x + 5.0, y + 8.0])), 10.0);
        let reversed = [SQUARE[0], SQUARE[3], SQUARE[2], SQUARE[1]];
        assert_eq!(shared(SQUARE, reversed), 100.0);
        assert_eq!(shared(SQUARE, [[5.0, -5.0], [15.0, 5.0], [5.0, 15.0], [-5.0, 5.0]]), 100.0);
        assert_eq!(shared(SQUARE, SQUARE.map(|[x, y]| [x + 10.0, y])), 0.0);
    }

    #[test]
    fn dents_and_crossed_sides() {
        // An arrow: its size and that of its left half.
        let arrow = [[0.0, 0.0], [10.0, 5.0], [0.0, 10.0], [4.0, 5.0]];
        assert_eq!(Cover::of(&arrow).area, 30.0);
        assert_eq!(shared(arrow, [[0.0, 0.0], [20.0, 0.0], [20.0, 5.0], [0.0, 5.0]]), 15.0);
        let crossed = [[0.0, 0.0], [10.0, 0.0], [0.0, 10.0], [10.0, 10.0]];
        assert_eq!(Cover::of(&crossed).area, 25.0);
        assert_eq!(Cover::of(&[[1.0, 1.0]; 4]).area, 0.0);
    }
}

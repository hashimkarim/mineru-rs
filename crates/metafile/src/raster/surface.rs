//! Lines, rectangles and polygons as Pillow draws them: with whole
//! coordinates and without smooth edges.

use imgops::Image;

/// A part of an image, empty if it ends before it begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub left: usize,
    pub top: usize,
    pub right: usize,
    pub bottom: usize,
}

const EMPTY: Area = Area { left: usize::MAX, top: usize::MAX, right: 0, bottom: 0 };

/// An image that knows where something was drawn.
pub struct Surface<T> {
    pub image: Image<T>,
    pub area: Area,
}

/// Whole coordinates. Those that are too large become the smallest number.
pub fn whole(v: f64) -> i32 {
    if v > -2_147_483_649.0 && v < 2_147_483_648.0 { v as i32 } else { i32::MIN }
}

fn round_up(v: f64) -> i32 {
    if v >= 0.0 { (v + 0.5).floor() as i32 } else { -(v.abs() + 0.5).floor() as i32 }
}

fn round_down(v: f64) -> i32 {
    if v >= 0.0 { (v - 0.5).ceil() as i32 } else { -(v.abs() - 0.5).ceil() as i32 }
}

/// The same with sums in short numbers, as they are for the ends of lines.
fn round_up_short(v: f32) -> i32 {
    if v >= 0.0 { (v + 0.5).floor() as i32 } else { round_up(v.into()) }
}

fn round_down_short(v: f32) -> i32 {
    if v >= 0.0 { (v - 0.5).ceil() as i32 } else { round_down(v.into()) }
}

/// A side of a polygon.
struct Edge {
    x0: i32,
    y0: i32,
    left: i32,
    top: i32,
    right: i32,
    bottom: i32,
    /// How far it goes to the right in one line.
    slope: f32,
}

impl Edge {
    fn new([x0, y0]: [i32; 2], [x1, y1]: [i32; 2]) -> Self {
        let slope = if y0 == y1 { 0.0 } else { x1.wrapping_sub(x0) as f32 / y1.wrapping_sub(y0) as f32 };
        Self { x0, y0, left: x0.min(x1), top: y0.min(y1), right: x0.max(x1), bottom: y0.max(y1), slope }
    }

    fn at(&self, y: i32) -> f32 {
        y.wrapping_sub(self.y0) as f32 * self.slope + self.x0 as f32
    }

    fn ends_at(&self, y: i32) -> bool {
        y == self.top || y == self.bottom
    }

    fn has(&self, y: i32) -> bool {
        (self.top..=self.bottom).contains(&y)
    }
}

/// Where the corner of two sides is drawn if they go to the same direction:
/// not further than one pixel past the next line.
fn corner(own: f32, y: i32, edge: &Edge, before: &[&Edge]) -> f32 {
    let step = if y == edge.bottom { -1 } else { 1 };
    for other in before {
        if !other.ends_at(y) || other.slope == 0.0 || own.round() != other.at(y).round() || !other.has(y + step) {
            continue;
        }
        let (a, b) = (edge.at(y + step), other.at(y + step));
        return if own > a + 1.0 && own > b + 1.0 {
            a.max(b).round() + 1.0
        } else if own < a - 1.0 && own < b - 1.0 {
            a.min(b).round() - 1.0
        } else {
            own
        };
    }
    own
}

impl<T: Copy + Default> Surface<T> {
    pub fn new(w: usize, h: usize) -> Self {
        Self { image: Image::new(w, h, T::default()), area: EMPTY }
    }

    pub fn fill(&mut self, value: T) {
        self.image.data.fill(value);
        self.area = Area { left: 0, top: 0, right: self.image.w, bottom: self.image.h };
    }

    pub fn clear(&mut self) {
        let Area { left, top, right, bottom } = self.area;
        for y in top..bottom {
            self.image.row_mut(y)[left..right].fill(T::default());
        }
        self.area = EMPTY;
    }

    /// Something is drawn in a part of a line, which is inside of the image.
    pub fn touch(&mut self, y: usize, left: usize, right: usize) {
        let area = &mut self.area;
        (area.left, area.right) = (area.left.min(left), area.right.max(right));
        (area.top, area.bottom) = (area.top.min(y), area.bottom.max(y + 1));
    }

    /// Both ends are drawn too.
    fn across(&mut self, left: i32, y: i32, right: i32, ink: T) {
        let (w, h) = (self.image.w as i32, self.image.h as i32);
        let (left, right) = (left.max(0), right.min(w - 1));
        if (0..h).contains(&y) && left <= right {
            let (left, y, right) = (left as usize, y as usize, right as usize + 1);
            self.image.row_mut(y)[left..right].fill(ink);
            self.touch(y, left, right);
        }
    }

    fn point(&mut self, x: i32, y: i32, ink: T) {
        self.across(x, y, x, ink);
    }

    /// A line that is one pixel wide, without its last point.
    fn thin_line(&mut self, [mut x, mut y]: [i32; 2], [x1, y1]: [i32; 2], ink: T) {
        if y == y1 {
            if x1 > x {
                self.across(x, y, x1 - 1, ink);
            } else if x > x1 {
                self.across(x1 + 1, y, x, ink);
            }
            return;
        }
        let (dx, dy) = ((i64::from(x1) - i64::from(x)).abs(), (i64::from(y1) - i64::from(y)).abs());
        let (step_x, step_y) = (if x1 < x { -1 } else { 1 }, if y1 < y { -1 } else { 1 });
        let is_flat = dx > dy;
        let (long, short) = if is_flat { (dx, dy) } else { (dy, dx) };
        let mut error = 2 * short - long;
        for _ in 0..long {
            self.point(x, y, ink);
            let turns = error >= 0 && dx != 0;
            if turns {
                error -= 2 * long;
            }
            error += 2 * short;
            if is_flat || turns {
                x = x.wrapping_add(step_x);
            }
            if !is_flat || turns {
                y = y.wrapping_add(step_y);
            }
        }
    }

    /// `ImageDraw.line` with two points.
    pub fn line(&mut self, from: [f64; 2], to: [f64; 2], width: i32, ink: T) {
        let ([x0, y0], [x1, y1]) = (from.map(whole), to.map(whole));
        if width == 1 {
            self.thin_line([x0, y0], [x1, y1], ink);
            self.point(x1, y1, ink);
            return;
        }
        let (dx, dy) = (f64::from(x1.wrapping_sub(x0)), f64::from(y1.wrapping_sub(y0)));
        if dx == 0.0 && dy == 0.0 {
            self.point(x0, y0, ink);
            return;
        }
        let half = f64::from(width - 1) / 2.0;
        let length = dx.hypot(dy);
        let (most, least) = (f64::from(round_up(half)) / length, f64::from(round_down(half)) / length);
        let [dx0, dx1, dy0, dy1] = [least * dy, most * dy, least * dx, most * dx].map(round_down);
        let corners = [[x0 - dx0, y0 + dy1], [x1 - dx0, y1 + dy1], [x1 + dx1, y1 - dy0], [x0 + dx1, y0 - dy0]];
        let edges: Vec<Edge> = (0..4).map(|i| Edge::new(corners[i], corners[(i + 1) % 4])).collect();
        self.edges(&edges, ink);
    }

    /// `ImageDraw.rectangle`, filled.
    pub fn rectangle(&mut self, [x0, y0, x1, y1]: [f64; 4], ink: T) {
        let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(whole);
        for y in y0.min(y1).max(0)..=y0.max(y1).min(self.image.h as i32) {
            self.across(x0, y, x1, ink);
        }
    }

    /// `ImageDraw.polygon`, filled.
    pub fn polygon(&mut self, points: &[[i32; 2]], ink: T) {
        let (Some(first), Some(last)) = (points.first(), points.last()) else {
            return;
        };
        let mut edges: Vec<Edge> = Vec::with_capacity(points.len());
        for (i, &[from, to]) in points.array_windows().enumerate() {
            // Level sides after each other are one if they go on.
            if from[1] == to[1] && i != 0 && points[i - 1][1] == from[1] {
                let before = points[i - 1][0];
                if let Some(edge) = edges.last_mut() {
                    if to[0] > from[0] && from[0] > before {
                        edge.right = to[0];
                        continue;
                    }
                    if to[0] < from[0] && from[0] < before {
                        edge.left = to[0];
                        continue;
                    }
                }
            }
            edges.push(Edge::new(from, to));
        }
        if first != last {
            edges.push(Edge::new(*last, *first));
        }
        self.edges(&edges, ink);
    }

    /// Fills between sides from line to line.
    fn edges(&mut self, edges: &[Edge], ink: T) {
        let h = self.image.h as i32;
        let (mut top, mut bottom) = (h - 1, 0);
        let mut slanted: Vec<&Edge> = Vec::with_capacity(edges.len());
        for edge in edges {
            (top, bottom) = (top.min(edge.top), bottom.max(edge.bottom));
            if edge.top == edge.bottom {
                self.across(edge.left, edge.top, edge.right, ink);
            } else {
                slanted.push(edge);
            }
        }
        let bottom = bottom.min(h);
        let mut places: Vec<f32> = Vec::with_capacity(slanted.len() * 2);
        for y in top.max(0)..=bottom {
            places.clear();
            for (i, edge) in slanted.iter().enumerate().filter(|(_, edge)| edge.has(y)) {
                let place = edge.at(y);
                if y == edge.bottom && y < bottom {
                    places.extend([place, place]);
                } else if edge.ends_at(y) && edge.slope != 0.0 {
                    places.push(corner(place, y, edge, &slanted[..i]));
                } else {
                    places.push(place);
                }
            }
            places.sort_by(f32::total_cmp);
            for [from, to] in places.as_chunks().0 {
                self.across(round_up_short(*from), y, round_down_short(*to), ink);
            }
        }
    }
}

//! Colours, places, pens and paths, the same for all kinds of drawings.

use std::f64::consts::PI;
use std::rc::Rc;

use pyext::hypot;

use crate::Result;
use crate::limits::Flattening;

pub type Point = [f64; 2];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color {
    pub red: u8,
    pub green: u8,
    pub blue: u8,
    pub alpha: u8,
}

impl Color {
    pub const BLACK: Self = Self::solid(0, 0, 0);
    pub const WHITE: Self = Self::solid(255, 255, 255);
    pub const CLEAR: Self = Self { red: 0, green: 0, blue: 0, alpha: 0 };

    pub const fn solid(red: u8, green: u8, blue: u8) -> Self {
        Self { red, green, blue, alpha: 255 }
    }

    /// Windows keeps red in the lowest byte.
    pub fn from_gdi(v: u32) -> Self {
        let [red, green, blue, _] = v.to_le_bytes();
        Self::solid(red, green, blue)
    }

    pub fn rgba(self) -> [u8; 4] {
        [self.red, self.green, self.blue, self.alpha]
    }

    pub fn svg(self) -> String {
        format!("#{:02x}{:02x}{:02x}", self.red, self.green, self.blue)
    }
}

/// Two corners. They may be in the wrong order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect {
    pub left: f64,
    pub top: f64,
    pub right: f64,
    pub bottom: f64,
}

impl Rect {
    pub fn new(left: impl Into<f64>, top: impl Into<f64>, right: impl Into<f64>, bottom: impl Into<f64>) -> Self {
        Self { left: left.into(), top: top.into(), right: right.into(), bottom: bottom.into() }
    }

    /// May be negative.
    pub fn width(&self) -> f64 {
        self.right - self.left
    }

    pub fn height(&self) -> f64 {
        self.bottom - self.top
    }

    /// The same with the corners in order.
    pub fn sorted(self) -> Self {
        Self {
            left: min(self.left, self.right),
            top: min(self.top, self.bottom),
            right: max(self.left, self.right),
            bottom: max(self.top, self.bottom),
        }
    }

    pub fn union(self, other: Self) -> Self {
        Self {
            left: min(self.left, other.left),
            top: min(self.top, other.top),
            right: max(self.right, other.right),
            bottom: max(self.bottom, other.bottom),
        }
    }

    pub fn corners(&self) -> [Point; 4] {
        [[self.left, self.top], [self.right, self.top], [self.right, self.bottom], [self.left, self.bottom]]
    }

    /// The smallest one around all points.
    pub fn around(points: impl IntoIterator<Item = Point>) -> Option<Self> {
        let each = points.into_iter().map(|[x, y]| Self { left: x, top: y, right: x, bottom: y });
        each.reduce(Self::union)
    }
}

/// Of two equal numbers, the first: this matters for the sign of zero.
fn min(a: f64, b: f64) -> f64 {
    if b < a { b } else { a }
}

fn max(a: f64, b: f64) -> f64 {
    if b > a { b } else { a }
}

/// `x' = a x + c y + e`, `y' = b x + d y + f`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Matrix {
    pub a: f64,
    pub b: f64,
    pub c: f64,
    pub d: f64,
    pub e: f64,
    pub f: f64,
}

impl Matrix {
    pub const IDENTITY: Self = Self::new([1.0, 0.0, 0.0, 1.0, 0.0, 0.0]);

    pub const fn new([a, b, c, d, e, f]: [f64; 6]) -> Self {
        Self { a, b, c, d, e, f }
    }

    pub fn point(&self, [x, y]: Point) -> Point {
        [self.a * x + self.c * y + self.e, self.b * x + self.d * y + self.f]
    }

    /// Without moving.
    pub fn vector(&self, [x, y]: Point) -> Point {
        [self.a * x + self.c * y, self.b * x + self.d * y]
    }

    /// First this one, then `next`.
    pub fn then(&self, next: &Self) -> Self {
        Self {
            a: next.a * self.a + next.c * self.b,
            b: next.b * self.a + next.d * self.b,
            c: next.a * self.c + next.c * self.d,
            d: next.b * self.c + next.d * self.d,
            e: next.a * self.e + next.c * self.f + next.e,
            f: next.b * self.e + next.d * self.f + next.f,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cap {
    Round,
    Square,
    Flat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Round,
    Bevel,
    Miter,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Pen {
    pub color: Color,
    pub width: f64,
    /// It is as wide as said, whatever the scale.
    pub is_cosmetic: bool,
    pub is_null: bool,
    pub cap: Cap,
    pub join: Join,
    pub dashes: Vec<f64>,
}

impl Default for Pen {
    fn default() -> Self {
        Self {
            color: Color::BLACK,
            width: 1.0,
            is_cosmetic: true,
            is_null: false,
            cap: Cap::Round,
            join: Join::Round,
            dashes: Vec::new(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fill {
    Solid,
    Null,
    Hatch,
    Pattern,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Brush {
    pub fill: Fill,
    pub color: Color,
    pub hatch: u32,
}

impl Brush {
    pub const fn solid(color: Color) -> Self {
        Self { fill: Fill::Solid, color, hatch: 0 }
    }

    pub const NULL: Self = Self { fill: Fill::Null, color: Color::WHITE, hatch: 0 };
}

#[derive(Clone, Debug, PartialEq)]
pub struct Font {
    pub name: String,
    pub height: f64,
    pub width: f64,
    pub weight: i32,
    pub is_italic: bool,
    pub is_underlined: bool,
    pub is_struck: bool,
    pub charset: i32,
    /// Tenths of a degree.
    pub escapement: f64,
}

impl Default for Font {
    fn default() -> Self {
        Self {
            name: "Arial".to_owned(),
            height: -12.0,
            width: 0.0,
            weight: 400,
            is_italic: false,
            is_underlined: false,
            is_struck: false,
            charset: 1,
            escapement: 0.0,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Segment {
    Move(Point),
    Line(Point),
    Cubic([Point; 3]),
    Close,
}

impl Segment {
    pub fn points(&self) -> &[Point] {
        match self {
            Segment::Move(point) | Segment::Line(point) => std::slice::from_ref(point),
            Segment::Cubic(points) => points,
            Segment::Close => &[],
        }
    }
}

pub type Path = Vec<Segment>;

/// How shapes put together make a region.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mix {
    And,
    Or,
    Xor,
    Diff,
    Copy,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rule {
    EvenOdd,
    NonZero,
}

/// One step of a clipping region.
#[derive(Clone, Debug, PartialEq)]
pub struct Clip {
    pub path: Rc<Path>,
    pub mix: Mix,
    pub rule: Rule,
}

pub type Clips = Rc<Vec<Clip>>;

/// A path that grows from a current point.
#[derive(Clone, Debug, Default)]
pub struct Builder {
    segments: Path,
    pub current: Option<Point>,
    start: Option<Point>,
    is_closed: bool,
}

impl Builder {
    pub fn move_to(&mut self, point: Point) {
        self.segments.push(Segment::Move(point));
        (self.current, self.start, self.is_closed) = (Some(point), Some(point), false);
    }

    /// Lines go on from where a closed figure began.
    fn go_on(&mut self, to: Point, segment: Segment) {
        let Some(current) = self.current else {
            return self.move_to(to);
        };
        if self.is_closed {
            self.move_to(current);
        }
        self.segments.push(segment);
        self.current = Some(to);
    }

    pub fn line_to(&mut self, point: Point) {
        self.go_on(point, Segment::Line(point));
    }

    pub fn cubic_to(&mut self, points: [Point; 3]) {
        self.go_on(points[2], Segment::Cubic(points));
    }

    pub fn close(&mut self) {
        if self.is_open() {
            self.segments.push(Segment::Close);
            self.current = self.start;
            self.is_closed = true;
        }
    }

    /// There is a figure that can be closed.
    pub fn is_open(&self) -> bool {
        self.current.is_some() && self.start.is_some() && !self.is_closed
    }

    pub fn extend(&mut self, path: &[Segment]) {
        for segment in path {
            match *segment {
                Segment::Move(point) => self.move_to(point),
                Segment::Line(point) => self.line_to(point),
                Segment::Cubic(points) => self.cubic_to(points),
                Segment::Close => self.close(),
            }
        }
    }

    pub fn build(self) -> Path {
        self.segments
    }
}

pub fn transform(path: &[Segment], matrix: &Matrix) -> Path {
    let each = |segment: &Segment| match *segment {
        Segment::Move(point) => Segment::Move(matrix.point(point)),
        Segment::Line(point) => Segment::Line(matrix.point(point)),
        Segment::Cubic(points) => Segment::Cubic(points.map(|point| matrix.point(point))),
        Segment::Close => Segment::Close,
    };
    path.iter().map(each).collect()
}

/// A closed line through points.
pub fn polygon(points: &[Point]) -> Path {
    let mut out = Builder::default();
    if let Some((first, rest)) = points.split_first() {
        out.move_to(*first);
        rest.iter().for_each(|point| out.line_to(*point));
        out.close();
    }
    out.build()
}

pub fn rectangle(rect: Rect) -> Path {
    polygon(&rect.sorted().corners())
}

/// How far the handles of a quarter of a circle are from its ends.
const KAPPA: f64 = 0.5522847498307936;

pub fn round_rectangle(rect: Rect, radius_x: f64, radius_y: f64) -> Path {
    let rect = rect.sorted();
    let rx = min(radius_x.abs(), rect.width().abs() / 2.0);
    let ry = min(radius_y.abs(), rect.height().abs() / 2.0);
    if rx <= 0.0 || ry <= 0.0 {
        return rectangle(rect);
    }
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let Rect { left, top, right, bottom } = rect;
    let mut out = Builder::default();
    out.move_to([left + rx, top]);
    out.line_to([right - rx, top]);
    out.cubic_to([[right - rx + kx, top], [right, top + ry - ky], [right, top + ry]]);
    out.line_to([right, bottom - ry]);
    out.cubic_to([[right, bottom - ry + ky], [right - rx + kx, bottom], [right - rx, bottom]]);
    out.line_to([left + rx, bottom]);
    out.cubic_to([[left + rx - kx, bottom], [left, bottom - ry + ky], [left, bottom - ry]]);
    out.line_to([left, top + ry]);
    out.cubic_to([[left, top + ry - ky], [left + rx - kx, top], [left + rx, top]]);
    out.close();
    out.build()
}

/// The middle of a rectangle and half of its sides.
fn middle(rect: Rect) -> (Point, Point) {
    let rect = rect.sorted();
    ([(rect.left + rect.right) / 2.0, (rect.top + rect.bottom) / 2.0], [rect.width() / 2.0, rect.height() / 2.0])
}

pub fn ellipse(rect: Rect) -> Path {
    let ([x, y], [rx, ry]) = middle(rect);
    if rx <= 0.0 || ry <= 0.0 {
        return Path::new();
    }
    let (kx, ky) = (rx * KAPPA, ry * KAPPA);
    let mut out = Builder::default();
    out.move_to([x + rx, y]);
    out.cubic_to([[x + rx, y + ky], [x + kx, y + ry], [x, y + ry]]);
    out.cubic_to([[x - kx, y + ry], [x - rx, y + ky], [x - rx, y]]);
    out.cubic_to([[x - rx, y - ky], [x - kx, y - ry], [x, y - ry]]);
    out.cubic_to([[x + kx, y - ry], [x + rx, y - ky], [x + rx, y]]);
    out.close();
    out.build()
}

/// How the ends of an arc are joined.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Open,
    Pie,
    Chord,
}

/// The part of an ellipse between the directions of two points.
pub fn arc(rect: Rect, start: Point, end: Point, is_backward: bool, ends: Ends) -> Path {
    let ([x, y], [rx, ry]) = middle(rect);
    if rx <= 0.0 || ry <= 0.0 {
        return Path::new();
    }
    let angle = |point: Point| ((point[1] - y) / ry).atan2((point[0] - x) / rx);
    let (start, mut end) = (angle(start), angle(end));
    if is_backward {
        while end >= start {
            end -= 2.0 * PI;
        }
    } else {
        while end <= start {
            end += 2.0 * PI;
        }
    }
    let sweep = end - start;
    let steps = ((sweep.abs() / (PI / 24.0)).ceil() as i64).clamp(4, 256);
    let mut points = (0..=steps).map(|step| {
        let angle = start + sweep * step as f64 / steps as f64;
        [x + rx * angle.cos(), y + ry * angle.sin()]
    });
    let mut out = Builder::default();
    if ends == Ends::Pie {
        out.move_to([x, y]);
    } else if let Some(first) = points.next() {
        out.move_to(first);
    }
    points.for_each(|point| out.line_to(point));
    if ends != Ends::Open {
        out.close();
    }
    out.build()
}

/// The box around all points of a path, with those that only pull at curves.
pub fn bounds(path: &[Segment]) -> Option<Rect> {
    Rect::around(path.iter().flat_map(|segment| segment.points().iter().copied()))
}

/// The same path with all figures closed.
pub fn close_all(path: &[Segment]) -> Path {
    let mut out = Path::with_capacity(path.len() + 1);
    let mut is_open = false;
    for segment in path {
        match segment {
            Segment::Move(_) => {
                if is_open {
                    out.push(Segment::Close);
                }
                is_open = true;
            }
            Segment::Close => is_open = false,
            _ => {}
        }
        out.push(*segment);
    }
    if is_open {
        out.push(Segment::Close);
    }
    out
}

fn distance([x, y]: Point, a: Point, b: Point) -> f64 {
    let (dx, dy) = (b[0] - a[0], b[1] - a[1]);
    let length = hypot(dx, dy);
    if length <= 1e-12 {
        return hypot(x - a[0], y - a[1]);
    }
    (dy * x - dx * y + b[0] * a[1] - b[1] * a[0]).abs() / length
}

/// How far a line may be from its curve, in pixels.
const FLATNESS: f64 = 0.25;
const MAX_DEPTH: u32 = 12;

fn flatten_cubic(curve: [Point; 4], budget: &mut Flattening, out: &mut Vec<Point>) -> Result<()> {
    let half = |a: Point, b: Point| [(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0];
    let mut stack = vec![(curve, 0)];
    while let Some(([start, one, two, end], depth)) = stack.pop() {
        if max(distance(one, start, end), distance(two, start, end)) <= FLATNESS || depth >= MAX_DEPTH {
            budget.charge()?;
            out.push(end);
            continue;
        }
        let (a, b, c) = (half(start, one), half(one, two), half(two, end));
        let (d, e) = (half(a, b), half(b, c));
        let middle = half(d, e);
        stack.push(([middle, e, c, end], depth + 1));
        stack.push(([start, a, d, middle], depth + 1));
    }
    Ok(())
}

/// Points joined by lines.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub points: Vec<Point>,
    pub is_closed: bool,
}

/// A path with its curves divided into lines.
pub fn flatten(path: &[Segment], budget: &mut Flattening) -> Result<Vec<Line>> {
    let mut out = Vec::new();
    let mut line = Line { points: Vec::new(), is_closed: false };
    let mut current: Option<Point> = None;
    for segment in path {
        match *segment {
            Segment::Move(point) => {
                let new = Line { points: vec![point], is_closed: false };
                let done = std::mem::replace(&mut line, new);
                if !done.points.is_empty() {
                    out.push(done);
                }
                budget.charge()?;
                current = Some(point);
            }
            Segment::Line(point) => {
                if current.is_none() {
                    line.points.clear();
                }
                line.points.push(point);
                budget.charge()?;
                current = Some(point);
            }
            Segment::Cubic([one, two, end]) => {
                if let Some(start) = current {
                    flatten_cubic([start, one, two, end], budget, &mut line.points)?;
                    current = Some(end);
                }
            }
            Segment::Close => {
                line.is_closed = true;
                if let (Some(first), Some(last)) = (line.points.first().copied(), line.points.last())
                    && first != *last
                {
                    line.points.push(first);
                    budget.charge()?;
                }
            }
        }
    }
    if !line.points.is_empty() {
        out.push(line);
    }
    Ok(out)
}

/// The same clipping region at another place.
pub fn moved(clips: &Clips, x: f64, y: f64) -> Clips {
    let matrix = Matrix { e: x, f: y, ..Matrix::IDENTITY };
    Rc::new(clips.iter().map(|clip| Clip { path: Rc::new(transform(&clip.path, &matrix)), ..clip.clone() }).collect())
}

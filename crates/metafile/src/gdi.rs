//! Plays the records of Windows' older way to draw (GDI), of which WMF and EMF
//! files consist.

mod emf;
mod objects;
mod picture;
mod text;
mod wmf;

use std::collections::{BTreeMap, BTreeSet};
use std::rc::Rc;

use pyext::hypot;

pub use emf::play as play_emf;
use objects::{Object, stock};
pub use wmf::play as play_wmf;

use crate::draw::{Command, Drawing, Shape};
use crate::header::Header;
use crate::limits::{MAX_CLIPS, MAX_OBJECTS, MAX_STATES};
use crate::shape::{
    Brush, Builder, Clip, Clips, Color, Fill, Font, Matrix, Mix, Path, Pen, Point, Rect, Rule, Segment, rectangle,
    transform,
};
use crate::{Error, Result};

/// What later records draw with.
#[derive(Clone)]
pub struct State {
    pen: Pen,
    brush: Brush,
    font: Font,
    text_color: Color,
    background: Color,
    background_mode: u32,
    text_align: u32,
    map_mode: i32,
    window_origin: Point,
    window_extent: Point,
    viewport_origin: Point,
    viewport_extent: Point,
    pub world: Matrix,
    /// Where the next line begins.
    position: Point,
    fill_mode: u32,
    rop2: u32,
    stretch_mode: u32,
    arc_direction: u32,
    miter_limit: f64,
    pub clips: Clips,
}

impl Default for State {
    fn default() -> Self {
        Self {
            pen: Pen::default(),
            brush: Brush::solid(Color::WHITE),
            font: Font::default(),
            text_color: Color::BLACK,
            background: Color::WHITE,
            background_mode: 2,
            text_align: 0,
            map_mode: 1,
            window_origin: [0.0; 2],
            window_extent: [1.0; 2],
            viewport_origin: [0.0; 2],
            viewport_extent: [1.0; 2],
            world: Matrix::IDENTITY,
            position: [0.0; 2],
            fill_mode: 1,
            rop2: 13,
            stretch_mode: 1,
            arc_direction: 2,
            miter_limit: 10.0,
            clips: Clips::default(),
        }
    }
}

/// The path between two records that begin and end it.
enum Bracket {
    None,
    Open(Builder),
    Ready(Path),
}

pub struct Player {
    pub drawing: Drawing,
    pub state: State,
    pub saved: Vec<State>,
    density: Point,
    /// Objects of EMF files by their number.
    named: BTreeMap<u32, Object>,
    /// Those of WMF files: a new one goes to the first free place.
    placed: Vec<Option<Object>>,
    free: BTreeSet<usize>,
    unused: usize,
    bracket: Bracket,
}

/// Places far away are an error.
fn check<const N: usize>(values: [f64; N]) -> Result<[f64; N]> {
    if values.iter().all(|v| v.abs() <= 1e12) { Ok(values) } else { Err(Error::Limit("a place is too far away")) }
}

fn map(point: Point, matrix: &Matrix) -> Result<Point> {
    check(matrix.point(point))
}

/// Lines through points of the device.
fn lines(points: &[Point], is_closed: bool) -> Path {
    let mut out = Builder::default();
    if let Some((first, rest)) = points.split_first() {
        out.move_to(*first);
        rest.iter().for_each(|point| out.line_to(*point));
        if is_closed {
            out.close();
        }
    }
    out.build()
}

impl Player {
    pub fn new(header: &Header) -> Self {
        Self {
            drawing: Drawing::default(),
            state: State::default(),
            saved: Vec::new(),
            density: header.density,
            named: BTreeMap::new(),
            placed: vec![None; header.objects],
            free: BTreeSet::new(),
            unused: 0,
            bracket: Bracket::None,
        }
    }

    fn save(&mut self) -> Result<()> {
        if self.saved.len() >= MAX_STATES {
            return Err(Error::Limit("too many saved states"));
        }
        self.saved.push(self.state.clone());
        Ok(())
    }

    /// Goes back to a saved state: counted from the last one if negative.
    fn restore(&mut self, level: i32) {
        let target = if level < 0 { self.saved.len() as i64 + i64::from(level) } else { i64::from(level) - 1 };
        match usize::try_from(target).ok().and_then(|target| self.saved.get(target).cloned().map(|s| (target, s))) {
            Some((target, state)) => {
                self.state = state;
                self.saved.truncate(target);
            }
            None => self.drawing.skip(),
        }
    }

    /// From the units of the page to those of the device.
    fn page(&mut self) -> Matrix {
        let state = &self.state;
        let [x, y] = self.density;
        let metric = |parts: f64| [x / parts, -y / parts];
        let inches = |parts: f64| [x * 25.4 / parts, -y * 25.4 / parts];
        let scale = match state.map_mode {
            7 | 8 if state.window_extent.contains(&0.0) => {
                self.drawing.skip();
                [1.0; 2]
            }
            7 | 8 => [0, 1].map(|i| state.viewport_extent[i] / state.window_extent[i]),
            2 => metric(10.0),
            3 => metric(100.0),
            4 => inches(100.0),
            5 => inches(1000.0),
            6 => inches(1440.0),
            _ => [1.0; 2],
        };
        let state = &self.state;
        let [e, f] = [0, 1].map(|i| state.viewport_origin[i] - state.window_origin[i] * scale[i]);
        Matrix::new([scale[0], 0.0, 0.0, scale[1], e, f])
    }

    /// From the numbers in records to places on the device.
    fn matrix(&mut self) -> Result<Matrix> {
        let page = self.page();
        let Matrix { a, b, c, d, e, f } = self.state.world.then(&page);
        check([a, b, c, d, e, f]).map(Matrix::new)
    }

    fn map(&mut self, point: Point) -> Result<Point> {
        map(point, &self.matrix()?)
    }

    fn map_all(&mut self, points: &[Point]) -> Result<Vec<Point>> {
        if points.is_empty() {
            return Ok(Vec::new());
        }
        let matrix = self.matrix()?;
        points.iter().map(|point| map(*point, &matrix)).collect()
    }

    fn map_rect(&mut self, rect: Rect) -> Result<[Point; 4]> {
        let matrix = self.matrix()?;
        let [a, b, c, d] = rect.corners().map(|point| map(point, &matrix));
        Ok([a?, b?, c?, d?])
    }

    fn map_vector(&mut self, vector: Point) -> Result<Point> {
        check(self.matrix()?.vector(vector))
    }

    /// The pen with its width on the device.
    fn pen(&mut self) -> Result<Pen> {
        let mut pen = self.state.pen.clone();
        if pen.is_null {
            return Ok(pen);
        }
        if !pen.is_cosmetic {
            let [x, y] = self.map_vector([if pen.width == 0.0 { 1.0 } else { pen.width }, 0.0])?;
            pen.width = hypot(x, y);
        }
        pen.width = pen.width.max(1.0);
        Ok(pen)
    }

    fn rule(&self) -> Rule {
        if self.state.fill_mode == 1 { Rule::EvenOdd } else { Rule::NonZero }
    }

    /// Draws a path on the device, or adds it to the open bracket.
    fn emit(&mut self, path: Path, is_stroked: bool, is_filled: bool) -> Result<()> {
        if let Bracket::Open(builder) = &mut self.bracket {
            builder.extend(&path);
            return Ok(());
        }
        if path.is_empty() {
            return Ok(());
        }
        let shape = Shape {
            path,
            pen: self.pen()?,
            brush: self.state.brush,
            is_stroked: is_stroked && !self.state.pen.is_null,
            is_filled: is_filled && self.state.brush.fill != Fill::Null,
            rule: self.rule(),
            clips: Rc::clone(&self.state.clips),
            rop2: self.state.rop2,
            miter_limit: self.state.miter_limit,
        };
        self.drawing.add(Command::Shape(shape))
    }

    /// The same for a path in the numbers of records.
    fn emit_logical(&mut self, path: &[Segment], is_stroked: bool, is_filled: bool) -> Result<()> {
        let matrix = self.matrix()?;
        self.emit(transform(path, &matrix), is_stroked, is_filled)
    }

    fn pixel(&mut self, point: Point, color: Color) -> Result<()> {
        let [x, y] = self.map(point)?;
        let shape = Shape {
            path: rectangle(Rect::new(x, y, x + 1.0, y + 1.0)),
            pen: Pen { is_null: true, ..Pen::default() },
            brush: Brush::solid(color),
            is_stroked: false,
            is_filled: true,
            rule: Rule::EvenOdd,
            clips: Rc::clone(&self.state.clips),
            rop2: 13,
            miter_limit: 10.0,
        };
        self.drawing.add(Command::Shape(shape))
    }

    fn move_to(&mut self, point: Point) -> Result<()> {
        self.state.position = point;
        if matches!(self.bracket, Bracket::Open(_)) {
            let mapped = self.map(point)?;
            if let Bracket::Open(builder) = &mut self.bracket {
                builder.move_to(mapped);
            }
        }
        Ok(())
    }

    /// Goes on from the current place with what `add` draws, and leaves it at
    /// `last`.
    fn go_on(&mut self, last: Point, add: impl FnOnce(&mut Builder)) -> Result<()> {
        let from = self.map(self.state.position)?;
        if let Bracket::Open(builder) = &mut self.bracket {
            if builder.current != Some(from) {
                builder.move_to(from);
            }
            add(builder);
        } else {
            let mut builder = Builder::default();
            builder.move_to(from);
            add(&mut builder);
            self.emit(builder.build(), true, false)?;
        }
        self.state.position = last;
        Ok(())
    }

    fn lines_to(&mut self, points: &[Point]) -> Result<()> {
        let Some(last) = points.last() else {
            return Ok(());
        };
        let mapped = self.map_all(points)?;
        self.go_on(*last, |builder| mapped.iter().for_each(|point| builder.line_to(*point)))
    }

    fn curves_to(&mut self, points: &[Point]) -> Result<()> {
        let points = &points[..points.len() - points.len() % 3];
        let Some(last) = points.last() else {
            return Ok(());
        };
        let mapped = self.map_all(points)?;
        self.go_on(*last, |builder| mapped.as_chunks().0.iter().for_each(|points| builder.cubic_to(*points)))
    }

    /// Curves that begin at the first point.
    fn curves(&mut self, points: &[Point]) -> Result<()> {
        let mapped = self.map_all(points)?;
        let Some((first, rest)) = mapped.split_first() else {
            return Ok(());
        };
        let mut builder = Builder::default();
        builder.move_to(*first);
        rest.as_chunks().0.iter().for_each(|points| builder.cubic_to(*points));
        self.emit(builder.build(), true, false)
    }

    /// Several lines or polygons as one path.
    fn poly(&mut self, points: &[Point], counts: &[usize], is_closed: bool) -> Result<()> {
        let mut builder = Builder::default();
        let mut rest = &self.map_all(points)?[..];
        for count in counts {
            let (own, after) = rest.split_at(*count);
            builder.extend(&lines(own, is_closed));
            rest = after;
        }
        self.emit(builder.build(), true, is_closed)
    }

    /// A line to where an arc begins, and the arc.
    fn arc_to(&mut self, path: &[Segment]) -> Result<()> {
        let Some(Segment::Line(last) | Segment::Move(last)) = path.last() else {
            return Ok(());
        };
        let matrix = self.matrix()?;
        let mapped = transform(path, &matrix);
        self.go_on(*last, |builder| {
            if let Some(Segment::Move(first)) = mapped.first() {
                builder.line_to(*first);
            }
            builder.extend(&mapped[1..]);
        })
    }

    fn begin_path(&mut self) {
        if matches!(self.bracket, Bracket::Open(_)) {
            self.drawing.skip();
        }
        self.bracket = Bracket::Open(Builder::default());
    }

    fn end_path(&mut self) {
        match std::mem::replace(&mut self.bracket, Bracket::None) {
            Bracket::Open(builder) => self.bracket = Bracket::Ready(builder.build()),
            other => {
                self.bracket = other;
                self.drawing.skip();
            }
        }
    }

    fn close_figure(&mut self) {
        match &mut self.bracket {
            Bracket::Open(builder) if builder.is_open() => builder.close(),
            _ => self.drawing.skip(),
        }
    }

    fn take_path(&mut self) -> Path {
        match std::mem::replace(&mut self.bracket, Bracket::None) {
            Bracket::Ready(path) => path,
            other => {
                self.bracket = other;
                self.drawing.skip();
                Path::new()
            }
        }
    }

    fn clip(&mut self, path: Path, mode: u32) -> Result<()> {
        let mix = match mode {
            1 => Mix::And,
            2 => Mix::Or,
            3 => Mix::Xor,
            4 => Mix::Diff,
            5 => Mix::Copy,
            _ => {
                self.drawing.skip();
                return Ok(());
            }
        };
        let clip = Clip { path: Rc::new(path), mix, rule: self.rule() };
        self.state.clips = if mix == Mix::Copy { Rc::new(vec![clip]) } else { self.with_clip(clip)? };
        Ok(())
    }

    fn with_clip(&self, clip: Clip) -> Result<Clips> {
        if self.state.clips.len() >= MAX_CLIPS {
            return Err(Error::Limit("too many clipping regions"));
        }
        Ok(Rc::new(self.state.clips.iter().cloned().chain([clip]).collect()))
    }

    fn clip_rect(&mut self, rect: Rect, mode: u32) -> Result<()> {
        let matrix = self.matrix()?;
        self.clip(transform(&rectangle(rect), &matrix), mode)
    }

    /// Puts an object of a WMF file at the first free place.
    fn place(&mut self, object: Object) -> Result<()> {
        if let Some(at) = self.free.pop_first() {
            self.placed[at] = Some(object);
            return Ok(());
        }
        if self.unused < self.placed.len() {
            self.placed[self.unused] = Some(object);
        } else if self.placed.len() >= MAX_OBJECTS {
            return Err(Error::Limit("too many objects"));
        } else {
            self.placed.push(Some(object));
        }
        self.unused += 1;
        Ok(())
    }

    fn remove(&mut self, at: usize) {
        if self.placed.get_mut(at).is_some_and(|place| place.take().is_some()) {
            self.free.insert(at);
        }
    }

    fn select(&mut self, object: Option<Object>) {
        match object {
            Some(Object::Pen(pen)) => self.state.pen = pen,
            Some(Object::Brush(brush)) => self.state.brush = brush,
            Some(Object::Font(font)) => self.state.font = font,
            None => self.drawing.skip(),
        }
    }

    fn select_named(&mut self, number: u32) {
        let is_stock = number & 0x8000_0000 != 0;
        self.select(if is_stock { stock(number & 0x7fff_ffff) } else { self.named.get(&number).cloned() });
    }

    fn select_placed(&mut self, number: u16) {
        let is_stock = number & 0x8000 != 0;
        let placed = || self.placed.get(usize::from(number)).cloned().flatten();
        self.select(if is_stock { stock(u32::from(number & 0x7fff)) } else { placed() });
    }

    /// A number outside of 1 to 16 stands for the usual way.
    fn set_rop2(&mut self, rop2: u32) {
        let is_known = (1..=16).contains(&rop2);
        if !is_known {
            self.drawing.skip();
        }
        self.state.rop2 = if is_known { rop2 } else { 13 };
    }

    /// Multiplies the size of the window or the viewport.
    fn scale(&mut self, is_window: bool, [x, x_by, y, y_by]: [i32; 4]) {
        if x_by == 0 || y_by == 0 {
            self.drawing.skip();
            return;
        }
        let extent = if is_window { &mut self.state.window_extent } else { &mut self.state.viewport_extent };
        extent[0] = extent[0] * f64::from(x) / f64::from(x_by);
        extent[1] = extent[1] * f64::from(y) / f64::from(y_by);
    }
}

/// What was set before other records draw with older ones in between.
#[derive(Default)]
pub struct Bridge(Option<(State, Vec<State>)>);

impl Bridge {
    pub fn is_open(&self) -> bool {
        self.0.is_some()
    }

    pub fn enter(&mut self, player: &mut Player, world: Matrix, clips: Clips) {
        self.leave(player);
        self.0 = Some((player.state.clone(), std::mem::take(&mut player.saved)));
        (player.state.world, player.state.clips) = (world, clips);
    }

    pub fn leave(&mut self, player: &mut Player) {
        if let Some((state, saved)) = self.0.take() {
            (player.state, player.saved) = (state, saved);
        }
    }
}

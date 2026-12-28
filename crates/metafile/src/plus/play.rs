//! Plays the records of EMF+.

use std::rc::Rc;

use pyext::hypot;

use super::objects::{Brush, Format, Object, PlusFont, PlusPen, Table, wide};
use super::{Cursor, Item, argb, comment_records, finite, finite_point, kind};
use crate::draw::{Across, Along, Command, Picture, Pixels, Shape, Text};
use crate::fonts::{clean, is_unsafe, length, load};
use crate::gdi::{self, Bridge};
use crate::limits::{MAX_CLIPS, MAX_STATES};
use crate::read::Reader;
use crate::shape::{
    self, Builder, Clip, Clips, Ends, Fill, Font, Matrix, Mix, Path, Pen, Point, Rect, Rule, arc, ellipse, rectangle,
    transform,
};
use crate::{Error, Result, malformed};

#[derive(Clone)]
struct State {
    world: Matrix,
    container: Matrix,
    /// What the page is counted in.
    unit: u32,
    scale: f64,
    clips: Clips,
}

/// A state that is saved by itself or by a container.
struct Saved {
    index: u32,
    is_container: bool,
    state: State,
}

pub struct Player {
    table: Table,
    bounds: Rect,
    /// Dots per inch.
    dpi: Point,
    state: State,
    saved: Vec<Saved>,
    has_begun: bool,
    is_done: bool,
    /// Nothing is drawn after something that is not understood.
    is_halted: bool,
    bridge: Bridge,
}

/// The rest of a pen is as it was, with its place in the drawing.
struct Look<'a> {
    text: &'a str,
    font: &'a PlusFont,
    brush: Brush,
    across: Across,
}

impl Player {
    pub fn new(bounds: Option<Rect>, density: Point) -> Self {
        Self {
            table: Table::default(),
            bounds: bounds.unwrap_or(Rect::new(0, 0, 1, 1)),
            dpi: density.map(|v| v * 25.4),
            state: State {
                world: Matrix::IDENTITY,
                container: Matrix::IDENTITY,
                unit: 1,
                scale: 1.0,
                clips: Clips::default(),
            },
            saved: Vec::new(),
            has_begun: false,
            is_done: false,
            is_halted: false,
            bridge: Bridge::default(),
        }
    }

    /// Records of the older kind draw now.
    pub fn is_gdi_active(&self) -> bool {
        self.bridge.is_open()
    }

    /// Reads all records in a comment.
    pub fn comment(&mut self, record: Reader, gdi: &mut gdi::Player) -> Result<()> {
        for item in comment_records(record)? {
            let item = item?;
            self.bridge.leave(gdi);
            if self.is_done || !self.has_begun && item.kind != kind::HEADER {
                return malformed("a record is not between the first and the last one");
            }
            if self.table.is_waiting() && item.kind != kind::OBJECT {
                return malformed("an object is cut off");
            }
            self.record(&item, gdi)?;
        }
        Ok(())
    }

    pub fn finish(&self, gdi: &gdi::Player) -> Result<()> {
        if !self.has_begun || !self.is_done || self.table.is_waiting() {
            return malformed("the first or the last record is missing");
        }
        if gdi.drawing.commands.is_empty() {
            return Err(Error::Unsupported("nothing in the drawing can be shown"));
        }
        Ok(())
    }

    fn halt(&mut self, gdi: &mut gdi::Player) {
        self.is_halted = true;
        gdi.drawing.skip();
    }

    /// Pixels of the device in one unit.
    fn units(&self, unit: u32) -> Result<Point> {
        let parts = match unit {
            0..=2 => return Ok([1.0; 2]),
            3 => 72.0,
            4 => 1.0,
            5 => 300.0,
            6 => 25.4,
            _ => return malformed("a unit is not known"),
        };
        Ok(self.dpi.map(|dpi| dpi / parts))
    }

    fn matrix(&self) -> Result<Matrix> {
        let [x, y] = self.units(self.state.unit)?;
        let page = Matrix { a: x * self.state.scale, d: y * self.state.scale, ..Matrix::IDENTITY };
        let out = self.state.world.then(&page).then(&self.state.container);
        for v in [out.a, out.b, out.c, out.d, out.e, out.f] {
            finite(v)?;
        }
        Ok(out)
    }

    fn brush(&self, v: u32, flags: u32) -> Result<Brush> {
        if flags & 0x8000 != 0 {
            return Ok(Some(argb(v)));
        }
        match self.table.get(v)? {
            Object::Brush(brush) => Ok(*brush),
            Object::Unknown => Ok(None),
            _ => malformed("an object is no brush"),
        }
    }

    fn pen(&self, place: u32) -> Result<Option<Rc<PlusPen>>> {
        match self.table.get(place)? {
            Object::Pen(pen) => Ok(Some(Rc::clone(pen))),
            Object::Unknown => Ok(None),
            _ => malformed("an object is no pen"),
        }
    }

    fn path(&self, place: u32) -> Result<Option<Rc<Path>>> {
        match self.table.get(place)? {
            Object::Path(path) => Ok(Some(Rc::clone(path))),
            Object::Unknown => Ok(None),
            _ => malformed("an object is no path"),
        }
    }

    fn font(&self, place: u32) -> Result<Option<Rc<PlusFont>>> {
        match self.table.get(place)? {
            Object::Font(font) => Ok(Some(Rc::clone(font))),
            Object::Unknown => Ok(None),
            _ => malformed("an object is no font"),
        }
    }

    fn emit(&self, path: &Path, brush: Brush, pen: Option<&PlusPen>, gdi: &mut gdi::Player) -> Result<()> {
        if path.is_empty() {
            return Ok(());
        }
        let matrix = self.matrix()?;
        let mapped = transform(path, &matrix);
        let mut count = 0;
        for point in mapped.iter().flat_map(shape::Segment::points) {
            finite_point(*point)?;
            count += 1;
        }
        let pen = pen.filter(|pen| !pen.pen.is_null);
        if brush.is_none() && pen.is_none() {
            return Ok(());
        }
        gdi.drawing.budget.points(count)?;
        let mut own = Pen { is_null: true, ..Pen::default() };
        if let Some(pen) = pen {
            let mut scale = (hypot(matrix.a, matrix.b) + hypot(matrix.c, matrix.d)) / 2.0;
            if pen.unit != 0 {
                let middle = |[x, y]: Point| (x + y) / 2.0;
                scale *= middle(self.units(pen.unit)?) / middle(self.units(self.state.unit)?);
            }
            let width = wide(pen.pen.width, scale)?;
            own = Pen { width, dashes: pen.pen.dashes.iter().map(|v| v * width).collect(), ..pen.pen.clone() };
        }
        gdi.drawing.add(Command::Shape(Shape {
            path: mapped,
            pen: own,
            brush: brush.map_or(shape::Brush::NULL, |color| shape::Brush { fill: Fill::Solid, color, hatch: 0 }),
            is_stroked: pen.is_some(),
            is_filled: brush.is_some(),
            rule: Rule::EvenOdd,
            clips: Rc::clone(&self.state.clips),
            rop2: 13,
            miter_limit: pen.map_or(10.0, |pen| pen.miter_limit),
        }))
    }

    fn save(&mut self, index: u32, is_container: bool) -> Result<()> {
        if self.saved.len() >= MAX_STATES {
            return Err(Error::Limit("too many saved states"));
        }
        self.saved.push(Saved { index, is_container, state: self.state.clone() });
        Ok(())
    }

    fn restore(&mut self, index: u32, is_container: bool) -> Result<()> {
        let at = self.saved.iter().rposition(|saved| (saved.index, saved.is_container) == (index, is_container));
        let at = at.ok_or(Error::Malformed("a state was not saved"))?;
        if let Some(saved) = self.saved.drain(at..).next() {
            self.state = saved.state;
        }
        Ok(())
    }

    fn with_clip(&self, clip: Clip) -> Result<Clips> {
        if self.state.clips.len() >= MAX_CLIPS {
            return Err(Error::Limit("too many clipping regions"));
        }
        Ok(Rc::new(self.state.clips.iter().cloned().chain([clip]).collect()))
    }

    fn clip(&mut self, path: &Path, flags: u32, gdi: &mut gdi::Player) -> Result<()> {
        let mix = match flags >> 8 & 15 {
            0 => Mix::Copy,
            1 => Mix::And,
            2 => Mix::Or,
            3 => Mix::Xor,
            4 => Mix::Diff,
            _ => {
                self.halt(gdi);
                return Ok(());
            }
        };
        let mapped = transform(path, &self.matrix()?);
        gdi.drawing.budget.points(path.iter().map(|segment| segment.points().len()).sum())?;
        if mix == Mix::Copy {
            self.state.clips = Clips::default();
        }
        self.state.clips = self.with_clip(Clip { path: Rc::new(mapped), mix, rule: Rule::EvenOdd })?;
        Ok(())
    }

    fn record(&mut self, item: &Item, gdi: &mut gdi::Player) -> Result<()> {
        let mut cursor = Cursor::new(item.data);
        let flags = item.flags;
        match item.kind {
            kind::HEADER => {
                if self.has_begun {
                    return malformed("there are two first records");
                }
                cursor.version()?;
                cursor.u32()?;
                let dpi = [cursor.u32()?, cursor.u32()?];
                if dpi.iter().any(|v| !(1..=100_000).contains(v)) {
                    return malformed("the resolution is wrong");
                }
                self.dpi = dpi.map(f64::from);
                self.has_begun = true;
                return cursor.finish();
            }
            kind::END_OF_FILE => {
                self.is_done = true;
                return cursor.finish();
            }
            _ if self.is_halted => return Ok(()),
            kind::COMMENT => {}
            kind::GET_DC => {
                cursor.finish()?;
                let matrix = self.matrix()?;
                self.bridge.enter(gdi, matrix, Rc::clone(&self.state.clips));
            }
            kind::OBJECT => self.table.define(flags, &mut cursor, &mut gdi.drawing)?,
            kind::DRAW_STRING => self.string(flags, &mut cursor, gdi)?,
            kind::DRAW_DRIVER_STRING => self.placed_string(flags, &mut cursor, gdi)?,
            kind::DRAW_IMAGE | kind::DRAW_IMAGE_POINTS => self.picture(item.kind, flags, &mut cursor, gdi)?,
            kind::CLEAR => {
                let color = argb(cursor.u32()?);
                let clips = Rc::clone(&self.state.clips);
                gdi.drawing.add(Command::Clear { color, bounds: self.bounds, clips })?;
                cursor.finish()?;
            }
            // These are left out.
            kind::FILL_REGION
            | kind::FILL_CLOSED_CURVE
            | kind::DRAW_CLOSED_CURVE
            | kind::DRAW_CURVE
            | kind::STROKE_FILL_PATH
            | kind::SERIALIZABLE_OBJECT => gdi.drawing.skip(),
            kind::FILL_RECTS..=kind::DRAW_BEZIERS => self.shape(item.kind, flags, &mut cursor, gdi)?,
            _ => {
                if self.control(item.kind, flags, &mut cursor, gdi)? {
                    cursor.finish()?;
                } else {
                    self.halt(gdi);
                }
            }
        }
        Ok(())
    }

    /// Changes what later records draw with. `false` if the record is not known.
    fn control(&mut self, kind: u16, flags: u32, cursor: &mut Cursor, gdi: &mut gdi::Player) -> Result<bool> {
        match kind {
            kind::SAVE | kind::BEGIN_CONTAINER_NO_PARAMS => {
                self.save(cursor.u32()?, kind == kind::BEGIN_CONTAINER_NO_PARAMS)?;
            }
            kind::RESTORE | kind::END_CONTAINER => self.restore(cursor.u32()?, kind == kind::END_CONTAINER)?,
            kind::BEGIN_CONTAINER => {
                let (to, from, index) = (cursor.rect(false)?, cursor.rect(false)?, cursor.u32()?);
                if from.width() == 0.0 || from.height() == 0.0 {
                    return malformed("a container has no size");
                }
                self.units(flags & 255)?;
                let parent = self.matrix()?;
                self.save(index, true)?;
                let own = Matrix {
                    a: to.width() / from.width(),
                    d: to.height() / from.height(),
                    e: to.left - from.left * to.width() / from.width(),
                    f: to.top - from.top * to.height() / from.height(),
                    ..Matrix::IDENTITY
                };
                self.state = State {
                    world: Matrix::IDENTITY,
                    container: own.then(&parent),
                    unit: 2,
                    scale: 1.0,
                    clips: Rc::clone(&self.state.clips),
                };
            }
            kind::RESET_WORLD_TRANSFORM => self.state.world = Matrix::IDENTITY,
            kind::SET_WORLD_TRANSFORM => {
                self.state.world = cursor.matrix()?;
                self.matrix()?;
            }
            kind::MULTIPLY_WORLD_TRANSFORM..=kind::ROTATE_WORLD_TRANSFORM => {
                let new = match kind {
                    kind::MULTIPLY_WORLD_TRANSFORM => cursor.matrix()?,
                    kind::TRANSLATE_WORLD_TRANSFORM => {
                        Matrix { e: cursor.f32()?, f: cursor.f32()?, ..Matrix::IDENTITY }
                    }
                    kind::SCALE_WORLD_TRANSFORM => Matrix { a: cursor.f32()?, d: cursor.f32()?, ..Matrix::IDENTITY },
                    _ => {
                        let (sin, cos) = cursor.f32()?.to_radians().sin_cos();
                        Matrix::new([cos, sin, -sin, cos, 0.0, 0.0])
                    }
                };
                let world = self.state.world;
                self.state.world = if flags & 0x2000 != 0 { world.then(&new) } else { new.then(&world) };
                self.matrix()?;
            }
            kind::SET_PAGE_TRANSFORM => {
                self.units(flags & 255)?;
                let scale = cursor.f32()?;
                if scale <= 0.0 {
                    return malformed("the scale of the page is wrong");
                }
                (self.state.unit, self.state.scale) = (flags & 255, scale);
            }
            kind::RESET_CLIP => self.state.clips = Clips::default(),
            kind::SET_CLIP_RECT => self.clip(&rectangle(cursor.rect(false)?), flags, gdi)?,
            kind::SET_CLIP_PATH => match self.path(flags & 255)? {
                Some(path) => self.clip(&path, flags, gdi)?,
                None => self.halt(gdi),
            },
            kind::SET_CLIP_REGION => {
                let Object::Unknown = self.table.get(flags & 255)? else {
                    return malformed("an object is no region");
                };
                self.halt(gdi);
            }
            kind::OFFSET_CLIP => {
                let [x, y] = finite_point(self.matrix()?.vector(cursor.point(false)?))?;
                self.state.clips = shape::moved(&self.state.clips, x, y);
            }
            kind::SET_RENDERING_ORIGIN => drop(cursor.take(8)?),
            // How finely it is drawn.
            kind::SET_ANTI_ALIAS_MODE..=kind::SET_COMPOSITING_QUALITY => {}
            _ => return Ok(false),
        }
        Ok(true)
    }

    fn shape(&mut self, kind: u16, flags: u32, cursor: &mut Cursor, gdi: &mut gdi::Player) -> Result<()> {
        let is_short = flags & 0x4000 != 0;
        let is_filled = matches!(
            kind,
            kind::FILL_RECTS | kind::FILL_POLYGON | kind::FILL_ELLIPSE | kind::FILL_PIE | kind::FILL_PATH
        );
        let brush = if is_filled { self.brush(cursor.u32()?, flags)? } else { None };
        let pen = match kind {
            _ if is_filled => None,
            kind::DRAW_PATH => self.pen(cursor.u32()?)?,
            _ => self.pen(flags & 255)?,
        };
        let paths: Vec<Rc<Path>> = match kind {
            kind::FILL_PATH | kind::DRAW_PATH => self.path(flags & 255)?.into_iter().collect(),
            kind::FILL_RECTS | kind::DRAW_RECTS => {
                let count = cursor.count()?;
                gdi.drawing.budget.points(count * 4)?;
                (0..count).map(|_| cursor.rect(is_short).map(|rect| Rc::new(rectangle(rect)))).collect::<Result<_>>()?
            }
            kind::FILL_ELLIPSE | kind::DRAW_ELLIPSE => vec![Rc::new(ellipse(cursor.rect(is_short)?))],
            kind::FILL_PIE | kind::DRAW_PIE | kind::DRAW_ARC => {
                let (start, sweep) = (cursor.f32()?, cursor.f32()?);
                let rect = cursor.rect(is_short)?;
                let ends = if kind == kind::DRAW_ARC { Ends::Open } else { Ends::Pie };
                part_of_ellipse(rect, start, sweep, ends).map(Rc::new).into_iter().collect()
            }
            _ => {
                let count = cursor.count()?;
                let least = match kind {
                    kind::DRAW_BEZIERS => 4,
                    kind::FILL_POLYGON => 3,
                    _ => 2,
                };
                if count < least {
                    return malformed("a line has too few points");
                }
                let points = cursor.points(count, flags)?;
                let mut builder = Builder::default();
                builder.move_to(points[0]);
                if kind == kind::DRAW_BEZIERS {
                    let (curves, []) = points[1..].as_chunks() else {
                        return malformed("a curve is cut off");
                    };
                    curves.iter().for_each(|points| builder.cubic_to(*points));
                } else {
                    points[1..].iter().for_each(|point| builder.line_to(*point));
                    if kind == kind::FILL_POLYGON || flags & 0x2000 != 0 {
                        builder.close();
                    }
                }
                vec![Rc::new(builder.build())]
            }
        };
        cursor.finish()?;
        paths.iter().try_for_each(|path| self.emit(path, brush, pen.as_deref(), gdi))
    }

    fn picture(&mut self, kind: u16, flags: u32, cursor: &mut Cursor, gdi: &mut gdi::Player) -> Result<()> {
        let image = match self.table.get(flags & 255)? {
            Object::Picture(image) => Some(Rc::clone(image)),
            Object::Unknown => None,
            _ => return malformed("an object is no picture"),
        };
        let (attributes, unit, source) = (cursor.u32()?, cursor.u32()?, cursor.rect(false)?);
        if unit != 2 {
            return malformed("a picture is not counted in pixels");
        }
        if attributes != u32::MAX && !matches!(self.table.get(attributes)?, Object::Attributes | Object::Unknown) {
            return malformed("an object is no attributes");
        }
        let points = if kind == kind::DRAW_IMAGE {
            let [a, b, _, d] = cursor.rect(flags & 0x4000 != 0)?.corners();
            vec![a, b, d]
        } else {
            let count = cursor.count()?;
            if count != 3 {
                return malformed("a picture has no three corners");
            }
            cursor.points(count, flags)?
        };
        cursor.finish()?;
        let Some(image) = image else {
            gdi.drawing.skip();
            return Ok(());
        };
        let matrix = self.matrix()?;
        let [a, b, d] = [0, 1, 2].map(|i| finite_point(matrix.point(points[i])));
        let (a, b, d) = (a?, b?, d?);
        let c = finite_point([b[0] + d[0] - a[0], b[1] + d[1] - a[1]])?;
        gdi.drawing.add(Command::Picture(Picture {
            pixels: Pixels::Ready(image),
            corners: [a, b, c, d],
            source: Some(source),
            rop: 0,
            stretch_mode: 3,
            alpha: 255,
            clips: Rc::clone(&self.state.clips),
        }))
    }

    /// The height of a font in the units of the page.
    fn em(&self, font: &PlusFont) -> Result<f64> {
        Ok(font.font.height.abs() * self.units(font.unit)?[1] / self.units(self.state.unit)?[1])
    }

    /// Draws a text whose baseline begins at a place, or whose letters are at
    /// given ones.
    fn text(
        &self,
        look: &Look,
        origin: Point,
        positions: &[Point],
        matrix: &Matrix,
        clips: Clips,
        gdi: &mut gdi::Player,
    ) -> Result<()> {
        let Some(color) = look.brush.filter(|_| !look.text.is_empty()) else {
            return Ok(());
        };
        let height = finite(self.em(look.font)? * hypot(matrix.c, matrix.d))?;
        if height <= 0.0 {
            return Ok(());
        }
        let at = |point: &Point| finite_point(matrix.point(*point));
        gdi.drawing.add(Command::Text(Box::new(Text {
            text: look.text.to_owned(),
            origin: at(&origin)?,
            positions: positions.iter().map(at).collect::<Result<_>>()?,
            font: look.font.font.clone(),
            height,
            rotation: matrix.b.atan2(matrix.a).to_degrees(),
            across: look.across,
            along: Along::Baseline,
            color,
            background: color,
            is_opaque: false,
            bounds: None,
            clips,
            end: None,
        })))
    }

    /// A text of one or more lines in a rectangle.
    fn string(&mut self, flags: u32, cursor: &mut Cursor, gdi: &mut gdi::Player) -> Result<()> {
        let font = self.font(flags & 255)?;
        let brush = self.brush(cursor.u32()?, flags)?;
        let (place, count) = (cursor.u32()?, cursor.count()?);
        let (rect, text) = (cursor.rect(false)?, cursor.text(count)?);
        cursor.finish()?;
        let format = match place {
            u32::MAX => Some(Format::default()),
            _ => match self.table.get(place)? {
                Object::Format(format) => Some(*format),
                Object::Unknown => None,
                _ => return malformed("an object is no format"),
            },
        };
        let (Some(font), Some(format)) = (font, format) else {
            gdi.drawing.skip();
            return Ok(());
        };
        if format.flags & 3 != 0 || text.contains('\t') {
            gdi.drawing.skip();
            return Ok(());
        }
        gdi.drawing.budget.points(text.chars().count())?;
        let em = self.em(&font)?;
        let size = pyext::round0(em).max(1.0);
        let (above, below) = load(&font.font, size).metrics();
        let line_height = f64::from(above + below) * em / size;
        let text = text.replace("\r\n", "\n").replace('\r', "\n");
        let count = text.split('\n').count() as f64;
        let free = (rect.height() - line_height * count).max(0.0);
        let mut y = rect.top + free * (f64::from(format.along) / 2.0) + f64::from(above) * em / size;
        let x = rect.left + rect.width() * (f64::from(format.across) / 2.0);
        let across = match format.across {
            0 => Across::Left,
            1 => Across::Center,
            _ => Across::Right,
        };
        let matrix = self.matrix()?;
        let mut clips = Rc::clone(&self.state.clips);
        if format.flags & 0x4000 == 0 && rect.width() > 0.0 && rect.height() > 0.0 {
            let path = Rc::new(transform(&rectangle(rect), &matrix));
            clips = self.with_clip(Clip { path, mix: Mix::And, rule: Rule::EvenOdd })?;
        }
        for line in text.split('\n') {
            let look = Look { text: &clean(line), font: &font, brush, across };
            self.text(&look, [x, y], &[], &matrix, Rc::clone(&clips), gdi)?;
            y += line_height;
        }
        Ok(())
    }

    /// A text with a place for each letter.
    fn placed_string(&mut self, flags: u32, cursor: &mut Cursor, gdi: &mut gdi::Player) -> Result<()> {
        let font = self.font(flags & 255)?;
        let brush = self.brush(cursor.u32()?, flags)?;
        let (options, has_matrix, count) = (cursor.u32()?, cursor.u32()?, cursor.count()?);
        if has_matrix > 1 {
            return malformed("a text is wrong");
        }
        let mut own = cursor.clone();
        cursor.take(count * 2)?;
        let follows = options & 4 != 0;
        let mut points = cursor.points(if follows && count > 0 { 1 } else { count }, 0)?;
        let extra = if has_matrix == 1 { cursor.matrix()? } else { Matrix::IDENTITY };
        cursor.finish()?;
        let Some(font) = font.filter(|_| options & 1 != 0 && options & 2 == 0) else {
            gdi.drawing.skip();
            return Ok(());
        };
        let whole = own.text(count)?;
        if whole.chars().count() != count {
            gdi.drawing.skip();
            return Ok(());
        }
        gdi.drawing.budget.points(count)?;
        let text = clean(&whole);
        if follows {
            let Some([mut x, y]) = points.pop() else {
                return Ok(());
            };
            let sized = Font { height: -self.em(&font)?, ..font.font.clone() };
            for c in text.chars() {
                points.push([x, y]);
                x += length(&sized, c.encode_utf8(&mut [0; 4]))?;
            }
        } else {
            let mut kept = whole.chars().map(|c| !is_unsafe(c));
            points.retain(|_| kept.next() == Some(true));
        }
        let Some(first) = points.first() else {
            return Ok(());
        };
        let matrix = extra.then(&self.matrix()?);
        let look = Look { text: &text, font: &font, brush, across: Across::Left };
        self.text(&look, *first, &points, &matrix, Rc::clone(&self.state.clips), gdi)
    }
}

/// The part of an ellipse that angles in degrees say.
fn part_of_ellipse(rect: Rect, start: f64, sweep: f64, ends: Ends) -> Option<Path> {
    if sweep.abs() >= 360.0 {
        return Some(ellipse(rect));
    }
    if sweep == 0.0 {
        return None;
    }
    let at = |angle: f64| {
        let angle = angle.to_radians();
        [
            (rect.left + rect.right) / 2.0 + rect.width() / 2.0 * angle.cos(),
            (rect.top + rect.bottom) / 2.0 + rect.height() / 2.0 * angle.sin(),
        ]
    };
    Some(arc(rect, at(start), at(start + sweep), sweep <= 0.0, ends))
}

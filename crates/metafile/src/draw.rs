//! What a drawing shows, whatever kind of file it comes from.

use std::rc::Rc;

use imgops::Image;

use crate::limits::{Budget, MAX_PICTURE_BYTES, MAX_PIXELS, MAX_SIDE, MAX_WORK};
use crate::read::Reader;
use crate::shape::{Brush, Clips, Color, Font, Path, Pen, Point, Rect, Rule, bounds};
use crate::{Error, Result, malformed};

pub struct Shape {
    pub path: Path,
    pub pen: Pen,
    pub brush: Brush,
    pub is_stroked: bool,
    pub is_filled: bool,
    pub rule: Rule,
    pub clips: Clips,
    /// How its colours are mixed with those below: 13 covers them.
    pub rop2: u32,
    pub miter_limit: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Across {
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    Top,
    Bottom,
    Baseline,
}

pub struct Text {
    pub text: String,
    pub origin: Point,
    /// Where each character is, if that is said.
    pub positions: Vec<Point>,
    pub font: Font,
    pub height: f64,
    /// In degrees.
    pub rotation: f64,
    pub across: Across,
    pub along: Along,
    pub color: Color,
    pub background: Color,
    pub is_opaque: bool,
    pub bounds: Option<Rect>,
    pub clips: Clips,
    /// Where the text after this one would be.
    pub end: Option<Point>,
}

/// The pixels of a picture.
#[derive(Clone)]
pub enum Pixels {
    /// As Windows keeps them: a header with its colours, and the lines.
    Dib {
        header: Vec<u8>,
        bits: Vec<u8>,
        has_alpha: bool,
    },
    Ready(Rc<Image<[u8; 4]>>),
}

pub struct Picture {
    pub pixels: Pixels,
    pub corners: [Point; 4],
    pub source: Option<Rect>,
    /// How its colours are mixed with those below.
    pub rop: u32,
    pub stretch_mode: u32,
    pub alpha: u8,
    pub clips: Clips,
}

pub enum Command {
    Shape(Shape),
    Text(Box<Text>),
    Picture(Picture),
    /// Everything becomes one colour, even a clear one.
    Clear {
        color: Color,
        bounds: Rect,
        clips: Clips,
    },
}

impl Command {
    pub fn clips(&self) -> &Clips {
        match self {
            Command::Shape(shape) => &shape.clips,
            Command::Text(text) => &text.clips,
            Command::Picture(picture) => &picture.clips,
            Command::Clear { clips, .. } => clips,
        }
    }

    /// About where something is to be seen.
    fn bounds(&self) -> Option<Rect> {
        match self {
            Command::Shape(shape) => bounds(&shape.path),
            Command::Text(text) => {
                let said = text.bounds.filter(|rect| rect.width() != 0.0 && rect.height() != 0.0);
                Some(said.unwrap_or_else(|| {
                    let mut width = (text.height * 0.6 * text.text.chars().count() as f64).max(text.height);
                    if let Some(end) = text.end {
                        width = width.max((end[0] - text.origin[0]).abs());
                    }
                    let part = match text.across {
                        Across::Left => 0.0,
                        Across::Center => 0.5,
                        Across::Right => 1.0,
                    };
                    let left = text.origin[0] - width * part;
                    let top = text.origin[1] - text.height;
                    Rect::new(left, top, left + width, text.origin[1] + text.height * 0.25)
                }))
            }
            Command::Picture(picture) => Rect::around(picture.corners),
            Command::Clear { bounds, .. } => Some(*bounds),
        }
    }
}

/// Everything found so far.
#[derive(Default)]
pub struct Drawing {
    pub commands: Vec<Command>,
    pub budget: Budget,
    /// Something in it cannot be shown as it should be.
    pub is_partial: bool,
}

impl Drawing {
    pub fn add(&mut self, command: Command) -> Result<()> {
        self.budget.command(command.clips().len())?;
        if let Command::Picture(Picture { pixels: Pixels::Dib { header, bits, .. }, .. }) = &command {
            self.budget.picture_bytes(dib_cost(header, bits)?)?;
        }
        self.commands.push(command);
        Ok(())
    }

    /// Something is left out or shown in another way.
    pub fn skip(&mut self) {
        self.is_partial = true;
    }

    pub fn bounds(&self) -> Option<Rect> {
        self.commands.iter().filter_map(Command::bounds).map(Rect::sorted).reduce(Rect::union)
    }
}

/// Width and height of a picture from its header.
pub fn dib_size(header: &[u8]) -> Result<(usize, usize)> {
    let reader = Reader(header);
    let (w, h) = match reader.u32(0)? {
        12 => {
            reader.part(0, 12)?;
            (i64::from(reader.u16(4)?), i64::from(reader.u16(6)?))
        }
        size @ 40.. => {
            reader.part(0, size as usize)?;
            (i64::from(reader.i32(4)?), i64::from(reader.i32(8)?).abs())
        }
        _ => return malformed("the header of a picture is too short"),
    };
    if w <= 0 || h <= 0 || w * h > MAX_PIXELS as i64 {
        return Err(Error::Limit("a picture is too large"));
    }
    Ok((w as usize, h as usize))
}

/// How much memory a picture takes, after a check that its pixels are there.
fn dib_cost(header: &[u8], bits: &[u8]) -> Result<usize> {
    let size = header.len() + bits.len();
    if size > MAX_PICTURE_BYTES {
        return Err(Error::Limit("a picture is too large"));
    }
    let (w, h) = dib_size(header)?;
    let reader = Reader(header);
    let is_core = reader.u32(0)? == 12;
    let depth = usize::from(reader.u16(if is_core { 10 } else { 14 })?);
    let packing = if is_core { 0 } else { reader.u32(16)? };
    if matches!(packing, 0 | 3 | 6) {
        if !matches!(depth, 1 | 4 | 8 | 16 | 24 | 32) {
            return malformed("a picture has a wrong number of bits");
        }
        if (w * depth).div_ceil(32) * 4 * h > bits.len() {
            return malformed("the pixels of a picture are cut off");
        }
    }
    Ok(w * h * 4 + size)
}

/// A drawing with its size, ready to be drawn.
pub struct Document {
    pub bounds: Rect,
    pub w: usize,
    pub h: usize,
    pub commands: Vec<Command>,
}

/// How often all pixels may be touched at most.
fn work(commands: &[Command]) -> usize {
    commands.iter().map(|command| 1 + command.clips().len()).sum::<usize>().max(1)
}

impl Document {
    pub fn new(drawing: Drawing, bounds: Option<Rect>, size: Option<(f64, f64)>) -> Result<Self> {
        let is_empty = |rect: &Rect| rect.width().abs() < 1e-9 || rect.height().abs() < 1e-9;
        let bounds = bounds.filter(|rect| !is_empty(rect)).or_else(|| drawing.bounds().filter(|rect| !is_empty(rect)));
        let bounds = bounds.ok_or(Error::Unsupported("the drawing shows nothing"))?.sorted();
        let whole = |v: f64| pyext::round0(v).max(1.0);
        let (w, h) = size.unwrap_or_else(|| (whole(bounds.width()), whole(bounds.height())));
        let (w, h) = fit(w, h, work(&drawing.commands))?;
        Ok(Self { bounds, w, h, commands: drawing.commands })
    }

    pub fn work(&self) -> usize {
        work(&self.commands)
    }

    /// How many times larger it is drawn, so that edges are smooth.
    pub fn scale(&self, highest: usize) -> usize {
        if self.commands.iter().any(|command| matches!(command, Command::Picture(_))) {
            return 1;
        }
        let fits = |scale: &usize| {
            let (w, h) = (self.w * scale, self.h * scale);
            w.max(h) <= MAX_SIDE && w * h <= MAX_PIXELS && w * h * self.work() <= MAX_WORK
        };
        [4, 2].into_iter().filter(|scale| *scale <= highest).find(fits).unwrap_or(1)
    }
}

/// A size that is allowed for so many steps.
pub fn check_size(w: usize, h: usize, work: usize) -> Result<()> {
    if w == 0 || h == 0 || w.max(h) > MAX_SIDE || w * h > MAX_PIXELS || w * h * work > MAX_WORK {
        return Err(Error::Limit("the drawing is too large"));
    }
    Ok(())
}

/// The largest size with these proportions that is allowed.
fn fit(w: f64, h: f64, work: usize) -> Result<(usize, usize)> {
    check_size(1, 1, work)?;
    let (side, pixels) = (MAX_SIDE as f64, MAX_PIXELS as f64);
    let mut scale = (side / h).min((side / w).min(1.0));
    if w * h * scale * scale > pixels {
        scale = scale.min((pixels / (w * h)).sqrt());
    }
    let mut size = [w, h].map(|v| pyext::round0(v * scale).max(1.0) as usize);
    let most = MAX_PIXELS.min(MAX_WORK / work);
    if size[0] * size[1] > most {
        let scale = (most as f64 / (size[0] * size[1]) as f64).sqrt();
        size = size.map(|v| ((v as f64 * scale) as usize).max(1));
        // The short side is not under one pixel.
        if size[0] * size[1] > most {
            if size[0] >= size[1] {
                size[0] = most / size[1];
            } else {
                size[1] = most / size[0];
            }
        }
    }
    check_size(size[0], size[1], work)?;
    Ok((size[0], size[1]))
}

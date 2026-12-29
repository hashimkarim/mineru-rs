//! Text with the fonts of the system, measured and drawn as Pillow does it:
//! FreeType for the glyphs, HarfBuzz's rules for their places.

mod find;
mod layout;

use std::ffi::{c_int, c_long, c_uint, c_void};
use std::sync::Arc;

use imgops::Gray;

pub use find::{Style, find};

#[repr(C)]
#[derive(Default)]
struct RawGlyph {
    x_min: c_int,
    y_min: c_int,
    x_max: c_int,
    y_max: c_int,
    left: c_int,
    top: c_int,
    width: c_uint,
    rows: c_uint,
    pitch: c_int,
    pixels: usize,
}

unsafe extern "C" {
    fn glyphs_open(data: *const u8, size: c_long, pixels: c_int) -> *mut c_void;
    fn glyphs_close(face: *mut c_void);
    fn glyphs_metrics(face: *const c_void, out: *mut c_long);
    fn glyphs_index(face: *const c_void, character: c_uint) -> c_uint;
    fn glyphs_advance(face: *const c_void, glyph: c_uint) -> c_long;
    fn glyphs_hinted_advance(face: *mut c_void, glyph: c_uint) -> c_long;
    fn glyphs_kerning(face: *const c_void, left: c_uint, right: c_uint) -> c_long;
    fn glyphs_load(face: *mut c_void, glyph: c_uint, is_drawn: c_int, out: *mut RawGlyph) -> c_int;
}

/// A glyph that cannot be read.
#[derive(Debug)]
pub struct Broken;

pub type Result<T> = std::result::Result<T, Broken>;

/// What of a text is at the point where it is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Across {
    Left,
    Middle,
    Right,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Along {
    Ascender,
    Baseline,
    Descender,
}

pub type Anchor = (Across, Along);

/// A font of one size. It is not shared between threads.
pub struct Face {
    raw: *mut c_void,
    /// The file, which FreeType reads from.
    data: Arc<[u8]>,
    ascender: i32,
    descender: i32,
    /// 16.16 parts of 1/64 pixel for a unit of the font.
    scale: i64,
    units: i64,
    /// Glyphs are put after each other without HarfBuzz's rules.
    is_plain: bool,
}

impl Drop for Face {
    fn drop(&mut self) {
        // SAFETY: made by `glyphs_open`, and closed only here.
        unsafe { glyphs_close(self.raw) }
    }
}

/// 26.6 to whole pixels.
fn pixel(v: i32) -> i32 {
    ((v + 32) & -64) >> 6
}

/// Where glyphs are, relative to the point where the text is drawn.
struct Bounds {
    left: i32,
    top: i32,
    width: i32,
    height: i32,
}

/// The pixels of a text, and how far they are from the point where it is drawn.
pub struct Drawn {
    pub mask: Gray,
    pub x: i32,
    pub y: i32,
}

impl Face {
    /// Opens a font file. `None` if it is no font.
    pub fn open(data: Arc<[u8]>, pixels: u32) -> Option<Self> {
        // SAFETY: the data lives as long as the face, and never moves.
        let raw = unsafe { glyphs_open(data.as_ptr(), data.len() as c_long, pixels as c_int) };
        if raw.is_null() {
            return None;
        }
        let mut metrics = [0; 4];
        // SAFETY: four numbers are written.
        unsafe { glyphs_metrics(raw, metrics.as_mut_ptr()) };
        // The numbers of C have another size on Windows.
        #[allow(clippy::unnecessary_cast)]
        let [ascender, descender, scale, units] = metrics.map(|metric: c_long| metric as i64);
        Some(Self { raw, data, ascender: ascender as i32, descender: descender as i32, scale, units, is_plain: false })
    }

    /// Pillow's own font, for systems without any.
    pub fn own(pixels: u32) -> Self {
        let mut own = Self::open(include_bytes!("aileron.ttf").as_slice().into(), pixels).expect("a good font");
        own.is_plain = true;
        own
    }

    /// How far the font goes above and below the line, in pixels.
    pub fn metrics(&self) -> (i32, i32) {
        (pixel(self.ascender), -pixel(self.descender))
    }

    fn index(&self, c: char) -> u32 {
        // SAFETY: the face is open.
        unsafe { glyphs_index(self.raw, c.into()) }
    }

    /// In 1/64 pixels, as HarfBuzz rounds it.
    fn advance(&self, glyph: u32) -> i32 {
        // SAFETY: the face is open.
        ((unsafe { glyphs_advance(self.raw, glyph) } + (1 << 9)) >> 10) as i32
    }

    fn hinted_advance(&self, glyph: u32) -> i32 {
        // SAFETY: the face is open, and used by one thread only.
        (unsafe { glyphs_hinted_advance(self.raw, glyph) } as i32).max(0)
    }

    fn kerning(&self, left: u32, right: u32) -> i32 {
        // SAFETY: the face is open.
        unsafe { glyphs_kerning(self.raw, left, right) as i32 }
    }

    fn load(&self, glyph: u32, is_drawn: bool) -> Result<RawGlyph> {
        let mut out = RawGlyph::default();
        // SAFETY: the face is open, and used by one thread only.
        let error = unsafe { glyphs_load(self.raw, glyph, is_drawn.into(), &raw mut out) };
        if error == 0 { Ok(out) } else { Err(Broken) }
    }

    /// How far a text moves the pen, in pixels.
    pub fn length(&self, text: &str) -> f64 {
        f64::from(self.layout(text).iter().map(|glyph| glyph.x_advance).sum::<i32>()) / 64.0
    }

    fn bounds(&self, glyphs: &[layout::Glyph], (across, along): Anchor) -> Result<Bounds> {
        let mut pen = 0;
        let (mut x_min, mut x_max, mut y_min, mut y_max) = (0, 0, 0, 0);
        for glyph in glyphs {
            let (x, y) = (pixel(pen + glyph.x_offset), pixel(glyph.y_offset));
            pen += glyph.x_advance;
            x_max = x_max.max(pixel(pen));
            let raw = self.load(glyph.index, false)?;
            x_max = x_max.max(raw.x_max + x);
            x_min = x_min.min(raw.x_min + x);
            y_max = y_max.max(raw.y_max + y);
            y_min = y_min.min(raw.y_min + y);
        }
        let x = match across {
            _ if glyphs.is_empty() => 0,
            Across::Left => 0,
            Across::Middle => pixel(pen / 2),
            Across::Right => pixel(pen),
        };
        let y = match along {
            _ if glyphs.is_empty() => 0,
            Along::Ascender => pixel(self.ascender),
            Along::Baseline => 0,
            Along::Descender => pixel(self.descender),
        };
        Ok(Bounds { left: x_min - x, top: y - y_max, width: x_max - x_min, height: y_max - y_min })
    }

    /// Left, top, right and bottom of a text around the point where it is
    /// drawn, in pixels.
    pub fn bbox(&self, text: &str, anchor: Anchor) -> Result<[i32; 4]> {
        let Bounds { left, top, width, height } = self.bounds(&self.layout(text), anchor)?;
        Ok([left, top, left + width, top + height])
    }

    /// Draws a text at a point with these parts of a pixel.
    pub fn draw(&self, text: &str, anchor: Anchor, start: [f32; 2]) -> Result<Drawn> {
        let glyphs = self.layout(text);
        let Bounds { left, top, width, height } = self.bounds(&glyphs, anchor)?;
        let grown = |size: i32, start: f32| (f64::from(size) + f64::from(start).ceil()).max(0.0) as usize;
        let mut mask = Gray::new(grown(width, start[0]), grown(height, start[1]), 0);
        if glyphs.is_empty() || mask.data.is_empty() {
            return Ok(Drawn { mask, x: left, y: top });
        }
        // Where the first and the highest pixels really are.
        let (mut pen, mut x_min, mut y_max) = ([0, 0], 0, 0);
        for glyph in &glyphs {
            let (x, y) = (pixel(pen[0] + glyph.x_offset), pixel(pen[1] + glyph.y_offset));
            let raw = self.load(glyph.index, true)?;
            y_max = y_max.max(raw.top + y);
            x_min = x_min.min(raw.left + x);
            pen = [pen[0] + glyph.x_advance, pen[1] + glyph.y_advance];
        }
        let place = |v: f32| f64::from(v * 64.0).round() as i32;
        let mut pen = [place(-x_min as f32 + start[0]), place(-y_max as f32 - start[1])];
        for glyph in &glyphs {
            let (x, y) = (pixel(pen[0] + glyph.x_offset), pixel(pen[1] + glyph.y_offset));
            let raw = self.load(glyph.index, true)?;
            blend(&mut mask, &raw, x + raw.left, -(y + raw.top));
            pen = [pen[0] + glyph.x_advance, pen[1] + glyph.y_advance];
        }
        Ok(Drawn { mask, x: left, y: top })
    }
}

/// Adds a glyph to what is there.
fn blend(mask: &mut Gray, raw: &RawGlyph, x: i32, y: i32) {
    if raw.pixels == 0 {
        return;
    }
    let columns = (-x).max(0)..(raw.width as i32).min(mask.w as i32 - x);
    for row in 0..raw.rows as i32 {
        if !(0..mask.h as i32).contains(&(y + row)) || columns.is_empty() {
            continue;
        }
        let first = raw.pixels as isize + row as isize * raw.pitch as isize;
        // SAFETY: FreeType keeps the pixels until the next glyph is read.
        let from = unsafe { std::slice::from_raw_parts(first as *const u8, raw.width as usize) };
        let to = mask.row_mut((y + row) as usize);
        for column in columns.clone() {
            let (over, under) = (from[column as usize], &mut to[(x + column) as usize]);
            if over > 0 {
                let rest = u32::from(*under) * (255 - u32::from(over)) + 128;
                *under = (u32::from(over) + (((rest >> 8) + rest) >> 8)).min(255) as u8;
            }
        }
    }
}

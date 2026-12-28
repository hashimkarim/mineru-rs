//! Draws a document as pixels, as Pillow would.

mod paths;
mod picture;
mod pixels;
mod surface;
mod text;

use std::collections::HashMap;
use std::rc::Rc;

use imgops::Image;
use pictures::Pixels;

pub use paths::Drawer;
pub use picture::{cropped, placed};
use pixels::{over, sharpen};
use surface::{Area, Surface};
pub use text::{aligned, background};

use crate::draw::{Command, Document, check_size};
use crate::shape::{Clips, Color, Matrix, Mix, Point, Rect};
use crate::{Error, Result};

pub type Canvas = Image<[u8; 4]>;
type Mask = Surface<u8>;

/// How large all pictures and masks that are kept may be together.
const KEPT_BYTES: usize = 64 << 20;

/// From the places in a document to pixels.
pub fn matrix(document: &Document, scale: usize) -> Matrix {
    let bounds = document.bounds;
    let x = (document.w * scale) as f64 / bounds.width();
    let y = (document.h * scale) as f64 / bounds.height();
    Matrix { a: x, d: y, e: -bounds.left * x, f: -bounds.top * y, ..Matrix::IDENTITY }
}

/// The box around a rectangle on the canvas.
pub fn mapped(rect: &Rect, matrix: &Matrix) -> Rect {
    let [a, b, c, d] = rect.corners().map(|point: Point| matrix.point(point));
    Rect::around([b, c, d]).map_or(*rect, |rest| Rect::around([a]).unwrap_or(rest).union(rest))
}

/// How the bits of colours are mixed with those below.
#[derive(Clone, Copy)]
enum Mixing {
    Over,
    /// Leaves everything as it is.
    Nothing,
    Bits(fn(u8, u8) -> u8),
}

impl Mixing {
    fn of_shape(rop2: u32) -> Self {
        Self::Bits(match rop2 {
            13 => return Self::Over,
            11 => return Self::Nothing,
            1 => |_, _| 0,
            2 => |to, from| !(to | from),
            3 => |to, from| to & !from,
            4 => |_, from| !from,
            5 => |to, from| from & !to,
            6 => |to, _| !to,
            8 => |to, from| !(to & from),
            9 => |to, from| to & from,
            10 => |to, from| !(to ^ from),
            12 => |to, from| to | !from,
            14 => |to, from| from | !to,
            15 => |to, from| to | from,
            16 => |_, _| 255,
            _ => |to, from| to ^ from,
        })
    }

    fn of_picture(rop: u32) -> Self {
        Self::of_shape(match rop {
            0x0088_00c6 => 9,
            0x00ee_0086 => 15,
            0x0066_0046 => 7,
            0x0055_0009 => 6,
            0x0000_0042 => 1,
            0x00ff_0062 => 16,
            _ => 13,
        })
    }

    /// Puts one pixel over another.
    fn apply(self, to: &mut [u8; 4], from: [u8; 4]) {
        match self {
            Mixing::Over => *to = over(*to, from),
            Mixing::Nothing => {}
            Mixing::Bits(mix) => {
                let alpha = from[3];
                if alpha != 0 {
                    let mixed = [mix(to[0], from[0]), mix(to[1], from[1]), mix(to[2], from[2]), to[3].max(alpha)];
                    *to = pixels::blend(alpha, *to, mixed);
                }
            }
        }
    }
}

/// What is kept while a canvas is drawn.
struct Painter {
    matrix: Matrix,
    w: usize,
    h: usize,
    canvas: Canvas,
    /// Used again for each command, so that only what was drawn is cleared.
    layer: Surface<[u8; 4]>,
    /// The latest clipping regions, the last one at the end.
    clips: Vec<(Clips, Rc<Mask>)>,
    hatches: HashMap<u32, Mask>,
}

impl Painter {
    /// Where a clipping region lets something through. `None` is everywhere.
    fn clip(&mut self, clips: &Clips, drawer: &mut Drawer) -> Result<Option<Rc<Mask>>> {
        if clips.is_empty() {
            return Ok(None);
        }
        let known = self.clips.iter().rposition(|(known, _)| Rc::ptr_eq(known, clips) || known == clips);
        if let Some(at) = known {
            let entry = self.clips.remove(at);
            let mask = Rc::clone(&entry.1);
            self.clips.push(entry);
            return Ok(Some(mask));
        }
        let mut mask = Surface::new(self.w, self.h);
        mask.fill(255);
        let mut own = Surface::new(self.w, self.h);
        for clip in clips.iter() {
            own.clear();
            drawer.fill(&clip.path, &self.matrix, clip.rule, &mut own)?;
            for (to, from) in mask.image.data.iter_mut().zip(&own.image.data) {
                *to = match clip.mix {
                    Mix::Copy => *from,
                    Mix::And => *to & from,
                    Mix::Or => *to | from,
                    Mix::Xor => *to ^ from,
                    Mix::Diff => *to & !from,
                };
            }
        }
        let mask = Rc::new(mask);
        let size = (self.w * self.h).max(1);
        if size <= KEPT_BYTES {
            let most = KEPT_BYTES / size;
            if self.clips.len() >= most {
                self.clips.remove(0);
            }
            self.clips.push((Rc::clone(clips), Rc::clone(&mask)));
        }
        Ok(Some(mask))
    }

    /// Puts the layer on the canvas.
    fn merge(&mut self, clip: Option<&Mask>, mixing: Mixing) {
        let Area { left, top, right, bottom } = self.layer.area;
        for y in top..bottom {
            let from = &self.layer.image.row(y)[left..right];
            let to = &mut self.canvas.row_mut(y)[left..right];
            match clip {
                None => to.iter_mut().zip(from).for_each(|(to, from)| mixing.apply(to, *from)),
                Some(clip) => {
                    let through = &clip.image.row(y)[left..right];
                    for ((to, from), through) in to.iter_mut().zip(from).zip(through) {
                        if *through != 0 {
                            mixing.apply(to, *from);
                        }
                    }
                }
            }
        }
        self.layer.clear();
    }

    fn clear(&mut self, color: Color, clip: Option<&Mask>) {
        let color = color.rgba();
        match clip {
            None => self.canvas.data.fill(color),
            Some(clip) => {
                let each = self.canvas.data.iter_mut().zip(&clip.image.data);
                each.filter(|(_, through)| **through != 0).for_each(|(to, _)| *to = color);
            }
        }
    }
}

/// Draws a document `scale` times larger than it is.
pub fn draw(document: &Document, scale: usize, drawer: &mut Drawer) -> Result<Canvas> {
    let (w, h) = (document.w * scale, document.h * scale);
    check_size(w, h, document.work())?;
    let mut painter = Painter {
        matrix: matrix(document, scale),
        w,
        h,
        canvas: Canvas::new(w, h, [255, 255, 255, 0]),
        layer: Surface::new(w, h),
        clips: Vec::new(),
        hatches: HashMap::new(),
    };
    for command in &document.commands {
        match command {
            Command::Clear { color, clips, .. } => {
                let clip = painter.clip(clips, drawer)?;
                painter.clear(*color, clip.as_deref());
            }
            Command::Shape(shape) => {
                drawer.shape(shape, &painter.matrix, scale, &mut painter.layer, &mut painter.hatches)?;
                let clip = painter.clip(&shape.clips, drawer)?;
                painter.merge(clip.as_deref(), Mixing::of_shape(shape.rop2));
            }
            Command::Text(text) => {
                text::draw(text, &painter.matrix, &mut painter.layer)?;
                let clip = painter.clip(&text.clips, drawer)?;
                painter.merge(clip.as_deref(), Mixing::Over);
            }
            Command::Picture(picture) => {
                if let Some((image, corners)) = cropped(picture)? {
                    picture::draw(&image, corners, &painter.matrix, picture.stretch_mode, &mut painter.layer);
                }
                let clip = painter.clip(&picture.clips, drawer)?;
                painter.merge(clip.as_deref(), Mixing::of_picture(picture.rop));
            }
        }
    }
    Ok(painter.canvas)
}

/// Draws a document in its own size with smooth edges.
pub fn smooth(document: &Document, drawer: &mut Drawer) -> Result<Canvas> {
    let scale = document.scale(4);
    let canvas = draw(document, scale, drawer)?;
    if scale == 1 {
        return Ok(canvas);
    }
    let Pixels::Rgba(small) = Pixels::Rgba(canvas).resize(document.w, document.h) else {
        return Err(Error::Unsupported("the picture has another kind of pixels"));
    };
    Ok(sharpen(&small))
}

/// A PNG file, which may say how many dots per inch it has.
pub fn png(image: &Canvas, dpi: Option<u32>) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    let mut encoder = png::Encoder::new(&mut out, image.w as u32, image.h as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_pixel_dims(dpi.map(|dpi| {
        let density = (f64::from(dpi) / 0.0254 + 0.5) as u32;
        png::PixelDimensions { xppu: density, yppu: density, unit: png::Unit::Meter }
    }));
    let written = encoder.write_header().and_then(|mut writer| writer.write_image_data(image.data.as_flattened()));
    written.map_err(|_| Error::Limit("the picture cannot be written"))?;
    Ok(out)
}

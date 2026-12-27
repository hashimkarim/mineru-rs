//! Seals and the tables they are stamped on: the port of
//! `backend/analysis/pdf/seals.py`.

use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use blocks::block::{Block, Kind};
use imgops::Rgb;
use native::geom::{self, BBox};

use vision::{bent, detect, text};

use crate::ocr::{Pixels, crop, whole};

/// A pixel is red if red exceeds the other colours by this.
const RED: i16 = 48;

fn excess([r, g, b]: [u8; 3]) -> i16 {
    i16::from(r) - i16::from(g.max(b))
}

/// Whether enough of a picture is red for a red seal.
fn is_red(image: &Rgb) -> bool {
    let red = image.data.iter().filter(|p| excess(**p) >= RED).count();
    red as f64 / image.data.len() as f64 >= 0.03
}

pub fn is_seal(block: &Block) -> bool {
    block.kind == Kind::Image && block.sub_type.as_deref() == Some("seal")
}

/// Whitens the light red of seals in the image of a table, so that only what
/// is printed there is read. `on_page` gives the pixels of a block, and
/// `place` is the table's. Returns whether anything was changed.
pub fn bleach(
    table: &mut Rgb,
    place: Pixels,
    own: &BBox,
    page: &Rgb,
    blocks: &[Block],
    on_page: &dyn Fn(&Block) -> Option<BBox>,
) -> bool {
    let pictures: Vec<BBox> =
        blocks.iter().filter(|b| b.kind == Kind::Image && !is_seal(b)).filter_map(on_page).collect();
    let stamp = |block: &Block| {
        let bbox = on_page(block)?;
        let place = whole(&bbox, Some((page.w, page.h)))?;
        let is_free = pictures.iter().all(|p| geom::share_of_smaller(&bbox, p) <= 0.0);
        let is_on_table = geom::share_of_smaller(&bbox, own) > 0.0;
        (is_free && is_on_table && is_red(&crop(page, place))).then_some(place)
    };
    let stamps: Vec<Pixels> = blocks.iter().filter(|b| is_seal(b)).filter_map(stamp).collect();
    if stamps.is_empty() {
        return false;
    }
    let [x0, y0, x1, y1] = place;
    let mut inside = vec![false; table.data.len()];
    let mut near = vec![false; table.data.len()];
    let mark = |map: &mut [bool], [left, top, right, bottom]: Pixels| {
        let within = |v: i64, most: usize| v.clamp(0, most as i64) as usize;
        let (left, right) = (within(left, table.w), within(right, table.w));
        for y in within(top, table.h)..within(bottom, table.h) {
            map[y * table.w + left..y * table.w + right.max(left)].fill(true);
        }
    };
    for [sx, sy, ex, ey] in stamps {
        let (left, top) = ((sx - x0).max(0), (sy - y0).max(0));
        let (right, bottom) = (x1.min(ex) - x0, y1.min(ey) - y0);
        mark(&mut inside, [left, top, right, bottom]);
        // The seal may be a little larger than its box.
        let pad = pyext::round0((right - left).max(bottom - top) as f64 * 0.05) as i64;
        mark(&mut near, [left - pad, top - pad, right + pad, bottom + pad]);
    }
    // If other things are red as well, the colour says nothing.
    if table.data.iter().zip(&near).any(|(p, near)| !near && excess(*p) >= RED) {
        return false;
    }
    let mut is_changed = false;
    for (pixel, _) in table.data.iter_mut().zip(inside).filter(|(_, inside)| *inside) {
        let [r, g, b] = *pixel;
        if excess(*pixel) > 0 && r >= 224 && g.min(b) >= 96 {
            *pixel = [255; 3];
            is_changed = true;
        }
    }
    is_changed
}

/// Whether dark strokes follow each other in both directions, as in print.
fn has_print(image: &Rgb) -> bool {
    let is_dark = |x: usize, y: usize| {
        let [r, g, b] = image.data[y * image.w + x];
        let (most, least) = (r.max(g).max(b), r.min(g).min(b));
        most < 160 && most - least < 24
    };
    let dark: Vec<bool> =
        (0..image.h).flat_map(|y| (0..image.w).map(move |x| (x, y))).map(|(x, y)| is_dark(x, y)).collect();
    let changes = |lines: usize, length: usize, at: &dyn Fn(usize, usize) -> usize| {
        let many = |line: &usize| (1..length).filter(|i| dark[at(*line, *i)] != dark[at(*line, i - 1)]).count() >= 6;
        (0..lines).filter(many).count() as f64 / lines as f64 >= 0.04
    };
    changes(image.w, image.h, &|x, y| y * image.w + x) && changes(image.h, image.w, &|y, x| y * image.w + x)
}

/// Removes print from the image of a red seal that is stamped on a table.
pub fn isolate(image: Rgb, seal: &BBox, tables: &[BBox]) -> Rgb {
    let is_on_table = tables.iter().any(|t| geom::share_of_smaller(seal, t) > 0.0);
    if !is_on_table || !is_red(&image) || !has_print(&image) {
        return image;
    }
    let mut image = image;
    for pixel in &mut image.data {
        let most = pixel[0].max(pixel[1]).max(pixel[2]);
        *pixel = pixel.map(|v| 255 - (most - v));
    }
    image
}

/// Reads what is written on seals.
pub struct Reader {
    path: PathBuf,
    detector: Mutex<Option<Arc<detect::Model>>>,
}

impl Reader {
    /// `path` is that of the model that finds the lines on seals.
    pub fn new(path: PathBuf) -> Self {
        Self { path, detector: Mutex::new(None) }
    }

    fn detector(&self) -> vision::Result<Arc<detect::Model>> {
        let mut open = self.detector.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(model) = &*open {
            return Ok(model.clone());
        }
        Ok(open.insert(Arc::new(detect::Model::open_for_seals(&self.path)?)).clone())
    }

    /// The text on a seal, one line for each line found.
    pub fn read(&self, image: &Rgb, reader: &text::Model) -> vision::Result<String> {
        let outlines = self.detector()?.polygons(image)?;
        let lines: Vec<Rgb> =
            bent::order(&outlines).into_iter().filter_map(|at| bent::cut(image, &outlines[at])).collect();
        let read = reader.read(&lines, false)?;
        let texts: Vec<&str> = read.iter().map(|r| pyext::strip(&r.text)).filter(|text| !text.is_empty()).collect();
        Ok(texts.join("\n"))
    }
}

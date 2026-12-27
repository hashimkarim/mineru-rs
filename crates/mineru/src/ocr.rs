//! Finds and reads the lines in regions of a page: the port of
//! `model/ocr/{geometry,results}.py` and `backend/analysis/pdf/ocr.py`.

use imgops::{Image, Rgb};
use native::geom::{self, BBox};
use vision::shapes::{Point, Quad, UPRIGHT_RATIO, cut, lay_down};
use vision::{detect, text};

/// A reading must be at least this certain.
const MIN_SCORE: f64 = 0.5;
/// Narrower boxes are remains of formulas.
const MIN_WIDTH: f64 = 3.0;
/// The white space around a region where lines are looked for.
const MARGIN: usize = 50;
/// Only in lines this many times as wide as high are parts joined.
const LINE_RATIO: f32 = 4.0;

/// Misreadings of marks in upright boxes.
const NOISE: [&str; 21] = [
    "（204号",
    "（20",
    "（2",
    "（2号",
    "（20号",
    "号",
    "（204",
    "(cid:)",
    "(ci:)",
    "(cd:1)",
    "cd:)",
    "c)",
    "(cd:)",
    "c",
    "id:)",
    ":)",
    "√:)",
    "√i:)",
    "−i:)",
    "−:",
    "i:)",
];

/// Whole pixels: left, top, right, bottom.
pub type Pixels = [i64; 4];

/// The pixels that a box touches, within an image of this size if one is given.
pub fn whole(b: &BBox, within: Option<(usize, usize)>) -> Option<Pixels> {
    let mut out = [b[0].floor() as i64, b[1].floor() as i64, b[2].ceil() as i64, b[3].ceil() as i64];
    if let Some((w, h)) = within {
        out.iter_mut().zip([w, h, w, h]).for_each(|(v, most)| *v = (*v).clamp(0, most as i64));
    }
    (out[2] > out[0] && out[3] > out[1]).then_some(out)
}

pub fn crop(image: &Rgb, [x0, y0, x1, y1]: Pixels) -> Rgb {
    image.crop(x0 as usize, y0 as usize, x1 as usize, y1 as usize)
}

/// Paints boxes white.
pub fn mask(image: &mut Rgb, boxes: &[BBox]) {
    for bbox in boxes {
        let Some([x0, y0, x1, y1]) = whole(bbox, Some((image.w, image.h))) else { continue };
        (y0..y1).for_each(|y| image.row_mut(y as usize)[x0 as usize..x1 as usize].fill([255; 3]));
    }
}

/// From the top down, and lines of about one height from left to right.
pub fn sort(quads: &mut [Quad]) {
    quads.sort_by(|a, b| a[0][1].total_cmp(&b[0][1]).then(a[0][0].total_cmp(&b[0][0])));
    for i in 0..quads.len().saturating_sub(1) {
        for j in (0..=i).rev() {
            let (a, b) = (quads[j][0], quads[j + 1][0]);
            if (b[1] - a[1]).abs() >= 10.0 || b[0] >= a[0] {
                break;
            }
            quads.swap(j, j + 1);
        }
    }
}

/// Whether a box is clearly no level rectangle.
macro_rules! is_slanted {
    ($quad:expr) => {{
        let [a, b, c, d] = $quad;
        let height = ((d[1] - a[1]) + (c[1] - b[1])) / 2.0;
        !(0.8 * height <= c[1] - a[1] && c[1] - a[1] <= 1.2 * height)
    }};
}

type Level = [f32; 4];

fn level(q: &Quad) -> Level {
    [q[0][0], q[0][1], q[1][0], q[2][1]]
}

fn corners([x0, y0, x1, y1]: Level) -> Quad {
    [[x0, y0], [x1, y0], [x1, y1], [x0, y1]]
}

fn overlap_y(a: &Level, b: &Level) -> f32 {
    let least = (a[3] - a[1]).min(b[3] - b[1]);
    if least > 0.0 { (a[3].min(b[3]) - a[1].max(b[1])).max(0.0) / least } else { 0.0 }
}

/// Joins the boxes of one line that overlap. Slanted ones come last.
pub fn join(quads: Vec<Quad>) -> Vec<Quad> {
    let (slanted, straight): (Vec<Quad>, Vec<Quad>) = quads.into_iter().partition(|q| is_slanted!(q));
    let mut boxes: Vec<Level> = straight.iter().map(level).collect();
    boxes.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let mut out = Vec::new();
    for line in boxes.chunk_by_mut(|a, b| overlap_y(b, a) > 0.6) {
        let hull = line.iter().copied().reduce(union).unwrap_or_default();
        if hull[2] - hull[0] <= (hull[3] - hull[1]) * LINE_RATIO {
            out.extend(line.iter().copied().map(corners));
            continue;
        }
        line.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut joined: Vec<Level> = Vec::new();
        for b in line {
            match joined.last_mut() {
                Some(last) if last[2] >= b[0] => *last = union(*last, *b),
                _ => joined.push(*b),
            }
        }
        out.extend(joined.into_iter().map(corners));
    }
    out.extend(slanted);
    out
}

fn union(a: Level, b: Level) -> Level {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// Cuts what `masks` cover out of the level boxes.
fn cut_out(quads: Vec<Quad>, masks: &[BBox]) -> Vec<Quad> {
    let (slanted, straight): (Vec<Quad>, Vec<Quad>) = quads.into_iter().partition(|q| is_slanted!(q));
    let mut out = Vec::new();
    for quad in &straight {
        let b = level(quad).map(f64::from);
        let on_line = masks.iter().filter(|m| geom::overlap_y(&b, m) > 0.8);
        let mut holes: Vec<[f64; 2]> = on_line.map(|m| [m[0], m[2]]).collect();
        holes.sort_by(|a, b| a[0].total_cmp(&b[0]));
        let mut merged: Vec<[f64; 2]> = Vec::new();
        for hole in holes {
            match merged.last_mut() {
                Some(last) if last[1] >= hole[0] => last[1] = last[1].max(hole[1]),
                _ => merged.push(hole),
            }
        }
        let mut start = b[0];
        let mut add = |x0: f64, x1: f64| out.push(corners([x0 as f32, b[1] as f32, x1 as f32, b[3] as f32]));
        for [from, to] in merged {
            if from > b[2] || to < start {
                continue;
            }
            if start < from {
                add(start, from - 1.0);
            }
            start = start.max(to + 1.0);
        }
        if start <= b[2] {
            add(start, b[2]);
        }
    }
    out.extend(slanted);
    out
}

/// A region of a page where lines are looked for.
#[derive(Clone, Debug, Default)]
pub struct Area {
    pub bbox: Pixels,
    /// What does not count as text, in pixels of the page.
    pub masks: Vec<BBox>,
    /// Upright lines are read from the top down, not from the bottom up.
    pub is_clockwise: bool,
    /// Text that is hard to see is looked for as well.
    pub looks_twice: bool,
}

/// A line that was found on a page, as it stands in the image and turned for
/// reading.
pub struct Strip {
    pub bbox: Pixels,
    pub image: Rgb,
    /// It was only found by looking twice.
    pub is_second: bool,
}

/// The lines in a region of a page.
pub fn find(model: &detect::Model, page: &Rgb, area: &Area) -> vision::Result<Vec<Strip>> {
    let [x0, y0, x1, y1] = area.bbox;
    let (w, h) = ((x1 - x0) as usize, (y1 - y0) as usize);
    let mut image = Image::new(w + 2 * MARGIN, h + 2 * MARGIN, [255; 3]);
    for y in 0..h {
        let from = &page.row(y0 as usize + y)[x0 as usize..x1 as usize];
        image.row_mut(MARGIN + y)[MARGIN..MARGIN + w].copy_from_slice(from);
    }
    let shift = [x0 as f64 - MARGIN as f64, y0 as f64 - MARGIN as f64];
    let on_area = |b: &BBox| [b[0] - shift[0], b[1] - shift[1], b[2] - shift[0], b[3] - shift[1]];
    let is_near = |b: &BBox| b[2] >= 0.0 && b[3] >= 0.0 && b[0] <= image.w as f64 && b[1] <= image.h as f64;
    let masks: Vec<BBox> = area.masks.iter().map(on_area).filter(is_near).collect();
    mask(&mut image, &masks);
    let found = model.lines(&image, area.looks_twice && masks.is_empty())?;
    let mut quads = found.quads;
    sort(&mut quads);
    quads = join(quads);
    if !masks.is_empty() {
        quads = cut_out(quads, &masks);
    }
    let strip = |quad: &Quad| {
        let mut q = quad.map(|p| p.map(f64::from));
        if q[2][0] - q[0][0] < MIN_WIDTH {
            return None;
        }
        let strip = lay_down(cut(&image, quad)?, area.is_clockwise);
        if is_slanted!(q) {
            let center = |axis: usize| q.iter().map(|p| p[axis]).sum::<f64>() / 4.0;
            let half = |v: f64| v / 2.0;
            let (x, y) = (center(0), center(1));
            let height = half(half((q[3][1] - q[0][1]) + (q[2][1] - q[1][1])));
            let width = half(q[2][0] - q[0][0]);
            q = [[x - width, y - height], [x + width, y - height], [x + width, y + height], [x - width, y + height]];
        }
        let place = |axis: usize| q.map(|p| p[axis] - MARGIN as f64 + [x0, y0][axis] as f64);
        let (xs, ys) = (place(0), place(1));
        let least = |v: &[f64; 4]| v.iter().copied().fold(f64::INFINITY, f64::min);
        let most = |v: &[f64; 4]| v.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let bbox = whole(&[least(&xs), least(&ys), most(&xs), most(&ys)], None)?;
        Some(Strip { bbox, image: strip, is_second: found.is_second })
    };
    Ok(quads.iter().filter_map(strip).collect())
}

/// A line of text on a page.
#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub bbox: Pixels,
    pub text: String,
}

/// Reads the strips of several pages at once, as the model's batches depend on
/// all of them. Leaves out what is no text.
pub fn read(model: &text::Model, pages: Vec<Vec<Strip>>) -> vision::Result<Vec<Vec<Line>>> {
    let mut out: Vec<Vec<Option<Line>>> = pages.iter().map(|strips| vec![None; strips.len()]).collect();
    let (mut first, mut second) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()));
    for (page, strips) in pages.into_iter().enumerate() {
        for (at, strip) in strips.into_iter().enumerate() {
            let (places, images) = if strip.is_second { &mut second } else { &mut first };
            places.push((page, at, strip.bbox));
            images.push(strip.image);
        }
    }
    for (places, images) in [first, second] {
        for ((page, at, bbox), reading) in places.into_iter().zip(model.read(&images, true)?) {
            let is_upright = bbox[2] - bbox[0] < bbox[3] - bbox[1];
            let is_noise = NOISE.contains(&&*reading.text) && reading.score < 0.8 && is_upright;
            out[page][at] = (reading.score >= MIN_SCORE && !is_noise).then_some(Line { bbox, text: reading.text });
        }
    }
    Ok(out.into_iter().map(|lines| lines.into_iter().flatten().collect()).collect())
}

/// Text in a table, with its corners on the image of the table.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub quad: Quad,
    pub text: String,
    pub score: f64,
}

impl Entry {
    pub fn bbox(&self) -> BBox {
        let least = |axis: usize| self.quad.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min);
        let most = |axis: usize| self.quad.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max);
        [least(0), least(1), most(0), most(1)].map(f64::from)
    }
}

/// Reads the image of a table. `quads` are its lines if they are known.
pub fn read_table(
    detector: &detect::Model,
    model: &text::Model,
    image: &Rgb,
    quads: Option<&[Quad]>,
) -> vision::Result<Vec<Entry>> {
    let mut quads = match quads {
        Some(quads) => quads.to_vec(),
        None => detector.lines(image, false)?.quads,
    };
    sort(&mut quads);
    let cuts = quads.into_iter().filter_map(|q| Some((q, lay_down(cut(image, &q)?, false))));
    let (quads, images): (Vec<Quad>, Vec<Rgb>) = cuts.unzip();
    let read = quads.into_iter().zip(model.read(&images, false)?);
    let entry = |(quad, r): (Quad, text::Reading)| {
        (r.score >= MIN_SCORE).then_some(Entry { quad, text: r.text, score: r.score })
    };
    Ok(read.filter_map(entry).collect())
}

/// Whether a region is so high that its lines are turned for reading.
pub fn is_upright([x0, y0, x1, y1]: Pixels) -> bool {
    (y1 - y0) as f64 >= UPRIGHT_RATIO * (x1 - x0) as f64
}

/// The size of a box over its first and third corner.
pub fn extent(quad: &Quad) -> Point {
    [quad[2][0] - quad[0][0], quad[2][1] - quad[0][1]]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn joins_and_cuts_lines() {
        let mut quads =
            vec![corners([60.0, 3.0, 120.0, 13.0]), corners([0.0, 5.0, 70.0, 15.0]), corners([0.0, 40.0, 9.0, 50.0])];
        sort(&mut quads);
        assert_eq!(quads[0][0], [0.0, 5.0]);
        let joined = join(quads);
        assert_eq!(joined, [corners([0.0, 3.0, 120.0, 15.0]), corners([0.0, 40.0, 9.0, 50.0])]);
        // `update_det_boxes` gives the same.
        let left = cut_out(joined, &[[30.0, 3.0, 50.0, 15.0], [45.0, 3.0, 60.0, 15.0]]);
        assert_eq!(left[..2], [corners([0.0, 3.0, 29.0, 15.0]), corners([61.0, 3.0, 120.0, 15.0])]);
    }
}

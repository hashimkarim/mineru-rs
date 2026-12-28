//! Tables with lines: the port of `model/table/rec/unet_table`. A model
//! finds the lines, and the cells are what they enclose.

mod grid;
mod html;
mod lines;
mod matching;

use std::ops::{Div, Sub};
use std::path::Path;

use imgops::{Image, Rgb};
use pyext::{html_escape, split_ws, strip};
use vision::sample::{resize_area, resize_cubic};
use vision::shapes::Point;
use vision::text::contrast;
use vision::{Input, Result, Session, Tensor, text};

use crate::pixels::Gray;
use crate::text::{Part, Side, join_lines, side_picture};
use crate::{BBox, Kind, Quad, Word, bounds, gaps, marks};
use matching::{Entry, assign, text_height};

/// The corners of a cell from the top left one clockwise.
type Polygon = [Point; 4];

/// What a cell without text may be read as.
const NOISE: [&str; 12] = ["1", "一", "—", "口", "■", "（204号", "（20", "（2", "（2号", "（20号", "号", "（204"];

pub struct Model {
    session: Session,
}

/// The cells of a table.
pub struct Structure {
    /// On the image.
    cells: Vec<Polygon>,
    /// After making the table level.
    level: Vec<Polygon>,
}

fn quad(cell: &Polygon) -> Quad {
    cell.map(|p| p.map(f64::from))
}

impl Structure {
    pub fn quads(&self) -> Vec<Quad> {
        self.cells.iter().map(quad).collect()
    }
}

/// The part of a cell from its first to its third corner.
fn diagonal(cell: &Polygon) -> BBox {
    matching::diagonal(&quad(cell))
}

/// Whether one of two boxes is mostly within the height of the other.
fn is_level<T>(a: &[T; 4], b: &[T; 4], most: T) -> bool
where
    T: Copy + Default + PartialOrd + Sub<Output = T> + Div<Output = T>,
{
    let least = |a: T, b: T| if b < a { b } else { a };
    let greatest = |a: T, b: T| if b > a { b } else { a };
    let shared = least(a[3], b[3]) - greatest(a[1], b[1]);
    let is_within = |b: &[T; 4]| {
        let height = b[3] - b[1];
        let outside = if height > T::default() { (height - shared) / height } else { T::default() };
        outside < most
    };
    is_within(a) || is_within(b)
}

/// The reading order of boxes: by rows, although some are higher than others.
fn order<T>(boxes: &[[T; 4]], most: T) -> Vec<usize>
where
    T: Copy + Default + PartialOrd + Sub<Output = T> + Div<Output = T> + From<u8>,
{
    let far = T::from(20);
    let mut order: Vec<usize> = (0..boxes.len()).collect();
    let key = |i: usize| (boxes[i][1], boxes[i][0]);
    order.sort_by(|a, b| key(*a).partial_cmp(&key(*b)).expect("they are numbers"));
    for i in 1..order.len() {
        for j in (1..=i).rev() {
            let (a, b) = (&boxes[order[j - 1]], &boxes[order[j]]);
            let (up, down) = (a[1] - b[1], b[1] - a[1]);
            if !(is_level(a, b, most) && b[0] < a[0] && up < far && down < far) {
                break;
            }
            order.swap(j - 1, j);
        }
    }
    order
}

impl Model {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { session: Session::open(path)?.on_any_card() })
    }

    /// Where the model sees lines: 1 for horizontal, 2 for vertical ones.
    fn lines(&self, image: &Rgb) -> Result<Gray> {
        const SIDE: usize = 1024;
        const MEAN: [f32; 3] = [123.675, 116.28, 103.53];
        const DEVIATION: [f32; 3] = [58.395, 57.12, 57.375];
        let scale = SIDE as f64 / image.w.max(image.h) as f64;
        let size = |v: usize| (v as f64 * scale + 0.5) as usize;
        let (w, h) = (size(image.w), size(image.h));
        if w == 0 || h == 0 {
            return Ok(Image::new(0, 0, 0));
        }
        // rounding depends on the order of the colours
        let turned = Image::from_vec(image.w, image.h, image.data.iter().map(|[r, g, b]| [*b, *g, *r]).collect());
        let small = if image.w.min(image.h) > SIDE { resize_area(&turned, w, h) } else { resize_cubic(&turned, w, h) };
        let mut input = Tensor::zeros(&[1, 3, h, w]);
        for (c, plane) in input.data.chunks_exact_mut(w * h).enumerate() {
            let (mean, factor) = (f64::from(MEAN[c]), 1.0 / f64::from(DEVIATION[c]));
            for (value, pixel) in plane.iter_mut().zip(&small.data) {
                let shifted = (f64::from(pixel[2 - c]) - mean) as f32;
                *value = (f64::from(shifted) * factor) as f32;
            }
        }
        let out = self.session.run(&[("input", Input::F32(&input))])?.i64(0);
        let [h, w] = out.shape[out.shape.len() - 2..] else { return Err("the table model gives no image".into()) };
        Ok(Image::from_vec(w, h, out.data[..w * h].iter().map(|v| *v as u8).collect()))
    }

    /// `None` if there are no cells.
    pub fn detect(&self, image: &Rgb) -> Result<Option<Structure>> {
        let seen = self.lines(image)?;
        if seen.data.is_empty() {
            return Ok(None);
        }
        let (cells, level): (Vec<_>, Vec<_>) = lines::cells(&seen, (image.w, image.h)).into_iter().unzip();
        Ok((!cells.is_empty()).then_some(Structure { cells, level }))
    }

    pub fn render(
        &self,
        reader: &text::Model,
        image: &Rgb,
        gray: &Gray,
        table: &Structure,
        words: &[Word],
    ) -> Result<String> {
        let places = grid::places(&table.level);
        let boxes: Vec<BBox> = table.cells.iter().map(diagonal).collect();
        let (mut texts, left) = assign(words, &boxes);
        read_empty(reader, image, &table.cells, &mut texts)?;
        let has_objects = words.iter().any(|w| w.kind != Kind::Text);
        let height = text_height(words);
        if !has_objects {
            read_shared(reader, image, gray, &table.cells, height, &left, &mut texts)?;
        }
        let mut lines: Vec<Vec<String>> = texts.iter().map(|entries| arrange(entries)).collect();
        if !has_objects && !words.is_empty() {
            let single = places.iter().enumerate().filter(|(_, p)| p.is_single());
            let cell = |(i, p): (usize, &grid::Place)| {
                let (row, column) = (p.first_row, p.first_column);
                (i, marks::Cell { row, column, text: lines[i].concat(), bbox: boxes[i] })
            };
            let single: Vec<(usize, marks::Cell)> = single.map(cell).collect();
            for (i, text) in marks::repair(gray, &single, height) {
                lines[i] = vec![text.into()];
            }
        }
        let texts: Vec<String> = lines.into_iter().map(join_lines).collect();
        Ok(html::write(&places, &texts, &table.cells))
    }
}

/// Reads the cells without text.
fn read_empty(reader: &text::Model, image: &Rgb, cells: &[Polygon], texts: &mut [Vec<Entry>]) -> Result<()> {
    let mut images = Vec::new();
    let mut targets = Vec::new();
    for (i, cell) in cells.iter().enumerate().filter(|(i, _)| texts[*i].is_empty()) {
        let [a, _, c, _] = cell.map(|p| p.map(|v| v as i64));
        let (x0, y0, x1, y1) = (a[0] + 1, a[1] + 1, c[0] - 1, c[1] - 1);
        let (w, h) = ((x1 - x0) as f64, (y1 - y0) as f64);
        if x0 >= x1 || y0 >= y1 || x0 < 0 || y0 < 0 || w / h > 20.0 || h / w > 20.0 {
            continue;
        }
        let part = image.crop(x0 as usize, y0 as usize, (x1 as usize).min(image.w), (y1 as usize).min(image.h));
        // MinerU swaps red and blue once too often here.
        let part = Image::from_vec(part.w, part.h, part.data.iter().map(|[r, g, b]| [*b, *g, *r]).collect());
        if contrast(&part) > 0.17 {
            images.push(part);
            targets.push(i);
        }
    }
    for (i, found) in targets.into_iter().zip(reader.read(&images, false)?) {
        let text = strip(&found.text);
        if found.score >= 0.6 && !text.is_empty() && !NOISE.contains(&text) {
            texts[i].push(Entry { quad: quad(&cells[i]), text: html_escape(&found.text), kind: Kind::Text });
        }
    }
    Ok(())
}

/// Reads words over several cells of a row again, in each cell.
fn read_shared(
    reader: &text::Model,
    image: &Rgb,
    gray: &Gray,
    cells: &[Polygon],
    height: Option<f64>,
    words: &[&Word],
    texts: &mut [Vec<Entry>],
) -> Result<()> {
    let center = |cell: &Polygon| [0, 1].map(|k| f64::from((cell[0][k] + cell[2][k]) / 2.0));
    let without_spaces = |text: &str| split_ws(text).collect::<String>();
    for word in words {
        let [x0, y0, x1, y1] = bounds(&word.quad);
        let is_within = |i: &usize| {
            let [x, y] = center(&cells[*i]);
            x >= x0 && x <= x1 && y >= y0 && y <= y1
        };
        let mut among: Vec<usize> = (0..cells.len()).filter(is_within).collect();
        let lowest_top = among.iter().map(|i| cells[*i][0][1]).fold(f32::NEG_INFINITY, f32::max);
        let highest_bottom = among.iter().map(|i| cells[*i][2][1]).fold(f32::INFINITY, f32::min);
        if among.len() < 2 || lowest_top >= highest_bottom {
            continue;
        }
        among.sort_by(|a, b| center(&cells[*a])[0].total_cmp(&center(&cells[*b])[0]));
        let is_blank = |i: &usize| texts[*i].iter().all(|entry| strip(&entry.text).is_empty());
        let blanks: Vec<usize> = among.iter().copied().filter(is_blank).collect();
        let lines: Vec<Vec<gaps::Box>> =
            blanks.iter().map(|i| gaps::lines(gray, &diagonal(&cells[*i]), height)).collect();
        if lines.is_empty() || lines.iter().any(|line| line.len() != 1) {
            continue;
        }
        let found = gaps::read(reader, image, &lines.concat())?;
        if found.iter().any(|(text, score)| text.is_empty() || *score < 0.6) {
            continue;
        }
        let new = |i: &usize| blanks.iter().position(|b| b == i).map(|at| found[at].0.clone());
        let all: String =
            among.iter().map(|i| new(i).unwrap_or_else(|| texts[*i].iter().map(|e| &*e.text).collect())).collect();
        if without_spaces(&all) == without_spaces(&word.text) {
            for (i, (text, _)) in blanks.iter().zip(found) {
                texts[*i] = vec![Entry { quad: quad(&cells[*i]), text, kind: Kind::Text }];
            }
        }
    }
    Ok(())
}

/// The lines of text in a cell.
fn arrange(entries: &[Entry]) -> Vec<String> {
    let parts: Vec<Part> = entries.iter().map(|e| Part { bbox: e.bbox(), text: &e.text, kind: e.kind }).collect();
    let side = side_picture(&parts);
    let picture = side.as_ref().map(|(i, _)| *i);
    let parts = parts.iter().enumerate().filter(|(i, _)| Some(*i) != picture);
    let (boxes, texts): (Vec<[f32; 4]>, Vec<&str>) = parts.map(|(_, p)| (p.bbox.map(|v| v as f32), p.text)).unzip();
    let mut rest: Vec<Option<([f32; 4], String)>> =
        order(&boxes, 0.3).into_iter().map(|i| Some((boxes[i], texts[i].to_owned()))).collect();
    let mut lines = Vec::new();
    for i in 0..rest.len() {
        let Some((mut bbox, mut text)) = rest[i].take() else { continue };
        for next in &mut rest[i + 1..] {
            let Some((other, more)) = next.take_if(|(other, _)| is_level(&bbox, other, 0.3)) else { continue };
            let spaces = ((other[0] - bbox[2]).max(0.0) / 10.0) as usize;
            text += &" ".repeat(spaces);
            text += &more;
            bbox = [bbox[0].min(other[0]), bbox[1].min(other[1]), bbox[2].max(other[2]), bbox[3].max(other[3])];
        }
        lines.push(text);
    }
    match side {
        Some((i, Side::Left)) => lines.insert(0, entries[i].text.clone()),
        Some((i, Side::Right)) => lines.push(entries[i].text.clone()),
        None => {}
    }
    lines
}

//! Finds and reads text that the first reading missed: the port of
//! `model/table/rec/cell_ocr.py`.

use imgops::{Image, Rgb};
use pyext::{html_escape, strip};
use vision::Result;
use vision::text::Model;

use crate::BBox;
use crate::pixels::{Gray, Mask, blobs, column_counts, columns, count, round, runs};

/// Whole pixels.
pub type Box = [usize; 4];

/// The pixels that differ clearly from the median.
pub fn ink(gray: &Gray) -> Mask {
    if gray.data.is_empty() {
        return Image::new(gray.w, gray.h, false);
    }
    let mut counts = [0usize; 256];
    gray.data.iter().for_each(|v| counts[usize::from(*v)] += 1);
    let nth = |n: usize| {
        let mut seen = 0;
        let has = |c: &usize| {
            seen += c;
            seen > n
        };
        counts.iter().position(has).expect("there are more pixels") as i32
    };
    let n = gray.data.len();
    let back = (nth((n - 1) / 2) + nth(n / 2)) / 2;
    Image::from_vec(gray.w, gray.h, gray.data.iter().map(|v| (i32::from(*v) - back).abs() > 40).collect())
}

/// The lines of text in a cell.
pub fn lines(gray: &Gray, cell: &BBox, text_height: Option<f64>) -> Vec<Box> {
    let [x0, y0, x1, y1] = cell.map(round);
    let (x0, y0) = ((x0 + 1).max(0), (y0 + 1).max(0));
    let (x1, y1) = ((x1 - 1).min(gray.w as i64), (y1 - 1).min(gray.h as i64));
    if x1 - x0 < 4 || y1 - y0 < 5 {
        return vec![];
    }
    let [x0, y0, x1, y1] = [x0, y0, x1, y1].map(|v| v as usize);
    let part = gray.crop(x0, y0, x1, y1);
    let (low, high) = (part.data.iter().min(), part.data.iter().max());
    if high.zip(low).is_none_or(|(high, low)| high - low <= 40) {
        return vec![];
    }
    let mut ink = ink(&part);
    let (w, h) = (ink.w, ink.h);
    // the lines of the table
    for y in 0..h {
        if count(ink.row(y)) as f64 / w as f64 > 0.7 {
            ink.row_mut(y).fill(false);
        }
    }
    let full: Vec<bool> = column_counts(&ink).into_iter().map(|n| n as f64 / h as f64 > 0.7).collect();
    for y in 0..h {
        ink.row_mut(y).iter_mut().zip(&full).for_each(|(v, full)| *v &= !full);
    }
    let (found, labels) = blobs(&ink);
    if found.is_empty() {
        return vec![];
    }
    let is_dirt = |b: &crate::pixels::Blob| {
        let touches = b.x == 0 || b.y == 0 || b.x + b.w == w || b.y + b.h == h;
        b.area < 4 || touches && (b.w <= 2 || b.h <= 2)
    };
    let dirt: Vec<bool> = std::iter::once(false).chain(found.iter().map(is_dirt)).collect();
    ink.data.iter_mut().zip(&labels).for_each(|(v, label)| *v &= !dirt[*label]);

    // rows that are at most one row apart belong together
    let mut rows: Vec<(usize, usize)> = Vec::new();
    for (from, to) in runs((0..h).map(|y| ink.row(y).contains(&true))) {
        match rows.last_mut() {
            Some((_, end)) if from - *end < 2 => *end = to,
            _ => rows.push((from, to)),
        }
    }
    let mut out = Vec::new();
    for (top, bottom) in rows {
        let used = columns(&ink, top..bottom);
        let left = used.iter().position(|v| *v).expect("the rows have ink");
        let right = used.iter().rposition(|v| *v).expect("the rows have ink") + 1;
        let (line_h, line_w) = (bottom - top, right - left);
        if line_h.min(line_w) < 2 || line_h.max(line_w) < 4 {
            continue;
        }
        if let Some(height) = text_height {
            let (parts, _) = blobs(&ink.crop(0, top, w, bottom));
            let is_dash = parts.len() == 1 && line_w as f64 >= 0.6 * height;
            let largest = parts.iter().map(|b| b.w.max(b.h)).max().unwrap_or(0);
            if (largest as f64) < 0.35 * height && !is_dash {
                continue;
            }
        }
        let pad = round(0.25 * line_h as f64).max(2) as usize;
        let pad_y = if line_h < 5 { pad.max(5) } else { pad };
        out.push([
            (x0 + left).saturating_sub(pad).max(x0),
            (y0 + top).saturating_sub(pad_y).max(y0),
            (x0 + right + pad).min(x1),
            (y0 + bottom + pad_y).min(y1),
        ]);
    }
    out
}

/// The text in some places, as HTML, and how sure it is.
pub fn read(model: &Model, image: &Rgb, boxes: &[Box]) -> Result<Vec<(String, f64)>> {
    if boxes.is_empty() {
        return Ok(vec![]);
    }
    let images: Vec<Rgb> = boxes.iter().map(|[x0, y0, x1, y1]| image.crop(*x0, *y0, *x1, *y1)).collect();
    let found = model.read(&images, false)?;
    Ok(found.into_iter().map(|r| (html_escape(strip(&r.text)), r.score)).collect())
}

//! Operations on greyscale images and masks.

use docvortex_core::image_numeric;
use imgops::{Image, Rgb, rgb_to_gray};

pub type Gray = Image<u8>;
pub type Mask = Image<bool>;

pub fn gray(image: &Rgb) -> Gray {
    Image::from_vec(image.w, image.h, rgb_to_gray(image.data.as_flattened()))
}

/// Swaps rows and columns.
pub fn transposed<T: Copy>(image: &Image<T>) -> Image<T> {
    let data = (0..image.w).flat_map(|x| (0..image.h).map(move |y| image.data[y * image.w + x])).collect();
    Image::from_vec(image.h, image.w, data)
}

fn extreme(image: &Gray, (kw, kh): (usize, usize), dilate: bool) -> Gray {
    let data = image_numeric::morphology(&image.data, image.w, image.h, kw, kh, dilate);
    Image::from_vec(image.w, image.h, data.expect("the kernel is not empty"))
}

pub fn erode(image: &Gray, kernel: (usize, usize)) -> Gray {
    extreme(image, kernel, false)
}

pub fn dilate(image: &Gray, kernel: (usize, usize)) -> Gray {
    extreme(image, kernel, true)
}

pub fn close(image: &Gray, kernel: (usize, usize)) -> Gray {
    erode(&dilate(image, kernel), kernel)
}

/// A connected group of pixels.
pub struct Blob {
    pub x: usize,
    pub y: usize,
    pub w: usize,
    pub h: usize,
    pub area: usize,
}

/// The connected groups of a mask, also over corners, and the number of the
/// group of each pixel, from 1 on; 0 is for the others.
pub fn blobs(mask: &Mask) -> (Vec<Blob>, Vec<usize>) {
    let bytes: Vec<u8> = mask.data.iter().map(|v| u8::from(*v)).collect();
    let (labels, stats) = image_numeric::components(&bytes, mask.w, mask.h).expect("the mask has its size");
    let (labels, _) = labels.as_chunks::<4>();
    let blob = |s: &[i32; 5]| {
        let [x, y, w, h, area] = s.map(|v| v as usize);
        Blob { x, y, w, h, area }
    };
    let labels = labels.iter().map(|l| i32::from_le_bytes(*l) as usize).collect();
    (stats.iter().skip(1).map(blob).collect(), labels)
}

/// How many pixels of a row are set.
pub fn count(row: &[bool]) -> usize {
    row.iter().filter(|v| **v).count()
}

/// How many pixels of each column are set.
pub fn column_counts(mask: &Mask) -> Vec<usize> {
    let mut out = vec![0; mask.w];
    for y in 0..mask.h {
        out.iter_mut().zip(mask.row(y)).for_each(|(n, v)| *n += usize::from(*v));
    }
    out
}

/// Whether anything is set in each column of some rows.
pub fn columns(mask: &Mask, rows: std::ops::Range<usize>) -> Vec<bool> {
    let mut out = vec![false; mask.w];
    for y in rows {
        out.iter_mut().zip(mask.row(y)).for_each(|(any, v)| *any |= v);
    }
    out
}

/// The runs of values that are set: first, and one after the last.
pub fn runs(values: impl IntoIterator<Item = bool>) -> Vec<(usize, usize)> {
    let mut out: Vec<(usize, usize)> = Vec::new();
    for (i, _) in values.into_iter().enumerate().filter(|(_, v)| *v) {
        match out.last_mut() {
            Some((_, end)) if *end == i => *end += 1,
            _ => out.push((i, i + 1)),
        }
    }
    out
}

/// How many edges are at or before a place.
pub fn bisect_right(edges: &[f64], place: f64) -> usize {
    edges.partition_point(|e| *e <= place)
}

/// Rounds half to even.
pub fn round(x: f64) -> i64 {
    pyext::round0(x) as i64
}

/// A share of a length that is in single precision.
pub fn share(part: f64, length: f64) -> f64 {
    f64::from(part as f32 * length as f32)
}

//! `cv2.erode`, `cv2.dilate` and `cv2.threshold` with Otsu's level.

use crate::Gray;

/// The extreme of each `w` x `h` window, whose anchor is its centre; pixels
/// outside the image do not count.
fn extreme(image: &Gray, w: usize, h: usize, pick: fn(u8, u8) -> u8) -> Gray {
    let mut across = image.clone();
    for y in 0..image.h {
        let row = image.row(y);
        for (x, out) in across.row_mut(y).iter_mut().enumerate() {
            let from = x.saturating_sub(w / 2);
            let to = (x + w - w / 2).min(image.w);
            *out = row[from..to].iter().copied().reduce(pick).unwrap();
        }
    }
    let mut out = across.clone();
    for y in 0..image.h {
        let from = y.saturating_sub(h / 2);
        let to = (y + h - h / 2).min(image.h);
        for other in (from..to).filter(|&o| o != y) {
            for (o, &v) in out.row_mut(y).iter_mut().zip(across.row(other)) {
                *o = pick(*o, v);
            }
        }
    }
    out
}

/// `cv2.dilate` with a rectangle.
pub fn dilate(image: &Gray, w: usize, h: usize) -> Gray {
    extreme(image, w, h, u8::max)
}

/// `cv2.morphologyEx(MORPH_OPEN)` with a rectangle.
pub fn open(image: &Gray, w: usize, h: usize) -> Gray {
    extreme(&extreme(image, w, h, u8::min), w, h, u8::max)
}

/// The level of `cv2.threshold(..., THRESH_OTSU)`.
pub fn otsu_level(image: &Gray) -> u8 {
    let mut counts = [0i32; 256];
    for &v in &image.data {
        counts[v as usize] += 1;
    }
    let scale = 1.0 / image.data.len() as f64;
    let mean: f64 = counts.iter().enumerate().map(|(i, &n)| i as f64 * n as f64).sum::<f64>() * scale;
    let (mut mean1, mut weight1) = (0.0, 0.0);
    let (mut best, mut level) = (0.0, 0);
    for (i, &n) in counts.iter().enumerate() {
        let p = n as f64 * scale;
        mean1 *= weight1;
        weight1 += p;
        let weight2 = 1.0 - weight1;
        if weight1.min(weight2) < f32::EPSILON as f64 || weight1.max(weight2) > 1.0 - f32::EPSILON as f64 {
            continue;
        }
        mean1 = (mean1 + i as f64 * p) / weight1;
        let mean2 = (mean - weight1 * mean1) / weight2;
        let sigma = weight1 * weight2 * (mean1 - mean2) * (mean1 - mean2);
        if sigma > best {
            (best, level) = (sigma, i);
        }
    }
    level as u8
}

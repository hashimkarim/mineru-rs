//! `PIL.Image.resize` with its filters, in Pillow's fixed-point arithmetic.

use std::f64::consts::PI;

use crate::Image;

const BITS: u32 = 32 - 8 - 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Filter {
    Box,
    Bilinear,
    Bicubic,
    Lanczos,
}

impl Filter {
    /// Half its width.
    fn support(self) -> f64 {
        match self {
            Filter::Box => 0.5,
            Filter::Bilinear => 1.0,
            Filter::Bicubic => 2.0,
            Filter::Lanczos => 3.0,
        }
    }

    fn at(self, x: f64) -> f64 {
        let near = x.abs();
        match self {
            Filter::Box => f64::from(u8::from(x > -0.5 && x <= 0.5)),
            Filter::Bilinear => (1.0 - near).max(0.0),
            Filter::Bicubic if near < 1.0 => ((-0.5 + 2.0) * near - (-0.5 + 3.0)) * near * near + 1.0,
            Filter::Bicubic if near < 2.0 => (((near - 5.0) * near + 8.0) * near - 4.0) * -0.5,
            Filter::Bicubic => 0.0,
            Filter::Lanczos => {
                let sinc = |x: f64| if x == 0.0 { 1.0 } else { (x * PI).sin() / (x * PI) };
                if (-3.0..3.0).contains(&x) { sinc(x) * sinc(x / 3.0) } else { 0.0 }
            }
        }
    }
}

/// A pixel that can be a weighted sum of others.
pub trait Sample: Copy {
    const ZERO: Self;
    type Weight: Copy;

    fn weight(part: f64) -> Self::Weight;

    fn mix<'a>(pixels: impl Iterator<Item = &'a Self>, weights: &[Self::Weight]) -> Self
    where
        Self: 'a;
}

impl<const N: usize> Sample for [u8; N] {
    const ZERO: Self = [0; N];
    type Weight = i32;

    fn weight(part: f64) -> i32 {
        (part * f64::from(1 << BITS) + if part < 0.0 { -0.5 } else { 0.5 }) as i32
    }

    #[inline]
    fn mix<'a>(pixels: impl Iterator<Item = &'a Self>, weights: &[i32]) -> Self {
        let mut sums = [1i32 << (BITS - 1); N];
        for (pixel, weight) in pixels.zip(weights) {
            for (sum, &value) in sums.iter_mut().zip(pixel) {
                *sum += i32::from(value) * weight;
            }
        }
        sums.map(|s| (s >> BITS).clamp(0, 255) as u8)
    }
}

/// The wide types use the weights as they are.
macro_rules! wide {
    ($type:ty, $finish:expr) => {
        impl Sample for $type {
            const ZERO: Self = 0 as $type;
            type Weight = f64;

            fn weight(part: f64) -> f64 {
                part
            }

            fn mix<'a>(pixels: impl Iterator<Item = &'a Self>, weights: &[f64]) -> Self {
                $finish(pixels.zip(weights).fold(0.0, |sum, (&p, w)| sum + f64::from(p) * w))
            }
        }
    };
}

fn round(sum: f64) -> i32 {
    (if sum >= 0.0 { (sum + 0.5).floor() } else { -(sum.abs() + 0.5).floor() }) as i32
}

wide!(i32, round);
wide!(f32, |sum: f64| sum as f32);
// Pillow clips each of the two bytes on its own.
wide!(u16, |sum: f64| {
    let sum = round(sum);
    let byte = |v: i32| v.clamp(0, 255) as u8;
    u16::from_le_bytes([byte(sum % 256), byte(sum >> 8)])
});

/// For each new pixel the first old one it is made of, and their weights.
/// `span` is how much of the old pixels to use.
fn weights<T: Sample>(old: usize, span: f64, new: usize, filter: Filter) -> Vec<(usize, Vec<T::Weight>)> {
    let scale = span / new as f64;
    let stretch = scale.max(1.0);
    let support = filter.support() * stretch;
    let shrink = 1.0 / stretch;
    let one = |i: usize| {
        let center = (i as f64 + 0.5) * scale;
        let first = ((center - support + 0.5) as i64).max(0) as usize;
        let end = ((center + support + 0.5) as i64).min(old as i64) as usize;
        let mut parts: Vec<f64> = (first..end).map(|x| filter.at((x as f64 - center + 0.5) * shrink)).collect();
        let total: f64 = parts.iter().fold(0.0, |sum, p| sum + p);
        if total != 0.0 {
            parts.iter_mut().for_each(|p| *p /= total);
        }
        (first, parts.into_iter().map(T::weight).collect())
    };
    (0..new).map(one).collect()
}

fn resize_width<T: Sample>(image: &Image<T>, span: f64, w: usize, filter: Filter) -> Image<T> {
    let columns = weights::<T>(image.w, span, w, filter);
    let mut out = Image::new(w, image.h, T::ZERO);
    for y in 0..image.h {
        let row = image.row(y);
        for (pixel, (first, parts)) in out.row_mut(y).iter_mut().zip(&columns) {
            *pixel = T::mix(row[*first..].iter(), parts);
        }
    }
    out
}

fn resize_height<T: Sample>(image: &Image<T>, span: f64, h: usize, filter: Filter) -> Image<T> {
    let mut out = Image::new(image.w, h, T::ZERO);
    for (y, (first, parts)) in weights::<T>(image.h, span, h, filter).iter().enumerate() {
        for (x, pixel) in out.row_mut(y).iter_mut().enumerate() {
            *pixel = T::mix(image.data[first * image.w + x..].iter().step_by(image.w), parts);
        }
    }
    out
}

/// `image.resize((w, h), Image.Resampling.LANCZOS)`
pub fn resize_lanczos<T: Sample>(image: &Image<T>, w: usize, h: usize) -> Image<T> {
    resize(image, w, h, Filter::Lanczos)
}

/// `image.resize((w, h), filter)`
pub fn resize<T: Sample>(image: &Image<T>, w: usize, h: usize, filter: Filter) -> Image<T> {
    resize_part(image, (image.w as f64, image.h as f64), (w, h), filter)
}

/// Resizes the part of an image from the top left corner to this place.
fn resize_part<T: Sample>(image: &Image<T>, part: (f64, f64), (w, h): (usize, usize), filter: Filter) -> Image<T> {
    let is_same = |old: usize, part: f64, new: usize| new == old && part == new as f64;
    match (is_same(image.w, part.0, w), is_same(image.h, part.1, h)) {
        (true, true) => image.clone(),
        (false, true) => resize_width(image, part.0, w, filter),
        (true, false) => resize_height(image, part.1, h, filter),
        // Pillow starts with the height if it shrinks by more than twice as much.
        _ if h < image.h && image.h as i64 - h as i64 > 2 * (image.w as i64 - w as i64) => {
            resize_width(&resize_height(image, part.1, h, filter), part.0, w, filter)
        }
        _ => resize_height(&resize_width(image, part.0, w, filter), part.1, h, filter),
    }
}

/// `image.reduce((fx, fy))`: means of blocks of pixels.
fn reduce<const N: usize>(image: &Image<[u8; N]>, fx: usize, fy: usize) -> Image<[u8; N]> {
    let (w, h) = (image.w.div_ceil(fx), image.h.div_ceil(fy));
    let mean = |x: usize, y: usize| {
        let (x0, x1) = (x * fx, (x * fx + fx).min(image.w));
        let rows = y * fy..(y * fy + fy).min(image.h);
        let n = ((x1 - x0) * rows.len()) as u32;
        let mut sums = [n / 2; N];
        for row in rows {
            for pixel in &image.row(row)[x0..x1] {
                sums.iter_mut().zip(pixel).for_each(|(sum, v)| *sum += u32::from(*v));
            }
        }
        let part = (4_294_967_296_f32 / (256 * n) as f32) as u32;
        sums.map(|sum| (sum.wrapping_mul(part) >> 24) as u8)
    };
    Image::from_vec(w, h, (0..w * h).map(|i| mean(i % w, i / w)).collect())
}

/// `image.thumbnail((w, h))`: shrinks an image so that it fits.
pub fn thumbnail<const N: usize>(image: &Image<[u8; N]>, w: usize, h: usize) -> Image<[u8; N]> {
    if w >= image.w && h >= image.h {
        return image.clone();
    }
    let (fw, fh) = (w as f64, h as f64);
    let aspect = image.w as f64 / image.h as f64;
    let nearest = |v: f64, off: &dyn Fn(f64) -> f64| {
        let best = if off(v.ceil()) < off(v.floor()) { v.ceil() } else { v.floor() };
        best.max(1.0) as usize
    };
    let (w, h) = if fw / fh >= aspect {
        (nearest(fh * aspect, &|n| (aspect - n / fh).abs()), h)
    } else {
        (w, nearest(fw / aspect, &|n| if n == 0.0 { 0.0 } else { (aspect - fw / n).abs() }))
    };
    // Much smaller images are made in two steps.
    let factor = |old: usize, new: usize| ((old as f64 / new as f64 / 2.0) as usize).max(1);
    let (fx, fy) = (factor(image.w, w), factor(image.h, h));
    if fx == 1 && fy == 1 {
        return resize(image, w, h, Filter::Bicubic);
    }
    let part = |old: usize, f: usize| f64::from((old as f64 / f as f64) as f32);
    resize_part(&reduce(image, fx, fy), (part(image.w, fx), part(image.h, fy)), (w, h), Filter::Bicubic)
}

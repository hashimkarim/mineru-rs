//! `Image.resize` with the Lanczos filter in each mode.

use imgops::{Gray, Image, resize_lanczos};

use crate::{Pixels, map, muldiv255};

/// Black-and-white and indexed images take the nearest pixel instead. Pillow
/// adds up the step, and so do we.
fn nearest(image: &Gray, w: usize, h: usize) -> Gray {
    let places = |old: usize, new: usize| {
        let step = old as f64 / new as f64;
        let mut at = step * 0.5;
        (0..new)
            .map(|_| {
                let place = at as usize;
                at += step;
                (place < old).then_some(place)
            })
            .collect::<Vec<_>>()
    };
    let columns = places(image.w, w);
    let mut out = Gray::new(w, h, 0);
    for (y, row) in places(image.h, h).into_iter().enumerate() {
        let Some(row) = row else { continue };
        let row = image.row(row);
        for (pixel, column) in out.row_mut(y).iter_mut().zip(&columns) {
            *pixel = column.map_or(0, |x| row[x]);
        }
    }
    out
}

/// Resizes with the colours weighted by their alpha, which is the last channel.
fn with_alpha<const N: usize>(image: &Image<[u8; N]>, w: usize, h: usize) -> Image<[u8; N]> {
    map(&resize_lanczos(&map(image, multiply_alpha), w, h), divide_alpha)
}

/// Pillow's `RGBA` to `RGBa`.
pub fn multiply_alpha<const N: usize>(mut p: [u8; N]) -> [u8; N] {
    let alpha = p[N - 1];
    p[..N - 1].iter_mut().for_each(|c| *c = muldiv255(*c, alpha));
    p
}

/// Pillow's `RGBa` to `RGBA`.
pub fn divide_alpha<const N: usize>(mut p: [u8; N]) -> [u8; N] {
    let alpha = u32::from(p[N - 1]);
    if alpha != 0 && alpha != 255 {
        p[..N - 1].iter_mut().for_each(|c| *c = (255 * u32::from(*c) / alpha).min(255) as u8);
    }
    p
}

pub fn resize(pixels: &Pixels, w: usize, h: usize) -> Pixels {
    if pixels.size() == (w, h) {
        return pixels.clone();
    }
    match pixels {
        Pixels::Bits(i) => Pixels::Bits(nearest(i, w, h)),
        Pixels::Indexed(i, table) => Pixels::Indexed(nearest(i, w, h), table.clone()),
        Pixels::Gray(i) => Pixels::Gray(map(&resize_lanczos(&map(i, |v| [v]), w, h), |[v]| v)),
        Pixels::GrayAlpha(i) => Pixels::GrayAlpha(with_alpha(i, w, h)),
        Pixels::Rgb(i) => Pixels::Rgb(resize_lanczos(i, w, h)),
        Pixels::Rgba(i) => Pixels::Rgba(with_alpha(i, w, h)),
        Pixels::Cmyk(i) => Pixels::Cmyk(resize_lanczos(i, w, h)),
        Pixels::YCbCr(i) => Pixels::YCbCr(resize_lanczos(i, w, h)),
        Pixels::Lab(i) => Pixels::Lab(resize_lanczos(i, w, h)),
        Pixels::Gray16(i) => Pixels::Gray16(resize_lanczos(i, w, h)),
        Pixels::Int(i) => Pixels::Int(resize_lanczos(i, w, h)),
        Pixels::Float(i) => Pixels::Float(resize_lanczos(i, w, h)),
    }
}

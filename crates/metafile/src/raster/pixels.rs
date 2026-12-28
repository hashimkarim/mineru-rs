//! Pillow's sums for colours.

use imgops::Image;

/// Divides by 255 and rounds, for sums of two products.
fn div255(v: u32) -> u8 {
    let v = v + 128;
    ((v + (v >> 8)) >> 8) as u8
}

/// Goes from one pixel to another by a part of 255.
pub fn blend<const N: usize>(part: u8, from: [u8; N], to: [u8; N]) -> [u8; N] {
    let part = u32::from(part);
    std::array::from_fn(|i| div255(u32::from(from[i]) * (255 - part) + u32::from(to[i]) * part))
}

/// `Image.alpha_composite` for one pixel.
pub fn over(to: [u8; 4], from: [u8; 4]) -> [u8; 4] {
    /// More digits for the sums.
    const BITS: u32 = 7;
    match from[3] {
        0 => return to,
        255 => return from,
        _ => {}
    }
    let alpha = u32::from(from[3]);
    let whole = alpha * 255 + u32::from(to[3]) * (255 - alpha);
    let own = alpha * 255 * 255 * (1 << BITS) / whole;
    let other = 255 * (1 << BITS) - own;
    let color = |i: usize| {
        let sum = u32::from(from[i]) * own + u32::from(to[i]) * other + (0x80 << BITS);
        ((((sum >> 8) + sum) >> 8) >> BITS) as u8
    };
    [color(0), color(1), color(2), div255(whole)]
}

/// Lays one colour over a pixel as far as a letter covers it. The colour of a
/// clear pixel is taken over as a whole.
pub fn ink(to: &mut [u8; 4], color: [u8; 4], cover: u8) {
    if cover == 0 {
        return;
    }
    if to[3] == 0 {
        let [_, _, _, alpha] = blend(cover, *to, color);
        *to = [color[0], color[1], color[2], alpha];
    } else {
        *to = blend(cover, *to, color);
    }
}

/// How far the box of the blur goes: three boxes are nearly a bell curve.
fn box_radius(radius: f32) -> f32 {
    let sigma = radius * radius / 3.0;
    let length = (12.0 * f64::from(sigma) + 1.0).sqrt() as f32;
    let whole = ((f64::from(length) - 1.0) / 2.0).floor() as f32;
    let part = (2.0 * whole + 1.0) * (whole * (whole + 1.0) - 3.0 * sigma);
    whole + part / (6.0 * (sigma - (whole + 1.0) * (whole + 1.0)))
}

/// Blurs the lines of an image with a box that is less than a pixel wide on
/// both sides.
fn blur_lines(image: &mut Image<[u8; 4]>, radius: f32) {
    let middle = ((1_u32 << 24) as f32 / (radius * 2.0 + 1.0)) as u32;
    let side = ((1 << 24) - middle) / 2;
    let w = image.w;
    let mut line = vec![[0; 4]; w];
    for y in 0..image.h {
        let row = image.row_mut(y);
        line.copy_from_slice(row);
        for (x, out) in row.iter_mut().enumerate() {
            let (left, own, right) = (line[x.saturating_sub(1)], line[x], line[(x + 1).min(w - 1)]);
            *out = std::array::from_fn(|i| {
                let sides = u32::from(left[i]) + u32::from(right[i]);
                ((u32::from(own[i]) * middle + sides * side + (1 << 23)) >> 24) as u8
            });
        }
    }
}

fn turned(image: &Image<[u8; 4]>) -> Image<[u8; 4]> {
    let mut out = Image::new(image.h, image.w, [0; 4]);
    for y in 0..image.h {
        for (x, pixel) in image.row(y).iter().enumerate() {
            out.data[x * image.h + y] = *pixel;
        }
    }
    out
}

/// `UnsharpMask(radius=0.6, percent=100, threshold=2)`
pub fn sharpen(image: &Image<[u8; 4]>) -> Image<[u8; 4]> {
    let radius = box_radius(0.6);
    let mut out = image.clone();
    (0..3).for_each(|_| blur_lines(&mut out, radius));
    let mut other = turned(&out);
    (0..3).for_each(|_| blur_lines(&mut other, radius));
    let mut out = turned(&other);
    for (to, from) in out.data.as_flattened_mut().iter_mut().zip(image.data.as_flattened()) {
        let (own, difference) = (i32::from(*from), i32::from(*from) - i32::from(*to));
        *to = if difference.abs() > 2 { (own + difference).clamp(0, 255) as u8 } else { *from };
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colours() {
        assert_eq!(over([10, 20, 30, 255], [200, 100, 0, 128]), [105, 60, 15, 255]);
        assert_eq!(over([1, 2, 3, 0], [200, 100, 0, 128]), [200, 100, 0, 128]);
        let mut pixel = [0; 4];
        ink(&mut pixel, [9, 8, 7, 255], 100);
        assert_eq!(pixel, [9, 8, 7, 100]);
    }
}

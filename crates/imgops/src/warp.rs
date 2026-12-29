use crate::{Image, fma, has_fma};

/// A 2 x 3 affine matrix, row by row.
pub type Matrix = [[f64; 3]; 2];

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Border {
    /// `cv2.BORDER_CONSTANT` with value 0
    Zero,
    /// `cv2.BORDER_REPLICATE`
    Replicate,
}

/// `cv2.getRotationMatrix2D((cx, cy), degrees, 1.0)`.
pub fn rotation_matrix(cx: f32, cy: f32, degrees: f64) -> Matrix {
    let (cx, cy) = (cx as f64, cy as f64);
    let angle = degrees * (std::f64::consts::PI / 180.0);
    let (a, b) = (angle.cos(), angle.sin());
    [[a, b, (1.0 - a) * cx - b * cy], [-b, a, b * cx + (1.0 - a) * cy]]
}

pub fn invert_affine(m: &Matrix) -> Matrix {
    let d = m[0][0] * m[1][1] - m[0][1] * m[1][0];
    let d = if d != 0.0 { 1.0 / d } else { 0.0 };
    let (a11, a22) = (m[1][1] * d, m[0][0] * d);
    let (a12, a21) = (m[0][1] * -d, m[1][0] * -d);
    [[a11, a12, -a11 * m[0][2] - a12 * m[1][2]], [a21, a22, -a21 * m[0][2] - a22 * m[1][2]]]
}

/// `cv2.warpAffine(image, m, (image.w, image.h), flags=cv2.INTER_LINEAR)`, as
/// Intel IPP computes it: coordinates in f64; inside the image, interpolation
/// from f32 coordinates; at the border, weights from the f64 coordinates.
pub fn warp_affine(image: &Image<u8>, m: &Matrix, border: Border) -> Image<u8> {
    let inverse = invert_affine(m);
    let mut out = Image::new(image.w, image.h, 0u8);
    if has_fma() {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: the features were just detected
        unsafe {
            warp_rows_fma(image, &inverse, border, &mut out)
        };
    } else {
        warp_rows::<{ cfg!(target_arch = "aarch64") }>(image, &inverse, border, &mut out);
    }
    out
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
fn warp_rows_fma(image: &Image<u8>, m: &Matrix, border: Border, out: &mut Image<u8>) {
    warp_rows::<true>(image, m, border, out)
}

#[inline(always)]
fn warp_rows<const HW: bool>(image: &Image<u8>, m: &Matrix, border: Border, out: &mut Image<u8>) {
    let (w, h) = (image.w, image.h);
    let (right, bottom) = ((w - 1) as f64, (h - 1) as f64);
    for y in 0..h {
        let fy = y as f64;
        let source = |x: usize| {
            let fx = x as f64;
            (m[0][0] * fx + m[0][1] * fy + m[0][2], m[1][0] * fx + m[1][1] * fy + m[1][2])
        };
        let inside = |x: usize| {
            let (sx, sy) = source(x);
            sx >= 0.0 && sx <= right && sy >= 0.0 && sy <= bottom
        };
        // the pixels that read inside the image are one run of the row
        let start = (0..w).find(|&x| inside(x)).unwrap_or(w);
        let end = (start..w).rev().find(|&x| inside(x)).map_or(start, |x| x + 1);
        let row = out.row_mut(y);
        for x in (0..start).chain(end..w) {
            let (sx, sy) = source(x);
            row[x] = edge(image, sx, sy, border);
        }
        // IPP takes 8 pixels at a time, then 4 if as many are left, then
        // single ones; only the group of 4 interpolates along the row first.
        let eights = start + (end - start) / 8 * 8;
        let four = if end - eights >= 4 { eights..eights + 4 } else { end..end };
        for (x, o) in row[start..end].iter_mut().enumerate().map(|(i, o)| (start + i, o)) {
            let (sx, sy) = source(x);
            let (sx, sy) = (sx as f32, sy as f32);
            let (ix, iy) = (sx as usize, sy as usize);
            let (wx, wy) = (sx - ix as f32, sy - iy as f32);
            let top = iy * w + ix;
            let dx = usize::from(ix + 1 < w);
            let dy = if iy + 1 < h { w } else { 0 };
            let at = |i: usize| image.data[i] as f32;
            let (p00, p01) = (at(top), at(top + dx));
            let (p10, p11) = (at(top + dy), at(top + dy + dx));
            let v = if four.contains(&x) {
                let t = fma::<HW>(wx, p01 - p00, p00);
                let b = fma::<HW>(wx, p11 - p10, p10);
                fma::<HW>(wy, b - t, t)
            } else {
                let l = fma::<HW>(wy, p10 - p00, p00);
                let r = fma::<HW>(wy, p11 - p01, p01);
                fma::<HW>(wx, r - l, l)
            };
            *o = v.round_ties_even() as u8;
        }
    }
}

fn edge(image: &Image<u8>, sx: f64, sy: f64, border: Border) -> u8 {
    let (w, h) = (image.w as i64, image.h as i64);
    let (sx, sy) = match border {
        Border::Replicate => (sx.clamp(0.0, (w - 1) as f64), sy.clamp(0.0, (h - 1) as f64)),
        Border::Zero if sx <= -1.0 || sy <= -1.0 || sx >= w as f64 || sy >= h as f64 => return 0,
        Border::Zero => (sx, sy),
    };
    let (ix, iy) = (sx.floor(), sy.floor());
    let (wx, wy) = ((sx - ix) as f32, (sy - iy) as f32);
    let (ix, iy) = (ix as i64, iy as i64);
    let at = |x: i64, y: i64| match border {
        Border::Zero if x < 0 || y < 0 || x >= w || y >= h => 0.0,
        _ => image.data[(y.clamp(0, h - 1) * w + x.clamp(0, w - 1)) as usize] as f32,
    };
    let l = fma::<false>(wy, at(ix, iy + 1) - at(ix, iy), at(ix, iy));
    let r = fma::<false>(wy, at(ix + 1, iy + 1) - at(ix + 1, iy), at(ix + 1, iy));
    fma::<false>(wx, r - l, l).round_ties_even() as u8
}

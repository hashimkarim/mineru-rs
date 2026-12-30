//! OpenCV 5.1 (with Intel IPP, as the PyPI wheels ship it) and Pillow
//! operations, reproduced to the last bit. `parity/ops.sh` compares every
//! function here with the Python packages on random images. `resize_cubic` is
//! that of OpenCV 4.10, which only the tier `paddleocr-vl` uses.

mod components;
mod ink;
mod jpeg;
mod lanczos;
mod morph;
mod plain;
mod resize;
mod warp;
mod webp;

pub use components::{Component, connected_components};
pub use ink::{ink, is_blank};
pub use jpeg::{encode_cmyk_jpeg, encode_full_jpeg, encode_gray_jpeg, encode_jpeg, encode_jpeg_quality, with_comment};
pub use lanczos::{Filter, Sample, resize, resize_lanczos, thumbnail};
pub use morph::{dilate, open, otsu_level};
pub use plain::{encode_bmp, encode_tiff};
pub use resize::{resize_area, resize_cubic, resize_linear, shrink_area, widen_linear_f32};
pub use warp::{Border, Matrix, invert_affine, rotation_matrix, warp_affine};
pub use webp::{encode_webp, encode_webp_alpha};

/// A tightly packed single-channel image.
#[derive(Clone, Debug, PartialEq, Default)]
pub struct Image<T> {
    pub w: usize,
    pub h: usize,
    pub data: Vec<T>,
}

pub type Gray = Image<u8>;
pub type Rgb = Image<[u8; 3]>;

impl<T: Copy> Image<T> {
    pub fn new(w: usize, h: usize, value: T) -> Self {
        Image { w, h, data: vec![value; w * h] }
    }

    pub fn from_vec(w: usize, h: usize, data: Vec<T>) -> Self {
        assert_eq!(data.len(), w * h);
        Image { w, h, data }
    }

    pub fn row(&self, y: usize) -> &[T] {
        &self.data[y * self.w..(y + 1) * self.w]
    }

    pub fn row_mut(&mut self, y: usize) -> &mut [T] {
        &mut self.data[y * self.w..(y + 1) * self.w]
    }

    /// `image[y0:y1, x0:x1]` with bounds clamped to the image.
    pub fn crop(&self, x0: usize, y0: usize, x1: usize, y1: usize) -> Self {
        let (x1, y1) = (x1.min(self.w), y1.min(self.h));
        let (x0, y0) = (x0.min(x1), y0.min(y1));
        let mut data = Vec::with_capacity((x1 - x0) * (y1 - y0));
        for y in y0..y1 {
            data.extend_from_slice(&self.row(y)[x0..x1]);
        }
        Image { w: x1 - x0, h: y1 - y0, data }
    }

    /// `PIL.Image.crop`: what is outside of the image gets `outside`.
    pub fn crop_padded(&self, x0: i64, y0: i64, x1: i64, y1: i64, outside: T) -> Self {
        Self::build((x1 - x0).max(0) as usize, (y1 - y0).max(0) as usize, |x, y| {
            let (x, y) = (x as i64 + x0, y as i64 + y0);
            let inside = (0..self.w as i64).contains(&x) && (0..self.h as i64).contains(&y);
            if inside { self.data[y as usize * self.w + x as usize] } else { outside }
        })
    }

    /// `numpy.rot90(image, k)`: `k` quarter turns counter-clockwise.
    pub fn rot90(&self, k: i32) -> Self {
        let (w, h) = (self.w, self.h);
        let at = |x: usize, y: usize| self.data[y * w + x];
        match k.rem_euclid(4) {
            0 => self.clone(),
            1 => Self::build(h, w, |x, y| at(w - 1 - y, x)),
            2 => Self::build(w, h, |x, y| at(w - 1 - x, h - 1 - y)),
            _ => Self::build(h, w, |x, y| at(y, h - 1 - x)),
        }
    }

    pub fn flip_horizontal(&self) -> Self {
        let mut out = self.clone();
        for y in 0..self.h {
            out.row_mut(y).reverse();
        }
        out
    }

    fn build(w: usize, h: usize, f: impl Fn(usize, usize) -> T) -> Self {
        let mut data = Vec::with_capacity(w * h);
        for y in 0..h {
            data.extend((0..w).map(|x| f(x, y)));
        }
        Image { w, h, data }
    }
}

/// `PIL.Image.convert("L")` of packed RGB.
pub fn rgb_to_l(rgb: &[u8]) -> Vec<u8> {
    let (pixels, _) = rgb.as_chunks::<3>();
    pixels
        .iter()
        .map(|&[r, g, b]| ((r as u32 * 19595 + g as u32 * 38470 + b as u32 * 7471 + 0x8000) >> 16) as u8)
        .collect()
}

/// `cv2.cvtColor(rgb, cv2.COLOR_RGB2GRAY)`.
pub fn rgb_to_gray(rgb: &[u8]) -> Vec<u8> {
    let (pixels, _) = rgb.as_chunks::<3>();
    pixels
        .iter()
        .map(|&[r, g, b]| ((r as u32 * 9798 + g as u32 * 19235 + b as u32 * 3735 + 0x4000) >> 15) as u8)
        .collect()
}

/// Whether the AVX2 and FMA paths may run.
pub(crate) fn has_fma() -> bool {
    #[cfg(target_arch = "x86_64")]
    {
        std::is_x86_feature_detected!("avx2") && std::is_x86_feature_detected!("fma")
    }
    #[cfg(not(target_arch = "x86_64"))]
    {
        false
    }
}

/// `a * b + c` rounded once. Without FMA hardware the product is exact in
/// f64, so only the sum can round twice.
#[inline(always)]
pub(crate) fn fma<const HW: bool>(a: f32, b: f32, c: f32) -> f32 {
    if HW { a.mul_add(b, c) } else { (a as f64 * b as f64 + c as f64) as f32 }
}

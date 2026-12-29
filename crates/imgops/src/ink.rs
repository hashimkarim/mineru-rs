//! `cv2.GaussianBlur` and `cv2.adaptiveThreshold`, as Marker combines them to
//! tell ink from paper.

use crate::{Gray, fma, has_fma};

/// Weights of the 7 pixel blur, in 1/256.
const BLUR: [u32; 7] = [8, 28, 56, 72, 56, 28, 8];
const WINDOW: usize = 31;
const CONTRAST: i32 = 15;

/// A position outside `0..n` mirrored back, without repeating the edge.
fn reflect(i: isize, n: usize) -> usize {
    if n == 1 {
        return 0;
    }
    let period = 2 * (n as isize - 1);
    let i = i.rem_euclid(period);
    i.min(period - i) as usize
}

/// `cv2.GaussianBlur(image, (7, 7), 0)`
fn blur(image: &Gray) -> Gray {
    let (w, h) = (image.w, image.h);
    let columns: Vec<usize> = (-3..w as isize + 3).map(|x| reflect(x, w)).collect();
    let mut across = vec![0u32; w * h];
    let mut line = vec![0u32; w + 6];
    for (out, y) in across.chunks_exact_mut(w).zip(0..h) {
        let row = image.row(y);
        line.iter_mut().zip(&columns).for_each(|(v, &x)| *v = row[x] as u32);
        for (x, o) in out.iter_mut().enumerate() {
            *o = BLUR.iter().zip(&line[x..x + 7]).map(|(k, v)| k * v).sum();
        }
    }
    let mut out = Gray::new(w, h, 0);
    let mut sums = vec![0u32; w];
    for y in 0..h {
        sums.fill(0x8000);
        for (k, dy) in BLUR.iter().zip(-3isize..) {
            let from = reflect(y as isize + dy, h) * w;
            sums.iter_mut().zip(&across[from..from + w]).for_each(|(s, v)| *s += k * v);
        }
        out.row_mut(y).iter_mut().zip(&sums).for_each(|(o, s)| *o = (s >> 16) as u8);
    }
    out
}

/// The weights of `cv2.getGaussianKernel(31, 0)` in 32 bits.
fn kernel() -> [f32; WINDOW] {
    let sigma = 5.0f64;
    let weight = |i: usize| (-(i as f64 - 15.0).powi(2) / (2.0 * sigma * sigma)).exp();
    let sum: f64 = (0..WINDOW).map(weight).sum();
    std::array::from_fn(|i| (weight(i) / sum) as f32)
}

/// The local mean, weighted by a Gaussian window; the edge pixels repeat.
fn local_mean(image: &Gray) -> Vec<f32> {
    if has_fma() {
        #[cfg(target_arch = "x86_64")]
        // SAFETY: the features were just detected
        return unsafe { local_mean_fma(image) };
    }
    // These processors always have the instruction.
    weigh::<{ cfg!(target_arch = "aarch64") }>(image)
}

#[cfg(target_arch = "x86_64")]
#[target_feature(enable = "avx2,fma")]
fn local_mean_fma(image: &Gray) -> Vec<f32> {
    weigh::<true>(image)
}

/// The sums in OpenCV's order. Its vector code fuses products and sums; the
/// scalar code for the last columns does not, except where the compiler did.
#[inline(always)]
fn weigh<const HW: bool>(image: &Gray) -> Vec<f32> {
    const R: usize = WINDOW / 2;
    const FUSED_BY_COMPILER: usize = 29;
    let (w, h) = (image.w, image.h);
    let k = kernel();
    let mut across: Vec<f32> = image.data.iter().map(|&v| v as f32).collect();
    if w > 1 {
        let mut line = vec![0f32; w + 2 * R];
        for (out, y) in across.chunks_exact_mut(w).zip(0..h) {
            let row = image.row(y);
            line.iter_mut().enumerate().for_each(|(x, v)| *v = row[x.saturating_sub(R).min(w - 1)] as f32);
            let (vector, scalar) = out.split_at_mut(w / 4 * 4);
            vector.iter_mut().zip(&line).for_each(|(o, v)| *o = k[0] * v);
            for (j, k) in k.iter().enumerate().skip(1) {
                vector.iter_mut().zip(&line[j..]).for_each(|(o, &v)| *o = fma::<HW>(*k, v, *o));
            }
            for (x, o) in (w / 4 * 4..).zip(scalar) {
                *o = k[0] * line[x];
                for (j, k) in k.iter().enumerate().skip(1) {
                    let v = line[x + j];
                    *o = if j >= FUSED_BY_COMPILER { fma::<HW>(*k, v, *o) } else { *o + k * v };
                }
            }
        }
    }
    if h == 1 {
        return across;
    }
    let mut out = vec![0f32; w * h];
    let row = |y: usize| &across[y * w..(y + 1) * w];
    for (sums, y) in out.chunks_exact_mut(w).zip(0..h) {
        let (vector, scalar) = sums.split_at_mut(w / 8 * 8);
        let start = w / 8 * 8;
        vector.iter_mut().zip(row(y)).for_each(|(s, v)| *s = k[R] * v);
        scalar.iter_mut().zip(&row(y)[start..]).for_each(|(s, v)| *s = k[R] * v);
        for d in 1..=R {
            let (above, below) = (row(y.saturating_sub(d)), row((y + d).min(h - 1)));
            let k = k[R + d];
            for ((s, a), b) in vector.iter_mut().zip(above).zip(below) {
                *s = fma::<HW>(a + b, k, *s);
            }
            for ((s, a), b) in scalar.iter_mut().zip(&above[start..]).zip(&below[start..]) {
                *s += (a + b) * k;
            }
        }
    }
    out
}

/// The blurred image's pixels that are clearly darker than their surroundings:
/// `cv2.adaptiveThreshold(..., ADAPTIVE_THRESH_GAUSSIAN_C, THRESH_BINARY_INV, 31, 15)`.
pub fn ink(image: &Gray) -> Vec<bool> {
    if image.data.is_empty() {
        return Vec::new();
    }
    let blurred = blur(image);
    let mean = local_mean(&blurred);
    blurred.data.iter().zip(mean).map(|(&v, m)| v as i32 - m.round_ties_even() as i32 <= -CONTRAST).collect()
}

/// `is_blank_gray`: no pixel stands out from its surroundings.
pub fn is_blank(image: &Gray) -> bool {
    let low = image.data.iter().min();
    let high = image.data.iter().max();
    let (Some(&low), Some(&high)) = (low, high) else { return true };
    (high - low) as i32 <= CONTRAST || !ink(image).contains(&true)
}

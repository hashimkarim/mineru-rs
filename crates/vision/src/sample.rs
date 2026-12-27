//! Resizing the way DocVortex does it: the coordinates and weights of
//! `foundation/_image_numeric.py`, with the sampling of its core.

use docvortex_core::image_numeric;
use imgops::Image;

/// A kind of pixel that can be resized.
pub trait Pixel: Copy {
    const CHANNELS: usize;
    const DEPTH: u8;
    fn to_bytes(pixels: &[Self]) -> Vec<u8>;
    fn from_bytes(bytes: Vec<u8>) -> Vec<Self>;
}

impl Pixel for u8 {
    const CHANNELS: usize = 1;
    const DEPTH: u8 = 1;
    fn to_bytes(pixels: &[Self]) -> Vec<u8> {
        pixels.to_vec()
    }
    fn from_bytes(bytes: Vec<u8>) -> Vec<Self> {
        bytes
    }
}

impl Pixel for [u8; 3] {
    const CHANNELS: usize = 3;
    const DEPTH: u8 = 1;
    fn to_bytes(pixels: &[Self]) -> Vec<u8> {
        pixels.as_flattened().to_vec()
    }
    fn from_bytes(bytes: Vec<u8>) -> Vec<Self> {
        bytes.as_chunks().0.to_vec()
    }
}

impl Pixel for f32 {
    const CHANNELS: usize = 1;
    const DEPTH: u8 = 4;
    fn to_bytes(pixels: &[Self]) -> Vec<u8> {
        pixels.iter().flat_map(|v| v.to_ne_bytes()).collect()
    }
    fn from_bytes(bytes: Vec<u8>) -> Vec<Self> {
        bytes.as_chunks().0.iter().map(|b| f32::from_ne_bytes(*b)).collect()
    }
}

/// The pixels that each new one is made of, and their weights.
#[derive(Default)]
struct Axis {
    indices: Vec<Vec<usize>>,
    weights: Vec<Vec<f32>>,
}

impl Axis {
    fn push(&mut self, indices: Vec<usize>, weights: Vec<f32>) {
        self.indices.push(indices);
        self.weights.push(weights);
    }

    /// Two neighbours, from `base` on, that stay within the image.
    fn push_pair(&mut self, base: i64, source: usize, weights: [i64; 2]) {
        let index = |i: i64| i.clamp(0, source as i64 - 1) as usize;
        self.push(vec![index(base), index(base + 1)], weights.map(|w| w as f32).to_vec());
    }
}

/// How the core has to round.
#[derive(Clone, Copy, PartialEq)]
enum Method {
    Float = 0,
    Fixed = 1,
    Enlarged = 2,
    Area = 3,
    /// Rounds twice, with weights of eight bits.
    Eighth = 4,
    /// Rounds twice, with weights of seven bits.
    Seventh = 5,
    Cubic = 6,
    Half = 7,
}

fn method<P: Pixel>((w, h): (usize, usize), (tw, th): (usize, usize)) -> Method {
    let c = P::CHANNELS;
    if P::DEPTH != 1 {
        return Method::Float;
    }
    if c == 1 && [2, 4].iter().any(|v| tw == w * v && th == h * v) {
        return Method::Enlarged;
    }
    let least = if c != 3 && tw * 2 >= w { 16 } else { 32 };
    if tw < w && th < h && tw * 3 >= w && tw * c >= 8 && w * c >= least {
        return Method::Eighth;
    }
    let is_large = c == 1 && w >= 8 && tw >= 8 && th >= 8;
    if is_large && ((tw >= w && th >= h) || w > 2 * tw || h > 2 * th) {
        return Method::Seventh;
    }
    Method::Fixed
}

/// Linear weights between the centres of pixels.
fn linear(source: usize, target: usize, is_row: bool, is_fixed: bool) -> Axis {
    let scale = 1.0 / (target as f64 / source as f64);
    let mut axis = Axis::default();
    for i in 0..target {
        let at = ((i as f64 + 0.5) * scale - 0.5) as f32;
        let mut base = at.floor() as i64;
        let mut fraction = at - base as f32;
        if is_row {
            if base < 0 || base >= source as i64 - 1 {
                fraction = 0.0;
            }
            base = base.clamp(0, source as i64 - 1);
        }
        let round = |w: f32| if is_fixed { (w * 2048.0).round_ties_even() } else { w };
        let index = |i: i64| i.clamp(0, source as i64 - 1) as usize;
        axis.push(vec![index(base), index(base + 1)], vec![round(1.0 - fraction), round(fraction)]);
    }
    axis
}

/// Weights of four pixels on a cubic curve.
fn cubic(source: usize, target: usize) -> Axis {
    const A: f32 = -0.75;
    let scale = 1.0 / (target as f64 / source as f64);
    let mut axis = Axis::default();
    for i in 0..target {
        let at = ((i as f64 + 0.5) * scale - 0.5) as f32;
        let base = at.floor() as i64;
        let x = at - base as f32;
        let p = x + 1.0;
        let outer = A.mul_add(p, -5.0 * A).mul_add(p, 8.0 * A).mul_add(p, -4.0 * A);
        let inner = |x: f32| ((A + 2.0).mul_add(x, -(A + 3.0)) * x).mul_add(x, 1.0);
        let (second, third) = (inner(x), inner(1.0 - x));
        let weights = [outer, second, third, 1.0 - outer - second - third];
        let index = |i: i64| i.clamp(0, source as i64 - 1) as usize;
        axis.push((base - 1..base + 3).map(index).collect(), weights.map(|w| (w * 2048.0).round_ties_even()).to_vec());
    }
    axis
}

/// The share of each old pixel in a new one.
fn area(source: usize, target: usize) -> Axis {
    let scale = source as f64 / target as f64;
    let mut axis = Axis::default();
    for i in 0..target {
        let (left, right) = (i as f64 * scale, ((i + 1) as f64 * scale).min(source as f64));
        let part = |i: usize| right.min((i + 1) as f64) - left.max(i as f64);
        let covered = (left.floor() as usize..right.ceil() as usize).filter(|i| part(*i) > 0.0);
        axis.indices.push(covered.clone().collect());
        axis.weights.push(covered.map(|i| (part(i) / (right - left)) as f32).collect());
    }
    axis
}

fn seventh(source: usize, target: usize) -> Axis {
    let ratio = (source as f64 / target as f64) as f32;
    let offset = 0.5 * ratio - 0.5;
    let mut axis = Axis::default();
    for i in 0..target {
        let at = (i as f32).mul_add(ratio, offset);
        let base = at.floor();
        let left = ((base + 1.0 - at) * 128.0) as i64;
        axis.push_pair(base as i64, source, [left, 128 - left]);
    }
    axis
}

/// Rows, or columns: `at` holds places as numbers of 16 bits after the point.
fn eighth(source: usize, at: impl Iterator<Item = i64>) -> Axis {
    let mut axis = Axis::default();
    for at in at {
        let fraction = (at & 65535) >> 8;
        axis.push_pair(at >> 16, source, [256 - fraction, fraction]);
    }
    axis
}

fn eighth_rows(source: usize, target: usize) -> Axis {
    let (s, t) = (source as i64, target as i64);
    eighth(source, (0..t).map(|i| (((i << 16) + 32768) * s + t / 2) / t - 32768 + 128))
}

/// The places of the columns of all channels. The rounding goes by blocks
/// of 16 values, as in the SIMD code this follows.
fn eighth_columns(source: usize, target: usize, channels: usize) -> Axis {
    const BLOCK: usize = 16;
    let count = target * channels;
    let ratio = if target * 2 >= source { 2 } else { 3 };
    let mut blocks = if source * channels >= BLOCK * ratio { count / 32 * 2 } else { 0 };
    let rounded = |value: usize| ((value + target / 2) / target) as i64;
    let aligned = |pixel: usize| rounded(((pixel << 16) + 32768) * source) - 32768 + 128;
    let mut places = vec![0i64; count];
    let mut store = |position: usize, width: usize, base: i64, is_stepped: bool| {
        for (i, place) in places[position..position + width].iter_mut().enumerate() {
            let offset = (i + position % channels) / channels;
            let delta =
                if is_stepped { offset as i64 * rounded(source << 16) } else { rounded((offset * source) << 16) };
            *place = base + delta;
        }
    };
    if channels == 3 {
        let mut whole = blocks;
        while whole > 0 {
            let position = (whole - 1) * BLOCK;
            let first = (aligned(position / 3) >> 16) * 3 + (position % 3) as i64;
            if first + (BLOCK * ratio) as i64 <= (source * 3) as i64 {
                break;
            }
            whole -= 1;
        }
        let triplets = if blocks > 3 { whole / 3 } else { 0 };
        let (five, six) = (rounded((source * 5) << 16), rounded((source * 6) << 16));
        let (mut base, mut age, mut done) = (aligned(0), 0, 0);
        for _ in 0..triplets {
            if age == 170 {
                (base, age) = (aligned(done * BLOCK / 3), 0);
            } else {
                age += 1;
            }
            for step in [five, five, six] {
                store(done * BLOCK, BLOCK, base, false);
                base += step;
                done += 1;
            }
        }
        for block in done..blocks {
            store(block * BLOCK, BLOCK, aligned(block * BLOCK / 3), true);
        }
        blocks = blocks.max(done);
    } else {
        let mut base = aligned(0);
        let step = rounded((source * BLOCK / channels) << 16);
        for block in 0..blocks {
            if block % 512 == 0 {
                base = aligned(block * BLOCK / channels);
            }
            store(block * BLOCK, BLOCK, base, false);
            base += step;
        }
    }
    let mut position = blocks * BLOCK;
    while position < count {
        position = position.min(count - 8);
        store(position, 8, aligned(position / channels), channels == 3);
        position += 8;
    }
    eighth(source, places.into_iter())
}

/// `resize_image(image, None, scale=(scale, scale), interpolation="area")`,
/// where the scale is less than one.
pub fn shrink<P: Pixel>(image: &Image<P>, scale: f64) -> Image<P> {
    let size = |v: usize| pyext::round0(v as f64 * scale) as usize;
    resize_area(image, size(image.w), size(image.h))
}

/// `resize_image(image, (w, h), interpolation="area")` to a smaller size.
pub fn resize_area<P: Pixel>(image: &Image<P>, w: usize, h: usize) -> Image<P> {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    let is_half = P::DEPTH == 1 && image.w == w * 2 && image.h == h * 2;
    let method = if is_half { Method::Half } else { Method::Area };
    apply(image, (w, h), method, (&area(image.w, w), &area(image.h, h)))
}

/// `resize_image(image, (w, h), interpolation="cubic")` for bytes.
pub fn resize_cubic(image: &Image<[u8; 3]>, w: usize, h: usize) -> Image<[u8; 3]> {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    apply(image, (w, h), Method::Cubic, (&cubic(image.w, w), &cubic(image.h, h)))
}

/// `resize_image(image, (w, h))`
pub fn resize_linear<P: Pixel>(image: &Image<P>, w: usize, h: usize) -> Image<P> {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    let mut method = method::<P>((image.w, image.h), (w, h));
    let is_half = image.w == w * 2 && image.h == h * 2;
    let (columns, rows) = match method {
        Method::Eighth => (eighth_columns(image.w, w, P::CHANNELS), eighth_rows(image.h, h)),
        Method::Seventh => (seventh(image.w, w), seventh(image.h, h)),
        _ if is_half => {
            method = if P::DEPTH == 1 { Method::Half } else { Method::Area };
            (area(image.w, w), area(image.h, h))
        }
        _ => {
            let is_fixed = P::DEPTH == 1;
            (linear(image.w, w, true, is_fixed), linear(image.h, h, false, is_fixed))
        }
    };
    apply(image, (w, h), method, (&columns, &rows))
}

fn apply<P: Pixel>(
    image: &Image<P>,
    (w, h): (usize, usize),
    method: Method,
    (columns, rows): (&Axis, &Axis),
) -> Image<P> {
    let bytes = image_numeric::resize(
        &P::to_bytes(&image.data),
        image.w,
        image.h,
        P::CHANNELS,
        P::DEPTH,
        w,
        h,
        method as u8,
        &columns.indices,
        &columns.weights,
        &rows.indices,
        &rows.weights,
    );
    Image::from_vec(w, h, P::from_bytes(bytes.expect("the weights fit the image")))
}

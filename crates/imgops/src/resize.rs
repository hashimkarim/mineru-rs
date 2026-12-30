use crate::{Image, Rgb, fma};

struct Decimate {
    source: usize,
    dest: usize,
    alpha: f32,
}

fn area_table(source: usize, dest: usize, scale: f64) -> Vec<Decimate> {
    let mut table = Vec::with_capacity(source * 2);
    for d in 0..dest {
        let start = d as f64 * scale;
        let end = start + scale;
        let width = scale.min(source as f64 - start);
        let last = (end.floor() as usize).min(source - 1);
        let first = (start.ceil() as usize).min(last);
        if first as f64 - start > 1e-3 {
            table.push(Decimate { source: first - 1, dest: d, alpha: ((first as f64 - start) / width) as f32 });
        }
        for s in first..last {
            table.push(Decimate { source: s, dest: d, alpha: (1.0 / width) as f32 });
        }
        if end - last as f64 > 1e-3 {
            table.push(Decimate {
                source: last,
                dest: d,
                alpha: ((end - last as f64).min(1.0).min(width) / width) as f32,
            });
        }
    }
    table
}

/// `cv2.resize(image, (w, h), interpolation=cv2.INTER_AREA)`.
pub fn resize_area(image: &Image<u8>, w: usize, h: usize) -> Image<u8> {
    // OpenCV goes through the inverse scale, which matters for the last bit
    area(image, w, h, 1.0 / (w as f64 / image.w as f64), 1.0 / (h as f64 / image.h as f64))
}

/// `cv2.resize(image, None, fx=f, fy=f, interpolation=cv2.INTER_AREA)` for
/// `f` up to 1.
pub fn shrink_area(image: &Image<u8>, f: f64) -> Image<u8> {
    let size = |n: usize| (n as f64 * f).round_ties_even() as usize;
    area(image, size(image.w), size(image.h), 1.0 / f, 1.0 / f)
}

fn area(image: &Image<u8>, w: usize, h: usize, scale_x: f64, scale_y: f64) -> Image<u8> {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    if scale_x < 1.0 || scale_y < 1.0 {
        return linear_fixed(image, w, h, true);
    }
    let (ix, iy) = (scale_x.round_ties_even(), scale_y.round_ties_even());
    if (scale_x - ix).abs() < f64::EPSILON && (scale_y - iy).abs() < f64::EPSILON {
        return area_integer(image, w, h, ix as usize, iy as usize);
    }
    let xtable = area_table(image.w, w, scale_x);
    let ytable = area_table(image.h, h, scale_y);
    let mut out = Image::new(w, h, 0u8);
    let mut line = vec![0f32; w];
    let mut sum = vec![0f32; w];
    let mut k = 0;
    while k < ytable.len() {
        let dest = ytable[k].dest;
        let mut first = true;
        while k < ytable.len() && ytable[k].dest == dest {
            let source = image.row(ytable[k].source);
            line.fill(0.0);
            for t in &xtable {
                line[t.dest] += source[t.source] as f32 * t.alpha;
            }
            let beta = ytable[k].alpha;
            if first {
                sum.iter_mut().zip(&line).for_each(|(s, v)| *s = beta * v);
                first = false;
            } else {
                sum.iter_mut().zip(&line).for_each(|(s, v)| *s += beta * v);
            }
            k += 1;
        }
        for (o, s) in out.row_mut(dest).iter_mut().zip(&sum) {
            *o = s.round_ties_even() as u8;
        }
    }
    out
}

fn area_integer(image: &Image<u8>, w: usize, h: usize, sx: usize, sy: usize) -> Image<u8> {
    let mut out = Image::new(w, h, 0u8);
    let scale = 1.0f32 / (sx * sy) as f32;
    let mut sums = vec![0u32; w];
    for y in 0..h {
        sums.fill(0);
        let rows = (y * sy).min(image.h)..((y + 1) * sy).min(image.h);
        let whole = if rows.len() == sy { (image.w / sx).min(w) } else { 0 };
        for r in rows.clone() {
            for (sum, cell) in sums.iter_mut().zip(image.row(r).chunks(sx)) {
                *sum += cell.iter().map(|&v| v as u32).sum::<u32>();
            }
        }
        for (x, (o, &sum)) in out.row_mut(y).iter_mut().zip(&sums).enumerate() {
            *o = if x >= whole {
                // a cell that the image only partly fills, or not at all
                let count = rows.len() * image.w.saturating_sub(x * sx).min(sx);
                (sum as f32 / count as f32).round_ties_even() as u8
            } else if (sx, sy) == (2, 2) {
                ((sum + 2) >> 2) as u8
            } else {
                (sum as f32 * scale).round_ties_even() as u8
            };
        }
    }
    out
}

/// `cv2.resize(image, (w, h), interpolation=cv2.INTER_LINEAR)`.
pub fn resize_linear(image: &Image<u8>, w: usize, h: usize) -> Image<u8> {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    if image.w == 2 * w && image.h == 2 * h {
        return area_integer(image, w, h, 2, 2);
    }
    linear_fixed(image, w, h, false)
}

/// Source index and the two 11-bit weights for every output position.
fn linear_table(source: usize, dest: usize, area: bool, clamp: bool) -> Vec<(i32, i32, i32)> {
    let inverse = dest as f64 / source as f64;
    let scale = 1.0 / inverse;
    (0..dest)
        .map(|d| {
            let (mut s, mut f);
            if area {
                s = (d as f64 * scale).floor() as i32;
                f = ((d + 1) as f64 - (s + 1) as f64 * inverse) as f32;
                f = if f <= 0.0 { 0.0 } else { f - f.floor() };
            } else {
                f = ((d as f64 + 0.5) * scale - 0.5) as f32;
                s = f.floor() as i32;
                f -= s as f32;
            }
            if clamp {
                if s < 0 {
                    (s, f) = (0, 0.0);
                }
                if s >= source as i32 - 1 {
                    (s, f) = (source as i32 - 1, 0.0);
                }
            }
            (s, ((1.0 - f) * 2048.0).round_ties_even() as i32, (f * 2048.0).round_ties_even() as i32)
        })
        .collect()
}

fn linear_fixed(image: &Image<u8>, w: usize, h: usize, area: bool) -> Image<u8> {
    let xtable = linear_table(image.w, w, area, true);
    let ytable = linear_table(image.h, h, area, false);
    let last = image.w - 1;
    let horizontal = |y: usize, out: &mut Vec<i32>| {
        let row = image.row(y);
        out.clear();
        out.extend(xtable.iter().map(|&(s, a0, a1)| {
            let s = s as usize;
            row[s] as i32 * a0 + row[(s + 1).min(last)] as i32 * a1
        }));
    };
    let mut out = Image::new(w, h, 0u8);
    let mut rows: [(usize, Vec<i32>); 2] = [(usize::MAX, Vec::new()), (usize::MAX, Vec::new())];
    for (y, &(s, b0, b1)) in ytable.iter().enumerate() {
        let clip = |v: i32| v.clamp(0, image.h as i32 - 1) as usize;
        let (r0, r1) = (clip(s), clip(s + 1));
        if rows[0].0 != r0 {
            rows.swap(0, 1);
            if rows[0].0 != r0 {
                horizontal(r0, &mut rows[0].1);
                rows[0].0 = r0;
            }
        }
        if rows[1].0 != r1 {
            horizontal(r1, &mut rows[1].1);
            rows[1].0 = r1;
        }
        for ((o, &t), &b) in out.row_mut(y).iter_mut().zip(&rows[0].1).zip(&rows[1].1) {
            *o = ((((b0 * (t >> 4)) >> 16) + ((b1 * (b >> 4)) >> 16) + 2) >> 2) as u8;
        }
    }
    out
}

/// `cv2.resize(image, (w, image.h), interpolation=cv2.INTER_LINEAR)` for
/// float images: only the width may change.
pub fn widen_linear_f32(image: &Image<f32>, w: usize) -> Image<f32> {
    if w == image.w {
        return image.clone();
    }
    let scale = image.w as f64 / w as f64;
    let table: Vec<(usize, f32)> = (0..w)
        .map(|d| {
            let x = (d as f64 + 0.5) * scale - 0.5;
            let i = x.floor();
            if i < 0.0 {
                (0, 0.0)
            } else if i >= (image.w - 1) as f64 {
                (image.w - 1, 0.0)
            } else {
                (i as usize, (x - i) as f32)
            }
        })
        .collect();
    let mut out = Image::new(w, image.h, 0f32);
    for y in 0..image.h {
        let row = image.row(y);
        for (o, &(i, f)) in out.row_mut(y).iter_mut().zip(&table) {
            let (p, q) = (row[i], row[(i + 1).min(image.w - 1)]);
            *o = fma::<false>(f, q - p, p);
        }
    }
    out
}

/// For every output position the first of four places in the source, which may
/// lie outside of it, and their weights.
fn cubic_table(source: usize, dest: usize) -> Vec<(i64, [f32; 4])> {
    const A: f64 = -0.75;
    let scale = source as f64 / dest as f64;
    let entry = |d: usize| {
        let at = (d as f64 + 0.5) * scale - 0.5;
        let x = at - at.floor();
        let y = 1.0 - x;
        let near = |t: f64| ((A + 2.0) * t - (A + 3.0)) * t * t + 1.0;
        (at.floor() as i64 - 1, [A * x * y * y, near(x), near(y), A * y * x * x].map(|v| v as f32))
    };
    (0..dest).map(entry).collect()
}

/// `cv2.resize(image, (w, h), interpolation=cv2.INTER_CUBIC)` as OpenCV 4.10
/// has Intel IPP compute it: in `f32`, along the rows first. A value in some
/// million that lies between two whole numbers is rounded the other way.
pub fn resize_cubic(image: &Rgb, w: usize, h: usize) -> Rgb {
    if (w, h) == (image.w, image.h) {
        return image.clone();
    }
    let within = |at: i64, size: usize| at.clamp(0, size as i64 - 1) as usize;
    let columns: Vec<([usize; 4], [f32; 4])> = cubic_table(image.w, w)
        .into_iter()
        .map(|(at, weights)| (std::array::from_fn(|i| within(at + i as i64, image.w)), weights))
        .collect();
    let horizontal = |y: usize| -> Vec<[f32; 3]> {
        let row = image.row(y);
        let sum = |(at, k): &([usize; 4], [f32; 4])| {
            let p = at.map(|x| row[x].map(f32::from));
            std::array::from_fn(|c| p[0][c] * k[0] + p[1][c] * k[1] + p[2][c] * k[2] + p[3][c] * k[3])
        };
        columns.iter().map(sum).collect()
    };
    let mut out = Rgb::new(w, h, [0; 3]);
    // The rows of the source that are in use.
    let mut rows: Vec<(usize, Vec<[f32; 3]>)> = Vec::new();
    for (y, (at, k)) in cubic_table(image.h, h).into_iter().enumerate() {
        let wanted: [usize; 4] = std::array::from_fn(|i| within(at + i as i64, image.h));
        rows.retain(|(own, _)| wanted.contains(own));
        for own in wanted {
            if !rows.iter().any(|(known, _)| *known == own) {
                rows.push((own, horizontal(own)));
            }
        }
        let place = |own: usize| rows.iter().position(|(known, _)| *known == own).unwrap_or_default();
        let [a, b, c, d] = wanted.map(|own| &rows[place(own)].1);
        for (x, pixel) in out.row_mut(y).iter_mut().enumerate() {
            for (channel, value) in pixel.iter_mut().enumerate() {
                let p = [a, b, c, d].map(|row| row[x][channel]);
                let sum = fma::<false>(p[0], k[0], p[1] * k[1]) + fma::<false>(p[2], k[2], p[3] * k[3]);
                *value = sum.round_ties_even().clamp(0.0, 255.0) as u8;
            }
        }
    }
    out
}

//! Finds the folds of leaflets that were scanned open: the port of
//! `document/_wide_folds.py`. They are cut only if several clear lines go
//! from top to bottom at the same distance.

use crate::plan::Options;

/// The least change of brightness that counts as an edge.
const EDGE: i16 = 28;

fn share(count: usize, all: usize) -> f64 {
    count as f64 / all as f64
}

fn median(values: &mut [f64]) -> f64 {
    values.sort_unstable_by(f64::total_cmp);
    let half = values.len() / 2;
    if values.len() % 2 == 1 { values[half] } else { (values[half - 1] + values[half]) / 2.0 }
}

/// The ranges of `n` items in `parts` groups; the first ones get one more.
fn split(n: usize, parts: usize) -> impl Iterator<Item = std::ops::Range<usize>> {
    let start = move |i: usize| i * (n / parts) + i.min(n % parts);
    (0..parts).map(move |i| start(i)..start(i + 1))
}

struct Pixels<'a> {
    rgb: &'a [[u8; 3]],
    width: usize,
    height: usize,
}

impl Pixels<'_> {
    /// Whether nothing crosses the strips on both sides of a fold.
    fn has_clear_sides(&self, left: usize, right: usize) -> bool {
        let margin = (pyext::round0(self.height as f64 * 0.004) as usize).max(3);
        [left.saturating_sub(margin)..left, right..(right + margin).min(self.width)]
            .into_iter()
            .all(|strip| self.is_clear(strip, margin / 2))
    }

    fn is_clear(&self, strip: std::ops::Range<usize>, middle: usize) -> bool {
        let row = |y: usize| &self.rgb[y * self.width..][strip.clone()];
        if strip.len() <= middle {
            return false;
        }
        let paper: [f64; 3] = std::array::from_fn(|c| {
            median(&mut (0..self.height).map(|y| f64::from(row(y)[middle][c])).collect::<Vec<_>>())
        });
        if paper.iter().sum::<f64>() / 3.0 < 160.0 {
            return false;
        }
        let mut before = None;
        let mut most_spread = 0f64;
        let is_ink: Vec<bool> = (0..self.height)
            .map(|y| {
                let row = row(y);
                let color: [f64; 3] =
                    std::array::from_fn(|c| row.iter().map(|p| f64::from(p[c])).sum::<f64>() / row.len() as f64);
                let brightness = color.iter().sum::<f64>() / 3.0;
                let pixels = || row.iter().map(|p| p.iter().map(|v| f64::from(*v)).sum::<f64>() / 3.0);
                let (least, most) = (pixels().fold(f64::INFINITY, f64::min), pixels().fold(0.0, f64::max));
                most_spread = most_spread.max(most - least);
                let has_line =
                    before.replace(brightness).is_some_and(|b: f64| (brightness - b).abs() > f64::from(EDGE));
                has_line || color.iter().zip(&paper).any(|(c, p)| (c - p).abs() > 55.0)
            })
            .collect();
        let body = self.height / 6..self.height - self.height.div_ceil(6);
        let count = is_ink.iter().filter(|ink| **ink).count();
        share(count, self.height) <= 0.06 && !is_ink[body].contains(&true) && most_spread <= 95.0
    }
}

/// The left edges of all panels and the width of the picture.
pub fn find(rgb: &[u8], [width, height]: [usize; 2], options: &Options) -> Option<Vec<usize>> {
    let rows = 768.min(height).min(options.max_analysis_pixels / width);
    if rows < 100 || options.max_pages < 3 {
        return None;
    }
    let pixels = Pixels { rgb: rgb.as_chunks().0, width, height };
    let across = width - 1;
    let step = (height - 1) as f64 / (rows - 1) as f64;
    let mut edges = Vec::with_capacity(rows * across);
    for i in 0..rows {
        let y = if i == rows - 1 { height - 1 } else { (i as f64 * step) as usize };
        let gray = |p: &[u8; 3]| i16::from(p[0] / 4 + p[1] / 2 + p[2] / 4);
        let row = &pixels.rgb[y * width..][..width];
        edges.extend(row.windows(2).map(|p| (gray(&p[1]) - gray(&p[0])).abs() > EDGE));
    }
    let mut bands = vec![0u8; across];
    for band in split(rows, 10) {
        let mut counts = vec![0usize; across];
        for row in edges[band.start * across..band.end * across].chunks(across) {
            row.iter().zip(&mut counts).for_each(|(edge, count)| *count += usize::from(*edge));
        }
        counts.iter().zip(&mut bands).for_each(|(count, sum)| *sum += u8::from(share(*count, band.len()) > 0.22));
    }
    let high = height as f64;
    // Not the frame around all of it.
    let is_inside = |x: usize| x as f64 > high * 0.28 && (x as f64) < width as f64 - high * 0.28;
    let places: Vec<usize> = (1..width).filter(|x| bands[x - 1] >= 7 && is_inside(*x)).collect();
    if places.is_empty() || places.len() > options.max_candidates {
        return None;
    }
    let mut cuts = vec![0];
    for group in places.chunk_by(|a, b| (b - a) as f64 <= high * 0.012) {
        let (left, right) = (group[0], group[group.len() - 1]);
        if (right - left) as f64 <= high * 0.012 && pixels.has_clear_sides(left, right) {
            cuts.push((left + right) / 2);
        }
    }
    if !(3..=options.max_pages).contains(&cuts.len()) {
        return None;
    }
    cuts.push(width);
    let spans: Vec<f64> = cuts.windows(2).map(|c| (c[1] - c[0]) as f64).collect();
    let inner = &spans[1..spans.len() - 1];
    let pitch = median(&mut inner.to_vec());
    let fits = (0.32 * high..=0.95 * high).contains(&pitch)
        && inner.iter().all(|span| (span - pitch).abs() <= pitch * 0.06)
        && spans.iter().all(|span| *span >= 0.85 * pitch && *span <= 1.5 * pitch);
    if !fits {
        return None;
    }
    let mut is_used = vec![false; rows];
    let inset = (pitch * 0.04) as usize;
    for panel in cuts.windows(2) {
        let body = panel[0] + inset..(panel[1] - inset).min(across);
        let counts: Vec<usize> =
            edges.chunks(across).map(|row| row[body.clone()].iter().filter(|edge| **edge).count()).collect();
        let is_full = |band: std::ops::Range<usize>| {
            let all = band.len() * body.len();
            share(counts[band].iter().sum(), all) > 0.005
        };
        if split(rows, 5).filter(|band| is_full(band.clone())).count() < 2 {
            return None;
        }
        is_used.iter_mut().zip(&counts).for_each(|(used, count)| *used |= *count > 0);
    }
    // Two rows of panels have a gap between them.
    let used: Vec<usize> = (0..rows).filter(|y| is_used[*y]).collect();
    let has_gap = used.windows(2).any(|y| (y[1] - y[0]) as f64 > rows as f64 * 0.08);
    (!has_gap).then_some(cuts)
}

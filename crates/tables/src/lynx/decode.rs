//! What the outputs of the two models mean: the port of
//! `lynxtsr/decode.py`.

use std::cell::RefCell;
use std::collections::HashMap;

use imgops::{Image, Rgb};
use vision::sample::resize_linear;

use crate::pixels::{Gray, bisect_right, close, gray, round, runs};

/// The side of the picture that the model sees.
pub const CANVAS: f64 = 488.0;
/// The places along each side that have a score.
pub const POSITIONS: usize = 244;
/// The pixels of a place.
pub const BAND: f64 = CANVAS / POSITIONS as f64;
/// The second model reads no more cells.
pub const MAX_CELLS: usize = 64 * 40;
/// A strip without text this wide, in columns, is an empty column.
const EMPTY_WIDTH: f64 = 0.75;
/// A gap for an edge is at least this wide, in lines' heights.
pub const MOVE_WIDTH: f64 = 0.6;
/// And gives a column this much more text than the one that goes.
const MOVE_MARGIN: f64 = 0.5;
/// An edge may go if at most this share of the lines have text beside it.
pub const MOVE_POOR: f64 = 0.5;
const MOVES: usize = 3;
/// How much a line differs from the page, and on what share of the rows.
const DRAWN_STEP: f64 = 16.0;
const DRAWN_SHARE: f64 = 0.5;

/// Whether a cell belongs to one next to it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Join {
    None = 0,
    Left = 1,
    Up = 2,
    Both = 3,
}

/// The picture for the first model.
pub struct Canvas {
    /// The table, which is in the top left corner of the canvas.
    pub image: Rgb,
    pub rows: usize,
    pub columns: usize,
}

impl Canvas {
    pub fn new(image: &Rgb) -> Self {
        let scale = CANVAS / image.w.max(image.h) as f64;
        let size = |v: usize| ((v as f64 * scale) as usize).max(1);
        let (w, h) = (size(image.w), size(image.h));
        // the rounding depends on the order of the colours
        let flip =
            |image: &Rgb| Image::from_vec(image.w, image.h, image.data.iter().map(|[r, g, b]| [*b, *g, *r]).collect());
        let small = flip(&resize_linear(&flip(image), w, h));
        let places = |v: usize| ((v as f64 / BAND) as usize + 1).min(POSITIONS);
        Self { rows: places(h), columns: places(w), image: small }
    }

    /// Blue, green and red of each pixel.
    pub fn pixels(&self) -> Vec<u8> {
        let side = CANVAS as usize;
        let mut out = vec![0; side * side * 3];
        for (y, row) in out.chunks_mut(side * 3).take(self.image.h).enumerate() {
            for (slot, [r, g, b]) in row.as_chunks_mut::<3>().0.iter_mut().zip(self.image.row(y)) {
                *slot = [*b, *g, *r];
            }
        }
        out
    }
}

/// The first place of the greatest value.
pub fn greatest(values: &[f32]) -> usize {
    (0..values.len()).fold(0, |best, i| if values[i] > values[best] { i } else { best })
}

/// The best place of each run of places with a positive score.
pub fn row_cuts(scores: &[f32]) -> Vec<usize> {
    runs(scores.iter().map(|s| *s > 0.0)).into_iter().map(|(a, b)| a + greatest(&scores[a..b])).collect()
}

/// A run of places, both ends included, and the best of them.
struct Run {
    from: usize,
    to: usize,
    best: usize,
}

/// Where columns end: at most as many places as the model counts columns.
pub fn column_cuts(all: &[f32], covered: usize, count: usize, image: &Rgb) -> Vec<usize> {
    let n = covered.min(all.len());
    let scores = &all[..n];
    let is_peak = |i: &usize| scores[*i] >= scores[i - 1] && scores[*i] > scores[i + 1];
    let peaks: Vec<usize> = (1..n.max(2) - 1).filter(is_peak).collect();
    let need = count.max(1).min(peaks.len() + 1) - 1;
    if need == 0 {
        return vec![];
    }
    let falling = |a: usize, b: usize| scores[b].partial_cmp(&scores[a]).unwrap_or(std::cmp::Ordering::Equal);
    let found = runs(scores[1..n - 1].iter().map(|s| *s > 0.0));
    let mut found: Vec<Run> = found
        .into_iter()
        .map(|(a, b)| Run { from: a + 1, to: b, best: a + 1 + greatest(&scores[a + 1..=b]) })
        .collect();
    found.sort_by(|a, b| falling(a.best, b.best));
    let mut order = peaks;
    order.sort_by(|a, b| falling(*a, *b));

    let used = &found[..need.min(found.len())];
    let mut cuts: Vec<usize> = used.iter().map(|r| r.best).collect();
    for q in &order {
        if cuts.len() >= need {
            break;
        }
        if !cuts.contains(q) && !used.iter().any(|r| (r.from..=r.to).contains(q)) {
            cuts.push(*q);
        }
    }
    cuts.sort_unstable();
    let gray = gray(image);
    if need > 1
        && let Some(has_text) = text_columns(&gray)
    {
        cuts = one_cut_per_gap(n, &found, &order, &cuts, need, &has_text);
    }
    TextLines::find(&gray).move_cuts(all, cuts, image)
}

/// The mean of the two middle values.
fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    let n = values.len();
    0.5 * (values[(n - 1) / 2] + values[n / 2])
}

/// Takes the best places that have text between them.
fn one_cut_per_gap(
    n: usize,
    found: &[Run],
    order: &[usize],
    base: &[usize],
    need: usize,
    has_text: &[bool],
) -> Vec<usize> {
    let edges: Vec<usize> = std::iter::once(0).chain(base.iter().copied()).chain([n]).collect();
    let wide = EMPTY_WIDTH * median(edges.windows(2).map(|e| (e[1] - e[0]) as f64).collect());
    let is_same_gap = |a: usize, b: usize| {
        let (x0, x1) = ((a + 1) * 2, (b * 2).min(has_text.len()));
        ((b - a) as f64) < wide && !(x1 > x0 && crate::pixels::count(&has_text[x0..x1]) >= 2)
    };
    let mut cuts: Vec<usize> = Vec::new();
    let mut taken: Vec<&Run> = Vec::new();
    let runs = found.iter().map(|r| (r.best, Some(r)));
    for (q, run) in runs.chain(order.iter().map(|q| (*q, None))) {
        if cuts.len() >= need {
            break;
        }
        if cuts.contains(&q) || run.is_none() && taken.iter().any(|r| (r.from..=r.to).contains(&q)) {
            continue;
        }
        let left = cuts.iter().copied().filter(|c| *c < q).max();
        let right = cuts.iter().copied().filter(|c| *c > q).min();
        if left.is_some_and(|left| is_same_gap(left, q)) || right.is_some_and(|right| is_same_gap(q, right)) {
            continue;
        }
        cuts.push(q);
        taken.extend(run);
    }
    cuts.sort_unstable();
    cuts
}

/// The grey level that separates dark from light best.
fn otsu(values: &[u8]) -> u8 {
    let mut counts = [0.0; 256];
    values.iter().for_each(|v| counts[usize::from(*v)] += 1.0);
    let sums = |f: &dyn Fn(usize) -> f64| {
        let mut sum = 0.0;
        std::array::from_fn::<f64, 256, _>(|i| {
            sum += f(i);
            sum
        })
    };
    let count = sums(&|i| counts[i]);
    let total = sums(&|i| counts[i] * i as f64);
    let mut best = (0, 0.0);
    for i in 0..256 {
        let weight = count[i] * (count[255] - count[i]);
        let off = total[i] * count[255] - total[255] * count[i];
        if weight > 0.0 && off * off / weight > best.1 {
            best = (i, off * off / weight);
        }
    }
    best.0 as u8
}

/// The columns of pixels that have text, without lines across the table.
fn text_columns(gray: &Gray) -> Option<Vec<bool>> {
    let level = otsu(&gray.data);
    let mut ink: Vec<bool> = gray.data.iter().map(|v| *v <= level).collect();
    if crate::pixels::count(&ink) * 2 > ink.len() {
        ink.iter_mut().for_each(|v| *v = !*v);
    }
    let mut out = vec![false; gray.w];
    for row in ink.chunks(gray.w).filter(|row| crate::pixels::count(row) * 2 < gray.w) {
        out.iter_mut().zip(row).for_each(|(any, v)| *any |= v);
    }
    out.contains(&true).then_some(out)
}

/// The lines of text of a table, and where each has text.
struct TextLines {
    /// A row for each line; 1 where it has text or a space.
    filled: Gray,
    /// For each line and place, how much is filled before it.
    before: Vec<Vec<i32>>,
    height: f64,
}

impl TextLines {
    fn find(gray: &Gray) -> Self {
        let (w, h) = (gray.w, gray.h);
        let mut off = Vec::with_capacity(w * h);
        for y in 0..h {
            let mut some: Vec<u8> = gray.row(y).iter().copied().step_by(3).collect();
            let middle = some.len() / 2;
            let back = *some.select_nth_unstable(middle).1;
            off.extend(gray.row(y).iter().map(|v| v.abs_diff(back)));
        }
        let level = otsu(&off).max(24);
        let mut ink = Image::from_vec(w, h, off.iter().map(|v| *v > level).collect());
        if h >= 24 {
            let is_line: Vec<bool> = crate::pixels::column_counts(&ink).into_iter().map(|n| n * 10 >= 7 * h).collect();
            for y in 0..h {
                ink.row_mut(y).iter_mut().zip(&is_line).for_each(|(v, line)| *v &= !line);
            }
        }
        let mut rows = runs((0..h).map(|y| ink.row(y).contains(&true)));
        rows.retain(|(a, b)| b - a >= 2);
        if rows.is_empty() {
            return Self { filled: Image::new(w, 0, 0), before: vec![], height: 8.0 };
        }
        let middle = |rows: &[(usize, usize)]| median(rows.iter().map(|(a, b)| (b - a) as f64).collect());
        let mut usual = middle(&rows);
        if rows.len() == 1 && usual > 24.0 {
            usual = 8.0;
        }
        // lines that touch
        let is_high = |(a, b): (usize, usize)| (b - a) as f64 > 1.8 * usual;
        if rows.iter().any(|row| is_high(*row)) {
            let split = |(a, b): (usize, usize)| {
                let n = if is_high((a, b)) { round((b - a) as f64 / usual.max(4.0)).max(1) as usize } else { 1 };
                let step = (b - a) as f64 / n as f64;
                let edge = move |i: usize| if i == n { b } else { (i as f64 * step + a as f64) as usize };
                (0..n).map(move |i| (edge(i), edge(i + 1))).filter(|(a, b)| b > a)
            };
            rows = rows.into_iter().flat_map(split).collect();
        }
        let height = middle(&rows);
        let used = rows.iter().flat_map(|(a, b)| crate::pixels::columns(&ink, *a..*b)).map(u8::from).collect();
        // fills the spaces between letters and words
        let kernel = (round(height * 0.8) | 1).max(3) as usize;
        let filled = close(&Image::from_vec(w, rows.len(), used), (kernel, 1));
        let sums = |y: usize| {
            let mut sum = 0;
            let add = |v: &u8| {
                sum += i32::from(*v);
                sum
            };
            std::iter::once(0).chain(filled.row(y).iter().map(add)).collect()
        };
        Self { before: (0..filled.h).map(sums).collect(), filled, height }
    }

    /// In how many lines there is whole text in a strip.
    fn support(&self, from: usize, to: usize) -> f64 {
        if to < from + 2 {
            return 0.0;
        }
        let width = self.filled.w;
        let mut out = 0.0;
        for (y, before) in self.before.iter().enumerate() {
            let row = self.filled.row(y);
            let strip = &row[from..to];
            let mut n = before[to] - before[from];
            // text that goes on outside does not count
            if from > 0 && row[from - 1] & row[from.min(width - 1)] != 0 {
                n -= strip.iter().take_while(|v| **v != 0).count() as i32;
            }
            if to < width && row[to - 1] & row[to] != 0 {
                n -= strip.iter().rev().take_while(|v| **v != 0).count() as i32;
            }
            out += (f64::from(n) / (1.5 * self.height)).clamp(0.0, 1.0);
        }
        out
    }

    /// Moves cuts that go through text to gaps that have none.
    fn move_cuts(&self, scores: &[f32], mut cuts: Vec<usize>, image: &Rgb) -> Vec<usize> {
        let (lines, width) = (self.filled.h, self.filled.w);
        cuts.sort_unstable();
        if cuts.is_empty() || lines < 2 {
            return cuts;
        }
        // one line may cross a gap, as a heading does
        let used = |x: usize| (0..lines).filter(|y| self.filled.row(*y)[x] != 0).count();
        let mut gaps = runs((0..width).map(|x| used(x) <= 1));
        gaps.retain(|(a, b)| *a != 0 && *b != width && (b - a) as f64 >= MOVE_WIDTH * self.height);
        let known: RefCell<HashMap<usize, bool>> = RefCell::default();
        let is_fixed = |q: usize| {
            let place = (q as f64 * BAND + BAND / 2.0) as i64;
            *known.borrow_mut().entry(q).or_insert_with(|| is_drawn(image, place))
        };
        for _ in 0..MOVES {
            let edge = |q: &usize| ((*q as f64 * BAND + BAND) as usize).min(width);
            let edges: Vec<usize> = std::iter::once(0).chain(cuts.iter().map(edge)).chain([width]).collect();
            let inner: Vec<f64> = edges[1..edges.len() - 1].iter().map(|e| *e as f64).collect();
            let is_free = |(a, b): &&(usize, usize)| {
                inner.partition_point(|e| *e < *a as f64 - 1.0) == bisect_right(&inner, *b as f64 + 1.0)
            };
            let strips = edges.windows(2).map(|e| self.support(e[0], e[1])).enumerate();
            let mut poor: Vec<(usize, f64)> =
                strips.filter(|(_, s)| *s <= (MOVE_POOR * lines as f64).max(1.0)).collect();
            poor.sort_by(|a, b| a.1.total_cmp(&b.1));
            // the gap that gives both sides the most text
            let mut best: Option<(f64, usize, usize, usize)> = None;
            for (a, b) in gaps.iter().filter(is_free) {
                let at = edges.partition_point(|e| e <= a) - 1;
                let gain = self.support(edges[at], *a).min(self.support(*b, edges[at + 1]));
                if best.is_none_or(|(g, x, y, _)| gain > g || gain == g && b - a > y - x) {
                    best = Some((gain, *a, *b, at));
                }
            }
            let Some((gain, from, to, at)) = best else { break };
            let cut_to_go = |(i, support): (usize, f64)| {
                if gain < support + MOVE_MARGIN || i == at {
                    return None;
                }
                let beside = [i.checked_sub(1), Some(i).filter(|i| *i < cuts.len())].into_iter().flatten();
                let free = beside.filter(|c| !is_fixed(cuts[*c]));
                free.reduce(|a, b| if scores[cuts[b]] < scores[cuts[a]] { b } else { a })
            };
            let Some(gone) = poor.into_iter().find_map(cut_to_go) else { break };
            let last = ((to as f64 / BAND) as usize).min(scores.len() - 1);
            let places = ((from as f64 / BAND).ceil() as usize).max(1)..last;
            let places = places.filter(|q| !cuts.contains(q));
            let Some(new) = places.reduce(|a, b| if scores[b] > scores[a] { b } else { a }) else { break };
            cuts.remove(gone);
            cuts.push(new);
            cuts.sort_unstable();
        }
        cuts
    }
}

/// Whether there is a line or an edge between colours near a column.
pub fn is_drawn(image: &Rgb, x: i64) -> bool {
    let (from, to) = ((x - 3).max(6), (x + 3).min(image.w as i64 - 7));
    if to < from {
        return false;
    }
    let first = from as usize - 6;
    let n = (to - from) as usize + 13;
    let checked = 6..n - 6;
    let mut lines = vec![0usize; n];
    let mut steps = vec![0usize; n];
    for y in 0..image.h {
        let row = &image.row(y)[first..first + n];
        let gray: Vec<f64> = row.iter().map(|p| p.iter().map(|v| f64::from(*v)).sum::<f64>() / 3.0).collect();
        // a line can be up to about four pixels wide
        let is_line = |x: usize| {
            [2, 4].into_iter().filter(|s| x >= *s && x + s < n).any(|s| {
                let (left, middle, right) = (gray[x - s], gray[x], gray[x + s]);
                left.min(right) - middle > DRAWN_STEP || middle - left.max(right) > DRAWN_STEP
            })
        };
        let hits: Vec<bool> = (0..n).map(is_line).collect();
        for x in checked.clone() {
            lines[x] += usize::from(hits[x - 1..=x + 1].contains(&true));
            let sum = |x: usize, c: usize| row[x..x + 4].iter().map(|p| f64::from(p[c])).sum::<f64>() / 4.0;
            let is_step = (0..3).any(|c| (sum(x - 5, c) - sum(x + 2, c)).abs() > DRAWN_STEP);
            steps[x] += usize::from(is_step);
        }
    }
    checked.into_iter().any(|x| lines[x].max(steps[x]) as f64 / image.h as f64 >= DRAWN_SHARE)
}

/// The merged cells and which rows and columns are left, from the scores of
/// the second model for each cell and each row.
pub fn joins((w, h): (usize, usize), scores: &[f32], rows: &[f32]) -> (Image<Join>, Vec<usize>, Vec<usize>) {
    const SURE_CELL: f32 = 0.6;
    const SURE_COLUMN: f64 = 0.9;
    const SURE_ROW: f32 = 0.5;
    let (scores, _) = scores.as_chunks::<4>();
    let mut left = Vec::with_capacity(scores.len());
    let mut grid = Image::new(w, h, Join::None);
    for (slot, scores) in grid.data.iter_mut().zip(scores) {
        let most = scores.iter().copied().fold(f32::NEG_INFINITY, f32::max);
        let parts = scores.map(|s| pyext::exp_f32(s - most));
        let sum: f32 = parts.iter().sum();
        let joins_left = parts[1] / sum + parts[3] / sum;
        left.push(joins_left);
        let mut scores = *scores;
        if joins_left < SURE_CELL {
            scores[1] = -1e9;
            scores[3] = -1e9;
        }
        *slot = [Join::None, Join::Left, Join::Up, Join::Both][greatest(&scores)];
    }
    for (y, score) in rows.iter().enumerate().skip(1) {
        if 1.0 / (1.0 + pyext::exp_f32(-score)) >= SURE_ROW {
            for cell in grid.row_mut(y) {
                *cell = if matches!(cell, Join::Left | Join::Both) { Join::Both } else { Join::Up };
            }
        }
    }
    legalize(&mut grid);
    // a column that goes to the left as a whole has to be surer
    for x in 1..w {
        let is_left = (0..h).all(|y| matches!(grid.row(y)[x], Join::Left | Join::Both));
        let least = (0..h).map(|y| left[y * w + x]).fold(f32::INFINITY, f32::min);
        if is_left && f64::from(least) < SURE_COLUMN {
            for y in 0..h {
                let cell = &mut grid.row_mut(y)[x];
                *cell = if *cell == Join::Left { Join::None } else { Join::Up };
            }
        }
    }
    legalize(&mut grid);
    collapse(grid)
}

/// Removes joins that have nothing to join with.
fn legalize(grid: &mut Image<Join>) {
    for y in 0..grid.h {
        for x in 0..grid.w {
            let mut cell = grid.row(y)[x];
            if cell == Join::None {
                continue;
            }
            if y == 0 {
                cell = match cell {
                    Join::Up => Join::None,
                    Join::Both => Join::Left,
                    other => other,
                };
            }
            if x == 0 {
                cell = match cell {
                    Join::Left => Join::None,
                    Join::Both => Join::Up,
                    other => other,
                };
            }
            let above = if y > 0 { grid.row(y - 1)[x] } else { Join::None };
            let before = if x > 0 { grid.row(y)[x - 1] } else { Join::None };
            grid.row_mut(y)[x] = match cell {
                Join::Both => match (above != Join::None, before != Join::None) {
                    (true, true) => Join::Both,
                    (true, false) => Join::Up,
                    (false, true) => Join::Left,
                    (false, false) => Join::None,
                },
                Join::Up if above == Join::Left => Join::None,
                Join::Left if before == Join::Up => Join::None,
                other => other,
            };
        }
    }
}

/// Removes rows and columns where no cell starts.
fn collapse(mut grid: Image<Join>) -> (Image<Join>, Vec<usize>, Vec<usize>) {
    let mut rows: Vec<usize> = (0..grid.h).collect();
    let mut columns: Vec<usize> = (0..grid.w).collect();
    let mut is_changed = true;
    while is_changed && grid.h > 1 && grid.w > 1 {
        is_changed = false;
        let goes_up = |c: &Join| matches!(c, Join::Up | Join::Both);
        let kept: Vec<usize> = (0..grid.h).filter(|y| !grid.row(*y).iter().all(goes_up)).collect();
        if !kept.is_empty() && kept.len() < grid.h {
            let data = kept.iter().flat_map(|y| grid.row(*y)).copied().collect();
            grid = Image::from_vec(grid.w, kept.len(), data);
            rows = kept.into_iter().map(|y| rows[y]).collect();
            is_changed = true;
        }
        let goes_left = |x: usize| (0..grid.h).all(|y| matches!(grid.row(y)[x], Join::Left | Join::Both));
        let kept: Vec<usize> = (0..grid.w).filter(|x| !goes_left(*x)).collect();
        if !kept.is_empty() && kept.len() < grid.w {
            let data = (0..grid.h).flat_map(|y| kept.iter().map(move |x| (y, *x)));
            let data = data.map(|(y, x)| grid.row(y)[x]).collect();
            grid = Image::from_vec(kept.len(), grid.h, data);
            columns = kept.into_iter().map(|x| columns[x]).collect();
            is_changed = true;
        }
        if is_changed {
            legalize(&mut grid);
        }
    }
    (grid, rows, columns)
}

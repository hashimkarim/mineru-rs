//! Chooses between the two ways to read a table: the port of
//! `model/table/selection.py`. The first choice only looks at the lines on
//! the image and at the words; if its cells do not fit the words, the other
//! model is asked as well.

use std::ops::Range;
use std::path::Path;
use std::sync::Arc;

use imgops::{Image, Rgb};
use vision::sample::shrink;
use vision::shapes::mask;
use vision::{Result, text};

use crate::pixels::{Gray, Mask, count, erode, gray, round, transposed};
use crate::{BBox, Quad, Word, bounds, lynx, wired};

/// Lines through cells over this share of the table are suspicious.
const THROUGH: f64 = 0.35;
/// A line is long if it covers this share of the table.
const LONG: f64 = 0.45;
const CONTRAST: u8 = 15;
/// The cells of the wired model must cover this share of the table,
const LEAST_COVERAGE: f64 = 0.75;
/// and at most this share of words may not fit.
const MOST_CONFLICT: f64 = 0.10;

/// The models that find cells.
pub struct Models {
    wired: wired::Model,
    lynx: lynx::Model,
}

impl Models {
    /// Reads the models from the folder `Table`.
    pub fn open(folder: &Path) -> Result<Self> {
        Ok(Self {
            wired: wired::Model::open(&folder.join("unet.onnx"))?,
            lynx: lynx::Model::open(&folder.join("LynxTSR"))?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Route {
    Wired,
    Lynx,
}

/// How well cells fit the words.
#[derive(Clone, Copy, Debug)]
struct Evidence {
    cells: usize,
    /// The share of words that are cut.
    cut: f64,
    /// The mean share of a word that is outside of its cell.
    loss: f64,
    /// The share of cells without words.
    empty: f64,
    /// How long lines go through cells.
    through: f64,
}

impl Evidence {
    fn new(cells: &[BBox], words: &[BBox], scale: f64, through: f64) -> Self {
        if cells.is_empty() || words.is_empty() {
            let bad = if cells.is_empty() { 1.0 } else { 0.0 };
            return Self { cells: cells.len(), cut: bad, loss: bad, empty: 1.0, through };
        }
        let small = |boxes: &[BBox]| -> Vec<BBox> { boxes.iter().map(|b| b.map(|v| v * scale)).collect() };
        let (places, words) = (small(cells), small(words));
        let mut is_used = vec![false; places.len()];
        let kept: Vec<f64> = words
            .iter()
            .map(|word| {
                let Some(i) = holder(&places, word, 2.0 * scale) else { return 0.0 };
                is_used[i] = true;
                [0, 1].map(|k| shared(&places[i], word, k) / (word[k + 2] - word[k]).max(1.0)).iter().product()
            })
            .collect();
        let share = |n: usize, all: usize| n as f64 / all as f64;
        Self {
            cells: places.len(),
            cut: share(kept.iter().filter(|v| **v < 0.72).count(), kept.len()),
            loss: pyext::mean(&kept.iter().map(|v| 1.0 - v).collect::<Vec<_>>()),
            empty: share(is_used.iter().filter(|v| !**v).count(), places.len()),
            through,
        }
    }

    /// The number of cells with words.
    fn used(&self) -> i64 {
        round(self.cells as f64 * (1.0 - self.empty))
    }

    /// Whether there are about as many cells as words, but some are empty.
    fn has_blanks(&self, words: usize) -> bool {
        let (cells, words) = (self.cells as f64, words as f64);
        (0.08..=0.30).contains(&self.empty) && 0.85 * words <= cells && cells <= 1.25 * words
    }
}

/// The first cell around the middle of a word.
fn holder(cells: &[BBox], word: &BBox, margin: f64) -> Option<usize> {
    let middle = [0, 1].map(|k| (word[k] + word[k + 2]) * 0.5);
    cells.iter().position(|c| (0..2).all(|k| middle[k] >= c[k] - margin && middle[k] <= c[k + 2] + margin))
}

/// How much two boxes share on an axis.
fn shared(a: &BBox, b: &BBox, axis: usize) -> f64 {
    (a[axis + 2].min(b[axis + 2]) - a[axis].max(b[axis])).max(0.0)
}

fn row_share(row: &[bool]) -> f64 {
    count(row) as f64 / row.len() as f64
}

/// How far around a row its background is looked for.
fn reach(image_w: usize, image_h: usize) -> usize {
    round(image_w.min(image_h) as f64 / 130.0).clamp(2, 5) as usize
}

/// How wide the border of a table is.
fn border(size: usize) -> usize {
    round(size as f64 * 0.04).max(3) as usize
}

/// The pixels of horizontal lines.
fn lines(image: &Gray) -> Mask {
    let (w, h) = (image.w, image.h);
    let k = reach(w, h);
    let mut dark = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let above = if y >= k { image.data[(y - k) * w + x] } else { 255 };
            let below = if y + k < h { image.data[(y + k) * w + x] } else { 255 };
            dark.push(above.min(below).saturating_sub(image.data[y * w + x]));
        }
    }
    let long = erode(&Image::from_vec(w, h, dark), (round(w as f64 * 0.04).max(5) as usize, 1));
    Image::from_vec(w, h, long.data.iter().map(|v| *v >= CONTRAST).collect())
}

/// The rows without the frame of the table.
fn inner(image: &Gray, lines: &Mask) -> Range<usize> {
    let h = image.h;
    let inset = |row: &dyn Fn(usize) -> usize| {
        let has_ink = |i: &usize| image.row(row(*i)).iter().any(|v| *v <= 255 - CONTRAST);
        let Some(first) = (0..border(h).min(h)).find(has_ink) else { return 0 };
        (first..h).find(|i| row_share(lines.row(row(*i))) < LONG).unwrap_or(h)
    };
    inset(&|i| i)..h - inset(&|i| h - 1 - i)
}

/// Lines in one direction, which is always that of the rows here.
struct Direction {
    lines: Mask,
    inner: Range<usize>,
}

impl Direction {
    fn new(image: &Gray) -> Self {
        let lines = lines(image);
        Self { inner: inner(image, &lines), lines }
    }

    /// The strongest lines within the table and at its border, and the
    /// number of long ones.
    fn strongest(&self) -> (f64, f64, usize) {
        let (w, h) = (self.lines.w, self.lines.h);
        if w.min(h) < 12 {
            return (0.0, 0.0, 0);
        }
        let shares: Vec<f64> = (0..h).map(|y| row_share(self.lines.row(y))).collect();
        let border = border(h);
        let most = |shares: &[f64]| shares.iter().copied().fold(0.0, f64::max);
        let long: Vec<usize> = (0..h).filter(|y| shares[*y] >= LONG).collect();
        let gaps = long.windows(2).filter(|pair| pair[1] - pair[0] > reach(w, h)).count();
        let sides = most(&shares[..border]).max(most(&shares[h - border..]));
        (most(&shares[border..h - border]), sides, usize::from(!long.is_empty()) + gaps)
    }
}

/// The lines on the image.
struct LineMap {
    across: Direction,
    /// On the image with rows and columns swapped.
    down: Direction,
    scale: f64,
    /// Lines so near to the edge of a cell are not in it.
    margin: i64,
}

impl LineMap {
    fn new(image: &Gray, words: &[BBox]) -> Self {
        let scale = f64::min(1.0, 1024.0 / image.w.max(image.h) as f64);
        let small = if scale < 1.0 { shrink(image, scale) } else { image.clone() };
        let heights: Vec<f64> = words.iter().map(|b| b[3] * scale - b[1] * scale).collect();
        let height = if heights.is_empty() { 12.0 } else { pyext::median(&heights) };
        Self {
            across: Direction::new(&small),
            down: Direction::new(&transposed(&small)),
            scale,
            margin: round(0.3 * height).max(2),
        }
    }

    /// The longest part of a line that is within cells. Pictures are left out.
    fn conflict(&self, cells: &[BBox], pictures: &[BBox]) -> f64 {
        let (w, h) = (self.across.lines.w, self.across.lines.h);
        let mut inside = Image::new(w, h, false);
        let gap = self.margin;
        for (bbox, value) in cells.iter().map(|b| (b, true)).chain(pictures.iter().map(|b| (b, false))) {
            let [x0, y0, x1, y1] = bbox.map(|v| round(v * self.scale));
            if x1 - x0 <= 2 * gap || y1 - y0 <= 2 * gap {
                continue;
            }
            let clip = |v: i64, most: usize| v.clamp(0, most as i64) as usize;
            let (left, right) = (clip(x0 + gap, w), clip(x1 - gap, w));
            if left < right {
                (clip(y0 + gap, h)..clip(y1 - gap, h)).for_each(|y| inside.row_mut(y)[left..right].fill(value));
            }
        }
        let and = |lines: &Mask, mask: &Mask| -> Mask {
            Image::from_vec(lines.w, lines.h, lines.data.iter().zip(&mask.data).map(|(a, b)| *a && *b).collect())
        };
        let most = |direction: &Direction, inside: &Mask| {
            let through = and(&direction.lines, inside);
            direction.inner.clone().map(|y| row_share(through.row(y))).fold(0.0, f64::max)
        };
        most(&self.across, &inside).max(most(&self.down, &transposed(&inside)))
    }

    /// Puts long lines back that a mask has covered.
    fn restore(&self, image: &Rgb, gray: &Gray, masked: &mut Rgb) {
        let is_long = |lines: &Mask| -> Vec<bool> { (0..lines.h).map(|y| row_share(lines.row(y)) >= LONG).collect() };
        let (rows, columns) = if self.scale == 1.0 {
            (is_long(&self.across.lines), is_long(&self.down.lines))
        } else {
            (is_long(&lines(gray)), is_long(&lines(&transposed(gray))))
        };
        for (y, is_long) in rows.into_iter().enumerate() {
            for (x, (new, old)) in masked.row_mut(y).iter_mut().zip(image.row(y)).enumerate() {
                if is_long || columns[x] {
                    *new = *old;
                }
            }
        }
    }

    fn first_choice(&self, words: usize) -> (Route, f64) {
        let (vertical, side, columns) = self.down.strongest();
        let (horizontal, _, rows) = self.across.strongest();
        let cells = columns.max(2).saturating_sub(1) * rows.max(2).saturating_sub(1);
        let has_grid = vertical >= 0.45 && horizontal >= 0.30;
        let is_wired = has_grid && (side >= 0.45 || words <= 2 * cells);
        (if is_wired { Route::Wired } else { Route::Lynx }, vertical)
    }
}

/// The share of the image that cells cover, and that of words that no cell
/// holds.
fn quality(cells: &[BBox], words: &[BBox], w: usize, h: usize) -> (f64, f64) {
    let areas: Vec<f64> = cells.iter().map(|b| (b[2] - b[0]) * (b[3] - b[1])).collect();
    let coverage = pyext::pairwise_sum(&areas) / (h * w) as f64;
    if words.is_empty() {
        return (coverage, 0.0);
    }
    let fits = |word: &&BBox| {
        let is_in = |c: &BBox| (0..2).all(|k| shared(c, word, k) >= 0.65 * (word[k + 2] - word[k]).max(1.0));
        holder(cells, word, 2.0).is_some_and(|i| is_in(&cells[i]))
    };
    let lost = words.iter().filter(|word| !fits(word)).count();
    (coverage, lost as f64 / words.len() as f64)
}

fn is_usable(cells: &[BBox], words: &[BBox], image: &Rgb) -> bool {
    let (coverage, conflict) = quality(cells, words, image.w, image.h);
    coverage >= LEAST_COVERAGE && conflict <= MOST_CONFLICT
}

fn should_compare(first: Route, found: &Evidence, vertical: f64, words: usize) -> bool {
    match first {
        Route::Lynx => vertical >= 0.25 && (found.through >= THROUGH || found.cut >= 0.25),
        Route::Wired => found.cut >= 0.05 || found.has_blanks(words),
    }
}

fn choose(first: Route, wired: &Evidence, lynx: &Evidence, words: usize) -> Route {
    if wired.cells == 0 || lynx.cells == 0 {
        return first;
    }
    if 2 * wired.used() < lynx.used() {
        return Route::Lynx;
    }
    if first == Route::Lynx {
        let (few, many) = (wired.cells.min(lynx.cells) as f64, wired.cells.max(lynx.cells) as f64);
        let mends_lines = lynx.through - wired.through >= 0.15 && few >= 0.6 * many && wired.through < THROUGH;
        let mends_text = lynx.cut - wired.cut >= 0.20;
        let is_better = wired.loss <= lynx.loss + 0.05 && (mends_lines || mends_text);
        return if is_better { Route::Wired } else { first };
    }
    let mends_text = wired.cut >= 0.05 && wired.loss - lynx.loss > 0.03 && wired.cut > lynx.cut && lynx.through < 0.50;
    let mends_blanks = wired.has_blanks(words)
        && wired.empty - lynx.empty > 0.05
        && lynx.loss < wired.loss + 0.01
        && lynx.through < 0.15;
    if mends_text || mends_blanks { Route::Lynx } else { first }
}

/// Whether the wired model stays the choice against the other one.
fn review(wired: &Evidence, lynx: &Evidence, words: usize, conflict: f64, is_standard: bool) -> Route {
    if conflict > MOST_CONFLICT {
        if wired.cut >= lynx.cut || wired.loss >= lynx.loss {
            return Route::Lynx;
        }
    } else if !is_standard {
        let is_mended =
            lynx.used() > wired.used() && lynx.cut <= wired.cut && wired.loss - lynx.loss > 0.03 && lynx.through < 0.50;
        return if is_mended { Route::Lynx } else { Route::Wired };
    }
    choose(Route::Wired, wired, lynx, words)
}

/// How many pictures are over several cells, with an empty one in them.
fn split_pictures(cells: &[BBox], pictures: &[BBox], words: &[BBox]) -> usize {
    let middle = |b: &BBox| [(b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0];
    let is_in = |[x, y]: [f64; 2], b: &BBox, m: f64| x >= b[0] - m && y >= b[1] - m && x <= b[2] + m && y <= b[3] + m;
    let is_split = |picture: &&BBox| {
        let area = (picture[2] - picture[0]) * (picture[3] - picture[1]);
        let is_part = |c: &&BBox| shared(c, picture, 0) * shared(c, picture, 1) > 0.1 * area;
        let parts: Vec<&BBox> = cells.iter().filter(is_part).collect();
        let is_blank = |c: &&&BBox| is_in(middle(c), picture, 0.0) && !words.iter().any(|w| is_in(middle(w), c, 2.0));
        parts.len() >= 2 && parts.iter().any(|c| is_blank(&c))
    };
    pictures.iter().filter(is_split).count()
}

/// What each model alone makes of a table, for comparisons.
pub fn read_alone(models: &Models, reader: &text::Model, image: &Rgb, words: &[Word]) -> Result<[Option<String>; 2]> {
    let gray = gray(image);
    let wired = models.wired.detect(image)?;
    let wired = wired.map(|found| models.wired.render(reader, image, &gray, &found, words)).transpose()?;
    let shared: Vec<Arc<Word>> = words.iter().cloned().map(Arc::new).collect();
    let lynx = models.lynx.render(reader, image, &gray, &models.lynx.detect(image, &shared)?)?;
    Ok([wired, Some(lynx)])
}

/// Everything about one table.
struct Table<'a> {
    models: &'a Models,
    image: &'a Rgb,
    gray: Gray,
    lines: LineMap,
    words: Vec<BBox>,
    pictures: Vec<BBox>,
}

fn boxes(quads: Vec<Quad>) -> Vec<BBox> {
    quads.iter().map(bounds).collect()
}

impl Table<'_> {
    fn evidence(&self, cells: &[BBox], through: f64) -> Evidence {
        Evidence::new(cells, &self.words, self.lines.scale, through)
    }

    fn full_evidence(&self, cells: &[BBox]) -> Evidence {
        self.evidence(cells, self.lines.conflict(cells, &[]))
    }

    /// Looks for the cells again with pictures painted over, if lines in the
    /// pictures seem to have misled the model.
    fn without_pictures(&self, found: wired::Structure) -> Result<wired::Structure> {
        let cells = boxes(found.quads());
        let is_missed = self.lines.conflict(&cells, &self.pictures) >= THROUGH;
        let before = self.evidence(&cells, 0.0);
        let count = |cells: &[BBox]| split_pictures(cells, &self.pictures, &self.words);
        let split = if before.empty != 0.0 { count(&cells) } else { 0 };
        if !is_missed && split == 0 {
            return Ok(found);
        }
        let mut masked = self.image.clone();
        mask(&mut masked, &self.pictures);
        self.lines.restore(self.image, &self.gray, &mut masked);
        let Some(new) = self.models.wired.detect(&masked)? else { return Ok(found) };
        let new_cells = boxes(new.quads());
        if !is_usable(&new_cells, &self.words, self.image) {
            return Ok(found);
        }
        let after = self.full_evidence(&new_cells);
        if after.cut > before.cut || after.through >= THROUGH {
            return Ok(found);
        }
        let finds_more = is_missed && after.used() > before.used();
        let joins = || {
            split > 0
                && after.used() == before.used()
                && after.cells < before.cells
                && after.through <= self.lines.conflict(&cells, &[])
                && count(&new_cells) < split
        };
        Ok(if finds_more || joins() { new } else { found })
    }
}

/// Reads the table on an image, as HTML. `words` are what was found on it.
pub fn read(models: &Models, reader: &text::Model, image: &Rgb, words: &[Word]) -> Result<String> {
    let gray = gray(image);
    let places: Vec<BBox> = words.iter().map(Word::bbox).collect();
    let pictures = words.iter().filter_map(Word::picture).collect();
    let table = Table { models, image, lines: LineMap::new(&gray, &places), gray, words: places, pictures };
    let shared: Vec<Arc<Word>> = words.iter().cloned().map(Arc::new).collect();
    let count = words.len();
    let (first, vertical) = table.lines.first_choice(count);
    let (mut wired, mut lynx, mut pick) = (None, None, first);
    if first == Route::Wired {
        wired = models.wired.detect(image)?;
        pick = Route::Lynx;
        if let Some(found) = &wired {
            let cells = boxes(found.quads());
            let (coverage, conflict) = quality(&cells, &table.words, image.w, image.h);
            if coverage >= LEAST_COVERAGE {
                let found = table.evidence(&cells, 0.0);
                let is_standard = should_compare(first, &found, vertical, count);
                let may_miss = count > found.cells && found.loss >= 0.10;
                pick = Route::Wired;
                if conflict > MOST_CONFLICT || is_standard || may_miss {
                    let other = lynx.insert(models.lynx.detect(image, &shared)?);
                    let other = table.full_evidence(&boxes(other.quads()));
                    pick = review(&found, &other, count, conflict, is_standard);
                }
            }
        }
    } else {
        let found = lynx.insert(models.lynx.detect(image, &shared)?);
        if vertical >= 0.25 {
            let found = table.full_evidence(&boxes(found.quads()));
            if should_compare(first, &found, vertical, count) {
                wired = models.wired.detect(image)?;
                let cells = wired.as_ref().map(|w| boxes(w.quads()));
                if let Some(cells) = cells.filter(|cells| is_usable(cells, &table.words, image)) {
                    pick = choose(first, &table.full_evidence(&cells), &found, count);
                }
            }
        }
    }
    if let (Route::Wired, Some(mut found)) = (pick, wired) {
        if !table.pictures.is_empty() {
            found = table.without_pictures(found)?;
        }
        return models.wired.render(reader, image, &table.gray, &found, words);
    }
    let lynx = match lynx {
        Some(found) => found,
        None => models.lynx.detect(image, &shared)?,
    };
    models.lynx.render(reader, image, &table.gray, &lynx)
}

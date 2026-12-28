//! Reads lines of text with PP-OCRv6: the port of `TextRecognizerONNX` in
//! `model/ocr/pp_ocr_v6_onnx.py`.

pub mod calibration;

use std::path::Path;
use std::sync::LazyLock;

use imgops::{Image, Rgb};

use crate::sample::resize_linear;
use crate::session::{Reduced, Session, spread};
use crate::{Input, Result, Tensor};

const HEIGHT: usize = 48;
/// Shorter lines are filled up to this.
const USUAL_WIDTH: usize = 320;
const MIN_WIDTH: usize = 16;
const MAX_WIDTH: usize = 2560;
const BATCH: usize = 6;

/// What a class of the model stands for: nothing, a character, or a space.
static CHARACTERS: LazyLock<Vec<&str>> = LazyLock::new(|| {
    let listed = include_str!("../data/ppocrv6_dict.txt").lines();
    std::iter::once("").chain(listed).chain([" "]).collect()
});

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Reading {
    pub text: String,
    /// The mean over the characters; 1 if there are none.
    pub score: f64,
}

pub struct Model {
    session: Session,
}

/// The width of a batch whose widest line has this ratio of width to height.
fn batch_width(ratio: f64) -> usize {
    let ratio = ratio.max(USUAL_WIDTH as f64 / HEIGHT as f64);
    ((HEIGHT as f64 * ratio) as usize).clamp(MIN_WIDTH, MAX_WIDTH)
}

/// The images of each batch, narrow ones first. `split_wide` keeps lines
/// apart that would be filled up to more than three times their width.
fn batches(ratios: &[f64], split_wide: bool) -> Vec<Vec<usize>> {
    let order = pyext::argsort(ratios);
    let mut out = Vec::new();
    for rows in order.chunks(BATCH) {
        let width = batch_width(ratios[rows[rows.len() - 1]]);
        let is_narrow = |row: &&usize| split_wide && rows.len() > 1 && 3 * batch_width(ratios[**row]) < width;
        let (narrow, rest) = rows.split_at(rows.iter().take_while(is_narrow).count());
        out.extend([narrow, rest].into_iter().filter(|part| !part.is_empty()).map(<[usize]>::to_vec));
    }
    out
}

fn decode(ids: &[i64], scores: &[f32]) -> Reading {
    let mut reading = Reading::default();
    let mut kept = Vec::new();
    let mut last = None;
    for (id, score) in ids.iter().zip(scores) {
        if last != Some(id) && *id != 0 {
            reading.text.push_str(CHARACTERS[*id as usize]);
            kept.push(*score);
        }
        last = Some(id);
    }
    reading.score = if kept.is_empty() { 1.0 } else { f64::from(pyext::mean_f32(&kept)) };
    reading
}

fn open(path: &Path) -> Result<Session> {
    Session::reduced(path, Reduced { output: "fetch_name_0", axis: 2 })
}

impl Model {
    pub fn open(path: &Path) -> Result<Self> {
        Ok(Self { session: open(path)?.on_any_card() })
    }

    /// The text of each image, which must not be empty.
    pub fn read(&self, lines: &[Rgb], split_wide: bool) -> Result<Vec<Reading>> {
        let ratios: Vec<f64> = lines.iter().map(|line| line.w as f64 / line.h as f64).collect();
        let batches = batches(&ratios, split_wide);
        let done = spread(batches.len(), |at| {
            let rows = &batches[at];
            let images: Vec<&Rgb> = rows.iter().map(|row| &lines[*row]).collect();
            self.read_batch(&images, batch_width(ratios[rows[rows.len() - 1]]))
        })?;
        let mut out = vec![Reading::default(); lines.len()];
        for (row, reading) in batches.iter().flatten().zip(done.into_iter().flatten()) {
            out[*row] = reading;
        }
        Ok(out)
    }

    fn read_batch(&self, lines: &[&Rgb], width: usize) -> Result<Vec<Reading>> {
        let (ids, scores) = classify(&self.session, &input(lines, width))?;
        Ok((0..lines.len()).map(|i| decode(ids.at(i), scores.at(i))).collect())
    }
}

/// What the model sees of some lines.
fn input(lines: &[&Rgb], width: usize) -> Tensor<f32> {
    let mut input = Tensor::zeros(&[lines.len(), 3, HEIGHT, width]);
    for (line, slot) in lines.iter().zip(input.data.chunks_exact_mut(3 * HEIGHT * width)) {
        // The model takes blue first, and rounding depends on the order.
        let line = Image::from_vec(line.w, line.h, line.data.iter().map(|[r, g, b]| [*b, *g, *r]).collect());
        let own = (HEIGHT as f64 * line.w as f64 / line.h as f64).ceil() as usize;
        let strip = resize_linear(&line, own.max(MIN_WIDTH).min(width), HEIGHT);
        for (channel, plane) in slot.chunks_exact_mut(HEIGHT * width).enumerate() {
            for (y, row) in plane.chunks_exact_mut(width).enumerate() {
                for (value, pixel) in row.iter_mut().zip(strip.row(y)) {
                    *value = (f32::from(pixel[channel]) - 127.5) / 127.5;
                }
            }
        }
    }
    input
}

/// The most likely class at each place of the lines, and how likely it is.
fn classify(session: &Session, input: &Tensor<f32>) -> Result<(Tensor<i64>, Tensor<f32>)> {
    let mut out = session.run(&[("x", Input::F32(input))])?;
    let (ids, scores) = (out.i64(0), out.f32(1));
    let is_known = |id: &i64| (0..CHARACTERS.len() as i64).contains(id);
    if ids.shape != scores.shape || ids.shape[0] != input.shape[0] || !ids.data.iter().all(is_known) {
        return Err("the text model gives characters that are not in its list".into());
    }
    Ok((ids, scores))
}

/// How much the brightness of an image varies, against its mean.
pub fn contrast(image: &Rgb) -> f64 {
    let gray: Vec<f64> = imgops::rgb_to_gray(image.data.as_flattened()).into_iter().map(f64::from).collect();
    pyext::round_n(pyext::std_dev(&gray) / (pyext::mean(&gray) + 1e-6), 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_list_has_every_class() {
        assert_eq!(CHARACTERS.len(), 18710);
    }

    #[test]
    fn repeats_and_blanks_are_left_out() {
        let reading = decode(&[0, 5, 5, 0, 5, 7], &[0.9, 0.5, 0.1, 0.9, 1.0, 0.75]);
        assert_eq!(reading.text, [CHARACTERS[5], CHARACTERS[5], CHARACTERS[7]].concat());
        assert_eq!(reading.score, 0.75);
        assert_eq!(decode(&[0, 0], &[0.1, 0.2]), Reading { text: String::new(), score: 1.0 });
    }

    #[test]
    fn narrow_lines_can_be_kept_apart() {
        let ratios = [40.0, 2.0, 30.0, 3.0];
        assert_eq!(batches(&ratios, false), [vec![1, 3, 2, 0]]);
        assert_eq!(batches(&ratios, true), [vec![1, 3], vec![2, 0]]);
    }
}

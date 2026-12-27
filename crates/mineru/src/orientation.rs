//! How tables are turned on the page, by how well their text can be read: the
//! port of `model/table/cls/mineru_table_ori_cls.py`.

use imgops::Rgb;
use vision::shapes::Quad;
use vision::{detect, spread, text};

use crate::ocr::{Pixels, extent, whole};

/// Only tables this many times as high as wide may be turned.
const MIN_RATIO: f64 = 1.2;
/// A box this narrow, for its height, holds turned text …
const MAX_UPRIGHT: f64 = 0.8;
/// … of which there must be so much.
const MIN_SHARE: f64 = 0.28;
const MIN_COUNT: usize = 3;
/// So many lines are read for each angle.
const SAMPLES: usize = 18;
/// Fewer say nothing.
const MIN_READ: usize = 5;
/// A table that reads this well as it stands is not turned.
const GOOD: f64 = 0.9;
/// Another angle must be better by this.
const MIN_GAIN: f64 = 0.08;

/// How a table stands on the page and, if they were looked for, its lines
/// after it is turned upright.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Stand {
    pub angle: i32,
    pub quads: Option<Vec<Quad>>,
}

fn is_candidate(quads: &[Quad]) -> bool {
    let is_turned = |q: &&Quad| {
        let [w, h] = extent(q).map(f64::from);
        h > 0.0 && w / h < MAX_UPRIGHT
    };
    let count = quads.iter().filter(is_turned).count();
    count as f64 >= quads.len() as f64 * MIN_SHARE && count >= MIN_COUNT
}

/// Up to [`SAMPLES`] of the lines, evenly spread.
fn samples(quads: &[Quad]) -> Vec<Quad> {
    if quads.len() <= SAMPLES {
        return quads.to_vec();
    }
    let step = (quads.len() - 1) as f64 / (SAMPLES - 1) as f64;
    let mut places: Vec<usize> = (0..SAMPLES).map(|i| pyext::round0(i as f64 * step) as usize).collect();
    places.dedup();
    places.into_iter().map(|i| quads[i]).collect()
}

fn crop(image: &Rgb, quad: &Quad) -> Option<Rgb> {
    let least = |axis: usize| f64::from(quad.iter().map(|p| p[axis]).fold(f32::INFINITY, f32::min));
    let most = |axis: usize| f64::from(quad.iter().map(|p| p[axis]).fold(f32::NEG_INFINITY, f32::max));
    let bbox: Pixels = whole(&[least(0), least(1), most(0), most(1)], Some((image.w, image.h)))?;
    Some(crate::ocr::crop(image, bbox))
}

/// How well lines were read: the mean certainty, how many have text, and how
/// many characters.
fn score(readings: &[text::Reading]) -> (f64, usize, usize) {
    let read = readings.iter().filter(|r| !pyext::strip(&r.text).is_empty());
    let (scores, lengths): (Vec<f64>, Vec<usize>) = read.map(|r| (r.score, pyext::len(&r.text))).unzip();
    let mean = if scores.len() < MIN_READ { 0.0 } else { pyext::pairwise_sum(&scores) / scores.len() as f64 };
    (mean, scores.len(), lengths.iter().sum())
}

/// The best of the angles 0, 90 and 270.
fn choose(scores: [(f64, usize, usize); 3]) -> usize {
    if scores[0].0 >= GOOD {
        return 0;
    }
    let best = (1..3).fold(0, |best, i| if scores[i] > scores[best] { i } else { best });
    if scores[best].0 - scores[0].0 < MIN_GAIN { 0 } else { best }
}

/// How each of the tables stands. All are given at once, as the batches of the
/// text model depend on all of them.
pub fn stands(detector: &detect::Model, model: &text::Model, tables: &[Rgb]) -> vision::Result<Vec<Stand>> {
    struct Trial {
        quads: [Vec<Quad>; 3],
        crops: [Vec<Rgb>; 3],
    }
    let looked = spread(tables.len(), |at| {
        let table = &tables[at];
        if table.h as f64 / table.w as f64 <= MIN_RATIO {
            return Ok((None, None));
        }
        let quads = detector.lines(table, false)?.quads;
        if !is_candidate(&quads) {
            return Ok((Some(quads), None));
        }
        let turned = [None, Some(table.rot90(1)), Some(table.rot90(-1))];
        let find =
            |image: &Option<Rgb>| image.as_ref().map_or(Ok(quads.clone()), |i| Ok(detector.lines(i, false)?.quads));
        let quads: Vec<Vec<Quad>> = turned.iter().map(find).collect::<vision::Result<_>>()?;
        let quads: [Vec<Quad>; 3] = quads.try_into().expect("three angles");
        let crops = std::array::from_fn(|i| {
            let image = turned[i].as_ref().unwrap_or(table);
            let crops: Vec<Rgb> = samples(&quads[i]).iter().filter_map(|q| crop(image, q)).collect();
            if crops.len() < MIN_READ { Vec::new() } else { crops }
        });
        Ok((None, Some(Trial { quads, crops })))
    })?;
    let mut lines = Vec::new();
    let count = |(quads, trial): (Option<Vec<Quad>>, Option<Trial>)| {
        let trial = trial.map(|Trial { quads, crops }| {
            let counts = std::array::from_fn::<usize, 3, _>(|i| crops[i].len());
            lines.extend(crops.into_iter().flatten());
            (quads, counts)
        });
        (Stand { angle: 0, quads }, trial)
    };
    let parts: Vec<_> = looked.into_iter().map(count).collect();
    let readings = model.read(&lines, false)?;
    let mut rest = &readings[..];
    let judged = parts.into_iter().map(|(stand, trial)| {
        let Some((quads, counts)) = trial else { return stand };
        let scores = counts.map(|count| {
            let (own, others) = rest.split_at(count);
            rest = others;
            score(own)
        });
        let best = choose(scores);
        Stand { angle: [0, 90, 270][best], quads: quads.into_iter().nth(best) }
    });
    Ok(judged.collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_tables_unless_another_angle_is_better() {
        assert_eq!(choose([(0.95, 9, 9), (0.99, 9, 9), (0.0, 0, 0)]), 0);
        assert_eq!(choose([(0.6, 9, 9), (0.65, 9, 9), (0.0, 0, 0)]), 0);
        assert_eq!(choose([(0.6, 9, 9), (0.7, 9, 9), (0.9, 9, 9)]), 2);
    }
}

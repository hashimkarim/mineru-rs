//! Measures whether lines are read faster on the graphics card or on the
//! processor: the port of `onnx_calibration.py`.

use std::path::Path;
use std::time::Instant;

use super::{batch_width, classify, decode, input, open};
use crate::session::Session;
use crate::{Result, Tensor};

/// How long it may take, in seconds.
pub const LIMIT: u64 = 15;

/// Runs before the time counts, and runs that count.
#[derive(Clone, Copy)]
struct Plan {
    warm: usize,
    timed: usize,
}

const SHORT: Plan = Plan { warm: 1, timed: 3 };
/// If the short one leaves a doubt.
const LONG: Plan = Plan { warm: 3, timed: 7 };
/// How much times may differ.
const MOST_SPREAD: f64 = 0.15;
/// So close to the limit, more runs are needed.
const MARGIN: f64 = 0.1;

const LINES: [&[u8]; 6] = [
    include_bytes!("../../data/calibration/line-1.png"),
    include_bytes!("../../data/calibration/line-2.png"),
    include_bytes!("../../data/calibration/line-3.png"),
    include_bytes!("../../data/calibration/line-4.png"),
    include_bytes!("../../data/calibration/line-5.png"),
    include_bytes!("../../data/calibration/line-6.png"),
];

/// How long a batch takes.
#[derive(Clone, Debug, PartialEq)]
pub struct Outcome {
    /// Median seconds on the processor and on the card.
    pub processor: f64,
    pub card: f64,
    /// Whether the times were steady enough to decide.
    pub is_steady: bool,
}

/// The lines as the model sees them.
fn sample() -> Result<Tensor<f32>> {
    let lines: Vec<_> = LINES.iter().map(|png| Ok(pictures::open(png)?.pixels.to_rgb())).collect::<Result<_>>()?;
    let ratios: Vec<f64> = lines.iter().map(|line| line.w as f64 / line.h as f64).collect();
    let order = pyext::argsort(&ratios);
    let widest = ratios.iter().copied().fold(0.0, f64::max);
    Ok(input(&order.iter().map(|i| &lines[*i]).collect::<Vec<_>>(), batch_width(widest)))
}

/// The value at a share of a sorted list, between two of them if need be.
fn quantile(sorted: &[f64], share: f64) -> f64 {
    let at = share * (sorted.len() - 1) as f64;
    let low = at as usize;
    let high = (low + 1).min(sorted.len() - 1);
    sorted[low] + (sorted[high] - sorted[low]) * (at - low as f64)
}

fn sorted(times: &[f64]) -> Vec<f64> {
    let mut sorted = times.to_vec();
    sorted.sort_by(f64::total_cmp);
    sorted
}

fn median(times: &[f64]) -> f64 {
    quantile(&sorted(times), 0.5)
}

/// How far the times are apart, against their median.
fn spread(times: &[f64]) -> f64 {
    let sorted = sorted(times);
    let width = if times.len() == SHORT.timed {
        sorted[sorted.len() - 1] - sorted[0]
    } else {
        quantile(&sorted, 0.75) - quantile(&sorted, 0.25)
    };
    width / quantile(&sorted, 0.5)
}

/// How much the last runs differ from the first.
fn drift(times: &[f64]) -> f64 {
    (median(&times[..3]) - median(&times[times.len() - 3..])).abs() / median(times)
}

fn is_doubtful(processor: &[f64], card: &[f64], threshold: f64) -> bool {
    let least = |times: &[f64]| times.iter().copied().fold(f64::INFINITY, f64::min);
    let most = |times: &[f64]| times.iter().copied().fold(0.0, f64::max);
    let is_close = (median(card) / median(processor) - threshold).abs() <= MARGIN + 1e-12;
    let may_be_either = least(card) / most(processor) <= threshold && threshold <= most(card) / least(processor);
    spread(processor) > MOST_SPREAD || spread(card) > MOST_SPREAD || is_close || may_be_either
}

/// A model with the time of each run.
struct Runs {
    session: Session,
    times: Vec<f64>,
    texts: Option<Vec<String>>,
}

impl Runs {
    fn new(session: Session) -> Result<Self> {
        session.load()?;
        Ok(Self { session, times: Vec::new(), texts: None })
    }

    fn run_until(&mut self, plan: Plan, input: &Tensor<f32>) -> Result<()> {
        while self.times.len() < plan.warm + plan.timed {
            let start = Instant::now();
            let (ids, scores) = classify(&self.session, input)?;
            self.times.push(start.elapsed().as_secs_f64());
            let texts: Vec<String> = (0..ids.shape[0]).map(|i| decode(ids.at(i), scores.at(i)).text).collect();
            if self.texts.as_ref().is_some_and(|before| *before != texts) {
                return Err("the same lines are read differently each time".into());
            }
            self.texts = Some(texts);
        }
        Ok(())
    }

    fn timed(&self, plan: Plan) -> &[f64] {
        &self.times[plan.warm..plan.warm + plan.timed]
    }
}

/// Reads some lines on both. The card has to be [used](crate::card::used).
/// `threshold` is the share of the processor's time that the card may take.
pub fn measure(model: &Path, threshold: f64) -> Result<Outcome> {
    let input = sample()?;
    let mut processor = Runs::new(open(model)?)?;
    processor.run_until(SHORT, &input)?;
    let mut card = Runs::new(open(model)?.on_card())?;
    card.run_until(SHORT, &input)?;
    if processor.texts != card.texts {
        return Err("the graphics card reads other texts than the processor".into());
    }
    let mut plan = SHORT;
    if is_doubtful(processor.timed(plan), card.timed(plan), threshold) {
        plan = LONG;
        processor.run_until(plan, &input)?;
        card.run_until(plan, &input)?;
    }
    let is_steady = |times: &[f64]| spread(times) <= MOST_SPREAD && drift(times) <= MOST_SPREAD;
    let (processor, card) = (processor.timed(plan), card.timed(plan));
    Ok(Outcome { processor: median(processor), card: median(card), is_steady: is_steady(processor) && is_steady(card) })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sees_what_the_reference_sees() {
        use sha2::Digest;
        let sample = sample().unwrap();
        assert_eq!(sample.shape, [6, 3, 48, 1012]);
        let bytes: Vec<u8> = sample.data.iter().flat_map(|v| v.to_le_bytes()).collect();
        let digest: String = sha2::Sha256::digest(bytes).iter().map(|b| format!("{b:02x}")).collect();
        assert_eq!(digest, "474fa06cbc4c20303081e85084b45f3a4f24190d1141e4bd3bf3f3feb432c078");
    }

    #[test]
    fn statistics() {
        // as Python's `statistics` gives them
        let times = [1.0, 2.0, 4.0, 3.0, 9.0, 5.0, 6.0];
        assert_eq!(median(&times), 4.0);
        assert_eq!(spread(&times), (5.5 - 2.5) / 4.0);
        assert_eq!(drift(&times), (2.0 - 6.0f64).abs() / 4.0);
        assert_eq!(spread(&[1.0, 1.5, 1.2]), 0.5 / 1.2);
    }

    #[test]
    fn doubts() {
        assert!(!is_doubtful(&[1.0, 1.0, 1.0], &[0.2, 0.2, 0.2], 0.8));
        assert!(is_doubtful(&[1.0, 1.0, 1.0], &[0.75, 0.75, 0.75], 0.8));
        assert!(is_doubtful(&[1.0, 1.0, 1.4], &[0.2, 0.2, 0.2], 0.8));
        assert!(!is_doubtful(&[1.0, 1.0, 1.0], &[2.0, 2.0, 2.0], 0.8));
    }
}

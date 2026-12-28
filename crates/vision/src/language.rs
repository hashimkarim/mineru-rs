//! Magika: the language of a piece of code, or the kind of a file. The port of
//! `magika.py`, with the model that comes with it.

use crate::{Input, Result, Session, Tensor};

/// How many bytes the model sees of the beginning, and as many of the end.
const SIDE: usize = 1024;
/// Those are taken from so many, less the spaces around them.
const BLOCK: usize = 4096;
const PADDING: i32 = 256;
/// The fewest bytes that say something.
const LEAST: usize = 8;

/// What code is called whose language is unknown.
pub const UNKNOWN: &str = "txt";
/// What a file is called that is no text and whose kind is unknown.
pub const BINARY: &str = "unknown";

/// Per output of the model: a name, the least score for it, and `binary` if it
/// is no text.
const LABELS: &str = include_str!("../data/magika_v3_3.txt");

pub struct Model {
    session: Session,
}

impl Model {
    pub fn open() -> Result<Self> {
        Ok(Self { session: Session::built(include_bytes!("../data/magika_v3_3.onnx"))? })
    }

    /// The name of the language, or [`UNKNOWN`].
    pub fn read(&self, code: &str) -> Result<&'static str> {
        if code.is_empty() {
            return Ok(UNKNOWN);
        }
        self.name(code.as_bytes()).map(|name| if name == BINARY { UNKNOWN } else { name })
    }

    /// The kind of a file, [`UNKNOWN`] for other text and [`BINARY`] for
    /// others that are no text.
    pub fn name(&self, data: &[u8]) -> Result<&'static str> {
        if data.is_empty() {
            return Ok("empty");
        }
        let unknown = |is_text: bool| if is_text { UNKNOWN } else { BINARY };
        let Some(input) = features(data) else { return Ok(unknown(std::str::from_utf8(data).is_ok())) };
        let mut out = self.session.run(&[("bytes", Input::I32(&Tensor::new(&[1, 2 * SIDE], input)))])?;
        let scores = out.f32(0).data;
        let best = scores.iter().enumerate().reduce(|a, b| if b.1 > a.1 { b } else { a });
        let (at, score) = best.ok_or("the language model gives nothing")?;
        let mut label = LABELS.lines().nth(at).ok_or("an unknown language")?.split(' ');
        let (Some(name), Some(least)) = (label.next(), label.next()) else { return Err("an unknown language".into()) };
        Ok(if f64::from(*score) >= least.parse()? { name } else { unknown(label.next().is_none()) })
    }
}

fn is_space(byte: &u8) -> bool {
    matches!(byte, b' ' | b'\t'..=b'\r')
}

/// `None` if there is too little text.
fn features(code: &[u8]) -> Option<Vec<i32>> {
    let taken = code.len().min(BLOCK);
    let start = &code[code.iter().take(taken).take_while(|b| is_space(b)).count()..taken];
    let end = &code[code.len() - taken..];
    let end = &end[..end.len() - end.iter().rev().take_while(|b| is_space(b)).count()];
    if start.len() < LEAST {
        return None;
    }
    let (start, end) = (&start[..start.len().min(SIDE)], &end[end.len().saturating_sub(SIDE)..]);
    let mut out = vec![PADDING; 2 * SIDE];
    out.iter_mut().zip(start).for_each(|(to, byte)| *to = (*byte).into());
    out.iter_mut().rev().zip(end.iter().rev()).for_each(|(to, byte)| *to = (*byte).into());
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn features_of_short_and_long_code() {
        assert_eq!(features(b"     ab c"), None);
        let short = features(b" 12345678 ").unwrap();
        assert_eq!((short[0], short[8], short[9]), (49, 32, PADDING));
        assert_eq!((short[2047], short[2039], short[2038]), (56, 32, PADDING));
        let long: Vec<u8> = (0..10_000).map(|i| b'a' + (i % 26) as u8).collect();
        let long = features(&long).unwrap();
        assert_eq!((long[0], long[1023], long[2047]), (97, 97 + 1023 % 26, 97 + 9999 % 26));
    }
}

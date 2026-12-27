//! Reads lines whose characters the file does not name from the picture of
//! their page: the port of `flash_unicode_repair.py`.

use std::sync::{Mutex, PoisonError};

use imgops::Rgb;
use native::repair::{Candidate, Transcriber};
use pdfdoc::Document;
use pdfdoc::render::Options;
use pyext::log::Logger;
use vision::text;

const LOG: Logger = Logger("mineru");

/// A reading must be more certain than this.
const MIN_SCORE: f64 = 0.5;
/// Less contrast than this is no writing.
const MIN_CONTRAST: f64 = 0.17;

/// A line with some room for its strokes, turned upright.
fn crop(line: &Candidate, page: &Rgb, scale: f64, size: [f64; 2]) -> Option<Rgb> {
    let [x0, y0, x1, y1] = line.bbox;
    let angle = line.angle.rem_euclid(360);
    let (x_pad, y_pad) = if angle % 180 == 0 {
        let height = (y1 - y0).max(1.0);
        ((0.15 * height).max(1.0), (0.12 * height).max(1.0))
    } else {
        let width = (x1 - x0).max(1.0);
        ((0.12 * width).max(1.0), (0.15 * width).max(1.0))
    };
    let bbox = [(x0 - x_pad).max(0.0), (y0 - y_pad).max(0.0), (x1 + x_pad).min(size[0]), (y1 + y_pad).min(size[1])];
    let [x0, y0, x1, y1] = bbox.map(|v| v * scale);
    let (x0, y0, x1, y1) = (x0.floor() as i64, y0.floor() as i64, x1.ceil() as i64, y1.ceil() as i64);
    if x1 <= x0 || y1 <= y0 {
        return None;
    }
    let image = page.crop_padded(x0, y0, x1, y1, [0; 3]);
    (text::contrast(&image) >= MIN_CONTRAST).then(|| image.rot90(angle / 90))
}

/// Reads the lines of a page that was drawn with `scale` pixels per point.
pub fn read_lines(
    model: &text::Model,
    lines: &[Candidate],
    page: &Rgb,
    scale: f64,
    size: [f64; 2],
) -> vision::Result<Vec<Option<String>>> {
    let crops = lines.iter().enumerate().filter_map(|(at, line)| Some((at, crop(line, page, scale, size)?)));
    let (places, crops): (Vec<usize>, Vec<Rgb>) = crops.unzip();
    let mut out = vec![None; lines.len()];
    for (at, reading) in places.into_iter().zip(model.read(&crops, false)?) {
        let text = pyext::split_lines(&reading.text).join(" ");
        let text = pyext::strip(&text);
        out[at] = (reading.score > MIN_SCORE && !text.is_empty()).then(|| text.to_string());
    }
    Ok(out)
}

/// Draws pages with such lines and reads them. The model is loaded when the
/// first one is found; without it the text of the file stays.
pub struct PageReader<F> {
    open: F,
    model: Mutex<Option<Option<text::Model>>>,
    options: Options,
}

impl<F: Fn() -> vision::Result<text::Model>> PageReader<F> {
    pub fn new(open: F, options: Options) -> Self {
        Self { open, model: Mutex::new(None), options }
    }

    /// Reads lines on a page that is drawn already. `None` for those that
    /// cannot be read.
    pub fn read_lines(&self, lines: &[Candidate], page: &Rgb, scale: f64, size: [f64; 2]) -> Vec<Option<String>> {
        let nothing = || vec![None; lines.len()];
        // One page at a time, so that only one copy of the model is in memory.
        let mut model = self.model.lock().unwrap_or_else(PoisonError::into_inner);
        let model = model.get_or_insert_with(|| {
            (self.open)().inspect_err(|e| LOG.warning(&format!("the text model cannot be used: {e}"))).ok()
        });
        let Some(model) = model else { return nothing() };
        read_lines(model, lines, page, scale, size).unwrap_or_else(|e| {
            LOG.warning(&format!("a page keeps the text of the file: {e}"));
            nothing()
        })
    }
}

impl<F: Fn() -> vision::Result<text::Model>> Transcriber for PageReader<F> {
    fn read(&self, document: &Document, page: usize, size: [f64; 2], lines: &[Candidate]) -> Vec<Option<String>> {
        match document.draw(page, self.options) {
            Ok((image, scale)) => self.read_lines(lines, &image, scale, size),
            Err(_) => vec![None; lines.len()],
        }
    }
}

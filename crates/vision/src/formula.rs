//! Reads formulas with PP-FormulaNet plus-M: the port of `model/mfr`.

mod card;
pub mod decoder;
pub mod latex;

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{LazyLock, OnceLock};

use imgops::{Filter, Image, Rgb, Sample, resize, rgb_to_gray, rgb_to_l, thumbnail};
use serde::Deserialize;

use crate::session::{Session, spread, unpack};
use crate::{Input, LOG, Result, Tensor};

/// The model sees squares of this size.
const SIDE: usize = 384;
const BATCH: usize = 8;
/// So many are in memory together; each takes a few megabytes.
const GROUP: usize = 8 * BATCH;
/// Darker pixels are ink.
const INK: u8 = 200;
const END: i64 = 2;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Place {
    Display,
    Inline,
}

/// Cuts a formula out of a page; the box must not be empty.
pub fn cut_out(page: &Rgb, [x0, y0, x1, y1]: [usize; 4], place: Place) -> Rgb {
    let crop = page.crop(x0, y0, x1, y1);
    if place == Place::Display {
        return without_speckles(crop);
    }
    if y0 == 0 || crop.h <= 4 {
        return crop;
    }
    match remains_above(&page.crop(x0, y0 - 1, x1, y1)) {
        0 => crop,
        rows => crop.crop(0, rows, crop.w, crop.h),
    }
}

/// Brightens a formula on white with many single grey dots.
fn without_speckles(crop: Rgb) -> Rgb {
    let (w, h) = (crop.w, crop.h);
    if w.min(h) < 3 {
        return crop;
    }
    let gray = rgb_to_gray(crop.data.as_flattened());
    let is_blank = |x: usize, y: usize| gray[y * w + x] >= INK;
    let is_dot = |x: usize, y: usize| {
        (128..INK).contains(&gray[y * w + x])
            && (y - 1..=y + 1).all(|v| (x - 1..=x + 1).all(|u| (u, v) == (x, y) || is_blank(u, v)))
    };
    let dots: usize = (1..h - 1).map(|y| (1..w - 1).filter(|x| is_dot(*x, y)).count()).sum();
    let count = |f: fn(u8) -> bool| gray.iter().filter(|v| f(**v)).count();
    let is_speckled = dots >= 8 && dots as f64 >= gray.len() as f64 * 0.0025;
    if !is_speckled || count(|v| v >= 245) * 2 < gray.len() || count(|v| v < 96) < dots {
        return crop;
    }
    let bright = |v: u8| (f64::from(v) * (255.0 / 180.0)).round_ties_even().min(255.0) as u8;
    Image::from_vec(w, h, crop.data.iter().map(|p| p.map(bright)).collect())
}

/// How many rows at the top show only what hangs down from the line above.
/// The region starts one row above the formula.
fn remains_above(region: &Rgb) -> usize {
    let w = region.w;
    let ink: Vec<bool> = rgb_to_gray(region.data.as_flattened()).iter().map(|v| *v < INK).collect();
    let rows: Vec<&[bool]> = ink.chunks(w).collect();
    let has_ink = |row: &[bool]| row.contains(&true);
    let crossing: Vec<bool> = rows[0].iter().zip(rows[1]).map(|(a, b)| *a && *b).collect();
    if !has_ink(&crossing) {
        return 0;
    }
    let depth = if has_ink(rows[2]) { 2 } else { 1 };
    let below = &rows[1 + depth..];
    if below.iter().take(2).any(|r| has_ink(r)) || below.iter().skip(2).filter(|r| has_ink(r)).count() <= 2 {
        return 0;
    }
    // each piece of ink has to go on above
    let columns: Vec<bool> = (0..w).map(|x| rows[1..=depth].iter().any(|r| r[x])).collect();
    let mut x = 0;
    while x < w {
        let n = columns[x..].iter().take_while(|c| **c).count();
        if n > 0 && !has_ink(&crossing[x..x + n]) {
            return 0;
        }
        x += n + 1;
    }
    depth
}

/// Cuts the white margin off, from the greyscale of the image; `None` if
/// the image is empty.
fn without_margin<T: Copy>(image: &Image<T>, gray: &[u8]) -> Option<Image<T>> {
    let (low, high) = (*gray.iter().min()?, *gray.iter().max()?);
    if low == high {
        return Some(image.clone());
    }
    let is_ink = |v: u8| f64::from(v - low) / f64::from(high - low) * 255.0 < f64::from(INK);
    let (mut x0, mut x1, mut y0, mut y1) = (image.w, 0, image.h, 0);
    for (i, _) in gray.iter().enumerate().filter(|(_, v)| is_ink(**v)) {
        let (x, y) = (i % image.w, i / image.w);
        (x0, x1, y0, y1) = (x0.min(x), x1.max(x + 1), y0.min(y), y1.max(y + 1));
    }
    (x1 > x0).then(|| image.crop(x0, y0, x1, y1))
}

/// Scales an image to the square and centres it on black.
fn fit<const N: usize>(image: &Image<[u8; N]>) -> Image<[u8; N]>
where
    [u8; N]: Sample,
{
    let (short, long) = (image.w.min(image.h), image.w.max(image.h));
    let new_long = (SIDE * long) as f64 / short as f64;
    let (w, h) = if image.w <= image.h { (SIDE, new_long as usize) } else { (new_long as usize, SIDE) };
    let small = thumbnail(&resize(image, w, h, Filter::Bilinear), SIDE, SIDE);
    let (left, top) = ((SIDE - small.w) / 2, (SIDE - small.h) / 2);
    let mut out = Image::new(SIDE, SIDE, [0; N]);
    for y in 0..small.h {
        out.row_mut(top + y)[left..left + small.w].copy_from_slice(small.row(y));
    }
    out
}

/// The value the model sees for a pixel.
fn value(pixel: [u8; 3]) -> f32 {
    let [r, g, b] = pixel.map(|v| (f32::from(v) * (1.0 / 255.0) as f32 - 0.7931) / 0.1738);
    // the reference takes red for blue
    b.mul_add(0.299, g.mul_add(0.587, r * 0.114))
}

/// What the model sees of a formula; `None` if the image is empty.
pub fn prepare(crop: &Rgb) -> Option<Vec<f32>> {
    static GRAY: LazyLock<[f32; 256]> = LazyLock::new(|| std::array::from_fn(|v| value([v as u8; 3])));
    if crop.data.iter().all(|[r, g, b]| r == g && r == b) {
        let gray: Vec<u8> = crop.data.iter().map(|p| p[0]).collect();
        let image = Image::from_vec(crop.w, crop.h, gray.iter().map(|v| [*v]).collect());
        let image = fit(&without_margin(&image, &gray)?);
        return Some(image.data.iter().map(|[v]| GRAY[usize::from(*v)]).collect());
    }
    let image = fit(&without_margin(crop, &rgb_to_l(crop.data.as_flattened()))?);
    Some(image.data.iter().map(|p| value(*p)).collect())
}

/// What the numbers that the model writes stand for.
struct Vocabulary {
    /// The bytes of each token; none for marks like the end.
    tokens: Vec<Vec<u8>>,
}

impl Vocabulary {
    fn read(archive: &Path) -> Result<Self> {
        #[derive(Deserialize)]
        struct Config {
            #[serde(rename = "PostProcess")]
            post_process: PostProcess,
        }
        #[derive(Deserialize)]
        struct PostProcess {
            character_dict: Characters,
        }
        #[derive(Deserialize)]
        struct Characters {
            fast_tokenizer_file: Tokenizer,
        }
        #[derive(Deserialize)]
        struct Tokenizer {
            added_tokens: Vec<Added>,
            model: Model,
        }
        #[derive(Deserialize)]
        struct Added {
            id: usize,
        }
        #[derive(Deserialize)]
        struct Model {
            vocab: HashMap<String, usize>,
        }
        const KEPT: usize = 25_600;

        let config: Config = serde_json::from_slice(&unpack(archive, "PP-FormulaNet_plus-M_inference.json")?)?;
        let tokenizer = config.post_process.character_dict.fast_tokenizer_file;
        let mut all: Vec<Vec<u8>> = Vec::new();
        for (token, id) in &tokenizer.model.vocab {
            all.resize(all.len().max(id + 1), Vec::new());
            all[*id] = bytes_of(token);
        }
        for Added { id } in tokenizer.added_tokens {
            if let Some(token) = all.get_mut(id) {
                token.clear();
            }
        }
        // the end of the file: which token of the usual vocabulary each is
        let ids = unpack(archive, "original_ids.npy")?;
        let start = ids.len().checked_sub(KEPT * 4).ok_or("original_ids.npy is too short")?;
        let (ids, _) = ids[start..].as_chunks::<4>();
        let token = |id: &[u8; 4]| all.get(u32::from_le_bytes(*id) as usize).cloned().ok_or("an unknown token");
        Ok(Self { tokens: ids.iter().map(token).collect::<std::result::Result<_, _>>()? })
    }

    fn write(&self, ids: &[i64]) -> String {
        let ids = ids.iter().take_while(|id| **id != END);
        let bytes: Vec<u8> = ids.flat_map(|id| &self.tokens[*id as usize]).copied().collect();
        String::from_utf8_lossy(&bytes).into_owned()
    }
}

/// GPT-2 writes each byte of a token as a visible character.
fn bytes_of(token: &str) -> Vec<u8> {
    let is_plain = |b: &u8| matches!(b, 0x21..=0x7e | 0xa1..=0xac | 0xae..=0xff);
    let byte = |c: char| match u32::from(c) {
        n @ 0..=255 => Some(n as u8).filter(is_plain),
        n => (0..=255).filter(|b| !is_plain(b)).nth(n as usize - 256),
    };
    token.chars().map(byte).collect::<Option<_>>().unwrap_or_else(|| token.into())
}

fn pixels(crop: &Rgb) -> Result<Vec<f32>> {
    Ok(prepare(crop).ok_or("a formula has no size")?)
}

pub struct Model {
    encoder: Session,
    decoder: Session,
    vocabulary: Vocabulary,
    folder: PathBuf,
    archive: PathBuf,
    /// What is used instead with a graphics card.
    on_card: OnceLock<Option<card::Model>>,
}

impl Model {
    /// Reads the model from its folder.
    pub fn open(folder: &Path) -> Result<Self> {
        let archive = folder.join("graphs.zip");
        Ok(Self {
            encoder: Session::packed(&archive, "encoder.onnx")?,
            decoder: Session::packed(&archive, "decoder.draft.onnx")?,
            vocabulary: Vocabulary::read(&archive)?,
            folder: folder.into(),
            archive,
            on_card: OnceLock::new(),
        })
    }

    fn on_card(&self) -> Option<&card::Model> {
        let open = || {
            let opened = card::Model::open(&self.archive, crate::card::used()?);
            opened.inspect_err(|why| LOG.warning(&format!("formulas are read on the processor: {why}"))).ok()
        };
        self.on_card.get_or_init(open).as_ref()
    }

    /// The LaTeX of each formula; empty if there is none.
    pub fn read(&self, crops: &[Rgb]) -> Result<Vec<String>> {
        if let Some(read) = crate::elsewhere::formulas(&self.folder, crops) {
            return read;
        }
        let mut order: Vec<usize> = (0..crops.len()).collect();
        order.sort_by_key(|i| crops[*i].w * crops[*i].h);
        order.retain(|i| !crops[*i].data.is_empty());
        let mut out = vec![String::new(); crops.len()];
        for group in order.chunks(GROUP) {
            if let Some(model) = self.on_card() {
                let pictures = spread(group.len(), |i| pixels(&crops[group[i]]))?;
                let batches: Vec<&[Vec<f32>]> = pictures.chunks(BATCH).collect();
                let read = spread(batches.len(), |i| model.read(batches[i]))?;
                for (i, ids) in group.iter().zip(read.iter().flatten()) {
                    out[*i] = self.text(ids);
                }
                continue;
            }
            let seen = spread(group.len(), |i| self.look(&crops[group[i]]))?;
            let seen: Vec<&[Vec<Tensor<f32>>]> = seen.chunks(BATCH).collect();
            let read = spread(seen.len(), |i| self.write(seen[i]))?;
            for (i, text) in group.iter().zip(read.into_iter().flatten()) {
                out[*i] = text;
            }
        }
        Ok(out)
    }

    /// What the first model makes of a picture. The reference gives it whole
    /// batches; the results are the same, and single ones spread better.
    fn look(&self, crop: &Rgb) -> Result<Vec<Tensor<f32>>> {
        let image = Tensor::new(&[1, 1, SIDE, SIDE], pixels(crop)?);
        let mut seen = self.encoder.run(&[("encoder/image", Input::F32(&image))])?;
        Ok((0..decoder::TENSORS).map(|i| seen.f32(i)).collect())
    }

    /// The text of a batch.
    fn write(&self, seen: &[Vec<Tensor<f32>>]) -> Result<Vec<String>> {
        let stack = |at: usize| {
            let mut shape = seen[0][at].shape.clone();
            shape[0] = seen.len();
            Tensor::new(&shape, seen.iter().flat_map(|one| &one[at].data).copied().collect())
        };
        let ids = decoder::decode(&self.decoder, (0..decoder::TENSORS).map(stack).collect(), seen.len(), 2)?;
        Ok(ids.iter().map(|ids| self.text(ids)).collect())
    }

    fn text(&self, ids: &[i64]) -> String {
        latex::repair(&self.vocabulary.write(ids))
    }
}

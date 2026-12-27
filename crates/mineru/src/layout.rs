//! Lays out doubtful pages again with the layout model: the port of
//! `backend/analysis/pdf/flash_layout.py`.

use blocks::block::{BBox, Block, Content, Kind};
use imgops::Rgb;
use native::{geom, risk};
use pdfdoc::Document;
use pdfdoc::render::Options;
use pyext::log::Logger;
use pyext::re;
use vision::layout::{Model, Region};

use crate::fill::{Filled, Read, fill};
use crate::visuals;

const LOG: Logger = Logger("mineru");

/// Pages that the model sees at a time.
const BATCH: usize = 2;
/// A page with this much text must not become empty.
const MIN_KEPT: usize = 50;
/// So much lost text, and such a share of all, speaks against a new layout.
const MIN_LOST: usize = 150;
const MIN_LOST_SHARE: f64 = 0.30;

/// The visible characters of a block without the spaces.
fn count_text(block: &Block) -> usize {
    let count = |text: &str| text.chars().filter(|c| !pyext::is_space(*c)).count();
    match &block.content {
        Content::Blocks(blocks) => blocks.iter().map(count_text).sum(),
        Content::Plain(html) if block.kind == Kind::Table && html.contains('<') => {
            count(&soup::unescape(&re!(r"<[^>]+>").sub(" ", html)))
        }
        _ => count(&block.plain()),
    }
}

fn has_content(kind: Kind) -> bool {
    use Kind::*;
    matches!(kind, Text | ParagraphTitle | DocTitle | Code | List | Table)
}

fn place(block: &Block) -> Option<BBox> {
    geom::valid(block.bbox?)
}

/// How many characters of the blocks `new` boxes do not cover.
fn count_lost(old: &[(&Block, usize)], new: &[BBox], lost: Option<&[[f64; 2]]>) -> usize {
    let mut count = 0;
    let (mut missing, mut partial, mut partial_chars) = (Vec::new(), Vec::new(), 0);
    for (block, chars) in old.iter().filter(|(_, chars)| *chars > 0) {
        let Some(bbox) = place(block) else { continue };
        let area = geom::width(&bbox) * geom::height(&bbox);
        let covered = geom::covered_area(&bbox, new);
        if covered == 0.0 {
            count += chars;
            missing.push(bbox);
        } else if covered < area {
            if lost.is_none() {
                count += pyext::round0(*chars as f64 * (1.0 - covered / area)) as usize;
                continue;
            }
            let lines = block.hints.lines.iter().flatten().filter_map(|b| geom::valid(*b));
            let before = partial.len();
            partial.extend(lines);
            if partial.len() == before {
                partial.push(bbox);
            }
            partial_chars += chars;
        }
    }
    let is_in = |boxes: &[BBox], [x, y]: [f64; 2]| boxes.iter().any(|b| geom::contains(b, x, y));
    let dropped = lost.unwrap_or_default().iter().filter(|at| is_in(&partial, **at) && !is_in(&missing, **at)).count();
    count + dropped.min(partial_chars)
}

/// Why the new blocks must not replace the old ones.
pub fn objection(old: &[Block], new: &Filled, confidence: f64) -> Option<String> {
    let content: Vec<(&Block, usize)> =
        old.iter().filter(|b| has_content(b.kind)).map(|b| (b, count_text(b))).collect();
    let total: usize = content.iter().map(|(_, chars)| chars).sum();
    if new.blocks.is_empty() {
        let is_loss = old.iter().any(|b| visuals::is_visual(b.kind)) || total >= MIN_KEPT;
        return is_loss.then(|| format!("nothing found on a page with {total} characters"));
    }
    if total >= MIN_LOST {
        let boxes: Vec<BBox> = new.blocks.iter().filter_map(place).collect();
        let lost = count_lost(&content, &boxes, new.lost.as_deref());
        if lost >= MIN_LOST && lost as f64 / total as f64 >= MIN_LOST_SHARE {
            return Some(format!("{lost} of {total} characters lost"));
        }
    }
    if confidence > 0.60 {
        let judged = risk::assess(&new.blocks, None);
        let after = judged.confidence();
        if after <= 0.40 && after <= confidence - 0.25 && judged.domains[risk::FRAGMENTS] >= 60 {
            return Some(format!("text in pieces, {after:.2} instead of {confidence:.2}"));
        }
    }
    None
}

/// How a page is laid out anew from what the model found on its picture.
pub fn refill(
    document: &Document,
    index: usize,
    old: &[Block],
    found: &[Region],
    image: &Rgb,
    read: Option<Read>,
) -> pdfium::Result<Filled> {
    let chars: usize = old.iter().filter(|b| has_content(b.kind)).map(count_text).sum();
    fill(document, index, found, [image.w, image.h], chars >= MIN_LOST, read)
}

/// Reads candidates on the picture of a page with this scale and size.
pub type ReadPage<'a> = &'a dyn Fn(&[native::repair::Candidate], &Rgb, f64, geom::Size) -> Vec<Option<String>>;

/// Lays out the pages in `doubtful`, given with the confidence in their old
/// blocks. Returns for which the blocks were replaced; those have pictures.
pub fn replace(
    document: &Document,
    pages: &mut [Vec<Block>],
    doubtful: &[(usize, f64)],
    model: &Model,
    read: ReadPage,
    options: Options,
) -> Vec<usize> {
    let mut done = Vec::new();
    let keep = |index: usize, why: &dyn std::fmt::Display| {
        LOG.warning(&format!("page {} keeps the layout of the file: {why}", index + 1));
    };
    for batch in doubtful.chunks(BATCH) {
        let mut drawn = Vec::new();
        for (index, confidence) in batch {
            match document.draw(*index, options) {
                Ok((image, scale)) => drawn.push((*index, *confidence, image, scale)),
                Err(e) => keep(*index, &e),
            }
        }
        let images: Vec<&Rgb> = drawn.iter().map(|(_, _, image, _)| image).collect();
        let found: Vec<Option<Vec<Region>>> = match model.read(&images) {
            Ok(found) => found.into_iter().map(Some).collect(),
            Err(_) => {
                let one = |image: &&Rgb| model.read(&[image]).ok().and_then(|mut found| found.pop());
                images.iter().map(one).collect()
            }
        };
        for ((index, confidence, image, scale), found) in drawn.iter().zip(found) {
            let Some(found) = found else {
                keep(*index, &"the layout model failed");
                continue;
            };
            let new = document.page_size(*index).and_then(|size| {
                let read = |lines: &[native::repair::Candidate]| read(lines, image, *scale, size);
                refill(document, *index, &pages[*index], &found, image, Some(&read))
            });
            let mut new = match new {
                Ok(new) => new,
                Err(e) => {
                    keep(*index, &e);
                    continue;
                }
            };
            if let Some(why) = objection(&pages[*index], &new, *confidence) {
                keep(*index, &why);
            } else if visuals::attach(&mut new.blocks, image).is_none() {
                keep(*index, &"a picture cannot be cut out");
            } else {
                pages[*index] = new.blocks;
                done.push(*index);
            }
        }
    }
    done
}

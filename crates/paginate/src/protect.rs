//! Which rows of a page must not be cut, from the objects of the file.

use docvortex_core::text_pipeline::{TextChar, group_text_lines};
use docvortex_core::text_snapshot::{Character, Font};
use native::geom::{by_top, median};
use native::lines::unicode_properties;
use pdfdoc::geom::BBox;
use pdfdoc::text::PageText;
use pdfdoc::{Document, images};
use pdfium::PAGEOBJ_FORM;

use crate::plan::{Protected, Rows};
use crate::stop::{Step, Stop, invalid, limit};

const MOST: usize = 100_000;

/// Rows of the picture of a page.
pub struct Protection {
    /// Never cut.
    pub always: Vec<Rows>,
    /// Not cut in the first search.
    first: Vec<Rows>,
}

impl Protection {
    pub fn rows(&self) -> Protected<'_> {
        Protected { always: &self.always, first: &self.first }
    }
}

pub fn failed(e: pdfium::Error) -> Stop {
    Stop::Fatal(crate::Error::Invalid(e.to_string()))
}

fn is_visible(text: &str) -> bool {
    !pyext::strip(text).is_empty()
}

/// Headings with the line below them, so that they stay together.
fn headings(chars: &[&Character], fonts: &[Font]) -> Vec<BBox> {
    let size = |font: usize| fonts[font].size;
    let sizes: Vec<f64> =
        chars.iter().filter(|c| is_visible(&c.text) && size(c.font) > 0.0).map(|c| size(c.font)).collect();
    if sizes.is_empty() {
        return Vec::new();
    }
    let body = median(sizes);
    let chars: Vec<TextChar> = chars
        .iter()
        .map(|c| TextChar {
            bbox: c.bbox,
            text: c.text.clone(),
            rotation: c.rotation,
            font_id: c.font,
            font_size: Some(size(c.font)),
            signature_id: None,
            font_weight: None,
        })
        .collect();
    let mut lines = group_text_lines(&chars, 0.7, 0.1, &unicode_properties(&chars));
    lines.sort_by(|a, b| by_top(&a.bbox, &b.bbox));
    let mut out = Vec::new();
    for line in &lines {
        let sizes: Vec<f64> = line.spans.iter().filter(|s| is_visible(&s.text)).map(|s| size(s.font_id)).collect();
        if sizes.is_empty() {
            continue;
        }
        let own = median(sizes);
        if own < body * 1.1 {
            continue;
        }
        let a = &line.bbox;
        let from = lines.partition_point(|line| line.bbox[1] < a[3]);
        let below = lines[from..].iter().map(|line| &line.bbox).take_while(|b| b[1] <= a[3] + own * 3.0);
        let next = below
            .into_iter()
            .find(|b| b[1] > a[1] && (a[2].min(b[2]) > a[0].max(b[0]) || (a[0] - b[0]).abs() <= body * 4.0));
        out.extend(next.map(|b| [a[0].min(b[0]), a[1], a[2].max(b[2]), a[3].max(b[3])]));
    }
    out
}

/// Whether wide pictures that follow each other are the scan of the page. Then
/// they are.
fn strips(images: &[BBox], [width, height]: [f64; 2]) -> Vec<BBox> {
    let mut wide: Vec<BBox> = images.iter().filter(|b| b[2] - b[0] >= width * 0.90).copied().collect();
    wide.sort_by(|a, b| a[1].total_cmp(&b[1]).then(a[3].total_cmp(&b[3])));
    let spans: Vec<[f64; 2]> = wide.iter().map(|b| [b[1].max(0.0), b[3].min(height)]).collect();
    let enough = height * 0.85;
    let gaps: Vec<f64> = spans.windows(2).map(|pair| pair[1][0] - pair[0][1]).collect();
    let is_scan = spans.len() >= 2
        && spans.iter().all(|[a, b]| b - a > 0.0 && b - a < enough)
        && gaps.iter().all(|gap| gap.abs() <= 2.0)
        && spans[spans.len() - 1][1] - spans[0][0] - gaps.iter().map(|gap| gap.max(0.0)).sum::<f64>() >= enough;
    if is_scan { wide } else { Vec::new() }
}

/// Joins ranges that overlap. Those that only touch may be cut apart.
fn merged(mut ranges: Vec<Rows>) -> Step<Vec<Rows>> {
    ranges.sort_unstable();
    let mut out: Vec<Rows> = Vec::new();
    for [a, b] in ranges {
        match out.last_mut() {
            Some(last) if a < last[1] => last[1] = last[1].max(b),
            _ => out.push([a, b]),
        }
    }
    if out.len() > MOST { limit("PDF native protection budget exceeded") } else { Ok(out) }
}

/// The rows that the boxes take in a picture, with `guard` more on each side.
fn rows(boxes: &[BBox], scale: f64, [width, height]: [usize; 2], guard: f64) -> Step<Vec<Rows>> {
    let mut out = Vec::new();
    let height = height as f64;
    for [x0, y0, x1, y1] in boxes {
        if ![x0, y0, x1, y1].iter().all(|v| v.is_finite()) {
            return invalid("Invalid native PDF object geometry");
        }
        if *x1 <= 0.0 || x0 * scale >= width as f64 || *y1 <= 0.0 || y0 * scale >= height {
            continue;
        }
        let a = ((y0 * scale).floor() - guard).max(0.0);
        let b = ((y1 * scale).ceil() + guard).min(height);
        if a < b {
            out.push([a as usize, b as usize]);
        }
    }
    Ok(out)
}

/// For the picture of `pixels` that the page has at `scale`. Pictures higher
/// than `most_height` points may be cut.
pub fn protect(
    document: &Document,
    index: usize,
    scale: f64,
    pixels: [usize; 2],
    most_height: f64,
) -> Step<Protection> {
    let page = document.pdf.page(index).map_err(failed)?;
    if page.text_page().and_then(|text| text.count_chars()).map_err(failed)? > MOST {
        return limit("PDF native character budget exceeded");
    }
    let objects = |kinds: &[i32], depth: usize| page.objects(kinds, depth).map(|found| found.len()).map_err(failed);
    let forms = [PAGEOBJ_FORM];
    if objects(&[], 16)? > MOST || objects(&forms, 16)? > objects(&forms, 14)? {
        return limit("PDF native object/depth budget exceeded");
    }
    let frame = Document::frame(&page).map_err(failed)?;
    let images = images::boxes(&page, &frame);
    let size @ [width, height] = frame.size();
    let text = crate::read_text(document, index).map_err(failed)?;
    let (chars, fonts): (Vec<&Character>, &[Font]) = match &text {
        Some(PageText { snapshot, .. }) => {
            (snapshot.chars.iter().filter(|c| c.mode != Some(3)).collect(), &snapshot.fonts)
        }
        None => return invalid("PDF text cannot be read"),
    };
    let glyph = |c: &&Character| c.loose.filter(|_| c.rotation.abs() > 1e-9).unwrap_or(c.bbox);
    let mut glyphs: Vec<BBox> = chars.iter().filter(|c| is_visible(&c.text)).map(glyph).collect();
    glyphs.sort_by(|a, b| a[1].total_cmp(&b[1]));
    let mut boxes = headings(&chars, fonts);
    let scan = if chars.len() < 10 && images.len() >= 2 { strips(&images, size) } else { Vec::new() };
    boxes.extend(images.iter().filter(|b| !scan.contains(b) && b[3] - b[1] <= most_height));
    let (_, paths) = document.read_drawings(index).map_err(failed)?;
    for path in paths.iter().filter(|path| path.filled || path.stroked) {
        let [x0, y0, x1, y1] = path.bbox;
        let (w, h) = (x1 - x0, y1 - y0);
        if w >= width * 0.95 && h >= height * 0.95 {
            continue;
        }
        let is_at_edge = x0 <= 4.0 || x1 >= width - 4.0;
        if w <= 2.0 && (h > width * 3.0 || (is_at_edge && h > 100.0)) {
            continue;
        }
        if h > width * 0.5 || (w >= width * 0.35 && h > 40.0) {
            // the frame or the ground of text
            let from = glyphs.partition_point(|b| b[1] < y0);
            let within = glyphs[from..].iter().take_while(|b| b[1] < y1);
            if within.filter(|b| x0 <= b[0] && b[2] <= x1 && b[3] <= y1).take(3).count() == 3 {
                continue;
            }
        }
        boxes.push(path.bbox);
    }
    let mut always = rows(&glyphs, scale, pixels, 0.0)?;
    always.extend(rows(&boxes, scale, pixels, 1.0)?);
    Ok(Protection { always: merged(always)?, first: merged(rows(&glyphs, scale, pixels, 1.0)?)? })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn touching_rows_stay_apart() {
        assert_eq!(merged(vec![[5, 9], [0, 5], [8, 12], [12, 13]]).unwrap(), [[0, 5], [5, 12], [12, 13]]);
    }

    #[test]
    fn strips_have_to_follow_each_other() {
        let strip = |top: f64, bottom: f64| [0.0, top, 100.0, bottom];
        let size = [100.0, 1000.0];
        assert_eq!(strips(&[strip(500.0, 1000.0), strip(0.0, 501.0)], size).len(), 2);
        assert!(strips(&[strip(500.0, 1000.0), strip(0.0, 490.0)], size).is_empty());
        assert!(strips(&[strip(0.0, 1000.0)], size).is_empty());
    }
}

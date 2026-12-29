//! Whether the text of a PDF can be used or its pages have to be read by OCR.

use std::collections::{HashMap, HashSet};

use docvortex_core::text_classification::{self, Counts};
use pdfium::{PAGEOBJ_IMAGE, PAGEOBJ_TEXT, Page, TextPage};
use pyext::is_space;

use crate::font_use::{self, Fonts};
use crate::geom::{self, BBox};
use crate::objects::{self, addresses};
use crate::{Document, cover};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Scan,
}

type FontCounts = HashMap<String, (usize, usize)>;

/// The text of one of the pages looked at.
#[derive(Default)]
pub struct Sample {
    pub page: usize,
    /// The text without white space.
    pub text: Vec<char>,
    pub chars: usize,
    pub counts: Counts,
    /// How many characters use each font and how many of these are Chinese,
    /// leaving out those that PDFium made up.
    pub fonts: FontCounts,
    pub on_images: OnImages,
}

/// The characters that lie on images.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct OnImages {
    pub chars: usize,
    /// Those of them that can be seen.
    pub painted: usize,
    /// Most of the text is an invisible layer over a scan.
    pub is_scan: bool,
}

const MAX_PAGES: usize = 10;
const MAX_ASPECT: f64 = 10.0;
/// Fewer characters than this on a page do not make it a text page.
const MIN_CHARS: usize = 50;
const CJK: [(u32, u32); 4] = [(0x3400, 0x4DBF), (0x4E00, 0x9FFF), (0xF900, 0xFAFF), (0x20000, 0x2EBEF)];
const PRIVATE_USE: (u32, u32) = (0xE000, 0xF8FF);

/// Common characters among those that broken fonts often give.
const COMMON_72XX: &str = "犀犁犄犊犒犟犬犯状犷犹狂狄狈狐狗狙狞";

/// Scripts that do not belong in a Chinese text.
const OTHER_SCRIPTS: [(u32, u32); 23] = [
    (0x0370, 0x03FF),
    (0x0400, 0x052F),
    (0x0600, 0x06FF),
    (0x0700, 0x074F),
    (0x0750, 0x077F),
    (0x0780, 0x07BF),
    (0x07C0, 0x07FF),
    (0x0800, 0x083F),
    (0x0840, 0x085F),
    (0x0860, 0x086F),
    (0x0870, 0x089F),
    (0x0900, 0x097F),
    (0x0C80, 0x0CFF),
    (0x0E00, 0x0E7F),
    (0x1000, 0x109F),
    (0x1100, 0x11FF),
    (0x1200, 0x137F),
    (0x13A0, 0x13FF),
    (0x1400, 0x167F),
    (0x1800, 0x18AF),
    (0x1A20, 0x1AAF),
    (0x2C00, 0x2C5F),
    (0xA000, 0xA48F),
];

pub fn is_cjk(code: u32) -> bool {
    CJK.iter().any(|&(first, last)| (first..=last).contains(&code))
}

/// Up to ten pages spread over the document.
pub fn sample_pages(count: usize) -> Vec<usize> {
    if count <= MAX_PAGES {
        return (0..count).collect();
    }
    let last = MAX_PAGES - 1;
    (0..=last).map(|i| ((i * (count - 1)) as f64 / last as f64).round_ties_even() as usize).collect()
}

/// A file with an error in it is read by OCR.
pub fn classify(document: &Document) -> Kind {
    look(document).unwrap_or(Kind::Scan)
}

fn look(document: &Document) -> Option<Kind> {
    let pages = sample_pages(document.page_count());
    if pages.is_empty() {
        return None;
    }
    if has_extreme_page(document, &pages)? {
        return Some(Kind::Scan);
    }
    let samples = pages.iter().map(|&page| Sample::read(document, page)).collect::<Option<Vec<_>>>()?;
    let is_scan = !has_text(&samples)
        || uses_broken_fonts(&samples, &font_use::read(document.file()?, &pages)?)
        || is_garbled(&samples)
        || samples.iter().any(|s| s.on_images.is_scan);
    Some(if is_scan { Kind::Scan } else { Kind::Text })
}

/// One of the pages is a very long strip.
pub fn has_extreme_page(document: &Document, pages: &[usize]) -> Option<bool> {
    for &page in pages {
        let (width, height) = document.pdf.page_size(page).ok()?;
        if width > 0.0 && height > 0.0 && (width / height).max(height / width) > MAX_ASPECT {
            return Some(true);
        }
    }
    Some(false)
}

fn ratio(part: usize, whole: usize) -> f64 {
    if whole == 0 { 0.0 } else { part as f64 / whole as f64 }
}

fn total(samples: &[Sample], count: impl Fn(&Sample) -> usize) -> usize {
    samples.iter().map(count).sum()
}

fn has_text(samples: &[Sample]) -> bool {
    let unmapped = ratio(total(samples, |s| s.counts.map_error), total(samples, |s| s.chars));
    ratio(total(samples, |s| s.text.len()), samples.len()) >= MIN_CHARS as f64 && unmapped < 0.04
}

fn uses_broken_fonts(samples: &[Sample], fonts: &HashMap<usize, Fonts>) -> bool {
    samples.iter().any(|sample| {
        let Some(fonts) = fonts.get(&sample.page) else { return false };
        let is_unmapped = fonts.unmapped >= 30 && sample.chars > 0 && ratio(fonts.unmapped, sample.chars) >= 0.01;
        is_unmapped
            || fonts.latin.iter().any(|name| {
                let (used, cjk) = sample.fonts.get(name).copied().unwrap_or_default();
                used >= 30 && ratio(used, sample.counts.non_generated) >= 0.01 && ratio(cjk, used) >= 0.8
            })
    })
}

fn is_garbled(samples: &[Sample]) -> bool {
    let chars = total(samples, |s| s.chars);
    let abnormal = |s: &Sample| s.counts.null + s.counts.replacement + s.counts.control + s.counts.private;
    if chars >= 300 && ratio(total(samples, abnormal), chars) >= 0.03 {
        return true;
    }
    let count = |test: &dyn Fn(char) -> bool| total(samples, |s| s.text.iter().filter(|c| test(**c)).count());
    let odd = count(&|c| ('\u{7280}'..='\u{72DF}').contains(&c) && !COMMON_72XX.contains(c));
    if odd >= 30 && ratio(odd, count(&|c| ('\u{4E00}'..='\u{9FFF}').contains(&c))) >= 0.026 {
        return true;
    }
    mixes_scripts(samples, count(&|c| is_cjk(c as u32))) || samples.iter().any(|s| is_mostly_marks(&s.text))
}

fn mixes_scripts(samples: &[Sample], cjk: usize) -> bool {
    let chars = total(samples, |s| s.text.len());
    if chars < 300 || cjk < 100 {
        return false;
    }
    let mut scripts = [0; OTHER_SCRIPTS.len()];
    for c in samples.iter().flat_map(|s| &s.text) {
        if let Some(at) = OTHER_SCRIPTS.iter().position(|(first, last)| (*first..=*last).contains(&(*c as u32))) {
            scripts[at] += 1;
        }
    }
    let other: usize = scripts.iter().sum();
    other >= 120 && ratio(other, chars) >= 0.18 && scripts.iter().filter(|n| **n >= 5).count() >= 3
}

/// The text is full of ASCII punctuation, much of it in runs.
fn is_mostly_marks(text: &[char]) -> bool {
    let marks = text.iter().filter(|c| c.is_ascii_punctuation()).count();
    let runs = text.split(|c| !c.is_ascii_punctuation());
    let in_runs = runs.filter(|run| run.len() >= 4 && run.iter().any(|c| *c != run[0])).map(<[char]>::len).sum();
    text.len() >= 100 && ratio(marks, text.len()) >= 0.25 && ratio(in_runs, text.len()) >= 0.1
}

impl Sample {
    pub fn read(document: &Document, index: usize) -> Option<Self> {
        let page = document.pdf.page(index).ok()?;
        let text_page = page.text_page().ok()?;
        let text: Vec<char> = text_page.bounded_text().ok()?.chars().filter(|c| !is_space(*c)).collect();
        let chars = text_page.count_chars().ok()?;
        let (counts, fonts) = count(&text_page, chars)?;
        let on_images = OnImages::read(&page, &text_page, chars, text.len())?;
        Some(Self { page: index, text, chars, counts, fonts, on_images })
    }
}

fn count(page: &TextPage, chars: usize) -> Option<(Counts, FontCounts)> {
    let fns = page.fns();
    let functions = [
        fns.FPDFText_GetUnicode as usize,
        fns.FPDFText_IsGenerated as usize,
        fns.FPDFText_HasUnicodeMapError as usize,
        fns.FPDFText_GetFontInfo as usize,
    ];
    let (records, names) =
        // SAFETY: the addresses are those of PDFium's functions with the types that are
        // expected, and what they read is open.
        unsafe { docvortex_pdfium::classification::read(functions, page.raw() as usize, chars) }.ok()?;
    let allowed = HashSet::from([9, 10, 13]);
    let counts = text_classification::count(&records, names.len(), &CJK, &allowed, PRIVATE_USE);
    let mut fonts = FontCounts::new();
    for (name, (_, used, cjk)) in names.iter().zip(&counts.fonts) {
        let name = font_use::plain_name(name);
        if name.is_empty() {
            continue;
        }
        let entry = fonts.entry(name).or_default();
        entry.0 += used;
        entry.1 += cjk;
    }
    Some((counts, fonts))
}

/// Where the images of a page are visible, in PDF coordinates.
fn image_boxes(page: &Page, frame: BBox) -> Vec<BBox> {
    let visible = |member: &objects::Member| {
        let bounds = objects::object_bounds(page.fns(), member.raw)?;
        let bounds = geom::turned(bounds, |p| geom::apply(p, &member.parent));
        let bounds = member.clip.map_or(bounds, |clip| geom::intersect(bounds, clip));
        Some(geom::intersect(bounds, frame)).filter(|b| geom::area(*b) > 0.0)
    };
    objects::members(page, PAGEOBJ_IMAGE).iter().filter_map(visible).collect()
}

impl OnImages {
    /// Counts the characters on images and, if they are most of the `len`
    /// characters of the page's text, how many of them can be seen.
    fn read(page: &Page, text: &TextPage, chars: usize, len: usize) -> Option<Self> {
        let frame = Document::frame(page).ok()?;
        let images = image_boxes(page, frame.bbox);
        if images.is_empty() || len < MIN_CHARS {
            return Some(Self::default());
        }
        let images: Vec<BBox> = images.into_iter().map(|b| frame.visual(b)).collect();
        let states = cover::text_states(page, &frame)?;
        let fns = text.fns();
        let functions = addresses![fns; FPDFText_GetUnicode, FPDFText_GetTextObject, FPDFText_GetCharBox];
        let functions = functions.try_into().expect("three functions");
        let records =
            // SAFETY: the addresses are those of PDFium's functions with the types that are
            // expected, and what they read is open.
            unsafe { docvortex_pdfium::classification::read_image_text(functions, text.raw() as usize, chars) }.ok()?;
        let found = docvortex_core::classification_visuals::candidates(
            &records,
            frame.bbox,
            frame.rotation,
            &images,
            &states,
            0.8,
        )?;
        let is_most = |count: usize| count >= MIN_CHARS && count as f64 >= len as f64 * 0.5;
        let mut result = Self { chars: found.boxes.len(), ..Self::default() };
        if !is_most(result.chars) {
            return Some(result);
        }
        if found.paints {
            let [width, height] = frame.size();
            let changed = painted_pixels(page)?;
            result.painted = docvortex_core::classification_visuals::painted_count(
                &changed.pixels,
                changed.width,
                changed.height,
                &found.boxes,
                width,
                height,
            );
        }
        result.is_scan = is_most(result.chars - result.painted);
        Some(result)
    }
}

struct Changed {
    width: usize,
    height: usize,
    /// Not zero where text is painted.
    pixels: Vec<u8>,
}

/// Compares the page with and without its text.
fn painted_pixels(page: &Page) -> Option<Changed> {
    let fns = page.fns();
    let scale = 1.5f64.min(1024.0 / f64::from(page.width().max(page.height())));
    let before = page.render_without_forms(scale).ok()?;
    let mut hidden = Vec::new();
    let mut is_hidden = true;
    for member in objects::members(page, PAGEOBJ_TEXT) {
        // SAFETY: the object belongs to a page that is open.
        let mode = unsafe { (fns.FPDFTextObj_GetTextRenderMode)(member.raw) };
        // Text that also clips has to go on doing so.
        let invisible = match mode {
            0..=2 => 3,
            4..=6 => 7,
            _ => continue,
        };
        // SAFETY: the object belongs to a page that is open.
        if unsafe { (fns.FPDFTextObj_SetTextRenderMode)(member.raw, invisible) } == 0 {
            is_hidden = false;
            break;
        }
        hidden.push((member.raw, mode));
    }
    let after = is_hidden.then(|| page.render_without_forms(scale).ok()).flatten();
    for (raw, mode) in hidden.into_iter().rev() {
        // SAFETY: the object belongs to a page that is open.
        unsafe { (fns.FPDFTextObj_SetTextRenderMode)(raw, mode) };
    }
    let after = after?;
    let pairs = before.rgb.as_chunks::<3>().0.iter().zip(after.rgb.as_chunks::<3>().0);
    Some(Changed { width: before.width, height: before.height, pixels: pairs.map(|(a, b)| u8::from(a != b)).collect() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spreads_the_sampled_pages() {
        assert_eq!(sample_pages(3), [0, 1, 2]);
        assert_eq!(sample_pages(12), [0, 1, 2, 4, 5, 6, 7, 9, 10, 11]);
    }

    #[test]
    fn finds_text_made_of_marks() {
        let marks: Vec<char> = "ab#$%&cdefgh".repeat(10).chars().collect();
        assert!(is_mostly_marks(&marks));
        let dots: Vec<char> = "ab....cdefgh".repeat(10).chars().collect();
        assert!(!is_mostly_marks(&dots));
    }
}

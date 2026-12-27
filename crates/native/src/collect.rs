//! Reads a page and prepares what is needed to find its blocks: the first
//! part of `pipeline.py`.

use std::collections::BTreeMap;
use std::sync::Arc;

use blocks::block::Picture;
use pdfdoc::images::ImageInfo;
use pdfdoc::{Document, NativePage};

use crate::evidence::{self, GrayPage, LinkLine, SpacingLine, StyleLine};
use crate::geom::{self, BBox};
use crate::model::{Char, Line, Rule, chars_of};
use crate::overlays::Reader;
use crate::repair::{self, Transcriber};
use crate::risk::{Drawings, Summary};
use crate::source::Source;
use crate::{code, drop_caps, lines};

/// The longest edge of a rendered page.
const LONGEST_EDGE: f64 = 3500.0;

/// A page as it was read, before the document as a whole is looked at.
pub struct PageInput {
    pub source: Source,
    /// The lines, which are not in `source` yet.
    pub lines: Vec<Line>,
    pub images: Vec<ImageInfo>,
    pub styles: Vec<StyleLine>,
    pub links: Vec<LinkLine>,
    pub spacing: Vec<SpacingLine>,
}

/// The scale at which no edge gets longer than allowed.
pub fn fitting_scale(scale: f64, longest: f64, limit: f64) -> f64 {
    if longest <= 0.0 {
        return scale;
    }
    let mut scale = if longest * scale > limit { limit / longest } else { scale };
    while scale > 0.0 && (longest * scale).ceil() > limit {
        scale = scale.next_down();
    }
    scale
}

fn gray_page(document: &Document, index: usize) -> Option<GrayPage> {
    let page = document.pdf.page(index).ok()?;
    let longest = f64::from(page.width()).max(f64::from(page.height()));
    let scale = fitting_scale(3.0, longest, LONGEST_EDGE);
    let image = page.render(scale, true).ok()?;
    Some(GrayPage { scale, width: image.width, height: image.height, pixels: imgops::rgb_to_l(&image.rgb) })
}

/// What a page consists of.
pub struct Contents {
    /// Without its text.
    pub page: NativePage,
    pub chars: Vec<Arc<Char>>,
    /// Characters whose Unicode value the file does not give.
    unmapped: Vec<usize>,
}

impl Contents {
    pub fn read(document: &Document, index: usize) -> pdfium::Result<Self> {
        let mut page = document.read_page(index)?;
        let (chars, unmapped) = match page.text.take() {
            Some(text) => (chars_of(text.snapshot), text.unmapped),
            None => Default::default(),
        };
        Ok(Self { page, chars, unmapped })
    }
}

/// `transcriber` reads lines from the picture of the page if the file does
/// not say which characters they hold.
pub fn read_page(
    document: &Document,
    index: usize,
    transcriber: Option<&dyn Transcriber>,
) -> pdfium::Result<PageInput> {
    prepare(Contents::read(document, index)?, document, index, transcriber, true)
}

/// Finds the lines of a page. `sees_weight` also draws the page, to tell bold
/// text by its ink.
pub fn prepare(
    contents: Contents,
    document: &Document,
    index: usize,
    transcriber: Option<&dyn Transcriber>,
    sees_weight: bool,
) -> pdfium::Result<PageInput> {
    let Contents { page, mut chars, unmapped } = contents;
    let (size, turn) = (page.size, page.rotation);
    let drawings = Some(Summary::new(page.lines.len(), &page.paths));
    lines::drop_slanted(&mut chars, turn);
    let mut runs = lines::build(&chars, size, turn);
    if lines::drop_overprints(&mut chars, &runs) {
        runs = lines::build(&chars, size, turn);
    }
    let mut runs = code::split_panel_numbers(runs, &page.paths, size);
    drop_caps::mark_drop_caps(&mut runs);
    if let Some(transcriber) = transcriber.filter(|_| !unmapped.is_empty()) {
        repair::repair(&mut runs, &mut chars, document, index, size, &unmapped, transcriber)?;
    }
    drop_caps::mark_lettered_paragraphs(&mut runs);
    let spacing = evidence::spacing(&runs);
    let mut rules = lines::rules_of(&page.lines);
    rules.extend(thin_images(&page.images, &runs));
    let (runs, ornaments) = lines::split_ornaments(runs, size);
    rules.extend(ornaments);
    let mut styles = evidence::styles(&runs, &rules);
    if sees_weight {
        styles.extend(evidence::styles_by_ink(&runs, || gray_page(document, index)));
    }
    let links = evidence::links(&runs, &page.links);
    let source = Source {
        size,
        index,
        chars,
        rules,
        signatures: page.signatures,
        form_boxes: page.form_boxes,
        paths: page.paths,
        forms: page.forms,
        is_text_uncertain: page.is_text_uncertain,
        drawings,
        ..Source::default()
    };
    Ok(PageInput { source, lines: runs, images: page.images, styles, links, spacing })
}

/// Images that are nothing but a rule.
fn thin_images(images: &[ImageInfo], lines: &[Line]) -> Vec<Rule> {
    let mut heights: Vec<f64> = lines.iter().map(|line| line.em).filter(|em| *em > 0.0).collect();
    heights.sort_by(|a, b| geom::order(*a, *b));
    let Some(em) = heights.get(heights.len() / 2) else { return Vec::new() };
    let is_rule = |bbox: &BBox| {
        let height = geom::height(bbox);
        geom::width(bbox) >= 2.0 * em && 0.0 < height && height <= 0.1 * em
    };
    let boxes = images.iter().map(|image| image.bbox).filter(is_rule).filter_map(geom::coerce);
    boxes.map(|bbox| Rule { bbox, width: geom::height(&bbox), is_horizontal: true }).collect()
}

impl Reader for Document {
    fn paint(&self, page: usize, chars: &[usize]) -> BTreeMap<usize, [u32; 4]> {
        self.text_paint(page, chars).unwrap_or_default()
    }

    fn drawings(&self, page: usize) -> Drawings {
        let (lines, paths) = self.read_drawings(page).unwrap_or_default();
        Drawings { lines, paths }
    }

    fn chars(&self, page: usize) -> Vec<Arc<Char>> {
        self.read_text(page).ok().flatten().map(|text| chars_of(text.snapshot)).unwrap_or_default()
    }

    fn is_repaint(&self, page: usize, base: &BBox, overlay: &BBox, drawing: &BBox) -> bool {
        Document::is_repaint(self, page, *base, *overlay, *drawing)
    }

    fn underlay(&self, page: usize, base: &BBox, figure: &BBox, unit: &BBox) -> Option<Picture> {
        let seen = self.visible_underlay(page, *base, *figure, *unit)?;
        imgops::encode_webp(&seen, 90.0, 0).map(Picture::webp)
    }
}

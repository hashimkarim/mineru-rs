//! What a page with a structure of its own shows: `_tagged_layout_evidence`
//! of `tagged.py`.

use std::collections::HashSet;

use super::{Evidence, Summary};
use crate::collect::Contents;
use crate::geom::{self, BBox};
use crate::glyphs::Glyphs;
use crate::graphics::{self, strong};
use crate::lines;
use crate::model::Rule;
use crate::rasters;
use crate::source::Source;
use crate::tables::numeric;

/// Drawn objects of a page that are left out.
#[derive(Default)]
pub struct Drawn {
    /// Characters as the text page numbers them.
    pub chars: HashSet<usize>,
    pub paths: HashSet<usize>,
    /// The boxes of these paths.
    pub path_boxes: Vec<BBox>,
}

impl Drawn {
    /// Whether these paths draw a rule.
    pub fn holds(&self, rule: &BBox) -> bool {
        let is_around = |b: &BBox| b[0] <= rule[0] && b[1] <= rule[1] && b[2] >= rule[2] && b[3] >= rule[3];
        self.path_boxes.iter().any(is_around)
    }
}

/// What shows whether the blocks of the page can be trusted. `artifacts` are
/// no part of the content, with the boxes of the images among them; `body`
/// is text that surely belongs to the body. Of the drawings only those are
/// noted whose text is in blocks while they are not: `unseen`. `may_repeat`
/// is for documents so long that banners can repeat.
pub fn structured(
    contents: &Contents,
    artifacts: &Drawn,
    artifact_images: &[BBox],
    body: &Glyphs,
    unseen: &HashSet<usize>,
    may_repeat: bool,
) -> Evidence {
    let Contents { page, chars, .. } = contents;
    let is_kept = |c: &&std::sync::Arc<crate::model::Char>| !c.sources.iter().any(|i| artifacts.chars.contains(i));
    let mut chars: Vec<_> = chars.iter().filter(is_kept).cloned().collect();
    lines::drop_slanted(&mut chars, page.rotation);
    let runs = lines::build(&chars, page.size, page.rotation);
    let mut source = Source { size: page.size, ..Source::default() };
    source.ids = source.lines.extend(runs);
    source.rules =
        lines::rules_of(&page.lines.iter().filter(|l| !artifacts.holds(&l.bbox)).cloned().collect::<Vec<_>>());
    source.paths = page.paths.iter().filter(|p| !artifacts.paths.contains(&p.source_index)).cloned().collect();
    let summary = Summary::new(page.lines.len(), &page.paths);
    let mut out = Evidence::new(&source, Some(summary), body);
    source.chars = chars;
    source.rules.clear();
    source.paths.clear();

    let mut images: Vec<_> =
        page.images.iter().filter(|image| !artifact_images.contains(&image.bbox)).cloned().collect();
    rasters::drop_idle_backdrops(&source, &mut images);
    let texts = source.lines();
    let has_prose = texts.len() >= 3 && texts.iter().map(|l| pyext::len(pyext::strip(&l.text))).sum::<usize>() >= 60;
    let is_shown = |bbox: &BBox| !graphics::rasters::is_text_background(&source, bbox);
    let shown = images.iter().filter(|image| !(image.smooth_background && has_prose));
    let boxes: Vec<BBox> = shown.map(|image| image.bbox).filter(is_shown).collect();
    source.composites = images.iter().filter(|image| !image.occluded.is_empty()).cloned().collect();
    let hidden = if source.composites.is_empty() { Vec::new() } else { graphics::rasters::hidden(&source, &boxes) };
    out.add_rasters(boxes.into_iter().filter(|b| !hidden.contains(b)));
    if may_repeat {
        let known = images.iter().filter_map(|image| Some((image.bbox, image.fingerprint?)));
        out.note_raster_banners(&known.collect(), &[]);
    }
    if !unseen.is_empty() {
        add_unseen(&mut out, source, contents, unseen, may_repeat);
    }
    out
}

fn add_unseen(out: &mut Evidence, mut source: Source, contents: &Contents, unseen: &HashSet<usize>, may_repeat: bool) {
    let page = &contents.page;
    source.paths = page.paths.iter().filter(|p| unseen.contains(&p.source_index)).cloned().collect();
    let is_drawn = |rule: &Rule| {
        let r = &rule.bbox;
        source.paths.iter().any(|p| {
            let b = &p.bbox;
            b[0] <= r[0] && r[0] <= r[2] && r[2] <= b[2] && b[1] <= r[1] && r[1] <= r[3] && r[3] <= b[3]
        })
    };
    source.rules = lines::rules_of(&page.lines).into_iter().filter(is_drawn).collect();
    let drawings = strong::boxes(&mut source);
    if drawings.is_empty() {
        return;
    }
    let tables = numeric::aligned(&source, &[]);
    let is_table = |b: &BBox| {
        tables.iter().any(|t| geom::share_of_smaller(b, &t.bbox) >= 0.5 && geom::area(b) >= 0.25 * geom::area(&t.bbox))
    };
    out.add_drawings(drawings.into_iter().filter(|b| !is_table(b)));
    if may_repeat {
        out.note_drawn_banners(&source.paths, &[]);
    }
}

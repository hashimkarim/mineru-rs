//! How far the blocks of a page can be trusted. Pages with little confidence
//! are read again with the layout model: the port of `layout_risk_scoring.py`.

mod conflicts;
mod evidence;
mod fragments;
mod grouping;
mod gutters;
mod images;
mod overlaps;
mod program;
mod proof;
mod roles;
mod spatial;
mod structured;
mod tables;
mod vectors;

use blocks::block::{Block, Content, Kind};
use blocks::span::Span;

pub use evidence::{Evidence, Summary, forget_repeated};
pub use grouping::{Item, are_stacked};
pub use proof::{Drawings, Proof};
pub use structured::{Drawn, structured};

use crate::geom::{self, BBox, Size};
use crate::tables::annotations;

/// The points against a page, 0 to 100, for each kind of fault: broken
/// containers, fragments, collisions, and wrong groups or order.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Assessment {
    pub points: i32,
    pub domains: [i32; 4],
}

impl Assessment {
    fn new(domains: [i32; 4]) -> Self {
        let survived: f64 =
            domains.iter().filter(|v| **v > 0).fold(1.0, |all, v| all * (1.0 - f64::from(100.min(*v)) / 100.0));
        let points = (pyext::round0(100.0 * (1.0 - survived)) as i32).clamp(1, 100);
        Self { points: if domains.iter().any(|v| *v != 0) { points } else { 0 }, domains }
    }

    pub fn confidence(&self) -> f64 {
        f64::from(100 - self.points) / 100.0
    }
}

const CONTAINER: usize = 0;
pub const FRAGMENTS: usize = 1;
const COLLISIONS: usize = 2;
const GROUPING: usize = 3;

const STRONG: i32 = 60;

/// The text of a block. That of links is not in it.
fn text(block: &Block) -> String {
    match &block.content {
        Content::Plain(text) => text.clone(),
        Content::Spans(spans) => {
            let own = |span: &Span| match span {
                Span::Text { content, .. } | Span::Equation { content } | Span::Code { content } => {
                    Some(content.clone())
                }
                Span::Link { .. } => None,
            };
            spans.iter().filter_map(own).collect()
        }
        Content::Blocks(_) => String::new(),
    }
}

fn is_blank(text: &str) -> bool {
    pyext::strip(text).is_empty()
}

fn letters(text: &str) -> usize {
    text.chars().filter(|c| pyext::is_alpha(*c)).count()
}

/// Without any white space.
fn squeeze(text: &str) -> String {
    pyext::split_ws(text).collect()
}

fn lines(block: &Block) -> &[BBox] {
    block.hints.lines.as_deref().unwrap_or_default()
}

fn is_upright(block: &Block) -> bool {
    block.hints.angle == 0
}

fn bbox(block: &Block) -> Option<BBox> {
    geom::coerce(block.bbox?)
}

/// "Table 3 …" on a line of its own.
fn is_table_title(text: &str) -> bool {
    !text.strip_suffix('\n').unwrap_or(text).contains('\n') && annotations::starts_caption(text)
}

/// The kind, where a note in the middle of a page counts as text.
fn collision_kind(block: &Block) -> Kind {
    match bbox(block) {
        Some(b) if block.kind == Kind::PageFootnote && b[1] >= 0.15 && b[3] <= 0.85 => Kind::Text,
        _ => block.kind,
    }
}

/// From shares of the page to points.
fn scaled(b: &BBox, size: Size) -> BBox {
    [b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]]
}

fn is_crop(kind: Kind) -> bool {
    matches!(kind, Kind::Image | Kind::Chart)
}

fn has_script(block: &Block) -> bool {
    use blocks::span::Styles;
    block.spans().iter().any(|span| {
        matches!(span, Span::Text { styles, .. } if styles.has(Styles::SUBSCRIPT) || styles.has(Styles::SUPERSCRIPT))
    })
}

/// Judges a page by its blocks and, if there is any, by what the PDF shows.
pub fn assess(blocks: &[Block], known: Option<(&Evidence, &Proof)>) -> Assessment {
    let mut domains = [0; 4];
    let mut note = |domain: usize, points: i32| domains[domain] = i32::max(domains[domain], points);
    if let Some((evidence, proof)) = known {
        if evidence.text_is_lost(blocks) {
            note(CONTAINER, 60);
        }
        if evidence.table_is_picture(blocks) || evidence.misses_visual(blocks) {
            note(CONTAINER, 40);
        }
        if program::is_in_equation(blocks, &evidence.controls) {
            note(FRAGMENTS, 30);
        }
        debug_assert_eq!(evidence.size, proof.size);
    }
    note(CONTAINER, tables::structure(blocks));
    let (is_overlap, is_intrusion) = roles::margins(blocks);
    note(CONTAINER, if is_overlap { 25 } else { 0 });
    note(GROUPING, if is_intrusion { 25 } else { 0 });
    note(GROUPING, grouping::paragraphs(blocks));
    note(FRAGMENTS, roles::formulas(blocks));
    if roles::has_loose_grid(blocks) || fragments::has_region(blocks) {
        note(FRAGMENTS, STRONG);
    }
    note(FRAGMENTS, spatial::points(blocks));
    if domains[FRAGMENTS] < 40 && fragments::has_shattered_math(blocks) {
        domains[FRAGMENTS] = 40;
    }
    if domains[FRAGMENTS] < 20 && (overlaps::has_shattered_bands(blocks) || overlaps::has_split_equation(blocks)) {
        domains[FRAGMENTS] = 20;
    }
    let mut noted = None;
    if let Some((evidence, proof)) = known {
        judge_drawings(blocks, evidence, proof, &mut domains);
        if domains[CONTAINER] < 50 {
            let is_tall = |b: &Block| b.kind == Kind::Table && is_upright(b) && height_of(b) >= 0.08;
            if blocks.iter().any(is_tall) {
                domains[CONTAINER] = domains[CONTAINER].max(tables::lost_rows(blocks, proof));
            }
        }
        if domains[CONTAINER] < 35 && blocks.iter().any(images::may_hold_prose) {
            domains[CONTAINER] = domains[CONTAINER].max(images::absorbed_prose(blocks, proof));
        }
        if gutters::has_collapsed_columns(blocks, proof) {
            domains[GROUPING] = domains[GROUPING].max(30);
        }
        noted = conflicts::with_lines_of_notes(blocks, proof);
    }
    let mut note = |domain: usize, points: i32| domains[domain] = i32::max(domains[domain], points);
    let colliding = noted.as_deref().unwrap_or(blocks);
    note(COLLISIONS, if overlaps::has_equation_cluster(blocks) { 30 } else { 0 });
    note(COLLISIONS, conflicts::nested(colliding));
    note(COLLISIONS, overlaps::points(colliding));
    note(GROUPING, grouping::losses(blocks, known.map(|(_, proof)| proof)));
    if domains[GROUPING] < 9 {
        domains[GROUPING] = domains[GROUPING].max(grouping::displaced_notes(blocks));
    }
    Assessment::new(domains)
}

fn height_of(block: &Block) -> f64 {
    block.bbox.as_ref().map_or(0.0, |b| b[3] - b[1])
}

fn judge_drawings(blocks: &[Block], evidence: &Evidence, proof: &Proof, domains: &mut [i32; 4]) {
    let is_drawn = |rules: usize, paths: usize| {
        evidence.drawings.is_none_or(|summary| summary.rules >= rules || summary.visible_paths >= paths)
    };
    if domains[CONTAINER].max(domains[FRAGMENTS]) < 60
        && is_drawn(2, 3)
        && vectors::may_matter(blocks)
        && let Some(conflict) = vectors::conflict(blocks, proof)
    {
        let (domain, points) = match conflict {
            vectors::Conflict::Bonds => (FRAGMENTS, 12),
            vectors::Conflict::Matrix => (FRAGMENTS, 60),
            vectors::Conflict::Container => (CONTAINER, 60),
        };
        domains[domain] = domains[domain].max(points);
    }
    let is_large = |b: &Block| b.kind == Kind::Table && is_upright(b) && b.bbox.is_some_and(|b| geom::area(&b) >= 0.08);
    if domains[CONTAINER] < 60 && blocks.iter().any(is_large) {
        domains[CONTAINER] = domains[CONTAINER].max(conflicts::outside_rows(blocks, proof));
    }
    let are_texts = blocks.iter().filter(|b| matches!(b.kind, Kind::Text | Kind::ParagraphTitle)).count() >= 2;
    if domains[CONTAINER] < 50 && is_drawn(7, 6) && are_texts && vectors::has_unowned_grid(blocks, proof) {
        domains[CONTAINER] = 50;
    }
}

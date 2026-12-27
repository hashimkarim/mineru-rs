//! Which lines are titles: the port of `title_analysis`.

mod bands;
mod cjk;
mod lane;
mod page;
mod panels;
mod profile;
mod sections;
mod structure;

use std::collections::HashMap;

use docvortex_core::spatial;
use pyext::re;
use unicode_normalization::UnicodeNormalization;

pub use bands::{
    classify_appendix, classify_bilingual, classify_resets, classify_short_cjk, order_leading, protect_parallel_fields,
    protect_quotes, protect_sentences, restore_beside_images, restore_hanging, restore_wrapped,
};
pub use cjk::restore_bands;
pub use page::{Setting, caption_tails, classify};
pub use panels::classify_panels;
pub use profile::{Body, Styles};
pub use sections::{
    classify_body_height, classify_explicit, classify_numbered, classify_resets_in_text, demote_repeated_items,
    promote_document_title,
};
pub use structure::{classify_compact, classify_recurrent, classify_structural};

use crate::geom::{self, BBox};
use crate::lanes;
use crate::model::{Id, Item, Kind, Line, Lines};

/// Whether the line may still become a title.
fn is_open(line: &Line) -> bool {
    line.kind.is_none() && !line.cannot_be_title
}

fn is_title_or_open(line: &Line) -> bool {
    matches!(line.kind, None | Some(Kind::ParagraphTitle))
}

fn words(text: &str) -> usize {
    pyext::split_ws(text).count()
}

fn latin_words(text: &str) -> usize {
    re!(r"\b[A-Za-z]{2,}\b").count(text)
}

fn ideographs(text: &str) -> usize {
    re!(r"[\u3400-\u9fff]").count(text)
}

/// The text as sections are compared, in one form and with single spaces.
fn normal(text: &str) -> String {
    let text: String = text.nfkc().collect();
    pyext::strip(&re!(r"\s+").sub(" ", &text)).to_string()
}

/// Half the sum of the edges, as some rules of the reference take it.
fn half_sum(b: &BBox) -> f64 {
    0.5 * (b[0] + b[2])
}

fn hull_of(lines: &[&Line]) -> BBox {
    geom::hull(lines.iter().map(|l| &l.bbox)).unwrap_or_default()
}

/// The number for the next group of lines on the page.
fn next_group(lines: &Lines, ids: &[Id]) -> i64 {
    ids.iter().filter_map(|id| lines[*id].paragraph).max().unwrap_or(-1) + 1
}

/// Makes lines a title that later steps leave alone.
fn set_title(line: &mut Line, band: i64) {
    line.kind = Some(Kind::ParagraphTitle);
    line.is_structural_title = true;
    line.is_section_title = true;
    line.title_band = Some(band);
}

/// Makes lines one title and one paragraph.
fn set_band(lines: &mut Lines, all: &[Id], members: &[Id]) {
    let Some(band) = members.iter().map(|id| lines[*id].source).min() else { return };
    let group = next_group(lines, all);
    for id in members {
        let line = &mut lines[*id];
        set_title(line, band);
        line.paragraph = Some(group);
        line.cannot_be_title = false;
    }
}

fn is_inside(b: &BBox, containers: &[BBox]) -> bool {
    let (x, y) = (geom::center_x(b), geom::center_y(b));
    containers.iter().any(|c| c[0] <= x && x <= c[2] && c[1] <= y && y <= c[3])
}

/// Whether the line is as narrow as the label of a figure above or below it.
fn is_beside(b: &BBox, containers: &[BBox], height: f64) -> bool {
    containers.iter().any(|c| {
        geom::overlap_x(b, c) >= 0.35
            && b[2] - b[0] <= 0.8 * geom::width(c).max(0.1)
            && (b[1] - c[3]).max(c[1] - b[3]).max(0.0) <= 2.0 * height
    })
}

fn covers(a: &BBox, b: &BBox, least: f64) -> bool {
    geom::overlap_x(a, b) >= least && geom::overlap_y(a, b) >= least
}

type Gaps = HashMap<i64, (Option<f64>, Option<f64>)>;

/// The distances to the nearest rows above and below each line.
fn physical_gaps(lines: &Lines, items: &[Item]) -> Gaps {
    let record = |(i, item): (usize, &Item)| {
        let line = &lines[item.0];
        (i, line.row.map(|row| row as usize), item.1, lanes::scale(line, &item.1), line.has_restored_scripts)
    };
    let gaps = spatial::title_gaps(items.iter().enumerate().map(record).collect()).unwrap_or_default();
    items.iter().zip(gaps).map(|(item, gaps)| (lines[item.0].source, gaps)).collect()
}

/// Sorts by place, then by source.
fn sort_rows(lines: &Lines, items: &mut [Item]) {
    items.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(lines[a.0].source.cmp(&lines[b.0].source)));
}

/// Sorts lines from the top, then from the left.
fn by_place(lines: &Lines, ids: &[Id]) -> Vec<Id> {
    let mut sorted = ids.to_vec();
    sorted.sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox));
    sorted
}

/// The angles of the lines that pass the test, in order.
fn angles(lines: &Lines, ids: &[Id], test: impl Fn(&Line) -> bool) -> std::collections::BTreeSet<i32> {
    ids.iter().map(|id| &lines[*id]).filter(|l| test(l)).map(|l| l.angle).collect()
}

/// The median height of the lines.
fn usual_height(lines: &Lines, items: &[Item]) -> f64 {
    geom::median(items.iter().map(|item| lanes::row_scale(lines.row(item))))
}

/// The bounds of the body text that begins at a row, if it has several rows of
/// one width.
fn body_below(lines: &Lines, rows: &[Id], start: usize, em: f64) -> Option<BBox> {
    let mut members: Vec<(Id, BBox)> = Vec::new();
    for id in rows.iter().skip(start).take(20) {
        let line = &lines[*id];
        if !is_open(line) || line.paragraph.is_some() {
            break;
        }
        let count = members.len();
        if let Some((first, _)) = members.first()
            && line.font != lines[*first].font
        {
            break;
        }
        if let Some((last, bounds)) = members.last_mut() {
            if (geom::center_y(&line.bbox) - geom::center_y(&lines[*last].bbox)).abs() < 0.2 * em {
                *bounds = geom::union(bounds, &line.bbox);
                continue;
            }
            if line.bbox[1] - bounds[3] > 0.8 * em || count >= 5 {
                break;
            }
        }
        members.push((*id, line.bbox));
    }
    if members.len() < 2 {
        return None;
    }
    let bounds: Vec<BBox> = members.iter().map(|(_, b)| *b).collect();
    let widest = geom::largest(bounds.iter().map(geom::width))?;
    let wide: Vec<&BBox> = bounds.iter().filter(|b| geom::width(b) >= 0.8 * widest).collect();
    let median = |i: usize| geom::median(wide.iter().map(|b| b[i]));
    (wide.len() >= 2).then(|| [median(0), bounds[0][1], median(2), bounds[bounds.len() - 1][3]])
}

//! Filled shapes with labels in them, such as the boxes of a flow chart.

use std::collections::{BTreeSet, HashMap};

use pdfdoc::paths::PathInfo;

use super::strong;
use crate::captions;
use crate::geom::{self, BBox};
use crate::lanes;
use crate::model::{Kind, Line};
use crate::source::Source;
use crate::tables;

/// A group of such shapes that may be one figure.
#[derive(Clone, Debug)]
pub struct Region {
    pub bbox: BBox,
    /// Copies of its lines as they were found.
    pub members: Vec<Line>,
}

/// Filled shapes that have an outline.
fn faces(source: &Source, em: f64) -> Vec<BBox> {
    let mut outlines: HashMap<i32, Vec<BBox>> = HashMap::new();
    let mut fills: Vec<&PathInfo> = Vec::new();
    for path in &source.paths {
        let b = &path.bbox;
        if path.form_depth > 0
            || !path.rectangles.is_empty()
            || path.segments < 6
            || geom::width(b).min(geom::height(b)) < 2.0 * em
        {
            continue;
        }
        if path.filled {
            fills.push(path);
        } else if path.stroked {
            outlines.entry(path.segments).or_default().push(*b);
        }
    }
    if fills.len() < 4 {
        return Vec::new();
    }
    let compare = |a: &BBox, b: &BBox| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal);
    outlines.values_mut().for_each(|boxes| boxes.sort_by(compare));
    let tolerance = 0.15 * em;
    let face = |fill: &&PathInfo| {
        let b = fill.bbox;
        if fill.stroked {
            return Some(b);
        }
        let is_near = |o: &&BBox| b.iter().zip(o.iter()).all(|(x, y)| (x - y).abs() <= tolerance);
        let possible = outlines.get(&fill.segments)?;
        let mut possible = possible.iter().filter(|o| o[0] >= b[0] - tolerance && o[0] <= b[0] + tolerance);
        possible.find(is_near).map(|o| geom::union(&b, o))
    };
    fills.iter().filter_map(face).collect()
}

/// How many of the shapes have a label, and the lines in the box; `None` if a
/// line does not fit into one shape.
fn labels<'a>(bbox: &BBox, faces: &[BBox], lines: &[&'a Line]) -> Option<(usize, Vec<&'a Line>)> {
    let mut labelled = BTreeSet::new();
    let mut members = Vec::new();
    for line in lines.iter().filter(|l| geom::share_in(&l.bbox, bbox) > 0.08) {
        if !line.is_upright()
            || geom::width(&line.bbox) > 7.0 * lanes::scale(line, &line.bbox)
            || captions::is_caption(&line.text)
        {
            return None;
        }
        let holds = |i: &usize| geom::share_in(&line.bbox, &faces[*i]) >= 0.98;
        let owners: Vec<usize> = (0..faces.len()).filter(holds).collect();
        if owners.is_empty() {
            return None;
        }
        if owners.len() == 1 && line.text.chars().any(pyext::is_alpha) {
            labelled.insert(owners[0]);
        }
        members.push(*line);
    }
    Some((labelled.len(), members))
}

/// Whether the caption of a table stands right above.
fn is_captioned_table(bbox: &BBox, captions: &[BBox], occupied: &[BBox], em: f64) -> bool {
    captions.iter().any(|c| {
        if !(0.0..=3.0 * em).contains(&(bbox[1] - c[3])) || geom::overlap_x(bbox, c) < 0.65 {
            return false;
        }
        let gap = [bbox[0].max(c[0]), c[3], bbox[2].min(c[2]), bbox[1]];
        !occupied.iter().any(|b| geom::share_in(&gap, b) >= 0.3)
    })
}

pub(crate) fn labelled(
    source: &Source,
    lines: &[&Line],
    occupied: &[BBox],
    em: f64,
    all_lines: &[&Line],
    claimed: &BTreeSet<i64>,
) -> Vec<Region> {
    if source.paths.len() < 4 || lines.len() < 4 {
        return Vec::new();
    }
    let faces = faces(source, em);
    if faces.len() < 4 {
        return Vec::new();
    }
    let page = source.size[0] * source.size[1];
    let occupied: Vec<BBox> = occupied.iter().chain(&source.images).chain(&source.signatures).copied().collect();
    let own = source.lines();
    let captions: Vec<BBox> = tables::annotations::captions(&own, source.size, 0, em)
        .into_iter()
        .filter(|(line, _)| line.is_upright() && captions::is_caption(&line.text))
        .map(|(_, bbox)| bbox)
        .collect();
    let mut output = Vec::new();
    for group in strong::path_groups(&faces, em / 2.0) {
        let parts: Vec<BBox> = group.iter().map(|i| faces[*i]).collect();
        let Some(bbox) = geom::hull(&parts).filter(|_| parts.len() >= 4) else { continue };
        let overlaps = |i: usize| parts[i + 1..].iter().any(|b| geom::share_of_smaller(&parts[i], b) > 0.65);
        if geom::width(&bbox).min(geom::height(&bbox)) < 5.0 * em
            || geom::area(&bbox) > 0.28 * page
            || occupied.iter().any(|b| geom::share_of_smaller(&bbox, b) >= 0.25)
            || (0..parts.len()).any(overlaps)
            || is_captioned_table(&bbox, &captions, &occupied, em)
        {
            continue;
        }
        let enough = |count: usize| count as f64 >= (parts.len() as f64 / 2.0).max(4.0);
        if !labels(&bbox, &parts, lines).is_some_and(|(count, _)| enough(count)) {
            continue;
        }
        let Some((count, members)) = labels(&bbox, &parts, all_lines) else { continue };
        let is_free = |l: &&Line| {
            !claimed.contains(&l.source) && matches!(l.kind, None | Some(Kind::Header) | Some(Kind::Footer))
        };
        if enough(count) && members.iter().all(is_free) {
            let copy = |l: &Line| Line { chars: Vec::new(), ..l.clone() };
            output.push(Region { bbox, members: members.into_iter().map(copy).collect() });
        }
    }
    output
}

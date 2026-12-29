//! Drawn paths, and the straight lines in them.

use docvortex_pdfium::path_evidence::read_path_evidence_with_hypot;
use docvortex_pdfium::paths::{Subpath, read_subpaths};
use pdfium::{Page, sys};

use crate::geom::{BBox, Frame, Point};
use crate::objects::{MAX_DEPTH, Raw, addresses, walk_functions};

const MERGE_TOLERANCE: f64 = 2.0;
const MIN_LENGTH: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Orientation {
    Horizontal,
    Vertical,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Line {
    pub start: Point,
    pub end: Point,
    pub bbox: BBox,
    pub width: f64,
    pub orientation: Orientation,
}

#[derive(Clone, Debug, PartialEq)]
pub struct PathInfo {
    pub bbox: BBox,
    pub segments: i32,
    pub filled: bool,
    pub stroked: bool,
    pub form_depth: usize,
    pub source_index: usize,
    pub fill: Option<[u32; 4]>,
    /// The parts that are filled rectangles.
    pub rectangles: Vec<BBox>,
}

fn array((a, b, c, d): (f64, f64, f64, f64)) -> BBox {
    [a, b, c, d]
}

pub fn read(page: &Page, frame: &Frame) -> (Vec<Line>, Vec<PathInfo>) {
    let fns = page.fns();
    let mut functions = walk_functions(fns);
    functions.extend(addresses![fns;
        FPDFPath_CountSegments, FPDFPath_GetPathSegment, FPDFPathSegment_GetPoint, FPDFPathSegment_GetType,
        FPDFPathSegment_GetClose, FPDFPath_GetDrawMode, FPDFPageObj_GetStrokeColor, FPDFPageObj_GetStrokeWidth,
        FPDFPageObj_GetFillColor,
    ]);
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    let evidence = unsafe {
        read_path_evidence_with_hypot(
            functions,
            page.raw() as usize,
            frame.bbox,
            frame.rotation,
            MAX_DEPTH,
            true,
            true,
            pyext::hypot,
            |v| pyext::round_n(v, 3),
        )
    };
    let (lines, paths) = evidence.unwrap_or_default();
    let lines = lines.into_iter().map(|(start, end, bbox, width, orientation)| Line {
        start,
        end,
        bbox: array(bbox),
        width,
        orientation: if orientation == 0 { Orientation::Horizontal } else { Orientation::Vertical },
    });
    let paths = paths.into_iter().map(|p| PathInfo {
        bbox: array(p.0),
        segments: p.1,
        filled: p.2,
        stroked: p.3,
        form_depth: p.4,
        source_index: p.5,
        fill: p.6.map(|(r, g, b, a)| [r, g, b, a]),
        rectangles: p.7.into_iter().map(array).collect(),
    });
    (merge(lines.collect(), frame.size()), paths.collect())
}

/// The parts of a path in the coordinates of its object.
pub fn subpaths(fns: &sys::Fns, raw: Raw) -> Option<Vec<Subpath>> {
    let functions = addresses![fns;
        FPDFPath_CountSegments, FPDFPath_GetPathSegment, FPDFPathSegment_GetPoint, FPDFPathSegment_GetType,
        FPDFPathSegment_GetClose,
    ];
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    unsafe { read_subpaths(functions, raw as usize) }.ok()
}

impl Line {
    /// Where it lies across its direction.
    pub fn position(&self) -> f64 {
        if self.orientation == Orientation::Horizontal { self.start.1 } else { self.start.0 }
    }

    /// From where to where it goes.
    pub fn span(&self) -> (f64, f64) {
        if self.orientation == Orientation::Horizontal {
            (self.start.0, self.end.0)
        } else {
            (self.start.1, self.end.1)
        }
    }
}

/// A line between two points if it is as good as horizontal or vertical.
fn axis_line(start: Point, end: Point, width: f64, [page_width, page_height]: [f64; 2]) -> Option<Line> {
    let ((x0, y0), (x1, y1)) = (start, end);
    if ![x0, y0, x1, y1, width].iter().all(|v| v.is_finite()) {
        return None;
    }
    let (dx, dy) = ((x1 - x0).abs(), (y1 - y0).abs());
    if dx >= dy && dy <= f64::max(1.0, dx * 0.02) {
        let at = (y0 + y1) / 2.0;
        let (from, to) = (x0.min(x1).max(0.0), x0.max(x1).min(page_width));
        if at < 0.0 || at > page_height || to - from < MIN_LENGTH {
            return None;
        }
        let width = width.max(0.0).max(dy);
        let bbox = [from, (at - width / 2.0).max(0.0), to, (at + width / 2.0).min(page_height)];
        return Some(Line { start: (from, at), end: (to, at), bbox, width, orientation: Orientation::Horizontal });
    }
    if dy > dx && dx <= f64::max(1.0, dy * 0.02) {
        let at = (x0 + x1) / 2.0;
        let (from, to) = (y0.min(y1).max(0.0), y0.max(y1).min(page_height));
        if at < 0.0 || at > page_width || to - from < MIN_LENGTH {
            return None;
        }
        let width = width.max(0.0).max(dx);
        let bbox = [(at - width / 2.0).max(0.0), from, (at + width / 2.0).min(page_width), to];
        return Some(Line { start: (at, from), end: (at, to), bbox, width, orientation: Orientation::Vertical });
    }
    None
}

fn combine(lines: &[Line], size: [f64; 2]) -> Option<Line> {
    let lengths: Vec<f64> = lines.iter().map(|l| (l.span().1 - l.span().0).max(0.01)).collect();
    let max = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::NEG_INFINITY, f64::max);
    let min = |values: &mut dyn Iterator<Item = f64>| values.fold(f64::INFINITY, f64::min);
    let total = pyext::pysum(lengths.iter().copied());
    let at = pyext::pysum(lines.iter().zip(&lengths).map(|(l, length)| l.position() * length)) / total;
    let spread = max(&mut lines.iter().map(Line::position)) - min(&mut lines.iter().map(Line::position));
    let widest = max(&mut lines.iter().map(|l| l.width));
    let width = widest.max(spread + widest);
    let (from, to) = (min(&mut lines.iter().map(|l| l.span().0)), max(&mut lines.iter().map(|l| l.span().1)));
    match lines[0].orientation {
        Orientation::Horizontal => axis_line((from, at), (to, at), width, size),
        Orientation::Vertical => axis_line((at, from), (at, to), width, size),
    }
}

fn order(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}

fn merge_parallel(mut lines: Vec<Line>, size: [f64; 2]) -> Vec<Line> {
    lines.sort_by(|a, b| order(a.position(), b.position()).then(order(a.span().0, b.span().0)));
    let mut clusters: Vec<Vec<Line>> = Vec::new();
    let mut first = 0.0;
    for line in lines {
        match clusters.last_mut() {
            Some(cluster) if line.position() - first <= MERGE_TOLERANCE => cluster.push(line),
            _ => {
                first = line.position();
                clusters.push(vec![line]);
            }
        }
    }
    let mut merged = Vec::new();
    for mut cluster in clusters {
        cluster.sort_by(|a, b| order(a.span().0, b.span().0));
        let mut group: Vec<Line> = Vec::new();
        let mut end = f64::NEG_INFINITY;
        for line in cluster {
            let (from, to) = line.span();
            if !group.is_empty() && from > end + MERGE_TOLERANCE {
                merged.extend(combine(&group, size));
                group.clear();
                end = f64::NEG_INFINITY;
            }
            group.push(line);
            end = end.max(to);
        }
        merged.extend(combine(&group, size));
    }
    merged
}

/// Joins lines that continue each other or lie on top of each other.
fn merge(lines: Vec<Line>, size: [f64; 2]) -> Vec<Line> {
    let (horizontal, vertical) = lines.into_iter().partition(|l| l.orientation == Orientation::Horizontal);
    let mut merged = merge_parallel(horizontal, size);
    merged.extend(merge_parallel(vertical, size));
    merged.sort_by(|a, b| {
        order(a.bbox[1], b.bbox[1]).then(order(a.bbox[0], b.bbox[0])).then(a.orientation.cmp(&b.orientation))
    });
    merged
}

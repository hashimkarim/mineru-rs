//! Text that cannot be seen: outside its clip, transparent, or below an
//! opaque rectangle painted later.

use std::collections::HashSet;

use docvortex_core::rule_graphics::overpainted_addresses;
use docvortex_pdfium::objects::{OrderedObject, read_text_visibility_with_roots};
use pdfium::{PAGEOBJ_PATH, PAGEOBJ_TEXT, Page, sys};
use pdfobj::{Dict, File, Id, Object};

use crate::geom::{self, BBox, Frame, Point};
use crate::objects::{self, MAX_DEPTH, Member, addresses, walk_functions};
use crate::paths;
use crate::text::Visibility;

const LINE_TO: i32 = 0;
const MOVE_TO: i32 = 2;

type States = (Vec<TextState>, Vec<OrderedObject>, Vec<(usize, usize, BBox)>);
/// A text object, whether it is painted and its clip.
pub type TextState = (usize, bool, Option<BBox>);

fn states(page: &Page, frame: &Frame) -> Option<States> {
    let fns = page.fns();
    let mut functions = walk_functions(fns);
    functions.extend(addresses![fns;
        FPDFTextObj_GetTextRenderMode, FPDFPageObj_GetFillColor, FPDFPageObj_GetStrokeColor, FPDFPageObj_GetBounds,
        FPDFPath_CountSegments, FPDFPath_GetDrawMode,
    ]);
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    let read = unsafe {
        read_text_visibility_with_roots(functions, page.raw() as usize, frame.bbox, frame.rotation, MAX_DEPTH)
    };
    read.ok()
}

/// The state of every text object by itself.
pub fn text_states(page: &Page, frame: &Frame) -> Option<Vec<TextState>> {
    Some(states(page, frame)?.0)
}

/// The state of every text object, and whether some lie below rectangles that
/// may be transparent.
pub fn read(page: &Page, frame: &Frame, source: Option<(&File, &Dict)>) -> Option<(Visibility, bool)> {
    let fns = page.fns();
    let (records, roots, texts) = states(page, frame)?;
    let mut visibility: Visibility = records.iter().map(|(at, seen, clip)| (*at, (*seen, *clip))).collect();
    let roots: Vec<(usize, Member)> = roots.into_iter().map(|(order, object)| (order, object.into())).collect();
    let covers: Vec<(usize, BBox)> =
        roots.iter().filter_map(|(order, m)| opaque_rectangle(fns, m, frame).map(|b| (*order, b))).collect();
    let covered = if covers.is_empty() {
        HashSet::new()
    } else if visibility.len() == records.len() {
        overpainted_addresses(&texts, &covers).into_iter().collect::<HashSet<usize>>()
    } else {
        repeated(page, frame, &visibility)
    };
    if covered.is_empty() {
        return Some((visibility, false));
    }
    if !source.is_some_and(|(file, dict)| Paint { file, visited: HashSet::new() }.is_plain(dict, None)) {
        return Some((visibility, true));
    }
    for address in covered {
        if let Some(entry) = visibility.get_mut(&address) {
            entry.0 = false;
        }
    }
    Some((visibility, false))
}

/// The same for a page that paints a form with text more than once.
fn repeated(page: &Page, frame: &Frame, visibility: &Visibility) -> HashSet<usize> {
    let fns = page.fns();
    let (mut texts, mut covers) = (Vec::new(), Vec::new());
    for (order, member) in objects::members(page, -1).into_iter().enumerate() {
        let address = member.raw as usize;
        // SAFETY: the object belongs to a page that is open.
        if unsafe { (fns.FPDFPageObj_GetType)(member.raw) } != PAGEOBJ_TEXT {
            covers.extend(opaque_rectangle(fns, &member, frame).map(|b| (order, b)));
        } else if visibility.get(&address).is_some_and(|v| v.0)
            && let Some(bounds) = objects::object_bounds(fns, member.raw)
        {
            let seen = geom::turned(bounds, |p| frame.point(geom::apply(p, &member.parent)));
            texts.push((order, address, seen));
        }
    }
    overpainted_addresses(&texts, &covers).into_iter().collect()
}

fn rounded((x, y): Point) -> [f64; 2] {
    // Adding zero makes the two zeros the same.
    [pyext::round_n(x, 3) + 0.0, pyext::round_n(y, 3) + 0.0]
}

/// The four corners of a box, each at least once and nothing else.
fn is_box(points: &[[f64; 2]]) -> bool {
    let distinct = |i: usize| {
        let mut values: Vec<f64> = points.iter().map(|p| p[i]).collect();
        values.sort_by(f64::total_cmp);
        values.dedup();
        values
    };
    let (xs, ys) = (distinct(0), distinct(1));
    xs.len() == 2 && ys.len() == 2 && xs.iter().all(|x| ys.iter().all(|y| points.contains(&[*x, *y])))
}

fn has_box_clip(fns: &sys::Fns, member: &Member) -> bool {
    // SAFETY: the object belongs to a page that is open, and so do its clips. An index
    // that they do not have gives an error.
    unsafe {
        let clip = (fns.FPDFPageObj_GetClipPath)(member.raw);
        let count = if clip.is_null() { 0 } else { (fns.FPDFClipPath_CountPaths)(clip) };
        (0..count).all(|path| {
            let mut points = Vec::new();
            for index in 0..(fns.FPDFClipPath_CountPathSegments)(clip, path) {
                let segment = (fns.FPDFClipPath_GetPathSegment)(clip, path, index);
                if !matches!((fns.FPDFPathSegment_GetType)(segment), LINE_TO | MOVE_TO) {
                    return false;
                }
                let Some(point) = objects::segment_point(fns, segment) else { return false };
                points.push(rounded(point));
            }
            let next = points.iter().cycle().skip(1);
            is_box(&points) && points.iter().zip(next).all(|(a, b)| a[0] == b[0] || a[1] == b[1])
        })
    }
}

/// The box that a path fills, if it is one.
fn filled_box(points: &[Point], lines: &[(usize, usize)]) -> Option<BBox> {
    if !matches!(points.len(), 4 | 5) || !matches!(lines.len(), 3 | 4) || !geom::finite(points) {
        return None;
    }
    let bbox = geom::solid(geom::bounds(points.iter().copied()))?;
    let near: Vec<[f64; 2]> = points.iter().map(|p| rounded(*p)).collect();
    let straight = |(a, b): &(usize, usize)| {
        (points[*a].0 - points[*b].0).abs() <= 0.001 || (points[*a].1 - points[*b].1).abs() <= 0.001
    };
    (is_box(&near) && lines.iter().all(straight)).then_some(bbox)
}

fn opaque_rectangle(fns: &sys::Fns, member: &Member, frame: &Frame) -> Option<BBox> {
    let (mut fill, mut stroke, mut color) = (0, 0, [0u32; 4]);
    let [r, g, b, a] = &mut color;
    // SAFETY: the path belongs to a page that is open. A segment that it does not have
    // gives null.
    let is_filled = unsafe {
        member.depth == 0
            && (fns.FPDFPageObj_GetType)(member.raw) == PAGEOBJ_PATH
            && matches!((fns.FPDFPath_CountSegments)(member.raw), 4 | 5)
            && (fns.FPDFPath_GetDrawMode)(member.raw, &mut fill, &mut stroke) != 0
            && fill != 0
            && (fns.FPDFPageObj_GetFillColor)(member.raw, r, g, b, a) != 0
            && color[3] == 255
    };
    if !is_filled || !has_box_clip(fns, member) {
        return None;
    }
    let parts = paths::subpaths(fns, member.raw)?;
    let [part] = &parts[..] else { return None };
    if !part.closed {
        return None;
    }
    let points: Vec<Point> = part.points.iter().map(|p| frame.point(geom::apply(*p, &member.matrix))).collect();
    objects::clipped(filled_box(&points, &part.lines)?, member.clip, frame)
}

struct Paint<'a> {
    file: &'a File,
    visited: HashSet<Id>,
}

impl Paint<'_> {
    /// Nothing the node paints is transparent or mixed with what is below.
    fn is_plain(&mut self, node: &Dict, id: Option<Id>) -> bool {
        let file = self.file;
        if id.is_some_and(|id| !self.visited.insert(id)) {
            return true;
        }
        if file.get(node, "Group").is_some_and(|g| g.dict().is_some_and(|d| !d.0.is_empty())) {
            return false;
        }
        let resources = file.get_dict(node, "Resources").unwrap_or_default();
        for (_, state) in file.get_dict(&resources, "ExtGState").unwrap_or_default().0 {
            let state = file.resolve(&state);
            let Some(state) = state.dict() else { return false };
            let is = |key: &str, test: &dyn Fn(&Object) -> bool| state.raw(key).is_none_or(test);
            let off = |o: &Object| matches!(o, Object::Bool(false) | Object::Null) || o.number() == Some(0.0);
            let full = |o: &Object| o.number() == Some(1.0);
            let plain = is("BM", &|o| o.is_name("Normal"))
                && is("SMask", &|o| o.is_name("None"))
                && is("ca", &full)
                && is("CA", &full)
                && is("OP", &off)
                && is("op", &off);
            if !plain {
                return false;
            }
        }
        file.get_dict(&resources, "XObject").unwrap_or_default().0.iter().all(|(_, reference)| {
            let id = if let Object::Ref(id) = reference { Some(*id) } else { None };
            let object = file.resolve(reference);
            let Some(form) = object.dict() else { return false };
            !file.get(form, "Subtype").is_some_and(|s| s.is_name("Form")) || self.is_plain(form, id)
        })
    }
}

//! The objects of a page with their matrices and clips, forms opened up.

use std::collections::HashMap;
use std::ffi::{c_int, c_void};

use docvortex_pdfium::objects::{Object, read_objects, read_objects_from};
use pdfium::{PAGEOBJ_FORM, Page, sys};

use crate::geom::{self, BBox, Frame, IDENTITY, Matrix, Point};

pub type Raw = *mut c_void;

/// Forms in forms are followed this deep.
pub const MAX_DEPTH: usize = 15;

macro_rules! addresses {
    ($fns:expr; $($name:ident),* $(,)?) => { vec![$($fns.$name as usize),*] };
}
pub(crate) use addresses;

#[derive(Clone, Debug)]
pub struct Member {
    pub raw: Raw,
    /// To the page.
    pub matrix: Matrix,
    /// That of the form it is in.
    pub parent: Matrix,
    pub depth: usize,
    pub clip: Option<BBox>,
}

impl From<Object> for Member {
    fn from((raw, matrix, parent, depth, clip): Object) -> Self {
        Self { raw: raw as Raw, matrix, parent, depth, clip }
    }
}

impl Member {
    /// Upright, and neither turned over nor in a form.
    pub fn is_plain(&self) -> bool {
        let [a, b, c, d, ..] = self.matrix;
        self.depth == 0 && a > 0.0 && d > 0.0 && b.abs().max(c.abs()) <= 1e-6
    }
}

pub(crate) fn walk_functions(fns: &sys::Fns) -> Vec<usize> {
    addresses![fns;
        FPDFPage_CountObjects, FPDFPage_GetObject, FPDFFormObj_CountObjects, FPDFFormObj_GetObject,
        FPDFPageObj_GetMatrix, FPDFPageObj_GetType, FPDFPageObj_GetClipPath, FPDFClipPath_CountPaths,
        FPDFClipPath_CountPathSegments, FPDFClipPath_GetPathSegment, FPDFPathSegment_GetPoint,
    ]
}

/// The objects of one kind, or all with -1, in the order they are painted.
pub fn members(page: &Page, kind: i32) -> Vec<Member> {
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    let found = unsafe { read_objects(walk_functions(page.fns()), page.raw() as usize, kind, MAX_DEPTH) };
    found.unwrap_or_default().into_iter().map(Member::from).collect()
}

pub fn matrix(fns: &sys::Fns, raw: Raw) -> Option<Matrix> {
    let mut m = sys::Matrix { a: 0.0, b: 0.0, c: 0.0, d: 0.0, e: 0.0, f: 0.0 };
    // SAFETY: the object belongs to a page that is open.
    let found = !raw.is_null() && unsafe { (fns.FPDFPageObj_GetMatrix)(raw, &mut m) } != 0;
    found.then(|| [m.a, m.b, m.c, m.d, m.e, m.f].map(f64::from))
}

/// The box PDFium gives for an object, in the coordinates of its container.
pub fn object_bounds(fns: &sys::Fns, raw: Raw) -> Option<BBox> {
    let mut v = [0f32; 4];
    let [l, b, r, t] = &mut v;
    // SAFETY: the object belongs to a page that is open.
    (unsafe { (fns.FPDFPageObj_GetBounds)(raw, l, b, r, t) } != 0).then(|| v.map(f64::from))
}

pub fn segment_point(fns: &sys::Fns, segment: Raw) -> Option<Point> {
    let (mut x, mut y) = (0f32, 0f32);
    // SAFETY: the path belongs to a page that is open. A segment that it does not have
    // gives null.
    (unsafe { (fns.FPDFPathSegment_GetPoint)(segment, &mut x, &mut y) } != 0).then(|| (f64::from(x), f64::from(y)))
}

/// What the object's own clip leaves of `inherited`, on the page.
pub fn clip_bounds(fns: &sys::Fns, raw: Raw, parent: &Matrix, inherited: Option<BBox>) -> Option<BBox> {
    let mut result = inherited;
    // SAFETY: the object belongs to a page that is open, and so do its clips. An index
    // that they do not have gives an error.
    unsafe {
        let clip = (fns.FPDFPageObj_GetClipPath)(raw);
        let count = if clip.is_null() { 0 } else { (fns.FPDFClipPath_CountPaths)(clip) };
        for path in 0..count {
            let points: Vec<Point> = (0..(fns.FPDFClipPath_CountPathSegments)(clip, path))
                .filter_map(|i| segment_point(fns, (fns.FPDFClipPath_GetPathSegment)(clip, path, i)))
                .map(|p| geom::apply(p, parent))
                .collect();
            if !points.is_empty() && geom::finite(&points) {
                let bounds = geom::bounds(points);
                result = Some(result.map_or(bounds, |r| geom::intersect(bounds, r)));
            }
        }
    }
    result
}

/// What is visible of a visual box inside a clip.
pub fn clipped(bbox: BBox, clip: Option<BBox>, frame: &Frame) -> Option<BBox> {
    let Some(clip) = clip else { return geom::solid(bbox) };
    geom::solid(clip)?;
    geom::solid(geom::intersect(bbox, frame.visual(clip)))
}

/// Where an image with this matrix is seen on the page.
pub fn image_box(matrix: &Matrix, frame: &Frame) -> Option<BBox> {
    let points = geom::corners([0.0, 0.0, 1.0, 1.0]).map(|p| frame.point(geom::apply(p, matrix)));
    if !geom::finite(&points) {
        return None;
    }
    frame.clamp(geom::bounds(points))
}

/// How far the visible contents of the page's forms reach, by form.
pub type Extents = HashMap<usize, Option<BBox>>;

/// The box around what a form shows, or `None` if nothing in it is clipped.
fn form_extent(page: &Page, raw: Raw, frame: &Frame) -> Option<BBox> {
    let fns = page.fns();
    let own = matrix(fns, raw)?;
    let root = (true, own, 1, clip_bounds(fns, raw, &IDENTITY, None));
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    let members = unsafe { read_objects_from(walk_functions(fns), raw as usize, -1, MAX_DEPTH, root) };
    let members: Vec<Member> = members.unwrap_or_default().into_iter().map(Member::from).collect();
    if members.iter().all(|m| m.clip.is_none()) {
        return None;
    }
    let boxes: Vec<BBox> = members
        .iter()
        .filter_map(|member| {
            let bounds = geom::turned(object_bounds(fns, member.raw)?, |p| geom::apply(p, &member.parent));
            let bounds = member.clip.map_or(bounds, |clip| geom::intersect(bounds, clip));
            geom::solid(bounds).map(|b| frame.visual(b))
        })
        .collect();
    if boxes.is_empty() {
        return Some([0.0; 4]);
    }
    Some(geom::bounds(boxes.iter().flat_map(|b| [(b[0], b[1]), (b[2], b[3])])))
}

pub fn shared_extent(page: &Page, raw: Raw, frame: &Frame, extents: &mut Extents) -> Option<BBox> {
    *extents.entry(raw as usize).or_insert_with(|| form_extent(page, raw, frame))
}

/// Where the forms that the page itself holds are seen.
pub fn form_boxes(page: &Page, frame: &Frame, extents: &mut Extents) -> Vec<BBox> {
    let fns = page.fns();
    let mut boxes = Vec::new();
    // SAFETY: the page is open, and so are the forms on it. An index that they do not
    // have gives null.
    for index in 0..unsafe { (fns.FPDFPage_CountObjects)(page.raw()) } {
        // SAFETY: the page is open, and so are the forms on it. An index that they do not
        // have gives null.
        let raw = unsafe { (fns.FPDFPage_GetObject)(page.raw(), index) };
        // SAFETY: the object belongs to a page that is open.
        if raw.is_null() || unsafe { (fns.FPDFPageObj_GetType)(raw) } != PAGEOBJ_FORM {
            continue;
        }
        let seen = object_bounds(fns, raw).filter(|b| b.iter().all(|v| v.is_finite()));
        let seen = seen.and_then(|b| frame.clamp(frame.visual(b)));
        let extent = shared_extent(page, raw, frame, extents);
        let seen = match (seen, extent) {
            (Some(seen), Some(extent)) => geom::solid(geom::intersect(seen, extent)),
            _ => seen,
        };
        boxes.extend(seen);
    }
    boxes.sort_by(geom::reading_order);
    boxes
}

/// Objects switched off for as long as this lives.
pub struct Hidden<'a> {
    page: &'a Page,
    changed: Vec<Raw>,
}

pub fn is_active(page: &Page, raw: Raw) -> bool {
    let mut active: c_int = 0;
    // SAFETY: the object belongs to a page that is open.
    unsafe { (page.fns().FPDFPageObj_GetIsActive)(raw, &mut active) != 0 && active != 0 }
}

/// `None` if PDFium does not allow it.
pub fn hide(page: &Page, objects: impl IntoIterator<Item = Raw>) -> Option<Hidden<'_>> {
    let mut hidden = Hidden { page, changed: Vec::new() };
    for raw in objects {
        let mut active: c_int = 0;
        // SAFETY: the object belongs to a page that is open.
        if unsafe { (page.fns().FPDFPageObj_GetIsActive)(raw, &mut active) } == 0 {
            return None;
        }
        if active == 0 {
            continue;
        }
        // SAFETY: the object belongs to a page that is open.
        if unsafe { (page.fns().FPDFPageObj_SetIsActive)(raw, 0) } == 0 {
            return None;
        }
        hidden.changed.push(raw);
    }
    Some(hidden)
}

impl Drop for Hidden<'_> {
    fn drop(&mut self) {
        for &raw in &self.changed {
            // SAFETY: the object belongs to a page that is open.
            unsafe { (self.page.fns().FPDFPageObj_SetIsActive)(raw, 1) };
        }
    }
}

//! What is drawn on a page besides its text.

use std::ffi::{c_int, c_uint, c_void};
use std::ptr::null_mut;

use crate::sys::Matrix;
use crate::{PAGEOBJ_FORM, PAGEOBJ_TEXT, Page, Result};

const PAGEOBJ_PATH: i32 = 2;
const PAGEOBJ_IMAGE: i32 = 3;
const CURVE: c_int = 1;
const MOVE: c_int = 2;
/// Forms inside forms are followed this far.
const MAX_DEPTH: usize = 12;
/// How much of a long path is looked at.
const MAX_SEGMENTS: c_int = 400;

type Rect = [f64; 4];

/// An image, a path or a shading.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    /// `(left, top, right, bottom)` of the visible part in points, on the page
    /// as it is shown.
    pub bbox: Rect,
    pub is_image: bool,
    /// Red, green, blue and opacity.
    pub fill: Option<[u8; 4]>,
    pub stroke: Option<[u8; 4]>,
    /// Whether a path has curves or lines that are not level or upright.
    pub is_slanted: bool,
    /// Whether a path is a line with bends, as between the boxes of a chart.
    pub is_connector: bool,
    /// For an image, how many texts are drawn after it: those that can be
    /// seen, and the others.
    pub texts_after: [usize; 2],
}

/// How a text is drawn that cannot be seen, as over a scan.
const INVISIBLE: c_int = 3;

const IDENTITY: Matrix = Matrix { a: 1.0, b: 0.0, c: 0.0, d: 1.0, e: 0.0, f: 0.0 };

/// The matrix that applies `inner` first.
fn combine(inner: &Matrix, outer: &Matrix) -> Matrix {
    Matrix {
        a: inner.a * outer.a + inner.b * outer.c,
        b: inner.a * outer.b + inner.b * outer.d,
        c: inner.c * outer.a + inner.d * outer.c,
        d: inner.c * outer.b + inner.d * outer.d,
        e: inner.e * outer.a + inner.f * outer.c + outer.e,
        f: inner.e * outer.b + inner.f * outer.d + outer.f,
    }
}

fn hull(points: impl Iterator<Item = (f64, f64)>) -> Option<Rect> {
    points.map(|(x, y)| [x, y, x, y]).reduce(|a, b| [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])])
}

fn corners(r: Rect) -> [(f64, f64); 4] {
    [(r[0], r[1]), (r[2], r[1]), (r[2], r[3]), (r[0], r[3])]
}

fn transform(r: Rect, m: &Matrix) -> Rect {
    let m = [m.a, m.b, m.c, m.d, m.e, m.f].map(f64::from);
    let place = |(x, y)| (m[0] * x + m[2] * y + m[4], m[1] * x + m[3] * y + m[5]);
    hull(corners(r).into_iter().map(place)).unwrap_or(r)
}

fn overlap(a: Rect, b: Rect) -> Option<Rect> {
    let r = [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])];
    (r[0] <= r[2] && r[1] <= r[3]).then_some(r)
}

impl Page {
    /// The marks in the order they are drawn.
    pub fn marks(&self) -> Result<Vec<Mark>> {
        let mut out = Vec::new();
        let bbox = self.bbox()?;
        self.collect_marks(null_mut(), 0, &IDENTITY, bbox, &mut out);
        Ok(out)
    }

    /// From the coordinates of the file to those of the page as shown.
    fn show(&self, r: Rect) -> Rect {
        const FINE: f64 = 16.0;
        let size = [self.width(), self.height()].map(|v| (f64::from(v) * FINE).round() as i32);
        let place = |(x, y)| {
            let (x, y) = self.to_device((size[0], size[1]), x, y);
            (f64::from(x) / FINE, f64::from(y) / FINE)
        };
        hull(corners(r).into_iter().map(place)).unwrap_or(r)
    }

    fn collect_marks(&self, form: *mut c_void, depth: usize, matrix: &Matrix, visible: Rect, out: &mut Vec<Mark>) {
        let fns = self.fns();
        // SAFETY: the objects belong to the page, which stays open meanwhile.
        unsafe {
            let count = if form.is_null() {
                (fns.FPDFPage_CountObjects)(self.0.raw)
            } else {
                (fns.FPDFFormObj_CountObjects)(form)
            };
            for i in 0..count {
                let raw = if form.is_null() {
                    (fns.FPDFPage_GetObject)(self.0.raw, i)
                } else {
                    (fns.FPDFFormObj_GetObject)(form, i as _)
                };
                if raw.is_null() {
                    continue;
                }
                let kind = (fns.FPDFPageObj_GetType)(raw);
                if kind == PAGEOBJ_TEXT {
                    let is_hidden = (fns.FPDFTextObj_GetTextRenderMode)(raw) == INVISIBLE;
                    out.iter_mut().filter(|m| m.is_image).for_each(|m| m.texts_after[usize::from(is_hidden)] += 1);
                    continue;
                }
                let Some(visible) = self.clip(raw, matrix, visible) else { continue };
                if kind == PAGEOBJ_FORM {
                    let mut own = IDENTITY;
                    if depth < MAX_DEPTH && (fns.FPDFPageObj_GetMatrix)(raw, &mut own) != 0 {
                        self.collect_marks(raw, depth + 1, &combine(&own, matrix), visible, out);
                    }
                    continue;
                }
                let (mut l, mut b, mut r, mut t) = (0.0, 0.0, 0.0, 0.0);
                if (fns.FPDFPageObj_GetBounds)(raw, &mut l, &mut b, &mut r, &mut t) == 0 {
                    continue;
                }
                let bounds = transform([l, b, r, t].map(f64::from), matrix);
                let Some(bounds) = overlap(bounds, visible) else { continue };
                let (mut fill, mut stroke, mut is_slanted) = (None, None, false);
                let mut is_connector = false;
                if kind == PAGEOBJ_PATH {
                    let (mut fills, mut strokes) = (0, 0);
                    (fns.FPDFPath_GetDrawMode)(raw, &mut fills, &mut strokes);
                    let color = |get: unsafe extern "C" fn(
                        *mut c_void,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                        *mut c_uint,
                    ) -> c_int| {
                        let mut c: [c_uint; 4] = [0, 0, 0, 255];
                        let [r, g, b, a] = &mut c;
                        get(raw, r, g, b, a);
                        c.map(|v| v as u8)
                    };
                    fill = (fills != 0).then(|| color(fns.FPDFPageObj_GetFillColor));
                    stroke = (strokes != 0).then(|| color(fns.FPDFPageObj_GetStrokeColor));
                    if fill.is_none() && stroke.is_none() {
                        continue;
                    }
                    is_slanted = self.is_slanted(raw);
                    is_connector = fill.is_none() && !is_slanted && self.is_bent_line(raw);
                }
                if !matches!(kind, PAGEOBJ_PATH | PAGEOBJ_IMAGE) {
                    // A shading; its colours do not matter here.
                    fill = Some([128, 128, 128, 255]);
                }
                let is_simple = kind == PAGEOBJ_PATH && fill.is_some() && !is_slanted;
                let parts = if is_simple { self.parts(raw) } else { Vec::new() };
                if parts.len() > 1 {
                    // The bars of a chart may be one path.
                    let mut own = IDENTITY;
                    (fns.FPDFPageObj_GetMatrix)(raw, &mut own);
                    let own = combine(&own, matrix);
                    let boxes = parts.iter().filter_map(|b| overlap(transform(*b, &own), visible));
                    let part = |b| Mark {
                        bbox: self.show(b),
                        is_image: false,
                        fill,
                        stroke,
                        is_slanted,
                        is_connector,
                        texts_after: [0; 2],
                    };
                    out.extend(boxes.map(part));
                    continue;
                }
                out.push(Mark {
                    bbox: self.show(bounds),
                    is_image: kind == PAGEOBJ_IMAGE,
                    fill,
                    stroke,
                    is_slanted,
                    is_connector,
                    texts_after: [0; 2],
                });
            }
        }
    }

    /// What an object's clip leaves of the visible part.
    unsafe fn clip(&self, raw: *mut c_void, matrix: &Matrix, visible: Rect) -> Option<Rect> {
        let fns = self.fns();
        let mut visible = visible;
        // SAFETY: the object belongs to a page that is open, and so do its clips. An index
        // that they do not have gives an error.
        unsafe {
            let clip = (fns.FPDFPageObj_GetClipPath)(raw);
            if clip.is_null() {
                return Some(visible);
            }
            for path in 0..(fns.FPDFClipPath_CountPaths)(clip) {
                let count = (fns.FPDFClipPath_CountPathSegments)(clip, path);
                if !(1..=MAX_SEGMENTS).contains(&count) {
                    continue;
                }
                let points = (0..count).filter_map(|i| self.point((fns.FPDFClipPath_GetPathSegment)(clip, path, i)));
                let Some(bounds) = hull(points) else { continue };
                visible = overlap(transform(bounds, matrix), visible)?;
            }
        }
        Some(visible)
    }

    unsafe fn point(&self, segment: *mut c_void) -> Option<(f64, f64)> {
        let (mut x, mut y) = (0.0, 0.0);
        let is_known =
            // SAFETY: the path belongs to a page that is open. A segment that it does not have
            // gives null.
            !segment.is_null() && unsafe { (self.fns().FPDFPathSegment_GetPoint)(segment, &mut x, &mut y) } != 0;
        is_known.then_some((f64::from(x), f64::from(y)))
    }

    /// The boxes of the closed figures that a path consists of.
    unsafe fn parts(&self, path: *mut c_void) -> Vec<Rect> {
        let fns = self.fns();
        let mut parts: Vec<Vec<(f64, f64)>> = Vec::new();
        // SAFETY: the path belongs to a page that is open. A segment that it does not have
        // gives null.
        unsafe {
            let count = (fns.FPDFPath_CountSegments)(path);
            if count > MAX_SEGMENTS {
                return Vec::new();
            }
            for i in 0..count {
                let segment = (fns.FPDFPath_GetPathSegment)(path, i);
                let Some(point) = self.point(segment) else { continue };
                if (fns.FPDFPathSegment_GetType)(segment) == MOVE {
                    parts.push(Vec::new());
                }
                if let Some(part) = parts.last_mut() {
                    part.push(point);
                }
            }
        }
        // A move at the end draws nothing.
        parts.retain(|p| p.len() > 1);
        parts.into_iter().filter_map(|p| hull(p.into_iter())).collect()
    }

    /// One line of three or four parts whose ends lie apart in both directions.
    unsafe fn is_bent_line(&self, path: *mut c_void) -> bool {
        let fns = self.fns();
        // SAFETY: the path belongs to a page that is open. A segment that it does not have
        // gives null.
        unsafe {
            let count = (fns.FPDFPath_CountSegments)(path);
            if !(3..=6).contains(&count) {
                return false;
            }
            let segments: Vec<_> = (0..count).map(|i| (fns.FPDFPath_GetPathSegment)(path, i)).collect();
            let moves = segments.iter().filter(|s| !s.is_null() && (fns.FPDFPathSegment_GetType)(**s) == MOVE).count();
            let points: Vec<_> = segments.iter().filter_map(|s| self.point(*s)).collect();
            let (Some(first), Some(last)) = (points.first(), points.last()) else { return false };
            moves == 1 && (first.0 - last.0).abs() > 1.0 && (first.1 - last.1).abs() > 1.0
        }
    }

    /// Whether curves and slanted lines are a good part of a path. The round
    /// corners of a box are not.
    unsafe fn is_slanted(&self, path: *mut c_void) -> bool {
        let fns = self.fns();
        // So many slanted lines are a curve, however steep the rest of it is.
        const MANY: usize = 50;
        let (mut slanted, mut all, mut lines) = (0.0, 0.0, 0);
        // SAFETY: the path belongs to a page that is open. A segment that it does not have
        // gives null.
        unsafe {
            let count = (fns.FPDFPath_CountSegments)(path).min(MAX_SEGMENTS);
            let mut last: Option<(f64, f64)> = None;
            for i in 0..count {
                let segment = (fns.FPDFPath_GetPathSegment)(path, i);
                let Some(point) = self.point(segment) else { continue };
                let kind = (fns.FPDFPathSegment_GetType)(segment);
                if let Some(last) = last.filter(|_| kind != MOVE) {
                    let (dx, dy) = ((point.0 - last.0).abs(), (point.1 - last.1).abs());
                    all += dx + dy;
                    if kind == CURVE || dx.min(dy) > 0.02 * dx.max(dy) && dx.min(dy) > 0.01 {
                        slanted += dx + dy;
                        lines += usize::from(kind != CURVE);
                    }
                }
                last = Some(point);
            }
        }
        slanted > 0.35 * all || lines >= MANY
    }
}

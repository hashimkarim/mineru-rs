//! Grows and joins polygons with Clipper 6.4.2, the library inside of pyclipper.

use std::ffi::{c_int, c_void};

pub type Polygon = Vec<[i64; 2]>;

unsafe extern "C" {
    fn clipper_grow(
        points: *const i64,
        count: usize,
        delta: f64,
        each: extern "C" fn(*mut c_void, *const i64, usize),
        target: *mut c_void,
    );
    fn clipper_union(
        points: *const i64,
        counts: *const usize,
        count: usize,
        is_non_zero: c_int,
        each: extern "C" fn(*mut c_void, *const i64, usize, c_int),
        target: *mut c_void,
    ) -> c_int;
    fn clipper_stroke(
        points: *const i64,
        count: usize,
        join: c_int,
        end: c_int,
        miter_limit: f64,
        precision: f64,
        delta: f64,
        each: extern "C" fn(*mut c_void, *const i64, usize, c_int),
        target: *mut c_void,
    ) -> c_int;
}

extern "C" fn collect(target: *mut c_void, points: *const i64, count: usize) {
    // SAFETY: `target` is the vector that `grow` passes, and the points are
    // valid during the call.
    let (out, flat) = unsafe { (&mut *target.cast::<Vec<Polygon>>(), std::slice::from_raw_parts(points, count * 2)) };
    out.push(flat.as_chunks::<2>().0.to_vec());
}

/// The outlines of a closed polygon made larger by `distance` on all sides,
/// with round corners.
pub fn grow(polygon: &[[i64; 2]], distance: f64) -> Vec<Polygon> {
    let mut out: Vec<Polygon> = Vec::new();
    // SAFETY: the library reads the points and calls back only before it returns.
    unsafe {
        clipper_grow(polygon.as_ptr().cast(), polygon.len(), distance, collect, (&raw mut out).cast());
    }
    out
}

/// Part of a shape: what is inside of it is added or, if it is a hole, removed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Ring {
    pub points: Polygon,
    pub is_hole: bool,
}

extern "C" fn collect_ring(target: *mut c_void, points: *const i64, count: usize, is_hole: c_int) {
    // SAFETY: as in `collect`; an empty ring has no points to look at.
    let out = unsafe { &mut *target.cast::<Vec<Ring>>() };
    // SAFETY: Clipper gives as many points, of two numbers each, as it says.
    let flat = if count == 0 { &[] } else { unsafe { std::slice::from_raw_parts(points, count * 2) } };
    out.push(Ring { points: flat.as_chunks::<2>().0.to_vec(), is_hole: is_hole != 0 });
}

/// What closed polygons cover together: each ring comes before those inside
/// of it. With `is_non_zero`, polygons in one direction do not cancel out.
/// `None` if they have no area or too large numbers.
pub fn union(polygons: &[Polygon], is_non_zero: bool) -> Option<Vec<Ring>> {
    let counts: Vec<usize> = polygons.iter().map(Vec::len).collect();
    let points = polygons.concat();
    let mut out: Vec<Ring> = Vec::new();
    // SAFETY: the library reads the points and calls back only before it returns.
    let is_done = unsafe {
        let target = (&raw mut out).cast();
        clipper_union(points.as_ptr().cast(), counts.as_ptr(), counts.len(), is_non_zero.into(), collect_ring, target)
    };
    (is_done != 0).then_some(out)
}

/// Clipper's names for the corners of a wide line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Join {
    Square = 0,
    Round = 1,
    Miter = 2,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    Closed = 1,
    Butt = 2,
    Square = 3,
    Round = 4,
}

/// The outline of a line that is `2 * delta` wide.
pub fn stroke(
    line: &[[i64; 2]],
    (join, end): (Join, End),
    miter_limit: f64,
    precision: f64,
    delta: f64,
) -> Option<Vec<Ring>> {
    let mut out: Vec<Ring> = Vec::new();
    // SAFETY: the library reads the points and calls back only before it returns.
    let is_done = unsafe {
        clipper_stroke(
            line.as_ptr().cast(),
            line.len(),
            join as c_int,
            end as c_int,
            miter_limit,
            precision,
            delta,
            collect_ring,
            (&raw mut out).cast(),
        )
    };
    (is_done != 0).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grows_a_square() {
        // pyclipper.PyclipperOffset with JT_ROUND and ET_CLOSEDPOLYGON.
        let grown = grow(&[[0, 0], [10, 0], [10, 10], [0, 10]], 2.0);
        assert_eq!(grown, [[[12, -1], [12, 10], [11, 12], [0, 12], [-2, 11], [-2, 0], [-1, -2], [10, -2]]]);
    }
}

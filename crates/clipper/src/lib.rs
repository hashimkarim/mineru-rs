//! Grows polygons with Clipper 6.4.2, the library inside of pyclipper.

use std::ffi::c_void;

pub type Polygon = Vec<[i64; 2]>;

unsafe extern "C" {
    fn clipper_grow(
        points: *const i64,
        count: usize,
        delta: f64,
        each: extern "C" fn(*mut c_void, *const i64, usize),
        target: *mut c_void,
    );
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

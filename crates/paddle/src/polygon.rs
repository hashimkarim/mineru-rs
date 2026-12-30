//! Which pixels the four corners of a region hold: `cv2.fillPoly` as in OpenCV
//! 4.10, which PaddleOCR uses. Other versions round the sides differently.

type Point = [i64; 2];

/// The part of a line that lies on a picture of `w` by `h` pixels: whether
/// there is one, and its ends.
fn clip(w: i64, h: i64, mut a: Point, mut b: Point) -> (bool, Point, Point) {
    let beside = |p: Point| (p[0] < 0) as u8 | ((p[0] >= w) as u8) << 1;
    let above = |p: Point| (p[1] < 0) as u8 | ((p[1] >= h) as u8) << 1;
    let is_apart = |a: Point, b: Point| beside(a) & beside(b) != 0 || above(a) & above(b) != 0;
    if is_apart(a, b) {
        return (false, a, b);
    }
    // First above and below, then beside; each end uses the other as it is by then.
    for (axis, least_side) in [(1, h), (0, w)] {
        let other = 1 - axis;
        let ends = if axis == 1 { [above(a), above(b)] } else { [beside(a), beside(b)] };
        let share = |from: Point, to: Point, side: i64| {
            ((side - from[axis]) as f64 * (to[other] - from[other]) as f64 / (to[axis] - from[axis]) as f64) as i64
        };
        let side = |code: u8| if code == 1 { 0 } else { least_side - 1 };
        if ends[0] != 0 {
            a[other] += share(a, b, side(ends[0]));
            a[axis] = side(ends[0]);
        }
        if ends[1] != 0 {
            b[other] += share(b, a, side(ends[1]));
            b[axis] = side(ends[1]);
        }
        if axis == 1 && beside(a) & beside(b) != 0 {
            return (false, a, b);
        }
    }
    (true, a, b)
}

/// Marks a line from left to right, each step to the side or down.
fn line(mask: &mut [bool], w: usize, a: Point, b: Point) {
    let ([mut x, mut y], [to_x, to_y]) = if a[0] > b[0] { (b, a) } else { (a, b) };
    let (dx, dy) = (to_x - x, (to_y - y).abs());
    let sign = if to_y >= y { 1 } else { -1 };
    let is_steep = dy > dx;
    let (major, minor) = if is_steep { (dy, dx) } else { (dx, dy) };
    let mut error = major - 2 * minor;
    for _ in 0..=major {
        mask[y as usize * w + x as usize] = true;
        let steps = error < 0;
        error += if steps { 2 * (major - minor) } else { -2 * minor };
        x += (steps || !is_steep) as i64;
        y += if steps || is_steep { sign } else { 0 };
    }
}

/// A side as it goes down: its first line, the one after its last, where it is
/// on the first in 65536ths of a pixel, and how far it goes with each line.
struct Side {
    from: i64,
    to: i64,
    x: i64,
    step: i64,
}

/// `cv2.fillPoly(mask, [corners], 1)`.
pub fn fill(w: usize, h: usize, corners: [Point; 4]) -> Vec<bool> {
    const ONE: i64 = 1 << 16;
    let (wide, high) = (w as i64, h as i64);
    let mut mask = vec![false; w * h];
    let mut sides = Vec::new();
    for (at, b) in corners.into_iter().enumerate() {
        let a = corners[(at + 3) % 4];
        let (is_seen, from, to) = clip(wide, high, a, b);
        if is_seen {
            line(&mut mask, w, from, to);
        }
        if a[1] == b[1] {
            continue;
        }
        // Only sides that lie on the picture get half a pixel more.
        let [(mut top, half), (mut bottom, _)] = if (from, to) == (a, b) && is_seen {
            [(a, ONE / 2), (b, 0)]
        } else if from[1] != to[1] {
            [(from, 0), (to, 0)]
        } else {
            [(a, 0), (b, 0)]
        };
        let step = (bottom[0] - top[0]) * ONE / (bottom[1] - top[1]);
        let mut ends = [a[1], b[1]];
        if a[1] > b[1] {
            std::mem::swap(&mut top, &mut bottom);
            ends.reverse();
        }
        let x = top[0] * ONE + half + (ends[0] - top[1]) * step;
        sides.push(Side { from: ends[0], to: ends[1], x, step });
    }
    for (y, row) in (0..).zip(mask.chunks_exact_mut(w)) {
        let on_line = sides.iter().filter(|side| (side.from..side.to).contains(&y));
        let mut places: Vec<i64> = on_line.map(|side| side.x + (y - side.from) * side.step).collect();
        places.sort_unstable();
        for pair in places.as_chunks::<2>().0 {
            let [left, right] = pair.map(|x| x >> 16);
            if left < wide && right >= 0 {
                row[left.max(0) as usize..=right.min(wide - 1) as usize].fill(true);
            }
        }
    }
    mask
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From OpenCV 4.10.0.84.
    #[test]
    fn as_in_opencv() {
        let shown = |w, h, corners| {
            let mask = fill(w, h, corners);
            let row = |row: &[bool]| row.iter().map(|is_in| if *is_in { '1' } else { '0' }).collect::<String>();
            mask.chunks_exact(w).map(row).collect::<Vec<_>>()
        };
        assert_eq!(
            shown(9, 10, [[2, 0], [8, 2], [8, 10], [0, 10]]),
            [
                "001100000",
                "011111100",
                "011111111",
                "011111111",
                "011111111",
                "111111111",
                "111111111",
                "111111111",
                "111111111",
                "111111111",
            ]
        );
        assert_eq!(
            shown(8, 10, [[-1, 0], [9, 2], [8, 12], [2, 8]]),
            [
                "11000000", "11111100", "11111111", "11111111", "11111111", "11111111", "01111111", "01111111",
                "00111111", "00001111",
            ]
        );
    }
}

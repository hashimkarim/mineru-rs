//! Turns the lines that the model sees into cells: the port of
//! `unet_table/table_structure_unet.py` and `utils_table_line_rec.py`.

use docvortex_core::image_drawing;
use imgops::Image;
use pyext::argsort;
use vision::sample::resize_linear;
use vision::shapes::{Beyond, Point, Rect, Sampling, distance, outer_outlines, rotation, transform, warp_affine};

use super::{Polygon, order};
use crate::pixels::{Blob, Gray, Mask, blobs, close};

/// From one end to the other.
type Line = [f32; 4];

/// The points of connected groups of pixels that can be corners.
struct Groups {
    blobs: Vec<Blob>,
    edges: Vec<Vec<Point>>,
}

fn groups(mask: &Mask) -> Groups {
    let (blobs, labels) = blobs(mask);
    let mut edges: Vec<Vec<Point>> = vec![Vec::new(); blobs.len()];
    let mut ends = vec![(usize::MAX, 0, 0); blobs.len()];
    for (y, row) in labels.chunks_exact(mask.w.max(1)).enumerate() {
        for (x, label) in row.iter().enumerate().filter(|(_, l)| **l > 0) {
            let (seen, _, last) = &mut ends[label - 1];
            if *seen == y {
                *last = x;
                continue;
            }
            flush(&mut edges[label - 1], ends[label - 1]);
            ends[label - 1] = (y, x, x);
        }
    }
    edges.iter_mut().zip(ends).for_each(|(edges, end)| flush(edges, end));
    Groups { blobs, edges }
}

fn flush(edges: &mut Vec<Point>, (y, first, last): (usize, usize, usize)) {
    if y != usize::MAX {
        edges.push([first as f32, y as f32]);
        if last != first {
            edges.push([last as f32, y as f32]);
        }
    }
}

/// The corners of the smallest rectangle around points, from the top left
/// one clockwise, with its width and height.
fn rectangle(points: &[Point]) -> (Polygon, f32, f32) {
    let corners = Rect::around(points).corners();
    let order = argsort(&corners.map(|p| f64::from(p[0])));
    let mut left = [corners[order[0]], corners[order[1]]];
    if left[1][1] < left[0][1] {
        left.swap(0, 1);
    }
    let [top_left, bottom_left] = left;
    let right = [corners[order[2]], corners[order[3]]];
    let far = right.map(|p| f64::from(distance(p, top_left)));
    let (bottom_right, top_right) = if far[1] < far[0] { (right[0], right[1]) } else { (right[1], right[0]) };
    let w = (distance(top_right, top_left) + distance(bottom_right, bottom_left)) / 2.0;
    let h = (distance(top_right, bottom_right) + distance(top_left, bottom_left)) / 2.0;
    ([top_left, top_right, bottom_right, bottom_left], w, h)
}

/// The middle lines of groups that `is_long`.
fn middles(mask: &Mask, is_long: impl Fn(&Blob) -> bool) -> Vec<Line> {
    let groups = groups(mask);
    let long = groups.blobs.iter().zip(&groups.edges).filter(|(blob, _)| is_long(blob));
    long.map(|(_, points)| {
        let ([a, b, c, d], w, h) = rectangle(points);
        let middle = |p: Point, q: Point| [(p[0] + q[0]) / 2.0, (p[1] + q[1]) / 2.0];
        let (from, to) = if w < h { (middle(a, b), middle(c, d)) } else { (middle(a, d), middle(b, c)) };
        [from[0], from[1], to[0], to[1]]
    })
    .collect()
}

/// The slope from one point to another, in degrees.
fn slope(from: Point, to: Point) -> f64 {
    let k = ((to[1] - from[1]) / (to[0] - from[0] + 1e-10)).abs();
    f64::from(k).atan() * 180.0 / std::f64::consts::PI
}

fn ends([x1, y1, x2, y2]: Line) -> [Point; 2] {
    [[x1, y1], [x2, y2]]
}

/// New lines over gaps that are shorter than `gap`.
fn bridges(lines: &[Line], gap: f32) -> Vec<Line> {
    let mut out = Vec::new();
    let middle = |[x1, y1, x2, y2]: Line| [(x1 + x2) / 2.0, (y1 + y2) / 2.0];
    let covers = |[x1, y1, x2, y2]: Line, [x, y]: Point| x1 < x && x < x2 || y1 < y && y < y2;
    for (i, a) in lines.iter().enumerate() {
        for (_, b) in lines.iter().enumerate().filter(|(j, _)| *j != i) {
            if covers(*b, middle(*a)) || covers(*a, middle(*b)) {
                continue;
            }
            for p in ends(*a) {
                for q in ends(*b) {
                    if distance(p, q) < gap && slope(p, q) < 50.0 {
                        out.push([p[0], p[1], q[0], q[1]]);
                    }
                }
            }
        }
    }
    out
}

/// `ax + by + c = 0`
fn equation([x1, y1, x2, y2]: Line) -> [f32; 3] {
    [y2 - y1, x1 - x2, x2 * y1 - x1 * y2]
}

/// The line, made longer up to another one that is near its end.
fn extended(line: Line, other: Line) -> Line {
    let [p, q] = ends(line);
    let (a, b) = (equation(line), equation(other));
    let side = |p: Point| b[0] * p[0] + b[1] * p[1] + b[2];
    let is_beside = side(p) > 0.0 && side(q) > 0.0 || side(p) < 0.0 && side(q) < 0.0;
    let across = a[0] * b[1] - b[0] * a[1];
    if !is_beside || across == 0.0 {
        return line;
    }
    let cross = [(a[1] * b[2] - b[1] * a[2]) / across, (b[0] * a[2] - a[0] * b[2]) / across];
    let (first, last) = (distance(cross, p), distance(cross, q));
    // Python's `min` keeps the first unless the second is less.
    if (if last < first { last } else { first }) >= 20.0 {
        return line;
    }
    let kept = if first < last { q } else { p };
    let angle = slope(cross, kept);
    if angle >= 30.0 && (90.0 - angle).abs() >= 30.0 {
        line
    } else if first < last {
        [cross[0], cross[1], q[0], q[1]]
    } else {
        [p[0], p[1], cross[0], cross[1]]
    }
}

/// How far the table is turned, in degrees.
fn tilt(drawn: &Gray) -> f64 {
    let mask: Vec<bool> = drawn.data.iter().map(|v| *v != 0).collect();
    // twice the area
    let area = |outline: &[[i32; 2]]| -> i64 {
        let before = outline.iter().cycle().skip(outline.len().max(1) - 1);
        let cross =
            |(p, q): (&[i32; 2], &[i32; 2])| i64::from(p[0]) * i64::from(q[1]) - i64::from(p[1]) * i64::from(q[0]);
        if outline.len() < 3 { 0 } else { before.zip(outline).map(cross).sum::<i64>().abs() }
    };
    let outlines = outer_outlines(&mask, drawn.w, drawn.h);
    let largest = outlines.iter().reduce(|best, next| if area(next) > area(best) { next } else { best });
    let Some(largest) = largest else { return 0.0 };
    let points: Vec<Point> = largest.iter().map(|p| p.map(|v| v as f32)).collect();
    match f64::from(Rect::around(&points).angle) {
        angle if angle < -45.0 => angle + 90.0,
        angle if angle > 45.0 => angle - 90.0,
        angle => angle,
    }
}

/// What the lines enclose.
fn enclosed(drawn: &Gray) -> Vec<Polygon> {
    let free = Image::from_vec(drawn.w, drawn.h, drawn.data.iter().map(|v| *v < 255).collect());
    let whole = (drawn.w * drawn.h) as f64;
    let groups = groups(&free);
    let small = groups.blobs.iter().zip(&groups.edges).filter(|(b, _)| (b.w * b.h) as f64 <= whole * 3.0 / 4.0);
    small
        .filter_map(|(_, points)| {
            let (polygon, w, h) = rectangle(points);
            (w * h < (0.5 * whole) as f32 && w >= 15.0 && h >= 15.0).then_some(polygon)
        })
        .collect()
}

/// The cells, first as they are and then with the table made level, from
/// the image of the model, where 1 is a horizontal line and 2 a vertical one.
pub fn cells(seen: &Gray, (w, h): (usize, usize)) -> Vec<(Polygon, Polygon)> {
    let lines = |other: u8, kernel: (usize, usize)| {
        let only = seen.data.iter().map(|v| if *v == other { 0 } else { *v }).collect();
        let large = resize_linear(&Image::from_vec(seen.w, seen.h, only), w, h);
        let closed = close(&large, kernel);
        Image::from_vec(w, h, closed.data.iter().map(|v| *v > 0).collect())
    };
    let reach = |side: usize| ((side as f64).sqrt() * 1.2) as usize;
    let mut columns = middles(&lines(1, (1, reach(seen.h))), |b| b.h > 30);
    let mut rows = middles(&lines(2, (reach(seen.w), 1)), |b| b.w > 50);
    rows.extend(bridges(&rows, 100.0));
    columns.extend(bridges(&columns, 15.0));
    for row in &mut rows {
        for column in &mut columns {
            *row = extended(*row, *column);
            *column = extended(*column, *row);
        }
    }
    let all: Vec<[i32; 4]> = rows.iter().chain(&columns).map(|l| l.map(|v| v as i32)).collect();
    let drawn = image_drawing::lines(&vec![0; w * h], w, h, 1, &all, 255, 2).expect("the image has this size");
    let drawn = Image::from_vec(w, h, drawn);

    let angle = tilt(&drawn);
    let (cells, level) = if angle.abs() > 0.3 {
        let center = [(w / 2) as f64, (h / 2) as f64];
        let turned = warp_affine(&drawn, &rotation(center, angle), (w, h), Sampling::Nearest, Beyond::Edge);
        let level = enclosed(&turned);
        let back = rotation(center, -angle);
        (level.iter().map(|cell| cell.map(|p| transform(p, &back))).collect(), level)
    } else {
        let cells = enclosed(&drawn);
        (cells.clone(), cells)
    };
    let boxes: Vec<[f32; 4]> = level.iter().map(|[a, _, c, _]| [a[0], a[1], c[0], c[1]]).collect();
    order(&boxes, 0.4).into_iter().map(|i| (cells[i], level[i])).collect()
}

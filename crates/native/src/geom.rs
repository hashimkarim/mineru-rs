//! Boxes on a page: `[left, top, right, bottom]` in points.

use docvortex_core::geometry;

pub type BBox = [f64; 4];
pub type Size = [f64; 2];

pub fn width(b: &BBox) -> f64 {
    b[2] - b[0]
}

pub fn height(b: &BBox) -> f64 {
    b[3] - b[1]
}

pub fn center_x(b: &BBox) -> f64 {
    (b[0] + b[2]) / 2.0
}

pub fn center_y(b: &BBox) -> f64 {
    (b[1] + b[3]) / 2.0
}

pub fn area(b: &BBox) -> f64 {
    width(b).max(0.0) * height(b).max(0.0)
}

/// The box with its corners in order; `None` if it is empty or not finite.
pub fn coerce(b: BBox) -> Option<BBox> {
    geometry::normalize(Some(b), false)
}

/// The box, if its corners are in order and it is not empty.
pub fn valid(b: BBox) -> Option<BBox> {
    geometry::normalize(Some(b), true)
}

pub fn clip(b: BBox, size: Size) -> Option<BBox> {
    let within = |v: f64, limit: f64| limit.min(v).max(0.0);
    coerce([within(b[0], size[0]), within(b[1], size[1]), within(b[2], size[0]), within(b[3], size[1])])
}

/// The box as seen with text of this angle turned upright.
pub fn upright(b: &BBox, size: Size, angle: i32) -> BBox {
    geometry::rotate(*b, size, angle)
}

/// Undoes [`upright`].
pub fn turned(b: &BBox, size: Size, angle: i32) -> BBox {
    let [w, h] = size;
    match angle {
        270 => [b[1], h - b[2], b[3], h - b[0]],
        90 => [w - b[3], b[0], w - b[1], b[2]],
        180 => [w - b[2], h - b[3], w - b[0], h - b[1]],
        _ => *b,
    }
}

/// The size of the page with text of this angle turned upright.
pub fn upright_size(size: Size, angle: i32) -> Size {
    if matches!(angle, 90 | 270) { [size[1], size[0]] } else { size }
}

pub fn union(a: &BBox, b: &BBox) -> BBox {
    [a[0].min(b[0]), a[1].min(b[1]), a[2].max(b[2]), a[3].max(b[3])]
}

/// The box around all of them; `None` if there are none.
pub fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> Option<BBox> {
    boxes.into_iter().copied().reduce(|a, b| union(&a, &b))
}

pub fn expand(b: &BBox, margin: f64) -> BBox {
    [b[0] - margin, b[1] - margin, b[2] + margin, b[3] + margin]
}

pub fn intersects(a: &BBox, b: &BBox) -> bool {
    a[2].min(b[2]) > a[0].max(b[0]) && a[3].min(b[3]) > a[1].max(b[1])
}

fn common_area(a: &BBox, b: &BBox) -> f64 {
    (a[2].min(b[2]) - a[0].max(b[0])).max(0.0) * (a[3].min(b[3]) - a[1].max(b[1])).max(0.0)
}

/// The share of `a` that lies in `b`.
pub fn share_in(a: &BBox, b: &BBox) -> f64 {
    let own = area(a);
    if own > 0.0 { common_area(a, b) / own } else { 0.0 }
}

/// The common area as a share of the smaller box.
pub fn share_of_smaller(a: &BBox, b: &BBox) -> f64 {
    let smaller = (width(a) * height(a)).min(width(b) * height(b));
    if smaller > 0.0 { common_area(a, b) / smaller } else { 0.0 }
}

fn overlap(a: (f64, f64), b: (f64, f64)) -> f64 {
    let common = (a.1.min(b.1) - a.0.max(b.0)).max(0.0);
    let shorter = (a.1 - a.0).min(b.1 - b.0);
    if shorter > 0.0 { common / shorter } else { 0.0 }
}

/// The common width as a share of the narrower box.
pub fn overlap_x(a: &BBox, b: &BBox) -> f64 {
    overlap((a[0], a[2]), (b[0], b[2]))
}

/// The common height as a share of the lower box.
pub fn overlap_y(a: &BBox, b: &BBox) -> f64 {
    overlap((a[1], a[3]), (b[1], b[3]))
}

pub fn gap_x(a: &BBox, b: &BBox) -> f64 {
    (a[0] - b[2]).max(b[0] - a[2]).max(0.0)
}

pub fn gap_y(a: &BBox, b: &BBox) -> f64 {
    (a[1] - b[3]).max(b[1] - a[3]).max(0.0)
}

pub fn distance(a: &BBox, b: &BBox) -> f64 {
    pyext::hypot(gap_x(a, b), gap_y(a, b))
}

pub fn contains(b: &BBox, x: f64, y: f64) -> bool {
    b[0] <= x && x <= b[2] && b[1] <= y && y <= b[3]
}

/// The box in thousandths of the page, never empty.
pub fn to_unit(b: &BBox, size: Size) -> BBox {
    let tick = |v: f64, whole: f64| pyext::round0(v / whole * 1000.0).clamp(0.0, 1000.0);
    let mut t = [tick(b[0], size[0]), tick(b[1], size[1]), tick(b[2], size[0]), tick(b[3], size[1])];
    for (low, high) in [(0, 2), (1, 3)] {
        if t[high] <= t[low] {
            if t[low] < 1000.0 {
                t[high] = t[low] + 1.0;
            } else {
                t[low] = (t[high] - 1.0).max(0.0);
            }
        }
    }
    t.map(|v| v / 1000.0)
}

/// `statistics.median`, 0 if there are no values.
pub fn median(values: impl IntoIterator<Item = f64>) -> f64 {
    docvortex_core::median(values.into_iter().collect())
}

/// The quantile between the two nearest values.
pub fn quantile(values: impl IntoIterator<Item = f64>, fraction: f64) -> f64 {
    let mut sorted: Vec<f64> = values.into_iter().collect();
    if sorted.is_empty() {
        return 0.0;
    }
    sorted.sort_by(f64::total_cmp);
    let position = fraction.clamp(0.0, 1.0) * (sorted.len() - 1) as f64;
    let (low, high) = (position.floor(), position.ceil());
    let weight = position - low;
    if low == high {
        return sorted[low as usize];
    }
    sorted[low as usize] * (1.0 - weight) + sorted[high as usize] * weight
}

pub fn smallest(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    values.into_iter().reduce(f64::min)
}

pub fn largest(values: impl IntoIterator<Item = f64>) -> Option<f64> {
    values.into_iter().reduce(f64::max)
}

/// The first of those with the largest key, as Python's `max`.
pub fn first_max<T>(items: impl IntoIterator<Item = T>, key: impl Fn(&T) -> f64) -> Option<T> {
    items.into_iter().reduce(|a, b| if key(&b) > key(&a) { b } else { a })
}

/// The first of those with the smallest key.
pub fn first_min<T>(items: impl IntoIterator<Item = T>, key: impl Fn(&T) -> f64) -> Option<T> {
    first_max(items, |item| -key(item))
}

/// Orders rows by top, then left.
pub fn by_top(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    order(a[1], b[1]).then_with(|| order(a[0], b[0]))
}

/// Orders finite numbers, with -0 equal to 0 as in Python.
pub fn order(a: f64, b: f64) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}

/// The area of `b` that the other boxes cover.
pub fn covered_area(b: &BBox, covers: &[BBox]) -> f64 {
    let common = |c: &BBox| [b[0].max(c[0]), b[1].max(c[1]), b[2].min(c[2]), b[3].min(c[3])];
    let parts: Vec<BBox> = covers.iter().filter(|c| intersects(b, c)).map(common).collect();
    let mut edges: Vec<f64> = parts.iter().flat_map(|p| [p[0], p[2]]).collect();
    edges.sort_by(|a, b| order(*a, *b));
    edges.dedup();
    let mut area = 0.0;
    for edge in edges.windows(2) {
        let mut spans: Vec<(f64, f64)> =
            parts.iter().filter(|p| p[0] <= edge[0] && edge[0] < p[2]).map(|p| (p[1], p[3])).collect();
        spans.sort_by(|a, b| order(a.0, b.0).then(order(a.1, b.1)));
        let mut end = b[1];
        for (start, stop) in spans {
            area += (edge[1] - edge[0]) * (stop - end.max(start)).max(0.0);
            end = end.max(stop);
        }
    }
    area
}

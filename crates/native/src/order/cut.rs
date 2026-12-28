//! Orders boxes by cutting the page at its widest gaps: the port of
//! `xycut.py`.

use std::cmp::Ordering;

use crate::geom::{self, BBox};

/// The least gap at which the page is cut.
const LEAST_GAP: f64 = 5.0;

#[derive(Clone, Copy, Default)]
struct Cut {
    at: f64,
    gap: f64,
}

struct Boxes<'a> {
    all: &'a [BBox],
    /// The least gap between columns.
    column_gap: f64,
    /// How often the usual width a box must have to span columns.
    wide: f64,
}

impl Boxes<'_> {
    fn by_top(&self, i: usize, j: usize) -> Ordering {
        geom::by_top(&self.all[i], &self.all[j]).then(i.cmp(&j))
    }

    fn sorted(&self, mut ids: Vec<usize>) -> Vec<usize> {
        ids.sort_by(|i, j| self.by_top(*i, *j));
        ids
    }

    /// The widest gap between boxes along an axis.
    fn widest_gap(&self, ids: &[usize], axis: usize) -> Cut {
        let mut spans: Vec<(f64, f64, usize)> =
            ids.iter().map(|i| (self.all[*i][axis], self.all[*i][axis + 2], *i)).collect();
        spans.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)).then(a.2.cmp(&b.2)));
        let mut cut = Cut::default();
        let mut end = f64::INFINITY;
        for (start, stop, _) in spans {
            if start - end > cut.gap {
                cut = Cut { at: (end + start) / 2.0, gap: start - end };
            }
            end = if end.is_infinite() { stop } else { end.max(stop) };
        }
        cut
    }

    /// The widest gap between columns. Narrow boxes may stand in it.
    fn column_gap(&self, ids: &[usize]) -> Cut {
        let cut = self.widest_gap(ids, 0);
        if cut.gap >= self.column_gap || ids.len() < 3 {
            return cut;
        }
        let whole = geom::hull(ids.iter().map(|i| &self.all[*i])).unwrap_or_default();
        let is_wide = |i: &usize| geom::width(&self.all[*i]) >= geom::width(&whole) * 0.1;
        let wide: Vec<usize> = ids.iter().copied().filter(is_wide).collect();
        if wide.len() < 2 || wide.len() == ids.len() {
            return cut;
        }
        let other = self.widest_gap(&wide, 0);
        if other.gap > cut.gap && other.gap >= self.column_gap { other } else { cut }
    }

    /// Wide boxes that several others stand above or below.
    fn spanning(&self, ids: &[usize], usual: Option<f64>) -> Vec<usize> {
        if ids.len() < 3 {
            return Vec::new();
        }
        let width = |i: &usize| geom::width(&self.all[*i]);
        let usual = usual.filter(|usual| *usual > 0.0).unwrap_or_else(|| geom::median(ids.iter().map(width)));
        let spans = |i: &usize| {
            let shares = |j: &&usize| *j != i && geom::overlap_x(&self.all[*i], &self.all[**j]) >= 0.1;
            width(i) >= self.wide * usual && ids.iter().filter(shares).nth(1).is_some()
        };
        ids.iter().copied().filter(spans).collect()
    }

    /// Whether boxes fill nearly all the space that they span.
    fn are_dense(&self, ids: &[usize]) -> bool {
        let whole = geom::hull(ids.iter().map(|i| &self.all[*i])).unwrap_or_default();
        let space = geom::width(&whole) * geom::height(&whole);
        let filled = pyext::pysum(ids.iter().map(|i| geom::width(&self.all[*i]) * geom::height(&self.all[*i])));
        space <= 0.0 || (filled / space).min(1.0) > 0.9
    }

    fn sort(&self, ids: Vec<usize>, usual: Option<f64>) -> Vec<usize> {
        if ids.len() <= 1 {
            return ids;
        }
        let spanning = self.sorted(self.spanning(&ids, usual));
        let main: Vec<usize> = ids.into_iter().filter(|i| !spanning.contains(i)).collect();
        let mut main = self.sort_main(main);
        let mut sorted = Vec::new();
        for i in spanning {
            let (above, below) = main.iter().partition::<Vec<usize>, _>(|j| self.all[**j][3] <= self.all[i][1]);
            sorted.extend(above);
            sorted.push(i);
            main = below;
        }
        sorted.extend(main);
        sorted
    }

    fn sort_main(&self, ids: Vec<usize>) -> Vec<usize> {
        if ids.len() <= 1 {
            return ids;
        }
        let (rows, columns) = ((self.widest_gap(&ids, 1), 1), (self.column_gap(&ids), 0));
        let cuts = if self.are_dense(&ids) { [rows, columns] } else { [columns, rows] };
        let least = [self.column_gap, LEAST_GAP];
        let Some((cut, axis)) = cuts.into_iter().find(|(cut, axis)| cut.gap >= least[*axis]) else {
            return self.sorted(ids);
        };
        let center = |i: &usize| (self.all[*i][axis] + self.all[*i][axis + 2]) / 2.0;
        let (first, second): (Vec<usize>, Vec<usize>) = ids.iter().partition(|i| center(i) < cut.at);
        if first.is_empty() || second.is_empty() {
            return self.sorted(ids);
        }
        let mut sorted = self.sort(first, None);
        sorted.extend(self.sort(second, None));
        sorted
    }
}

/// The order in which boxes are read. `usual` is the usual width of a box, if
/// it is not the median of all.
pub fn sort_boxes(boxes: &[BBox], usual: Option<f64>) -> Vec<usize> {
    sort_boxes_with(boxes, usual, LEAST_GAP)
}

/// The same with another least gap between columns.
pub fn sort_boxes_with(boxes: &[BBox], usual: Option<f64>, column_gap: f64) -> Vec<usize> {
    sort(&Boxes { all: boxes, column_gap, wide: 1.3 }, usual)
}

/// The same for the shapes of a slide, which only span others if they have
/// twice the usual width.
pub fn sort_shapes(boxes: &[BBox]) -> Vec<usize> {
    sort(&Boxes { all: boxes, column_gap: LEAST_GAP, wide: 2.0 }, None)
}

fn sort(boxes: &Boxes, usual: Option<f64>) -> Vec<usize> {
    let is_valid = |i: &usize| {
        let b = &boxes.all[*i];
        b.iter().all(|v| v.is_finite()) && b[2] > b[0] && b[3] > b[1]
    };
    let (valid, invalid): (Vec<usize>, Vec<usize>) = (0..boxes.all.len()).partition(is_valid);
    let mut sorted = boxes.sort(valid, usual);
    sorted.extend(invalid);
    sorted
}

//! The columns of a page as evidence for other steps: the port of
//! `layout_evidence.py`.

use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Id, Item, Lines};

pub struct Layout<'a> {
    lines: &'a Lines,
    pub lanes: Vec<Lane>,
    pub width: f64,
    pub em: f64,
    /// The lines with the boxes of their ink.
    pub items: Vec<Item>,
}

/// Columns without lines that run across them, from left to right.
fn columns(lanes: Vec<Lane>) -> Vec<Lane> {
    let mut lanes: Vec<Lane> = lanes.into_iter().filter(|lane| !lane.is_span && lane.items.len() >= 3).collect();
    lanes.sort_by(|a, b| geom::order(a.left, b.left));
    lanes
}

impl<'a> Layout<'a> {
    pub fn new(lines: &'a Lines, ids: &[Id], size: Size, angle: i32, barriers: &[BBox]) -> Self {
        let width = geom::upright_size(size, angle)[0];
        let is_free = |id: &&Id| {
            let line = &lines[**id];
            line.angle == angle && !barriers.iter().any(|b| geom::share_in(&line.bbox, b) >= 0.8)
        };
        let item = |id: &Id| (*id, geom::upright(&lines[*id].ink_or_box(), size, angle));
        let items: Vec<Item> = ids.iter().filter(is_free).map(item).collect();
        if items.is_empty() {
            return Self { lines, lanes: Vec::new(), width, em: 10.0, items };
        }
        let em = geom::median(items.iter().map(|item| lanes::row_scale(lines.row(item))));
        let mut lanes: Vec<Lane> = Vec::new();
        for lane in columns(lanes::infer(lines, &items, width, em, false)) {
            match lanes.last_mut().filter(|last| lane.left < last.right) {
                Some(last) if lane.items.len() > last.items.len() => *last = lane,
                Some(_) => {}
                None => lanes.push(lane),
            }
        }
        Self { lines, lanes, width, em, items }
    }

    /// The part of the page's width that belongs to the column of a box.
    pub fn corridor(&self, bbox: &BBox) -> Option<(f64, f64)> {
        let covers = |lane: &&Lane| {
            let common = (bbox[2].min(lane.right) - bbox[0].max(lane.left)).max(0.0);
            common >= 0.25 * geom::width(bbox).min(lane.right - lane.left)
        };
        if self.lanes.is_empty() {
            return None;
        }
        if self.lanes.iter().filter(covers).count() > 1 {
            return Some((0.0, self.width));
        }
        let center = geom::center_x(bbox);
        let mut edges = vec![0.0];
        edges.extend(self.lanes.windows(2).map(|w| (w[0].right + w[1].left) / 2.0));
        edges.push(self.width);
        edges.windows(2).map(|w| (w[0], w[1])).find(|(left, right)| *left <= center && center <= *right)
    }

    /// Whether two boxes are in different columns.
    pub fn separates(&self, first: &BBox, second: &BBox) -> bool {
        let whole = (0.0, self.width);
        if let (Some(a), Some(b)) = (self.corridor(first), self.corridor(second))
            && a != b
            && a != whole
            && b != whole
        {
            return true;
        }
        let (left, right) = if second[0] < first[0] { (second, first) } else { (first, second) };
        let em = self.em;
        if right[0] - left[2] <= 0.5 * em || geom::width(left).min(geom::width(right)) < 3.0 * em {
            return false;
        }
        let (top, bottom) = (first[1].min(second[1]) - 3.0 * em, first[3].max(second[3]) + 3.0 * em);
        let is_local = |item: &&Item| {
            let y = geom::center_y(&item.1);
            top <= y && y <= bottom
        };
        let local: Vec<Item> = self.items.iter().filter(is_local).copied().collect();
        if local.is_empty() {
            return false;
        }
        for (id, seed) in &local {
            if !self.lines[*id].starts_caption {
                continue;
            }
            let follows =
                |b: &&BBox| (b[0] - seed[0]).abs() <= 0.75 * em && seed[1] <= b[1] && b[1] <= seed[3] + 4.0 * em;
            let followers: Vec<&BBox> = local.iter().map(|item| &item.1).filter(follows).collect();
            let Some(edge) = geom::largest(followers.iter().map(|b| b[2])).filter(|_| followers.len() >= 2) else {
                continue;
            };
            if (left[2] <= seed[0] - 0.5 * em && (right[0] - seed[0]).abs() <= em)
                || (right[0] >= edge + 0.5 * em && (left[0] - seed[0]).abs() <= em)
            {
                return true;
            }
        }
        let lanes = columns(lanes::infer(self.lines, &local, self.width, em, true));
        lanes.windows(2).any(|w| left[2] <= w[0].right + em && right[0] >= w[1].left - em && w[0].right < w[1].left)
    }
}

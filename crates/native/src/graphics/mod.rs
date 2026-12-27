//! Figures: drawings and images with the labels that belong to them. The port
//! of `graphics.py`, `isolated_graphics.py` and `filled_graphics.py`.

pub mod captioned;
pub mod faces;
pub mod forms;
pub mod labels;
pub mod parallel;
pub mod partitions;
pub mod rasters;
pub mod strong;

use std::collections::BTreeSet;

use pyext::{re, re::Re};

use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Line, Lines, Rule};
use crate::source::Source;

pub(crate) fn figure_caption() -> &'static Re {
    re!(r"(?i)^\s*(?:fig(?:ure)?\.?)[ \t]*\d+[A-Za-z]?(?:\s*[.:])?")
}

/// Which texts count as numbers of a chart.
#[derive(Clone, Copy, PartialEq)]
pub enum Number {
    /// A short plain number.
    Tick,
    /// Also with a comma or a percent sign.
    Value,
    /// Also with separators of thousands.
    Cell,
}

pub fn is_number(text: &str, form: Number) -> bool {
    match form {
        Number::Tick => {
            let text = pyext::strip(text);
            pyext::len(text) <= 8 && re!(r"^[+−-]?\d+(?:\.\d+)?\Z").is_match(text)
        }
        Number::Value => re!(r"^\s*[+−-]?\d+(?:[,.]\d+)?%?\s*\Z").is_match(text),
        Number::Cell => re!(r"^\s*[-+]?\d+(?:[,.]\d+)*%?\s*\Z").is_match(text),
    }
}

/// A place where a figure may be, with the labels found for it.
#[derive(Clone, Debug)]
pub struct Candidate {
    pub core: BBox,
    /// The column it belongs to, if it is only one.
    pub lane: Option<usize>,
    /// How far away labels may be.
    pub margin: f64,
    pub lines: BTreeSet<i64>,
    /// Labels have to lie inside.
    pub is_strict: bool,
}

impl Candidate {
    pub fn new(core: BBox, lane: Option<usize>) -> Self {
        Self { core, lane, margin: 2.5, lines: BTreeSet::new(), is_strict: false }
    }
}

/// Rules that touch each other.
#[derive(Debug)]
pub struct Component {
    pub bbox: BBox,
    pub horizontal: usize,
    pub vertical: usize,
}

pub fn components(rules: &[Rule], tolerance: f64) -> Vec<Component> {
    fn root(parents: &mut [usize], mut i: usize) -> usize {
        while parents[i] != i {
            parents[i] = parents[parents[i]];
            i = parents[i];
        }
        i
    }
    let mut parents: Vec<usize> = (0..rules.len()).collect();
    let mut order: Vec<usize> = (0..rules.len()).collect();
    order.sort_by(|a, b| geom::order(rules[*a].bbox[0], rules[*b].bbox[0]));
    for (at, &first) in order.iter().enumerate() {
        let limit = rules[first].bbox[2] + tolerance;
        for &second in order[at + 1..].iter().take_while(|i| rules[**i].bbox[0] <= limit) {
            if geom::distance(&rules[first].bbox, &rules[second].bbox) <= tolerance {
                let (a, b) = (root(&mut parents, first), root(&mut parents, second));
                parents[b] = a;
            }
        }
    }
    let mut found: Vec<(usize, Component)> = Vec::new();
    for (i, rule) in rules.iter().enumerate() {
        let key = root(&mut parents, i);
        let at = found.iter().position(|(k, _)| *k == key).unwrap_or_else(|| {
            found.push((key, Component { bbox: rule.bbox, horizontal: 0, vertical: 0 }));
            found.len() - 1
        });
        let part = &mut found[at].1;
        part.bbox = geom::union(&part.bbox, &rule.bbox);
        *(if rule.is_horizontal { &mut part.horizontal } else { &mut part.vertical }) += 1;
    }
    found.into_iter().map(|(_, part)| part).collect()
}

/// The components of rules that may be the frame of a figure.
pub(crate) fn frames(source: &Source, em: f64, widest: f64) -> Vec<BBox> {
    let is_frame = |c: &Component| {
        let (width, height) = (geom::width(&c.bbox), geom::height(&c.bbox));
        c.horizontal >= 2
            && c.vertical >= 2
            && width >= 4.0 * em
            && height >= 3.0 * em
            && width <= widest * source.size[0]
            && height <= 0.5 * source.size[1]
    };
    components(&source.rules, 2f64.max(0.75 * em)).iter().filter(|c| is_frame(c)).map(|c| c.bbox).collect()
}

/// The usual height of upright text.
pub(crate) fn usual_height(lines: &[&Line], otherwise: f64) -> f64 {
    let heights: Vec<f64> = lines.iter().filter(|l| l.is_upright()).map(|l| lanes::scale(l, &l.bbox)).collect();
    if heights.is_empty() { otherwise } else { geom::median(heights) }
}

/// The height that comparisons go by, or that of the box.
pub(crate) fn height_of(line: &Line) -> f64 {
    let sides = geom::width(&line.bbox).max(0.1).min(geom::height(&line.bbox).max(0.1));
    if line.height == 0.0 { sides.max(0.1) } else { line.height.max(0.1) }
}

/// The columns of upright text.
pub(crate) fn text_lanes(lines: &Lines, ids: &[usize], size: Size, em: f64) -> Vec<Lane> {
    let items: Vec<_> = ids.iter().filter(|i| lines[**i].is_upright()).map(|i| (*i, lines[*i].bbox)).collect();
    let mut found = Vec::new();
    if !items.is_empty() {
        let height = geom::median(items.iter().map(|(i, b)| lanes::scale(&lines[*i], b)));
        let _ = em;
        found = lanes::infer(lines, &items, size[0], height, true);
        found.retain(|lane| !lane.is_span);
    }
    if found.is_empty() { vec![Lane::new(0.0, size[0])] } else { found }
}

/// The column that a box fits best.
pub(crate) fn lane_of(bbox: &BBox, lanes: &[Lane]) -> usize {
    let center = geom::center_x(bbox);
    let mut best = (0, (-1, -1.0, f64::NEG_INFINITY));
    for (i, lane) in lanes.iter().enumerate() {
        let is_inside = lane.left <= center && center <= lane.right;
        let overlap = (bbox[2].min(lane.right) - bbox[0].max(lane.left)).max(0.0);
        let distance = if is_inside { 0.0 } else { (center - lane.left).abs().min((center - lane.right).abs()) };
        let score = (i32::from(is_inside), overlap, -distance);
        if score > best.1 {
            best = (i, score);
        }
    }
    best.0
}

/// The one column that holds a figure.
fn lane_around(core: &BBox, lanes: &[Lane], em: f64) -> Option<usize> {
    let width = geom::width(core).max(0.1);
    let tolerance = em.max(1.0);
    let holds = |lane: &Lane| {
        (core[2].min(lane.right) - core[0].max(lane.left)).max(0.0) / width >= 0.9
            && core[0] >= lane.left - tolerance
            && core[2] <= lane.right + tolerance
    };
    let mut found = lanes.iter().enumerate().filter(|(_, lane)| holds(lane)).map(|(i, _)| i);
    found.next().filter(|_| found.next().is_none())
}

//! Formulas that are drawn as paths instead of written as text.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pdfdoc::paths::PathInfo;
use pyext::re;

use super::{center_gap, text};
use crate::block::Block;
use crate::geom::{self, BBox};
use crate::lanes::{self, Lane};
use crate::model::{Char, Id, Item, Kind, Line, Lines};
use crate::roles;
use crate::source::Source;

/// Paths with as many segments are letters.
const LETTER_SEGMENTS: i32 = 8;

/// The paths of a drawing in hundredths of its box, to know it again on
/// another page.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Shape(Vec<(i32, bool, bool, [i64; 4])>);

impl Shape {
    pub fn new(paths: &[&PathInfo], bbox: &BBox) -> Self {
        let (width, height) = (geom::width(bbox).max(0.1), geom::height(bbox).max(0.1));
        let hundredth = |v: f64| (pyext::round_n(v, 2) * 100.0).round() as i64;
        let place = |b: &BBox| {
            let (x, y) = (|v: f64| hundredth((v - bbox[0]) / width), |v: f64| hundredth((v - bbox[1]) / height));
            [x(b[0]), y(b[1]), x(b[2]), y(b[3])]
        };
        let mut parts: Vec<_> = paths.iter().map(|p| (p.segments, p.filled, p.stroked, place(&p.bbox))).collect();
        parts.sort_unstable();
        Self(parts)
    }
}

/// Paths close to each other in one column.
struct Component<'a> {
    lane: usize,
    paths: Vec<&'a PathInfo>,
    bbox: BBox,
}

impl Component<'_> {
    fn sources(&self) -> BTreeSet<usize> {
        self.paths.iter().map(|p| p.source_index).collect()
    }
}

struct Candidate {
    lane: usize,
    bbox: BBox,
    paths: BTreeSet<usize>,
    has_number: bool,
    /// The number if it is written as text.
    number: Option<Id>,
}

impl Candidate {
    fn add(&mut self, component: &Component) {
        self.bbox = geom::union(&self.bbox, &component.bbox);
        self.paths.extend(component.sources());
    }
}

/// The lines of text and their size.
struct Setting<'a> {
    lines: &'a Lines,
    available: &'a [Id],
    lanes: &'a [Lane],
    em: f64,
}

/// Formulas and drawings at the edge of the page, and the sources of the lines
/// that are their numbers.
pub fn find(source: &Source, containers: &[BBox], claimed: &BTreeSet<i64>) -> (Vec<Block>, BTreeSet<i64>) {
    let lines = &source.lines;
    let is_free = |id: &Id| lines[*id].is_upright() && !claimed.contains(&lines[*id].source);
    let available: Vec<Id> = source.ids.iter().copied().filter(is_free).collect();
    if available.len() < 3 || source.paths.is_empty() {
        return Default::default();
    }
    let items: Vec<Item> = available.iter().map(|id| (*id, lines[*id].bbox)).collect();
    let em = geom::median(items.iter().map(|(id, b)| lanes::scale(&lines[*id], b)));
    if em <= 0.0 {
        return Default::default();
    }
    let mut lanes = lanes::infer(lines, &items, source.size[0], em, true);
    lanes.retain(|lane| !lane.is_span && lane.items.len() >= 3);
    if lanes.is_empty() {
        return Default::default();
    }
    let setting = Setting { lines, available: &available, lanes: &lanes, em };
    let components = setting.components(&source.paths);
    let hosts: Vec<BTreeSet<i64>> = components.iter().map(|c| setting.hosts(c, containers)).collect();
    let is_formula =
        |(c, hosts): &(&Component, &BTreeSet<i64>)| !hosts.is_empty() || setting.is_core(c, source.size[1], containers);
    let mut candidates: Vec<Candidate> = components
        .iter()
        .zip(&hosts)
        .filter(is_formula)
        .map(|(c, _)| Candidate { lane: c.lane, bbox: c.bbox, paths: c.sources(), has_number: false, number: None })
        .collect();
    if candidates.is_empty() {
        return Default::default();
    }
    setting.attach_bars(&mut candidates, &components);
    setting.attach_drawn_numbers(&mut candidates, &components);
    let numbers = setting.attach_written_numbers(&mut candidates, claimed);
    setting.join_open_rows(&mut candidates, &components);

    let padding = f64::min(1.5, 0.1 * em);
    candidates.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    let publications: Vec<BBox> = source
        .publications
        .iter()
        .copied()
        .chain(available.iter().filter(|id| roles::is_publication(&lines[**id].text)).map(|id| lines[*id].bbox))
        .collect();
    let mut blocks = Vec::new();
    for candidate in &candidates {
        let Some(bbox) = geom::clip(geom::expand(&candidate.bbox, padding), source.size) else { continue };
        let paths: Vec<&PathInfo> = source.paths.iter().filter(|p| candidate.paths.contains(&p.source_index)).collect();
        let is_math = candidate.has_number || has_math(&paths, &bbox, &lines.view(&available), em);
        let y = geom::center_y(&bbox);
        let is_at_edge = y < 0.085 * source.size[1] || y > 0.9 * source.size[1];
        let is_decoration = is_at_edge && !is_math && is_decoration(&paths);
        let is_near = |b: &BBox| geom::distance(b, &bbox) <= 8.0 * em || geom::overlap_y(b, &bbox) >= 0.5;
        let kind = if is_decoration && publications.iter().any(is_near) { Kind::Image } else { Kind::Equation };
        let mut block = Block::new(kind, bbox, 0, String::new());
        block.decoration = is_decoration.then(|| Shape::new(&paths, &bbox));
        if let Some(number) = candidate.number {
            block.retain(&[&lines[number]]);
        }
        let own = components.iter().zip(&hosts).filter(|(c, _)| c.sources().is_subset(&candidate.paths));
        block.prose_sources = own.flat_map(|(_, hosts)| hosts).copied().collect();
        blocks.push(block);
    }
    (blocks, numbers)
}

/// Drawings at the same edge of several pages are images.
pub fn classify_repeated(pages: &mut [crate::page::Page]) {
    let mut groups: HashMap<(Shape, [i64; 4]), Vec<(usize, usize)>> = HashMap::new();
    for (i, page) in pages.iter().enumerate() {
        for (j, block) in page.blocks.iter().enumerate() {
            let Some(shape) = &block.decoration else { continue };
            let hundredth = |k: usize| (pyext::round_n(block.bbox[k] / page.size[k % 2], 2) * 100.0).round() as i64;
            groups.entry((shape.clone(), std::array::from_fn(hundredth))).or_default().push((i, j));
        }
    }
    for members in groups.values().filter(|m| m.iter().any(|(page, _)| *page != m[0].0)) {
        for (i, j) in members {
            pages[*i].blocks[*j].kind = Kind::Image;
        }
    }
}

/// Where glyphs are shown that have no text.
pub fn unmapped_ink(chars: &[std::sync::Arc<Char>]) -> Vec<BBox> {
    let is_unmapped = |c: &&std::sync::Arc<Char>| {
        !c.text.is_empty()
            && !(pyext::all(&c.text, pyext::is_printable) && c.text.chars().any(|t| !pyext::is_space(t)))
            && c.font.size > 0.0
            && !c.sources.is_empty()
            && !matches!(c.mode, Some(3 | 7))
    };
    let ink = |c: &std::sync::Arc<Char>| {
        let b = c.tight.and_then(geom::coerce)?;
        (geom::width(&b) > 0.05 * c.font.size && geom::height(&b) > 1.5 * c.font.size).then_some(b)
    };
    chars.iter().filter(is_unmapped).filter_map(ink).collect()
}

/// Whether numbers, operators or a bar between two parts are near.
fn has_math(paths: &[&PathInfo], bbox: &BBox, lines: &[&Line], em: f64) -> bool {
    let is_math = |text: &str| text::lone_number(text).is_some() || text::has_operator(text) && !text::has_words(text);
    if lines.iter().any(|l| is_math(&l.text) && geom::distance(&l.bbox, bbox) <= 2.0 * em) {
        return true;
    }
    let bars = paths.iter().map(|p| &p.bbox).filter(|b| geom::height(b) <= 0.2 * em && geom::width(b) >= 0.4 * em);
    bars.into_iter().any(|bar| {
        let is_near = |b: &&BBox| (geom::center_x(b) - geom::center_x(bar)).abs() <= 0.25 * geom::width(bar);
        let near: Vec<&BBox> = paths.iter().map(|p| &p.bbox).filter(is_near).collect();
        near.iter().any(|b| (0.0..=em).contains(&(bar[1] - b[3])))
            && near.iter().any(|b| (0.0..=em).contains(&(b[1] - bar[3])))
    })
}

/// Whether the paths look like the name or the sign of a publisher.
fn is_decoration(paths: &[&PathInfo]) -> bool {
    let mut heights: Vec<f64> = paths.iter().map(|p| geom::height(&p.bbox)).filter(|h| *h > 0.0).collect();
    if heights.len() < 5 {
        return false;
    }
    let typical = geom::median(heights.iter().copied());
    let mut sorted = paths.to_vec();
    sorted.sort_by(|a, b| geom::order(geom::center_y(&a.bbox), geom::center_y(&b.bbox)));
    let mut rows: Vec<Vec<f64>> = Vec::new();
    for path in sorted {
        let y = geom::center_y(&path.bbox);
        match rows.last_mut() {
            Some(row) if (y - geom::median(row.iter().copied())).abs() <= 0.2 * typical => row.push(y),
            _ => rows.push(vec![y]),
        }
    }
    heights.sort_by(|a, b| geom::order(*a, *b));
    let is_name = (2..=3).contains(&rows.len())
        && rows.iter().all(|row| row.len() >= 4)
        && heights[heights.len() - 1] <= 1.5 * heights[0];
    if is_name {
        return true;
    }
    let (small, large) = (heights[heights.len() / 4], heights[3 * heights.len() / 4]);
    if small <= 0.0 || large < 2.0 * small {
        return false;
    }
    let pairs = paths.iter().enumerate().flat_map(|(i, a)| paths[i + 1..].iter().map(move |b| (a, b)));
    let overlaps = pairs.filter(|(a, b)| geom::share_of_smaller(&a.bbox, &b.bbox) >= 0.25).take(2).count();
    let bottoms: Vec<f64> = paths.iter().filter(|p| geom::height(&p.bbox) >= large).map(|p| p.bbox[3]).collect();
    let spread = geom::largest(bottoms.iter().copied()).zip(geom::smallest(bottoms.iter().copied()));
    overlaps >= 2 || bottoms.len() >= 3 && spread.is_some_and(|(high, low)| high - low >= 0.6 * large)
}

/// Joins paths that lie within half a letter of each other.
fn connect<'a>(mut paths: Vec<&'a PathInfo>, lane: usize, em: f64) -> Vec<Component<'a>> {
    paths.sort_by_key(|p| p.source_index);
    let boxes: Vec<BBox> = paths.iter().map(|p| geom::expand(&p.bbox, 0.5 * em)).collect();
    let mut parents: Vec<usize> = (0..paths.len()).collect();
    fn root(parents: &mut [usize], mut i: usize) -> usize {
        while parents[i] != i {
            parents[i] = parents[parents[i]];
            i = parents[i];
        }
        i
    }
    let cell = em.max(1.0);
    let mut grid: HashMap<(i64, i64), Vec<usize>> = HashMap::new();
    for (i, b) in boxes.iter().enumerate() {
        let [x0, y0, x1, y1] = b.map(|v| (v / cell).floor() as i64);
        for x in x0..=x1 {
            for y in y0..=y1 {
                let others = grid.entry((x, y)).or_default();
                for other in others.iter().filter(|j| geom::intersects(b, &boxes[**j])) {
                    let (first, second) = (root(&mut parents, i), root(&mut parents, *other));
                    parents[second] = first;
                }
                others.push(i);
            }
        }
    }
    let mut groups: Vec<(usize, Component)> = Vec::new();
    for (i, path) in paths.into_iter().enumerate() {
        let root = root(&mut parents, i);
        match groups.iter_mut().find(|(r, _)| *r == root) {
            Some((_, group)) => {
                group.bbox = geom::union(&group.bbox, &path.bbox);
                group.paths.push(path);
            }
            None => groups.push((root, Component { lane, paths: vec![path], bbox: path.bbox })),
        }
    }
    groups.into_iter().map(|(_, group)| group).collect()
}

/// The candidate that comes first by the given numbers.
fn best(matches: impl Iterator<Item = ([f64; 3], usize)>) -> Option<usize> {
    let order = |a: &([f64; 3], usize), b: &([f64; 3], usize)| {
        let differing = a.0.iter().zip(&b.0).map(|(x, y)| geom::order(*x, *y)).find(|o| o.is_ne());
        differing.unwrap_or(a.1.cmp(&b.1))
    };
    matches.min_by(order).map(|(_, i)| i)
}

impl Setting<'_> {
    fn components<'a>(&self, paths: &'a [PathInfo]) -> Vec<Component<'a>> {
        let em = self.em;
        let mut by_lane: BTreeMap<usize, Vec<&PathInfo>> = BTreeMap::new();
        for path in paths.iter().filter(|p| p.form_depth == 0 && p.filled && !p.stroked) {
            let Some(lane) = self.lane_of(&path.bbox) else { continue };
            let (width, height) = (geom::width(&path.bbox), geom::height(&path.bbox));
            let is_letter = width <= 3.0 * em && height <= 3.0 * em;
            if is_letter || height <= 0.2 * em && width <= self.lanes[lane].width().max(0.1) + em {
                by_lane.entry(lane).or_default().push(path);
            }
        }
        let mut components: Vec<Component> =
            by_lane.into_iter().flat_map(|(lane, paths)| connect(paths, lane, em)).collect();
        components
            .sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox).then(a.paths[0].source_index.cmp(&b.paths[0].source_index)));
        components
    }

    fn lane_of(&self, b: &BBox) -> Option<usize> {
        let (x, reach) = (geom::center_x(b), 0.75 * self.em);
        let is_near = |(_, lane): &(usize, &Lane)| lane.left - reach <= x && x <= lane.right + reach;
        best(self.lanes.iter().enumerate().filter(is_near).map(|(i, lane)| {
            let overlap = (b[2].min(lane.right) - b[0].max(lane.left)).max(0.0);
            ([-overlap / geom::width(b).max(0.1), (x - (lane.left + lane.right) / 2.0).abs(), 0.0], i)
        }))
    }

    /// The sources of the lines between which a small formula stands.
    fn hosts(&self, component: &Component, containers: &[BBox]) -> BTreeSet<i64> {
        let (em, b, lane) = (self.em, &component.bbox, &self.lanes[component.lane]);
        let (width, height) = (geom::width(b), geom::height(b));
        let is_colored =
            |p: &&PathInfo| p.fill.is_some_and(|c| c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2]) > 20);
        if !(0.45 * em..=1.6 * em).contains(&height)
            || width > 0.45 * lane.width()
            || containers.iter().any(|c| geom::share_of_smaller(b, c) >= 0.1)
            || component.paths.iter().any(is_colored)
        {
            return BTreeSet::new();
        }
        let letters: Vec<&BBox> = component.paths.iter().filter(|p| p.segments >= 20).map(|p| &p.bbox).collect();
        let is_script = |large: &BBox, small: &BBox| {
            let (h, l) = (geom::height(large), geom::height(small));
            h >= 1.4 * l
                && center_gap(large, small) >= 0.1 * em
                && (-0.2 * em..=0.5 * em).contains(&(small[0] - large[2]))
                || 0.3 * em <= h.min(l)
                    && h.max(l) <= 0.6 * em
                    && (large[0] - small[0]).abs() <= 0.15 * em
                    && center_gap(large, small) >= 0.5 * em
        };
        let has_script = || {
            let pairs =
                letters.iter().enumerate().flat_map(|(i, a)| letters.iter().enumerate().map(move |b| (i, a, b)));
            pairs.into_iter().any(|(i, a, (j, b))| i != j && is_script(a, b))
        };
        if !(letters.len() >= 8 && width >= 3.0 * em || letters.len() >= 2 && width <= 2.0 * em && has_script()) {
            return BTreeSet::new();
        }
        let is_neighbor = |item: &&Item| {
            let line = &self.lines[item.0];
            line.is_upright()
                && line.kind.is_none()
                && !line.starts_caption
                && line.font.is_some()
                && (0.85..=1.15).contains(&(lanes::scale(line, &item.1) / em))
                && geom::overlap_y(&item.1, b) >= 0.5
                && geom::share_of_smaller(&item.1, b) < 0.1
        };
        let neighbors: Vec<&Line> = lane.items.iter().filter(is_neighbor).map(|item| &self.lines[item.0]).collect();
        let near = 0.0..=0.8 * em;
        let left: Vec<&Line> = neighbors.iter().copied().filter(|l| near.contains(&(b[0] - l.bbox[2]))).collect();
        let right: Vec<&Line> = neighbors.iter().copied().filter(|l| near.contains(&(l.bbox[0] - b[2]))).collect();
        let words = |l: &&Line| re!(r"\b[A-Za-z]{2,}\b").count(&l.text);
        let is_led = match (&left[..], &right[..]) {
            ([_], [_]) => true,
            ([], [after]) => {
                pyext::lstrip(&after.text).starts_with([',', '.', ';', ':', ')'])
                    && !neighbors.iter().any(|l| l.bbox[2] < b[0])
            }
            ([before], []) => geom::width(&before.bbox) >= 0.65 * lane.width() && b[2] >= lane.right - em,
            _ => false,
        };
        if !is_led || left.iter().chain(&right).map(words).sum::<usize>() < 4 {
            return BTreeSet::new();
        }
        left.iter().chain(&right).map(|l| l.source).collect()
    }

    /// Whether the paths alone make a formula of its own.
    fn is_core(&self, component: &Component, page_height: f64, containers: &[BBox]) -> bool {
        let (em, b) = (self.em, &component.bbox);
        let count = component.paths.len();
        let letters = component.paths.iter().filter(|p| p.segments >= LETTER_SEGMENTS).count();
        if count < 5
            || letters < 5 && !(letters >= 4 && has_math(&component.paths, b, &[], em))
            || (letters as f64) / (count as f64) < 0.5
        {
            return false;
        }
        let (width, height) = (geom::width(b), geom::height(b));
        let margin = 0.05 * page_height;
        let meets = |(id, t): &Item| {
            text::lone_number(&self.lines[*id].text).is_none()
                && (geom::share_in(b, t) >= 0.2 || geom::overlap_y(b, t) >= 0.5 && geom::gap_x(b, t).max(0.0) <= em)
        };
        width >= 2.5 * em
            && (0.6 * em..=8.0 * em).contains(&height)
            && width >= 1.4 * height
            && b[3] > margin
            && b[1] < page_height - margin
            && !containers.iter().any(|c| geom::share_of_smaller(b, c) >= 0.5)
            && !self.lanes[component.lane].items.iter().any(meets)
    }

    fn attach_bars(&self, candidates: &mut [Candidate], components: &[Component]) {
        let em = self.em;
        let mut used: BTreeSet<usize> = candidates.iter().flat_map(|c| &c.paths).copied().collect();
        for part in components {
            let is_bar = part.paths.iter().all(|p| geom::height(&p.bbox) <= 0.2 * em);
            if !is_bar || part.paths.iter().any(|p| used.contains(&p.source_index)) {
                continue;
            }
            let near = candidates.iter().enumerate().filter_map(|(i, c)| {
                let distance = geom::distance(&c.bbox, &part.bbox);
                let is_near =
                    c.lane == part.lane && distance <= 0.5 * em && geom::overlap_x(&c.bbox, &part.bbox) >= 0.5;
                is_near.then(|| ([distance, center_gap(&c.bbox, &part.bbox), 0.0], i))
            });
            let Some(i) = best(near) else { continue };
            candidates[i].add(part);
            used.extend(part.sources());
        }
    }

    /// The candidates in whose row a number stands.
    fn beside(&self, number: &BBox, lane: usize, candidates: &[Candidate], may_lead: bool) -> Vec<([f64; 3], usize)> {
        let em = self.em;
        let place = |(i, c): (usize, &Candidate)| {
            let b = &c.bbox;
            let overlap = geom::overlap_y(b, number);
            let leads = may_lead && number[2] <= b[0] && b[0] - number[2] <= 3.0 * em;
            if c.has_number || c.lane != lane || number[0] < b[2] && !leads || overlap < 0.6 {
                return None;
            }
            let gap = if leads { b[0] - number[2] } else { (number[0] - b[2]).max(0.0) };
            Some(([-overlap, center_gap(b, number), gap / em.max(0.1)], i))
        };
        candidates.iter().enumerate().filter_map(place).collect()
    }

    fn attach_drawn_numbers(&self, candidates: &mut [Candidate], components: &[Component]) {
        let mut used: BTreeSet<usize> = candidates.iter().flat_map(|c| &c.paths).copied().collect();
        for part in components {
            if part.paths.iter().any(|p| used.contains(&p.source_index)) {
                continue;
            }
            let is_at_edge = self.is_number_at_edge(part);
            if !is_at_edge && !self.is_number(part) {
                continue;
            }
            let mut near = self.beside(&part.bbox, part.lane, candidates, false);
            near.retain(|m| is_at_edge || m.0[2] <= 4.0);
            let Some(i) = best(near.into_iter()) else { continue };
            candidates[i].add(part);
            candidates[i].has_number = true;
            used.extend(part.sources());
        }
    }

    /// Whether the outer paths are a pair of brackets.
    fn is_number(&self, part: &Component) -> bool {
        let em = self.em;
        let mut paths = part.paths.clone();
        paths.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        if !(3..=6).contains(&paths.len()) || !paths.iter().all(|p| p.segments >= LETTER_SEGMENTS) {
            return false;
        }
        let (first, last) = (&paths[0].bbox, &paths[paths.len() - 1].bbox);
        (0.5 * em..=2.0 * em).contains(&geom::width(&part.bbox))
            && (0.6 * em..=1.5 * em).contains(&geom::height(&part.bbox))
            && [first, last].iter().all(|b| geom::height(b) >= 2.5 * geom::width(b))
            && (first[1] - last[1]).abs() <= 0.15 * em
            && (first[3] - last[3]).abs() <= 0.15 * em
            && (first[2] - first[0] - (last[2] - last[0])).abs() <= 0.15 * em
    }

    fn is_number_at_edge(&self, part: &Component) -> bool {
        let (em, b) = (self.em, &part.bbox);
        (3..=6).contains(&part.paths.len())
            && part.paths.iter().all(|p| p.segments >= LETTER_SEGMENTS)
            && (0.5 * em..=2.0 * em).contains(&geom::width(b))
            && (0.6 * em..=1.4 * em).contains(&geom::height(b))
            && (self.lanes[part.lane].right - b[2]).abs() <= 1.5 * em
    }

    fn attach_written_numbers(&self, candidates: &mut [Candidate], claimed: &BTreeSet<i64>) -> BTreeSet<i64> {
        let em = self.em;
        let mut numbers = BTreeSet::new();
        for (i, lane) in self.lanes.iter().enumerate() {
            let mut items = lane.items.clone();
            items.sort_by(|a, b| geom::by_top(&a.1, &b.1));
            for (id, b) in items {
                let line = &self.lines[id];
                if claimed.contains(&line.source) || text::lone_number(&line.text).is_none() {
                    continue;
                }
                let width = geom::width(&b);
                if width < 0.5 * em || !(0.6 * em..=1.4 * em).contains(&geom::height(&b)) {
                    continue;
                }
                let is_right = width <= 2.0 * em && (lane.right - b[2]).abs() <= 1.5 * em;
                let is_left = width <= 4.0 * em && (lane.left - b[0]).abs() <= 1.5 * em && line.kind.is_none();
                if !(is_right || is_left) {
                    continue;
                }
                let mut near = self.beside(&b, i, candidates, is_left);
                if !is_right {
                    near.retain(|m| candidates[m.1].bbox[0] >= b[2]);
                    if near.len() != 1 {
                        continue;
                    }
                }
                let Some(found) = best(near.into_iter()) else { continue };
                let candidate = &mut candidates[found];
                candidate.bbox = geom::union(&candidate.bbox, &b);
                candidate.has_number = true;
                candidate.number = Some(id);
                numbers.insert(line.source);
            }
        }
        numbers
    }

    /// Joins a row that ends with a minus or an equals sign with the longer
    /// row below.
    fn join_open_rows(&self, candidates: &mut Vec<Candidate>, components: &[Component]) {
        let mut i = 0;
        while i < candidates.len() {
            if let Some(next) = self.row_after(i, candidates, components) {
                let second = candidates.remove(next);
                i -= usize::from(next < i);
                candidates[i].bbox = geom::union(&candidates[i].bbox, &second.bbox);
                candidates[i].paths.extend(second.paths);
            }
            i += 1;
        }
    }

    fn row_after(&self, i: usize, candidates: &[Candidate], components: &[Component]) -> Option<usize> {
        let em = self.em;
        let first = &candidates[i];
        let b = &first.bbox;
        if first.has_number || !(8.0 * em..=15.0 * em).contains(&geom::width(b)) {
            return None;
        }
        let paths = components.iter().flat_map(|c| &c.paths).filter(|p| first.paths.contains(&p.source_index));
        let last = geom::first_max(paths.map(|p| p.bbox), |p| p[2])?;
        let (width, height) = (geom::width(&last), geom::height(&last));
        if !(0.65 * em..=1.2 * em).contains(&width)
            || !(0.12 * em..=0.4 * em).contains(&height)
            || width < 2.5 * height
            || center_gap(&last, b) > 0.2 * em
        {
            return None;
        }
        let follows = |j: &usize| {
            let second = &candidates[*j];
            let n = &second.bbox;
            let is_between = |id: &Id| {
                let t = &self.lines[*id].bbox;
                b[3] < geom::center_y(t) && geom::center_y(t) < n[1] && geom::overlap_x(t, n) >= 0.2
            };
            *j != i
                && !second.has_number
                && second.lane == first.lane
                && (n[0] - b[0]).abs() <= 0.5 * em
                && (0.0..=1.3 * em).contains(&(n[1] - b[3]))
                && geom::width(n) >= 3.0 * geom::width(b)
                && !self.available.iter().any(is_between)
        };
        let mut following = (0..candidates.len()).filter(follows);
        following.next().filter(|_| following.next().is_none())
    }
}

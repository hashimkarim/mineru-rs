//! Tables, charts, diagrams and structures that are drawn on a page but not
//! in its blocks: the port of `layout_vector_risk.py`, `layout_grid_risk.py`
//! and `layout_symbol_matrix_risk.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use blocks::block::{Block, Content, Kind};
use pdfdoc::paths::{Orientation, PathInfo};
use pyext::re;

use super::tables::{continued_rows, is_amount};
use super::{Proof, bbox, images, is_crop, is_upright, letters, scaled};
use crate::captions;
use crate::geom::{self, BBox, Size};

/// What is wrong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Conflict {
    /// Chemical structures without a figure.
    Bonds,
    /// A grid of coloured dots cut into strips.
    Matrix,
    /// A table, chart or diagram without one, or cut off.
    Container,
}

/// A block with its place and text.
pub struct Object<'a> {
    pub kind: Kind,
    pub bbox: BBox,
    pub text: String,
    pub block: &'a Block,
}

fn objects(blocks: &[Block]) -> Vec<Object<'_>> {
    let located = blocks.iter().filter_map(|block| Some((bbox(block)?, block)));
    located.map(|(bbox, block)| Object { kind: block.kind, bbox, text: block.plain(), block }).collect()
}

fn has_wide_spaces(object: &Object) -> bool {
    object.kind == Kind::Image && object.text.contains('\n') && re!(r"\S {2,}\S").is_match(&object.text)
}

fn is_drawn(kind: Kind) -> bool {
    is_crop(kind) || matches!(kind, Kind::Table | Kind::Code | Kind::Algorithm)
}

fn is_short_text(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::ParagraphTitle)
}

/// Whether the blocks leave room for something drawn.
pub fn may_matter(blocks: &[Block]) -> bool {
    let objects = objects(blocks);
    let small = objects.iter().filter(|o| is_short_text(o.kind) && geom::area(&o.bbox) < 0.01).count();
    let is_body = |o: &&Object| !matches!(o.kind, Kind::Header | Kind::Footer | Kind::PageNumber);
    let covered = pyext::pysum(objects.iter().filter(is_body).map(|o| geom::area(&o.bbox)));
    covered < 0.46 || small >= 9 || objects.iter().any(has_wide_spaces)
}

fn is_empty(block: &Block) -> bool {
    match &block.content {
        Content::Plain(text) => text.is_empty(),
        Content::Spans(spans) => spans.is_empty(),
        Content::Blocks(blocks) => blocks.is_empty(),
    }
}

fn distinct(values: impl IntoIterator<Item = f64>) -> Vec<f64> {
    let mut values: Vec<f64> = values.into_iter().collect();
    values.sort_by(|a, b| geom::order(*a, *b));
    values.dedup();
    values
}

fn distinct_boxes(boxes: impl IntoIterator<Item = BBox>) -> Vec<BBox> {
    let mut boxes: Vec<BBox> = boxes.into_iter().collect();
    boxes.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    boxes.dedup();
    boxes
}

fn round(v: f64) -> i64 {
    pyext::round0(v) as i64
}

fn is_coloured(fill: &[u32; 4], least: u32) -> bool {
    let [r, g, b, _] = *fill;
    r.max(g).max(b) - r.min(g).min(b) > least
}

/// What is drawn on the page, in points.
struct Drawn<'a> {
    size: Size,
    horizontal: Vec<BBox>,
    vertical: Vec<BBox>,
    paths: Vec<&'a PathInfo>,
}

/// Whether the vertical rules of a table go on far below it.
fn is_table_cut_off(object: &Object, blocks: &[Block], drawn: &Drawn) -> bool {
    let [width, height] = drawn.size;
    let [left, _, right, bottom] = scaled(&object.bbox, drawn.size);
    if object.kind != Kind::Table || right - left <= width * 0.25 {
        return false;
    }
    let goes_on =
        |b: &&BBox| left - 2.0 <= b[0] && b[0] <= right + 2.0 && b[1] < bottom - 6.0 && b[3] > bottom + 0.08 * height;
    let tracks: BTreeSet<i64> = drawn.vertical.iter().filter(goes_on).map(|b| round(b[0])).collect();
    let extent = tracks.last().zip(tracks.first()).map_or(0, |(last, first)| last - first);
    tracks.len() >= 3 && extent as f64 > 0.55 * (right - left) && continued_rows(&object.bbox, blocks) >= 3
}

/// Whether the shaded rows of a table in an image go on below it.
fn is_shading_cut_off(object: &Object, objects: &[Object], drawn: &Drawn) -> bool {
    let height = drawn.size[1];
    if !has_wide_spaces(object) {
        return false;
    }
    let [left, top, right, bottom] = scaled(&object.bbox, drawn.size);
    let mut groups: HashMap<(i64, i64, [u32; 4]), Vec<(f64, f64)>> = HashMap::new();
    for path in &drawn.paths {
        let Some(fill) = path.fill.filter(|fill| is_coloured(fill, 12)) else { continue };
        let b = &path.bbox;
        if !path.rectangles.is_empty()
            && path.filled
            && left - 2.0 <= b[0]
            && b[0] < b[2]
            && b[2] <= right + 2.0
            && geom::width(b) > (right - left) * 0.23
            && geom::height(b) >= 4.0
        {
            groups.entry((round(b[0] / 2.0), round(b[2] / 2.0), fill)).or_default().push((b[1], b[3]));
        }
    }
    groups.values().any(|bands| {
        if !bands.iter().any(|(y, _)| top <= *y && *y < bottom) {
            return false;
        }
        let mut outside: Vec<(f64, f64)> =
            bands.iter().filter(|(y, _)| bottom - 2.0 <= *y && *y < bottom + 0.47 * height).copied().collect();
        outside.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        outside.dedup();
        if outside.len() < 3 || outside[0].0 - bottom > 0.12 * height {
            return false;
        }
        let is_filled = |(y, base): &&(f64, f64)| {
            objects.iter().any(|o| {
                let top = o.bbox[1] * height;
                o.kind == Kind::Text
                    && object.bbox[0] <= o.bbox[0]
                    && o.bbox[0] < object.bbox[2]
                    && y - 3.0 <= top
                    && top <= base + 2.0
            })
        };
        let rows = distinct(outside.iter().filter(is_filled).map(|(y, _)| *y));
        rows.len() >= 3 && rows[rows.len() - 1] - rows[0] > 0.08 * height
    })
}

/// Whether numbers stand between rules as text.
fn are_numbers_loose(objects: &[Object], drawn: &Drawn) -> bool {
    let [width, height] = drawn.size;
    let is_cover = |o: &&Object| is_crop(o.kind) || o.kind == Kind::Table;
    let covers: Vec<&BBox> = objects.iter().filter(is_cover).map(|o| &o.bbox).collect();
    let is_number = |o: &&Object| {
        o.kind == Kind::Text
            && pyext::len(&o.text) < 15
            && re!(r"^[+-]?\d[\d,.%]*\Z").is_match(pyext::strip(&o.text))
            && !covers.iter().any(|c| geom::share_in(&o.bbox, c) > 0.7)
    };
    let numbers: Vec<(f64, f64)> =
        objects.iter().filter(is_number).map(|o| (o.bbox[0] * width, (o.bbox[1] + o.bbox[3]) * height / 2.0)).collect();
    let under_head = |x: f64, y: f64, bottom: f64| {
        drawn.horizontal.iter().any(|b| {
            let [left, top, right, _] = *b;
            if !(left + 4.0 < x && x < right - 4.0 && y < top && top < bottom && right - left > width * 0.22) {
                return false;
            }
            let mut bands: BTreeMap<i64, BTreeSet<i64>> = BTreeMap::new();
            for (nx, ny) in &numbers {
                if left <= *nx && *nx <= right && top < *ny && *ny <= bottom {
                    bands.entry(round(ny / 2.0)).or_default().insert(round(nx / 3.0));
                }
            }
            bands.retain(|_, columns| columns.len() >= 3);
            bands.iter().any(|(a, columns)| {
                bands.iter().any(|(b, others)| {
                    let step = b - a;
                    2 <= step
                        && step as f64 <= height * 0.04
                        && columns.iter().filter(|v| others.iter().any(|u| (**v - u).abs() <= 1)).count() >= 3
                })
            })
        })
    };
    let in_grid = |x: f64, y: f64, bottom: f64| {
        let is_bar = |b: &&BBox| {
            b[0] + 2.0 < x && x < b[2] - 2.0 && y - 2.0 <= b[1] && b[1] <= bottom + 2.0 && geom::width(b) > width * 0.22
        };
        let bars: Vec<&BBox> = drawn.horizontal.iter().filter(is_bar).collect();
        if bars.iter().map(|b| round(b[1])).collect::<BTreeSet<_>>().len() < 6 {
            return false;
        }
        let Some(hull) = geom::hull(bars) else { return false };
        let is_inside = |(a, t): &&(f64, f64)| hull[0] <= *a && *a <= hull[2] && y <= *t && *t <= bottom;
        let values: Vec<_> = numbers.iter().filter(is_inside).collect();
        let xs = distinct(values.iter().map(|(a, _)| *a));
        values.len() >= 9
            && values.iter().map(|(_, t)| round(t / 3.0)).collect::<BTreeSet<_>>().len() >= 5
            && xs[xs.len() - 1] - xs[0] > geom::width(&hull) * 0.3
    };
    let any = |count: usize, least: f64, test: &dyn Fn(f64, f64, f64) -> bool| {
        numbers.len() >= count
            && drawn.vertical.iter().filter(|b| geom::height(b) >= height * least).any(|b| test(b[0], b[1], b[3]))
    };
    any(6, 0.028, &under_head) || any(9, 0.12, &in_grid)
}

/// Whether at least three rows below the head of a table share four columns.
fn has_rows_below(cells: &[(BBox, &str)], upper: (f64, f64, f64), lower: f64, barriers: &[BBox]) -> bool {
    let (left, top, right) = upper;
    let (width, band) = (right - left, lower - top);
    let is_local = |(b, _): &&(BBox, &str)| {
        left - 1.0 <= b[0] && b[0] < b[2] && b[2] <= right + 1.0 && b[1] >= top - 1.0 && geom::width(b) < 0.45 * width
    };
    let mut local: Vec<&(BBox, &str)> = cells.iter().filter(is_local).collect();
    local.sort_by(|a, b| geom::order(a.0[1], b.0[1]));
    let is_head = |(b, _): &&&(BBox, &str)| b[3] <= lower + 1.0 && b[1] < lower - 1.0;
    let head: Vec<_> = local.iter().filter(is_head).collect();
    if head.len() < 4 {
        return false;
    }
    let first = head[0].0;
    let is_beside = |(b, _): &&&&(BBox, &str)| (b[1] - first[1]).abs() <= 0.45 * geom::height(&first);
    let head: Vec<_> = head.iter().filter(is_beside).collect();
    if head.iter().filter(|(_, text)| letters(text) >= 2).count() < 2 {
        return false;
    }
    let mut names: Vec<BBox> = head.iter().map(|(b, _)| *b).collect();
    names.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    if names.len() < 4
        || names[names.len() - 1][2] - names[0][0] < 0.65 * width
        || names.windows(2).any(|pair| pair[0][2] >= pair[1][0])
    {
        return false;
    }
    let separators: Vec<f64> = names.windows(2).map(|pair| (pair[0][2] + pair[1][0]) / 2.0).collect();
    let ends = barriers.iter().filter(|b| b[1] > lower && right.min(b[2]) - left.max(b[0]) > 0.55 * width);
    let stop = geom::smallest(ends.map(|b| b[1])).unwrap_or(f64::INFINITY);
    let mut rows: Vec<(f64, f64, BTreeSet<usize>)> = Vec::new();
    for (b, _) in local {
        let y = b[1];
        if y < lower - 1.0 {
            continue;
        }
        if y >= stop || rows.last().map_or(y - lower > band, |row| y - row.1 > 3.0 * band) {
            break;
        }
        let column = separators.partition_point(|s| *s <= geom::center_x(b));
        if (column > 0 && b[0] < separators[column - 1] - 1.0) || separators.get(column).is_some_and(|s| b[2] > s + 1.0)
        {
            continue;
        }
        match rows.last_mut() {
            Some(row) if y - row.0 <= f64::min(4.0, 0.3 * band) => {
                row.1 = row.1.max(b[3]);
                row.2.insert(column);
            }
            _ => rows.push((y, b[3], BTreeSet::from([column]))),
        }
    }
    rows.retain(|row| row.2.len() >= 4);
    rows.iter().enumerate().any(|(i, (start, _, columns))| {
        let mut common = columns.clone();
        let mut matched = 1;
        rows[i + 1..].iter().any(|(_, end, columns)| {
            let shared: BTreeSet<usize> = common.intersection(columns).copied().collect();
            if shared.len() < 4 {
                return false;
            }
            common = shared;
            matched += 1;
            matched >= 3 && end - start >= 2.0 * band
        })
    })
}

/// Whether a table with rules around its head fell into blocks.
fn has_ruled_fragments(objects: &[Object], proof: &Proof) -> bool {
    let (size, rules) = (proof.size, &proof.drawings().lines);
    if rules.len() < 2 || objects.len() < 16 {
        return false;
    }
    let containers: Vec<BBox> = objects.iter().filter(|o| is_drawn(o.kind)).map(|o| o.bbox).collect();
    let mut by_angle: BTreeMap<i32, Vec<(BBox, &str)>> = BTreeMap::new();
    for object in objects {
        let is_text = is_short_text(object.kind) || object.kind == Kind::DocTitle;
        let angle = object.block.hints.angle;
        if is_text && !super::is_blank(&object.text) && matches!(angle, 0 | 90 | 180 | 270) {
            by_angle.entry(angle).or_default().push((object.bbox, &object.text));
        }
    }
    by_angle.into_iter().filter(|(_, items)| items.len() >= 16).any(|(angle, items)| {
        let [width, height] = geom::upright_size(size, angle);
        let along = if matches!(angle, 90 | 270) { Orientation::Vertical } else { Orientation::Horizontal };
        let mut rails: Vec<(f64, f64, f64)> = rules
            .iter()
            .filter(|line| line.orientation == along)
            .map(|line| geom::upright(&line.bbox, size, angle))
            .filter(|b| geom::width(b) >= 0.25 * width)
            .map(|b| (b[0], geom::center_y(&b), b[2]))
            .collect();
        if rails.len() < 2 {
            return false;
        }
        let place = |b: &BBox| geom::upright(&scaled(b, size), size, angle);
        let is_free = |(b, _): &&(BBox, &str)| !containers.iter().any(|c| geom::share_in(b, c) >= 0.75);
        let cells: Vec<(BBox, &str)> = items.iter().filter(is_free).map(|(b, text)| (place(b), *text)).collect();
        if cells.len() < 16 {
            return false;
        }
        let barriers: Vec<BBox> = containers.iter().map(place).chain(cells.iter().map(|(b, _)| *b)).collect();
        rails.sort_by(|a, b| geom::order(a.1, b.1));
        rails.iter().enumerate().any(|(i, upper)| {
            rails[i + 1..].iter().take_while(|other| other.1 - upper.1 <= 0.09 * height).any(|other| {
                other.1 - upper.1 >= 4.0
                    && (other.0 - upper.0).abs().max((other.2 - upper.2).abs()) <= 0.012 * width
                    && has_rows_below(&cells, *upper, other.1, &barriers)
            })
        })
    })
}

/// Whether rows of numbers go on between the rules beyond the edge of a table.
/// All heights are negative if they go on above it.
fn has_detached_numbers(objects: &[Object], left: f64, right: f64, edge: f64, rails: &[f64], is_upward: bool) -> bool {
    let width = right - left;
    let mut stop = rails[rails.len() - 1];
    let (mut cells, mut ink): (Vec<(f64, f64, f64)>, Vec<f64>) = Default::default();
    for object in objects {
        let [x, mut y, end, mut base] = object.bbox;
        if is_upward {
            (y, base) = (-base, -y);
        }
        if base <= edge || y >= stop || end <= left || x >= right {
            continue;
        }
        let is_title = is_short_text(object.kind) || object.kind == Kind::DocTitle;
        if is_drawn(object.kind)
            || object.kind == Kind::Caption
            || (is_title && (end - x > 0.55 * width || captions::is_caption(&object.text)))
        {
            stop = stop.min(y);
            continue;
        }
        let center = (y + base) / 2.0;
        let text = pyext::strip(&object.text);
        let middle = (x + end) / 2.0;
        if left <= middle && middle <= right && !text.is_empty() {
            ink.push(center);
        }
        if is_short_text(object.kind)
            && is_upright(object.block)
            && left <= x
            && x < end
            && end <= right
            && end - x <= 0.2 * width
            && 0.0 < base - y
            && base - y <= 0.035
            && is_amount(text)
        {
            cells.push((center, base - y, end));
        }
    }
    if cells.len() < 12 {
        return false;
    }
    for (above, below) in [edge].iter().chain(rails).zip(rails) {
        if below - above > 0.026 && !ink.iter().any(|y| above <= y && y <= below) {
            stop = stop.min(*above);
            break;
        }
    }
    cells.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let mut rows: Vec<(f64, f64, Vec<f64>)> = Vec::new();
    for (center, height, end) in cells {
        if center >= stop {
            break;
        }
        match rows.last_mut() {
            Some(row) if center - row.0 <= 0.4 * height.min(row.1) => row.2.push(end),
            _ => rows.push((center, height, vec![end])),
        }
    }
    rows.retain(|row| row.2.len() >= 3);
    rows.iter_mut().for_each(|row| row.2.sort_by(|a, b| geom::order(*a, *b)));
    let rail_at = |y: f64| rails.partition_point(|rail| *rail <= y);
    rows.iter().enumerate().take_while(|(_, row)| row.0 - edge <= 0.1).any(|(i, (first, _, edges))| {
        let mut tracks: Vec<f64> = Vec::new();
        for edge in edges {
            if tracks.last().is_none_or(|last| edge - last > 0.024 * width) {
                tracks.push(*edge);
            }
        }
        let mut matched = 1;
        rows[i + 1..].iter().any(|(y, _, edges)| {
            let is_shared = |x: &&f64| edges.iter().any(|e| (**x - e).abs() <= 0.012 * width);
            let shared: Vec<f64> = tracks.iter().filter(is_shared).copied().collect();
            if shared.len() < 3 || shared[shared.len() - 1] - shared[0] < 0.3 * width {
                return false;
            }
            matched += 1;
            tracks = shared;
            matched >= 4 && rail_at(*y) > rail_at(*first)
        })
    })
}

/// Whether a table takes in only a part of the rows between its rules.
fn is_table_partial(objects: &[Object], proof: &Proof) -> bool {
    let is_wide = |o: &&Object| o.kind == Kind::Table && is_upright(o.block) && geom::width(&o.bbox) >= 0.25;
    let tables: Vec<&BBox> = objects.iter().filter(is_wide).map(|o| &o.bbox).collect();
    if tables.is_empty() || objects.len() < 13 || proof.drawings().lines.len() < 4 {
        return false;
    }
    let [width, height] = proof.size;
    let rules: Vec<(f64, f64, f64)> =
        proof.drawings().horizontal().map(|b| (b[0] / width, (b[1] + b[3]) / (2.0 * height), b[2] / width)).collect();
    tables.into_iter().any(|b| {
        let [left, top, right, bottom] = *b;
        let tolerance = 0.008 * (right - left);
        let is_like = |r: &&(f64, f64, f64)| (r.0 - left).abs().max((r.2 - right).abs()) <= tolerance;
        let rails = distinct(rules.iter().filter(is_like).map(|r| r.1));
        rails.len() >= 4
            && [false, true].into_iter().any(|is_upward| {
                let (inner, edge) = if is_upward { (-bottom, -top) } else { (top, bottom) };
                let levels: Vec<f64> = if is_upward { rails.iter().rev().map(|y| -y).collect() } else { rails.clone() };
                if !levels.iter().any(|y| inner - 0.003 <= *y && *y < edge - 0.008)
                    || !levels.iter().any(|y| (y - edge).abs() <= 0.003)
                {
                    return false;
                }
                let mut outside: Vec<f64> = Vec::new();
                for y in &levels[levels.partition_point(|y| *y <= edge + 0.003)..] {
                    if y - outside.last().unwrap_or(&edge) > 0.08 {
                        break;
                    }
                    outside.push(*y);
                }
                outside.len() >= 2 && has_detached_numbers(objects, left, right, edge, &outside, is_upward)
            })
    })
}

/// Whether chains of slanted strokes with short labels are in no figure.
fn has_loose_bonds(objects: &[Object], drawn: &Drawn) -> bool {
    if drawn.paths.len() < 9 {
        return false;
    }
    let is_owner = |o: &&Object| is_drawn(o.kind) || o.kind == Kind::Equation;
    let owners: Vec<&BBox> = objects.iter().filter(is_owner).map(|o| &o.bbox).collect();
    let is_label = |o: &&Object| {
        is_short_text(o.kind)
            && (1..=12).contains(&pyext::len(pyext::strip(&o.text)))
            && geom::width(&o.bbox) <= 0.16
            && geom::height(&o.bbox) <= 0.035
            && !owners.iter().any(|owner| geom::share_in(&o.bbox, owner) >= 0.5)
    };
    let labels: Vec<&BBox> = objects.iter().filter(is_label).map(|o| &o.bbox).collect();
    if labels.len() < 4 {
        return false;
    }
    let [width, height] = drawn.size;
    let stroke = |path: &&PathInfo| {
        let (w, h) = (geom::width(&path.bbox), geom::height(&path.bbox));
        let is_stroke = path.segments == 2 && path.stroked && !path.filled && path.rectangles.is_empty();
        if !is_stroke || !(0.006 * width <= w && w <= 0.045 * width && 0.35 * w <= h && h <= 2.0 * w) {
            return None;
        }
        let [x, y, r, b] = path.bbox;
        let place = [x / width, y / height, r / width, b / height];
        (!owners.iter().any(|owner| geom::share_in(&place, owner) >= 0.25)).then_some(place)
    };
    let mut chains: Vec<(BBox, usize)> = Vec::new();
    for b in distinct_boxes(drawn.paths.iter().filter_map(stroke)) {
        let (w, h) = (geom::width(&b), geom::height(&b));
        let goes_on = |(c, _): &&mut (BBox, usize)| {
            (b[0] - c[2]).abs() <= 0.2 * w && (b[1] - c[1]).abs().max((b[3] - c[3]).abs()) <= 0.25 * h
        };
        match chains.iter_mut().find(goes_on) {
            Some((chain, count)) => {
                chain[2] = b[2];
                *count += 1;
            }
            None => chains.push((b, 1)),
        }
    }
    let mut labelled: Vec<(f64, BTreeSet<usize>)> = Vec::new();
    for (b, count) in chains.iter().filter(|(_, count)| *count >= 3) {
        let is_near = |label: &BBox| {
            f64::max(b[1] - label[3], label[1] - b[3]) <= 0.5 * geom::height(b)
                && f64::max(b[0] - label[2], label[0] - b[2]) <= 4.5 * geom::width(b) / *count as f64
        };
        let near: BTreeSet<usize> = (0..labels.len()).filter(|i| is_near(labels[*i])).collect();
        if !near.is_empty() {
            labelled.push((b[1], near));
        }
    }
    labelled.iter().any(|(top, _)| {
        let local: Vec<_> = labelled.iter().filter(|(y, _)| top <= y && *y <= top + 0.12).collect();
        local.len() >= 3 && local.iter().flat_map(|(_, ids)| ids).collect::<BTreeSet<_>>().len() >= 4
    })
}

/// Whether axes with curves or dots, or framed boxes with lines between
/// them, are in no figure.
fn misses_figure(objects: &[Object], drawn: &Drawn) -> bool {
    let size = drawn.size;
    let [width, height] = size;
    let is_cover = |o: &&Object| {
        is_drawn(o.kind) || o.kind == Kind::Equation || (o.kind == Kind::Text && pyext::len(&o.text) > 90)
    };
    let covers: Vec<BBox> = objects.iter().filter(is_cover).map(|o| scaled(&o.bbox, size)).collect();
    let area = width * height;
    let (mut frames, mut nodes, mut traces, mut dots) = (Vec::new(), Vec::new(), Vec::new(), Vec::new());
    for path in &drawn.paths {
        let b = path.bbox;
        let (w, h) = (geom::width(&b), geom::height(&b));
        if w <= 0.0 || h <= 0.0 {
            continue;
        }
        let segments = path.segments;
        if (!path.rectangles.is_empty() || segments <= 6)
            && 0.02 * area <= w * h
            && w * h <= 0.78 * area
            && w > 0.15 * width
            && h > 0.07 * height
        {
            frames.push(b);
        }
        if (4..=28).contains(&segments)
            && 0.045 * width < w
            && w < 0.65 * width
            && 0.016 * height < h
            && h < 0.29 * height
            && 1.1 < w / h
            && w / h < 18.0
        {
            nodes.push(b);
        }
        if path.stroked && segments >= 8 && w > 0.1 * width && h > 0.021 * height {
            traces.push(b);
        }
        if path.filled
            && path.fill.is_some_and(|fill| is_coloured(&fill, 18))
            && segments >= 10
            && 2.0 <= w
            && w <= 0.04 * width
            && (0.7..=1.45).contains(&(w / h))
        {
            dots.push(b);
        }
    }
    has_plot(distinct_boxes(frames), &covers, &traces, &dots, drawn)
        || has_diagram(distinct_boxes(nodes), &covers, drawn)
}

fn has_plot(mut frames: Vec<BBox>, covers: &[BBox], traces: &[BBox], dots: &[BBox], drawn: &Drawn) -> bool {
    frames.sort_by(|a, b| geom::order(geom::area(b), geom::area(a)));
    frames.iter().take(64).any(|frame| {
        let [x, y, right, bottom] = *frame;
        let (w, h) = (right - x, bottom - y);
        let is_axis_x =
            |b: &BBox| b[0] <= x + 0.18 * w && b[2] >= right - 0.18 * w && y - 2.0 <= b[1] && b[1] <= bottom + 2.0;
        let is_axis_y =
            |b: &BBox| b[1] <= y + 0.18 * h && b[3] >= bottom - 0.18 * h && x - 2.0 <= b[0] && b[0] <= right + 2.0;
        if geom::covered_area(frame, covers) >= 0.45 * w * h
            || !drawn.horizontal.iter().any(is_axis_x)
            || !drawn.vertical.iter().any(is_axis_y)
        {
            return false;
        }
        let is_curve =
            |b: &&BBox| geom::share_in(b, frame) > 0.9 && geom::width(b) > 0.4 * w && geom::height(b) > 0.1 * h;
        if distinct_boxes(traces.iter().filter(is_curve).copied()).len() >= 2 {
            return true;
        }
        let is_inside =
            |b: &&BBox| x <= b[0] && b[0] < b[2] && b[2] <= right && y <= b[1] && b[1] < b[3] && b[3] <= bottom;
        let points: BTreeSet<(i64, i64)> =
            dots.iter().filter(is_inside).map(|b| (round(geom::center_x(b)), round(geom::center_y(b)))).collect();
        let xs: BTreeSet<i64> = points.iter().map(|p| p.0).collect();
        let ys: BTreeSet<i64> = points.iter().map(|p| p.1).collect();
        let extent = |values: &BTreeSet<i64>| values.last().zip(values.first()).map_or(0, |(b, a)| b - a) as f64;
        points.len() >= 7 && xs.len() >= 5 && ys.len() >= 5 && extent(&xs) > 0.35 * w && extent(&ys) > 0.22 * h
    })
}

fn has_diagram(mut nodes: Vec<BBox>, covers: &[BBox], drawn: &Drawn) -> bool {
    if !(3..=300).contains(&nodes.len()) {
        return false;
    }
    let [width, height] = drawn.size;
    nodes.retain(|node| geom::covered_area(node, covers) < 0.5 * geom::area(node));
    // The heads of arrows, by the points of the page's width they cover.
    let mut tips: HashMap<i64, Vec<(f64, f64)>> = HashMap::new();
    for path in drawn.paths.iter().filter(|p| p.filled && matches!(p.segments, 3 | 4)) {
        let b = &path.bbox;
        if (0.6..=7.0).contains(&geom::width(b)) && (0.6..=7.0).contains(&geom::height(b)) {
            for column in b[0] as i64..=b[2] as i64 {
                tips.entry(column).or_default().push((b[1], b[3]));
            }
        }
    }
    let mut neighbours: Vec<BTreeSet<usize>> = vec![BTreeSet::new(); nodes.len()];
    for b in &drawn.vertical {
        let length = geom::height(b);
        if length < height * 0.009 || length > height * 0.3 {
            continue;
        }
        let middle = geom::center_x(b);
        let heads = tips.get(&(middle as i64)).map_or(&[][..], Vec::as_slice);
        let above = heads.iter().filter(|(_, end)| (end - b[1]).abs() < 1.0).map(|(top, _)| *top);
        let below = heads.iter().filter(|(top, _)| (top - b[3]).abs() < 1.0).map(|(_, end)| *end);
        let (upper, lower) = (above.fold(b[1], f64::min), below.fold(b[3], f64::max));
        let at = |edge: usize, y: f64| -> Vec<usize> {
            let is_at = |i: &usize| {
                let n = &nodes[*i];
                n[0] + 1.0 < middle && middle < n[2] - 1.0 && (n[edge] - y).abs() < 2.0
            };
            (0..nodes.len()).filter(is_at).collect()
        };
        let below = at(1, lower);
        for a in at(3, upper) {
            for b in &below {
                neighbours[a].insert(*b);
                neighbours[*b].insert(a);
            }
        }
    }
    neighbours.iter().enumerate().any(|(i, adjacent)| {
        let place = |n: &BBox| (round((n[0] + n[2]) / 8.0), round((n[1] + n[3]) / 8.0));
        let places: BTreeSet<(i64, i64)> = adjacent.iter().map(|j| place(&nodes[*j])).collect();
        let region = adjacent.iter().fold(nodes[i], |region, j| geom::union(&region, &nodes[*j]));
        places.len() >= 2 && geom::area(&region) > 0.038 * width * height
    })
}

/// What the drawings of a page show to be wrong with its blocks.
pub fn conflict(blocks: &[Block], proof: &Proof) -> Option<Conflict> {
    let objects = objects(blocks);
    let drawings = proof.drawings();
    let horizontal: Vec<BBox> = drawings.horizontal().copied().collect();
    if has_ruled_fragments(&objects, proof)
        || is_table_partial(&objects, proof)
        || images::holds_table_and_prose(&objects, proof, &horizontal)
    {
        return Some(Conflict::Container);
    }
    let paths: Vec<&PathInfo> = drawings.paths.iter().filter(|p| p.filled || p.stroked).collect();
    if paths.len() < 3 {
        return None;
    }
    let vertical = drawings.vertical().copied().collect();
    let drawn = Drawn { size: proof.size, horizontal, vertical, paths };
    if objects.iter().any(|o| is_table_cut_off(o, blocks, &drawn) || is_shading_cut_off(o, &objects, &drawn))
        || are_numbers_loose(&objects, &drawn)
    {
        return Some(Conflict::Container);
    }
    if has_symbol_matrix(&objects, &drawn) {
        return Some(Conflict::Matrix);
    }
    if misses_figure(&objects, &drawn) {
        return Some(Conflict::Container);
    }
    has_loose_bonds(&objects, &drawn).then_some(Conflict::Bonds)
}

/// The space between two wide strips.
struct Gap {
    upper: BBox,
    lower: BBox,
    left: f64,
    right: f64,
}

fn strip_gaps(owners: &[BBox], [width, height]: Size) -> Vec<Gap> {
    let is_strip =
        |b: &&BBox| geom::width(b) >= 0.25 * width && 0.0 < geom::height(b) && geom::height(b) <= 0.12 * height;
    let mut strips: Vec<BBox> = owners.iter().filter(is_strip).copied().collect();
    strips.sort_by(|a, b| geom::order(a[1], b[1]));
    let mut out = Vec::new();
    for (i, upper) in strips.iter().enumerate() {
        for lower in strips[i + 1..].iter().take_while(|lower| lower[1] - upper[3] <= 0.12 * height) {
            let (left, right) = (upper[0].max(lower[0]), upper[2].min(lower[2]));
            if lower[1] > upper[3] && right - left >= 0.2 * width {
                out.push(Gap { upper: *upper, lower: *lower, left, right });
            }
        }
    }
    out
}

/// The first of values close to each other, for each of them.
fn anchors(values: impl Iterator<Item = f64>, tolerance: f64) -> Vec<(f64, f64)> {
    let mut anchor = f64::NEG_INFINITY;
    let place = |value: f64| {
        if value - anchor > tolerance {
            anchor = value;
        }
        (value, anchor)
    };
    distinct(values).into_iter().map(place).collect()
}

/// A row of dots: its height, and the place and colour of each.
type Dots = (f64, Vec<(f64, [u32; 3])>);

/// Rows of filled dots of one size, with this size.
fn symbol_rows(drawn: &Drawn) -> Vec<(f64, Vec<Dots>)> {
    struct Mark {
        width: f64,
        x: f64,
        y: f64,
        colour: [u32; 3],
    }
    let widest = 0.05 * drawn.size[0].min(drawn.size[1]);
    let mark = |path: &&PathInfo| {
        let [r, g, b, _] = path.fill.filter(|_| path.filled)?;
        let (width, height) = (geom::width(&path.bbox), geom::height(&path.bbox));
        let is_dot =
            r.min(g).min(b) < 250 && 1.0 <= width && width <= widest && 0.8 * width <= height && height <= 1.25 * width;
        let (x, y) = (geom::center_x(&path.bbox), geom::center_y(&path.bbox));
        is_dot.then_some(Mark { width, x, y, colour: [r, g, b] })
    };
    let mut marks: Vec<Mark> = drawn.paths.iter().filter_map(mark).collect();
    let key = |m: &Mark| (m.width, m.x, m.y, m.colour);
    marks.sort_by(|a, b| key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal));
    let mut groups: Vec<Vec<Mark>> = Vec::new();
    for mark in marks {
        match groups.last_mut() {
            Some(group) if mark.width <= 1.25 * group[0].width => group.push(mark),
            _ => groups.push(vec![mark]),
        }
    }
    let rows_of = |group: &Vec<Mark>| {
        let diameter = geom::median(group.iter().map(|m| m.width));
        let xs = anchors(group.iter().map(|m| m.x), 0.2 * diameter);
        let ys = anchors(group.iter().map(|m| m.y), 0.2 * diameter);
        let at = |anchors: &[(f64, f64)], v: f64| anchors[anchors.partition_point(|a| a.0 < v)].1;
        let mut rows: Vec<Dots> = Vec::new();
        for mark in group {
            let (x, y) = (at(&xs, mark.x), at(&ys, mark.y));
            let row = rows.iter().position(|row| row.0 == y).unwrap_or_else(|| {
                rows.push((y, Vec::new()));
                rows.len() - 1
            });
            match rows[row].1.iter_mut().find(|dot| dot.0 == x) {
                Some(dot) => dot.1 = mark.colour,
                None => rows[row].1.push((x, mark.colour)),
            }
        }
        rows.retain(|row| row.1.len() >= 4);
        rows.sort_by(|a, b| geom::order(a.0, b.0));
        (diameter, rows)
    };
    groups.iter().filter(|group| group.len() >= 16).map(rows_of).collect()
}

/// Whether rows of dots go on from one strip to the next without a block.
fn fills_gap(rows: &[Dots], diameter: f64, gap: &Gap, owners: &[BBox], width: f64) -> bool {
    let is_between = |x: f64| gap.left <= x && x <= gap.right;
    let local: Vec<&Dots> = rows
        .iter()
        .filter(|(y, dots)| {
            gap.upper[1] <= *y && *y <= gap.lower[3] && dots.iter().filter(|dot| is_between(dot.0)).count() >= 4
        })
        .collect();
    let top = local.iter().rposition(|row| row.0 <= gap.upper[3]);
    let bottom = local.iter().position(|row| row.0 >= gap.lower[1]);
    let Some((top, bottom)) = top.zip(bottom).filter(|(top, bottom)| *bottom >= top + 3) else { return false };
    let band = &local[top..=bottom];
    let steps = distinct(band.windows(2).map(|pair| pair[1].0 - pair[0].0));
    let (least, most) = (steps[0], steps[steps.len() - 1]);
    if least < 0.8 * diameter || most > f64::min(4.0 * diameter, 1.6 * least) {
        return false;
    }
    let is_shared = |x: &f64| band.iter().all(|(_, dots)| dots.iter().any(|dot| dot.0 == *x));
    let shared = distinct(band[0].1.iter().map(|dot| dot.0).filter(|x| is_between(*x)).filter(is_shared));
    if shared.len() < 4 || shared[shared.len() - 1] - shared[0] < 0.2 * width {
        return false;
    }
    let colours: BTreeSet<[u32; 3]> =
        band.iter().flat_map(|(_, dots)| dots).filter(|dot| shared.contains(&dot.0)).map(|dot| dot.1).collect();
    let is_loose = |(y, _): &&&Dots| {
        let beside: Vec<&BBox> = owners.iter().filter(|b| b[1] <= *y && *y <= b[3]).collect();
        shared.iter().filter(|x| !beside.iter().any(|b| b[0] <= **x && **x <= b[2])).count() >= 4
    };
    colours.len() >= 2 && band[1..band.len() - 1].iter().filter(is_loose).count() >= 2
}

fn has_symbol_matrix(objects: &[Object], drawn: &Drawn) -> bool {
    if drawn.paths.len() < 16 {
        return false;
    }
    let is_owner = |o: &&Object| is_drawn(o.kind) || o.kind == Kind::Equation;
    let owners: Vec<BBox> = objects.iter().filter(is_owner).map(|o| scaled(&o.bbox, drawn.size)).collect();
    let gaps = strip_gaps(&owners, drawn.size);
    if gaps.is_empty() {
        return false;
    }
    let groups = symbol_rows(drawn);
    gaps.iter().any(|gap| groups.iter().any(|(diameter, rows)| fills_gap(rows, *diameter, gap, &owners, drawn.size[0])))
}

/// Pieces of one rule as one: its place, start and end.
fn joined_rules(parts: &[(f64, f64, f64)]) -> Vec<(f64, f64, f64)> {
    let mut tracks: BTreeMap<i64, Vec<(f64, f64)>> = BTreeMap::new();
    for (at, start, end) in parts {
        tracks.entry(round(*at)).or_default().push((*start, *end));
    }
    let mut out = Vec::new();
    for (at, mut intervals) in tracks {
        intervals.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        let (mut start, mut end) = intervals[0];
        for (a, b) in intervals {
            if a > end + 1.5 {
                out.push((at as f64, start, end));
                (start, end) = (a, b);
            } else {
                end = end.max(b);
            }
        }
        out.push((at as f64, start, end));
    }
    out
}

/// Whether text stands in the cells of a grid that is in no table.
fn is_populated(blocks: &[Block], size: Size, xs: &[f64], ys: &[f64]) -> bool {
    let [width, height] = size;
    let region = [xs[0] / width, ys[0] / height, xs[xs.len() - 1] / width, ys[ys.len() - 1] / height];
    let (mut rows, mut columns) = (BTreeSet::new(), BTreeSet::new());
    let mut count = 0;
    for block in blocks {
        let Some(b) = block.bbox else { continue };
        let is_table = block.kind == Kind::Table;
        if (is_table || is_crop(block.kind)) && geom::share_in(&region, &b) >= if is_table { 0.5 } else { 0.6 } {
            return false;
        }
        if !is_short_text(block.kind) || is_empty(block) || geom::share_in(&b, &region) < 0.75 {
            continue;
        }
        count += 1;
        let b = scaled(&b, size);
        let column = xs.partition_point(|x| *x <= geom::center_x(&b));
        let row = ys.partition_point(|y| *y <= geom::center_y(&b));
        if (1..xs.len()).contains(&column)
            && (1..ys.len()).contains(&row)
            && b[0] >= xs[column - 1] - 2.0
            && b[2] <= xs[column] + 2.0
        {
            rows.insert(row);
            columns.insert(column);
        }
    }
    count >= 5 || (columns.len() >= 2 && rows.len() >= 2)
}

fn has_grid(
    blocks: &[Block],
    size: Size,
    horizontal: &[(f64, f64, f64)],
    vertical: &[(f64, f64, f64)],
    are_boxes: bool,
) -> bool {
    let (horizontal, vertical) = (joined_rules(horizontal), joined_rules(vertical));
    let (least_width, least_height) = if are_boxes { (4.0, 4.0) } else { (size[0] * 0.3, size[1] * 0.1) };
    let mut bands: Vec<(f64, f64)> =
        vertical.iter().map(|rule| (rule.1, rule.2)).filter(|(top, bottom)| bottom - top >= least_height).collect();
    bands.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    bands.dedup();
    bands.into_iter().any(|(top, bottom)| {
        let spans = |rule: &&(f64, f64, f64)| rule.1 <= top + 2.0 && rule.2 >= bottom - 2.0;
        let tracks = distinct(vertical.iter().filter(spans).map(|rule| rule.0));
        if tracks.len() < 3 {
            return false;
        }
        let mut levels: Vec<(Vec<f64>, Vec<f64>)> = Vec::new();
        for (y, left, right) in &horizontal {
            if !(top - 2.0 <= *y && *y <= bottom + 2.0 && right - left >= least_width - 2.0) {
                continue;
            }
            let xs: Vec<f64> = tracks.iter().filter(|x| left - 2.0 <= **x && **x <= right + 2.0).copied().collect();
            if xs.len() < 3 {
                continue;
            }
            match levels.iter_mut().find(|(known, _)| *known == xs) {
                Some((_, ys)) => ys.push(*y),
                None => levels.push((xs, vec![*y])),
            }
        }
        levels.iter().any(|(xs, _)| {
            let covers = |(o, _): &&(Vec<f64>, Vec<f64>)| o[0] <= xs[0] && o[o.len() - 1] >= xs[xs.len() - 1];
            let ys = distinct(levels.iter().filter(covers).flat_map(|(_, ys)| ys).copied());
            ys.len() >= 4 && ys[ys.len() - 1] - ys[0] >= least_height && is_populated(blocks, size, xs, &ys)
        })
    })
}

/// Whether a drawn grid holds text but is no table.
pub fn has_unowned_grid(blocks: &[Block], proof: &Proof) -> bool {
    let drawings = proof.drawings();
    let horizontal: Vec<_> = drawings.horizontal().map(|b| (geom::center_y(b), b[0], b[2])).collect();
    let vertical: Vec<_> = drawings.vertical().map(|b| (geom::center_x(b), b[1], b[3])).collect();
    if horizontal.len() >= 4 && vertical.len() >= 3 && has_grid(blocks, proof.size, &horizontal, &vertical, false) {
        return true;
    }
    let boxes = drawings.paths.iter().filter(|p| p.stroked).flat_map(|p| &p.rectangles);
    let boxes = distinct_boxes(boxes.filter(|b| geom::width(b) > 2.0 && geom::height(b) > 2.0).copied());
    if boxes.len() < 6 {
        return false;
    }
    let horizontal: Vec<_> = boxes.iter().flat_map(|b| [(b[1], b[0], b[2]), (b[3], b[0], b[2])]).collect();
    let vertical: Vec<_> = boxes.iter().flat_map(|b| [(b[0], b[1], b[3]), (b[2], b[1], b[3])]).collect();
    has_grid(blocks, proof.size, &horizontal, &vertical, true)
}

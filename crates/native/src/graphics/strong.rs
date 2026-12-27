//! Figures that the drawings of a page prove by themselves.

use std::collections::BTreeSet;

use docvortex_core::rule_graphics;
use pdfdoc::paths::PathInfo;
use pyext::re;

use super::{Number, figure_caption, frames, is_number, labels, usual_height};
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::model::{Char, Line};
use crate::source::Source;
use crate::tables;

fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

/// Groups of paths that lie close together.
pub fn path_groups(boxes: &[BBox], em: f64) -> Vec<Vec<usize>> {
    rule_graphics::isolated_path_groups(boxes, em).unwrap_or_default()
}

/// Whether the boxes of ideographs are much higher than their ink, so that
/// rows of a table cannot be told by the characters' boxes.
pub fn has_inflated_cjk(chars: &[std::sync::Arc<Char>]) -> bool {
    let Some((width, ink, loose)) = cjk_metrics(chars) else { return false };
    width > 0.0 && loose >= 2.2 * width && 0.5 * width <= ink && ink <= 1.4 * width
}

pub(crate) fn is_ideograph(text: &str) -> bool {
    let mut chars = text.chars();
    chars.next().is_some_and(|c| ('\u{4e00}'..='\u{9fff}').contains(&c)) && chars.next().is_none()
}

/// The usual width, height of the ink and height of at least 20 ideographs.
fn cjk_metrics(chars: &[std::sync::Arc<Char>]) -> Option<(f64, f64, f64)> {
    let anchors: Vec<(&BBox, &BBox)> =
        chars.iter().filter(|c| is_ideograph(&c.text)).filter_map(|c| Some((&c.bbox, c.tight.as_ref()?))).collect();
    if anchors.len() < 20 {
        return None;
    }
    let width = geom::median(anchors.iter().map(|(b, _)| geom::width(b)));
    let ink = geom::median(anchors.iter().map(|(_, t)| geom::height(t)));
    Some((width, ink, geom::median(anchors.iter().map(|(b, _)| geom::height(b)))))
}

/// The size of the text where the characters' boxes exaggerate it.
pub fn em_of(source: &Source, otherwise: f64) -> f64 {
    match cjk_metrics(&source.chars) {
        Some((width, ink, _))
            if width > 0.0 && otherwise >= 2.2 * width && 0.5 * width <= ink && ink <= 1.4 * width =>
        {
            width
        }
        _ => otherwise,
    }
}

/// All of them, without those that lie in others. Marks captions it finds.
pub fn boxes(source: &mut Source) -> Vec<BBox> {
    if source.paths.is_empty() && source.images.is_empty() {
        return Vec::new();
    }
    let em = em_of(source, usual_height(&source.lines(), 1.0));
    let mut found = isolated(source);
    found.extend(diagrams(source, em));
    found.extend(stacked_columns(source, em));
    found.extend(raster_plots(source));
    found.extend(bars(source, em));
    found.extend(rings(source, em));
    found.extend(filled_containers(&source.paths, source.size, em));
    found.extend(axes(&source.paths, source.size, em));
    found.extend(framed(source, em));
    found.sort_by(|a, b| geom::order(geom::area(b), geom::area(a)));
    let mut kept: Vec<BBox> = Vec::new();
    for bbox in found {
        if kept.iter().any(|k| geom::share_in(&bbox, k) >= 0.9) {
            continue;
        }
        let (over, rest): (Vec<BBox>, Vec<BBox>) = kept.iter().partition(|k| geom::share_of_smaller(&bbox, k) >= 0.75);
        kept = rest;
        kept.push(over.iter().fold(bbox, |a, b| geom::union(&a, b)));
    }
    kept.sort_by(by_place);
    kept
}

/// By top, left, bottom and right.
pub(crate) fn by_place(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    let key = |b: &BBox| [b[1], b[0], b[3], b[2]];
    key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
}

/// Small drawings that stand free, such as logos.
pub fn isolated(source: &Source) -> Vec<BBox> {
    let lines = source.lines();
    let em = usual_height(&lines, 10.0);
    let [width, height] = source.size;
    let area = width * height;
    let is_part = |p: &&PathInfo| {
        let own = geom::area(&p.bbox);
        p.form_depth == 0
            && (p.filled || p.stroked)
            && p.rectangles.is_empty()
            && p.segments >= 8
            && own > 0.0
            && own <= 0.06 * area
    };
    let paths: Vec<&PathInfo> = source.paths.iter().filter(is_part).collect();
    let boxes: Vec<BBox> = paths.iter().map(|p| p.bbox).collect();
    let mut output = Vec::new();
    for group in path_groups(&boxes, em) {
        let bbox = hull(group.iter().map(|i| &boxes[*i]));
        let share = geom::area(&bbox) / area;
        let is_detailed =
            |i: &usize| paths[*i].segments >= 20 && geom::width(&boxes[*i]).min(geom::height(&boxes[*i])) >= 1.5 * em;
        if !(0.0005..=0.06).contains(&share)
            || geom::width(&bbox).min(geom::height(&bbox)) < 2.5 * em
            || group.iter().map(|i| paths[*i].segments).sum::<i32>() < 30
            || !group.iter().any(is_detailed)
        {
            continue;
        }
        let edges =
            [bbox[0] <= 0.2 * em, bbox[1] <= 0.2 * em, bbox[2] >= width - 0.2 * em, bbox[3] >= height - 0.2 * em];
        let colours: BTreeSet<_> = group.iter().filter(|i| paths[**i].filled).map(|i| paths[*i].fill).collect();
        let at_corner = edges.iter().filter(|e| **e).count() >= 2;
        if at_corner && (group.len() < 8 || colours.len() < 3)
            || lines.iter().any(|l| geom::share_in(&l.bbox, &bbox) > 0.1)
            || source.images.iter().any(|raster| geom::share_of_smaller(&bbox, raster) > 0.2)
        {
            continue;
        }
        output.push(bbox);
    }
    output
}

/// Diagrams made of many paths on pages of Chinese text with inflated boxes.
fn diagrams(source: &Source, em: f64) -> Vec<BBox> {
    if !has_inflated_cjk(&source.chars) {
        return Vec::new();
    }
    let [width, height] = source.size;
    let area = width * height;
    let mut grids: Vec<BBox> = tables::filled::tiled(source, &[]).iter().map(|t| t.bbox).collect();
    grids.extend(tables::filled::grids(&source.paths, source.size, &[]).iter().map(|t| t.bbox));
    let closed = tables::detect::detect(source, &[], &[]);
    grids.extend(
        closed.iter().filter(|t| tables::detect::has_closed_grid(source, t, true)).map(|t| t.core.unwrap_or(t.bbox)),
    );
    let in_body = |b: &BBox| b[1] >= 0.08 * height && b[3] <= 0.93 * height;
    let is_part = |p: &&PathInfo| {
        p.form_depth == 0
            && (p.filled || p.stroked)
            && in_body(&p.bbox)
            && geom::area(&p.bbox) < 0.5 * area
            && !grids.iter().any(|g| geom::share_in(&p.bbox, g) >= 0.9)
            && !(p.segments == 13 && geom::width(&p.bbox).max(geom::height(&p.bbox)) <= 1.1 * em)
    };
    let paths: Vec<&PathInfo> = source.paths.iter().filter(is_part).collect();
    let boxes: Vec<BBox> = paths.iter().map(|p| p.bbox).collect();
    let lines = source.lines();
    let prose = |bbox: &BBox| {
        let is_prose = |l: &&&Line| {
            pyext::len(&l.text) >= 25
                && geom::width(&l.bbox) > 0.6 * geom::width(bbox)
                && geom::share_in(&l.bbox, bbox) > 0.2
        };
        lines.iter().filter(is_prose).count()
    };
    let mut result: Vec<BBox> = Vec::new();
    for group in path_groups(&boxes, 2.0 * em) {
        let mut bbox = hull(group.iter().map(|i| &boxes[*i]));
        if group.len() < 3
            || group.iter().map(|i| paths[*i].segments).sum::<i32>() < 100
            || geom::width(&bbox).min(geom::height(&bbox)) < 2.0 * em
            || !(0.001..=0.55).contains(&(geom::area(&bbox) / area))
            || prose(&bbox) >= 2
        {
            continue;
        }
        for _ in 0..2 {
            let photos = source.images.iter().filter(|image| {
                geom::area(image) < 0.15 * area && in_body(image) && geom::distance(image, &bbox) <= 3.0 * em
            });
            let near = boxes.iter().filter(|b| geom::distance(b, &bbox) <= 1.5 * em);
            let wider = hull(photos.chain(near).chain([&bbox]));
            if prose(&wider) >= 2 {
                break;
            }
            bbox = wider;
        }
        let (over, rest): (Vec<BBox>, Vec<BBox>) =
            result.iter().partition(|prior| geom::share_of_smaller(&bbox, prior) >= 0.2);
        result = rest;
        result.push(hull(over.iter().chain([&bbox])));
    }
    join_icons(source, &paths, em, result)
}

/// Joins a row of icons with the strips and labels below them.
fn join_icons(source: &Source, paths: &[&PathInfo], em: f64, mut result: Vec<BBox>) -> Vec<BBox> {
    let is_icon = |b: &&BBox| [geom::width(b), geom::height(b)].iter().all(|v| (2.0 * em..=5.0 * em).contains(v));
    let icons: Vec<BBox> = result.iter().filter(is_icon).copied().collect();
    for anchor in &icons {
        let near = |b: &&BBox| (geom::center_y(b) - geom::center_y(anchor)).abs() <= em;
        let peers: Vec<BBox> = icons.iter().filter(near).copied().collect();
        if peers.len() < 4 {
            continue;
        }
        let row = hull(&peers);
        let is_strip = |p: &&&PathInfo| {
            let gap = p.bbox[1] - row[3];
            p.filled
                && !p.rectangles.is_empty()
                && p.fill.is_some_and(|c| c[0].min(c[1]).min(c[2]) < 230)
                && (0.0..=4.0 * em).contains(&gap)
                && (0.5 * em..=2.0 * em).contains(&geom::height(&p.bbox))
                && geom::width(&p.bbox) >= 2.0 * em
        };
        let Some(strips) = geom::hull(paths.iter().filter(is_strip).map(|p| &p.bbox)) else { continue };
        if geom::width(&strips) < 0.8 * geom::width(&row) {
            continue;
        }
        let bounds = geom::union(&row, &strips);
        let lines = source.lines();
        let is_label = |l: &&&Line| {
            let center = geom::center_x(&l.bbox);
            pyext::len(&l.text) <= 25
                && geom::width(&l.bbox) < 0.2 * geom::width(&bounds)
                && (bounds[0]..=bounds[2]).contains(&center)
                && row[1] <= l.bbox[1]
                && l.bbox[1] <= bounds[3] + 20.0 * em
        };
        result.retain(|b| !peers.contains(b));
        result.push(hull(lines.iter().filter(is_label).map(|l| &l.bbox).chain([&bounds])));
        break;
    }
    result
}

/// Columns of a chart that are parts of one path, on such pages.
fn stacked_columns(source: &Source, em: f64) -> Vec<BBox> {
    if !has_inflated_cjk(&source.chars) {
        return Vec::new();
    }
    let lines = source.lines();
    let mut output = Vec::new();
    for path in source.paths.iter().filter(|p| p.filled && p.rectangles.len() >= 4) {
        let bars = &path.rectangles;
        if !bars.iter().all(|b| (0.25 * em..=2.0 * em).contains(&geom::width(b))) {
            continue;
        }
        let baseline = geom::median(bars.iter().map(|b| b[3]));
        let mut ordered: Vec<&BBox> = bars.iter().collect();
        ordered.sort_by(|a, b| geom::order(a[0], b[0]));
        let level = bars.iter().filter(|b| (b[3] - baseline).abs() <= 0.2 * em).count();
        if (level as f64) < 0.75 * bars.len() as f64
            || !ordered.windows(2).all(|w| w[1][0] - w[0][2] >= 0.2 * em)
            || bars.iter().map(geom::height).fold(f64::MIN, f64::max) < 3.0 * em
        {
            continue;
        }
        let is_peer = |b: &&BBox| {
            bars.iter().any(|bar| {
                (b[0] - bar[0]).abs() <= 0.1 * em && (b[2] - bar[2]).abs() <= 0.1 * em && b[3] <= baseline + 0.2 * em
            })
        };
        let filled = source.paths.iter().filter(|p| p.filled).flat_map(|p| &p.rectangles);
        let bounds = hull(filled.filter(is_peer).chain(bars));
        let is_tick = |l: &&&Line| {
            re!(r"^\d+(?:[.,]\d+)?\Z").is_match(pyext::strip(&l.text))
                && (0.0..=4.0 * em).contains(&(bounds[0] - l.bbox[2]))
                && (bounds[1] - 2.0 * em..=bounds[3] + em).contains(&geom::center_y(&l.bbox))
        };
        let ticks: Vec<&&Line> = lines.iter().filter(is_tick).collect();
        if ticks.len() < 3 {
            continue;
        }
        let axes = source.rules.iter().filter(|r| {
            r.is_horizontal
                && geom::overlap_x(&r.bbox, &bounds) >= 0.9
                && (bounds[1] - 2.0 * em..=bounds[3] + 0.2 * em).contains(&r.bbox[1])
        });
        let labels = source.paths.iter().filter(|p| {
            p.filled
                && p.segments >= 8
                && (bounds[0] - 2.0 * em..=bounds[2] + em).contains(&p.bbox[0])
                && (baseline..=baseline + 4.0 * em).contains(&p.bbox[1])
                && geom::width(&p.bbox) <= 3.0 * em
                && geom::height(&p.bbox) <= 4.0 * em
        });
        let parts = ticks.iter().map(|l| &l.bbox).chain(axes.map(|r| &r.bbox)).chain(labels.map(|p| &p.bbox));
        output.push(hull(parts.chain([&bounds])));
    }
    output
}

/// Images of plots whose axes have their numbers beside them as text.
pub fn raster_plots(source: &Source) -> Vec<BBox> {
    let lines = source.lines();
    let numbers: Vec<&&Line> = lines
        .iter()
        .filter(|l| is_number(&l.text, Number::Tick) && l.is_upright() && l.kind.is_none() && l.height > 0.0)
        .filter(|l| geom::width(&l.bbox) <= 4.0 * l.height)
        .collect();
    let value = |l: &Line| pyext::parse_float(&pyext::strip(&l.text).replace('−', "-")).unwrap_or(f64::NAN);
    let records: Vec<(BBox, f64, f64)> = numbers.iter().map(|l| (l.bbox, l.height, value(l))).collect();
    let mut output = Vec::new();
    for (is_vertical, ticks, em) in rule_graphics::raster_axis_groups(&records) {
        let axis = hull(ticks.iter().map(|i| &numbers[*i].bbox));
        let fits = |image: &&BBox| {
            let (width, height) = (geom::width(image), geom::height(image));
            if width < 8.0 * em || height < 8.0 * em {
                return false;
            }
            if is_vertical {
                (0.0..=4.0 * em).contains(&(image[0] - axis[2]))
                    && (0.7 * height..=1.25 * height).contains(&geom::height(&axis))
                    && (geom::center_y(&axis) - geom::center_y(image)).abs() <= em
            } else {
                (0.0..=2.0 * em).contains(&(axis[1] - image[3]))
                    && (0.7 * width..=1.25 * width).contains(&geom::width(&axis))
                    && (geom::center_x(&axis) - geom::center_x(image)).abs() <= em
            }
        };
        // The first of the largest.
        let larger = |a: &'_ BBox, b: &'_ BBox| geom::area(b) > geom::area(a);
        let matches = source.images.iter().filter(fits);
        let Some(image) = matches.reduce(|a, b| if larger(a, b) { b } else { a }) else { continue };
        let window = if is_vertical {
            [axis[0] - 0.4 * em, image[1] - 1.5 * em, image[2] + 2.0 * em, image[3] + 6.5 * em]
        } else {
            [image[0] - 10.0 * em, image[1] - 1.5 * em, image[2] + 11.0 * em, image[3] + 2.3 * em]
        };
        let members = lines.iter().filter(|l| {
            l.is_upright()
                && !l.starts_caption
                && l.kind.is_none()
                && (0.6 * em..=1.8 * em).contains(&l.height)
                && geom::share_in(&l.bbox, &window) >= 0.95
        });
        let legends = source.images.iter().filter(|b| {
            !is_vertical
                && (0.0..=4.0 * em).contains(&(b[0] - image[2]))
                && geom::width(b) <= 10.0 * em
                && geom::height(b) <= 6.0 * em
                && geom::overlap_y(b, image) >= 0.8
        });
        let bounds = hull(members.map(|l| &l.bbox).chain(legends).chain([image, &axis]));
        output.push(geom::expand(&bounds, 0.2 * em));
    }
    output
}

/// Joins the two lines of a description above such a plot to a paragraph.
pub fn join_plot_descriptions(source: &mut Source) {
    let cores = raster_plots(source);
    let mut next = source.lines().iter().filter_map(|l| l.paragraph).max().unwrap_or(0) + 1;
    for core in cores {
        let is_above = |l: &Line| {
            l.is_upright()
                && l.kind.is_none()
                && l.paragraph.is_none()
                && !l.starts_caption
                && l.font.is_some()
                && (0.0..=5.0 * l.height).contains(&(core[1] - l.bbox[3]))
                && geom::overlap_x(&l.bbox, &core) >= 0.3
        };
        let mut above: Vec<usize> = source.ids.iter().copied().filter(|i| is_above(&source.lines[*i])).collect();
        above.sort_by(|a, b| geom::order(source.lines[*a].bbox[1], source.lines[*b].bbox[1]));
        for pair in above.windows(2) {
            let (first, tail) = (&source.lines[pair[0]], &source.lines[pair[1]]);
            let em = first.height;
            let gap = tail.bbox[1] - first.bbox[3];
            if em > 0.0
                && first.font == tail.font
                && 0.9 * em <= tail.height
                && tail.height <= 1.1 * em
                && (first.bbox[0] - tail.bbox[0]).abs() <= 0.2 * em
                && geom::width(&first.bbox) >= 10.0 * em
                && geom::width(&tail.bbox) <= 0.6 * geom::width(&first.bbox)
                && 0.0 <= gap
                && gap <= 0.75 * em
                && !first.ends_paragraph
                && !re!(r"^\s*(?:\d+[.)、]|[•▪])").is_match(&tail.text)
                && (0.0..=3.0 * em).contains(&(core[1] - tail.bbox[3]))
            {
                source.lines[pair[0]].paragraph = Some(next);
                source.lines[pair[1]].paragraph = Some(next);
                next += 1;
            }
        }
    }
}

/// Ring charts below a caption.
fn rings(source: &Source, em: f64) -> Vec<BBox> {
    let lines = source.lines();
    let captions: Vec<&&Line> = lines.iter().filter(|l| l.is_upright() && figure_caption().is_match(&l.text)).collect();
    if captions.is_empty() {
        return Vec::new();
    }
    let is_round = |p: &&PathInfo| {
        let (width, height) = (geom::width(&p.bbox), geom::height(&p.bbox));
        p.form_depth == 0
            && p.stroked
            && p.segments >= 7
            && width.min(height) >= 4.0 * em
            && (0.7..=1.3).contains(&(width / height.max(0.1)))
    };
    let paths: Vec<&PathInfo> = source.paths.iter().filter(is_round).collect();
    let mut output: Vec<BBox> = Vec::new();
    for outer in &paths {
        let bounds = outer.bbox;
        let diameter = geom::width(&bounds).max(geom::height(&bounds));
        if diameter > 0.4 * source.size[0] || diameter > 0.4 * source.size[1] {
            continue;
        }
        let is_peer = |p: &&&PathInfo| {
            !std::ptr::eq(**p, *outer)
                && geom::share_of_smaller(&p.bbox, &bounds) >= 0.9
                && (geom::center_x(&p.bbox) - geom::center_x(&bounds)).abs() <= 0.08 * diameter
                && (geom::center_y(&p.bbox) - geom::center_y(&bounds)).abs() <= 0.08 * diameter
        };
        let peers: Vec<&&PathInfo> = paths.iter().filter(is_peer).collect();
        let is_captioned = captions
            .iter()
            .any(|c| (0.0..=10.0 * em).contains(&(bounds[1] - c.bbox[3])) && geom::overlap_x(&c.bbox, &bounds) >= 0.5);
        let is_share = |l: &&&Line| {
            re!(r"^\s*\d+(?:[.,]\d+)?\s*%\s*\Z").is_match(&l.text) && geom::distance(&l.bbox, &bounds) <= 0.5 * diameter
        };
        if peers.is_empty() || !is_captioned || lines.iter().filter(is_share).count() < 2 {
            continue;
        }
        let leaders = source.paths.iter().filter(|p| {
            p.form_depth == 0
                && p.stroked
                && (2..=5).contains(&p.segments)
                && geom::share_of_smaller(&p.bbox, &bounds) >= 0.1
                && geom::width(&p.bbox) <= 0.7 * diameter
                && geom::height(&p.bbox) <= 0.8 * diameter
        });
        let whole = hull(peers.iter().map(|p| &p.bbox).chain(leaders.map(|p| &p.bbox)).chain([&bounds]));
        if !output.iter().any(|prior| geom::share_in(&whole, prior) >= 0.9) {
            output.push(whole);
        }
    }
    output
}

/// A bar of a chart. Compound paths are taken apart.
struct Bar {
    bbox: BBox,
    /// The parts of its path have a common edge on the left or right, and one
    /// at the top or bottom.
    shares: (bool, bool),
}

/// The rules that are the zero line of a chart.
fn zero_lines(source: &Source, bounds: &BBox, is_horizontal: bool, baseline: f64, em: f64) -> Vec<BBox> {
    let turn = |b: &BBox| if is_horizontal { (b[1], b[3], b[0], b[2]) } else { (b[0], b[2], b[1], b[3]) };
    let (low, high, ..) = turn(bounds);
    let length = high - low;
    let mut output = Vec::new();
    for rule in source.rules.iter().filter(|r| r.is_horizontal != is_horizontal) {
        let b = rule.bbox;
        let (start, end, cross_start, cross_end) = turn(&b);
        if cross_end - cross_start <= 0.25 * em
            && ((cross_start + cross_end) / 2.0 - baseline).abs() <= 0.35 * em
            && (0.8 * length..=2.0 * length).contains(&(end - start))
            && (end.min(high) - start.max(low)).max(0.0) >= 0.8 * length
        {
            let padding = rule.width.max(0.0) / 2.0;
            output.push(if is_horizontal {
                [b[0], b[1] - padding, b[2], b[3] + padding]
            } else {
                [b[0] - padding, b[1], b[2] + padding, b[3]]
            });
        }
    }
    output
}

/// Bar charts.
fn bars(source: &mut Source, em: f64) -> Vec<BBox> {
    let grids: Vec<BBox> = tables::filled::tiled(source, &[]).iter().map(|t| t.bbox).collect();
    let compound: Vec<Vec<BBox>> =
        source.paths.iter().map(|p| if p.filled { p.rectangles.clone() } else { Vec::new() }).collect();
    let shares = rule_graphics::compound_baselines(&compound, em);
    let mut all: Vec<Bar> = Vec::new();
    for (path, shares) in source.paths.iter().zip(shares) {
        let is_compound = path.rectangles.len() > 1;
        let is_dark = path.fill.is_some_and(|c| c[0].min(c[1]).min(c[2]) < 230);
        if !path.filled || !is_dark || !(is_compound || (4..=24).contains(&path.segments)) {
            continue;
        }
        if is_compound && !(shares.0 || shares.1) {
            continue;
        }
        let boxes = if is_compound { path.rectangles.as_slice() } else { std::slice::from_ref(&path.bbox) };
        let is_long = |b: &&BBox| geom::width(b).max(geom::height(b)) >= 2.0 * em;
        let in_grid = |b: &BBox| grids.iter().any(|g| geom::share_in(b, g) >= 0.95);
        // Once taken apart, a part still answers for its whole path.
        all.extend(boxes.iter().filter(is_long).filter(|b| !in_grid(b)).map(|b| Bar { bbox: *b, shares }));
    }
    let mut outputs = Vec::new();
    for is_horizontal in [true, false] {
        let sides = |b: &BBox| {
            let (width, height) = (geom::width(b), geom::height(b));
            if is_horizontal { (height, width) } else { (width, height) }
        };
        let is_bar = |bar: &&Bar| {
            let (thickness, length) = sides(&bar.bbox);
            (if is_horizontal { bar.shares.0 } else { bar.shares.1 })
                && (0.2 * em..=5.0 * em).contains(&thickness)
                && length >= 1.25 * thickness
        };
        let bars: Vec<BBox> = all.iter().filter(is_bar).map(|bar| bar.bbox).collect();
        for (baseline, cluster) in clusters(&bars, is_horizontal, em) {
            if let Some(bounds) = chart(source, &all, &cluster, is_horizontal, baseline, em) {
                outputs.push(bounds);
            }
        }
    }
    outputs
}

/// Bars that stand on one line close together.
fn clusters(bars: &[BBox], is_horizontal: bool, em: f64) -> Vec<(f64, Vec<BBox>)> {
    let edges = if is_horizontal { [0, 2] } else { [3, 1] };
    let near = |b: &BBox, line: f64| (b[edges[0]] - line).abs().min((b[edges[1]] - line).abs()) <= 0.35 * em;
    let mut pending: Vec<BBox> = bars.to_vec();
    let mut output = Vec::new();
    while let Some(seed) = pending.first().copied() {
        let count = |line: f64| pending.iter().filter(|b| near(b, line)).count();
        let lines = edges.map(|e| seed[e]);
        let baseline = if count(lines[1]) > count(lines[0]) { lines[1] } else { lines[0] };
        let (mut group, rest): (Vec<BBox>, Vec<BBox>) = pending.iter().partition(|b| near(b, baseline));
        pending = rest;
        let start = if is_horizontal { 1 } else { 0 };
        group.sort_by(|a, b| geom::order(a[start], b[start]));
        let mut current: Vec<BBox> = Vec::new();
        for bar in group {
            let thickness = bar[start + 2] - bar[start];
            if current.last().is_some_and(|p| bar[start] - p[start + 2] > (5.0 * em).max(2.0 * thickness)) {
                output.push((baseline, std::mem::take(&mut current)));
            }
            current.push(bar);
        }
        output.push((baseline, current));
    }
    output
}

/// The chart that these bars belong to, with its numbers and labels.
fn chart(
    source: &mut Source,
    all: &[Bar],
    members: &[BBox],
    is_horizontal: bool,
    baseline: f64,
    em: f64,
) -> Option<BBox> {
    let start = if is_horizontal { 1 } else { 0 };
    let mut positions: Vec<f64> = members.iter().map(|b| pyext::round_n(b[start] / em, 1)).collect();
    positions.sort_by(f64::total_cmp);
    positions.dedup();
    let length = |b: &BBox| if is_horizontal { geom::width(b) } else { geom::height(b) };
    let longest = members.iter().map(length).fold(f64::MIN, f64::max);
    let shortest = members.iter().map(length).fold(f64::MAX, f64::min);
    if positions.len() < 2 || longest - shortest < 0.5 * em {
        return None;
    }
    let mut intervals: Vec<(f64, f64)> = members.iter().map(|b| (b[start], b[start + 2])).collect();
    intervals.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
    intervals.dedup();
    if !intervals.windows(2).any(|w| w[1].0 - w[0].1 > 0.1 * em) {
        return None;
    }
    let mut bounds = hull(members);
    let is_value = |l: &&&Line| {
        is_number(&l.text, Number::Value)
            && members.iter().all(|bar| geom::share_in(&l.bbox, bar) < 0.1)
            && geom::distance(&l.bbox, &bounds) <= 5.0 * em
    };
    let numbers: Vec<BBox> = source.lines().iter().filter(is_value).map(|l| l.bbox).collect();
    if numbers.len() < 2 || geom::width(&bounds) < 6.0 * em || geom::height(&bounds) < 3.0 * em {
        return None;
    }
    bounds = hull(zero_lines(source, &bounds, is_horizontal, baseline, em).iter().chain([&bounds]));
    let anchor = hull(numbers.iter().chain([&bounds]));
    let ids = source.ids.clone();
    let captions = labels::keep_captions(&mut source.lines, &ids, &[anchor], em);
    let lines = source.lines();
    for _ in 0..2 {
        bounds = with_labels(source, &lines, all, &numbers, &captions, &anchor, &bounds, em);
    }
    tables::rules::multicolumn_grids(source, em, &bounds).is_empty().then_some(bounds)
}

/// The box of a chart with what belongs to it around it.
#[allow(clippy::too_many_arguments)]
fn with_labels(
    source: &Source,
    lines: &[&Line],
    all: &[Bar],
    numbers: &[BBox],
    captions: &BTreeSet<i64>,
    anchor: &BBox,
    bounds: &BBox,
    em: f64,
) -> BBox {
    let mut parts = vec![*bounds];
    parts.extend(all.iter().map(|bar| bar.bbox).filter(|b| geom::share_of_smaller(b, bounds) >= 0.25));
    let is_outlined_label = |p: &&PathInfo| {
        let b = &p.bbox;
        let after_note = |l: &&Line| {
            re!(r"(?i)^\s*(?:sources?|notes?)\s*:").is_match(&l.text) && anchor[3] <= l.bbox[1] && l.bbox[1] <= b[3]
        };
        p.filled
            && p.segments > 24
            && geom::width(b) <= 0.4 * geom::width(bounds)
            && geom::height(b) <= 6.0 * em
            && geom::overlap_x(b, anchor) >= 0.5
            && (0.0..=2.0 * em).contains(&(b[1] - anchor[3]))
            && !lines.iter().any(after_note)
    };
    parts.extend(source.paths.iter().filter(is_outlined_label).map(|p| p.bbox));
    let is_part = |image: &&BBox| {
        geom::area(image) < 0.4 * source.size[0] * source.size[1]
            && (geom::share_of_smaller(image, bounds) >= 0.8
                || geom::overlap_x(image, bounds) >= 0.3 && geom::distance(image, bounds) <= 1.5 * em)
    };
    parts.extend(source.images.iter().filter(is_part));
    let is_label = |l: &&&Line| {
        let b = &l.bbox;
        let is_slanted_below = || {
            !matches!(l.angle, 0 | 90 | 180 | 270)
                && geom::overlap_x(b, bounds) >= 0.5
                && (0.0..=4.0 * em).contains(&(b[1] - bounds[3]))
        };
        l.kind.is_none()
            && !captions.contains(&l.source)
            && !re!(r"(?i)^\s*(?:sources?|notes?|资料来源|数据来源|来源|注)\s*[:：]").is_match(&l.text)
            && pyext::split_ws(&l.text).count() <= 8
            && geom::width(b) <= 0.45 * source.size[0]
            && (geom::overlap_y(b, bounds) >= 0.35 && geom::distance(b, bounds) <= 1.5 * em || is_slanted_below())
            && lanes::scale(l, b) <= 1.25 * em
            && !figure_caption().is_match(&l.text)
    };
    parts.extend(lines.iter().filter(is_label).map(|l| l.bbox));
    parts.extend(numbers);
    hull(&parts)
}

/// Filled shapes that hold other, complex ones.
pub(crate) fn filled_containers(paths: &[PathInfo], size: Size, em: f64) -> Vec<BBox> {
    let page = (size[0] * size[1]).max(0.1);
    let mut output = Vec::new();
    for path in paths {
        let area = geom::area(&path.bbox);
        if path.form_depth != 0
            || !path.filled
            || !(0.005..=0.5).contains(&(area / page))
            || geom::width(&path.bbox) < 4.0 * em
            || geom::height(&path.bbox) < 4.0 * em
        {
            continue;
        }
        let is_inner = |p: &&PathInfo| {
            p.source_index != path.source_index
                && geom::share_in(&p.bbox, &path.bbox) >= 0.9
                && geom::area(&p.bbox) < 0.95 * area
        };
        let inner: Vec<&PathInfo> = paths.iter().filter(is_inner).collect();
        if inner.len() >= 4 && inner.iter().any(|p| is_complex(p, em)) {
            output.push(path.bbox);
        }
    }
    output
}

fn is_complex(path: &PathInfo, em: f64) -> bool {
    path.form_depth == 0
        && path.segments >= 6
        && geom::width(&path.bbox) >= 1.5 * em
        && geom::height(&path.bbox) >= 1.5 * em
}

/// Curves between two axes.
fn axes(paths: &[PathInfo], size: Size, em: f64) -> Vec<BBox> {
    let thin = (0.5 * em).max(1.0);
    let (long, tolerance) = (6.0 * em, em.max(2.0));
    let lies =
        |p: &&PathInfo| p.form_depth == 0 && p.stroked && geom::height(&p.bbox) <= thin && geom::width(&p.bbox) >= long;
    let stands =
        |p: &&PathInfo| p.form_depth == 0 && p.stroked && geom::width(&p.bbox) <= thin && geom::height(&p.bbox) >= long;
    let upright: Vec<&PathInfo> = paths.iter().filter(stands).collect();
    let curves: Vec<&PathInfo> = paths.iter().filter(|p| is_complex(p, em)).collect();
    let mut output = Vec::new();
    for x_axis in paths.iter().filter(lies) {
        let y = geom::center_y(&x_axis.bbox);
        for y_axis in &upright {
            let x = geom::center_x(&y_axis.bbox);
            let touches = (x - x_axis.bbox[0]).abs().min((x - x_axis.bbox[2]).abs()) <= tolerance
                && (y - y_axis.bbox[1]).abs().min((y - y_axis.bbox[3]).abs()) <= tolerance;
            let plot = geom::union(&x_axis.bbox, &y_axis.bbox);
            if !touches || geom::width(&plot) > 0.65 * size[0] || geom::height(&plot) > 0.5 * size[1] {
                continue;
            }
            output.extend(with_curves(&plot, &curves));
        }
    }
    output
}

/// The box with the curves on it, if there are any.
fn with_curves(bbox: &BBox, curves: &[&PathInfo]) -> Option<BBox> {
    let on = curves.iter().filter(|c| geom::share_of_smaller(&c.bbox, bbox) >= 0.2);
    Some(geom::union(bbox, &geom::hull(on.map(|c| &c.bbox))?))
}

/// Curves in a frame of rules.
fn framed(source: &Source, em: f64) -> Vec<BBox> {
    let curves: Vec<&PathInfo> = source.paths.iter().filter(|p| is_complex(p, em)).collect();
    if curves.is_empty() {
        return Vec::new();
    }
    frames(source, em, 0.65).iter().filter_map(|frame| with_curves(frame, &curves)).collect()
}

#[cfg(test)]
mod tests {
    use super::super::components;
    use super::*;
    use crate::model::Rule;

    #[test]
    fn rules_that_touch_are_one_component() {
        let rule = |bbox: BBox, is_horizontal| Rule { bbox, width: 1.0, is_horizontal };
        let rules = [
            rule([0.0, 0.0, 10.0, 1.0], true),
            rule([50.0, 0.0, 60.0, 1.0], true),
            rule([10.0, 0.0, 11.0, 9.0], false),
        ];
        let found = components(&rules, 1.0);
        assert_eq!(found.len(), 2);
        assert_eq!((found[0].horizontal, found[0].vertical), (1, 1));
        assert_eq!(found[0].bbox, [0.0, 0.0, 11.0, 9.0]);
    }
}

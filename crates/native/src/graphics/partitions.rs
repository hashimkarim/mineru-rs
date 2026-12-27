//! Large drawings such as maps that consist of a body and panels with keys:
//! the port of `graphic_partitions.py`.

use std::collections::{BTreeMap, BTreeSet};

use pdfdoc::paths::PathInfo;

use super::{components, labels};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::model::Line;
use crate::source::Source;

fn is_inside(inner: &BBox, outer: &BBox) -> bool {
    outer[0] <= inner[0]
        && inner[0] <= inner[2]
        && inner[2] <= outer[2]
        && outer[1] <= inner[1]
        && inner[1] <= inner[3]
        && inner[3] <= outer[3]
}

fn lines_in<'a>(lines: &[&'a Line], bbox: &BBox) -> Vec<&'a Line> {
    lines.iter().copied().filter(|l| is_inside(&l.ink_or_box(), bbox)).collect()
}

fn usual_em(lines: &[&Line]) -> f64 {
    geom::median(lines.iter().map(|l| l.em))
}

/// Frames around most of the page with a white panel in one corner.
fn framed_insets(paths: &[PathInfo], size: Size) -> Vec<(BBox, BBox)> {
    let mut found = Vec::new();
    for frame in paths {
        let [a, b] = frame.rectangles[..] else { continue };
        let (outer, inner) = if geom::area(&b) > geom::area(&a) { (b, a) } else { (a, b) };
        let borders = [inner[0] - outer[0], inner[1] - outer[1], outer[2] - inner[2], outer[3] - inner[3]];
        let thinnest = borders.iter().copied().fold(f64::INFINITY, f64::min);
        let thickest = borders.iter().copied().fold(f64::NEG_INFINITY, f64::max);
        let area = geom::area(&outer);
        if area < 0.35 * size[0] * size[1]
            || thinnest <= 0.0
            || thickest > 2.0 * thinnest
            || thickest > 0.025 * geom::width(&outer).min(geom::height(&outer))
        {
            continue;
        }
        for pair in paths.windows(2) {
            let (panel, outline) = (&pair[0], &pair[1]);
            if !panel.filled
                || panel.fill.is_none_or(|c| c.iter().any(|v| *v < 245))
                || !outline.stroked
                || panel.segments != outline.segments
                || (0..4).any(|i| (panel.bbox[i] - outline.bbox[i]).abs() > thickest)
            {
                continue;
            }
            let p = &panel.bbox;
            let b = [p[0].max(outer[0]), p[1].max(outer[1]), p[2].min(outer[2]), p[3].min(outer[3])];
            if (0.015 * area..=0.35 * area).contains(&geom::area(&b))
                && (b[0] == outer[0] || b[2] == outer[2])
                && (b[1] == outer[1] || b[3] == outer[3])
            {
                found.push((outer, b));
            }
        }
    }
    found
}

/// Whether at least four labels stand in a column beside samples, as in a key.
fn is_key(paths: &[PathInfo], labels: &[&Line], region: &BBox) -> bool {
    let em = usual_em(labels);
    if labels.len() < 4 || em <= 0.0 {
        return false;
    }
    let is_mark = |b: &&BBox| {
        is_inside(b, region)
            && (0.3 * em..=8.0 * em).contains(&geom::width(b))
            && geom::height(b) > 0.0
            && geom::height(b) <= 2.5 * em
    };
    let marks: Vec<&BBox> = paths.iter().map(|p| &p.bbox).filter(is_mark).collect();
    let step = 0.7 * em;
    let place = |v: f64| pyext::round0(v / step) as i64;
    let mut pairs = BTreeSet::new();
    for line in labels {
        let [left, top, _, bottom] = line.ink_or_box();
        for [x, y, right, low] in &marks {
            if (-0.1 * em..=2.0 * em).contains(&(left - right)) && (y + low - top - bottom).abs() <= em {
                pairs.insert((place(*x), place(left), place(top + bottom)));
            }
        }
    }
    let mut columns: BTreeMap<(i64, i64), usize> = BTreeMap::new();
    for (x, left, _) in pairs {
        *columns.entry((x, left)).or_default() += 1;
    }
    columns.values().any(|count| *count >= 4)
}

/// Whether small strokes are in all four quarters of the drawing.
fn is_filled_out(paths: &[PathInfo], outer: &BBox, inset: &BBox) -> bool {
    let (x, y) = ((outer[0] + outer[2]) / 2.0, (outer[1] + outer[3]) / 2.0);
    let mut quarters = [0usize; 4];
    for path in paths.iter().filter(|p| p.stroked) {
        let b = &path.bbox;
        if is_inside(b, outer)
            && !is_inside(b, inset)
            && geom::width(b) < 0.12 * geom::width(outer)
            && geom::height(b) < 0.12 * geom::height(outer)
        {
            quarters[2 * usize::from(b[0] + b[2] >= 2.0 * x) + usize::from(b[1] + b[3] >= 2.0 * y)] += 1;
        }
    }
    quarters.iter().all(|count| *count >= 12)
}

/// Panels between two rules on either side of a drawing.
fn side_panels(source: &Source, core: &BBox, em: f64) -> Vec<BBox> {
    let mut found = Vec::new();
    for is_right in [false, true] {
        let is_edge = |b: &&BBox| {
            let gap = if is_right { b[0] - core[2] } else { core[0] - b[2] };
            geom::width(b) >= 7.0 * em
                && geom::height(b) <= 0.3 * em
                && (core[1] - em..=core[3] + em).contains(&b[1])
                && gap > 0.0
                && gap <= 3.0 * em
        };
        let mut edges: Vec<&BBox> =
            source.rules.iter().filter(|r| r.is_horizontal).map(|r| &r.bbox).filter(is_edge).collect();
        edges.sort_by(|a, b| geom::order(a[1], b[1]));
        for (i, top) in edges.iter().enumerate() {
            let is_partner = |b: &&&BBox| (top[0] - b[0]).abs().max((top[2] - b[2]).abs()) <= 0.25 * em;
            let Some(bottom) = edges[i + 1..].iter().find(is_partner) else { continue };
            if bottom[1] - top[3] >= 5.0 * em {
                let (left, right) = (top[0].min(bottom[0]) - 0.55 * em, top[2].max(bottom[2]) + 0.55 * em);
                found.extend(geom::clip([left, top[1], right, bottom[3]], source.size));
            }
        }
    }
    found
}

/// Whether the same letters or numbers run along two opposite edges.
fn are_same_tracks(first: &[&Line], second: &[&Line], axis: usize, frame: &BBox) -> bool {
    let texts: BTreeSet<&str> = first.iter().map(|l| pyext::strip(&l.text)).collect();
    if first.len() < 4 || first.len() != second.len() || texts.len() < 4 {
        return false;
    }
    let center = |l: &Line| {
        let b = l.ink_or_box();
        (b[axis] + b[axis + 2]) / 2.0
    };
    let sorted = |lines: &[&Line]| {
        let mut items: Vec<(f64, String, f64)> = Vec::new();
        for line in lines {
            let b = line.ink_or_box();
            items.push((center(line), pyext::strip(&line.text).to_string(), b[axis + 2] - b[axis]));
        }
        items.sort_by(|a, b| geom::order(a.0, b.0));
        items
    };
    let (first, second) = (sorted(first), sorted(second));
    let extent = first[first.len() - 1].0 - first[0].0;
    let stride = extent / (first.len() - 1) as f64;
    extent >= 0.6 * (frame[axis + 2] - frame[axis])
        && first.windows(2).all(|w| (w[1].0 - w[0].0 - stride).abs() <= 0.15 * stride)
        && first
            .iter()
            .zip(&second)
            .all(|(a, b)| a.1 == b.1 && (a.0 - b.0).abs() <= 0.12 * stride && a.2.max(b.2) <= 0.5 * stride)
}

/// The frame with the bands around it that hold the letters and numbers of a
/// map's squares.
fn with_index_bands(source: &Source, frame: &BBox) -> BBox {
    let tolerance = 0.0001 * geom::width(frame).min(geom::height(frame));
    // By colour: the bands at the left, top, right and bottom.
    let mut groups: Vec<([u32; 4], [Vec<BBox>; 4])> = Vec::new();
    for path in source.paths.iter().filter(|p| p.filled) {
        let (Some(fill), [band]) = (path.fill.filter(|c| c[3] == 255), &path.rectangles[..]) else { continue };
        for axis in [0, 1] {
            let across = 1 - axis;
            let extent = band[axis + 2] - band[axis];
            if band[across] > frame[across] + tolerance
                || band[across + 2] < frame[across + 2] - tolerance
                || extent <= tolerance
                || extent > 0.07 * (frame[axis + 2] - frame[axis])
            {
                continue;
            }
            for side in [0, 1] {
                if (band[axis + 2 * (1 - side)] - frame[axis + 2 * side]).abs() > tolerance {
                    continue;
                }
                let at = groups.iter().position(|(c, _)| *c == fill).unwrap_or_else(|| {
                    groups.push((fill, Default::default()));
                    groups.len() - 1
                });
                let bands = &mut groups[at].1[axis + 2 * side];
                if !bands.contains(band) {
                    bands.push(*band);
                }
            }
        }
    }
    let lines = source.lines();
    for (_, bands) in groups {
        let [[left], [top], [right], [bottom]] = bands.each_ref().map(|b| &b[..]) else { continue };
        let bands = [left, top, right, bottom];
        let outer = bands.iter().fold(*frame, |b, band| geom::union(&b, band));
        let is_corner_open = |xi: usize, yi: usize| {
            let xs = if xi == 0 { (outer[0], frame[0]) } else { (frame[2], outer[2]) };
            let ys = if yi == 0 { (outer[1], frame[1]) } else { (frame[3], outer[3]) };
            let corner = [xs.0, ys.0, xs.1, ys.1];
            !is_inside(&corner, bands[2 * xi]) && !is_inside(&corner, bands[1 + 2 * yi])
        };
        if (0..4).any(|i| is_corner_open(i / 2, i % 2)) {
            continue;
        }
        let is_exterior = |l: &&Line| {
            let ink = l.ink_or_box();
            geom::intersects(&ink, &outer) && !is_inside(&ink, frame)
        };
        let exterior: Vec<&Line> = lines.iter().copied().filter(is_exterior).collect();
        let tracks = bands.map(|band| lines_in(&exterior, band));
        // Each of these lines has to be on exactly one band.
        let count = |l: &Line| tracks.iter().flatten().filter(|t| t.source == l.source).count();
        if exterior.iter().all(|l| count(l) == exterior.iter().filter(|o| o.source == l.source).count())
            && (0..2).all(|axis| are_same_tracks(&tracks[axis], &tracks[axis + 2], 1 - axis, frame))
        {
            return outer;
        }
    }
    *frame
}

type Found = (Vec<Block>, BTreeSet<i64>);

/// Makes a figure of each box if every line that touches one lies in it.
fn build_boxes(source: &Source, boxes: &[BBox], protected: &[BBox]) -> Option<Found> {
    if boxes.iter().any(|b| protected.iter().any(|p| geom::intersects(b, p))) {
        return None;
    }
    let lines = source.lines();
    let mut claims = BTreeSet::new();
    let mut blocks = Vec::new();
    for bbox in boxes {
        let members: Vec<&Line> = lines.iter().copied().filter(|l| geom::intersects(&l.ink_or_box(), bbox)).collect();
        if members.is_empty() || members.iter().any(|l| claims.contains(&l.source) || !is_inside(&l.ink_or_box(), bbox))
        {
            return None;
        }
        claims.extend(members.iter().map(|l| l.source));
        let mut block = Block::image(*bbox, labels::spatial_content(&members, source.size));
        block.retain(&members);
        blocks.push(block);
    }
    Some((blocks, claims))
}

/// The outline that is drawn around a part of the drawing.
fn outline(source: &Source, core: &BBox, tolerance: f64) -> Option<BBox> {
    let is_drawn = |b: &BBox, axis: usize, edge: f64| {
        source.rules.iter().any(|r| {
            r.is_horizontal == (axis == 1)
                && r.bbox[axis] <= edge + tolerance
                && r.bbox[axis + 2] >= edge - tolerance
                && (r.bbox[1 - axis] - b[1 - axis]).abs() <= tolerance
                && (r.bbox[3 - axis] - b[3 - axis]).abs() <= tolerance
        })
    };
    let is_outline = |p: &&PathInfo| {
        let b = &p.bbox;
        p.form_depth == 0
            && p.stroked
            && (4..=6).contains(&p.segments)
            && geom::area(b) >= 0.75 * geom::area(core)
            && is_inside(b, &geom::expand(core, tolerance))
            && (0..4).all(|i| is_drawn(b, i % 2, b[i]))
    };
    source.paths.iter().find(is_outline).map(|p| p.bbox)
}

fn with_heading(bbox: &BBox, lines: &[&Line]) -> BBox {
    let is_heading = |ink: &BBox| {
        let gap = bbox[1] - ink[3];
        ink[0] >= bbox[0]
            && ink[2] <= bbox[2]
            && (0.0..=2.0 * geom::height(ink)).contains(&gap)
            && (geom::center_x(ink) - geom::center_x(bbox)).abs() <= 0.1 * geom::width(bbox)
    };
    let plain = lines.iter().filter(|l| l.is_upright() && l.kind.is_none());
    let headings: Vec<BBox> = plain.map(|l| l.ink_or_box()).filter(is_heading).collect();
    if let [heading] = &headings[..] { geom::union(bbox, heading) } else { *bbox }
}

/// Drawings beside the body that have no frame, with the text around them.
fn unframed_panels(source: &Source, rail: &BBox, framed: &[BBox]) -> Vec<BBox> {
    let inside = lines_in(&source.lines(), rail);
    let rest: Vec<&Line> =
        inside.into_iter().filter(|l| !framed.iter().any(|b| is_inside(&l.ink_or_box(), b))).collect();
    if rest.is_empty() {
        return Vec::new();
    }
    let em = usual_em(&rest);
    let inks: Vec<BBox> = rest.iter().map(|l| l.ink_or_box()).collect();
    let mut upwards = inks.clone();
    upwards.sort_by(|a, b| geom::order(b[3], a[3]));
    let is_free = |b: &BBox| !framed.iter().any(|f| geom::intersects(b, f));
    let mut found = Vec::new();
    for part in components(&source.rules, (0.75 * em).max(2.0)) {
        if part.horizontal + part.vertical < 5
            || !is_inside(&part.bbox, rail)
            || geom::width(&part.bbox) < 0.55 * geom::width(rail)
            || !is_free(&part.bbox)
        {
            continue;
        }
        let mut bbox = part.bbox;
        for ink in &upwards {
            if ink[3] >= bbox[1] - 2.0 * em && ink[1] <= bbox[3] + 2.0 * em {
                bbox = geom::union(&bbox, ink);
            }
        }
        let width = geom::width(&part.bbox);
        let is_label = |ink: &BBox| !geom::intersects(ink, &bbox) || geom::width(ink) < 0.72 * width;
        if inks.iter().all(is_label) && is_free(&bbox) {
            found.push(bbox);
        }
    }
    found
}

/// A framed body with framed panels below each other beside it.
fn framed_companions(source: &Source, cores: &[BBox], protected: &[BBox]) -> Option<Found> {
    let [width, height] = source.size;
    let page = width * height;
    let tolerance = 0.002 * width.min(height);
    let lines = source.lines();
    let overlap =
        |boxes: &[BBox]| (0..boxes.len()).any(|i| boxes[i + 1..].iter().any(|b| geom::intersects(&boxes[i], b)));
    for core in cores.iter().filter(|c| geom::area(c) >= 0.35 * page) {
        let Some(body) = outline(source, core, tolerance) else { continue };
        for is_left in [false, true] {
            let is_side = |c: &&BBox| {
                (if is_left { c[2] < body[0] } else { c[0] > body[2] })
                    && body[1] <= c[1]
                    && c[1] <= c[3]
                    && c[3] <= body[3]
                    && (0.01 * page..=0.2 * geom::area(&body)).contains(&geom::area(c))
            };
            let framed = |c: &BBox| Some((*c, geom::union(c, &outline(source, c, tolerance)?)));
            let sides: Vec<(BBox, BBox)> = cores.iter().filter(is_side).filter_map(framed).collect();
            for (i, (first, first_frame)) in sides.iter().enumerate() {
                for (second, second_frame) in &sides[i + 1..] {
                    let width = geom::width(first).min(geom::width(second));
                    let frames = [*first_frame, *second_frame];
                    if (first[0] - second[0]).abs().max((first[2] - second[2]).abs()) > 0.15 * width
                        || geom::intersects(first_frame, second_frame)
                        || !frames.iter().any(|f| is_key(&source.paths, &lines_in(&lines, f), f))
                    {
                        continue;
                    }
                    let panels = frames.map(|f| with_heading(&f, &lines));
                    let mut boxes = vec![body, panels[0], panels[1]];
                    if overlap(&boxes) {
                        continue;
                    }
                    let left = (first[0].min(second[0]) - 0.18 * width).max(0.0);
                    let right = (first[2].max(second[2]) + 0.18 * width).min(source.size[0]);
                    let rail = [left, body[1], right, body[3]];
                    for panel in unframed_panels(source, &rail, &panels) {
                        boxes.push(panel);
                        if let Some(found) = build_boxes(source, &boxes, protected) {
                            return Some(found);
                        }
                        boxes.pop();
                    }
                    if let Some(found) = build_boxes(source, &boxes, protected) {
                        return Some(found);
                    }
                }
            }
        }
    }
    None
}

/// Figures for the parts of a large drawing, and the lines in them. `existing`
/// are the boxes of blocks that are there already.
pub fn build(source: &Source, cores: &[BBox], existing: &[BBox]) -> Found {
    if source.paths.len() < 96 || source.ids.len() < 16 {
        return Found::default();
    }
    let protected: Vec<BBox> = source.trusted.iter().chain(existing).copied().collect();
    find(source, cores, &protected).unwrap_or_default()
}

fn find(source: &Source, cores: &[BBox], protected: &[BBox]) -> Option<Found> {
    let paths = &source.paths;
    let lines = source.lines();
    let upright: Vec<&Line> = lines.iter().copied().filter(|l| l.is_upright()).collect();
    for (frame, inset) in framed_insets(paths, source.size) {
        if is_key(paths, &lines_in(&upright, &inset), &inset) && is_filled_out(paths, &frame, &inset) {
            for bbox in [with_index_bands(source, &frame), frame] {
                if let Some(found) = build_boxes(source, &[bbox], protected) {
                    return Some(found);
                }
            }
        }
    }
    for core in cores.iter().filter(|c| geom::area(c) >= 0.2 * source.size[0] * source.size[1]) {
        let internal = lines_in(&lines, core);
        if internal.len() < 12 {
            continue;
        }
        let em = usual_em(&internal);
        for panel in side_panels(source, core, em) {
            if !is_key(paths, &lines_in(&upright, &panel), &panel) {
                continue;
            }
            let mut padded = geom::expand(core, 1.2 * em);
            if panel[0] >= core[2] {
                padded[2] = padded[2].min(panel[0]);
            } else {
                padded[0] = padded[0].max(panel[2]);
            }
            let touching = lines.iter().map(|l| l.ink_or_box());
            let touching = touching.filter(|ink| geom::intersects(ink, core) && is_inside(ink, &padded));
            let body = touching.fold(*core, |b, ink| geom::union(&b, &ink));
            if geom::intersects(&body, &panel) {
                continue;
            }
            if let Some(found) = build_boxes(source, &[body, panel], protected) {
                return Some(found);
            }
        }
    }
    framed_companions(source, cores, protected)
}

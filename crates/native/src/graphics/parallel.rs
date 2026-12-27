//! Splits rows of text that run across two figures side by side, each below
//! a rule of its own.

use std::collections::BTreeSet;
use std::sync::Arc;

use crate::geom::{self, BBox, Size};
use crate::lines;
use crate::model::{Char, Id, Line, Lines, Rule};

/// Pairs of rules above pairs of images on one level.
fn pairs(rules: &[Rule], images: &[BBox], tables: &[BBox], size: Size, em: f64) -> Vec<(BBox, BBox)> {
    let shortest = (8.0 * em).max(0.18 * size[0]);
    let in_table = |b: &BBox| tables.iter().any(|t| geom::contains(t, geom::center_x(b), geom::center_y(b)));
    let long: Vec<BBox> = rules
        .iter()
        .filter(|r| r.is_horizontal && geom::width(&r.bbox) >= shortest && !in_table(&r.bbox))
        .map(|r| r.bbox)
        .collect();
    let mut images = images.to_vec();
    images.sort_by(|a, b| geom::order(a[0], b[0]).then(geom::order(a[1], b[1])));
    let above = |image: &BBox| -> Vec<BBox> {
        let fits = |r: &&BBox| geom::overlap_x(r, image) >= 0.8 && (-0.25 * em..=3.0 * em).contains(&(image[1] - r[3]));
        long.iter().filter(fits).copied().collect()
    };
    let mut output: Vec<(BBox, BBox)> = Vec::new();
    for (i, left) in images.iter().enumerate() {
        for right in &images[i + 1..] {
            let lower = geom::height(left).max(0.1).min(geom::height(right).max(0.1));
            let common = (left[3].min(right[3]) - left[1].max(right[1])).max(0.0);
            let in_table = |b: &BBox| tables.iter().any(|t| geom::share_of_smaller(b, t) >= 0.5);
            if left[2] >= right[0] || common < 0.7 * lower || in_table(left) || in_table(right) {
                continue;
            }
            for a in above(left) {
                for b in above(right) {
                    let is_level = (geom::center_y(&a) - geom::center_y(&b)).abs() <= 0.5 * em;
                    let is_apart = a[2] < b[0] && (0.5 * em..=5.0 * em).contains(&(b[0] - a[2]));
                    if is_level && is_apart && !output.contains(&(a, b)) {
                        output.push((a, b));
                    }
                }
            }
        }
    }
    output
}

fn visible_box(c: &Char, size: Size) -> Option<BBox> {
    if c.is_visible() { geom::clip(c.bbox, size) } else { None }
}

/// Where a row right above two rules falls apart.
fn boundary(members: &[&Line], (left, right): &(BBox, BBox), tables: &[BBox], size: Size, em: f64) -> Option<f64> {
    let row = geom::hull(members.iter().map(|l| &l.bbox))?;
    if members.iter().any(|l| !l.is_upright() || l.kind != members[0].kind)
        || tables.iter().any(|t| geom::intersects(&row, t))
        || !(-0.2 * em..=1.5 * em).contains(&(left[1].min(right[1]) - row[3]))
    {
        return None;
    }
    let glyphs: Vec<BBox> = members.iter().flat_map(|l| &l.chars).filter_map(|c| visible_box(c, size)).collect();
    let middle = 0.5 * (left[2] + right[0]);
    let center = |b: &BBox| geom::center_x(b);
    if glyphs.is_empty() || glyphs.iter().any(|b| center(b) < left[0] - em || center(b) > right[2] + em) {
        return None;
    }
    let before: Vec<&BBox> = glyphs.iter().filter(|b| center(b) < middle).collect();
    let after: Vec<&BBox> = glyphs.iter().filter(|b| center(b) > middle).collect();
    if before.len() < 3 || after.len() < 3 {
        return None;
    }
    let (first, second) = (geom::hull(before)?, geom::hull(after)?);
    let (end, start) = (first[2], second[0]);
    (geom::width(&first).min(geom::width(&second)) >= 4.0 * em
        && start - end >= 0.75 * em
        && (end..=start).contains(&left[2])
        && (end..=start).contains(&right[0]))
    .then_some(middle)
}

pub fn split(
    lines: &mut Lines,
    ids: &[Id],
    rules: &[Rule],
    images: &[BBox],
    tables: &[BBox],
    size: Size,
    first_source: i64,
) -> Vec<Id> {
    let upright: Vec<Id> = ids.iter().copied().filter(|i| lines[*i].is_upright() && lines[*i].height > 0.0).collect();
    if upright.is_empty() || images.len() < 2 {
        return ids.to_vec();
    }
    let em = geom::median(upright.iter().map(|i| lines[*i].height));
    let pairs = pairs(rules, images, tables, size, em);
    let mut rows: Vec<(i64, Vec<Id>)> = Vec::new();
    for id in upright {
        let Some(row) = lines[id].row else { continue };
        match rows.iter_mut().find(|(r, _)| *r == row) {
            Some((_, members)) => members.push(id),
            None => rows.push((row, vec![id])),
        }
    }
    let mut next = (ids.iter().map(|i| lines[*i].source).max().unwrap_or(-1) + 1).max(first_source);
    let mut consumed: BTreeSet<Id> = BTreeSet::new();
    let mut output = Vec::new();
    let mut is_changed = false;
    for (row, mut members) in rows {
        let mut bounds: Vec<f64> = Vec::new();
        for pair in &pairs {
            let found = boundary(&lines.view(&members), pair, tables, size, em);
            bounds.extend(found.filter(|b| !bounds.iter().any(|o| (b - o).abs() <= 0.5 * em)));
        }
        is_changed |= !bounds.is_empty();
        members.sort_by(|a, b| {
            let (a, b) = (&lines[*a], &lines[*b]);
            geom::order(a.bbox[0], b.bbox[0]).then(a.run.cmp(&b.run)).then(a.source.cmp(&b.source))
        });
        let chars: Vec<Arc<Char>> = members.iter().flat_map(|i| lines[*i].chars.clone()).collect();
        let starts =
            |bound: &f64| chars.iter().position(|c| visible_box(c, size).is_some_and(|b| geom::center_x(&b) > *bound));
        let mut cuts: Vec<usize> = bounds.iter().filter_map(starts).collect();
        cuts.sort_unstable();
        cuts.dedup();
        if cuts.is_empty() {
            continue;
        }
        cuts.insert(0, 0);
        cuts.push(chars.len());
        let mut rebuilt = Vec::new();
        for (run, cut) in cuts.windows(2).enumerate() {
            let part = &chars[cut[0]..cut[1]];
            let text = lines::normalize_run(&part.iter().map(|c| c.text.as_str()).collect::<String>());
            let boxes: Vec<BBox> = part.iter().filter_map(|c| visible_box(c, size)).collect();
            let Some(bbox) = geom::hull(&boxes).filter(|_| !text.is_empty()) else { continue };
            let source = members.get(run).map(|i| lines[*i].source).unwrap_or_else(|| {
                next += 1;
                next - 1
            });
            let template = lines[members[run.min(members.len() - 1)]].clone();
            let mut line = Line {
                text,
                bbox,
                source,
                chars: part.to_vec(),
                row: Some(row),
                run: run as i64,
                split_from_row: true,
                keeps_split: true,
                ..template
            };
            line.read_markers();
            lines::measure(&mut line, size);
            rebuilt.push(line);
        }
        if rebuilt.len() >= 2 {
            consumed.extend(members);
            output.extend(lines.extend(rebuilt));
        }
    }
    if !is_changed {
        return ids.to_vec();
    }
    let mut all: Vec<Id> = ids.iter().copied().filter(|i| !consumed.contains(i)).collect();
    all.extend(output);
    all.sort_by(|a, b| {
        let (a, b) = (&lines[*a], &lines[*b]);
        a.angle.cmp(&b.angle).then(geom::by_top(&a.bbox, &b.bbox)).then(a.source.cmp(&b.source))
    });
    all
}

//! Tables that repeated fills, repeated rows or a grid of their own show:
//! the port of `table_regions.py`.

use pdfdoc::paths::PathInfo;
use pyext::re;

use super::{Table, Verified};
use crate::geom::{self, BBox};
use crate::model::Line;
use crate::recover::is_numeric_value;
use crate::source::Source;

type Gutter = (f64, f64);

fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

fn lexical(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}

fn verified(bbox: BBox, lines: &[&Line], verified: Verified) -> Table {
    Table { verified: Some(Box::new(verified)), ..Table::plain(bbox, 80.0, super::sources(lines)) }
}

/// Lines on one level.
struct Band<'a> {
    bbox: BBox,
    lines: Vec<&'a Line>,
}

impl Band<'_> {
    fn center(&self) -> f64 {
        geom::center_y(&self.bbox)
    }

    fn has_letters(&self) -> usize {
        self.lines.iter().filter(|l| l.text.chars().any(pyext::is_alpha)).count()
    }

    /// The gaps between its lines that are at least this wide.
    fn gutters(&self, least: f64) -> Vec<Gutter> {
        let has_text = |l: &&&Line| l.text.chars().any(pyext::is_alnum);
        let mut boxes: Vec<BBox> = self.lines.iter().filter(has_text).map(|l| l.ink_or_box()).collect();
        boxes.sort_by(lexical);
        boxes.windows(2).map(|w| (w[0][2], w[1][0])).filter(|(a, b)| b - a >= least).collect()
    }
}

fn bands<'a>(lines: &[&'a Line], bounds: &BBox, tolerance: f64, margin: f64) -> Vec<Band<'a>> {
    let is_shown = |l: &&&Line| l.is_upright() && !l.only_formula && !pyext::strip(&l.text).is_empty();
    let mut visible: Vec<(BBox, &Line)> = lines.iter().filter(is_shown).map(|l| (l.ink_or_box(), *l)).collect();
    visible.sort_by(|a, b| geom::order(geom::center_y(&a.0), geom::center_y(&b.0)));
    let mut output: Vec<Band> = Vec::new();
    for (bbox, line) in visible {
        let center = geom::center_y(&bbox);
        if !(bounds[1] - margin..=bounds[3] + margin).contains(&center) || bbox[2] < bounds[0] || bbox[0] > bounds[2] {
            continue;
        }
        match output.last_mut().filter(|band| (center - band.center()).abs() <= tolerance) {
            Some(band) => {
                band.bbox = geom::union(&band.bbox, &bbox);
                band.lines.push(line);
            }
            None => output.push(Band { bbox, lines: vec![line] }),
        }
    }
    output
}

/// Filled rows of the page, from cells side by side.
fn row_fills(source: &Source) -> Vec<BBox> {
    let [width, height] = source.size;
    let is_visible = |p: &&PathInfo| {
        p.form_depth == 0 && p.filled && p.fill.is_some_and(|[r, g, b, a]| a > 0 && r.min(g).min(b) < 250)
    };
    let range = 0.002 * height..=0.09 * height;
    let shown = source.paths.iter().filter(is_visible).flat_map(|p| &p.rectangles);
    let mut rectangles: Vec<BBox> = shown.filter(|b| range.contains(&geom::height(b))).copied().collect();
    rectangles.sort_by(geom::by_top);
    let mut tiers: Vec<Vec<BBox>> = Vec::new();
    for b in rectangles {
        let fits = |tier: &&mut Vec<BBox>| {
            let first = &tier[0];
            let tolerance = 0.1 * geom::height(first);
            (b[1] - first[1]).abs() <= tolerance && (b[3] - first[3]).abs() <= tolerance
        };
        match tiers.last_mut().filter(fits) {
            Some(tier) => tier.push(b),
            None => tiers.push(vec![b]),
        }
    }
    let mut output = Vec::new();
    for mut tier in tiers {
        tier.sort_by(lexical);
        let mut joined: Vec<BBox> = Vec::new();
        for b in tier {
            match joined.last_mut().filter(|last| b[0] <= last[2] + 0.12 * geom::height(&b)) {
                Some(last) => *last = geom::union(last, &b),
                None => joined.push(b),
            }
        }
        output.extend(joined.into_iter().filter(|b| geom::width(b) >= 0.15 * width));
    }
    output
}

/// Fills of one size at equal distances.
fn repeated(fills: &[BBox]) -> Vec<Vec<BBox>> {
    let mut groups: Vec<Vec<BBox>> = Vec::new();
    for b in fills {
        let goes_on = |group: &&mut Vec<BBox>| {
            let first = &group[0];
            let height = geom::height(first);
            let pitch = b[1] - group[group.len() - 1][1];
            (first[0] - b[0]).abs().max((first[2] - b[2]).abs()) <= 0.2 * height
                && (geom::height(b) - height).abs() <= 0.18 * height
                && (0.85 * height..=2.15 * height).contains(&pitch)
                && (group.len() < 2 || (pitch - (group[1][1] - first[1])).abs() <= 0.2 * height)
        };
        match groups.iter_mut().rev().find(goes_on) {
            Some(group) => group.push(*b),
            None => groups.push(vec![*b]),
        }
    }
    groups.retain(|g| g.len() >= 3);
    groups
}

/// What the gutters of all rows have in common.
fn persistent(rows: &[Vec<Gutter>], least: f64) -> Vec<Gutter> {
    let mut common = rows[0].clone();
    for row in &rows[1..] {
        let meet = |(a, b): &Gutter| {
            let meets = row.iter().map(|(c, d)| (a.max(*c), b.min(*d)));
            meets.filter(|(a, b)| b - a >= least).collect::<Vec<Gutter>>()
        };
        common = common.iter().flat_map(meet).collect();
    }
    common
}

/// Gutters between numbers that end at the same places in most rows.
fn numeric_gutters(rows: &[Band], pitch: f64) -> Vec<Gutter> {
    let mut tracks: Vec<Vec<(usize, BBox, BBox)>> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let has_number = |l: &&&Line| is_numeric_value(&l.text) && l.text.chars().any(pyext::is_decimal);
        let mut boxes: Vec<BBox> = row.lines.iter().filter(has_number).map(|l| l.ink_or_box()).collect();
        boxes.sort_by(lexical);
        for pair in boxes.windows(2) {
            let (left, right) = (pair[0], pair[1]);
            if right[0] - left[2] < 0.5 * pitch {
                continue;
            }
            let fits = |track: &&mut Vec<(usize, BBox, BBox)>| {
                (left[2] - track[0].1[2]).abs() <= 0.25 * pitch && (right[2] - track[0].2[2]).abs() <= 0.25 * pitch
            };
            match tracks.iter_mut().find(fits) {
                Some(track) => track.push((i, left, right)),
                None => tracks.push(vec![(i, left, right)]),
            }
        }
    }
    let gutter = |track: Vec<(usize, BBox, BBox)>| {
        let mut ids: Vec<usize> = track.iter().map(|t| t.0).collect();
        ids.dedup();
        let left = track.iter().map(|t| t.1[2]).fold(f64::MIN, f64::max);
        let right = track.iter().map(|t| t.2[0]).fold(f64::MAX, f64::min);
        (ids.len() as f64 >= f64::max(3.0, 0.6 * rows.len() as f64) && right - left >= 0.5 * pitch)
            .then_some((left, right))
    };
    tracks.into_iter().filter_map(gutter).collect()
}

/// The levels of rules along the whole width.
fn edges(source: &Source, left: f64, right: f64, pitch: f64) -> Vec<f64> {
    let is_inside = |b: &BBox| left - 0.2 * pitch <= b[0] && b[0] < b[2] && b[2] <= right + 0.2 * pitch;
    let mut rules: Vec<BBox> =
        source.rules.iter().filter(|r| r.is_horizontal && is_inside(&r.bbox)).map(|r| r.bbox).collect();
    rules.sort_by(|a, b| geom::order(geom::center_y(a), geom::center_y(b)));
    let groups = {
        let mut groups: Vec<Vec<BBox>> = Vec::new();
        for b in rules {
            let fits = |g: &&mut Vec<BBox>| (geom::center_y(&b) - geom::center_y(&g[0])).abs() <= 0.09 * pitch;
            match groups.last_mut().filter(fits) {
                Some(group) => group.push(b),
                None => groups.push(vec![b]),
            }
        }
        groups
    };
    let level = |group: Vec<BBox>| {
        let mut spans: Vec<(f64, f64)> = group.iter().map(|b| (b[0], b[2])).collect();
        spans.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
        let (start, mut end) = spans[0];
        let mut covered = end - start;
        for (a, b) in &spans[1..] {
            covered += (b - end.max(*a)).max(0.0);
            end = end.max(*b);
        }
        let is_full = (start - left).abs() <= 0.2 * pitch
            && (end - right).abs() <= 0.2 * pitch
            && covered >= 0.85 * (right - left);
        is_full.then(|| geom::median(group.iter().map(geom::center_y)))
    };
    groups.into_iter().filter_map(level).collect()
}

fn follows(band: &Band, gutters: &[Gutter], least: f64) -> bool {
    let gaps = band.gutters(least);
    let is_open = |(left, right): &Gutter| {
        let x = (left + right) / 2.0;
        gaps.iter().any(|(a, b)| (*a..=*b).contains(&x))
    };
    !gutters.is_empty() && gutters.iter().all(is_open)
}

/// The table whose rows, or every second one, have these fills.
fn striped(source: &Source, fills: &[BBox]) -> Option<Table> {
    let [left, body_top, right, mut bottom] = hull(fills);
    let mut top = body_top;
    let height = geom::median(fills.iter().map(geom::height));
    let alternates = fills[1][1] - fills[0][1] > 1.5 * height;
    let step = if alternates { 2 } else { 1 };
    let pitch = geom::median(fills.windows(2).map(|w| w[1][1] - w[0][1])) / step as f64;
    let mut groups = bands(&source.lines(), &[left, top, right, bottom], 0.32 * pitch, 1.5 * pitch);
    let first = groups.iter().position(|g| g.center() >= top)?;
    let end = groups.iter().rposition(|g| g.center() <= bottom)? + 1;
    let inside = groups.get(first..end)?;
    let is_even =
        |(i, row): (usize, &Band)| (row.center() - inside[0].center() - i as f64 * pitch).abs() <= 0.26 * pitch;
    let is_filled = |(n, fill): (usize, &BBox)| (fill[1]..=fill[3]).contains(&inside[n * step].center());
    if inside.len() != (fills.len() - 1) * step + 1
        || !inside.iter().enumerate().all(is_even)
        || !fills.iter().enumerate().all(is_filled)
    {
        return None;
    }
    let gap = (1.4 * height).max(0.05 * (right - left));
    let gutters: Vec<Vec<Gutter>> = inside.iter().map(|r| r.gutters(gap)).collect();
    if gutters[1..].iter().any(Vec::is_empty) {
        return None;
    }
    let holds = |row: &[Gutter], x: f64| row.iter().any(|(a, b)| (*a..=*b).contains(&x));
    let middles = gutters[1].iter().map(|(a, b)| (a + b) / 2.0);
    let common = middles.into_iter().find(|x| gutters[2..].iter().all(|row| holds(row, *x)))?;
    let persistent = persistent(&gutters[1..], 0.5 * gap);
    let numeric = numeric_gutters(inside, pitch);
    let edges = edges(source, left, right, pitch);
    let has_edge = |low: f64, high: f64| edges.iter().any(|y| (low..=high).contains(y));
    let has_head = |row: &Band| {
        let letters = row.has_letters();
        (inside[0].center() - row.center() - pitch).abs() <= 0.26 * pitch
            && holds(&row.gutters(gap), common)
            && (has_edge(row.bbox[1] - 0.6 * pitch, row.bbox[1])
                || letters > 0 && inside[0].has_letters() == 0
                || has_edge(row.bbox[3] - 0.1 * pitch, top + 0.15 * pitch)
                    && follows(row, &persistent, gap)
                    && letters >= 2
                    && !row.lines.iter().any(|l| starts_like_caption(&l.text)))
    };
    let (mut start, mut stop) = (first, end);
    if first > 0 && has_head(&groups[first - 1]) {
        start -= 1;
        let bbox = groups[start].bbox;
        let above = edges.iter().copied().filter(|y| (bbox[1] - 0.6 * pitch..=bbox[1]).contains(y));
        top = above.fold(bbox[1], f64::min);
    } else if gutters[0].is_empty() {
        return None;
    }
    if let Some(row) = groups.get(end).filter(|row| {
        alternates
            && (row.center() - inside[inside.len() - 1].center() - pitch).abs() <= 0.26 * pitch
            && follows(row, &persistent, gap)
    }) {
        let range = row.bbox[3] - 0.08 * pitch..=row.bbox[3] + 0.45 * pitch;
        bottom = geom::smallest(edges.iter().copied().filter(|y| range.contains(y)))?;
        stop += 1;
    }
    let rows: Vec<Band> = groups.drain(start..stop).collect();
    let bounds = hull(rows.iter().map(|r| &r.bbox));
    if bounds[0] < left - 0.2 * pitch || bounds[2] > right + 0.2 * pitch {
        return None;
    }
    let range = bottom..=bottom + 0.25 * pitch;
    bottom = edges.iter().copied().filter(|y| range.contains(y)).fold(bottom, f64::max);
    let bbox = [
        (left.min(bounds[0]) - 0.2 * pitch).max(0.0),
        (top - 0.12 * pitch).max(0.0),
        (right.max(bounds[2]) + 0.2 * pitch).min(source.size[0]),
        (bottom + 0.12 * pitch).min(source.size[1]),
    ];
    let mut region_gutters = persistent;
    region_gutters.extend(numeric);
    region_gutters.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    region_gutters.dedup();
    let lines: Vec<&Line> = rows.iter().flat_map(|r| r.lines.iter().copied()).collect();
    let proof = Verified {
        region_rows: rows.len(),
        region_gutters,
        region_body: Some((body_top, bottom)),
        ..Verified::default()
    };
    Some(verified(bbox, &lines, proof))
}

fn starts_like_caption(text: &str) -> bool {
    re!(r"(?i)^(?:table|tab\.?|表格?)[\s:.–—-]*(?:\d+|[ivxlcdm]+|[一二三四五六七八九十]+)\b(?P<suffix>.*)$")
        .is_match(text)
}

pub fn striped_tables(source: &Source, excluded: &[BBox], graphics: &[BBox]) -> Vec<Table> {
    let mut output = Vec::new();
    for fills in repeated(&row_fills(source)) {
        let meets = |b: &BBox| excluded.iter().any(|e| geom::share_of_smaller(b, e) >= 0.15);
        if meets(&hull(&fills)) {
            continue;
        }
        let Some(table) = striped(source, &fills) else { continue };
        let b = &table.bbox;
        let is_drawn = graphics.iter().any(|g| geom::share_of_smaller(b, g) >= 0.25 && geom::share_in(g, b) < 0.9);
        if !meets(b) && !is_drawn {
            output.push(table);
        }
    }
    output
}

/// How a row looks that has a label and, far from it, a value with numbers.
fn value_shape(row: &Band, em: f64) -> Option<String> {
    let mut lines = row.lines.clone();
    lines.sort_by(|a, b| geom::order(a.ink_or_box()[0], b.ink_or_box()[0]));
    let (value, labels) = lines.split_last().filter(|(_, labels)| !labels.is_empty())?;
    let boxes: Vec<BBox> = labels.iter().map(|l| l.ink_or_box()).collect();
    let right = value.ink_or_box();
    let letters = |l: &&&Line| l.text.chars().filter(|c| pyext::is_alpha(*c)).count() >= 3;
    let is_pair = right[0] - hull(&boxes)[2] >= 3.5 * em
        && geom::width(&right) <= 9.0 * em
        && pyext::lstrip(&labels[0].text).chars().next().is_some_and(pyext::is_alpha)
        && labels.iter().any(|l| letters(&l))
        && re!(r"\d+").count(&value.text) >= 2;
    let words: Vec<&str> = pyext::split_ws(&value.text).collect();
    is_pair.then(|| {
        let digits = re!(r"\d+").sub("0", &words.join(" ")).into_owned();
        re!(r"[^\W\d_]+").sub("A", &digits).into_owned()
    })
}

/// Rows of labels and values that all look alike.
pub fn label_value_tables(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines = source.lines();
    let has_digit = |l: &&&Line| l.is_upright() && l.text.chars().any(pyext::is_digit);
    let height = |l: &&Line| if l.height != 0.0 { l.height } else { geom::height(&l.bbox) };
    let heights: Vec<f64> = lines.iter().filter(has_digit).map(height).collect();
    let em = geom::median(heights.iter().copied());
    if lines.len() < 8 || heights.len() < 4 || em <= 0.0 {
        return Vec::new();
    }
    let bands = bands(&lines, &[0.0, 0.0, source.size[0], source.size[1]], 0.34 * em, 0.0);
    let shapes: Vec<Option<String>> = bands.iter().map(|b| value_shape(b, em)).collect();
    let mut output = Vec::new();
    let mut cursor = 0;
    for start in 0..bands.len().saturating_sub(3) {
        if start < cursor || shapes[start].is_none() {
            continue;
        }
        let first = &bands[start];
        let pitch = bands[start + 1].center() - first.center();
        if !(1.65 * em..=3.0 * em).contains(&pitch) {
            continue;
        }
        let goes_on = |i: &usize| {
            let row = &bands[*i];
            shapes[*i] == shapes[start]
                && (row.center() - first.center() - (i - start) as f64 * pitch).abs() <= 0.17 * pitch
                && (row.bbox[0] - first.bbox[0]).abs() <= 0.24 * em
                && (row.bbox[2] - first.bbox[2]).abs() <= 0.24 * em
        };
        let end = start + 1 + (start + 1..bands.len()).take_while(goes_on).count();
        if end - start < 4 {
            continue;
        }
        cursor = end;
        if start > 0 && first.center() - bands[start - 1].center() < 1.35 * pitch
            || end < bands.len() && bands[end].center() - bands[end - 1].center() < 1.35 * pitch
        {
            continue;
        }
        let rows = &bands[start..end];
        let bbox = geom::expand(&hull(rows.iter().map(|r| &r.bbox)), 0.12 * em);
        if excluded.iter().any(|e| geom::share_of_smaller(&bbox, e) >= 0.15)
            || source.rules.iter().any(|r| geom::share_in(&r.bbox, &bbox) >= 0.5)
        {
            continue;
        }
        let lines: Vec<&Line> = rows.iter().flat_map(|r| r.lines.iter().copied()).collect();
        output.push(verified(bbox, &lines, Verified { region_rows: rows.len(), ..Verified::default() }));
    }
    output
}

/// Whether a table's grid cuts a drawing into parts above and below it.
pub fn cuts(table: &BBox, graphic: &BBox) -> bool {
    let width = geom::width(table);
    table[1] >= graphic[1]
        && table[3] <= graphic[3]
        && width > 0.0
        && (table[0] - graphic[0]).abs().max((table[2] - graphic[2]).abs()) <= 0.025 * width
}

/// Grids that are drawn as one path or by lines in a frame.
pub fn drawn_grids(source: &Source, excluded: &[BBox], graphics: &[BBox]) -> Vec<Table> {
    if graphics.is_empty() || source.rules.len() < 7 {
        return Vec::new();
    }
    let mut output = Vec::new();
    for (at, path) in source.paths.iter().enumerate() {
        let bbox = path.bbox;
        let is_grid = path.form_depth == 0
            && !path.filled
            && path.stroked
            && (path.segments >= 11 || path.segments == 5)
            && graphics.iter().any(|g| cuts(&bbox, g))
            && !excluded.iter().any(|e| geom::share_of_smaller(&bbox, e) >= 0.15);
        let [left, top, right, bottom] = bbox;
        let tolerance = 0.025 * (right - left).min(bottom - top);
        if !is_grid || tolerance <= 0.0 {
            continue;
        }
        let spans_x = |b: &BBox| (b[0] - left).abs().max((b[2] - right).abs()) <= tolerance;
        let spans_y = |b: &BBox| (b[1] - top).abs().max((b[3] - bottom).abs()) <= tolerance;
        let levels = |is_horizontal: bool| -> Vec<f64> {
            let at = |b: &BBox| if is_horizontal { geom::center_y(b) } else { geom::center_x(b) };
            let range = if is_horizontal { top..=bottom } else { left..=right };
            let fits = |b: &BBox| range.contains(&at(b)) && if is_horizontal { spans_x(b) } else { spans_y(b) };
            let own = source.rules.iter().filter(|r| r.is_horizontal == is_horizontal && fits(&r.bbox));
            let mut levels: Vec<f64> = own.map(|r| at(&r.bbox)).collect();
            levels.sort_by(f64::total_cmp);
            levels.dedup();
            levels
        };
        let (ys, xs) = (levels(true), levels(false));
        if ys.len() < 3
            || xs.len() < 4
            || (ys[0] - top).max(bottom - ys[ys.len() - 1]).max(xs[0] - left).max(right - xs[xs.len() - 1]) > tolerance
        {
            continue;
        }
        let mut strokes = i64::from(path.segments);
        if path.segments == 5 {
            let belongs = |(i, p): &(usize, &PathInfo)| {
                let b = &p.bbox;
                *i != at
                    && p.form_depth == 0
                    && p.stroked
                    && !p.filled
                    && p.segments % 2 == 0
                    && b[0] >= left - tolerance
                    && b[1] >= top - tolerance
                    && b[2] <= right + tolerance
                    && b[3] <= bottom + tolerance
                    && (spans_x(b) || spans_y(b))
            };
            strokes += source.paths.iter().enumerate().filter(belongs).map(|(_, p)| i64::from(p.segments)).sum::<i64>();
        }
        if strokes != 2 * (ys.len() + xs.len()) as i64 - 3 {
            continue;
        }
        let is_inside = |l: &&Line| {
            let b = l.ink_or_box();
            l.is_upright() && geom::contains(&bbox, geom::center_x(&b), geom::center_y(&b))
        };
        let lines: Vec<&Line> = source.lines().into_iter().filter(is_inside).collect();
        if lines.is_empty() || lines.iter().any(|l| geom::share_in(&l.ink_or_box(), &bbox) < 0.98) {
            continue;
        }
        let proof = Verified {
            region_rows: ys.len() - 1,
            region_columns: xs.len() - 1,
            grid: (path.segments == 5).then_some((xs, ys)),
            ..Verified::default()
        };
        output.push(verified(bbox, &lines, proof));
    }
    output
}

/// What remains of drawings above and below the tables in them.
pub fn split_graphics(graphics: &[BBox], tables: &[BBox]) -> Vec<BBox> {
    let mut tables = tables.to_vec();
    tables.sort_by(lexical);
    let mut graphics = graphics.to_vec();
    for table in &tables {
        let split = |b: BBox| {
            if !cuts(table, &b) {
                return vec![b];
            }
            let parts = [[b[0], b[1], b[2], table[1]], [b[0], table[3], b[2], b[3]]];
            parts.into_iter().filter(|b| b[3] > b[1]).collect()
        };
        graphics = graphics.into_iter().flat_map(split).collect();
    }
    graphics
}

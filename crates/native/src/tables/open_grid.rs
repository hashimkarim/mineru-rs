//! The columns of a captioned table whose rules do not separate all of them:
//! the port of `table_open_grid.py`.

use std::collections::HashSet;

use pyext::re;

use crate::geom::{self, BBox};
use crate::model::Rule;
use crate::recover::text::{Glyph, Row, Text};
use crate::recover::{Input, engine};
use crate::source::Source;

type Span = (f64, f64);

/// The spaces that all rows leave free.
fn common_gutters(rows: &[&Vec<&Glyph>], width: f64, least: f64) -> Vec<Span> {
    let mut common = vec![(0.0, width)];
    for glyphs in rows {
        let mut gaps: Vec<Span> = Vec::new();
        let mut edge = glyphs[0].bbox[2];
        for glyph in &glyphs[1..] {
            if glyph.bbox[0] - edge >= least {
                gaps.push((edge, glyph.bbox[0]));
            }
            edge = edge.max(glyph.bbox[2]);
        }
        let part = |(a, b): &Span| {
            let (a, b) = (*a, *b);
            gaps.iter().map(move |(start, stop)| (a.max(*start), b.min(*stop))).collect::<Vec<_>>()
        };
        common = common.iter().flat_map(part).filter(|(a, b)| b - a >= least).collect();
    }
    common
}

/// The text of a row in each column, if all are filled.
fn cells(glyphs: &[&Glyph], tracks: &[f64]) -> Option<Vec<String>> {
    let mut contents = vec![Vec::new(); tracks.len() - 1];
    for glyph in glyphs {
        let b = &glyph.bbox;
        let col = tracks.partition_point(|x| *x <= geom::center_x(b)).checked_sub(1)?;
        let content = contents.get_mut(col)?;
        if b[0] < tracks[col] - 0.25 || b[2] > tracks[col + 1] + 0.25 {
            return None;
        }
        content.push(glyph.text.as_str());
    }
    let is_full = contents.iter().all(|c| !c.is_empty());
    is_full.then(|| contents.iter().map(|c| c.concat()).collect())
}

/// The columns under each label that stands over several, and where the
/// upper row ends.
fn head_groups(upper: &Row, lower: &[&Glyph], tracks: &[f64], rails: &[f64], em: f64) -> Option<(Vec<Span>, f64)> {
    let mut groups: Vec<Span> = Vec::new();
    let (mut top, mut bottom) = (f64::NEG_INFINITY, f64::INFINITY);
    let mut edges = vec![0.0];
    edges.extend(rails);
    edges.extend(tracks.last());
    let place = |at: f64| tracks.partition_point(|x| *x <= at);
    for label in &upper.tokens {
        let [left, _, right, low] = label.bbox;
        if place(left) == place(right) {
            continue;
        }
        let around = edges.windows(2).find(|w| w[0] <= left && right <= w[1])?;
        let (start, stop) = (around[0], around[1]);
        if groups.contains(&(start, stop)) || ((left + right - start - stop) / 2.0).abs() > em {
            return None;
        }
        let below = lower.iter().filter(|g| start <= g.bbox[0] && g.bbox[2] <= stop);
        let high = geom::smallest(below.map(|g| g.bbox[1])).filter(|y| *y > low)?;
        groups.push((start, stop));
        top = top.max(low);
        bottom = bottom.min(high);
    }
    (!groups.is_empty() && top < bottom).then_some((groups, (top + bottom) / 2.0))
}

/// The missing rules, if the whole table can be read with them.
pub fn infer(source: &Source, bounds: &BBox, divider: f64, rails: &[BBox]) -> Vec<Rule> {
    find(source, bounds, divider, rails).unwrap_or_default()
}

fn find(source: &Source, bounds: &BBox, divider: f64, rails: &[BBox]) -> Option<Vec<Rule>> {
    let [x0, y0, x1, y1] = *bounds;
    let width = x1 - x0;
    let divider = divider - y0;
    let input = Input { bbox: *bounds, page: source.size, angle: 0, chars: &source.chars, rules: &[], paths: &[] };
    let text = Text::new(&input)?;
    let em = text.em;
    let rows: Vec<Vec<&Glyph>> = text.rows.iter().map(|r| text.members(r)).collect();
    let centers: Vec<f64> = rows.iter().map(|row| geom::median(row.iter().map(|g| geom::center_y(&g.bbox)))).collect();
    let levels = centers.partition_point(|y| *y <= divider);
    if !matches!(levels, 1 | 2) || rows.len() < levels + 4 {
        return None;
    }
    let (head, data) = rows.split_at(levels);
    let steps: Vec<f64> = centers[levels..].windows(2).map(|w| w[1] - w[0]).collect();
    let pitch = geom::median(steps.iter().copied());
    if !(0.9 * em..=2.0 * em).contains(&pitch) || steps.iter().any(|s| (s - pitch).abs() > 0.35 * em) {
        return None;
    }
    let below: Vec<&Vec<&Glyph>> = data.iter().chain([&head[levels - 1]]).collect();
    let gutters = common_gutters(&below, width, 0.55 * em);
    let printed = crate::recover::sorted(rails.iter().map(|b| geom::center_x(b) - x0));
    let is_free = |x: &f64| gutters.iter().any(|(a, b)| a <= x && x <= b);
    if !(3..=24).contains(&gutters.len()) || !printed.iter().all(is_free) {
        return None;
    }
    let mut tracks = vec![0.0];
    tracks.extend(
        gutters.iter().map(|(a, b)| printed.iter().copied().find(|x| a <= x && x <= b).unwrap_or((a + b) / 2.0)),
    );
    tracks.push(width);
    cells(&head[levels - 1], &tracks)?;
    let value = re!(r"^(?:[+−-]?\d+(?:[.,]\d+)*(?:[%‰a-zA-Z]{1,3})?[∗*†‡]?|[-–—])\Z");
    for row in data {
        let cells = cells(row, &tracks)?;
        if value.is_match(&cells[0]) || cells[1..].iter().filter(|c| value.is_match(c)).count() < 2 {
            return None;
        }
    }
    let (groups, split) =
        if levels == 2 { head_groups(&text.rows[0], &rows[1], &tracks, &printed, em)? } else { (Vec::new(), 0.0) };
    let top = |x: f64| if groups.iter().any(|(a, b)| *a < x && x < *b) { split } else { 0.0 };
    let mut rules: Vec<Rule> = tracks.iter().map(|x| Rule::down(x0 + x, y0 + top(*x), y1)).collect();
    let mut ys = vec![0.0, divider];
    ys.extend(centers[levels..].windows(2).map(|w| (w[0] + w[1]) / 2.0));
    ys.push(y1 - y0);
    rules.extend(ys.iter().map(|y| Rule::across(y0 + y, x0, x1)));
    rules.extend(groups.iter().map(|(a, b)| Rule::across(y0 + split, x0 + a, x0 + b)));
    let table = engine::recover(&Input { rules: &rules, ..input })?;
    if table.grid.rows != rows.len() || table.grid.cols != tracks.len() - 1 {
        return None;
    }
    let assigned: Vec<usize> = table.grid.cells.iter().flat_map(|c| c.sources.iter().copied()).collect();
    let unique: HashSet<usize> = assigned.iter().copied().collect();
    let sources: HashSet<usize> = text.glyphs.iter().map(|g| g.source).collect();
    (assigned.len() == text.glyphs.len() && unique == sources).then_some(rules)
}

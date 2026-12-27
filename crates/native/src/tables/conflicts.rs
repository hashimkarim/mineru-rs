//! Tables between rules that would swallow running text: what
//! `table_detection.py` does to exclude them.

use std::collections::{BTreeMap, BTreeSet};

use docvortex_core::rule_text;
use pyext::re;

use super::Table;
use super::annotations::is_note;
use super::rules::Span;
use crate::geom::{self, BBox};
use crate::layout::Layout;
use crate::model::Line;
use crate::source::Source;

/// A table with the rules it lies between, if it was found by them.
pub type Found = (Table, Option<Span>);

/// Drops the tables that hold text between other tables.
pub fn exclude(source: &Source, found: Vec<Found>) -> Vec<Table> {
    let mut rejected = spanning_paragraphs(source, &found);
    rejected.extend(between_tables(source, &found));
    rejected.extend(beside_narrow_grids(source, &found));
    rejected.extend(around_others(source, &found));
    let kept = found.into_iter().enumerate().filter(|(i, _)| !rejected.contains(i));
    kept.map(|(_, (table, _))| table).collect()
}

/// The upright ones among the tables that were found by rules.
fn spans(found: &[Found]) -> Vec<(usize, &Span)> {
    let upright = found.iter().enumerate().filter(|(_, (table, _))| table.angle == 0);
    upright.filter_map(|(i, (_, span))| Some((i, span.as_ref()?))).collect()
}

/// The upright ones among the closed grids.
fn grids(found: &[Found]) -> Vec<BBox> {
    let is_grid = |(table, span): &&Found| span.is_none() && table.angle == 0;
    found.iter().filter(is_grid).map(|(table, _)| table.core_or_box()).collect()
}

fn letters(text: &str) -> usize {
    text.chars().filter(|c| pyext::is_alpha(*c)).count()
}

/// Whether a line ends with a sentence or a colon.
fn is_finished(text: &str) -> bool {
    pyext::rstrip(text).ends_with(['.', '。', '!', '！', '?', '？', ':', '：'])
}

/// Tables that reach over paragraphs into a grid below.
fn spanning_paragraphs(source: &Source, found: &[Found]) -> BTreeSet<usize> {
    let grids = grids(found);
    let mut drafts = Vec::new();
    let mut ids = Vec::new();
    for (i, span) in spans(found) {
        if span.caption.is_none() && span.em > 0.0 {
            let members = span.rows.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect();
            let whole = geom::union(&span.top, &span.bottom);
            drafts.push((span.em, span.top[1].min(span.bottom[1]), span.top[3].max(span.bottom[3]), whole, members));
            ids.push(i);
        }
    }
    if grids.is_empty() || drafts.is_empty() {
        return BTreeSet::new();
    }
    let is_prose = |l: &Line| {
        l.is_upright()
            && !l.starts_caption
            && !l.only_formula
            && l.kind.is_none()
            && l.weight.filter(|w| *w != 0.0).unwrap_or(400.0) < 600.0
            && re!(r"\b[A-Za-z]{2,}\b").count(&l.text) >= 6
    };
    let rules: Vec<(BBox, bool)> = source.rules.iter().map(|r| (r.bbox, !r.is_horizontal)).collect();
    let lines: Vec<_> = source.lines().into_iter().map(|l| (l.bbox, l.source, is_prose(l))).collect();
    let conflicts = rule_text::prose_rule_conflicts(&drafts, &grids, &rules, &lines);
    ids.into_iter().zip(conflicts).filter(|(_, is_wrong)| *is_wrong).map(|(i, _)| i).collect()
}

/// Whether there is running text between two tables.
fn has_text_between(source: &Source, gap: &BBox, are_grids: bool) -> bool {
    let [left, top, right, bottom] = *gap;
    let across = left..=right;
    let joins = |b: &BBox| across.contains(&geom::center_x(b)) && b[1] <= top && b[3] >= bottom;
    if source.rules.iter().any(|r| !r.is_horizontal && joins(&r.bbox)) {
        return false;
    }
    let is_inside = |l: &&Line| {
        let y = geom::center_y(&l.bbox);
        l.is_upright() && top < y && y < bottom && across.contains(&geom::center_x(&l.bbox))
    };
    if are_grids {
        let is_prose = |l: &&Line| {
            geom::width(&l.bbox) >= 0.3 * (right - left)
                && !l.starts_caption
                && !is_note(&l.text)
                && letters(&l.text) >= 6
        };
        let prose: Vec<&Line> = source.lines().into_iter().filter(is_inside).filter(is_prose).collect();
        let y = |l: &&Line| geom::center_y(&l.bbox);
        let (Some(first), Some(last)) =
            (geom::first_min(prose.iter().copied(), y), geom::first_max(prose.iter().copied(), y))
        else {
            return false;
        };
        return prose.len() >= 2
            && y(&last) - y(&first) > first.height.max(last.height)
            && prose.iter().any(|l| is_finished(&l.text));
    }
    let ids: Vec<usize> = source.ids.iter().copied().filter(|i| is_inside(&&source.lines[*i])).collect();
    if ids.len() < 6 {
        return false;
    }
    let layout = Layout::new(&source.lines, &ids, source.size, 0, &[]);
    let is_column = |lane: &&crate::lanes::Lane| {
        let width = lane.width();
        let ends = re!(r#"[。！？.!?][”’）)\"]?\s*$"#);
        width >= 0.23 * (right - left)
            && lane.items.iter().filter(|(_, b)| geom::width(b) >= 0.85 * width).count() >= 2
            && lane.items.iter().any(|(id, _)| ends.is_match(&source.lines[*id].text))
    };
    layout.lanes.iter().filter(is_column).count() >= 2
}

/// Tables that reach over the text between two others.
fn between_tables(source: &Source, found: &[Found]) -> BTreeSet<usize> {
    let spans = spans(found);
    let grids = grids(found);
    let mut by_caption: BTreeMap<i64, &Span> = BTreeMap::new();
    for (_, span) in &spans {
        let Some((id, caption)) = &span.caption else { continue };
        if (0.0..=span.em).contains(&(span.top[1] - caption[3])) {
            let first = by_caption.entry(*id).or_insert(span);
            if span.top[1] < first.top[1] {
                *first = span;
            }
        }
    }
    let mut conflicts = BTreeSet::new();
    let Some((_, first)) = spans.first() else { return conflicts };
    let em = first.em;
    let ends: Vec<BBox> = spans.iter().map(|(_, span)| span.bottom).collect();
    let mut regions: Vec<(BBox, f64, &[BBox], bool)> = Vec::new();
    for span in by_caption.values() {
        regions.extend(span.caption.map(|(_, b)| (span.top, b[1], &ends[..], false)));
    }
    if grids.len() > 1 {
        regions.extend(grids.iter().map(|b| (*b, b[1], &grids[..], true)));
    }
    for (lower, bottom, choices, are_grids) in regions {
        let above = choices.iter().filter(|b| b[3] <= bottom && geom::overlap_x(b, &lower) >= 0.8);
        let Some(upper) = geom::first_max(above, |b| b[3]) else { continue };
        let gap = [upper[0].max(lower[0]), upper[3], upper[2].min(lower[2]), bottom];
        if geom::height(&gap) < 3.0 * em || geom::width(&gap) < 0.8 * geom::width(upper).max(geom::width(&lower)) {
            continue;
        }
        let crosses = |span: &Span| {
            span.top[1] <= upper[3]
                && span.bottom[3] >= lower[1]
                && span.top[0].max(span.bottom[0]) <= gap[0] + em
                && span.top[2].min(span.bottom[2]) >= gap[2] - em
        };
        let crossing: Vec<usize> = spans.iter().filter(|(_, span)| crosses(span)).map(|(i, _)| *i).collect();
        if !crossing.is_empty() && has_text_between(source, &gap, are_grids) {
            conflicts.extend(crossing);
        }
    }
    conflicts
}

/// Tables that hold a narrow grid and the text beside it.
fn beside_narrow_grids(source: &Source, found: &[Found]) -> BTreeSet<usize> {
    let spans = spans(found);
    let mut rejected = BTreeSet::new();
    let Some((_, first)) = spans.first() else { return rejected };
    let em = first.em;
    let is_narrow = |b: &&BBox| geom::width(b) < f64::max(40.0, 10.0 * em);
    for grid in grids(found).iter().filter(is_narrow) {
        for (i, span) in &spans {
            let outer = geom::union(&span.top, &span.bottom);
            if rejected.contains(i)
                || geom::width(&outer) < 2.0 * geom::width(grid)
                || geom::share_in(grid, &outer) < 0.94
            {
                continue;
            }
            let near = |b: &BBox, x: f64| (b[0] - em..=b[2] + em).contains(&x);
            let is_wall = |b: &BBox| {
                let x = geom::center_x(b);
                near(&outer, x) && !near(grid, x) && b[1] <= grid[1] + em && b[3] >= grid[3] - em
            };
            if source.rules.iter().any(|r| !r.is_horizontal && is_wall(&r.bbox)) {
                continue;
            }
            let is_beside = |l: &&Line| {
                let b = &l.bbox;
                let y = geom::center_y(b);
                l.is_upright()
                    && grid[1] < y
                    && y < grid[3]
                    && outer[0] - em <= b[0]
                    && b[2] <= outer[2] + em
                    && (b[2] <= grid[0] || b[0] >= grid[2])
                    && geom::width(b) >= 4.0 * em
                    && letters(&l.text) >= 6
                    && is_finished(&l.text)
            };
            let ys: Vec<f64> = source.lines().into_iter().filter(is_beside).map(|l| geom::center_y(&l.bbox)).collect();
            let spread = geom::largest(ys.iter().copied()).zip(geom::smallest(ys.iter().copied()));
            if ys.len() >= 2 && spread.is_some_and(|(low, high)| low - high > em) {
                rejected.insert(*i);
            }
        }
    }
    rejected
}

/// Tables around another with the same cells and text above and below it.
fn around_others(source: &Source, found: &[Found]) -> BTreeSet<usize> {
    let mut groups: BTreeMap<BTreeSet<i64>, Vec<(usize, &Span, BBox)>> = BTreeMap::new();
    let mut rejected = BTreeSet::new();
    if found.len() < 2 {
        return rejected;
    }
    for (i, span) in spans(found) {
        let dense = span.rows.iter().filter(|r| r.is_dense());
        let members: BTreeSet<i64> = dense.flat_map(|r| &r.fragments).map(|f| f.line).collect();
        if !members.is_empty() {
            groups.entry(members).or_default().push((i, span, geom::union(&span.top, &span.bottom)));
        }
    }
    let mut discarded: Vec<BBox> = Vec::new();
    for peers in groups.values().filter(|peers| peers.len() >= 2) {
        for (i, outer, b) in peers {
            let em = outer.em;
            let is_wall = |v: &BBox| {
                (b[0] - em..=b[2] + em).contains(&geom::center_x(v)) && v[1] <= b[1] + em && v[3] >= b[3] - em
            };
            if source.rules.iter().any(|r| !r.is_horizontal && is_wall(&r.bbox)) {
                continue;
            }
            let has_text_around = |core: &BBox| {
                let is_around = b[1] + 2.0 * em < core[1]
                    && core[1] < core[3]
                    && core[3] < b[3] - 2.0 * em
                    && b[0] <= core[0] + em
                    && b[2] >= core[2] - em
                    && (core[0] - b[0]).max(b[2] - core[2]) > 2.0 * em;
                let is_prose = |r: &&super::rows::VisualRow| {
                    r.fragments.len() == 1
                        && geom::width(&r.bbox) >= 0.45 * geom::width(core)
                        && letters(&r.fragments[0].text) >= 6
                };
                let prose = || outer.rows.iter().filter(is_prose);
                let before = prose().filter(|r| r.bbox[3] < core[1] - em).count();
                let after = prose().filter(|r| r.bbox[1] > core[3] + em).count();
                is_around && before > 0 && after > 0 && before.max(after) >= 2
            };
            if peers.iter().any(|(_, _, core)| has_text_around(core)) {
                rejected.insert(*i);
                discarded.push(*b);
            }
        }
    }
    if discarded.is_empty() {
        return rejected;
    }
    // A table that is another with its caption taken for the first row.
    for peers in groups.values() {
        for (i, shell, b) in peers.iter().filter(|(_, shell, _)| shell.caption.is_none()) {
            let touches = |outer: &BBox| {
                geom::share_in(b, outer) >= 0.99
                    || (b[1] - outer[3]).abs() <= shell.em && geom::overlap_x(b, outer) >= 0.9
            };
            let is_same = |body: &Span, core: &BBox| {
                let Some((caption, _)) = body.caption else { return false };
                let Some((first, rest)) = shell.rows.split_first() else { return false };
                let ids = |rows: &[super::rows::VisualRow]| -> Vec<i64> {
                    rows.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect()
                };
                b[1] < core[1]
                    && b[0] == core[0]
                    && b[2..] == core[2..]
                    && rest.len() == body.rows.len()
                    && first.fragments.len() == 1
                    && first.fragments[0].line == caption
                    && first.center < core[1]
                    && ids(rest) == ids(&body.rows)
            };
            if !rejected.contains(i)
                && discarded.iter().any(touches)
                && peers.iter().any(|(_, body, core)| is_same(body, core))
            {
                rejected.insert(*i);
            }
        }
    }
    rejected
}

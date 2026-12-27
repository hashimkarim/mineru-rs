//! Tables between horizontal rules and in grids of rules: the port of
//! `table_rules.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use docvortex_core::{table_candidates, table_merge};
use pdfdoc::paths::PathInfo;
use pyext::re;

use super::Table;
use super::annotations::{self, Core, NoteRow};
use super::rows::{self, VisualRow, fragments, group, stable_columns};
use crate::geom::{self, BBox, Size};
use crate::model::{Kind, Line, LocalRule, local_rules};
use crate::source::{ContinuationGrid, Source};

/// The text and the rules of a page, turned upright.
pub struct Sheet<'a> {
    pub rows: &'a [VisualRow],
    pub lines: &'a [&'a Line],
    pub rules: &'a [LocalRule],
    pub size: Size,
    pub angle: i32,
    pub em: f64,
    /// Where tables have been found already.
    pub excluded: &'a [BBox],
    pub captions: &'a [(&'a Line, BBox)],
}

/// A caption that separates two tables with the same rules: its box, the
/// rule beside it, whether it stands above its table, the size of the text
/// and whether the first or last caption stands outside the rules.
pub type CaptionEdge = (BBox, BBox, bool, f64, bool);

fn hull<'a>(boxes: impl IntoIterator<Item = &'a BBox>) -> BBox {
    geom::hull(boxes).expect("there are boxes")
}

fn center(rule: &LocalRule) -> f64 {
    geom::center_y(&rule.bbox)
}

fn mean(values: &[f64]) -> f64 {
    pyext::fsum(values.iter().copied()) / values.len() as f64
}

/// The means of values that lie close together.
fn cluster(mut values: Vec<f64>, tolerance: f64) -> Vec<f64> {
    values.sort_by(f64::total_cmp);
    let mut groups: Vec<Vec<f64>> = Vec::new();
    for value in values {
        match groups.last_mut().filter(|g| (value - mean(g)).abs() <= tolerance) {
            Some(group) => group.push(value),
            None => groups.push(vec![value]),
        }
    }
    groups.iter().map(|g| mean(g)).collect()
}

/// Long horizontal rules with the same ends, from top to bottom.
pub fn long_rules(rules: &[LocalRule], em: f64, shortest: Option<f64>, tolerance: Option<f64>) -> Vec<Vec<LocalRule>> {
    let shortest = shortest.unwrap_or((10.0 * em).max(40.0));
    let tolerance = tolerance.unwrap_or((2.0 * em).max(4.0));
    let mut long: Vec<LocalRule> =
        rules.iter().filter(|r| r.is_horizontal && geom::width(&r.bbox) >= shortest).copied().collect();
    long.sort_by(|a, b| {
        let key = |r: &LocalRule| [r.bbox[0], r.bbox[2], r.bbox[1]];
        key(a).partial_cmp(&key(b)).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut groups: Vec<Vec<LocalRule>> = Vec::new();
    for rule in long {
        let fits =
            |group: &&mut Vec<LocalRule>| [0, 2].iter().all(|e| (rule.bbox[*e] - group[0].bbox[*e]).abs() <= tolerance);
        match groups.iter_mut().find(fits) {
            Some(group) => group.push(rule),
            None => groups.push(vec![rule]),
        }
    }
    for group in &mut groups {
        group.sort_by(|a, b| geom::order(center(a), center(b)));
        let mut unique: Vec<LocalRule> = Vec::new();
        for rule in group.iter() {
            if !unique.iter().any(|u| (center(rule) - center(u)).abs() <= 1.0) {
                unique.push(*rule);
            }
        }
        *group = unique;
    }
    groups.retain(|g| g.len() >= 2);
    groups
}

/// Whether vertical rules join two horizontal ones.
fn share_tracks(top: &LocalRule, bottom: &LocalRule, rules: &[LocalRule], em: f64) -> bool {
    let (a, b) = (&top.bbox, &bottom.bbox);
    let (left, right) = (a[0].max(b[0]), a[2].min(b[2]));
    let ends = (2.0 * em).max(4.0);
    let wider = geom::width(a).max(0.1).max(geom::width(b).max(0.1));
    if (right - left).max(0.0) / wider < 0.9 || (a[0] - b[0]).abs() > ends || (a[2] - b[2]).abs() > ends {
        return false;
    }
    let slack = (0.25 * em).max(1.0);
    let spans = |r: &&LocalRule| {
        !r.is_horizontal
            && r.bbox[1] <= center(top) + slack
            && r.bbox[3] >= center(bottom) - slack
            && (left - slack..=right + slack).contains(&geom::center_x(&r.bbox))
    };
    let tracks = cluster(rules.iter().filter(spans).map(|r| geom::center_x(&r.bbox)).collect(), slack);
    let near = |edge: f64| tracks.iter().any(|t| (t - edge).abs() <= ends);
    near(left) && near(right) || tracks.iter().filter(|t| left + slack < **t && **t < right - slack).count() >= 2
}

fn split_connected(groups: Vec<Vec<LocalRule>>, rules: &[LocalRule], em: f64, least: usize) -> Vec<Vec<LocalRule>> {
    let mut output = Vec::new();
    for group in groups {
        let mut parts: Vec<Vec<LocalRule>> = Vec::new();
        for rule in group {
            match parts.last_mut().filter(|p| share_tracks(&p[p.len() - 1], &rule, rules, em)) {
                Some(part) => part.push(rule),
                None => parts.push(vec![rule]),
            }
        }
        output.extend(parts.into_iter().filter(|p| p.len() >= least));
    }
    output
}

/// Horizontal rules that vertical ones join to grids.
pub fn grids(rules: &[LocalRule], em: f64) -> Vec<Vec<LocalRule>> {
    split_connected(long_rules(rules, em, None, None), rules, em, 2)
}

/// Where vertical rules run through all of these horizontal ones.
pub fn tracks(horizontal: &[LocalRule], rules: &[LocalRule], em: f64) -> Vec<f64> {
    let (Some(first), Some(last)) = (horizontal.first(), horizontal.last()) else { return Vec::new() };
    let (top, bottom) = (center(first), center(last));
    let bounds = hull(horizontal.iter().map(|r| &r.bbox));
    let slack = (0.25 * em).max(2.0);
    let spans = |r: &&LocalRule| {
        let common = (r.bbox[3].min(bottom) - r.bbox[1].max(top)).max(0.0);
        !r.is_horizontal
            && common / (bottom - top).max(0.1) >= 0.9
            && (bounds[0] - slack..=bounds[2] + slack).contains(&geom::center_x(&r.bbox))
    };
    cluster(rules.iter().filter(spans).map(|r| geom::center_x(&r.bbox)).collect(), (0.1 * em).max(1.0))
}

/// How many columns between the tracks have text.
pub(super) fn occupied(rows: &[&VisualRow], tracks: &[f64]) -> usize {
    let mut columns = BTreeSet::new();
    for fragment in rows.iter().flat_map(|r| &r.fragments) {
        let x = geom::center_x(&fragment.local);
        columns.extend(tracks.windows(2).position(|w| w[0] < x && x < w[1]));
    }
    columns.len()
}

/// Grids around this region that have at least two columns there.
pub fn multicolumn_grids(source: &Source, em: f64, region: &BBox) -> Vec<BBox> {
    let rules = local_rules(&source.rules, source.size, 0);
    let slack = (0.25 * em).max(2.0);
    let mut output = Vec::new();
    let mut rows: Option<Vec<VisualRow>> = None;
    for part in grids(&rules, em) {
        let bbox = hull(part.iter().map(|r| &r.bbox));
        if part.len() < 4
            || geom::share_in(region, &bbox) < 0.95
            || source.form_boxes.iter().any(|f| geom::share_of_smaller(&bbox, f) >= 0.5)
        {
            continue;
        }
        let outer = tracks(&part, &rules, em);
        if outer.len() < 2 || (outer[0] - bbox[0]).abs().max((outer[outer.len() - 1] - bbox[2]).abs()) > slack {
            continue;
        }
        let rows = rows.get_or_insert_with(|| {
            let upright = source.lines().into_iter().filter(|l| l.is_upright());
            group(&fragments(upright, source.size), em)
        });
        let mut bands: Vec<Vec<f64>> = Vec::new();
        for pair in part.windows(2) {
            let (top, bottom) = (center(&pair[0]), center(&pair[1]));
            let middle = (top + bottom) / 2.0;
            if !(region[1] < middle && middle < region[3]) {
                continue;
            }
            let tracks = tracks(pair, &rules, em);
            let inside: Vec<&VisualRow> = rows.iter().filter(|r| top < r.center && r.center < bottom).collect();
            let is_covered = |w: &&[f64]| {
                let x = (w[0] + w[1]) / 2.0;
                region[0] < x && x < region[2]
            };
            if tracks.windows(2).filter(is_covered).count() >= 2 && occupied(&inside, &tracks) >= 2 {
                bands.push(tracks);
            }
        }
        let is_same = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() <= slack);
        if (0..bands.len()).any(|i| bands[i + 1..].iter().any(|b| is_same(&bands[i], b))) {
            output.push(bbox);
        }
    }
    output
}

/// The columns of a table whose first and last rules lie on its edges.
pub fn frame_tracks(source: &Source, bbox: &BBox, em: f64, slack: f64) -> Option<Vec<f64>> {
    let rules = local_rules(&source.rules, source.size, 0);
    let is_wide = |r: &&LocalRule| {
        r.is_horizontal
            && (r.bbox[0] - bbox[0]).abs() <= slack
            && (r.bbox[2] - bbox[2]).abs() <= slack
            && (bbox[1] - slack..=bbox[3] + slack).contains(&center(r))
    };
    let mut across: Vec<LocalRule> = rules.iter().filter(is_wide).cloned().collect();
    across.sort_by(|a, b| geom::order(center(a), center(b)));
    let [first, .., last] = &across[..] else { return None };
    if (center(first) - bbox[1]).abs().max((center(last) - bbox[3]).abs()) > slack {
        return None;
    }
    Some(tracks(&across, &rules, em)).filter(|tracks| !tracks.is_empty())
}

/// The horizontal rules that belong to grids, as drawn on the page.
pub fn grid_rules(source: &Source) -> Vec<BBox> {
    let upright = source.lines().into_iter().filter(|l| l.is_upright());
    let fragments = fragments(upright, source.size);
    if fragments.is_empty() {
        return Vec::new();
    }
    let rules = local_rules(&source.rules, source.size, 0);
    grids(&rules, rows::usual_height(&fragments)).iter().flatten().map(|r| r.original).collect()
}

/// Captions with a number and a title of their own.
fn numbered_captions(sheet: &Sheet) -> Vec<(BBox, String)> {
    let start = re!(
        r"(?i)^(?:table|tab\.?|表格?)\s*[.:：–—-]?\s*(?P<number>\d+(?:[.．‑–－-]\d+)*|[ivxlcdm]+|[一二三四五六七八九十百]+)(?P<suffix>.*)$"
    );
    let joined = re!(r"^表格?\s*\d+(?:[.．‑–－-]\d+)*[\u3400-\u9fff]");
    let mut selected = sheet.captions.to_vec();
    for line in sheet.lines {
        let is_known = sheet.captions.iter().any(|(c, _)| std::ptr::eq(*c, *line));
        if !is_known && joined.is_match(pyext::strip(&line.text)) {
            selected.push((line, geom::upright(&line.bbox, sheet.size, sheet.angle)));
        }
    }
    let mut numbered = Vec::new();
    for (line, bbox) in selected {
        let Some(found) = start.captures(pyext::strip(&line.text)) else { continue };
        let part = |name| found.name(name).map_or("", |m| m.as_str());
        let suffix = part("suffix").trim_matches([' ', '.', ':', '：', '—', '–', '-']);
        if suffix.chars().next().is_some_and(|c| !pyext::is_lower(c)) {
            let number = pyext::casefold(part("number"));
            numbered.push((bbox, re!(r"[．‑–－-]").sub(".", &number).into_owned()));
        }
    }
    numbered
}

/// Cuts groups of rules where captions show that one table ends.
fn separate(
    groups: Vec<Vec<LocalRule>>,
    numbered: &[(BBox, String)],
    rules: &[LocalRule],
    em: f64,
    edges: &mut Vec<CaptionEdge>,
) -> Vec<Vec<LocalRule>> {
    if numbered.iter().all(|(_, number)| *number == numbered[0].1) {
        return groups;
    }
    let mut output = Vec::new();
    for group in groups {
        if group.len() < 6 {
            output.push(group);
            continue;
        }
        let (first, last) = (group[0].bbox, group[group.len() - 1].bbox);
        let mut anchored: [Vec<(usize, &str, BBox)>; 2] = Default::default();
        for (bbox, number) in numbered {
            if bbox[0] < first[0] - em || bbox[2] > first[2] + em {
                continue;
            }
            let gap = group.iter().filter(|r| center(r) <= geom::center_y(bbox)).count();
            if 0 < gap && gap < group.len() {
                let (top, bottom) = (group[gap - 1].bbox[3], group[gap].bbox[1]);
                let crosses = |r: &LocalRule| {
                    !r.is_horizontal
                        && (first[0] - em..=last[2] + em).contains(&geom::center_x(&r.bbox))
                        && r.bbox[1] <= top + 0.2 * em
                        && r.bbox[3] >= bottom - 0.2 * em
                };
                if bbox[1] < top || bbox[3] > bottom || rules.iter().any(crosses) {
                    continue;
                }
            }
            let near = 0.0..=2.0 * em;
            if gap < group.len() && near.contains(&(group[gap].bbox[1] - bbox[3])) {
                anchored[0].push((gap, number, *bbox));
            }
            if gap > 0 && near.contains(&(bbox[1] - group[gap - 1].bbox[3])) {
                anchored[1].push((gap, number, *bbox));
            }
        }
        let mut cuts = BTreeSet::from([0, group.len()]);
        for (mut anchors, is_above) in anchored.into_iter().zip([true, false]) {
            anchors.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            let is_outside = match (anchors.first(), anchors.last()) {
                (Some(first), Some(last)) => {
                    if is_above {
                        first.0 == 0
                    } else {
                        last.0 == group.len()
                    }
                }
                _ => false,
            };
            for pair in anchors.windows(2) {
                let [(i, one, left), (j, other, right)] = pair else { unreachable!() };
                if one == other || j - i < 3 || !(if is_above { group.len() - j >= 3 } else { *i >= 3 }) {
                    continue;
                }
                for (at, label) in [(*i, left), (*j, right)] {
                    cuts.insert(at);
                    let rule = group[if is_above { at } else { at - 1 }].bbox;
                    edges.push((*label, rule, is_above, em, is_outside));
                }
            }
        }
        let cuts: Vec<usize> = cuts.into_iter().collect();
        output.extend(cuts.windows(2).map(|w| group[w[0]..w[1]].to_vec()));
    }
    output
}

/// Rows between the ends of rules.
struct Corridor {
    rows: Vec<CorridorRow>,
    notes: Option<Vec<NoteRow>>,
}

struct CorridorRow {
    row: VisualRow,
    /// The box of the whole row, and the center of its part in the corridor.
    whole: BBox,
    center: f64,
}

fn corridor_rows(rows: &[VisualRow], rule: &BBox, excluded: &[BBox]) -> Vec<CorridorRow> {
    let clip = |row: &VisualRow| {
        let clipped = row.clip(rule, 0.0)?;
        Some(CorridorRow { row: clipped.outside(excluded)?, whole: row.bbox, center: clipped.center })
    };
    rows.iter().filter_map(clip).collect()
}

/// The rows between two rules, without those in other tables.
pub fn rows_between(rows: &[VisualRow], rule: &BBox, excluded: &[BBox]) -> Vec<VisualRow> {
    let rows = corridor_rows(rows, rule, excluded).into_iter();
    rows.filter(|r| (rule[1]..=rule[3]).contains(&r.center)).map(|r| r.row).collect()
}

/// The rows of each band between neighbouring rules; a row on a rule belongs
/// to both sides.
fn bands<'a>(rows: &[&'a VisualRow], rules: &[LocalRule]) -> Vec<Vec<&'a VisualRow>> {
    let inside = |w: &[LocalRule]| {
        let range = center(&w[0])..=center(&w[1]);
        rows.iter().filter(|r| range.contains(&r.center)).copied().collect()
    };
    rules.windows(2).map(inside).collect()
}

/// Whether each band has a row with several cells; the first may be a low
/// head with one.
fn are_dense(bands: &[Vec<&VisualRow>], rules: &[LocalRule], em: f64) -> bool {
    let is_dense = |(i, band): (usize, &Vec<&VisualRow>)| {
        let is_low = center(&rules[i + 1]) - center(&rules[i]) <= 2.5 * em;
        band.iter().any(|r| r.is_dense()) || i == 0 && !band.is_empty() && is_low
    };
    rules.len() >= 2 && bands.iter().enumerate().all(is_dense)
}

/// Whether high bands have as many columns as the others.
fn are_compatible(bands: &[Vec<&VisualRow>], rules: &[LocalRule], em: f64) -> bool {
    let heights: Vec<f64> = rules.windows(2).map(|w| center(&w[1]) - center(&w[0])).collect();
    if !heights.is_empty() && heights.iter().all(|h| *h <= 6.0 * em) {
        return true;
    }
    let profile = |band: &Vec<&VisualRow>| {
        if is_description(band, em) {
            return (2, band.len(), 1.0);
        }
        let dense: Vec<&VisualRow> = band.iter().filter(|r| r.is_dense()).copied().collect();
        let (columns, coverage) = stable_columns(&dense, em);
        (columns, dense.len(), coverage)
    };
    let profiles: Vec<(usize, usize, f64)> = bands.iter().map(profile).collect();
    let most = profiles.iter().map(|p| p.0).max().unwrap_or(0);
    let fits = |(i, ((columns, count, coverage), height)): (usize, (&(usize, usize, f64), &f64))| {
        if i == 0 && *height <= 2.5 * em || *height <= 6.0 * em {
            return true;
        }
        let least = 2.max((height / (8.0 * em).max(0.1)) as usize);
        *count >= least && *coverage >= 0.5 && *columns >= 2.max(most / 2)
    };
    profiles.iter().zip(&heights).enumerate().all(fits)
}

/// A term with its description, which runs over several rows.
fn is_description(rows: &[&VisualRow], em: f64) -> bool {
    if rows.len() < 3 || rows[0].fragments.len() != 2 {
        return false;
    }
    let mut cells = [rows[0].fragments[0].local, rows[0].fragments[1].local];
    if cells[1][0] < cells[0][0] {
        cells.swap(0, 1);
    }
    let [left, right] = cells;
    if geom::width(&left) > 0.45 * (right[2] - left[0]) || right[0] - left[2] < 0.5 * em {
        return false;
    }
    rows.windows(2).all(|w| {
        let b = &w[1].fragments[0].local;
        w[1].center - w[0].center <= 2.0 * em
            && w[1].fragments.len() == 1
            && (b[0] - right[0]).abs() <= 0.75 * em
            && b[2] <= right[2] + em
    })
}

/// Rows without large gaps between them.
fn segments<'a>(rows: &[&'a VisualRow], em: f64) -> Vec<Vec<&'a VisualRow>> {
    let mut rows = rows.to_vec();
    rows.sort_by(|a, b| geom::order(a.center, b.center));
    let mut output: Vec<Vec<&VisualRow>> = Vec::new();
    for row in rows {
        let goes_on = |part: &&mut Vec<&VisualRow>| (row.bbox[1] - part[part.len() - 1].bbox[3]).max(0.0) <= 3.0 * em;
        match output.last_mut().filter(goes_on) {
            Some(part) => part.push(row),
            None => output.push(vec![row]),
        }
    }
    output
}

/// The columns of a table of two rows with rules around all cells, else 0.
fn compact_columns(
    rows: &[&VisualRow],
    dense: &[&VisualRow],
    rules: &[LocalRule],
    all: &[LocalRule],
    rule: &BBox,
    em: f64,
) -> usize {
    let height = geom::height(rule).max(0.1);
    if rows.len() != 2 || dense.len() != 2 || rules.len() < 3 || height > 6.0 * em {
        return 0;
    }
    let tracks = full_height_tracks(all, rule, em);
    if tracks.len() < 3 {
        return 0;
    }
    let nearest = |edge: f64| {
        tracks.iter().copied().reduce(|a, b| if (b - edge).abs() < (a - edge).abs() { b } else { a }).unwrap_or(edge)
    };
    let (left, right) = (nearest(rule[0]), nearest(rule[2]));
    let slack = (0.25 * em).max(1.5);
    if (left - rule[0]).abs() > slack || (right - rule[2]).abs() > slack || right <= left {
        return 0;
    }
    let tracks: Vec<f64> = tracks.into_iter().filter(|t| (left..=right).contains(t)).collect();
    if tracks.len() < 3 {
        return 0;
    }
    let mut occupied: Vec<BTreeSet<usize>> = Vec::new();
    for row in dense {
        let mut columns = BTreeSet::new();
        for fragment in &row.fragments {
            let x = geom::center_x(&fragment.local);
            let mut found = tracks.windows(2).enumerate().filter(|(_, w)| (w[0]..=w[1]).contains(&x)).map(|(i, _)| i);
            let (Some(column), None) = (found.next(), found.next()) else { return 0 };
            if !columns.insert(column) {
                return 0;
            }
        }
        if columns.len() < 2 {
            return 0;
        }
        occupied.push(columns);
    }
    if occupied[0].intersection(&occupied[1]).count() < 2 { 0 } else { tracks.len() - 1 }
}

fn count_vertical(rules: &[LocalRule], rule: &BBox, em: f64) -> usize {
    let least = (4.0 * em).max(0.5 * geom::height(rule));
    let is_aligned = |r: &&LocalRule| {
        !r.is_horizontal
            && (rule[0] - em..=rule[2] + em).contains(&geom::center_x(&r.bbox))
            && geom::height(&r.bbox) >= least
            && geom::overlap_y(&r.bbox, rule) >= 0.8
    };
    rules.iter().filter(is_aligned).count()
}

/// Where vertical rules run along the whole height of a region.
pub fn full_height_tracks(rules: &[LocalRule], rule: &BBox, em: f64) -> Vec<f64> {
    let height = geom::height(rule).max(0.1);
    let spans = |r: &&LocalRule| {
        let common = (r.bbox[3].min(rule[3]) - r.bbox[1].max(rule[1])).max(0.0);
        !r.is_horizontal
            && common / height >= 0.8
            && geom::height(&r.bbox) >= 0.8 * height
            && (rule[0] - em..=rule[2] + em).contains(&geom::center_x(&r.bbox))
    };
    cluster(rules.iter().filter(spans).map(|r| geom::center_x(&r.bbox)).collect(), (0.1 * em).max(1.0))
}

/// Whether the rows are the two columns of a page.
fn is_prose(rows: usize, dense: &[&VisualRow], columns: usize, fills: usize, vertical: usize, rule: &BBox) -> bool {
    if columns != 2 || fills >= 2 || vertical > 0 || (dense.len() as f64 / rows as f64) < 0.55 {
        return false;
    }
    let width = geom::width(rule).max(0.1);
    let share = |row: &&VisualRow| pyext::pysum(row.fragments.iter().map(|f| geom::width(&f.local))) / width;
    geom::median(dense.iter().map(share)) >= 0.75
}

/// Whether the rows fill the space between the rules.
fn fill(rows: &[&VisualRow], rule: &BBox, em: f64) -> bool {
    let limit = 2.5 * em;
    let reaches =
        (rows[0].bbox[1] - rule[1]).max(0.0) <= limit && (rule[3] - rows[rows.len() - 1].bbox[3]).max(0.0) <= limit;
    let bounds = hull(rows.iter().map(|r| &r.bbox));
    let (own, whole) = (geom::width(&bounds).max(0.1), geom::width(rule).max(0.1));
    let common = (bounds[2].min(rule[2]) - bounds[0].max(rule[0])).max(0.0);
    reaches && common / own.min(whole) >= 0.9 && own >= (8.0 * em).max(0.25 * whole)
}

/// Where a table between rules comes from.
#[derive(Debug)]
pub struct Span {
    pub top: BBox,
    pub bottom: BBox,
    pub rows: Vec<VisualRow>,
    /// The source and box of its caption.
    pub caption: Option<(i64, BBox)>,
    pub em: f64,
}

/// Tables between pairs of horizontal rules.
pub fn between_rules(sheet: &Sheet, paths: &[PathInfo], edges: &mut Vec<CaptionEdge>) -> Vec<(Table, Span)> {
    let (em, angle) = (sheet.em, sheet.angle);
    let is_fill = |p: &&PathInfo| p.form_depth == 0 && p.filled;
    let fills: Vec<BBox> = paths.iter().filter(is_fill).map(|p| geom::upright(&p.bbox, sheet.size, angle)).collect();
    let mut groups = long_rules(sheet.rules, em, None, None);
    if groups.iter().any(|g| g.len() >= 6) {
        let numbered = numbered_captions(sheet);
        if !numbered.is_empty() {
            groups = separate(groups, &numbered, sheet.rules, em, edges);
        }
    }
    let page_height = geom::upright_size(sheet.size, angle)[1];
    let mut corridors: HashMap<[u64; 2], Corridor> = HashMap::new();
    let mut output = Vec::new();
    for rules in &groups {
        for (first, last) in (0..rules.len()).flat_map(|i| (i + 1..rules.len()).map(move |j| (i, j))) {
            let rule = geom::union(&rules[first].bbox, &rules[last].bbox);
            let corridor = corridors
                .entry([rule[0].to_bits(), rule[2].to_bits()])
                .or_insert_with(|| Corridor { rows: corridor_rows(sheet.rows, &rule, sheet.excluded), notes: None });
            let is_core = |r: &&CorridorRow| {
                r.whole[1] <= rule[3] && r.whole[3] >= rule[1] && (rule[1]..=rule[3]).contains(&r.center)
            };
            let core: Vec<&VisualRow> = corridor.rows.iter().filter(is_core).map(|r| &r.row).collect();
            let interval = &rules[first..=last];
            let caption = annotations::caption_of(sheet.captions, &rule, em);
            let is_compact = caption.is_some() && interval.len() >= 3 && geom::height(&rule) <= 0.15 * page_height;
            let bands = bands(&core, interval);
            if !is_compact && !(are_dense(&bands, interval, em) && are_compatible(&bands, interval, em)) {
                continue;
            }
            let fill_count = table_candidates::repeated_fill_bands(&fills, rule, em);
            let vertical = count_vertical(sheet.rules, &rule, em);
            let mut best: Option<(Vec<&VisualRow>, (usize, usize, usize, f64))> = None;
            for part in segments(&core, em) {
                let dense: Vec<&VisualRow> = part.iter().filter(|r| r.is_dense()).copied().collect();
                let compact = compact_columns(&part, &dense, interval, sheet.rules, &rule, em);
                let (mut columns, coverage) = stable_columns(&dense, em);
                if compact > 0 {
                    columns = compact;
                }
                let has_support = is_compact && dense.len() >= 2 && columns >= 3 && coverage >= 0.5;
                if dense.len() < 3 && compact == 0 && !has_support
                    || (dense.len() as f64 / part.len() as f64) < 0.2
                    || columns < 2
                    || coverage < 0.5
                    || is_prose(part.len(), &dense, columns, fill_count, vertical, &rule)
                    || !fill(&part, &rule, em)
                {
                    continue;
                }
                let rank = (part.len(), dense.len(), columns, coverage);
                if best.as_ref().is_none_or(|(_, other)| rank > *other) {
                    best = Some((part, rank));
                }
            }
            let Some((rows, (_, dense, columns, _))) = best else { continue };
            let rows: Vec<VisualRow> = rows.into_iter().cloned().collect();
            let notes = corridor
                .notes
                .get_or_insert_with(|| annotations::note_rows(sheet.rows, sheet.lines, &rule, em, sheet.size, angle));
            let notes = if notes.iter().any(NoteRow::is_possible) { notes.as_slice() } else { &[] };
            let mut table = table_of(sheet, &[rules[first].bbox, rules[last].bbox], &rows, caption, notes);
            table.score = (2 + dense + columns + fill_count.min(8)) as f64;
            let span = Span {
                top: rules[first].bbox,
                bottom: rules[last].bbox,
                rows,
                caption: caption.map(|line| (line.source, line.bbox)),
                em,
            };
            output.push((table, span));
        }
    }
    let connected = if output.is_empty() { Vec::new() } else { grids(sheet.rules, em) };
    let is_free = |b: &BBox| !sheet.excluded.iter().any(|e| geom::share_of_smaller(b, e) >= 0.5);
    let connected: Vec<BBox> =
        connected.iter().map(|part| hull(part.iter().map(|r| &r.bbox))).filter(is_free).collect();
    expand_to_grids(output, &connected, sheet)
}

/// Widens tables to the grids of rules they stand in.
fn expand_to_grids(tables: Vec<(Table, Span)>, grids: &[BBox], sheet: &Sheet) -> Vec<(Table, Span)> {
    if grids.is_empty() {
        return tables;
    }
    let row = |r: &VisualRow| (r.center, r.fragments.iter().map(|f| (f.line, f.local)).collect());
    let rows = sheet.rows.iter().map(row).collect();
    let Some(mut context) = table_merge::GridContext::new(grids.to_vec(), rows, sheet.size, sheet.angle, sheet.em)
    else {
        return tables;
    };
    let expand = |(table, span): (Table, Span)| {
        let mut candidate = table.to_core(0.0);
        context.expand(&mut candidate);
        let lines = candidate.members.values().collect();
        let table = Table { bbox: candidate.bbox, local: candidate.local, core: candidate.core, lines, ..table };
        (table, span)
    };
    tables.into_iter().map(expand).collect()
}

/// A table with these rows between these rules, with its caption and notes.
fn table_of(sheet: &Sheet, rules: &[BBox], rows: &[VisualRow], caption: Option<&Line>, notes: &[NoteRow]) -> Table {
    let (em, size, angle) = (sheet.em, sheet.size, sheet.angle);
    let rule = hull(rules);
    let core = hull(rows.iter().map(|r| &r.bbox).chain([&rule]));
    let mut lines: BTreeSet<i64> = rows.iter().flat_map(|r| &r.fragments).map(|f| f.line).collect();
    let caption_rows = annotations::caption_rows(sheet.rows, caption, &rule, em);
    let table = Core { all: sheet.lines, rule: &rule, em, size, angle, lines: &lines };
    let footnote_rows = annotations::footnote_rows(&table, notes);
    let annotations: Vec<_> = [
        annotations::build(Kind::Caption, &caption_rows, &lines, Some(&core)),
        annotations::build(Kind::Footnote, &footnote_rows, &lines, None),
    ]
    .into_iter()
    .flatten()
    .collect();
    let local = hull(caption_rows.iter().chain(&footnote_rows).map(|r| &r.bbox).chain([&core]));
    for (line, _) in annotations.iter().flat_map(|a| &a.lines) {
        lines.remove(line);
    }
    let mut table = Table::new(geom::turned(&local, size, angle), local, angle, 0.0);
    table.core = Some(geom::turned(&core, size, angle));
    table.lines = lines;
    table.annotations = annotations;
    table
}

/// What a page says about the table that a grid at its top continues.
pub struct Before<'a> {
    pub grid: Option<&'a ContinuationGrid>,
    pub page: usize,
    /// What stands on the page besides text.
    pub obstacles: &'a [BBox],
}

impl Before<'_> {
    /// Whether a grid without anything above it has the same columns.
    fn matches(&self, sheet: &Sheet, bbox: &BBox, tracks: &[f64]) -> bool {
        let Some(grid) = self.grid else { return false };
        let width = geom::upright_size(sheet.size, sheet.angle)[0];
        let slack = (0.25 * sheet.em).max(2.0);
        let tolerance = grid.tolerance.max(slack / width);
        let is_above = |b: &BBox| b[3] < bbox[1] - slack;
        self.page == grid.page + 1
            && sheet.angle == grid.angle
            && tracks.len() == grid.positions.len()
            && tracks.iter().zip(&grid.positions).all(|(t, p)| (t / width - p).abs() <= tolerance)
            && !sheet.rows.iter().any(|r| is_above(&r.bbox))
            && !self.obstacles.iter().any(is_above)
    }
}

/// Tables with rules around the cells.
pub fn closed_grids(sheet: &Sheet, before: &Before, paths: &[PathInfo]) -> Vec<Table> {
    let em = sheet.em;
    let shortest = (10.0 * em).max(40.0);
    let mut parts = grids(sheet.rules, em);
    if sheet.angle == 0 && sheet.rules.iter().filter(|r| !r.is_horizontal).count() >= 3 {
        let is_short = |r: &&LocalRule| {
            let width = geom::width(&r.bbox);
            r.is_horizontal && 3.0 * em <= width && width < shortest
        };
        let short: Vec<LocalRule> = sheet.rules.iter().filter(is_short).copied().collect();
        if short.len() >= 4 {
            let groups = long_rules(&short, em, Some(0.0), Some((0.25 * em).max(1.0)));
            parts.extend(split_connected(groups, sheet.rules, em, 4));
        }
    }
    let mut output = Vec::new();
    for part in parts {
        let bbox = hull(part.iter().map(|r| &r.bbox));
        if sheet.excluded.iter().any(|e| geom::share_of_smaller(&bbox, e) >= 0.5) {
            continue;
        }
        let rows = rows_between(sheet.rows, &bbox, sheet.excluded);
        let tracks = tracks(&part, sheet.rules, em);
        let slack = (0.25 * em).max(2.0);
        if rows.is_empty()
            || tracks.len() < 2
            || (tracks[0] - bbox[0]).abs() > slack
            || (tracks[tracks.len() - 1] - bbox[2]).abs() > slack
        {
            continue;
        }
        if geom::width(&bbox) < shortest
            && (tracks.len() < 3 || rows.len() < 3 || !has_narrow_values(&rows, &tracks, &part, paths))
        {
            continue;
        }
        let is_table = || {
            let rows: Vec<&VisualRow> = rows.iter().collect();
            tracks.len() >= 3 && (occupied(&rows, &tracks) >= 2 || before.matches(sheet, &bbox, &tracks))
        };
        if part.len() == 2 && !is_table() {
            continue;
        }
        let caption = annotations::caption_of(sheet.captions, &bbox, em);
        let notes = annotations::note_rows(sheet.rows, sheet.lines, &bbox, em, sheet.size, sheet.angle);
        let mut table = table_of(sheet, &[part[0].bbox, part[part.len() - 1].bbox], &rows, caption, &notes);
        table.score = (100 + part.len() + tracks.len()) as f64;
        output.push(table);
    }
    output
}

/// The place of a value between sorted ones, `bisect_right - 1`.
fn slot(edges: &[f64], value: f64) -> Option<usize> {
    let at = edges.iter().filter(|e| **e <= value).count();
    (1..edges.len()).contains(&at).then(|| at - 1)
}

fn has_word(text: &str) -> bool {
    text.chars().filter(|c| pyext::is_alpha(*c)).count() >= 2
        || text.chars().any(|c| pyext::is_alpha(c) && pyext::is_wide(c))
}

/// Whether a narrow grid is a table and no picture or colour chart.
fn has_narrow_values(rows: &[VisualRow], columns: &[f64], part: &[LocalRule], paths: &[PathInfo]) -> bool {
    let edges: Vec<f64> = part.iter().map(center).collect();
    let mut cells: BTreeMap<(usize, usize), String> = BTreeMap::new();
    for row in rows {
        let Some(band) = slot(&edges, row.center) else { continue };
        for fragment in &row.fragments {
            if let Some(column) = slot(columns, geom::center_x(&fragment.local)) {
                cells.entry((band, column)).or_default().push_str(pyext::strip(&fragment.text));
            }
        }
    }
    let mut heads: BTreeMap<usize, usize> = BTreeMap::new();
    let mut values: BTreeMap<usize, usize> = BTreeMap::new();
    for ((band, _), text) in &cells {
        if *band < 2 && has_word(text) {
            *heads.entry(*band).or_default() += 1;
        }
        if *band > 0 && (has_word(text) || text.chars().any(pyext::is_digit)) {
            *values.entry(*band).or_default() += 1;
        }
    }
    let rich = values.values().filter(|n| **n >= 2).count();
    if rich < 2 && !(heads.values().any(|n| *n >= 2) && values.len() >= 3) {
        return false;
    }
    let (count, width) = (edges.len() - 1, columns.len() - 1);
    let text = |row, column| cells.get(&(row, column)).map_or("", String::as_str);
    let mut colours: BTreeMap<(usize, usize), [u32; 3]> = BTreeMap::new();
    let mut shapes = BTreeSet::new();
    let mut has_empty_paint = false;
    for path in paths {
        let [x0, y0, x1, y1] = path.bbox;
        let Some(row) = slot(&edges, (y0 + y1) / 2.0).filter(|r| *r >= 1) else { continue };
        let Some(column) = slot(columns, (x0 + x1) / 2.0) else { continue };
        let (left, right, top, bottom) = (columns[column], columns[column + 1], edges[row], edges[row + 1]);
        let slack = 0.12 * (right - left).min(bottom - top);
        if x1 - x0 <= slack
            || y1 - y0 <= slack
            || x0 < left - slack
            || x1 > right + slack
            || y0 < top - slack
            || y1 > bottom + slack
        {
            continue;
        }
        let is_empty = text(row, column).chars().filter(|c| pyext::is_alnum(*c)).count() < 2;
        match path.fill.filter(|_| path.filled && !path.rectangles.is_empty()) {
            Some([255, 255, 255, _]) => {}
            Some([r, g, b, _]) => {
                colours.insert((row, column), [r, g, b]);
                has_empty_paint |= is_empty;
            }
            None if is_empty => {
                shapes.insert((row, column));
            }
            None => {}
        }
    }
    if shapes.len() >= 2 {
        return false;
    }
    if !has_empty_paint || colours.len() < 2 {
        return true;
    }
    let mut patterns: BTreeSet<Vec<Option<[u32; 3]>>> = BTreeSet::new();
    for row in 2..count {
        let pattern: Vec<_> = (0..width).map(|column| colours.get(&(row, column)).copied()).collect();
        let is_plain = pattern.iter().all(|c| *c == pattern[0]);
        if pattern[0].is_some() && is_plain && (0..width).any(|column| has_word(text(row, column))) {
            continue;
        }
        patterns.insert(pattern);
    }
    patterns.len() <= 1 || patterns.iter().all(|p| p.iter().all(|c| *c == p[0]))
}

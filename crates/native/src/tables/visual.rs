//! Tables that a reader sees at once, as evidence for other steps: the port of
//! `layout_visual_role_risk.py`.

use pdfdoc::paths::PathInfo;
use pyext::re;

use super::rows::{self, VisualRow, stable_columns};
use super::rules::{long_rules, occupied, tracks};
use crate::geom::{self, BBox, Size};
use crate::model::{Line, LocalRule, Rule, local_rules};

/// What shows that there is a table.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Support {
    Grid,
    ThreeRules,
    Shading,
}

#[derive(Clone, Debug, PartialEq)]
pub struct VisualTable {
    pub bbox: BBox,
    pub rows: usize,
    pub columns: usize,
    pub support: Support,
}

fn is_number(text: &str) -> bool {
    re!(r"^[\s$€£¥+\-−(]*\d[\d.,’'\s]*[%％]?[\s)$€£¥]*\Z").is_match(text)
}

fn has_letter(text: &str) -> bool {
    text.chars().any(pyext::is_alpha)
}

fn center(rule: &LocalRule) -> f64 {
    geom::center_y(&rule.bbox)
}

pub fn find(lines: &[&Line], rules: &[Rule], paths: &[PathInfo], size: Size) -> Vec<VisualTable> {
    if rules.iter().filter(|r| r.is_horizontal).count() < 3 || lines.len() < 9 {
        return Vec::new();
    }
    let upright = lines.iter().copied().filter(|l| l.is_upright() && !pyext::strip(&l.text).is_empty());
    let fragments = rows::fragments(upright, size);
    let heights: Vec<f64> = fragments.iter().map(|f| geom::height(&f.local)).filter(|h| *h > 0.0).collect();
    if heights.len() < 9 {
        return Vec::new();
    }
    let em = geom::median(heights);
    let rules = local_rules(rules, size, 0);
    let groups = long_rules(&rules, em, None, None);
    let is_shaded = |p: &&PathInfo| {
        p.filled && p.fill.is_some_and(|c| c[..3].iter().any(|v| *v > 0) && c[..3].iter().any(|v| *v < 245))
    };
    let is_cell = |b: &&BBox| (0.55 * em..=2.2 * em).contains(&geom::height(b)) && geom::width(b) >= 2.0 * em;
    let shaded: Vec<BBox> =
        paths.iter().filter(is_shaded).flat_map(|p| &p.rectangles).filter(is_cell).copied().collect();
    if shaded.is_empty() && !groups.iter().any(|g| g.len() >= 3) {
        return Vec::new();
    }
    let rows = rows::group(&fragments, em);
    let mut found = ruled(&groups, &rules, &rows, em);
    found.extend(shaded_numbers(&shaded, &rows, em));
    found
}

fn ruled(groups: &[Vec<LocalRule>], rules: &[LocalRule], rows: &[VisualRow], em: f64) -> Vec<VisualTable> {
    let mut found = Vec::new();
    for group in groups.iter().filter(|g| g.len() >= 3) {
        let Some(extent) = geom::hull(group.iter().map(|r| &r.bbox)) else { continue };
        let tracks = tracks(group, rules, em);
        if group.len() >= 4
            && tracks.len() >= 4
            && (tracks[0] - extent[0]).abs().max((tracks[tracks.len() - 1] - extent[2]).abs()) <= 0.4 * em
        {
            let is_full = |pair: &&[LocalRule]| {
                let (top, bottom) = (center(&pair[0]), center(&pair[1]));
                let inside: Vec<&VisualRow> = rows.iter().filter(|r| top < r.center && r.center < bottom).collect();
                occupied(&inside, &tracks) >= 3
            };
            let full = group.windows(2).filter(is_full).count();
            if full >= 3 {
                let columns = tracks.len() - 1;
                found.push(VisualTable { bbox: extent, rows: full, columns, support: Support::Grid });
                continue;
            }
        }
        for three in group.windows(3) {
            let Some(region) = geom::hull(three.iter().map(|r| &r.bbox)) else { continue };
            if geom::height(&region) > 9.0 * em {
                continue;
            }
            let middle = center(&three[1]);
            let is_dense = |r: &&VisualRow| {
                r.fragments.len() >= 3 && r.fragments.iter().all(|f| geom::share_in(&f.local, &region) >= 0.85)
            };
            let dense: Vec<&VisualRow> = rows.iter().filter(is_dense).collect();
            let is_apart = dense.iter().any(|r| r.center < middle) && dense.iter().any(|r| r.center > middle);
            if dense.len() < 3 || !is_apart {
                continue;
            }
            let is_numeric = |r: &&&VisualRow| {
                has_letter(&r.fragments[0].text)
                    && r.fragments[r.fragments.len() - 2..].iter().all(|f| is_number(&f.text))
            };
            let numeric = dense.iter().filter(is_numeric).count();
            let (columns, _) = stable_columns(&dense, em);
            if numeric >= 2 && columns >= 3 {
                found.push(VisualTable { bbox: region, rows: dense.len(), columns, support: Support::ThreeRules });
            }
        }
    }
    found
}

/// Rows of a label and two numbers, some on coloured bands.
fn shaded_numbers(fills: &[BBox], rows: &[VisualRow], em: f64) -> Vec<VisualTable> {
    type Shaded = ([BBox; 3], bool);
    let evidence = |band: &[Shaded]| {
        let bbox = geom::hull(band.iter().flat_map(|(boxes, _)| boxes))?;
        let is_table = band.len() >= 4 && band.iter().filter(|(_, is_shaded)| *is_shaded).count() >= 2;
        is_table.then_some(VisualTable { bbox, rows: band.len(), columns: 3, support: Support::Shading })
    };
    let mut found = Vec::new();
    if fills.len() < 4 {
        return found;
    }
    let mut band: Vec<Shaded> = Vec::new();
    for row in rows.iter().filter(|r| r.fragments.len() >= 3) {
        let label = &row.fragments[0];
        let numbers: Vec<BBox> = row.fragments[1..].iter().filter(|f| is_number(&f.text)).map(|f| f.local).collect();
        let [.., left, right] = numbers[..] else { continue };
        if !has_letter(&label.text)
            || geom::center_x(&right) - geom::center_x(&left) < 4.0 * em
            || left[0] - label.local[2] < 0.5 * em
        {
            continue;
        }
        let is_on_fill = |b: &BBox| fills.iter().any(|f| geom::contains(f, geom::center_x(b), row.center));
        let boxes = [label.local, left, right];
        let differs = |first: &[BBox; 3]| {
            (boxes[0][0] - first[0][0]).abs() > 2.0 * em
                || (1..3).any(|i| (geom::center_x(&boxes[i]) - geom::center_x(&first[i])).abs() > 1.8 * em)
        };
        if let (Some((first, _)), Some((last, _))) = (band.first(), band.last())
            && (boxes[0][1] - last[0][3] > 4.5 * em || differs(first))
        {
            found.extend(evidence(&band));
            band.clear();
        }
        band.push((boxes, is_on_fill(&left) && is_on_fill(&right)));
    }
    found.extend(evidence(&band));
    found
}

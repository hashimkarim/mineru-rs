//! Headers, footers, formulas and numbers in the wrong place: the port of
//! `layout_risk.py`.

use blocks::block::{Block, Kind};
use pyext::re;

use super::{STRONG, bbox, is_blank, is_crop, is_upright, lines, text};
use crate::geom::{self, BBox};

fn upright(blocks: &[Block]) -> Vec<(BBox, &Block)> {
    blocks.iter().filter(|b| is_upright(b)).filter_map(|b| Some((bbox(b)?, b))).collect()
}

fn lines_of(block: &Block) -> impl Iterator<Item = BBox> {
    lines(block).iter().filter_map(|b| geom::coerce(*b))
}

/// Whether a header or footer lies on a table or formula, and whether one
/// interrupts the text of a column.
pub fn margins(blocks: &[Block]) -> (bool, bool) {
    let located = upright(blocks);
    let is_margin = |block: &Block| matches!(block.kind, Kind::Header | Kind::Footer);
    let margins: Vec<_> = located.iter().filter(|(_, b)| is_margin(b) && !is_blank(&text(b))).collect();
    let fixed: Vec<BBox> =
        located.iter().filter(|(_, b)| matches!(b.kind, Kind::Table | Kind::Equation)).map(|(b, _)| *b).collect();
    let prose: Vec<BBox> = located
        .iter()
        .filter(|(_, b)| matches!(b.kind, Kind::Text | Kind::List))
        .flat_map(|(_, b)| lines_of(b))
        .collect();
    let footers = located
        .iter()
        .filter(|(_, b)| matches!(b.kind, Kind::Footer | Kind::PageNumber) && !is_blank(&text(b)))
        .map(|(b, _)| b[1]);
    let footer_top = geom::largest(footers).unwrap_or(0.0);
    let (mut is_overlap, mut is_intrusion) = (false, false);
    for (b, _) in margins {
        is_overlap |= fixed.iter().any(|other| geom::share_in(b, other) >= 0.5);
        if b[1] < 0.06 {
            continue;
        }
        let nearby: Vec<&BBox> = prose.iter().filter(|line| geom::overlap_x(b, line) >= 0.55).collect();
        let is_near = |gap: f64, line: &BBox| {
            let height = geom::height(line);
            -0.25 * height <= gap && gap <= 1.5 * height
        };
        let above: Vec<&BBox> = nearby.iter().copied().filter(|line| is_near(b[1] - line[3], line)).collect();
        let mut below: Vec<&BBox> = nearby.iter().copied().filter(|line| is_near(line[1] - b[3], line)).collect();
        if b[3] > 0.92 {
            below.retain(|line| {
                let height = geom::height(line);
                line[3] < footer_top
                    || nearby.iter().any(|body| {
                        0.06 <= body[1]
                            && body[3] <= 0.88
                            && (body[0] - line[0]).abs() <= height
                            && (0.8..=1.25).contains(&(height / geom::height(body)))
                    })
            });
        }
        is_intrusion |= above.iter().any(|a| below.iter().any(|b| geom::overlap_x(a, b) >= 0.65));
    }
    (is_overlap, is_intrusion)
}

/// Formulas that lie on each other or inside text.
pub fn formulas(blocks: &[Block]) -> i32 {
    let located = upright(blocks);
    let mut equations: Vec<BBox> = located.iter().filter(|(_, b)| b.kind == Kind::Equation).map(|(b, _)| *b).collect();
    equations.sort_by(|a, b| geom::order(a[1], b[1]));
    if equations.len() < 2 {
        return 0;
    }
    let overlap = overlapping(&equations);
    if overlap == STRONG || equations.len() < 3 {
        return overlap;
    }
    overlap.max(embedded(&located, &equations))
}

fn overlapping(equations: &[BBox]) -> i32 {
    let (mut best, mut pairs, mut tiny_pairs) = (0, 0, 0);
    for (i, first) in equations.iter().enumerate() {
        for second in equations[i + 1..].iter().take_while(|b| b[1] < first[3]) {
            let (smaller, larger) =
                if geom::area(first) <= geom::area(second) { (first, second) } else { (second, first) };
            let overlap = geom::share_in(smaller, larger);
            if overlap < 0.25 {
                continue;
            }
            let points = if overlap >= 0.5 {
                let is_tiny = geom::area(smaller) < f64::min(0.0012, 0.08 * geom::area(larger));
                tiny_pairs += i32::from(is_tiny);
                if is_tiny { 22 } else { STRONG }
            } else {
                let width = first[2].min(second[2]) - first[0].max(second[0]);
                let height = first[3].min(second[3]) - first[1].max(second[1]);
                if (width < 0.01 || height < 0.004) && width * height < 0.0005 {
                    continue;
                }
                12.max(pyext::round0(45.0 * overlap) as i32)
            };
            pairs += 1;
            best = best.max(points);
            if best == STRONG {
                return best;
            }
        }
    }
    match pairs {
        0 | 1 => best,
        _ if tiny_pairs >= 2 => STRONG,
        _ => best + 2 * (pairs - 1).min(2),
    }
}

fn embedded(located: &[(BBox, &Block)], equations: &[BBox]) -> i32 {
    let highest = geom::largest(equations.iter().map(geom::height)).unwrap_or(0.0);
    let mut best = 0;
    for (body, block) in located.iter().filter(|(_, b)| b.kind == Kind::Text) {
        let lines: Vec<BBox> = lines_of(block).collect();
        if lines.len() < 3 {
            continue;
        }
        let start = equations.partition_point(|e| e[1] < body[1] - 0.3 * highest);
        let inside: Vec<&BBox> = equations[start..]
            .iter()
            .take_while(|e| e[1] < body[3])
            .filter(|e| geom::share_in(e, body) >= 0.7)
            .collect();
        if inside.len() < 3 {
            continue;
        }
        let count = |test: &dyn Fn(&BBox, &BBox) -> bool| {
            let competes = |e: &&&BBox| lines.iter().any(|line| geom::overlap_y(e, line) >= 0.6 && test(e, line));
            inside.iter().filter(competes).count()
        };
        if count(&|e, line| geom::overlap_x(e, line) >= 0.5) >= 2 {
            return STRONG;
        }
        if count(&|e, line| geom::gap_x(e, line) <= 0.055) >= 3 {
            best = 30;
        }
    }
    best
}

/// Whether numbers in rows and columns stand in the text one by one.
pub fn has_loose_grid(blocks: &[Block]) -> bool {
    let located = upright(blocks);
    let assets: Vec<BBox> =
        located.iter().filter(|(_, b)| is_crop(b.kind) || b.kind == Kind::Table).map(|(b, _)| *b).collect();
    let number = re!(r"^[+\-−]?\d[\d.,%‰+\-−/\s]*\Z");
    let is_cell = |(b, block): &&(BBox, &Block)| {
        block.kind == Kind::Text
            && (0.005..=0.055).contains(&geom::height(b))
            && geom::width(b) <= 0.12
            && lines(block).len() <= 1
            && number.is_match(pyext::strip(&text(block)))
            && !assets.iter().any(|asset| geom::share_in(b, asset) >= 0.5)
    };
    let mut cells: Vec<BBox> = located.iter().filter(is_cell).map(|(b, _)| *b).collect();
    if cells.len() < 16 {
        return false;
    }
    let height = geom::median(cells.iter().map(geom::height));
    let tolerance = f64::min(0.008, 0.4 * height);
    cells.sort_by(|a, b| geom::order(geom::center_y(a), geom::center_y(b)));
    let mut rows: Vec<Vec<BBox>> = Vec::new();
    for cell in cells {
        match rows.last_mut() {
            Some(row) if geom::center_y(&cell) - geom::center_y(&row[0]) <= tolerance => row.push(cell),
            _ => rows.push(vec![cell]),
        }
    }
    let mut tracks: Vec<(f64, Vec<f64>)> = Vec::new();
    for mut row in rows {
        let center = geom::center_y(&row[0]);
        row.sort_by(|a, b| geom::order(a[2], b[2]));
        let mut edges: Vec<f64> = Vec::new();
        for cell in &row {
            if edges.last().is_none_or(|last| cell[0] - last >= 0.004 && cell[2] - last > 0.024) {
                edges.push(cell[2]);
            }
        }
        if edges.len() >= 4 {
            tracks.push((center, edges));
        }
    }
    tracks.windows(4).any(|window| {
        if window.windows(2).any(|pair| pair[1].0 - pair[0].0 > 2.5 * height) {
            return false;
        }
        let mut columns = window[0].1.clone();
        for (_, edges) in &window[1..] {
            columns.retain(|anchor| edges.iter().any(|edge| (anchor - edge).abs() <= 0.012));
        }
        columns.len() >= 4 && columns[columns.len() - 1] - columns[0] >= 0.2
    })
}

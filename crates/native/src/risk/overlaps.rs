//! Blocks on top of each other and formulas cut side by side: the port of
//! `layout_overlap_risk.py`.

use std::collections::BTreeSet;

use blocks::block::{Block, Kind};
use pyext::re;

use super::{bbox, collision_kind, is_upright, lines, text};
use crate::geom::{self, BBox};

const MOST: i32 = 60;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Role {
    Text,
    Title,
    Image,
    Table,
    Equation,
}

fn role_of(kind: Kind) -> Option<Role> {
    Some(match kind {
        Kind::Text => Role::Text,
        Kind::ParagraphTitle | Kind::DocTitle => Role::Title,
        Kind::Image | Kind::Chart => Role::Image,
        Kind::Table => Role::Table,
        Kind::Equation => Role::Equation,
        _ => return None,
    })
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Clash {
    /// Text on a block of another role.
    With(Role),
    TextInText,
    TitleTitle,
    ImageTable,
}

struct Region<'a> {
    role: Role,
    bbox: BBox,
    block: &'a Block,
}

/// Whether the file says that the first belongs to the second.
pub fn is_child(child: &Block, parent: &Block, place: &BBox) -> bool {
    if child.hints.owner.and_then(geom::coerce).is_some_and(|b| b == *place) {
        return true;
    }
    let (Some(own), Some(other)) = (&child.hints.structure, &parent.hints.structure) else { return false };
    [&own.parent, &own.inferred_parent].into_iter().flatten().any(|id| *id == other.node)
}

/// The best known boxes of the lines of a block.
fn rows(block: &Block) -> Vec<BBox> {
    if block.hints.tagged_lines.is_empty() {
        lines(block).iter().filter_map(|b| geom::coerce(*b)).collect()
    } else {
        block.hints.tagged_lines.clone()
    }
}

/// How far the closest lines of two blocks lie on each other.
fn share_of_rows(first: &Region, second: &Region) -> f64 {
    let rows_or_box = |region: &Region| {
        let rows = rows(region.block);
        if rows.is_empty() { vec![region.bbox] } else { rows }
    };
    let (rows, others) = (rows_or_box(first), rows_or_box(second));
    let shares = rows.iter().flat_map(|a| others.iter().map(|b| geom::share_of_smaller(a, b)));
    geom::largest(shares).unwrap_or(0.0)
}

fn clash(first: &Region, second: &Region) -> Option<(Clash, f64)> {
    let mut coverage = geom::share_of_smaller(&first.bbox, &second.bbox);
    if coverage < 0.2
        || is_child(first.block, second.block, &second.bbox)
        || is_child(second.block, first.block, &first.bbox)
    {
        return None;
    }
    let count = |region: &Region| pyext::len(pyext::strip(&text(region.block)));
    match (first.role, second.role) {
        (Role::Text, Role::Text) => {
            let (a, b) = (geom::area(&first.bbox), geom::area(&second.bbox));
            if coverage < 0.85 || a.min(b) < 0.15 * a.max(b) || count(first).min(count(second)) < 12 {
                return None;
            }
            if !first.block.hints.tagged_lines.is_empty() || !second.block.hints.tagged_lines.is_empty() {
                coverage = coverage.min(share_of_rows(first, second));
            }
            (coverage >= 0.85).then_some((Clash::TextInText, coverage))
        }
        (Role::Title, Role::Title) if coverage >= 0.5 => {
            if count(first) == 0 || count(second) == 0 {
                return None;
            }
            let strength = coverage.min(share_of_rows(first, second));
            (strength >= 0.5).then_some((Clash::TitleTitle, strength))
        }
        (Role::Image, Role::Table) | (Role::Table, Role::Image) => {
            let least = geom::share_in(&first.bbox, &second.bbox).min(geom::share_in(&second.bbox, &first.bbox));
            (coverage < 0.9 && least >= 0.1).then_some((Clash::ImageTable, coverage))
        }
        (Role::Text, _) => text_clash(first, second, coverage),
        (_, Role::Text) => text_clash(second, first, coverage),
        _ => None,
    }
}

fn text_clash(own: &Region, other: &Region, coverage: f64) -> Option<(Clash, f64)> {
    if !matches!(other.role, Role::Title | Role::Image | Role::Equation) {
        return None;
    }
    let all = text(own.block);
    let content = pyext::strip(&all);
    if content.is_empty() || (other.role == Role::Equation && !re!(r"[^\W\d_]{2,}").is_match(content)) {
        return None;
    }
    if other.role == Role::Image
        && geom::share_in(&own.bbox, &other.bbox) >= 0.95
        && super::is_blank(&text(other.block))
    {
        return None;
    }
    let is_turned = matches!(own.block.hints.angle, 90 | 270);
    let along = |a: &BBox, b: &BBox| if is_turned { geom::overlap_x(a, b) } else { geom::overlap_y(a, b) };
    let tagged = &other.block.hints.tagged_lines;
    let targets = if tagged.is_empty() { std::slice::from_ref(&other.bbox) } else { tagged };
    let rows = rows(own.block);
    let shares = rows
        .iter()
        .flat_map(|row| targets.iter().map(move |target| (row, target)))
        .filter(|(row, target)| along(row, target) >= 0.5)
        .map(|(row, target)| geom::share_in(row, target));
    let strength = coverage.min(geom::largest(shares).unwrap_or(0.0));
    (strength >= 0.2).then_some((Clash::With(other.role), strength))
}

fn points_of(clash: Clash, strengths: &[f64]) -> i32 {
    let peak = geom::largest(strengths.iter().copied()).unwrap_or(0.0);
    let more = (strengths.len() as i32 - 1).min(4);
    let (base, step) = match clash {
        Clash::ImageTable => {
            return if peak >= 0.35 { 25 } else { MOST.min(pyext::round0(45.0 * peak) as i32) };
        }
        Clash::With(Role::Equation) => (18.0, 8),
        Clash::With(_) => (10.0, 6),
        Clash::TitleTitle => (6.0, 2),
        Clash::TextInText => (8.0, 5),
    };
    MOST.min(pyext::round0(base * peak) as i32 + step * more)
}

/// The points for blocks that lie on each other.
pub fn points(blocks: &[Block]) -> i32 {
    let region = |block| {
        let role = role_of(collision_kind(block))?;
        let bbox = bbox(block)?;
        let is_page = role == Role::Image && geom::width(&bbox).min(geom::height(&bbox)) >= 0.94;
        (!is_page).then_some(Region { role, bbox, block })
    };
    let mut regions: Vec<Region> = blocks.iter().filter_map(region).collect();
    regions.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    let mut clashes: Vec<(Clash, Vec<f64>)> = Vec::new();
    let mut is_small = false;
    for (i, first) in regions.iter().enumerate() {
        for second in regions[i + 1..].iter().take_while(|r| r.bbox[1] < first.bbox[3]) {
            if second.bbox[0] >= first.bbox[2] || second.bbox[2] <= first.bbox[0] {
                continue;
            }
            let Some((kind, strength)) = clash(first, second) else { continue };
            let at = clashes.iter().position(|(known, _)| *known == kind).unwrap_or_else(|| {
                clashes.push((kind, Vec::new()));
                clashes.len() - 1
            });
            clashes[at].1.push(strength);
            if kind == Clash::With(Role::Equation) && strength >= 0.9 && clashes[at].1.len() == 1 {
                let (child, parent) = if first.role == Role::Text { (first, second) } else { (second, first) };
                is_small = lines(child.block).len() == 1
                    && pyext::len(pyext::strip(&text(child.block))) <= 12
                    && geom::area(&child.bbox) <= 0.1 * geom::area(&parent.bbox);
            }
        }
    }
    let mut survived = 1.0;
    let mut is_any = false;
    for (kind, strengths) in &clashes {
        let points = if is_small && clashes.len() == 1 && strengths.len() == 1 {
            pyext::round0(8.0 * strengths[0]) as i32
        } else {
            points_of(*kind, strengths)
        };
        if points > 0 {
            is_any = true;
            survived *= 1.0 - f64::from(points) / 100.0;
        }
    }
    if is_any { (pyext::round0(100.0 * (1.0 - survived)) as i32).clamp(1, MOST) } else { 0 }
}

/// Whether two of the pairs have no block in common.
fn has_two(pairs: &[(usize, usize)], local: &BTreeSet<usize>) -> bool {
    let own: Vec<_> = pairs.iter().filter(|(a, b)| local.contains(a) && local.contains(b)).collect();
    let degree = |v: usize| own.iter().map(|(a, b)| usize::from(*a == v) + usize::from(*b == v)).sum::<usize>();
    own.iter().any(|(a, b)| degree(*a) + degree(*b) - 1 < own.len())
}

/// Whether many formulas close together lie on each other and on text.
pub fn has_equation_cluster(blocks: &[Block]) -> bool {
    let of = |test: &dyn Fn(Kind) -> bool| -> Vec<(usize, BBox)> {
        let own = blocks.iter().enumerate().filter(|(_, b)| test(b.kind) && is_upright(b));
        own.filter_map(|(i, b)| Some((i, b.bbox?))).collect()
    };
    let equations = of(&|kind| kind == Kind::Equation);
    if equations.len() < 6 {
        return false;
    }
    let all = of(&|kind| matches!(kind, Kind::Text | Kind::Equation));
    let ids: BTreeSet<usize> = equations.iter().map(|(i, _)| *i).collect();
    let (mut with_equations, mut with_text) = (Vec::new(), Vec::new());
    for (a, place) in &equations {
        for (b, other) in &all {
            let is_equation = ids.contains(b);
            if (is_equation && b <= a) || geom::share_of_smaller(place, other) < 0.05 {
                continue;
            }
            if is_equation { &mut with_equations } else { &mut with_text }.push((*a, *b));
        }
    }
    if with_equations.len().min(with_text.len()) < 2 {
        return false;
    }
    equations.iter().any(|(_, anchor)| {
        let top = anchor[1];
        let window: Vec<&(usize, BBox)> = all.iter().filter(|(_, b)| top <= b[1] && b[3] <= top + 0.26).collect();
        window.iter().filter(|(i, _)| ids.contains(i)).any(|(_, seed)| {
            let is_near = |b: &BBox| (seed[0] - b[2]).max(b[0] - seed[2]) <= 0.03;
            let local: BTreeSet<usize> = window.iter().filter(|(_, b)| is_near(b)).map(|(i, _)| *i).collect();
            local.intersection(&ids).count() >= 6 && has_two(&with_equations, &local) && has_two(&with_text, &local)
        })
    })
}

/// Whether a small block holds nothing but a bit of a formula.
fn is_short_math(block: &Block, b: &BBox) -> bool {
    if geom::width(b) > 0.18 || geom::height(b) > 0.055 {
        return false;
    }
    let all = text(block);
    let value = pyext::strip(&all);
    let is_name = |word: &&str| {
        let names = ["sin", "cos", "log", "exp", "lim", "max", "min", "ln", "tan", "Pr"];
        re!(r"^[A-Z][a-z]\Z").is_match(word) || names.contains(word)
    };
    (1..=32).contains(&pyext::len(value))
        && !re!(r"^[\[(]\s*[\dA-Za-z.]+\s*[\])]\Z").is_match(value)
        && !value.chars().any(|c| ('\u{3400}'..='\u{9fff}').contains(&c))
        && re!(r"[\d=±<>≤≥≈≠+−×·√∑∫∞∈∩⊆/→∝]").is_match(value)
        && re!(r"[A-Za-z]{2,}").find_all(value).iter().all(is_name)
}

/// Whether two headers are pieces of one formula with text left in its crop.
pub fn has_split_equation(blocks: &[Block]) -> bool {
    let pieces = |kind: Kind| -> Vec<BBox> {
        let own = blocks.iter().filter(|b| b.kind == kind && is_upright(b));
        own.filter_map(|b| Some((bbox(b)?, b))).filter(|(b, block)| is_short_math(block, b)).map(|(b, _)| b).collect()
    };
    let headers = pieces(Kind::Header);
    if headers.len() < 2 {
        return false;
    }
    let fragments = pieces(Kind::Text);
    let equations = blocks.iter().filter(|b| b.kind == Kind::Equation && is_upright(b)).filter_map(bbox);
    equations.into_iter().any(|b| {
        headers.iter().filter(|header| geom::share_in(header, &b) >= 0.2).count() >= 2
            && fragments.iter().any(|fragment| geom::share_in(fragment, &b) >= 0.9)
    })
}

/// Whether a gap within a formula is really that between two columns.
fn is_gutter(left: f64, right: f64, y: f64, body: &[BBox]) -> bool {
    let first = i64::max(16, (100.0 * (left - 0.003)).ceil() as i64);
    let last = i64::min(84, (100.0 * (right + 0.003)).floor() as i64);
    (first..=last).any(|n| {
        let x = n as f64 / 100.0;
        body.iter().filter(|a| x - 0.09 <= a[2] && a[2] <= x + 0.002).any(|a| {
            body.iter().any(|b| {
                let (top, end) = (a[1].max(b[1]), a[3].min(b[3]));
                x - 0.002 <= b[0] && b[0] <= x + 0.09 && end - top >= 0.026 && top - 0.13 <= y && y <= end + 0.13
            })
        })
    })
}

/// Whether formulas above each other are each cut into pieces side by side.
pub fn has_shattered_bands(blocks: &[Block]) -> bool {
    let is_equation = |i: usize| blocks[i].kind == Kind::Equation;
    if (0..blocks.len()).filter(|i| is_equation(*i)).count() < 4 || !blocks.iter().any(|b| b.kind.is_title()) {
        return false;
    }
    let (mut body, mut peers) = (Vec::new(), Vec::new());
    for (index, block) in blocks.iter().enumerate() {
        let Some(b) = bbox(block) else { continue };
        if matches!(block.kind, Kind::Text | Kind::RefText) && geom::width(&b) > 0.16 {
            body.push(b);
        }
        let may_be_math = block.kind == Kind::Text || block.kind.is_title();
        if block.kind == Kind::Equation || (may_be_math && is_short_math(block, &b)) {
            peers.push((index, b));
        }
    }
    let mut components: Vec<BTreeSet<usize>> = Vec::new();
    for (at, (i, a)) in peers.iter().enumerate() {
        for (j, b) in &peers[at + 1..] {
            if !is_equation(*i) && !is_equation(*j) {
                continue;
            }
            let (left, right) = if b[0] < a[0] { (b, a) } else { (a, b) };
            let gap = right[0] - left[2];
            let height = geom::height(a).min(geom::height(b));
            let (top, end) = (a[1].max(b[1]), a[3].min(b[3]));
            if height <= 0.0
                || end - top < 0.6 * height
                || !(-0.0021 <= gap && gap <= f64::min(0.023, 1.3 * height + 0.005))
                || is_gutter(left[2], right[0], (top + end) / 2.0, &body)
            {
                continue;
            }
            let mut joined = BTreeSet::from([*i, *j]);
            components.retain(|component| {
                let is_apart = component.is_disjoint(&joined);
                if !is_apart {
                    joined.extend(component);
                }
                is_apart
            });
            components.push(joined);
        }
    }
    let of_group = |group: &BTreeSet<usize>| {
        let own = group.iter().filter_map(|i| blocks[*i].bbox.as_ref());
        Some((geom::hull(own)?, group.iter().any(|i| blocks[*i].kind.is_title())))
    };
    let mut bands: Vec<(BBox, bool)> = components
        .iter()
        .filter(|group| group.iter().filter(|i| is_equation(**i)).count() >= 2)
        .filter_map(of_group)
        .collect();
    bands.sort_by(|a, b| geom::order(a.0[1], b.0[1]));
    bands.iter().enumerate().any(|(i, (a, has_title))| {
        bands[i + 1..].iter().any(|(b, other_has_title)| {
            let gap = b[1] - a[3];
            let overlap = a[2].min(b[2]) - a[0].max(b[0]);
            (*has_title || *other_has_title)
                && (0.0..=0.28).contains(&gap)
                && overlap >= 0.45 * geom::width(a).min(geom::width(b))
        })
    })
}

//! Formulas among the other blocks of a page: joins what stands on one row,
//! and what lies inside another.

use std::collections::HashSet;

use pyext::re;

use super::fractions::is_list_item;
use super::{block_of, collides, text};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::layout::Layout;
use crate::merging;
use crate::model::{Id, Kind, Line, Lines, Row, Rule};

/// A block with a number that stays the same, and whether it is a formula that
/// was found among the lines.
struct Peer {
    id: usize,
    block: Block,
    is_formula: bool,
}

fn is_text(block: &Block) -> bool {
    matches!(block.kind, Kind::Text | Kind::ParagraphTitle)
}

/// Whether the gap between two parts is short, or tall brackets fill it.
fn is_bridged(a: &BBox, b: &BBox, inks: &[BBox], em: f64, width: f64) -> bool {
    let gap = b[0] - a[2];
    let limit = (2.0 * em).min(0.025 * width);
    if gap <= limit {
        return true;
    }
    if gap > (4.5 * em).min(0.08 * width) {
        return false;
    }
    let mut sorted = inks.to_vec();
    sorted.sort_by(|a, b| {
        a.iter().zip(b).map(|(x, y)| geom::order(*x, *y)).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut edge = a[2];
    for ink in sorted {
        if geom::height(&ink) < 1.2 * em
            || !(a[2]..=b[0]).contains(&geom::center_x(&ink))
            || a[3].min(b[3]).min(ink[3]) <= a[1].max(b[1]).max(ink[1])
        {
            continue;
        }
        if ink[0] - edge > limit {
            return false;
        }
        edge = edge.max(ink[2]);
    }
    b[0] - edge <= limit
}

fn join_glyphs(block: &mut Block, parts: [&Block; 2]) {
    for part in parts {
        block.join_glyphs(part);
    }
}

/// Makes formulas of fractions in brackets whose parts were taken for text.
fn join_fractions(peers: &mut Vec<Peer>, inks: &[BBox], rules: &[Rule], em: f64, barriers: &[BBox]) {
    let is_fragment = |p: &&Peer| {
        let content = &p.block.content;
        is_text(&p.block)
            && p.block.angle == 0
            && content.chars().count() <= 16
            && re!(r"^(?:[A-Za-z]{1,2}\d*|\d+)(?:\s+(?:[A-Za-z]{1,2}\d*|\d+))*\Z").is_match(pyext::strip(content))
    };
    let fragments: Vec<usize> = peers.iter().filter(is_fragment).map(|p| p.id).collect();
    if fragments.len() < 2 || inks.is_empty() {
        return;
    }
    let displays: Vec<BBox> = peers.iter().filter(|p| p.is_formula).map(|p| p.block.core()).collect();
    let mut gone: HashSet<usize> = HashSet::new();
    for upper in &fragments {
        for lower in &fragments {
            if upper == lower || gone.contains(upper) || gone.contains(lower) {
                continue;
            }
            let place = |id: usize| peers.iter().position(|p| p.id == id);
            let (Some(first), Some(second)) = (place(*upper), place(*lower)) else { continue };
            let (a, b) = (peers[first].block.core(), peers[second].block.core());
            if !(0.0..=em).contains(&(b[1] - a[3])) || geom::overlap_x(&a, &b) < 0.65 {
                continue;
            }
            let u = geom::union(&a, &b);
            let others = peers.iter().filter(|p| p.id != *upper && p.id != *lower).map(|p| &p.block);
            let is_bar = |r: &Rule| {
                r.is_horizontal
                    && (a[3] - 1.0..=b[1] + 1.0).contains(&geom::center_y(&r.bbox))
                    && geom::overlap_x(&u, &r.bbox) >= 0.8
            };
            if barriers.iter().any(|o| geom::intersects(&u, o))
                || collides(&u, &[a, b], others, 0.15, false)
                || !rules.iter().any(is_bar)
            {
                continue;
            }
            let brackets: Vec<&BBox> =
                inks.iter().filter(|d| geom::height(d) >= 1.2 * em && geom::overlap_y(d, &u) >= 0.8).collect();
            let sides: Vec<&BBox> = displays.iter().filter(|d| geom::overlap_y(d, &u) >= 0.7).collect();
            let encloses = |boxes: &[&BBox], reach: f64| {
                boxes.iter().any(|d| (d[2] - u[0]).abs() <= reach) && boxes.iter().any(|d| (d[0] - u[2]).abs() <= reach)
            };
            if !encloses(&brackets, em) || !encloses(&sides, 2.0 * em) {
                continue;
            }
            let content = format!("{}\n{}", peers[first].block.content, peers[second].block.content);
            let mut part = Block::new(Kind::Equation, u, 0, content);
            part.tight = Some(u);
            join_glyphs(&mut part, [&peers[first].block, &peers[second].block]);
            peers[first] =
                Peer { id: peers.iter().map(|p| p.id).max().unwrap_or(0) + 1, block: part, is_formula: true };
            peers.remove(second);
            gone.extend([*upper, *lower]);
        }
    }
}

/// Joins formulas with each other and with short text that stands beside them.
/// `is_formula` tells for each block whether it was found among the lines.
pub fn reconcile(
    blocks: Vec<Block>,
    is_formula: &[bool],
    lines: &Lines,
    size: Size,
    rules: &[Rule],
    inks: &[BBox],
) -> Vec<Block> {
    if !is_formula.contains(&true) {
        return blocks;
    }
    let mut barriers: Vec<BBox> =
        blocks.iter().filter(|b| matches!(b.kind, Kind::Image | Kind::Table)).map(|b| b.bbox).collect();
    barriers.extend(rules.iter().filter(|r| !r.is_horizontal).map(|r| r.bbox));
    let body = blocks.iter().filter(|b| b.kind == Kind::Text).flat_map(|b| &b.lines).copied();
    let body: Vec<Id> = body.filter(|id| text::has_solid_prose(&lines[*id].text)).collect();
    let mut layout = Layout::new(lines, &body, size, 0, &barriers);
    if layout.lanes.is_empty() {
        return blocks;
    }
    let em = layout.em;
    let mut peers: Vec<Peer> = blocks
        .into_iter()
        .zip(is_formula)
        .enumerate()
        .map(|(id, (block, is_formula))| Peer { id, block, is_formula: *is_formula })
        .collect();
    join_fractions(&mut peers, inks, rules, em, &barriers);
    let is_single = layout.lanes.len() == 1;
    if is_single {
        let left = geom::smallest(layout.items.iter().map(|(_, b)| b[0]));
        let right = geom::largest(layout.items.iter().map(|(_, b)| b[2]));
        let lane = &mut layout.lanes[0];
        lane.left = left.map_or(lane.left, |x| x.min(lane.left));
        lane.right = right.map_or(lane.right, |x| x.max(lane.right));
        if lane.right < size[0] * 0.75 {
            lane.right = lane.right.max(size[0] - lane.left);
        }
    }
    let is_candidate = |p: &&Peer| {
        let content = &p.block.content;
        p.block.angle == 0
            && (p.is_formula
                || is_text(&p.block)
                    && content.chars().count() <= 48
                    && !text::has_prose(content)
                    && (text::has_operator(content) || pyext::all(pyext::strip(content), pyext::is_decimal)))
    };
    let mut row: Vec<(usize, f64)> = peers.iter().filter(is_candidate).map(|p| (p.id, p.block.core()[0])).collect();
    row.sort_by(|a, b| geom::order(a.1, b.1));
    let mut gone: HashSet<usize> = HashSet::new();
    for (i, (first, _)) in row.iter().enumerate() {
        if gone.contains(first) {
            continue;
        }
        for (second, _) in &row[i + 1..] {
            let place = |id: usize| peers.iter().position(|p| p.id == id);
            let (Some(x), Some(y)) = (place(*first), place(*second)) else { continue };
            let (one, two) = (&peers[x], &peers[y]);
            if gone.contains(second) || !(one.is_formula || two.is_formula) {
                continue;
            }
            let (a, b) = (one.block.core(), two.block.core());
            if b[0] - a[2] > 4.5 * em {
                break;
            }
            if !are_one_row(one, two, &layout, is_single, inks) {
                continue;
            }
            let union = geom::union(&a, &b);
            let center = geom::center_x(&union);
            let Some(lane) = layout.lanes.iter().find(|lane| lane.left <= center && center <= lane.right) else {
                continue;
            };
            let is_text = |(_, t): &(Id, BBox)| {
                (lane.left..=lane.right).contains(&geom::center_x(t)) && geom::overlap_y(&union, t) >= 0.4
            };
            let others = peers.iter().filter(|p| p.id != *first && p.id != *second).map(|p| &p.block);
            if barriers.iter().any(|o| geom::intersects(&union, o))
                || layout.items.iter().any(is_text)
                || collides(&union, &[a, b], others, 0.15, true)
            {
                continue;
            }
            let content = text::join(&one.block.content, &two.block.content, false);
            let mut joined = Block::new(Kind::Equation, geom::union(&one.block.bbox, &two.block.bbox), 0, content);
            joined.tight = Some(union);
            join_glyphs(&mut joined, [&one.block, &two.block]);
            peers[x].block = joined;
            peers[x].is_formula = true;
            peers.remove(y);
            gone.insert(*second);
        }
    }
    peers.into_iter().map(|p| p.block).collect()
}

/// Whether two parts beside each other are one formula by their places.
fn are_one_row(one: &Peer, two: &Peer, layout: &Layout, is_single: bool, inks: &[BBox]) -> bool {
    let em = layout.em;
    let (a, b) = (one.block.core(), two.block.core());
    let (first, second) = (&one.block.content, &two.block.content);
    if is_list_item(pyext::lstrip(second)) || layout.separates(&a, &b) || text::has_tag(first) && text::has_tag(second)
    {
        return false;
    }
    let union = geom::union(&a, &b);
    let center = geom::center_x(&union);
    let Some(lane) = layout.lanes.iter().find(|lane| lane.left <= center && center <= lane.right) else {
        return false;
    };
    let width = lane.right - lane.left;
    let clearance = (1.2 * em).max(0.025 * width);
    let ends_with_number = text::has_tag(second) && (lane.right - b[2]).abs() <= em && a[2] <= lane.right - clearance;
    let are_formulas = one.is_formula && two.is_formula;
    let is_bracket = |ink: &BBox| {
        geom::height(ink) >= 1.2 * em
            && (a[2] - em..=b[0] + em).contains(&geom::center_x(ink))
            && geom::overlap_y(ink, &union) >= 0.7
    };
    let has_brackets = is_single && are_formulas && inks.iter().any(is_bracket);
    if !is_bridged(&a, &b, inks, em, width)
        || !has_brackets && (union[0] - lane.left < clearance || lane.right - union[2] < clearance && !ends_with_number)
    {
        return false;
    }
    let (short, tall) = if geom::height(&b) < geom::height(&a) { (&b, &a) } else { (&a, &b) };
    let is_inside = (tall[1]..=tall[3]).contains(&geom::center_y(short));
    if geom::overlap_y(&a, &b) < 0.4 && !is_inside {
        return false;
    }
    let may_overlap = are_formulas
        && b[2] - a[2] >= 2.0 * em
        && (geom::overlap_y(&a, &b) >= 0.45 || is_inside && geom::height(short) <= 0.75 * geom::height(tall));
    geom::overlap_x(&a, &b) < if may_overlap { 0.45 } else { 0.25 }
}

/// Adds words such as "otherwise" that lie inside a formula with a brace to
/// it.
fn attach_words(blocks: &mut [Block], sorted: &[usize], gone: &mut HashSet<usize>) {
    for owner in sorted {
        let content = &blocks[*owner].content;
        if text::tags(content).is_empty()
            || !text::without_tags(content).contains(['{', '⎨', '⎧'])
            || !re!(r"\b(?:for|if|where)\b").is_match(content)
        {
            continue;
        }
        let crop = blocks[*owner].core();
        let is_branch = |i: &usize| {
            i != owner
                && geom::share_in(&blocks[*i].core(), &crop) >= 0.99
                && text::tags(&blocks[*i].content).is_empty()
        };
        let branches: Vec<usize> = sorted.iter().copied().filter(is_branch).collect();
        for i in 0..blocks.len() {
            let word = &blocks[i];
            let token = pyext::strip(&word.content).to_string();
            let b = word.core();
            if gone.contains(&i)
                || word.angle != 0
                || !is_text(word)
                || !re!(r"(?i)^(?:otherwise[.,]?|and)\Z").is_match(&token)
                || geom::share_in(&b, &crop) < 0.99
            {
                continue;
            }
            let holds = |i: &&usize| geom::share_in(&b, &blocks[**i].core()) >= 0.99;
            let target = branches.iter().find(holds).copied().unwrap_or(*owner);
            let is_and = token.eq_ignore_ascii_case("and");
            let right = branches.iter().copied().filter(|i| blocks[*i].bbox[0] >= b[2]);
            let right = geom::first_min(right, |i| blocks[*i].bbox[0]);
            match right.filter(|_| is_and) {
                Some(right) => blocks[right].content = format!("{token} {}", blocks[right].content),
                None => {
                    let content = &blocks[target].content;
                    let mut base = pyext::rstrip(&text::without_tags(content)).to_string();
                    let comma = re!(r",(?=\s*[⎩}]*\Z)").find(&base).filter(|_| !is_and);
                    match comma {
                        Some(comma) => base.insert_str(comma.end, &format!(" {token}")),
                        None => base = format!("{base} {token}"),
                    }
                    base.extend(text::tags(content));
                    blocks[target].content = base;
                }
            }
            let word = blocks[i].clone();
            blocks[target].join_glyphs(&word);
            gone.insert(i);
        }
    }
}

/// Joins formulas that lie inside others with these.
pub fn absorb_nested(blocks: &mut Vec<Block>) {
    let is_formula = |i: &usize| blocks[*i].kind == Kind::Equation && blocks[*i].angle == 0;
    let mut sorted: Vec<usize> = (0..blocks.len()).filter(is_formula).collect();
    sorted.sort_by(|a, b| geom::order(geom::area(&blocks[*a].core()), geom::area(&blocks[*b].core())));
    let mut gone = HashSet::new();
    attach_words(blocks, &sorted, &mut gone);
    for (i, inner) in sorted.iter().enumerate() {
        let b = blocks[*inner].core();
        for outer in &sorted[i + 1..] {
            let parent = blocks[*outer].core();
            if geom::area(&b) >= geom::area(&parent) || geom::share_in(&b, &parent) < 0.85 {
                continue;
            }
            let (one, two) = (&blocks[*outer].content, &blocks[*inner].content);
            let tags: HashSet<&str> = text::tags(one).into_iter().chain(text::tags(two)).collect();
            if tags.len() > 1 {
                continue;
            }
            let content = text::join(one, two, true);
            let part = blocks[*inner].clone();
            let whole = &mut blocks[*outer];
            whole.content = content;
            whole.tight = Some(geom::union(&b, &parent));
            whole.bbox = geom::union(&whole.bbox, &part.bbox);
            whole.join_glyphs(&part);
            gone.insert(*inner);
            break;
        }
    }
    let mut i = 0;
    blocks.retain(|_| {
        i += 1;
        !gone.contains(&(i - 1))
    });
}

/// Puts numbers that stand beside a formula after it.
pub fn order_numbers(blocks: Vec<Block>) -> Vec<Block> {
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    for (i, equation) in blocks.iter().enumerate().filter(|(_, b)| b.kind == Kind::Equation) {
        let b = &equation.bbox;
        let em = geom::height(b).max(1.0);
        for (k, marker) in blocks.iter().enumerate() {
            let m = &marker.bbox;
            if marker.kind != Kind::Text
                || m[0] <= b[2]
                || m[0] - b[2] > 8.0 * em
                || super::center_gap(m, b) > 0.75 * em
                || !text::is_led_number(&marker.content)
            {
                continue;
            }
            let place = |of: usize| order.iter().position(|j| *j == of).unwrap_or(0);
            let (from, to) = (place(k), place(i));
            if from < to {
                order.remove(from);
                order.insert(to, k);
            }
        }
    }
    let mut blocks: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| blocks[i].take()).collect()
}

/// Joins the runs of a row with a calculation where signs without text fill
/// the gaps. Returns the lines that are left; formulas go to `equations`.
pub fn restore_calculations(
    lines: &mut Lines,
    ids: &[Id],
    size: Size,
    inks: &[BBox],
    equations: &mut Vec<Block>,
    barriers: &[BBox],
) -> Vec<Id> {
    if inks.is_empty() {
        return ids.to_vec();
    }
    let mut rows: Vec<(i64, Vec<Id>)> = Vec::new();
    for id in ids {
        let Some(row) = lines[*id].row.filter(|_| lines[*id].is_upright()) else { continue };
        match rows.iter_mut().find(|(key, _)| *key == row) {
            Some((_, members)) => members.push(*id),
            None => rows.push((row, vec![*id])),
        }
    }
    let mut taken: HashSet<Id> = HashSet::new();
    let mut joined: Vec<(Id, Line)> = Vec::new();
    for (_, members) in rows {
        let own = lines.view(&members);
        if own.len() < 3
            || !own.iter().all(|l| l.split_from_row && l.kind.is_none())
            || !own.iter().any(|l| re!(r"^[A-Za-z]{1,3}\Z").is_match(pyext::strip(&l.text)))
            || !own.iter().any(|l| re!(r"(?:\)\d|\d\s*[A-Za-z]+\d|\d\s*[/×=])").is_match(&l.text))
        {
            continue;
        }
        let mut sorted = own.clone();
        sorted.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let em = geom::median(own.iter().map(|l| lanes::scale(l, &l.bbox)));
        let Some(bounds) = geom::hull(own.iter().map(|l| &l.bbox)) else { continue };
        if geom::height(&bounds) > 1.9 * em || barriers.iter().any(|b| geom::intersects(&bounds, b)) {
            continue;
        }
        let (mut edge, mut bridges) = (bounds[0], 0);
        for line in &sorted {
            let gap = line.bbox[0] - edge;
            if gap > 0.65 * em {
                let fills = |ink: &BBox| {
                    let x = geom::center_x(ink);
                    edge <= x && x <= line.bbox[0] && ink[1] >= bounds[1] && ink[3] <= bounds[3]
                };
                if gap > 1.7 * em || !inks.iter().any(fills) {
                    break;
                }
                bridges += 1;
            }
            edge = edge.max(line.bbox[2]);
        }
        if bridges < 2 || edge < bounds[2] || collides(&bounds, &[], &*equations, 0.01, false) {
            continue;
        }
        if sorted.iter().any(|l| text::has_solid_prose(&l.text)) {
            let mut line = merging::rejoin(&sorted, size);
            line.cannot_be_title = true;
            joined.push((members[0], line));
        } else {
            let rows: Vec<Row> = sorted.iter().map(|l| (*l, l.ink_or_box())).collect();
            let Some(block) = block_of(&rows, size, 0, None) else { continue };
            equations.push(block);
        }
        taken.extend(&members);
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        if let Some(at) = joined.iter().position(|(first, _)| first == id) {
            out.push(lines.push(joined.swap_remove(at).1));
        } else if !taken.contains(id) {
            out.push(*id);
        }
    }
    out
}

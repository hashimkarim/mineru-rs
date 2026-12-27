//! Paragraphs, programs and formulas that fell into pieces: the port of
//! `layout_fragment_risk.py`.

use blocks::block::{Block, Content, Kind};
use pyext::re;
use unicode_normalization::UnicodeNormalization;

use super::program::is_statement;
use super::{bbox, collision_kind, has_script, is_crop, is_upright, letters, lines, squeeze, text};
use crate::geom::{self, BBox};

fn by_place(a: &BBox, b: &BBox) -> std::cmp::Ordering {
    a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal)
}

/// Whether a paragraph or program stands in blocks of one line each.
fn has_run(mut rows: Vec<(BBox, String)>, is_program: bool) -> bool {
    rows.sort_by(|a, b| geom::order(a.0[1], b.0[1]));
    let mut lengths = vec![1; rows.len()];
    for (i, (b, text)) in rows.iter().enumerate() {
        let height = geom::height(b);
        let ends = ['.', '。', '！', '？', '?', '!', ':', '：', '；', ';'];
        if !is_program && text.ends_with(ends) {
            continue;
        }
        let stop = rows.partition_point(|(o, _)| o[1] <= b[3] + 0.85 * height).max(i + 1);
        for (j, (next, content)) in rows.iter().enumerate().take(stop).skip(i + 1) {
            let shift = if is_program { 0.026 } else { 0.012 };
            if next[1] < b[3] - 0.3 * height || (next[0] - b[0]).abs() > shift {
                continue;
            }
            if !(0.65 * height <= geom::height(next) && geom::height(next) <= 1.55 * height) {
                continue;
            }
            if !is_program && ((next[2] - b[2]).abs() > 0.028 || content.chars().next().is_some_and(pyext::is_upper)) {
                continue;
            }
            lengths[j] = lengths[j].max(lengths[i] + 1);
            if lengths[j] >= if is_program { 4 } else { 5 } {
                return true;
            }
        }
    }
    false
}

/// Whether two crops of one formula overlap and a third goes on beside them.
fn are_interlocked(boxes: &[BBox]) -> bool {
    let mut items = boxes.to_vec();
    items.sort_by(|a, b| geom::order(a[1], b[1]));
    items.iter().enumerate().any(|(i, anchor)| {
        items[i + 1..].iter().take_while(|o| o[1] < anchor[3]).any(|other| {
            let is_smaller = geom::width(anchor) * geom::height(anchor) <= geom::width(other) * geom::height(other);
            let (small, large) = if is_smaller { (anchor, other) } else { (other, anchor) };
            if geom::share_in(small, large) < 0.55 {
                return false;
            }
            let union = geom::union(anchor, other);
            items.iter().any(|piece| {
                piece != anchor
                    && piece != other
                    && geom::overlap_y(piece, &union) >= 0.55
                    && (union[0] - piece[2]).max(piece[0] - union[2]) <= f64::min(0.018, 0.65 * geom::height(&union))
                    && (piece[0].min(union[0]) < union[0] - 0.012 || piece[2].max(union[2]) > union[2] + 0.012)
            })
        })
    })
}

/// Whether the labels of a list of references stand beside one long block
/// with all of its entries.
fn has_detached_labels(blocks: &[Block]) -> bool {
    let (mut labels, mut bodies) = (Vec::new(), Vec::new());
    for block in blocks.iter().filter(|b| is_upright(b)) {
        let Some(b) = bbox(block) else { continue };
        if block.kind == Kind::Text && geom::height(&b) > 0.22 && lines(block).len() >= 10 {
            bodies.push((b, lines(block)));
        }
        if matches!(block.kind, Kind::Text | Kind::Header | Kind::ParagraphTitle)
            && geom::width(&b) <= 0.18
            && re!(r"^\[[\w.:/-]{1,20}\]\Z").is_match(pyext::strip(&block.plain()))
        {
            labels.push(b);
        }
    }
    bodies.iter().any(|(b, lines)| {
        let is_aligned = |label: &&BBox| {
            let gap = b[0] - label[2];
            (0.0..0.05).contains(&gap)
                && b[1] - 0.005 <= label[1]
                && label[1] <= b[3]
                && lines.iter().any(|line| (label[1] - line[1]).abs() < 0.006)
        };
        let tops: Vec<f64> = labels.iter().filter(is_aligned).map(|label| label[1]).collect();
        let spread = geom::largest(tops.iter().copied()).zip(geom::smallest(tops.iter().copied()));
        tops.len() >= 5 && spread.is_some_and(|(high, low)| high - low > 0.15)
    })
}

/// Whether wide crops of formulas run across lines of text.
fn are_strips_across_text(equations: &[BBox], blocks: &[Block]) -> bool {
    let is_wide = |b: &&BBox| geom::width(b) > 0.74 && b[0].min(1.0 - b[2]) < 0.035;
    let wide: Vec<&BBox> = equations.iter().filter(is_wide).collect();
    wide.iter().any(|first| {
        let is_like = |b: &&&BBox| (first[0] - b[0]).abs() < 0.012 && (first[2] - b[2]).abs() < 0.012;
        let strips: Vec<&BBox> = wide.iter().filter(is_like).copied().collect();
        if strips.len() < 4 {
            return false;
        }
        let texts = blocks.iter().filter(|b| b.kind == Kind::Text).flat_map(lines).filter_map(|b| geom::coerce(*b));
        let rows: Vec<BBox> = texts.filter(|b| geom::width(b) >= 0.35).collect();
        let mut damaged: Vec<&BBox> = Vec::new();
        for strip in strips {
            if !damaged.contains(&strip) && rows.iter().any(|row| geom::share_in(row, strip) > 0.55) {
                damaged.push(strip);
            }
        }
        damaged.len() >= 2
    })
}

/// Whether some region of the page certainly fell into pieces.
pub fn has_region(blocks: &[Block]) -> bool {
    let equations: Vec<BBox> = blocks.iter().filter(|b| b.kind == Kind::Equation).filter_map(bbox).collect();
    if (equations.len() >= 3 && are_interlocked(&equations))
        || (blocks.len() >= 6 && has_detached_labels(blocks))
        || (equations.len() >= 4 && are_strips_across_text(&equations, blocks))
    {
        return true;
    }
    let (mut prose, mut program): (Vec<(BBox, String)>, Vec<(BBox, String)>) = Default::default();
    let mut terms: Vec<(BBox, String, bool)> = Vec::new();
    let (mut gaps, mut comments, mut denominators) = (Vec::new(), Vec::new(), Vec::new());
    for block in blocks {
        if !matches!(block.kind, Kind::Text | Kind::ParagraphTitle | Kind::DocTitle) || !is_upright(block) {
            continue;
        }
        let Some(b) = bbox(block) else { continue };
        let plain = block.plain();
        let text = pyext::strip(&plain);
        let count = pyext::len(text);
        let lines = lines(block);
        if equations.len() >= 3
            && lines.len() >= 3
            && re!(r"[∑∫∂√=±×÷∇]|\b(?:cos|sin|tan|log)\b").is_match(text)
            && is_split_across(&equations, &b)
        {
            return true;
        }
        if block.kind == Kind::Text
            && count >= 30
            && let [first, last] = lines
            && let (Some(first), Some(last)) = (geom::coerce(*first), geom::coerce(*last))
            && geom::overlap_x(&first, &last) > 0.8
        {
            let (height, gap) = (geom::height(&first), last[1] - first[3]);
            if 0.65 * height < gap && gap < 1.6 * height {
                gaps.push((b, first[3], last[1]));
            }
        }
        if lines.len() != 1 || !(0.003 < geom::height(&b) && geom::height(&b) < 0.065) {
            continue;
        }
        if text.starts_with("//") {
            comments.push(b);
        }
        if count <= 180 && text.ends_with([';', '{', '}']) && is_statement(text) {
            program.push((b, text.to_string()));
        }
        let is_item = || re!(r"^(?:[•▪◦◆—]|\(?[0-9一二三四五六七八九十]+[.)）、]|\[\d+\]|第.{1,5}条)").is_match(text);
        if block.kind == Kind::Text && count >= 15 && geom::width(&b) >= 0.095 && !is_item() {
            let is_cjk = |c: &char| ('\u{3400}'..='\u{9fff}').contains(c);
            if re!(r"[^\W\d_]+").count(text) >= 4 || text.chars().filter(is_cjk).count() >= 10 {
                prose.push((b, text.to_string()));
            }
        }
        let term = re!(r"^\d*([A-Za-zα-ωΑ-Ω])\d+\Z").captures(text);
        match term {
            Some(term) if matches!(block.content, Content::Spans(_)) => {
                terms.push((b, term[1].to_string(), has_script(block)));
            }
            _ if pyext::all(text, pyext::is_decimal) && count <= 4 => denominators.push(b),
            _ => {}
        }
    }
    has_split_paragraphs(&gaps, &prose)
        || has_split_program(&comments, &program)
        || (program.len() >= 4 && has_run(program, true))
        || (prose.len() >= 4 && has_run(prose, false))
        || has_split_fraction(&terms, &denominators)
}

/// Whether a formula in a block of text is cut into three crops side by side.
fn is_split_across(equations: &[BBox], b: &BBox) -> bool {
    let inside: Vec<&BBox> = equations.iter().filter(|eq| geom::share_in(eq, b) >= 0.8).collect();
    inside.iter().any(|eq| {
        let mut peers: Vec<&BBox> = inside.iter().copied().filter(|o| geom::overlap_y(eq, o) >= 0.65).collect();
        peers.sort_by(|a, b| by_place(a, b));
        peers.len() >= 3 && peers.windows(2).all(|pair| pair[0][2] <= pair[1][0])
    })
}

/// Whether the middle lines of several paragraphs are blocks of their own.
fn has_split_paragraphs(gaps: &[(BBox, f64, f64)], prose: &[(BBox, String)]) -> bool {
    let mut split: Vec<&BBox> = Vec::new();
    for (b, top, bottom) in gaps {
        let fills = |(line, _): &(BBox, String)| {
            let y = geom::center_y(line);
            (line[0] - b[0]).abs() < 0.012 && geom::overlap_x(b, line) > 0.8 && *top <= y && y <= *bottom
        };
        if prose.iter().any(fills) {
            if split.iter().any(|old| (old[0] - b[0]).abs() < 0.012 && (old[1] - b[1]).abs() < 0.18) {
                return true;
            }
            split.push(b);
        }
    }
    false
}

/// Whether the comments beside a program are blocks of their own.
fn has_split_program(comments: &[BBox], program: &[(BBox, String)]) -> bool {
    if comments.len() < 3 {
        return false;
    }
    let is_beside = |b: &BBox, c: &BBox| b[2] <= c[0] && c[0] <= b[2] + 0.28 && geom::overlap_y(b, c) >= 0.7;
    let pairs: Vec<&BBox> =
        program.iter().map(|(b, _)| b).filter(|b| comments.iter().any(|c| is_beside(b, c))).collect();
    let is_near = |a: &BBox, b: &BBox| (a[0] - b[0]).abs() <= 0.02 && (a[1] - b[1]).abs() < 0.12;
    (0..pairs.len()).any(|i| pairs[i..].iter().filter(|o| is_near(pairs[i], o)).count() >= 3)
}

/// Whether the terms above and the number below a fraction bar are blocks.
fn has_split_fraction(terms: &[(BBox, String, bool)], denominators: &[BBox]) -> bool {
    if terms.len() < 3 || denominators.is_empty() {
        return false;
    }
    terms.iter().filter(|(_, _, is_styled)| *is_styled).any(|(base, variable, _)| {
        let mut peers: Vec<&BBox> = terms
            .iter()
            .filter(|(b, symbol, _)| symbol == variable && geom::overlap_y(b, base) > 0.65)
            .map(|(b, _, _)| b)
            .collect();
        peers.sort_by(|a, b| by_place(a, b));
        if peers.len() < 3 || peers.windows(2).any(|pair| !(0.0..=0.06).contains(&(pair[1][0] - pair[0][2]))) {
            return false;
        }
        let row = geom::union(peers[0], peers[peers.len() - 1]);
        let middle = geom::center_x(&row);
        denominators.iter().any(|b| {
            let gap = b[1] - row[3];
            0.0 <= gap
                && gap <= 0.8 * geom::height(&row)
                && (geom::center_x(b) - middle).abs() < 0.13 * geom::width(&row)
        })
    })
}

/// A short block that may be part of a formula.
#[derive(Clone)]
struct Shard {
    index: usize,
    bbox: BBox,
    kind: Kind,
    text: String,
    has_sign: bool,
    is_atom: bool,
}

fn is_delimiter(text: &str) -> bool {
    re!(r"^[\[\]{}()]+\Z").is_match(text)
}

fn is_short_symbol(text: &str) -> bool {
    let glyphs = squeeze(text);
    let is_symbol = |c: char| matches!(pyext::category(c), "Sm" | "Sk");
    (1..=2).contains(&pyext::len(&glyphs)) && glyphs.chars().any(is_symbol)
}

/// The words of a table beside a column of numbers are no formula.
fn is_aligned_prose(shards: &[Shard]) -> bool {
    let prose: Vec<&Shard> = shards.iter().filter(|s| letters(&s.text) >= 7 && !s.has_sign).collect();
    let Some(first) = prose.first().filter(|_| prose.len() >= 3) else { return false };
    let aligned = prose.iter().filter(|s| (s.bbox[0] - first.bbox[0]).abs() < 0.008).count();
    if (aligned as f64) < 0.8 * prose.len() as f64 {
        return false;
    }
    let is_beside =
        |s: &&Shard| s.bbox[2] < first.bbox[0] && prose.iter().any(|p| (s.bbox[1] - p.bbox[1]).abs() <= 0.025);
    let lefts: Vec<f64> = shards.iter().filter(is_beside).map(|s| s.bbox[0]).collect();
    let ends = geom::largest(lefts.iter().copied()).zip(geom::smallest(lefts.iter().copied()));
    lefts.len() >= 3 && ends.is_some_and(|(high, low)| high - low < 0.012)
}

fn is_shattered(shards: &[Shard]) -> bool {
    let local: Vec<&Shard> = shards.iter().filter(|s| s.kind != Kind::Equation).collect();
    let strong = shards.iter().filter(|s| s.has_sign).count();
    if shards.len() < 5 || local.len() < 4 || strong < 2 || is_aligned_prose(shards) {
        return false;
    }
    let mut pairs = 0;
    let mut is_stacked = vec![false; shards.len()];
    for (i, first) in shards.iter().enumerate() {
        for (j, second) in shards.iter().enumerate().skip(i + 1) {
            let (a, b) = (&first.bbox, &second.bbox);
            if b[1] > a[3] + 0.025 {
                break;
            }
            let is_math = |s: &Shard| s.has_sign || s.is_atom;
            if !is_math(first) || !is_math(second) || (b[0] - a[2]).max(a[0] - b[2]) > 0.15 {
                continue;
            }
            let stacked = geom::overlap_x(a, b) >= 0.4 && b[1] >= a[3] - 0.003;
            if stacked {
                is_stacked[i] |= first.is_atom;
                is_stacked[j] |= second.is_atom;
            }
            pairs += usize::from(geom::overlap_y(a, b) >= 0.35 || (stacked && first.index > second.index));
        }
    }
    if strong < 3 && is_stacked.iter().filter(|is| **is).count() < 3 {
        return false;
    }
    let is_title = |(s, is_stacked): (&Shard, &bool)| {
        s.kind == Kind::ParagraphTitle
            && (*is_stacked
                || is_delimiter(&s.text)
                || (pyext::len(&s.text) <= 3 && s.has_sign && letters(&s.text) == 0))
    };
    let is_dense = || {
        let bottom = geom::largest(local.iter().map(|s| s.bbox[3])).unwrap_or(0.0);
        local.len() >= 8
            && strong >= 4
            && bottom - local[0].bbox[1] <= 0.25
            && geom::median(local.iter().map(|s| pyext::len(&s.text) as f64)) <= 14.0
    };
    pairs >= 2 || shards.iter().zip(&is_stacked).any(is_title) || is_dense()
}

/// Whether the signs and letters of a formula are blocks of their own.
pub fn has_shattered_math(blocks: &[Block]) -> bool {
    if blocks.len() < 5 {
        return false;
    }
    let is_owner = |b: &&Block| is_crop(b.kind) || matches!(b.kind, Kind::Table | Kind::Code);
    let owners: Vec<BBox> = blocks.iter().filter(is_owner).filter_map(|b| b.bbox).collect();
    let mut shards = Vec::new();
    for (index, block) in blocks.iter().enumerate() {
        let kind = collision_kind(block);
        let is_part = matches!(kind, Kind::Text | Kind::ParagraphTitle | Kind::Equation);
        if !is_part || !is_upright(block) || lines(block).len() > 2 {
            continue;
        }
        let Some(b) = bbox(block).filter(|b| geom::width(b) <= 0.5 && geom::height(b) <= 0.08) else { continue };
        let all = text(block);
        let text = pyext::strip(&all);
        let count = pyext::len(text);
        if !(1..=45).contains(&count) || owners.iter().any(|owner| geom::share_in(&b, owner) >= 0.85) {
            continue;
        }
        let normal: String = text.nfkc().collect();
        let has_sign =
            re!(r"[=±×÷∑∫∂√∞∝≈≤≥∈⊂∪∩→←α-ωΑ-Ω∇∆\u{f8eb}-\u{f8fe}]|(?<=[A-Za-z0-9])\s*[/^]\s*(?=[A-Za-z0-9.])")
                .is_match(&normal)
                || is_delimiter(text)
                || has_script(block)
                || is_short_symbol(text);
        let is_atom = count <= 12
            && re!(r"^(?:(?:[A-Za-zΑ-Ωα-ω]\d+){1,3}|[A-Za-zΑ-Ωα-ω]{1,3}|\d+(?:\.\d+)?)(?:[/^=][A-Za-zΑ-Ωα-ω0-9.]+)?\Z")
                .is_match(&squeeze(&normal));
        shards.push(Shard { index, bbox: b, kind, text: text.to_string(), has_sign, is_atom });
    }
    if shards.iter().filter(|s| s.has_sign).count() < 2 {
        return false;
    }
    shards.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    let mut groups: Vec<Vec<Shard>> = Vec::new();
    for shard in shards {
        let b = shard.bbox;
        let is_near = |s: &Shard| {
            let o = &s.bbox;
            o[1] >= b[1] - 0.115 && b[1] - o[3] <= 0.035 && (b[0] - o[2]).max(o[0] - b[2]) <= 0.15
        };
        let connected: Vec<usize> = (0..groups.len()).filter(|i| groups[*i].iter().any(is_near)).collect();
        let Some((first, others)) = connected.split_first() else {
            groups.push(vec![shard]);
            continue;
        };
        for (gone, other) in others.iter().enumerate() {
            let members = groups.remove(other - gone);
            groups[*first].extend(members);
        }
        groups[*first].push(shard);
    }
    groups.iter_mut().any(|group| {
        group.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
        is_shattered(group)
    })
}

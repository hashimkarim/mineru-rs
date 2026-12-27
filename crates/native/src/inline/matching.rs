//! Finds the lines of a page again in the text of a block, to know which
//! characters of the block are styled or linked: the port of
//! `inline/matching.py`.

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::ops::Range;
use std::sync::Arc;

use blocks::span::Styles;
use docvortex_core::text_projection::visible_tokens;

use crate::evidence::{LinkLine, compact};
use crate::geom::BBox;
use crate::lanes::ends_with_hyphen;

/// The text of a block without spaces and formulas.
pub struct Projection {
    /// The text of the block itself.
    pub raw: Vec<char>,
    pub chars: Vec<char>,
    /// Where each of `chars` stands in `raw`.
    pub at: Vec<usize>,
    /// Whether a formula was left out before it.
    pub gap: Vec<bool>,
}

impl Projection {
    pub fn new(content: &str) -> Self {
        let mut found = Self { raw: content.chars().collect(), chars: Vec::new(), at: Vec::new(), gap: Vec::new() };
        let mut gap = false;
        for (at, c, after_formula) in visible_tokens(content) {
            gap |= after_formula;
            for c in compact(c.encode_utf8(&mut [0; 4])).chars() {
                found.chars.push(c);
                found.at.push(at);
                found.gap.push(std::mem::take(&mut gap));
            }
        }
        found
    }

    /// Whether nothing but spaces stands between two places.
    pub fn is_blank(&self, between: Range<usize>) -> bool {
        self.raw[between].iter().all(|c| pyext::is_space(*c))
    }
}

/// A line whose text is looked for.
pub struct Needle {
    pub text: Vec<char>,
    pub source: i64,
    /// Whether the text ends with a hyphen that may be gone in the block.
    hyphen: bool,
}

impl Needle {
    pub fn new(text: &str, source: i64) -> Self {
        Self { text: text.chars().collect(), source, hyphen: ends_with_hyphen(text) }
    }
}

/// Characters that look the same.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Look {
    pub start: usize,
    pub end: usize,
    pub styles: Styles,
}

pub struct StyledLine {
    pub bbox: BBox,
    pub needle: Needle,
    pub looks: Vec<Look>,
}

/// A part of a line found in the block.
#[derive(Clone, Copy, PartialEq)]
pub struct Match {
    /// The index of the line.
    line: usize,
    /// The part of the line.
    from: Look,
    start: usize,
    end: usize,
    /// Found by itself, not with its line.
    is_fragment: bool,
}

impl Match {
    fn look(&self) -> Look {
        Look { start: self.start, end: self.end, styles: self.from.styles }
    }
}

pub fn find(text: &[char], needle: &[char], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return (from <= text.len()).then_some(from);
    }
    text.get(from..)?.windows(needle.len()).position(|w| w == needle).map(|i| from + i)
}

fn find_all(text: &[char], needle: &[char], from: usize) -> Vec<usize> {
    if needle.is_empty() || from >= text.len() {
        return Vec::new();
    }
    let places = text[from..].windows(needle.len()).enumerate().filter(|(_, w)| *w == needle);
    places.map(|(i, _)| from + i).collect()
}

/// Where a line stands: for each of its characters the one in the block.
pub struct Found {
    pub start: usize,
    pub end: usize,
    pub map: Vec<Option<usize>>,
}

/// The line with some of its text replaced by formulas in the block.
fn across_formulas(line: &[char], text: &Projection, from: usize) -> Option<Found> {
    let count = text.chars.len();
    let gaps = text.gap.get(from..).filter(|_| !line.is_empty())?;
    if !gaps.contains(&true) {
        return None;
    }
    // A step of a path: the step before, and the characters that it matches.
    type Step = (Option<usize>, usize, usize);
    let trace = |steps: &[Step], last: usize| {
        let mut map = vec![None; line.len()];
        let mut next = Some(last);
        while let Some(i) = next {
            let (before, own, there) = steps[i];
            map[own] = Some(there);
            next = before;
        }
        map
    };
    for start in from..count {
        if !text.gap[start] && text.chars[start] != line[0] {
            continue;
        }
        let mut steps: Vec<Step> = Vec::new();
        // How much of the line is matched, and by which path.
        let mut states: Vec<(usize, Option<usize>)> = vec![(0, None)];
        for at in start..count {
            let mut next: Vec<(usize, Option<usize>)> = Vec::new();
            let mut seen = HashSet::new();
            for (done, path) in states.into_iter().filter(|(done, _)| *done < line.len()) {
                let candidates = if text.gap[at] { done + 1..line.len() } else { done..done + 1 };
                for own in candidates.filter(|own| line[*own] == text.chars[at]) {
                    if seen.insert(own + 1) {
                        steps.push((path, own, at));
                        next.push((own + 1, Some(steps.len() - 1)));
                    }
                }
            }
            if let Some((_, Some(path))) = next.iter().find(|(done, _)| *done == line.len()) {
                return Some(Found { start, end: at + 1, map: trace(&steps, *path) });
            }
            if next.is_empty() {
                break;
            }
            states = next;
        }
    }
    None
}

/// Whether the word at the end of the line goes on in the next.
fn continues(line: &Needle, next: Option<&Needle>) -> bool {
    next.is_some_and(|next| {
        next.source == line.source + 1 && line.hyphen && next.text.first().is_some_and(|c| pyext::is_lower(*c))
    })
}

/// The line without the hyphen at its end.
pub fn without_hyphen(text: &[char], line: &Needle, next: Option<&Needle>, from: usize) -> Option<Found> {
    let next = next.filter(|_| continues(line, next))?;
    let length = line.text.len() - 1;
    let mut places = find_all(text, &line.text[..length], from);
    places.retain(|i| text.get(i + length) == next.text.first());
    let [start] = places[..] else { return None };
    let map = (start..start + length).map(Some).chain([None]).collect();
    Some(Found { start, end: start + length, map })
}

/// The parts of `range` that stay together, as (start in the line, end in
/// the line, start in the block, end in the block).
fn runs(range: Range<usize>, map: &[Option<usize>]) -> Vec<(usize, usize, usize, usize)> {
    let mut out: Vec<(usize, usize, usize, usize)> = Vec::new();
    for own in range {
        let Some(there) = map.get(own).copied().flatten() else { continue };
        match out.last_mut() {
            Some(last) if last.1 == own && last.3 == there => (last.1, last.3) = (own + 1, there + 1),
            _ => out.push((own, own + 1, there, there + 1)),
        }
    }
    out
}

/// How many characters around a part tell it from others like it.
const CONTEXT: usize = 12;

/// The places of a part of a line, with how many sides look as in the line,
/// and how many sides there are.
fn by_context(text: &[char], line: &[char], part: Range<usize>, from: usize) -> (Vec<(usize, usize)>, usize) {
    let target = &line[part.clone()];
    let left = &line[part.start.saturating_sub(CONTEXT)..part.start];
    let right = &line[part.end..(part.end + CONTEXT).min(line.len())];
    let score = |at: usize| {
        let after = at + target.len();
        let fits_left = !left.is_empty() && text[at.saturating_sub(left.len())..at] == *left;
        let fits_right = !right.is_empty() && text[after..(after + right.len()).min(text.len())] == *right;
        usize::from(fits_left) + usize::from(fits_right)
    };
    let places = find_all(text, target, from).into_iter().map(|at| (score(at), at)).collect();
    (places, usize::from(!left.is_empty()) + usize::from(!right.is_empty()))
}

/// The best place and its score, if no other is as good.
fn single_best(places: &[(usize, usize)]) -> Option<(usize, usize)> {
    let best = places.iter().map(|p| p.0).max()?;
    let mut at_best = places.iter().filter(|p| p.0 == best);
    at_best.next().copied().filter(|_| at_best.next().is_none())
}

fn find_fragment(text: &[char], line: &[char], look: Look, from: usize) -> Option<usize> {
    let (places, sides) = by_context(text, line, look.start..look.end, from);
    let is_drawn = !look.styles.and(Styles::UNDERLINE.with(Styles::STRIKETHROUGH)).is_empty();
    if let [(_, only)] = places[..]
        && (is_drawn || look.end - look.start >= 3)
    {
        return Some(only);
    }
    let (score, at) = single_best(&places)?;
    (score > 0 && (is_drawn || score == sides)).then_some(at)
}

fn matches_of(found: &Found, line: usize, looks: &[Look]) -> Vec<Match> {
    let part = |look: &Look| {
        let styles = look.styles;
        runs(look.start..look.end, &found.map).into_iter().map(move |(own, own_end, start, end)| Match {
            line,
            from: Look { start: own, end: own_end, styles },
            start,
            end,
            is_fragment: false,
        })
    };
    looks.iter().flat_map(part).collect()
}

fn whole(line: usize, looks: &[Look], at: usize) -> impl Iterator<Item = Match> {
    looks.iter().map(move |look| Match {
        line,
        from: *look,
        start: at + look.start,
        end: at + look.end,
        is_fragment: false,
    })
}

fn fragment(line: usize, look: Look, at: usize) -> Match {
    Match { line, from: look, start: at, end: at + look.end - look.start, is_fragment: true }
}

/// Finds the lines one after the other.
pub fn in_order(text: &Projection, lines: &[StyledLine]) -> Vec<Match> {
    let mut out = Vec::new();
    let mut cursor = 0;
    for (index, StyledLine { needle, looks, .. }) in lines.iter().enumerate() {
        if let Some(at) = find(&text.chars, &needle.text, cursor) {
            out.extend(whole(index, looks, at));
            cursor = at + needle.text.len();
            continue;
        }
        let next = lines.get(index + 1).map(|l| &l.needle);
        let found =
            across_formulas(&needle.text, text, cursor).or_else(|| without_hyphen(&text.chars, needle, next, cursor));
        if let Some(found) = found {
            out.extend(matches_of(&found, index, looks));
            cursor = found.end;
            continue;
        }
        for look in looks {
            if let Some(at) = find_fragment(&text.chars, &needle.text, *look, cursor) {
                out.push(fragment(index, *look, at));
                cursor = at + look.end - look.start;
            }
        }
    }
    out
}

/// Finds a line wherever it stands in the text, if it stands there once.
pub fn anywhere(text: &Projection, index: usize, needle: &Needle, looks: &[Look], next: Option<&Needle>) -> Vec<Match> {
    if let [at] = find_all(&text.chars, &needle.text, 0)[..] {
        return whole(index, looks, at).collect();
    }
    let found = across_formulas(&needle.text, text, 0).or_else(|| without_hyphen(&text.chars, needle, next, 0));
    if let Some(found) = found {
        return matches_of(&found, index, looks);
    }
    let places = looks
        .iter()
        .filter_map(|look| find_fragment(&text.chars, &needle.text, *look, 0).map(|at| fragment(index, *look, at)));
    places.collect()
}

/// The styles of each stretch, where stretches overlap those of all.
pub fn merge(looks: impl IntoIterator<Item = Look>) -> Vec<Look> {
    let mut events: BTreeMap<usize, Vec<(Styles, i32)>> = BTreeMap::new();
    for look in looks.into_iter().filter(|l| l.start < l.end && !l.styles.is_empty()) {
        events.entry(look.start).or_default().push((look.styles, 1));
        events.entry(look.end).or_default().push((look.styles, -1));
    }
    let mut counts = [0; Styles::ALL.len()];
    let mut out: Vec<Look> = Vec::new();
    let mut before = 0;
    for (at, changes) in events {
        let active = Styles::ALL.iter().zip(&counts).filter(|(_, n)| **n > 0);
        let styles = active.fold(Styles::NONE, |all, ((style, _), _)| all.with(*style));
        if !styles.is_empty() {
            match out.last_mut() {
                Some(last) if last.end == before && last.styles == styles => last.end = at,
                _ => out.push(Look { start: before, end: at, styles }),
            }
        }
        for (styles, change) in changes {
            for ((style, _), count) in Styles::ALL.iter().zip(&mut counts) {
                *count += if styles.has(*style) { change } else { 0 };
            }
        }
        before = at;
    }
    out
}

pub fn looks(matches: &[Match]) -> Vec<Look> {
    merge(matches.iter().map(Match::look))
}

/// Raised and lowered characters, without those that are both. What was
/// found with its line counts more than what was found alone.
pub fn settle(matches: &[Match], lines: &[StyledLine]) -> Vec<Look> {
    let is_same = |a: &Match, b: &Match| {
        let (x, y) = (&lines[a.line], &lines[b.line]);
        (a.from, a.start, a.end) == (b.from, b.start, b.end)
            && (x.needle.source, &x.needle.text, x.bbox) == (y.needle.source, &y.needle.text, y.bbox)
    };
    let mut unique: Vec<Match> = Vec::new();
    for found in matches.iter().filter(|m| m.start < m.end) {
        match unique.iter_mut().find(|m| is_same(m, found)) {
            Some(known) => known.is_fragment &= found.is_fragment,
            None => unique.push(*found),
        }
    }
    let ends: BTreeSet<usize> = unique.iter().flat_map(|m| [m.start, m.end]).collect();
    let ends: Vec<usize> = ends.into_iter().collect();
    let scripts = Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT);
    let mut out = Vec::new();
    for pair in ends.windows(2) {
        let active = || unique.iter().filter(|m| m.start <= pair[0] && pair[1] <= m.end);
        let has_whole = active().any(|m| !m.is_fragment);
        let strongest = active().filter(|m| !m.is_fragment || !has_whole);
        let styles = strongest.fold(Styles::NONE, |all, m| all.with(m.from.styles.and(scripts)));
        if styles == Styles::SUPERSCRIPT || styles == Styles::SUBSCRIPT {
            out.push(Look { start: pair[0], end: pair[1], styles });
        }
    }
    merge(out)
}

/// Linked characters.
#[derive(Clone, Debug, PartialEq)]
pub struct Linked {
    pub start: usize,
    pub end: usize,
    pub target: Arc<str>,
    pub source: i64,
}

/// Whether a link goes on over the hyphen at the end of the line.
fn link_continues(line: &LinkLine, length: usize, next: Option<&LinkLine>) -> bool {
    let tail = || line.ranges.iter().filter(|(start, end, _)| start < end && *end == length).map(|r| &r.2);
    next.is_some_and(|next| {
        next.ranges.iter().filter(|(start, end, _)| *start == 0 && *end > 0).any(|r| tail().any(|t| *t == r.2))
    })
}

fn merge_links(found: Vec<Linked>) -> Vec<Linked> {
    let ends: BTreeSet<usize> = found.iter().filter(|l| l.start < l.end).flat_map(|l| [l.start, l.end]).collect();
    let ends: Vec<usize> = ends.into_iter().collect();
    let mut out: Vec<Linked> = Vec::new();
    for pair in ends.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        let mut active = found.iter().filter(|l| l.start < end && l.end > start && !l.target.is_empty());
        let Some(first) = active.next() else { continue };
        let mut source = first.source;
        let mut is_single = true;
        for other in active {
            is_single &= other.target == first.target;
            source = source.min(other.source);
        }
        if !is_single {
            continue;
        }
        match out.last_mut() {
            Some(last) if last.end == start && last.target == first.target && last.source == source => last.end = end,
            _ => out.push(Linked { start, end, target: first.target.clone(), source }),
        }
    }
    out
}

pub fn links(text: &Projection, lines: &[&LinkLine]) -> Vec<Linked> {
    let needles: Vec<Needle> = lines.iter().map(|l| Needle::new(&l.text, l.source)).collect();
    let mut out = Vec::new();
    let mut cursor = 0;
    for (index, (line, needle)) in lines.iter().zip(&needles).enumerate() {
        let linked = |start: usize, end: usize, target: &Arc<str>| Linked {
            start,
            end,
            target: target.clone(),
            source: line.source,
        };
        if let Some(at) = find(&text.chars, &needle.text, cursor) {
            out.extend(line.ranges.iter().map(|(start, end, target)| linked(at + start, at + end, target)));
            cursor = at + needle.text.len();
            continue;
        }
        let without_hyphen = || {
            let goes_on = link_continues(line, needle.text.len(), lines.get(index + 1).copied());
            goes_on.then(|| without_hyphen(&text.chars, needle, needles.get(index + 1), cursor)).flatten()
        };
        if let Some(found) = across_formulas(&needle.text, text, cursor).or_else(without_hyphen) {
            for (start, end, target) in &line.ranges {
                out.extend(runs(*start..*end, &found.map).into_iter().map(|r| linked(r.2, r.3, target)));
            }
            cursor = found.end;
            continue;
        }
        for (start, end, target) in &line.ranges {
            let (places, sides) = by_context(&text.chars, &needle.text, *start..*end, cursor);
            let at = match places[..] {
                [(_, only)] => Some(only),
                _ => single_best(&places).filter(|(score, _)| *score > 0 && *score == sides).map(|(_, at)| at),
            };
            if let Some(at) = at {
                out.push(linked(at, at + end - start, target));
                cursor = at + end - start;
            }
        }
    }
    merge_links(out)
}

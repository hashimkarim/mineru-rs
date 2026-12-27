//! Puts what lines say about their text into the text of the blocks: spaces,
//! links, styles, raised and lowered characters, and formulas. The port of
//! `inline/{materialize,spacing}.py`.

mod matching;

use blocks::block::Content;
use blocks::span::{self, Span, Styles};

use crate::evidence::{self, LinkLine, SpacingLine, StyleLine};
use crate::geom::{self, BBox, Size};
use crate::model::Kind;
use crate::output::Output;
use crate::pipeline::Evidence;
use crate::scripts::{Script, ScriptLine};
use matching::{Linked, Look, Match, Needle, Projection, StyledLine};

/// Blocks of running text.
fn is_prose(kind: Kind) -> bool {
    use Kind::*;
    match kind {
        Text | RefText | DocTitle | ParagraphTitle | List | Index | Header | Footer | PageNumber | AsideText
        | PageFootnote | Caption | Footnote => true,
        Image | Chart | Table | Equation | Code | ImageCaption => false,
    }
}

/// The styles that blocks of a kind may show.
fn allowed(kind: Kind) -> Styles {
    let always = Styles::STRIKETHROUGH.with(Styles::SUPERSCRIPT).with(Styles::SUBSCRIPT);
    match kind {
        Kind::Text => always.with(Styles::BOLD).with(Styles::UNDERLINE),
        Kind::Index => always.with(Styles::BOLD),
        _ => always,
    }
}

fn styles_of(mask: u8) -> Styles {
    let all = [
        (evidence::BOLD, Styles::BOLD),
        (evidence::UNDERLINE, Styles::UNDERLINE),
        (evidence::STRIKEOUT, Styles::STRIKETHROUGH),
    ];
    all.iter().filter(|(bit, _)| mask & bit != 0).fold(Styles::NONE, |all, (_, style)| all.with(*style))
}

/// A block as the lines see it.
struct Target<'a> {
    index: usize,
    kind: Kind,
    bbox: BBox,
    content: &'a str,
    math: Vec<BBox>,
}

fn on_page(bbox: &BBox, size: Size) -> Option<BBox> {
    let bbox = geom::coerce(*bbox)?;
    let is_share = bbox.iter().all(|v| (0.0..=1.0).contains(v));
    let scaled = [bbox[0] * size[0], bbox[1] * size[1], bbox[2] * size[0], bbox[3] * size[1]];
    Some(if is_share { scaled } else { bbox })
}

fn targets(blocks: &[Output], size: Size) -> Vec<Target<'_>> {
    let mut out = Vec::new();
    for (index, block) in blocks.iter().enumerate().filter(|(_, b)| is_prose(b.kind)) {
        if let (Some(bbox), Content::Plain(content)) = (on_page(&block.bbox, size), &block.content) {
            let math = block.math.iter().filter_map(|b| on_page(b, size)).collect();
            out.push(Target { index, kind: block.kind, bbox, content, math });
        }
    }
    out
}

fn has_center(outer: &BBox, inner: &BBox) -> bool {
    let (x, y) = ((inner[0] + inner[2]) / 2.0, (inner[1] + inner[3]) / 2.0);
    outer[0] <= x && x <= outer[2] && outer[1] <= y && y <= outer[3]
}

/// How well a line fits into a block, or `None` if it is not in it.
fn fit(line: &BBox, block: &BBox) -> Option<[f64; 3]> {
    let width = (line[2].min(block[2]) - line[0].max(block[0])).max(0.0);
    let height = (line[3].min(block[3]) - line[1].max(block[1])).max(0.0);
    let share = width * height / ((line[2] - line[0]) * (line[3] - line[1])).max(0.01);
    let is_inside = has_center(block, line);
    let area = (block[2] - block[0]) * (block[3] - block[1]);
    (is_inside || share >= 0.5).then_some([f64::from(u8::from(is_inside)), share, -area])
}

/// The first of the targets that a line fits best.
fn best<'a>(line: &BBox, targets: impl IntoIterator<Item = (usize, &'a Target<'a>)>) -> Option<usize> {
    let fits = targets.into_iter().filter_map(|(at, target)| Some((at, fit(line, &target.bbox)?)));
    fits.reduce(|a, b| if b.1 > a.1 { b } else { a }).map(|(at, _)| at)
}

/// The lines of each target, by the place of `bbox` and `source`.
fn assign<'a, T>(lines: &'a [T], targets: &[Target], place: impl Fn(&T) -> (BBox, i64)) -> Vec<Vec<&'a T>> {
    let mut out: Vec<Vec<&T>> = targets.iter().map(|_| Vec::new()).collect();
    for line in lines {
        if let Some(at) = best(&place(line).0, targets.iter().enumerate()) {
            out[at].push(line);
        }
    }
    for lines in &mut out {
        lines.sort_by(|a, b| {
            let (a, b) = (place(a), place(b));
            a.1.cmp(&b.1).then_with(|| geom::by_top(&a.0, &b.0))
        });
    }
    out
}

/// Adds spaces that the text lacks and drops those that do not belong.
fn with_spacing(content: &str, lines: &[&SpacingLine]) -> String {
    let text = Projection::new(content);
    let needles: Vec<Needle> = lines.iter().map(|l| Needle::new(&l.text, l.source)).collect();
    // Where spaces go: a range that is replaced, and whether by a space.
    let mut edits = std::collections::BTreeSet::new();
    let mut cursor = 0;
    for (index, (line, needle)) in lines.iter().zip(&needles).enumerate() {
        let start = match matching::find(&text.chars, &needle.text, cursor) {
            Some(start) => {
                cursor = start + needle.text.len();
                start
            }
            None => match matching::without_hyphen(&text.chars, needle, needles.get(index + 1), cursor) {
                Some(found) => {
                    cursor = found.end;
                    found.start
                }
                None => continue,
            },
        };
        let between = |boundary: &usize| {
            let at = start + boundary;
            (at > 0 && at < text.chars.len() && !text.gap[at]).then(|| (text.at[at - 1] + 1, text.at[at]))
        };
        let missing = line.missing.iter().filter_map(between).filter(|(end, start)| end == start);
        edits.extend(missing.map(|(_, start)| (start, start, true)));
        // Letters of one ligature stand at the same place.
        let surplus = line.surplus.iter().filter_map(between).filter(|(end, start)| end < start);
        edits.extend(surplus.filter(|(a, b)| text.raw[*a..*b] == [' ']).map(|(a, b)| (a, b, false)));
    }
    let mut out = String::with_capacity(content.len() + edits.len());
    let mut cursor = 0;
    for (start, end, is_space) in edits {
        out.extend(&text.raw[cursor.min(start)..start]);
        out.extend(is_space.then_some(' '));
        cursor = end;
    }
    out.extend(&text.raw[cursor..]);
    out
}

/// A stretch of the raw text of a block.
#[derive(Clone, Debug, PartialEq)]
struct Stretch<T> {
    start: usize,
    end: usize,
    value: T,
    source: i64,
}

fn link_stretches(text: &Projection, links: &[Linked]) -> Vec<Stretch<std::sync::Arc<str>>> {
    let mut found = Vec::new();
    for link in links {
        let mut first = true;
        for at in link.start..link.end {
            let raw = text.at[at];
            let new = |start| Stretch { start, end: raw + 1, value: link.target.clone(), source: link.source };
            match found.last_mut() {
                Some(Stretch { end, .. }) if !first && !text.gap[at] && (raw < *end || text.is_blank(*end..raw)) => {
                    *end = (*end).max(raw + 1);
                }
                _ => found.push(new(raw)),
            }
            first = false;
        }
    }
    found.sort_by(|a, b| (a.start, a.end, a.source, &a.value).cmp(&(b.start, b.end, b.source, &b.value)));
    // A link goes on in the next line over a hyphen or a comma.
    let is_boundary = |gap: &[char]| {
        let gap: String = gap.iter().collect();
        !gap.contains("\\(") && !gap.contains("\\)") && !soup::unescape(&gap).chars().any(pyext::is_alnum)
    };
    let mut out: Vec<Stretch<_>> = Vec::new();
    for link in found {
        match out.last_mut() {
            Some(last)
                if last.value == link.value
                    && link.source == last.source + 1
                    && link.start >= last.end
                    && is_boundary(&text.raw[last.end..link.start]) =>
            {
                (last.end, last.source) = (link.end, link.source);
            }
            _ => out.push(link),
        }
    }
    out
}

/// Stretches with the same look that touch or have only spaces between them become one.
fn merge_styles(text: &Projection, mut found: Vec<Stretch<Styles>>) -> Vec<Stretch<Styles>> {
    found.sort_by(|a, b| (a.start, a.end).cmp(&(b.start, b.end)).then_with(|| a.value.names().cmp(b.value.names())));
    let mut out: Vec<Stretch<Styles>> = Vec::new();
    for stretch in found {
        match out.last_mut() {
            Some(last)
                if last.value == stretch.value
                    && (stretch.start <= last.end || text.is_blank(last.end..stretch.start)) =>
            {
                last.end = last.end.max(stretch.end);
            }
            _ => out.push(stretch),
        }
    }
    out
}

fn style_stretches(text: &Projection, looks: &[Look]) -> Vec<Stretch<Styles>> {
    let mut found: Vec<Stretch<Styles>> = Vec::new();
    for look in looks {
        let mut first = true;
        for raw in &text.at[look.start..look.end] {
            match found.last_mut() {
                Some(last) if !first && (*raw < last.end || text.is_blank(last.end..*raw)) => {
                    last.end = last.end.max(raw + 1);
                }
                _ => found.push(Stretch { start: *raw, end: raw + 1, value: look.styles, source: 0 }),
            }
            first = false;
        }
    }
    merge_styles(text, found)
}

fn styled_lines(lines: &[&StyleLine], kind: Kind) -> Vec<StyledLine> {
    let look = |(start, end, mask): &(usize, usize, u8)| {
        let styles = styles_of(*mask).and(allowed(kind));
        (!styles.is_empty()).then_some(Look { start: *start, end: *end, styles })
    };
    let line = |l: &&StyleLine| StyledLine {
        bbox: l.bbox,
        needle: Needle::new(&l.text, l.source),
        looks: l.ranges.iter().filter_map(look).collect(),
    };
    lines.iter().map(line).collect()
}

fn look_of(script: &Script) -> Look {
    let styles = if script.is_raised { Styles::SUPERSCRIPT } else { Styles::SUBSCRIPT };
    Look { start: script.start, end: script.end, styles }
}

/// The scripts of each target: those of the lines in it, and those that
/// are found only in the text of another block that they stand in.
fn assign_scripts(lines: &[ScriptLine], targets: &[Target], texts: &[Projection]) -> Vec<Vec<ScriptLine>> {
    let owners: Vec<Option<usize>> = lines.iter().map(|l| best(&l.bbox, targets.iter().enumerate())).collect();
    let mut out: Vec<Vec<ScriptLine>> = targets.iter().map(|_| Vec::new()).collect();
    for (line, owner) in lines.iter().zip(&owners) {
        out[..].get_mut(owner.unwrap_or(usize::MAX)).into_iter().for_each(|own| own.push(line.clone()));
    }
    for (line, owner) in lines.iter().zip(&owners) {
        let needle = Needle::new(&line.text, line.source);
        let mut extra: Vec<(usize, Vec<Script>)> = Vec::new();
        for script in &line.scripts {
            let is_found = |at: usize| {
                let found = matching::anywhere(&texts[at], 0, &needle, &[look_of(script)], None);
                found.iter().any(|m| !matching::looks(std::slice::from_ref(m)).is_empty())
            };
            if owner.is_some_and(is_found) {
                continue;
            }
            let others = targets.iter().enumerate().filter(|(at, target)| {
                Some(*at) != *owner && fit(&script.bbox, &target.bbox).is_some() && is_found(*at)
            });
            if let Some(at) = best(&script.bbox, others) {
                match extra.iter_mut().find(|(other, _)| *other == at) {
                    Some((_, scripts)) => scripts.push(script.clone()),
                    None => extra.push((at, vec![script.clone()])),
                }
            }
        }
        for (at, scripts) in extra {
            out[at].push(ScriptLine { scripts, ..line.clone() });
        }
    }
    out
}

fn script_looks(text: &Projection, target: &Target, lines: Vec<ScriptLine>) -> Vec<Look> {
    let is_in_math = |s: &Script| !s.is_in_formula && target.math.iter().any(|region| has_center(region, &s.bbox));
    let mut lines: Vec<StyledLine> = lines
        .iter()
        .map(|line| StyledLine {
            bbox: line.bbox,
            needle: Needle::new(&line.text, line.source),
            looks: line.scripts.iter().filter(|s| !is_in_math(s)).map(look_of).collect(),
        })
        .collect();
    let key = |l: &StyledLine| -> Vec<(usize, usize, bool)> {
        l.looks.iter().map(|k| (k.start, k.end, k.styles == Styles::SUPERSCRIPT)).collect()
    };
    lines.sort_by(|a, b| {
        let by_place = a.needle.source.cmp(&b.needle.source).then_with(|| geom::by_top(&a.bbox, &b.bbox));
        by_place.then_with(|| a.needle.text.cmp(&b.needle.text)).then_with(|| key(a).cmp(&key(b)))
    });
    let mut matches: Vec<Match> = matching::in_order(text, &lines);
    for (index, line) in lines.iter().enumerate() {
        let next = lines.get(index + 1).map(|l| &l.needle);
        matches.extend(matching::anywhere(text, index, &line.needle, &line.looks, next));
    }
    matching::settle(&matches, &lines)
}

/// Where `\(…\)` stands in the text.
fn formulas(raw: &[char]) -> Vec<(usize, usize)> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(start) = matching::find(raw, &['\\', '('], at) {
        let Some(end) = matching::find(raw, &['\\', ')'], start + 2) else { break };
        out.push((start, end + 2));
        at = end + 2;
    }
    out
}

fn push_text(out: &mut Vec<Span>, text: &str, styles: Styles) {
    let core = pyext::strip(text);
    if core.is_empty() {
        return span::push_text(out, text, styles);
    }
    let blank = |text: &str| text.len();
    let (left, right) = (blank(text) - blank(pyext::lstrip(text)), blank(pyext::rstrip(text)));
    span::push_text(out, &text[..left], Styles::NONE);
    span::push_text(out, core, styles);
    span::push_text(out, &text[right..], Styles::NONE);
}

fn spans(text: &Projection, links: &[Stretch<std::sync::Arc<str>>], styles: &[Stretch<Styles>]) -> Vec<Span> {
    let formulas = formulas(&text.raw);
    let mut ends = std::collections::BTreeSet::from([0, text.raw.len()]);
    ends.extend(links.iter().flat_map(|s| [s.start, s.end]));
    ends.extend(styles.iter().flat_map(|s| [s.start, s.end]));
    ends.extend(formulas.iter().flat_map(|s| [s.0, s.1]));
    let ends: Vec<usize> = ends.into_iter().collect();
    let mut out: Vec<Span> = Vec::new();
    for pair in ends.windows(2) {
        let (start, end) = (pair[0], pair[1]);
        if formulas.contains(&(start, end)) {
            let latex: String = text.raw[start + 2..end - 2].iter().collect();
            span::push_equation(&mut out, &latex);
            continue;
        }
        let part: String = text.raw[start..end].iter().collect();
        let here = styles.iter().filter(|s| s.start <= start && end <= s.end);
        let mut look = here.fold(Styles::NONE, |all, s| all.with(s.value));
        let scripts = Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT);
        if look.has(scripts) {
            look = look.without(scripts);
        }
        let Some(link) = links.iter().find(|l| l.start <= start && end <= l.end) else {
            push_text(&mut out, &part, look);
            continue;
        };
        let mut children = Vec::new();
        span::push_text(&mut children, &part, look.without(Styles::UNDERLINE));
        match out.last_mut() {
            Some(Span::Link { url, content }) if **url == *link.value => span::extend(content, children),
            _ => span::push_link(&mut out, children, &link.value),
        }
    }
    span::normalize(out)
}

/// Turns the plain text of a page's blocks into pieces with their styles
/// and links.
pub fn apply(blocks: &mut [Output], evidence: &Evidence, scripts: &[ScriptLine], size: Size) {
    let targets_of = targets(blocks, size);
    let by_target = assign(&evidence.spacing, &targets_of, |l: &SpacingLine| (l.bbox, l.source));
    let spaced = targets_of.iter().zip(&by_target).filter(|(_, lines)| !lines.is_empty());
    let spaced: Vec<_> = spaced.map(|(t, lines)| (t.index, with_spacing(t.content, lines))).collect();
    for (index, content) in spaced {
        blocks[index].content = Content::Plain(content);
    }
    let targets = targets(blocks, size);
    let texts: Vec<Projection> = targets.iter().map(|t| Projection::new(t.content)).collect();
    let links = assign(&evidence.links, &targets, |l: &LinkLine| (l.bbox, l.source));
    let styles = assign(&evidence.styles, &targets, |l: &StyleLine| (l.bbox, l.source));
    let scripts = assign_scripts(scripts, &targets, &texts);
    let mut done = Vec::new();
    for (((target, text), (links, styles)), scripts) in
        targets.iter().zip(&texts).zip(links.iter().zip(&styles)).zip(scripts)
    {
        let links = link_stretches(text, &matching::links(text, links));
        let lines = styled_lines(styles, target.kind);
        let mut looks = Vec::new();
        if lines.iter().any(|l| !l.looks.is_empty()) {
            looks = style_stretches(text, &matching::looks(&matching::in_order(text, &lines)));
        }
        if !scripts.is_empty() {
            let raised = style_stretches(text, &script_looks(text, target, scripts));
            if !raised.is_empty() {
                looks.extend(raised);
                looks = merge_styles(text, looks);
            }
        }
        done.push((target.index, spans(text, &links, &looks)));
    }
    for (index, spans) in done {
        blocks[index].content = Content::Spans(spans);
    }
    // Text without a usable place has no styles, but formulas.
    for block in blocks.iter_mut().filter(|b| is_prose(b.kind)) {
        if let Content::Plain(content) = &block.content {
            block.content = Content::Spans(spans(&Projection::new(content), &[], &[]));
        }
    }
}

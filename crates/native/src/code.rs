//! Program code: on a coloured panel, between rules or below the heading of
//! an algorithm. The port of `code_blocks.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use docvortex_core::rule_graphics;
use pdfdoc::paths::PathInfo;
use pyext::re;

use crate::block::Block;
use crate::geom::{self, BBox, Size, median};
use crate::layout::Layout;
use crate::lines::{measure, normalize_run, sanitize, text_of};
use crate::model::{Char, Id, Kind, Line};
use crate::source::Source;
use crate::spatial;

/// Splits "1. body" where the number stands beside a panel with code and the
/// rest in it.
pub fn split_panel_numbers(lines: Vec<Line>, paths: &[PathInfo], size: Size) -> Vec<Line> {
    let [width, height] = size;
    let marker = re!(r"^\s*([0-9]{1,3}[.)])\s+(\S.*?)\s*\Z");
    let is_marked =
        |line: &Line| line.is_upright() && line.text.starts_with(pyext::is_digit) && marker.is_match(&line.text);
    if !lines.iter().any(is_marked) {
        return lines;
    }
    let is_panel = |path: &&PathInfo| {
        path.form_depth == 0
            && path.rectangles.contains(&path.bbox)
            && is_coloured(path)
            && geom::width(&path.bbox) >= 0.5 * width
            && 0.008 * height <= geom::height(&path.bbox)
            && geom::area(&path.bbox) < 0.8 * width * height
    };
    let panels: Vec<BBox> = paths.iter().filter(is_panel).map(|path| path.bbox).collect();
    if panels.is_empty() {
        return lines;
    }
    let mut next = lines.iter().map(|line| line.source).max().unwrap_or(0) + 1;
    let mut splits: HashMap<i64, [Line; 2]> = HashMap::new();
    for (at, line) in lines.iter().enumerate().filter(|(_, line)| is_marked(line)) {
        let em = line.height.max(1.0);
        let is_beside = |b: &&BBox| {
            line.bbox[0] < b[0] && b[0] < line.bbox[2] && line.bbox[2] <= b[2] && (line.bbox[1] - b[1]).abs() < em
        };
        let mut beside = panels.iter().filter(is_beside);
        let (Some(panel), None, Some(found)) = (beside.next(), beside.next(), marker.captures(&line.text)) else {
            continue;
        };
        let texts = [1, 2].map(|i| found.get(i).map_or("", |m| m.as_str()));
        let Some(parts) = split_at_panel(line, texts, panel, size, next) else { continue };
        let inside: Vec<&Line> = (lines.iter().enumerate())
            .filter(|(i, other)| *i != at && other.is_upright() && geom::share_in(&other.bbox, panel) >= 0.8)
            .map(|(_, other)| other)
            .collect();
        let ends = |line: &&&Line| re!(r"[;{}]\s*$|^\s*(?:def|class|if|for|while)\b.*:\s*$").is_match(&line.text);
        if inside.len() < 3
            || inside.iter().any(|other| other.bbox[1] < parts[1].bbox[1])
            || inside.iter().filter(ends).count() < 2
        {
            continue;
        }
        let members: Vec<&Line> = std::iter::once(&parts[1]).chain(inside).collect();
        let support = Monospace::of(&members);
        if support.share >= 0.8 && support.is_stable() && has_grid(&members, panel, support.cell()) {
            splits.insert(line.source, parts);
            next += 1;
        }
    }
    let split = |line: Line| match splits.remove(&line.source) {
        Some(parts) => parts.into_iter().collect(),
        None => vec![line],
    };
    lines.into_iter().flat_map(split).collect()
}

fn split_at_panel(line: &Line, texts: [&str; 2], panel: &BBox, size: Size, source: i64) -> Option<[Line; 2]> {
    let mut sides: [Vec<(Arc<Char>, Option<BBox>)>; 2] = Default::default();
    for c in &line.chars {
        let is_right = !sides[1].is_empty();
        match geom::coerce(c.bbox) {
            None if c.has_text() => return None,
            None => sides[usize::from(is_right)].push((c.clone(), None)),
            Some(b) if b[2] <= panel[0] && !is_right => sides[0].push((c.clone(), Some(b))),
            Some(b) if b[0] >= panel[0] && b[2] <= panel[2] => sides[1].push((c.clone(), Some(b))),
            Some(_) => return None,
        }
    }
    let part = |index: usize| {
        let bbox = geom::hull(sides[index].iter().filter_map(|(_, b)| b.as_ref()))?;
        let chars: Vec<Arc<Char>> = sides[index].iter().map(|(c, _)| c.clone()).collect();
        if normalize_run(&text_of(&chars)) != texts[index] {
            return None;
        }
        let mut part = Line::new(texts[index].to_string(), bbox, line.angle);
        part.source = if index == 0 { line.source } else { source };
        part.chars = chars;
        part.row = line.row;
        part.run = line.run + index as i64;
        part.split_from_row = true;
        part.keeps_split = true;
        measure(&mut part, size);
        Some(part)
    };
    Some([part(0)?, part(1)?])
}

/// Filled with something that is neither transparent nor nearly white.
pub fn is_coloured(path: &PathInfo) -> bool {
    path.filled && has_colour(path)
}

pub fn has_colour(path: &PathInfo) -> bool {
    path.fill.is_some_and(|[r, g, b, a]| a > 0 && [r, g, b].iter().any(|v| 255 - i64::from(*v) >= 5))
}

fn looks_monospaced(name: &str) -> bool {
    let name = pyext::casefold(&name.replace(['-', '_'], ""));
    ["mono", "courier", "consolas", "menlo", "typewriter", "fixed", "code"].iter().any(|hint| name.contains(hint))
}

/// How much of some lines is in a font with letters of one width.
pub struct Monospace {
    pub share: f64,
    /// The widths of ordinary and of wide characters.
    pub widths: [Vec<f64>; 2],
}

/// The number of characters of a line, estimated if it has none.
fn char_count(line: &Line) -> f64 {
    let count = line.chars.iter().filter(|c| c.has_text()).count();
    if count > 0 {
        return count as f64;
    }
    let width = geom::width(&line.bbox).max(0.1);
    (width / line.glyph_width.filter(|w| *w != 0.0).unwrap_or(width).max(0.1)).max(1.0)
}

impl Monospace {
    pub fn of(lines: &[&Line]) -> Self {
        let (mut supported, mut total) = (0.0, 0.0);
        let mut widths: [Vec<f64>; 2] = Default::default();
        let mut known: HashMap<usize, bool> = HashMap::new();
        let is_line_mono = |line: &Line| line.font.as_ref().is_some_and(|f| looks_monospaced(&f.name));
        for line in lines {
            let is_mono = is_line_mono(line);
            for c in line.chars.iter().filter(|c| c.has_text()) {
                total += 1.0;
                if is_mono || *known.entry(c.font.id).or_insert_with(|| looks_monospaced(c.font.name())) {
                    supported += 1.0;
                }
                let width = geom::width(&c.bbox);
                if width.is_finite() && width > 0.1 {
                    widths[usize::from(c.text.chars().next().is_some_and(pyext::is_wide))].push(width);
                }
            }
        }
        if total > 0.0 {
            return Self { share: supported / total, widths };
        }
        let all: f64 = lines.iter().map(|line| char_count(line)).sum();
        if all <= 0.0 {
            return Self { share: 0.0, widths };
        }
        let mono: f64 = lines.iter().filter(|line| is_line_mono(line)).map(|line| char_count(line)).sum();
        widths[0].extend(lines.iter().filter_map(|line| line.glyph_width).filter(|w| *w > 0.0));
        Self { share: mono / all, widths }
    }

    /// Whether the characters really have one width.
    pub fn is_stable(&self) -> bool {
        if self.widths.iter().map(Vec::len).sum::<usize>() < 3 {
            return false;
        }
        let mut medians = [None; 2];
        for (group, slot) in self.widths.iter().zip(&mut medians) {
            if group.is_empty() {
                continue;
            }
            let middle = median(group.iter().copied());
            if median(group.iter().map(|v| (v - middle).abs())) / middle.max(0.1) > 0.2 {
                return false;
            }
            *slot = Some(middle);
        }
        match medians {
            [Some(narrow), Some(wide)] => (1.25..=2.25).contains(&(wide / narrow)),
            _ => true,
        }
    }

    pub fn cell(&self) -> f64 {
        median(self.widths.iter().flatten().copied())
    }
}

fn pitch(gaps: &[f64]) -> f64 {
    let mut sorted = gaps.to_vec();
    sorted.sort_by(|a, b| geom::order(*a, *b));
    sorted.truncate((0.6 * gaps.len() as f64).ceil() as usize);
    median(sorted)
}

/// Whether lines start at multiples of the width of a character, and rows
/// stand at multiples of one distance.
fn has_grid(lines: &[&Line], panel: &BBox, cell: f64) -> bool {
    let mut sorted = lines.to_vec();
    sorted.sort_by(|a, b| {
        geom::order(geom::center_y(&a.bbox), geom::center_y(&b.bbox)).then_with(|| geom::order(a.bbox[0], b.bbox[0]))
    });
    let shares_row = |a: &BBox, b: &BBox| a[3].min(b[3]) - a[1].max(b[1]) >= 0.5 * geom::height(a).min(geom::height(b));
    let mut rows: Vec<Vec<BBox>> = Vec::new();
    for line in sorted {
        match rows.iter_mut().find(|row| row.iter().any(|b| shares_row(b, &line.bbox))) {
            Some(row) => row.push(line.bbox),
            None => rows.push(vec![line.bbox]),
        }
    }
    if rows.is_empty() {
        return false;
    }
    let off = |v: f64| (v - pyext::round0(v)).abs() <= 0.35;
    let fitting = lines.iter().filter(|line| off((line.bbox[0] - panel[0]) / cell.max(0.1))).count();
    if (fitting as f64) / (lines.len() as f64) < 0.8 {
        return false;
    }
    if rows.len() == 1 {
        return true;
    }
    let mut tops: Vec<f64> = rows.iter().filter_map(|row| geom::smallest(row.iter().map(|b| b[1]))).collect();
    tops.sort_by(|a, b| geom::order(*a, *b));
    let gaps: Vec<f64> = tops.windows(2).map(|w| w[1] - w[0]).filter(|gap| *gap > 0.0).collect();
    let base = pitch(&gaps);
    !gaps.is_empty() && base > 0.0 && gaps.iter().all(|gap| off(gap / base))
}

struct Candidate {
    bbox: BBox,
    angle: i32,
    /// The numbers of the lines in the page.
    sources: BTreeSet<i64>,
}

fn sources(lines: &[&Line]) -> BTreeSet<i64> {
    lines.iter().map(|line| line.source).collect()
}

/// Keeps the smaller of candidates that overlap; sorts them from the top.
fn choose(mut found: Vec<Candidate>, limit: f64) -> Vec<Candidate> {
    found.sort_by(|a, b| geom::order(geom::area(&a.bbox), geom::area(&b.bbox)));
    let mut kept: Vec<Candidate> = Vec::new();
    for candidate in found {
        if !kept.iter().any(|other| geom::share_of_smaller(&candidate.bbox, &other.bbox) >= limit) {
            kept.push(candidate);
        }
    }
    kept.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    kept
}

/// The blocks and the numbers of their lines.
pub type Found = (Vec<Block>, BTreeSet<i64>);

/// Code on coloured panels. `marginal` are lines that were taken for running
/// heads.
pub fn on_panels(source: &Source, excluded: &[BBox], claimed: &BTreeSet<i64>, marginal: &[Id]) -> Found {
    let mut candidates = panels(source, excluded, claimed);
    let mut lines = source.lines();
    if !candidates.is_empty() {
        let marginal = source.lines.view(marginal);
        lines.extend(recover_marginal(&lines, &mut candidates, &marginal, claimed));
    }
    build(&lines, &candidates)
}

fn recover_marginal<'a>(
    lines: &[&Line],
    candidates: &mut [Candidate],
    marginal: &[&'a Line],
    claimed: &BTreeSet<i64>,
) -> Vec<&'a Line> {
    let mut recovered = Vec::new();
    let centers: HashMap<i64, BBox> = lines.iter().map(|line| (line.source, line.bbox)).collect();
    for line in marginal {
        if !line.is_upright()
            || !matches!(line.kind, Some(Kind::Header | Kind::Footer))
            || claimed.contains(&line.source)
        {
            continue;
        }
        let mut owners = candidates.iter_mut().filter(|c| c.angle == 0 && geom::share_in(&line.bbox, &c.bbox) >= 0.98);
        let (Some(owner), None) = (owners.next(), owners.next()) else { continue };
        if Monospace::of(&[line]).share < 0.8 {
            continue;
        }
        let em = geom::height(&line.bbox).max(1.0);
        let is_near = |other: &BBox| {
            let gap = (geom::center_y(other) - geom::center_y(&line.bbox)).abs();
            (other[0] - line.bbox[0]).abs() <= 3.0 * em && 0.6 * em <= gap && gap <= 2.3 * em
        };
        if owner.sources.iter().filter_map(|source| centers.get(source)).any(is_near) {
            owner.sources.insert(line.source);
            recovered.push(*line);
        }
    }
    recovered
}

/// Code between two rules, and algorithms below their heading.
pub fn between_rules(source: &mut Source, excluded: &[BBox], claimed: &BTreeSet<i64>) -> Found {
    let mut candidates = ruled(source, excluded, claimed);
    let mut barriers = excluded.to_vec();
    barriers.extend(candidates.iter().map(|c| c.bbox));
    candidates.extend(algorithms(source, &barriers, claimed));
    build(&source.lines(), &candidates)
}

fn algorithms(source: &Source, excluded: &[BBox], claimed: &BTreeSet<i64>) -> Vec<Candidate> {
    let lines = source.lines();
    let heading = re!(r"(?i)^\s*(?:algorithm|算法)\s*\d+[.:\s]");
    let control =
        re!(r"(?i)^\s*(?:\d+\s*[:.]\s*)?(?:if|else|end|for|while|input|output|return|repeat|until|require|ensure)\b");
    let headings: Vec<&&Line> = lines.iter().filter(|l| l.is_upright() && heading.is_match(&l.text)).collect();
    if headings.is_empty() {
        return Vec::new();
    }
    let layout = Layout::new(&source.lines, &source.ids, source.size, 0, excluded);
    let mut out = Vec::new();
    for head in headings {
        let top = head.bbox;
        let Some((left, right)) = layout.corridor(&top) else { continue };
        let em = head.height.max(1.0);
        let is_available = |line: &&&Line| {
            let x = geom::center_x(&line.bbox);
            line.is_upright()
                && !claimed.contains(&line.source)
                && left <= x
                && x < right
                && line.bbox[1] >= top[1]
                && !std::ptr::eq(**line, *head)
        };
        let mut available: Vec<&Line> = lines.iter().filter(is_available).copied().collect();
        available.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
        let starts = |line: &&Line| control.is_match(&line.text) && line.bbox[1] - top[3] < 5.0 * em;
        let Some(start) = available.iter().position(starts) else { continue };
        let mut members: Vec<&Line> = Vec::new();
        let mut bottom = available[start].bbox[3];
        for line in &available[start..] {
            let is_heading =
                re!(r"^\s*\d+(?:\.\d+)*[.]?\s+[A-Z]").is_match(&line.text) && !control.is_match(&line.text);
            if line.bbox[1] - bottom > 1.5 * em
                || is_heading
                || excluded.iter().any(|b| geom::share_of_smaller(&line.bbox, b) >= 0.5)
            {
                break;
            }
            members.push(line);
            bottom = bottom.max(line.bbox[3]);
        }
        if members.iter().filter(|line| control.is_match(&line.text)).count() < 3 {
            continue;
        }
        let Some(mut bbox) = geom::hull(members.iter().map(|line| &line.bbox)) else { continue };
        if geom::height(&bbox) < 5.0 * em {
            continue;
        }
        let own = bbox;
        let is_border = |rule: &&BBox| {
            (rule[0] - top[0]).abs() < em
                && rule[2] >= own[2] - em
                && rule[2] <= right + em
                && ((top[3] <= rule[1] && rule[1] <= own[1] && own[1] - rule[3] <= 1.5 * em)
                    || (own[3] <= rule[1] && rule[1] <= own[3] + 1.5 * em))
        };
        let rules: Vec<BBox> = source.rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox).collect();
        for rule in rules.iter().filter(is_border) {
            bbox = geom::union(&bbox, rule);
        }
        out.push(Candidate { bbox, angle: 0, sources: sources(&members) });
    }
    out
}

fn build(lines: &[&Line], candidates: &[Candidate]) -> Found {
    let mut blocks: Vec<Block> = Vec::new();
    let mut claimed = BTreeSet::new();
    // Later lines with the same number take the place of earlier ones.
    let by_source: BTreeMap<i64, &Line> = lines.iter().map(|line| (line.source, *line)).collect();
    for candidate in candidates {
        let members: Vec<&Line> = candidate.sources.iter().filter_map(|s| by_source.get(s).copied()).collect();
        if members.is_empty() {
            continue;
        }
        let bbox = candidate.bbox;
        let (mut content, marker) = match numbered_panel(&members, lines, &bbox) {
            Some((content, marker)) => (content, Some(marker)),
            None => {
                let content = spatial::project(&chars_of(&members), &bbox, candidate.angle, true, false);
                let joins_braces = re!(r"(?m)^[ \t]*(?:}[ \t]*){2,}$").is_match(&content);
                let split =
                    if candidate.angle == 0 && joins_braces { split_braces(&content, &members, &bbox) } else { None };
                (split.unwrap_or(content), None)
            }
        };
        if content.is_empty() {
            content = plain_text(&members);
        }
        if content.is_empty() {
            continue;
        }
        let mut block = Block::new(Kind::Code, bbox, candidate.angle, content);
        block.code_marker = marker;
        block.retain(&members);
        blocks.push(block);
        claimed.extend(&candidate.sources);
    }
    blocks.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    (blocks, claimed)
}

fn chars_of(lines: &[&Line]) -> Vec<Arc<Char>> {
    let mut seen = std::collections::HashSet::new();
    lines.iter().flat_map(|line| &line.chars).filter(|c| seen.insert(c.index)).cloned().collect()
}

fn plain_text(lines: &[&Line]) -> String {
    let key = |line: &Line| (pyext::round_n(geom::center_y(&line.bbox), 1), geom::center_x(&line.bbox));
    let mut lines = lines.to_vec();
    lines.sort_by(|a, b| {
        let (a_key, b_key) = (key(a), key(b));
        geom::order(a_key.0, b_key.0).then_with(|| geom::order(a_key.1, b_key.1)).then_with(|| a.source.cmp(&b.source))
    });
    let texts: Vec<&str> = lines.iter().map(|line| line.text.as_str()).filter(|text| !text.is_empty()).collect();
    pyext::strip(&sanitize(&texts.join("\n"), true)).to_string()
}

pub fn is_code_number(text: &str) -> bool {
    re!(r"^[0-9]{1,3}[.)]\Z").is_match(text)
}

/// The text of a panel whose number stands beside it, and the line that is.
fn numbered_panel(members: &[&Line], lines: &[&Line], bbox: &BBox) -> Option<(String, i64)> {
    let mut sorted = members.to_vec();
    sorted.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    let first = sorted.first().filter(|line| line.keeps_split && line.row.is_some())?;
    let is_marker = |line: &&&Line| {
        line.row == first.row && line.keeps_split && line.bbox[2] <= bbox[0] && is_code_number(&line.text)
    };
    let mut markers = lines.iter().filter(is_marker);
    let (Some(marker), None) = (markers.next(), markers.next()) else { return None };
    Some((by_rows(&sorted)?, marker.source))
}

/// The text row by row, as the rows are known from the file.
fn by_rows(sorted: &[&Line]) -> Option<String> {
    let mut rows: Vec<(i64, Vec<&Line>)> = Vec::new();
    for line in sorted {
        let row = line.row?;
        match rows.iter_mut().find(|(id, _)| *id == row) {
            Some((_, members)) => members.push(line),
            None => rows.push((row, vec![line])),
        }
    }
    let boxes: Vec<BBox> = rows.iter().filter_map(|(_, m)| geom::hull(m.iter().map(|l| &l.bbox))).collect();
    let gaps: Vec<f64> = boxes.windows(2).map(|w| w[1][1] - w[0][1]).collect();
    let widths = Monospace::of(sorted).widths;
    if gaps.is_empty() || gaps.iter().any(|gap| *gap <= 0.0) || widths[0].is_empty() {
        return None;
    }
    let step = pitch(&gaps);
    let cell = median(widths[0].iter().copied());
    let left = geom::smallest(boxes.iter().map(|b| b[0]))?;
    let mut out: Vec<String> = Vec::new();
    for (i, ((_, members), bbox)) in rows.iter().zip(&boxes).enumerate() {
        let text = spatial::project(&chars_of(members), bbox, 0, false, false);
        if text.is_empty() || text.contains('\n') {
            return None;
        }
        if i > 0 {
            let skipped = (pyext::round0(gaps[i - 1] / step) - 1.0).max(0.0) as usize;
            out.extend(std::iter::repeat_n(String::new(), skipped));
        }
        let indent = pyext::round0((bbox[0] - left) / cell).max(0.0) as usize;
        out.push(format!("{}{text}", " ".repeat(indent)));
    }
    Some(out.join("\n"))
}

/// The text with closing braces on rows of their own, if they are so on the
/// page.
fn split_braces(content: &str, members: &[&Line], bbox: &BBox) -> Option<String> {
    let support = Monospace::of(members);
    if support.share < 0.8 || !support.is_stable() || !has_grid(members, bbox, support.cell()) {
        return None;
    }
    let mut sorted = members.to_vec();
    sorted.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    let physical = by_rows(&sorted)?;
    let has_text = |line: &&str| !pyext::strip(line).is_empty();
    let rows: Vec<&str> = pyext::split_lines(&physical).into_iter().filter(has_text).collect();
    let mut at = 0;
    let mut is_corrected = false;
    for line in pyext::split_lines(content).into_iter().filter(has_text) {
        if rows.get(at) == Some(&line) {
            at += 1;
            continue;
        }
        if !re!(r"^[ \t]*(?:}[ \t]*){2,}\Z").is_match(line) {
            return None;
        }
        let count = line.matches('}').count();
        let taken = rows.get(at..at + count)?;
        if taken.iter().any(|row| pyext::strip(row) != "}") {
            return None;
        }
        at += count;
        is_corrected = true;
    }
    let has_gaps = physical.matches('\n').count() > content.matches('\n').count();
    (at == rows.len() && (is_corrected || has_gaps)).then_some(physical)
}

/// Puts the number of a panel before its code.
pub fn order_numbers(blocks: Vec<Block>, lines_of: impl Fn(&Block) -> Vec<i64>) -> Vec<Block> {
    let wanted: BTreeSet<i64> = blocks.iter().filter_map(|b| b.code_marker).collect();
    if wanted.is_empty() {
        return blocks;
    }
    let mut markers: HashMap<i64, Block> = HashMap::new();
    let mut rest = Vec::new();
    for block in blocks {
        match lines_of(&block)[..] {
            [source] if wanted.contains(&source) && is_code_number(&block.content) => {
                markers.insert(source, block);
            }
            _ => rest.push(block),
        }
    }
    let mut out = Vec::new();
    for block in rest {
        out.extend(block.code_marker.and_then(|marker| markers.remove(&marker)));
        out.push(block);
    }
    out
}

fn ruled(source: &mut Source, excluded: &[BBox], claimed: &BTreeSet<i64>) -> Vec<Candidate> {
    let [page_width, page_height] = source.size;
    let ids: Vec<Id> = (source.ids.iter().copied())
        .filter(|id| !claimed.contains(&source.lines[*id].source) && source.lines[*id].is_upright())
        .collect();
    if page_width <= 0.0 || page_height <= 0.0 || ids.len() < 5 {
        return Vec::new();
    }
    let available = source.lines.view(&ids);
    let em = median(
        available.iter().map(|line| if line.height != 0.0 { line.height } else { geom::height(&line.bbox) }.max(0.1)),
    );
    let rules = |horizontal| source.rules.iter().filter(move |r| r.is_horizontal == horizontal).map(|r| r.bbox);
    let mut horizontal: Vec<BBox> = rules(true).filter(|b| geom::width(b) >= 0.22 * page_width).collect();
    horizontal.sort_by(geom::by_top);
    let vertical: Vec<BBox> = rules(false).collect();
    let boxes: Vec<BBox> = available.iter().map(|line| line.bbox).collect();
    let windows = rule_graphics::code_rule_windows(&horizontal, &vertical, &boxes, excluded, em, page_height);
    let guards_prose = !source.discarded_forms.is_empty();
    let mut found = Vec::new();
    let mut labels = Vec::new();
    for (top, bottom, indices) in windows {
        let bbox = geom::union(&horizontal[top], &horizontal[bottom]);
        let members: Vec<&Line> = indices.iter().map(|i| available[*i]).collect();
        if is_structured(&members, &bbox, em, guards_prose) {
            found.push(Candidate { bbox, angle: 0, sources: sources(&members) });
        } else if guards_prose && let Some(at) = framed_label(source, &members, &bbox, em) {
            labels.push(ids[indices[at]]);
        }
    }
    for id in labels {
        source.lines[id].kind = Some(Kind::Text);
        source.lines[id].cannot_be_title = true;
    }
    choose(found, 0.85)
}

/// The lines by row, from the top; the places of the members.
fn grouped<K: PartialEq>(members: &[&Line], key: impl Fn(usize, &Line) -> K) -> Vec<Vec<usize>> {
    let mut rows: Vec<(K, Vec<usize>)> = Vec::new();
    for (i, line) in members.iter().enumerate() {
        let key = key(i, line);
        match rows.iter_mut().find(|(other, _)| *other == key) {
            Some((_, row)) => row.push(i),
            None => rows.push((key, vec![i])),
        }
    }
    let top = |row: &Vec<usize>| geom::smallest(row.iter().map(|i| geom::center_y(&members[*i].bbox)));
    let mut rows: Vec<Vec<usize>> = rows.into_iter().map(|(_, row)| row).collect();
    rows.sort_by(|a, b| geom::order(top(a).unwrap_or(0.0), top(b).unwrap_or(0.0)));
    rows
}

fn is_structured(members: &[&Line], bbox: &BBox, em: f64, guards_prose: bool) -> bool {
    if members.len() < 5 {
        return false;
    }
    let rows: Vec<Vec<&Line>> = grouped(members, |i, line| line.row.unwrap_or(1_000_000 + i as i64))
        .into_iter()
        .map(|row| row.into_iter().map(|i| members[i]).collect())
        .collect();
    if rows.len() < 5 {
        return false;
    }
    let count = rows.len() as f64;
    let centers: Vec<f64> = rows.iter().map(|row| median(row.iter().map(|l| geom::center_y(&l.bbox)))).collect();
    let gaps: Vec<f64> = centers.windows(2).map(|w| w[1] - w[0]).filter(|gap| *gap > 0.0).collect();
    if gaps.is_empty() {
        return false;
    }
    let base = median(gaps.iter().copied());
    let regular = gaps.iter().filter(|gap| 0.65 * base <= **gap && **gap <= 1.8 * base).count();
    if base <= 0.0 || (regular as f64) / (gaps.len() as f64) < 0.75 {
        return false;
    }
    if rows.iter().filter(|row| row.len() >= 3).count() as f64 / count >= 0.25 {
        return false;
    }
    let mut lefts: Vec<f64> = members.iter().map(|line| line.bbox[0]).collect();
    lefts.sort_by(|a, b| geom::order(*a, *b));
    let mut indents: Vec<Vec<f64>> = Vec::new();
    for left in lefts {
        match indents.last_mut().filter(|c| left - median(c.iter().copied()) <= 0.75 * em) {
            Some(cluster) => cluster.push(left),
            None => indents.push(vec![left]),
        }
    }
    let has_number = |row: &&Vec<&Line>| {
        let mut row = (*row).clone();
        row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        matches!(row[..], [a, b, ..] if geom::width(&a.bbox) <= 2.0 * em && b.bbox[0] - a.bbox[2] >= 0.5 * em)
    };
    if rows.iter().filter(has_number).count() as f64 / count >= 0.35 {
        return true;
    }
    if indents.len() < 3 || indents.iter().filter(|cluster| cluster.len() >= 2).count() < 2 {
        return false;
    }
    let syntax =
        re!(r"(?i)(?:\b(?:if|else|while|for|return|def|function|begin|end)\b|:=|->|[{}]|\w+\s*\([^。]+\)\s*[;:])");
    let statements = members.iter().filter(|line| syntax.is_match(&line.text)).count();
    let support = Monospace::of(members);
    if guards_prose && support.share < 0.8 && wraps_numbered_prose(&rows, em) {
        return false;
    }
    if statements < 2 && !(support.share >= 0.8 && support.is_stable()) {
        return false;
    }
    let hull = geom::hull(members.iter().map(|line| &line.bbox)).unwrap_or(*bbox);
    geom::width(&hull) <= 0.95 * geom::width(bbox).max(0.1)
}

/// Numbered sentences that go on over several rows.
fn wraps_numbered_prose(rows: &[Vec<&Line>], em: f64) -> bool {
    let mut rows = rows.to_vec();
    rows.iter_mut().for_each(|row| row.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0])));
    let mut markers: Vec<(usize, i64, f64)> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let Some(found) = re!(r"^\s*(\d{1,3})[.)]\s+([A-Za-z].{24,})").captures(&row[0].text) else { continue };
        if re!(r"[A-Za-z]{2,}").count(&found[2]) >= 6 {
            markers.push((i, pyext::parse_int(&found[1]).unwrap_or(0), row[0].bbox[0]));
        }
    }
    let wraps = |pair: &&[(usize, i64, f64)]| {
        let ((start, number, left), (end, next, next_left)) = (pair[0], pair[1]);
        if next != number + 1 || (next_left - left).abs() > 0.35 * em || end < start + 2 {
            return false;
        }
        let indent = rows[start + 1][0].bbox[0] - left;
        let tail = rows[end - 1].last().map_or("", |line| pyext::rstrip(&line.text));
        0.45 * em <= indent && indent <= 2.5 * em && re!(r"[A-Za-z][.!?]$").is_match(tail)
    };
    markers.windows(2).filter(wraps).count() >= 3
}

/// The label in capitals at the top of a framed list.
fn framed_label(source: &Source, members: &[&Line], bbox: &BBox, em: f64) -> Option<usize> {
    let is_frame = |rect: &BBox| (0..4).all(|i| (rect[i] - bbox[i]).abs() <= 0.35 * em);
    if members.is_empty() || !source.paths.iter().flat_map(|path| &path.rectangles).any(is_frame) {
        return None;
    }
    let rows = grouped(members, |_, line| (line.row.is_none(), line.row.unwrap_or(line.source)));
    let at = rows[0][0];
    let label = members[at];
    let within = |v: f64, high: f64| 0.0 <= v && v <= high * em;
    let is_capital = !label.text.chars().any(pyext::is_lower) && label.text.chars().any(pyext::is_upper);
    let lines: Vec<Vec<&Line>> = rows.iter().map(|row| row.iter().map(|i| members[*i]).collect()).collect();
    (rows[0].len() == 1
        && label.kind.is_none()
        && (2..=6).contains(&pyext::split_ws(&label.text).count())
        && is_capital
        && label.weight.unwrap_or(0.0) >= 600.0
        && within(label.bbox[0] - bbox[0], 2.0)
        && within(label.bbox[1] - bbox[1], 2.5)
        && wraps_numbered_prose(&lines, em))
    .then_some(at)
}

/// Panels with a template such as `{% if … %}`.
fn templates(source: &Source, excluded: &[BBox], claimed: &BTreeSet<i64>) -> Vec<Candidate> {
    let lines = source.lines();
    if !lines.iter().any(|line| line.text.contains("{%") && line.text.contains("end")) {
        return Vec::new();
    }
    let mut out = Vec::new();
    for path in source.paths.iter().filter(|path| is_coloured(path)) {
        let bbox = path.bbox;
        if excluded.iter().any(|other| geom::share_of_smaller(&bbox, other) >= 0.5) {
            continue;
        }
        let mut members: Vec<&Line> =
            lines.iter().copied().filter(|line| geom::share_in(&line.bbox, &bbox) > 0.0).collect();
        members.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
        let is_foreign = |line: &&Line| {
            line.angle != 0 || claimed.contains(&line.source) || line.bbox[0] < bbox[0] || line.bbox[2] > bbox[2]
        };
        let (Some(first), Some(last)) = (members.first(), members.last()) else { continue };
        let em = median(members.iter().map(|line| line.height.max(1.0)));
        if members.iter().any(is_foreign)
            || (first.bbox[1] - bbox[1]).abs() > em
            || (last.bbox[3] - bbox[3]).abs() > em
            || members.windows(2).any(|w| w[1].bbox[1] - w[0].bbox[3] > em)
            || !is_template(&members)
        {
            continue;
        }
        let hull = members.iter().fold(bbox, |hull, line| geom::union(&hull, &line.bbox));
        out.push(Candidate { bbox: hull, angle: 0, sources: sources(&members) });
    }
    out
}

fn is_template(lines: &[&Line]) -> bool {
    let mut open: Vec<String> = Vec::new();
    let (mut closed, mut expressions) = (0, 0);
    for line in lines {
        if let Some(tag) = re!(r"^\s*\{%-?\s*(\w+)\b.*?-?%\}\s*\Z").captures(&line.text) {
            match tag[1].strip_prefix("end") {
                Some(name) if open.pop().as_deref() == Some(name) => closed += 1,
                Some(_) => return false,
                None => open.push(tag[1].to_string()),
            }
        } else if re!(r"\{\{[^{}]+\}\}").is_match(&line.text) {
            expressions += 1;
        } else if !open.is_empty() || closed > 0 {
            return false;
        }
    }
    closed > 0 && open.is_empty() && expressions > 0 && 4 * closed + 2 * expressions > lines.len()
}

fn panels(source: &Source, excluded: &[BBox], claimed: &BTreeSet<i64>) -> Vec<Candidate> {
    let [page_width, page_height] = source.size;
    let page = page_width.max(0.0) * page_height.max(0.0);
    if page <= 0.0 || source.paths.is_empty() {
        return Vec::new();
    }
    let mut found = templates(source, excluded, claimed);
    let lines = source.lines();
    for path in &source.paths {
        let bbox = path.bbox;
        if path.form_depth != 0
            || path.segments < 4
            || !is_coloured(path)
            || geom::width(&bbox) < 0.5 * page_width
            || geom::height(&bbox) < 0.008 * page_height
            || geom::area(&bbox) >= 0.8 * page
            || excluded.iter().any(|other| geom::share_of_smaller(&bbox, other) >= 0.5)
        {
            continue;
        }
        let is_member = |line: &&Line| !claimed.contains(&line.source) && geom::share_in(&line.bbox, &bbox) >= 0.8;
        let members: Vec<&Line> = lines.iter().copied().filter(is_member).collect();
        let mut support: BTreeMap<i32, f64> = BTreeMap::new();
        members.iter().for_each(|line| *support.entry(line.angle).or_default() += char_count(line));
        let Some((angle, most)) = support.iter().map(|(a, n)| (*a, *n)).reduce(|a, b| if b.1 > a.1 { b } else { a })
        else {
            continue;
        };
        let total: f64 = support.values().sum();
        if total <= 0.0 || most / total < 0.8 {
            continue;
        }
        let members: Vec<&Line> = members.into_iter().filter(|line| line.angle == angle).collect();
        let support = Monospace::of(&members);
        if (support.share < 0.8 && !is_commented_program(&members))
            || !support.is_stable()
            || !has_grid(&members, &bbox, support.cell())
        {
            continue;
        }
        found.push(Candidate { bbox, angle, sources: sources(&members) });
    }
    choose(found, 0.9)
}

/// A program whose comments are in another font.
fn is_commented_program(lines: &[&Line]) -> bool {
    let is_comment = |line: &Line| {
        let text = pyext::lstrip(&line.text);
        ["//", "/*", "* ", "*/", "# "].iter().any(|start| text.starts_with(start))
    };
    let body: Vec<&Line> = lines.iter().copied().filter(|line| !is_comment(line)).collect();
    if body.len() == lines.len() || (body.len() as f64) < f64::max(3.0, lines.len() as f64 / 3.0) {
        return false;
    }
    let statement = re!(r"^\s*(?:(?:if|while|for)\s*\(|return\b|\w[\w\s*\[\].,]*\([^)]*\)\s*[{;]|[\w.\[\]]+\s*=(?!=))");
    if body.iter().filter(|line| statement.is_match(&line.text)).count() < 2 {
        return false;
    }
    let em = median(body.iter().map(|line| geom::height(&line.bbox).max(1.0)));
    let lefts = || body.iter().map(|line| line.bbox[0]);
    let spread = geom::largest(lefts()).unwrap_or(0.0) - geom::smallest(lefts()).unwrap_or(0.0);
    spread >= 0.5 * em && Monospace::of(&body).share >= 0.8
}

//! From characters to runs of text: DocVortex's `native_text`.

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use docvortex_core::{inline_pairs, statistics, text_pipeline};
use pyext::re;
use text_pipeline::{TextChar, UnicodeProperties, VisualTextRun};

use crate::geom::{self, BBox, Size};
use crate::model::{Char, Id, Line, Lines, Rule, Signature};

/// The directions of text that are read. Text upside down is not.
const ANGLES: [f64; 3] = [0.0, 90.0, 270.0];
/// Degrees from a side of the page within which text counts as level.
const LEVEL: f64 = 2.0;

/// Text without what a PDF uses for layout: one kind of space and line
/// break, no control characters, a hyphen for a soft one at a line's end.
pub fn sanitize(text: &str, keep_breaks: bool) -> String {
    let mut chars: Vec<char> = Vec::with_capacity(text.len());
    let mut rest = text.chars().peekable();
    while let Some(c) = rest.next() {
        chars.push(match c {
            '\r' => {
                rest.next_if_eq(&'\n');
                '\n'
            }
            '\u{85}' | '\u{2028}' | '\u{2029}' => '\n',
            '\u{a0}' | '\u{1680}' | '\u{2000}'..='\u{200a}' | '\u{202f}' | '\u{205f}' | '\u{3000}' => ' ',
            '\u{200b}' | '\u{2060}' | '\u{feff}' => continue,
            _ => c,
        });
    }
    let ends_line = |rest: &[char]| {
        let next = rest.iter().find(|c| !matches!(c, '\t' | ' '));
        next.is_none_or(|c| *c == '\n')
    };
    let mut out = String::with_capacity(text.len());
    for (i, c) in chars.iter().copied().enumerate() {
        match c {
            '\u{2}' | '\u{ad}' if i > 0 && chars[i - 1].is_ascii_alphabetic() && ends_line(&chars[i + 1..]) => {
                out.push('-');
            }
            '\t' => out.push(' '),
            '\n' if keep_breaks => out.push('\n'),
            '\n' | '\u{ad}' | '\0'..='\u{1f}' | '\u{7f}'..='\u{9f}' => {}
            _ => out.push(c),
        }
    }
    out
}

/// The text of one run, on one line.
pub fn normalize_run(text: &str) -> String {
    let clean = sanitize(text, false);
    pyext::strip(&re!(r"[\t\f\v ]+").sub(" ", &clean)).to_string()
}

pub fn text_of(chars: &[Arc<Char>]) -> String {
    chars.iter().map(|c| c.text.as_str()).collect()
}

fn degrees(radians: f64) -> f64 {
    if radians.is_finite() { radians.to_degrees().rem_euclid(360.0) } else { 0.0 }
}

fn half_turn_distance(a: f64, b: f64) -> f64 {
    let difference = (a - b).abs();
    difference.min(180.0 - difference)
}

/// A character that runs neither along nor across the page.
#[derive(Clone, Copy)]
struct Slanted {
    at: usize,
    origin: [f64; 2],
    bbox: BBox,
    angle: f64,
    size: f64,
}

fn slanted(chars: &[Arc<Char>], at: usize, turn: i32, may_be_space: bool) -> Option<Slanted> {
    let c = &chars[at];
    if c.text.is_empty() || (!may_be_space && !c.has_text()) || c.is_generated || matches!(c.mode, Some(3 | 7)) {
        return None;
    }
    if !c.rotation.is_finite() {
        return None;
    }
    let angle = (degrees(c.rotation) + f64::from(turn)).rem_euclid(180.0);
    if angle.min((angle - 90.0).abs()).min(180.0 - angle) <= LEVEL {
        return None;
    }
    let origin = c.origin.filter(|p| p.iter().all(|v| v.is_finite()))?;
    let bbox = geom::coerce(c.tight?)?;
    Some(Slanted { at, origin, bbox, angle, size: geom::width(&bbox).min(geom::height(&bbox)) })
}

/// Whether the characters stand on one slanted line, like a watermark.
fn is_slanted_line(glyphs: &[Slanted]) -> bool {
    let places: HashSet<[u64; 2]> = glyphs.iter().map(|g| g.origin.map(|v| (v + 0.0).to_bits())).collect();
    if glyphs.len() < 4 || places.len() < 4 {
        return false;
    }
    let scale = geom::median(glyphs.iter().map(|g| g.size));
    let n = glyphs.len() as f64;
    let cx = pyext::fsum(glyphs.iter().map(|g| g.origin[0])) / n;
    let cy = pyext::fsum(glyphs.iter().map(|g| g.origin[1])) / n;
    let points: Vec<(f64, f64)> = glyphs.iter().map(|g| (g.origin[0] - cx, g.origin[1] - cy)).collect();
    let xx = pyext::fsum(points.iter().map(|(x, _)| x * x));
    let yy = pyext::fsum(points.iter().map(|(_, y)| y * y));
    let xy = pyext::fsum(points.iter().map(|(x, y)| x * y));
    if ![xx, yy, xy].iter().all(|v| v.is_finite()) {
        return false;
    }
    let theta = 0.5 * (2.0 * xy).atan2(xx - yy);
    let axis = theta.to_degrees().rem_euclid(180.0);
    if axis.min((axis - 90.0).abs()).min(180.0 - axis) <= LEVEL {
        return false;
    }
    if glyphs.iter().any(|g| half_turn_distance(g.angle, axis) > 2.0) {
        return false;
    }
    let (cos, sin) = (theta.cos(), theta.sin());
    let extent = |values: &[f64]| {
        let (low, high) = (geom::smallest(values.iter().copied()), geom::largest(values.iter().copied()));
        high.unwrap_or(0.0) - low.unwrap_or(0.0)
    };
    let along: Vec<f64> = points.iter().map(|(x, y)| x * cos + y * sin).collect();
    let span = extent(&along);
    if span < 3.0 * scale || points.iter().any(|(x, y)| (-x * sin + y * cos).abs() > 0.25 * scale) {
        return false;
    }
    let Some(b) = geom::hull(glyphs.iter().map(|g| &g.bbox)) else { return false };
    if geom::width(&b) < span * cos.abs() - 0.5 * scale || geom::height(&b) < span * sin.abs() - 0.5 * scale {
        return false;
    }
    let mut across = Vec::with_capacity(4 * glyphs.len());
    for g in glyphs {
        for x in [g.bbox[0], g.bbox[2]] {
            for y in [g.bbox[1], g.bbox[3]] {
                across.push(-(x - cx) * sin + (y - cy) * cos);
            }
        }
    }
    let band = |b: &BBox| sin.abs() * geom::width(b) + cos.abs() * geom::height(b);
    extent(&across) <= geom::median(glyphs.iter().map(|g| band(&g.bbox))) + 0.5 * scale
}

fn is_space_on_line(space: &Slanted, glyphs: &[Slanted]) -> bool {
    let first = &glyphs[0];
    if half_turn_distance(space.angle, first.angle) > 2.0 {
        return false;
    }
    let (cos, sin) = (first.angle.to_radians().cos(), first.angle.to_radians().sin());
    let [cx, cy] = first.origin;
    let scale = geom::median(glyphs.iter().map(|g| g.size));
    let place = |p: [f64; 2]| (p[0] - cx) * cos + (p[1] - cy) * sin;
    let along = || glyphs.iter().map(|g| place(g.origin));
    let (Some(low), Some(high)) = (geom::smallest(along()), geom::largest(along())) else { return false };
    let at = place(space.origin);
    low - 6.0 * scale <= at
        && at <= high + 6.0 * scale
        && (-(space.origin[0] - cx) * sin + (space.origin[1] - cy) * cos).abs() <= 0.25 * scale
}

/// Drops lines of text that run diagonally, such as watermarks.
pub fn drop_slanted(chars: &mut Vec<Arc<Char>>, turn: i32) {
    let mut dropped: HashSet<usize> = HashSet::new();
    let mut group: Vec<Slanted> = Vec::new();
    let mut spaces: Vec<Slanted> = Vec::new();
    let mut finish = |group: &mut Vec<Slanted>, spaces: &mut Vec<Slanted>| {
        if is_slanted_line(group) {
            dropped.extend(group.iter().map(|g| g.at));
            dropped.extend(spaces.iter().filter(|s| is_space_on_line(s, group)).map(|s| s.at));
        }
        group.clear();
        spaces.clear();
    };
    for (at, c) in chars.iter().enumerate() {
        if turn % 90 == 0 && group.is_empty() && spaces.is_empty() && c.rotation == 0.0 {
            continue;
        }
        if matches!(c.text.as_str(), "\n" | "\r" | "\u{2}") {
            finish(&mut group, &mut spaces);
            continue;
        }
        if !c.has_text() {
            spaces.extend(slanted(chars, at, turn, true));
            continue;
        }
        if c.is_generated {
            continue;
        }
        let Some(item) = slanted(chars, at, turn, false) else {
            finish(&mut group, &mut spaces);
            continue;
        };
        if let (Some(first), Some(previous)) = (group.first(), group.last()) {
            let angle = first.angle.to_radians();
            let (dx, dy) = (item.origin[0] - previous.origin[0], item.origin[1] - previous.origin[1]);
            let along = dx * angle.cos() + dy * angle.sin();
            let across = -dx * angle.sin() + dy * angle.cos();
            let scale = item.size.max(previous.size);
            if half_turn_distance(item.angle, first.angle) > 2.0
                || along.abs() > 6.0 * scale
                || across.abs() > 0.5 * scale
            {
                finish(&mut group, &mut spaces);
            }
        }
        group.push(item);
    }
    finish(&mut group, &mut spaces);
    if !dropped.is_empty() {
        let mut at = 0..;
        chars.retain(|_| at.next().is_some_and(|i| !dropped.contains(&i)));
    }
}

/// An ideograph that is printed several times in one place and once beside
/// it is kept once. Returns whether something changed.
pub fn drop_overprints(chars: &mut Vec<Arc<Char>>, lines: &[Line]) -> bool {
    let is_han = |c: char| ('\u{3400}'..='\u{9fff}').contains(&c);
    let repeats_one = |text: &str| {
        let mut rest = pyext::strip(text).chars().filter(|c| !pyext::is_space(*c));
        let first = rest.next().filter(|c| is_han(*c));
        let rest: Vec<char> = rest.collect();
        first.is_some_and(|f| !rest.is_empty() && rest.iter().all(|c| *c == f))
    };
    let is_short = |text: &str| {
        let text = pyext::strip(text);
        matches!(text.chars().count(), 1 | 2) && text.chars().all(is_han)
    };
    let mut repeated: HashSet<usize> = HashSet::new();
    for pair in lines.windows(2) {
        let (run, tail) = (&pair[0], &pair[1]);
        if run.split_from_row
            && run.is_upright()
            && run.row == tail.row
            && repeats_one(&run.text)
            && is_short(&tail.text)
            && tail.bbox[0] >= run.bbox[2]
        {
            repeated.extend(run.chars.iter().filter(|c| !c.is_generated).map(|c| c.index));
        }
    }
    if repeated.is_empty() {
        return false;
    }
    let indexed: HashMap<usize, Arc<Char>> = chars.iter().map(|c| (c.index, c.clone())).collect();
    let before = |i: usize| i.checked_sub(1).and_then(|i| indexed.get(&i));
    let mut removed = HashSet::new();
    let mut replaced = HashMap::new();
    for witness in chars.iter() {
        if witness.sources.len() < 3
            || witness.font.size >= 0.0
            || !witness.sources.iter().any(|i| i.checked_sub(1).is_some_and(|i| repeated.contains(&i)))
        {
            continue;
        }
        let previous: Option<Vec<&Arc<Char>>> =
            witness.sources.iter().map(|i| before(*i).filter(|c| !c.is_generated)).collect();
        let Some(previous) = previous else { continue };
        let first = previous[0];
        let Some(bbox) = first.tight.filter(|_| first.single().is_some_and(is_han)) else { continue };
        let tolerance = 0.05 * geom::width(&bbox);
        let same_font = |a: &Char, b: &Char| a.font.id == b.font.id;
        let matches = |c: &Char| {
            let near = |t: BBox| t.iter().zip(&bbox).all(|(a, b)| (a - b).abs() <= tolerance);
            c.text == first.text && same_font(c, first) && same_font(first, witness) && c.tight.is_some_and(near)
        };
        if !previous.iter().all(|c| matches(c)) {
            continue;
        }
        let sources = previous.iter().flat_map(|c| c.sources.iter().copied()).collect();
        replaced.insert(first.index, Arc::new(Char { sources, ..(**first).clone() }));
        for duplicate in &previous[1..] {
            removed.insert(duplicate.index);
            if let Some(space) = before(duplicate.index)
                && space.is_generated
                && space.text == " "
                && space.origin.is_some_and(|p| p[0] < bbox[0])
            {
                removed.insert(space.index);
            }
        }
    }
    if removed.is_empty() {
        return false;
    }
    chars.retain(|c| !removed.contains(&c.index));
    for c in chars.iter_mut() {
        if let Some(new) = replaced.remove(&c.index) {
            *c = new;
        }
    }
    true
}

/// What the core asks about characters outside ASCII.
pub fn unicode_properties(chars: &[TextChar]) -> UnicodeProperties {
    let mut properties = UnicodeProperties::default();
    for c in chars.iter().flat_map(|c| c.text.chars()).filter(|c| !c.is_ascii()) {
        properties.0.entry(c).or_insert_with(|| {
            u8::from(pyext::is_alnum(c))
                | u8::from(pyext::is_digit(c)) << 1
                | u8::from(pyext::category(c) == "Sm") << 2
                | u8::from(pyext::is_space(c)) << 3
                | u8::from(pyext::is_printable(c)) << 4
                | u8::from(pyext::is_decimal(c)) << 5
        });
    }
    properties
}

/// Numbers for fonts and their families, as the core's statistics take them.
#[derive(Default)]
struct FontNumbers {
    signatures: Vec<Signature>,
    families: Vec<Option<usize>>,
    numbers: HashMap<Signature, usize>,
    family_numbers: HashMap<String, usize>,
}

impl FontNumbers {
    fn number(&mut self, signature: &Signature) -> usize {
        if let Some(n) = self.numbers.get(signature) {
            return *n;
        }
        let n = self.signatures.len();
        let next = self.family_numbers.len();
        let family = &signature.family;
        self.families.push((!family.is_empty()).then(|| *self.family_numbers.entry(family.clone()).or_insert(next)));
        self.signatures.push(signature.clone());
        self.numbers.insert(signature.clone(), n);
        n
    }
}

/// The weight, if the font has a name and one.
fn weight_of(c: &Char) -> Option<f64> {
    (c.font.signature.is_some() && c.font.weight > 0).then(|| f64::from(c.font.weight))
}

/// Splits the characters into runs of text, in reading order.
pub fn build(chars: &[Arc<Char>], size: Size, turn: i32) -> Vec<Line> {
    build_at(chars, size, turn, &ANGLES)
}

/// The same with the angles that text may have.
pub fn build_at(chars: &[Arc<Char>], size: Size, turn: i32, angles: &[f64]) -> Vec<Line> {
    let mut fonts = FontNumbers::default();
    let record = |c: &Arc<Char>| TextChar {
        bbox: c.bbox,
        text: c.text.to_string(),
        rotation: c.rotation,
        font_id: c.font.id,
        font_size: Some(c.font.size),
        signature_id: c.font.signature.as_ref().map(|s| fonts.number(s)),
        font_weight: weight_of(c),
    };
    let records: Vec<TextChar> = chars.iter().map(record).collect();
    let unicode = unicode_properties(&records);
    let runs = text_pipeline::prepare_visual_lines(&records, size, turn, angles, &unicode, &fonts.families);
    let (formulas, texts): (Vec<_>, Vec<_>) = runs.into_iter().partition(|run| run.formula);
    let line = |run| from_run(run, chars, size, &fonts.signatures);
    let mut lines = merge_scripts(texts.into_iter().map(line).collect(), size);
    lines.extend(merge_scripts(formulas.into_iter().map(line).collect(), size));
    for (source, line) in (0..).zip(&mut lines) {
        line.source = source;
    }
    lines.sort_by_key(|l| (l.row.unwrap_or(i64::MAX), l.run));
    lines
}

fn from_run(run: VisualTextRun, chars: &[Arc<Char>], size: Size, signatures: &[Signature]) -> Line {
    let mut line = Line::new(run.text, run.bbox, run.angle);
    line.chars = run.indices.iter().map(|i| chars[*i].clone()).collect();
    line.row = Some(run.row_id as i64);
    line.run = run.run_index as i64;
    line.split_from_row = run.split;
    line.only_formula = run.formula;
    if run.coarse_fallback {
        line.height = geom::height(&geom::upright(&run.bbox, size, run.angle)).max(0.1);
    } else if let Some(metrics) = run.typography {
        set_typography(&mut line, metrics, signatures);
        line.em = line.height;
        line.typographic_scale = run.typographic_scale;
        line.ends_paragraph = run.paragraph_terminal;
    } else {
        measure(&mut line, size);
    }
    line
}

fn set_typography(line: &mut Line, metrics: statistics::Typography, signatures: &[Signature]) {
    let (height, width, winner, coverage, weight, emphasis, typography) = metrics;
    line.height = height;
    line.glyph_width = width;
    line.font = winner.map(|i| signatures[i].clone());
    line.font_coverage = coverage;
    line.weight = weight;
    line.leading_emphasis = emphasis;
    line.leading_typography = typography;
}

/// Sets height, font and weight of a line from its characters.
pub fn measure(line: &mut Line, size: Size) {
    let mut fonts = FontNumbers::default();
    let mut boxes = Vec::with_capacity(line.chars.len());
    let mut numbers = Vec::with_capacity(line.chars.len());
    let mut weights = Vec::with_capacity(line.chars.len());
    for c in &line.chars {
        let bbox = if c.is_visible() { geom::coerce(c.bbox).and_then(|b| geom::clip(b, size)) } else { None };
        boxes.push(bbox.map(|b| geom::upright(&b, size, line.angle)));
        numbers.push(bbox.and(c.font.signature.as_ref()).map(|s| fonts.number(s)));
        weights.push(bbox.and(weight_of(c)));
    }
    let fallback = geom::height(&geom::upright(&line.bbox, size, line.angle)).max(0.1);
    if let Some(metrics) = statistics::typography(boxes, numbers, weights, &fonts.families, fallback) {
        set_typography(line, metrics, &fonts.signatures);
    }
    if line.em <= 0.0 {
        line.em = line.height;
    }
    line.ends_paragraph = ends_sentence(line);
}

/// Ends with a full stop, or with one and small reference numbers.
pub fn ends_sentence(line: &Line) -> bool {
    let text = pyext::rstrip(&line.text);
    if re!(r#"[.!?。！？][\]\)}）】》”’'"]*$"#).is_match(text) {
        return true;
    }
    let Some(found) = re!(r"[.!?。！？](?P<references>\d[\d,–—-]*)$").captures(text) else { return false };
    let count = found.name("references").map_or(0, |m| m.as_str().chars().count());
    let sizes: Vec<f64> = (line.chars.iter().filter(|c| c.has_text()))
        .map(|c| if matches!(line.angle, 90 | 270) { geom::width(&c.bbox) } else { geom::height(&c.bbox) })
        .collect();
    if sizes.len() <= count {
        return false;
    }
    let (body, tail) = sizes.split_at(sizes.len() - count);
    let body: Vec<f64> = body.iter().copied().filter(|v| *v > 0.0).collect();
    let limit = 0.8 * geom::median(body.iter().copied());
    !body.is_empty() && tail.iter().all(|v| 0.0 < *v && *v <= limit)
}

fn typographic_scale(line: &Line) -> f64 {
    if let Some(scale) = line.typographic_scale.filter(|v| v.is_finite() && *v > 0.0) {
        return scale;
    }
    let sizes: Vec<f64> = line.chars.iter().map(|c| c.font.size).filter(|v| v.is_finite() && *v > 0.0).collect();
    let fallback = if line.em != 0.0 { line.em } else { line.height };
    if sizes.is_empty() { fallback.max(0.1) } else { geom::median(sizes).max(0.1) }
}

/// The small runs that belong to a larger one beside them.
#[derive(Default, Clone, Copy)]
struct Attached {
    before: Option<usize>,
    after: Option<usize>,
    is_detached: [bool; 2],
}

/// Joins raised and lowered runs with the text they belong to.
fn merge_scripts(lines: Vec<Line>, size: Size) -> Vec<Line> {
    let mut rows = HashMap::new();
    let mut angles = HashMap::new();
    let mut records = Vec::with_capacity(lines.len());
    for line in &lines {
        let compact: String = line.text.chars().filter(|c| !pyext::is_space(*c)).collect();
        let (next_row, next_angle) = (rows.len(), angles.len());
        records.push((
            geom::upright(&line.bbox, size, line.angle),
            line.height,
            typographic_scale(line),
            compact.chars().count(),
            re!(r"^[\[（(［]\s*\d{1,4}\s*[\]）)］]\Z").is_match(&compact),
            *rows.entry(line.row).or_insert(next_row),
            *angles.entry(line.angle).or_insert(next_angle),
        ));
    }
    let mut order = Vec::new();
    let mut attached: HashMap<usize, Attached> = HashMap::new();
    for (small, base, is_prefix, is_detached) in inline_pairs::matches(records).unwrap_or_default() {
        let entry = attached.entry(base).or_insert_with(|| {
            order.push(base);
            Attached::default()
        });
        *if is_prefix { &mut entry.before } else { &mut entry.after } = Some(small);
        entry.is_detached[usize::from(!is_prefix)] = is_detached;
    }
    let consumed: HashSet<usize> = attached.values().flat_map(|a| [a.before, a.after]).flatten().collect();
    let mut lines = lines;
    let mut done = HashSet::new();
    let roots = order.iter().filter(|base| !consumed.contains(base));
    for base in roots.chain(&order) {
        merge_attached(*base, &mut lines, &attached, &mut Vec::new(), &mut done, size);
    }
    let mut at = 0..;
    lines.retain(|_| at.next().is_some_and(|i| !consumed.contains(&i)));
    lines.sort_by_key(|l| (l.row.unwrap_or(i64::MAX), l.run));
    lines
}

fn merge_attached(
    base: usize,
    lines: &mut [Line],
    attached: &HashMap<usize, Attached>,
    open: &mut Vec<usize>,
    done: &mut HashSet<usize>,
    size: Size,
) {
    if done.contains(&base) || open.contains(&base) {
        return;
    }
    open.push(base);
    let parts = attached.get(&base).copied().unwrap_or_default();
    let children: Vec<usize> = [parts.before, parts.after].into_iter().flatten().collect();
    for child in &children {
        merge_attached(*child, lines, attached, open, done, size);
    }
    let mut line = lines[base].clone();
    let sources = children.iter().map(|c| lines[*c].source).chain([line.source]).filter(|s| *s >= 0);
    line.source = sources.min().unwrap_or(line.source);
    line.only_formula &= children.iter().all(|c| lines[*c].only_formula);
    line.has_restored_scripts |= children.iter().any(|c| lines[*c].has_restored_scripts)
        || (parts.before.is_some() && parts.is_detached[0])
        || (parts.after.is_some() && parts.is_detached[1]);
    if let Some(prefix) = parts.before.map(|i| &lines[i]) {
        line.text = format!("{} {}", pyext::strip(&prefix.text), pyext::lstrip(&line.text));
        line.bbox = geom::union(&line.bbox, &prefix.bbox);
        line.chars.splice(0..0, prefix.chars.iter().cloned());
        line.split_from_row |= prefix.split_from_row;
        line.inline_math.extend(&prefix.inline_math);
    }
    if let Some(suffix) = parts.after.map(|i| &lines[i]) {
        line.text = format!("{}{}", pyext::rstrip(&line.text), pyext::strip(&suffix.text));
        line.bbox = geom::union(&line.bbox, &suffix.bbox);
        line.chars.extend(suffix.chars.iter().cloned());
        line.split_from_row |= suffix.split_from_row;
        line.inline_math.extend(&suffix.inline_math);
    }
    measure(&mut line, size);
    lines[base] = line;
    open.pop();
    done.insert(base);
}

/// Takes out lines of ornaments near the top of the page that serve as a
/// rule, and gives the rules.
pub fn split_ornaments(lines: Vec<Line>, size: Size) -> (Vec<Line>, Vec<Rule>) {
    let is_ornament = |line: &Line| {
        let bbox = geom::upright(&line.bbox, size, line.angle);
        let page = geom::upright_size(size, line.angle);
        let is_private = |c: &char| pyext::category(*c) == "Co";
        let is_shown = |c: &char| !pyext::is_space(*c) && (pyext::is_printable(*c) || is_private(c));
        let text: Vec<char> = line.text.chars().filter(is_shown).collect();
        let private = text.iter().filter(|c| is_private(c)).count();
        let mut counts: HashMap<char, usize> = HashMap::new();
        text.iter().for_each(|c| *counts.entry(*c).or_default() += 1);
        let repeated = counts.values().copied().max().unwrap_or(0);
        let width = geom::width(&bbox).max(0.0);
        let n = text.len() as f64;
        text.len() >= 8
            && private as f64 / n >= 0.8
            && repeated as f64 / n >= 0.8
            && width >= 0.4 * page[0]
            && width / geom::height(&bbox).max(0.1) >= 20.0
            && geom::center_y(&bbox) <= 0.2 * page[1]
    };
    let (ornaments, lines): (Vec<_>, Vec<_>) = lines.into_iter().partition(is_ornament);
    let rule = |line: &Line| {
        let height = geom::height(&geom::upright(&line.bbox, size, line.angle)).max(0.1);
        Rule { bbox: line.bbox, width: height.min(1.0), is_horizontal: !matches!(line.angle, 90 | 270) }
    };
    let rules = ornaments.iter().map(rule).collect();
    (lines, rules)
}

pub fn rules_of(lines: &[pdfdoc::paths::Line]) -> Vec<Rule> {
    let rule = |line: &pdfdoc::paths::Line| {
        let is_horizontal = line.orientation == pdfdoc::paths::Orientation::Horizontal;
        geom::coerce(line.bbox).map(|bbox| Rule { bbox, width: line.width.max(0.0), is_horizontal })
    };
    lines.iter().filter_map(rule).collect()
}

/// The runs a line falls into when some of its characters have other boxes.
fn split_runs(line: &Line, size: Size, boxes: &HashMap<usize, BBox>) -> Vec<Line> {
    let chars: Vec<&Arc<Char>> = line.chars.iter().filter(|c| !matches!(c.text.as_str(), "\r" | "\n")).collect();
    let flags: Vec<u8> = chars.iter().map(|c| u8::from(c.is_visible()) | u8::from(c.is_space()) << 1).collect();
    let own = chars.iter().map(|c| Some(c.bbox)).collect();
    let other = |(c, flag): (&&Arc<Char>, &u8)| if flag & 1 != 0 { boxes.get(&c.index).copied() } else { None };
    let others = chars.iter().zip(&flags).map(other).collect();
    let ranges = docvortex_core::geometry::visual_runs(own, others, flags, size, line.angle);
    let vertical = geom::upright(&line.bbox, size, line.angle);
    let is_split = ranges.len() > 1;
    let mut runs = Vec::new();
    for (index, (start, end, bbox)) in (0..).zip(ranges) {
        let members: Vec<Arc<Char>> = chars[start..end].iter().map(|c| (*c).clone()).collect();
        let text = normalize_run(&text_of(&members));
        let Some(bbox) = bbox.filter(|_| !text.is_empty()) else { continue };
        let local = geom::upright(&bbox, size, line.angle);
        let bbox = geom::turned(&[local[0], vertical[1], local[2], vertical[3]], size, line.angle);
        let mut run = Line::new(text, bbox, line.angle);
        run.chars = members;
        run.row = line.row;
        run.run = index;
        run.split_from_row = is_split;
        run.only_formula = line.only_formula;
        measure(&mut run, size);
        runs.push(run);
    }
    runs
}

/// A line that was split after its characters got other boxes.
pub struct Resplit {
    pub source: Id,
    pub parts: Vec<Id>,
}

/// Splits lines that turn out to run across two columns.
pub fn resplit_columns(
    lines: &mut Lines,
    ids: &[Id],
    size: Size,
    boxes: &HashMap<usize, BBox>,
    mut next_source: i64,
) -> (Vec<Id>, HashMap<i64, Resplit>) {
    if ids.is_empty() || boxes.is_empty() {
        return (ids.to_vec(), HashMap::new());
    }
    let mut out = Vec::new();
    let mut resplits = HashMap::new();
    for id in ids {
        let line = &lines[*id];
        let bbox = geom::upright(&line.bbox, size, line.angle);
        let page = geom::upright_size(size, line.angle);
        let middle = geom::center_y(&bbox);
        let is_body = line.kind.is_none()
            && geom::width(&bbox) >= 0.45 * page[0]
            && (0.07 * page[1]..=0.93 * page[1]).contains(&middle);
        let parts = if is_body { split_runs(line, size, boxes) } else { Vec::new() };
        let mut local: Vec<BBox> = parts.iter().map(|p| geom::upright(&p.bbox, size, p.angle)).collect();
        local.sort_by(|a, b| geom::order(a[0], b[0]));
        let is_split = matches!(local[..], [a, b]
            if geom::width(&a) >= 0.15 * page[0]
                && geom::width(&b) >= 0.15 * page[0]
                && b[0] - a[2] >= 0.02 * page[0]
                && a[2] <= 0.52 * page[0]
                && b[0] >= 0.48 * page[0]);
        if !is_split {
            out.push(*id);
            continue;
        }
        let line = line.clone();
        let mut members = Vec::new();
        for (index, mut part) in (0..).zip(parts) {
            part.source = if index == 0 { line.source } else { next_source };
            next_source += i64::from(index > 0);
            part.row = line.row;
            part.run = line.run + index;
            part.source_bbox = part.bbox;
            part.baseline = line.baseline;
            part.em = if line.em != 0.0 { line.em } else { part.height };
            part.split_from_row = true;
            part.keeps_split = line.keeps_split;
            part.kind = line.kind;
            part.only_formula = line.only_formula;
            part.is_scale_repaired = line.is_scale_repaired;
            members.push(lines.push(part));
        }
        out.extend(&members);
        resplits.insert(line.source, Resplit { source: *id, parts: members });
    }
    out.sort_by_key(|id| {
        let line = &lines[*id];
        (line.row.unwrap_or(i64::MAX), line.run, line.source)
    });
    (out, resplits)
}

/// Puts a lone small letter into the gap that a longer line leaves for it.
pub fn attach_interior_scripts(lines: &mut Lines, ids: Vec<Id>, size: Size) -> Vec<Id> {
    let is_letter = |c: &Char| c.single().is_some_and(pyext::is_alpha);
    let is_single = |line: &Line| {
        let mut chars = line.text.chars();
        line.is_upright()
            && line.kind.is_none()
            && line.chars.len() == 1
            && chars.next().is_some_and(pyext::is_alpha)
            && chars.next().is_none()
    };
    let singles: Vec<Id> = ids.iter().copied().filter(|id| is_single(&lines[*id])).collect();
    let mut consumed = HashSet::new();
    for small_id in singles {
        let small = &lines[small_id];
        let glyph = small.chars[0].clone();
        let Some([_, origin]) = glyph.origin.filter(|_| glyph.text == small.text) else { continue };
        let mut slots = Vec::new();
        for base_id in &ids {
            let base = &lines[*base_id];
            if !base.is_upright()
                || base.kind.is_some()
                || base.only_formula
                || base.height == 0.0
                || !(base.bbox[0] < small.bbox[0] && small.bbox[0] < base.bbox[2])
                || !(base.bbox[1] < origin && origin < base.bbox[3])
                || !(0.45..=0.78).contains(&(small.height / base.height))
            {
                continue;
            }
            // A capital that is not slanted needs the same small letter
            // after the line as well.
            let has_peer = |char_y: f64| {
                ids.iter().map(|id| (*id, &lines[*id])).any(|(id, other)| {
                    other.is_upright()
                        && id != small_id
                        && other.text == small.text
                        && (0.0..=3.0 * base.height).contains(&(other.bbox[0] - base.bbox[2]))
                        && (other.height - base.height).abs() < 0.12 * base.height
                        && other
                            .chars
                            .first()
                            .and_then(|c| c.origin)
                            .is_some_and(|p| (p[1] - char_y).abs() < 0.1 * base.height)
                })
            };
            for i in 0..base.chars.len().saturating_sub(2) {
                let c = &base.chars[i];
                let Some([_, char_y]) = c.origin.filter(|_| is_letter(c)) else { continue };
                if (i > 0 && !base.chars[i - 1].is_space())
                    || !base.chars[i + 1].is_space()
                    || !(0.0..=1.0).contains(&(small.bbox[0] - c.bbox[2]))
                    || small.bbox[2] > base.chars[i + 2].bbox[0]
                    || !(0.18..=0.6).contains(&((origin - char_y).abs() / base.height))
                {
                    continue;
                }
                let is_italic = c.font.flags & 64 != 0;
                let is_capital = c.single().is_some_and(pyext::is_upper);
                if !is_italic && !(is_capital && has_peer(char_y)) {
                    continue;
                }
                if normalize_run(&text_of(&base.chars)) == base.text {
                    slots.push((*base_id, i + 1, char_y));
                }
            }
        }
        let [(base_id, at, char_y)] = slots[..] else { continue };
        if lines[base_id].chars.iter().any(|c| c.index == glyph.index) {
            continue;
        }
        let (small_box, small_ink) = (small.bbox, small.ink);
        let base = &mut lines[base_id];
        base.interior_scripts.push((glyph.index, origin > char_y));
        base.chars.insert(at, glyph);
        base.text = normalize_run(&text_of(&base.chars));
        base.bbox = geom::union(&base.bbox, &small_box);
        if let (Some(a), Some(b)) = (base.ink, small_ink) {
            base.ink = Some(geom::union(&a, &b));
        }
        measure(base, size);
        consumed.insert(small_id);
    }
    ids.into_iter().filter(|id| !consumed.contains(id)).collect()
}

/// The median width of the characters, kept with the line.
pub fn glyph_width(line: &Line, size: Size) -> Option<f64> {
    if line.glyph_width.is_some() {
        return line.glyph_width;
    }
    let boxes = line.chars.iter().filter(|c| c.is_visible());
    let boxes = boxes.filter_map(|c| geom::clip(geom::coerce(c.bbox)?, size));
    let widths: Vec<f64> = boxes.map(|b| geom::width(&geom::upright(&b, size, line.angle)).max(0.1)).collect();
    (!widths.is_empty()).then(|| geom::median(widths))
}

/// Lines that end a paragraph with "▲" in a run of its own: the numbers of
/// their runs, and the line they make together.
pub type TerminalRows = Vec<(BTreeSet<i64>, Line)>;

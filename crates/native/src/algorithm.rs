//! Listings of algorithms with numbered lines that were taken for tables: the
//! port of `algorithm_projection.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use pyext::re;

use crate::geom::{self, BBox};
use crate::model::Char;
use crate::spatial;

/// The numbers of the lines, if the text is such a listing.
pub fn labels(content: &str) -> Vec<String> {
    if !re!(r"(?i)^\s*(?:algorithm|算法)\s*\d+\s*[:：.]").is_match(content) {
        return Vec::new();
    }
    let marker = re!(r"^( *)([0-9]{1,4})([.:]?)(?:\s+|$)(.*)");
    let control = re!(r"(?i)^(?:for|while|if|else|return|repeat|until)\b");
    let (mut numbers, mut labels): (Vec<i64>, Vec<String>) = Default::default();
    let mut controls = 0;
    let mut edges = None;
    for row in pyext::split_lines(pyext::lstrip(content)).into_iter().skip(1) {
        let Some(found) = marker.captures(row) else { continue };
        let (Some(number), Some(point), Some(rest)) = (found.get(2), found.get(3), found.get(4)) else { continue };
        let (left, right) = *edges.get_or_insert((number.start(), number.end()));
        if number.start() == left || number.end() == right {
            numbers.push(number.as_str().parse().unwrap_or(0));
            labels.push(format!("{}{}", number.as_str(), point.as_str()));
            controls += usize::from(control.is_match(rest.as_str()));
        }
    }
    let is_listing = numbers.len() >= 3 && controls >= 2 && numbers.windows(2).all(|w| w[1] == w[0] + 1);
    if is_listing { labels } else { Vec::new() }
}

/// A visible character with its origin.
#[derive(Clone, Copy)]
struct Glyph<'a> {
    char: &'a Char,
    x: f64,
    y: f64,
}

impl Glyph<'_> {
    fn text(&self) -> &str {
        &self.char.text
    }

    fn right(&self) -> f64 {
        self.char.bbox[2]
    }
}

fn hundredths(v: f64) -> i64 {
    (pyext::round_n(v, 2) * 100.0).round() as i64
}

/// The most frequent value, the first of several.
fn most_common(values: impl Iterator<Item = f64>) -> Option<f64> {
    let mut counts: Vec<(i64, usize)> = Vec::new();
    for value in values.map(hundredths) {
        match counts.iter_mut().find(|(v, _)| *v == value) {
            Some((_, count)) => *count += 1,
            None => counts.push((value, 1)),
        }
    }
    let best = counts.into_iter().reduce(|a, b| if b.1 > a.1 { b } else { a })?;
    Some(best.0 as f64 / 100.0)
}

/// The numbers at the left edge, each with its baseline.
fn markers<'a>(glyphs: &[Glyph<'a>], labels: &[String], em: f64) -> Option<Vec<(f64, Vec<Glyph<'a>>)>> {
    let left = geom::smallest(glyphs.iter().map(|g| g.x))?;
    let mut gutter: BTreeMap<i64, Vec<Glyph>> = BTreeMap::new();
    for glyph in glyphs.iter().filter(|g| left <= g.x && g.x <= left + 0.9 * em) {
        if "0123456789.:".contains(glyph.text()) {
            gutter.entry(hundredths(glyph.y)).or_default().push(*glyph);
        }
    }
    let mut rows = Vec::new();
    for (y, mut row) in gutter {
        let y = y as f64 / 100.0;
        row.sort_by(|a, b| geom::order(a.x, b.x));
        let end = row[row.len() - 1].right();
        if glyphs.iter().any(|g| (g.y - y).abs() <= 0.05 * em && g.x > end) {
            rows.push((y, row));
        }
    }
    let texts = rows.iter().map(|(_, row)| row.iter().map(Glyph::text).collect::<String>());
    let is_even = rows.windows(2).all(|w| (0.9 * em..=2.5 * em).contains(&(w[1].0 - w[0].0)));
    (texts.eq(labels.iter().cloned()) && is_even).then_some(rows)
}

/// Where a character stands, and whether it is a tall bracket.
fn place(glyph: &Glyph, em: f64) -> Option<(f64, bool)> {
    let ink = glyph.char.tight.filter(|b| matches!(glyph.text(), "(" | ")") && geom::height(b) >= 1.05 * em);
    let Some(ink) = ink else { return Some((glyph.y, false)) };
    (geom::height(&ink) <= 1.55 * em).then(|| (geom::center_y(&ink) + 0.24 * em, true))
}

type Members<'a> = Vec<(Glyph<'a>, bool)>;

/// The heading and what stands beside each number.
fn group<'a>(glyphs: &[Glyph<'a>], markers: &[(f64, Vec<Glyph>)], em: f64) -> Option<(f64, Vec<Members<'a>>)> {
    let numbers: BTreeSet<usize> = markers.iter().flat_map(|(_, row)| row.iter().map(|g| g.char.index)).collect();
    let bases: Vec<f64> = markers.iter().map(|(y, _)| *y).collect();
    let mut groups: Vec<Members> = vec![Vec::new(); bases.len() + 1];
    for glyph in glyphs.iter().filter(|g| !numbers.contains(&g.char.index)) {
        let (y, is_tall) = place(glyph, em)?;
        if y < bases[0] - 0.7 * em {
            groups[0].push((*glyph, is_tall));
            continue;
        }
        let at = bases.partition_point(|base| *base < y);
        let mut near: Vec<usize> = (at.saturating_sub(2)..bases.len().min(at + 2)).collect();
        near.sort_by(|a, b| geom::order((bases[*a] - y).abs(), (bases[*b] - y).abs()));
        let [nearest, other, ..] = near[..] else { return None };
        let offset = (bases[nearest] - y).abs();
        if offset > 0.52 * em || (bases[other] - y).abs() - offset < 0.13 * em {
            return None;
        }
        groups[nearest + 1].push((*glyph, is_tall));
    }
    if groups.iter().any(Vec::is_empty) {
        return None;
    }
    let heading = most_common(groups[0].iter().map(|(g, _)| g.y))?;
    Some((heading, groups))
}

struct Row {
    text: String,
    start: f64,
    /// Has something that plain text shows wrongly.
    has_formula: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Script {
    Prime,
    Raised,
    Lowered,
}

/// The text of a row with `^{…}` and `_{…}`.
fn write(mut row: Members, base: f64, em: f64) -> Option<Row> {
    row.sort_by(|(a, _), (b, _)| geom::order(a.x, b.x).then(a.char.index.cmp(&b.char.index)));
    let (mut body, mut scripts, mut tall) = (Vec::new(), Vec::new(), String::new());
    for (glyph, is_tall) in row {
        let text = glyph.text();
        let offset = glyph.y - base;
        if text.chars().any(|c| matches!(c, '\'' | '"' | '`' | '\u{fffd}') || u32::from(c) < 32) {
            return None;
        }
        if is_tall {
            tall.push_str(text);
        }
        if is_tall || offset.abs() <= 0.09 * em {
            body.push(glyph);
            continue;
        }
        if offset.abs() > 0.47 * em || glyph.char.font.size > 0.84 * em {
            return None;
        }
        let kind = if offset < 0.0 && text == "′" {
            Script::Prime
        } else if re!(r"^[\w,]+\Z").is_match(text) {
            if offset > 0.0 { Script::Lowered } else { Script::Raised }
        } else {
            return None;
        };
        scripts.push((glyph, kind));
    }
    if body.is_empty() || !matches!(&*tall, "" | "()") {
        return None;
    }
    let has_formula = !scripts.is_empty() || !tall.is_empty();
    let mut attached: HashMap<(usize, Script), Vec<Glyph>> = HashMap::new();
    let mut parent = 0;
    for (glyph, kind) in scripts {
        while body.get(parent).is_some_and(|g| g.x < glyph.x) {
            parent += 1;
        }
        let owner = parent.checked_sub(1).filter(|i| pyext::all(body[*i].text(), pyext::is_alnum))?;
        let own = attached.entry((owner, kind)).or_default();
        let gap = glyph.x - own.last().unwrap_or(&body[owner]).right();
        if !(-0.24 * em <= gap && gap <= 0.31 * em) {
            return None;
        }
        own.push(glyph);
    }
    let is_separator = |text: &str| text.chars().count() == 1 && ",;:+-<>≤≥∈←→=−".contains(text);
    let mut out = String::new();
    let (mut edge, mut previous) = (0.0, "");
    for (i, glyph) in body.iter().enumerate() {
        let text = glyph.text();
        let gap = if is_separator(text) || is_separator(previous) { 0.18 } else { 0.23 };
        if !out.is_empty() && glyph.x - edge >= gap * em && !",;:)]}".contains(text) && !"([{.".contains(previous) {
            out.push(' ');
        }
        out.push_str(text);
        edge = glyph.right();
        for (kind, open, close) in [(Script::Prime, "", ""), (Script::Raised, "^{", "}"), (Script::Lowered, "_{", "}")]
        {
            let Some(own) = attached.get(&(i, kind)) else { continue };
            out.push_str(open);
            own.iter().for_each(|g| out.push_str(g.text()));
            out.push_str(close);
            edge = own.iter().fold(edge, |edge, g| edge.max(g.right()));
        }
        previous = text;
    }
    Some(Row { text: out, start: body[0].x, has_formula })
}

/// The listing with its indents and formulas, or `content` if it is none.
pub fn project(chars: &[Arc<Char>], bbox: &BBox, angle: i32, content: String) -> String {
    let labels = if angle == 0 { labels(&content) } else { Vec::new() };
    if labels.is_empty() {
        return content;
    }
    rewrite(chars, bbox, &labels, &content).unwrap_or(content)
}

fn rewrite(chars: &[Arc<Char>], bbox: &BBox, labels: &[String], content: &str) -> Option<String> {
    let visible = spatial::within(chars, bbox).into_iter().filter(|c| c.has_text());
    let glyph = |c| {
        let c: &Arc<Char> = c;
        let [x, y] = c.origin.filter(|_| !c.is_generated)?;
        Some(Glyph { char: c, x, y })
    };
    let glyphs: Vec<Glyph> = visible.map(glyph).collect::<Option<_>>()?;
    let em = most_common(glyphs.iter().map(|g| g.char.font.size)).filter(|em| *em > 0.0)?;
    let markers = markers(&glyphs, labels, em)?;
    let (heading, groups) = group(&glyphs, &markers, em)?;
    let bases = std::iter::once(heading).chain(markers.iter().map(|(y, _)| *y));
    let rows: Vec<Row> =
        groups.into_iter().zip(bases).map(|(row, base)| write(row, base, em)).collect::<Option<_>>()?;
    if pyext::split_lines(pyext::strip(content)).len() == rows.len() && !rows.iter().any(|r| r.has_formula) {
        return None;
    }
    let (heading, body) = rows.split_first()?;
    let starts: BTreeSet<i64> = body.iter().map(|r| hundredths(r.start)).collect();
    let starts: Vec<f64> = starts.into_iter().map(|v| v as f64 / 100.0).collect();
    let gaps: Vec<f64> = starts.windows(2).map(|w| w[1] - w[0]).filter(|gap| *gap > 0.7 * em).collect();
    let pitch = if gaps.is_empty() { em } else { geom::median(gaps) };
    let levels: Vec<f64> = body.iter().map(|r| (r.start - starts[0]) / pitch).collect();
    if levels.iter().any(|level| (level - pyext::round0(*level)).abs() > 0.12) {
        return None;
    }
    let spread =
        |values: Vec<f64>| geom::largest(values.iter().copied()).unwrap_or(0.0) - geom::smallest(values).unwrap_or(0.0);
    let is_left = spread(markers.iter().map(|(_, m)| m[0].x).collect())
        < spread(markers.iter().map(|(_, m)| m[m.len() - 1].right()).collect());
    let width = labels.iter().map(String::len).max().unwrap_or(0);
    let mut lines = vec![heading.text.clone()];
    for ((label, level), row) in labels.iter().zip(levels).zip(body) {
        let label = if is_left { format!("{label:<width$}") } else { format!("{label:>width$}") };
        lines.push(format!("{label} {}{}", "  ".repeat(pyext::round0(level).max(0.0) as usize), row.text));
    }
    let text = lines.join("\n");
    (self::labels(&text) == labels).then_some(text)
}

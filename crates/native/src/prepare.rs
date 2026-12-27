//! What lines keep when their characters are let go, and the rows that end a
//! proof with a mark.

use std::collections::{BTreeSet, HashMap};
use std::sync::Arc;

use pyext::re;

use crate::captions;
use crate::formulas::text;
use crate::geom::{self, BBox, Size};
use crate::lines;
use crate::merging;
use crate::model::{Char, CjkStyle, Id, Line, Lines, Row, Rule};

/// The end of a proof.
const END: &str = "▲";

/// A row with a mark at the right edge, and the sources of its parts.
pub type LastRow = (BTreeSet<i64>, Line);

pub fn mark_captions(lines: &mut Lines, ids: &[Id]) {
    for id in ids {
        let line = &mut lines[*id];
        line.starts_caption |= line.is_upright() && captions::is_caption(&line.text);
    }
}

/// Whether a fraction stands in the row.
fn has_fraction(members: &[&Line], rules: &[Rule], em: f64) -> bool {
    let Some(bounds) = geom::hull(members.iter().map(|l| l.ink_or_box()).collect::<Vec<_>>().iter()) else {
        return false;
    };
    rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox).any(|bar| {
        let is_inside =
            bounds[0] <= bar[0] && bar[0] < bar[2] && bar[2] <= bounds[2] && bounds[1] < bar[1] && bar[1] < bounds[3];
        if !is_inside {
            return false;
        }
        let glyphs = members.iter().flat_map(|l| &l.chars).filter(|c| c.has_text()).filter_map(|c| c.tight);
        let glyphs: Vec<BBox> = glyphs.filter(|b| (bar[0]..=bar[2]).contains(&geom::center_x(b))).collect();
        glyphs.iter().any(|b| (0.0..em).contains(&(bar[1] - b[3])))
            && glyphs.iter().any(|b| (0.0..em).contains(&(b[1] - bar[3])))
    })
}

/// The row that a mark ends, and the lines it is made of.
fn host<'a>(
    marker: &Line,
    all: &[&'a Line],
    barriers: &[BBox],
    size: Size,
    rules: &[Rule],
) -> Option<(Line, Vec<&'a Line>)> {
    let glyphs: Vec<_> = marker.chars.iter().filter(|c| c.has_text()).collect();
    if !matches!(glyphs[..], [glyph] if &*glyph.text == END) || marker.row.is_none() {
        return None;
    }
    let bbox = marker.ink_or_box();
    let em = geom::height(&bbox).max(marker.height);
    let is_peer = |line: &&&Line| {
        let ink = line.ink_or_box();
        !std::ptr::eq(**line, marker) && line.is_upright() && ink[3].min(bbox[3]) > ink[1].max(bbox[1])
    };
    let peers: Vec<&Line> = all.iter().filter(is_peer).copied().collect();
    if peers.iter().any(|l| l.bbox[2] > bbox[0]) {
        return None;
    }
    let last = geom::first_max(peers.iter().copied(), |l| l.bbox[2])?;
    if last.row != marker.row {
        return None;
    }
    let words = |text: &str| re!(r"\b[A-Za-z]{3,}\b").count(text);
    let is_prose = |line: &&&Line| {
        !std::ptr::eq(**line, last)
            && line.is_upright()
            && (line.bbox[2] - marker.bbox[2]).abs() <= 1.5 * em
            && words(&line.text) >= 3
    };
    let prose: Vec<&Line> = all.iter().filter(is_prose).copied().collect();
    if prose.is_empty() {
        return None;
    }
    let mut members = vec![last];
    if words(&last.text) < 2 || last.baseline.is_none() {
        let by_source: HashMap<i64, &Line> = peers.iter().map(|l| (l.source, *l)).collect();
        while let Some(previous) = by_source.get(&(members[0].source - 1)) {
            let (left, right) = (previous.ink_or_box(), members[0].ink_or_box());
            if !(-em..=em).contains(&(right[0] - left[2])) || left[0] > right[0] + em {
                break;
            }
            members.insert(0, previous);
        }
    }
    let first = members[0];
    let baseline = first.baseline?;
    if members.iter().any(|l| l.kind.is_some()) || !(bbox[1] - 0.25 * em..=bbox[3] + 0.3 * em).contains(&baseline) {
        return None;
    }
    let text = members.iter().map(|l| l.text.as_str()).collect::<Vec<_>>().join(" ");
    let found = re!(r"\b[A-Za-z]{2,}\b").find_all(&text);
    if !found.iter().any(|word| word.len() >= 3) {
        return None;
    }
    let has_neighbor = prose.iter().any(|l| (l.bbox[0] - first.bbox[0]).abs() <= 2.0 * em);
    if members.len() > 1 {
        if !has_neighbor
            || has_fraction(&members, rules, em)
            || !re!(r"^[A-Za-z]{2,}\s").is_match(&first.text)
            || found.len() < 2
            || members.iter().any(|l| geom::height(&l.ink_or_box()) > 2.0 * em)
        {
            return None;
        }
    } else if found.len() < 3 || re!(r"[=∈≤≥]").is_match(&first.text) {
        let follows = prose.iter().any(|l| {
            let pitch = first.bbox[1] - l.bbox[1];
            0.0 < pitch && pitch < 3.0 * em
        });
        if !has_neighbor || !(follows || found.len() >= 2 && re!(r"^[a-z]{2,}\s").is_match(&first.text)) {
            return None;
        }
    } else if !prose.iter().any(|l| l.bbox[0] <= first.bbox[0] + 2.0 * em) {
        return None;
    }
    let whole = members.iter().fold(marker.bbox, |b, l| geom::union(&b, &l.bbox));
    let overlaps = |b: &BBox| whole[2].min(b[2]) > whole[0].max(b[0]) && whole[3].min(b[3]) > whole[1].max(b[1]);
    if barriers.iter().any(overlaps) {
        return None;
    }
    if members.len() == 1 {
        return Some((first.clone(), members));
    }
    let rows: Vec<Row> = members.iter().map(|l| (*l, l.bbox)).collect();
    Some((merging::join_group(&rows, size), members))
}

/// Rows of text that end with the mark of a proof.
pub fn last_rows(lines: &[&Line], barriers: &[BBox], size: Size, rules: &[Rule]) -> Vec<LastRow> {
    let mut rows: Vec<LastRow> = Vec::new();
    for marker in lines.iter().filter(|l| l.is_upright() && pyext::strip(&l.text) == END) {
        let Some((mut line, members)) = host(marker, lines, barriers, size, rules) else { continue };
        let sources: BTreeSet<i64> = members.iter().map(|l| l.source).chain([marker.source]).collect();
        if rows.iter().any(|(known, _)| !known.is_disjoint(&sources)) {
            continue;
        }
        line.ink = Some(geom::union(&line.ink_or_box(), &marker.ink_or_box()));
        line.source_bbox = geom::union(&line.source_bbox, &marker.source_bbox);
        line.bbox = geom::union(&line.bbox, &marker.bbox);
        line.text = format!("{} {END}", pyext::rstrip(&line.text));
        line.chars.extend(marker.chars.iter().cloned());
        line.ends_paragraph = true;
        line.read_markers();
        rows.push((sources, line));
    }
    rows
}

/// Puts such rows in the place of their parts.
pub fn replace_rows(lines: &mut Lines, ids: &[Id], rows: Vec<LastRow>) -> Vec<Id> {
    let mut hosts: HashMap<i64, Line> = HashMap::new();
    let mut taken: BTreeSet<i64> = BTreeSet::new();
    for (sources, line) in rows {
        taken.extend(sources);
        hosts.insert(line.source, line);
    }
    let mut out = Vec::with_capacity(ids.len());
    for id in ids {
        let source = lines[*id].source;
        if let Some(line) = hosts.get(&source) {
            out.push(lines.push(line.clone()));
        } else if !taken.contains(&source) {
            out.push(*id);
        }
    }
    out
}

/// Whether the line begins with a raised number, as a note does.
fn has_raised_number(line: &Line) -> bool {
    let shown: Vec<&Char> = line.chars.iter().map(|c| &**c).filter(|c| c.has_text()).collect();
    let count = shown.iter().take_while(|c| pyext::all(&c.text, pyext::is_digit)).count();
    if !line.is_upright() || !(1..=3).contains(&count) || shown.len() < count + 3 {
        return false;
    }
    let (mark, body) = shown.split_at(count);
    let body = &body[..body.len().min(8)];
    let sizes = |chars: &[&Char]| geom::median(chars.iter().map(|c| c.font.size));
    let heights = |chars: &[&Char]| geom::median(chars.iter().map(|c| c.bbox[3] - c.bbox[1]));
    let baseline = |chars: &[&Char]| {
        let origins: Vec<f64> = chars.iter().filter_map(|c| c.origin).map(|o| o[1]).collect();
        (!origins.is_empty()).then(|| geom::median(origins))
    };
    let (size, height) = (sizes(body), heights(body));
    height > 0.0
        && (size > 0.0 && sizes(mark) <= 0.82 * size || heights(mark) <= 0.75 * height)
        && baseline(body).zip(baseline(mark)).is_some_and(|(b, m)| b - m >= 0.15 * height)
}

/// Where the title begins after its number.
pub fn title_left(line: &Line) -> f64 {
    if let Some(left) = line.title_label_left {
        return left;
    }
    if re!(r"^\d+(?:\.\d+)*\s+[^\W\d_]").is_match(&line.text) {
        let first = line.chars.iter().find(|c| pyext::all(&c.text, pyext::is_alpha));
        if let Some(first) = first {
            return first.bbox[0];
        }
    }
    if re!(r"^(?:[A-Za-z]|\d{1,2})[.)]\s+").is_match(&line.text) {
        let after = line.chars.iter().skip_while(|c| !matches!(&*c.text, "." | ")")).skip(1);
        if let Some(first) = after.into_iter().find(|c| c.has_text()) {
            return first.bbox[0];
        }
    }
    line.bbox[0]
}

/// The bold end of a title and the text that follows it in the same line.
pub(crate) fn title_and_text(line: &Line, size: Size) -> Option<Box<(Line, Line)>> {
    let is_bold = |c: &&Arc<Char>| c.font.weight >= 600;
    let count = line.chars.iter().take_while(is_bold).count();
    let (title, rest) = line.chars.split_at(count);
    let text = |chars: &[Arc<Char>]| {
        let text: String = chars.iter().map(|c| &*c.text).collect();
        pyext::strip(&text).to_string()
    };
    let (tail, body) = (text(title), text(rest));
    if title.is_empty()
        || !(1..=3).contains(&pyext::split_ws(&tail).count())
        || !tail.ends_with(['.', ':', '。', '：'])
        || pyext::split_ws(&body).count() < 4
        || rest.iter().any(|c| c.has_text() && c.font.weight > 500)
    {
        return None;
    }
    let part = |text: String, chars: &[Arc<Char>]| {
        let bbox = geom::hull(chars.iter().filter(|c| c.has_text()).map(|c| &c.bbox))?;
        let mut part = Line { text, bbox, source_bbox: bbox, ink: None, wrapped_title: None, ..line.clone() };
        part.chars = chars.to_vec();
        part.read_markers();
        lines::measure(&mut part, size);
        part.glyphs = crate::glyphs::of_chars(chars.iter().map(|c| &**c));
        part.chars.clear();
        Some(part)
    };
    Some(Box::new((part(tail, title)?, part(body, rest)?)))
}

/// Notes what later steps ask of the characters, and lets these go.
pub fn release_chars(lines: &mut Lines, ids: &[Id], size: Size) {
    for id in ids {
        let line = &lines[*id];
        let cjk: Vec<&Char> =
            line.chars.iter().map(|c| &**c).filter(|c| re!(r"^[\u4e00-\u9fff]\Z").is_match(&c.text)).collect();
        let cjk = cjk.first().map(|c| CjkStyle {
            font: (
                c.font.signature.as_ref().map_or(String::new(), |s| s.name.clone()),
                c.font.flags,
                c.font.weight.into(),
            ),
            height: geom::median(cjk.iter().map(|c| c.bbox[3] - c.bbox[1])),
        });
        let shown: Vec<usize> =
            line.chars.iter().filter(|c| c.has_text() && !c.is_generated).map(|c| c.index).collect();
        let next = || {
            let next = ids.iter().rev().map(|id| &lines[*id]).find(|l| l.source == line.source + 1);
            next.is_some_and(|l| l.text.chars().next().is_some_and(pyext::is_lower))
        };
        let run_in = re!(r"(?i)^(?:Theorem|Example|Lemma|Definition|Remark)\s+(?:[A-Z]\.)?\d+(?:\.\d+)*\.\s+(?=\S)");
        let run_in = run_in.find(&line.text);
        let leads_two = run_in.clone().is_some_and(|found| {
            next()
                && !pyext::rstrip(&line.text).ends_with(['.', '!', '?', ':', ';'])
                && re!(r"\b[A-Za-z]{2,}\b").count(&line.text[found.end..]) >= 4
        });
        let has_raised = has_raised_number(line);
        let words = text::math_words(line);
        let width = lines::glyph_width(line, size);
        let glyphs = crate::glyphs::of_line(line);
        let mut visible = line.chars.iter().filter(|c| c.has_text());
        let edges = (visible.clone().next(), visible.next_back());
        let edges = (edges.0.and_then(|c| c.font.signature.clone()), edges.1.and_then(|c| c.font.signature.clone()));
        let left = title_left(line);

        let line = &mut lines[*id];
        line.cjk = cjk.or(line.cjk.take());
        line.glyph_width = width;
        line.starts_lowercase = pyext::lstrip(&line.text).chars().next().is_some_and(pyext::is_lower);
        if let (Some(first), Some(last)) = (shown.first(), shown.last()) {
            line.paint_samples = vec![*first, shown[shown.len() / 2], *last];
        }
        line.starts_footnote |= has_raised;
        line.math_words = words;
        line.glyphs = glyphs;
        if !line.chars.is_empty() && line.is_upright() {
            line.edge_fonts = edges;
        }
        line.leads_run_in = run_in.is_some();
        if line.leads_run_in {
            line.may_lead_two_lines = leads_two;
        }
        line.title_label_left = Some(left);
        if let Some(parts) = title_and_text(line, size) {
            line.wrapped_title = Some(parts);
        }
        line.chars.clear();
    }
}

//! The titles of sections, by their numbers, their words or the text around
//! them.

use std::collections::{BTreeSet, HashMap};

use pyext::re;

use super::profile::Body;
use super::{
    angles, covers, hull_of, is_inside, is_open, is_title_or_open, normal, physical_gaps, set_title, sort_rows,
    usual_height, words,
};
use crate::evidence::is_bold_line;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::model::{Char, Id, Item, Kind, Line, Lines, Row};

fn scale(line: &Line) -> f64 {
    lanes::scale(line, &line.bbox)
}

fn font_scale(line: &Line) -> f64 {
    lanes::font_scale(line, &line.bbox)
}

fn is_heavy(line: &Line) -> bool {
    line.weight.unwrap_or(0.0) >= 600.0
}

/// The upright lines of the page that a test lets pass.
fn upright(lines: &Lines, ids: &[Id], test: impl Fn(&Line) -> bool) -> Vec<Id> {
    ids.iter().copied().filter(|id| lines[*id].is_upright() && test(&lines[*id])).collect()
}

/// Whether the text begins with the number or letter of a section.
fn has_number(text: &str) -> bool {
    re!(r"^(?:\d+(?:\.\d+)*\.?|[A-Z])(?:\s|$)").is_match(text)
}

/// Finds bold titles that begin with a number. `appendix_only` takes only
/// letters; `keeps_roles` leaves lines alone that are known as no titles.
pub fn classify_numbered(
    lines: &mut Lines,
    ids: &[Id],
    size: Size,
    containers: &[BBox],
    appendix_only: bool,
    keeps_roles: bool,
) {
    let available = upright(lines, ids, is_title_or_open);
    for id in &available {
        let line = &lines[*id];
        let is_free = |l: &Line| !keeps_roles || !l.cannot_be_title;
        let text = pyext::strip(&line.text);
        if !is_free(line)
            || line.title_band.is_some() && line.is_structural_title
            || appendix_only && !re!(r"^[A-Z](?:\s|$)").is_match(text)
            || !re!(r"^(?:\d+(?:\.\d+)*\.?|[A-Z])(?:\s|$|[-–—]\s*(?=[A-Z]))").is_match(text)
        {
            continue;
        }
        let height = scale(line);
        let mut members = vec![*id];
        if re!(r"^(?:\d+(?:\.\d+)*\.?|[A-Z])\Z").is_match(text) {
            let is_label = |other: &&Id| {
                let l = &lines[**other];
                *other != id
                    && is_free(l)
                    && l.bbox[0] >= line.bbox[2]
                    && l.bbox[0] - line.bbox[2] <= 2.0 * height
                    && geom::overlap_y(&l.bbox, &line.bbox) >= 0.6
            };
            let label = geom::first_min(available.iter().filter(is_label), |other| lines[**other].bbox[0]);
            let Some(label) = label else { continue };
            members.push(*label);
        }
        let body = &lines[members[members.len() - 1]];
        let parts: Vec<&str> = members.iter().map(|id| pyext::strip(&lines[*id].text)).collect();
        let label = parts.join(" ");
        let bounds = hull_of(&lines.view(&members));
        if !is_bold_line(body)
            || body.font_coverage < 0.75
            || words(&label) > 15
            || !re!(r"[A-Za-z\u3400-\u9fff]").is_match(&body.text)
            || re!(r"^[A-Z](?:\s+[A-Z])*\Z").is_match(pyext::strip(&body.text))
            || re!(r"^\d{4,}(?:\s|$)").is_match(&label)
            || re!(r"[.!?。！？:：;；,，]$").is_match(&label)
            || geom::width(&bounds) > 0.8 * size[0]
            || containers.iter().any(|c| geom::overlap_x(&bounds, c) > 0.5 && geom::overlap_y(&bounds, c) > 0.5)
        {
            continue;
        }
        let peers = lines.view(&available);
        if keeps_roles
            && (is_quantity(&label, &bounds, height, &peers) || is_item(line, body, &label, &bounds, height, &peers))
        {
            continue;
        }
        if words(&label) >= 5 {
            let goes_on = |other: &&Id| {
                let l = &lines[**other];
                let (left, below) = (l.bbox[0] - bounds[0], l.bbox[1] - bounds[3]);
                !members.contains(other)
                    && is_free(l)
                    && (height < left && left <= 3.0 * height
                        || left.abs() <= 0.25 * height && !has_number(pyext::strip(&l.text)))
                    && (-0.25 * height..=0.75 * height).contains(&below)
                    && geom::center_y(&l.bbox) > geom::center_y(&bounds) + 0.5 * height
                    && l.bbox[2] <= bounds[2] + height
                    && is_bold_line(l)
                    && body.font == l.font
                    && (0.9..=1.1).contains(&(scale(l) / height))
            };
            let next = geom::first_min(available.iter().filter(goes_on), |other| lines[**other].bbox[1]);
            members.extend(next);
        }
        let band = line.source;
        for id in members {
            set_title(&mut lines[id], band);
            lines[id].cannot_be_title = false;
        }
    }
    if !appendix_only {
        classify_roman(lines, ids, size, containers);
    }
    classify_repaired(lines, ids, size, containers);
}

/// Whether a number with its unit stands after an equals sign.
fn is_quantity(label: &str, bounds: &BBox, height: f64, lines: &[&Line]) -> bool {
    let is_sign = |l: &&Line| {
        matches!(pyext::strip(&l.text), "=" | "≈" | "≃" | "≅" | "≠" | "≤" | "≥" | "<" | ">")
            && (0.0..=0.65 * height).contains(&(bounds[0] - l.bbox[2]))
            && geom::overlap_y(bounds, &l.bbox) >= 0.8
    };
    re!(r"^\d+(?:[.,]\d+)?\s+[A-Za-z\u{b5}\u{3bc}\u{3a9}\u{b0}]{1,3}(?:[−–-]?\d+)?\Z").is_match(label)
        && lines.iter().any(is_sign)
}

/// The number at the start of an item: what comes before its last part, and
/// that part.
fn counter(text: &str) -> Option<(Vec<&str>, i64)> {
    let found = re!(r"^\s*(\d+(?:\.\d+)*)\.?\s+").captures(text)?;
    let mut parts: Vec<&str> = found.get(1)?.as_str().split('.').collect();
    let last = pyext::parse_int(parts.pop()?)?;
    Some((parts, last))
}

/// Whether the line is an item of a numbered list of sentences.
fn is_item(line: &Line, body: &Line, label: &str, bounds: &BBox, height: f64, lines: &[&Line]) -> bool {
    let Some((chapter, number)) = counter(label).filter(|_| words(label) >= 8 && body.font.is_some()) else {
        return false;
    };
    let is_peer = |peer: &&Line| {
        !std::ptr::eq(*peer, line)
            && (peer.bbox[0] - bounds[0]).abs() <= 0.4 * height
            && peer.font == body.font
            && words(&peer.text) >= 7
            && re!(r"[.!?;:,]$").is_match(pyext::rstrip(&peer.text))
            && counter(&peer.text).is_some_and(|(own, other)| own == chapter && (number - other).abs() == 1)
    };
    let goes_on = |other: &&Line| {
        !std::ptr::eq(*other, line)
            && !std::ptr::eq(*other, body)
            && other.kind.is_none()
            && other.font == body.font
            && other.font_coverage >= 0.75
            && (0.85 * height..=1.15 * height).contains(&scale(other))
            && (0.6 * height..=3.5 * height).contains(&(other.bbox[0] - bounds[0]))
            && (-0.15 * height..=0.42 * height).contains(&(other.bbox[1] - bounds[3]))
            && geom::center_y(&other.bbox) > geom::center_y(bounds) + 0.5 * height
            && other.bbox[2] <= bounds[2] + 0.25 * height
            && re!(r"^[a-z][A-Za-z]+\s+\S+").is_match(pyext::strip(&other.text))
    };
    lines.iter().any(is_peer) && lines.iter().any(goes_on)
}

/// Finds heavy titles above text where the file states heights that are far
/// too large.
fn classify_repaired(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox]) {
    let own = ids.iter().map(|id| &lines[*id]);
    let repaired: Vec<f64> =
        own.filter(|l| l.is_scale_repaired && geom::height(&l.source_bbox) >= 4.0 * scale(l)).map(scale).collect();
    if repaired.len() < 6 {
        return;
    }
    let em = geom::median(repaired);
    let available = upright(lines, ids, is_title_or_open);
    for id in &available {
        let line = &lines[*id];
        let (b, text) = (&line.bbox, pyext::strip(&line.text));
        if !is_heavy(line)
            || line.font_coverage < 0.4
            || !(0.85 * em..=1.5 * em).contains(&scale(line))
            || !(2..=20).contains(&words(text))
            || re!(r"^[\d•●▪]").is_match(text)
            || re!(r"[.!?。！？]$").is_match(text)
            || line.starts_caption
            || line.only_formula
            || !line.inline_math.is_empty()
            || geom::width(b) > 0.85 * size[0]
            || is_inside(b, containers)
        {
            continue;
        }
        let others = || available.iter().filter(|other| *other != id).map(|other| &lines[*other]);
        if others().any(|l| geom::overlap_y(&l.bbox, b) >= 0.6) {
            continue;
        }
        let is_text = |l: &&Line| {
            l.weight.filter(|w| *w != 0.0).unwrap_or(400.0) < 600.0
                && (-0.25 * em..=2.5 * em).contains(&(l.bbox[0] - b[0]))
                && (0.2 * em..=8.0 * em).contains(&(l.bbox[1] - b[3]))
        };
        let tops: Vec<f64> = others().filter(is_text).map(|l| l.bbox[1]).collect();
        if tops.len() < 2 {
            continue;
        }
        let above = others().filter(|l| l.bbox[3] <= b[1] && geom::overlap_x(&l.bbox, b) >= 0.2);
        let above = geom::largest(above.map(|l| l.bbox[3])).map_or(em, |bottom| b[1] - bottom);
        let below = geom::smallest(tops).map_or(0.0, |top| top - b[3]);
        if !(0.3 * em..=3.0 * em).contains(&above) || below > 2.5 * em {
            continue;
        }
        let line = &mut lines[*id];
        set_title(line, line.source);
        line.cannot_be_title = false;
    }
}

/// Finds large titles below a roman number.
fn classify_roman(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox]) {
    let available = upright(lines, ids, |l| is_title_or_open(l) || l.is(Kind::DocTitle));
    let long = available.iter().map(|id| &lines[*id]).filter(|l| words(&l.text) >= 4);
    let scales: Vec<f64> = long.map(font_scale).collect();
    if scales.len() < 3 {
        return;
    }
    let em = geom::median(scales);
    for id in &available {
        let marker = &lines[*id];
        let height = font_scale(marker);
        if !re!(r"^[IVXLCDM]{1,8}\.\Z").is_match(pyext::strip(&marker.text))
            || height < 1.8 * em
            || !is_heavy(marker)
            || marker.font_coverage < 0.75
            || geom::width(&marker.bbox) > 5.0 * height
            || is_inside(&marker.bbox, containers)
        {
            continue;
        }
        let is_label = |other: &&Id| {
            let l = &lines[**other];
            let own = font_scale(l);
            *other != id
                && !l.starts_caption
                && (l.bbox[0] - marker.bbox[0]).abs() <= 0.25 * height
                && (-0.25 * height..=0.5 * height).contains(&(l.bbox[1] - marker.bbox[3]))
                && geom::center_y(&l.bbox) > geom::center_y(&marker.bbox) + 0.5 * height
                && (0.6 * height..=1.4 * height).contains(&own)
                && own >= 1.8 * em
                && is_heavy(l)
                && l.font_coverage >= 0.75
                && re!(r"[A-Za-z]{2,}|[\u3400-\u9fff]{2,}").is_match(&l.text)
                && !re!(r"^[IVXLCDM]+\.?\Z").is_match(pyext::strip(&l.text))
                && geom::width(&l.bbox) <= 0.6 * size[0]
                && !is_inside(&l.bbox, containers)
        };
        let label = geom::first_min(available.iter().filter(is_label), |id| geom::center_y(&lines[**id].bbox));
        let Some(label) = label else { continue };
        let mut members = vec![*id, *label];
        let label = &lines[*label];
        let own = font_scale(label);
        for _ in 0..2 {
            let previous = lines[members[members.len() - 1]].bbox;
            let goes_on = |other: &&Id| {
                let l = &lines[**other];
                !members.contains(other)
                    && !l.starts_caption
                    && (l.bbox[0] - label.bbox[0]).abs() <= 0.25 * own
                    && (-0.2 * own..=0.4 * own).contains(&(l.bbox[1] - previous[3]))
                    && geom::center_y(&l.bbox) > geom::center_y(&previous) + 0.5 * own
                    && l.font == label.font
                    && (0.85..=1.15).contains(&(font_scale(l) / own))
                    && !is_inside(&l.bbox, containers)
            };
            let next = geom::first_min(available.iter().filter(goes_on), |id| lines[**id].bbox[1]).copied();
            let Some(next) = next else { break };
            members.push(next);
        }
        let band = marker.source;
        for id in members {
            set_title(&mut lines[id], band);
            lines[id].cannot_be_title = false;
        }
    }
}

/// Lines in the font of the text that begin like their neighbours with a
/// number or bullet are items.
pub fn demote_repeated_items(lines: &mut Lines, ids: &[Id], body: Option<&Body>) {
    let em = body.map_or_else(
        || {
            let long = ids.iter().map(|id| &lines[*id]).filter(|l| words(&l.text) >= 5);
            let scales: Vec<f64> = long.map(scale).collect();
            if scales.is_empty() { 1.0 } else { geom::median(scales) }
        },
        |body| body.height,
    );
    let item = |id: &Id| {
        let line = &lines[*id];
        let found = re!(r"^\s*(?:[•●▪]\s+|(?P<number>\d{1,2})[.)]\s+)\S").captures(&line.text)?;
        let is_candidate = line.is_upright()
            && is_title_or_open(line)
            && !line.is_structural_title
            && !line.is_section_title
            && !line.starts_caption
            && line.font.is_some()
            && line.font_coverage >= 0.75
            && scale(line) <= 1.15 * em
            && !is_bold_line(line);
        is_candidate.then(|| (*id, found.name("number").and_then(|n| pyext::parse_int(n.as_str()))))
    };
    let items: Vec<(Id, Option<i64>)> = ids.iter().filter_map(item).collect();
    for (id, number) in &items {
        let line = &lines[*id];
        let height = scale(line);
        let is_peer = |(other, own): &(Id, Option<i64>)| {
            let l = &lines[*other];
            let follows = match (number, own) {
                (None, None) => true,
                (Some(a), Some(b)) => (a - b).abs() == 1,
                _ => false,
            };
            let step = (geom::center_y(&line.bbox) - geom::center_y(&l.bbox)).abs();
            other != id
                && follows
                && line.font == l.font
                && (0.9 * height..=1.1 * height).contains(&scale(l))
                && (line.bbox[0] - l.bbox[0]).abs() <= 0.5 * height
                && (0.75 * height..=8.0 * height).contains(&step)
        };
        if items.iter().any(is_peer) {
            lines[*id].kind = None;
            lines[*id].cannot_be_title = true;
        }
    }
}

/// Whether a number, with the text after it, can be that of a section.
fn is_plausible(number: &str, label: &str) -> bool {
    let parts: Vec<i64> =
        re!(r"\d+").find_all(number).into_iter().map(|part| pyext::parse_int(part).unwrap_or(i64::MAX)).collect();
    let is_number = match parts[..] {
        [] => false,
        [only] => only <= 12,
        _ => parts[0] != 0 && parts.iter().all(|part| *part <= 99),
    };
    let starts = pyext::lstrip(label)
        .chars()
        .next()
        .is_none_or(|c| pyext::is_alpha(c) && (!c.is_ascii() || c.is_ascii_uppercase()));
    is_number
        && starts
        && re!(r"\d+(?:\.\d+)?").count(label) < 2
        && !label.contains([',', '，', ';', '；', ':', '：', '。', '!', '?', '！', '？'])
}

fn ends_sentence(text: &str) -> bool {
    re!(r"[.!?。！？:：;；,，]$").is_match(text)
}

/// The lines on one side of the page, with what the rules about sections ask.
struct Side {
    items: Vec<Item>,
    size: Size,
    containers: Vec<BBox>,
    /// The height of the text.
    em: f64,
}

impl Side {
    /// Whether so many rows of text follow a title.
    fn has_text(&self, lines: &Lines, title: &BBox, least: usize) -> bool {
        let em = self.em;
        let below = self.items.iter().filter(|(_, b)| b[1] > title[1] + 0.4 * em);
        let near = below.take_while(|(_, b)| b[1] - title[3] <= 8.0 * em);
        let is_text = |(id, b): &&Item| {
            lines[*id].kind.is_none()
                && is_related(title, b, em)
                && geom::width(b) >= 0.25 * self.size[0]
                && (0.7..=1.4).contains(&(lanes::scale(&lines[*id], b) / em))
        };
        near.filter(is_text).count() >= least
    }

    /// The gap to the lines above a title.
    fn gap_above(&self, title: &BBox, members: &[Item]) -> f64 {
        let is_above = |(id, b): &&Item| {
            members.iter().all(|(member, _)| member != id) && b[3] <= title[1] && is_related(b, title, self.em)
        };
        let bottom = geom::largest(self.items.iter().filter(is_above).map(|(_, b)| b[3]));
        bottom.map_or(self.em, |bottom| title[1] - bottom)
    }

    fn is_covered(&self, b: &BBox) -> bool {
        self.containers.iter().any(|c| covers(b, c, 0.8))
    }

    /// The titles that begin with a number, which may be a line of its own.
    fn numbered(&self, lines: &Lines) -> Vec<Vec<Item>> {
        let mut groups: Vec<Vec<Item>> = Vec::new();
        let mut taken: BTreeSet<i64> = BTreeSet::new();
        for item in &self.items {
            let (line, b) = lines.row(item);
            let text = normal(&line.text);
            let found = re!(r"^(?P<number>(?:[A-Z]\s*\.\s*)?\d+(?:\s*\.\s*\d+)*)\s+(?P<label>\S.*)$").captures(&text);
            let part = |name: &str| found.as_ref().and_then(|found| found.name(name)).map_or("", |m| m.as_str());
            if found.is_some() && is_plausible(part("number"), part("label")) {
                groups.push(vec![*item]);
                taken.insert(line.source);
                continue;
            }
            if !re!(r"^\d+(?:\s*\.\s*\d+)*\.?$").is_match(&text) || !is_plausible(&text, "") {
                continue;
            }
            let reach = 4.0 * self.em.max(lanes::scale(line, &b));
            let is_label = |(id, c): &&Item| {
                *id != item.0
                    && !taken.contains(&lines[*id].source)
                    && c[0] >= b[2]
                    && c[0] - b[2] <= reach
                    && geom::overlap_y(&b, c) >= 0.5
                    && geom::width(c) <= 0.55 * self.size[0]
                    && !ends_sentence(&normal(&lines[*id].text))
            };
            let mut labels: Vec<&Item> = self.items.iter().filter(is_label).collect();
            labels.sort_by(|(_, a), (_, c)| geom::order(a[0], c[0]).then(geom::order(a[1], c[1])));
            let Some(label) = labels.first() else { continue };
            groups.push(vec![*item, **label]);
            taken.extend([line.source, lines[label.0].source]);
        }
        groups
    }

    /// A second row of ideographs of a numbered title.
    fn second_row(&self, lines: &Lines, first: &Item) -> Option<Item> {
        let (line, b) = lines.row(first);
        let name = |c: &Char| c.font.signature.as_ref().map(|s| s.name.clone());
        let is_ideograph = |c: &&std::sync::Arc<Char>| re!(r"^[\u4e00-\u9fff]\Z").is_match(&c.text);
        let names: Vec<Option<String>> = line.chars.iter().filter(is_ideograph).map(|c| name(c)).collect();
        let em = self.em;
        let goes_on = |(id, c): &&Item| {
            let other = &lines[*id];
            let shares_font = || {
                other.chars.iter().any(|c| names.contains(&name(c)))
                    || line.cjk.as_ref().zip(other.cjk.as_ref()).is_some_and(|(a, b)| a.font == b.font)
            };
            *id != first.0
                && (0.0..=em).contains(&(c[1] - b[3]))
                && (0.5 * em..=4.0 * em).contains(&(c[0] - b[0]))
                && geom::width(c) <= 0.5 * geom::width(&b)
                && re!(r"^[\u4e00-\u9fff]{2,16}\Z").is_match(pyext::strip(&other.text))
                && shares_font()
        };
        geom::first_min(self.items.iter().filter(goes_on), |(_, c)| c[1]).copied()
    }
}

fn is_related(a: &BBox, b: &BBox, em: f64) -> bool {
    geom::overlap_x(a, b) >= 0.15 || (a[0] - b[0]).abs() <= 2.5 * em
}

/// Finds the titles of numbered sections, and those of sections whose names
/// are the same everywhere.
pub fn classify_explicit(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox], body: Option<&Body>) {
    let Some(em) = body.map(|body| body.height).filter(|h| *h > 0.0) else { return };
    for angle in angles(lines, ids, |l| (l.kind.is_none() || l.is_section_title) && !l.cannot_be_title) {
        let own: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].angle == angle && is_open(&lines[*id])).collect();
        let mut items = lines.items(&own, size);
        sort_rows(lines, &mut items);
        let containers = containers.iter().map(|b| geom::upright(b, size, angle)).collect();
        let side = Side { items, size: geom::upright_size(size, angle), containers, em };
        let [width, height] = side.size;
        for mut group in side.numbered(lines) {
            let second = side.second_row(lines, &group[0]);
            group.extend(second);
            let Some(title) = geom::hull(group.iter().map(|(_, b)| b)) else { continue };
            if geom::width(&title) > 0.7 * width
                || !(0.1 * height..=0.93 * height).contains(&geom::center_y(&title))
                || side.is_covered(&title)
                || !side.has_text(lines, &title, 1)
                || side.gap_above(&title, &group) < if second.is_some() { 0.25 } else { 0.4 } * em
            {
                continue;
            }
            let band = lines[group[0].0].source;
            for (id, _) in group {
                let line = &mut lines[id];
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
                line.is_section_title = true;
                if second.is_some() {
                    line.title_band = Some(band);
                }
            }
        }
        for item in &side.items {
            let (line, b) = lines.row(item);
            if line.kind.is_some() {
                continue;
            }
            let text = normal(&line.text);
            let name = text.trim_matches(['[', ']', '［', '］', '【', '】', '(', ')', '（', '）']).replace(' ', "");
            let is_name = re!(
                r"(?i)^(?:introduction|references?|bibliography|acknowledg(?:e)?ments?|引言|绪论|参考文献|参考资料)\Z"
            );
            if is_name.is_match(&name)
                && (2..=24).contains(&pyext::len(&text))
                && !ends_sentence(&text)
                && !text.contains(['[', ']', '［', '］'])
                && geom::width(&b) <= 0.3 * width
                && geom::center_y(&b) >= 0.35 * height
                && (0.75..=1.4).contains(&(lanes::scale(line, &b) / em))
                && !side.is_covered(&b)
                && side.has_text(lines, &b, 2)
                && side.gap_above(&b, &[*item]) >= 0.5 * em
            {
                let line = &mut lines[item.0];
                line.kind = Some(Kind::ParagraphTitle);
                line.is_structural_title = true;
                line.is_section_title = true;
            }
        }
    }
}

/// Finds the title of the document on a later page among the lines that could
/// have been titles from the start.
pub fn promote_document_title(
    lines: &mut Lines,
    ids: &[Id],
    size: Size,
    index: usize,
    containers: &[BBox],
    body: Option<&Body>,
    candidates: &BTreeSet<i64>,
) {
    let Some(body) = body.filter(|_| index > 0) else { return };
    let em = body.height.max(0.1);
    let is_candidate = |l: &Line| candidates.contains(&l.source) && is_title_or_open(l) && !l.cannot_be_title;
    type Score = (f64, f64, usize, f64);
    let mut best: Option<(Score, Vec<Id>)> = None;
    for angle in angles(lines, ids, is_candidate) {
        let own: Vec<Id> =
            ids.iter().copied().filter(|id| lines[*id].angle == angle && is_candidate(&lines[*id])).collect();
        let mut items = lines.items(&own, size);
        sort_rows(lines, &mut items);
        let [width, height] = geom::upright_size(size, angle);
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, size, angle)).collect();
        let from_center = |b: &BBox| (geom::center_x(b) - 0.5 * width).abs();
        for (i, item) in items.iter().enumerate() {
            let (line, b) = lines.row(item);
            let scale = lanes::scale(line, &b);
            if scale < 1.25 * em
                || !(0.45..=0.85).contains(&(geom::width(&b) / width.max(0.1)))
                || from_center(&b) > 0.08 * width
                || !(0.12 * height..=0.75 * height).contains(&geom::center_y(&b))
                || is_inside(&b, &boxes)
            {
                continue;
            }
            let mut members: Vec<Row> = vec![(line, b)];
            for next in &items[i + 1..] {
                let (other, c) = lines.row(next);
                let own = lanes::scale(other, &c);
                let (last, d) = members[members.len() - 1];
                if own < 1.2 * em
                    || (c[1] - d[3]).max(0.0) > 1.5 * scale.max(own)
                    || from_center(&c) > 0.1 * width
                    || geom::width(&c) > 0.85 * width
                    || is_inside(&c, &boxes)
                    || !lanes::fonts_agree(last, other)
                {
                    break;
                }
                members.push((other, c));
            }
            let Some(title) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
            let score = (
                geom::median(members.iter().map(|row| lanes::row_scale(*row))) / em,
                pyext::pysum(members.iter().map(|(_, b)| geom::width(b))) / width,
                members.len(),
                -geom::center_y(&title) / height,
            );
            if best.as_ref().is_none_or(|(known, _)| score > *known) {
                best = Some((score, items[i..i + members.len()].iter().map(|item| item.0).collect()));
            }
        }
    }
    for id in best.into_iter().flat_map(|(_, ids)| ids) {
        lines[id].kind = Some(Kind::DocTitle);
    }
}

/// The open lines of one angle in columns.
fn open_lanes(lines: &Lines, ids: &[Id], size: Size, angle: i32, least: usize) -> Option<(Vec<Item>, Vec<Lane>)> {
    let own: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].angle == angle && is_open(&lines[*id])).collect();
    if own.len() < least {
        return None;
    }
    let items = lines.items(&own, size);
    let width = geom::upright_size(size, angle)[0];
    let lanes = lanes::infer(lines, &items, width, usual_height(lines, &items), true);
    Some((items, lanes))
}

/// Finds short titles between a paragraph's last row and the next paragraph,
/// where only the font changes.
pub fn classify_resets_in_text(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox], body: Option<&Body>) {
    if body.is_none() {
        return;
    }
    for angle in angles(lines, ids, is_open) {
        let Some((_, lanes)) = open_lanes(lines, ids, size, angle, 3) else { continue };
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, size, angle)).collect();
        for lane in lanes {
            let mut rows = lane.items.clone();
            sort_rows(lines, &mut rows);
            let width = lane.width();
            for i in 1..rows.len().saturating_sub(1) {
                let three = [lines.row(&rows[i - 1]), lines.row(&rows[i]), lines.row(&rows[i + 1])];
                let [(above, a), (line, b), (below, c)] = three;
                if three.iter().any(|(l, _)| l.kind.is_some() || l.font.is_none() || l.font_coverage < 0.65)
                    || !lanes::share_family(above.font.as_ref(), below.font.as_ref())
                    || lanes::share_family(line.font.as_ref(), above.font.as_ref())
                {
                    continue;
                }
                let scales = three.map(lanes::row_scale);
                let usual = geom::median([scales[0], scales[2]]);
                let em = scales[0].max(scales[1]).max(scales[2]);
                let is_close = |gap: f64| (-0.25 * em..=0.5 * em).contains(&gap);
                if geom::width(&a) <= 0.45 * width
                    && (0.2 * width..=0.65 * width).contains(&geom::width(&b))
                    && geom::width(&c) >= 0.75 * width
                    && (b[0] - lane.left).abs() <= 0.75 * em
                    && (0.75 * em..=3.0 * em).contains(&(c[0] - b[0]))
                    && (0.85..=1.15).contains(&(scales[1] / usual.max(0.1)))
                    && is_close(lanes::row_gap(three[0], three[1]))
                    && is_close(lanes::row_gap(three[1], three[2]))
                    && !is_inside(&b, &boxes)
                {
                    let line = &mut lines[rows[i].0];
                    line.kind = Some(Kind::ParagraphTitle);
                    line.is_structural_title = true;
                }
            }
        }
    }
}

/// Up to three rows of text that follow a title.
fn followers(lines: &Lines, items: &[Item], title: &Item, lanes: &HashMap<i64, &Lane>, em: f64) -> Vec<Item> {
    let mut found = Vec::new();
    let b = title.1;
    let mut top = b[1];
    for item in items {
        let (line, c) = lines.row(item);
        if item.0 == title.0 || c[1] <= b[1] + 0.4 * em || !(b[0] - 0.75 * em..=b[0] + 1.5 * em).contains(&c[0]) {
            continue;
        }
        let step = c[1] - top;
        if step < 0.5 * em {
            continue;
        }
        if step > 1.8 * em || !(0.9..=1.1).contains(&(lanes::scale(line, &c) / em)) || !lanes.contains_key(&line.source)
        {
            break;
        }
        found.push(*item);
        top = c[1];
        if found.len() == 3 {
            break;
        }
    }
    found
}

/// Finds short titles as high as the text by the gap above them.
pub fn classify_body_height(lines: &mut Lines, ids: &[Id], size: Size, containers: &[BBox], body: Option<&Body>) {
    let Some(em) = body.map(|body| body.height).filter(|h| *h > 0.0) else { return };
    for angle in angles(lines, ids, is_open) {
        let own: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].angle == angle && is_open(&lines[*id])).collect();
        let mut items = lines.items(&own, size);
        sort_rows(lines, &mut items);
        if items.len() < 8 {
            continue;
        }
        let [width, height] = geom::upright_size(size, angle);
        let mut lanes = lanes::infer(lines, &items, width, usual_height(lines, &items), true);
        let usual: Vec<f64> = lanes.iter_mut().map(|lane| lanes::usual_gap(lines, lane).0).collect();
        let by_source: HashMap<i64, &Lane> = lanes
            .iter()
            .flat_map(|lane| lane.items.iter().map(move |item| (item.0, lane)))
            .map(|(id, lane)| (lines[id].source, lane))
            .collect();
        if by_source.is_empty() {
            continue;
        }
        let usual = geom::median(usual);
        let gaps = physical_gaps(lines, &items);
        let boxes: Vec<BBox> = containers.iter().map(|b| geom::upright(b, size, angle)).collect();
        let is_candidate = |item: &&Item| {
            let (line, b) = lines.row(item);
            let Some(lane) = by_source.get(&line.source) else { return false };
            let width = lane.width();
            if !(0.9..=1.1).contains(&(lanes::scale(line, &b) / em))
                || geom::width(&b) > 0.22 * width
                || (b[0] - lane.left).abs() > 0.75 * em
                || is_inside(&b, &boxes)
            {
                return false;
            }
            let is_full =
                |(id, c): &&Item| c[1] < b[1] && lines[*id].font == line.font && geom::width(c) >= 0.75 * width;
            let previous = geom::first_max(lane.items.iter().filter(is_full), |(_, c)| c[1]);
            if previous.is_some_and(|(id, c)| b[1] - c[3] <= 0.5 * em && !lines[*id].ends_paragraph) {
                return false;
            }
            let following = followers(lines, &items, item, &by_source, em);
            let above = gaps.get(&line.source).and_then(|gaps| gaps.0);
            if following.len() < 3 || above.is_some_and(|gap| gap <= 0.25 * em) {
                return false;
            }
            let fills = |(id, c): &Item| {
                by_source.get(&lines[*id].source).is_some_and(|lane| geom::width(c) >= 0.75 * lane.width())
            };
            above.map_or(b[1] <= 0.2 * height, |gap| gap - usual >= 0.75 * em) || following.iter().any(fills)
        };
        let candidates: Vec<Item> = items.iter().filter(is_candidate).copied().collect();
        for item in &candidates {
            let (line, b) = lines.row(item);
            let is_peer = |other: &&Item| {
                let (peer, c) = lines.row(other);
                (c[0] - b[0]).abs() <= em
                    && (0.9..=1.1).contains(&(lanes::scale(peer, &c) / lanes::scale(line, &b)))
                    && lanes::fonts_agree(line, peer)
            };
            if candidates.iter().filter(is_peer).count() >= 2 {
                lines[item.0].kind = Some(Kind::ParagraphTitle);
            }
        }
    }
}

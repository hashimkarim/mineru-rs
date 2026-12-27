//! Titles in several rows, and rows that look like titles but go on as text.

use pyext::re;

use super::{by_place, hull_of, ideographs, is_title_or_open, latin_words, next_group, set_band, words};
use crate::block::Block;
use crate::evidence::is_bold_line;
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::model::{ITALIC, Id, Kind, Line, Lines};
use crate::prepare;

fn scale(line: &Line) -> f64 {
    lanes::scale(line, &line.bbox)
}

/// The weight, where none counts as regular.
fn weight(line: &Line) -> f64 {
    line.weight.filter(|w| *w != 0.0).unwrap_or(400.0)
}

/// Whether the text has capitals only, as `str.isupper` tells.
fn is_capital(text: &str) -> bool {
    text.chars().any(pyext::is_upper) && !text.chars().any(pyext::is_lower)
}

fn top_of(lines: &Lines, row: &[Id]) -> f64 {
    geom::smallest(row.iter().map(|id| lines[*id].bbox[1])).unwrap_or(0.0)
}

/// Finds terms with their numbers, given in two languages above their
/// definitions.
pub fn classify_bilingual(lines: &mut Lines, ids: &[Id]) {
    let ordered: Vec<Id> = by_place(lines, ids).into_iter().filter(|id| lines[*id].is_upright()).collect();
    let is_number = |text: &str| re!(r"^\d+(?:\.\d+)+\Z").is_match(pyext::strip(text));
    for id in &ordered {
        let number = &lines[*id];
        if number.kind.is_some() || !is_number(&number.text) {
            continue;
        }
        let (em, b) = (number.height.max(1.0), number.bbox);
        let follows = |other: &Id| {
            let l = &lines[*other];
            other != id
                && l.kind.is_none()
                && (0.0..=2.5 * em).contains(&(l.bbox[1] - b[1]))
                && (0.3 * em..=20.0 * em).contains(&(l.bbox[0] - b[0]))
        };
        let followers: Vec<Id> = ordered.iter().copied().filter(follows).collect();
        let Some(first) = geom::first_min(followers.iter(), |id| lines[**id].bbox[1]) else { continue };
        let center = geom::center_y(&lines[*first].bbox);
        let is_row = |id: &Id| (geom::center_y(&lines[*id].bbox) - center).abs() <= 0.35 * em;
        let title: Vec<Id> = followers.iter().copied().filter(is_row).collect();
        let mut parts = lines.view(&title);
        parts.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        let text = parts.iter().map(|l| &*l.text).collect::<Vec<_>>().join(" ");
        if !re!(r"[\u3400-\u9fff]").is_match(&text)
            || !re!(r"[A-Za-z]{3,}").is_match(&text)
            || re!(r"[。；：;:]").is_match(&text)
            || pyext::len(&text) > 140
        {
            continue;
        }
        let bottom = hull_of(&parts)[3];
        let defines = |other: &Id| {
            let l = &lines[*other];
            other != id
                && !title.contains(other)
                && (0.0..=2.5 * em).contains(&(l.bbox[1] - bottom))
                && l.bbox[0] >= b[0] - 0.5 * em
                && re!(r"[\u3400-\u9fff]{3,}").is_match(&l.text)
        };
        if !ordered.iter().any(defines) {
            continue;
        }
        let mut members = vec![*id];
        members.extend(&title);
        set_band(lines, ids, &members);
        let is_above = |id: &&Id| {
            let l = &lines[**id];
            l.bbox[1] < b[1] && l.kind.is_none() && l.bbox[0] >= b[0] - em
        };
        if let Some(last) = geom::first_max(ordered.iter().filter(is_above), |id| lines[**id].bbox[1]) {
            lines[*last].ends_paragraph = true;
        }
        let is_next = |l: &&Line| {
            l.bbox[1] > b[1] && (is_number(&l.text) || re!(r"^\d+(?:\.\d+)*\s+\S").is_match(pyext::strip(&l.text)))
        };
        let next = ordered.iter().map(|id| &lines[*id]).filter(is_next).map(|l| l.bbox[1]);
        let end = geom::smallest(next).unwrap_or(f64::INFINITY);
        for id in &ordered {
            let line = &mut lines[*id];
            if bottom <= line.bbox[1] && line.bbox[1] < end && line.kind.is_none() {
                line.cannot_be_title = true;
            }
        }
    }
}

/// Takes back titles that are part of a Chinese sentence.
pub fn protect_sentences(lines: &mut Lines, ids: &[Id]) {
    let has_ideographs = |l: &Line| re!(r"[\u3400-\u9fff]").is_match(&l.text);
    for id in ids {
        let line = &lines[*id];
        let (b, em) = (line.bbox, line.height.max(1.0));
        if !matches!(line.kind, Some(Kind::ParagraphTitle | Kind::DocTitle))
            || !line.is_upright()
            || line.is_structural_title
            || line.is_section_title
            || line.starts_caption
            || ideographs(&line.text) < 6
            || !re!(r"[，,、；;]").is_match(&line.text)
            || re!(r"[。！？:：]\s*$").is_match(&line.text)
        {
            continue;
        }
        let others = || ids.iter().filter(|other| *other != id).map(|other| &lines[*other]).filter(|l| l.is_upright());
        let follows = |l: &&Line| {
            matches!(l.kind, None | Some(Kind::Text))
                && (-0.25 * em..=0.85 * em).contains(&(l.bbox[1] - b[3]))
                && (-3.0 * em..=0.5 * em).contains(&(l.bbox[0] - b[0]))
                && has_ideographs(l)
        };
        let Some(next) = geom::first_min(others().filter(follows), |l| l.bbox[1]) else { continue };
        let goes_on = |l: &Line| {
            l.kind.is_none()
                && !l.is_structural_title
                && (0.0..=em).contains(&(b[1] - l.bbox[3]))
                && (l.bbox[0] - b[0]).abs() <= 0.5 * em
                && geom::width(&l.bbox) >= 0.85 * geom::width(&b)
                && re!(r"[，,、；;]").is_match(&l.text)
                && !re!(r"[。！？]\s*$").is_match(&l.text)
        };
        if geom::width(&next.bbox) >= 0.8 * geom::width(&b) && !others().any(goes_on) {
            continue;
        }
        let line = &mut lines[*id];
        line.cannot_be_title = true;
        line.kind = None;
        line.title_band = None;
        line.paragraph = None;
    }
}

/// Finds the titles of Chinese appendices.
pub fn classify_appendix(lines: &mut Lines, ids: &[Id], size: Size) {
    for id in ids {
        let line = &lines[*id];
        if !re!(r"^附\s*录\s*([A-Z])\Z").is_match(pyext::strip(&line.text)) || line.kind.is_some() || !line.is_upright()
        {
            continue;
        }
        let (b, em) = (line.bbox, line.height.max(1.0));
        let is_member = |id: &Id| {
            let l = &lines[*id];
            l.is_upright()
                && l.kind.is_none()
                && b[1] <= l.bbox[1]
                && l.bbox[1] <= b[3] + 3.0 * em
                && (super::half_sum(&l.bbox) - super::half_sum(&b)).abs() <= em
                && geom::width(&l.bbox) < 0.5 * size[0]
        };
        let members: Vec<Id> = ids.iter().copied().filter(is_member).collect();
        if members.len() < 2 {
            continue;
        }
        let bottom = hull_of(&lines.view(&members))[3];
        let is_section = |id: &Id| {
            let l = &lines[*id];
            re!(r"^[A-Z]\.\d+\s+\S").is_match(&l.text) && (0.0..=4.0 * em).contains(&(l.bbox[1] - bottom))
        };
        if ids.iter().any(is_section) {
            set_band(lines, ids, &members);
        }
    }
}

/// Puts a centered title at the top of the page before the text below it.
pub fn order_leading(blocks: Vec<Block>, size: Size) -> Vec<Block> {
    let is_body = |b: &Block| !matches!(b.kind, Kind::Header | Kind::Footer | Kind::PageNumber | Kind::PageFootnote);
    let mut order: Vec<usize> = (0..blocks.len()).collect();
    for (i, title) in blocks.iter().enumerate() {
        let b = title.bbox;
        let height = b[3] - b[1];
        if !matches!(title.kind, Kind::DocTitle | Kind::ParagraphTitle)
            || title.angle != 0
            || b[1] > 0.3 * size[1]
            || b[2] - b[0] > 0.65 * size[0]
            || (super::half_sum(&b) - 0.5 * size[0]).abs() > 0.08 * size[0]
        {
            continue;
        }
        let others = || blocks.iter().enumerate().filter(|(j, _)| *j != i);
        let precedes = |(_, other): (usize, &Block)| {
            let c = &other.bbox;
            is_body(other)
                && (c[1] < b[1] - 0.25 * height || c[3].min(b[3]) - c[1].max(b[1]) > 0.2 * (c[3] - c[1]).min(height))
        };
        if others().any(precedes) {
            continue;
        }
        let is_below = |(_, other): &(usize, &Block)| {
            matches!(other.kind, Kind::ParagraphTitle | Kind::Text)
                && other.bbox[0] < 0.25 * size[0]
                && (0.0..=1.5 * height).contains(&(other.bbox[1] - b[3]))
        };
        let Some((section, _)) = geom::first_min(others().filter(is_below), |(_, other)| other.bbox[1]) else {
            continue;
        };
        let place = |order: &[usize], block: usize| order.iter().position(|j| *j == block);
        if place(&order, i) > place(&order, section) {
            order.retain(|j| *j != i);
            let at = place(&order, section).unwrap_or(0);
            order.insert(at, i);
        }
    }
    let mut blocks: Vec<Option<Block>> = blocks.into_iter().map(Some).collect();
    order.into_iter().filter_map(|i| blocks[i].take()).collect()
}

/// Rows of short fields side by side below a table are no titles.
pub fn protect_parallel_fields(lines: &mut Lines, ids: &[Id], tables: &[BBox]) {
    for table in tables {
        let is_short = |id: &Id| {
            let l = &lines[*id];
            l.kind.is_none()
                && l.is_upright()
                && l.bbox[1] > table[3] + 2.0 * l.height.max(1.0)
                && (2..=14).contains(&pyext::len(&re!(r"\s+").sub("", &l.text)))
                && re!(r"[\u3400-\u9fff]").is_match(&l.text)
                && !re!(r"^(?:[\d*†‡]|[一二三四五六七八九十]+[、.])").is_match(pyext::strip(&l.text))
        };
        let center = |id: &Id| geom::center_y(&lines[*id].bbox);
        let mut short: Vec<Id> = ids.iter().copied().filter(is_short).collect();
        short.sort_by(|a, b| geom::order(center(a), center(b)).then(geom::order(lines[*a].bbox[0], lines[*b].bbox[0])));
        let mut rows: Vec<Vec<Id>> = Vec::new();
        for id in short {
            match rows.last_mut() {
                Some(row) if (center(&id) - center(&row[0])).abs() <= 0.35 * lines[id].height => row.push(id),
                _ => rows.push(vec![id]),
            }
        }
        let is_band = |pair: &&[Vec<Id>]| {
            let (first, second) = (lines.view(&pair[0]), lines.view(&pair[1]));
            if first.len() < 2 || second.len() < 2 {
                return false;
            }
            let em = first.iter().chain(&second).map(|l| l.height).fold(f64::NEG_INFINITY, f64::max);
            let gap = second[0].bbox[1] - first[0].bbox[3];
            let has_field = |a: &&Line| second.iter().any(|b| (a.bbox[0] - b.bbox[0]).abs() < 0.5 * em);
            0.0 < gap && gap < 1.5 * em && first[..2].iter().all(has_field)
        };
        let bands: Vec<Vec<Id>> = rows.windows(2).filter(is_band).map(<[Vec<Id>]>::concat).collect();
        if bands.len() >= 2 {
            for id in bands.concat() {
                lines[id].kind = Some(Kind::Text);
                lines[id].cannot_be_title = true;
            }
        }
    }
}

/// Finds short Chinese titles above a paragraph with the same font.
pub fn classify_short_cjk(lines: &mut Lines, ids: &[Id]) {
    let rows = by_place(lines, ids);
    for id in &rows {
        let title = &lines[*id];
        let (b, height) = (title.bbox, title.height);
        if title.kind.is_some()
            || title.paragraph.is_some()
            || title.starts_caption
            || title.only_formula
            || !title.is_upright()
            || title.font.is_none()
            || !re!(r"^[\u3400-\u9fff]{4,16}\Z").is_match(pyext::strip(&title.text))
        {
            continue;
        }
        let others = || rows.iter().filter(|other| *other != id).map(|other| &lines[*other]).filter(|l| l.is_upright());
        let mut following = others().filter(|l| {
            l.kind.is_none()
                && l.paragraph.is_none()
                && !l.starts_caption
                && (l.bbox[0] - b[0]).abs() <= 0.3 * height
                && l.bbox[1] >= b[3]
        });
        let (Some(first), Some(second)) = (following.next(), following.next()) else { continue };
        let em = first.height.max(second.height);
        let width = geom::width(&first.bbox);
        let is_dated = || re!(r"》\s*[—–-]+\s*\d{4}[-./]\d{1,2}[-./]\d{1,2}\s*$").is_match(&second.text);
        if em <= 0.0
            || width < 12.0 * em
            || geom::width(&b) >= 0.5 * width
            || !(1.0..=1.65).contains(&(height / em))
            || 0.9 * em > first.height.min(second.height)
            || !lanes::fonts_agree(title, first)
            || !lanes::fonts_agree(first, second)
            || !(0.0..=1.1 * em).contains(&(first.bbox[1] - b[3]))
            || !(-0.1 * em..=0.65 * em).contains(&(second.bbox[1] - first.bbox[3]))
            || ideographs(&first.text) < 12
            || ideographs(&first.text) + ideographs(&second.text) < 18 && !is_dated()
        {
            continue;
        }
        let is_close = |l: &Line| {
            let gap = b[1] - l.bbox[3];
            !matches!(l.kind, Some(Kind::ParagraphTitle | Kind::DocTitle))
                && geom::overlap_x(&l.bbox, &b) >= 0.5
                && 0.0 <= gap
                && gap < 1.2 * em
        };
        if !others().any(is_close) {
            lines[*id].kind = Some(Kind::ParagraphTitle);
        }
    }
}

/// Makes lines a paragraph of text.
fn set_text(lines: &mut Lines, members: &[Id], group: i64) {
    for id in members {
        let line = &mut lines[*id];
        line.kind = Some(Kind::Text);
        line.cannot_be_title = true;
        line.paragraph = Some(group);
    }
}

/// Quotations in italics or bold, and what introduces them, are text.
pub fn protect_quotes(lines: &mut Lines, ids: &[Id]) {
    let heights: Vec<f64> =
        ids.iter().map(|id| &lines[*id]).filter(|l| l.is_upright() && l.height > 0.0).map(|l| l.height).collect();
    if heights.is_empty() {
        return;
    }
    let em = geom::median(heights);
    let is_usual = |l: &Line| l.is_upright() && !l.starts_caption && (0.8..=1.2).contains(&(l.height / em));
    let is_slanted = |l: &Line| l.font.as_ref().is_some_and(|f| f.flags & ITALIC != 0);
    let mut rows: Vec<Vec<Id>> = Vec::new();
    for id in by_place(lines, ids) {
        let line = &lines[id];
        if line.kind.is_some() || !is_usual(line) || line.font.is_none() || !(is_slanted(line) || weight(line) >= 600.0)
        {
            continue;
        }
        let is_row = |row: &&mut Vec<Id>| {
            let (first, last) = (&lines[row[0]], &lines[row[row.len() - 1]].bbox);
            first.font == line.font
                && first.row.is_some()
                && first.row == line.row
                && (line.bbox[0] - last[2]).abs().min((last[0] - line.bbox[2]).abs()) <= 3.0 * em
        };
        match rows.iter_mut().rfind(is_row) {
            Some(row) => row.push(id),
            None => rows.push(vec![id]),
        }
    }
    let mut group = next_group(lines, ids);
    let has_words = |text: &str, least: usize| latin_words(text) >= least;
    let join = |lines: &Lines, ids: &[Id]| ids.iter().map(|id| &*lines[*id].text).collect::<Vec<_>>().join(" ");
    while !rows.is_empty() {
        let mut run = vec![rows.remove(0)];
        loop {
            let last = hull_of(&lines.view(&run[run.len() - 1]));
            let font = &lines[run[0][0]].font;
            let goes_on = |i: &usize| {
                let row = &rows[*i];
                lines[row[0]].font == *font
                    && (-0.15 * em..=0.8 * em).contains(&(top_of(lines, row) - last[3]))
                    && geom::overlap_x(&hull_of(&lines.view(row)), &last) >= 0.5
            };
            let next = geom::first_min((0..rows.len()).filter(goes_on), |i| top_of(lines, &rows[*i]));
            let Some(next) = next else { break };
            run.push(rows.remove(next));
        }
        let members = run.concat();
        let whole = join(lines, &members);
        let text = pyext::strip(&whole);
        let is_quote = is_slanted(&lines[members[0]]) && text.starts_with(['“', '"', '‘'])
            || run.len() >= 6 && re!(r#"[”"]\s*[.!?]?\s*$"#).is_match(text);
        if run.len() < 3 || !has_words(text, 15) || re!(r"[=<>∑∫]").is_match(text) || !is_quote {
            continue;
        }
        set_text(lines, &members, group);
        group += 1;
        let bounds = hull_of(&lines.view(&members));
        let is_above = |id: &Id| {
            let l = &lines[*id];
            l.kind.is_none()
                && is_usual(l)
                && (0.0..=4.0 * em).contains(&(bounds[1] - l.bbox[3]))
                && geom::overlap_x(&l.bbox, &bounds) >= 0.5
        };
        let mut above: Vec<Id> = ids.iter().copied().filter(is_above).collect();
        above.sort_by(|a, b| geom::order(lines[*a].bbox[1], lines[*b].bbox[1]));
        let Some(last) = above.pop().filter(|id| pyext::rstrip(&lines[*id].text).ends_with(':')) else { continue };
        let mut intro = vec![last];
        for id in above.into_iter().rev() {
            let (line, next) = (&lines[id], &lines[intro[0]]);
            if line.font != next.font || !(-0.1 * em..=0.8 * em).contains(&(next.bbox[1] - line.bbox[3])) {
                break;
            }
            intro.insert(0, id);
        }
        if has_words(&join(lines, &intro), 6) {
            set_text(lines, &intro, group);
            group += 1;
        }
    }
}

/// Finds titles by a change of the font alone: light ones that come back,
/// bold ones above tables, large ones in several rows, and labels that end
/// with a colon. `reference` are all lines of the page.
pub fn classify_resets(
    lines: &mut Lines,
    ids: &[Id],
    size: Size,
    visuals: &[BBox],
    tables: &[BBox],
    index: usize,
    reference: &[Id],
) {
    let is_text = |id: &&Id| {
        let l = &lines[**id];
        l.is_upright() && l.height > 0.0 && (latin_words(&l.text) >= 4 || ideographs(&l.text) >= 10)
    };
    let regular: Vec<Id> = reference.iter().filter(is_text).copied().collect();
    if regular.len() < 3 {
        return;
    }
    let em = geom::median(regular.iter().map(|id| lines[*id].height));
    let is_short = |id: &&Id| {
        let l = &lines[**id];
        l.is_upright()
            && is_title_or_open(l)
            && !l.starts_caption
            && !l.cannot_be_title
            && l.font.is_some()
            && (3..=70).contains(&re!(r"[A-Za-z\u3400-\u9fff]").count(&l.text))
            && words(&l.text) <= 12
            && !re!(r"[=<>∑∫]|[.!。！;；]$").is_match(pyext::strip(&l.text))
    };
    let short: Vec<Id> = ids.iter().filter(is_short).copied().collect();
    let is_light = |id: &&Id| {
        let l = &lines[**id];
        (0.85..=1.25).contains(&(l.height / em))
            && l.weight.is_some_and(|w| w <= 350.0)
            && !regular.iter().map(|id| &lines[*id]).any(|other| other.font == l.font && words(&other.text) >= 12)
    };
    let light: Vec<Id> = short.iter().filter(is_light).copied().collect();
    let from = |a: &BBox, x: f64| (geom::center_x(a) - x).abs();
    for id in &light {
        let line = &lines[*id];
        let (b, h) = (line.bbox, line.height);
        let is_peer = |other: &&Id| {
            let l = &lines[**other];
            l.font == line.font && (0.9..=1.1).contains(&(l.height / h))
        };
        if light.iter().filter(is_peer).count() < 2 {
            continue;
        }
        let follows = |other: &&Id| {
            let l = &lines[**other];
            l.font != line.font
                && (l.bbox[0] - b[0]).abs() <= 0.6 * h
                && (0.0..=3.0 * h).contains(&(l.bbox[1] - b[3]))
                && geom::width(&l.bbox) >= geom::width(&b)
        };
        let is_below = |v: &BBox| {
            (0.0..=2.0 * h).contains(&(v[1] - b[3]))
                && geom::overlap_x(&b, v) >= 0.7
                && (from(&b, size[0] / 2.0) <= h || from(&b, geom::center_x(v)) <= h)
        };
        if regular.iter().filter(follows).count() >= 2 || visuals.iter().any(is_below) {
            set_band(lines, ids, &[*id]);
        }
    }
    for id in &short {
        let line = &lines[*id];
        let b = line.bbox;
        let is_below = |t: &BBox| {
            (0.3 * em..=2.0 * em).contains(&(t[1] - b[3]))
                && (0.2..=0.7).contains(&(geom::width(&b) / geom::width(t).max(0.1)))
                && from(&b, geom::center_x(t)) <= 0.05 * geom::width(t)
        };
        if line.kind.is_none() && is_bold_line(line) && line.height >= 1.25 * em && tables.iter().any(is_below) {
            set_band(lines, ids, &[*id]);
        }
    }
    classify_large(lines, ids, &short, em, index);
    let is_label = |id: &&Id| {
        let line = &lines[**id];
        let (b, h) = (line.bbox, line.height);
        let follows = |other: &&Id| {
            let l = &lines[**other];
            l.kind.is_none()
                && (0.8..=1.2).contains(&(l.height / h))
                && (0.0..=2.0 * h).contains(&(l.bbox[0] - b[0]))
                && (0.0..=3.0 * h).contains(&(l.bbox[1] - b[3]))
                && weight(line) - weight(l) >= 100.0
        };
        line.kind.is_none()
            && pyext::rstrip(&line.text).ends_with([':', '：'])
            && (3..=8).contains(&words(&line.text))
            && regular.iter().filter(follows).count() >= 2
    };
    let labels: Vec<Id> = short.iter().filter(is_label).copied().collect();
    for id in &labels {
        if labels.iter().filter(|other| lines[**other].font == lines[*id].font).count() >= 3 {
            set_band(lines, ids, &[*id]);
        }
    }
}

/// Finds large titles in several rows.
fn classify_large(lines: &mut Lines, ids: &[Id], short: &[Id], em: f64, index: usize) {
    let is_large = |id: &&Id| {
        let l = &lines[**id];
        l.height >= 1.4 * em && (weight(l) >= 600.0 || index > 0 && ideographs(&l.text) >= 3)
    };
    let large: Vec<Id> = short.iter().filter(is_large).copied().collect();
    let mut rows: Vec<Vec<Id>> = Vec::new();
    for id in by_place(lines, &large) {
        let line = &lines[id];
        let is_row = |row: &&mut Vec<Id>| {
            let members = lines.view(row);
            let gap = line.bbox[0] - hull_of(&members)[2];
            let is_chinese = members.iter().chain([&line]).all(|l| ideographs(&l.text) > 0);
            members[0].font == line.font
                && geom::overlap_y(&members[0].bbox, &line.bbox) >= 0.75
                && -0.1 * em <= gap
                && gap <= if is_chinese { 6.0 } else { 0.5 } * line.height
        };
        match rows.iter_mut().rfind(is_row) {
            Some(row) => row.push(id),
            None => rows.push(vec![id]),
        }
    }
    let mut bands: Vec<Vec<Id>> = Vec::new();
    while !rows.is_empty() {
        let mut band = vec![rows.remove(0)];
        loop {
            let last = hull_of(&lines.view(&band[band.len() - 1]));
            let first = &lines[band[0][0]];
            let h = first.height;
            let goes_on = |i: &usize| {
                let row = &rows[*i];
                let b = hull_of(&lines.view(row));
                lines[row[0]].font == first.font
                    && (0.9..=1.1).contains(&(lines[row[0]].height / h))
                    && (-0.2 * h..=0.6 * h).contains(&(b[1] - last[3]))
                    && geom::center_y(&b) > geom::center_y(&last) + 0.5 * h
                    && ((b[0] - last[0]).abs() <= 0.4 * h
                        || (geom::center_x(&b) - geom::center_x(&last)).abs() <= 0.4 * h)
            };
            let next = geom::first_min((0..rows.len()).filter(goes_on), |i| top_of(lines, &rows[*i]));
            let Some(next) = next else { break };
            band.push(rows.remove(next));
        }
        if band.len() >= 2 {
            bands.push(band.concat());
        }
    }
    let is_title = |band: &&Vec<Id>| {
        let (members, first) = (lines.view(band), &lines[band[0]]);
        let is_same = |other: &&Vec<Id>| {
            let own = lines.view(other);
            own[0].font == first.font
                && (0.9..=1.1).contains(&(own[0].height / first.height))
                && own.iter().all(|l| is_capital(&l.text))
        };
        index > 0 && first.text.contains(['：', ':']) && members.iter().all(|l| ideographs(&l.text) >= 3)
            || members.iter().all(|l| is_capital(&l.text) && re!(r"[A-Z]").is_match(&l.text))
                && bands.iter().filter(is_same).count() >= 2
    };
    let titles: Vec<Vec<Id>> = bands.iter().filter(is_title).cloned().collect();
    for title in titles {
        set_band(lines, ids, &title);
    }
}

/// Splits lines that begin with the last words of the bold title above them.
/// Returns all lines.
pub fn restore_wrapped(lines: &mut Lines, ids: &[Id], size: Size) -> Vec<Id> {
    let mut output = ids.to_vec();
    let mut source = ids.iter().map(|id| lines[*id].source).max().unwrap_or(-1) + 1;
    for id in ids {
        let current = &lines[*id];
        if !current.is_upright() || current.kind.is_some() || current.starts_caption {
            continue;
        }
        if current.wrapped_title.is_none() && !current.chars.is_empty() {
            let (left, parts) = (prepare::title_left(current), prepare::title_and_text(current, size));
            lines[*id].title_label_left = Some(left);
            lines[*id].wrapped_title = parts;
        }
        let current = &lines[*id];
        let Some(parts) = &current.wrapped_title else { continue };
        let (tail, body) = &**parts;
        let (left, em) = (tail.bbox[0], scale(current));
        let is_head = |id: &&Id| {
            let l = &lines[**id];
            l.is(Kind::ParagraphTitle)
                && l.is_upright()
                && l.weight.unwrap_or(0.0) >= 600.0
                && !l.ends_paragraph
                && !re!(r"[.!?。！？]$").is_match(pyext::strip(&l.text))
                && (prepare::title_left(l) - left).abs() <= 0.5 * em
                && (-0.1 * em..=0.65 * em).contains(&(tail.bbox[1] - l.bbox[3]))
                && l.font.is_some()
                && l.font == tail.font
        };
        let mut heads = ids.iter().filter(is_head);
        let (Some(head), None) = (heads.next(), heads.next()) else { continue };
        let b = lines[*head].bbox;
        let is_number = |id: &&Id| {
            let l = &lines[**id];
            *id != head
                && l.is(Kind::ParagraphTitle)
                && l.font == lines[*head].font
                && geom::overlap_y(&l.bbox, &b) >= 0.7
                && (0.0..=3.0 * em).contains(&(b[0] - l.bbox[2]))
        };
        let mut members: Vec<Id> = ids.iter().filter(is_number).copied().collect();
        let (mut tail, body) = (tail.clone(), body.clone());
        tail.source = source;
        tail.read_markers();
        source += 1;
        let tail = lines.push(tail);
        members.extend([*head, tail]);
        set_band(lines, &output, &members);
        let line = &mut lines[*id];
        line.text = body.text;
        line.bbox = body.bbox;
        line.source_bbox = body.source_bbox;
        line.ink = None;
        line.chars.clear();
        line.font = body.font;
        line.weight = body.weight;
        line.glyph_width = body.glyph_width;
        line.leading_emphasis = None;
        line.wrapped_title = None;
        let group = next_group(lines, &output);
        let mut paragraph = vec![*id];
        let mut rest: Vec<Id> = ids.iter().copied().filter(|other| lines[*other].source > lines[*id].source).collect();
        rest.sort_by_key(|id| lines[*id].source);
        for next in rest {
            let (line, above) = (&lines[next], &lines[paragraph[paragraph.len() - 1]]);
            if line.kind.is_some()
                || line.starts_caption
                || !line.is_upright()
                || line.font != lines[*id].font
                || !(0.9..=1.1).contains(&(scale(line) / em))
                || !(-0.1 * em..=0.65 * em).contains(&(line.bbox[1] - above.bbox[3]))
                || (line.bbox[0] - left).abs() > 0.5 * em
            {
                break;
            }
            paragraph.push(next);
        }
        for id in paragraph {
            lines[id].paragraph = Some(group);
        }
        output.push(tail);
    }
    output
}

/// Adds the rows of numbered titles that begin below the title's words.
pub fn restore_hanging(lines: &mut Lines, ids: &[Id]) {
    for id in ids {
        let head = &lines[*id];
        if !head.is_upright()
            || !head.is(Kind::ParagraphTitle)
            || head.paragraph.is_some()
            || !head.starts_numbered_heading
        {
            continue;
        }
        let (left, em) = (prepare::title_left(head), scale(head));
        if left - head.bbox[0] < em || head.font.is_none() || head.font_coverage < 0.9 {
            continue;
        }
        let is_below = |id: &Id| {
            let b = &lines[*id].bbox;
            b[1] > head.bbox[1] && b[0] < head.bbox[2] && b[2] > left
        };
        let mut rows: Vec<Id> = ids.iter().copied().filter(is_below).collect();
        rows.sort_by(|a, b| geom::order(lines[*a].bbox[1], lines[*b].bbox[1]));
        let mut members = vec![*id];
        for row in rows {
            let (line, above) = (&lines[row], &lines[members[members.len() - 1]].bbox);
            if !line.is_upright()
                || !super::is_open(line)
                || line.paragraph.is_some()
                || line.starts_caption
                || line.starts_numbered_heading
                || line.font != head.font
                || line.font_coverage < 0.9
                || line.bbox[2] > above[2] + em
                || (line.bbox[0] - left).abs() > 0.3 * em
                || (scale(line) - em).abs() > 0.1 * em
                || !(-0.15 * em..=0.55 * em).contains(&(line.bbox[1] - above[3]))
            {
                break;
            }
            members.push(row);
        }
        if members.len() > 1 {
            set_band(lines, ids, &members);
        }
    }
}

/// Joins a paragraph whose last words stand below a figure beside it, and
/// finds the title above it.
pub fn restore_beside_images(lines: &mut Lines, ids: &[Id], images: &[BBox]) {
    let mut rows = ids.to_vec();
    rows.sort_by_key(|id| lines[*id].source);
    for i in 0..rows.len().saturating_sub(2) {
        let three = lines.view(&rows[i..i + 3]);
        let [first, second, tail] = three[..] else { continue };
        let is_free = |l: &&Line| {
            l.is_upright() && l.kind.is_none() && l.paragraph.is_none() && !l.starts_caption && !l.only_formula
        };
        let em = scale(first);
        let is_same = |l: &Line| l.font == first.font && (0.9..=1.1).contains(&(scale(l) / em));
        let (a, b, c) = (first.bbox, second.bbox, tail.bbox);
        if !three.iter().all(is_free)
            || first.font.is_none()
            || !is_same(second)
            || !is_same(tail)
            || words(&first.text) < 8
            || words(&second.text) < 8
            || second.ends_paragraph
            || re!(r"[.!?;:。！？；：]$").is_match(pyext::rstrip(&second.text))
            || !re!(r"^[a-z][A-Za-z-]*(?:\s+[a-z][A-Za-z-]*){0,2}[.!?]\Z").is_match(pyext::strip(&tail.text))
            || !(-0.1 * em..=0.6 * em).contains(&(b[1] - a[3]))
            || (a[0] - b[0]).abs() > 0.25 * em
            || (a[0] - c[0]).abs() > 0.25 * em
            || geom::width(&c) > 5.0 * em
        {
            continue;
        }
        let is_beside = |v: &&BBox| {
            geom::height(v) >= 8.0 * em
                && b[3] - 0.2 * em <= v[1]
                && v[1] <= b[3] + 2.0 * em
                && c[1] - em <= v[3]
                && v[3] <= c[3] + em
                && geom::overlap_x(v, &a) >= 0.5
                && geom::overlap_x(v, &c) <= 0.1
        };
        if images.iter().filter(is_beside).count() != 1 {
            continue;
        }
        let is_title = |title: &Line| {
            title.is_upright()
                && title.kind.is_none()
                && title.font == first.font
                && (2..=6).contains(&words(&title.text))
                && !re!(r"[.!?。！？:：;；]$").is_match(pyext::rstrip(&title.text))
                && (title.bbox[0] - a[0]).abs() <= 0.25 * em
                && (em..=3.0 * em).contains(&(a[1] - title.bbox[3]))
        };
        let title = i.checked_sub(1).map(|i| rows[i]).filter(|id| is_title(&lines[*id]));
        let group = next_group(lines, ids);
        for id in &rows[i..i + 3] {
            lines[*id].paragraph = Some(group);
        }
        if let Some(title) = title {
            set_band(lines, ids, &[title]);
        }
    }
}

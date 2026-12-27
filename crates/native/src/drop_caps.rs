//! Paragraphs whose shape gives them away: with a large first letter, or
//! hanging beside "a)". The port of `local_text.py`.

use pyext::re;

use crate::geom::{self, BBox};
use crate::lanes::scale;
use crate::model::{Kind, Line};

fn next_group(lines: &[Line]) -> i64 {
    lines.iter().filter_map(|line| line.paragraph).max().unwrap_or(-1) + 1
}

fn mark(line: &mut Line, group: i64) {
    line.kind = Some(Kind::Text);
    line.paragraph = Some(group);
    line.cannot_be_title = true;
}

pub fn mark_drop_caps(lines: &mut [Line]) {
    let mut group = next_group(lines);
    for at in 0..lines.len() {
        let Some((run, spaces)) = drop_cap(lines, at) else { continue };
        if spaces > 0 {
            let line = &mut lines[at];
            let prefix: String = line.chars[..=spaces].iter().map(|c| c.text.as_str()).collect();
            if let Some(rest) = line.text.strip_prefix(&prefix) {
                line.text = format!("{}{rest}", line.chars[0].text);
            }
        }
        run.into_iter().for_each(|i| mark(&mut lines[i], group));
        group += 1;
    }
}

/// The lines of the paragraph that starts here with a large letter, and the
/// number of spaces after that.
fn drop_cap(lines: &[Line], at: usize) -> Option<(Vec<usize>, usize)> {
    let first = &lines[at];
    let is_within = |text: &str, range: std::ops::RangeInclusive<char>| {
        let mut chars = text.chars();
        chars.next().is_some_and(|c| range.contains(&c)) && chars.next().is_none()
    };
    if !first.is_upright() || first.chars.len() < 4 || !is_within(&first.chars[0].text, 'A'..='Z') {
        return None;
    }
    let is_empty_space = |c: &crate::model::Char| c.is_space() && !(c.bbox[2] > c.bbox[0] || c.bbox[3] > c.bbox[1]);
    let spaces = first.chars[1..].iter().take_while(|c| is_empty_space(c)).count();
    let suffix: Vec<BBox> =
        first.chars[1 + spaces..].iter().take_while(|c| is_within(&c.text, 'a'..='z')).map(|c| c.bbox).collect();
    if !(2..=11).contains(&suffix.len()) {
        return None;
    }
    let cap = first.chars[0].bbox;
    let body = geom::hull(&suffix)?;
    let em = geom::median(suffix.iter().map(geom::height));
    let cap_height = geom::height(&cap);
    let within = |v: f64, low: f64, high: f64| low <= v && v <= high;
    if em <= 0.0
        || cap_height < 3.0 * em
        || !within(body[0] - cap[2], -0.1 * em, 1.5 * em)
        || !within(body[3], cap[1] + 0.2 * cap_height, cap[1] + 0.75 * cap_height)
    {
        return None;
    }
    let others = || lines.iter().enumerate().filter(|(i, _)| *i != at);
    let is_wrapped =
        |line: &Line| (line.bbox[0] - body[0]).abs() <= 0.5 * em && body[1] < line.bbox[1] && line.bbox[1] < cap[3];
    let edge = geom::largest(others().filter(|(_, l)| is_wrapped(l)).map(|(_, l)| l.bbox[2])).unwrap_or(body[2]);
    let is_peer = |line: &Line| {
        line.is_upright()
            && line.bbox[0] >= cap[0] - 0.4 * em
            && line.bbox[2] <= edge + 0.5 * em
            && within(scale(line, &line.bbox), 0.85 * em, 1.15 * em)
            && line.bbox[1] >= body[1] - 0.2 * em
    };
    let mut peers: Vec<usize> = others().filter(|(_, l)| is_peer(l)).map(|(i, _)| i).collect();
    peers.sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox));
    let mut run = vec![at];
    let mut bottom = body[3];
    for i in peers {
        let line = &lines[i];
        if line.kind.is_some()
            || re!(r"^\s*(?:\d+[.)]|[a-z][.)])\s").is_match(&line.text)
            || line.bbox[1] - bottom > 0.85 * em
        {
            break;
        }
        if line.bbox[1] < cap[3] - em && line.bbox[0] < body[0] - 0.5 * em {
            continue;
        }
        run.push(i);
        bottom = bottom.max(line.bbox[3]);
    }
    let count = |test: &dyn Fn(&BBox) -> bool| run[1..].iter().filter(|i| test(&lines[**i].bbox)).count();
    let wrapped = count(&|b| (b[0] - body[0]).abs() <= 0.5 * em && b[1] > body[1] + 0.5 * em);
    let returned = count(&|b| b[1] >= cap[3] - em && (b[0] - cap[0]).abs() <= 0.5 * em);
    (wrapped >= 2 && returned >= 2).then_some((run, spaces))
}

pub fn mark_lettered_paragraphs(lines: &mut [Line]) {
    let mut group = next_group(lines);
    for at in 0..lines.len() {
        let Some(run) = lettered_paragraph(lines, at) else { continue };
        run.into_iter().for_each(|i| mark(&mut lines[i], group));
        group += 1;
    }
}

/// The lines beside a lone "a)".
fn lettered_paragraph(lines: &[Line], at: usize) -> Option<Vec<usize>> {
    let marker = &lines[at];
    if !marker.is_upright() || marker.kind.is_some() || !re!(r"^[a-z][.)]\Z").is_match(pyext::strip(&marker.text)) {
        return None;
    }
    let em = scale(marker, &marker.bbox);
    let within = |v: f64, low: f64, high: f64| low * em <= v && v <= high * em;
    let is_host = |line: &Line| {
        line.is_upright()
            && line.kind.is_none()
            && line.paragraph.is_none()
            && (line.bbox[3] - marker.bbox[3]).abs() <= 0.25 * em
            && within(line.bbox[0] - marker.bbox[2], 0.5, 3.0)
            && pyext::split_ws(&line.text).count() >= 5
    };
    let mut hosts = (0..lines.len()).filter(|i| *i != at && is_host(&lines[*i]));
    let (Some(host), None) = (hosts.next(), hosts.next()) else { return None };
    let first = &lines[host];
    let is_below = |line: &Line| {
        line.is_upright() && line.bbox[1] > first.bbox[1] + 0.5 * em && (line.bbox[0] - first.bbox[0]).abs() <= 0.2 * em
    };
    let mut candidates: Vec<usize> = (0..lines.len()).filter(|i| is_below(&lines[*i])).collect();
    candidates.sort_by(|a, b| geom::order(lines[*a].bbox[1], lines[*b].bbox[1]));
    let is_size = |line: &Line| within(scale(line, &line.bbox), 0.85, 1.15);
    let mut run = vec![host];
    let mut bottom = first.bbox[3];
    for i in &candidates {
        let line = &lines[*i];
        if line.kind.is_some()
            || line.paragraph.is_some()
            || !is_size(line)
            || line.font != first.font
            || !within(line.bbox[1] - bottom, -0.15, 0.55)
            || re!(r"^\s*(?:\d+|[a-z])[.)]\s").is_match(&line.text)
        {
            break;
        }
        run.push(*i);
        bottom = line.bbox[3];
    }
    if run.len() < 3 {
        return None;
    }
    let continues = |i: &usize| {
        let line = &lines[*i];
        !run.contains(i) && is_size(line) && line.font != first.font && within(line.bbox[1] - bottom, -0.15, 0.55)
    };
    let right = geom::largest(run.iter().map(|i| lines[*i].bbox[2]))?;
    let intrudes = |i: usize| {
        let bbox = lines[i].bbox;
        i != at
            && !run.contains(&i)
            && first.bbox[1] <= bbox[1]
            && bbox[1] <= bottom
            && first.bbox[0] + 0.2 * em < bbox[0]
            && bbox[0] < right
    };
    if candidates.iter().any(continues) || (0..lines.len()).any(intrudes) {
        return None;
    }
    run.insert(0, at);
    Some(run)
}

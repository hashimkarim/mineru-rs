//! Which lines are labels of a figure, and figures with their labels.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::faces::{self, Region};
use super::{Candidate, Number, figure_caption, frames, is_number, lane_around, lane_of, strong, text_lanes};
use crate::block::Block;
use crate::captions;
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::lines;
use crate::merging::join_row;
use crate::model::{Id, Kind, Line, Lines, Row, Rule};
use crate::source::Source;
use crate::spatial;

pub(crate) fn ends_sentence(text: &str) -> bool {
    pyext::rstrip(text).ends_with(['.', '!', '?'])
}

/// Marks captions that run over several lines next to a figure, and tells
/// which lines captions keep for themselves.
pub(crate) fn keep_captions(lines: &mut Lines, ids: &[Id], cores: &[BBox], em: f64) -> BTreeSet<i64> {
    let mut ordered: Vec<Id> = ids.iter().copied().filter(|i| lines[*i].is_upright()).collect();
    ordered
        .sort_by(|a, b| geom::by_top(&lines[*a].bbox, &lines[*b].bbox).then(lines[*a].source.cmp(&lines[*b].source)));
    let mut kept = BTreeSet::new();
    for (at, &seed) in ordered.iter().enumerate() {
        if !figure_caption().is_match(&lines[seed].text) {
            continue;
        }
        let rest = &ordered[at + 1..];
        mark_wrapped(lines, ids, seed, rest, cores, em, &mut kept);
        let first = &lines[seed];
        let near = |core: &&BBox| {
            let center = geom::center_y(&first.bbox);
            geom::overlap_x(&first.bbox, core) >= 0.35
                && ((core[3] - 2.5 * em..=core[3] + 2.5 * em).contains(&center)
                    || (-0.25 * em..=4.0 * em).contains(&(core[1] - first.bbox[3])))
        };
        let near: Vec<&BBox> = cores.iter().filter(near).collect();
        let Some(top) = geom::smallest(near.iter().map(|core| core[1])) else { continue };
        kept.insert(first.source);
        let is_above = near.iter().any(|core| first.bbox[3] <= core[1] + 0.25 * em);
        let mut previous = first;
        for line in rest.iter().map(|i| &lines[*i]) {
            if line.bbox[1] - previous.bbox[3] > 0.75 * em {
                break;
            }
            if geom::center_y(&line.bbox) <= geom::center_y(&previous.bbox) {
                continue;
            }
            let is_inset = is_above
                && line.bbox[0] >= first.bbox[0] - 0.25 * em
                && line.bbox[2] <= first.bbox[2] + 0.25 * em
                && !re!(r"^\s*[+−-]?\d+(?:[,.]\d+)?%?\s*\Z").is_match(&line.text)
                && !figure_caption().is_match(&line.text)
                && !re!(r"(?i)^\s*(?:sources?|notes?)\s*:").is_match(&line.text)
                && line.bbox[3] <= top;
            if is_above && !is_inset {
                break;
            }
            let differs = first.font.is_some() && line.font.is_some() && first.font != line.font;
            if !is_inset && (line.bbox[0] - first.bbox[0]).abs() > em || differs {
                continue;
            }
            kept.insert(line.source);
            previous = line;
            if ends_sentence(&line.text) {
                break;
            }
        }
    }
    kept
}

/// Marks a caption above a figure whose lines have the same font.
fn mark_wrapped(
    lines: &mut Lines,
    ids: &[Id],
    seed: Id,
    rest: &[Id],
    cores: &[BBox],
    em: f64,
    kept: &mut BTreeSet<i64>,
) {
    let first = &lines[seed];
    if first.font.is_none() || !captions::is_caption(&first.text) {
        return;
    }
    let mut wrapped = vec![seed];
    for &tail in rest {
        let (line, last) = (&lines[tail], &lines[wrapped[wrapped.len() - 1]]);
        if line.bbox[1] - last.bbox[3] > 0.75 * em {
            break;
        }
        let weight = |l: &Line| l.weight.filter(|w| *w != 0.0).unwrap_or(400.0);
        if !lanes::share_family(line.font.as_ref(), first.font.as_ref())
            || (weight(line) - weight(first)).abs() >= 100.0
            || (line.bbox[0] - first.bbox[0]).abs() > 0.3 * em
            || geom::center_y(&line.bbox) <= geom::center_y(&last.bbox)
        {
            continue;
        }
        if re!(r"\b[A-Za-z]{2,}\b").count(&line.text) < 2
            || figure_caption().is_match(&line.text)
            || geom::width(&line.bbox) > 1.5 * geom::width(&first.bbox)
        {
            break;
        }
        wrapped.push(tail);
    }
    if wrapped.len() < 2 {
        return;
    }
    let bounds = geom::hull(wrapped.iter().map(|i| &lines[*i].bbox)).expect("there are lines");
    let is_parent = |core: &BBox| {
        geom::overlap_x(&bounds, core) >= 0.35
            && (0.0..=4.0 * em).contains(&(core[1] - bounds[3]))
            && first.bbox[3] <= core[1]
    };
    if cores.iter().any(is_parent) {
        let group = ids.iter().filter_map(|i| lines[*i].paragraph).max().unwrap_or(-1) + 1;
        for id in wrapped {
            let line = &mut lines[id];
            line.kind = Some(Kind::Caption);
            line.cannot_be_title = true;
            line.paragraph = Some(group);
            kept.insert(line.source);
        }
    }
}

/// Short last lines of paragraphs that end right above a figure.
fn keep_tails(lines: &[&Line], candidates: &[Candidate], lanes: &[Lane], em: f64) -> BTreeSet<i64> {
    let upright: Vec<&&Line> = lines.iter().filter(|l| l.is_upright()).collect();
    let mut kept = BTreeSet::new();
    for tail in &upright {
        let at = lane_of(&tail.bbox, lanes);
        let lane = &lanes[at];
        let width = geom::width(&tail.bbox);
        if width > 0.5 * lane.width() {
            continue;
        }
        let near: Vec<&Candidate> = candidates
            .iter()
            .filter(|c| c.lane.is_none_or(|l| l == at) && tail.bbox[3] <= c.core[1] + 0.25 * em)
            .filter(|c| is_label(tail, &c.core, em, c.margin))
            .collect();
        if near.is_empty() {
            continue;
        }
        let height = lanes::scale(tail, &tail.bbox);
        let ends_with_tail = |previous: &&&&Line| {
            let own = geom::width(&previous.bbox);
            let other = lanes::scale(previous, &previous.bbox);
            previous.source != tail.source
                && lane_of(&previous.bbox, lanes) == at
                && (-0.25 * em..=0.75 * em).contains(&(tail.bbox[1] - previous.bbox[3]))
                && (previous.bbox[0] - tail.bbox[0]).abs() <= 0.75 * em
                && own >= 0.75 * lane.width()
                && lane.right - previous.bbox[2] <= em
                && own >= 1.5 * width
                && other.max(height) <= 1.25 * other.min(height)
                && !(previous.font.is_some() && tail.font.is_some() && previous.font != tail.font)
                && !near.iter().any(|c| is_label(previous, &c.core, em, c.margin))
        };
        if upright.iter().any(|l| ends_with_tail(&l)) {
            kept.insert(tail.source);
        }
    }
    kept
}

/// Whether a line stands so close to a figure that it is a label of it.
pub(crate) fn is_label(line: &Line, core: &BBox, em: f64, margin: f64) -> bool {
    if re!(r"(?i)^\s*(?:sources?|notes?|资料来源|数据来源|来源|注)\s*[:：]").is_match(&line.text) {
        return false;
    }
    let is_item =
        re!(r"^\s*(?:\d+[.、]\s*(?=[\u4e00-\u9fff])|[（(][一二三四五六七八九十]+[）)]|[一二三四五六七八九十]+、)");
    if geom::share_in(&line.ink_or_box(), core) < 0.5 && is_item.is_match(&line.text) {
        return false;
    }
    let b = &line.bbox;
    if geom::contains(core, geom::center_x(b), geom::center_y(b)) {
        return true;
    }
    let height = super::height_of(line);
    let length = |b: &BBox| if matches!(line.angle, 90 | 270) { geom::height(b) } else { geom::width(b) };
    let (own, whole) = (length(b), length(core));
    let (across, down) = (geom::gap_x(core, b), geom::gap_y(core, b));
    let is_short = own <= 8.0 * height && own <= 0.45 * whole;
    let is_dates = || re!(r"^\s*(?:\d{4}\s*\([A-Za-z]+\)\s*){2,}\s*\Z").is_match(&line.text) && own <= 1.15 * whole;
    if matches!(line.angle, 0 | 180) && (is_short || is_dates()) && geom::overlap_x(b, core) >= 0.15 && down <= 2.5 * em
    {
        return true;
    }
    if own > (5.0 * height).min(0.5 * whole) {
        return false;
    }
    if geom::overlap_x(b, core) >= 0.15 {
        return down <= margin * em;
    }
    if geom::overlap_y(b, core) >= 0.15 {
        return across <= (margin * em).max(0.2 * geom::width(core));
    }
    let corner = margin.min(1.5) * em;
    across <= corner && down <= corner && pyext::hypot(across, down) <= corner
}

/// The members of a fraction with its left side above a figure, which are a
/// formula and no label.
fn fraction_above(lines: &[&Line], rules: &[Rule], core: &BBox, em: f64) -> BTreeSet<i64> {
    for bar in rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox) {
        if !((em..=4.0 * em).contains(&geom::width(&bar))
            && core[0] <= bar[0]
            && bar[0] < bar[2]
            && bar[2] <= core[2]
            && (2.0 * em..=5.0 * em).contains(&(core[1] - bar[3])))
        {
            continue;
        }
        let mut band: Vec<(&&Line, BBox)> = lines
            .iter()
            .filter(|l| l.is_upright() && l.kind.is_none())
            .map(|l| (l, l.ink_or_box()))
            .filter(|(_, b)| (geom::center_y(b) - bar[1]).abs() <= 1.8 * em)
            .collect();
        let leads =
            |(l, b): &&(&&Line, BBox)| pyext::rstrip(&l.text).ends_with('=') && (0.0..=em).contains(&(bar[0] - b[2]));
        let Some(left) = band.iter().find(leads).map(|(_, b)| b[0]) else { continue };
        band.sort_by(|a, b| geom::order(a.1[0], b.1[0]));
        let mut members: Vec<(i64, BBox)> = Vec::new();
        let mut right = left;
        for (line, b) in band.iter().filter(|(_, b)| b[0] >= left) {
            let is_condition = re!(r"(?i)^(?:for|if|where)\b.*[<>=≤≥]").is_match(pyext::strip(&line.text));
            let limit = if is_condition { 4.0 } else { 2.5 };
            if b[0] - right > limit * em || !is_condition && re!(r"[a-zA-Z]{4,}").is_match(&line.text) {
                break;
            }
            members.push((line.source, *b));
            right = right.max(b[2]);
        }
        let on_bar = |b: &&BBox| bar[0] - 0.2 * em <= b[0] && b[0] < b[2] && b[2] <= bar[2] + 0.2 * em;
        let stack: Vec<&BBox> = members.iter().map(|(_, b)| b).filter(on_bar).collect();
        if stack.iter().any(|b| (0.0..=em).contains(&(bar[1] - b[3])))
            && stack.iter().any(|b| (0.0..=em).contains(&(b[1] - bar[3])))
            && members.iter().map(|(_, b)| b[3]).fold(f64::MIN, f64::max) + em <= core[1]
        {
            return members.into_iter().map(|(source, _)| source).collect();
        }
    }
    BTreeSet::new()
}

/// A line below an image that is nothing but a link.
fn is_outer_link(line: &Line, core: &BBox, images: &[BBox]) -> bool {
    let ink = line.ink_or_box();
    let em = lanes::scale(line, &ink);
    line.is_upright()
        && (0.0..=1.5 * em).contains(&(ink[1] - core[3]))
        && (ink[0] - core[0]).abs() <= em
        && images.iter().any(|image| geom::share_in(core, image) >= 0.95)
}

/// The rows of lines, in the order they came.
fn by_row<'a>(lines: &[&'a Line], key: impl Fn(&Line) -> usize) -> Vec<Vec<&'a Line>> {
    let mut rows: Vec<((i32, bool, i64, usize), Vec<&Line>)> = Vec::new();
    for line in lines {
        let key = (line.angle, line.row.is_none(), line.row.unwrap_or(line.source), key(line));
        match rows.iter_mut().find(|(k, _)| *k == key) {
            Some((_, row)) => row.push(line),
            None => rows.push((key, vec![line])),
        }
    }
    rows.into_iter().map(|(_, row)| row).collect()
}

/// Figures made of drawings.
#[derive(Default)]
pub struct Found {
    /// Each with the lines it took.
    pub blocks: Vec<(Block, BTreeSet<i64>)>,
    pub claimed: BTreeSet<i64>,
    /// Filled shapes with labels, to be decided on later.
    pub deferred: Vec<Region>,
    /// Lines of formulas that stand above a figure.
    pub detached: Vec<Vec<Id>>,
}

/// Finds the figures made of drawings together with their labels.
pub fn find(
    source: &mut Source,
    tables: &[BBox],
    claimed: &BTreeSet<i64>,
    cores: &[BBox],
    all_lines: &[&Line],
    linked: &BTreeSet<i64>,
) -> Found {
    let mut found = Found::default();
    let mut isolated = strong::isolated(source);
    let ids: Vec<Id> = source.ids.iter().copied().filter(|i| !claimed.contains(&source.lines[*i].source)).collect();
    if ids.len() < 2 {
        let is_free = |b: &&BBox| !tables.iter().any(|t| geom::share_of_smaller(b, t) >= 0.5);
        let image = |b: &BBox| (Block::image(*b, String::new()), BTreeSet::new());
        found.blocks = isolated.iter().filter(is_free).map(image).collect();
        return found;
    }
    if source.rules.len() < 4 && cores.is_empty() && source.paths.len() < 4 {
        return found;
    }
    let lines = source.lines.view(&ids);
    let em = strong::em_of(source, geom::median(lines.iter().map(|l| super::height_of(l))));
    let occupied: Vec<BBox> = tables.iter().chain(cores).copied().collect();
    let regions = faces::labelled(source, &lines, &occupied, em, all_lines, claimed);
    if source.rules.len() < 4 && cores.is_empty() && regions.is_empty() {
        return found;
    }
    let is_empty = |b: &BBox| {
        !source.lines().iter().any(|l| geom::share_in(&l.bbox, b) > 0.05)
            && !source.images.iter().any(|raster| geom::share_of_smaller(b, raster) > 0.2)
    };
    let containers = strong::filled_containers(&source.paths, source.size, em);
    isolated.extend(containers.into_iter().filter(is_empty));
    let lanes = text_lanes(&source.lines, &ids, source.size, em);
    let mut candidates = candidates(source, tables, cores, &lanes, &lines, em);
    found.deferred = regions
        .into_iter()
        .filter(|r| !candidates.iter().any(|c| geom::share_of_smaller(&r.bbox, &c.core) >= 0.25))
        .collect();
    if candidates.is_empty() {
        return found;
    }
    let all_cores: Vec<BBox> = candidates.iter().map(|c| c.core).collect();
    // Rows are formed before captions are marked, as the marks do not change them.
    let mut kept = keep_captions(&mut source.lines, &ids, &all_cores, em);
    let lines = source.lines.view(&ids);
    kept.extend(keep_tails(&lines, &candidates, &lanes, em));
    let mut detached: Vec<(BBox, BTreeSet<i64>)> = Vec::new();
    for core in cores.iter().filter(|c| !isolated.contains(c) && all_cores.contains(c)) {
        let members = fraction_above(&lines, &source.rules, core, em);
        kept.extend(&members);
        detached.push((*core, members));
    }
    for row in by_row(&lines, |l| lane_of(&l.bbox, &lanes)) {
        if row.iter().any(|l| kept.contains(&l.source)) {
            continue;
        }
        if let Some(at) = owner(&row, &candidates, lane_of(&row[0].bbox, &lanes), source, linked, em) {
            candidates[at].lines.extend(row.iter().map(|l| l.source));
        }
    }
    let by_source: BTreeMap<i64, Id> = ids.iter().map(|i| (source.lines[*i].source, *i)).collect();
    for candidate in &candidates {
        let core = candidate.core;
        if isolated.iter().any(|b| geom::share_in(&core, b) >= 0.95 && geom::share_in(b, &core) >= 0.95) {
            found.blocks.push((Block::image(core, String::new()), BTreeSet::new()));
            continue;
        }
        let members: Vec<&Line> = candidate.lines.iter().map(|s| &source.lines[by_source[s]]).collect();
        let equation = detached.iter().rev().find(|(c, _)| *c == core).filter(|(_, m)| !m.is_empty());
        if let Some((_, equation)) = equation {
            found.detached.push(equation.iter().map(|s| by_source[s]).collect());
        }
        if members.len() < 2 && equation.is_none() {
            continue;
        }
        let mut block = Block::image(core, String::new());
        if let Some(labels) = geom::hull(members.iter().map(|l| &l.bbox)) {
            block.content = content(&members, source.size);
            if block.content.is_empty() {
                continue;
            }
            block.bbox = geom::union(&core, &labels);
        }
        block.is_numeric_grid = is_numeric_grid(&members);
        block.retain(&members);
        found.claimed.extend(&candidate.lines);
        found.blocks.push((block, candidate.lines.clone()));
    }
    found.blocks.sort_by(|a, b| geom::by_top(&a.0.bbox, &b.0.bbox));
    found
}

fn candidates(
    source: &Source,
    tables: &[BBox],
    cores: &[BBox],
    lanes: &[Lane],
    lines: &[&Line],
    em: f64,
) -> Vec<Candidate> {
    let mut framed = frames(source, em, 0.5);
    framed.retain(|core| !tables.iter().any(|t| geom::share_of_smaller(core, t) >= 0.5));
    if !source.discarded_forms.is_empty() {
        framed.retain(|core| !crate::rasters::carries_prose_panel(source, core, lines, em));
    }
    let plots = strong::raster_plots(source);
    let is_known = |core: &&BBox| !cores.iter().any(|c| geom::share_of_smaller(core, c) >= 0.5);
    let mut output: Vec<Candidate> =
        framed.iter().filter(is_known).map(|core| Candidate::new(*core, Some(lane_of(core, lanes)))).collect();
    for core in cores.iter().filter(|c| !tables.iter().any(|t| geom::share_of_smaller(c, t) >= 0.5)) {
        let is_framed = |f: &BBox| geom::share_of_smaller(f, core) >= 0.5 && geom::area(f) >= 0.8 * geom::area(core);
        let mut candidate = Candidate::new(*core, lane_around(core, lanes, em));
        candidate.margin = if framed.iter().any(is_framed) { 2.5 } else { 1.0 };
        candidate.is_strict = plots.iter().any(|p| geom::share_in(core, p) >= 0.98 && geom::share_in(p, core) >= 0.98);
        output.push(candidate);
    }
    output
}

/// The figure that a whole row of labels belongs to.
fn owner(
    row: &[&Line],
    candidates: &[Candidate],
    lane: usize,
    source: &Source,
    linked: &BTreeSet<i64>,
    em: f64,
) -> Option<usize> {
    let mut best: Option<(i64, f64, usize)> = None;
    for (i, candidate) in candidates.iter().enumerate() {
        let core = &candidate.core;
        let is_member = |l: &&Line| {
            if candidate.is_strict {
                geom::share_in(&l.bbox, core) >= 0.95
            } else {
                is_label(l, core, em, candidate.margin)
            }
        };
        if candidate.lane.is_some_and(|l| l != lane)
            || row.iter().any(|l| linked.contains(&l.source) && is_outer_link(l, core, &source.images))
            || !row.iter().all(is_member)
        {
            continue;
        }
        let is_inside = |l: &&&Line| geom::contains(core, geom::center_x(&l.bbox), geom::center_y(&l.bbox));
        let inside = row.iter().filter(is_inside).count() as i64;
        let distance = pyext::fsum(row.iter().map(|l| geom::distance(&l.bbox, core))) / row.len() as f64;
        let score = (-inside, distance, i);
        if best.is_none_or(|b| score < b) {
            best = Some(score);
        }
    }
    best.map(|b| b.2)
}

/// Whether the labels of a figure are a table of numbers.
pub(crate) fn is_numeric_grid(members: &[&Line]) -> bool {
    let mut numbers: Vec<&&Line> = members.iter().filter(|l| is_number(&l.text, Number::Cell)).collect();
    if numbers.len() < 12 {
        return false;
    }
    let em = geom::median(numbers.iter().map(|l| lanes::scale(l, &l.bbox)));
    numbers.sort_by(|a, b| {
        geom::order(geom::center_y(&a.bbox), geom::center_y(&b.bbox)).then(geom::order(a.bbox[0], b.bbox[0]))
    });
    let mut rows: Vec<Vec<&BBox>> = Vec::new();
    for line in numbers {
        let center = geom::center_y(&line.bbox);
        match rows.last_mut() {
            Some(row) if (center - geom::center_y(row[0])).abs() <= 0.4 * em => row.push(&line.bbox),
            _ => rows.push(vec![&line.bbox]),
        }
    }
    rows.retain(|row| row.len() >= 3);
    if rows.len() < 4 {
        return false;
    }
    let aligned =
        |row: &Vec<&BBox>| rows[0].iter().filter(|b| row.iter().any(|o| (b[0] - o[0]).abs() <= em)).count() >= 3;
    rows.iter().filter(|row| aligned(row)).count() >= 4
}

fn is_chart(members: &[&Line]) -> bool {
    let is_value = |l: &&&Line| re!(r"^[\d.,%+/−-]+\Z").is_match(pyext::strip(&l.text));
    let count = members.iter().filter(is_value).count();
    count >= 6 && count as f64 >= 0.45 * members.len() as f64
}

/// The text of a figure, laid out as on the page if it is a chart.
pub fn spatial_content(members: &[&Line], size: Size) -> String {
    if is_chart(members) && members.iter().all(|l| l.is_upright()) {
        let items: Vec<(&str, BBox)> = members.iter().map(|l| (l.text.as_str(), l.bbox)).collect();
        return pyext::strip(&lines::sanitize(&spatial::project_items(&items), true)).to_string();
    }
    content(members, size)
}

/// The text of a figure, row by row.
pub(crate) fn content(members: &[&Line], size: Size) -> String {
    let is_chart = is_chart(members);
    let mut rows: Vec<(BBox, String)> = Vec::new();
    let mut turned: Vec<(usize, BBox, i32, f64)> = Vec::new();
    for row in by_row(members, |_| 0) {
        let bbox = geom::hull(row.iter().map(|l| &l.bbox)).expect("a row has lines");
        let angle = row[0].angle;
        let local: Vec<Row> = row.iter().map(|l| (*l, geom::upright(&l.bbox, size, angle))).collect();
        let text = join_row(&local, size);
        if !text.is_empty() {
            if is_chart && matches!(angle, 90 | 270) {
                turned.push((rows.len(), bbox, angle, row[0].height));
            }
            rows.push((bbox, text));
        }
    }
    // Labels below an axis start on one line, though they read downwards.
    for (_, bounds, angle, em) in &turned {
        let is_peer = |(_, b, other, height): &&(usize, BBox, i32, f64)| {
            other == angle && (b[1] - bounds[1]).abs().min((b[3] - bounds[3]).abs()) <= 0.5 * em.min(*height)
        };
        let peers: Vec<_> = turned.iter().filter(is_peer).collect();
        if peers.len() >= 3 {
            let top = peers.iter().map(|p| p.1[1]).fold(f64::MAX, f64::min);
            peers.iter().for_each(|(i, b, ..)| rows[*i].0 = [b[0], top, b[2], b[3]]);
        }
    }
    rows.sort_by(|a, b| geom::by_top(&a.0, &b.0));
    let text = rows.into_iter().map(|(_, text)| text).collect::<Vec<_>>().join("\n");
    pyext::strip(&lines::sanitize(&text, true)).to_string()
}

/// Turns the blocks that a filled shape consists of into one figure.
pub fn settle_regions(blocks: &mut Vec<Block>, regions: &[Region], lines: &Lines, size: Size) {
    let squeeze = |text: &str| pyext::split_ws(text).collect::<String>();
    for region in regions {
        let expected: BTreeMap<i64, &Line> = region.members.iter().map(|l| (l.source, l)).collect();
        let mut removed = BTreeSet::new();
        let mut found: BTreeSet<i64> = BTreeSet::new();
        let mut is_whole = true;
        for (i, block) in blocks.iter().enumerate() {
            if geom::share_of_smaller(&block.bbox, &region.bbox) <= 0.0 {
                continue;
            }
            let own = lines.view(&block.lines);
            let ids: BTreeSet<i64> = own.iter().map(|l| l.source).collect();
            let is_plain = matches!(block.kind, Kind::Text | Kind::Header | Kind::Footer | Kind::ParagraphTitle);
            let is_same = |l: &&Line| {
                !(l.is_structural_title || l.is_section_title || l.title_band.is_some())
                    && squeeze(&l.text) == squeeze(&expected[&l.source].text)
                    && geom::share_of_smaller(&l.bbox, &expected[&l.source].bbox) >= 0.9
            };
            if !is_plain
                || own.is_empty()
                || geom::share_in(&block.bbox, &region.bbox) < 0.98
                || !ids.iter().all(|s| expected.contains_key(s) && !found.contains(s))
                || ids.len() != own.len()
                || !own.iter().all(is_same)
            {
                is_whole = false;
                break;
            }
            removed.insert(i);
            found.extend(ids);
        }
        if is_whole && found.len() == expected.len() {
            let mut at = 0..;
            blocks.retain(|_| !removed.contains(&at.next().expect("endless")));
            let members: Vec<&Line> = region.members.iter().collect();
            let mut block = Block::image(region.bbox, content(&members, size));
            block.retain(&members);
            blocks.push(block);
        }
    }
}

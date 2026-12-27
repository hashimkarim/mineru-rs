//! Captions close to a table, and small tables that only a caption or a form
//! shows: parts of `table_detection.py`.

use std::collections::BTreeSet;

use pdfdoc::paths::PathInfo;
use pyext::re;

use super::annotations::is_note;
use super::rows::{fragments, group};
use super::{Annotation, Table, grid, levels, sources, usual_em};
use crate::evidence::is_bold_line;
use crate::geom::{self, BBox};
use crate::model::{Kind, Line, Rule};
use crate::source::Source;

fn upright(source: &Source) -> Vec<&Line> {
    source.lines().into_iter().filter(|l| l.is_upright()).collect()
}

/// The horizontal rules at least this long, from top to bottom.
fn long_rules(source: &Source, least: f64) -> Vec<BBox> {
    let is_long = |r: &&Rule| r.is_horizontal && geom::width(&r.bbox) >= least;
    let mut rules: Vec<BBox> = source.rules.iter().filter(is_long).map(|r| r.bbox).collect();
    rules.sort_by(|a, b| geom::order(a[1], b[1]));
    rules
}

fn right_end(lines: &[&Line]) -> f64 {
    lines.iter().map(|l| l.bbox[2]).fold(f64::MIN, f64::max)
}

/// The caption right above or below a table.
pub fn caption_near(lines: &[&Line], bounds: &BBox, em: f64, most_below: f64) -> Option<Annotation> {
    let upright = || lines.iter().copied().filter(|l| l.is_upright());
    let numbered = re!(r"(?i)^\s*(?:table|tab\.?|表格?)\s*(?:[:：]|(?:\d+(?:\.\d+)*|[IVX]+)[.:：\s])");
    let above = |l: &Line| bounds[1] - l.bbox[3];
    let below = |l: &Line| l.bbox[1] - bounds[3];
    let is_numbered = |l: &&Line| {
        numbered.is_match(&l.text)
            && geom::overlap_x(&l.bbox, bounds) >= 0.5
            && ((0.0..=4.0 * em).contains(&above(l)) || (0.0..=most_below * em).contains(&below(l)))
    };
    let mut seeds: Vec<&Line> = upright().filter(is_numbered).collect();
    if seeds.is_empty() {
        let width = geom::width(bounds);
        let is_title = |l: &&Line| {
            (l.weight.is_some_and(|w| w >= 600.0) || is_bold_line(l))
                && (0.0..=0.75 * em).contains(&above(l))
                && (0.1 * width..=0.7 * width).contains(&geom::width(&l.bbox))
                && (geom::center_x(&l.bbox) - geom::center_x(bounds)).abs() <= 0.03 * width
                && !re!(r"^\s*[\d.,:() -]+\s*\Z").is_match(&l.text)
        };
        seeds = upright().filter(is_title).collect();
    }
    let seed = geom::first_min(seeds, |l| above(l).abs().min(below(l).abs()))?;
    let is_below = below(seed) >= 0.0;
    let mut members = vec![seed];
    let mut sorted = lines.to_vec();
    sorted.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    for line in sorted.into_iter().filter(|l| !std::ptr::eq(*l, seed) && l.is_upright()) {
        let has_size = (line.height - seed.height).abs() <= 0.2 * em;
        let gap = line.bbox[0] - right_end(&members);
        if (geom::center_y(&line.bbox) - geom::center_y(&seed.bbox)).abs() <= 0.3 * em
            && (0.0..=4.0 * em).contains(&gap)
            && has_size
            && line.bbox[2] <= bounds[2] + em
        {
            members.push(line);
            continue;
        }
        let is_outside = if is_below { line.bbox[1] >= bounds[3] } else { line.bbox[3] <= bounds[1] };
        if line.bbox[1] < seed.bbox[1] + 0.5 * em || !is_outside {
            continue;
        }
        let bottom = members.iter().map(|l| l.bbox[3]).fold(f64::MIN, f64::max);
        if line.bbox[1] - bottom > 0.8 * em || !has_size || geom::overlap_x(&line.bbox, &seed.bbox) < 0.5 {
            break;
        }
        members.push(line);
    }
    let bbox = geom::hull(members.iter().map(|l| &l.bbox))?;
    let lines = members.iter().map(|l| (l.source, l.bbox)).collect();
    Some(Annotation { kind: Kind::Caption, bbox, lines })
}

/// Cuts off a paragraph that follows the last row of numbers.
pub fn trim_tail(source: &Source, table: &mut Table) {
    let core = table.core.unwrap_or(table.local);
    if table.angle != 0 {
        return;
    }
    let is_member = |l: &&Line| {
        core[0] - 2.0 <= l.bbox[0]
            && l.bbox[2] <= core[2] + 2.0
            && (core[1]..=core[3]).contains(&geom::center_y(&l.bbox))
    };
    let members: Vec<&Line> = upright(source).into_iter().filter(is_member).collect();
    let Some(em) = usual_em(&members) else { return };
    let width = geom::width(&core);
    if width < 8.0 * em {
        return;
    }
    let is_numeric = |row: &&Vec<&Line>| {
        let lefts = || row.iter().map(|l| l.bbox[0]);
        let number = re!(r"^[+\-−$€£¥\d.,()%‰\s]+\Z");
        row.len() >= 2
            && lefts().fold(f64::MIN, f64::max) - lefts().fold(f64::MAX, f64::min) >= 0.3 * width
            && row.iter().filter(|l| number.is_match(pyext::strip(&l.text))).count() >= 2
    };
    let rows = levels(&members, 0.45 * em);
    let numeric: Vec<&Vec<&Line>> = rows.iter().filter(is_numeric).collect();
    if numeric.len() < 3 {
        return;
    }
    let data = || numeric.iter().flat_map(|row| row.iter());
    let last = data().map(|l| l.bbox[3]).fold(f64::MIN, f64::max);
    let data_em = geom::median(data().map(|l| l.height));
    let is_prose = |l: &&Line| {
        l.bbox[1] - last >= 0.65 * em
            && geom::width(&l.bbox) >= 0.8 * width
            && (l.bbox[0] - core[0]).abs() <= 0.5 * em
            && re!(r"\b[A-Za-z]{2,}\b").count(&l.text) >= 6
            && l.height >= 1.08 * data_em
    };
    let prose: Vec<&Line> = members.iter().copied().filter(is_prose).collect();
    let Some(first) = geom::first_min(prose.iter().copied(), |l| l.bbox[1]) else { return };
    if prose.len() < 2 || is_note(&first.text) {
        return;
    }
    let mut tail: Vec<&Line> = members.iter().copied().filter(|l| l.bbox[1] >= first.bbox[1]).collect();
    tail.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    if tail.len() < 3 || !tail.windows(2).any(|w| w[1].bbox[1] - w[0].bbox[3] >= 0.6 * em) {
        return;
    }
    let bottom = tail.iter().map(|l| l.bbox[3]).fold(f64::MIN, f64::max);
    let holds = |r: &Rule| {
        let b = &r.bbox;
        if r.is_horizontal {
            (first.bbox[1]..=bottom).contains(&b[1]) && geom::overlap_x(b, &core) >= 0.8
        } else {
            (core[0] - em..=core[2] + em).contains(&geom::center_x(b)) && b[1] <= first.bbox[3] && b[3] >= bottom - em
        }
    };
    if source.rules.iter().any(holds) {
        return;
    }
    let trimmed = [core[0], core[1], core[2], last + 0.25 * em];
    (table.core, table.local) = (Some(trimmed), trimmed);
    table.bbox = table.annotations.iter().fold(trimmed, |b, a| geom::union(&b, &a.bbox));
    tail.iter().for_each(|l| {
        table.lines.remove(&l.source);
    });
}

/// A form with empty cells that reaches the right edge of the page.
pub fn clipped_forms(source: &Source, excluded: &[BBox]) -> Option<Table> {
    let lines: Vec<&Line> = upright(source).into_iter().filter(|l| l.height > 0.0).collect();
    let em = usual_em(&lines)?;
    let width = source.size[0];
    let mut horizontal = long_rules(source, 8.0 * em);
    horizontal.retain(|b| (b[2] - width).abs() <= 0.1 * em);
    let (first, last) = (*horizontal.first()?, *horizontal.last()?);
    if horizontal.len() < 4
        || !(6.0 * em..=20.0 * em).contains(&(last[3] - first[1]))
        || horizontal.iter().any(|b| (b[0] - first[0]).abs() > 0.25 * em)
    {
        return None;
    }
    let left = horizontal.iter().map(|b| b[0]).fold(f64::MAX, f64::min);
    let bounds = [left, first[1], width, last[3]];
    if excluded.iter().any(|e| geom::share_of_smaller(&bounds, e) >= 0.5) {
        return None;
    }
    let is_column = |r: &&Rule| {
        let b = &r.bbox;
        let x = geom::center_x(b);
        !r.is_horizontal
            && bounds[0] - 0.25 * em <= x
            && x < width - em
            && b[3].min(bounds[3]) - b[1].max(bounds[1]) >= 0.65 * geom::height(&bounds)
    };
    let mut vertical: Vec<BBox> = source.rules.iter().filter(is_column).map(|r| r.bbox).collect();
    vertical.sort_by(|a, b| geom::order(a[0], b[0]));
    if vertical.len() != 3 || (geom::center_x(&vertical[0]) - bounds[0]).abs() > 0.25 * em {
        return None;
    }
    let mut columns: Vec<f64> = vertical.iter().map(geom::center_x).chain([width]).collect();
    if columns.windows(2).any(|w| w[1] - w[0] < 3.0 * em) {
        return None;
    }
    let is_row = |r: &&Rule| {
        r.is_horizontal
            && (bounds[1]..=bounds[3]).contains(&geom::center_y(&r.bbox))
            && (r.bbox[0] - bounds[0]).abs() <= 0.25 * em
            && r.bbox[2] >= columns[2] - 0.25 * em
    };
    let mut rows: Vec<BBox> = source.rules.iter().filter(is_row).map(|r| r.bbox).collect();
    rows.sort_by(|a, b| geom::order(a[1], b[1]));
    let levels: Vec<f64> = rows.iter().map(geom::center_y).collect();
    if !(6..=12).contains(&rows.len()) || levels.windows(2).any(|w| !(0.75 * em..=4.0 * em).contains(&(w[1] - w[0]))) {
        return None;
    }
    let members: Vec<&Line> = lines.iter().copied().filter(|l| geom::share_in(&l.bbox, &bounds) >= 0.9).collect();
    let head: Vec<&Line> = members.iter().copied().filter(|l| l.bbox[3] <= levels[1]).collect();
    let data: Vec<&Line> = members.iter().copied().filter(|l| l.bbox[1] >= levels[1]).collect();
    let is_right = |l: &&Line| geom::center_x(&l.bbox) >= columns[2];
    let (mut right_head, mut left_head): (Vec<&Line>, Vec<&Line>) = head.iter().copied().partition(is_right);
    left_head.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    right_head.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    let right_start = right_head.iter().map(|l| l.bbox[0]).fold(f64::MAX, f64::min);
    let is_odd = left_head.len() != 2
        || right_head.len() != 2
        || data.is_empty()
        || data.iter().any(|l| l.bbox[2] > columns[1] - 0.5 * em)
        || left_head.iter().zip(&right_head).any(|(a, b)| (a.bbox[1] - b.bbox[1]).abs() > 0.2 * em)
        || right_end(&left_head) + 0.25 * em > right_start
        || head.iter().any(|l| l.ends_paragraph)
        || !levels[1..].windows(2).all(|w| data.iter().any(|l| (w[0]..=w[1]).contains(&geom::center_y(&l.bbox))));
    if is_odd {
        return None;
    }
    columns[2] = columns[2].min(right_start - 0.1 * em);
    let (top, bottom) = (levels[0], levels[levels.len() - 1]);
    let mut table = Table::plain(bounds, 120.0, sources(&members));
    table.grid = grid(&[columns[0], top, width, bottom], &columns, &levels);
    table.is_grid_authoritative = true;
    table.keeps_font_styles = true;
    Some(table)
}

/// Two columns of text under a dark head, with the caption below.
pub fn captioned_pairs(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = upright(source).into_iter().filter(|l| l.height > 0.0).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let rules = long_rules(source, 8.0 * em);
    rules.windows(2).filter_map(|w| captioned_pair(source, excluded, &lines, em, &w[0], &w[1])).collect()
}

/// The space between two rules of one width, if nothing else is there.
fn frame(top: &BBox, bottom: &BBox, em: f64, heights: (f64, f64), excluded: &[BBox]) -> Option<BBox> {
    let bounds = [top[0], top[1], top[2], bottom[3]];
    let is_frame = (top[0] - bottom[0]).abs() <= 0.25 * em
        && (top[2] - bottom[2]).abs() <= 0.25 * em
        && (heights.0 * em..=heights.1 * em).contains(&(bottom[1] - top[3]))
        && !excluded.iter().any(|e| geom::share_of_smaller(&bounds, e) >= 0.5);
    is_frame.then_some(bounds)
}

fn captioned_pair(
    source: &Source,
    excluded: &[BBox],
    lines: &[&Line],
    em: f64,
    top: &BBox,
    bottom: &BBox,
) -> Option<Table> {
    let bounds = frame(top, bottom, em, (4.0, 15.0), excluded)?;
    let is_head = |p: &&PathInfo| {
        p.filled
            && p.segments == 5
            && p.fill.is_some_and(|[r, g, b, _]| r.max(g).max(b) <= 120)
            && (p.bbox[0] - top[0]).abs() <= 0.25 * em
            && (p.bbox[2] - top[2]).abs() <= 0.25 * em
            && (p.bbox[1] - top[1]).abs() <= 0.25 * em
            && (0.75 * em..=2.0 * em).contains(&geom::height(&p.bbox))
    };
    let mut fills = source.paths.iter().filter(is_head).map(|p| p.bbox);
    let fill = fills.next().filter(|_| fills.next().is_none())?;
    let caption = caption_near(&source.lines(), &bounds, em, 2.0).filter(|c| c.bbox[1] >= bottom[3])?;
    let members: Vec<&Line> = lines.iter().copied().filter(|l| geom::share_in(&l.bbox, &bounds) >= 0.9).collect();
    let (head, data): (Vec<&Line>, Vec<&Line>) =
        members.iter().copied().partition(|l| geom::share_in(&l.bbox, &fill) >= 0.9);
    let rows = group(&fragments(data.iter().copied(), source.size), em);
    let paired: Vec<_> = rows.iter().filter(|r| r.fragments.len() == 2).collect();
    if head.len() != 1 || !(4..=10).contains(&rows.len()) || paired.len() < 2 {
        return None;
    }
    let start = |i: usize| geom::median(paired.iter().map(|r| r.fragments[i].local[0]));
    let (left, right) = (start(0), start(1));
    let is_off = |i: usize, x: f64| paired.iter().any(|r| (r.fragments[i].local[0] - x).abs() > 0.25 * em);
    if right - left < 3.0 * em || is_off(0, left) || is_off(1, right) {
        return None;
    }
    let glyphs: Vec<BBox> = data.iter().flat_map(|l| &l.chars).filter(|c| c.has_text()).map(|c| c.bbox).collect();
    let has_value = |row: &super::rows::VisualRow| {
        glyphs.iter().any(|b| {
            (b[0] - right).abs() <= 0.1 * em
                && (row.bbox[1] - 0.3 * em..=row.bbox[3] + 0.3 * em).contains(&geom::center_y(b))
        })
    };
    let left_end = geom::largest(glyphs.iter().filter(|b| b[0] < right - 0.2 * em).map(|b| b[2]))?;
    if !rows.iter().all(has_value) || !(0.0..=3.0 * em).contains(&(right - left_end)) {
        return None;
    }
    let mut ys = vec![bounds[1], fill[3]];
    ys.extend(rows.windows(2).map(|w| (w[0].bbox[3] + w[1].bbox[1]) / 2.0));
    ys.push(bounds[3]);
    let mut table = Table::plain(bounds, 12.0, sources(&members)).annotated(vec![caption]);
    table.grid = grid(&bounds, &[bounds[0], bounds[2]], &ys);
    table.grid.insert(2, Rule::down((left_end + right) / 2.0, fill[3], bounds[3]));
    table.keeps_font_styles = true;
    Some(table)
}

/// Where the head of a form with two columns has its one wide gap.
fn head_split(head: &Line) -> Option<f64> {
    let mut boxes: Vec<BBox> = head.chars.iter().filter(|c| c.has_text()).map(|c| c.bbox).collect();
    boxes.sort_by(|a, b| geom::order(a[0], b[0]));
    let gap = |w: &[BBox]| (w[1][0] - w[0][2], (w[1][0] + w[0][2]) / 2.0);
    let gaps: Vec<(f64, f64)> = boxes.windows(2).map(gap).filter(|(gap, _)| *gap > 0.1 * head.height).collect();
    if gaps.len() < 2 {
        return None;
    }
    let least = (0.6 * head.height).max(2.5 * geom::median(gaps.iter().map(|g| g.0)));
    let mut wide = gaps.iter().filter(|(gap, _)| *gap >= least);
    wide.next().filter(|_| wide.next().is_none()).map(|(_, x)| *x)
}

/// Lists of words with an empty column for answers, with the caption above.
pub fn blank_answers(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = upright(source).into_iter().filter(|l| l.height > 0.0).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let rules = long_rules(source, 6.0 * em);
    rules.windows(2).filter_map(|w| blank_answer(source, excluded, &lines, em, &w[0], &w[1])).collect()
}

fn blank_answer(
    source: &Source,
    excluded: &[BBox],
    lines: &[&Line],
    em: f64,
    top: &BBox,
    bottom: &BBox,
) -> Option<Table> {
    let bounds = frame(top, bottom, em, (5.0, 20.0), excluded)?;
    let is_wall = |r: &Rule| {
        !r.is_horizontal
            && geom::overlap_y(&bounds, &r.bbox) >= 0.5
            && (bounds[0]..=bounds[2]).contains(&geom::center_x(&r.bbox))
    };
    if source.rules.iter().any(is_wall) {
        return None;
    }
    let caption = caption_near(&source.lines(), &bounds, em, 2.0).filter(|c| c.bbox[3] <= top[1])?;
    let mut members: Vec<&Line> = lines.iter().copied().filter(|l| geom::share_in(&l.bbox, &bounds) >= 0.9).collect();
    members.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    if !(6..=13).contains(&members.len()) {
        return None;
    }
    let (head, keys) = members.split_first()?;
    if !is_bold_line(head) || head.bbox[1] - top[3] > em || bottom[1] - keys[keys.len() - 1].bbox[3] > em {
        return None;
    }
    let split = head_split(head)?;
    let is_odd = |l: &&Line| {
        pyext::split_ws(&l.text).count() > 3
            || l.ends_paragraph
            || (l.bbox[0] - head.bbox[0]).abs() > 0.35 * em
            || l.bbox[2] > split - 0.35 * em
            || !(0.8 * head.height..=1.2 * head.height).contains(&l.height)
    };
    if split - bounds[0] < 3.0 * em
        || bounds[2] - split < 4.0 * em
        || keys.iter().any(is_odd)
        || members.windows(2).any(|w| !(0.2 * em..=1.5 * em).contains(&(w[1].bbox[1] - w[0].bbox[3])))
    {
        return None;
    }
    let mut ys = vec![bounds[1]];
    ys.extend(members.windows(2).map(|w| (w[0].bbox[3] + w[1].bbox[1]) / 2.0));
    ys.push(bounds[3]);
    let mut table = Table::plain(bounds, 12.0, sources(&members)).annotated(vec![caption]);
    table.grid = grid(&bounds, &[bounds[0], split, bounds[2]], &ys);
    Some(table)
}

/// Tables between three rules with the caption below.
pub fn short_captioned(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = upright(source).into_iter().filter(|l| l.height > 0.0).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let captions: Vec<BBox> =
        super::annotations::captions(&lines, source.size, 0, em).iter().map(|(l, _)| l.bbox).collect();
    let rules: Vec<BBox> =
        source.rules.iter().filter(|r| r.is_horizontal && geom::width(&r.bbox) >= 6.0 * em).map(|r| r.bbox).collect();
    let mut output = Vec::new();
    for caption in &captions {
        let is_end = |b: &&BBox| (0.0..=2.0 * em).contains(&(caption[1] - b[3])) && geom::overlap_x(b, caption) >= 0.8;
        let Some(end) = geom::first_max(rules.iter().filter(is_end), |b| b[3]) else { continue };
        let before = captions.iter().filter(|c| c[3] < end[1] && geom::overlap_x(c, end) >= 0.8);
        let floor = geom::largest(before.map(|c| c[3])).unwrap_or(0.0);
        let is_aligned = |b: &&BBox| {
            floor < b[1] && b[1] <= end[1] && (b[0] - end[0]).abs() <= 0.3 * em && (b[2] - end[2]).abs() <= 0.3 * em
        };
        let mut aligned: Vec<BBox> = rules.iter().filter(is_aligned).copied().collect();
        aligned.sort_by(|a, b| geom::order(a[1], b[1]));
        let [first, _, _] = &aligned[..] else { continue };
        let bounds = [end[0], first[1], end[2], end[3]];
        if excluded.iter().any(|e| geom::share_of_smaller(&bounds, e) >= 0.5) {
            continue;
        }
        let members: Vec<&Line> = lines.iter().copied().filter(|l| geom::share_in(&l.bbox, &bounds) >= 0.9).collect();
        let rows = levels(&members, 0.5 * em);
        let words = |l: &Line| pyext::split_ws(&l.text).count();
        let is_list = rows.len() >= 5 && rows.iter().all(|r| r.len() == 1 && words(r[0]) <= 5);
        let is_pair = rows.len() == 2
            && rows[1].len() >= 3
            && (rows[0].len() == rows[1].len() || rows[0].len() == 1 && words(rows[0][0]) == rows[1].len())
            && rows[1].iter().filter(|l| l.text.chars().any(pyext::is_decimal)).count() >= 2;
        if !is_list && !is_pair {
            continue;
        }
        let annotations = caption_near(&source.lines(), &bounds, em, 2.0).into_iter().collect();
        let mut table = Table::plain(bounds, 9.0, sources(&members)).annotated(annotations);
        if is_list {
            let mut ys = vec![bounds[1]];
            ys.extend(rows.windows(2).map(|w| (w[0][0].bbox[3] + w[1][0].bbox[1]) / 2.0));
            ys.push(bounds[3]);
            for y in &mut ys {
                let nearest = geom::first_min(aligned.iter().map(geom::center_y), |c| (c - *y).abs());
                *y = nearest.filter(|c| (c - *y).abs() <= 0.5 * em).unwrap_or(*y);
            }
            table.grid = grid(&bounds, &[bounds[0], bounds[2]], &ys);
        }
        output.push(table);
    }
    output
}

/// The lines that annotations of these tables hold.
pub fn annotated_lines<'a>(tables: impl IntoIterator<Item = &'a Table>) -> BTreeSet<i64> {
    tables.into_iter().flat_map(|t| &t.annotations).flat_map(|a| &a.lines).map(|(id, _)| *id).collect()
}

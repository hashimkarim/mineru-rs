//! Tables without a frame: with rules between the columns only, or with a
//! shaded head. Parts of `table_detection.py`.

use pdfdoc::paths::PathInfo;
use pyext::re;

use docvortex_core::rule_graphics::overlap_member_groups;

use super::small::caption_near;
use super::{Table, grid, levels, sources, usual_em};
use crate::geom::{self, BBox};
use crate::model::{Kind, Line, Rule};
use crate::source::Source;

fn words(line: &Line) -> usize {
    pyext::split_ws(&line.text).count()
}

/// Rectangles in a light colour.
fn is_light(path: &PathInfo) -> bool {
    path.filled && path.segments == 5 && path.fill.is_some_and(|[r, g, b, _]| r.min(g).min(b) >= 180)
}

fn bottom_of(lines: &[&Line]) -> f64 {
    lines.iter().map(|l| l.bbox[3]).fold(f64::MIN, f64::max)
}

fn top_of(lines: &[&Line]) -> f64 {
    lines.iter().map(|l| l.bbox[1]).fold(f64::MAX, f64::min)
}

/// The heads of the columns above the rules between them.
fn heads<'a>(lines: &[&'a Line], bounds: &BBox, tracks: &[BBox], em: f64) -> Vec<&'a Line> {
    let mut edges: Vec<f64> = tracks.iter().map(geom::center_x).collect();
    edges.sort_by(f64::total_cmp);
    edges.insert(0, bounds[0]);
    edges.push(bounds[2]);
    let column = |l: &Line| edges.windows(2).position(|w| w[0] <= l.bbox[0] && l.bbox[2] <= w[1]);
    let is_head = |l: &&&Line| {
        !l.starts_caption
            && (0.0..=1.5 * em).contains(&(bounds[1] - l.bbox[3]))
            && (0.7 * em..=1.35 * em).contains(&l.height)
            && bounds[0] <= l.bbox[0]
            && l.bbox[2] <= bounds[2]
            && (1..=5).contains(&words(l))
            && !l.ends_paragraph
            && !re!(r"(?i)^\s*(?:table|figure|表|图)\s*[\dIVX]").is_match(&l.text)
            && column(l).is_some()
    };
    let found: Vec<&Line> = lines.iter().filter(is_head).copied().collect();
    let ys = || found.iter().map(|l| geom::center_y(&l.bbox));
    let mut columns: Vec<_> = found.iter().map(|l| column(l)).collect();
    columns.sort();
    columns.dedup();
    let is_row = found.len() >= 2
        && ys().fold(f64::MIN, f64::max) - ys().fold(f64::MAX, f64::min) <= 0.3 * em
        && columns.len() == found.len();
    if is_row { found } else { Vec::new() }
}

/// Tables with rules between the columns and one under the head.
pub fn with_columns(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let all = source.lines();
    let lines: Vec<&Line> = all.iter().copied().filter(|l| l.is_upright() && l.height > 0.0).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let is_long = |r: &&Rule| {
        if r.is_horizontal { geom::width(&r.bbox) >= 6.0 * em } else { geom::height(&r.bbox) >= 5.0 * em }
    };
    let (across, down): (Vec<&Rule>, Vec<&Rule>) = source.rules.iter().filter(is_long).partition(|r| r.is_horizontal);
    let vertical: Vec<BBox> = down.iter().map(|r| r.bbox).collect();
    let mut horizontal: Vec<BBox> = across.iter().map(|r| r.bbox).collect();
    horizontal.sort_by(|a, b| geom::order(geom::width(b), geom::width(a)));
    let mut output: Vec<Table> = Vec::new();
    for rule in &horizontal {
        let level = geom::center_y(rule);
        let is_track = |b: &&BBox| {
            let x = geom::center_x(b);
            rule[0] + em < x && x < rule[2] - em && b[1] - 0.3 * em <= level && level <= b[3] + 0.3 * em
        };
        let tracks: Vec<BBox> = vertical.iter().filter(is_track).copied().collect();
        if tracks.len() < 2 {
            continue;
        }
        let extreme = |i: usize| {
            let values = || tracks.iter().map(|b| b[i]);
            (values().fold(f64::MAX, f64::min), values().fold(f64::MIN, f64::max))
        };
        let ((top, lowest_top), (highest_end, bottom)) = (extreme(1), extreme(3));
        let spread = bottom - highest_end;
        let is_full = |b: &&BBox| {
            (top..=bottom).contains(&geom::center_y(b))
                && (b[0] - rule[0]).abs() <= 0.3 * em
                && (b[2] - rule[2]).abs() <= 0.3 * em
        };
        let full = horizontal.iter().filter(is_full).count();
        if lowest_top - top > 3.0 * em || spread > 1.5 * em || spread > em && full < 3 {
            continue;
        }
        let bounds = [rule[0], top, rule[2], bottom];
        let is_wall = |edge: f64| {
            vertical.iter().any(|b| {
                (geom::center_x(b) - edge).abs() <= 0.3 * em && b[1] <= top + 0.3 * em && b[3] >= bottom - 0.3 * em
            })
        };
        if is_wall(bounds[0]) && is_wall(bounds[2])
            || excluded.iter().any(|e| geom::share_of_smaller(&bounds, e) >= 0.5)
            || output.iter().any(|t| geom::share_in(&bounds, &t.core_or_box()) >= 0.9)
        {
            continue;
        }
        let is_member = |l: &&Line| {
            (top - 0.25 * em..=bottom + 0.25 * em).contains(&geom::center_y(&l.bbox))
                && rule[0] - 0.25 * em <= l.bbox[0]
                && l.bbox[2] <= rule[2] + 0.25 * em
        };
        let mut members: Vec<&Line> = lines.iter().copied().filter(is_member).collect();
        let heads = heads(&lines, &bounds, &tracks, em);
        members.extend(&heads);
        let rows = levels(&members, 0.5 * em);
        let data: Vec<&Vec<&Line>> = rows.iter().filter(|r| top_of(r) >= rule[3] - 0.25 * em).collect();
        let is_short = tracks.len() >= 3 && full >= 2 && rows.iter().any(|r| r.len() >= 3 && bottom_of(r) < rule[1]);
        let least = if is_short { 2 } else { 4 };
        let is_wide = |l: &&&Line| geom::width(&l.bbox) > 0.75 * geom::width(rule) && words(l) > 6;
        if data.iter().filter(|r| r.len() >= 2).count() < least || data.iter().any(|r| r.iter().any(|l| is_wide(&l))) {
            continue;
        }
        let long: Vec<BBox> = tracks.iter().filter(|b| b[1] <= top + 0.5 * em).copied().collect();
        let is_crossed =
            |l: &&Line| long.iter().map(geom::center_x).any(|x| l.bbox[0] + 0.3 * em < x && x < l.bbox[2] - 0.3 * em);
        if data.iter().any(|r| r.iter().any(is_crossed)) {
            let local: Vec<&Line> = all.iter().copied().filter(|l| geom::overlap_x(&l.bbox, &bounds) >= 0.5).collect();
            let Some(caption) = caption_near(&local, &bounds, em, 2.0) else { continue };
            let numbered = re!(r"(?i)^\s*(?:table|tab\.?|表格?)\s*(?:\d+(?:\.\d+)*|[IVX]+)[.:：\s]");
            let is_caption = |l: &&Line| caption.lines.iter().any(|(id, _)| *id == l.source);
            if !local.iter().any(|l| is_caption(l) && numbered.is_match(&l.text)) {
                continue;
            }
            let rules = super::open_grid::infer(source, &bounds, level, &long);
            if !rules.is_empty() {
                let mut table = Table::plain(bounds, 12.0, sources(&members)).annotated(vec![caption]);
                table.grid = rules;
                table.is_grid_authoritative = true;
                table.keeps_font_styles = true;
                output.push(table);
            }
            continue;
        }
        let bounds = [bounds[0], top.min(top_of(&members)), bounds[2], bottom.max(bottom_of(&members))];
        let mut rules = grid(&bounds, &[bounds[0], bounds[2]], &[]);
        if !heads.is_empty() {
            rules.extend(tracks.iter().map(|b| Rule::down(geom::center_x(b), bounds[1], top.max(b[1]))));
        }
        let mut edges = vec![bounds[1], bounds[3]];
        for b in source.paths.iter().filter(|p| is_light(p)).map(|p| &p.bbox) {
            if (b[0] - bounds[0]).abs() <= em
                && (b[2] - bounds[2]).abs() <= em
                && bounds[1] <= b[1]
                && b[1] < b[3]
                && b[3] <= bounds[3] + 0.2 * em
            {
                edges.extend([b[1], bounds[3].min(b[3])]);
            }
        }
        let first_track = tracks.iter().map(geom::center_x).fold(f64::MAX, f64::min);
        let is_key = |l: &&Line| {
            geom::center_x(&l.bbox) < first_track
                && l.bbox[1] >= rule[3] - 0.25 * em
                && re!(r"^\d{1,3}\Z").is_match(pyext::strip(&l.text))
        };
        let mut keys: Vec<&Line> = members.iter().copied().filter(is_key).collect();
        keys.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
        let number = |l: &Line| pyext::parse_int(&l.text).unwrap_or(-1);
        if keys.len() >= 4 && keys.windows(2).all(|w| number(w[1]) == number(w[0]) + 1) {
            let middle = |w: &[&Line]| (geom::center_y(&w[0].bbox) + geom::center_y(&w[1].bbox)) / 2.0;
            edges.extend(keys.windows(2).map(middle));
        }
        edges.sort_by(f64::total_cmp);
        edges.dedup();
        let is_drawn = |y: &f64| {
            horizontal.iter().any(|b| {
                (geom::center_y(b) - y).abs() <= 0.25 * em
                    && (b[0] - bounds[0]).abs() <= em
                    && (b[2] - bounds[2]).abs() <= em
            })
        };
        rules.extend(edges.iter().filter(|y| !is_drawn(y)).map(|y| Rule::across(*y, bounds[0], bounds[2])));
        let annotations = caption_near(&all, &bounds, em, 2.0).into_iter().collect();
        let mut table = Table::plain(bounds, 12.0, sources(&members)).annotated(annotations);
        table.grid = rules;
        output.push(table);
    }
    output
}

fn is_plain_kind(line: &Line) -> bool {
    matches!(line.kind, None | Some(Kind::Header | Kind::Footer))
}

/// Tables with a light head, or on an image.
pub fn with_shaded_head(source: &Source, excluded: &[BBox]) -> Vec<Table> {
    let lines: Vec<&Line> = source.lines().into_iter().filter(|l| l.is_upright() && is_plain_kind(l)).collect();
    let Some(em) = usual_em(&lines) else { return Vec::new() };
    let is_cell = |b: &&BBox| {
        (0.5 * em..=2.5 * em).contains(&geom::height(b))
            && !excluded.iter().any(|e| geom::share_of_smaller(b, e) >= 0.5)
    };
    let cells: Vec<BBox> =
        source.paths.iter().filter(|p| is_light(p)).map(|p| &p.bbox).filter(is_cell).copied().collect();
    let mut sorted = cells.clone();
    sorted.sort_by(geom::by_top);
    let mut heads: Vec<BBox> = Vec::new();
    for cell in sorted {
        let goes_on = |last: &&mut BBox| {
            (cell[1] - last[1]).abs() <= 0.2 * em
                && (cell[3] - last[3]).abs() <= 0.2 * em
                && (0.0..=0.2 * em).contains(&(cell[0] - last[2]))
        };
        match heads.last_mut().filter(goes_on) {
            Some(last) => *last = geom::union(last, &cell),
            None => heads.push(cell),
        }
    }
    let boxes: Vec<BBox> = lines.iter().map(|l| l.bbox).collect();
    for (image, ids) in source.images.iter().zip(overlap_member_groups(&boxes, &source.images, 0.9)) {
        if ids.len() >= 20 {
            let top = ids.iter().map(|i| boxes[*i][1]).fold(f64::MAX, f64::min);
            heads.push([image[0], top - 0.2 * em, image[2], top + 1.5 * em]);
        }
    }
    heads.sort_by(|a, b| geom::order(a[1], b[1]));
    let labels = overlap_member_groups(&boxes, &heads, 0.8);
    let head_cells = overlap_member_groups(&cells, &heads, 0.9);
    let mut output = Vec::new();
    for ((head, labels), own) in heads.iter().zip(labels).zip(head_cells) {
        let mut labels: Vec<&Line> = labels.into_iter().map(|i| lines[i]).collect();
        labels.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
        if !(3..=8).contains(&labels.len()) || labels.windows(2).any(|w| w[0].bbox[2] + em > w[1].bbox[0]) {
            continue;
        }
        let mut cells: Vec<BBox> = own.into_iter().map(|i| cells[i]).collect();
        cells.sort_by(|a, b| geom::order(a[0], b[0]));
        output.extend(shaded(source, &lines, em, &heads, head, &labels, &cells));
    }
    output
}

fn shaded(
    source: &Source,
    lines: &[&Line],
    em: f64,
    heads: &[BBox],
    head: &BBox,
    labels: &[&Line],
    cells: &[BBox],
) -> Option<Table> {
    let on_image = source.images.iter().any(|b| geom::share_in(head, b) >= 0.9 && b[3] - head[3] >= 8.0 * em);
    let below = heads.iter().filter(|b| b[1] > head[3] + em && geom::overlap_x(head, b) >= 0.8);
    let floor = geom::smallest(below.map(|b| b[1])).unwrap_or(source.size[1]);
    let is_peer = |l: &&Line| {
        let y = geom::center_y(&l.bbox);
        head[3] <= y && y < floor && head[0] <= l.bbox[0] && l.bbox[2] <= head[2] + 0.25 * em
    };
    let peers: Vec<&Line> = lines.iter().copied().filter(is_peer).collect();
    let (mut numeric_rows, mut wide_rows) = (0, 0);
    let mut bottom = head[3];
    let mut rows: Vec<Vec<&Line>> = vec![labels.to_vec()];
    for row in levels(&peers, 0.5 * em) {
        if top_of(&row) - bottom > 2.5 * em {
            break;
        }
        let is_numeric = row.iter().all(|l| re!(r"^[\d\s.,%$€£()−+/-]+\Z").is_match(&l.text));
        let is_foreign = |l: &&Line| {
            let x = geom::center_x(&l.bbox);
            labels.iter().all(|label| (l.bbox[0] - label.bbox[0]).abs() > 0.6 * em)
                && !(is_numeric && cells.iter().any(|c| (c[0]..=c[2]).contains(&x)))
                && !(on_image && row.len() >= 2 && l.height <= em && re!(r"^\d{1,3}\Z").is_match(&l.text))
        };
        if row.iter().any(is_foreign) {
            break;
        }
        if is_numeric {
            numeric_rows += 1;
        } else if row.len() >= 2 {
            wide_rows += 1;
        } else if words(row[0]) > 5 && !on_image {
            break;
        }
        bottom = bottom.max(bottom_of(&row));
        rows.push(row);
    }
    let is_rule = |r: &&Rule| {
        r.is_horizontal && (head[1]..=bottom + em).contains(&r.bbox[1]) && geom::overlap_x(head, &r.bbox) >= 0.8
    };
    let has_rules = || source.rules.iter().filter(is_rule).count() >= 3;
    let has_large_labels = || labels.iter().all(|l| l.height >= 1.15 * em);
    if numeric_rows < 3 && !(wide_rows >= 4 && has_rules() || wide_rows >= 8 && on_image && has_large_labels()) {
        return None;
    }
    let bbox = [head[0], head[1], head[2], bottom + 0.2 * em];
    let mut table = Table::plain(bbox, 8.0, sources(&rows.concat()));
    if numeric_rows >= 3 && cells.len() == labels.len() && numeric_rows == rows.len() - 1 {
        let xs: Vec<f64> = cells.iter().map(|c| c[0]).chain([head[2]]).collect();
        let mut ys = vec![head[1]];
        ys.extend(rows.windows(2).map(|w| (bottom_of(&w[0]) + top_of(&w[1])) / 2.0));
        ys.push(bbox[3]);
        table.grid = grid(&bbox, &xs, &ys);
    }
    if on_image
        && wide_rows >= 8
        && let Some(stages) = stage_grid(source, labels, &bbox)
    {
        table.grid = stages;
        table.is_grid_authoritative = true;
        table.keeps_font_styles = true;
    }
    Some(table)
}

/// The grid of a table of numbered stages, from the boxes that clip its
/// cells.
fn stage_grid(source: &Source, labels: &[&Line], bounds: &BBox) -> Option<Vec<Rule>> {
    let lines = source.lines();
    let em = usual_em(&lines).filter(|_| labels.len() >= 3)?;
    let mut columns: Vec<Vec<BBox>> = Vec::new();
    for label in labels {
        let is_clip = |p: &&PathInfo| {
            let b = &p.bbox;
            p.segments == 5
                && !p.filled
                && !p.stroked
                && (b[0] - label.bbox[0]).abs() <= 0.25 * em
                && bounds[1] <= b[1]
                && b[1] < bounds[3]
                && b[2] <= bounds[2]
                && geom::width(b) >= 3.0 * em
        };
        let mut boxes: Vec<BBox> = source.paths.iter().filter(is_clip).map(|p| p.bbox).collect();
        if boxes.len() < 6 {
            return None;
        }
        let width = geom::median(boxes.iter().map(geom::width));
        boxes.retain(|b| (geom::width(b) - width).abs() <= 0.3 * em);
        if boxes.len() < 6 {
            return None;
        }
        columns.push(boxes);
    }
    let labels_end = bottom_of(labels);
    let holds_line = |b: &&BBox| {
        b[1] > labels_end
            && lines.iter().any(|l| {
                (l.bbox[0] - labels[1].bbox[0]).abs() <= 0.25 * em && (b[1]..=b[3]).contains(&geom::center_y(&l.bbox))
            })
    };
    let mut steps: Vec<BBox> = columns[1].iter().filter(holds_line).copied().collect();
    steps.sort_by(|a, b| geom::order(a[1], b[1]));
    if steps.len() < 5 || steps.windows(2).any(|w| w[0][3] >= w[1][1]) {
        return None;
    }
    let mut rows: Vec<Vec<(usize, &Line)>> = vec![Vec::new(); steps.len()];
    for line in lines.iter().copied() {
        if labels.iter().any(|l| std::ptr::eq(*l, line)) || !line.is_upright() || line.bbox[1] < steps[0][1] - 0.9 * em
        {
            continue;
        }
        let fits = |(i, label): (usize, &&Line)| {
            let end = columns[i].iter().map(|b| b[2]).fold(f64::MIN, f64::max);
            (line.bbox[0] - label.bbox[0]).abs() <= 0.3 * em && line.bbox[2] <= end + 0.3 * em
        };
        let Some(column) = labels.iter().enumerate().position(fits) else { continue };
        let row = steps.iter().rposition(|b| b[1] - 0.9 * em <= line.bbox[1]);
        if let Some(row) = row.filter(|_| line.bbox[3] <= bounds[3]) {
            rows[row].push((column, line));
        }
    }
    let mut stages: Vec<(usize, i64)> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let mut found: Vec<usize> = row.iter().map(|(c, _)| *c).filter(|c| *c > 0).collect();
        found.sort();
        found.dedup();
        if found.len() != labels.len() - 1 {
            return None;
        }
        let first = geom::first_min(row.iter().filter(|(c, _)| *c == 0), |(_, l)| l.bbox[1]);
        if let Some((_, line)) = first {
            let number = re!(r"^\s*(\d{1,2})[.)、]\s*[A-Za-z\u3400-\u9fff]").captures(&line.text)?;
            stages.push((i, pyext::parse_int(number.get(1)?.as_str())?));
        }
    }
    if stages.len() < 3
        || stages[0].0 != 0
        || stages.len() == rows.len()
        || stages.windows(2).any(|w| w[1].1 - w[0].1 != 1)
    {
        return None;
    }
    let mut xs = vec![bounds[0]];
    for (i, column) in columns[..columns.len() - 1].iter().enumerate() {
        let end = column.iter().map(|b| b[2]).fold(f64::MIN, f64::max);
        xs.push((end + labels[i + 1].bbox[0]) / 2.0);
    }
    xs.push(bounds[2]);
    let boxes: Vec<BBox> = rows.iter().map(|r| geom::hull(r.iter().map(|(_, l)| &l.bbox))).collect::<Option<_>>()?;
    if boxes.windows(2).any(|w| w[0][3] >= w[1][1]) {
        return None;
    }
    let mut ys = vec![bounds[1], (labels_end + boxes[0][1]) / 2.0];
    ys.extend(boxes.windows(2).map(|w| (w[0][3] + w[1][1]) / 2.0));
    ys.push(bounds[3]);
    let mut rules = grid(bounds, &xs, &[]);
    for (i, y) in ys.iter().enumerate() {
        let is_full = i <= 1 || i == ys.len() - 1 || stages.iter().any(|(at, _)| at + 1 == i);
        rules.push(Rule::across(*y, if is_full { bounds[0] } else { xs[1] }, bounds[2]));
    }
    Some(rules)
}

//! Forms as large as the page: whether they hold the text of the page, a
//! background, or one figure. The port of `form_roles.py`.

use std::collections::{BTreeMap, BTreeSet};

use pdfdoc::forms::FormInfo;
use pdfdoc::paths::PathInfo;

use crate::captions::is_caption;
use crate::geom::{self, BBox};
use crate::graphics::strong;
use crate::layout::Layout;
use crate::model::{Id, Line, Lines};
use crate::source::Source;
use crate::{lanes, lines, tables};

/// Whether all characters of a line are among those of a form.
pub fn owns(line: &Line, members: &BTreeSet<usize>) -> bool {
    let mut chars = line.chars.iter().filter(|c| c.has_text()).peekable();
    chars.peek().is_some() && chars.all(|c| c.sources.iter().any(|i| members.contains(i)))
}

/// The panel of a form if one of the same size stands beside it, so that the
/// form is a card in a row of cards.
pub fn repeated_panel(source: &Source, form: &FormInfo) -> Option<BBox> {
    if form.paths.is_empty() {
        return None;
    }
    let area = geom::area(&form.bbox);
    let (own, other): (Vec<&PathInfo>, Vec<&PathInfo>) =
        source.paths.iter().filter(|p| p.filled).partition(|p| form.paths.contains(&p.source_index));
    let is_panel = |b: &&BBox| geom::area(b) >= 0.7 * area && geom::share_in(b, &form.bbox) >= 0.95;
    let has_peer = |panel: &&BBox| {
        let [x0, y0, x1, y1] = **panel;
        let (width, height) = (x1 - x0, y1 - y0);
        let tolerance = 0.03 * width.min(height);
        other.iter().flat_map(|p| &p.rectangles).any(|&[left, top, right, bottom]| {
            if (right - left - width).abs() > tolerance || (bottom - top - height).abs() > tolerance {
                return false;
            }
            let (x_gap, y_gap) = ((left - x1).max(x0 - right), (top - y1).max(y0 - bottom));
            ((top - y0).abs() <= tolerance && -tolerance <= x_gap && x_gap <= 0.35 * width)
                || ((left - x0).abs() <= tolerance && -tolerance <= y_gap && y_gap <= 0.35 * height)
        })
    };
    own.iter().flat_map(|p| &p.rectangles).filter(is_panel).find(has_peer).copied()
}

/// Whether the form was declared as large as the page.
fn fills_page(source: &Source, form: &FormInfo) -> bool {
    let Some(declared) = form.declared_bbox.filter(|_| form.structure_valid) else { return false };
    let [width, height] = source.size;
    let is_near =
        |frame: &BBox| (0..4).all(|i| (declared[i] - frame[i]).abs() <= 0.02 * if i % 2 == 0 { width } else { height });
    is_near(&[0.0, 0.0, width, height]) || is_near(&form.media_bbox)
}

fn usual_height(source: &Source) -> f64 {
    let heights = source.lines().into_iter().map(|line| lanes::scale(line, &line.bbox));
    if source.ids.is_empty() { 10.0 } else { geom::median(heights) }
}

/// The paths of a form as if it stood directly on the page.
fn own_paths(source: &Source, form: &FormInfo) -> Vec<PathInfo> {
    let lift = |path: &PathInfo| PathInfo {
        form_depth: path.form_depth.saturating_sub(form.occurrence.len()),
        ..path.clone()
    };
    source.paths.iter().filter(|p| form.paths.contains(&p.source_index)).map(lift).collect()
}

/// The parts of a form that are images or drawings and not text.
fn drawings(source: &mut Source, at: usize) -> Vec<BBox> {
    let form = &source.forms[at];
    let mut found: Vec<BBox> = form.images.iter().map(|(bbox, _)| *bbox).collect();
    let page = source.size[0] * source.size[1];
    let children = source.forms.iter().filter(|child| {
        child.parent == Some(at) && !fills_page(source, child) && geom::area(&child.bbox) >= 0.01 * page
    });
    found.extend(children.map(|child| child.bbox));

    let paths = own_paths(source, form);
    let em = usual_height(source);
    let is_diagonal = |path: &PathInfo, em: f64| {
        path.segments == 2 && path.stroked && geom::width(&path.bbox).min(geom::height(&path.bbox)) >= em
    };
    let connectors: Vec<&PathInfo> = paths.iter().filter(|p| is_diagonal(p, 0.5 * em)).collect();
    let is_connected_frame = |path: &&PathInfo| {
        let is_inside = |other: &PathInfo| geom::share_in(&other.bbox, &path.bbox) >= 0.9;
        matches!(path.segments, 4 | 5)
            && connectors.iter().any(|c| is_inside(c))
            && paths.iter().filter(|p| p.source_index != path.source_index && is_inside(p)).count() >= 4
    };
    found.extend(paths.iter().filter(is_connected_frame).map(|p| p.bbox));

    // Long slanted lines count as drawings, and the page is taken as larger
    // so that a drawing may fill it.
    let mut graphic = paths;
    graphic.iter_mut().filter(|p| is_diagonal(p, 1.5 * em)).for_each(|p| p.segments = 6);
    let size = source.size;
    let paths = std::mem::replace(&mut source.paths, graphic);
    source.size = size.map(|side| 2.0 * side);
    found.extend(strong::boxes(source));
    source.size = size;
    source.paths = paths;
    found
}

/// Whether the drawings cover most of a box.
fn is_covered(bbox: &BBox, drawings: &[BBox]) -> bool {
    let common = |d: &BBox| [bbox[0].max(d[0]), bbox[1].max(d[1]), bbox[2].min(d[2]), bbox[3].min(d[3])];
    let parts: Vec<BBox> = drawings.iter().map(common).filter(|r| r[2] > r[0] && r[3] > r[1]).collect();
    let mut edges: Vec<f64> = parts.iter().flat_map(|r| [r[0], r[2]]).collect();
    edges.sort_by(|a, b| geom::order(*a, *b));
    edges.dedup();
    let mut area = 0.0;
    for edge in edges.windows(2) {
        let (left, right) = (edge[0], edge[1]);
        let mut spans: Vec<(f64, f64)> =
            parts.iter().filter(|r| r[0] <= left && r[2] >= right).map(|r| (r[1], r[3])).collect();
        spans.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
        let (mut top, mut bottom, mut covered) = (0.0, 0.0, 0.0);
        for (start, end) in spans {
            if start > bottom {
                covered += bottom - top;
                (top, bottom) = (start, end);
            } else {
                bottom = end.max(bottom);
            }
        }
        area += (right - left) * (covered + bottom - top);
    }
    area >= 0.8 * geom::area(bbox).max(0.1)
}

/// The lines of a form that are not part of its drawings.
fn open_lines(lines: &Lines, ids: &[Id], form: &FormInfo, drawings: &[BBox]) -> Vec<Id> {
    let is_open = |id: &Id| {
        let line = &lines[*id];
        owns(line, &form.characters) && !is_covered(&line.ink_or_box(), drawings)
    };
    ids.iter().copied().filter(is_open).collect()
}

fn angles(lines: &Lines, ids: &[Id]) -> BTreeSet<i32> {
    ids.iter().map(|id| lines[*id].angle).collect()
}

/// Whether the form has a column with that many rows of running text.
fn has_body(source: &Source, form: &FormInfo, drawings: &[BBox], least_rows: usize) -> bool {
    let read;
    let (lines, ids) = if source.ids.is_empty() && !source.chars.is_empty() {
        let mut chars = source.chars.clone();
        lines::drop_slanted(&mut chars, 0);
        read = Lines::new(lines::build_at(&chars, source.size, 0, &[0.0, 90.0, 180.0, 270.0]));
        (&read, read.ids().collect())
    } else {
        (&source.lines, source.ids.clone())
    };
    let mut open = open_lines(lines, &ids, form, drawings);
    open.retain(|id| lines[*id].kind.is_none() && !is_caption(&lines[*id].text));
    let has_rows = |lane: &lanes::Lane| {
        let width = lane.right - lane.left;
        let em = geom::median(lane.items.iter().map(|(id, bbox)| lanes::scale(&lines[*id], bbox)));
        let is_long = |b: &BBox| {
            geom::width(b) >= (10.0 * em).max(0.6 * width)
                && ((b[0] - lane.left).abs() <= em || (b[2] - lane.right).abs() <= em)
        };
        let mut rows: Vec<BBox> = lane.items.iter().map(|item| item.1).filter(is_long).collect();
        rows.sort_by(|a, b| geom::order(a[1], b[1]));
        let mut count = 0;
        for (i, row) in rows.iter().enumerate() {
            let follows = i > 0 && {
                let gap = row[1] - rows[i - 1][3];
                -0.2 * em <= gap && gap <= 2.0 * em
            };
            count = if follows { count + 1 } else { 1 };
            if count >= least_rows {
                return true;
            }
        }
        false
    };
    angles(lines, &open).into_iter().any(|angle| {
        let layout = Layout::new(lines, &open, source.size, angle, &[]);
        layout.lanes.iter().any(|lane| !lane.is_span && lane.items.len() >= least_rows && has_rows(lane))
    })
}

/// Whether at least two drawings have captions of their own.
fn has_figures(source: &Source, form: &FormInfo, drawings: &[BBox]) -> bool {
    let mut captions = open_lines(&source.lines, &source.ids, form, drawings);
    captions.retain(|id| is_caption(&source.lines[*id].text));
    let em = usual_height(source);
    let mut paired = BTreeSet::new();
    for d in drawings {
        let distance = |b: &BBox| (d[1] - b[3]).abs().min((b[1] - d[3]).abs());
        let near = captions.iter().map(|id| &source.lines[*id]).filter(|line| {
            let b = &line.bbox;
            d[2].min(b[2]) > d[0].max(b[0]) && distance(b) <= 4.0 * em && geom::share_in(b, d) < 0.5
        });
        paired.extend(geom::first_min(near, |line| distance(&line.bbox)).map(|line| line.source));
    }
    paired.len() >= 2
}

/// Whether the form is nothing but a background, with text outside of it.
fn is_background(source: &Source, form: &FormInfo) -> bool {
    let mut paths = source.paths.iter().filter(|p| form.paths.contains(&p.source_index)).peekable();
    let page = source.size[0] * source.size[1];
    form.paint_order == 0
        && form.characters.is_empty()
        && form.images.is_empty()
        && paths.peek().is_some()
        && paths.all(|p| matches!(p.segments, 4 | 5) && geom::area(&p.bbox) >= 0.7 * page)
        && source.lines().iter().any(|line| line.kind.is_none() && !owns(line, &form.characters))
}

/// Whether most of the form's text is in tables.
fn has_tables(source: &mut Source, at: usize, drawings: &[BBox]) -> bool {
    let page = source.size[0] * source.size[1];
    if drawings.iter().any(|d| geom::area(d) >= 0.05 * page) {
        return false;
    }
    let form = &source.forms[at];
    let is_own = |id: &Id| source.lines[*id].kind.is_none() && owns(&source.lines[*id], &form.characters);
    let ids: Vec<Id> = source.ids.iter().copied().filter(is_own).collect();
    if ids.len() < 6 {
        return false;
    }
    let count = ids.len() as f64;
    let paths = own_paths(source, form);
    let ids = std::mem::replace(&mut source.ids, ids);
    let paths = std::mem::replace(&mut source.paths, paths);
    let boxes = std::mem::take(&mut source.form_boxes);
    let found = tables::detect::detect(source, drawings, &[]);
    source.ids = ids;
    source.paths = paths;
    source.form_boxes = boxes;
    let members: BTreeSet<i64> = found.iter().flat_map(|t| t.lines.iter().copied()).collect();
    members.len() as f64 >= 6f64.max(0.5 * count)
}

/// A column: its angle and its edges as shares of the page's width.
type Column = (i32, f64, f64);

/// The columns of a form, by its text and its repeated rules.
fn framework(source: &Source, form: &FormInfo, drawings: &[BBox]) -> Vec<Column> {
    let open = open_lines(&source.lines, &source.ids, form, drawings);
    let mut found = Vec::new();
    for angle in angles(&source.lines, &open) {
        let layout = Layout::new(&source.lines, &open, source.size, angle, &[]);
        let width = source.size[usize::from(matches!(angle, 90 | 270))];
        let columns = layout.lanes.iter().filter(|lane| !lane.is_span && lane.items.len() >= 3);
        found.extend(columns.map(|lane| (angle, lane.left / width, lane.right / width)));
    }
    let width = source.size[0];
    let mut rules: Vec<((f64, f64), usize)> = Vec::new();
    for path in source.paths.iter().filter(|p| p.stroked && form.paths.contains(&p.source_index)) {
        if geom::height(&path.bbox) > 2.0 || geom::width(&path.bbox) < 0.2 * width {
            continue;
        }
        let edges = (pyext::round_n(path.bbox[0] / width, 3), pyext::round_n(path.bbox[2] / width, 3));
        match rules.iter_mut().find(|(known, _)| *known == edges) {
            Some((_, count)) => *count += 1,
            None => rules.push((edges, 1)),
        }
    }
    found.extend(rules.into_iter().filter(|(_, count)| *count >= 3).map(|((left, right), _)| (0, left, right)));
    found
}

/// Forms with the same frame, by its rounded edges.
fn family(source: &Source, form: &FormInfo) -> [i64; 4] {
    let declared = form.declared_bbox.unwrap_or_default();
    std::array::from_fn(|i| (pyext::round_n(declared[i] / source.size[i % 2], 2) * 100.0).round() as i64)
}

/// Opens the forms that hold the text of a page and drops those that are
/// backgrounds, so that only figures are left as forms.
pub fn normalize(sources: &mut [Source]) {
    let mut families: BTreeMap<[i64; 4], Vec<Column>> = BTreeMap::new();
    let mut decisions = Vec::new();
    for source in sources.iter_mut() {
        let (mut opened, mut backgrounds) = (BTreeSet::new(), BTreeSet::new());
        for at in 0..source.forms.len() {
            if !fills_page(source, &source.forms[at]) {
                continue;
            }
            let drawings = drawings(source, at);
            let form = &source.forms[at];
            if is_background(source, form) {
                backgrounds.insert(at);
            } else if has_body(source, form, &drawings, 6) || has_figures(source, form, &drawings) {
                opened.insert(at);
                families.entry(family(source, form)).or_default().extend(framework(source, form, &drawings));
            }
        }
        decisions.push((opened, backgrounds));
    }
    for (source, (mut opened, mut backgrounds)) in sources.iter_mut().zip(decisions) {
        if source.forms.is_empty() {
            continue;
        }
        for at in 0..source.forms.len() {
            if opened.contains(&at) || backgrounds.contains(&at) || !fills_page(source, &source.forms[at]) {
                continue;
            }
            let Some(known) = families.get(&family(source, &source.forms[at])) else { continue };
            let drawings = drawings(source, at);
            let form = &source.forms[at];
            let is_alike = framework(source, form, &drawings)
                .iter()
                .any(|a| known.iter().any(|b| a.0 == b.0 && ((a.1 - b.1).abs() <= 0.03 || (a.2 - b.2).abs() <= 0.03)));
            if is_alike && (has_body(source, form, &drawings, 3) || has_tables(source, at, &drawings)) {
                opened.insert(at);
            }
        }
        // A form inside another one is only opened with it.
        for (at, form) in source.forms.iter().enumerate() {
            if form.parent.is_some_and(|p| !opened.contains(&p) && !backgrounds.contains(&p)) {
                opened.remove(&at);
                backgrounds.remove(&at);
            }
        }
        settle(source, &opened, &backgrounds);
    }
}

/// Notes which forms are left and what belongs to them.
fn settle(source: &mut Source, opened: &BTreeSet<usize>, backgrounds: &BTreeSet<usize>) {
    let is_removed = |at: usize| opened.contains(&at) || backgrounds.contains(&at);
    let is_active = |(at, form): &(usize, &FormInfo)| {
        !is_removed(*at) && form.parent.is_none_or(is_removed) && !source.discarded_forms.contains(at)
    };
    let active: Vec<&FormInfo> = source.forms.iter().enumerate().filter(is_active).map(|(_, form)| form).collect();
    let boxes = active.iter().map(|f| f.bbox).filter(|b| geom::area(b) > 0.0).collect();
    let mut retained: Vec<BBox> = Vec::new();
    for form in active.iter().filter(|f| fills_page(source, f)) {
        if !retained.contains(&form.bbox) {
            retained.push(form.bbox);
        }
    }
    let same = |bbox: BBox| active.iter().filter(move |f| f.bbox == bbox);
    let valid: Vec<BBox> = active.iter().map(|f| f.bbox).filter(|b| same(*b).all(|f| f.structure_valid)).collect();
    let chars = valid.iter().map(|b| (*b, same(*b).flat_map(|f| f.characters.iter().copied()).collect())).collect();
    let paths = valid.iter().map(|b| (*b, same(*b).flat_map(|f| f.paths.iter().copied()).collect())).collect();
    source.form_boxes = boxes;
    source.retained_forms = retained;
    source.form_chars = chars;
    source.form_paths = paths;
    for path in &mut source.paths {
        let depth = opened.iter().filter(|at| source.forms[**at].paths.contains(&path.source_index)).count();
        path.form_depth = path.form_depth.saturating_sub(depth);
    }
}

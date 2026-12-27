//! Columns of text, and which rows in one belong to the same block: the port
//! of `line_layout.py`.

use docvortex_core::rule_text::{self, LaneGeometry, TailLine};
use docvortex_core::statistics;
use pyext::re;

use crate::geom::{self, BBox, Size};
use crate::model::{ITALIC, Item, Kind, Line, Lines, LocalRule, Row, Signature};

/// How far a block reaches beyond the ink of its text.
const INK_MARGIN: f64 = 1.0;

/// A column of text, or the lines that run across several.
#[derive(Clone, Debug, Default)]
pub struct Lane {
    pub left: f64,
    pub right: f64,
    pub items: Vec<Item>,
    pub is_span: bool,
}

impl Lane {
    pub fn new(left: f64, right: f64) -> Self {
        Self { left, right, items: Vec::new(), is_span: false }
    }

    fn span(items: Vec<Item>) -> Self {
        let left = geom::smallest(items.iter().map(|i| i.1[0])).unwrap_or(0.0);
        let right = geom::largest(items.iter().map(|i| i.1[2])).unwrap_or(0.0);
        Self { left, right, items, is_span: true }
    }

    pub fn width(&self) -> f64 {
        (self.right - self.left).max(0.1)
    }

    /// Puts its lines in reading order.
    pub fn sort(&mut self, lines: &Lines) {
        self.items.sort_by(|a, b| geom::by_top(&a.1, &b.1).then_with(|| lines[a.0].source.cmp(&lines[b.0].source)));
    }

    fn admit(&mut self, item: Item) {
        self.left = self.left.min(item.1[0]);
        self.right = self.right.max(item.1[2]);
        self.items.push(item);
    }
}

fn is_sure(line: &Line) -> bool {
    line.font_coverage >= 0.75
}

/// Whether both fonts are known, prevail in their lines and differ.
fn fonts_differ(a: &Line, b: &Line) -> bool {
    a.font.is_some() && b.font.is_some() && is_sure(a) && is_sure(b) && a.font != b.font
}

pub fn fonts_agree(a: &Line, b: &Line) -> bool {
    !fonts_differ(a, b) && !weights_conflict(a, b)
}

pub fn share_family(a: Option<&Signature>, b: Option<&Signature>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if !a.family.is_empty() && a.family == b.family)
}

/// The same family but for weight and slant.
pub fn share_root(a: Option<&Signature>, b: Option<&Signature>) -> bool {
    matches!((a, b), (Some(a), Some(b)) if !a.root.is_empty() && a.root == b.root)
}

pub fn weights_conflict(a: &Line, b: &Line) -> bool {
    let (Some(a), Some(b)) = (a.weight, b.weight) else { return false };
    (a - b).abs() >= 100.0 && a.max(b) >= 1.15 * a.min(b)
}

/// The height that rows are compared by.
pub fn scale(line: &Line, bbox: &BBox) -> f64 {
    let own = if line.height != 0.0 { line.height } else { geom::height(bbox) };
    if line.is_scale_repaired && line.em > 0.0 { line.em } else { own }.max(0.1)
}

/// The height of the font, or what comes closest.
pub fn font_scale(line: &Line, bbox: &BBox) -> f64 {
    let own = if line.height != 0.0 { line.height } else { geom::height(bbox) };
    if line.em > 0.0 { line.em } else { own }.max(0.1)
}

pub fn row_scale(row: Row) -> f64 {
    scale(row.0, &row.1)
}

fn ratio(a: f64, b: f64) -> f64 {
    a.max(b) / a.min(b)
}

/// The box of the ink with its margin.
pub fn ink_box(line: &Line, size: Size) -> Option<BBox> {
    geom::clip(geom::expand(&geom::coerce(line.ink?)?, INK_MARGIN), size)
}

/// The box around the ink of several lines, if some have it.
pub fn ink_hull(lines: &[&Line], size: Size) -> Option<BBox> {
    let inks: Vec<Option<BBox>> = lines.iter().map(|line| ink_box(line, size)).collect();
    if inks.iter().all(Option::is_none) {
        return None;
    }
    let boxes: Vec<BBox> = inks.iter().zip(lines).map(|(ink, line)| ink.unwrap_or(line.bbox)).collect();
    geom::hull(&boxes)
}

pub fn row_gap(previous: Row, current: Row) -> f64 {
    let (line, bbox) = previous;
    let height = scale(line, &bbox);
    if line.has_restored_scripts {
        return (current.1[1] - bbox[3]).max(-0.25 * height);
    }
    current.1[1] - (bbox[1] + height)
}

/// The gap by the baselines where these are known.
pub fn body_gap(previous: Row, current: Row) -> f64 {
    if let (Some(a), Some(b)) = (previous.0.baseline, current.0.baseline)
        && b > a
    {
        let (first, second) = (row_scale(previous), row_scale(current));
        let pitch = b - a;
        if 0.5 * first.min(second) <= pitch && pitch <= 3.0 * first.max(second) {
            return pitch - first;
        }
    }
    row_gap(previous, current)
}

fn geometry(row: Row) -> LaneGeometry {
    let is_margin = matches!(row.0.kind, Some(Kind::Header | Kind::Footer | Kind::PageNumber | Kind::AsideText));
    (row.1, row_scale(row), !is_margin, is_margin || row.0.is(Kind::PageFootnote))
}

/// Assigns the lines to columns. `refines` fits the columns to their lines.
pub fn infer(lines: &Lines, items: &[Item], page_width: f64, median: f64, refines: bool) -> Vec<Lane> {
    let tolerance = f64::max(3.0, 0.75 * median);
    if items.is_empty() {
        return Vec::new();
    }
    let geometries: Vec<LaneGeometry> = items.iter().map(|item| geometry(lines.row(item))).collect();
    let intervals = rule_text::supported_lane_intervals(&geometries, page_width, median);
    let anchors: Vec<Item> = items.iter().zip(&geometries).filter(|(_, g)| g.2).map(|(item, _)| *item).collect();
    let nested = if let ([(left, right, _)], Some(hull)) = (&intervals[..], geom::hull(anchors.iter().map(|i| &i.1))) {
        let outer = if refines { (hull[0], hull[2]) } else { (*left, *right) };
        nested_columns(lines, &anchors, page_width, median, outer, refines)
    } else {
        None
    };
    let mut span = Vec::new();
    let mut lanes: Vec<Lane>;
    if let Some((columns, band)) = nested {
        lanes = columns;
        let bounds: Vec<(f64, f64)> = lanes.iter().map(|lane| (lane.left, lane.right)).collect();
        let mut rest = Lane::new(intervals[0].0, intervals[0].1);
        let targets = rule_text::lane_assignments(&geometries, &bounds, tolerance, Some(band));
        for (item, target) in items.iter().zip(targets) {
            match target {
                None => span.push(*item),
                Some(i) if i == lanes.len() => rest.items.push(*item),
                Some(i) => lanes[i].items.push(*item),
            }
        }
        lanes.retain(|lane| !lane.items.is_empty());
        if refines {
            fit_to_members(lines, &mut lanes, tolerance);
        }
        if !rest.items.is_empty() {
            lanes.push(rest);
        }
    } else {
        lanes = intervals.iter().map(|(left, right, _)| Lane::new(*left, *right)).collect();
        let bounds: Vec<(f64, f64)> = lanes.iter().map(|lane| (lane.left, lane.right)).collect();
        for (item, target) in items.iter().zip(rule_text::lane_assignments(&geometries, &bounds, tolerance, None)) {
            match target {
                None => span.push(*item),
                Some(i) => lanes[i].items.push(*item),
            }
        }
        if refines {
            fit_to_members(lines, &mut lanes, tolerance);
        }
    }
    if !span.is_empty() {
        lanes.push(Lane::span(span));
    }
    continue_spans(lines, &mut lanes, median);
    move_short_tails(lines, &mut lanes, median);
    lanes
}

/// Widens columns to the lines that start or end where they do.
fn fit_to_members(lines: &Lines, lanes: &mut [Lane], tolerance: f64) {
    let slack = f64::max(1.0, 0.5 * tolerance);
    for lane in lanes.iter_mut() {
        let body = lane.items.iter().filter(|i| lines[i.0].kind.is_none()).map(|i| i.1);
        let aligned: Vec<BBox> =
            body.filter(|b| (b[0] - lane.left).abs() <= slack || (b[2] - lane.right).abs() <= slack).collect();
        if let Some(hull) = geom::hull(&aligned) {
            lane.left = lane.left.min(hull[0]);
            lane.right = lane.right.max(hull[2]);
        }
    }
    let mut order: Vec<usize> = (0..lanes.len()).collect();
    order.sort_by(|a, b| geom::order(lanes[*a].left, lanes[*b].left));
    for pair in order.windows(2) {
        let (right, left) = (lanes[pair[0]].right, lanes[pair[1]].left);
        if right >= left - tolerance {
            let middle = (right + left) / 2.0;
            lanes[pair[0]].right = right.min(middle);
            lanes[pair[1]].left = left.max(middle);
        }
    }
}

/// Two columns within a part of the page that otherwise has one.
fn nested_columns(
    lines: &Lines,
    items: &[Item],
    page_width: f64,
    median: f64,
    outer: (f64, f64),
    any_pair: bool,
) -> Option<(Vec<Lane>, (f64, f64))> {
    let outer_width = (outer.1 - outer.0).max(0.1);
    let is_candidate = |item: &&Item| {
        let row = lines.row(item);
        let width = geom::width(&item.1);
        row.0.kind.is_none()
            && f64::max(4.0 * row_scale(row), 0.12 * page_width) <= width
            && width <= 0.62 * outer_width
    };
    let mut boxes: Vec<BBox> = items.iter().filter(is_candidate).map(|item| item.1).collect();
    if boxes.len() < 6 {
        return None;
    }
    boxes.sort_by(|a, b| geom::order(geom::center_x(a), geom::center_x(b)));
    let tolerance = f64::max(2.0 * median, 0.06 * page_width);
    let center = |cluster: &[BBox]| geom::median(cluster.iter().map(geom::center_x));
    let mut clusters: Vec<Vec<BBox>> = Vec::new();
    for bbox in boxes {
        match clusters.iter_mut().find(|c| (geom::center_x(&bbox) - center(c)).abs() <= tolerance) {
            Some(cluster) => cluster.push(bbox),
            None => clusters.push(vec![bbox]),
        }
    }
    clusters.retain(|c| c.len() >= 3);
    clusters.sort_by(|a, b| geom::order(center(a), center(b)));
    let side = |cluster: &[BBox], i: usize| geom::median(cluster.iter().map(|b| b[i]));
    let mut best: Option<((usize, f64, f64), [Lane; 2], BBox)> = None;
    for (i, left) in clusters.iter().enumerate() {
        let reach = if any_pair { clusters.len() } else { (i + 2).min(clusters.len()) };
        for right in &clusters[i + 1..reach] {
            let columns = [left, right].map(|c| Lane::new(side(c, 0), side(c, 2)));
            let gutter = columns[1].left - columns[0].right;
            let (a, b) = (geom::hull(left)?, geom::hull(right)?);
            let common = a[3].min(b[3]) - a[1].max(b[1]);
            if gutter < f64::max(6.0, 0.75 * median)
                || common < 2.0 * median
                || columns[1].right - columns[0].left < 0.55 * outer_width
            {
                continue;
            }
            let score = (left.len().min(right.len()), common, gutter);
            if best.as_ref().is_none_or(|(old, ..)| score > *old) {
                best = Some((score, columns, geom::union(&a, &b)));
            }
        }
    }
    let (_, columns, hull) = best?;
    Some((columns.into(), (hull[1] - 0.5 * median, hull[3] + 0.5 * median)))
}

/// Whether another line in the columns stands beside this one.
fn has_neighbour(lanes: &[Lane], item: &Item) -> bool {
    let others = lanes.iter().filter(|lane| !lane.is_span).flat_map(|lane| &lane.items);
    others.into_iter().any(|other| other.0 != item.0 && geom::overlap_y(&item.1, &other.1) >= 0.5)
}

/// Gives the last lines of a paragraph across columns back to it.
fn continue_spans(lines: &Lines, lanes: &mut [Lane], median: f64) {
    if lanes.iter().filter(|lane| !lane.is_span).count() < 2 {
        return;
    }
    let is_near = |gap: f64| -0.25 * median <= gap && gap <= 0.75 * median;
    for at in 0..lanes.len() {
        if !lanes[at].is_span {
            continue;
        }
        take_indented_tails(lines, lanes, at, median);
        loop {
            lanes[at].sort(lines);
            let span: Vec<Item> = lanes[at].items.clone();
            let mut found: Option<((f64, f64), usize, Item)> = None;
            for (source, lane) in lanes.iter().enumerate().filter(|(_, lane)| !lane.is_span) {
                for item in &lane.items {
                    let current = lines.row(item);
                    let is_before = |i: &&Item| lines[i.0].kind == current.0.kind && i.1[1] < item.1[1];
                    let mut before = span.iter().rev().filter(is_before);
                    let (Some(last), Some(previous)) = (before.next(), before.next()) else { continue };
                    let (last, previous) = (lines.row(last), lines.row(previous));
                    let (a, b, c) = (row_scale(previous), row_scale(last), row_scale(current));
                    let gap = row_gap(last, current);
                    if (previous.1[0] - last.1[0]).abs() > 0.75 * median
                        || ratio(a, b) > 1.35
                        || !fonts_agree(previous.0, last.0)
                        || !is_near(row_gap(previous, last))
                        || !is_near(gap)
                        || (item.1[0] - last.1[0]).abs() > 0.75 * median
                        || ratio(b, c) > 1.35
                        || !fonts_agree(last.0, current.0)
                        || has_neighbour(lanes, item)
                    {
                        continue;
                    }
                    let key = (item.1[1], gap.max(0.0));
                    if found.as_ref().is_none_or(|(old, ..)| key < *old) {
                        found = Some((key, source, *item));
                    }
                }
            }
            let Some((_, source, item)) = found else { break };
            lanes[source].items.retain(|i| i.0 != item.0);
            lanes[at].admit(item);
        }
    }
}

/// Last lines that are indented alike below several lines across columns.
fn take_indented_tails(lines: &Lines, lanes: &mut [Lane], at: usize, median: f64) {
    lanes[at].sort(lines);
    let span = &lanes[at].items;
    let mut found: Vec<(usize, Item, f64)> = Vec::new();
    for (i, head) in span.iter().enumerate() {
        let next_top = span.get(i + 1).map_or(f64::INFINITY, |next| next.1[1]);
        let head = lines.row(head);
        for (source, lane) in lanes.iter().enumerate().filter(|(_, lane)| !lane.is_span) {
            for item in &lane.items {
                let row = lines.row(item);
                if row.0.kind != head.0.kind {
                    continue;
                }
                let gap = row_gap(head, row);
                let indent = item.1[0] - head.1[0];
                if item.1[1] > head.1[1]
                    && item.1[1] < next_top
                    && -0.25 * median <= gap
                    && gap <= 0.75 * median
                    && 0.75 * median <= indent
                    && indent <= 6.0 * median
                    && ratio(row_scale(head), row_scale(row)) <= 1.35
                    && fonts_agree(head.0, row.0)
                    && !has_neighbour(lanes, item)
                {
                    found.push((source, *item, indent));
                }
            }
        }
    }
    if found.len() < 2 {
        return;
    }
    let indent = geom::median(found.iter().map(|f| f.2));
    found.retain(|f| (f.2 - indent).abs() <= f64::max(0.75 * median, 0.25 * indent));
    if found.len() < 2 {
        return;
    }
    for (source, item, _) in found {
        let before = lanes[source].items.len();
        lanes[source].items.retain(|i| i.0 != item.0);
        if lanes[source].items.len() < before {
            lanes[at].admit(item);
        }
    }
    lanes[at].sort(lines);
}

/// Moves the short last line of a paragraph to the column it is in.
fn move_short_tails(lines: &Lines, lanes: &mut [Lane], median: f64) {
    if lanes.len() < 2 {
        return;
    }
    let bounds: Vec<(f64, f64)> = lanes.iter().map(|lane| (lane.left, lane.right)).collect();
    let mut fonts: Vec<&Signature> = Vec::new();
    let mut records: Vec<TailLine> = Vec::new();
    let mut items: Vec<Item> = Vec::new();
    for (index, lane) in lanes.iter().enumerate() {
        for item in &lane.items {
            let (line, bbox) = lines.row(item);
            if line.kind.is_some() {
                continue;
            }
            let font = line.font.as_ref().map(|font| {
                fonts.iter().position(|f| *f == font).unwrap_or_else(|| {
                    fonts.push(font);
                    fonts.len() - 1
                })
            });
            records.push((
                bbox,
                scale(line, &bbox),
                font,
                line.font_coverage,
                line.weight,
                line.baseline,
                line.has_restored_scripts,
                line.row,
                line.source,
                index,
            ));
            items.push(*item);
        }
    }
    for (index, target) in rule_text::short_tail_destinations(&records, &bounds, median) {
        let (item, source) = (items[index], records[index].9);
        lanes[source].items.retain(|i| i.0 != item.0);
        lanes[target].items.push(item);
        lanes[target].sort(lines);
    }
}

/// Sorts a lane; gives the usual gap between its rows and how much it varies.
pub fn usual_gap(lines: &Lines, lane: &mut Lane) -> (f64, f64) {
    lane.sort(lines);
    let rows: Vec<Row> = lane.items.iter().map(|item| lines.row(item)).collect();
    let skips = |pair: &[Row]| {
        let (a, b) = (pair[0].0, pair[1].0);
        a.row == b.row && (a.split_from_row || b.split_from_row)
    };
    statistics::lane_gap(
        rows.iter().map(|row| row.1).collect(),
        rows.iter().map(|row| row_scale(*row)).collect(),
        rows.iter().map(|row| row.0.has_restored_scripts).collect(),
        rows.windows(2).map(skips).collect(),
    )
    .unwrap_or_default()
}

/// Whether rows of a title, a list or the like belong together.
pub fn connects_semantic(
    previous: Row,
    current: Row,
    lane: &Lane,
    usual: f64,
    tables: &[BBox],
    rules: &[LocalRule],
) -> bool {
    let ((a, a_box), (b, b_box)) = (previous, current);
    if let (Some(first), Some(second)) = (a.rgb, b.rgb)
        && first.iter().zip(second).any(|(x, y)| x.abs_diff(y) >= 48)
    {
        return false;
    }
    if a.kind != b.kind
        || (b.is(Kind::ParagraphTitle) && b.is_section_title && b.title_band.is_some() && b.title_band != a.title_band)
        || crosses_table(&a.bbox, &b.bbox, tables)
        || rule_separates(&a_box, &b_box, lane, rules)
    {
        return false;
    }
    let (first, second) = (row_scale(previous), row_scale(current));
    let height = first.max(second);
    let shares_band = a.title_band.is_some() && a.title_band == b.title_band;
    let is_one_title = shares_band && a.is_structural_title && b.is_structural_title;
    if ratio(first, second) > 1.35 && !is_one_title {
        return false;
    }
    let gap = row_gap(previous, current);
    if !(-0.25 * height <= gap && gap <= f64::max(1.25 * height, usual + 0.75 * height))
        || (a.is(Kind::ParagraphTitle) && gap > 0.5 * height && !shares_band)
    {
        return false;
    }
    let near_weights = match (a.weight, b.weight) {
        (Some(x), Some(y)) => (x - y).abs() < 100.0,
        _ => true,
    };
    let is_unsure = a.is(Kind::DocTitle) && a.font_coverage.min(b.font_coverage) < 0.85 && near_weights;
    if fonts_differ(a, b) && !is_unsure && !is_one_title {
        return false;
    }
    (geom::center_x(&a_box) - geom::center_x(&b_box)).abs() <= 0.15 * lane.width()
        || (a_box[0] - b_box[0]).abs() <= 0.75 * height
        || geom::overlap_x(&a_box, &b_box) >= 0.35
}

pub(crate) fn is_structural_gap(
    first: f64,
    second: f64,
    gap: f64,
    usual: f64,
    spread: f64,
    changes_style: bool,
) -> bool {
    let height = first.max(second);
    gap > usual + f64::max(0.75 * height, 3.0 * spread)
        && (height / first.min(second).max(0.1) >= 1.12 || changes_style)
}

/// The distance of the baselines in a lane whose boxes are too high for it.
pub(crate) fn inflated_pitch(rows: &[Row]) -> Option<f64> {
    let rows: Vec<(f64, f64)> =
        rows.iter().filter(|r| r.0.is_upright()).filter_map(|r| Some((r.0.baseline?, r.0.height))).collect();
    let mut baselines: Vec<f64> = rows.iter().map(|r| r.0).collect();
    baselines.sort_by(|a, b| geom::order(*a, *b));
    baselines.dedup();
    let steps: Vec<f64> = baselines.windows(2).map(|w| w[1] - w[0]).filter(|step| *step > 1.0).collect();
    if steps.len() < 3 {
        return None;
    }
    let pitch = geom::median(steps.iter().copied());
    let regular = steps.iter().filter(|step| (**step - pitch).abs() < 0.1 * pitch).count();
    (geom::median(rows.iter().map(|r| r.1)) > 1.25 * pitch && regular as f64 >= 0.65 * steps.len() as f64)
        .then_some(pitch)
}

fn follows(a: &Line, b: &Line) -> bool {
    a.row.is_some() && b.row == a.row.map(|r| r + 1) && b.source == a.source + 1
}

/// The same for the rows around these two alone.
fn local_pitch(rows: &[Row], previous: &Line, current: &Line) -> Option<f64> {
    let step = current.baseline? - previous.baseline?;
    if step <= 1.0 || previous.height <= 1.25 * step {
        return None;
    }
    let is_alike = |line: &Line| {
        let share = line.height / previous.height;
        0.92 < share && share < 1.08 && line.height > 1.25 * step
    };
    let adjacent = |a: &Line, b: &Line| {
        let (Some(x), Some(y)) = (a.baseline, b.baseline) else { return false };
        a.is_upright()
            && b.is_upright()
            && follows(a, b)
            && (y - x - step).abs() < 0.08 * step
            && is_alike(a)
            && is_alike(b)
    };
    let at = rows.iter().position(|row| std::ptr::eq(row.0, previous))?;
    if !std::ptr::eq(rows.get(at + 1)?.0, current) || !adjacent(previous, current) {
        return None;
    }
    let (mut left, mut right) = (at, at + 1);
    while left > 0 && adjacent(rows[left - 1].0, rows[left].0) {
        left -= 1;
    }
    while right + 1 < rows.len() && adjacent(rows[right].0, rows[right + 1].0) {
        right += 1;
    }
    if right - left >= 3 { inflated_pitch(&rows[left..=right]) } else { None }
}

pub fn ends_with_hyphen(text: &str) -> bool {
    re!(r"[A-Za-z]+[-\u00ad\u2010\u2011\u2043]\s*$").is_match(text)
}

fn ends_sentence(text: &str) -> bool {
    re!(r"[.!?。！？]$").is_match(text)
}

/// What decides whether a row of body text continues the one above.
pub struct Flow<'a> {
    pub lines: &'a Lines,
    pub lane: &'a Lane,
    pub usual: f64,
    pub spread: f64,
    pub tables: &'a [BBox],
    pub rules: &'a [LocalRule],
}

impl Flow<'_> {
    fn rows(&self) -> Vec<Row<'_>> {
        self.lane.items.iter().map(|item| self.lines.row(item)).collect()
    }

    pub fn connects(&self, previous: Row, current: Row) -> bool {
        let Flow { lane, usual, spread, .. } = *self;
        let ((a, a_box), (b, b_box)) = (previous, current);
        let (first, second) = (row_scale(previous), row_scale(current));
        let height = first.max(second);
        let lower = first.min(second);
        let width = lane.width();
        let (a_width, b_width) = (geom::width(&a_box), geom::width(&b_box));
        let mut gap = body_gap(previous, current);
        let within = |gap: f64, low: f64, high: f64| low * height <= gap && gap <= high;
        if a.row == b.row && (a.split_from_row || b.split_from_row) {
            return false;
        }
        if second < 0.88 * first && gap > usual + f64::max(0.25 * first, 3.0 * spread) {
            return false;
        }
        if let (Some(ink), Some(next)) = (a.ink, b.ink)
            && 0.0 < a.em
            && a.em < 0.85 * b.em
            && next[1] - ink[3] > b.em
            && inflated_pitch(&self.rows()).is_some_and(|pitch| pitch != 0.0 && next[1] - ink[3] > pitch)
        {
            return false;
        }
        let (font, next_font) = (a.font.as_ref(), b.font.as_ref());
        let both_known = font.is_some() && next_font.is_some();
        let same_flags = matches!((font, next_font), (Some(x), Some(y)) if x.flags == y.flags);
        let (a_text, b_text) = (pyext::rstrip(&a.text), pyext::rstrip(&b.text));
        let conflict = weights_conflict(a, b);
        let both_fill = a_width >= 0.8 * width && b_width >= 0.8 * width;
        let is_aligned = (a_box[0] - b_box[0]).abs() <= 0.5 * height;
        let indent = a_box[0] - lane.left;
        let returns_left = (b_box[0] - lane.left).abs() <= 0.75 * height && within(indent, -0.5, 2.0 * height);
        let mixes_cjk = match (&a.cjk, &b.cjk) {
            (Some(x), Some(y)) => {
                x.font == y.font
                    && x.height > 0.0
                    && (0.9..=1.1).contains(&(y.height / x.height))
                    && (1.25..=1.45).contains(&ratio(first, second))
                    && a_width >= 0.8 * width
                    && b_width >= 0.5 * width
                    && returns_left
                    && !a.ends_paragraph
                    && !conflict
                    && within(gap, -0.25, usual + 0.35 * height)
            }
            _ => false,
        };
        let shares_family = share_family(font, next_font);
        let fonts_match = !both_known
            || !is_sure(a)
            || !is_sure(b)
            || font == next_font
            || shares_family
            || (b_width <= 0.5 * width && same_flags);
        let is_inflated =
            |(line, bbox): Row| line.is_scale_repaired && geom::height(&line.source_bbox) >= 4.0 * scale(line, &bbox);
        let minimum = if is_inflated(previous) && is_inflated(current) { 1.25 } else { 1.8 };
        let loose = usual + f64::max(0.75 * height, 3.0 * spread);
        let keeps_indent = indent >= f64::max(5.0, minimum * height)
            && (b_box[0] - a_box[0]).abs() <= 0.5 * height
            && fonts_match
            && within(gap, -0.25, loose);
        let is_plain = a.kind.is_none() && b.kind.is_none();
        let ends = b.ends_paragraph || ends_sentence(b_text);
        let is_close = ratio_at_most(first, second, 1.2) && within(gap, -0.1, 0.4 * height);
        let shares_root = share_root(font, next_font);
        let enumerates = is_plain
            && a_text.ends_with([',', '，'])
            && ends
            && pyext::split_ws(&b.text).count() <= 10
            && shares_root
            && is_close;
        let is_italic = |font: Option<&Signature>| font.is_some_and(|f| f.flags & ITALIC != 0);
        let ends_italic = || {
            is_plain
                && !a.ends_paragraph
                && !re!(r"[.!?。！？:：;；]$").is_match(a_text)
                && !a.only_formula
                && !b.only_formula
                && !b.is_compact_formula
                && ends
                && re!(r"^(?:[+&]\s+|[a-z])").is_match(pyext::strip(&b.text))
                && (1..=10).contains(&re!(r"[A-Za-z]{2,}").count(&b.text))
                && is_italic(next_font)
                && !is_italic(font)
                && shares_root
                && !conflict
                && is_close
        };
        let is_tail = a_width >= 0.75 * width
            && b_width <= 0.7 * width
            && (is_aligned || returns_left)
            && (fonts_match || enumerates || ends_italic())
            && (!conflict || enumerates)
            && within(gap, -0.25, loose);
        let heights = ratio(first, second);
        let changes_style = both_known && !same_flags && !shares_family;
        let is_conflict = both_known && is_sure(a) && is_sure(b) && ((font != next_font && !shares_family) || conflict);
        let is_fallback = both_known
            && is_sure(a)
            && is_sure(b)
            && font.map(|f| &f.name) != next_font.map(|f| &f.name)
            && same_flags
            && is_aligned
            && heights <= 1.25
            && !conflict
            && within(gap, -0.25, usual + f64::max(0.35 * height, 3.0 * spread));
        if changes_style && conflict && !is_fallback && !mixes_cjk && !enumerates {
            let runs_on = a.edge_fonts.1.is_some()
                && a.edge_fonts.1 == b.edge_fonts.0
                && both_fill
                && is_aligned
                && heights <= 1.1
                && within(gap, -0.15, usual + 0.25 * height)
                && a_text.chars().next_back().is_some_and(pyext::is_alpha)
                && pyext::lstrip(&b.text).chars().next().is_some_and(pyext::is_lower);
            if !runs_on {
                return false;
            }
        }
        let has_hyphen = ends_with_hyphen(&a.text);
        if !has_hyphen
            && is_structural_gap(first, second, gap, usual, spread, is_conflict)
            && !is_fallback
            && !mixes_cjk
        {
            return false;
        }
        let fills_on = both_fill && is_aligned && !changes_style && gap <= usual + f64::max(0.75 * lower, 3.0 * spread);
        if heights > 1.35 && !is_tail && !fills_on && (!both_fill || !is_aligned || changes_style) && !mixes_cjk {
            return false;
        }
        if gap < -0.25 * height {
            match self.inflated_gap(previous, current, lower) {
                Some(value) => gap = value,
                None => return false,
            }
        }
        if geom::overlap_x(&a_box, &b_box) < 0.5 && (a_box[0] - b_box[0]).abs() > 1.5 * height && !is_tail {
            return false;
        }
        if crosses_table(&a.bbox, &b.bbox, self.tables) || rule_separates(&a_box, &b_box, lane, self.rules) {
            return false;
        }
        if mixes_cjk {
            return true;
        }
        let limit = f64::max(usual + f64::max(0.5 * height, 3.0 * spread), 1.1 * height);
        if has_hyphen {
            return gap <= f64::max(limit, 1.8 * height);
        }
        if gap > limit {
            return false;
        }
        let is_terminal = re!(r#"[.!?。！？:：;；][\]\)}）】》”’'"]*$"#).is_match(a_text);
        let is_sparse = lane.items.iter().filter(|item| self.lines[item.0].kind.is_none()).count() <= 6;
        if is_terminal && !keeps_indent && ((is_sparse && gap > 0.65 * height) || gap > usual + 0.5 * height) {
            return false;
        }
        let left = lane.left.min(a_box[0]);
        let next_indent = b_box[0] - left;
        let fill = (a_box[2] - left).max(0.0) / (lane.right - left).max(0.1);
        if next_indent >= f64::max(5.0, 0.65 * height) && (fill <= 0.8 || is_terminal) && !is_tail && !keeps_indent {
            return false;
        }
        let is_wide_gap = gap > usual + f64::max(0.25 * height, 3.0 * spread);
        let narrower = a_width.min(b_width);
        if is_conflict && (is_wide_gap || narrower <= 0.7 * width) && !both_fill && !is_tail && !is_fallback {
            return false;
        }
        !(is_wide_gap && narrower <= 0.65 * width && !is_tail)
    }

    /// The gap between the ink of rows whose boxes overlap because they are
    /// too high.
    fn inflated_gap(&self, previous: Row, current: Row, lower: f64) -> Option<f64> {
        let (a, b) = (previous.0, current.0);
        let rows = self.rows();
        let pitch = inflated_pitch(&rows).or_else(|| local_pitch(&rows, a, b)).filter(|p| *p != 0.0)?;
        let gap = b.ink?[1] - a.ink?[3];
        let step = b.baseline? - a.baseline?;
        (follows(a, b)
            && lower > 1.25 * pitch
            && (step - pitch).abs() <= 0.1 * pitch
            && 0.0 < gap
            && gap < 0.5 * pitch
            && current.1[0] - self.lane.left <= 0.4 * pitch)
            .then_some(gap)
    }
}

fn ratio_at_most(a: f64, b: f64, limit: f64) -> bool {
    a.max(b) <= limit * a.min(b)
}

pub fn rule_separates(upper: &BBox, lower: &BBox, lane: &Lane, rules: &[LocalRule]) -> bool {
    lower[1] > upper[3]
        && rules.iter().filter(|rule| rule.is_horizontal).any(|rule| {
            let y = geom::center_y(&rule.bbox);
            let common = (rule.bbox[2].min(lane.right) - rule.bbox[0].max(lane.left)).max(0.0);
            upper[3] <= y && y <= lower[1] && common / lane.width() >= 0.6
        })
}

/// Whether a table lies between the centres of two boxes.
pub fn crosses_table(a: &BBox, b: &BBox, tables: &[BBox]) -> bool {
    let ((ax, ay), (bx, by)) = ((geom::center_x(a), geom::center_y(a)), (geom::center_x(b), geom::center_y(b)));
    let between = [ax.min(bx) - 0.1, ay.min(by) - 0.1, ax.max(bx) + 0.1, ay.max(by) + 0.1];
    geom::coerce(between).is_some_and(|between| tables.iter().any(|table| geom::intersects(&between, table)))
}

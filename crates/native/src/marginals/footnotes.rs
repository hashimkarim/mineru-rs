//! Notes below a rule, a figure or the text of a page.

use std::collections::{BTreeMap, BTreeSet};

use pyext::re;

use super::{Rules, main_angle, set_kind};
use crate::geom::{self, BBox, Size};
use crate::lanes::{self, Lane};
use crate::layout::Layout;
use crate::model::{Char, Id, Item, Kind, Line, Lines, Row, Rule};
use crate::page::Page;
use crate::roles::{self, Field};
use crate::source::Source;

type Sources = BTreeSet<i64>;

fn is_bold(line: &Line) -> bool {
    line.weight.is_some_and(|w| w >= 600.0)
}

/// The largest gap between the rows of a note.
pub(super) fn largest_gap(em: f64, height: f64) -> f64 {
    (1.25 * em).max(0.01 * height)
}

/// The dates of a paper and how to reach its author, at the bottom of the
/// first page.
pub fn classify_correspondence(source: &mut Source) {
    let [width, height] = source.size;
    let lines = source.lines();
    let lower: Vec<&Line> =
        lines.iter().copied().filter(|l| l.is_upright() && l.bbox[1] >= 0.65 * height && l.kind.is_none()).collect();
    let is_body = |l: &&&Line| {
        l.is_upright() && 0.2 * height < l.bbox[1] && l.bbox[1] < 0.75 * height && geom::width(&l.bbox) > 0.3 * width
    };
    let scale = |l: &Line| lanes::scale(l, &l.bbox);
    let body: Vec<f64> = lines.iter().filter(is_body).map(|l| scale(l)).collect();
    let contacts: Vec<&Line> =
        lower.iter().copied().filter(|l| roles::field(&l.text) == Some(Field::Contact)).collect();
    if contacts.is_empty() || body.is_empty() {
        return;
    }
    let em = geom::median(body);
    let layout = Layout::new(&source.lines, &source.ids, source.size, 0, &[]);
    let mut sorted = lower.clone();
    sorted.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    let mut found = Sources::new();
    for anchor in contacts {
        let Some(corridor) = layout.corridor(&anchor.bbox) else { continue };
        let is_field = |l: &&&Line| {
            roles::field(&l.text).is_some()
                && layout.corridor(&l.bbox).is_some_and(|c| c == corridor || c == (0.0, width))
                && (l.bbox[1] - anchor.bbox[1]).abs() <= 5.0 * em
        };
        let Some(top) = geom::smallest(lower.iter().filter(is_field).map(|l| l.bbox[1])) else { continue };
        let mut members: Vec<&Line> = Vec::new();
        for line in &sorted {
            let b = &line.bbox;
            if b[1] < top || !(corridor.0..=corridor.1).contains(&geom::center_x(b)) {
                continue;
            }
            let is_apart = |last: &&Line| {
                b[1] - last.bbox[3] > 1.5 * em
                    || geom::overlap_x(&anchor.bbox, b) < 0.5
                    || re!(r"^\s*\d+[.)]\s+").is_match(&line.text)
            };
            if scale(line) > 0.85 * em || members.last().is_some_and(is_apart) {
                break;
            }
            members.push(line);
        }
        let fields: BTreeSet<Field> = members.iter().filter_map(|l| roles::field(&l.text)).collect();
        if members.iter().any(|l| std::ptr::eq(*l, anchor)) && fields.len() >= 2 {
            found.extend(members.iter().map(|l| l.source));
        }
    }
    let ids = source.ids.clone();
    set_kind(&mut source.lines, &ids, &found, Kind::PageFootnote);
}

/// What a page has besides its lines.
#[derive(Clone, Copy)]
pub struct Around<'a> {
    pub images: &'a [BBox],
    pub tables: &'a [BBox],
    pub rules: &'a [Rule],
    pub size: Size,
}

/// Notes below a rule under an image. `body` is the usual height of text, if
/// it is known.
pub fn classify_below_images(lines: &mut Lines, ids: &[Id], around: Around, body: Option<f64>) {
    let size = around.size;
    let open: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].kind.is_none()).collect();
    if around.images.is_empty() || around.rules.is_empty() {
        return;
    }
    let Some(angle) = main_angle(lines.view(&open), size) else { return };
    let [width, height] = geom::upright_size(size, angle);
    if width <= 0.0 || height <= 0.0 {
        return;
    }
    let same: Vec<Id> = open.into_iter().filter(|id| lines[*id].angle == angle).collect();
    let mut items = lines.items(&same, size);
    items.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(lines[a.0].source.cmp(&lines[b.0].source)));
    let scale = |item: &Item| lanes::row_scale(lines.row(item));
    let em = body.filter(|h| *h > 0.0).unwrap_or_else(|| {
        let wide: Vec<f64> = items.iter().filter(|(_, b)| geom::width(b) >= 0.2 * width).map(scale).collect();
        if wide.is_empty() { geom::median(items.iter().map(scale)) } else { geom::median(wide) }
    });
    let em = em.max(0.1);
    let images: Vec<BBox> = around.images.iter().map(|b| geom::upright(b, size, angle)).collect();
    let rules = Rules::new(around.rules, around.tables, size, angle);
    let mut found = Sources::new();
    for image in &images {
        let own = geom::width(image).max(0.1);
        let peers = images.iter().filter(|b| geom::overlap_y(image, b) >= 0.5);
        let bottom = geom::largest(peers.map(|b| b[3])).unwrap_or(image[3]);
        let is_below = |r: &&crate::model::LocalRule| {
            let b = &r.bbox;
            (0.75 * own..=1.3 * own).contains(&geom::width(b))
                && (b[2].min(image[2]) - b[0].max(image[0])).max(0.0) >= 0.85 * own
                && (0.0..=(0.01 * height).max(0.75 * em)).contains(&(b[1] - bottom))
                && !rules.is_on_table(r)
        };
        if let Some(rule) = geom::first_min(rules.horizontal().filter(is_below), |r| r.bbox[1]) {
            found.extend(below_image_rule(lines, &items, &rule.bbox, em, height));
        }
    }
    set_kind(lines, ids, &found, Kind::Footnote);
}

fn below_image_rule(lines: &Lines, items: &[Item], rule: &BBox, em: f64, height: f64) -> Sources {
    let is_within = |b: &BBox| b[0] >= rule[0] - 0.5 * em && b[2] <= rule[2] + 0.5 * em;
    let scale = |item: &Item| lanes::row_scale(lines.row(item));
    let is_first = |item: &&Item| {
        (-0.25 * em..=(0.025 * height).max(2.0 * em)).contains(&(item.1[1] - rule[3]))
            && is_within(&item.1)
            && scale(item) <= 0.9 * em
    };
    let first = items.iter().filter(is_first).reduce(|a, b| if geom::by_top(&b.1, &a.1).is_lt() { b } else { a });
    let Some(first) = first else { return Sources::new() };
    let limit = (1.25 * scale(first)).max(0.01 * height);
    let mut members = vec![first];
    for item in items {
        if item.0 == first.0 || item.1[1] < first.1[1] || !is_within(&item.1) || scale(item) > 0.95 * em {
            continue;
        }
        if lanes::row_gap(lines.row(members[members.len() - 1]), lines.row(item)) > limit {
            break;
        }
        members.push(item);
    }
    members.into_iter().map(|(id, _)| lines[*id].source).collect()
}

/// Joins what stands on one row, such as a mark and its note.
struct NoteRows {
    lines: Lines,
    items: Vec<Item>,
    members: BTreeMap<i64, Sources>,
}

impl NoteRows {
    fn new(lines: &Lines, items: &[Item]) -> Self {
        let mut sorted = items.to_vec();
        sorted
            .sort_by(|a, b| geom::order(geom::center_y(&a.1), geom::center_y(&b.1)).then(geom::order(a.1[0], b.1[0])));
        let mut groups: Vec<Vec<Item>> = Vec::new();
        let scale = |item: &Item| lanes::row_scale(lines.row(item));
        for item in sorted {
            let bbox = item.1;
            let mut joined = None;
            for (i, group) in groups.iter().enumerate().rev() {
                let row = geom::hull(group.iter().map(|(_, b)| b)).unwrap_or(bbox);
                let height = scale(&item).min(geom::median(group.iter().map(scale)));
                let shift = geom::center_y(&bbox) - geom::center_y(&row);
                if shift > 2.0 * height {
                    break;
                }
                if shift.abs() <= 0.4 * height
                    && geom::overlap_y(&bbox, &row) >= 0.6
                    && (bbox[0] - row[2]).abs().min((row[0] - bbox[2]).abs()) <= 0.75 * height
                {
                    joined = Some(i);
                    break;
                }
            }
            match joined {
                Some(i) => groups[i].push(item),
                None => groups.push(vec![item]),
            }
        }
        let mut rows = Self { lines: Lines::default(), items: Vec::new(), members: BTreeMap::new() };
        for group in groups {
            let own = group.iter().map(|(id, _)| &lines[*id]);
            let Some(first) = own.clone().reduce(|a, b| if b.source < a.source { b } else { a }) else { continue };
            let mut line = first.clone();
            let mut bbox = group[0].1;
            rows.members.insert(line.source, own.clone().map(|l| l.source).collect());
            if group.len() > 1 {
                line.height = geom::median(group.iter().map(scale));
                line.em = line.height;
                line.bbox = geom::hull(own.map(|l| &l.bbox)).unwrap_or(line.bbox);
                line.read_markers();
                bbox = geom::hull(group.iter().map(|(_, b)| b)).unwrap_or(bbox);
            }
            let id = rows.lines.push(line);
            rows.items.push((id, bbox));
        }
        rows
    }

    fn row(&self, item: &Item) -> Row<'_> {
        self.lines.row(item)
    }

    /// The rows from top to bottom.
    fn by_top(&self) -> Vec<Row<'_>> {
        let mut rows: Vec<Row> = self.items.iter().map(|item| self.row(item)).collect();
        rows.sort_by(|a, b| geom::by_top(&a.1, &b.1));
        rows
    }
}

fn sources(rows: &[Row]) -> Sources {
    rows.iter().map(|(line, _)| line.source).collect()
}

/// Finds the footnotes of a page and returns the lines of each. `references`
/// are lines that may hold the marks of notes; if there are none, those of the
/// page are taken.
pub fn classify(lines: &mut Lines, ids: &[Id], around: Around, references: &[Id]) -> Vec<Sources> {
    let size = around.size;
    let open: Vec<Id> = ids.iter().copied().filter(|id| lines[*id].kind.is_none()).collect();
    let Some(angle) = main_angle(lines.view(&open), size) else { return Vec::new() };
    let same: Vec<Id> = open.iter().copied().filter(|id| lines[*id].angle == angle).collect();
    let items = lines.items(&same, size);
    let inks: Vec<BBox> = same.iter().map(|id| geom::upright(&lines[*id].ink_or_box(), size, angle)).collect();
    let rows = NoteRows::new(lines, &items);
    let page = geom::upright_size(size, angle);
    let [width, height] = page;
    if width <= 0.0 || height <= 0.0 {
        return Vec::new();
    }
    let em = geom::median(rows.items.iter().map(|item| lanes::row_scale(rows.row(item))));
    let lanes = lanes::infer(&rows.lines, &rows.items, width, em, false);
    let rules = Rules::new(around.rules, around.tables, size, angle);
    let ordered = rows.by_top();
    let mut groups = without_rule(&ordered, page);
    if !around.images.is_empty() {
        let references = if references.is_empty() { &open } else { references };
        groups.extend(below_charts(&ordered, around.images, || note_marks(&lines.view(references)), page));
    }
    for rule in rules.horizontal() {
        let b = &rule.bbox;
        let center = geom::center_y(b);
        let own = geom::width(b);
        if center < 0.55 * height {
            continue;
        }
        // Short rules between centered lines are ornaments.
        let is_neighbor = |ink: &&BBox| {
            (0.4 * own..=own + em).contains(&geom::width(ink))
                && geom::overlap_x(ink, b) >= 0.8
                && (geom::center_x(ink) - geom::center_x(b)).abs() <= 0.15 * own
        };
        let neighbors = || inks.iter().filter(is_neighbor);
        let near = 0.0..=em;
        let is_drawn_on = |v: &BBox| geom::intersects(&geom::expand(&rule.original, rule.width.max(0.5)), v);
        if own < 0.25 * width
            && neighbors().any(|ink| near.contains(&(center - ink[3])))
            && neighbors().any(|ink| near.contains(&(ink[1] - center)))
            || rules.is_on_table(rule)
            || around.images.iter().any(is_drawn_on)
        {
            continue;
        }
        let is_next = |o: &&BBox| {
            geom::width(o) >= (4.0 * em).max(0.04 * width) && o[1] - b[3] > 0.5 * em && geom::overlap_x(b, o) >= 0.8
        };
        let barrier = geom::smallest(rules.horizontal().map(|r| &r.bbox).filter(is_next).map(|o| o[1]));
        let finder = Finder { rows: &rows, page, em, rule: *b, barrier };
        let mut found = Sources::new();
        for (i, lane) in lanes.iter().enumerate() {
            found.extend(finder.find(lane, reach(&lanes, i, em)));
        }
        if own >= 0.7 * width {
            let mut whole = Lane::new(b[0], b[2]);
            let is_within = |(_, r): &&Item| r[0] >= b[0] - 0.25 * em && r[2] <= b[2] + 0.25 * em;
            whole.items = rows.items.iter().filter(is_within).copied().collect();
            found.extend(finder.find(&whole, whole.width().max(0.1)));
        }
        if !found.is_empty() {
            groups.push(found);
        }
    }
    let mut groups = join_overlapping(groups);
    for group in &mut groups {
        add_marks(group, &rows, em);
    }
    let groups: Vec<Sources> = groups
        .iter()
        .map(|group| group.iter().filter_map(|s| rows.members.get(s)).flatten().copied().collect())
        .collect();
    set_kind(lines, ids, &groups.iter().flatten().copied().collect(), Kind::PageFootnote);
    groups
}

/// The width of a column up to the next one.
fn reach(lanes: &[Lane], i: usize, em: f64) -> f64 {
    let lane = &lanes[i];
    let width = lane.width().max(0.1);
    if lane.is_span || lane.items.len() < 3 {
        return width;
    }
    let is_stable = |j: &usize| !lanes[*j].is_span && lanes[*j].items.len() >= 3;
    let mut stable: Vec<usize> = (0..lanes.len()).filter(is_stable).collect();
    stable.sort_by(|a, b| geom::order(lanes[*a].left, lanes[*b].left));
    let next = stable.iter().position(|j| *j == i).and_then(|at| stable.get(at + 1));
    next.map_or(width, |next| width.max(lanes[*next].left - lane.left - (0.75 * em).max(6.0)))
}

/// Joins groups that share lines.
fn join_overlapping(groups: Vec<Sources>) -> Vec<Sources> {
    let mut joined: Vec<Sources> = Vec::new();
    for mut group in groups {
        while let Some(i) = joined.iter().position(|other| !other.is_disjoint(&group)) {
            group.extend(joined.remove(i));
        }
        joined.push(group);
    }
    joined.sort_by_key(|group| group.first().copied());
    joined
}

/// Takes in the marks left of a note.
fn add_marks(group: &mut Sources, rows: &NoteRows, em: f64) {
    let boxes = rows.items.iter().filter(|(id, _)| group.contains(&rows.lines[*id].source)).map(|(_, b)| b);
    let Some([left, top, _, bottom]) = geom::hull(boxes) else { return };
    for (id, b) in &rows.items {
        if geom::width(b) <= 1.5 * em
            && (left - 2.0 * em..=left).contains(&b[0])
            && b[2] <= left + 0.5 * em
            && (top - em..=bottom + em).contains(&geom::center_y(b))
        {
            group.insert(rows.lines[*id].source);
        }
    }
}

/// The small raised numbers in the text.
fn note_marks(lines: &[&Line]) -> BTreeSet<String> {
    let mut marks = BTreeSet::new();
    for line in lines {
        let chars: Vec<(&Char, [f64; 2])> =
            line.chars.iter().filter(|c| c.has_text()).filter_map(|c| Some((&**c, c.origin?))).collect();
        if chars.len() < 4 {
            continue;
        }
        let height = geom::median(chars.iter().map(|(c, _)| geom::height(&c.bbox)));
        let baseline = geom::median(chars.iter().map(|(_, o)| o[1]));
        let is_mark = |(c, origin): &(&Char, [f64; 2])| {
            pyext::all(&c.text, pyext::is_digit)
                && geom::height(&c.bbox) <= 0.82 * height
                && baseline - origin[1] >= 0.15 * height
        };
        for run in chars.chunk_by(|a, b| is_mark(a) && is_mark(b)).filter(|run| is_mark(&run[0])) {
            let digits: String = run.iter().map(|(c, _)| c.text.as_str()).collect();
            if (1..=3).contains(&digits.chars().count()) {
                marks.insert(digits);
            }
        }
    }
    marks
}

fn number_of(captures: Option<&str>) -> Option<i64> {
    pyext::parse_int(captures?)
}

/// Notes below a chart whose numbers appear in the text.
fn below_charts(rows: &[Row], charts: &[BBox], marks: impl FnOnce() -> BTreeSet<String>, page: Size) -> Vec<Sources> {
    let start = re!(r"^\s*(\d{1,3})[.)]?\s+\S");
    let marker = |text: &str| start.captures(text).and_then(|c| Some(c.get(1)?.as_str().to_string()));
    let mut groups: Vec<Sources> = Vec::new();
    let mut taken = Sources::new();
    let mut marks = Some(marks);
    let mut known: Option<BTreeSet<String>> = None;
    for (i, &(first, bbox)) in rows.iter().enumerate() {
        let Some(mark) = marker(&first.text) else { continue };
        let em = lanes::scale(first, &bbox);
        let is_above = |c: &BBox| {
            geom::height(c) >= 8.0 * em
                && geom::width(c) >= 0.2 * page[0]
                && (0.8 * em..=12.0 * em).contains(&(bbox[1] - c[3]))
                && geom::overlap_x(&bbox, c) >= 0.6
        };
        if taken.contains(&first.source) || bbox[1] < 0.7 * page[1] || !charts.iter().any(is_above) || is_bold(first) {
            continue;
        }
        if let Some(marks) = marks.take() {
            known = Some(marks());
        }
        if !known.as_ref().is_some_and(|known| known.contains(&mark)) {
            continue;
        }
        let mut number = number_of(Some(&mark)).unwrap_or(0);
        let mut members = vec![(first, bbox)];
        for &row in &rows[i + 1..] {
            let (line, b) = row;
            if geom::overlap_x(&bbox, &b) < 0.3 {
                continue;
            }
            if !(0.85 * em..=1.15 * em).contains(&lanes::scale(line, &b))
                || line.font != first.font
                || (b[0] - bbox[0]).abs() > 0.4 * em
                || lanes::row_gap(members[members.len() - 1], row) > 1.5 * em
            {
                break;
            }
            if let Some(next) = marker(&line.text) {
                if number_of(Some(&next)) != Some(number + 1) {
                    break;
                }
                groups.push(sources(&members));
                members.clear();
                number += 1;
            }
            members.push(row);
        }
        groups.push(sources(&members));
        taken = groups.iter().flatten().copied().collect();
    }
    groups
}

/// Numbered notes in smaller type below the text, without a rule.
fn without_rule(rows: &[Row], [width, height]: Size) -> Vec<Sources> {
    let start = re!(r"^\s*(\d{1,3})[.)]\s+\S");
    let mut marks: Option<BTreeSet<String>> = None;
    let mut groups: Vec<Sources> = Vec::new();
    let mut taken = Sources::new();
    for (i, &(first, bbox)) in rows.iter().enumerate() {
        if taken.contains(&first.source) || bbox[1] < 0.7 * height || is_bold(first) {
            continue;
        }
        let Some(mark) = start.captures(&first.text).and_then(|c| Some(c.get(1)?.as_str().to_string())) else {
            continue;
        };
        let own = lanes::scale(first, &bbox);
        let is_above = |(_, b): &&Row| {
            geom::center_y(b) <= geom::center_y(&bbox) - 0.5 * own
                && geom::width(b) >= 0.25 * width
                && geom::overlap_x(b, &bbox) >= 0.3
        };
        let above: Vec<&Row> = rows[..i].iter().filter(is_above).collect();
        if above.len() < 3 {
            continue;
        }
        let em = geom::median(above.iter().map(|row| lanes::row_scale(**row)));
        let Some(nearest) = geom::first_max(above.iter().copied(), |(_, b)| geom::center_y(b)) else { continue };
        let gap = lanes::row_gap(*nearest, (first, bbox));
        let left = geom::median(above.iter().map(|(_, b)| b[0]));
        let is_small = own <= 0.9 * em && gap >= 0.75 * em;
        let is_wide =
            geom::width(&bbox) >= 0.65 * width && own <= 1.25 * em && gap >= 2.0 * em && left - bbox[0] >= 0.5 * em;
        let mut is_known = || {
            let lines = || rows.iter().map(|(line, _)| *line).collect::<Vec<&Line>>();
            marks.get_or_insert_with(|| note_marks(&lines())).contains(&mark)
        };
        if !is_small && !(is_wide && is_known()) {
            continue;
        }
        let mut members = vec![(first, bbox)];
        for &row in &rows[i + 1..] {
            let (line, b) = row;
            if b[1] < bbox[1] || geom::overlap_x(&bbox, &b) < 0.3 {
                continue;
            }
            let scale = lanes::scale(line, &b);
            let gap = lanes::row_gap(members[members.len() - 1], row);
            let is_footer = b[1] >= 0.92 * height
                && geom::width(&b) <= 0.55 * geom::width(&bbox)
                && scale <= 0.95 * own
                && gap >= 0.25 * own;
            if start.is_match(&line.text)
                || scale > 1.15 * own
                || gap > 1.5 * own
                || !(bbox[0] - 0.4 * own..=bbox[0] + 2.0 * own).contains(&b[0])
                || is_footer
            {
                break;
            }
            members.push(row);
        }
        let group = sources(&members);
        taken.extend(&group);
        groups.push(group);
    }
    groups
}

/// The height of the small letters without the font's margins.
fn letter_height(line: &Line) -> Option<f64> {
    let letters = line.chars.iter().filter(|c| c.single().is_some_and(|c| c.is_ascii_lowercase()));
    let heights: Vec<f64> = letters.filter_map(|c| geom::coerce(c.tight?)).map(|b| geom::height(&b)).collect();
    (heights.len() >= 6).then(|| geom::median(heights))
}

/// Finds the notes below one rule.
struct Finder<'a> {
    rows: &'a NoteRows,
    page: Size,
    /// The usual height of the page's rows.
    em: f64,
    rule: BBox,
    /// The top of the next long rule.
    barrier: Option<f64>,
}

impl Finder<'_> {
    /// The notes in one column that is `reach` wide.
    fn find(&self, lane: &Lane, reach: f64) -> Sources {
        self.members(lane, reach).map_or_else(Sources::new, |rows| sources(&rows))
    }

    fn members(&self, lane: &Lane, reach: f64) -> Option<Vec<Row<'_>>> {
        let rule = &self.rule;
        let [page_width, page_height] = self.page;
        let mut rows: Vec<Row> = lane.items.iter().map(|item| self.rows.row(item)).collect();
        rows.sort_by(|a, b| geom::by_top(&a.1, &b.1).then(a.0.source.cmp(&b.0.source)));
        let is_caption = |row: &Row| {
            row.0.starts_caption && row.1[1] >= rule[1] && row.1[1] <= rule[3] + 3.0 * lanes::row_scale(*row)
        };
        if rows.is_empty() || rows.iter().any(is_caption) {
            return None;
        }
        let width = lane.width().max(0.1).max(reach);
        let em = geom::median(rows.iter().map(|row| lanes::row_scale(*row)));
        let page_em = em.max(self.em);
        let own = geom::width(rule).max(0.0);
        let is_very_short = own < (4.0 * em).max(0.04 * page_width);
        if is_very_short && own < (2.0 * em).max(0.08 * width) {
            return None;
        }

        // The rule begins where the column does, or a note's number.
        let is_flush = (rule[0] - lane.left).abs() <= (2.0 * em).max(0.04 * width) || self.has_number(&rows, width, em);
        let is_outdented = rule[0] < lane.left && lane.left - rule[0] <= 2.25 * em;
        let center = geom::center_y(rule);
        let is_centered = !lane.is_span
            && center >= 0.7 * page_height
            && (0.35 * width..=0.7 * width).contains(&own)
            && (geom::center_x(rule) - 0.5 * (lane.left + lane.right)).abs() <= 0.08 * width;
        if !is_flush && !is_outdented && !is_centered {
            return None;
        }
        let is_short = center >= (if is_very_short { 0.55 } else { 0.7 }) * page_height && own <= 0.65 * width;
        let is_wide = center >= 0.55 * page_height
            && !lane.is_span
            && (0.65 * width..=1.05 * width).contains(&own)
            && (rule[2] - lane.right).abs() <= (2.0 * em).max(0.05 * width);
        if !is_short && !is_wide && !is_centered {
            return None;
        }

        let first = self.first(&rows, em)?;
        let above = &rows[..first];
        let is_struck = |(_, b): &Row| b[1] < center && center < b[3] && geom::overlap_x(b, rule) >= 0.5;
        if is_short && above.iter().any(is_struck)
            || is_very_short && !self.is_small_note(&rows, first, em, is_flush)
            || is_wide && !self.is_wide_note(&rows, first, em)
        {
            return None;
        }

        let limit = largest_gap(em, page_height);
        let mut members = vec![rows[first]];
        for row in &rows[first + 1..] {
            if geom::overlap_x(&members[0].1, &row.1) < 0.5 {
                continue;
            }
            if self.barrier.is_some_and(|y| row.1[1] >= y) || lanes::row_gap(members[members.len() - 1], *row) > limit {
                break;
            }
            members.push(*row);
        }
        let covers = |b: &BBox| (rule[2].min(b[2]) - rule[0].max(b[0])).max(0.0);
        if is_outdented
            && !is_flush
            && (members.len() < 2
                || lanes::row_scale(members[0]) > 0.9 * page_em
                || covers(&members[0].1) / own.max(0.1) < 0.8)
        {
            return None;
        }
        if is_centered {
            let is_close = |(_, b): &Row| {
                b[1] < rule[1] && covers(b) >= 0.2 * own.min(geom::width(b).max(0.1)) && b[3] > rule[1] - 0.75 * page_em
            };
            let height = geom::median(members.iter().map(|row| lanes::row_scale(*row)));
            if above.iter().any(is_close) || members.len() < 2 || height > 0.9 * page_em {
                return None;
            }
        }
        Some(members)
    }

    /// The first row below the rule, if it is close.
    fn first(&self, rows: &[Row], em: f64) -> Option<usize> {
        let rule = &self.rule;
        let is_below = |(_, b): &Row| {
            rule[2].min(b[2]) > rule[0].max(b[0]) && geom::width(b) >= 2.0 * em && b[1] - rule[3] >= -0.5 * em
        };
        let first = rows.iter().position(is_below)?;
        let top = rows[first].1[1];
        let limit = (3.0 * em).max(0.035 * self.page[1]);
        (self.barrier.is_none_or(|y| top < y) && top - rule[3] <= limit).then_some(first)
    }

    /// Whether a number with a note beside it stands below the rule's left end.
    fn has_number(&self, rows: &[Row], width: f64, em: f64) -> bool {
        let rule = &self.rule;
        let is_body = |(_, b): &&Row| b[3] <= rule[1] && geom::width(b) >= 0.35 * width;
        let body: Vec<f64> = rows.iter().filter(is_body).map(|row| lanes::row_scale(*row)).collect();
        let mut usual = em.max(self.em);
        if body.len() >= 3 {
            usual = usual.max(geom::median(body));
        }
        rows.iter().enumerate().any(|(i, (line, b))| {
            line.note_marker.is_some()
                && (b[0] - rule[0]).abs() <= 0.5 * em
                && (0.0..=3.0 * em).contains(&(b[1] - rule[3]))
                && geom::width(b) <= 1.25 * em
                && rows.iter().enumerate().any(|(j, (body, o))| {
                    i != j
                        && o[0] >= b[2]
                        && o[0] - b[2] <= 2.0 * em
                        && geom::width(o) >= 4.0 * em
                        && geom::overlap_y(b, o) >= 0.6
                        && lanes::scale(body, o) <= 0.9 * usual
                })
        })
    }

    /// Whether a mark stands left of the first row.
    fn has_mark(&self, rows: &[Row], first: &BBox, em: f64, slack: f64, reach: f64, level: f64) -> bool {
        rows.iter().any(|(_, b)| {
            geom::width(b) <= 1.5 * em
                && (b[0] - self.rule[0]).abs() <= slack
                && (0.0..=reach).contains(&(first[0] - b[2]))
                && geom::overlap_y(b, first) >= level
        })
    }

    /// What a very short rule needs: a smaller note with a mark, away from the
    /// text above.
    fn is_small_note(&self, rows: &[Row], first: usize, em: f64, is_flush: bool) -> bool {
        let rule = &self.rule;
        let (line, bbox) = rows[first];
        let above: Vec<&Row> = rows[..first].iter().filter(|(_, b)| b[1] < rule[1]).collect();
        let height = geom::median(above.iter().map(|row| lanes::row_scale(**row))).max(self.em);
        let has_mark = line.starts_footnote || self.has_mark(rows, &bbox, em, 0.5 * em, 1.5 * em, 0.6);
        let has_slot = (em..=2.25 * em).contains(&(bbox[0] - rule[0]));
        is_flush
            && (has_mark || has_slot)
            && height > 0.0
            && lanes::scale(line, &bbox) <= 0.9 * height
            && above.iter().all(|(_, b)| b[3] <= rule[1] - 0.25 * height && bbox[1] - b[3] >= 0.75 * height)
    }

    /// What a rule as wide as the column needs: a smaller note, or one with a
    /// hanging number.
    fn is_wide_note(&self, rows: &[Row], first: usize, em: f64) -> bool {
        let rule = &self.rule;
        let (line, bbox) = rows[first];
        let is_above = |(_, b): &&Row| b[3] <= rule[1] + 0.5 * em;
        let body: Vec<f64> = rows.iter().filter(is_above).map(|row| lanes::row_scale(*row)).collect();
        if body.len() < 3 {
            return false;
        }
        let usual = geom::median(body).max(self.em);
        let height = lanes::scale(line, &bbox);
        if height <= 0.95 * usual {
            return true;
        }
        let above: Vec<Row> = rows[..first].iter().filter(|(_, b)| b[3] <= rule[1]).copied().collect();
        let is_next = |b: &&BBox| (bbox[1] + 0.5 * em..=bbox[3] + 3.0 * em).contains(&b[1]);
        let next: Vec<&BBox> = rows[first + 1..].iter().map(|(_, b)| b).filter(is_next).collect();
        let left = if next.is_empty() { bbox[0] } else { geom::median(next.iter().map(|b| b[0])) };
        let prefix = &line.source_bbox;
        let has_prefix = geom::width(prefix) <= 1.5 * em
            && (prefix[0] - rule[0]).abs() <= em
            && (0.5 * em..=2.0 * em).contains(&(left - prefix[2]));
        let is_hanging = geom::width(rule) >= 0.7 * self.page[0]
            && geom::center_y(rule) >= 0.75 * self.page[1]
            && !is_bold(line)
            && height <= 1.25 * usual
            && (has_prefix || self.has_mark(rows, &bbox, em, em, 2.0 * em, 0.8))
            && next.iter().filter(|b| (b[0] - left).abs() <= 0.3 * em).count() >= 2
            && above.iter().all(|(_, b)| bbox[1] - b[3] >= 0.75 * usual);
        is_hanging || self.has_smaller_letters(line, &above, usual)
    }

    /// Whether the letters of a note in one line are smaller than those of the
    /// text, though the font has the same height.
    fn has_smaller_letters(&self, line: &Line, above: &[Row], em: f64) -> bool {
        let rule = &self.rule;
        let b = &line.bbox;
        let Some(start) = re!(r"^\s*\d{1,3}[.)]\s+").find(&line.text) else { return false };
        if geom::width(rule) < 0.7 * self.page[0]
            || geom::center_y(rule) < 0.8 * self.page[1]
            || is_bold(line)
            || (b[0] - rule[0]).abs() > em
            || geom::width(b) > 0.7 * geom::width(rule)
            || above.len() < 3
            || above.iter().any(|(_, o)| b[1] - o[3] < 0.75 * em)
        {
            return false;
        }
        let letters: Vec<Option<BBox>> =
            line.chars.iter().filter(|c| c.has_text()).map(|c| geom::coerce(c.tight?)).collect();
        let count = pyext::strip(&line.text[start]).chars().count();
        let Some(Some(next)) = letters.get(count) else { return false };
        let Some(mark) = letters[..count].iter().copied().collect::<Option<Vec<BBox>>>() else { return false };
        let Some(mark) = geom::hull(&mark) else { return false };
        let body: Vec<f64> = above.iter().filter_map(|(line, _)| letter_height(line)).collect();
        geom::width(&mark) <= 1.5 * em
            && next[0] - mark[2] >= 0.5 * em
            && body.len() >= 3
            && letter_height(line).is_some_and(|own| own <= 0.85 * geom::median(body))
    }
}

/// What the page's own figures, notes and text at the side are.
pub fn classify_page(page: &mut Page) {
    super::classify_asides(&mut page.lines, &page.ids, page.size);
    classify_page_images(page, None);
    let images = page.images();
    let around = Around { images: &images, tables: &page.tables, rules: &page.rules, size: page.size };
    let found = classify(&mut page.lines, &page.ids, around, &[]);
    page.footnotes.extend(found);
}

/// Notes below images. `body` is the usual height of text, if it is known.
pub fn classify_page_images(page: &mut Page, body: Option<f64>) {
    let images = page.images();
    let around = Around { images: &images, tables: &page.tables, rules: &page.rules, size: page.size };
    classify_below_images(&mut page.lines, &page.ids, around, body);
}

//! Formulas that stand by themselves: the port of `formulas.py`.

mod anchors;
mod bands;
mod fractions;
mod inline;
mod peers;
pub mod text;
pub mod vectors;

use std::collections::{BTreeMap, BTreeSet, HashSet};

use pyext::re;

pub use bands::derivation_rows;
pub use inline::{restore_fractions, restore_number_spacing, restore_sentences};
pub use peers::{absorb_nested, order_numbers, reconcile, restore_calculations};

use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::lanes;
use crate::lines;
use crate::merging;
use crate::model::{Id, Item, Kind, Line, Lines, Row, Rule, local_rules};
use anchors::Column;

const PAGE_MARGIN: f64 = 0.05;

/// The block of a formula with the sources of its lines.
#[derive(Clone, Debug)]
pub struct Equation {
    pub block: Block,
    pub members: Vec<i64>,
    /// It was found again among all lines of the page.
    is_whole: bool,
}

impl Equation {
    fn core(&self) -> BBox {
        self.block.core()
    }

    /// Takes in lines whose text has been added already.
    fn take(&mut self, lines: &[&Line], claimed: &mut BTreeSet<i64>) {
        self.block.retain(lines);
        self.members.extend(lines.iter().map(|l| l.source));
        claimed.extend(lines.iter().map(|l| l.source));
    }

    fn holds(&self, source: i64) -> bool {
        self.members.contains(&source)
    }
}

/// The ink of a line, to cut a formula's box to it.
#[derive(Clone, Debug)]
pub struct CropInk {
    text: String,
    ink: BBox,
    /// Its brackets have boxes much larger than what is drawn.
    is_inflated: bool,
}

/// A condition such as "otherwise" and the branch that it belongs to.
#[derive(Clone, Debug, PartialEq)]
pub struct Condition {
    pub brace: i64,
    pub branch: i64,
    /// The end of the branch's text.
    pub tail: String,
}

/// What a page has besides the lines in which formulas are looked for.
#[derive(Clone, Copy)]
pub struct Page<'a> {
    pub size: Size,
    pub tables: &'a [BBox],
    pub visuals: &'a [BBox],
    pub rules: &'a [Rule],
    pub crop_ink: &'a BTreeMap<i64, CropInk>,
    pub conditions: &'a BTreeMap<i64, Condition>,
    /// Rows that end a proof with a mark, by the sources of their parts.
    pub last_rows: &'a [(BTreeSet<i64>, Line)],
}

impl Page<'_> {
    fn obstacles(&self) -> Vec<BBox> {
        self.tables.iter().chain(self.visuals).copied().collect()
    }
}

/// What is asked of the texts of a page again and again.
struct Facts {
    words: HashSet<Id>,
    operators: HashSet<Id>,
    /// Lines with words that math does not have.
    prose: HashSet<Id>,
}

impl Facts {
    fn new(lines: &Lines, ids: &[Id]) -> Self {
        let select = |test: &dyn Fn(&Line) -> bool| ids.iter().copied().filter(|id| test(&lines[*id])).collect();
        Self {
            words: select(&|l| text::has_words(&l.text)),
            operators: select(&|l| text::has_operator(&l.text)),
            prose: select(&text::is_prose_line),
        }
    }
}

fn is_in_margin(b: &BBox, height: f64) -> bool {
    b[3] <= PAGE_MARGIN * height || b[1] >= height - PAGE_MARGIN * height
}

pub(crate) fn center_gap(a: &BBox, b: &BBox) -> f64 {
    (geom::center_y(a) - geom::center_y(b)).abs()
}

/// Whether a formula that takes the place of the `replaced` ones would cover
/// others that these do not cover. `by_growth` counts what it covers anew.
fn collides<'a>(
    bounds: &BBox,
    replaced: &[BBox],
    others: impl IntoIterator<Item = &'a Block>,
    least: f64,
    by_growth: bool,
) -> bool {
    others.into_iter().any(|other| {
        let b = other.core();
        if by_growth
            && other.kind == Kind::Equation
            && geom::intersects(bounds, &b)
            && !replaced.iter().any(|part| geom::intersects(part, &b))
        {
            return true;
        }
        if geom::share_of_smaller(bounds, &b) < least {
            return false;
        }
        let is_apart = |part: &BBox| geom::share_of_smaller(part, &b) < least;
        if replaced.iter().all(is_apart) {
            return true;
        }
        if by_growth && replaced.iter().any(is_apart) {
            let before = pyext::pysum(replaced.iter().map(|part| geom::share_in(&b, part)));
            let added = geom::share_in(&b, bounds) - before;
            return added * geom::area(&b) >= least * geom::area(bounds).min(geom::area(&b));
        }
        false
    })
}

/// Whether the number stands so far right of the formula that it is a part of
/// its own.
fn is_sidecar((anchor, a): Row, rows: &[Row], em: f64) -> bool {
    let body = rows.iter().filter(|(line, _)| line.source != anchor.source).map(|(_, b)| b);
    let Some(body) = geom::hull(body) else { return false };
    let whole = geom::union(&body, &a);
    let em = em.max(0.1);
    a[0] >= body[2]
        && a[2] >= whole[2] - (0.1 * em).max(0.5)
        && geom::width(&a).max(0.0) <= 2.0 * em
        && a[0] - body[2] > (2.5 * em).max(0.08 * geom::width(&whole).max(0.1))
}

/// Makes the block of a formula, row by row. `anchor` is the line whose text
/// may end with the number.
pub fn block_of(members: &[Row], size: Size, angle: i32, anchor: Option<i64>) -> Option<Block> {
    let is_anchor = |line: &Line| anchor == Some(line.source);
    let number = members.iter().find(|(l, _)| is_anchor(l)).and_then(|(l, _)| text::split_number(&l.text));
    let em = if members.is_empty() { 1.0 } else { geom::median(members.iter().map(|row| lanes::row_scale(*row))) };
    let mut sorted = members.to_vec();
    sorted.sort_by(|(a, x), (b, y)| {
        let order = geom::order(geom::center_y(x), geom::center_y(y)).then(geom::order(x[0], y[0]));
        order.then(a.source.cmp(&b.source))
    });
    let mut rows: Vec<Vec<Row>> = Vec::new();
    for member in sorted {
        let is_same = |row: &&mut Vec<Row>| {
            let center = geom::median(row.iter().map(|(_, b)| geom::center_y(b)));
            (geom::center_y(&member.1) - center).abs() <= (0.35 * em).max(1.5)
        };
        match rows.last_mut().filter(is_same) {
            Some(row) => row.push(member),
            None => rows.push(vec![member]),
        }
    }
    // A number that is not in the last row goes to the end.
    let mut last = None;
    let cut: Line;
    let count = rows.len();
    if let Some(row) = rows.iter_mut().take(count.saturating_sub(1)).find(|row| row.iter().any(|(l, _)| is_anchor(l)))
        && let Some(found) = row.iter().find(|(l, _)| is_anchor(l)).copied()
    {
        if let Some((prefix, marker)) = text::split_number(&found.0.text) {
            last = Some(marker);
            if prefix.is_empty() {
                row.retain(|(l, _)| !is_anchor(l));
            } else {
                cut = Line { text: prefix.to_string(), ..found.0.clone() };
                row.iter_mut().filter(|(l, _)| is_anchor(l)).for_each(|(l, _)| *l = &cut);
            }
        } else if is_sidecar(found, members, em) {
            row.retain(|(l, _)| !is_anchor(l));
            last = Some(pyext::strip(&found.0.text));
        }
    }
    let mut texts: Vec<String> =
        rows.iter().filter(|row| !row.is_empty()).map(|row| merging::join_row(row, size)).collect();
    texts.extend(last.map(String::from));
    texts.retain(|text| !text.is_empty());
    let mut content = lines::sanitize(&texts.join("\n"), true);
    if let Some((_, marker)) = number
        && let Some(formula) = pyext::rstrip(&content).strip_suffix(marker)
        && let Some(tagged) = text::tagged(pyext::rstrip(formula), marker)
    {
        content = tagged;
    }
    if pyext::strip(&content).is_empty() {
        return None;
    }
    let lines: Vec<&Line> = members.iter().map(|(line, _)| *line).collect();
    let mut block = Block::new(Kind::Equation, geom::hull(lines.iter().map(|l| &l.bbox))?, angle, content);
    block.tight = lanes::ink_hull(&lines, size);
    block.retain(&lines);
    Some(block)
}

fn equation(lines: &Lines, items: &[Item], size: Size, angle: i32, anchor: Option<i64>) -> Option<Equation> {
    let rows: Vec<Row> = items.iter().map(|item| lines.row(item)).collect();
    let block = block_of(&rows, size, angle, anchor)?;
    Some(Equation { block, members: rows.iter().map(|(l, _)| l.source).collect(), is_whole: false })
}

/// The lines with these sources and their ink.
fn inked(lines: &Lines, ids: &[Id], sources: impl Fn(i64) -> bool) -> Vec<Item> {
    ids.iter().filter(|id| sources(lines[**id].source)).map(|id| (*id, lines[*id].ink_or_box())).collect()
}

/// The ink of the page's lines, if brackets in some have much too large boxes.
pub fn crop_ink(lines: &[&Line]) -> BTreeMap<i64, CropInk> {
    let is_inflated = |line: &&&Line| {
        line.is_upright()
            && line.chars.iter().any(|c| {
                matches!(c.text.as_str(), "(" | ")" | "[" | "]" | "{" | "}")
                    && !c.is_generated
                    && c.tight
                        .and_then(geom::coerce)
                        .zip(c.loose.or(Some(c.bbox)).and_then(geom::coerce))
                        .is_some_and(|(tight, loose)| 2.0 * geom::height(&tight) <= geom::height(&loose))
            })
    };
    let inflated: BTreeSet<i64> = lines.iter().filter(is_inflated).map(|l| l.source).collect();
    if inflated.is_empty() {
        return BTreeMap::new();
    }
    let ink = |line: &&&Line| {
        let shown = line.chars.iter().filter(|c| c.has_text() && !c.is_generated);
        let boxes: Vec<BBox> = shown.map(|c| c.tight.and_then(geom::coerce)).collect::<Option<_>>()?;
        let ink = geom::hull(&boxes)?;
        Some((line.source, CropInk { text: line.text.clone(), ink, is_inflated: inflated.contains(&line.source) }))
    };
    lines.iter().filter(|l| l.is_upright()).filter_map(|l| ink(&l)).collect()
}

/// Cuts the box of a formula to its ink if it would cut a line of text.
fn tighten(equation: &mut Equation, lines: &Lines, items: &[Item], anchor: &Line, inks: &BTreeMap<i64, CropInk>) {
    let own = &equation.members;
    if !anchor.is_upright()
        || text::split_number(&anchor.text).is_some()
        || !own.iter().any(|source| inks.get(source).is_some_and(|ink| ink.is_inflated))
    {
        return;
    }
    let mut boxes = Vec::new();
    for (id, _) in items {
        let line = &lines[*id];
        let Some(ink) = inks.get(&line.source).filter(|ink| ink.text == line.text) else { return };
        if text::lone_number(&line.text).is_some() {
            return;
        }
        boxes.push(ink.ink);
    }
    let Some(ink) = geom::hull(&boxes) else { return };
    let old = equation.core();
    let (top, bottom) = (old[1].max(ink[1] - 0.75), old[3].min(ink[3] + 0.75));
    if !(old[1] <= top && top < bottom && bottom <= old[3]) {
        return;
    }
    let is_cut = |(source, ink): (&i64, &CropInk)| {
        let b = &ink.ink;
        let cut = (top.min(b[3]) - old[1].max(b[1])).max(old[3].min(b[3]) - bottom.max(b[1]));
        !own.contains(source)
            && old[2].min(b[2]) - old[0].max(b[0]) >= 0.15 * geom::width(&old)
            && cut >= 0.4 * geom::height(b)
            && text::has_words(&ink.text)
    };
    if inks.iter().any(is_cut) {
        equation.block.tight = Some([old[0], top, old[2], bottom]);
    }
}

/// Leaves out what introduces the formula or follows it as a heading.
fn without_prose_edges(lines: &Lines, items: Vec<Item>, anchor: Id, em: f64) -> Vec<Item> {
    use unicode_normalization::UnicodeNormalization;
    let normal = |text: &str| text.nfkc().collect::<String>();
    let ink = |item: &Item| lines[item.0].ink.unwrap_or(item.1);
    let math = items.iter().filter(|item| item.0 != anchor && normal(&lines[item.0].text).contains('='));
    let math: Vec<BBox> = math.map(ink).collect();
    let Some(axis) = geom::hull(&math) else { return items };
    let is_kept = |item: &Item| {
        let ink = ink(item);
        let text = normal(pyext::strip(&lines[item.0].text));
        let leads = text.ends_with(':') && ink[2] < axis[0] && ink[3] <= axis[1] - 0.6 * em;
        let is_heading =
            ink[1] >= axis[3] + 0.4 * em && re!(r"^\d{1,2}[^\w\s]\s*[\u3400-\u9fff]{2,12}\Z").is_match(&text);
        item.0 == anchor || ink[0] >= axis[0] - em || text::count_cjk(&text) == 0 || !(leads || is_heading)
    };
    items.into_iter().filter(is_kept).collect()
}

/// Conditions after a brace, such as "otherwise", with their branches.
pub fn conditions(lines: &[&Line]) -> BTreeMap<i64, Condition> {
    let lines: Vec<&Line> = lines.iter().copied().filter(|l| l.is_upright()).collect();
    let is_condition = |l: &&&Line| {
        let text = pyext::strip(&l.text);
        text.chars().count() <= 48 && re!(r"(?i)^(?:otherwise|else|if|for|where)(?:[.,]?|\s+.{1,42})\Z").is_match(text)
    };
    let mut found = BTreeMap::new();
    for word in lines.iter().filter(is_condition) {
        let Some([x, baseline]) = word.chars.iter().find(|c| c.has_text()).and_then(|c| c.origin) else { continue };
        let em = lanes::scale(word, &word.bbox);
        let is_peer = |other: &&&Line| {
            let shift = center_gap(&other.bbox, &word.bbox);
            !std::ptr::eq(**other, *word)
                && (other.bbox[0] - x).abs() <= 0.5 * em
                && 0.7 * em < shift
                && shift <= 4.0 * em
                && re!(r"^(?:if|for|where|else|otherwise)\b").is_match(pyext::strip(&other.text))
        };
        let peers: Vec<&&Line> = lines.iter().filter(is_peer).collect();
        if peers.is_empty() {
            continue;
        }
        let spans = |b: &BBox, y: f64| b[1] <= y && y <= b[3];
        let is_brace = |text: &str, b: &BBox| {
            let follows = |l: &&Line| {
                pyext::rstrip(&l.text).ends_with('=')
                    && (0.0..=1.5 * em).contains(&(b[0] - l.bbox[2]))
                    && spans(b, geom::center_y(&l.bbox))
            };
            matches!(text, "{" | "(" | "[" | "⎨" | "⎧")
                || geom::height(b) >= (2.2 * em).max(2.0 * geom::width(b)) && lines.iter().any(follows)
        };
        let mut braces: Vec<(i64, BBox)> = Vec::new();
        for line in lines.iter().filter(|l| l.bbox[0] < x) {
            for char in &line.chars {
                let Some(b) = char.tight else { continue };
                if geom::height(&b) >= 1.8 * em
                    && b[2] < x
                    && spans(&b, baseline)
                    && is_brace(&char.text, &b)
                    && peers.iter().any(|peer| spans(&b, geom::center_y(&peer.bbox)))
                {
                    braces.push((line.source, b));
                }
            }
        }
        braces.sort_by(|a, b| geom::order(-a.1[2], -b.1[2]));
        for (brace, b) in braces {
            let on_row = |origin: [f64; 2]| (origin[1] - baseline).abs() <= 0.15 * em && b[2] <= origin[0];
            let mut endings = Vec::new();
            for line in lines.iter().filter(|l| l.bbox[0] < x) {
                let commas = line.chars.iter().filter(|c| c.text == ",").filter_map(|c| c.origin);
                endings.extend(commas.filter(|o| on_row(*o) && o[0] < x).map(|o| (*line, o[0])));
            }
            let [(branch, end)] = endings[..] else { continue };
            let own = branch.chars.iter().filter(|c| c.origin.is_some_and(|o| on_row(o) && o[0] <= end));
            let tail: String = own.map(|c| c.text.as_str()).collect();
            let tail = pyext::strip(&tail);
            if tail.chars().count() >= 2 {
                found.insert(word.source, Condition { brace, branch: branch.source, tail: tail.to_string() });
                break;
            }
        }
    }
    found
}

/// Widens formulas by ink that has no usable text.
pub fn attach_ink(blocks: &mut [Block], inks: &[BBox]) {
    for ink in inks {
        let is_near = |b: &&mut Block| {
            b.kind == Kind::Equation
                && matches!(b.angle, 0 | 180)
                && geom::overlap_y(ink, &b.bbox) >= 0.8
                && geom::distance(ink, &b.bbox) <= 0.25 * geom::height(ink)
                && ink[1] >= b.bbox[1] - 2.0
                && ink[3] <= b.bbox[3] + 2.0
        };
        let mut near: Vec<&mut Block> = blocks.iter_mut().filter(is_near).collect();
        if let [block] = &mut near[..] {
            block.bbox = geom::union(&block.bbox, ink);
            block.tight = block.tight.map(|b| geom::union(&b, ink));
        }
    }
}

/// Finds the formulas among the lines, and returns them with the lines that
/// are left. Lines of text that were joined with a formula are new.
pub fn build(lines: &mut Lines, ids: &[Id], page: &Page) -> (Vec<Block>, Vec<Id>) {
    let facts = Facts::new(lines, ids);
    let mut finder = Finder { lines, ids, page, facts, found: Vec::new(), claimed: BTreeSet::new(), text: Vec::new() };
    finder.find_in_columns();
    finder.find_mixed();
    finder.find_detached();
    finder.release_inline();
    finder.find_beside_numbers();
    finder.attach_small_parts();
    finder.find_fraction_chains();
    finder.find_bands();
    finder.attach_domains();
    finder.attach_conditions();
    finder.attach_accents();
    finder.join_fragments();
    finder.release_last_rows();
    finder.release_to_text();
    let Finder { lines, ids, found, claimed, text, .. } = finder;
    let is_left = |id: &Id| {
        let line = &lines[*id];
        !claimed.contains(&line.source) && (!line.only_formula || line.in_formula_paragraph)
    };
    let mut rest: Vec<Id> = ids.iter().copied().filter(is_left).collect();
    rest.extend(text);
    (found.into_iter().map(|equation| equation.block).collect(), rest)
}

struct Finder<'a> {
    lines: &'a mut Lines,
    ids: &'a [Id],
    page: &'a Page<'a>,
    facts: Facts,
    found: Vec<Equation>,
    claimed: BTreeSet<i64>,
    /// Lines of text made of parts of formulas.
    text: Vec<Id>,
}

impl Finder<'_> {
    fn free(&self) -> Vec<Id> {
        self.ids.iter().copied().filter(|id| !self.claimed.contains(&self.lines[*id].source)).collect()
    }

    fn add(&mut self, equation: Option<Equation>) {
        if let Some(equation) = equation {
            self.claimed.extend(&equation.members);
            self.found.push(equation);
        }
    }

    /// Whether the box collides with formulas but the ones at `own`.
    fn collides(&self, bounds: &BBox, own: &[usize], least: f64, by_growth: bool) -> bool {
        let replaced: Vec<BBox> = own.iter().map(|i| self.found[*i].core()).collect();
        let others = self.found.iter().enumerate().filter(|(i, _)| !own.contains(i)).map(|(_, e)| &e.block);
        collides(bounds, &replaced, others, least, by_growth)
    }

    fn remove(&mut self, places: &[usize]) {
        let mut i = 0;
        self.found.retain(|_| {
            i += 1;
            !places.contains(&(i - 1))
        });
    }

    fn find_in_columns(&mut self) {
        let size = self.page.size;
        for (items, anchor) in anchors::split_rows(self.lines, self.ids, self.page.tables, size) {
            let angle = self.lines[items[0].0].angle;
            self.add(equation(self.lines, &items, size, angle, Some(anchor)));
        }
        let angles: BTreeSet<i32> = self.ids.iter().map(|id| self.lines[*id].angle).collect();
        for angle in angles {
            let own: Vec<Id> = self.free().into_iter().filter(|id| self.lines[*id].angle == angle).collect();
            if own.len() < 2 {
                continue;
            }
            let items = self.lines.items(&own, size);
            let em = geom::median(items.iter().map(|item| lanes::row_scale(self.lines.row(item))));
            let width = geom::upright_size(size, angle)[0];
            let rules = local_rules(self.page.rules, size, angle);
            let rules: Vec<BBox> = rules.iter().filter(|r| r.is_horizontal).map(|r| r.bbox).collect();
            for mut lane in lanes::infer(self.lines, &items, width, em, true).into_iter().filter(|l| !l.is_span) {
                lane.items
                    .sort_by(|a, b| geom::by_top(&a.1, &b.1).then(self.lines[a.0].source.cmp(&self.lines[b.0].source)));
                self.find_in_lane(lane, angle, em, &rules);
            }
        }
    }

    fn find_in_lane(&mut self, mut lane: lanes::Lane, angle: i32, em: f64, rules: &[BBox]) {
        let (size, tables) = (self.page.size, self.page.tables);
        let height = geom::upright_size(size, angle)[1];
        let font = anchors::body_font(self.lines, &lane, em);
        let column = Column { lines: &*self.lines, lane: &lane, em, font: font.as_ref() };
        let mut found = Vec::new();
        for item in lane.items.iter().filter(|item| column.is_numbered_line(item)) {
            let members = column.with_neighbors(item, &self.claimed, tables);
            if let Some(new) = equation(self.lines, &members, size, angle, Some(self.lines[item.0].source)) {
                self.claimed.extend(&new.members);
                found.push(new);
            }
        }
        lane.items.retain(|item| !self.claimed.contains(&self.lines[item.0].source));
        let column = Column { lines: &*self.lines, lane: &lane, em, font: font.as_ref() };
        for item in &lane.items {
            if is_in_margin(&item.1, height) || !column.is_plain_formula(item) {
                continue;
            }
            let line = &self.lines[item.0];
            let content = lines::sanitize(&line.text, false);
            let content = pyext::strip(&content);
            if content.is_empty() {
                continue;
            }
            let mut block = Block::new(Kind::Equation, line.bbox, angle, content.to_string());
            block.tight = lanes::ink_box(line, size);
            found.push(Equation { block, members: vec![line.source], is_whole: false });
            self.claimed.insert(line.source);
        }
        lane.items.retain(|item| !self.claimed.contains(&self.lines[item.0].source));
        self.found.extend(found);
        if lane.items.len() < 2 {
            return;
        }
        let column = Column { lines: &*self.lines, lane: &lane, em, font: font.as_ref() };
        let anchors = column.anchors();
        let centers: Vec<f64> = anchors.iter().map(|a| geom::center_y(&a.item.1)).collect();
        let (Some(top), Some(bottom)) =
            (geom::smallest(lane.items.iter().map(|(_, b)| b[1])), geom::largest(lane.items.iter().map(|(_, b)| b[3])))
        else {
            return;
        };
        let mut in_text: Vec<Id> = Vec::new();
        let mut joined: Vec<Line> = Vec::new();
        for (i, anchor) in anchors.iter().enumerate() {
            let line = &self.lines[anchor.item.0];
            if self.claimed.contains(&line.source) || line.reference_start.is_some() {
                continue;
            }
            let from = if i > 0 { top.max((centers[i - 1] + centers[i]) / 2.0) } else { top };
            let to = centers.get(i + 1).map_or(bottom, |next| bottom.min((centers[i] + next) / 2.0));
            let mut members = column.grow(anchor, (from, to), &self.claimed, tables);
            let is_number = angle == 0 && text::lone_number(&line.text).is_some();
            if is_number && pyext::strip(&line.text).chars().any(pyext::is_space) {
                members = between_prose(self.lines, members, &line.ink_or_box());
            }
            if is_number {
                members = without_prose_edges(self.lines, members, anchor.item.0, em);
            }
            let is_fraction = column.is_numbered_fraction(&members, rules);
            if !is_fraction && column.has_left_prose(&members) {
                in_text.extend(members.iter().map(|item| item.0));
                if column.has_split_prose(&members) {
                    let rows: Vec<Row> = members.iter().map(|item| self.lines.row(item)).collect();
                    joined.push(inline::joined_paragraph(&rows, size, em));
                    self.claimed.extend(rows.iter().map(|(l, _)| l.source));
                }
                continue;
            }
            let width = lane.width().max(0.1);
            let is_wide = |item: &&Item| anchors::is_wide_member(line, &self.lines[item.0], &item.1, width);
            if members.len() < 2
                || members.len() == 2
                    && geom::overlap_y(&members[0].1, &members[1].1) < 0.2
                    && !members.iter().filter(|item| item.0 != anchor.item.0).any(|item| is_wide(&item))
            {
                continue;
            }
            let Some(whole) = geom::hull(members.iter().map(|(_, b)| b)) else { continue };
            let is_chinese = |item: &Item| re!(r"^[\u3400-\u9fff\s]+\Z").is_match(&self.lines[item.0].text);
            if members.iter().all(is_chinese) && !rules.iter().any(|r| geom::intersects(r, &whole))
                || is_in_margin(&whole, height)
            {
                continue;
            }
            let Some(mut new) = equation(self.lines, &members, size, angle, Some(line.source)) else { continue };
            if !self.page.crop_ink.is_empty() {
                tighten(&mut new, self.lines, &members, line, self.page.crop_ink);
            }
            if angle == 0 && !is_fraction && self.encloses_text(&new, em) {
                continue;
            }
            self.claimed.extend(&new.members);
            self.found.push(new);
        }
        for id in in_text {
            self.lines[id].in_formula_paragraph = true;
        }
        self.text.extend(self.lines.extend(joined));
    }

    /// Whether several rows of other lines are inside the box.
    fn encloses_text(&self, new: &Equation, em: f64) -> bool {
        let core = new.core();
        if geom::height(&core) <= 3.0 * em {
            return false;
        }
        let is_inside = |id: &&Id| {
            let line = &self.lines[**id];
            let ink = line.ink_or_box();
            line.is_upright()
                && !new.holds(line.source)
                && geom::width(&ink) >= 3.0 * em
                && geom::share_in(&ink, &core) >= 0.8
        };
        let inside: Vec<BBox> = self.ids.iter().filter(is_inside).map(|id| self.lines[*id].ink_or_box()).collect();
        inside
            .iter()
            .enumerate()
            .any(|(i, a)| inside[i + 1..].iter().any(|b| center_gap(a, b) > 2.0 * em && geom::overlap_x(a, b) >= 0.45))
    }

    /// Gives formulas inside lines of text back to these.
    fn release_inline(&mut self) {
        let mut kept = Vec::new();
        for mut equation in std::mem::take(&mut self.found) {
            let hosts = self.hosts(&equation);
            if hosts.is_empty() || text::has_tag(&equation.block.content) {
                kept.push(equation);
                continue;
            }
            if equation.members.len() > 1
                && let Some((source, display)) = self.display_above(&equation, &hosts)
            {
                equation.members.retain(|member| *member != source);
                kept.extend(display);
            }
            for source in &equation.members {
                self.claimed.remove(source);
            }
            let inks: Vec<BBox> = hosts.iter().map(|id| self.lines[*id].ink_or_box()).collect();
            let lefts = || hosts.iter().map(|id| self.lines[*id].bbox[0]);
            let first = &self.lines[hosts[0]];
            let is_row = geom::largest(inks.iter().map(|b| b[1])) < geom::smallest(inks.iter().map(|b| b[3]));
            let are_aligned = geom::largest(lefts())
                .zip(geom::smallest(lefts()))
                .is_some_and(|(right, left)| right - left <= lanes::scale(first, &first.bbox));
            let own: Vec<Id> =
                self.ids.iter().copied().filter(|id| equation.members.contains(&self.lines[*id].source)).collect();
            let crosses = !is_row
                && are_aligned
                && own.iter().any(|id| {
                    let ink = self.lines[*id].ink_or_box();
                    inks.iter().all(|host| geom::overlap_y(&ink, host) >= 0.5)
                });
            for id in own {
                let line = &mut self.lines[id];
                line.in_formula_paragraph = !crosses;
                line.only_formula = false;
                line.is_compact_formula = false;
            }
        }
        self.found = kept;
    }

    /// Lines of text beside a formula.
    fn hosts(&self, equation: &Equation) -> Vec<Id> {
        let core = equation.core();
        let own = &equation.members;
        let is_host = |id: &Id| {
            let line = &self.lines[*id];
            let Some(ink) = line.ink.filter(|ink| geom::overlap_y(&core, ink) >= 0.25) else { return false };
            let _ = ink;
            line.angle == equation.block.angle
                && self.facts.words.contains(id)
                && !own.contains(&line.source)
                && !self.claimed.contains(&line.source)
                && geom::gap_x(&core, &line.bbox) <= 3.0 * lanes::scale(line, &line.bbox)
                && !self
                    .page
                    .conditions
                    .get(&line.source)
                    .is_some_and(|c| own.contains(&c.brace) && own.contains(&c.branch))
                && !re!(r"(?i)^(?:and|or|where|which implies)\Z").is_match(pyext::strip(&line.text))
        };
        let mut hosts: Vec<Id> = self.ids.iter().copied().filter(is_host).collect();
        if !hosts.is_empty() && own.len() > 1 {
            // Text below a label such as "(a)" is not beside the formula.
            let label = re!(r"^(?:[−－-]?\d+\s+)?[(（][A-Za-zＡ-Ｚａ-ｚ]{1,3}[)）]\Z");
            let is_label = |l: &&Line| own.contains(&l.source) && label.is_match(pyext::strip(&l.text));
            let labels = self.ids.iter().map(|id| &self.lines[*id]).filter(is_label);
            let labels: Vec<BBox> = labels.map(|l| l.ink_or_box()).collect();
            let is_below = |id: &Id| {
                let top = self.lines[*id].ink_or_box()[1];
                labels.iter().any(|b| b[3] < top && (core[0]..=core[2]).contains(&geom::center_x(b)))
            };
            hosts.retain(|id| !is_below(id));
        }
        hosts
    }

    /// The first line of a formula if only the rest stands inside the text.
    fn display_above(&self, equation: &Equation, hosts: &[Id]) -> Option<(i64, Option<Equation>)> {
        use unicode_normalization::UnicodeNormalization;
        let members = inked(self.lines, self.ids, |source| equation.holds(source));
        let top = geom::smallest(hosts.iter().map(|id| self.lines[*id].ink_or_box()[1]))?;
        let (upper, ink) = geom::first_min(members.iter().copied(), |(_, b)| b[1])?;
        let line = &self.lines[upper];
        if !line.text.nfkc().any(|c| c == '=') || ink[3] >= top - 0.5 * lanes::scale(line, &line.bbox) {
            return None;
        }
        let rest = geom::hull(members.iter().filter(|(id, _)| *id != upper).map(|(_, b)| b))?;
        let is_between = hosts.iter().any(|id| self.lines[*id].bbox[2] <= rest[0] + 2.0)
            && hosts.iter().any(|id| self.lines[*id].bbox[0] >= rest[2] - 2.0);
        if ink[3] >= rest[1] || !is_between {
            return None;
        }
        let display = self::equation(self.lines, &[(upper, ink)], self.page.size, line.angle, Some(line.source));
        display.is_some().then_some((line.source, display))
    }

    /// Adds short parts close to a formula.
    fn attach_small_parts(&mut self) {
        let scales = self.ids.iter().map(|id| lanes::scale(&self.lines[*id], &self.lines[*id].bbox));
        let em = if self.ids.is_empty() { 10.0 } else { geom::median(scales) };
        for i in 0..self.found.len() {
            let core = self.found[i].core();
            for id in self.ids {
                let line = &self.lines[*id];
                let Some(ink) = line.ink.filter(|_| !self.claimed.contains(&line.source)) else { continue };
                let text = pyext::strip(&line.text);
                let length = text.chars().count();
                if length > 20
                    || self.facts.words.contains(id)
                    || length > 2 && !self.facts.operators.contains(id)
                    || !(core[0]..=core[2]).contains(&geom::center_x(&ink))
                    || geom::distance(&core, &ink) > 0.7 * em
                {
                    continue;
                }
                let is_beside = |other: &Id| {
                    let other_line = &self.lines[*other];
                    let b = other_line.ink_or_box();
                    other_line.source != line.source
                        && self.facts.words.contains(other)
                        && geom::overlap_y(&ink, &b) >= 0.4
                        && geom::distance(&ink, &b) <= em
                };
                if self.ids.iter().any(is_beside) {
                    continue;
                }
                let wider = geom::union(&core, &ink);
                if self.found[i].is_whole && self.collides(&wider, &[i], 0.25, false) {
                    continue;
                }
                let equation = &mut self.found[i];
                equation.block.bbox = geom::union(&equation.block.bbox, &line.bbox);
                equation.block.tight = Some(wider);
                equation.block.content += "\n";
                equation.block.content += text;
                equation.take(&[line], &mut self.claimed);
            }
        }
    }

    /// Adds conditions such as "otherwise" to their branches.
    fn attach_conditions(&mut self) {
        for id in self.ids {
            let line = &self.lines[*id];
            let Some(condition) = self.page.conditions.get(&line.source) else { continue };
            if self.claimed.contains(&line.source) {
                continue;
            }
            let mut i = 0;
            while i < self.found.len() {
                let line = &self.lines[*id];
                let equation = &self.found[i];
                if !equation.holds(condition.brace)
                    || !equation.holds(condition.branch)
                    || equation.block.content.matches(&condition.tail).count() != 1
                {
                    i += 1;
                    continue;
                }
                let bounds = geom::union(&equation.core(), &line.ink_or_box());
                if self.collides(&bounds, &[i], 0.01, true) {
                    let Some(place) = self.claim_branch(i, *id, &condition.tail, &bounds) else {
                        i += 1;
                        continue;
                    };
                    i = place;
                }
                let line = &self.lines[*id];
                let equation = &mut self.found[i];
                let Some((before, after)) = equation.block.content.split_once(&condition.tail) else { break };
                let is_joined = after.chars().next().is_none_or(pyext::is_space) || after.starts_with(r"\tag{");
                let separator = if is_joined { "" } else { "\n" };
                let text = pyext::strip(&line.text);
                equation.block.content = format!("{before}{} {text}{separator}{after}", condition.tail);
                equation.block.bbox = geom::union(&equation.block.bbox, &line.bbox);
                equation.block.tight = equation.block.tight.map(|b| geom::union(&b, &line.ink_or_box()));
                equation.take(&[line], &mut self.claimed);
                break;
            }
        }
    }

    /// Takes a condition of the branch above "otherwise" into the formula and
    /// returns the formula's new place.
    fn claim_branch(&mut self, owner: usize, lower: Id, tail: &str, bounds: &BBox) -> Option<usize> {
        let line = &self.lines[lower];
        let word = pyext::strip(&line.text).trim_end_matches(['.', ',']).to_lowercase();
        let content = &self.found[owner].block.content;
        let (before, after) = content.split_once(tail)?;
        if !matches!(word.as_str(), "otherwise" | "else") || before.matches(',').count() != 1 {
            return None;
        }
        let em = lanes::scale(line, &line.bbox);
        let below = line.ink_or_box();
        let is_peer = |i: &usize| {
            let peer = &self.found[*i];
            *i != owner
                && peer.members.len() == 1
                && re!(r"(?i)^(?:if|for|where)\s+[^,;\n]+\Z").is_match(pyext::strip(&peer.block.content))
                && geom::intersects(bounds, &peer.core())
        };
        let peers: Vec<usize> = (0..self.found.len()).filter(is_peer).collect();
        let [peer] = peers[..] else { return None };
        let b = self.found[peer].core();
        let gap = below[1] - b[3];
        if (b[0] - below[0]).abs() > 0.5 * em || gap <= 0.0 || gap > 2.0 * em {
            return None;
        }
        let is_comma = |id: &Id| {
            let line = &self.lines[*id];
            let ink = line.ink_or_box();
            self.found[owner].holds(line.source)
                && pyext::strip(&line.text) == ","
                && ink[2] <= b[0]
                && center_gap(&ink, &b) <= 0.5 * em
        };
        let union = geom::union(bounds, &b);
        if !self.ids.iter().any(is_comma) || self.collides(&union, &[owner, peer], 0.01, true) {
            return None;
        }
        let condition = pyext::strip(&self.found[peer].block.content);
        let content = format!("{}{tail}{after}", before.replacen(',', &format!(", {condition}"), 1));
        let taken = self.found.remove(peer);
        let owner = if peer < owner { owner - 1 } else { owner };
        let equation = &mut self.found[owner];
        equation.block.content = content;
        equation.block.bbox = geom::union(&equation.block.bbox, &taken.block.bbox);
        equation.block.tight = Some(union);
        equation.block.join_glyphs(&taken.block);
        equation.members.extend(taken.members);
        Some(owner)
    }

    /// Adds accents over digits that lie inside a formula.
    fn attach_accents(&mut self) {
        let is_digits = |l: &Line| {
            let text = pyext::strip(&l.text);
            pyext::all(text, pyext::is_decimal)
        };
        let lines = &*self.lines;
        let digits: BTreeMap<i64, BBox> = self
            .ids
            .iter()
            .map(|id| &lines[*id])
            .filter(|l| is_digits(l))
            .map(|l| (l.source, l.ink_or_box()))
            .collect();
        for id in self.ids {
            let line = &self.lines[*id];
            let Some(ink) = line.ink.filter(|_| line.is_upright() && line.in_formula_paragraph) else { continue };
            let height = geom::height(&ink);
            if self.claimed.contains(&line.source)
                || height <= 0.0
                || height >= 0.25 * geom::width(&ink) && geom::height(&line.bbox) < 2.0 * height
            {
                continue;
            }
            let is_owner = |i: &usize| {
                let equation = &self.found[*i];
                let Some(core) = equation.block.tight.filter(|_| equation.block.angle == 0) else { return false };
                let is_below = |digit: &BBox| {
                    geom::overlap_x(&ink, digit) >= 0.7
                        && geom::distance(&ink, digit) <= 0.4 * geom::height(digit)
                        && geom::height(&core) <= 3.0 * geom::height(digit)
                };
                equation.members.len() > 1
                    && geom::width(&ink) <= 1.5 * geom::height(&core)
                    && geom::share_in(&ink, &core) >= 0.8
                    && equation.members.iter().filter_map(|source| digits.get(source)).any(is_below)
            };
            let owners: Vec<usize> = (0..self.found.len()).filter(is_owner).collect();
            let [i] = owners[..] else { continue };
            let bounds = geom::union(&ink, &self.found[i].core());
            if self.collides(&bounds, &[i], 0.01, true) {
                continue;
            }
            let equation = &mut self.found[i];
            equation.block.bbox = geom::union(&equation.block.bbox, &line.bbox);
            equation.block.tight = Some(bounds);
            equation.block.content = text::join(&equation.block.content, &line.text, false);
            equation.take(&[line], &mut self.claimed);
        }
    }

    /// Joins two formulas that begin at the same corner and follow each other
    /// in the file.
    fn join_fragments(&mut self) {
        let is_candidate = |e: &Equation| {
            e.block.angle == 0 && e.members.len() >= 3 && e.block.tight.is_some() && !text::has_tag(&e.block.content)
        };
        let mut places: Vec<Option<usize>> =
            (0..self.found.len()).filter(|i| is_candidate(&self.found[*i])).map(Some).collect();
        for a in 0..places.len() {
            for b in a + 1..places.len() {
                let (Some(first), Some(second)) = (places[a], places[b]) else { continue };
                let area = |i: usize| geom::area(&self.found[i].core());
                let (inner, outer) = if area(second) < area(first) { (second, first) } else { (first, second) };
                let (x, y) = (self.found[inner].core(), self.found[outer].core());
                if (x[0] - y[0]).abs().max((x[1] - y[1]).abs()) > 1.0 || x[2] + 1.0 >= y[2] || x[3] + 1.0 >= y[3] {
                    continue;
                }
                let left: BTreeSet<i64> = self.found[inner].members.iter().copied().collect();
                let right: BTreeSet<i64> = self.found[outer].members.iter().copied().collect();
                let all = &left | &right;
                let (Some(low), Some(high)) = (all.first(), all.last()) else { continue };
                if !left.is_disjoint(&right) || high - low + 1 != all.len() as i64 {
                    continue;
                }
                let members = inked(self.lines, self.ids, |source| all.contains(&source));
                if members.len() != all.len() || members.iter().any(|(id, _)| self.facts.words.contains(id)) {
                    continue;
                }
                let Some(joined) = equation(self.lines, &members, self.page.size, 0, None) else { continue };
                self.found[outer] = joined;
                self.found.remove(inner);
                (places[a], places[b]) = (None, None);
                for place in places.iter_mut().flatten().filter(|place| **place > inner) {
                    *place -= 1;
                }
            }
        }
    }

    /// Keeps rows that end a proof whole.
    fn release_last_rows(&mut self) {
        let size = self.page.size;
        for (sources, host) in self.page.last_rows {
            let place = |source: &i64| self.ids.iter().copied().rfind(|id| self.lines[*id].source == *source);
            if !sources.iter().all(|source| place(source).is_some()) {
                continue;
            }
            let (affected, kept) = std::mem::take(&mut self.found)
                .into_iter()
                .partition::<Vec<_>, _>(|e| e.members.iter().any(|source| sources.contains(source)));
            self.found = kept;
            if affected.is_empty() {
                continue;
            }
            let mut prefix: Vec<Id> = Vec::new();
            for old in affected {
                let rest: Vec<Id> =
                    old.members.iter().filter(|source| !sources.contains(source)).filter_map(place).collect();
                let is_before = |id: &Id| {
                    let b = &self.lines[*id].bbox;
                    b[2] <= host.bbox[0] + host.height && geom::overlap_y(b, &host.bbox) >= 0.45
                };
                if rest.is_empty() {
                    continue;
                }
                if rest.iter().all(is_before) {
                    prefix.extend(rest);
                    continue;
                }
                let items: Vec<Item> = rest.iter().map(|id| (*id, self.lines[*id].ink_or_box())).collect();
                self.found.extend(equation(self.lines, &items, size, old.block.angle, None));
            }
            let is_other = |id: &Id| !sources.contains(&self.lines[*id].source);
            self.text.retain(is_other);
            let mut line = host.clone();
            if !prefix.is_empty() {
                let mut members: Vec<Row> =
                    prefix.iter().map(|id| (&self.lines[*id], self.lines[*id].ink_or_box())).collect();
                members.push((host, host.ink_or_box()));
                line = merging::join_cluster(&members, size, host.height, false);
                line.ends_paragraph = true;
                line.in_formula_paragraph = true;
            }
            self.claimed.extend(sources);
            self.text.push(self.lines.push(line));
        }
    }
}

/// Keeps the parts between the nearest lines of text above and below.
fn between_prose(lines: &Lines, members: Vec<Item>, anchor: &BBox) -> Vec<Item> {
    let prose: Vec<BBox> =
        members.iter().filter(|(id, _)| text::has_solid_prose(&lines[*id].text)).map(|(_, b)| *b).collect();
    let top = geom::largest(prose.iter().map(|b| b[3]).filter(|y| *y < anchor[1]));
    let bottom = geom::smallest(prose.iter().map(|b| b[1]).filter(|y| *y > anchor[3]));
    match (top, bottom) {
        (Some(top), Some(bottom)) => {
            members.into_iter().filter(|(_, b)| (top..=bottom).contains(&geom::center_y(b))).collect()
        }
        _ => members,
    }
}

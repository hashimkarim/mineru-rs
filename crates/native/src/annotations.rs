//! Finds the captions and notes of figures, tables and code: the port of
//! `visual_annotations.py` and `annotation_bands.py`.

mod bands;
mod notes;

use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};

use pyext::re;
use unicode_normalization::UnicodeNormalization;

pub use bands::recover_bands;

use crate::block::Block;
use crate::captions::{self, is_caption};
use crate::geom::{self, BBox, Size};
use crate::model::Kind;
use crate::order;

const CHART: &str = r"(?i)\b(?:graph|chart|plot)\b";

/// Whether a text is a note or names a source.
pub fn is_note(text: &str) -> bool {
    let text: String = text.nfkc().collect();
    let text = pyext::strip(&text);
    captions::is_note(text)
        || re!(r"(?is)^[A-Za-z][A-Za-z0-9 -]{0,30}\s*=\s*\S.+?\s+Source(?:s)?\s*:\s*\S").is_match(text)
        || re!(r"^\(?[A-Z][A-Za-z’'-]+\s+(?:(?:and|&)\s+[A-Z][A-Za-z’'-]+\s+|et\s+al\.?\s+)?[12]\d{3}\)?\.?\Z")
            .is_match(text)
        || re!(r"(?i)^(?:table|figure)\s+(?:adapted|reprinted|reproduced)\s+from\s+\S").is_match(text)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Side {
    Above,
    Below,
    Left,
    Right,
}

/// What a caption can belong to: a figure, a table, code, or several figures.
#[derive(Clone, Debug)]
struct Owner {
    members: Vec<usize>,
    angle: i32,
    bbox: BBox,
    is_numeric_grid: bool,
}

/// How a caption or note stands to its owner.
#[derive(Clone, Copy, Debug)]
struct Relation {
    /// The index of the owner.
    owner: usize,
    side: Side,
    /// The distance in heights of a line.
    gap: f64,
    projection: f64,
    coverage: f64,
    offset: f64,
}

impl Relation {
    fn certain(owner: usize, side: Side) -> Self {
        Self { owner, side, gap: 0.0, projection: 1.0, coverage: 1.0, offset: 0.0 }
    }

    fn compare(&self, other: &Self) -> Ordering {
        geom::order(self.gap, other.gap)
            .then(geom::order(other.coverage, self.coverage))
            .then(geom::order(other.projection, self.projection))
            .then(geom::order(self.offset, other.offset))
    }
}

/// Values by the index of a block, in the order in which they were found.
#[derive(Clone, Debug)]
struct Found<T>(Vec<(usize, T)>);

impl<T: Copy> Found<T> {
    fn get(&self, index: usize) -> Option<T> {
        self.0.iter().find(|(other, _)| *other == index).map(|(_, value)| *value)
    }

    fn set(&mut self, index: usize, value: T) {
        match self.0.iter_mut().find(|(other, _)| *other == index) {
            Some((_, known)) => *known = value,
            None => self.0.push((index, value)),
        }
    }
}

fn local(block: &Block, size: Size) -> BBox {
    geom::upright(&block.bbox, size, block.angle)
}

/// The usual height of the lines of a block.
fn row_height(block: &Block, size: Size) -> f64 {
    if !block.heights.is_empty() {
        return geom::median(block.heights.iter().copied());
    }
    (geom::height(&local(block, size)) / block.local_lines.len().max(1) as f64).max(1.0)
}

/// The topmost line of a block, turned upright.
fn first_row(block: &Block, size: Size) -> BBox {
    block.local_lines.iter().copied().min_by(geom::by_top).unwrap_or_else(|| local(block, size))
}

/// How much of a caption and of its owner lie over each other along one axis,
/// how much of the caption does, and how far their middles are apart.
fn projection(note: &BBox, owner: &BBox, is_across: bool, margin: f64) -> (f64, f64, f64) {
    let i = usize::from(!is_across);
    let ((start, end), (left, right)) = ((note[i], note[i + 2]), (owner[i], owner[i + 2]));
    let common = (end.min(right + margin) - start.max(left - margin)).max(0.0);
    let length = (end - start).max(0.1);
    let whole = (right + margin - (left - margin)).max(0.1);
    let offset = ((start + end) / 2.0 - (left + right) / 2.0).abs() / length.max(right - left).max(0.1);
    (common / length.min(whole), common / length, offset)
}

/// How a note stands on one side of an owner, if it is near enough.
fn relation_on(index: usize, owner: &BBox, note: &BBox, em: f64, side: Side, reach: f64) -> Option<Relation> {
    let is_across = matches!(side, Side::Above | Side::Below);
    let center = if is_across { geom::center_y } else { geom::center_x };
    let (fits, gap) = match side {
        Side::Above => (center(note) <= center(owner), owner[1] - note[3]),
        Side::Below => (center(note) >= center(owner), note[1] - owner[3]),
        Side::Left => (center(note) <= center(owner), owner[0] - note[2]),
        Side::Right => (center(note) >= center(owner), note[0] - owner[2]),
    };
    if !fits || gap.max(0.0) > reach * em || (-gap).max(0.0) > em {
        return None;
    }
    let gap = gap.max(0.0);
    let (projection, coverage, offset) = projection(note, owner, is_across, em);
    let is_centered = is_across && offset <= 0.08 && projection >= 0.95;
    let is_inset = is_across && geom::width(owner) >= 1.5 * geom::width(note) && gap <= 2.0 * em && coverage >= 0.5;
    (projection >= if is_inset { 0.5 } else { 0.8 } && (coverage >= 0.65 || is_centered)).then_some(Relation {
        owner: index,
        side,
        gap: gap / em,
        projection,
        coverage,
        offset,
    })
}

/// The best way in which a note can stand to an owner.
fn best_relation(index: usize, owner: &BBox, note: &BBox, em: f64, kind: Kind) -> Option<Relation> {
    let (sides, reach): (&[Side], f64) = if kind == Kind::Footnote {
        (&[Side::Below], 6.0)
    } else {
        (&[Side::Above, Side::Below, Side::Left, Side::Right], 4.0)
    };
    sides.iter().filter_map(|side| relation_on(index, owner, note, em, *side, reach)).min_by(Relation::compare)
}

/// A line in italics below a figure that no number marks as its caption.
fn is_plain_caption(blocks: &[Block], index: usize) -> bool {
    let (block, b) = (&blocks[index], &blocks[index].bbox);
    let words = |block: &Block| re!(r"[A-Za-z]+").count(&block.content);
    if block.angle != 0
        || block.fonts.is_empty()
        || block.fonts.iter().any(|font| font.flags & 64 == 0)
        || block.local_lines.len() != 1
        || !(4..=24).contains(&words(block))
    {
        return false;
    }
    let em = row_height(block, [0.0; 2]);
    let is_above = |image: &&Block| {
        let a = &image.bbox;
        image.kind == Kind::Image
            && geom::width(a) >= 10.0 * em
            && geom::height(a) >= 8.0 * em
            && (0.0..=0.75 * em).contains(&(b[1] - a[3]))
            && (b[0] - a[0]).abs() <= 0.75 * em
            && b[2] <= a[2] + 0.5 * em
    };
    if blocks.iter().filter(is_above).count() != 1 {
        return false;
    }
    let is_below = |(i, other): &(usize, &Block)| {
        *i != index
            && other.kind == Kind::Text
            && other.bbox[1] >= b[3]
            && (other.bbox[0] - b[0]).abs() <= em
            && words(other) >= 15
    };
    let next = geom::smallest(blocks.iter().enumerate().filter(is_below).map(|(_, other)| other.bbox[1]));
    next.is_some_and(|top| top - b[3] >= 1.5 * em)
}

/// The blocks that may be captions and notes.
fn candidates(blocks: &[Block]) -> Found<Kind> {
    let kind_of = |(i, block): (usize, &Block)| {
        let is_text = block.kind == Kind::Text;
        let kind = match block.kind {
            Kind::Caption | Kind::Footnote => block.kind,
            Kind::Text | Kind::ParagraphTitle if is_caption(&block.content) => Kind::Caption,
            Kind::Text if is_note(&block.content) => Kind::Footnote,
            _ if is_text && is_plain_caption(blocks, i) => Kind::Caption,
            _ => return None,
        };
        Some((i, kind))
    };
    let mut found = Found(blocks.iter().enumerate().filter_map(kind_of).collect::<Vec<_>>());
    for (anchor, kind) in found.0.clone() {
        let note = &blocks[anchor];
        if kind != Kind::Footnote || note.angle != 0 || !is_note(&note.content) {
            continue;
        }
        let (a, em) = (&note.bbox, row_height(note, [0.0; 2]));
        let is_above = |b: &BBox| {
            let margin = 0.25 * geom::width(b);
            (0.0..=6.0 * em).contains(&(a[1] - b[3])) && b[0] - margin <= a[0] && a[0] <= b[2]
        };
        let images = blocks.iter().filter(|b| b.kind == Kind::Image).map(|b| b.bbox).filter(is_above);
        let Some(image) = geom::first_max(images, |b| b[3]) else { continue };
        let mut lower = a[1];
        // Lines such as "NS = not significant" above the note.
        let is_between = |i: &usize| {
            let block = &blocks[*i];
            found.get(*i).is_none()
                && block.kind == Kind::Text
                && block.angle == 0
                && image[3] - 0.25 * em <= block.bbox[1]
                && block.bbox[3] <= lower + 0.25 * em
        };
        let mut above: Vec<usize> = (0..blocks.len()).filter(is_between).collect();
        above.sort_by(|i, j| geom::order(blocks[*j].bbox[3], blocks[*i].bbox[3]));
        for i in above {
            let (block, b) = (&blocks[i], &blocks[i].bbox);
            if lower - b[3] > 1.5 * em
                || (b[0] - a[0]).abs() > em
                || !re!(r"^[A-Za-z][A-Za-z0-9 -]{0,30}\s*(?:=|:)\s*\S").is_match(&block.content)
                || !(0.85 * em..=1.15 * em).contains(&row_height(block, [0.0; 2]))
                || b[2] > image[2] + 0.25 * geom::width(&image)
                || note.fonts_conflict(block)
                || is_caption(&block.content)
            {
                break;
            }
            found.set(i, Kind::Footnote);
            lower = b[1];
        }
    }
    found
}

/// Whether two figures are parts of one.
fn are_parts(a: &BBox, b: &BBox, em: f64) -> bool {
    let common = |i: usize| (a[i + 2].min(b[i + 2]) - a[i].max(b[i])).max(0.0);
    let (width, height) = (geom::width(a).min(geom::width(b)), geom::height(a).min(geom::height(b)));
    geom::gap_x(a, b) <= 2.0 * em && common(1) / height.max(0.1) >= 0.5
        || geom::gap_y(a, b) <= 2.0 * em && common(0) / width.max(0.1) >= 0.5
}

/// The figures, tables and code of a page, and groups of figures.
fn owners(blocks: &[Block], size: Size, em: f64) -> Vec<Owner> {
    let mut owners: Vec<Owner> = Vec::new();
    let mut images: BTreeMap<i32, Vec<usize>> = BTreeMap::new();
    let mut angles = Vec::new();
    for (i, block) in blocks.iter().enumerate() {
        if !matches!(block.kind, Kind::Image | Kind::Table | Kind::Code) {
            continue;
        }
        let (angle, bbox) = (block.angle, local(block, size));
        owners.push(Owner { members: vec![i], angle, bbox, is_numeric_grid: block.is_numeric_grid });
        if block.kind == Kind::Image {
            images.entry(angle).or_default().push(i);
            if !angles.contains(&angle) {
                angles.push(angle);
            }
        }
    }
    for angle in angles {
        let members = &images[&angle];
        let boxes: Vec<BBox> = members.iter().map(|i| local(&blocks[*i], size)).collect();
        for group in crate::merging::components(boxes.len(), |i, j| are_parts(&boxes[i], &boxes[j], em)) {
            if group.len() >= 2 {
                let bbox = geom::hull(group.iter().map(|i| &boxes[*i])).unwrap_or_default();
                let members = group.iter().map(|i| members[*i]).collect();
                owners.push(Owner { members, angle, bbox, is_numeric_grid: false });
            }
        }
    }
    owners
}

/// A page with its blocks, and what can own captions.
struct Scene<'a> {
    blocks: &'a [Block],
    size: Size,
    owners: Vec<Owner>,
}

impl Scene<'_> {
    fn is_single(&self, owner: &Owner, kind: Kind) -> bool {
        owner.members.len() == 1 && self.blocks[owner.members[0]].kind == kind
    }

    /// Two tables side by side, each with its own note, and one caption below.
    fn add_panels(&mut self, candidates: &mut Found<Kind>) {
        let (blocks, size) = (self.blocks, self.size);
        let tables: Vec<Owner> =
            self.owners.iter().filter(|owner| self.is_single(owner, Kind::Table)).cloned().collect();
        for (index, kind) in candidates.0.clone() {
            let caption = &blocks[index];
            if kind != Kind::Caption || !re!(r"(?i)^\s*tab(?:le)?[.\s0-9]").is_match(&caption.content) {
                continue;
            }
            let (c, em) = (local(caption, size), row_height(caption, size));
            let is_near = |owner: &&Owner| {
                let b = &owner.bbox;
                owner.angle == caption.angle
                    && (0.0..=4.0 * em).contains(&(c[1] - b[3]))
                    && c[0] - em <= b[0]
                    && b[2] <= c[2] + em
            };
            let mut near: Vec<&Owner> = tables.iter().filter(is_near).collect();
            near.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
            let [left, right] = near[..] else { continue };
            let (a, b) = (&left.bbox, &right.bbox);
            if (a[1] - b[1]).abs() > 0.5 * em
                || (a[3] - b[3]).abs() > 0.5 * em
                || !(0.0..=8.0 * em).contains(&(b[0] - a[2]))
                || !(0.7..=1.43).contains(&(geom::width(a) / geom::width(b).max(1e-6)))
            {
                continue;
            }
            let note_of = |owner: &Owner, form: &pyext::re::Re| {
                let b = &owner.bbox;
                let is_note = |i: &usize| {
                    let (block, n) = (&blocks[*i], local(&blocks[*i], size));
                    block.kind == Kind::Text
                        && block.angle == caption.angle
                        && form.is_match(&block.content)
                        && (0.0..=2.0 * em).contains(&(n[1] - b[3]))
                        && n[3] <= c[1] + 0.1 * em
                        && b[0] - 0.25 * em <= n[0]
                        && n[0] < n[2]
                        && n[2] <= b[2] + 0.25 * em
                        && (0.75 * em..=1.25 * em).contains(&row_height(block, size))
                };
                let notes: Vec<usize> = (0..blocks.len()).filter(is_note).collect();
                <[usize; 1]>::try_from(notes).ok().map(|[note]| note)
            };
            let first = note_of(left, re!(r"^\s*\(a\)\s+\S"));
            let Some(notes) = first.zip(note_of(right, re!(r"^\s*\(b\)\s+\S"))) else { continue };
            let panels = Owner {
                members: vec![left.members[0], right.members[0]],
                angle: caption.angle,
                bbox: geom::union(a, b),
                is_numeric_grid: false,
            };
            let Some(relation) = relation_on(self.owners.len(), &panels.bbox, &c, em, Side::Below, 4.0) else {
                continue;
            };
            let known: BTreeSet<usize> = candidates.0.iter().map(|(i, _)| *i).chain([notes.0, notes.1]).collect();
            self.owners.push(panels);
            if self.is_blocked(&relation, index, &c, em, &known) {
                self.owners.pop();
                continue;
            }
            candidates.set(notes.0, Kind::Caption);
            candidates.set(notes.1, Kind::Caption);
        }
    }

    /// Whether something stands between a note and its owner.
    fn is_blocked(&self, relation: &Relation, index: usize, note: &BBox, em: f64, known: &BTreeSet<usize>) -> bool {
        let owner = &self.owners[relation.owner];
        if relation.gap <= 0.0 {
            return false;
        }
        let b = &owner.bbox;
        let i = usize::from(!matches!(relation.side, Side::Above | Side::Below));
        let (start, end) = (note[i].max(b[i]) - 0.25 * em, note[i + 2].min(b[i + 2]) + 0.25 * em);
        let corridor = match relation.side {
            Side::Above => [start, note[3], end, b[1]],
            Side::Below => [start, b[3], end, note[1]],
            Side::Left => [note[2], start, b[0], end],
            Side::Right => [b[2], start, note[0], end],
        };
        corridor[2] > corridor[0]
            && corridor[3] > corridor[1]
            && self.blocks.iter().enumerate().any(|(i, block)| {
                i != index
                    && !owner.members.contains(&i)
                    && !known.contains(&i)
                    && block.angle == owner.angle
                    && geom::intersects(&local(block, self.size), &corridor)
            })
    }

    /// Whether a group of figures fits a note better than each of them.
    fn is_worth_grouping(&self, relation: &Relation, relations: &[Relation]) -> bool {
        let members = &self.owners[relation.owner].members;
        let single = relations.iter().filter(|other| {
            let own = &self.owners[other.owner].members;
            own.len() == 1 && other.side == relation.side && members.contains(&own[0])
        });
        members.len() < 2
            || geom::largest(single.map(|other| other.coverage)).is_none_or(|best| relation.coverage >= best + 0.15)
    }

    /// A caption that reaches beyond its figure.
    fn wide_caption(&self, note: &BBox, em: f64, angle: i32) -> Option<Relation> {
        let relation = |(i, owner): (usize, &Owner)| {
            let b = &owner.bbox;
            let (side, gap) =
                if note[3] <= b[1] { (Side::Above, b[1] - note[3]) } else { (Side::Below, note[1] - b[3]) };
            let (projection, coverage, offset) = projection(note, b, true, em);
            let margin = 0.45 * geom::width(b);
            (owner.angle == angle
                && self.is_single(owner, Kind::Image)
                && (0.0..=3.0 * em).contains(&gap)
                && projection >= 0.55
                && coverage >= 0.55
                && note[0] >= b[0] - margin
                && note[2] <= b[2] + margin)
                .then_some(Relation { owner: i, side, gap: gap / em, projection, coverage, offset })
        };
        let found: Vec<Relation> = self.owners.iter().enumerate().filter_map(relation).collect();
        <[Relation; 1]>::try_from(found).ok().map(|[relation]| relation)
    }

    /// What a caption or note belongs to.
    fn choose(&self, index: usize, kind: Kind, known: &BTreeSet<usize>) -> Option<Relation> {
        let (blocks, size) = (self.blocks, self.size);
        let block = &blocks[index];
        let (note, em) = (local(block, size), row_height(block, size));
        let same_angle = || self.owners.iter().enumerate().filter(|(_, owner)| owner.angle == block.angle);
        let mut relations: Vec<Relation> =
            same_angle().filter_map(|(i, owner)| best_relation(i, &owner.bbox, &note, em, kind)).collect();
        if kind == Kind::Caption && relations.is_empty() && is_caption(&block.content) {
            relations.extend(self.wide_caption(&note, em, block.angle));
        }
        if kind == Kind::Footnote {
            for (i, owner) in same_angle().filter(|(_, owner)| self.is_single(owner, Kind::Image)) {
                let b = &owner.bbox;
                let margin = 0.25 * geom::width(b);
                let is_near = (0.0..=6.0 * em).contains(&(note[1] - b[3]))
                    && b[0] - margin <= note[0]
                    && note[0] <= b[2]
                    && note[2] <= b[2] + margin;
                let has_caption = || {
                    known.iter().map(|i| &blocks[*i]).any(|other| {
                        is_caption(&other.content)
                            && other.angle == block.angle
                            && best_relation(i, b, &local(other, size), row_height(other, size), Kind::Caption)
                                .is_some()
                    })
                };
                if is_near && has_caption() {
                    relations.push(Relation { gap: (note[1] - b[3]) / em, ..Relation::certain(i, Side::Below) });
                }
            }
        }
        let is_fit = |relation: &&Relation| {
            self.is_worth_grouping(relation, &relations) && !self.is_blocked(relation, index, &note, em, known)
        };
        let mut fits: Vec<Relation> = relations.iter().filter(is_fit).copied().collect();
        if kind == Kind::Caption && re!(CHART).is_match(&block.content) {
            let is_grid = |relation: &Relation| self.owners[relation.owner].is_numeric_grid;
            let others: Vec<Relation> = fits.iter().filter(|r| !is_grid(r) && r.side == Side::Above).copied().collect();
            if !others.is_empty() && fits.iter().any(is_grid) {
                fits = others;
            }
        }
        fits.into_iter().min_by(|a, b| {
            let members = |relation: &Relation| &self.owners[relation.owner].members;
            let (first, second) = (members(a), members(b));
            a.compare(b).then(first.len().cmp(&second.len())).then_with(|| first.cmp(second))
        })
    }

    /// The other half of a caption that is set in two columns.
    fn other_half(
        &self,
        relation: &Relation,
        first: usize,
        second: usize,
        known: &BTreeSet<usize>,
    ) -> Option<Relation> {
        let (a, b, size) = (&self.blocks[first], &self.blocks[second], self.size);
        if !matches!(relation.side, Side::Above | Side::Below)
            || b.kind != Kind::Text
            || b.angle != self.owners[relation.owner].angle
            || !are_in_different_columns(a, b)
        {
            return None;
        }
        let (height, other) = (row_height(a, size), row_height(b, size));
        let shift = (first_row(a, size)[1] - first_row(b, size)[1]).abs();
        if !(0.85..=1.15).contains(&(other / height))
            || !a.shares_font(b)
            || shift > 0.25 * geom::median([height, other])
        {
            return None;
        }
        let known = known.iter().copied().chain([second]).collect();
        self.choose(second, Kind::Caption, &known)
            .filter(|found| found.owner == relation.owner && found.side == relation.side)
    }

    fn other_halves(&self, candidates: &Found<Kind>, assigned: &Found<Relation>) -> Vec<(usize, Relation)> {
        let known: BTreeSet<usize> = candidates.0.iter().map(|(i, _)| *i).collect();
        let mut proposals: BTreeMap<usize, Vec<Relation>> = BTreeMap::new();
        let mut order = Vec::new();
        for (anchor, relation) in &assigned.0 {
            if candidates.get(*anchor) != Some(Kind::Caption) {
                continue;
            }
            let halves = (0..self.blocks.len()).filter(|i| !known.contains(i));
            let halves: Vec<(usize, Relation)> =
                halves.filter_map(|i| Some((i, self.other_half(relation, *anchor, i, &known)?))).collect();
            if let [(i, relation)] = halves[..] {
                proposals.entry(i).or_default().push(relation);
                order.push(i);
            }
        }
        let single = order.into_iter().filter(|i| proposals[i].len() == 1);
        single.map(|i| (i, proposals[&i][0])).collect()
    }

    /// Captions in a second language next to one that has an owner.
    fn translations(&self, candidates: &Found<Kind>, assigned: &Found<Relation>) -> Vec<(usize, Relation)> {
        let (blocks, size) = (self.blocks, self.size);
        let known: Vec<(usize, Relation)> =
            assigned.0.iter().filter(|(i, _)| candidates.get(*i) == Some(Kind::Caption)).copied().collect();
        let translation = |(i, kind): &(usize, Kind)| {
            if *kind != Kind::Caption || assigned.get(*i).is_some() {
                return None;
            }
            let block = &blocks[*i];
            let number = captions::number(&block.content)?;
            let b = local(block, size);
            let gap = |a: &BBox| (b[1] - a[3]).max(a[1] - b[3]).max(0.0);
            let is_near = |(j, _): &&(usize, Relation)| {
                let (other, a) = (&blocks[*j], local(&blocks[*j], size));
                captions::number(&other.content).as_ref() == Some(&number)
                    && other.angle == block.angle
                    && gap(&a) <= 1.5 * row_height(block, size).max(row_height(other, size))
                    && geom::overlap_x(&b, &a) >= 0.35
            };
            let nearest = known.iter().filter(is_near).min_by(|(i, _), (j, _)| {
                let distance = |i: usize| gap(&local(&blocks[i], size));
                geom::order(distance(*i), distance(*j)).then(i.cmp(j))
            })?;
            Some((*i, nearest.1))
        };
        candidates.0.iter().filter_map(translation).collect()
    }

    /// Captions whose owner is known from earlier steps.
    fn bind_known(&self, candidates: &Found<Kind>, assigned: &mut Found<Relation>) -> Vec<(usize, BBox)> {
        let (blocks, size) = (self.blocks, self.size);
        let singles = || self.owners.iter().enumerate().filter(|(_, owner)| owner.members.len() == 1);
        let rows: Vec<(usize, &BBox, bool)> = singles()
            .flat_map(|(i, owner)| {
                blocks[owner.members[0]].caption_rows.iter().map(move |(row, above)| (i, row, *above))
            })
            .collect();
        let mut bound = Vec::new();
        for (index, kind) in &candidates.0 {
            let block = &blocks[*index];
            let numbered = singles()
                .find(|(_, owner)| block.note_of.is_some() && blocks[owner.members[0]].number == block.note_of);
            let mut owner = numbered.map(|(i, _)| i);
            let mut side = None;
            if *kind == Kind::Caption {
                let row = first_row(block, size);
                let is_same = |(i, known, _): &&(usize, &BBox, bool)| {
                    self.owners[*i].angle == block.angle && is_same_row(known, &row)
                };
                let found: BTreeSet<(usize, bool)> =
                    rows.iter().filter(is_same).map(|(i, _, above)| (*i, *above)).collect();
                if found.len() == 1
                    && let Some((i, above)) = found.first()
                {
                    owner = Some(*i);
                    side = Some(if *above { Side::Above } else { Side::Below });
                    bound.push((*index, blocks[self.owners[*i].members[0]].bbox));
                }
            }
            let Some(owner) = owner else { continue };
            let is_grid = |i: usize| self.owners[i].is_numeric_grid;
            if *kind == Kind::Caption
                && is_grid(owner)
                && assigned.get(*index).is_some_and(|known| !is_grid(known.owner))
                && re!(CHART).is_match(&block.content)
            {
                continue;
            }
            let is_above = block.bbox[3] <= blocks[self.owners[owner].members[0]].bbox[1];
            let side = side.unwrap_or(if is_above { Side::Above } else { Side::Below });
            assigned.set(*index, Relation::certain(owner, side));
        }
        bound
    }
}

/// Whether both stand in columns, and not in the same.
fn are_in_different_columns(a: &Block, b: &Block) -> bool {
    a.column().zip(b.column()).is_some_and(|(a, b)| a.1 <= b.0 || b.1 <= a.0)
}

fn is_same_row(known: &BBox, row: &BBox) -> bool {
    geom::overlap_x(known, row) >= 0.85
        && geom::overlap_y(known, row) >= 0.85
        && (geom::center_y(known) - geom::center_y(row)).abs() <= 0.45 * geom::height(known).max(geom::height(row))
}

/// Orders captions by their rows, where halves in two columns form one.
fn by_rows(mut ids: Vec<usize>, blocks: &[Block], size: Size, sides: &BTreeMap<usize, Side>) -> Vec<usize> {
    let row_of = |i: &usize| first_row(&blocks[*i], size);
    ids.sort_by(|i, j| geom::by_top(&row_of(i), &row_of(j)).then(i.cmp(j)));
    let mut rows: Vec<Vec<usize>> = Vec::new();
    for i in ids {
        let (top, height) = (row_of(&i)[1], row_height(&blocks[i], size));
        let is_in = |row: &&mut Vec<usize>| {
            let em = geom::median([geom::median(row.iter().map(|j| row_height(&blocks[*j], size))), height]);
            matches!(sides[&i], Side::Above | Side::Below)
                && row.iter().all(|j| sides[j] == sides[&i] && are_in_different_columns(&blocks[*j], &blocks[i]))
                && (top - geom::median(row.iter().map(|j| row_of(j)[1]))).abs() <= 0.25 * em
        };
        match rows.last_mut().filter(is_in) {
            Some(row) => row.push(i),
            None => rows.push(vec![i]),
        }
    }
    let sorted = rows.into_iter().flat_map(|mut row| {
        row.sort_by(|i, j| {
            let (a, b) = (row_of(i), row_of(j));
            geom::order(a[0], b[0]).then(geom::order(a[1], b[1])).then(i.cmp(j))
        });
        row
    });
    sorted.collect()
}

fn note_place(blocks: &[Block], size: Size, i: usize) -> (f64, f64) {
    let block = &blocks[i];
    block.legend.unwrap_or_else(|| {
        let b = local(block, size);
        (b[1], b[0])
    })
}

/// Each figure or table with its captions and notes, in the order of reading.
fn regions(scene: &Scene, assigned: &Found<Relation>, kinds: &Found<Kind>) -> Vec<Vec<usize>> {
    let (blocks, size) = (scene.blocks, scene.size);
    let mut groups: Vec<(BTreeSet<usize>, BTreeMap<usize, Relation>)> = Vec::new();
    for (index, relation) in &assigned.0 {
        let mut members: BTreeSet<usize> = scene.owners[relation.owner].members.iter().copied().collect();
        let mut relations = BTreeMap::from([(*index, *relation)]);
        let own = members.clone();
        groups.retain(|(others, known)| {
            let is_other = others.is_disjoint(&own);
            if !is_other {
                members.extend(others);
                relations.extend(known);
            }
            is_other
        });
        groups.push((members, relations));
    }
    let region = |(members, relations): (BTreeSet<usize>, BTreeMap<usize, Relation>)| {
        let sides: BTreeMap<usize, Side> = relations.iter().map(|(i, relation)| (*i, relation.side)).collect();
        let captions = |is_first: bool| -> Vec<usize> {
            let fits = |side: &Side| matches!(side, Side::Above | Side::Left) == is_first;
            let own = sides.iter().filter(|(i, side)| kinds.get(**i) == Some(Kind::Caption) && fits(side));
            own.map(|(i, _)| *i).collect()
        };
        let mut trailing = captions(false);
        let mut notes: Vec<usize> =
            relations.keys().copied().filter(|i| kinds.get(*i) == Some(Kind::Footnote)).collect();
        notes.sort_by(|i, j| {
            let (a, b) = (note_place(blocks, size, *i), note_place(blocks, size, *j));
            geom::order(a.0, b.0).then(geom::order(a.1, b.1)).then(i.cmp(j))
        });
        let bodies: Vec<usize> = members.into_iter().collect();
        let angle = blocks[bodies[0]].angle;
        let boxes: Vec<BBox> = bodies.iter().map(|i| geom::upright(&blocks[*i].bbox, size, angle)).collect();
        let mut region = by_rows(captions(true), blocks, size, &sides);
        for body in order::sort_boxes(&boxes, None).into_iter().map(|i| bodies[i]) {
            region.push(body);
            if blocks[body].kind != Kind::Table {
                continue;
            }
            let is_own = |i: &usize| {
                scene.owners[relations[i].owner].members == [body]
                    && re!(r"^\s*\([a-z]\)\s+\S").is_match(&blocks[*i].content)
            };
            let (own, others) = trailing.iter().copied().partition::<Vec<usize>, _>(is_own);
            region.extend(by_rows(own, blocks, size, &sides));
            trailing = others;
        }
        region.extend(by_rows(trailing, blocks, size, &sides));
        region.extend(notes);
        region
    };
    groups.into_iter().map(region).collect()
}

/// Finds what the captions and notes of a page belong to. Gives the indices
/// of the blocks of each figure or table with its captions and notes.
pub fn bind(blocks: &mut Vec<Block>, size: Size) -> Vec<Vec<usize>> {
    let mut kinds = candidates(blocks);
    if kinds.0.is_empty() {
        return Vec::new();
    }
    let em = geom::median(kinds.0.iter().map(|(i, _)| row_height(&blocks[*i], size)));
    let owners = owners(blocks, size, em);
    if owners.is_empty() {
        return Vec::new();
    }
    let mut scene = Scene { blocks, size, owners };
    scene.add_panels(&mut kinds);
    let known: BTreeSet<usize> = kinds.0.iter().map(|(i, _)| *i).collect();
    let choose = |(i, kind): &(usize, Kind)| Some((*i, scene.choose(*i, *kind, &known)?));
    let mut assigned = Found(kinds.0.iter().filter_map(choose).collect::<Vec<_>>());
    let mut bound = scene.bind_known(&kinds, &mut assigned);
    for (i, relation) in scene.translations(&kinds, &assigned) {
        assigned.set(i, relation);
    }
    for (i, relation) in scene.other_halves(&kinds, &assigned) {
        kinds.set(i, Kind::Caption);
        assigned.set(i, relation);
    }
    let owners = scene.owners;
    let used = notes::join_continuations(blocks, &owners, &kinds, &assigned, size);
    let has_grid = owners.iter().any(|owner| owner.is_numeric_grid);
    for (i, relation) in &assigned.0 {
        let owner = &owners[relation.owner];
        if kinds.get(*i) == Some(Kind::Caption)
            && owner.members.len() == 1
            && !owner.is_numeric_grid
            && has_grid
            && re!(CHART).is_match(&blocks[*i].content)
        {
            bound.push((*i, blocks[owner.members[0]].bbox));
        }
    }
    for (i, bbox) in bound {
        blocks[i].owner = Some(bbox);
    }
    for (i, _) in &assigned.0 {
        blocks[*i].kind = kinds.get(*i).unwrap_or(blocks[*i].kind);
    }
    let mut regions = regions(&Scene { blocks, size, owners }, &assigned, &kinds);
    if !used.is_empty() {
        let moved = |i: usize| i - used.range(..i).count();
        regions.iter_mut().flatten().for_each(|i| *i = moved(*i));
        let mut index = 0;
        blocks.retain(|_| {
            index += 1;
            !used.contains(&(index - 1))
        });
    }
    regions
}

/// Marks the captions of images that are repeated throughout a document.
/// `captions` holds the box of each image with the row and the text below it.
pub fn restore_raster_captions<'a>(
    blocks: &mut Vec<Block>,
    size: Size,
    captions: impl IntoIterator<Item = (&'a BBox, &'a (BBox, String))>,
) {
    let plain = |text: &str| pyext::split_ws(text).collect::<Vec<_>>().join(" ");
    for (bbox, (row, text)) in captions {
        let is_caption = |block: &&Block| {
            matches!(block.kind, Kind::Text | Kind::Caption | Kind::ParagraphTitle)
                && block.angle == 0
                && plain(&block.content) == plain(text)
                && is_same_row(row, &first_row(block, size))
        };
        if blocks.iter().filter(is_caption).count() != 1 {
            continue;
        }
        let over: Vec<usize> =
            (0..blocks.len()).filter(|i| geom::share_of_smaller(&blocks[*i].bbox, bbox) > 0.05).collect();
        let image = match over[..] {
            [] => {
                blocks.push(Block::image(*bbox, String::new()));
                blocks.len() - 1
            }
            [i] if blocks[i].kind == Kind::Image && blocks[i].bbox == *bbox => i,
            _ => continue,
        };
        blocks[image].caption_rows = vec![(*row, false)];
    }
}

//! Joins the notes of a table with their indented paragraphs.

use std::collections::BTreeSet;

use super::{Found, Owner, Relation, Side, first_row, is_note, local, note_place, projection, row_height};
use crate::block::Block;
use crate::geom::{self, BBox, Size};
use crate::model::Kind;
use crate::paragraphs::join_blocks;

/// A note, and where its later paragraphs begin.
struct Note<'a> {
    first: &'a Block,
    last: &'a Block,
    table: BBox,
    left: Option<f64>,
}

impl Note<'_> {
    /// Whether a block goes on with the note. Gives where it begins.
    fn left_of(&self, block: &Block, size: Size) -> Option<f64> {
        let (a, b) = (local(self.last, size), local(block, size));
        let (above, own) = (row_height(self.last, size), row_height(block, size));
        let em = geom::median([above, own]);
        let is_same_lane = self.first.place.is_span == block.place.is_span
            && self
                .first
                .lane()
                .zip(block.lane())
                .is_some_and(|(a, b)| (a.0 - b.0).abs() <= 0.5 * em && (a.1 - b.1).abs() <= 0.5 * em);
        let (share, coverage, _) = projection(&b, &self.table, true, em);
        if !(0.75..=1.25).contains(&(own / above))
            || (b[1] - a[3]).max(0.0) > 1.5 * em
            || !is_same_lane
            || self.last.fonts_conflict(block)
            || geom::center_y(&b) < geom::center_y(&self.table)
            || share < 0.8
            || coverage < 0.65
        {
            return None;
        }
        let left = first_row(block, size)[0];
        match self.left {
            None => {
                let indent = left - first_row(self.first, size)[0];
                (0.5 * em..=2.0 * em).contains(&indent).then_some(left)
            }
            Some(known) => ((left - known).abs() <= 0.5 * em).then_some(known),
        }
    }
}

/// The blocks that go on with a note.
fn continuations(
    blocks: &[Block],
    index: usize,
    owner: &Owner,
    kinds: &Found<Kind>,
    used: &BTreeSet<usize>,
    size: Size,
) -> Vec<usize> {
    let first = &blocks[index];
    let Some(lane) = first.lane() else { return Vec::new() };
    let y = geom::center_y(&local(first, size));
    let is_below = |i: &usize| {
        let b = geom::upright(&blocks[*i].bbox, size, owner.angle);
        let common = (b[2].min(lane.1) - b[0].max(lane.0)).max(0.0);
        *i != index
            && !owner.members.contains(i)
            && !used.contains(i)
            && blocks[*i].angle == owner.angle
            && geom::center_y(&b) > y
            && common / geom::width(&b).min(lane.1 - lane.0).max(0.1) >= 0.5
    };
    let mut below: Vec<usize> = (0..blocks.len()).filter(is_below).collect();
    below.sort_by(|i, j| geom::by_top(&local(&blocks[*i], size), &local(&blocks[*j], size)).then(i.cmp(j)));
    let mut note = Note { first, last: first, table: owner.bbox, left: None };
    let mut found = Vec::new();
    for i in below {
        let block = &blocks[i];
        if kinds.get(i).is_some() || block.kind != Kind::Text {
            break;
        }
        let Some(left) = note.left_of(block, size) else { break };
        (note.left, note.last) = (Some(left), block);
        found.push(i);
    }
    found
}

/// Joins the notes below tables with what goes on with them. Gives the blocks
/// that are no longer needed.
pub(super) fn join_continuations(
    blocks: &mut [Block],
    owners: &[Owner],
    kinds: &Found<Kind>,
    assigned: &Found<Relation>,
    size: Size,
) -> BTreeSet<usize> {
    let mut order: Vec<(usize, Relation)> = assigned.0.clone();
    order.sort_by(|(i, _), (j, _)| {
        let (a, b) = (note_place(blocks, size, *i), note_place(blocks, size, *j));
        geom::order(a.0, b.0).then(geom::order(a.1, b.1)).then(i.cmp(j))
    });
    let mut used = BTreeSet::new();
    for (i, relation) in order {
        let (block, owner) = (&blocks[i], &owners[relation.owner]);
        if kinds.get(i) != Some(Kind::Footnote)
            || block.is_table_note
            || block.kind != Kind::Text
            || !is_note(&block.content)
            || relation.side != Side::Below
            || owner.members.len() != 1
            || blocks[owner.members[0]].kind != Kind::Table
        {
            continue;
        }
        let more = continuations(blocks, i, owner, kinds, &used, size);
        if !more.is_empty() {
            let members: Vec<usize> = [i].into_iter().chain(more.iter().copied()).collect();
            blocks[i] = join_blocks(blocks, &members, false);
            used.extend(more);
        }
    }
    used
}

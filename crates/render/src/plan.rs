//! Joins what goes on over columns and pages: the port of
//! `render/_internal/common/planner.py`.

use std::borrow::Cow;

use blocks::block::{Block, Content, Kind, Place};
use blocks::post::Page;
use blocks::span::{self, Span};
use blocks::table::merge::{Columns, merge};

use crate::Mode;

/// A block to write. The parts that it goes on with are in it.
pub struct Planned<'a> {
    pub page: usize,
    pub block: Cow<'a, Block>,
    /// A paragraph or reference and what continues it.
    pub parts: Vec<&'a [Span]>,
    /// It is part of an earlier one.
    pub is_removed: bool,
}

impl<'a> Planned<'a> {
    pub fn new(page: usize, block: &'a Block) -> Self {
        let has_parts = matches!(block.kind, Kind::Text | Kind::RefText);
        let parts = if has_parts { vec![block.spans()] } else { Vec::new() };
        Self { page, block: Cow::Borrowed(block), parts, is_removed: false }
    }
}

/// The blocks of each page.
pub fn plan(pages: &[Page], mode: Mode) -> Vec<Vec<Planned<'_>>> {
    let mut all: Vec<Planned> =
        pages.iter().flat_map(|page| page.blocks.iter().map(|block| Planned::new(page.index, block))).collect();
    join_text(&mut all, mode);
    join_lists(&mut all, mode);
    if mode == Mode::Default {
        join_tables(&mut all);
    }
    let mut all = all.into_iter();
    pages.iter().map(|page| all.by_ref().take(page.blocks.len()).collect()).collect()
}

/// Notes in all blocks where they stand.
pub fn note_places(pages: &mut [Page]) {
    fn note(block: &mut Block, page: usize, index: usize, path: &[usize]) {
        block.hints.places =
            block.bbox.map(|bbox| Place { page, index, path: path.to_vec(), bbox }).into_iter().collect();
        for (at, child) in block.children_mut().iter_mut().enumerate() {
            note(child, page, index, &[path, &[at]].concat());
        }
    }
    for page in pages {
        for block in &mut page.blocks {
            note(block, page.index, block.index.unwrap_or_default(), &[]);
        }
    }
}

/// Adds the places of a block that is joined to another.
fn add_places(to: &mut Cow<Block>, from: &Block) {
    if !from.hints.places.is_empty() {
        to.to_mut().hints.places.extend_from_slice(&from.hints.places);
    }
}

fn children<'b>(block: &'b mut Cow<Block>) -> Option<&'b mut Vec<Block>> {
    match &mut block.to_mut().content {
        Content::Blocks(blocks) => Some(blocks),
        _ => None,
    }
}

fn join_text(all: &mut [Planned], mode: Mode) {
    let mut last_text: Option<usize> = None;
    let mut last_reference: Option<usize> = None;
    for at in 0..all.len() {
        let (before, rest) = all.split_at_mut(at);
        let current = &mut rest[0];
        let kind = current.block.kind;
        let previous = match kind {
            Kind::Text => last_text,
            Kind::RefText => last_reference,
            _ => None,
        };
        let is_anchored =
            kind == Kind::Text && current.block.anchor.as_deref().is_some_and(|a| !pyext::strip(a).is_empty());
        if current.block.continues == Some(true)
            && !is_anchored
            && let Some(previous) = previous.map(|i| &mut before[i])
            && !(mode == Mode::Full && previous.page != current.page)
        {
            if previous.block.kind == Kind::List {
                if let Some(tail) = children(&mut previous.block).and_then(|items| items.last_mut()) {
                    let parts = std::iter::once(tail.spans()).chain(current.parts.iter().copied());
                    tail.content = Content::Spans(span::join(parts));
                    tail.hints.places.extend_from_slice(&current.block.hints.places);
                }
            } else {
                previous.parts.extend(&current.parts);
            }
            add_places(&mut previous.block, &current.block);
            current.is_removed = true;
        }
        if kind == Kind::Text && !current.is_removed {
            last_text = Some(at);
        } else if kind == Kind::List {
            let ends_in_text = current.block.sub_type.as_deref() == Some("text")
                && current.block.children().last().is_some_and(|c| c.kind == Kind::Text);
            last_text = ends_in_text.then_some(at);
        }
        if kind == Kind::RefText {
            if !current.is_removed {
                last_reference = Some(at);
            }
        } else if !kind.is_marginal() {
            last_reference = None;
        }
    }
}

fn join_lists(all: &mut [Planned], mode: Mode) {
    let mut last: Option<usize> = None;
    let mut last_references: Option<usize> = None;
    for at in 0..all.len() {
        let (before, rest) = all.split_at_mut(at);
        let current = &mut rest[0];
        if current.block.kind != Kind::List {
            last = None;
            if !current.block.kind.is_marginal() {
                last_references = None;
            }
            continue;
        }
        let previous = if current.block.sub_type.as_deref() == Some("ref_text") { last_references } else { last };
        if current.block.continues == Some(true)
            && let Some(previous) = previous.map(|i| &mut before[i])
            && previous.block.sub_type == current.block.sub_type
            && !(mode == Mode::Full && previous.page != current.page)
        {
            if let Some(items) = children(&mut previous.block) {
                items.extend_from_slice(current.block.children());
            }
            add_places(&mut previous.block, &current.block);
            current.is_removed = true;
        } else {
            (last, last_references) = (Some(at), Some(at));
        }
    }
}

fn join_tables(all: &mut [Planned]) {
    let mut last_page: Option<usize> = None;
    let mut target: Option<usize> = None;
    let mut columns: Option<Columns> = None;
    for at in 0..all.len() {
        let (before, rest) = all.split_at_mut(at);
        let current = &mut rest[0];
        if current.block.kind != Kind::Table {
            continue;
        }
        if current.block.continues == Some(true)
            && last_page.is_some_and(|page| page + 1 == current.page)
            && let Some(target) = target.map(|i| &mut before[i])
            && let Some(merged) = merge(&target.block, &current.block, columns.as_ref(), false)
        {
            target.block = Cow::Owned(merged.table);
            add_places(&mut target.block, &current.block);
            let body = |block: &Block| block.body().map(|body| body.hints.places.clone()).unwrap_or_default();
            let places = body(&current.block);
            if !places.is_empty()
                && let Some(children) = children(&mut target.block)
                && let Some(body) = children.iter_mut().find(|child| child.kind == Kind::TableBody)
            {
                body.hints.places.extend(places);
            }
            columns = Some(merged.columns);
            current.is_removed = true;
        }
        if !current.is_removed {
            target = Some(at);
            columns = None;
        }
        last_page = Some(current.page);
    }
}

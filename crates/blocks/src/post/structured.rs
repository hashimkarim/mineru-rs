//! Blocks from the structure that a PDF has itself: their kinds and bounds
//! are settled. The port of `postprocess/pdf_structure.py`.

use std::collections::HashMap;

use super::{GuessLanguage, arrange_plain};
use crate::block::{Block, Content, Kind, Structure};

fn structure(block: &Block) -> Option<&Structure> {
    block.hints.structure.as_deref()
}

/// Gives a figure, table or piece of code its body, and a list its items.
fn finish(mut block: Block, index: usize) -> Block {
    block.index = Some(index);
    match block.kind {
        Kind::List | Kind::Index => {
            if let Content::Blocks(children) = &mut block.content {
                let old = std::mem::take(children);
                *children = old.into_iter().enumerate().map(|(index, child)| finish(child, index)).collect();
            }
            if block.kind == Kind::List {
                block.sub_type = Some(Kind::Text.name().to_string());
            }
        }
        Kind::Image | Kind::Table | Kind::Code => {
            let kind = block.kind.parts().map_or(block.kind, |parts| parts[0]);
            let mut body = Block::new(kind, block.bbox, std::mem::take(&mut block.content));
            body.index = block.index;
            body.image = std::mem::take(&mut block.image);
            block.content = Content::Blocks(vec![body]);
            if block.kind == Kind::Code {
                block.sub_type = Some(Kind::Code.name().to_string());
                block.language.get_or_insert_with(|| "txt".into());
            }
        }
        _ => {}
    }
    block
}

/// From the places among some blocks of a page to those among all.
fn renumber(block: &mut Block, places: &[usize]) {
    block.index = block.index.map(|index| places.get(index).copied().unwrap_or(index));
    for child in block.children_mut().iter_mut().filter(|child| child.kind != Kind::Text) {
        renumber(child, places);
    }
}

/// The blocks of a page as they stand in the document, in order.
pub fn arrange(blocks: Vec<Block>, guess: GuessLanguage) -> Vec<Block> {
    let (mut plain, mut places, mut settled) = (Vec::new(), Vec::new(), Vec::new());
    for (index, block) in blocks.into_iter().enumerate() {
        if structure(&block).is_some() {
            settled.push(finish(block, index));
        } else {
            places.push(index);
            plain.push(block);
        }
    }
    let mut out = arrange_plain(plain, guess);
    out.iter_mut().for_each(|block| renumber(block, &places));

    let is_visual = |block: &Block| matches!(block.kind, Kind::Image | Kind::Table | Kind::Code);
    let nodes = settled.iter().enumerate().filter(|(_, block)| is_visual(block));
    let visuals: HashMap<String, usize> =
        nodes.filter_map(|(i, block)| Some((structure(block)?.node.clone(), i))).collect();
    let mut parts: Vec<(usize, Block)> = Vec::new();
    let mut place_of = vec![None; settled.len()];
    for (i, mut block) in settled.into_iter().enumerate() {
        let is_named = |name: &&String| !name.is_empty();
        let parent = structure(&block)
            .and_then(|s| s.parent.as_ref().filter(is_named).or(s.inferred_parent.as_ref().filter(is_named)));
        match parent.map(|name| visuals.get(name).copied()) {
            Some(Some(owner)) => {
                parts.push((owner, block));
                continue;
            }
            Some(None) => block.kind = Kind::Text,
            None => {}
        }
        place_of[i] = Some(out.len());
        out.push(block);
    }
    for (owner, part) in parts {
        if let Some(Content::Blocks(content)) = place_of[owner].map(|place| &mut out[place].content) {
            content.push(part);
        }
    }
    out.sort_by_key(|block| block.index);
    out
}

fn forget_continued(block: &mut Block) {
    if structure(block).is_some() && goes_on(block.kind) {
        block.continues = None;
    }
    block.children_mut().iter_mut().for_each(forget_continued);
}

fn goes_on(kind: Kind) -> bool {
    matches!(kind, Kind::Text | Kind::RefText | Kind::List | Kind::Table)
}

/// Notes which blocks go on with those of the same element on the page
/// before.
pub fn mark_continued(pages: &mut [(usize, Vec<Block>)]) {
    if !pages.iter().flat_map(|(_, blocks)| blocks).any(|block| structure(block).is_some()) {
        return;
    }
    // The page and place of the last block of each element.
    let mut known: HashMap<(String, Kind), (usize, usize)> = HashMap::new();
    let mut last_table = None;
    for (page, blocks) in pages {
        for (index, block) in blocks.iter_mut().enumerate() {
            forget_continued(block);
            if let Some(structure) = structure(block).filter(|_| goes_on(block.kind)) {
                let key = (structure.logical.clone().unwrap_or_else(|| structure.node.clone()), block.kind);
                let before = known.insert(key, (*page, index));
                let is_next = |before: &(usize, usize)| {
                    before.0 + 1 == *page && (block.kind != Kind::Table || last_table == Some(*before))
                };
                block.continues = before.filter(is_next).map(|_| true);
            }
            if block.kind == Kind::Table {
                last_table = Some((*page, index));
            }
        }
    }
}

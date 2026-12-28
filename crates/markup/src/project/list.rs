//! Lists, with lists in them. Pictures, tables, code and formulas cannot stand
//! in a list, so they divide it.

use blocks::block::{Block, Content, Kind};
use blocks::span::{self, Styles};

use super::{BLOCKS, Context, Piece, Projector, Run, divide, push_piece};
use crate::style::Look;
use crate::tree::Id;

const ITEMS: &[&str] = &["li", "ol", "ul"];
const DIVIDING: &[&str] = &["figure", "image", "img", "math", "pre", "svg", "table"];

/// A list as it is being read.
#[derive(Clone, Copy)]
struct Numbering {
    is_ordered: bool,
    start: i64,
}

impl Numbering {
    fn list(self, items: Vec<Block>, start: i64) -> Block {
        let mut block = Block::new(Kind::List, None, Content::Blocks(items));
        block.hints.is_ordered = self.is_ordered;
        block.hints.start = self.is_ordered.then_some(start);
        block
    }
}

/// `int(text)`, which may have a sign and `_` between digits.
pub(crate) fn whole_number(text: &str) -> Option<i64> {
    let text = pyext::strip(text);
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text.strip_prefix('+').unwrap_or(text)),
    };
    if digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    pyext::parse_int(&digits.replace('_', "")).map(|number| sign * number)
}

/// Adds the text of a block in an item on lines of its own.
fn add_lines(text: &mut Run, lines: Run) {
    if lines.spans.is_empty() {
        return;
    }
    let before = span::plain(&text.spans);
    if !before.is_empty() && !before.ends_with('\n') {
        span::push_text(&mut text.spans, "\n", Styles::NONE);
    }
    text.extend(lines);
    span::push_text(&mut text.spans, "\n", Styles::NONE);
}

/// An item: its text, and the lists in it.
fn item(pieces: Vec<Piece>) -> Vec<Block> {
    let (text, blocks) = divide(pieces);
    let mut out: Vec<Block> = text.strip().map(|run| run.block(Kind::Text)).into_iter().collect();
    out.extend(blocks.into_iter().filter(|block| block.kind == Kind::List));
    out
}

impl<C: Context> Projector<'_, C> {
    /// The lists that an element makes, and blocks that stand after them.
    pub(super) fn list(&mut self, id: Id, look: Look) -> (Vec<Block>, Vec<Block>) {
        let start = Some(self.tree.attr(id, "start").unwrap_or_default()).filter(|start| !start.is_empty());
        let start = start.map_or(Some(1), whole_number).filter(|start| *start >= 0).unwrap_or(1);
        let numbering = Numbering { is_ordered: self.tree.name(id) == "ol", start };
        let items: Vec<Id> = self.tree.children(id).filter(|child| ITEMS.contains(&self.tree.name(*child))).collect();
        if self.tree.inner(id).any(|id| DIVIDING.contains(&self.tree.name(id))) {
            return self.divided_list(numbering, &items, look);
        }
        let (mut lists, mut children, mut others) = (Vec::new(), Vec::new(), Vec::new());
        for id in items {
            let look = self.look(id, look);
            if look.is_gone {
                continue;
            }
            if self.context.note_anchor(id).is_some() {
                others.extend(self.note(id, look));
            } else if self.tree.name(id) == "li" {
                children.extend(self.list_item(id, look, &mut others));
            } else {
                // Without an item before it, it cannot stand in one.
                let (inner, more) = self.list(id, look);
                if children.is_empty() { &mut lists } else { &mut children }.extend(inner);
                others.extend(more);
            }
        }
        if !children.is_empty() {
            lists.push(numbering.list(children, numbering.start));
        }
        (lists, others)
    }

    fn list_item(&mut self, id: Id, look: Look, others: &mut Vec<Block>) -> Vec<Block> {
        let mut text = Run::default();
        let mut inner = Vec::new();
        let add = |text: &mut Run, piece: Piece| {
            if let Piece::Run(run) = piece {
                text.extend(run);
            }
        };
        add(&mut text, self.text_run(self.tree.text(id), look));
        let nodes: Vec<Id> = self.tree.nodes(id).collect();
        for child in nodes {
            let name = self.tree.name(child);
            if !self.tree.is_element(child) {
                add(&mut text, self.text_run(&self.tree.entity(child), look));
            } else if BLOCKS.contains(&name) {
                let look = self.look(child, look);
                if !look.is_gone {
                    if name == "ul" || name == "ol" {
                        let (lists, more) = self.list(child, look);
                        inner.extend(lists);
                        others.extend(more);
                    } else if self.context.note_anchor(child).is_some() {
                        others.extend(self.note(child, look));
                    } else {
                        let (lines, more) = divide(self.inline_contents(child, look));
                        add_lines(&mut text, lines);
                        others.extend(more);
                    }
                }
            } else {
                let (part, more) = divide(self.inline(child, look));
                text.extend(part);
                others.extend(more);
            }
            add(&mut text, self.text_run(self.tree.tail(child), look));
        }
        let mut out: Vec<Block> = text.strip().map(|run| run.block(Kind::Text)).into_iter().collect();
        out.extend(inner);
        out
    }

    /// A list with blocks in it that end it: it goes on after them.
    fn divided_list(&mut self, numbering: Numbering, items: &[Id], look: Look) -> (Vec<Block>, Vec<Block>) {
        let mut out: Vec<Block> = Vec::new();
        let mut open: Vec<Block> = Vec::new();
        let mut open_start = numbering.start;
        let mut count = 0;
        let mut is_divided = false;
        let end = |out: &mut Vec<Block>, open: &mut Vec<Block>, start: i64| {
            if !open.is_empty() {
                out.push(numbering.list(std::mem::take(open), start));
            }
        };
        for id in items {
            let look = self.look(*id, look);
            if look.is_gone {
                continue;
            }
            if self.context.note_anchor(*id).is_some() {
                end(&mut out, &mut open, open_start);
                out.extend(self.note(*id, look));
                is_divided = true;
                continue;
            }
            if self.tree.name(*id) != "li" {
                let (lists, others) = self.list(*id, look);
                if open.is_empty() { &mut out } else { &mut open }.extend(lists);
                if !others.is_empty() {
                    end(&mut out, &mut open, open_start);
                    out.extend(others);
                    is_divided = true;
                }
                continue;
            }
            // Paragraphs in the item are its text.
            let mut pieces = Vec::new();
            for piece in self.inline_contents(*id, look) {
                let piece = match piece {
                    Piece::Block(block) if block.kind == Kind::Text => {
                        let sources = block.hints.sources.iter().map(|number| Id::from_number(*number)).collect();
                        Piece::Run(Run { spans: block.spans().to_vec(), sources })
                    }
                    piece => piece,
                };
                push_piece(&mut pieces, piece);
            }
            let is_dividing = |piece: &Piece| matches!(piece, Piece::Block(block) if block.kind != Kind::List);
            let Some(at) = pieces.iter().position(is_dividing) else {
                let children = item(pieces);
                if !children.is_empty() {
                    if open.is_empty() {
                        open_start = numbering.start + count;
                    }
                    open.extend(children);
                    count += 1;
                }
                continue;
            };
            let rest = pieces.split_off(at);
            if open.is_empty() {
                open_start = numbering.start + count;
            }
            let children = item(pieces);
            if children.is_empty() {
                open.push(Block::new(Kind::Text, None, Content::Spans(Vec::new())));
            }
            open.extend(children);
            end(&mut out, &mut open, open_start);
            for piece in rest {
                match piece {
                    Piece::Run(run) => out.extend(run.strip().map(|run| run.block(Kind::Text))),
                    Piece::Block(block) => out.push(*block),
                }
            }
            count += 1;
            is_divided = true;
        }
        end(&mut out, &mut open, open_start);
        if is_divided { (Vec::new(), out) } else { (out, Vec::new()) }
    }
}

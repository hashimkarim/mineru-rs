//! The text of a shape, with its lists: the port of `lists.py`.

use blocks::block::{Block, Content, Kind};
use blocks::span::Span;
use xml::tree::Node;

use super::shapes::Shape;
use super::text::{Frame, level_of};
use super::titles::{Made, Role};
use super::{A, Page};
use crate::{Result, int, wrong};

/// Deeper lists cannot be written.
const MAX_DEPTH: usize = 200;

/// What stands before a paragraph.
#[derive(Clone, Copy, PartialEq)]
enum Mark {
    /// It says that there is nothing.
    None,
    Sign,
    Number(Option<i64>),
}

/// The mark that properties of a paragraph name.
fn mark(properties: Option<Node>) -> Option<Mark> {
    let own = properties?;
    if own.child(A, "buNone").is_some() {
        Some(Mark::None)
    } else if own.child(A, "buChar").is_some() {
        Some(Mark::Sign)
    } else if let Some(number) = own.child(A, "buAutoNum") {
        Some(Mark::Number(start(number)))
    } else {
        own.child(A, "buBlip").map(|_| Mark::Sign)
    }
}

fn start(number: Node) -> Option<i64> {
    number.attr("startAt").and_then(int).filter(|start| *start > 0)
}

/// A paragraph in a list.
struct Item {
    is_ordered: bool,
    level: i64,
    start: Option<i64>,
    /// Whether the paragraph itself says where the numbers start.
    restarts: bool,
}

fn item(page: &Page, frame: &Frame, paragraph: Node) -> Result<Option<Item>> {
    let level = level_of(paragraph);
    let item = |mark, restarts| match mark {
        Mark::None => None,
        Mark::Sign => Some(Item { is_ordered: false, level, start: None, restarts: false }),
        Mark::Number(start) => Some(Item { is_ordered: true, level, start, restarts: restarts && start.is_some() }),
    };
    if let Some(mark) = mark(paragraph.child(A, "pPr")) {
        return Ok(item(mark, true));
    }
    let [own, layout, master] = frame.levels(level);
    if let Some(mark) = mark(own) {
        return Ok(item(mark, false));
    }
    if let Some(place) = frame.place.filter(|_| frame.has_layout) {
        place.kind()?;
        if page.master.is_none() {
            return wrong("a layout has no master");
        }
        if let Some(mark) = mark(master).or_else(|| mark(layout)) {
            return Ok(item(mark, false));
        }
    }
    if let Some(number) = paragraph.find(A, "buAutoNum") {
        return Ok(item(Mark::Number(start(number)), true));
    }
    if paragraph.find(A, "buChar").is_some() {
        return Ok(item(Mark::Sign, false));
    }
    match paragraph.child(A, "pPr").and_then(|own| own.attr("lvl")).map(int) {
        Some(None) => wrong("a paragraph has a wrong level"),
        Some(Some(level)) if level > 0 => Ok(item(Mark::Sign, false)),
        _ => Ok(None),
    }
}

/// The lists that the next item may go on with, from the outer to the inner.
#[derive(Default)]
struct Open {
    /// The place of each list in the one around it.
    path: Vec<usize>,
}

fn inner(block: &mut Block) -> &mut Vec<Block> {
    match &mut block.content {
        Content::Blocks(inner) => inner,
        _ => unreachable!("only lists are opened"),
    }
}

impl Open {
    fn last<'o>(&self, out: &'o mut [Made]) -> Option<&'o mut Block> {
        let (first, rest) = self.path.split_first()?;
        Some(rest.iter().fold(&mut out[*first].block, |block, at| &mut inner(block)[*at]))
    }

    fn add(&mut self, out: &mut Vec<Made>, item: &Item, level: usize, content: Vec<Span>) -> Result<()> {
        if level >= MAX_DEPTH {
            return wrong("the lists are too deep");
        }
        self.path.truncate(level + 1);
        if self.path.len() == level + 1
            && let Some(list) = self.last(out)
        {
            let goes_on = list.hints.is_ordered == item.is_ordered && !starts_again(list, item);
            if !goes_on {
                self.path.pop();
            }
        }
        while self.path.len() <= level {
            let mut block = Block::new(Kind::List, None, Content::Blocks(Vec::new()));
            block.hints.is_ordered = item.is_ordered;
            block.hints.start = item.start.filter(|_| item.is_ordered && self.path.len() == level);
            let at = match self.last(out) {
                Some(list) => {
                    let blocks = inner(list);
                    blocks.push(block);
                    blocks.len()
                }
                None => {
                    out.push(block.into());
                    out.len()
                }
            };
            self.path.push(at - 1);
        }
        let list = self.last(out).expect("a list is open");
        inner(list).push(Block::new(Kind::Text, None, Content::Spans(content)));
        Ok(())
    }
}

/// Whether an item says that it has another number than the next one.
fn starts_again(list: &Block, item: &Item) -> bool {
    let Some(start) = item.start.filter(|_| item.restarts && item.is_ordered) else { return false };
    let items = list.children();
    let count = items.iter().filter(|item| item.kind != Kind::List).count() as i64;
    !items.is_empty() && start != list.hints.start.unwrap_or(1).saturating_add(count)
}

/// Adds the paragraphs of a shape.
pub fn text<'a>(page: &Page<'a>, frame: &Frame<'a>, shape: &Shape<'a>, out: &mut Vec<Made>) -> Result<()> {
    let mut open = Open::default();
    let mut base = None;
    for paragraph in frame.paragraphs() {
        let item = item(page, frame, paragraph)?;
        let spans = frame.spans(page, paragraph)?;
        if let Some(item) = item {
            if !spans.is_empty() {
                let base = *base.get_or_insert(item.level);
                let level = usize::try_from(item.level.saturating_sub(base)).unwrap_or(0);
                open.add(out, &item, level, spans)?;
            }
            continue;
        }
        open = Open::default();
        base = None;
        if spans.is_empty() {
            continue;
        }
        let (size, is_bold) = frame.weight(paragraph);
        let role = match shape.placeholder().map(|place| place.kind()).transpose()? {
            Some("ctrTitle") => Some(Role::Center),
            Some("title") => Some(Role::Title(2)),
            Some("subTitle") => Some(Role::Subtitle),
            _ => None,
        };
        let block = Block::new(Kind::Text, None, Content::Spans(spans));
        out.push(Made { block, size, is_bold, role });
    }
    Ok(())
}

//! Lists and how they are numbered: the port of `numbering.py`.

use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Content, Kind};
use blocks::span::Span;
use xml::tree::Node;

use super::text::Paragraph;
use super::{File, W, int, wrong};
use crate::rich::is_blank;
use crate::{Pages, Result};

/// Nested blocks that are still open: where they are, and how deep.
#[derive(Default)]
pub struct Open {
    page: usize,
    path: Vec<usize>,
    levels: Vec<i64>,
}

impl Open {
    pub fn is_empty(&self) -> bool {
        self.path.is_empty()
    }

    /// Closes blocks until one of this level is the last.
    pub fn close_to(&mut self, level: i64) {
        while self.levels.last().is_some_and(|last| *last != level) {
            self.levels.pop();
            self.path.pop();
        }
    }

    /// What is in the last block.
    pub fn items<'p>(&self, pages: &'p mut Pages) -> &'p mut Vec<Block> {
        let mut blocks = &mut pages[self.page];
        for at in &self.path {
            blocks = match &mut blocks[*at].content {
                Content::Blocks(inner) => inner,
                _ => unreachable!("only blocks with blocks are opened"),
            };
        }
        blocks
    }

    /// Adds a block to the last one, or to the page if there is none.
    pub fn push(&mut self, pages: &mut Pages, block: Block, level: i64) {
        if self.is_empty() {
            self.page = pages.len() - 1;
        }
        let blocks = self.items(pages);
        blocks.push(block);
        self.path.push(blocks.len() - 1);
        self.levels.push(level);
    }
}

/// `val` of a child, in the namespace of Word.
fn value<'a>(node: Node<'a>, name: &str) -> Option<&'a str> {
    node.child(W, name)?.attr_ns(W, "val")
}

fn find<'a>(root: Node<'a>, name: &str, key: &str, wanted: &str) -> Option<Node<'a>> {
    root.below().find(|node| node.is(W, name) && node.attr_ns(W, key) == Some(wanted))
}

fn definition<'a>(file: &'a File, list: i64) -> Option<Node<'a>> {
    let root = file.trees.get(file.numbering.as_ref()?)?.root();
    find(root, "num", "numId", &list.to_string())
}

fn form<'a>(file: &'a File, list: i64) -> Option<Node<'a>> {
    let id = definition(file, list)?.find(W, "abstractNumId")?.attr_ns(W, "val")?;
    find(file.trees.get(file.numbering.as_ref()?)?.root(), "abstractNum", "abstractNumId", id)
}

/// The list and the level of a paragraph. The list 0 says that it is in none.
pub fn place(paragraph: &Paragraph) -> Result<(Option<i64>, Option<i64>)> {
    let styles = &paragraph.file.styles;
    let Some(own) = styles.numbering(paragraph.node)? else { return Ok((None, None)) };
    let (list, level) = (own.list.as_deref().and_then(int), own.level.as_deref().and_then(int));
    let Some(number) = list.filter(|list| *list != 0 && level.is_none()) else { return Ok((list, level)) };
    let Some(form) = form(paragraph.file, number) else { return Ok((list, None)) };
    let ids = styles.ids(styles.of_paragraph(paragraph.node)?)?;
    let mut levels = form.below().filter(|node| node.is(W, "lvl"));
    let is_own = |node: &Node| value(*node, "pStyle").is_some_and(|style| ids.iter().any(|id| id == style));
    Ok((list, levels.find(is_own).and_then(|node| node.attr_ns(W, "ilvl")).and_then(int)))
}

#[derive(Default)]
pub struct Lists {
    pub open: Open,
    /// The list and the level of the last item, or -1.
    pub list: i64,
    level: i64,
    counters: HashMap<(i64, i64), i64>,
}

impl Lists {
    pub fn new() -> Self {
        Self { list: -1, level: -1, ..Self::default() }
    }

    pub fn close(&mut self) {
        (self.list, self.level) = (-1, -1);
        self.open = Open::default();
    }

    pub fn is_numbered(file: &File, list: i64, level: i64) -> bool {
        let format = form(file, list)
            .and_then(|form| find(form, "lvl", "ilvl", &level.to_string()))
            .and_then(|level| level.find(W, "numFmt")?.attr_ns(W, "val"));
        let numbers = ["decimal", "lowerRoman", "upperRoman", "lowerLetter", "upperLetter", "decimalZero"];
        format.is_some_and(|format| numbers.contains(&format))
    }

    fn start(file: &File, list: i64, level: i64) -> Result<i64> {
        let key = level.to_string();
        let own = definition(file, list).and_then(|list| {
            let mut all = list.all(W, "lvlOverride");
            all.find(|node| node.attr_ns(W, "ilvl") == Some(&key))?.child(W, "startOverride")
        });
        let start = own.or_else(|| find(form(file, list)?, "lvl", "ilvl", &key)?.child(W, "start"));
        match start.map(|node| node.attr_ns(W, "val")) {
            Some(None) => wrong("a list has no start"),
            Some(Some(start)) => Ok(int(start).unwrap_or(1)),
            None => Ok(1),
        }
    }

    /// The number of the next item.
    fn count(&mut self, file: &File, list: i64, level: i64) -> Result<i64> {
        let number = match self.counters.get(&(list, level)) {
            Some(last) => last + 1,
            None => Self::start(file, list, level)?,
        };
        self.counters.insert((list, level), number);
        self.counters.retain(|(other, below), _| *other != list || *below <= level);
        Ok(number)
    }

    pub fn add(&mut self, file: &File, pages: &mut Pages, list: i64, level: i64, content: Vec<Span>) -> Result<()> {
        if content.is_empty() {
            return Ok(());
        }
        let is_ordered = Self::is_numbered(file, list, level);
        let start = is_ordered.then(|| self.count(file, list, level)).transpose()?;
        if self.list != list {
            self.close();
        }
        let opens = if self.list == -1 || self.level != -1 && self.level < level {
            true
        } else if self.level != -1 && level < self.level {
            self.open.close_to(level);
            self.open.is_empty()
        } else if self.level == level {
            self.open.is_empty()
        } else {
            return Ok(());
        };
        if opens {
            let mut block = Block::new(Kind::List, None, Content::Blocks(Vec::new()));
            block.hints.is_ordered = is_ordered;
            block.hints.start = start;
            self.open.push(pages, block, level);
        }
        self.open.items(pages).push(Block::new(Kind::Text, None, Content::Spans(content)));
        (self.list, self.level) = (list, level);
        Ok(())
    }
}

/// The lists whose items are headings: other text stands between them, and
/// they have several levels.
pub fn heading_lists(file: &File, body: Node) -> HashSet<i64> {
    enum Item {
        List(i64),
        Other,
    }
    let mut items = Vec::new();
    let mut levels: HashMap<i64, HashSet<i64>> = HashMap::new();
    for node in body.elements() {
        if node.name() == "tbl" {
            items.push(Item::Other);
        }
        if node.name() != "p" {
            continue;
        }
        let paragraph = Paragraph { file, part: &file.parts.main, node };
        let Ok((label, _)) = file.styles.label(node) else { continue };
        let Ok((list, level)) = place(&paragraph) else { continue };
        if matches!(label.as_str(), "Title" | "Heading") || is_blank(&paragraph.text()) {
            continue;
        }
        match (list.filter(|list| *list != 0), level) {
            (Some(list), Some(level)) => {
                items.push(Item::List(list));
                levels.entry(list).or_default().insert(level);
            }
            _ => items.push(Item::Other),
        }
    }
    // Whether other text came after the last item of each list.
    let mut is_left: HashMap<i64, bool> = HashMap::new();
    let mut out = HashSet::new();
    for item in items {
        match item {
            Item::List(list) => {
                if is_left.insert(list, false) == Some(true) && levels[&list].len() > 1 {
                    out.insert(list);
                }
            }
            Item::Other => is_left.values_mut().for_each(|left| *left = true),
        }
    }
    out
}

//! Documents whose blocks have no place on a page, only an order: office
//! files, web pages, books. The port of the rules for them in
//! `postprocess/{lists,visual}.py`.

use std::collections::HashMap;

use pyext::re;

use super::visual::{is_unit, whole};
use crate::block::{Block, Content, Kind};
use crate::span::{Span, plain};
use crate::table;

/// Writes the numbers that styles give to headings into their text.
pub fn number_titles(pages: &mut [(usize, Vec<Block>)]) {
    // The last number at each depth.
    let mut counters: Vec<Option<i64>> = Vec::new();
    for block in pages.iter_mut().flat_map(|(_, blocks)| blocks).filter(|b| b.kind == Kind::ParagraphTitle) {
        let level = block.level.unwrap_or(2).clamp(2, 6);
        block.level = Some(level);
        let depth = level as usize - 1;
        let Content::Spans(spans) = &mut block.content else { continue };
        match block.hints.is_numbered {
            Some(true) => {
                counters.resize(depth, None);
                counters[..depth - 1].iter_mut().for_each(|n| *n = n.or(Some(1)));
                counters[depth - 1] = Some(counters[depth - 1].unwrap_or(0) + 1);
                let number: Vec<String> = counters.iter().flatten().map(i64::to_string).collect();
                spans.insert(0, Span::text(format!("{} ", number.join("."))));
            }
            Some(false) => {
                let text = plain(spans);
                let Some(found) = re!(r"^\s*(\d+(?:\.\d+)*)\b").captures(&text) else { continue };
                let number = found.get(1).map_or("", |m| m.as_str());
                let parts: Vec<Option<i64>> = number.split('.').map(pyext::parse_int).collect();
                if parts.len() == depth {
                    counters = parts;
                }
            }
            None => {}
        }
    }
}

/// Entries of tables of contents become what they point to.
pub fn point_entries(pages: &mut [(usize, Vec<Block>)]) {
    let mut targets: HashMap<String, (Kind, Option<i64>)> = HashMap::new();
    for block in pages.iter().flat_map(|(_, blocks)| blocks) {
        let Some(anchor) = block.anchor.as_deref().map(pyext::strip).filter(|a| !a.is_empty()) else { continue };
        let target = if super::visual::part(block.kind).is_some() {
            if pyext::strip(&block.plain()).is_empty() {
                continue;
            }
            (Kind::Text, None)
        } else if block.kind.is_title() && block.level.is_some() || block.kind == Kind::Text {
            (block.kind, block.level)
        } else {
            continue;
        };
        targets.entry(anchor.to_string()).or_insert(target);
    }
    fn visit(index: &mut Block, targets: &HashMap<String, (Kind, Option<i64>)>) {
        for child in index.children_mut() {
            if child.kind == Kind::Index {
                visit(child, targets);
            } else if child.kind == Kind::Text {
                child.anchor = child.anchor.take().map(|a| pyext::strip(&a).to_string());
                match child.anchor.as_ref().and_then(|a| targets.get(a)) {
                    Some((kind, level)) => (child.kind, child.level) = (*kind, *level),
                    None => child.anchor = None,
                }
            }
        }
    }
    for block in pages.iter_mut().flat_map(|(_, blocks)| blocks).filter(|b| b.kind == Kind::Index) {
        visit(block, &targets);
    }
}

/// Writes the marks of the items of a list into their text.
pub fn mark_items(list: &mut Block) {
    let is_ordered = list.hints.is_ordered;
    let mut number = list.hints.start.filter(|n| *n >= 0).unwrap_or(1);
    for child in list.children_mut() {
        if child.kind == Kind::List {
            mark_items(child);
            continue;
        }
        let label = child.hints.label.take();
        let Content::Spans(spans) = &mut child.content else { continue };
        if child.kind != Kind::Text {
            continue;
        }
        let label = label.as_deref().map(pyext::strip).filter(|l| !l.is_empty());
        let mark = match label {
            Some(label) => format!("{label} "),
            None if is_ordered => format!("{number}. "),
            None => "- ".into(),
        };
        number += i64::from(is_ordered);
        spans.insert(0, Span::text(mark));
    }
}

/// Whether ordinary text reads like the title of a table, not like a sentence
/// about one.
fn is_title_text(text: &str) -> bool {
    let text = pyext::strip(text);
    if !table::has_title_prefix(text) || text.contains(['\n', '。']) || text.ends_with([':', '：']) {
        return false;
    }
    let Some(prefix) = table::english_title_prefix(text) else { return true };
    let rest = pyext::lstrip(&text[prefix.len()..]);
    let has_colon = prefix.ends_with([':', '：']);
    let rest = match rest.strip_prefix([':', '：', '.', '-', '—']) {
        Some(rest) => pyext::lstrip(rest),
        None if !has_colon && rest.starts_with(|c: char| c.is_ascii_lowercase()) => return false,
        None => rest,
    };
    !re!(r"[.!?]\s+[A-Z]").is_match(rest)
}

fn is_title(block: &Block) -> bool {
    matches!(block.kind, Kind::Caption | Kind::TableCaption)
        || block.kind == Kind::Text && is_title_text(&block.plain())
}

/// Where the title above a table begins, with a line for the unit under it.
fn title_above(blocks: &[Block], table: usize) -> Option<usize> {
    let above = table.checked_sub(1)?;
    let title = if is_title(&blocks[above]) {
        above
    } else {
        let is_with_unit = blocks[above].kind == Kind::Text && is_unit(&blocks[above].plain());
        above.checked_sub(1).filter(|i| is_with_unit && is_title(&blocks[*i]))?
    };
    let before = title.checked_sub(1).and_then(|i| whole(blocks[i].kind));
    let is_of_other = blocks[title].kind == Kind::Caption && before.is_some_and(|kind| kind != Kind::Table);
    (!is_of_other).then_some(title)
}

/// Text that is the title of a table, figure or chart becomes its caption.
pub fn find_captions(blocks: &mut [Block]) {
    let tables: Vec<usize> = (0..blocks.len()).filter(|i| blocks[*i].kind == Kind::TableBody).collect();
    let titles: Vec<Option<usize>> = tables.iter().map(|table| title_above(blocks, *table)).collect();
    let mut first = 0;
    for (last, &table) in tables.iter().enumerate() {
        // Tables with only a title between them have their titles on one side.
        if titles.get(last + 1).is_some_and(|title| *title == Some(table + 1)) {
            continue;
        }
        let group = first..last + 1;
        first = last + 1;
        let has_unit = group.clone().any(|i| titles[i].is_some_and(|title| title + 2 == tables[i]));
        let is_below = titles[group.start].is_none() && !has_unit && blocks.get(table + 1).is_some_and(is_title);
        for i in group {
            let lines = match titles[i] {
                _ if is_below => tables[i] + 1..tables[i] + 2,
                Some(title) => title..tables[i],
                None => continue,
            };
            for block in blocks[lines].iter_mut().filter(|b| b.kind == Kind::Text) {
                block.kind = Kind::Caption;
            }
        }
    }
    for i in 1..blocks.len() {
        let prefixes: &[&str] = match blocks[i - 1].kind {
            Kind::ImageBody => &["图", "fig"],
            Kind::ChartBody => &["图", "fig", "chart"],
            _ => continue,
        };
        if blocks[i].kind == Kind::Text {
            let text = pyext::strip(&blocks[i].plain()).to_lowercase();
            if prefixes.iter().any(|prefix| text.starts_with(prefix)) {
                blocks[i].kind = Kind::Caption;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(kind: Kind, text: &str) -> Block {
        Block::new(kind, None, Content::Spans(vec![Span::text(text)]))
    }

    #[test]
    fn headings_and_entries() {
        let title = |level, is_numbered, words: &str| {
            let mut block = text(Kind::ParagraphTitle, words);
            (block.level, block.hints.is_numbered, block.anchor) = (Some(level), is_numbered, Some(words.into()));
            block
        };
        let mut index =
            Block::new(Kind::Index, None, Content::Blocks(vec![text(Kind::Text, "b"), text(Kind::Text, "x")]));
        index.children_mut()[0].anchor = Some(" b".into());
        index.children_mut()[1].anchor = Some("x".into());
        let blocks = vec![
            index,
            title(3, Some(true), "a"),
            title(2, Some(true), "b"),
            title(3, Some(false), "2.4 c"),
            title(3, Some(true), "d"),
        ];
        let mut pages = [(0, blocks)];
        number_titles(&mut pages);
        point_entries(&mut pages);
        let texts: Vec<_> = pages[0].1[1..].iter().map(Block::plain).collect();
        assert_eq!(texts, ["1.1 a", "2 b", "2.4 c", "2.5 d"]);
        let entries = pages[0].1[0].children();
        assert_eq!((entries[0].kind, entries[0].level), (Kind::ParagraphTitle, Some(2)));
        assert_eq!((entries[1].kind, &entries[1].anchor), (Kind::Text, &None));
    }

    #[test]
    fn titles_of_tables() {
        let table = || Block::new(Kind::TableBody, None, Content::default());
        let mut blocks = vec![
            text(Kind::Text, "Table 1 Sizes"),
            text(Kind::Text, "Unit: m"),
            table(),
            text(Kind::Text, "Table 2 shows sizes"),
            table(),
            text(Kind::Text, "Table 3. Sizes"),
        ];
        find_captions(&mut blocks);
        let kinds: Vec<_> = blocks.iter().map(|b| b.kind).collect();
        use Kind::*;
        assert_eq!(kinds, [Caption, Caption, TableBody, Text, TableBody, Caption]);
    }

    #[test]
    fn items() {
        let mut inner = Block::new(Kind::List, None, Content::Blocks(vec![text(Kind::Text, "b")]));
        inner.hints.is_ordered = true;
        inner.hints.start = Some(3);
        let mut item = text(Kind::Text, "c");
        item.hints.label = Some("(a)".into());
        let mut list = Block::new(Kind::List, None, Content::Blocks(vec![text(Kind::Text, "a"), inner, item]));
        mark_items(&mut list);
        let children = list.children();
        assert_eq!(children[0].plain(), "- a");
        assert_eq!(children[1].children()[0].plain(), "3. b");
        assert_eq!(children[2].plain(), "(a) c");
    }
}

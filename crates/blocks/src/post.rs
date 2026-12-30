//! From the blocks found on the pages to those of the document: lists hold
//! their items, figures and tables their captions, and text knows where it
//! goes on. The port of `postprocess/{pages,page_blocks,content,lists}.py`.

mod flow;
mod paragraphs;
mod structured;
mod visual;

use pyext::re;

use crate::block::{BBox, Block, Content, Hints, Kind};
use crate::span::{self, Span};
use crate::table;

/// A page of the document.
#[derive(Clone, Debug, PartialEq, serde::Serialize)]
pub struct Page {
    #[serde(rename = "page_idx")]
    pub index: usize,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub blocks: Vec<Block>,
}

/// In thousandths of the page, if it is in shares.
fn scaled(bbox: &BBox) -> BBox {
    if bbox.iter().all(|v| *v <= 1.0) { bbox.map(|v| v * 1000.0) } else { *bbox }
}

fn box_of(block: &Block) -> BBox {
    scaled(&block.bbox.unwrap_or_default())
}

/// The LaTeX of a formula without the brackets around it.
pub fn clean_formula(latex: &str) -> &str {
    let latex = latex.strip_prefix("\\[").unwrap_or(latex);
    pyext::strip(latex.strip_suffix("\\]").unwrap_or(latex))
}

/// Code without a fence and empty lines around it.
fn clean_code(code: &str) -> String {
    let mut lines = pyext::split_lines(code);
    let trim = |lines: &mut Vec<&str>| {
        let is_blank = |line: &&str| pyext::strip(line).is_empty();
        let first = lines.iter().position(|line| !is_blank(line)).unwrap_or(lines.len());
        lines.drain(..first);
        lines.truncate(lines.iter().rposition(|line| !is_blank(line)).map_or(0, |i| i + 1));
    };
    trim(&mut lines);
    if lines.first().is_some_and(|line| line.starts_with("```")) {
        lines.remove(0);
    }
    if lines.last().is_some_and(|line| pyext::strip(line) == "```") {
        lines.pop();
    }
    trim(&mut lines);
    lines.join("\n")
}

fn normalize(index: usize, block: &mut Block) {
    let kind = block.kind;
    block.index = Some(index);
    match (kind, &mut block.content) {
        (Kind::Image, _) => block.kind = Kind::ImageBody,
        (Kind::Table, _) => block.kind = Kind::TableBody,
        (Kind::Chart, _) => block.kind = Kind::ChartBody,
        (Kind::Code, content) => {
            if let Content::Plain(code) = content {
                *code = clean_code(code);
            }
            block.kind = Kind::CodeBody;
            block.sub_type = Some(kind.name().to_string());
        }
        (Kind::Equation, Content::Plain(latex)) => *latex = clean_formula(latex).to_string(),
        (_, Content::Spans(spans)) => {
            *spans = span::normalize(std::mem::take(spans));
            if kind.is_title() {
                let join = |text: &str| re!(r"\n\s*").sub(" ", text).into_owned();
                *spans = span::map_text(std::mem::take(spans), &join);
            }
            if kind == Kind::Algorithm {
                block.kind = Kind::CodeBody;
                block.sub_type = Some(kind.name().to_string());
            }
        }
        _ => {}
    }
    match kind {
        Kind::DocTitle => block.level = Some(1),
        Kind::ParagraphTitle => block.level = Some(block.level.unwrap_or(2).clamp(2, 6)),
        _ => {}
    }
}

/// How much of `a` lies in `b`.
fn share_in(a: &BBox, b: &BBox) -> f64 {
    let (width, height) = (a[2].min(b[2]) - a[0].max(b[0]), a[3].min(b[3]) - a[1].max(b[1]));
    let area = (a[2] - a[0]) * (a[3] - a[1]);
    if width <= 0.0 || height <= 0.0 || area <= 0.0 { 0.0 } else { width * height / area }
}

/// The list that each block of text belongs to.
fn list_items(blocks: &[Block]) -> Vec<Option<usize>> {
    let lists: Vec<usize> = (0..blocks.len()).filter(|i| blocks[*i].kind == Kind::List).collect();
    let list_of = |block: &Block| {
        let is_item = matches!(block.kind, Kind::Text | Kind::RefText);
        let mut lists = lists.iter().copied().filter(|_| is_item);
        lists.find(|list| share_in(&box_of(block), &box_of(&blocks[*list])) >= 0.8)
    };
    blocks.iter().map(list_of).collect()
}

/// A list with its items: text before references.
fn fill_list(mut list: Block, mut items: Vec<Block>) -> Block {
    items.sort_by_key(|item| item.kind == Kind::RefText);
    let first = items[0].kind;
    let count = items.iter().filter(|item| item.kind == first).count();
    let kind = if count * 2 >= items.len() { first } else { Kind::RefText };
    list.sub_type = Some(kind.name().to_string());
    list.content = Content::Blocks(items);
    list
}

/// The entries of a table of contents, one per line.
pub fn split_index(index: &mut Block) {
    let mut entries = Vec::new();
    if let Content::Spans(spans) = &index.content {
        let spans = span::normalize(spans.clone());
        let mut start = 0;
        for line in span::plain(&spans).split('\n') {
            let end = start + pyext::len(line);
            let content = span::slice(&spans, start, end);
            if !content.is_empty() {
                entries.push(Block::new(Kind::Text, None, Content::Spans(content)));
            }
            start = end + 1;
        }
    }
    index.content = Content::Blocks(entries);
}

/// Names the language of code that has none.
pub type GuessLanguage<'a> = &'a dyn Fn(&str) -> String;

fn finish_code(code: &mut Block, guess: GuessLanguage) {
    let is_algorithm = code.sub_type.as_deref() == Some(Kind::Algorithm.name());
    let Some(body) = code.children_mut().iter_mut().find(|child| child.kind == Kind::CodeBody) else { return };
    if is_algorithm {
        body.kind = Kind::AlgorithmBody;
        return;
    }
    let text = body.plain();
    let known = code.language.as_deref().map(pyext::strip).filter(|name| !name.is_empty());
    code.language = Some(known.map_or_else(|| guess(&text), String::from));
}

/// The blocks of a page as they stand in the document, in order.
fn arrange(blocks: Vec<Block>, guess: GuessLanguage) -> Vec<Block> {
    if blocks.iter().any(|block| block.hints.structure.is_some()) {
        return structured::arrange(blocks, guess);
    }
    arrange_plain(blocks, guess)
}

/// The same for blocks that only have an order.
fn arrange_flow(mut blocks: Vec<Block>, guess: GuessLanguage) -> Vec<Block> {
    blocks.iter_mut().enumerate().for_each(|(index, block)| normalize(index, block));
    flow::find_captions(&mut blocks);
    let all: Vec<usize> = (0..blocks.len()).collect();
    let owners = visual::owners(&blocks, &all, false);
    blocks.iter_mut().filter(|b| b.kind == Kind::List).for_each(flow::mark_items);
    group(blocks, &owners, guess)
}

/// The same for blocks of which no structure of the file knows.
fn arrange_plain(mut blocks: Vec<Block>, guess: GuessLanguage) -> Vec<Block> {
    blocks.iter_mut().enumerate().for_each(|(index, block)| normalize(index, block));
    // Stamps on tables take no part in what belongs to what.
    let is_seal = |block: &Block| {
        block.kind == Kind::ImageBody
            && block.sub_type.as_deref() == Some("seal")
            && blocks.iter().any(|t| t.kind == Kind::TableBody && table::has_seal(t, block))
    };
    let seals: Vec<bool> = blocks.iter().map(is_seal).collect();
    visual::find_captions(&mut blocks, &seals);
    let lists = list_items(&blocks);
    let has_items = |list: usize| lists.contains(&Some(list));
    let is_related = |i: usize| !seals[i] && (blocks[i].kind != Kind::List || has_items(i));
    let related: Vec<usize> = (0..blocks.len()).filter(|i| is_related(*i)).collect();
    let owners = visual::owners(&blocks, &related, true);
    let owners: Vec<Option<usize>> = lists.iter().zip(owners).map(|(list, owner)| list.or(owner)).collect();
    let mut out = group(blocks, &owners, guess);
    out.retain(|block| block.kind != Kind::List || !block.children().is_empty());
    out.iter_mut().filter(|block| block.kind == Kind::Index).for_each(split_index);
    out
}

/// Puts blocks into those that they belong to.
fn group(blocks: Vec<Block>, owners: &[Option<usize>], guess: GuessLanguage) -> Vec<Block> {
    let mut parts: Vec<Vec<Block>> = blocks.iter().map(|_| Vec::new()).collect();
    let mut rest: Vec<Option<Block>> = Vec::new();
    for (mut block, owner) in blocks.into_iter().zip(owners) {
        if let Some(owner) = owner {
            parts[*owner].push(block);
            rest.push(None);
            continue;
        }
        if visual::part(block.kind).is_some() {
            block.kind = Kind::Text;
        }
        rest.push(Some(block));
    }
    let mut out = Vec::new();
    for (block, parts) in rest.into_iter().zip(parts) {
        let Some(mut block) = block else { continue };
        if block.kind == Kind::List && !parts.is_empty() {
            block = fill_list(block, parts);
        } else if visual::whole(block.kind).is_some() {
            block = visual::group(block, parts);
            if block.kind == Kind::Code {
                finish_code(&mut block, guess);
            }
        }
        out.push(block);
    }
    out
}

/// Forgets what only these steps needed, and joins what looks the same.
fn finish(block: &mut Block) {
    block.hints = Hints::default();
    if let Content::Spans(spans) = &mut block.content {
        *spans = span::normalize(std::mem::take(spans));
    }
    block.children_mut().iter_mut().for_each(finish);
}

/// The pages of a document from the blocks found on them, each with its number.
pub fn pages(mut found: Vec<(usize, Vec<Block>)>, guess: GuessLanguage) -> Vec<Page> {
    let has_boxes = found.iter().flat_map(|(_, blocks)| blocks).any(|block| block.bbox.is_some());
    if !has_boxes {
        flow::number_titles(&mut found);
        flow::point_entries(&mut found);
    }
    let arrange = if has_boxes { arrange } else { arrange_flow };
    let arranged = found.into_iter().map(|(index, blocks)| (index, arrange(blocks, guess)));
    let mut pages: Vec<(usize, Vec<Block>)> = arranged.collect();
    if has_boxes {
        paragraphs::mark_continued(&mut pages);
        table::mark_continued(&mut pages);
        structured::mark_continued(&mut pages);
    }
    for block in pages.iter_mut().flat_map(|(_, blocks)| blocks) {
        finish(block);
        if block.kind.parts().is_some() {
            block.bbox = block.enclosing();
        }
    }
    pages.into_iter().map(|(index, blocks)| Page { index, blocks }).collect()
}

/// Spans as they stand in blocks of running text.
pub fn text_block(kind: Kind, bbox: BBox, spans: Vec<Span>) -> Block {
    Block::new(kind, Some(bbox), Content::Spans(spans))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn code_without_fence() {
        assert_eq!(clean_code("\n```rust\n\nlet a;\n```\n\n"), "let a;");
        assert_eq!(clean_formula("\\[ x \\]"), "x");
    }

    #[test]
    fn lists_and_captions() {
        let block = |kind, y0: f64, y1: f64, text: &str| {
            let content =
                if kind == Kind::Table { Content::Plain(text.into()) } else { Content::Spans(vec![Span::text(text)]) };
            Block::new(kind, Some([0.1, y0, 0.9, y1]), content)
        };
        let blocks = vec![
            block(Kind::List, 0.1, 0.3, "x"),
            block(Kind::Text, 0.1, 0.2, "- a"),
            block(Kind::Text, 0.2, 0.3, "- b"),
            block(Kind::Caption, 0.4, 0.42, "Table 1"),
            block(Kind::Table, 0.43, 0.6, "<table></table>"),
            block(Kind::Index, 0.7, 0.8, "a\nb"),
        ];
        let page = &pages(vec![(0, blocks)], &|_| "txt".into())[0];
        let kinds: Vec<_> = page.blocks.iter().map(|b| (b.kind, b.children().len(), b.index)).collect();
        assert_eq!(kinds, [(Kind::List, 2, Some(0)), (Kind::Table, 2, Some(4)), (Kind::Index, 2, Some(5))]);
        assert_eq!(page.blocks[1].bbox, Some([0.1, 0.4, 0.9, 0.6]));
        assert_eq!(page.blocks[1].children()[0].kind, Kind::TableCaption);
    }
}

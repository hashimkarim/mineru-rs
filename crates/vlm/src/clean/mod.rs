//! Turns the model's answers into the content of blocks: the port of
//! `post_process/__init__.py`.

mod chart;
mod equation;
mod figure;
mod mermaid;
mod otsl;
mod text;

use blocks::block::Kind;
use pyext::log::Logger;

use crate::Block;
use crate::layout::cover;
use crate::tables::unmask;

const LOG: Logger = Logger("vlm");

/// A picture that turned out to be a table.
fn table_of(text: &str) -> String {
    let bare = pyext::strip(text);
    let lower = bare.to_lowercase();
    if lower.starts_with("<table") && lower.ends_with("</table>") {
        return bare.into();
    }
    if let Some(html) = figure::table_html(text) {
        return html;
    }
    let html = otsl::to_html(text);
    if html.is_empty() && !bare.is_empty() {
        LOG.warning("the table in a picture is in no known form");
    }
    html
}

fn read_figure(block: &mut Block, answer: &str) {
    let figure = figure::read(answer);
    let content = match &*figure.class {
        "pure_table" => {
            block.kind = Kind::Table;
            text::mark_formulas(&table_of(&figure.content))
        }
        "pure_formula" => {
            block.kind = Kind::Equation;
            figure.content
        }
        "chart" => {
            block.kind = Kind::Chart;
            block.sub_type = Some(figure.sub_class);
            figure.content
        }
        class => {
            block.kind = Kind::Image;
            let is_natural = class == "natural_image";
            block.sub_type = Some(figure.class);
            if is_natural || figure.content.is_empty() { figure.caption } else { figure.content }
        }
    };
    block.content = Some(content);
}

/// Whether a block is dropped if the model says that it has no text.
fn needs_text(kind: Kind) -> bool {
    use Kind::*;
    !matches!(kind, Image | Chart | Table | Equation | List | ImageBlock | EquationBlock)
}

/// The formulas in each block of several.
fn stacks(blocks: &[Block]) -> Vec<(usize, Vec<usize>)> {
    let is = |kind: Kind| blocks.iter().enumerate().filter(move |(_, b)| b.kind == kind);
    is(Kind::EquationBlock)
        .map(|(at, outer)| {
            let inner = is(Kind::Equation).filter(|(_, b)| cover(&b.bbox, &outer.bbox) > 0.9);
            (at, inner.map(|(i, _)| i).collect::<Vec<_>>())
        })
        .filter(|(_, inner)| inner.len() > 1)
        .collect()
}

/// Joins formulas that belong together, and drops the blocks around them.
/// `None` if one of them was not read.
fn join_formulas(blocks: &[Block]) -> Option<Vec<Block>> {
    let stacks = stacks(blocks);
    let mut out = Vec::with_capacity(blocks.len());
    for (at, block) in blocks.iter().enumerate() {
        if stacks.iter().any(|(_, inner)| inner.contains(&at)) {
            continue;
        }
        if let Some((_, inner)) = stacks.iter().find(|(outer, _)| *outer == at) {
            let lines: Option<Vec<&str>> = inner.iter().map(|i| blocks[*i].content.as_deref()).collect();
            let content = Some(equation::stack(&lines?));
            out.push(Block { angle: block.angle, content, ..Block::new(Kind::Equation, block.bbox) });
        } else if block.kind != Kind::EquationBlock {
            out.push(block.clone());
        }
    }
    Some(out)
}

/// The blocks of a page as they are after the model read them.
pub fn clean(mut blocks: Vec<Block>) -> Vec<Block> {
    for block in &mut blocks {
        let Some(answer) = block.content.take_if(|answer| !answer.is_empty()) else { continue };
        match block.kind {
            Kind::Table => {
                let html = unmask(otsl::to_html(&answer), &block.tokens);
                block.content = Some(text::mark_formulas(&html));
            }
            Kind::Image | Kind::Chart => read_figure(block, &answer),
            _ => block.content = Some(answer),
        }
    }
    let is_silent = |block: &Block| block.content.as_deref().is_some_and(|c| pyext::strip(c) == "[Non-Text]");
    for block in &mut blocks {
        if block.kind == Kind::ListItem {
            block.kind = Kind::Text;
        }
        if is_silent(block) && matches!(block.kind, Kind::Header | Kind::Footer) {
            block.content = Some(String::new());
        }
        if let Some(content) = block.content.as_mut().filter(|content| !content.is_empty()) {
            match block.kind {
                Kind::Equation => *content = equation::repair(content),
                Kind::Text => *content = text::repair(content),
                _ => {}
            }
        }
    }
    let heard: Vec<Block> = blocks.iter().filter(|b| !is_silent(b) || !needs_text(b.kind)).cloned().collect();
    // As in Python, all blocks stay if formulas cannot be joined.
    if let Some(joined) = join_formulas(&heard) {
        blocks = joined;
        for block in blocks.iter_mut().filter(|b| b.kind == Kind::Equation) {
            if let Some(content) = block.content.as_mut().filter(|content| !content.is_empty()) {
                *content = equation::add_brackets(content);
            }
        }
    }
    blocks.retain(|block| !(block.kind == Kind::Image && block.is_absorbed));
    blocks.iter_mut().for_each(|block| block.tokens.clear());
    blocks
}

#[cfg(test)]
mod tests {
    use super::*;

    fn block(kind: Kind, bbox: [f64; 4], content: &str) -> Block {
        Block { content: Some(content.into()), ..Block::new(kind, bbox) }
    }

    #[test]
    fn joins_formulas() {
        let outer = Block::new(Kind::EquationBlock, [0.0, 0.0, 1.0, 0.5]);
        let a = block(Kind::Equation, [0.1, 0.1, 0.9, 0.2], r"\[a\]");
        let b = block(Kind::Equation, [0.1, 0.3, 0.9, 0.4], "b");
        let blocks = clean(vec![outer.clone(), a.clone(), b]);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].content.as_deref(), Some("\\[\n\\begin{array}{l} a \\\\ b \\\\ \\end{array}\n\\]"));
        let unread = Block::new(Kind::Equation, [0.1, 0.3, 0.9, 0.4]);
        assert_eq!(clean(vec![outer, a, unread]).len(), 3);
    }

    #[test]
    fn silent_blocks() {
        let at = [0.0, 0.0, 1.0, 1.0];
        let blocks = clean(vec![block(Kind::Text, at, " [Non-Text]"), block(Kind::Header, at, "[Non-Text]")]);
        assert_eq!(blocks.len(), 1);
        assert_eq!(blocks[0].content.as_deref(), Some(""));
    }
}

//! Puts the blocks found on pages into one form, whichever step found them:
//! the port of `backend/analysis/pdf/normalization.py`.

use blocks::block::{BBox, Block, Content, Kind};
use blocks::normalize;
use blocks::span::{self, Span};
use pyext::re;

use crate::visuals;

/// Text with `\(…\)` as spans. With `keeps_indent` only empty lines and
/// spaces at the end go, else all around it.
pub fn natural_language(text: &str, keeps_indent: bool) -> Vec<Span> {
    let text =
        if keeps_indent { pyext::rstrip(&re!(r"\A(?:[^\S\n]*\n)+").sub("", text)).to_string() } else { text.into() };
    let mut out = Vec::new();
    let mut at = 0;
    let mut open = None;
    for (start, c) in text.match_indices(['(', ')']) {
        // The bracket is a delimiter after an odd number of backslashes.
        let slashes = text[..start].bytes().rev().take_while(|b| *b == b'\\').count();
        if slashes % 2 == 0 {
            continue;
        }
        match (c, open) {
            ("(", None) => open = Some(start),
            (")", Some(begin)) => {
                span::push_text(&mut out, &text[at..begin - 1], span::Styles::NONE);
                span::push_equation(&mut out, &text[begin + 1..start - 1]);
                at = start + 1;
                open = None;
            }
            _ => {}
        }
    }
    span::push_text(&mut out, &text[at..], span::Styles::NONE);
    if keeps_indent { out } else { span::strip(&out) }
}

fn is_valid(bbox: &BBox) -> bool {
    bbox.iter().all(|v| (0.0..=1.0).contains(v)) && bbox[2] > bbox[0] && bbox[3] > bbox[1]
}

/// Whether a kind has lines that say how its text may go on.
fn has_lines(kind: Kind) -> bool {
    use Kind::*;
    matches!(kind, Text | RefText | DocTitle | ParagraphTitle | Caption | Footnote)
}

pub fn is_natural(kind: Kind) -> bool {
    use Kind::*;
    has_lines(kind) || matches!(kind, AsideText | Header | Footer | PageNumber | PageFootnote | List | Index)
}

/// The blocks of a page as the document is made from them. Returns which
/// blocks have pictures that were turned, and from which angle.
pub fn finish(blocks: &mut Vec<Block>) -> Vec<(usize, i32)> {
    for block in blocks.iter_mut() {
        if block.kind == Kind::Phonetic {
            block.kind = Kind::Text;
        }
        let Content::Plain(text) = &block.content else { continue };
        if block.kind == Kind::Equation {
            block.content = Content::Plain(blocks::post::clean_formula(text).to_string());
        } else if is_natural(block.kind) {
            block.content = Content::Spans(natural_language(text, false));
        } else if block.kind == Kind::Code {
            let spans = natural_language(text, true);
            if spans.iter().any(|span| matches!(span, Span::Equation { .. })) {
                block.kind = Kind::Algorithm;
                block.content = Content::Spans(spans);
            }
        }
    }
    blocks.retain_mut(|block| {
        if !has_lines(block.kind) {
            return true;
        }
        let bbox = block.bbox.filter(is_valid);
        let lines = block.hints.lines.as_ref().filter(|lines| !lines.is_empty() && lines.iter().all(is_valid));
        if pyext::strip(&block.plain()).is_empty() || lines.is_none() && bbox.is_none() {
            return false;
        }
        if lines.is_none() {
            block.hints.lines = Some(bbox.into_iter().collect());
        }
        true
    });
    let has_picture = |b: &Block| visuals::is_visual(b.kind) && b.image.inline.is_some();
    let turned = |b: &Block| has_picture(b) && matches!(b.hints.angle, 90 | 180 | 270);
    let turns = blocks.iter().enumerate().filter(|(_, b)| turned(b)).map(|(i, b)| (i, b.hints.angle)).collect();
    blocks.iter_mut().for_each(|block| block.hints.angle = 0);
    normalize::normalize(blocks);
    turns
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_in_text() {
        let spans = natural_language(r" a \(x\) \\(b\) ", false);
        let x = Span::Equation { content: "x".into() };
        assert_eq!(spans, [Span::text("a "), x, Span::text(r" \\(b\)")]);
        assert_eq!(natural_language("\n  \n  a\n", true), [Span::text("  a")]);
    }
}

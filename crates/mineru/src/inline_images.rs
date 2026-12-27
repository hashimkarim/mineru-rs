//! Finds where small pictures stand in a text and links them there: the port
//! of `backend/analysis/pdf/text/inline_images.py` and
//! `backend/postprocess/inline_images.py`.

use blocks::block::{Block, Content, InlineImages, Kind};
use blocks::post::Page;
use blocks::span::{Span, Styles};
use native::geom::{self, BBox, Size};
use unicode_normalization::UnicodeNormalization;

use crate::lines::{Form, Line, Piece};

/// A picture this large, against the text, is no part of it.
const MAX_AREA: f64 = 0.25;
/// So much of a picture lies in the text.
const MIN_INSIDE: f64 = 0.7;

fn compact(text: &str) -> String {
    text.chars().filter(|c| !pyext::is_space(*c)).collect()
}

fn normal(text: &str) -> String {
    text.nfkc().collect()
}

/// The boxes of the small pictures that follow a text and lie in it.
pub fn candidates(blocks: &[Block], at: usize) -> Vec<BBox> {
    let Some(body) = blocks[at].bbox else { return Vec::new() };
    let area = geom::width(&body) * geom::height(&body);
    let small = |block: &Block| {
        let bbox = block.bbox.filter(|_| block.kind == Kind::Image && block.sub_type.is_none())?;
        let is_part =
            geom::width(&bbox) * geom::height(&bbox) <= area * MAX_AREA && geom::share_in(&bbox, &body) >= MIN_INSIDE;
        is_part.then_some(bbox)
    };
    blocks[at + 1..].iter().map_while(small).collect()
}

/// Between which characters of the lines the pictures stand. `None` if that is
/// not certain.
pub fn locate(lines: &[Line], boxes: &[BBox], size: Size) -> Option<InlineImages> {
    let pieces = || lines.iter().flat_map(|line| &line.pieces).filter(|p| !pyext::strip(&p.text).is_empty());
    if lines.iter().any(|line| line.is_vertical) || pieces().any(|p| p.form != Form::Text) {
        return None;
    }
    let parts: Vec<(&BBox, String)> = pieces().map(|p| (&p.bbox, compact(&p.text))).collect();
    let mut offsets: Vec<usize> = Vec::new();
    for b in boxes {
        let [x0, y0, x1, y1] = [b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]];
        let middle = (x0 + x1) / 2.0;
        let mut offset = 0;
        let mut is_past = false;
        for (piece, part) in &parts {
            let y = (piece[1] + piece[3]) / 2.0;
            let is_level = y0 <= y && y <= y1;
            if is_level && piece[0] < middle && middle < piece[2] {
                return None;
            }
            if y < y0 || y <= y1 && piece[2] <= middle {
                if is_past {
                    return None;
                }
                offset += pyext::len(part);
            } else {
                is_past = true;
            }
        }
        if offsets.last().is_some_and(|last| offset <= *last) {
            return None;
        }
        offsets.push(offset);
    }
    let text: String = parts.into_iter().map(|(_, part)| part).collect();
    let first = *offsets.first()?;
    // One picture before or after all of the text need not be a part of it.
    let is_apart = first == 0 || boxes.len() == 1 && first == pyext::len(&text);
    (!is_apart).then(|| InlineImages { text, offsets, boxes: boxes.to_vec() })
}

/// Reads the lines of the text again, with the given areas of the page masked.
pub type Reread<'a> = &'a dyn Fn(&[BBox]) -> vision::Result<Vec<Line>>;

/// The same for any block of a page.
pub type RereadBlock<'a> = &'a dyn Fn(&Block, &[BBox]) -> vision::Result<Vec<Line>>;

/// Finds the pictures in a line that was read as one piece, by reading it with
/// the pictures masked. Corrects the text if the pictures were read as
/// characters.
fn locate_masked(line: &mut Piece, boxes: &[BBox], size: Size, read: Reread) -> vision::Result<Option<InlineImages>> {
    let on_page = |b: &BBox| [b[0] * size[0], b[1] * size[1], b[2] * size[0], b[3] * size[1]];
    let masked = read(&boxes.iter().map(on_page).collect::<Vec<_>>())?;
    if masked.len() != 1 || masked[0].pieces.len() != boxes.len() + 1 {
        return Ok(None);
    }
    let group = locate(&masked, boxes, size);
    let Some(group) = group.filter(|g| g.offsets.last().is_some_and(|last| *last != pyext::len(&g.text))) else {
        return Ok(None);
    };
    let expected = normal(&group.text);
    if normal(&compact(&line.text)) != expected {
        let plain = read(&[])?;
        let [plain] = &plain[..] else { return Ok(None) };
        let text = plain.pieces.iter().map(|p| pyext::strip(&p.text)).collect::<Vec<_>>().join(" ");
        if normal(&compact(&text)) != expected {
            return Ok(None);
        }
        line.text = text;
    }
    Ok(Some(group))
}

/// Notes in the texts of a page where pictures stand in them. `read` reads a
/// block of a page with `pixels` pixels again.
pub fn note(
    blocks: &mut [Block],
    lines: &mut [(usize, Vec<Line>)],
    size: Size,
    pixels: Size,
    read: Option<RereadBlock>,
) -> vision::Result<()> {
    for (at, lines) in lines {
        let block = &blocks[*at];
        if block.kind != Kind::Text || block.bbox.is_none() || block.hints.angle != 0 {
            continue;
        }
        let boxes = candidates(blocks, *at);
        if boxes.is_empty() {
            continue;
        }
        let mut found = locate(lines, &boxes, size);
        let is_empty = block.is_plain() && block.plain().is_empty();
        if let (None, Some(read), true, [line]) = (&found, read, boxes.len() > 1 && is_empty, &mut lines[..])
            && let (false, [piece]) = (line.is_vertical, &mut line.pieces[..])
            && piece.form == Form::Text
        {
            found = locate_masked(piece, &boxes, pixels, &|masks| read(block, masks))?;
        }
        blocks[*at].hints.inline_images = found.map(Box::new);
    }
    Ok(())
}

/// Where the pictures stand in the text as it is now, in bytes.
fn cuts(text: &str, group: &InlineImages) -> Option<Vec<usize>> {
    let ends: Vec<usize> =
        text.char_indices().filter(|(_, c)| !pyext::is_space(*c)).map(|(at, c)| at + c.len_utf8()).collect();
    let compact = compact(text);
    let is_same = ends.len() == pyext::len(&group.text) && normal(&compact) == normal(&group.text);
    is_same.then(|| group.offsets.iter().map(|offset| ends[offset - 1]).collect())
}

fn has_only_picture(block: &Block) -> bool {
    matches!(block.children(), [body] if body.kind == Kind::ImageBody && !body.image.is_empty())
}

/// Puts links to the pictures into the texts, and captions with the same name
/// below the pictures. `groups` has what [`note`] found, with the numbers of
/// the page and the block.
pub fn link(pages: &mut [Page], groups: &[((usize, usize), InlineImages)]) {
    for (at, page) in pages.iter_mut().enumerate() {
        let mut number = 0;
        for block in 0..page.blocks.len() {
            let text = &page.blocks[block];
            let Some(index) = text.index.filter(|_| text.kind == Kind::Text) else { continue };
            let Some((_, group)) = groups.iter().find(|(place, _)| *place == (at, index)) else { continue };
            let [Span::Text { content, styles }] = text.spans() else { continue };
            let Some(cuts) = cuts(content, group) else { continue };
            let images = page.blocks[block + 1..].iter().take(cuts.len());
            let is_own = |(image, bbox): (&Block, &BBox)| {
                image.kind == Kind::Image && image.bbox == Some(*bbox) && has_only_picture(image)
            };
            if images.len() != cuts.len() || !images.zip(&group.boxes).all(is_own) {
                continue;
            }
            let part = |from: usize, to: usize| Span::Text { content: content[from..to].into(), styles: *styles };
            let mut spans = Vec::new();
            let mut names = Vec::new();
            let mut start = 0;
            for cut in cuts {
                number += 1;
                let anchor = format!("mineru-inline-p{}-img-{number}", page.index + 1);
                let label = Span::Text { content: format!("[IMG-{number}]"), styles: Styles::NONE };
                if cut > start {
                    spans.push(part(start, cut));
                }
                spans.push(Span::Link { url: format!("#{anchor}"), content: vec![label.clone()] });
                names.push((anchor, label));
                start = cut;
            }
            if start < content.len() {
                spans.push(part(start, content.len()));
            }
            page.blocks[block].content = Content::Spans(spans);
            for (image, (anchor, label)) in page.blocks[block + 1..].iter_mut().zip(names) {
                let mut caption = Block::new(Kind::ImageCaption, None, Content::Spans(vec![label]));
                caption.anchor = Some(anchor);
                if let Content::Blocks(parts) = &mut image.content {
                    parts.insert(0, caption);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_picture_between_words() {
        let piece = |x0: f64, x1: f64, text: &str| Piece::text([x0, 10.0, x1, 20.0], text.into());
        let line = Line {
            bbox: [0.0, 10.0, 90.0, 20.0],
            pieces: vec![piece(0.0, 30.0, "a b"), piece(50.0, 90.0, "c")],
            is_vertical: false,
        };
        let found = locate(&[line], &[[0.35, 0.1, 0.45, 0.2]], [100.0, 100.0]).unwrap();
        assert_eq!((&*found.text, &found.offsets[..]), ("abc", &[2][..]));
        assert_eq!(cuts("a b c", &found), Some(vec![3]));
    }
}

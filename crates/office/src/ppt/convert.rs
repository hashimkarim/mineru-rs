//! From the elements of slides to blocks: the port of `ppt_converter.py`.

use blocks::block::{Block, Content, Image, Kind};
use blocks::span::Span;

use super::shapes::Table;
use super::text::{Mark, Paragraph};
use super::{Element, Presentation, Slide, What};
use crate::Pages;
use crate::nest::Nest;
use crate::rich::{self, Segment};

/// How long the first text of a slide may be to pass for its title.
const MAX_TITLE: usize = 200;

fn segments(paragraph: &Paragraph) -> Vec<Segment> {
    let segment = |run: &super::text::Run| Segment {
        text: run.text.replace('\n', " "),
        styles: run.styles,
        link: run.link.as_deref().map(Into::into),
    };
    paragraph.runs.iter().map(segment).collect()
}

fn spans(paragraph: &Paragraph) -> Vec<Span> {
    rich::spans(segments(paragraph), true)
}

fn block(kind: Kind, content: Vec<Span>) -> Block {
    Block::new(kind, None, Content::Spans(content))
}

fn plain(kind: Kind, text: String) -> Block {
    Block::new(kind, None, Content::Plain(text))
}

/// The blocks of a text, and whether the first plain paragraph is a title.
fn text(paragraphs: &[Paragraph], mut has_title: bool) -> Vec<Block> {
    let mut out = Vec::new();
    let mut lists = Nest::default();
    for paragraph in paragraphs {
        let content = spans(paragraph);
        if content.is_empty() {
            continue;
        }
        let Some(mark) = paragraph.mark else {
            lists.depth = 0;
            let kind = if std::mem::take(&mut has_title) { Kind::ParagraphTitle } else { Kind::Text };
            let mut block = block(kind, content);
            block.level = (kind == Kind::ParagraphTitle).then_some(2);
            out.push(block);
            continue;
        };
        let (is_ordered, start) = match mark {
            Mark::Sign => (false, None),
            Mark::Number(start) => (true, start.map(i64::from)),
        };
        let level = paragraph.depth;
        if lists.get(&mut out, level).is_some_and(|list| list.hints.is_ordered != is_ordered) {
            lists.depth = level;
        }
        lists.open(&mut out, level, || {
            let mut list = Block::new(Kind::List, None, Content::Blocks(Vec::new()));
            list.hints.is_ordered = is_ordered;
            list.hints.start = start;
            list
        });
        lists.inside(&mut out, level).push(block(Kind::Text, content));
    }
    out
}

fn table_html(table: &Table) -> String {
    let mut out = String::from("<table border=\"1\">");
    let mut cells = table.cells.iter().peekable();
    for row in 0..table.rows {
        out += "<tr>";
        while let Some(cell) = cells.next_if(|cell| cell.row == row) {
            out += "<td";
            for (name, size) in [("rowspan", cell.rows), ("colspan", cell.columns)] {
                if size > 1 {
                    out += &format!(" {name}=\"{size}\"");
                }
            }
            let lines = cell.paragraphs.iter().map(|paragraph| rich::html(segments(paragraph), true));
            let lines: Vec<String> = lines.filter(|line| !line.is_empty()).collect();
            out += &format!(">{}</td>", lines.join("<br/>"));
        }
        out += "</tr>";
    }
    out + "</table>"
}

fn blocks(element: Element, is_first_text: bool, height: u32) -> Vec<Block> {
    let single = match element.what {
        What::Text { text: found, is_placeholder } => {
            let may_be_title = |first: &Paragraph| {
                is_first_text
                    && is_placeholder
                    && first.mark.is_none()
                    && element.bbox[1] <= f64::from(height) * 0.35
                    && pyext::len(pyext::strip(&first.text())) <= MAX_TITLE
            };
            let has_title = found.kind == 6 || found.paragraphs.first().is_some_and(may_be_title);
            return text(&found.paragraphs, has_title);
        }
        What::Equation(latex) => plain(Kind::Equation, latex),
        What::Table(table) => plain(Kind::Table, table_html(&table)),
        What::Picture(picture) => {
            let mut block = plain(Kind::Image, String::new());
            block.image = Image { inline: Some(picture), ..Image::default() };
            block
        }
        What::Chart(html, preview) => {
            let mut block = plain(Kind::Chart, html);
            block.image = Image { inline: preview, ..Image::default() };
            block
        }
    };
    vec![single]
}

fn page(slide: Slide, height: u32) -> Vec<Block> {
    let mut has_text = false;
    let (mut boxes, mut parts) = (Vec::new(), Vec::new());
    for element in slide.elements {
        let bbox = element.bbox;
        let is_text = matches!(element.what, What::Text { .. });
        let part = blocks(element, is_text && !has_text, height);
        has_text |= is_text && !part.is_empty();
        if !part.is_empty() {
            boxes.push(bbox);
            parts.push(part);
        }
    }
    let mut out = Vec::new();
    for i in native::order::sort_shapes(&boxes) {
        out.append(&mut parts[i]);
    }
    let notes = slide.notes.iter().map(spans).filter(|content| !content.is_empty());
    out.extend(notes.map(|content| block(Kind::PageFootnote, content)));
    out
}

pub fn pages(presentation: Presentation) -> Pages {
    let height = presentation.size[1];
    let mut pages: Pages = presentation.slides.into_iter().map(|slide| page(slide, height)).collect();
    // The first title of all is that of the presentation.
    if let Some(title) = pages.iter_mut().flatten().find(|block| block.kind == Kind::ParagraphTitle) {
        title.kind = Kind::DocTitle;
        title.level = Some(1);
    }
    pages
}

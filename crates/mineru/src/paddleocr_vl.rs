//! Reads pages for the tier `paddleocr-vl`: the layout model finds the regions
//! of each page, and PaddleOCR-VL reads them.

use std::sync::mpsc;
use std::thread;

use blocks::block::{BBox, Block, Content, Image, Kind, Picture};
use blocks::post::split_index;
use cores::timed;
use imgops::encode_jpeg;
use paddle::{DRAWING, Written, is_blank};
use pdfdoc::Document;
use pyext::re;
use render::files::change_sources;
use vision::layout::Label;
use vision::layout::paddle::regions;

use crate::error::Result;
use crate::found::natural_language;
use crate::lines::in_shares;
use crate::models::Models;
use crate::pdf::Stop;
use crate::window::kind_of;

/// How many pages wait for the large model while it reads one.
const AHEAD: usize = 2;

/// A formula without the signs around it.
fn latex(answer: &str) -> String {
    let mut text = pyext::strip(answer);
    for [open, close] in [[r"\[", r"\]"], [r"\(", r"\)"]] {
        while let Some(rest) = text.strip_prefix(open) {
            text = pyext::strip(rest.strip_suffix(close).unwrap_or(rest));
        }
    }
    text.into()
}

/// A block as the other tiers have it. Its pictures are named and not there
/// yet. `None` for the numbers of formulas.
fn block(found: &paddle::Block, [w, h]: [usize; 2]) -> Option<Block> {
    let kind = match found.label {
        Label::InlineFormula => Kind::Equation,
        label => match kind_of(label)? {
            Kind::FormulaNumber => return None,
            Kind::Caption | Kind::Footnote => Kind::Text,
            kind => kind,
        },
    };
    let (own, size) = (found.bbox.map(|v| v as f64), [w as f64, h as f64]);
    let exact = |at: usize| (own[at] / size[at % 2]).clamp(0.0, 1.0);
    // One that is too thin for three digits keeps all of them.
    let bbox: Option<BBox> = in_shares(&own, size).or_else(|| Some([0, 1, 2, 3].map(exact)));
    let content = if let Some([body, ..]) = kind.parts() {
        let text = match kind {
            Kind::Table => found.content.clone(),
            _ => found.answer.clone(),
        };
        let image = Image { path: found.picture.clone(), ..Image::default() };
        Content::Blocks(vec![Block { image, ..Block::new(body, bbox, Content::Plain(text)) }])
    } else if kind == Kind::Equation {
        Content::Plain(latex(&found.answer))
    } else {
        // Formulas on lines of their own stand in the text here.
        let text = re!(r"(?<!\\)((?:\\\\)*)\\([\[\]])")
            .sub_with(&found.answer, |m| format!("{}\\{}", &m[1], if &m[2] == "[" { "(" } else { ")" }));
        let is_one_line = kind.is_title() || found.label == Label::FigureTitle;
        let text = if is_one_line { paddle::on_one_line(&text) } else { text.into_owned() };
        Content::Spans(natural_language(&text, false))
    };
    let mut block = Block::new(kind, bbox, content);
    block.level = found.level().map(|level| level.min(6) as i64);
    // It was read with the first of its group.
    block.continues = found.image.is_none().then_some(true);
    block.sub_type = match kind {
        Kind::Code => Some(Kind::Code.name().into()),
        _ => (found.label == Label::Seal).then(|| "seal".into()),
    };
    block.language = (kind == Kind::Code).then(|| "txt".into());
    if kind == Kind::Index {
        split_index(&mut block);
    }
    Some(block)
}

/// The blocks of a page as they stand in the document.
fn blocks(page: &paddle::Page) -> Vec<Block> {
    let number = |(index, mut block): (usize, Block)| {
        block.index = Some(index);
        block.children_mut().iter_mut().for_each(|child| child.index = Some(index));
        block
    };
    page.blocks.iter().filter_map(|found| block(found, page.size)).enumerate().map(number).collect()
}

/// Puts the pictures into the Markdown and the blocks.
fn with_pictures(Written { mut markdown, pictures }: Written, blocks: &mut [Block]) -> String {
    let mut bodies: Vec<&mut Block> = blocks.iter_mut().flat_map(|block| block.children_mut()).collect();
    for (name, image) in pictures {
        let source = format!("src=\"{name}\"");
        if !markdown.contains(&source) {
            continue;
        }
        let picture = Picture { format: "jpeg".into(), data: encode_jpeg(&image).into() };
        let embedded = format!("src=\"{}\"", picture.uri());
        markdown = markdown.replace(&source, &embedded);
        for body in &mut bodies {
            if body.image.path.as_ref() == Some(&name) {
                body.image = Image { inline: Some(picture.clone()), ..Image::default() };
            }
            if let (Kind::TableBody, Content::Plain(html)) = (body.kind, &mut body.content) {
                *html = html.replace(&source, &embedded);
            }
        }
    }
    // The model may have written the address of a picture that is not there.
    for body in bodies {
        if let (Kind::TableBody, Content::Plain(html)) = (body.kind, &mut body.content) {
            let forget = |source: &str, _| Ok((!source.starts_with("data:")).then(String::new));
            *html = change_sources(html, forget).expect("nothing is refused");
        }
    }
    markdown
}

/// A page with what it is to be asked about.
fn look(document: &Document, index: usize, models: &Models) -> Result<(paddle::Page, Vec<vlm::Request>)> {
    let (image, _) = timed("drawing pages", || document.draw(index, DRAWING))?;
    let found = if is_blank(&image) {
        Vec::new()
    } else {
        let answer = timed("finding regions", || models.find_for_paddle(&image))?;
        regions(&answer, image.w, image.h)
    };
    let mut page = paddle::Page::new(&image, &found);
    let questions = page.questions();
    Ok((page, questions))
}

/// A file as PaddleOCR's Markdown, and the blocks of its pages.
pub fn read(document: &Document, models: &Models, stop: &Stop) -> Result<(String, Vec<Vec<Block>>)> {
    models.check_paddle()?;
    let (data, count) = (document.data().clone(), document.page_count());
    let engine = models.paddle()?;
    let (mut texts, mut pages) = (Vec::with_capacity(count), Vec::with_capacity(count));
    // The next pages are looked at while the large model reads.
    thread::scope(|scope| {
        let (give, take) = mpsc::sync_channel(AHEAD - 1);
        scope.spawn(move || {
            let document = match Document::open(data) {
                Ok(document) => document,
                Err(e) => return drop(give.send(Err(e.into()))),
            };
            for index in 0..count {
                if give.send(look(&document, index, models)).is_err() {
                    return;
                }
            }
        });
        for found in take {
            stop.check()?;
            let (mut page, questions) = found?;
            let asked = questions.len();
            let answers = if asked == 0 { Vec::new() } else { timed("reading regions", || engine.answer(questions))? };
            if answers.len() != asked {
                let why = "the model did not answer all questions";
                return Err(crate::error::Error::failed(why));
            }
            page.answer(answers);
            let mut blocks = blocks(&page);
            texts.push(with_pictures(page.finish(), &mut blocks));
            pages.push(blocks);
        }
        Result::Ok(())
    })?;
    Ok((texts.join("\n\n"), pages))
}

#[cfg(test)]
mod tests {
    use blocks::span::Span;

    use super::*;

    fn found(label: Label, bbox: [i64; 4], answer: &str) -> paddle::Block {
        paddle::Block {
            label,
            bbox,
            quad: Default::default(),
            image: Some(imgops::Rgb::new(1, 1, [0; 3])),
            group: None,
            content: answer.into(),
            answer: answer.into(),
            picture: None,
        }
    }

    #[test]
    fn regions_as_blocks() {
        let of = |label, answer: &str| block(&found(label, [100, 100, 300, 200], answer), [1000, 1000]);
        let text = of(Label::Text, r"cost $5 \(x\)").unwrap();
        assert_eq!(text.bbox, Some([0.1, 0.1, 0.3, 0.2]));
        assert_eq!(text.content, Content::Spans(vec![Span::text("cost $5 "), Span::Equation { content: "x".into() }]));
        assert_eq!(of(Label::DisplayFormula, r"\[\[x\\[2pt]\]\]").unwrap().plain(), r"x\\[2pt]");
        let title = of(Label::ParagraphTitle, "2.1 Data-\nsets").unwrap();
        assert_eq!((title.plain().as_str(), title.level), ("2.1 Datasets", Some(3)));
        assert_eq!(of(Label::FigureTitle, "Figure 1").unwrap().kind, Kind::Text);
        assert!(of(Label::FormulaNumber, "(1)").is_none());
    }

    #[test]
    fn every_region_has_a_place() {
        let of = |bbox| block(&found(Label::Text, bbox, ""), [5000, 5000]).unwrap().bbox.unwrap();
        assert_eq!(of([4999, 0, 5001, 5000]), [0.9998, 0.0, 1.0, 1.0]);
    }

    #[test]
    fn a_text_that_was_read_with_another() {
        let mut second = found(Label::Text, [0, 0, 5, 5], "");
        second.image = None;
        assert_eq!(block(&second, [10, 10]).unwrap().continues, Some(true));
    }
}

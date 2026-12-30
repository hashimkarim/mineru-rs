//! Reads pages for the tier `paddleocr-vl`: the layout model finds the regions
//! of each page, and PaddleOCR-VL reads them.

use std::sync::mpsc;
use std::thread;

use base64::Engine as _;
use base64::prelude::BASE64_STANDARD;
use blocks::block::Block;
use cores::timed;
use imgops::encode_jpeg;
use paddle::{DRAWING, Written, is_blank};
use pdfdoc::Document;
use vision::layout::paddle::regions;
use vision::{Error, Result};

use crate::models::Models;
use crate::pdf::Stop;

/// How many pages wait for the large model while it reads one.
const AHEAD: usize = 2;

/// The Markdown with its pictures in it.
fn with_pictures(Written { mut markdown, pictures }: Written) -> String {
    for (name, image) in pictures {
        let name = format!("src=\"{name}\"");
        if markdown.contains(&name) {
            let data = BASE64_STANDARD.encode(encode_jpeg(&image));
            markdown = markdown.replace(&name, &format!("src=\"data:image/jpeg;base64,{data}\""));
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
        let answer = timed("finding regions", || models.layout()?.read_for_paddle(&image))?;
        regions(&answer, image.w, image.h)
    };
    let mut page = paddle::Page::new(&image, &found);
    let questions = page.questions();
    Ok((page, questions))
}

/// The pages of a file as Markdown. They have no blocks as in the other tiers.
pub fn read(document: &Document, models: &Models, stop: &Stop) -> crate::error::Result<(String, Vec<Vec<Block>>)> {
    models.check_paddle()?;
    let (data, count) = (document.data().clone(), document.page_count());
    let engine = models.paddle()?;
    let mut texts = Vec::with_capacity(count);
    // The next pages are looked at while the large model reads.
    thread::scope(|scope| {
        let (give, take) = mpsc::sync_channel(AHEAD - 1);
        scope.spawn(move || {
            let document = match Document::open(data) {
                Ok(document) => document,
                Err(e) => return drop(give.send(Err(Error::from(e)))),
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
            texts.push(with_pictures(page.finish()));
        }
        crate::error::Result::Ok(())
    })?;
    Ok((texts.join("\n\n"), vec![Vec::new(); count]))
}

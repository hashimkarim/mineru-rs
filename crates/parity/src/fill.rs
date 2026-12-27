use ::native::geom::Size;
use ::native::pipeline;
use ::native::repair::Candidate;
use blocks::block::{Block, Content, Kind};
use mineru::{layout, transcribe, visuals};
use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};

use crate::digest;

fn show(block: &Block) -> Value {
    let content = match &block.content {
        Content::Plain(text) => json!(text),
        Content::Spans(spans) => json!(spans),
        Content::Blocks(blocks) => blocks.iter().map(show).collect(),
    };
    // Tables and other blocks without lines have none in Python either.
    let lines = block.hints.lines.as_deref().filter(|_| block.kind != Kind::Table);
    let picture = block.image.inline.as_ref().map(|p| digest(p.uri().as_bytes()));
    json!([block.kind.name(), block.bbox, block.hints.angle, block.sub_type, content, lines, picture])
}

/// Every page laid out with the layout model as if it were doubtful: the
/// blocks, the characters that no region holds, and whether they may replace
/// those of the native steps at three degrees of confidence.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let most = std::env::var("PAGES").map_or(20, |n| n.parse().expect("a number of pages"));
    let inputs = pipeline::read(&document, None).expect("readable pages");
    let pages = pipeline::analyze(pipeline::collect(inputs, &document), &[], &document, &mut ());
    let model = crate::layout::model();
    let text = crate::read::model().expect("the text model");
    let line = |(index, page): (usize, pipeline::PageBlocks)| {
        let mut old: Vec<Block> = page.blocks.into_iter().map(Into::into).collect();
        blocks::normalize::normalize(&mut old);
        let (image, scale) = document.draw(index, Options::default()).expect("a page that can be drawn");
        let found = model.read(&[&image]).expect("a result").remove(0);
        let size: Size = page.size;
        let read = |lines: &[Candidate]| transcribe::read_lines(&text, lines, &image, scale, size).expect("a reading");
        let mut new = layout::refill(&document, index, &old, &found, &image, Some(&read)).expect("a new layout");
        let is_kept = [0.3, 0.62, 0.9].map(|confidence| layout::objection(&old, &new, confidence).is_none());
        let has_pictures = visuals::attach(&mut new.blocks, &image).is_some();
        json!({
            "file": path, "page": index, "blocks": new.blocks.iter().map(show).collect::<Value>(),
            "lost": new.lost, "may_replace": is_kept, "has_pictures": has_pictures,
        })
    };
    pages.into_iter().enumerate().take(most).map(line).collect()
}

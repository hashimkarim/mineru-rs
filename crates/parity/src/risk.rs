use ::native::pipeline;
use ::native::risk::{self, Proof};
use blocks::block::Block;
use pdfdoc::Document;
use serde_json::{Value, json};

/// How far the blocks of each page can be trusted, from the native steps alone.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let inputs = pipeline::read(&document, None).expect("readable pages");
    let sources = pipeline::collect(inputs, &document);
    let mut pages = pipeline::analyze(sources, &[], &document, &mut ());
    risk::forget_repeated(pages.iter_mut().map(|page| &mut page.risk));
    let judge = |(index, page): (usize, pipeline::PageBlocks)| {
        let mut blocks: Vec<Block> = page.blocks.into_iter().map(Into::into).collect();
        blocks::normalize::normalize(&mut blocks);
        let found = risk::assess(&blocks, Some((&page.risk, &Proof::new(page.size, index, &document))));
        json!({"file": path, "page": index, "points": found.points, "domains": found.domains})
    };
    pages.into_iter().enumerate().map(judge).collect()
}

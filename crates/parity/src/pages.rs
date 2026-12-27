use ::native::pipeline;
use blocks::block::Block;
use pdfdoc::Document;
use render::Mode;
use render::markdown::{self, Options};
use serde_json::{Value, json};

/// The pages of the document as they come from the native steps alone, and
/// their Markdown.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let inputs = pipeline::read(&document).expect("readable pages");
    let sources = pipeline::collect(inputs, &document);
    let found = pipeline::analyze(sources, &[], &document, &mut ()).into_iter().map(|page| {
        let mut blocks: Vec<Block> = page.blocks.into_iter().map(Into::into).collect();
        blocks::normalize::normalize(&mut blocks);
        mineru::found::finish(&mut blocks);
        blocks
    });
    let pages = blocks::post::pages(found.enumerate().collect(), &|_| "txt".into());
    let markdown =
        [Mode::Default, Mode::Full].map(|mode| markdown::render(&pages, &Options { mode, ..Options::default() }));
    let pages = pages.iter().map(|page| json!({"file": path, "page": page}));
    pages.chain([json!({"file": path, "markdown": markdown})]).collect()
}

use ::native::pipeline;
use ::native::repair::Transcriber;
use blocks::block::Block;
use mineru::language::Guesser;
use mineru::transcribe::PageReader;
use pdfdoc::Document;
use pdfdoc::render::Options as RenderOptions;
use render::Mode;
use render::markdown::{self, Options};
use serde_json::{Value, json};

/// The pages of the document as they come from the native steps alone, and
/// their Markdown.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    match Document::open(data.into()) {
        Ok(document) => pages(path, &document, None),
        Err(_) => vec![json!({"file": path, "error": true})],
    }
}

/// The same with the lines that lack characters read from the picture.
/// Files without such lines are left out.
pub fn repaired(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let lacks = |index| document.read_text(index).expect("a readable page").is_some_and(|t| !t.unmapped.is_empty());
    if !(0..document.page_count()).any(lacks) {
        return vec![json!({"file": path, "complete": true})];
    }
    let models = crate::models();
    let reader = PageReader { models: &models, drawing: RenderOptions::default() };
    pages(path, &document, Some(&reader))
}

fn pages(path: &str, document: &Document, transcriber: Option<&dyn Transcriber>) -> Vec<Value> {
    let inputs = pipeline::read(document, transcriber).expect("readable pages");
    let sources = pipeline::collect(inputs, document);
    let found = pipeline::analyze(sources, &[], document, &mut ()).into_iter().map(|page| {
        let mut blocks: Vec<Block> = page.blocks.into_iter().map(Into::into).collect();
        blocks::normalize::normalize(&mut blocks);
        mineru::found::finish(&mut blocks);
        blocks
    });
    let languages = Guesser::default();
    let pages = blocks::post::pages(found.enumerate().collect(), &|code| languages.guess(code));
    let markdown =
        [Mode::Default, Mode::Full].map(|mode| markdown::render(&pages, &Options { mode, ..Options::default() }));
    let pages = pages.iter().map(|page| json!({"file": path, "page": page}));
    pages.chain([json!({"file": path, "markdown": markdown})]).collect()
}

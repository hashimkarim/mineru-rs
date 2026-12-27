use std::path::PathBuf;

use blocks::block::Block;
use blocks::document::Tier;
use mineru::pdf::{Options, convert};
use render::markdown;
use serde_json::{Value, json};

/// What the program writes for a file with the tier `flash`: the Markdown
/// with its pictures, and the middle JSON.
pub fn flash(path: &str) -> Vec<Value> {
    let models = PathBuf::from(std::env::var("MODELS").expect("MODELS is set"));
    let data = std::fs::read(path).expect("a readable file");
    let mut document = match convert(data, &Options::new(Tier::Flash, models)) {
        Ok(document) => document,
        Err(e) => return vec![json!({"file": path, "error": e.code.name()})],
    };
    let markdown = markdown::render(&document.pages, &markdown::Options::default());
    fn forget_pictures(block: &mut Block) {
        block.image.inline = None;
        block.children_mut().iter_mut().for_each(forget_pictures);
    }
    document.pages.iter_mut().flat_map(|page| &mut page.blocks).for_each(forget_pictures);
    vec![json!({"file": path, "middle": document}), json!({"file": path, "markdown": markdown})]
}

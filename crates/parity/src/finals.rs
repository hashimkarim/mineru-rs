use std::io::{Cursor, Read};

use blocks::block::Block;
use blocks::document::Tier;
use mineru::input;
use mineru::pdf::Options;
use mineru::selection::Selection;
use render::markdown;
use serde_json::{Value, json};

fn extension(path: &str) -> &str {
    path.rsplit_once('.').map_or("", |(_, extension)| extension)
}

/// What the program writes for a file: the Markdown with its pictures, and
/// the middle JSON.
pub fn lines(path: &str, tier: Tier) -> Vec<Value> {
    let models = crate::models();
    let data = std::fs::read(path).expect("a readable file");
    let mut document = match input::convert(data, extension(path), &models, &Options::new(tier)) {
        Ok(document) => document,
        Err(e) => {
            eprintln!("{e}");
            return vec![json!({"file": path, "error": e.code.name()})];
        }
    };
    let markdown = markdown::render(&document.pages, &markdown::Options::default());
    fn forget_pictures(block: &mut Block) {
        block.image.inline = None;
        block.children_mut().iter_mut().for_each(forget_pictures);
    }
    document.pages.iter_mut().flat_map(|page| &mut page.blocks).for_each(forget_pictures);
    vec![json!({"file": path, "middle": document}), json!({"file": path, "markdown": markdown})]
}

/// Each file in the archives that the program writes, for the whole file and
/// for some of its pages.
pub fn archives(path: &str, tier: Tier) -> Vec<Value> {
    let models = crate::models();
    let mut out = Vec::new();
    for pages in ["", "1,3-4,r2"] {
        let mut options = Options::new(tier);
        options.pages = Selection::parse(pages).expect("a valid selection");
        let data = std::fs::read(path).expect("a readable file");
        let archive = match input::convert(data, extension(path), &models, &options) {
            Ok(document) => mineru_cli::output::zip(document, &Default::default()).expect("an archive"),
            Err(e) => {
                out.push(json!({"file": path, "pages": pages, "error": e.code.name()}));
                continue;
            }
        };
        let mut archive = zip::ZipArchive::new(Cursor::new(archive)).expect("a readable archive");
        for index in 0..archive.len() {
            let mut file = archive.by_index(index).expect("a file in it");
            let name = file.name().to_string();
            let mut data = Vec::new();
            file.read_to_end(&mut data).expect("a readable file in it");
            let content = match name.rsplit('.').next() {
                Some("json") => serde_json::from_slice(&data).expect("JSON"),
                Some("md") => json!(String::from_utf8(data).expect("UTF-8")),
                _ => json!({"size": data.len(), "digest": crate::digest(&data)}),
            };
            out.push(json!({"file": path, "pages": pages, "name": name, "content": content}));
        }
    }
    out
}

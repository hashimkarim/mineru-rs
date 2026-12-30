use std::io::{Cursor, Read};

use blocks::block::Block;
use blocks::document::Tier;
use mineru::apart::Held;
use mineru::input::{self, Form, Origin, Output};
use mineru::pdf::Options;
use mineru::selection::Selection;
use render::markdown;
use serde_json::{Value, json};

/// What the program writes for a file: the Markdown with its pictures, and
/// the middle JSON.
pub fn lines(path: &str, tier: Tier) -> Vec<Value> {
    let models = crate::models();
    let mut document = match input::convert(path.as_ref(), &models, &Options::new(tier)) {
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
    if document.suffix == "pdf" {
        document.pages.iter_mut().flat_map(|page| &mut page.blocks).for_each(forget_pictures);
    }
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
        // As the program does it.
        let to = std::env::temp_dir().join(format!("archive-{}", std::process::id()));
        let output = Output { to: to.clone(), form: Form::Zip, delimiters: Default::default() };
        let (file, origin) = (Held::File(path.as_ref()), Origin::Path(path.as_ref()));
        let archive = match input::write(file, origin, &models, &options, output) {
            Ok(written) => {
                written.ending.expect("an archive");
                let archive = std::fs::read(&to).expect("the archive");
                let _ = std::fs::remove_file(&to);
                archive
            }
            Err(e) => {
                out.push(json!({"file": path, "pages": pages, "error": e.code.name()}));
                continue;
            }
        };
        for (name, content) in entries(archive) {
            out.push(json!({"file": path, "pages": pages, "name": name, "content": content}));
        }
    }
    out
}

/// The names and contents of the files in an archive.
pub fn entries(archive: Vec<u8>) -> Vec<(String, Value)> {
    let mut archive = zip::ZipArchive::new(Cursor::new(archive)).expect("a readable archive");
    let count = archive.len();
    let entry = |index| {
        let mut file = archive.by_index(index).expect("a file in it");
        let name = file.name().to_string();
        let mut data = Vec::new();
        file.read_to_end(&mut data).expect("a readable file in it");
        let content = match name.rsplit('.').next() {
            Some("json") => serde_json::from_slice(&data).expect("JSON"),
            Some("md") => json!(String::from_utf8(data).expect("UTF-8")),
            _ => json!({"size": data.len(), "digest": crate::digest(&data)}),
        };
        (name, content)
    };
    (0..count).map(entry).collect()
}

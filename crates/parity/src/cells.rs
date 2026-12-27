use std::path::PathBuf;

use ::tables::{Kind, Models, Word, read, read_alone};
use mineru::ocr;
use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};
use vision::detect;

/// Words as MinerU gives them to the models.
fn words(entries: &[ocr::Entry]) -> Vec<Word> {
    let word = |entry: &ocr::Entry| {
        let text = pyext::html_escape(pyext::strip(&entry.text));
        (!text.is_empty()).then(|| Word { quad: entry.quad.map(|p| p.map(f64::from)), text, kind: Kind::Text })
    };
    let mut out: Vec<Word> = entries.iter().filter_map(word).collect();
    let key = |w: &Word| [1, 0].map(|k| w.quad.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min));
    out.sort_by(|a, b| key(a).partial_cmp(&key(b)).expect("they are numbers"));
    out
}

/// Makes formulas and pictures of some words.
fn with_objects(mut words: Vec<Word>) -> Vec<Word> {
    for (i, word) in words.iter_mut().enumerate() {
        if i % 5 == 1 {
            word.text = format!("<eq>{}</eq>", word.text);
            word.kind = Kind::Formula;
        } else if i % 7 == 3 {
            let least = |k: usize| word.quad.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
            let most = |k: usize| word.quad.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
            let bbox = [least(0), least(1), most(0), most(1) + 30.0];
            let (x, y) = (((bbox[0] + bbox[2]) / 2.0).floor(), ((bbox[1] + bbox[3]) / 2.0).floor());
            word.quad = [[x - 1.0, y - 1.0], [x + 1.0, y - 1.0], [x + 1.0, y + 1.0], [x - 1.0, y + 1.0]];
            word.text = format!("<img src=\"{i}\"/>");
            word.kind = Kind::Picture(bbox);
        }
    }
    words
}

/// The tables on the first pages as each model reads them, and as both do
/// together; and also with some words as if they were formulas or pictures.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let folder = PathBuf::from(std::env::var("MODELS").expect("MODELS is set"));
    let finder = folder.join("OCR/paddleocr/ch_PP-OCRv6_small_det_infer.onnx");
    let finder = detect::Model::open_for_tables(&finder).expect("the detection model");
    let (layout, reader) = (crate::layout::model(), crate::read::model().expect("the text model"));
    let models = Models::open(&folder.join("Table")).expect("the table models");
    let most = std::env::var("PAGES").map_or(20, |n| n.parse().expect("a number of pages"));
    let mut out = Vec::new();
    for index in 0..document.page_count().min(most) {
        let (page, _) = document.draw(index, Options::default()).expect("a page that can be drawn");
        for region in layout.read(&[&page]).expect("a result").remove(0) {
            let bbox = region.bbox.map(|v| v as f64);
            if region.label.name() != "table" {
                continue;
            }
            let Some(place) = ocr::whole(&bbox, Some((page.w, page.h))) else { continue };
            let image = ocr::crop(&page, place);
            let entries = ocr::read_table(&finder, &reader, &image, None).expect("a reading");
            let words = words(&entries);
            let mut found = Vec::new();
            for words in [words.clone(), with_objects(words)] {
                let alone = read_alone(&models, &reader, &image, &words).expect("a table");
                found.push(json!([alone, read(&models, &reader, &image, &words).expect("a table")]));
            }
            out.push(json!({"file": path, "page": index, "bbox": place, "words": entries.len(), "tables": found}));
        }
    }
    out
}

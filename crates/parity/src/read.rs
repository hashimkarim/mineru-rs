use std::path::PathBuf;

use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};
use vision::text::{self, Model};

pub fn model() -> vision::Result<Model> {
    let models = PathBuf::from(std::env::var("MODELS").expect("MODELS is set"));
    Model::open(&models.join("OCR/paddleocr/ch_PP-OCRv6_small_rec_infer.onnx"))
}

/// What the text model reads in strips of many sizes, cut from the first
/// pages.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let model = model().expect("the text model");
    let line = |index: usize| {
        let (page, _) = document.draw(index, Options::default()).expect("a page that can be drawn");
        let mut strips = Vec::new();
        let mut y = 0;
        while y + 12 < page.h && strips.len() < 40 {
            let i = strips.len();
            let (h, w) = ([24, 41, 48, 60, 100][i % 5], page.w / [1, 2, 3, 7][i % 4]);
            strips.push(page.crop(i * 5 % 50, y, w, y + h));
            y += h;
        }
        let contrast: Vec<f64> = strips.iter().map(text::contrast).collect();
        let found = model.read(&strips, index % 2 == 1).expect("readings");
        let found: Vec<Value> = found.iter().map(|r| json!([r.text, r.score])).collect();
        json!({"file": path, "page": index, "contrast": contrast, "read": found})
    };
    (0..document.page_count().min(3)).map(line).collect()
}

use std::path::PathBuf;

use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};
use vision::layout::Model;

pub fn model() -> Model {
    let models = PathBuf::from(std::env::var("MODELS").expect("MODELS is set"));
    Model::open(&models.join("Layout/PP-DocLayoutV4/inference.onnx")).expect("the layout model")
}

/// What the layout model finds on each page. The first pages only of long
/// files.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let model = model();
    let most = std::env::var("PAGES").map_or(20, |n| n.parse().expect("a number of pages"));
    let line = |index: usize| {
        let (image, _) = document.draw(index, Options::default()).expect("a page that can be drawn");
        let found = model.read(&[&image]).expect("a result").remove(0);
        let found = found.iter().map(|r| {
            let [x0, y0, x1, y1] = r.bbox;
            json!([r.label.name(), r.score, x0, y0, x1, y1, r.index])
        });
        json!({"file": path, "page": index, "regions": found.collect::<Value>()})
    };
    (0..document.page_count().min(most)).map(line).collect()
}

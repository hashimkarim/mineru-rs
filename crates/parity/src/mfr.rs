use std::path::PathBuf;

use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};
use vision::formula::{Model, Place, cut_out, latex, prepare};

use crate::layout;

pub fn model() -> vision::Result<Model> {
    let models = PathBuf::from(std::env::var("MODELS").expect("MODELS is set"));
    Model::open(&models.join("MFR/pp_formulanet_plus_m_lite"))
}

/// A number that depends on every pixel and its place.
fn sum(pixels: &[f32]) -> u64 {
    let part = |(i, v): (usize, &f32)| u64::from(v.to_bits()).wrapping_mul(i as u64 + 1);
    pixels.iter().enumerate().map(part).fold(0, u64::wrapping_add)
}

/// What the formula model sees and reads in the formulas of the first pages,
/// and in pieces of them that are not formulas.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let (layout, model) = (layout::model(), model().expect("the formula model"));
    let most = std::env::var("PAGES").map_or(4, |n| n.parse().expect("a number of pages"));
    let line = |index: usize| {
        let (image, _) = document.draw(index, Options::default()).expect("a page that can be drawn");
        let mut crops = Vec::new();
        for region in layout.read(&[&image]).expect("a result").remove(0) {
            let place = match region.label.name() {
                "inline_formula" => Place::Inline,
                "display_formula" => Place::Display,
                _ => continue,
            };
            let [x0, y0, x1, y1] = region.bbox;
            let within = |v: i64, most: usize| v.clamp(0, most as i64) as usize;
            let (x0, y0) = (within(x0, image.w), within(y0, image.h));
            let (x1, y1) = (within(x1, image.w), within(y1, image.h));
            if x1 > x0 && y1 > y0 {
                crops.push(cut_out(&image, [x0, y0, x1, y1], place));
            }
        }
        for i in 0..4 {
            let (x, y) = (image.w * (i + 1) / 7, image.h * (i * 2 + 1) / 9);
            let corners = [x, y, (x + 40 + i * 97).min(image.w), (y + 25 + i * 20).min(image.h)];
            crops.push(cut_out(&image, corners, if i % 2 == 0 { Place::Inline } else { Place::Display }));
        }
        let seen: Vec<Option<u64>> = crops.iter().map(|c| prepare(c).map(|p| sum(&p))).collect();
        let read = model.read(&crops).expect("readings");
        json!({"file": path, "page": index, "seen": seen, "read": read})
    };
    (0..document.page_count().min(most)).map(line).collect()
}

/// How formulas are repaired; the file has one in each line.
pub fn repairs(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let line = |line: &str| {
        let formula: String = serde_json::from_str(line).expect("a formula");
        json!({"formula": formula, "repaired": latex::repair(&formula)})
    };
    text.lines().map(line).collect()
}

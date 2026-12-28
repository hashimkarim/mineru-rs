//! Stage `letters`: how large texts are, and how they are drawn.

use std::path::Path;

use glyphs::{Across, Along, Style};
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn one(case: &Value) -> glyphs::Result<Value> {
    let number = |name: &str| case[name].as_i64().expect("a number") as i32;
    let style = Style {
        name: case["name"].as_str().expect("a name"),
        weight: number("weight"),
        is_italic: case["italic"] == true,
        charset: number("charset"),
    };
    let face = glyphs::find(&style, number("size") as u32);
    let text = case["text"].as_str().expect("a text");
    let anchor = match case["anchor"].as_str().expect("an anchor").as_bytes() {
        [x, y] => (
            if *x == b'l' {
                Across::Left
            } else if *x == b'm' {
                Across::Middle
            } else {
                Across::Right
            },
            if *y == b'a' {
                Along::Ascender
            } else if *y == b's' {
                Along::Baseline
            } else {
                Along::Descender
            },
        ),
        _ => unreachable!("two letters"),
    };
    let start = [0, 1].map(|i| case["start"][i].as_f64().expect("a number") as f32);
    let bbox = face.bbox(text, anchor)?;
    let drawn = face.draw(text, anchor, start)?;
    Ok(json!({
        "case": case, "metrics": face.metrics(), "length": face.length(text), "bbox": bbox,
        "size": [drawn.mask.w, drawn.mask.h], "offset": [drawn.x, drawn.y],
        "pixels": Sha256::digest(&drawn.mask.data).iter().map(|b| format!("{b:02x}")).collect::<String>(),
    }))
}

pub fn lines(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a list of texts");
    let cases = text.lines().map(|line| serde_json::from_str(line).expect("a text"));
    cases.map(|case: Value| one(&case).unwrap_or_else(|_| json!({"case": case, "error": true}))).collect()
}

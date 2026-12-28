//! Stage `drawing`: what WMF and EMF files become as SVG and as PNG.

use std::path::Path;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use metafile::Error;
use serde_json::{Value, json};

fn error(error: Error) -> String {
    let kind = match error {
        Error::Malformed(_) => "malformed",
        Error::Limit(_) => "limit",
        Error::Unsupported(_) => "unsupported",
    };
    eprintln!("{error}");
    format!("error: {kind}")
}

pub fn lines(path: &Path) -> Vec<Value> {
    let data = std::fs::read(path).expect("a file");
    let mut out = Vec::new();
    for size in [None, Some((180, 121))] {
        let svg = metafile::svg(&data, size).map(|svg| String::from_utf8(svg).expect("a text"));
        out.push(json!({"kind": "svg", "size": size, "file": svg.unwrap_or_else(error)}));
    }
    for size in [None, Some((180, 121))] {
        let png = metafile::png(&data, size).map(|png| format!("data:image/png;base64,{}", STANDARD.encode(png)));
        out.push(json!({"kind": "png", "size": size, "file": png.unwrap_or_else(error)}));
    }
    out
}

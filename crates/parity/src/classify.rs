use std::collections::BTreeMap;

use pdfdoc::Document;
use pdfdoc::classify::{self, Kind, Sample};
use pdfdoc::font_use;
use serde_json::{Value, json};

/// Whether a PDF needs OCR, and what the decision rests on.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let kind = if classify::classify(&document) == Kind::Text { "txt" } else { "ocr" };
    let mut lines = vec![json!({"file": path, "kind": kind})];
    let pages = classify::sample_pages(document.page_count());
    if classify::has_extreme_page(&document, &pages) != Some(false) {
        return lines;
    }
    let fonts = document.file().and_then(|file| font_use::read(file, &pages));
    for index in pages {
        let Some(sample) = Sample::read(&document, index) else { break };
        let used: BTreeMap<_, _> = sample.fonts.iter().filter(|f| f.1.0 > 0).collect();
        let (counts, images) = (&sample.counts, sample.on_images);
        let mut line = json!({
            "file": path, "page": index, "text": sample.text.len(), "chars": sample.chars, "null": counts.null,
            "replacement": counts.replacement, "control": counts.control, "private_use": counts.private,
            "unmapped": counts.map_error, "fonts": used, "on_images": [images.chars, images.painted, images.is_scan],
        });
        if let Some(fonts) = &fonts {
            let page = fonts.get(&index);
            let mut latin = page.map(|f| f.latin.clone()).unwrap_or_default();
            latin.sort();
            line["cid"] = page.map_or(0, |f| f.unmapped).into();
            line["latin"] = latin.into();
        }
        lines.push(line);
    }
    lines
}

use mineru::visuals;
use pdfdoc::Document;
use pdfdoc::render::Options;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn digest(data: &[u8]) -> String {
    Sha256::digest(data)[..8].iter().map(|b| format!("{b:02x}")).collect()
}

/// The picture of each page, and the middle of it as a WebP.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let line = |index: usize| {
        let Ok((image, scale)) = document.draw(index, Options::default()) else {
            return json!({"file": path, "page": index, "error": true});
        };
        let (w, h) = (image.w as f64, image.h as f64);
        let angle = (index % 4) as i32 * 90;
        let crop = visuals::crop(&image, [w / 3.0, h / 4.0, w * 2.0 / 3.0, h / 2.0], angle);
        let crop = crop.map(|picture| picture.uri()).unwrap_or_default();
        json!({
            "file": path, "page": index, "scale": scale, "size": [image.w, image.h],
            "pixels": digest(image.data.as_flattened()), "crop": digest(crop.as_bytes()),
        })
    };
    (0..document.page_count()).map(line).collect()
}

use mineru::selection::Selection;
use paginate::{Chosen, Division, Error, Options, divide_long_pages};
use pdfdoc::Document;
use serde_json::{Value, json};

/// Of the JPEG files in a file. Other pictures have the hash of a PNG file in
/// the reference's plan, which only Pillow can write.
fn jpeg_hashes(document: &Document) -> Vec<String> {
    let mut out = Vec::new();
    let Some(file) = document.file() else { return out };
    for page in &file.pages {
        let objects = file.get_dict(&page.dict, "Resources").and_then(|r| file.get_dict(&r, "XObject"));
        for (_, object) in objects.unwrap_or_default().0 {
            let object = file.resolve(&object);
            if object.dict().is_some_and(|d| file.get(d, "Filter").is_some_and(|f| f.is_name("DCTDecode")))
                && let Some(stream) = object.stream()
            {
                out.push(paginate::plan::sha256(&stream.raw));
            }
        }
    }
    out
}

/// The file with its long pages divided, whole and without its first page:
/// where the pages are from, and the text and the pixels of each.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(original) = Document::open(data.into()) else { return vec![json!({"file": path, "error": "open"})] };
    let mut out = Vec::new();
    let count = original.page_count();
    for is_part in [false, true] {
        if is_part && count < 2 {
            continue;
        }
        let selected = is_part.then(|| {
            let selection = Selection::parse(&format!("2-{count}")).expect("a selection");
            selection.take(&original).expect("pages").expect("fewer pages")
        });
        let part = selected.as_ref().map(|s| Document::open(s.data.clone().into()).expect("the pages"));
        let chosen = selected.as_ref().map(|s| Chosen { original: &original, pages: &s.pages, broken: &[0] });
        let document = part.as_ref().unwrap_or(&original);
        let Division { pdf, mut plan } = match divide_long_pages(document, chosen, &Options::default()) {
            Ok(Some(division)) => division,
            Ok(None) => {
                out.push(json!({"file": path, "part": is_part, "plan": null}));
                continue;
            }
            Err(e) => {
                eprintln!("{path}: {e}");
                let error = if matches!(e, Error::Limit(_)) { "limit" } else { "invalid" };
                out.push(json!({"file": path, "part": is_part, "error": error}));
                continue;
            }
        };
        for key in ["/plan/source_sha256", "/plan/normalized_sha256"] {
            let Some(hash) = plan.pointer_mut(key) else { continue };
            if hash.as_str() == Some(&paginate::plan::sha256(document.data())) {
                *hash = json!("file");
            } else if key.contains("source") && !jpeg_hashes(document).iter().any(|known| *hash == **known) {
                *hash = json!("");
            }
        }
        out.push(json!({"file": path, "part": is_part, "plan": plan}));
        let document = Document::open(pdf.into()).expect("a PDF file");
        for index in 0..document.page_count() {
            let size = document.page_size(index).expect("a page");
            let text = document.read_all_text(index).expect("a page").expect("its text");
            let text: String = text.snapshot.chars.iter().map(|c| c.text.as_str()).collect();
            let (image, _) = document.draw(index, Default::default()).expect("a page that can be drawn");
            out.push(json!({
                "file": path, "part": is_part, "page": index, "size": size, "text": crate::digest(text.as_bytes()),
                "shape": [image.h, image.w], "digest": crate::digest(image.data.as_flattened()),
            }));
        }
    }
    out
}

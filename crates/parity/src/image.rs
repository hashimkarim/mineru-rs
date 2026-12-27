use mineru::detect;
use mineru::language::Guesser;
use paginate::image::{Prepared, single_page};
use paginate::{Error, Options, prepare_image};
use pdfdoc::Document;
use serde_json::{Value, json};

/// The pages that a picture is divided into, with the pixels that PDFium
/// draws from them, and the plan.
pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let extension = std::path::Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    let kind = detect::kind(&data, &extension, &Guesser::default()).expect("the model for kinds");
    let mut out = Vec::new();
    for options in ["{}", "{'options': None}"] {
        out.push(json!({"file": path, "options": options, "kind": kind}));
        let prepared = if options == "{}" { prepare_image(&data, &Options::default()) } else { single_page(&data) };
        let Prepared { pages, plan } = match prepared {
            Ok(prepared) => prepared,
            Err(e) => {
                let error = if matches!(e, Error::Limit(_)) { "limit" } else { "invalid" };
                out.push(json!({"file": path, "options": options, "error": error}));
                continue;
            }
        };
        let count = plan.as_ref().map_or(1, |plan| plan.page_count());
        let plan = plan.map(|plan| plan.to_json());
        out.push(json!({"file": path, "options": options, "plan": plan, "pages": count}));
        let document = Document::open(pages.to_pdf().into()).expect("a PDF file");
        for index in 0..document.page_count() {
            let size = document.page_size(index).expect("a page");
            let (image, _) = document.draw(index, Default::default()).expect("a page that can be drawn");
            out.push(json!({
                "file": path, "options": options, "page": index, "size": size, "shape": [image.h, image.w],
                "digest": crate::digest(image.data.as_flattened()),
            }));
        }
    }
    out
}

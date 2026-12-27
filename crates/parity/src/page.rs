use pdfdoc::Document;
use pdfdoc::paths::Orientation;
use serde_json::{Value, json};

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    (0..document.page_count()).map(|index| page(&document, path, index)).collect()
}

fn page(document: &Document, path: &str, index: usize) -> Value {
    let Ok(page) = document.read_page(index) else { return json!({"file": path, "page": index, "error": true}) };
    let text = page.text.as_ref();
    let snapshot = text.map(|t| &t.snapshot);
    let character = |c: &docvortex_core::text_snapshot::Character| {
        let font = &snapshot.expect("text").fonts[c.font];
        json!([
            c.text,
            c.bbox,
            c.rotation,
            [json!(font.name), json!(font.flags), json!(font.size), json!(font.weight)],
            c.index,
            c.sources,
            c.code,
            c.generated,
            c.object,
            c.mode,
            c.writing_angle,
            c.origin,
            c.loose,
            c.tight,
            c.visible
        ])
    };
    let orientation = |o| if o == Orientation::Horizontal { "horizontal" } else { "vertical" };
    json!({
        "file": path, "page": index, "size": page.size, "rotation": page.rotation,
        "raw_count": text.map(|t| t.raw_count), "unmapped": text.map(|t| &t.unmapped),
        "characters": snapshot.map(|s| s.chars.iter().map(character).collect::<Vec<_>>()),
        "lines": page.lines.iter().map(|l| json!([l.start, l.end, l.bbox, l.width, orientation(l.orientation)])).collect::<Vec<_>>(),
        "paths": page.paths.iter().map(|p| json!([
            p.bbox, p.segments, p.filled, p.stroked, p.form_depth, p.source_index, p.fill, p.rectangles
        ])).collect::<Vec<_>>(),
        "images": page.images.iter().map(|i| json!({
            "bbox": i.bbox,
            "fingerprint": i.fingerprint.map(|f| f.iter().map(|b| format!("{b:02x}")).collect::<String>()),
            "smooth": i.smooth_background, "blank_top": i.blank_top, "inner": i.inner, "ink": i.shadow_ink,
            "quiet": i.quiet_backdrop, "occluded": i.occluded, "repainted": i.repainted, "pair": i.pair,
            "form": i.form_raster,
        })).collect::<Vec<_>>(),
        "form_boxes": page.form_boxes,
        "forms": page.forms.iter().map(|f| json!({
            "parent": f.parent, "occurrence": f.occurrence, "bbox": f.bbox, "declared": f.declared_bbox,
            "media": f.media_bbox, "matrix": f.matrix, "clip": f.clip, "order": f.paint_order,
            "characters": f.characters, "paths": f.paths, "images": f.images, "valid": f.structure_valid,
            "rules": f.parallel_rules_only, "watermark": f.declared_watermark, "untracked": f.has_untracked,
        })).collect::<Vec<_>>(),
        "uncertain": page.is_text_uncertain, "signatures": page.signatures,
        "links": page.links.iter().map(|l| json!([l.target, l.bboxes, l.source_index])).collect::<Vec<_>>(),
    })
}

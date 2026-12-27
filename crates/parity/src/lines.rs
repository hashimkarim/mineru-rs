use std::collections::BTreeMap;

use native::lines;
use native::metrics::{PageLines, plan};
use native::model::{Line, Rule, Signature, chars_of};
use pdfdoc::Document;
use serde_json::{Value, json};

fn font(f: &Option<Signature>) -> Value {
    json!(f.as_ref().map(|f| (&f.name, f.flags)))
}

pub fn line(l: &Line) -> Value {
    json!({
        "text": l.text, "bbox": l.bbox, "angle": l.angle, "source": l.source, "source_bbox": l.source_bbox,
        "ink": l.ink, "baseline": l.baseline, "em": l.em, "height": l.height,
        "chars": l.chars.iter().map(|c| c.index).collect::<Vec<_>>(), "row": l.row, "run": l.run,
        "font": font(&l.font), "coverage": l.font_coverage, "weight": l.weight, "width": l.glyph_width,
        "cjk": l.cjk.as_ref().map(|c| (&c.font.0, c.font.1, c.font.2, c.height)),
        "emphasis": l.leading_emphasis, "typography": l.leading_typography,
        "split": [l.split_from_row, l.keeps_split], "restored": l.has_restored_scripts,
        "formula": l.only_formula, "math": l.inline_math, "ends": l.ends_paragraph, "scale": l.typographic_scale,
        "note": l.note_marker, "heading": l.starts_numbered_heading,
        "edges": [font(&l.edge_fonts.0), font(&l.edge_fonts.1)], "repaired": l.is_scale_repaired,
    })
}

pub fn rule(r: &Rule) -> Value {
    json!([r.bbox, r.width, r.is_horizontal])
}

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let mut pages = Vec::new();
    let mut output = Vec::new();
    for index in 0..document.page_count() {
        let Ok(page) = document.read_page(index) else { return vec![json!({"file": path, "page": index})] };
        let turn = page.rotation;
        let mut chars = page.text.map(|t| chars_of(t.snapshot)).unwrap_or_default();
        lines::drop_slanted(&mut chars, turn);
        let mut runs = lines::build(&chars, page.size, turn);
        if lines::drop_overprints(&mut chars, &runs) {
            runs = lines::build(&chars, page.size, turn);
        }
        let mut rules = lines::rules_of(&page.lines);
        let (runs, ornaments) = lines::split_ornaments(runs, page.size);
        rules.extend(ornaments);
        output.push(json!({
            "file": path, "page": index, "lines": runs.iter().map(line).collect::<Vec<_>>(),
            "rules": rules.iter().map(rule).collect::<Vec<_>>(),
        }));
        pages.push((page.size, runs));
    }
    let views: Vec<_> =
        pages.iter().map(|(size, lines)| PageLines { size: *size, lines: lines.iter().collect() }).collect();
    let plan = plan(&views);
    for (index, (_, lines)) in pages.iter_mut().enumerate() {
        lines.iter_mut().for_each(|line| plan.apply(line, index, false));
        output[index]["anomalous"] = json!(plan.is_style_anomalous());
        output[index]["boxes"] =
            json!(plan.char_boxes(index).into_iter().collect::<BTreeMap<_, _>>().into_iter().collect::<Vec<_>>());
        output[index]["mended"] = lines.iter().map(line).collect();
    }
    output
}

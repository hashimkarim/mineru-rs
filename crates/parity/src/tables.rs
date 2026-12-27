use native::collect::read_page;
use native::graphics::{self, strong};
use native::source::Source;
use native::tables::{Table, detect};
use native::{forms, noise, rasters};
use pdfdoc::Document;
use serde_json::{Value, json};

use crate::lines::rule;

fn table(source: &Source, t: &Table) -> Value {
    let verified = t.verified.as_ref().map(|v| {
        json!([
            v.region_rows,
            v.region_columns,
            v.region_gutters,
            v.region_body,
            v.period_columns,
            v.period_dependencies,
            v.grid
        ])
    });
    json!({
        "bbox": t.bbox, "local": t.local, "angle": t.angle, "score": t.score, "core": t.core, "lines": t.lines,
        "annotations": t.annotations.iter().map(|a| json!([a.kind.name(), a.bbox, a.lines])).collect::<Vec<_>>(),
        "grid": t.grid.iter().map(rule).collect::<Vec<_>>(),
        "flags": [t.keeps_font_styles, t.is_grid_authoritative], "verified": verified,
        "captions": t.settled_captions, "closed": detect::has_closed_grid(source, t, false),
    })
}

/// The pages of a file as they are when tables are looked for.
pub fn sources(path: &str) -> Result<Vec<Source>, Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return Err(json!({"file": path, "error": true})) };
    let (mut sources, mut images, mut has_links) = (Vec::new(), Vec::new(), Vec::new());
    for index in 0..document.page_count() {
        let Ok(page) = read_page(&document, index, None) else { return Err(json!({"file": path, "page": index})) };
        let mut source = page.source;
        source.ids = source.lines.extend(page.lines);
        sources.push(source);
        images.push(page.images);
        has_links.push(!page.links.is_empty());
    }
    rasters::select(&mut sources, &images, &has_links);
    for source in &mut sources {
        let drawings = strong::boxes(source);
        let index = source.index;
        noise::exclude(source, &drawings, |chars| document.text_paint(index, chars).unwrap_or_default());
        strong::join_plot_descriptions(source);
    }
    forms::normalize(&mut sources);
    Ok(sources)
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let page = |source: &mut Source| {
        let plain: Vec<Value> = detect::detect(source, &[], &[])
            .into_iter()
            .map(|t| table(source, &Table { settled_captions: Vec::new(), ..t }))
            .collect();
        let strong = strong::boxes(source);
        let tables: Vec<Value> = detect::detect(source, &strong, &strong).iter().map(|t| table(source, t)).collect();
        let mut retained = source.retained_forms.clone();
        retained.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        let mut owned: Vec<_> = source.form_chars.iter().map(|(b, m)| (*b, m.clone())).collect();
        owned.sort_by(|a, b| a.0.partial_cmp(&b.0).expect("finite"));
        let lines: Vec<Value> =
            source.lines().iter().map(|l| json!([l.source, l.text, l.kind.map(|k| k.name())])).collect();
        json!({
            "file": path, "page": source.index, "lines": lines,
            "chars": source.chars.iter().map(|c| c.index).collect::<Vec<_>>(),
            "forms": source.form_boxes, "retained": retained, "owned": owned,
            "depths": source.paths.iter().map(|p| p.form_depth).collect::<Vec<_>>(),
            "plain": plain, "strong": strong, "tables": tables, "figures": graphics::forms::select(source),
        })
    };
    sources.iter_mut().map(page).collect()
}

use std::collections::HashMap;

use native::block::Block;
use native::graphics::strong;
use native::source::Source;
use native::tables::{Table, build, detect};
use serde_json::{Value, json};

fn show(b: &Block) -> Value {
    json!({
        "type": b.kind.name(), "bbox": b.bbox, "angle": b.angle, "content": b.content,
        "lines": b.local_lines, "inks": b.local_inks, "ink": b.has_ink, "heights": b.heights, "fonts": b.fonts.len(),
        "note": b.is_table_note, "captions": b.caption_rows, "period": b.is_period_table,
    })
}

fn make(source: &mut Source, mut tables: Vec<Table>) -> Value {
    let kinds = |s: &Source| s.lines().iter().map(|l| (l.source, l.kind, l.is_section_title)).collect::<Vec<_>>();
    let before = kinds(source);
    let built = build::build(source, &mut tables, &HashMap::new());
    let changed = kinds(source).into_iter().zip(before).filter(|(a, b)| a != b).map(|(a, _)| a.0);
    json!({
        "tables": built.tables.iter().map(show).collect::<Vec<_>>(),
        "notes": built.notes.iter().map(show).collect::<Vec<_>>(),
        "lines": built.lines, "independent": built.independent, "titles": changed.collect::<Vec<_>>(),
    })
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let page = |source: &mut Source| {
        let strong = strong::boxes(source);
        let found = detect::detect(source, &strong, &strong);
        let areas = crate::recover::regions(source);
        let found = make(source, found);
        let plain: Vec<Table> = detect::detect(source, &[], &[]);
        let plain = make(source, plain.into_iter().map(|t| Table { settled_captions: Vec::new(), ..t }).collect());
        let areas: Vec<Value> = areas.into_iter().map(|b| make(source, vec![Table::new(b, b, 0, 1.0)])).collect();
        json!({"file": path, "page": source.index, "found": found, "plain": plain, "areas": areas})
    };
    sources.iter_mut().map(page).collect()
}

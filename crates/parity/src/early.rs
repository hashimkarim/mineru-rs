use native::block::Block;
use native::forms;
use native::geom::BBox;
use native::graphics::{captioned, partitions, strong};
use native::index::{self, Needs};
use native::source::Source;
use native::tables::visual;
use serde_json::{Value, json};

fn show(blocks: &[Block]) -> Value {
    blocks.iter().map(|b| json!([b.kind.name(), b.bbox, b.angle, b.content, b.tight])).collect()
}

fn kinds(source: &Source) -> Value {
    source.lines().iter().map(|l| json!(l.kind.map(|k| k.name()))).collect()
}

pub fn lines(path: &str) -> Vec<Value> {
    let mut sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let page = |source: &mut Source| {
        let expandable = forms::expandable(source);
        let visual = visual::find(&source.lines(), &source.rules, &source.paths, source.size);
        let visual: Vec<Value> =
            visual.iter().map(|t| json!([t.bbox, t.rows, t.columns, format!("{:?}", t.support)])).collect();
        let containers: Vec<BBox> = source.images.iter().chain(&source.signatures).copied().collect();
        let needs = Needs { heading: true, explicit_heading: true };
        let contents = index::extract(&mut source.lines, &source.ids, source.size, &containers, needs);
        let early = kinds(source);
        let (figures, claims) = captioned::supported(source);
        let cores = strong::boxes(source);
        let existing: Vec<BBox> = figures.iter().chain(&contents).map(|b| b.bbox).collect();
        let (parts, part_claims) = partitions::build(source, &cores, &existing);
        let free = index::extract(&mut source.lines, &source.ids, source.size, &containers, Needs::default());
        json!({
            "file": path, "page": source.index, "expandable": expandable, "visual": visual,
            "index": show(&contents), "kinds": early, "figures": show(&figures), "claims": claims,
            "parts": show(&parts), "part_claims": part_claims,
            "free_index": show(&free), "free_kinds": kinds(source),
        })
    };
    sources.iter_mut().map(page).collect()
}

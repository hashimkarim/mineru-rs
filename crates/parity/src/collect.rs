use native::collect::read_page;
use native::evidence::Evidence;
use native::rasters;
use pdfdoc::Document;
use serde_json::{Value, json};

use crate::lines::{line, rule};

fn styles(mask: u8) -> Vec<&'static str> {
    let names = [(1, "bold"), (2, "underline"), (4, "strikethrough")];
    names.iter().filter(|(bit, _)| mask & bit != 0).map(|(_, name)| *name).collect()
}

fn evidence<T>(e: &Evidence<T>, value: impl Fn(&T) -> Value) -> Value {
    let ranges: Vec<Value> = e.ranges.iter().map(|(start, end, v)| json!([start, end, value(v)])).collect();
    json!([e.bbox, e.text, ranges, e.source])
}

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let mut pages = Vec::new();
    for index in 0..document.page_count() {
        let Ok(page) = read_page(&document, index, None) else { return vec![json!({"file": path, "page": index})] };
        pages.push(page);
    }
    let mut output = Vec::new();
    let (mut sources, mut images, mut has_links) = (Vec::new(), Vec::new(), Vec::new());
    for page in pages {
        output.push(json!({
            "file": path, "page": page.source.index,
            "styles": page.styles.iter().map(|e| evidence(e, |v| json!(styles(*v)))).collect::<Vec<_>>(),
            "links": page.links.iter().map(|e| evidence(e, |v| json!(v.as_ref()))).collect::<Vec<_>>(),
            "spacing": page.spacing.iter().map(|s| json!([s.bbox, s.text, s.source, s.missing, s.surplus])).collect::<Vec<_>>(),
        }));
        let mut source = page.source;
        source.ids = source.lines.extend(page.lines);
        sources.push(source);
        images.push(page.images);
        has_links.push(!page.links.is_empty());
    }
    rasters::select(&mut sources, &images, &has_links);
    for (source, output) in sources.iter().zip(&mut output) {
        let lines = source.lines().into_iter().map(|l| {
            let mut value = line(l);
            value["kind"] = json!(l.kind.map(|k| k.name()));
            value["paragraph"] = json!([l.paragraph, l.cannot_be_title]);
            value
        });
        output["lines"] = lines.collect();
        output["rules"] = source.rules.iter().map(rule).collect();
        output["images"] = json!(source.images);
        let mut bases = source.inset_bases.clone();
        bases.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
        bases.dedup();
        output["bases"] = json!(bases);
        output["callouts"] = json!(source.callouts.iter().collect::<Vec<_>>());
        output["captions"] = json!(source.captions.iter().collect::<Vec<_>>());
        output["discarded"] = json!(source.discarded_forms);
        output["composites"] = json!(source.composites.iter().map(|i| i.bbox).collect::<Vec<_>>());
    }
    output
}

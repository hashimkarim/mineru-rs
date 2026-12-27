use ::native::block::Block;
use ::native::evidence::Evidence;
use ::native::finalize::Profiles;
use ::native::output::Output;
use ::native::pipeline::{self, Watch};
use ::native::prepared::Prepared;
use blocks::block::Content;
use pdfdoc::Document;
use serde_json::{Value, json};

fn block(b: &Block) -> Value {
    json!([b.kind.name(), b.bbox, b.angle, b.content, b.is_numeric_grid, b.language])
}

fn show(b: &Output) -> Value {
    let content = match &b.content {
        Content::Plain(text) => json!(text),
        Content::Spans(spans) => json!(spans),
        Content::Blocks(blocks) => json!(blocks),
    };
    let mut value = json!({
        "type": b.kind.name(), "bbox": b.bbox, "angle": b.angle, "content": content, "lines": b.lines,
        "starts": b.starts_paragraph,
    });
    let mut put = |key: &str, extra: Value| value[key] = extra;
    if let Some(language) = &b.language {
        put("guess_lang", json!(language));
    }
    if let Some(picture) = &b.picture {
        put("image_base64", json!(picture.uri()));
    }
    if !b.math.is_empty() {
        put("_inline_math_regions", json!(b.math));
    }
    if let Some(starts) = b.starts_reference {
        put("_reference_start", json!(starts));
    }
    if let Some(owner) = b.owner {
        put("_native_annotation_parent_bbox", json!(owner));
    }
    value
}

fn evidence<T>(lines: &[Evidence<T>], value: impl Fn(&T) -> Value) -> Value {
    let ranges = |l: &Evidence<T>| l.ranges.iter().map(|(a, b, v)| json!([a, b, value(v)])).collect::<Vec<_>>();
    lines.iter().map(|l| json!([l.bbox, l.text, l.source, ranges(l)])).collect()
}

struct Record(Vec<Value>);

impl Watch for Record {
    fn page(&mut self, prepared: &Prepared, evidence_of: &pipeline::Evidence, _: &Profiles) {
        let page = &prepared.page;
        let sources = |ids: &[usize]| page.lines.view(ids).iter().map(|l| l.source).collect::<Vec<_>>();
        let scripts = prepared.scripts.iter().map(|l| {
            let ranges: Vec<_> = l.scripts.iter().map(|s| (s.start, s.end, s.is_raised)).collect();
            json!([l.bbox, l.text, l.source, ranges])
        });
        let text = page.lines().into_iter().map(|l| json!([l.source, l.text, l.bbox, l.kind.map(|k| k.name())]));
        self.0.push(json!({
            "found": page.blocks.iter().map(block).collect::<Vec<_>>(), "text": text.collect::<Vec<_>>(),
            "only": sources(&prepared.only), "scripts": scripts.collect::<Vec<_>>(),
            "styles": evidence(&evidence_of.styles, |v| json!(v)), "links": evidence(&evidence_of.links, |v| json!(&**v)),
        }));
    }

    fn blocks(&mut self, blocks: &[Output]) {
        self.0.last_mut().expect("the page came first")["blocks"] = blocks.iter().map(show).collect();
    }
}

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let inputs = pipeline::read(&document, None).expect("readable pages");
    let sources = pipeline::collect(inputs, &document);
    let mut record = Record(Vec::new());
    let pages = pipeline::analyze(sources, &[], &document, &mut record);
    for (index, (page, blocks)) in record.0.iter_mut().zip(&pages).enumerate() {
        page["file"] = json!(path);
        page["page"] = json!(index);
        page["spans"] = blocks.blocks.iter().map(|b| show(b)["content"].take()).collect();
    }
    record.0
}

use std::collections::BTreeSet;

use blocks::block::{Block, Content};
use native::risk::{self, Proof};
use pdfdoc::Document;
use serde_json::{Value, json};
use tagged::page::{Kind, Page};
use tagged::tree::Tree;
use tagged::{Assembler, Tagged};

fn content(block: &Block) -> Value {
    match &block.content {
        Content::Plain(text) => json!(text),
        Content::Spans(spans) => json!(spans),
        Content::Blocks(blocks) => blocks.iter().map(show_block).collect(),
    }
}

fn show_block(block: &Block) -> Value {
    let mut value = json!({
        "type": block.kind.name(), "bbox": block.bbox, "content": content(block), "angle": block.hints.angle,
    });
    let mut put = |key: &str, extra: Value| value[key] = extra;
    if let Some(level) = block.level {
        put("level", json!(level));
    }
    if let Some(language) = &block.language {
        put("guess_lang", json!(language));
    }
    if let Some(kind) = &block.sub_type {
        put("sub_type", json!(kind));
    }
    if !block.hints.tagged_lines.is_empty() {
        put("rows", json!(block.hints.tagged_lines));
    }
    if let Some(picture) = &block.image.inline {
        put("image", json!(super::digest(picture.uri().as_bytes())));
    }
    if let Some(structure) = &block.hints.structure {
        let mut marker = json!({"node_id": structure.node, "logical_id": structure.logical});
        if let Some(parent) = &structure.parent {
            marker["visual_parent"] = json!(parent);
        }
        if let Some(parent) = &structure.inferred_parent {
            marker["inferred_visual_parent"] = json!(parent);
        }
        if !structure.components.is_empty() {
            marker["component_node_ids"] = json!(structure.components);
        }
        put("marker", marker);
    }
    value
}

fn show(tagged: &Tagged) -> Value {
    let mut value = show_block(&tagged.block);
    if !tagged.parts.is_empty() {
        value["parts"] = tagged.parts.iter().map(show).collect();
    }
    if !tagged.members.is_empty() {
        value["marker"]["members"] = json!(tagged.members);
    }
    if let Some(link) = &tagged.link {
        value["marker"]["link_target"] = json!(link);
    }
    value
}

pub fn lines(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Ok(document) = Document::open(data.into()) else { return vec![json!({"file": path, "error": true})] };
    let Some(tree) = document.file().and_then(Tree::read) else { return vec![json!({"file": path, "tagged": false})] };
    let is_trusted = !tree.roots.is_empty() && !tree.is_out_of_order();
    let first = |index: usize| {
        let page = if is_trusted { Page::read(&document, index) } else { Page::empty(&document, index) };
        let found = if is_trusted { Assembler::new(&tree, &page, &document).run() } else { Default::default() };
        let object = |o: &std::sync::Arc<tagged::page::Object>| {
            let text: String = o.chars.iter().map(|c| c.text.as_str()).collect();
            let kind = match o.kind {
                Kind::Text => 1,
                Kind::Path => 2,
                Kind::Image => 3,
                Kind::Shading => 4,
                Kind::Form => 5,
            };
            json!([kind, o.stream.to_string(), o.occurrence, o.mcid, o.bbox, text, o.path, o.is_artifact])
        };
        let sorted = |set: &BTreeSet<usize>| json!(set);
        json!({
            "file": path, "page": index, "trusted": is_trusted, "available": page.is_available,
            "objects": page.objects.iter().map(object).collect::<Vec<_>>(),
            "blocks": found.blocks.iter().map(show).collect::<Vec<_>>(), "claimed": sorted(&found.claimed),
            "released": sorted(&found.released), "flattened": sorted(&found.flattened),
        })
    };
    let mut lines: Vec<Value> = (0..document.page_count()).map(first).collect();
    let Ok(pages) = tagged::analyze(&document, &tree, None) else { return lines };
    lines.extend(pages.into_iter().enumerate().map(|(index, mut page)| {
        blocks::normalize::normalize(&mut page.blocks);
        let proof = Proof::new(page.size, index, &document);
        let points = risk::assess(&page.blocks, Some((&page.risk, &proof))).points;
        // Python drops these after it judged the page; the first lines have them.
        page.blocks.iter_mut().for_each(|block| block.hints.tagged_lines.clear());
        json!({
            "file": path, "final": index, "points": points,
            "blocks": page.blocks.iter().map(show_block).collect::<Vec<_>>(),
        })
    }));
    lines
}

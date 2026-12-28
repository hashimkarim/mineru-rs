//! The name of a book that nobody named: a UUID made from all that is in it.

use std::io;

use blocks::document::Document;
use serde::Serialize;
use serde_json::ser::Formatter;
use serde_json::{Map, Value, json};
use sha1::{Digest, Sha1};
use sha2::Sha256;

/// The same document always gets the same name, and the one that Python gives
/// it.
pub fn of(document: &Document, title: &str, authors: &[String], language: &str) -> String {
    let mut middle = serde_json::to_value(document).expect("a document is JSON");
    middle["schema_version"] = "2.0".into();
    if let Some(facts) = middle["metadata"]["document"].as_object_mut() {
        const TEXTS: [&str; 10] = [
            "created_at",
            "creator_application",
            "description",
            "modified_at",
            "page_count",
            "page_count_kind",
            "producer_application",
            "publisher",
            "subject",
            "title",
        ];
        fill(facts, &TEXTS, Value::Null);
        fill(facts, &["authors", "identifiers", "keywords", "languages"], json!([]));
    }
    for page in middle["pages"].as_array_mut().into_iter().flatten() {
        match page["blocks"].as_array_mut() {
            Some(blocks) => blocks.iter_mut().for_each(complete),
            None => page["blocks"] = json!([]),
        }
    }
    let mut all = json!({"middle_json": middle, "title": title, "authors": authors, "language": language});
    all.sort_all_objects();
    let mut text = Vec::new();
    let mut writer = serde_json::Serializer::with_formatter(&mut text, PythonFloats);
    all.serialize(&mut writer).expect("memory takes all");
    let digest: String = Sha256::digest(&text).iter().map(|byte| format!("{byte:02x}")).collect();
    // Version 5: a name in the space of the addresses.
    const ADDRESSES: [u8; 16] =
        [0x6B, 0xA7, 0xB8, 0x11, 0x9D, 0xAD, 0x11, 0xD1, 0x80, 0xB4, 0x00, 0xC0, 0x4F, 0xD4, 0x30, 0xC8];
    let mut id = Sha1::new().chain_update(ADDRESSES).chain_update(digest).finalize();
    id[6] = (id[6] & 0x0F) | 0x50;
    id[8] = (id[8] & 0x3F) | 0x80;
    let part = |range: std::ops::Range<usize>| id[range].iter().map(|byte| format!("{byte:02x}")).collect::<String>();
    format!("urn:uuid:{}-{}-{}-{}-{}", part(0..4), part(4..6), part(6..8), part(8..10), part(10..16))
}

fn fill(map: &mut Map<String, Value>, names: &[&str], value: Value) {
    for name in names {
        map.entry(*name).or_insert_with(|| value.clone());
    }
}

/// Adds the fields that a block does not have as such, as they are in Python.
fn complete(node: &mut Value) {
    let Some(block) = node.as_object_mut() else { return };
    let kind = block["type"].as_str().unwrap_or_default().to_string();
    if !block["content"].is_array() {
        let is_span = matches!(kind.as_str(), "text" | "equation_inline" | "code_inline");
        if is_span {
            if kind == "text" {
                fill(block, &["styles"], json!([]));
            }
            return;
        }
    }
    let own: &[&str] = match kind.as_str() {
        "hyperlink" => &[],
        "text" => &["anchor", "continues_prev"],
        "ref_text" => &["continues_prev"],
        "list" => &["continues_prev", "sub_type"],
        "doc_title" | "paragraph_title" | "page_footnote" => &["anchor"],
        "equation" | "image_body" | "table_body" | "chart_body" => &["image_base64", "image_path", "image_url"],
        "image" | "chart" => &["sub_type"],
        "code" => &["guess_lang"],
        "table" => &["cell_merge", "continues_prev"],
        _ => &[],
    };
    fill(block, own, Value::Null);
    if kind != "hyperlink" {
        fill(block, &["bbox", "index"], Value::Null);
    }
    block["content"].as_array_mut().into_iter().flatten().for_each(complete);
    if matches!(kind.as_str(), "image" | "table" | "chart" | "code") {
        // Its place is that of its body.
        let is_body = |child: &&Value| child["type"].as_str().is_some_and(|kind| kind.ends_with("_body"));
        let bbox = block["content"].as_array().and_then(|children| children.iter().find(is_body));
        if let Some(bbox) = bbox.map(|body| body["bbox"].clone()) {
            block["bbox"] = bbox;
        }
    }
}

/// JSON without spaces, with numbers as Python writes them.
struct PythonFloats;

impl Formatter for PythonFloats {
    fn write_f64<W: ?Sized + io::Write>(&mut self, writer: &mut W, value: f64) -> io::Result<()> {
        writer.write_all(pyext::float_repr(value).as_bytes())
    }
}

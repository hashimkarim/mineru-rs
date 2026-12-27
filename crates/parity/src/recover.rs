use std::sync::Arc;

use native::geom::{self, BBox};
use native::model::{Char, Font, Rule};
use native::recover::candidate::{Candidate, Origin};
use native::recover::text::Text;
use native::recover::{
    Input, aligned, banded, centered, corridors, engine, heads, hybrid, multiline, nested, quality, row_groups,
    rule_band, slots, text_grid, vector,
};
use native::source::Source;
use native::tables::detect;
use pdfdoc::paths::PathInfo;
use serde_json::{Map, Value, json};

/// Every `n`th item, so that at most `most` are left.
fn some(boxes: Vec<BBox>, most: usize) -> Vec<BBox> {
    let step = boxes.len().div_ceil(most).max(1);
    boxes.into_iter().step_by(step).collect()
}

pub fn regions(source: &Source) -> Vec<BBox> {
    let most = std::env::var("REGIONS").ok().and_then(|n| n.parse().ok()).unwrap_or(16);
    let [width, height] = source.size;
    let mut output: Vec<BBox> = detect::detect(source, &[], &[]).iter().map(|t| t.core.unwrap_or(t.bbox)).collect();
    let is_rail = |r: &&Rule| r.is_horizontal && r.bbox[2] - r.bbox[0] >= 80.0;
    let mut rails: Vec<BBox> = source.rules.iter().filter(is_rail).map(|r| r.bbox).collect();
    rails.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    rails.sort_by(|a, b| geom::order(a[1], b[1]));
    let mut pairs = Vec::new();
    for (i, a) in rails.iter().enumerate() {
        for b in rails.iter().skip(i + 2).take(10) {
            if (a[0] - b[0]).abs() <= 2.0 && (a[2] - b[2]).abs() <= 2.0 && b[3] - a[1] >= 30.0 {
                pairs.push([
                    (a[0] - 1.0).max(0.0),
                    (a[1] - 0.5).max(0.0),
                    (a[2] + 1.0).min(width),
                    (b[3] + 0.5).min(height),
                ]);
            }
        }
    }
    output.extend(some(pairs, most));
    let mut boxes: Vec<BBox> = source.lines().iter().map(|l| l.bbox).collect();
    boxes.sort_by(|a, b| geom::order(a[1], b[1]).then(geom::order(a[0], b[0])));
    let run = |i: usize| {
        let b = geom::hull(&boxes[i..boxes.len().min(i + 20)]).expect("there are lines");
        [(b[0] - 2.0).max(0.0), (b[1] - 2.0).max(0.0), (b[2] + 2.0).min(width), (b[3] + 2.0).min(height)]
    };
    output.extend(some((0..boxes.len()).step_by(8).map(run).collect(), most));
    output
}

fn show(c: &Candidate) -> Value {
    let origin = match c.origin {
        Origin::VectorGrid => "vector_grid",
        Origin::SparseHybrid => "sparse_hybrid",
        Origin::SparseMultiline => "sparse_multiline",
        Origin::SparseGrid => "sparse_grid",
        Origin::TextGrid => "text_grid",
        Origin::KeyValue => "key_value",
    };
    let cell = |c: &native::recover::candidate::Cell| {
        json!([c.spec.row, c.spec.col, c.spec.rowspan, c.spec.colspan, c.spec.bbox, c.content, c.sources])
    };
    json!([
        origin,
        c.rows,
        c.cols,
        c.score,
        c.capture,
        c.structure,
        c.row_stability,
        c.column_stability,
        c.order,
        c.issues,
        c.cells.iter().map(cell).collect::<Vec<_>>()
    ])
}

fn read(input: &Input) -> Value {
    let Some(text) = &Text::new(input) else { return Value::Null };
    let regrouped = &aligned::regroup(text);
    let regions = nested::find(input, text);
    let has_rows = text.rows.len() >= 2;
    let list = |found: Option<Candidate>| found.into_iter().collect::<Vec<_>>();
    let ways = [
        ("vector", vector::build(input, text).0),
        ("hybrid", list(hybrid::build(input, text))),
        ("rule_band", list(rule_band::build(input, text))),
        ("multiline", list(multiline::build(input, text))),
        ("text", if has_rows { text_grid::build(input, text) } else { Vec::new() }),
        ("aligned", list(aligned::build(input, regrouped))),
        ("banded", list(if has_rows { banded::numbers(input, text) } else { None })),
        ("pairs", list(banded::pairs(input, text, regrouped))),
        ("body", list(slots::build(input, text))),
        ("centered", list(centered::build(input, text))),
        ("heads", list(heads::build(input, text, None))),
        ("row_groups", list(row_groups::build(input, text))),
        ("corridors", list(corridors::build(input, text))),
        ("nested", list(nested::build(input, text, &regions))),
    ];
    let found: Vec<&Candidate> = ways.iter().flat_map(|(_, found)| found).collect();
    let each = |f: &dyn Fn(&Candidate) -> Option<Candidate>| -> Vec<Value> {
        found.iter().map(|c| f(c).as_ref().map_or(Value::Null, show)).collect()
    };
    let by_way: Map<String, Value> = ways
        .iter()
        .filter(|(_, found)| !found.is_empty())
        .map(|(name, found)| ((*name).to_string(), found.iter().map(show).collect()))
        .collect();
    json!({
        "rows": text.rows.iter()
            .map(|r| json!([r.bbox, r.tokens.iter().map(|t| t.text.as_str()).collect::<Vec<_>>()]))
            .collect::<Vec<_>>(),
        "size": [text.width, text.em],
        "garbled": quality::is_input_garbled(input),
        "regions": regions.iter().map(|r| json!([r.bbox, r.child.as_ref().map(show)])).collect::<Vec<_>>(),
        "found": by_way,
        "refined": each(&|c| banded::refine(input, text, c)),
        "joined": found.iter().map(|c| quality::has_joined_rows(c, text)).collect::<Vec<_>>(),
        "grouped": each(&|c| heads::build(input, text, Some(c))),
        "html": engine::recover(input).map(|t| t.html()),
    })
}

pub fn lines(path: &str) -> Vec<Value> {
    let sources = match crate::tables::sources(path) {
        Ok(sources) => sources,
        Err(line) => return vec![line],
    };
    let mut output = Vec::new();
    for source in &sources {
        let across: Vec<Rule> = source.rules.iter().filter(|r| r.is_horizontal).copied().collect();
        for bbox in regions(source) {
            let all = Input {
                bbox,
                page: source.size,
                angle: 0,
                chars: &source.chars,
                rules: &source.rules,
                paths: &source.paths,
            };
            let ways = [
                ("all", all),
                ("across", Input { rules: &across, ..all }),
                ("none", Input { rules: &[], paths: &[], ..all }),
            ];
            for (name, input) in ways {
                if name == "all" || input.rules.len() != source.rules.len() {
                    output.push(json!({
                        "file": path, "page": source.index, "bbox": bbox, "rules": name, "read": read(&input)
                    }));
                }
            }
        }
    }
    output
}

/// Tables that were written by `parity/upstream/record_tables.py`.
pub fn made(path: &str) -> Vec<Value> {
    let data = std::fs::read_to_string(path).expect("a readable file");
    let font = Arc::new(Font { id: 0, signature: None, flags: 0, size: 0.0, weight: 0 });
    let bbox = |v: &Value| -> Option<BBox> { serde_json::from_value(v.clone()).ok() };
    let char = |c: &Value| {
        Arc::new(Char {
            text: c["char"].as_str().expect("text").into(),
            bbox: bbox(&c["bbox"]).expect("a box"),
            tight: bbox(&c["tight_bbox"]).and_then(geom::coerce),
            loose: bbox(&c["loose_bbox"]).and_then(geom::coerce),
            origin: serde_json::from_value(c["origin"].clone()).ok(),
            rotation: 0.0,
            direction: c["writing_angle"].as_f64().expect("an angle"),
            font: font.clone(),
            index: c["char_idx"].as_u64().expect("a number") as usize,
            sources: Box::default(),
            is_generated: c["is_generated"] == true,
            mode: None,
            is_transparent: false,
            needs_space: false,
            is_cjk_space: false,
            ligature: 0,
            object: None,
        })
    };
    let rule = |r: &Value| Rule {
        bbox: bbox(&r[0]).expect("a box"),
        width: r[1].as_f64().expect("a width"),
        is_horizontal: r[2] == "horizontal",
    };
    let shape = |p: &Value| PathInfo {
        bbox: bbox(&p[0]).expect("a box"),
        segments: p[1].as_i64().expect("a count") as i32,
        filled: p[2] == true,
        stroked: p[3] == true,
        form_depth: 0,
        source_index: 0,
        fill: None,
        rectangles: Vec::new(),
    };
    let list = |v: &Value| v.as_array().cloned().unwrap_or_default();
    let line = |line: &str| {
        let t: Value = serde_json::from_str(line).expect("JSON");
        let chars: Vec<Arc<Char>> = list(&t["chars"]).iter().map(char).collect();
        let rules: Vec<Rule> = list(&t["rules"]).iter().map(rule).collect();
        let paths: Vec<PathInfo> = list(&t["paths"]).iter().map(shape).collect();
        let input = Input {
            bbox: bbox(&t["bbox"]).expect("a box"),
            page: serde_json::from_value(t["page"].clone()).expect("a size"),
            angle: t["angle"].as_i64().expect("an angle") as i32,
            chars: &chars,
            rules: &rules,
            paths: &paths,
        };
        json!({"id": t["id"], "read": read(&input)})
    };
    data.lines().map(line).collect()
}

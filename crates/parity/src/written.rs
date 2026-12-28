//! Documents in the other formats, made from the JSON that Python wrote.

use blocks::document::Document;
use render::Mode;
use render::html::Options;
use serde_json::{Value, json};

/// The documents in a file with results; `None` for one that is refused.
fn documents(path: &str) -> Vec<Option<Document>> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let lines = text.lines().map(|line| serde_json::from_str::<Value>(line).expect("JSON"));
    let middles = lines.filter_map(|mut line| line.get_mut("middle").map(Value::take));
    middles.map(|middle| blocks::read::value(middle).inspect_err(|e| eprintln!("{e}")).ok()).collect()
}

/// Calls `write` for each document and names the lines that it gives.
fn each(path: &str, write: impl Fn(Document) -> Vec<(&'static str, Value)>) -> Vec<Value> {
    let mut out = Vec::new();
    for (number, document) in documents(path).into_iter().enumerate() {
        let written = document.map_or_else(|| vec![("refused", Value::Null)], &write);
        out.extend(written.into_iter().map(|(name, value)| json!({"document": number, "name": name, "value": value})));
    }
    out
}

pub fn html(path: &str) -> Vec<Value> {
    each(path, |mut document| {
        let part = |options| json!(render::html::render(&document.pages, &options));
        let options = Options { is_whole: false, ..Options::default() };
        let mut out = vec![
            ("default", part(options.clone())),
            ("full", part(Options { mode: Mode::Full, base: "a b/ü".into(), ..options.clone() })),
            ("places", part(Options { has_places: true, base: "https://x.org/y".into(), ..options.clone() })),
            ("places, full", part(Options { mode: Mode::Full, has_places: true, ..options })),
            ("title", part(Options { title: Some(" <T> ".into()), ..Options::default() })),
        ];
        let files = render::files::take_pictures(&mut document);
        let html = files.ok().and_then(|files| {
            render::html::with_pictures(&render::html::render(&document.pages, &Options::default()), &files)
        });
        out.push(("server", html.map_or(json!("error"), |html| json!(crate::digest(html.as_bytes())))));
        out
    })
}

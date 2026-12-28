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

pub fn latex(path: &str) -> Vec<Value> {
    use render::latex::{Options, prepare_pictures, render};
    each(path, |mut document| {
        let part = |options| json!(render(&document.pages, &options).unwrap_or_else(|_| "error".into()));
        let mut out = vec![
            ("default", part(Options::default())),
            ("base", part(Options { base: "C:\\a b/".into(), title: Some(" {T} ".into()) })),
        ];
        let files = render::files::take_pictures(&mut document);
        let files = files.and_then(|files| prepare_pictures(&mut document, files));
        let written = files.and_then(|files| Ok((render(&document.pages, &Options::default())?, files)));
        let Ok((text, files)) = written else {
            out.push(("server", json!("error")));
            return out;
        };
        let file = |(name, data): (&String, &std::sync::Arc<[u8]>)| {
            // PNG files are compared by what they show.
            let is_png = name.ends_with(".png");
            json!([
                name,
                if is_png {
                    blocks::block::Picture { format: "png".into(), data: data.clone() }.uri()
                } else {
                    crate::digest(data)
                }
            ])
        };
        out.push(("server", json!([text, files.iter().map(file).collect::<Vec<_>>()])));
        out
    })
}

/// The content lists.
pub fn lists(path: &str) -> Vec<Value> {
    use render::content_list::{Options, render, render_v2};
    each(path, |document| {
        let other = render::Delimiters { display: ["\\[".into(), "\\]".into()], inline: ["\\(".into(), "\\)".into()] };
        let based = Options { base: "a b/ü/".into(), delimiters: other };
        vec![
            ("v1", json!(render(&document.pages, &Options::default()))),
            ("v2", json!(render_v2(&document.pages, &Options::default()))),
            ("v1, base", json!(render(&document.pages, &based))),
            ("v2, base", json!(render_v2(&document.pages, &based))),
        ]
    })
}

pub fn docx(path: &str) -> Vec<Value> {
    use render::docx::render;
    let parts = |written: Result<Vec<u8>, String>| {
        let Ok(data) = written.inspect_err(|e| eprintln!("{e}")) else { return json!("error") };
        let zip = pack::Zip::open(&data).expect("an own file");
        let part = |entry: &pack::Entry| {
            let name = &entry.name;
            let data = zip.read(name).expect("an own part");
            let value = if name == "word/document.xml" || name == "[Content_Types].xml" || name.ends_with(".rels") {
                String::from_utf8(data).expect("text")
            } else if name.ends_with(".png") {
                blocks::block::Picture { format: "png".into(), data: data.into() }.uri()
            } else {
                crate::digest(&data)
            };
            json!([name, value])
        };
        zip.entries.iter().map(part).collect()
    };
    each(path, |mut document| {
        let mut out = vec![("default", parts(render(&document.pages, None)))];
        let files = render::files::take_pictures(&mut document);
        out.push(("server", parts(files.and_then(|files| render(&document.pages, Some(&files))))));
        out
    })
}

/// Formulas, one in each line, as MathML and as Office Math.
pub fn formulas(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let lines = text.lines().map(|line| {
        let formula: String = serde_json::from_str(line).expect("a formula");
        let (body, tag) = texmath::split_tag(&formula);
        let math = |is_block| texmath::mathml(&formula, is_block).ok();
        let office = texmath::omml(body, false).ok().map(|math| math.to_string());
        json!({"formula": formula, "tag": tag, "inline": math(false), "block": math(true), "office": office})
    });
    lines.collect()
}

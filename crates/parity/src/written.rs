//! Documents in the other formats, made from the JSON that Python wrote.

use blocks::document::Document;
use render::Mode;
use render::html::Options;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};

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

fn shown(png: &[u8]) -> String {
    use pictures::Pixels;
    let pixels = pictures::open(png).expect("a picture").pixels;
    let alpha: Vec<u8> = match &pixels {
        Pixels::Rgba(image) => image.data.iter().map(|pixel| pixel[3]).collect(),
        Pixels::GrayAlpha(image) => image.data.iter().map(|pixel| pixel[1]).collect(),
        _ => Vec::new(),
    };
    let image = pixels.to_rgb();
    let hash = Sha256::new().chain_update(format!("{} {} ", image.w, image.h));
    crate::hex(&hash.chain_update(image.data.as_flattened()).chain_update(alpha).finalize())
}

/// Books. PNG files are named after what they show, see `to_epub.py`.
fn epub_parts(data: &[u8]) -> Value {
    let zip = pack::Zip::open(data).expect("an own file");
    let mut names = Vec::new();
    let mut parts = Vec::new();
    for entry in &zip.entries {
        let (name, data) = (entry.name.clone(), zip.read(&entry.name).expect("an own part"));
        let text = if let Some(old) = name.strip_prefix("EPUB/assets/").and_then(|name| name.strip_suffix(".png")) {
            names.push((old.to_string(), shown(&data)));
            String::new()
        } else if name.starts_with("EPUB/assets") {
            crate::digest(&data)
        } else {
            String::from_utf8(data).expect("text")
        };
        parts.push((name, text, entry.method));
    }
    for (name, text, ..) in &mut parts {
        for (old, new) in &names {
            (*name, *text) = (name.replace(old, new), text.replace(old, new));
        }
        if name.ends_with(".opf") {
            let text_without = pyext::re!(r#"id="asset-\d+" "#).sub("", text).into_owned();
            let mut lines: Vec<&str> = text_without.split('\n').collect();
            lines.sort_unstable();
            *text = lines.join("\n");
        }
    }
    parts.sort();
    json!([crate::hex(&data[10..14]), parts])
}

pub fn epub(path: &str) -> Vec<Value> {
    use pyext::date::Time;
    use render::epub::{Options, render};
    let parts = |written: Result<Vec<u8>, String>| match written {
        Ok(data) => epub_parts(&data),
        Err(why) => {
            eprintln!("{why}");
            json!("error")
        }
    };
    each(path, |mut document| {
        let old = Time { year: 1972, month: 2, day: 29, hour: 1, minute: 2, second: 3 };
        let options = Options { modified: Some(old), ..Options::default() };
        let mut out = vec![("default", parts(render(&document, &options, None)))];
        let options = Options {
            title: Some(" <A> & \u{1}ü ".into()),
            authors: vec![" A. B ".into(), "C & D".into()],
            language: Some(" zh-Hans-CN ".into()),
            identifier: Some(" urn:isbn:1 ".into()),
            modified: Some(Time { year: 2020, month: 3, day: 1, hour: 0, minute: 30, second: 59 }),
        };
        let files = render::files::take_pictures(&mut document);
        out.push(("server", parts(files.and_then(|files| render(&document, &options, Some(&files))))));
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

/// PDF files, object by object: see `parity/to_pdf.py`.
pub fn pdf(path: &str) -> Vec<Value> {
    use render::pdf::{Layout, render};
    let parts = |written: Result<Vec<u8>, String>| match written {
        Ok(data) => pdf_parts(&data),
        Err(why) => {
            eprintln!("{why}");
            json!("error")
        }
    };
    each(path, |mut document| {
        let mut out = vec![
            ("reflow", parts(render(&document, None, Some(" A \u{1} title\n"), Layout::Reflow))),
            ("original", parts(render(&document, None, None, Layout::Original))),
        ];
        let files = render::files::move_pictures(&mut document);
        out.push(("server", parts(files.and_then(|files| render(&document, Some(&files), None, Layout::Auto)))));
        out
    })
}

fn latin(data: &[u8]) -> String {
    data.iter().map(|&byte| char::from(byte)).collect()
}

fn position(data: &[u8], part: &[u8]) -> Option<usize> {
    data.windows(part.len()).position(|window| window == part)
}

fn pdf_parts(data: &[u8]) -> Value {
    let mut out = Vec::new();
    let mut rest = data;
    while let Some(at) = position(rest, b" 0 obj") {
        let start = rest[..at].iter().rposition(|byte| !byte.is_ascii_digit()).map_or(0, |i| i + 1);
        let Ok(number) = latin(&rest[start..at]).parse::<usize>() else { break };
        let body = rest[at + 6..].trim_ascii_start();
        let end = position(body, b"endobj").expect("an end of the object");
        out.push(json!([number, pdf_object(body[..end].trim_ascii_end())]));
        rest = &body[end + 6..];
    }
    let trailer = data.windows(7).rposition(|window| window == b"trailer").expect("a trailer");
    let trailer = latin(&data[trailer..]);
    let trailer = trailer.split("startxref").next().unwrap_or_default();
    out.push(json!(pyext::re!(r"\[<\w+><\w+>\]").sub("[]", trailer)));
    json!(out)
}

fn pdf_object(body: &[u8]) -> Value {
    use std::io::Read;
    let Some(at) = position(body, b"stream") else { return json!(latin(body)) };
    let head = latin(&body[..at]);
    let data = body[at + 6..].strip_suffix(b"endstream").expect("an end of the stream");
    let data = data.strip_prefix(b"\r").unwrap_or(data);
    let mut data = data.strip_prefix(b"\n").unwrap_or(data).to_vec();
    if head.contains("/ASCII85Decode") {
        data = from_ascii85(&data);
    }
    if head.contains("/FlateDecode") {
        let mut plain = Vec::new();
        flate2::read::ZlibDecoder::new(&data[..]).read_to_end(&mut plain).expect("packed data");
        data = plain;
    }
    let head = pyext::re!(r"/Length \d+").sub("/Length", &head).into_owned();
    if head.contains("/Subtype /Image") || head.contains("/Length1") {
        return json!([head, data.len(), &crate::hex(&Sha256::digest(&data))[..16]]);
    }
    json!([head, latin(&data)])
}

fn from_ascii85(text: &[u8]) -> Vec<u8> {
    let mut out = Vec::new();
    let mut digits: Vec<u32> = Vec::new();
    let mut word = |digits: &mut Vec<u32>, count: usize| {
        let value = digits.iter().fold(0u32, |value, digit| value.wrapping_mul(85).wrapping_add(*digit));
        out.extend_from_slice(&value.to_be_bytes()[..count]);
        digits.clear();
    };
    for &byte in text.iter().filter(|byte| !byte.is_ascii_whitespace()) {
        match byte {
            b'~' => break,
            b'z' => {
                digits.push(0);
                word(&mut digits, 4);
            }
            _ => digits.push(u32::from(byte - b'!')),
        }
        if digits.len() == 5 {
            word(&mut digits, 4);
        }
    }
    if digits.len() > 1 {
        let count = digits.len() - 1;
        digits.resize(5, 84);
        word(&mut digits, count);
    }
    out
}

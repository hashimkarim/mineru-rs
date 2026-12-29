//! `mineru read`: the port of `cli/commands/read.py`.

use std::path::Path;

use library::fault::{Fault, Result};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::own;
use super::parse::{Content, content_answer, output_path};
use super::{Answer, Client, Given, JSON, Node, command, flag, number, text, word};
use crate::say::say;

pub const COMMAND: Node = command(
    "read",
    "Read parsed document content by locator.",
    &[(
        "locator",
        "Document library locator; page selection supports numbers, rN, ranges, comma-separated pages and all",
    )],
    &[
        text(&["--after"], "Continue reading after a content cursor from earlier output"),
        number(&["--context"], "0", "Read N pages/blocks before and after the locator"),
        number(&["--limit"], "30000", "Soft character limit for printed content"),
        word(&["-f", "--format"], &["markdown", "image"], "Output format: markdown, image"),
        text(&["-o", "--output"], "Image output path; creates parent directories; Markdown only accepts '-'"),
        flag(&["--no-marker"], "Omit continuation marker from output"),
        JSON,
    ],
    run,
);

/// The kind of picture that a path asks for.
fn picture_format(path: Option<&str>) -> Result<&'static str> {
    let refuse = |message: String| Err(Fault::new("image_output_extension_unsupported", message).at("output"));
    let Some(path) = path else { return Ok("jpeg") };
    if path == "-" {
        return refuse(say!(
            "Image output requires a file path ending with .png, .jpg, .jpeg, or .webp; stdout is not supported."
        ));
    }
    let extension = Path::new(path).extension().unwrap_or_default().to_string_lossy().to_lowercase();
    match extension.as_str() {
        "png" => Ok("png"),
        "jpg" | "jpeg" => Ok("jpeg"),
        "webp" => Ok("webp"),
        _ => refuse(say!("Image output path must end with .png, .jpg, .jpeg, or .webp.")),
    }
}

fn run(given: &Given) -> Result<Answer> {
    let format = given.text("--format").unwrap_or_else(|| "markdown".into());
    let output = given.text("--output");
    if format == "markdown" && output.as_deref().is_some_and(|path| path != "-") {
        let message = say!("Markdown read does not write files. Use stdout redirection or the SDK to save text.");
        return Err(Fault::invalid(message).at("output"));
    }
    let picture = if format == "image" { Some(picture_format(output.as_deref())?) } else { None };
    let is_plain = given.has("--no-marker");
    let number = |name: &str| given.number(name).map(|number| number.to_string());
    let query = [
        ("locator", Some(given.place(0).to_string())),
        ("after", given.text("--after")),
        ("context", number("--context")),
        ("limit", number("--limit")),
        ("format", Some(format)),
        ("image_format", picture.map(Into::into)),
        ("no_marker", Some(is_plain.to_string())),
    ];
    let mut data = Client::new(60)?.get(&["content"], &query)?;
    let content = Content::deserialize(&data).map_err(own)?;
    if content.format == "image" {
        let missing = || Fault::new("asset_not_available", say!("No image asset returned.")).at("format");
        let path = output_path(given)?;
        let Some(asset) = &content.asset else {
            // Python only minds if it was to show or copy it.
            let is_shown = given.has("--json") && path.is_none();
            return if is_shown { Ok(Answer { data: Some(data), ..Answer::default() }) } else { Err(missing()) };
        };
        let Some(path) = path else {
            return Ok(Answer { data: Some(data), ..Answer::text(asset.path.clone()) });
        };
        let mut from = std::fs::File::open(&asset.path).map_err(own)?;
        let mut to = std::fs::File::create(&path).map_err(own)?;
        std::io::copy(&mut from, &mut to).map_err(own)?;
        data["content"] = Value::Null;
        data["output"] = json!({"status": "written", "path": path});
        return Ok(Answer { data: Some(data), ..Answer::text(say!("Written to {path}", path)) });
    }
    let next = content.next_request.as_ref().filter(|_| !is_plain);
    let marker = next.and_then(|next| {
        let locator = next.locator.as_ref().filter(|locator| !locator.is_empty())?;
        let after = next.after.as_ref().filter(|after| !after.is_empty());
        let after = after.map(|after| format!(" --after {after}")).unwrap_or_default();
        Some(format!("<!-- Next: mineru read {locator}{after} -->"))
    });
    Ok(Answer { data: Some(data), ..content_answer(&content, marker) })
}

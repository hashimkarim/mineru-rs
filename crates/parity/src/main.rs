//! `parity STAGE FILE...` writes one JSON line per page or file. The scripts in
//! `parity/` write the same lines from Python.

mod answers;
mod bent;
mod cells;
mod classify;
mod collect;
mod dom;
mod drawing;
mod drawn;
mod early;
mod equations;
mod fill;
mod finals;
mod formulas;
mod image;
mod judged;
mod layout;
mod letters;
mod lines;
mod long;
mod marginals;
mod materialize;
mod merge;
mod mfr;
mod native;
mod paddleocr_vl;
mod page;
mod pages;
mod paragraphs;
mod read;
mod recover;
mod render;
mod risk;
mod tables;
mod tagged;
mod titles;
mod words;
mod written;

use std::io::Write;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

fn main() {
    vision::prepare();
    if mineru::apart::work().is_some() {
        return;
    }
    let mut args = std::env::args().skip(1);
    let stage = args.next().expect("a stage");
    let mut out = std::io::BufWriter::new(std::io::stdout().lock());
    for path in args {
        let lines = match stage.as_str() {
            "objects" => objects(&path),
            "config" => vec![settings()],
            "collect" => collect::lines(&path),
            "lines" => lines::lines(&path),
            "materialize" => materialize::lines(&path),
            "drawn" => drawn::lines(&path),
            "formulas" => formulas::lines(&path),
            "paragraphs" => paragraphs::lines(&path),
            "titles" => titles::lines(&path),
            "early" => early::lines(&path),
            "marginals" => marginals::lines(&path),
            "merge" => merge::lines(&path),
            "native" => native::lines(&path),
            "tables" => tables::lines(&path),
            "dom" => dom::lines(&path),
            "tagged" => tagged::lines(&path),
            "cells" => cells::lines(&path),
            "recover" => recover::lines(&path),
            "recover_made" => recover::made(&path),
            "pages" => pages::lines(&path),
            "repair" => pages::repaired(&path),
            "paddleocr_vl" => paddleocr_vl::lines(&path),
            "paddleocr_vl_zip" => paddleocr_vl::archive(&path),
            "mfr" => mfr::lines(&path),
            "latex" => mfr::repairs(&path),
            "judged" => judged::lines(&path),
            "stuck" => stuck(&path),
            "omml" => written::formulas(&path),
            "words" => words::lines(&path),
            "equations" => self::equations::lines(path.as_ref()),
            "bent" => bent::lines(&path),
            "drawing" => drawing::lines(path.as_ref()),
            "letters" => letters::lines(path.as_ref()),
            "read" => read::lines(&path),
            "classify" => classify::lines(&path),
            "flash" => finals::lines(&path, blocks::document::Tier::Flash),
            "basic" => finals::lines(&path, blocks::document::Tier::Basic),
            "high" => finals::lines(&path, blocks::document::Tier::Standard),
            "xhigh" => finals::lines(&path, blocks::document::Tier::Advanced),
            "archive" => finals::archives(&path, blocks::document::Tier::Flash),
            "archive_basic" => finals::archives(&path, blocks::document::Tier::Basic),
            "fill" => fill::lines(&path),
            "image" => image::lines(&path),
            "long" => long::lines(&path),
            "layout" => layout::lines(&path),
            "render" => self::render::lines(&path),
            "to_html" => written::html(&path),
            "to_lists" => written::lists(&path),
            "to_epub" => written::epub(&path),
            "to_docx" => written::docx(&path),
            "to_pdf" => written::pdf(&path),
            "to_latex" => written::latex(&path),
            "risk" => risk::lines(&path),
            "page" => page::lines(&path),
            other => panic!("no stage {other}"),
        };
        for mut line in lines {
            // What only these stages show has no order of its own.
            if matches!(stage.as_str(), "native" | "paragraphs") {
                line.sort_all_objects();
            }
            writeln!(out, "{line}").expect("stdout");
        }
    }
}

/// All settings, or that they are wrong.
fn settings() -> Value {
    config::Loaded::load().map_or(json!("error"), |loaded| loaded.config.tree())
}

/// The models of the reference.
fn models() -> mineru::models::Models {
    let folder = std::path::PathBuf::from(std::env::var_os("MODELS").expect("MODELS is set"));
    let store =
        fetch::Store { folder: folder.parent().expect("a folder of folders").into(), source: fetch::Source::Local };
    mineru::models::Models::new(store).with_reader(answers::reader())
}

fn digest(data: &[u8]) -> String {
    hex(&Sha256::digest(data)[..8])
}

fn hex(data: &[u8]) -> String {
    data.iter().map(|b| format!("{b:02x}")).collect()
}

/// A name as text: UTF-8, else GBK, else Latin-1.
fn name_text(name: &[u8]) -> String {
    let gbk = || encoding_rs::GBK.decode_without_bom_handling_and_without_replacement(name).map(Into::into);
    let latin = || name.iter().map(|b| char::from(*b)).collect();
    std::str::from_utf8(name).ok().map(String::from).or_else(gbk).unwrap_or_else(latin)
}

/// Per page: resource fonts, the size and hash of the content and its number
/// of operators, each null if it cannot be read.
fn objects(path: &str) -> Vec<Value> {
    let data = std::fs::read(path).expect("a readable file");
    let Some(file) = pdfobj::File::open(data) else { return vec![json!({"file": path, "error": true})] };
    let fonts = |page: &pdfobj::Dict| {
        let resources = match file.get(page, "Resources") {
            None | Some(pdfobj::Object::Null) => return Some(Vec::new()),
            Some(resources) => resources.dict()?.clone(),
        };
        let fonts = match file.get(&resources, "Font") {
            None => return Some(Vec::new()),
            Some(fonts) => fonts.dict()?.clone(),
        };
        let mut found = Vec::new();
        for (name, font) in &fonts.0 {
            let font = file.resolve(font).dict()?.clone();
            let base = file.get(&font, "BaseFont").and_then(|base| base.name().map(name_text));
            let map = match file.get(&font, "ToUnicode") {
                Some(pdfobj::Object::Stream(map)) => Some(digest(&file.decode(&map)?)),
                _ => None,
            };
            found.push(json!([name_text(name), base, map]));
        }
        found.sort_by_key(Value::to_string);
        Some(found)
    };
    let page = |(index, page): (usize, &pdfobj::Page)| {
        let page = &page.dict;
        let content = file.carefully(|file| match file.get(page, "Contents") {
            None => Some(Vec::new()),
            Some(_) => file.content(page),
        });
        let operators = content.as_deref().and_then(|data| Some(pdfobj::operators(data)?.len()));
        json!({
            "file": path, "page": index, "box": file.carefully(|file| file.numbers(page, "MediaBox")),
            "content": content.map(|data| json!([data.len(), digest(&data)])), "operators": operators,
            "fonts": file.carefully(|_| fonts(page)),
        })
    };
    file.pages.iter().enumerate().map(page).collect()
}

/// Whether the formula model is stopped after each row of tokens.
fn stuck(path: &str) -> Vec<Value> {
    let rows = std::fs::read_to_string(path).expect("a readable file");
    let is_stopped = |row: &str| {
        let ids: Vec<i64> = serde_json::from_str(row).expect("a row of tokens");
        ids.last() == Some(&2) || vision::formula::decoder::is_stuck(&ids)
    };
    rows.lines().enumerate().map(|(i, row)| json!({"row": i, "stopped": is_stopped(row)})).collect()
}

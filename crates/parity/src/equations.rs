//! Stage `equations`: the LaTeX of formulas in all forms.

use std::path::Path;

use equations::Objects;
use equations::picture::Pictures;
use serde_json::{Value, json};
use xml::tree::Tree;

fn bytes(text: &str) -> Vec<u8> {
    (0..text.len()).step_by(2).map(|at| u8::from_str_radix(&text[at..at + 2], 16).expect("hex")).collect()
}

/// Every line has a form and the bytes as hexadecimal digits.
pub fn lines(path: &Path) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a list of formulas");
    let line = |line: &str| {
        let (form, data): (String, String) = serde_json::from_str(line).expect("a form and data");
        let raw = bytes(&data);
        let latex = match form.as_str() {
            "omml" => {
                let options = xml::Options { keeps_entities: true, ..xml::Options::default() };
                let tree = xml::read(&raw, options).ok().map(|document| Tree::from(document.root));
                Ok(tree.and_then(|tree| equations::omml(tree.root())))
            }
            "saved" => Objects::default().saved(std::str::from_utf8(&raw).expect("text")),
            "mtef" => equations::mathtype(&raw),
            "native" => equations::from_native(&raw),
            "object" => Objects::default().formula(&raw, "Equation.3"),
            _ => Pictures::default().formula(&raw, "", ""),
        };
        json!({"form": form, "data": data, "latex": latex.unwrap_or_else(|_| Some("too large".into()))})
    };
    text.lines().map(line).collect()
}

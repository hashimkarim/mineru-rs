//! What is taken from the answers of a language model.

use assist::answer;
use serde_json::{Value, json};

pub fn lines(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("a readable file");
    let judge = |line: &str| {
        let case: Value = serde_json::from_str(line).expect("JSON");
        let text = case["text"].as_str().expect("a text");
        let count = case["count"].as_u64().expect("a number") as usize;
        let value = answer::read(pyext::strip(text));
        let taken = if case["kind"] == "titles" {
            json!(answer::levels(&value, count))
        } else {
            json!(answer::flags(&value, count).map(|flags| flags.into_iter().map(u8::from).collect::<Vec<_>>()))
        };
        json!({"text": text, "taken": taken})
    };
    text.lines().map(judge).collect()
}

//! Stage `words`.

use serde_json::{Value, json};

pub fn lines(path: &str) -> Vec<Value> {
    let text = std::fs::read_to_string(path).expect("the file can be read");
    let one = |line: &str| {
        let text: String = serde_json::from_str(line).expect("a string");
        json!({"index": library::words::for_index(&text), "query": library::words::query(&text)})
    };
    text.lines().map(one).collect()
}

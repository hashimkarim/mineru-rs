//! Reads YAML 1.1 as PyYAML's `safe_load` does, as far as settings go: dates
//! and tags are errors.

use std::collections::HashMap;

use serde_json::{Map, Number, Value};
use yaml_rust2::Event;
use yaml_rust2::parser::Parser;
use yaml_rust2::scanner::TScalarStyle;

type Result<T> = std::result::Result<T, String>;
/// What becomes of a text.
type Fill<'a> = &'a dyn Fn(String) -> Result<String>;

struct Reader<'a> {
    parser: Parser<std::str::Chars<'a>>,
    known: HashMap<usize, Value>,
    fill: Fill<'a>,
}

/// The first document.
pub fn read(content: &str, fill: Fill) -> Result<Value> {
    let mut reader = Reader { parser: Parser::new_from_str(content), known: HashMap::new(), fill };
    loop {
        match reader.next()? {
            Event::DocumentStart => break,
            Event::StreamEnd => return Ok(Value::Null),
            _ => {}
        }
    }
    let first = reader.next()?;
    let out = reader.value(first, 0)?;
    loop {
        match reader.next()? {
            Event::StreamEnd => return Ok(out),
            Event::DocumentStart => return Err("expected a single document".into()),
            _ => {}
        }
    }
}

/// Writes a tree so that `read` gives it again.
pub fn write(tree: &Value) -> String {
    let mut out = String::new();
    match tree {
        Value::Object(fields) if !fields.is_empty() => write_fields(fields, 0, &mut out),
        // Without fields and items, JSON is YAML too.
        tree => out = format!("{tree}\n"),
    }
    out
}

fn write_fields(fields: &Map<String, Value>, depth: usize, out: &mut String) {
    for (name, value) in fields {
        *out += &"  ".repeat(depth);
        *out += &word(name);
        match value {
            Value::Object(inner) if !inner.is_empty() => {
                *out += ":\n";
                write_fields(inner, depth + 1, out);
            }
            Value::String(text) => *out += &format!(": {}\n", word(text)),
            other => *out += &format!(": {other}\n"),
        }
    }
}

/// A text, in quotes unless it is a plain word that stays a text.
fn word(text: &str) -> String {
    let is_plain = text.starts_with(|c: char| c.is_ascii_alphabetic() || "/~".contains(c))
        && text.len() > 1
        && text.chars().all(|c| c.is_ascii_alphanumeric() || "/._-~".contains(c))
        && plain(text).is_none();
    if is_plain { text.into() } else { Value::from(text).to_string() }
}

impl Reader<'_> {
    fn next(&mut self) -> Result<Event> {
        self.parser.next_token().map(|(event, _)| event).map_err(|e| e.to_string())
    }

    fn value(&mut self, event: Event, depth: usize) -> Result<Value> {
        if depth > 100 {
            return Err("too deep".into());
        }
        let (anchor, value) = match event {
            Event::Scalar(_, _, _, Some(_)) | Event::SequenceStart(_, Some(_)) | Event::MappingStart(_, Some(_)) => {
                return Err("tags are not allowed".into());
            }
            Event::Alias(anchor) => return self.known.get(&anchor).cloned().ok_or("an unknown alias".into()),
            Event::Scalar(text, TScalarStyle::Plain, anchor, None) => {
                let value = match plain(&text) {
                    Some(value) => value,
                    None => (self.fill)(text)?.into(),
                };
                (anchor, value)
            }
            Event::Scalar(text, _, anchor, None) => (anchor, (self.fill)(text)?.into()),
            Event::SequenceStart(anchor, None) => {
                let mut items = Vec::new();
                loop {
                    match self.next()? {
                        Event::SequenceEnd => break,
                        event => items.push(self.value(event, depth + 1)?),
                    }
                }
                (anchor, items.into())
            }
            Event::MappingStart(anchor, None) => {
                let mut items = Map::new();
                loop {
                    let name = match self.next()? {
                        Event::MappingEnd => break,
                        Event::Scalar(name, style, _, None) => {
                            // other keys name no setting
                            Some(name).filter(|name| style != TScalarStyle::Plain || plain(name).is_none())
                        }
                        event => {
                            self.value(event, depth + 1)?;
                            None
                        }
                    };
                    let event = self.next()?;
                    let value = self.value(event, depth + 1)?;
                    if let Some(name) = name {
                        items.insert(name, value);
                    }
                }
                (anchor, Value::Object(items))
            }
            event => return Err(format!("unexpected {event:?}")),
        };
        if anchor > 0 {
            self.known.insert(anchor, value.clone());
        }
        Ok(value)
    }
}

/// What a word without quotes is, unless it is text.
fn plain(text: &str) -> Option<Value> {
    match text {
        "" | "~" | "null" | "Null" | "NULL" => return Some(Value::Null),
        "yes" | "Yes" | "YES" | "true" | "True" | "TRUE" | "on" | "On" | "ON" => return Some(true.into()),
        "no" | "No" | "NO" | "false" | "False" | "FALSE" | "off" | "Off" | "OFF" => return Some(false.into()),
        _ => {}
    }
    if pyext::re!(r"\A[-+]?(?:0b[01_]+|0x[0-9a-fA-F_]+|0[0-7_]*|[1-9][0-9_]*)\Z").is_match(text) {
        let digits = text.replace('_', "");
        let (sign, digits) = match digits.strip_prefix('-') {
            Some(rest) => (-1, rest),
            None => (1, digits.strip_prefix('+').unwrap_or(&digits)),
        };
        let number = match (digits.strip_prefix("0b"), digits.strip_prefix("0x"), digits.strip_prefix('0')) {
            (Some(rest), ..) => i64::from_str_radix(rest, 2),
            (_, Some(rest), _) => i64::from_str_radix(rest, 16),
            (.., Some(rest)) if !rest.is_empty() => i64::from_str_radix(rest, 8),
            _ => digits.parse(),
        };
        return number.ok().map(|number| (sign * number).into());
    }
    let is_number =
        pyext::re!(r"\A(?:[-+]?[0-9][0-9_]*\.[0-9_]*(?:[eE][-+][0-9]+)?|\.[0-9][0-9_]*(?:[eE][-+][0-9]+)?)\Z");
    if is_number.is_match(text) {
        return Number::from_f64(text.replace('_', "").parse().ok()?).map(Value::Number);
    }
    None
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn what_is_written_can_be_read() {
        let tree = serde_json::json!({
            "log": {"level": "info", "yes": "no", "path": "~/a b/${HOME}"},
            "list": [1, "x: y", {"a": null}], "~": "", "n": {"date": "2024-01-02", "e": "1e3", "t": "true", "x": 0.5},
            "empty": {}, "text": "a\nb\t\u{85}ü # c",
        });
        assert_eq!(read(&write(&tree), &Ok), Ok(tree));
        assert_eq!(read(&write(&Value::Null), &Ok), Ok(Value::Null));
    }

    #[test]
    fn words_of_yaml_1_1() {
        let read = |text: &str| super::read(text, &|text| Ok(text));
        let text = "a: 0600\nb: yes\nc: 'yes'\nd: 1e3\ne: 1.5e+3\nf: -0x1F\ng: 1_000\nh: ~\ni: [&x {k: 1}, *x]\n3: j\n";
        let expected = json!({
            "a": 384, "b": true, "c": "yes", "d": "1e3", "e": 1500.0, "f": -31, "g": 1000, "h": null,
            "i": [{"k": 1}, {"k": 1}],
        });
        assert_eq!(read(text), Ok(expected));
        assert_eq!(read(""), Ok(json!(null)));
        assert_eq!(read("# nothing"), Ok(json!(null)));
        assert!(read("a: !!python/object x").is_err());
        assert!(read("a: b: c").is_err());
        assert!(read("a: 1\n---\nb: 1").is_err());
    }
}

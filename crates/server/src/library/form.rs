//! Reads what a caller sends, as FastAPI does.

use ::library::fault::Fault;
use axum::http::header;
use blocks::document::Tier;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use crate::http::{Call, text};

/// Why there is no answer.
pub enum Refusal {
    Fault(Fault),
    /// The request has not the right form.
    Form(Vec<Value>),
    /// There is nothing at this address.
    Nothing,
    /// But not with this method.
    Method,
}

pub type Result<T> = std::result::Result<T, Refusal>;

impl From<Fault> for Refusal {
    fn from(fault: Fault) -> Self {
        Self::Fault(fault)
    }
}

fn wrong(kind: &str, place: &[&str], message: &str, input: Value) -> Value {
    json!({"type": kind, "loc": place, "msg": message, "input": input})
}

/// The parameters in an address. What is wrong is told all at once.
pub struct Query {
    pairs: Vec<(String, String)>,
    faults: Vec<Value>,
}

impl Query {
    pub fn new(call: &Call) -> Self {
        let read = |text: &str| pyext::unquote(&text.replace('+', " "));
        let pairs = call.query.as_deref().unwrap_or_default().split('&').filter(|pair| !pair.is_empty());
        let pairs = pairs.map(|pair| pair.split_once('=').unwrap_or((pair, "")));
        Self { pairs: pairs.map(|(name, value)| (read(name), read(value))).collect(), faults: Vec::new() }
    }

    /// The last one counts.
    pub fn text(&self, name: &str) -> Option<String> {
        self.pairs.iter().rev().find(|pair| pair.0 == name).map(|pair| pair.1.clone())
    }

    pub fn needed(&mut self, name: &str) -> String {
        self.text(name).unwrap_or_else(|| {
            self.faults.push(wrong("missing", &["query", name], "Field required", Value::Null));
            String::new()
        })
    }

    fn read<T>(&mut self, name: &str, kind: &str, message: &str, read: impl Fn(&str) -> Option<T>) -> Option<T> {
        let text = self.text(name)?;
        let value = read(&text);
        if value.is_none() {
            self.faults.push(wrong(kind, &["query", name], message, text.into()));
        }
        value
    }

    pub fn number(&mut self, name: &str) -> Option<i64> {
        let message = "Input should be a valid integer, unable to parse string as an integer";
        self.read(name, "int_parsing", message, |text| pyext::strip(text).parse().ok())
    }

    pub fn flag(&mut self, name: &str) -> bool {
        let message = "Input should be a valid boolean, unable to interpret input";
        let read = |text: &str| match text.to_lowercase().as_str() {
            "1" | "true" | "t" | "yes" | "y" | "on" => Some(true),
            "0" | "false" | "f" | "no" | "n" | "off" => Some(false),
            _ => None,
        };
        self.read(name, "bool_parsing", message, read).unwrap_or(false)
    }

    /// One of some words.
    pub fn word<T>(&mut self, name: &str, named: impl Fn(&str) -> Option<T>) -> Option<T> {
        self.read(name, "literal_error", "Input should be one of the known words", named)
    }

    pub fn tier(&mut self, name: &str) -> Option<Tier> {
        self.word(name, Tier::named)
    }

    pub fn needed_tier(&mut self) -> Tier {
        let text = self.needed("tier");
        if text.is_empty() && self.text("tier").is_none() {
            return Tier::Flash;
        }
        self.tier("tier").unwrap_or(Tier::Flash)
    }

    /// Fails if anything was wrong.
    pub fn check(&mut self) -> Result<()> {
        if self.faults.is_empty() { Ok(()) } else { Err(Refusal::Form(std::mem::take(&mut self.faults))) }
    }
}

/// A whole number in a path.
pub fn number(name: &str, text: &str) -> Result<i64> {
    let message = "Input should be a valid integer, unable to parse string as an integer";
    pyext::strip(text)
        .parse()
        .map_err(|_| Refusal::Form(vec![wrong("int_parsing", &["path", name], message, text.into())]))
}

pub fn unknown_word(name: &str, text: &str) -> Refusal {
    let message = "Input should be one of the known words";
    Refusal::Form(vec![wrong("literal_error", &["path", name], message, text.into())])
}

/// The JSON in a request. `None` if there is no body.
pub fn optional_body<T: DeserializeOwned>(call: &Call, body: &[u8]) -> Result<Option<T>> {
    if body.is_empty() {
        return Ok(None);
    }
    let refuse = |kind: &str, message: &str| Err(Refusal::Form(vec![wrong(kind, &["body"], message, Value::Null)]));
    let kind = text(&call.headers, header::CONTENT_TYPE).unwrap_or_default();
    let kind = kind.split(';').next().unwrap_or_default().trim().to_lowercase();
    let is_json = kind == "application/json" || kind.starts_with("application/") && kind.ends_with("+json");
    if !is_json {
        return refuse("model_attributes_type", "Input should be a valid dictionary or object to extract fields from");
    }
    let Ok(value) = serde_json::from_slice::<Value>(body) else {
        return refuse("json_invalid", "JSON decode error");
    };
    match T::deserialize(value) {
        Ok(value) => Ok(Some(value)),
        Err(e) => refuse("value_error", &e.to_string()),
    }
}

pub fn needed_body<T: DeserializeOwned>(call: &Call, body: &[u8]) -> Result<T> {
    let missing = || Refusal::Form(vec![wrong("missing", &["body"], "Field required", Value::Null)]);
    optional_body(call, body)?.ok_or_else(missing)
}

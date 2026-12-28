//! Reads the JSON in what a language model wrote, also if it is damaged or
//! stands between other words. The port of the package `json_repair` as far as
//! it matters here: only objects of whole numbers and lists of them are of
//! use, so texts are read roughly.

use serde_json::{Map, Number, Value};

const QUOTES: &[char] = &['"', '\'', '“', '”'];

/// Lists and objects in each other beyond this are no answer.
const MOST_DEEP: usize = 64;

/// The value that a text holds. Several that differ become a list.
pub fn read(text: &str) -> Value {
    serde_json::from_str(text).unwrap_or_else(|_| {
        let mut reader = Reader { text: text.chars().collect(), at: 0, inside: Vec::new(), has_tried: false };
        reader.all()
    })
}

/// The levels of `count` titles, if there is one for each and nothing else.
pub fn levels(value: &Value, count: usize) -> Option<Vec<i64>> {
    let levels = value.as_object().filter(|levels| levels.len() == count)?;
    let level = |i: usize| levels.get(&i.to_string())?.as_i64().filter(|level| (1..=6).contains(level));
    (0..count).map(level).collect()
}

/// `count` numbers that are 0 or 1.
pub fn flags(value: &Value, count: usize) -> Option<Vec<bool>> {
    let flags = value.as_array().filter(|flags| flags.len() == count)?;
    let flag = |flag: &Value| match flag.as_i64() {
        Some(0) => Some(false),
        Some(1) => Some(true),
        _ => None,
    };
    flags.iter().map(flag).collect()
}

/// What the reader is in the middle of.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Inside {
    List,
    Key,
    Member,
}

struct Reader {
    text: Vec<char>,
    at: usize,
    inside: Vec<Inside>,
    /// Whether a valid value was looked for once.
    has_tried: bool,
}

fn is_empty(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(is) => !is,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(text) => text.is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(members) => members.is_empty(),
    }
}

/// Whether two values have the same keys and kinds of values.
fn is_alike(a: &Value, b: &Value) -> bool {
    match (a, b) {
        (Value::Object(a), Value::Object(b)) => {
            a.len() == b.len() && a.iter().all(|(key, value)| b.get(key).is_some_and(|other| is_alike(value, other)))
        }
        (Value::Array(a), Value::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| is_alike(a, b)),
        (Value::Number(a), Value::Number(b)) => a.is_f64() == b.is_f64(),
        _ => std::mem::discriminant(a) == std::mem::discriminant(b),
    }
}

impl Reader {
    fn here(&self) -> Option<char> {
        self.text.get(self.at).copied()
    }

    fn after(&self, count: usize) -> Option<char> {
        self.text.get(self.at + count).copied()
    }

    fn skip_blanks(&mut self) {
        while self.here().is_some_and(char::is_whitespace) {
            self.at += 1;
        }
    }

    fn skip_comment(&mut self) {
        match (self.here(), self.after(1)) {
            (Some(mark @ '#'), _) | (Some(mark @ '/'), Some('/')) => {
                let ends = |c: char| {
                    matches!(c, '\n' | '\r')
                        || mark == '#'
                            && match c {
                                ']' => self.inside.contains(&Inside::List),
                                '}' => self.inside.contains(&Inside::Member),
                                ':' => self.inside.contains(&Inside::Key),
                                _ => false,
                            }
                };
                let rest = &self.text[self.at..];
                self.at += rest.iter().position(|c| ends(*c)).unwrap_or(rest.len());
            }
            (Some('/'), Some('*')) => {
                let rest = &self.text[self.at + 2..];
                let end = rest.windows(2).position(|pair| pair == ['*', '/']);
                self.at += 2 + end.map_or(rest.len(), |end| end + 2);
            }
            _ => self.at += 1,
        }
    }

    fn skip_blanks_and_comments(&mut self) {
        loop {
            self.skip_blanks();
            match (self.here(), self.after(1)) {
                (Some('#'), _) | (Some('/'), Some('/' | '*')) => self.skip_comment(),
                _ => return,
            }
        }
    }

    fn all(&mut self) -> Value {
        let mut found = vec![self.first()];
        while self.at < self.text.len() {
            self.inside.clear();
            let before = self.text[..self.at].iter().rfind(|c| !c.is_whitespace());
            let next = self.text[self.at..].iter().find(|c| !c.is_whitespace());
            let is_listed = before == Some(&',') || next == Some(&',');
            let value = self.first();
            if is_empty(&value) {
                self.at += 1;
                continue;
            }
            // the model may improve what it said first
            if found.last().is_some_and(|last| !is_listed && is_alike(last, &value) || is_empty(last)) {
                found.pop();
            }
            found.push(value);
        }
        if found.len() == 1 { found.remove(0) } else { Value::Array(found) }
    }

    /// The next value outside of others, or an empty text.
    fn first(&mut self) -> Value {
        if self.at == 0
            && let Some(value) = self.without_brace()
        {
            self.at = self.text.len();
            return value;
        }
        while let Some(c) = self.here() {
            match c {
                '{' | '[' => {
                    if let Some(value) = self.valid() {
                        return value;
                    }
                    return self.value();
                }
                '(' if self.is_value_in_brackets() => return self.in_brackets(),
                '#' | '/' => self.skip_comment(),
                _ => self.at += 1,
            }
        }
        Value::String(String::new())
    }

    /// An object that only lacks its first brace.
    fn without_brace(&self) -> Option<Value> {
        let text: String = self.text.iter().collect();
        let text = text.trim();
        let is_member = text.starts_with(QUOTES) && text.ends_with('}');
        let value = is_member.then(|| serde_json::from_str(&format!("{{{text}")).ok())?;
        value.filter(Value::is_object)
    }

    /// Whether more than a comma follows the first list or object.
    fn has_more_behind(&self) -> bool {
        if self.at != 0 {
            return true;
        }
        let (mut open, mut in_text, mut is_escaped) = (Vec::new(), false, false);
        for (i, c) in self.text.iter().enumerate() {
            match c {
                _ if is_escaped => is_escaped = false,
                '\\' if in_text => is_escaped = true,
                '"' => in_text = !in_text,
                _ if in_text => {}
                '{' => open.push('}'),
                '[' => open.push(']'),
                '}' | ']' => {
                    if open.pop() != Some(*c) {
                        return false;
                    }
                    if open.is_empty() {
                        let next = self.text[i + 1..].iter().find(|c| !c.is_whitespace());
                        return next.is_some_and(|c| *c != ',');
                    }
                }
                _ => {}
            }
        }
        false
    }

    /// A value from here on that is right as it is.
    fn valid(&mut self) -> Option<Value> {
        if self.has_tried || !self.has_more_behind() {
            return None;
        }
        self.has_tried = true;
        let rest: String = self.text[self.at..].iter().collect();
        let mut values = serde_json::Deserializer::from_str(&rest).into_iter::<Value>();
        let value = values.next()?.ok()?;
        self.at += rest[..values.byte_offset()].chars().count();
        Some(value)
    }

    /// A bracket at the start of a line with a value in it and nothing behind.
    fn is_value_in_brackets(&self) -> bool {
        let line = self.text[..self.at].iter().rev().take_while(|c| !matches!(c, '\n' | '\r'));
        if !line.copied().all(char::is_whitespace) {
            return false;
        }
        let rest: String = self.text[self.at + 1..].iter().collect();
        let inner = rest.trim_start();
        let is_word = ["true", "null", "none", "false"].iter().any(|word| inner.to_lowercase().starts_with(word));
        let starts = |c: char| matches!(c, ')' | '{' | '[' | '(' | '-' | '.') || QUOTES.contains(&c) || c.is_numeric();
        if !is_word && !inner.starts_with(starts) {
            return false;
        }
        let end = self.end_of_bracket();
        let behind = self.text[end..].iter().skip(1).take_while(|c| !matches!(c, '\n' | '\r'));
        behind.copied().all(char::is_whitespace)
    }

    /// Where the bracket that opens here is closed, or the end of the text.
    fn end_of_bracket(&self) -> usize {
        let (mut open, mut quote) = (0, None);
        for (i, c) in self.text.iter().enumerate().skip(self.at) {
            match (quote, c) {
                (Some(q), c) if q == *c => quote = None,
                (Some(_), _) => {}
                (None, c) if QUOTES.contains(c) => quote = Some(*c),
                (None, '(' | '[' | '{') => open += 1,
                (None, ')' | ']' | '}') => {
                    open -= 1;
                    if open == 0 {
                        return i;
                    }
                }
                _ => {}
            }
        }
        self.text.len()
    }

    fn in_brackets(&mut self) -> Value {
        let inner = &self.text[self.at + 1..self.end_of_bracket()];
        let mut open = 0;
        let is_list = inner.iter().all(|c| c.is_whitespace())
            || inner.iter().any(|c| {
                match c {
                    '(' | '[' | '{' => open += 1,
                    ')' | ']' | '}' => open -= 1,
                    _ => {}
                }
                *c == ',' && open == 0
            });
        self.at += 1;
        let mut items = self.list(')');
        if is_list || items.len() != 1 { Value::Array(items) } else { items.remove(0) }
    }

    /// The value here, or an empty text if there is none.
    fn value(&mut self) -> Value {
        while let Some(c) = self.here() {
            match c {
                _ if self.inside.len() > MOST_DEEP => break,
                '{' => {
                    self.at += 1;
                    return self.object();
                }
                '[' => {
                    self.at += 1;
                    return Value::Array(self.list(']'));
                }
                '(' => return self.in_brackets(),
                _ if QUOTES.contains(&c) || c.is_alphabetic() => return self.word(),
                '-' | '.' => return self.number(),
                _ if c.is_numeric() => return self.number(),
                '#' | '/' => {
                    self.skip_comment();
                    return Value::String(String::new());
                }
                _ => self.at += 1,
            }
        }
        Value::String(String::new())
    }

    fn list(&mut self, end: char) -> Vec<Value> {
        self.inside.push(Inside::List);
        let mut items = Vec::new();
        loop {
            self.skip_blanks_and_comments();
            match self.here() {
                None | Some('}') => break,
                Some(c) if c == end => break,
                Some(',') => {
                    self.at += 1;
                    continue;
                }
                _ => {}
            }
            let value = match self.here() {
                Some(c) if QUOTES.contains(&c) && self.is_member(c) => self.object(),
                _ => self.value(),
            };
            let is_nothing = match &value {
                Value::String(text) => text.is_empty(),
                Value::Array(items) => items.is_empty(),
                Value::Object(members) => members.is_empty(),
                _ => false,
            };
            let next = self.text[self.at.min(self.text.len())..].iter().find(|c| !c.is_whitespace());
            if is_nothing && next != Some(&',') && next != Some(&end) {
                self.at += 1;
            } else if value != "..." {
                items.push(value);
            }
        }
        self.at += 1;
        self.inside.pop();
        items
    }

    /// Whether a colon follows the text that starts with this quote.
    fn is_member(&self, quote: char) -> bool {
        self.find(quote, self.at + 1).is_some_and(|end| self.next_after(end) == Some(':'))
    }

    fn object(&mut self) -> Value {
        let start = self.at;
        let mut members = Map::new();
        loop {
            self.skip_blanks_and_comments();
            match self.here() {
                None | Some('}') => break,
                Some(',') => {
                    self.at += 1;
                    continue;
                }
                Some(':') => self.at += 1,
                _ => {}
            }
            self.inside.push(Inside::Key);
            let key = self.key();
            self.inside.pop();
            self.skip_blanks_and_comments();
            match self.here() {
                None | Some('}') => continue,
                _ => self.at += 1,
            }
            self.inside.push(Inside::Member);
            self.skip_blanks_and_comments();
            let value = match self.here() {
                Some(',' | '}') => Value::String(String::new()),
                _ => self.value(),
            };
            self.inside.pop();
            members.insert(key, value);
            if matches!(self.here(), Some(',' | '\'' | '"')) {
                self.at += 1;
            }
            if self.here() == Some(']') && self.inside.contains(&Inside::List) {
                self.at -= 1;
                break;
            }
        }
        self.at += 1;
        let end = self.at.min(self.text.len());
        let body = &self.text[start..end.saturating_sub(1).max(start)];
        if members.is_empty() && self.at - start > 2 && !body.contains(&':') {
            // the braces of a set
            self.at = start;
            return Value::Array(self.list(']'));
        }
        if self.inside.is_empty() {
            // members may stand behind a brace that came too early
            self.skip_blanks();
            if self.here() == Some(',') {
                self.at += 1;
                self.skip_blanks();
                if self.here().is_some_and(|c| QUOTES.contains(&c))
                    && let Value::Object(more) = self.object()
                {
                    members.extend(more);
                }
            }
        }
        Value::Object(members)
    }

    fn key(&mut self) -> String {
        while let Some(c) = self.here() {
            if matches!(c, '#' | '/') {
                self.skip_comment();
            } else if QUOTES.contains(&c) {
                return self.quoted();
            } else if c.is_alphanumeric() {
                let rest = &self.text[self.at..];
                let end = rest.iter().position(|c| *c == ':' || c.is_whitespace() || *c == '"').unwrap_or(rest.len());
                let key = rest[..end].iter().collect();
                self.at += end;
                self.skip_blanks();
                if self.here().is_none_or(|c| matches!(c, ':' | ',' | '"')) {
                    return key;
                }
                // a word of a remark
            } else {
                self.skip_blanks_and_comments();
                if matches!(self.here(), Some(':' | '}')) {
                    return String::new();
                }
                self.at += usize::from(self.here().is_some_and(|c| !c.is_alphanumeric() && !QUOTES.contains(&c)));
            }
        }
        String::new()
    }

    /// Where a character comes next, from some places on, unless it is escaped.
    fn find(&self, wanted: char, from: usize) -> Option<usize> {
        let mut is_escaped = false;
        let found = self.text.iter().enumerate().skip(from).find(|(_, c)| {
            let is_it = **c == wanted && !is_escaped;
            is_escaped = **c == '\\' && !is_escaped;
            is_it
        });
        found.map(|(at, _)| at)
    }

    fn next_after(&self, at: usize) -> Option<char> {
        self.text.iter().skip(at + 1).find(|c| !c.is_whitespace()).copied()
    }

    /// Whether a quote inside of a key ends it: nothing else has to come
    /// before the next colon.
    fn ends_key(&self, close: char) -> bool {
        let rest = &self.text[self.at + 1..];
        match rest.iter().position(|c| *c == close || matches!(c, ':' | '}')) {
            Some(next) if rest[next] == close => rest[..next].iter().all(|c| c.is_whitespace()),
            _ => true,
        }
    }

    /// Whether a colon inside of a key ends it, as its second quote is missing.
    fn lacks_quote(&self, open: char, close: char) -> bool {
        let Some(next) = self.find(open, self.at + 1) else { return true };
        let end = self.find(close, next + 1);
        end.is_some_and(|end| matches!(self.next_after(end), Some(',' | '}')))
    }

    /// A text in quotes, up to the second one or to what follows a text.
    fn quoted(&mut self) -> String {
        let open = self.here().unwrap_or('"');
        let (open, close) = match open {
            '“' => ('“', '”'),
            '\'' => ('\'', '\''),
            _ => ('"', '"'),
        };
        let is_key = self.inside.last() == Some(&Inside::Key);
        self.at += 1;
        if is_key && self.here() == Some(close) && self.after(1).is_some_and(char::is_alphanumeric) {
            // the first quote is there twice
            self.at += 1;
        }
        let mut out = String::new();
        while let Some(c) = self.here() {
            if c == close && (!is_key || self.ends_key(close)) {
                self.at += 1;
                break;
            }
            if is_key && c == ':' && !out.is_empty() && self.lacks_quote(open, close) {
                break;
            }
            if c == '\\' {
                self.at += 1;
                if !self
                    .here()
                    .is_some_and(|c| matches!(c, '\\' | 't' | 'n' | 'r' | 'b' | 'u' | 'x') || QUOTES.contains(&c))
                {
                    out.push('\\');
                }
            }
            out.extend(self.here());
            self.at += 1;
        }
        out
    }

    fn word(&mut self) -> Value {
        if self.here().is_some_and(|c| QUOTES.contains(&c)) {
            return Value::String(self.quoted());
        }
        let ends: &[char] = if self.inside.last() == Some(&Inside::List) { &[',', ']'] } else { &[',', '}'] };
        let rest = &self.text[self.at..];
        for (word, value) in [("true", true.into()), ("false", false.into()), ("null", Value::Null)] {
            if rest.len() >= word.len() && rest.iter().zip(word.chars()).all(|(a, b)| a.eq_ignore_ascii_case(&b)) {
                self.at += word.len();
                return value;
            }
        }
        let end = rest.iter().position(|c| ends.contains(c)).unwrap_or(rest.len());
        self.at += end;
        Value::String(rest[..end].iter().collect::<String>().trim_end().into())
    }

    fn number(&mut self) -> Value {
        let start = self.at;
        let is_member = self.inside.last() == Some(&Inside::Member);
        let mut digits = String::new();
        while let Some(c) = self.here() {
            let belongs = c.is_ascii_digit()
                || matches!(c, '-' | '.' | 'e' | 'E' | '/' | '_')
                || c == ',' && is_member && self.after(1) != Some(',')
                || c == '+' && digits.ends_with(['e', 'E']);
            if !belongs {
                break;
            }
            if c != '_' {
                digits.push(c);
            }
            self.at += 1;
        }
        if self.here().is_some_and(char::is_alphabetic) {
            self.at = start;
            return self.word();
        }
        if digits.ends_with([',', '-', 'e', 'E', '/', '+']) {
            digits.pop();
            self.at -= 1;
        }
        let whole = digits.parse::<i64>().ok().map(Number::from);
        let number = whole.or_else(|| digits.parse::<f64>().ok().and_then(Number::from_f64));
        number.map_or(Value::String(digits), Value::Number)
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::read;

    #[test]
    fn damaged_answers() {
        let wanted = json!({"0": 2, "1": 3});
        for text in [
            r#"{"0": 2, "1": 3}"#,
            "```json\n{\"0\": 2, \"1\": 3}\n```",
            "Here it is: {'0': 2, '1': 3,} I hope that helps.",
            r#"{"0": 2, "1": 3"#,
            r#""0": 2, "1": 3}"#,
            "{0: 2, 1: 3}",
            r#"{"0": 2 "1": 3}"#,
            "{\"0\": 2, // top\n \"1\": 3}",
            r#"{"0": 1, "1": 1} No, better: {"0": 2, "1": 3}"#,
        ] {
            assert_eq!(read(text), wanted, "{text}");
        }
        assert_eq!(read("[1, 0, 1"), json!([1, 0, 1]));
        assert_eq!(read("no idea"), json!(""));
        assert!(read(&"[".repeat(100_000)).is_array());
    }
}

//! Reads objects and operators from bytes.

use crate::{Dict, Object};

pub fn white(b: u8) -> bool {
    matches!(b, 0 | 9 | 10 | 12 | 13 | 32)
}

pub fn delimiter(b: u8) -> bool {
    matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

const MAX_DEPTH: usize = 128;

pub struct Lexer<'a> {
    pub data: &'a [u8],
    pub at: usize,
    /// Whether a dictionary had two values for a key.
    pub has_repeated_key: bool,
}

/// An operand or an operator of a content stream.
pub enum Token {
    Object(Object),
    Word(Vec<u8>),
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8], at: usize) -> Self {
        Self { data, at, has_repeated_key: false }
    }

    pub fn peek(&self) -> Option<u8> {
        self.data.get(self.at).copied()
    }

    pub fn skip_space(&mut self) {
        while let Some(b) = self.peek() {
            if white(b) {
                self.at += 1;
            } else if b == b'%' {
                while self.peek().is_some_and(|b| b != b'\n' && b != b'\r') {
                    self.at += 1;
                }
            } else {
                break;
            }
        }
    }

    pub fn eat(&mut self, word: &[u8]) -> bool {
        self.skip_space();
        let found = self.data[self.at.min(self.data.len())..].starts_with(word);
        if found {
            self.at += word.len();
        }
        found
    }

    fn word(&mut self) -> &'a [u8] {
        let start = self.at;
        while self.peek().is_some_and(|b| !white(b) && !delimiter(b)) {
            self.at += 1;
        }
        &self.data[start..self.at]
    }

    pub fn unsigned(&mut self) -> Option<u64> {
        self.skip_space();
        let start = self.at;
        while self.peek().is_some_and(|b| b.is_ascii_digit()) {
            self.at += 1;
        }
        std::str::from_utf8(&self.data[start..self.at]).ok()?.parse().ok()
    }

    fn name(&mut self) -> Vec<u8> {
        self.at += 1;
        let raw = self.word();
        let mut name = Vec::with_capacity(raw.len());
        let mut i = 0;
        while i < raw.len() {
            let hex = |b: Option<&u8>| b.and_then(|b| (*b as char).to_digit(16));
            match (raw[i], hex(raw.get(i + 1)), hex(raw.get(i + 2))) {
                (b'#', Some(high), Some(low)) => {
                    name.push((high * 16 + low) as u8);
                    i += 3;
                }
                (b, ..) => {
                    name.push(b);
                    i += 1;
                }
            }
        }
        name
    }

    fn literal(&mut self) -> Vec<u8> {
        self.at += 1;
        let mut out = Vec::new();
        let mut depth = 1;
        while let Some(b) = self.peek() {
            self.at += 1;
            match b {
                b'(' => depth += 1,
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        break;
                    }
                }
                b'\\' => {
                    let Some(escaped) = self.peek() else { break };
                    self.at += 1;
                    match escaped {
                        b'n' => out.push(b'\n'),
                        b'r' => out.push(b'\r'),
                        b't' => out.push(b'\t'),
                        b'b' => out.push(8),
                        b'f' => out.push(12),
                        b'0'..=b'7' => {
                            let mut value = u32::from(escaped - b'0');
                            for _ in 0..2 {
                                match self.peek() {
                                    Some(d @ b'0'..=b'7') => {
                                        value = value * 8 + u32::from(d - b'0');
                                        self.at += 1;
                                    }
                                    _ => break,
                                }
                            }
                            out.push(value as u8);
                        }
                        b'\r' => {
                            if self.peek() == Some(b'\n') {
                                self.at += 1;
                            }
                        }
                        b'\n' => {}
                        other => out.push(other),
                    }
                    continue;
                }
                b'\r' => {
                    if self.peek() == Some(b'\n') {
                        self.at += 1;
                    }
                    out.push(b'\n');
                    continue;
                }
                _ => {}
            }
            out.push(b);
        }
        out
    }

    fn hex(&mut self) -> Vec<u8> {
        self.at += 1;
        let mut digits = Vec::new();
        while let Some(b) = self.peek() {
            self.at += 1;
            if b == b'>' {
                break;
            }
            digits.extend((b as char).to_digit(16));
        }
        if digits.len() % 2 == 1 {
            digits.push(0);
        }
        digits.chunks(2).map(|pair| (pair[0] * 16 + pair[1]) as u8).collect()
    }

    /// The next operand or operator, `None` at the end of the data.
    pub fn token(&mut self, references: bool) -> Option<Token> {
        self.nested(references, 0)
    }

    fn nested(&mut self, references: bool, depth: usize) -> Option<Token> {
        self.skip_space();
        let object = match self.peek()? {
            b'/' => Object::Name(self.name()),
            b'(' => Object::Str(self.literal()),
            b'<' if self.data.get(self.at + 1) == Some(&b'<') => {
                self.at += 2;
                if depth >= MAX_DEPTH {
                    return None;
                }
                let mut dict = Dict::default();
                loop {
                    if self.eat(b">>") {
                        break;
                    }
                    let Some(Token::Object(Object::Name(key))) = self.nested(references, depth + 1) else {
                        // Skip what cannot be a key.
                        if self.peek().is_none() {
                            break;
                        }
                        continue;
                    };
                    if self.eat(b">>") {
                        break;
                    }
                    match self.nested(references, depth + 1)? {
                        Token::Object(value) => {
                            self.has_repeated_key |= dict.0.iter().any(|(known, _)| *known == key);
                            dict.set(&key, value);
                        }
                        Token::Word(_) => dict.set(&key, Object::Null),
                    }
                }
                Object::Dict(dict)
            }
            b'<' => Object::Str(self.hex()),
            b'[' => {
                self.at += 1;
                if depth >= MAX_DEPTH {
                    return None;
                }
                let mut items = Vec::new();
                while !self.eat(b"]") {
                    match self.nested(references, depth + 1) {
                        Some(Token::Object(item)) => items.push(item),
                        Some(Token::Word(_)) => {}
                        None => break,
                    }
                }
                Object::Array(items)
            }
            b')' | b'>' | b']' | b'{' | b'}' => {
                self.at += 1;
                return Some(Token::Word(vec![self.data[self.at - 1]]));
            }
            _ => {
                let word = self.word();
                match word {
                    b"true" => Object::Bool(true),
                    b"false" => Object::Bool(false),
                    b"null" => Object::Null,
                    _ => match number(word) {
                        Some(Object::Int(id)) if references && id >= 0 => {
                            let start = self.at;
                            match self.reference(id) {
                                Some(reference) => reference,
                                None => {
                                    self.at = start;
                                    Object::Int(id)
                                }
                            }
                        }
                        Some(value) => value,
                        None => return Some(Token::Word(word.to_vec())),
                    },
                }
            }
        };
        Some(Token::Object(object))
    }

    /// The rest of `12 0 R`.
    fn reference(&mut self, id: i64) -> Option<Object> {
        let generation = self.unsigned()?;
        self.skip_space();
        if self.peek() != Some(b'R') || self.data.get(self.at + 1).is_some_and(|b| !white(*b) && !delimiter(*b)) {
            return None;
        }
        self.at += 1;
        Some(Object::Ref((u32::try_from(id).ok()?, u16::try_from(generation).ok()?)))
    }

    pub fn object(&mut self) -> Option<Object> {
        match self.token(true)? {
            Token::Object(object) => Some(object),
            Token::Word(_) => None,
        }
    }
}

fn number(word: &[u8]) -> Option<Object> {
    let text = std::str::from_utf8(word).ok()?;
    if !word.first().is_some_and(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.')) {
        return None;
    }
    if let Ok(value) = text.parse::<i64>() {
        return Some(Object::Int(value));
    }
    let body = text.trim_start_matches(['+', '-']);
    if body.is_empty() || !body.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-') {
        return None;
    }
    // `--5` and `1.2-3` occur in broken files.
    let body = body.split('-').next()?;
    if !body.bytes().any(|b| b.is_ascii_digit()) {
        return Some(Object::Real(0.0));
    }
    let value: f64 = body.parse().ok()?;
    Some(Object::Real(if text.starts_with('-') { -value } else { value }))
}

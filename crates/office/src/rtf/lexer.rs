//! The parts that RTF is written in: the port of `lexer.py`, and what the
//! readers of groups share.

use std::borrow::Cow;

use codec::CodePage;
use docvortex_core::rtf_groups::group_spans;

use crate::{Result, wrong};

/// How many tokens a file may have, and how deep its groups may be.
const MOST_TOKENS: usize = 16_000_000;
const MOST_DEPTH: usize = 256;

pub enum Token<'a> {
    Open,
    Close,
    /// A control word in lower case with its number.
    Word(Cow<'a, str>, Option<i32>),
    /// A control symbol; a line feed for an escaped end of a line.
    Symbol(u8),
    /// A byte. Python reads a sign too, and fails to use a negative number.
    Hex(Option<u8>),
    Text(&'a [u8]),
    Binary(&'a [u8]),
}

/// The tokens of data that [`groups`] has found to be sound.
pub struct Lexer<'a> {
    data: &'a [u8],
    /// Where the next token starts.
    pub at: usize,
}

/// `int(pair, 16)`, which accepts a space or a sign next to one digit.
fn hex_pair(pair: &[u8]) -> Option<Option<u8>> {
    let digit = |b: u8| char::from(b).to_digit(16).map(|d| d as u8);
    let is_space = |b: u8| matches!(b, b' ' | b'\t'..=b'\r');
    Some(match (digit(pair[0]), digit(pair[1])) {
        (Some(a), Some(b)) => Some(a << 4 | b),
        (None, Some(b)) if is_space(pair[0]) || pair[0] == b'+' => Some(b),
        (None, Some(b)) if pair[0] == b'-' => Some(b).filter(|b| *b == 0),
        (Some(a), None) if is_space(pair[1]) => Some(a),
        _ => return None,
    })
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, at: 0 }
    }

    fn take_while(&mut self, is_good: impl Fn(u8) -> bool) -> &'a [u8] {
        let rest = &self.data[self.at..];
        let count = rest.iter().position(|b| !is_good(*b)).unwrap_or(rest.len());
        self.at += count;
        &rest[..count]
    }

    fn take_if(&mut self, wanted: u8) -> bool {
        let is_next = self.data.get(self.at) == Some(&wanted);
        self.at += usize::from(is_next);
        is_next
    }

    fn word(&mut self) -> Token<'a> {
        let name = String::from_utf8_lossy(self.take_while(|b| b.is_ascii_alphabetic()));
        let name = if name.bytes().any(|b| b.is_ascii_uppercase()) { name.to_ascii_lowercase().into() } else { name };
        let is_negative = self.take_if(b'-');
        let digits = self.take_while(|b| b.is_ascii_digit());
        let number = digits.iter().fold(0i64, |n, b| n.saturating_mul(10).saturating_add(i64::from(b - b'0')));
        let number = i32::try_from(if is_negative { -number } else { number }).ok();
        let number = number.filter(|_| !digits.is_empty());
        self.take_if(b' ');
        if name == "bin" {
            let rest = &self.data[self.at..];
            let count = usize::try_from(number.unwrap_or(0)).unwrap_or(0).min(rest.len());
            self.at += count;
            return Token::Binary(&rest[..count]);
        }
        Token::Word(name, number)
    }
}

impl<'a> Iterator for Lexer<'a> {
    type Item = Token<'a>;

    fn next(&mut self) -> Option<Token<'a>> {
        let first = *self.data.get(self.at)?;
        if !b"{}\\".contains(&first) {
            return Some(Token::Text(self.take_while(|b| !b"{}\\".contains(&b))));
        }
        self.at += 1;
        if first != b'\\' {
            return Some(if first == b'{' { Token::Open } else { Token::Close });
        }
        let Some(&next) = self.data.get(self.at) else { return Some(Token::Symbol(b'\\')) };
        if next.is_ascii_alphabetic() {
            return Some(self.word());
        }
        self.at += 1;
        Some(match next {
            b'\r' | b'\n' => {
                if next == b'\r' {
                    self.take_if(b'\n');
                }
                Token::Symbol(b'\n')
            }
            b'\'' => match self.data.get(self.at..self.at + 2).and_then(hex_pair) {
                Some(value) => {
                    self.at += 2;
                    Token::Hex(value)
                }
                None => Token::Symbol(b'\''),
            },
            _ => Token::Symbol(next),
        })
    }
}

/// The groups inside a group, in the order in which they end: all of them or
/// only those directly inside.
pub fn groups(data: &[u8], only_direct: bool) -> Result<Vec<&[u8]>> {
    match group_spans(data, only_direct, MOST_TOKENS, MOST_DEPTH) {
        Ok(spans) => Ok(spans.into_iter().map(|(start, end)| &data[start..end]).collect()),
        Err(e) => wrong(e.message),
    }
}

/// The first control word of a group that says what it is for.
pub fn destination(group: &[u8]) -> Option<String> {
    let start = &group[..group.len().min(256)];
    let words = start.iter().enumerate().filter(|(_, b)| **b == b'\\').filter_map(|(at, _)| {
        let rest = &start[at + 1..];
        let count = rest.iter().take_while(|b| b.is_ascii_alphabetic()).count();
        (count > 0).then(|| String::from_utf8_lossy(&rest[..count]).to_ascii_lowercase())
    });
    words.take(3).find(|name| !["rtf", "ansi", "deff"].contains(&name.as_str()))
}

pub fn named_groups<'a>(data: &'a [u8], name: &str) -> Result<Vec<&'a [u8]>> {
    let mut found = groups(data, false)?;
    found.retain(|group| destination(group).as_deref() == Some(name));
    Ok(found)
}

fn number(digits: &[u8]) -> i64 {
    digits.iter().fold(0, |n: i64, b| n.saturating_mul(10).saturating_add(i64::from(b - b'0')))
}

/// The number and what follows it.
pub fn leading_number(data: &[u8], signed: bool) -> Option<(i64, &[u8])> {
    let unsigned = data.strip_prefix(b"-").filter(|_| signed);
    let digits = unsigned.unwrap_or(data);
    let count = digits.iter().take_while(|b| b.is_ascii_digit()).count();
    let value = (count > 0).then(|| number(&digits[..count]))?;
    Some((if unsigned.is_some() { -value } else { value }, &digits[count..]))
}

/// What follows each place where a control word starts with this name.
pub fn after<'a>(data: &'a [u8], name: &str) -> impl Iterator<Item = &'a [u8]> {
    let starts = data.iter().enumerate().filter(|(_, b)| **b == b'\\').map(|(at, _)| &data[at + 1..]);
    starts.filter_map(move |rest| {
        let (start, rest) = rest.split_at_checked(name.len())?;
        (start == name.as_bytes()).then_some(rest)
    })
}

/// The number of the first control word of this name that has one.
pub fn number_of(data: &[u8], name: &str) -> Option<i64> {
    after(data, name).find_map(|rest| leading_number(rest, false)).map(|(value, _)| value)
}

/// The same for numbers that may be negative.
pub fn signed_number_of(data: &[u8], name: &str) -> Option<i64> {
    after(data, name).find_map(|rest| leading_number(rest, true)).map(|(value, _)| value)
}

/// Characters that have control words.
pub fn special(name: &str) -> Option<&'static str> {
    Some(match name {
        "bullet" => "•",
        "emdash" => "—",
        "endash" => "–",
        "emspace" | "enspace" | "qmspace" | "tab" => " ",
        "ldblquote" => "“",
        "rdblquote" => "”",
        "lquote" => "‘",
        "rquote" => "’",
        "line" => "\n",
        _ => return None,
    })
}

/// Joins the halves of characters that are written as two numbers.
#[derive(Default)]
pub struct Halves(Option<u16>);

impl Halves {
    /// The text of the next number, with a sign for a lost first half.
    pub fn add(&mut self, value: i32) -> String {
        let unit = value as u16;
        let mut out = String::new();
        if let (0xdc00..=0xdfff, Some(high)) = (unit, self.0) {
            self.0 = None;
            let value = 0x10000 + (u32::from(high - 0xd800) << 10) + u32::from(unit - 0xdc00);
            out.extend(char::from_u32(value));
            return out;
        }
        if self.0.take().is_some() {
            out.push(char::REPLACEMENT_CHARACTER);
        }
        if (0xd800..=0xdbff).contains(&unit) {
            self.0 = Some(unit);
        } else {
            out.push(char::from_u32(unit.into()).unwrap_or(char::REPLACEMENT_CHARACTER));
        }
        out
    }

    /// The same, but a first half that follows another one takes its place.
    pub fn replace(&mut self, value: i32) -> String {
        if (0xd800..=0xdbff).contains(&(value as u16)) {
            self.0 = None;
        }
        self.add(value)
    }

    /// The sign for a first half at the end.
    pub fn finish(&mut self) -> &'static str {
        if self.0.take().is_some() { "\u{fffd}" } else { "" }
    }
}

/// Skips the characters that stand for a number for old readers.
#[derive(Default)]
pub struct Skip(pub usize);

impl Skip {
    pub fn one(&mut self) -> bool {
        let skips = self.0 > 0;
        self.0 -= usize::from(skips);
        skips
    }

    /// The text without its line ends and what is skipped.
    pub fn text(&mut self, data: &[u8]) -> Vec<u8> {
        let mut data: Vec<u8> = data.iter().copied().filter(|b| !b"\r\n".contains(b)).collect();
        let skipped = self.0.min(data.len());
        self.0 -= skipped;
        data.drain(..skipped);
        data
    }
}

/// The parameter of `\uc`: how much text follows each number of a character.
pub fn skipped_after(number: Option<i32>) -> usize {
    usize::try_from(number.unwrap_or(0)).unwrap_or(0)
}

pub fn byte(value: Option<u8>) -> Result<u8> {
    value.map_or_else(|| wrong("an RTF file has a negative byte"), Ok)
}

/// All text of a group.
pub fn text_of(group: &[u8], page: CodePage) -> Result<String> {
    let mut out = String::new();
    let mut bytes = Vec::new();
    let mut after_number = 1;
    let mut skip = Skip(0);
    let mut halves = Halves::default();
    for token in Lexer::new(group) {
        if !matches!(token, Token::Hex(_) | Token::Text(_)) {
            out += &page.decode_lossy(&std::mem::take(&mut bytes));
        }
        match token {
            Token::Word(name, number) => match (&*name, number) {
                ("uc", _) => after_number = skipped_after(number),
                ("u", Some(value)) => {
                    out += &halves.replace(value);
                    skip.0 = after_number;
                }
                _ => out += special(&name).unwrap_or_default(),
            },
            Token::Hex(value) => {
                if !skip.one() {
                    bytes.push(byte(value)?);
                }
            }
            Token::Text(data) => bytes.extend(skip.text(data)),
            Token::Symbol(symbol @ (b'\\' | b'{' | b'}')) => out.push(symbol.into()),
            Token::Symbol(b'~') => out.push('\u{a0}'),
            Token::Symbol(b'_') => out.push('-'),
            Token::Symbol(_) | Token::Open | Token::Close | Token::Binary(_) => {}
        }
    }
    out += &page.decode_lossy(&bytes);
    out += halves.finish();
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_groups_and_numbers() {
        let data = br"{\rtf1{\info{\title a\'e9\u8364?\'80}{\author b}}}";
        let titles = named_groups(data, "title").unwrap();
        assert_eq!(titles, [br"{\title a\'e9\u8364?\'80}"]);
        assert_eq!(text_of(titles[0], CodePage::WESTERN).unwrap(), "aé€€");
        assert_eq!(groups(data, true).unwrap().len(), 1);
        assert_eq!(signed_number_of(br"\listidx\listid-12", "listid"), Some(-12));
        assert_eq!(number_of(br"\listid-12", "listid"), None);
    }

    #[test]
    fn joins_halves() {
        assert_eq!(text_of(br"{\uc0\u-10179\u-8704 x\u-10179}", CodePage::WESTERN).unwrap(), "😀x\u{fffd}");
    }
}

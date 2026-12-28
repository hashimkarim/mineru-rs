//! Reads objects as pypdf does, also those of damaged files: `read_object` and
//! the classes in `pypdf/generic`. What a damaged object turns into, and
//! whether its error reaches the caller, decides which files are read with OCR.

use crate::lexer::white;
use crate::{Dict, File, Object, Stream};

/// Why something cannot be read. Some of these are passed over by callers.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Fault {
    /// It is not what should be there.
    Wrong,
    /// The same, with a stream or at the end of the data.
    Stream,
    /// A number is none.
    Number,
    /// It is larger than pypdf allows, or refers to itself.
    Limit,
    /// Anything that pypdf does not expect.
    Other,
}

pub type Read<T> = Result<T, Fault>;

/// Calls of Python functions limit how deep objects can be.
const MOST_DEPTH: usize = 450;
const MOST_ITEMS: usize = 100_000;
const MOST_COMMENTS: usize = 1000;
/// The longest names, numbers and streams.
const MOST_NAME: usize = 4096;
const MOST_NUMBER: usize = 64;
pub const MOST_BYTES: usize = 75_000_000;

/// White space of `bytes.isspace` and of `\s`, which has no zero.
fn is_space(b: u8) -> bool {
    matches!(b, 9..=13 | 32)
}

fn hex_digit(b: u8) -> Option<u8> {
    (b as char).to_digit(16).map(|digit| digit as u8)
}

/// Python's `int` of bytes.
pub fn int(text: &[u8]) -> Option<i64> {
    let text = std::str::from_utf8(text).ok()?.trim_matches(|c: char| c.is_ascii() && is_space(c as u8));
    let (sign, digits) = match text.as_bytes().first()? {
        b'-' => (-1, &text[1..]),
        b'+' => (1, &text[1..]),
        _ => (1, text),
    };
    let is_good = !digits.is_empty()
        && digits.split('_').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_digit()));
    // no file is as large as the largest number
    is_good.then(|| sign * digits.replace('_', "").parse::<i64>().unwrap_or(i64::MAX))
}

fn number(text: &[u8]) -> Object {
    if text.contains(&b'.') {
        let value = std::str::from_utf8(text).ok().and_then(|text| text.parse().ok());
        Object::Real(value.unwrap_or(0.0))
    } else {
        Object::Int(int(text).unwrap_or(0))
    }
}

/// `12 0 R` with a character after it that is no letter: the reference and
/// where that character is.
fn reference(text: &[u8]) -> Option<(Object, usize)> {
    let digits = |from: usize| from + text[from..].iter().take_while(|b| b.is_ascii_digit()).count();
    let space = |from: usize| from + text[from..].iter().take_while(|b| is_space(**b)).count();
    let start = usize::from(matches!(text.first(), Some(b'+' | b'-')));
    let first = digits(start);
    let second = space(first);
    let end = digits(second);
    let letter = space(end);
    let is_good = first > start && second > first && end > second && letter > end;
    if !is_good || text.get(letter) != Some(&b'R') || text.get(letter + 1)?.is_ascii_alphabetic() {
        return None;
    }
    // no object has a number that does not fit
    let id = int(&text[..first]).and_then(|id| u32::try_from(id).ok());
    let generation = int(&text[second..end]).and_then(|generation| u16::try_from(generation).ok());
    Some((Object::Ref(id.zip(generation).unwrap_or((u32::MAX, u16::MAX))), letter + 1))
}

/// Reads `data` from a place on. It can stand behind the end, as a file can.
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub at: usize,
    /// None for a content stream, which cannot refer to objects.
    file: Option<&'a File>,
    depth: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8], at: usize, file: &'a File) -> Self {
        Self { data, at, file: Some(file), depth: 0 }
    }

    pub fn detached(data: &'a [u8]) -> Self {
        Self { data, at: 0, file: None, depth: 0 }
    }

    fn flaw(&self) {
        if let Some(file) = self.file {
            file.flaw();
        }
    }

    pub fn read(&mut self, count: usize) -> &'a [u8] {
        let from = self.at.min(self.data.len());
        let found = &self.data[from..from.saturating_add(count).min(self.data.len())];
        self.at += found.len();
        found
    }

    pub fn next(&mut self) -> Option<u8> {
        self.read(1).first().copied()
    }

    pub fn back(&mut self, count: usize) {
        self.at = self.at.saturating_sub(count);
    }

    /// The next character that is no white space, and goes past it.
    pub fn next_solid(&mut self) -> Option<u8> {
        loop {
            match self.next() {
                Some(b) if white(b) => {}
                b => return b,
            }
        }
    }

    /// Stands on the next character that is no white space, or on the last one
    /// at the end.
    pub fn skip_space(&mut self) {
        self.next_solid();
        self.back(1);
    }

    /// Reads up to white space and past one of it.
    pub fn word(&mut self, most: usize) -> &'a [u8] {
        let start = self.at;
        loop {
            match self.next() {
                Some(b) if is_space(b) || b == 0 => return &self.data[start..self.at - 1],
                Some(_) if self.at - start > most => return &self.data[start..self.at - 1],
                Some(_) => {}
                None => return &self.data[start.min(self.data.len())..],
            }
        }
    }

    pub fn skip_comment(&mut self) -> Read<()> {
        let mut b = self.next();
        self.back(1);
        if b == Some(b'%') {
            while !matches!(b, Some(b'\n' | b'\r')) {
                b = self.next();
                if b.is_none() {
                    return Err(Fault::Stream);
                }
            }
        }
        Ok(())
    }

    /// Reads up to what `find` finds in the rest, which has `length` bytes, or
    /// to the end. pypdf looks through pieces of 16, 32, … bytes, and only as
    /// long as all of them together are shorter than `most`.
    fn until(&mut self, length: usize, most: usize, find: impl Fn(&[u8]) -> Option<usize>) -> Read<&'a [u8]> {
        let from = self.at.min(self.data.len());
        let rest = &self.data[from..];
        let found = find(&rest[..rest.len().min(most)]);
        let needed = found.map_or(rest.len(), |at| at + length);
        let (mut seen, mut piece) = (0, 16);
        while seen < needed {
            seen += piece.min(rest.len() - seen);
            if seen >= most {
                return Err(Fault::Limit);
            }
            piece = if piece < 8192 { piece * 2 } else { piece };
        }
        let end = found.unwrap_or(rest.len());
        self.at = from + end;
        Ok(&rest[..end])
    }

    pub fn number(&mut self) -> Read<Object> {
        let is_other = |b: &u8| !matches!(b, b'+'..=b'.' | b'0'..=b'9');
        self.until(1, MOST_NUMBER, |rest| rest.iter().position(is_other)).map(number)
    }

    pub fn until_delimiter(&mut self, most: usize) -> Read<&'a [u8]> {
        let is_end =
            |b: &u8| is_space(*b) || matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%');
        self.until(1, most, |rest| rest.iter().position(is_end))
    }

    fn name(&mut self) -> Read<Vec<u8>> {
        self.at += 1;
        let raw = self.until_delimiter(MOST_NAME)?;
        let mut name = Vec::with_capacity(raw.len());
        let mut at = 0;
        while at < raw.len() {
            let code = match raw[at + 1..raw.len().min(at + 3)] {
                _ if raw[at] != b'#' => None,
                [high, low] => match (hex_digit(high), hex_digit(low)) {
                    (Some(high), Some(low)) => Some(high * 16 + low),
                    (None, Some(low)) if high == b'+' || high == b'-' && low == 0 => Some(low),
                    _ => None,
                },
                [digit] => hex_digit(digit),
                _ => None,
            };
            name.push(code.unwrap_or(raw[at]));
            at += if code.is_some() { 3 } else { 1 };
        }
        Ok(name)
    }

    fn literal(&mut self) -> Read<Vec<u8>> {
        self.at += 1;
        let mut out = Vec::new();
        let mut open = 1;
        loop {
            let mut b = self.next().ok_or(Fault::Stream)?;
            match b {
                b'(' => open += 1,
                b')' => {
                    open -= 1;
                    if open == 0 {
                        return Ok(out);
                    }
                }
                b'\\' => {
                    let Some(escaped) = self.next() else { return Err(Fault::Stream) };
                    let plain = match escaped {
                        b'n' => Some(b'\n'),
                        b'r' => Some(b'\r'),
                        b't' => Some(b'\t'),
                        b'b' => Some(8),
                        b'f' => Some(12),
                        b'(' | b')' | b'/' | b'\\' | b' ' | b'%' | b'<' | b'>' | b'[' | b']' | b'#' | b'_' | b'&'
                        | b'$' => Some(escaped),
                        _ => None,
                    };
                    if let Some(plain) = plain {
                        out.push(plain);
                        continue;
                    }
                    if escaped.is_ascii_digit() && escaped < b'8' {
                        let start = self.at - 1;
                        let mut value = u32::from(escaped - b'0');
                        for _ in 0..2 {
                            match self.next() {
                                Some(digit @ b'0'..=b'7') => value = value * 8 + u32::from(digit - b'0'),
                                _ => {
                                    self.back(1);
                                    break;
                                }
                            }
                        }
                        out.push(u8::try_from(value).unwrap_or(b'\\'));
                        if value > 255 {
                            self.at = start;
                        }
                        continue;
                    }
                    if matches!(escaped, b'\n' | b'\r') {
                        if self.next().is_some_and(|b| !matches!(b, b'\n' | b'\r')) {
                            self.back(1);
                        }
                        continue;
                    }
                    out.push(b'\\');
                    b = escaped;
                }
                _ => {}
            }
            out.push(b);
        }
    }

    fn hex(&mut self) -> Read<Vec<u8>> {
        self.at += 1;
        let mut digits = Vec::new();
        loop {
            match self.next_solid().ok_or(Fault::Stream)? {
                b'>' => break,
                b => digits.push(hex_digit(b).ok_or(Fault::Stream)?),
            }
        }
        Ok(digits.chunks(2).map(|pair| pair[0] * 16 + pair.get(1).copied().unwrap_or(0)).collect())
    }

    fn array(&mut self) -> Read<Object> {
        self.at += 1;
        let mut items = Vec::new();
        loop {
            match self.next() {
                Some(b) if is_space(b) || b == 0 => continue,
                None | Some(b']') => return Ok(Object::Array(items)),
                Some(b'%') => {
                    self.back(1);
                    self.skip_comment()?;
                    continue;
                }
                Some(b) => {
                    if items.len() >= MOST_ITEMS {
                        return Err(Fault::Limit);
                    }
                    if b == b'n' {
                        let rest = self.read(3);
                        if rest == b"ull" {
                            items.push(Object::Null);
                            continue;
                        }
                        self.back(rest.len());
                    }
                    self.back(1);
                    items.push(self.object()?);
                }
            }
        }
    }

    /// A dictionary, or a stream if one follows.
    fn dictionary(&mut self) -> Read<Object> {
        self.at += 2;
        let mut dict = Dict::default();
        for count in 0.. {
            loop {
                match self.next_solid().ok_or(Fault::Stream)? {
                    b'%' => {
                        self.back(1);
                        self.skip_comment()?;
                    }
                    b'>' => {
                        self.read(1);
                        return self.stream(dict);
                    }
                    _ => break,
                }
            }
            self.back(1);
            if count >= MOST_ITEMS {
                return Err(Fault::Limit);
            }
            let key = match self.object() {
                Ok(Object::Null) => return self.stream(dict),
                Ok(Object::Name(key)) => key,
                Err(Fault::Limit) => return Err(Fault::Limit),
                Err(Fault::Number | Fault::Other) => {
                    self.flaw();
                    return Ok(Object::Dict(dict));
                }
                // it goes on with what follows
                Ok(_) | Err(Fault::Wrong | Fault::Stream) => {
                    self.flaw();
                    continue;
                }
            };
            self.skip_space();
            match self.object() {
                Ok(_) if dict.0.iter().any(|(known, _)| *known == key) => self.flaw(),
                Ok(value) => dict.0.push((key, value)),
                Err(Fault::Limit) => return Err(Fault::Limit),
                Err(_) => {
                    self.flaw();
                    return Ok(Object::Dict(dict));
                }
            }
        }
        unreachable!("the count has no end")
    }

    /// The stream that belongs to a dictionary, if there is one.
    fn stream(&mut self, mut dict: Dict) -> Read<Object> {
        let start = self.at;
        if self.next_solid() != Some(b's') || self.read(5) != b"tream" {
            self.at = start;
            return Ok(Object::Dict(dict));
        }
        let mut end = self.next();
        while end == Some(b' ') {
            end = self.next();
        }
        match end {
            Some(b'\n') => {}
            Some(b'\r') => {
                if self.next() != Some(b'\n') {
                    self.back(1);
                }
            }
            _ => return Err(Fault::Stream),
        }
        let length = match dict.raw("Length") {
            None => {
                self.flaw();
                Object::Int(-1)
            }
            Some(Object::Ref(id)) => match self.file.ok_or(Fault::Other)?.find(*id)? {
                Some(length) => (*length).clone(),
                None => Object::Int(-1),
            },
            Some(length) => length.clone(),
        };
        let start = self.at;
        let end_word = |rest: &[u8]| rest.windows(9).position(|word| word == b"endstream");
        let mut raw = match length {
            Object::Int(length @ 0..) => {
                let length = usize::try_from(length).unwrap_or(usize::MAX);
                if length > MOST_BYTES {
                    return Err(Fault::Limit);
                }
                self.read(length)
            }
            Object::Int(_) => self.until(9, MOST_BYTES, end_word)?,
            Object::Real(length) if length < 0.0 => self.until(9, MOST_BYTES, end_word)?,
            _ => return Err(Fault::Other),
        };
        let (first, rest) = (self.next_solid(), self.read(8));
        if first != Some(b'e') || rest != b"ndstream" {
            self.back(10);
            if self.read(9) == b"endstream" {
                raw = &raw[..raw.len().saturating_sub(1)];
            } else {
                self.flaw();
                self.at = start;
                raw = self.unsized_stream()?;
            }
        }
        dict.remove("Length");
        Ok(Object::Stream(Stream { dict, raw: raw.to_vec() }))
    }

    /// A stream whose length is wrong ends before `endstream`, which has to come
    /// before the next object.
    fn unsized_stream(&mut self) -> Read<&'a [u8]> {
        let start = self.at.min(self.data.len());
        let end = self.file.ok_or(Fault::Wrong)?.next_place(start, self.data.len());
        if end - start >= MOST_BYTES {
            return Err(Fault::Limit);
        }
        let read = &self.data[start..end];
        let word = read.windows(9).position(|word| word == b"endstream").ok_or(Fault::Wrong)?;
        self.at = start + word + 9;
        Ok(&read[..word.checked_sub(1).unwrap_or(read.len() - 1)])
    }

    pub fn object(&mut self) -> Read<Object> {
        if self.depth >= MOST_DEPTH {
            return Err(Fault::Wrong);
        }
        self.depth += 1;
        let object = self.any();
        self.depth -= 1;
        object
    }

    fn any(&mut self) -> Read<Object> {
        let peek = |reader: &mut Self| {
            let b = reader.next();
            reader.back(1);
            b
        };
        let mut b = peek(self);
        if b == Some(b'%') {
            let mut count = 0;
            while b == Some(b'%') {
                if count >= MOST_COMMENTS {
                    return Err(Fault::Limit);
                }
                self.skip_comment()?;
                b = self.next_solid();
                self.back(1);
                count += 1;
            }
            b = peek(self);
        }
        match b {
            Some(b'/') => return self.name().map(Object::Name),
            Some(b'<') if self.data.get(self.at + 1) == Some(&b'<') => return self.dictionary(),
            Some(b'<') => return self.hex().map(Object::Str),
            Some(b'[') => return self.array(),
            Some(b'(') => return self.literal().map(Object::Str),
            Some(b't' | b'f') => {
                return match self.read(4) {
                    b"true" => Ok(Object::Bool(true)),
                    b"fals" => {
                        self.read(1);
                        Ok(Object::Bool(false))
                    }
                    _ => Err(Fault::Wrong),
                };
            }
            Some(b'e') if self.read(6) == b"endobj" => return Ok(Object::Null),
            Some(b'n') => return if self.read(4) == b"null" { Ok(Object::Null) } else { Err(Fault::Wrong) },
            None | Some(b'0'..=b'9' | b'+' | b'-' | b'.') => {
                let start = self.at;
                let near = self.read(20);
                if let Some((reference, end)) = reference(near) {
                    self.at = start + end;
                    return if self.file.is_some() { Ok(reference) } else { Err(Fault::Other) };
                }
                let end = near.iter().position(|b| !matches!(b, b'+'..=b'.' | b'0'..=b'9'));
                self.at = start + end.unwrap_or(0);
                return end.map_or_else(|| self.number(), |end| Ok(number(&near[..end])));
            }
            _ => {}
        }
        self.word(usize::MAX);
        Err(Fault::Wrong)
    }

    /// Reads `12 0 obj` up to the object.
    pub fn header(&mut self) -> Read<(i64, i64)> {
        self.skip_comment()?;
        self.skip_space();
        let id = self.word(MOST_NUMBER);
        self.skip_space();
        let generation = self.word(MOST_NUMBER);
        self.skip_space();
        self.read(3);
        self.skip_space();
        int(id).zip(int(generation)).ok_or(Fault::Number)
    }
}

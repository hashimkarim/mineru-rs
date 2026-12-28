//! Messages with parts, as Python's `email` reads them.

use base64::Engine;
use base64::alphabet::STANDARD;
use base64::engine::general_purpose::{GeneralPurpose, GeneralPurposeConfig, NO_PAD};

use crate::{Error, Result};

/// Deeper messages stop Python too.
const MAX_DEPTH: usize = 900;

pub enum Body<'a> {
    Data(&'a [u8]),
    Parts(Vec<Message<'a>>),
    /// A message as it was sent.
    Message,
}

pub struct Message<'a> {
    headers: Vec<(String, String)>,
    pub body: Body<'a>,
    /// Something in its form is wrong.
    pub is_damaged: bool,
    default_type: &'static str,
}

/// Without a line end at the end.
fn without_end(line: &[u8]) -> &[u8] {
    [&b"\r\n"[..], b"\n", b"\r"].into_iter().find_map(|end| line.strip_suffix(end)).unwrap_or(line)
}

struct Lines<'a> {
    data: &'a [u8],
    at: usize,
    /// The boundaries of the messages around.
    boundaries: Vec<Vec<u8>>,
}

/// Whether a line is a boundary, and whether the last one.
fn is_boundary(line: &[u8], boundary: &[u8]) -> Option<bool> {
    let rest = line.strip_prefix(b"--")?.strip_prefix(boundary)?;
    let (rest, is_last) = rest.strip_prefix(b"--").map_or((rest, false), |rest| (rest, true));
    without_end(rest).iter().all(|c| b" \t".contains(c)).then_some(is_last)
}

impl<'a> Lines<'a> {
    /// The next line, unless a message around ends there.
    fn peek(&self) -> Option<&'a [u8]> {
        let rest = &self.data[self.at..];
        let end = match rest.iter().position(|c| b"\r\n".contains(c)) {
            Some(at) if rest[at..].starts_with(b"\r\n") => at + 2,
            Some(at) => at + 1,
            None => rest.len(),
        };
        let line = Some(&rest[..end]).filter(|line| !line.is_empty())?;
        let ends = self.boundaries.iter().any(|boundary| is_boundary(line, boundary).is_some());
        (!ends).then_some(line)
    }

    fn next(&mut self) -> Option<&'a [u8]> {
        let line = self.peek()?;
        self.at += line.len();
        Some(line)
    }

    fn skip_rest(&mut self) -> &'a [u8] {
        let from = self.at;
        while self.next().is_some() {}
        &self.data[from..self.at]
    }
}

fn read_headers<'a>(lines: &mut Lines<'a>, message: &mut Message<'a>) {
    let mut last: Option<(String, Vec<u8>)> = None;
    let mut is_first = true;
    let end = |last: &mut Option<(String, Vec<u8>)>, message: &mut Message| {
        if let Some((name, value)) = last.take() {
            let value: Vec<u8> = value.into_iter().filter(|c| !b"\r\n".contains(c)).collect();
            let value = String::from_utf8_lossy(&value).trim_start_matches([' ', '\t']).to_string();
            message.headers.push((name, value));
        }
    };
    while let Some(line) = lines.peek() {
        let colon = line.iter().position(|c| *c == b':');
        let is_name = |name: &[u8]| name.iter().all(|c| (0x21..=0x7e).contains(c));
        let is_more = b" \t".contains(&line[0]);
        let is_from = line.starts_with(b"From ");
        if !is_more && !is_from && !colon.is_some_and(|at| is_name(&line[..at])) {
            if without_end(line).is_empty() {
                lines.next();
            } else {
                message.is_damaged = true;
            }
            break;
        }
        lines.next();
        match (&mut last, colon) {
            (Some((_, value)), _) if is_more => value.extend(line),
            (None, _) if is_more => message.is_damaged = true,
            _ if is_from => {
                end(&mut last, message);
                message.is_damaged |= !is_first;
            }
            (_, Some(0)) => {
                end(&mut last, message);
                message.is_damaged = true;
            }
            (_, Some(at)) => {
                end(&mut last, message);
                last = Some((String::from_utf8_lossy(&line[..at]).to_lowercase(), line[at + 1..].to_vec()));
            }
            _ => {}
        }
        is_first = false;
    }
    end(&mut last, message);
}

fn read<'a>(lines: &mut Lines<'a>, default_type: &'static str, depth: usize) -> Result<Message<'a>> {
    if depth > MAX_DEPTH {
        return Err(Error::Unusable("the parts of the message are too deep".into()));
    }
    let mut out = Message { headers: Vec::new(), body: Body::Data(b""), is_damaged: false, default_type };
    read_headers(lines, &mut out);
    let kind = out.media_type();
    if kind.starts_with("message/") {
        lines.skip_rest();
        out.body = Body::Message;
        return Ok(out);
    }
    if !kind.starts_with("multipart/") {
        out.body = Body::Data(lines.skip_rest());
        return Ok(out);
    }
    let Some(boundary) = out.parameter("boundary") else {
        out.is_damaged = true;
        out.body = Body::Data(lines.skip_rest());
        return Ok(out);
    };
    let encoding = out.header("content-transfer-encoding").map_or("8bit".into(), str::to_lowercase);
    out.is_damaged |= !["7bit", "8bit", "binary"].contains(&encoding.as_str());
    let boundary = boundary.trim_end().as_bytes().to_vec();
    let own_type = if kind == "multipart/digest" { "message/rfc822" } else { "text/plain" };
    let mut parts = Vec::new();
    let mut is_closed = false;
    while let Some(line) = lines.peek() {
        let is_last = is_boundary(line, &boundary);
        if is_last.is_none() {
            // Before the first part.
            lines.next();
            continue;
        }
        if is_last == Some(true) {
            lines.next();
            is_closed = true;
            break;
        }
        while lines.peek().is_some_and(|line| is_boundary(line, &boundary).is_some()) {
            lines.next();
        }
        lines.boundaries.push(boundary.clone());
        let part = read(lines, own_type, depth + 1);
        lines.boundaries.pop();
        let mut part = part?;
        if let Body::Data(data) = &mut part.body {
            *data = without_end(data);
        }
        parts.push(part);
    }
    lines.skip_rest();
    out.is_damaged |= !is_closed || parts.is_empty();
    out.body = if parts.is_empty() { Body::Data(b"") } else { Body::Parts(parts) };
    Ok(out)
}

/// Reads a message with all its parts.
pub fn parse(data: &[u8]) -> Result<Message<'_>> {
    read(&mut Lines { data, at: 0, boundaries: Vec::new() }, "text/plain", 0)
}

/// Whether the first bytes are the headers of a web archive.
pub fn is_archive(head: &[u8]) -> bool {
    const KIND: &[u8] = b"multipart/related";
    if !head.windows(KIND.len()).any(|part| part.eq_ignore_ascii_case(KIND)) {
        return false;
    }
    let mut out = Message { headers: Vec::new(), body: Body::Data(b""), is_damaged: false, default_type: "text/plain" };
    read_headers(&mut Lines { data: head, at: 0, boundaries: Vec::new() }, &mut out);
    out.media_type().as_bytes() == KIND && out.parameter("boundary").is_some_and(|name| !name.trim_end().is_empty())
}

/// Characters that end the value of a parameter without quotation marks.
const VALUE_ENDS: &[char] =
    &['(', ')', '<', '>', '@', ',', ':', ';', '"', '\\', '[', ']', '/', '?', '=', '*', '\'', ' ', '\t'];

struct Parameter {
    name: String,
    /// Its place among the pieces of a long value.
    piece: usize,
    is_encoded: bool,
    value: String,
}

/// Reads the parameters of a header, with the strictness of Python: a value
/// ends at the first character that needs quotation marks.
struct Parameters<'a> {
    rest: &'a str,
}

impl Parameters<'_> {
    fn eat(&mut self, c: char) -> bool {
        self.rest.strip_prefix(c).is_some_and(|rest| {
            self.rest = rest;
            true
        })
    }

    /// Spaces and comments.
    fn skip_blank(&mut self) {
        let (mut depth, mut is_escaped) = (0, false);
        let end = self.rest.find(|c| {
            match c {
                _ if is_escaped => {
                    is_escaped = false;
                    return false;
                }
                '\\' if depth > 0 => is_escaped = true,
                '(' => depth += 1,
                ')' if depth > 0 => depth -= 1,
                ' ' | '\t' => {}
                _ => return depth == 0,
            }
            false
        });
        self.rest = &self.rest[end.unwrap_or(self.rest.len())..];
    }

    fn word(&mut self, is_name: bool) -> Option<&str> {
        let end = self.rest.find(|c| VALUE_ENDS.contains(&c) || is_name && c == '%');
        let (word, rest) = self.rest.split_at(end.unwrap_or(self.rest.len()));
        self.rest = rest;
        Some(word).filter(|word| !word.is_empty())
    }

    /// The rest of a text in quotation marks.
    fn quoted(&mut self) -> String {
        let mut out = String::new();
        let mut chars = self.rest.char_indices();
        let mut end = self.rest.len();
        while let Some((at, c)) = chars.next() {
            match c {
                '"' => {
                    end = at + 1;
                    break;
                }
                '\\' => out.extend(chars.next().map(|(_, c)| c)),
                _ => out.push(c),
            }
        }
        self.rest = &self.rest[end..];
        if out.contains("=?") { decode_words(&out) } else { out }
    }

    fn value(&mut self) -> Option<String> {
        self.skip_blank();
        let out = if self.eat('"') { self.quoted() } else { self.word(false)?.to_string() };
        self.skip_blank();
        Some(out)
    }

    fn parameter(&mut self) -> Option<Parameter> {
        self.skip_blank();
        let name = self.word(true)?.to_lowercase();
        self.skip_blank();
        if self.rest.is_empty() || self.rest.starts_with(';') {
            return Some(Parameter { name, piece: 0, is_encoded: false, value: String::new() });
        }
        let (mut piece, mut is_encoded) = (0, false);
        if self.eat('*') {
            let end = self.rest.find(|c: char| !c.is_ascii_digit()).unwrap_or(self.rest.len());
            let (digits, rest) = self.rest.split_at(end);
            is_encoded = digits.is_empty();
            if !is_encoded {
                piece = digits.parse().ok()?;
                self.rest = rest;
                is_encoded = self.eat('*');
            }
        }
        if !self.eat('=') {
            return None;
        }
        if !is_encoded {
            return Some(Parameter { name, piece, is_encoded, value: self.value()? });
        }
        self.skip_blank();
        let mut charset = String::new();
        let is_quoted = self.rest.starts_with('"');
        let mut value = if self.rest.starts_with('\'') { String::new() } else { self.value()? };
        if is_quoted && piece == 0 {
            // Wrong, but common.
            let parts: Vec<&str> = value.splitn(3, '\'').collect();
            if let [name, _, text] = parts[..] {
                (charset, value) = (name.to_string(), text.to_string());
            }
        } else if piece == 0 && self.eat('\'') {
            charset = value;
            self.word(true);
            if !self.eat('\'') {
                return None;
            }
            value = self.value()?;
        }
        let value = decode_text(&pyext::unquote_bytes(&value), Some(&charset));
        Some(Parameter { name, piece, is_encoded, value })
    }

    /// Goes on after the next `;` outside quotation marks and comments.
    fn go_on(&mut self) {
        while !self.rest.is_empty() && !self.eat(';') {
            self.skip_blank();
            if self.eat('"') {
                self.quoted();
            } else if !self.rest.starts_with(';') {
                self.rest = self.rest.chars().next().map_or("", |c| &self.rest[c.len_utf8()..]);
            }
        }
    }

    fn read(mut self) -> Vec<Parameter> {
        let mut out = Vec::new();
        self.go_on();
        while !self.rest.is_empty() {
            let from = self.rest;
            match self.parameter() {
                Some(parameter) => out.push(parameter),
                None => self.rest = from,
            }
            self.go_on();
        }
        out
    }
}

impl Message<'_> {
    pub fn header(&self, name: &str) -> Option<&str> {
        self.headers.iter().find(|(known, _)| known == name).map(|(_, value)| value.as_str())
    }

    /// The text of a header with its encoded words; empty without it.
    pub fn text(&self, name: &str) -> String {
        self.header(name).map(decode_words).unwrap_or_default()
    }

    pub fn media_type(&self) -> String {
        let Some(value) = self.header("content-type") else { return self.default_type.into() };
        let kind = pyext::strip(value.split(';').next().unwrap_or_default()).to_lowercase();
        if kind.matches('/').count() == 1 { kind } else { "text/plain".into() }
    }

    /// A parameter of the header `Content-Type`.
    pub fn parameter(&self, name: &str) -> Option<String> {
        let mut parts = Parameters { rest: self.header("content-type")? }.read();
        parts.retain(|part| part.name == name);
        parts.sort_by_key(|part| part.piece);
        let first = parts.first()?;
        if !first.is_encoded && parts.get(1).is_some_and(|part| part.piece == 0) {
            parts.truncate(1);
        }
        let mut next = 0;
        parts.retain(|part| {
            let is_wanted = part.is_encoded || part.piece == next;
            next += usize::from(is_wanted);
            is_wanted
        });
        Some(parts.iter().map(|part| part.value.as_str()).collect())
    }

    pub fn charset(&self) -> Option<String> {
        self.parameter("charset").filter(|name| name.is_ascii()).map(|name| name.to_lowercase())
    }

    /// The content, or why it cannot be read.
    pub fn decode(&self) -> std::result::Result<Vec<u8>, String> {
        let Body::Data(data) = self.body else { return Err("it has parts".into()) };
        if self.is_damaged {
            return Err("its form is wrong".into());
        }
        let encoding = pyext::casefold(pyext::strip(self.header("content-transfer-encoding").unwrap_or("7bit")));
        match encoding.as_str() {
            "7bit" | "8bit" | "binary" => Ok(data.to_vec()),
            "base64" => {
                let data: Vec<u8> = data.iter().copied().filter(|c| !b"\t\r\n ".contains(c)).collect();
                let config = GeneralPurposeConfig::new().with_decode_allow_trailing_bits(true);
                GeneralPurpose::new(&STANDARD, config).decode(data).map_err(|e| e.to_string())
            }
            "quoted-printable" => decode_quoted(data).ok_or_else(|| "it has a wrong escape".into()),
            _ => Err(format!("its encoding {encoding:?} is not known")),
        }
    }
}

fn hex(pair: &[u8]) -> Option<u8> {
    let digit = |c: u8| (c as char).to_digit(16).map(|digit| digit as u8);
    Some(digit(*pair.first()?)? * 16 + digit(*pair.get(1)?)?)
}

fn decode_quoted(data: &[u8]) -> Option<Vec<u8>> {
    let mut out = Vec::with_capacity(data.len());
    let mut at = 0;
    while at < data.len() {
        let rest = &data[at + 1..];
        if data[at] != b'=' {
            out.push(data[at]);
            at += 1;
        } else if rest.starts_with(b"\n") {
            at += 2;
        } else if rest.starts_with(b"\r\n") {
            at += 3;
        } else {
            out.push(hex(rest)?);
            at += 3;
        }
    }
    Some(out)
}

/// The text of `charset?encoding?text`.
fn decode_word(word: &str) -> Option<String> {
    let parts: Vec<&str> = word.split('?').collect();
    let [charset, encoding, text] = parts[..] else { return None };
    let charset = charset.split('*').next().unwrap_or_default();
    let data = match encoding {
        "q" | "Q" => {
            let text = text.replace('_', " ").into_bytes();
            let mut out = Vec::new();
            let mut at = 0;
            while at < text.len() {
                let code = Some(&text[at..]).filter(|rest| rest[0] == b'=').and_then(|rest| hex(rest.get(1..3)?));
                out.push(code.unwrap_or(text[at]));
                at += if code.is_some() { 3 } else { 1 };
            }
            out
        }
        "b" | "B" => {
            let clean: Vec<u8> = text.bytes().filter(|c| c.is_ascii_alphanumeric() || b"+/".contains(c)).collect();
            let config = NO_PAD.with_decode_allow_trailing_bits(true);
            GeneralPurpose::new(&STANDARD, config).decode(clean).unwrap_or_else(|_| text.into())
        }
        _ => return None,
    };
    Some(decode_text(&data, Some(charset)))
}

/// Text in a named encoding; UTF-8 if there is no such encoding.
pub fn decode_text(data: &[u8], charset: Option<&str>) -> String {
    let charset = charset.map(|name| name.trim().to_lowercase()).unwrap_or_default();
    if ["ascii", "us-ascii"].contains(&charset.as_str()) {
        return data.iter().map(|c| if c.is_ascii() { *c as char } else { char::REPLACEMENT_CHARACTER }).collect();
    }
    if ["latin-1", "latin1", "iso-8859-1"].contains(&charset.as_str()) {
        return data.iter().map(|c| *c as char).collect();
    }
    let encoding = encoding_rs::Encoding::for_label(charset.as_bytes()).unwrap_or(encoding_rs::UTF_8);
    encoding.decode_without_bom_handling(data).0.into_owned()
}

/// Replaces the encoded words in a header. Spaces between two of them go.
pub fn decode_words(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    // The spaces after the last encoded word, if only they follow it.
    let mut gap: Option<String> = None;
    let is_space = |c: char| c == ' ' || c == '\t';
    while let Some(first) = rest.chars().next() {
        if is_space(first) {
            let end = rest.find(|c| !is_space(c)).unwrap_or(rest.len());
            out.push_str(&rest[..end]);
            gap = gap.map(|_| rest[..end].to_string());
            rest = &rest[end..];
            continue;
        }
        let mut is_good = true;
        if let Some((mut word, mut after)) = rest.strip_prefix("=?").and_then(|rest| rest.split_once("?=")) {
            // The text itself may begin with an escape.
            let joined;
            if word.matches('?').count() < 2 && hex(after.as_bytes()).is_some() {
                let (more, end) = after.split_once("?=").unwrap_or((after, ""));
                joined = format!("{word}?={more}");
                (word, after) = (&joined, end);
            }
            if let Some(word) = decode_word(word) {
                if let Some(gap) = gap.take() {
                    out.truncate(out.len() - gap.len());
                }
                out.push_str(&word);
                gap = Some(String::new());
                rest = after;
                continue;
            }
            is_good = false;
        }
        let mut end = rest.find(is_space).unwrap_or(rest.len());
        if is_good && pyext::re!(r"=\?[^?]*\?[qQbB]\?.*?\?=").is_match(&rest[..end]) {
            end = rest.find("=?").filter(|at| *at > 0).unwrap_or(end);
        }
        out.push_str(&rest[..end]);
        gap = None;
        rest = &rest[end..];
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn headers_with_encoded_words() {
        assert_eq!(decode_words("=?utf-8?Q?a=C3=A9_b?= =?utf-8?B?w6k=?= x"), "aé bé x");
        assert_eq!(decode_words("a =?utf-8?Q?=41b?= c"), "a Ab c");
        assert_eq!(decode_words("=?utf-8?X?a?= b"), "=?utf-8?X?a?= b");
    }

    #[test]
    fn parameters() {
        let of = |text: &str, name: &str| {
            let headers = vec![("content-type".into(), text.into())];
            Message { headers, body: Body::Message, is_damaged: false, default_type: "" }.parameter(name)
        };
        assert_eq!(of("a/b; x=root@x; y=1", "x").unwrap(), "root");
        assert_eq!(of("a/b; x=root@x; y=1", "y").unwrap(), "1");
        assert_eq!(of("a/b; x=<root>; y=\"q;\\\"\" (z;)", "y").unwrap(), "q;\"");
        assert_eq!(of("a/b; x=<root>", "x"), None);
        assert_eq!(of("a/b; x*1=b; X*0=a", "x").unwrap(), "ab");
        assert_eq!(of("a/b; x*=utf-8''%C3%A9", "x").unwrap(), "é");
    }

    #[test]
    fn parts() {
        let data = b"Content-Type: multipart/related;\r\n boundary=\"x;y\"\r\n\r\nnone\r\n--x;y\r\n\r\na\r\n\r\n--x;y\r\nContent-Type: text/html\r\nContent-Transfer-Encoding: quoted-printable\r\n\r\nb=\r\n=41\r\n--x;y--\r\n";
        let message = parse(data).unwrap();
        let Body::Parts(parts) = &message.body else { panic!("it has parts") };
        assert!(!message.is_damaged);
        assert_eq!(parts[0].decode().unwrap(), b"a\r\n");
        assert_eq!(parts[1].decode().unwrap(), b"bA");
        assert_eq!(parts[1].media_type(), "text/html");
    }
}

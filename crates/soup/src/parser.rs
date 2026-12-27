//! CPython 3.12's `HTMLParser(convert_charrefs=False)` feeding Beautiful
//! Soup's tree builder. The structure follows `html/parser.py`, including
//! what it does with unfinished and invalid markup.

use std::collections::HashMap;

use crate::tree::{Id, Soup, StrKind, special};
use crate::unescape::{html5, number, unescape, windows_1252};

/// Which markup is recognised in the text being read.
enum Mode {
    Normal,
    /// Raw text up to the end tag; character references count when
    /// `references` is set.
    Raw {
        tag: String,
        references: bool,
    },
    /// Everything that follows is text.
    Plain,
}

fn is_ws(b: u8) -> bool {
    matches!(b, b'\t' | b'\n' | b'\r' | b'\x0c' | b' ')
}

fn find(s: &str, from: usize, what: &str) -> Option<usize> {
    s.get(from..)?.find(what).map(|i| i + from)
}

fn starts_ignore_case(s: &[u8], what: &[u8]) -> bool {
    s.len() >= what.len() && s[..what.len()].eq_ignore_ascii_case(what)
}

struct Tag {
    name: String,
    attrs: Vec<(String, String)>,
    /// Where the tag name and attributes stop.
    end: usize,
}

#[derive(Default)]
struct Builder {
    soup: Soup,
    /// Open tags, starting with the document.
    stack: Vec<Id>,
    /// How many of the open tags have each name.
    open: HashMap<String, usize>,
    /// The open tags whose text is of a kind of its own, by their place in `stack`.
    special: Vec<(usize, &'static str)>,
    /// Text seen since the last tag. An empty piece still makes a string.
    data: Option<String>,
    /// Closing tags to ignore, because their void element is closed already.
    closed_void: HashMap<String, usize>,
}

impl Builder {
    fn text(&mut self, s: &str) {
        self.data.get_or_insert_default().push_str(s);
    }

    /// `BeautifulSoup.endData`.
    fn end_data(&mut self, kind: StrKind) {
        let Some(mut text) = self.data.take() else { return };
        let keeps = ["pre", "textarea"].iter().any(|name| self.is_open(name));
        if !keeps && text.bytes().all(|b| matches!(b, b' ' | b'\n' | b'\t' | b'\x0c' | b'\r')) {
            text = if text.contains('\n') { "\n" } else { " " }.into();
        }
        let kind = match (kind, self.special.last().map(|s| s.1)) {
            (StrKind::Text, Some(tag)) => StrKind::Special(tag),
            (kind, _) => kind,
        };
        let id = self.soup.new_string(kind, text);
        self.soup.append(*self.stack.last().unwrap(), id);
    }

    fn special_string(&mut self, kind: StrKind, s: &str) {
        self.end_data(StrKind::Text);
        self.text(s);
        self.end_data(kind);
    }

    fn start_tag(&mut self, name: &str, attrs: Vec<(String, String)>, self_closing: bool) {
        self.end_data(StrKind::Text);
        let id = self.soup.new_tag(name, attrs);
        self.soup.append(*self.stack.last().unwrap(), id);
        self.special.extend(special(name).map(|kind| (self.stack.len(), kind)));
        *self.open.entry(name.into()).or_default() += 1;
        self.stack.push(id);
        if self_closing {
            self.close(name);
        } else if crate::tree::is_void(name) {
            self.close(name);
            *self.closed_void.entry(name.into()).or_default() += 1;
        }
    }

    fn end_tag(&mut self, name: &str) {
        match self.closed_void.get_mut(name).filter(|n| **n > 0) {
            Some(n) => *n -= 1,
            None => self.close(name),
        }
    }

    fn close(&mut self, name: &str) {
        self.end_data(StrKind::Text);
        // Without this, every tag that closes nothing would look at all open tags.
        if !self.is_open(name) {
            return;
        }
        while self.stack.len() > 1
            && let Some(id) = self.stack.pop()
        {
            let closed = self.soup.name(id).unwrap_or_default();
            if let Some(n) = self.open.get_mut(closed) {
                *n -= 1;
            }
            self.special.pop_if(|(place, _)| *place == self.stack.len());
            if closed == name {
                break;
            }
        }
    }

    fn is_open(&self, name: &str) -> bool {
        self.open.get(name).is_some_and(|n| *n > 0)
    }

    fn unknown_declaration(&mut self, s: &str) {
        if starts_ignore_case(s.as_bytes(), b"CDATA[") {
            self.special_string(StrKind::CData, &s[6..]);
        } else {
            self.special_string(StrKind::Declaration, s);
        }
    }

    /// `decl[len("DOCTYPE "):]`.
    fn doctype(&mut self, s: &str) {
        self.special_string(StrKind::Doctype, s.char_indices().nth(8).map_or("", |(i, _)| &s[i..]));
    }

    fn char_ref(&mut self, digits: &str) {
        let code = match digits.strip_prefix(['x', 'X']) {
            Some(hex) => number(hex, 16),
            None => number(digits, 10),
        };
        let c = match code {
            0 => '\u{fffd}',
            _ => windows_1252(code).or(char::from_u32(code)).unwrap_or('\u{fffd}'),
        };
        self.text(c.encode_utf8(&mut [0; 4]));
    }

    fn entity_ref(&mut self, name: &str) {
        match html5(&format!("{name};")).or_else(|| html5(name)) {
            Some(text) => self.text(text),
            None => {
                self.text("&");
                self.text(name);
            }
        }
    }
}

struct Parser<'a> {
    raw: &'a str,
    mode: Mode,
    out: Builder,
}

impl<'a> Parser<'a> {
    fn bytes(&self) -> &'a [u8] {
        self.raw.as_bytes()
    }

    fn letter_at(&self, i: usize) -> bool {
        self.bytes().get(i).is_some_and(u8::is_ascii_alphabetic)
    }

    /// The next place where markup may start.
    fn interesting(&self, from: usize) -> Option<usize> {
        let b = self.bytes();
        match &self.mode {
            Mode::Normal => (from..b.len()).find(|&i| matches!(b[i], b'&' | b'<')),
            Mode::Plain => Some(b.len()),
            Mode::Raw { tag, references } => (from..b.len()).find(|&i| {
                *references && b[i] == b'&'
                    || b[i..].starts_with(b"</")
                        && starts_ignore_case(&b[i + 2..], tag.as_bytes())
                        && b.get(i + 2 + tag.len()).is_some_and(|c| is_ws(*c) || matches!(c, b'/' | b'>'))
            }),
        }
    }

    /// `goahead`: reads from `i` and returns where it stopped. With `end` the
    /// input is complete, so everything is consumed.
    fn run(&mut self, mut i: usize, end: bool) -> usize {
        let raw = self.raw;
        let n = raw.len();
        while i < n {
            let j = match self.interesting(i) {
                Some(j) => j,
                None if matches!(self.mode, Mode::Normal) => n,
                None => break,
            };
            if i < j {
                self.out.text(&raw[i..j]);
            }
            i = j;
            if i == n {
                break;
            }
            let rest = &raw[i..];
            if rest.starts_with('<') {
                let next = if self.letter_at(i + 1) {
                    self.start_tag(i)
                } else if rest.starts_with("</") {
                    self.end_tag(i)
                } else if rest.starts_with("<!--") {
                    self.comment(i)
                } else if rest.starts_with("<?") {
                    find(raw, i + 2, ">").map(|j| {
                        self.out.special_string(StrKind::Instruction, &raw[i + 2..j]);
                        j + 1
                    })
                } else if rest.starts_with("<!") {
                    self.declaration(i)
                } else if i + 1 < n || end {
                    self.out.text("<");
                    Some(i + 1)
                } else {
                    break;
                };
                i = match next {
                    Some(k) => k,
                    None if !end => break,
                    None => {
                        self.unfinished(i);
                        n
                    }
                };
            } else if let Some(tail) = rest.strip_prefix("&#") {
                let hex = tail.starts_with(['x', 'X']) as usize;
                let digit = |b: &u8| if hex == 1 { b.is_ascii_hexdigit() } else { b.is_ascii_digit() };
                let len = hex + tail.as_bytes()[hex..].iter().take_while(|b| digit(b)).count();
                let after = tail.as_bytes().get(len);
                if len > hex && after.is_some_and(|b| !b.is_ascii_hexdigit()) {
                    self.out.char_ref(&tail[..len]);
                    i += 2 + len + (after == Some(&b';')) as usize;
                } else {
                    if tail.contains(';') {
                        self.out.text("&#");
                        i += 2;
                    }
                    break;
                }
            } else {
                let tail = &rest.as_bytes()[1..];
                if self.letter_at(i + 1) {
                    let mut len = tail.iter().take_while(|b| b.is_ascii_alphanumeric() || b"-.".contains(b)).count();
                    if len == tail.len() {
                        // A name needs a character after it: give one back.
                        len = (1..len).rev().find(|&k| b"-.".contains(&tail[k])).unwrap_or(0);
                    }
                    if len > 0 {
                        self.out.entity_ref(&rest[1..1 + len]);
                        i += 1 + len + (tail.get(len) == Some(&b';')) as usize;
                        continue;
                    }
                    // `&x` ending the input loses its ampersand.
                    if end && tail.len() == 1 {
                        i += 1;
                    }
                    break;
                } else if i + 1 < n {
                    self.out.text("&");
                    i += 1;
                } else {
                    break;
                }
            }
        }
        if end && i < n {
            self.out.text(&raw[i..]);
            i = n;
        }
        i
    }

    /// Markup that the end of the input cuts off.
    fn unfinished(&mut self, i: usize) {
        let rest = &self.raw[i..];
        if self.letter_at(i + 1) {
        } else if let Some(tail) = rest.strip_prefix("</") {
            if tail.is_empty() {
                self.out.text("</");
            } else if !self.letter_at(i + 2) {
                self.out.special_string(StrKind::Comment, tail);
            }
        } else if let Some(tail) = rest.strip_prefix("<!--") {
            let text = ["--!", "--", "-"].iter().find_map(|s| tail.strip_suffix(s)).unwrap_or(tail);
            self.out.special_string(StrKind::Comment, text);
        } else if rest.starts_with("<![CDATA[") {
            self.out.unknown_declaration(&rest[3..]);
        } else if starts_ignore_case(rest.as_bytes(), b"<!doctype") {
            self.out.doctype(&rest[2..]);
        } else if let Some(tail) = rest.strip_prefix("<!") {
            self.out.special_string(StrKind::Comment, tail);
        } else {
            self.out.special_string(StrKind::Instruction, &rest[2..]);
        }
    }

    fn declaration(&mut self, i: usize) -> Option<usize> {
        let raw = self.raw;
        let rest = &raw[i..];
        if rest.starts_with("<![CDATA[") {
            let j = find(raw, i + 9, "]]>")?;
            self.out.unknown_declaration(&raw[i + 3..j]);
            Some(j + 3)
        } else if starts_ignore_case(rest.as_bytes(), b"<!doctype") {
            let j = find(raw, i + 9, ">")?;
            self.out.doctype(&raw[i + 2..j]);
            Some(j + 1)
        } else if rest.starts_with("<![") {
            let j = find(raw, i + 3, ">")?;
            if raw.as_bytes()[j - 1] == b']' {
                self.out.unknown_declaration(raw.get(i + 3..j - 1).unwrap_or(""));
            } else {
                self.out.special_string(StrKind::Comment, &raw[i + 2..j]);
            }
            Some(j + 1)
        } else {
            self.bogus_comment(i)
        }
    }

    fn comment(&mut self, i: usize) -> Option<usize> {
        let (raw, from) = (self.raw, i + 4);
        let closes = |j: usize| {
            let rest = &raw[j..];
            [("-->", 3), ("--!>", 4)].iter().find(|(s, _)| rest.starts_with(s)).map(|(_, n)| (j, j + n))
        };
        let (j, k) = (from..raw.len()).filter(|&j| raw.as_bytes()[j] == b'-').find_map(closes).or_else(|| {
            // The abrupt endings `<!-->` and `<!--->`.
            let rest = &raw[from..];
            [("->", 2), (">", 1)].iter().find(|(s, _)| rest.starts_with(s)).map(|(_, n)| (from, from + n))
        })?;
        self.out.special_string(StrKind::Comment, &raw[from..j]);
        Some(k)
    }

    fn bogus_comment(&mut self, i: usize) -> Option<usize> {
        let j = find(self.raw, i + 2, ">")?;
        self.out.special_string(StrKind::Comment, &self.raw[i + 2..j]);
        Some(j + 1)
    }

    /// An attribute at `k`: the end of its name, and its value with where that
    /// ends.
    fn attribute(&self, k: usize) -> Option<(usize, Option<(&'a str, usize)>)> {
        let b = self.bytes();
        let stops = |c: u8| is_ws(c) || matches!(c, b'/' | b'>');
        let at = |i: usize| b.get(i).copied();
        if !(matches!(b[k - 1], b'\'' | b'"' | b'/') || is_ws(b[k - 1])) || at(k).is_none_or(stops) {
            return None;
        }
        let skip = |mut i: usize, test: &dyn Fn(u8) -> bool| {
            while at(i).is_some_and(test) {
                i += 1;
            }
            i
        };
        let name_end = skip(k + 1, &|c| !stops(c) && c != b'=');
        let equals = skip(name_end, &is_ws);
        if at(equals) != Some(b'=') {
            return Some((name_end, None));
        }
        let start = skip(equals + 1, &is_ws);
        let value = match at(start) {
            Some(q @ (b'\'' | b'"')) => match find(self.raw, start + 1, if q == b'"' { "\"" } else { "'" }) {
                Some(close) => (&self.raw[start + 1..close], close + 1),
                // An unclosed quote: the value is empty if white space comes
                // before the quote, and missing if not.
                None if start > equals + 1 => ("", start - 1),
                None => return Some((name_end, None)),
            },
            _ => {
                let end = skip(start, &|c| !is_ws(c) && c != b'>');
                (&self.raw[start..end], end)
            }
        };
        Some((name_end, Some(value)))
    }

    /// The end of the tag whose name starts at `i`, just after its `>`.
    fn tag_end(&self, i: usize) -> Option<usize> {
        let b = self.bytes();
        let blank = |mut k: usize| {
            while b.get(k).is_some_and(|c| is_ws(*c) || *c == b'/') {
                k += 1;
            }
            k
        };
        let name = b[i..].iter().take_while(|c| !is_ws(**c) && !matches!(c, b'/' | b'>')).count();
        let mut k = blank(i + name);
        while let Some((name_end, value)) = self.attribute(k) {
            k = blank(value.map_or(name_end, |(_, end)| end));
        }
        (b.get(k) == Some(&b'>')).then_some(k + 1)
    }

    fn read_tag(&self, i: usize, end: usize) -> Tag {
        let b = self.bytes();
        // Slashes are skipped too, unless they close the tag.
        let blank = |mut k: usize| {
            while b.get(k).is_some_and(|c| is_ws(*c) || *c == b'/' && b.get(k + 1) != Some(&b'>')) {
                k += 1;
            }
            k
        };
        let name = b[i..].iter().take_while(|c| !is_ws(**c) && !matches!(c, b'/' | b'>')).count();
        let mut k = blank(i + name);
        let mut attrs: Vec<(String, String)> = Vec::new();
        while k < end {
            let Some((name_end, value)) = self.attribute(k) else { break };
            let key = self.raw[k..name_end].to_lowercase();
            let text = value.map_or(String::new(), |(v, _)| unescape(v));
            match attrs.iter_mut().find(|(k, _)| *k == key) {
                Some((_, old)) => *old = text,
                None => attrs.push((key, text)),
            }
            k = blank(value.map_or(name_end, |(_, end)| end));
        }
        Tag { name: self.raw[i..i + name].to_lowercase(), attrs, end: k }
    }

    fn start_tag(&mut self, i: usize) -> Option<usize> {
        let end = self.tag_end(i + 1)?;
        let tag = self.read_tag(i + 1, end);
        let tail = self.raw.get(tag.end..end).map_or("", pyext::strip);
        if tail != ">" && tail != "/>" {
            self.out.text(&self.raw[i..end]);
            return Some(end);
        }
        self.out.start_tag(&tag.name, tag.attrs, tail == "/>");
        if tail == ">" {
            match tag.name.as_str() {
                "script" | "style" | "xmp" | "iframe" | "noembed" | "noframes" => {
                    self.mode = Mode::Raw { tag: tag.name, references: false }
                }
                "textarea" | "title" => self.mode = Mode::Raw { tag: tag.name, references: true },
                "plaintext" => self.mode = Mode::Plain,
                _ => {}
            }
        }
        Some(end)
    }

    fn end_tag(&mut self, i: usize) -> Option<usize> {
        find(self.raw, i + 2, ">")?;
        if !self.letter_at(i + 2) {
            return if self.bytes()[i + 2] == b'>' { Some(i + 3) } else { self.bogus_comment(i) };
        }
        let end = self.tag_end(i + 2)?;
        self.out.end_tag(&self.read_tag(i + 2, i + 2).name);
        self.mode = Mode::Normal;
        Some(end)
    }
}

impl Soup {
    /// `BeautifulSoup(html, "html.parser")`.
    pub fn parse(html: &str) -> Soup {
        let out = Builder { soup: Soup::empty(), stack: vec![0], ..Builder::default() };
        let mut parser = Parser { raw: html, mode: Mode::Normal, out };
        // Python parses once while the input may continue, then once more
        // from where that stopped. The two differ for invalid references.
        let i = parser.run(0, false);
        parser.run(i, true);
        parser.out.end_data(StrKind::Text);
        parser.out.soup
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn many_open_tags_and_many_that_close_nothing() {
        let (depth, stray) = (100_000, "</x>".repeat(100_000));
        let soup = Soup::parse(&format!("{}{stray}text</b>{stray}after", "<b>".repeat(depth)));
        assert_eq!(soup.text(0, "|", false), "text|after");
        assert_eq!(soup.find_all(0, &["b"]).len(), depth);
    }

    #[test]
    fn text_kinds_end_with_their_tags() {
        let soup = Soup::parse("<rt>a<b>b</b></rt>c<br></br>d<pre>  </pre>  ");
        assert_eq!(soup.text(0, "|", false), "c|d|  | ");
        assert_eq!(soup.html(0), "<rt>a<b>b</b></rt>c<br/>d<pre>  </pre> ");
    }
}

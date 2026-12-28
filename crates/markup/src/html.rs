//! HTML as libxml2 2.14 reads it: the pieces as in HTML5, the tree by its own
//! older rules about which elements end others.

use std::sync::Arc;

use crate::encoding::Coding;
use crate::tree::{Id, Kind, Tag, Tree};

/// How deep elements may stand in each other.
const MAX_DEPTH: usize = 256;
const MAX_TEXT: usize = 10_000_000;
/// How long names can be, in bytes.
const MAX_NAME: usize = 100;

/// Which start tags end an element that is open.
const ENDED_BY: &[(&str, &str)] = &[
    ("a", "a fieldset table td th"),
    ("address", "dd dl dt form li ul"),
    ("b", "center p td th"),
    ("big", "p"),
    ("caption", "col colgroup tbody tfoot thead tr"),
    ("col", "col colgroup tbody tfoot thead tr"),
    ("colgroup", "colgroup tbody tfoot thead tr"),
    ("dd", "dt"),
    ("dir", "dd dl dt form ul"),
    ("dl", "form li"),
    ("dt", "dd dl"),
    ("font", "center td th"),
    ("form", "form"),
    ("h1", "fieldset form li p table"),
    ("h2", "fieldset form li p table"),
    ("h3", "fieldset form li p table"),
    ("h4", "fieldset form li p table"),
    ("h5", "fieldset form li p table"),
    ("h6", "fieldset form li p table"),
    (
        "head",
        "a abbr acronym address b bdo big blockquote body br center cite code dd dfn dir div dl dt em fieldset font form frameset h1 h2 h3 h4 h5 h6 hr i iframe img kbd li listing map menu ol p pre q s samp small span strike strong sub sup table tt u ul var xmp",
    ),
    ("hr", "form"),
    ("i", "center p td th"),
    ("legend", "fieldset"),
    ("li", "li"),
    ("link", "body frameset"),
    ("listing", "dd dl dt fieldset form li table ul"),
    ("menu", "dd dl dt form ul"),
    ("ol", "form"),
    ("option", "optgroup option"),
    (
        "p",
        "address blockquote body caption center col colgroup dd dir div dl dt fieldset form frameset h1 h2 h3 h4 h5 h6 head hr li listing menu ol p pre table tbody td tfoot th title tr ul xmp",
    ),
    ("pre", "dd dl dt fieldset form li table ul"),
    ("s", "p"),
    ("script", "noscript"),
    ("small", "p"),
    ("span", "td th"),
    ("strike", "p"),
    ("style", "body frameset"),
    ("tbody", "tbody tfoot"),
    ("td", "tbody td tfoot th tr"),
    ("tfoot", "tbody"),
    ("th", "tbody td tfoot th tr"),
    ("thead", "tbody tfoot"),
    ("title", "body frameset"),
    ("tr", "tbody tfoot tr"),
    ("tt", "p"),
    ("u", "p td th"),
    ("ul", "address form menu pre"),
    ("xmp", "dd dl dt fieldset form li table ul"),
];

/// An end tag only ends elements inside that do not count for more.
const WEIGHTS: &[(&str, u8)] = &[
    ("div", 150),
    ("td", 160),
    ("th", 160),
    ("tr", 170),
    ("thead", 180),
    ("tbody", 180),
    ("tfoot", 180),
    ("table", 190),
    ("head", 200),
    ("body", 200),
    ("html", 220),
];

const EMPTY: &[&str] =
    &["area", "base", "basefont", "br", "col", "frame", "hr", "img", "input", "isindex", "link", "meta", "param"];

const IS_SET: &[&str] = &[
    "checked", "compact", "declare", "defer", "disabled", "ismap", "multiple", "nohref", "noresize", "noshade",
    "nowrap", "readonly", "selected",
];

fn is_ended_by(open: &str, new: &str) -> bool {
    let found = ENDED_BY.binary_search_by(|(name, _)| (*name).cmp(open));
    found.is_ok_and(|at| ENDED_BY[at].1.split(' ').any(|name| name == new))
}

fn weight(name: &str) -> u8 {
    WEIGHTS.iter().find(|(known, _)| *known == name).map_or(100, |(_, weight)| *weight)
}

fn is_blank(c: u8) -> bool {
    matches!(c, b' ' | b'\t' | b'\n' | b'\x0c' | b'\r')
}

/// How the text in an element is read.
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Normal,
    /// Only references count.
    Text,
    Raw,
    Script,
    /// In a comment in a script, and in a script in that.
    ScriptComment,
    ScriptInComment,
    /// To the end of the document.
    Rest,
}

fn mode_in(name: &str) -> Mode {
    match name {
        "iframe" | "noembed" | "noframes" | "style" | "xmp" => Mode::Raw,
        "textarea" | "title" => Mode::Text,
        "script" => Mode::Script,
        "plaintext" => Mode::Rest,
        _ => Mode::Normal,
    }
}

/// The length of the character at the start, if it is a correct one.
fn char_length(data: &[u8]) -> Option<usize> {
    let length = match data[0] {
        0xc2..=0xdf => 2,
        0xe0..=0xef => 3,
        0xf0..=0xf4 => 4,
        _ => return None,
    };
    std::str::from_utf8(data.get(..length)?).ok().map(|_| length)
}

/// The text that a reference with a name stands for, with its length.
fn named_reference(data: &[u8], is_attribute: bool) -> Option<(&'static str, usize)> {
    let length = data.iter().take_while(|c| c.is_ascii_alphanumeric()).count();
    if !data.first()?.is_ascii_alphabetic() {
        return None;
    }
    // The longest name has 31 characters.
    (1..=length.min(31)).rev().find_map(|end| {
        let name = std::str::from_utf8(&data[..end]).ok()?;
        let next = data.get(end).copied().unwrap_or_default();
        if next == b';' {
            return soup::html5(&format!("{name};")).map(|text| (text, end + 1));
        }
        let is_end = !is_attribute || !next.is_ascii_alphanumeric() && next != b'=';
        soup::html5(name).filter(|_| is_end).map(|text| (text, end))
    })
}

/// The character that a reference with a number stands for, with its length
/// after `&`.
fn numbered_reference(data: &[u8]) -> Option<(char, usize)> {
    const WESTERN: [u32; 32] = [
        0x20ac, 0x81, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039, 0x152, 0x8d, 0x17d,
        0x8f, 0x90, 0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc, 0x2122, 0x161, 0x203a, 0x153, 0x9d,
        0x17e, 0x178,
    ];
    let (start, radix) = if data.get(1)? | 0x20 == b'x' { (2, 16) } else { (1, 10) };
    let digit = |c: &u8| char::from(*c).to_digit(radix);
    let digits = data[start..].iter().map_while(digit);
    let (count, code) =
        digits.fold((0, 0u32), |(count, code), digit| (count + 1, (code * radix + digit).min(0x11_0000)));
    if count == 0 {
        return None;
    }
    let end = start + count;
    let code = if let 0x80..0xa0 = code { WESTERN[code as usize - 0x80] } else { code };
    let char = char::from_u32(code).filter(|c| *c != '\0').unwrap_or(char::REPLACEMENT_CHARACTER);
    Some((char, if data.get(end) == Some(&b';') { end + 1 } else { end }))
}

struct Parser {
    data: Vec<u8>,
    at: usize,
    has_encoding: bool,
    tree: Tree,
    root: Option<Id>,
    /// The names of the open elements, and the elements.
    names: Vec<Arc<str>>,
    open: Vec<Id>,
    mode: Mode,
    has_head: bool,
    has_body: bool,
    /// How many start tags were left out whose end tags are to be, too.
    left_out: usize,
    is_stopped: bool,
}

impl Parser {
    fn peek(&self, offset: usize) -> u8 {
        self.data.get(self.at + offset).copied().unwrap_or_default()
    }

    fn is_end(&self) -> bool {
        self.is_stopped || self.at >= self.data.len()
    }

    fn starts_with(&self, text: &str) -> bool {
        let part = self.data.get(self.at..self.at + text.len());
        part.is_some_and(|part| part.eq_ignore_ascii_case(text.as_bytes()))
    }

    fn skip_blanks(&mut self) {
        while !self.is_end() && is_blank(self.peek(0)) {
            self.at += 1;
        }
    }

    /// Reads the rest of the data in an encoding.
    fn switch(&mut self, coding: Coding) {
        self.has_encoding = true;
        if coding != Coding::Utf8 {
            self.data = coding.decode(&self.data[self.at..]).into_bytes();
            self.at = 0;
        }
    }

    /// The encoding from a declaration.
    fn declare(&mut self, name: &str) {
        if !self.has_encoding
            && let Some(coding) = Coding::named(name)
        {
            self.switch(coding);
        }
    }

    /// Chooses the encoding at the first character that is not ASCII.
    fn guess_encoding(&mut self) {
        let lower = self.data[self.at..].to_ascii_lowercase();
        let after = |data: &[u8], text: &str| {
            let end = data.iter().position(|c| *c == 0).unwrap_or(data.len());
            find(&data[..end], text.as_bytes())
        };
        let mut from = 0;
        for text in ["http-equiv", "content", "charset="] {
            match after(&lower[from..], text) {
                Some(at) => from += at + if text == "charset=" { text.len() } else { 0 },
                None => return self.switch(Coding::Latin1),
            }
        }
        let is_name = |c: &&u8| c.is_ascii_alphanumeric() || b"-_:/".contains(c);
        let name: Vec<u8> = lower[from..].iter().take_while(is_name).copied().collect();
        if name.is_empty() {
            return self.switch(Coding::Latin1);
        }
        self.declare(&String::from_utf8_lossy(&name));
        self.has_encoding = true;
    }

    fn start_element(&mut self, tag: Tag) {
        let name = &tag.full;
        self.has_head |= &**name == "head";
        self.has_body |= &**name == "body";
        self.names.push(name.clone());
        if self.open.len() >= MAX_DEPTH {
            self.is_stopped = true;
            return;
        }
        let id = self.tree.add(Kind::Element(tag));
        match self.open.last() {
            Some(parent) => self.tree.append(*parent, id),
            None => self.root = self.root.or(Some(id)),
        }
        self.open.push(id);
    }

    fn end_element(&mut self) {
        self.names.pop();
        self.open.pop();
    }

    fn add_text(&mut self, text: &str) {
        let Some(open) = self.open.last() else { return };
        self.tree.push_text(*open, text);
        self.is_stopped |= text.len() > MAX_TEXT;
    }

    fn name(&self) -> &str {
        self.names.last().map_or("", |name| name)
    }

    /// Ends the elements that a start tag ends.
    fn end_before(&mut self, new: &str) {
        while !self.names.is_empty() && is_ended_by(self.name(), new) {
            self.end_element();
        }
    }

    /// Starts the elements that a start tag needs around it.
    fn start_around(&mut self, new: &str) {
        if new == "html" {
            return;
        }
        if self.names.is_empty() {
            self.start_element(Tag::new("html"));
        }
        if new == "body" || new == "head" {
            return;
        }
        if self.names.len() <= 1 && ["script", "style", "meta", "link", "title", "base"].contains(&new) {
            if !self.has_head && !self.has_body {
                self.start_element(Tag::new("head"));
            }
        } else if !["noframes", "frame", "frameset"].contains(&new)
            && !self.has_body
            && !self.names.iter().any(|name| ["body", "head"].contains(&&**name))
        {
            self.start_element(Tag::new("body"));
        }
    }

    fn start_text(&mut self) {
        if self.name() == "head" {
            self.end_before("p");
        }
        self.start_around("p");
    }

    /// Text as it stands in the document.
    fn put_text(&mut self, mut text: &str) {
        if matches!(self.mode, Mode::Normal | Mode::Text) && ["", "html", "head"].contains(&self.name()) {
            let rest = text.trim_start_matches(|c| u8::try_from(c).is_ok_and(is_blank));
            self.add_text(&text[..text.len() - rest.len()]);
            if rest.is_empty() {
                return;
            }
            self.start_text();
            text = rest;
        }
        if !self.is_stopped {
            self.add_text(text);
        }
    }

    fn read_name(&mut self, stop: u8) -> Arc<str> {
        let mut out: Vec<u8> = Vec::new();
        let mut is_first = true;
        while let Some(c) = self.data.get(self.at).copied() {
            if !is_first && (matches!(c, b'/' | b'>') || c == stop || is_blank(c)) {
                break;
            }
            let length = if c < 0x80 { Some(1) } else { char_length(&self.data[self.at..]) };
            let part = match length {
                Some(length) if c != 0 => &self.data[self.at..self.at + length],
                _ => "\u{fffd}".as_bytes(),
            };
            if out.len() + part.len() <= MAX_NAME {
                out.extend(part.iter().map(u8::to_ascii_lowercase));
                is_first = false;
            }
            self.at += length.unwrap_or(1);
        }
        String::from_utf8(out).expect("whole characters").into()
    }

    /// Text up to a sign that ends it.
    fn read_data(&mut self, is_end: impl Fn(&[u8]) -> Option<usize>, has_references: bool) -> String {
        let mut out = String::new();
        let mut from = self.at;
        loop {
            let part = |parser: &Self, from: usize| {
                String::from_utf8(parser.data[from..parser.at].to_vec()).expect("whole characters")
            };
            let rest = &self.data[self.at..];
            let Some(c) = rest.first().copied() else {
                out += &part(self, from);
                return out;
            };
            if let Some(skipped) = is_end(rest) {
                out += &part(self, from);
                self.at += skipped;
                return out;
            }
            let (length, new) = match c {
                b'&' if has_references => match self.reference(true) {
                    Some((text, length)) => (length, Some(text)),
                    None => (1, None),
                },
                0 => (1, Some("\u{fffd}".into())),
                b'\r' => (1, Some(if rest.get(1) == Some(&b'\n') { String::new() } else { "\n".into() })),
                0x80.. if !self.has_encoding => {
                    out += &part(self, from);
                    self.guess_encoding();
                    from = self.at;
                    continue;
                }
                0x80.. => match char_length(rest) {
                    Some(length) => (length, None),
                    None => (1, Some("\u{fffd}".into())),
                },
                _ => (1, None),
            };
            if let Some(new) = new {
                out += &part(self, from);
                out += &new;
                from = self.at + length;
            }
            self.at += length;
        }
    }

    /// The text of the reference here, with its length.
    fn reference(&self, is_attribute: bool) -> Option<(String, usize)> {
        let rest = &self.data[self.at + 1..];
        let found = match rest.first()? {
            b'#' => numbered_reference(rest).map(|(char, length)| (char.to_string(), length)),
            _ => named_reference(rest, is_attribute).map(|(text, length)| (text.to_string(), length)),
        };
        found.map(|(text, length)| (text, length + 1))
    }

    fn read_value(&mut self) -> String {
        let quote = self.peek(0);
        if quote != b'"' && quote != b'\'' {
            return self.read_data(|rest| (is_blank(rest[0]) || rest[0] == b'>').then_some(0), true);
        }
        self.at += 1;
        self.read_data(|rest| (rest[0] == quote).then_some(1), true)
    }

    /// The rest of a tag with this name, up to its end.
    fn read_attributes(&mut self, name: Arc<str>) -> Tag {
        let mut out = Tag::new(name);
        let mut known = std::collections::HashSet::new();
        self.skip_blanks();
        while !self.is_end() && self.peek(0) != b'>' && (self.peek(0) != b'/' || self.peek(1) != b'>') {
            if self.peek(0) == b'/' {
                self.at += 1;
                self.skip_blanks();
                continue;
            }
            let name = self.read_name(b'=');
            self.skip_blanks();
            let mut value = if IS_SET.contains(&&*name) { name.to_string() } else { String::new() };
            if self.peek(0) == b'=' {
                self.at += 1;
                self.skip_blanks();
                value = self.read_value();
            } else if value.is_empty() && !known.contains(&name) {
                out.bare.push(name.clone());
            }
            if known.insert(name.clone()) {
                out.attrs.push((name, value));
            }
            self.skip_blanks();
        }
        out
    }

    /// Looks for the encoding in a `meta` element.
    fn read_meta(&mut self, attrs: &[(Arc<str>, String)]) {
        let is_type =
            |(name, value): &(Arc<str>, String)| &**name == "http-equiv" && value.eq_ignore_ascii_case("content-type");
        for (_, value) in attrs.iter().filter(|(name, _)| &**name == "charset") {
            self.declare(value);
        }
        let content = attrs.iter().rfind(|(name, _)| &**name == "content");
        let Some((_, content)) = content.filter(|_| attrs.iter().any(is_type)) else { return };
        let lower = content.to_ascii_lowercase();
        let Some(at) = lower.find("charset") else { return };
        let mut rest = &content[at + "charset".len()..];
        if rest.bytes().next().is_some_and(is_blank) {
            rest = content.find('=').map_or("", |at| &content[at..]);
        }
        if let Some(name) = rest.strip_prefix('=') {
            self.declare(name);
        }
    }

    fn read_start_tag(&mut self) {
        self.mode = Mode::Normal;
        self.at += 1;
        let name = self.read_name(b' ');
        self.end_before(&name);
        self.start_around(&name);
        let mut is_left_out = false;
        if !self.names.is_empty() && &*name == "html" || self.names.len() != 1 && &*name == "head" {
            is_left_out = true;
            self.left_out += 1;
        }
        if &*name == "body" {
            let count = self.names.iter().filter(|open| &***open == "body").count();
            is_left_out |= count > 0;
            self.left_out += count;
        }
        let tag = self.read_attributes(name.clone());
        if self.at >= self.data.len() {
            return;
        }
        if &*name == "meta" && !tag.attrs.is_empty() {
            self.read_meta(&tag.attrs);
        }
        if !is_left_out {
            self.start_element(tag);
        }
    }

    fn read_element(&mut self) {
        self.read_start_tag();
        let Some(name) = self.names.last().cloned() else { return };
        if self.peek(0) == b'/' && self.peek(1) == b'>' {
            self.at += 2;
            self.end_element();
        } else if self.peek(0) == b'>' {
            self.at += 1;
            if EMPTY.contains(&&*name) {
                self.end_element();
            } else {
                self.mode = mode_in(&name);
            }
        }
    }

    fn read_end_tag(&mut self) {
        self.mode = Mode::Normal;
        self.at += 2;
        if self.at >= self.data.len() {
            self.start_text();
            return self.add_text("</");
        }
        if self.peek(0) == b'>' {
            self.at += 1;
            return;
        }
        if !self.peek(0).is_ascii_alphabetic() {
            return self.read_wrong_comment();
        }
        let name = self.read_name(b' ');
        self.read_attributes(name.clone());
        match (self.peek(0), self.peek(1)) {
            (b'>', _) => self.at += 1,
            (b'/', b'>') => self.at += 2,
            _ => return,
        }
        if self.left_out > 0 && ["html", "body", "head"].contains(&&*name) {
            self.left_out -= 1;
            return;
        }
        let Some(at) = self.names.iter().rposition(|open| *open == name) else { return };
        if self.names[at + 1..].iter().any(|inner| weight(inner) > weight(&name)) {
            return;
        }
        while self.names.len() > at {
            self.end_element();
        }
    }

    fn add_comment(&mut self, text: String) {
        let id = self.tree.add(Kind::Comment(text));
        if let Some(open) = self.open.last() {
            self.tree.append(*open, id);
        }
    }

    /// What is no tag but looks like one.
    fn read_wrong_comment(&mut self) {
        let text = self.read_data(|rest| (rest[0] == b'>').then_some(1), false);
        self.add_comment(text);
    }

    fn read_comment(&mut self) {
        self.at += 4;
        if self.peek(0) == b'>' {
            self.at += 1;
            return self.add_comment(String::new());
        }
        if self.peek(0) == b'-' && self.peek(1) == b'>' {
            self.at += 2;
            return self.add_comment(String::new());
        }
        let end = |rest: &[u8]| match rest {
            [b'-'] => Some(1),
            [b'-', b'-'] => Some(2),
            [b'-', b'-', b'>', ..] | [b'-', b'-', b'!'] => Some(3),
            [b'-', b'-', b'!', b'>', ..] => Some(4),
            _ => None,
        };
        let text = self.read_data(end, false);
        self.add_comment(text);
    }

    /// The document type says nothing that is needed.
    fn skip_doctype(&mut self) {
        while self.at < self.data.len() {
            self.at += 1;
            if self.data[self.at - 1] == b'>' {
                break;
            }
        }
    }

    /// Whether the name of the open element ends the tag that starts here.
    fn names_open(&self, from: usize) -> bool {
        let rest = &self.data[self.at + from..];
        let name = self.name().as_bytes();
        let part = rest.get(..name.len()).map(|part| part.iter().map(|c| c | 0x20).collect::<Vec<_>>());
        let next = rest.get(name.len()).copied();
        part.as_deref() == Some(name) && next.is_some_and(|c| matches!(c, b'>' | b'/') || is_blank(c))
    }

    fn read_text(&mut self) {
        let mut from = self.at;
        let mut mode = self.mode;
        let mut is_whole = false;
        while !self.is_stopped {
            let rest = &self.data[self.at..];
            let Some(c) = rest.first().copied() else { break };
            let mut length = 1;
            let mut new = None;
            match c {
                b'<' if mode == Mode::Normal => {
                    is_whole = true;
                    break;
                }
                b'<' if mode != Mode::Rest => {
                    if mode == Mode::Script && rest.get(1) == Some(&b'!') {
                        if rest.get(2..4) == Some(b"--") {
                            mode = Mode::ScriptComment;
                        }
                    } else {
                        let is_ending = rest.get(1) == Some(&b'/');
                        let is_named =
                            (is_ending || mode == Mode::ScriptComment) && self.names_open(1 + usize::from(is_ending));
                        if is_named {
                            match mode {
                                Mode::ScriptComment if !is_ending => mode = Mode::ScriptInComment,
                                Mode::ScriptInComment => mode = Mode::ScriptComment,
                                _ => {
                                    is_whole = true;
                                    break;
                                }
                            }
                        }
                    }
                }
                b'-' if matches!(mode, Mode::ScriptComment | Mode::ScriptInComment) => {
                    if rest.starts_with(b"-->") {
                        mode = Mode::Script;
                    }
                }
                b'&' if matches!(mode, Mode::Normal | Mode::Text) => {
                    if let Some((text, end)) = self.reference(false) {
                        (length, new) = (end, Some(text));
                    }
                }
                0 => new = Some("\u{fffd}".into()),
                b'\r' => new = Some(if rest.get(1) == Some(&b'\n') { String::new() } else { "\n".into() }),
                0x80.. if !self.has_encoding => {
                    self.put_part(from, "");
                    self.guess_encoding();
                    from = self.at;
                    continue;
                }
                0x80.. => match char_length(rest) {
                    Some(size) => length = size,
                    None => new = Some("\u{fffd}".into()),
                },
                _ => {}
            }
            if let Some(new) = new {
                self.put_part(from, &new);
                from = self.at + length;
            }
            self.at += length;
        }
        self.put_part(from, "");
        self.mode = if is_whole { Mode::Normal } else { mode };
    }

    /// Adds the text since a place, and what follows it.
    fn put_part(&mut self, from: usize, new: &str) {
        if self.at > from {
            let text = String::from_utf8(self.data[from..self.at].to_vec()).expect("whole characters");
            self.put_text(&text);
        }
        if !new.is_empty() {
            self.put_text(new);
        }
    }

    /// Comments before the document.
    fn read_start(&mut self) {
        self.skip_blanks();
        while !self.is_end() {
            if self.starts_with("<!--") {
                self.read_comment();
            } else if self.starts_with("<?") {
                self.at += 1;
                self.read_wrong_comment();
            } else {
                break;
            }
            self.skip_blanks();
        }
    }

    fn read_document(&mut self) {
        self.read_start();
        if self.starts_with("<!DOCTYPE") {
            self.skip_doctype();
        }
        self.read_start();
        while !self.is_end() {
            if self.mode != Mode::Normal || self.peek(0) != b'<' {
                self.read_text();
                continue;
            }
            match self.peek(1) {
                b'/' => self.read_end_tag(),
                b'!' if self.starts_with("<!DOCTYPE") => self.skip_doctype(),
                b'!' if self.starts_with("<!--") => self.read_comment(),
                b'!' => {
                    self.at += 2;
                    self.read_wrong_comment();
                }
                b'?' => {
                    self.at += 1;
                    self.read_wrong_comment();
                }
                c if c.is_ascii_alphabetic() => self.read_element(),
                _ => {
                    self.start_text();
                    self.add_text("<");
                    self.at += 1;
                }
            }
        }
    }
}

/// The place of the first match.
fn find(data: &[u8], part: &[u8]) -> Option<usize> {
    data.windows(part.len()).position(|window| window == part)
}

/// Writes an element and the text after it, as libxml2 does. Of elements in
/// `opened` only what is in them is written.
pub fn write(tree: &Tree, id: Id, opened: &[Id], out: &mut String) {
    let escape = |text: &str| {
        let mut out = String::with_capacity(text.len());
        for c in text.chars() {
            match c {
                '&' => out.push_str("&amp;"),
                '<' => out.push_str("&lt;"),
                '>' => out.push_str("&gt;"),
                '\r' => out.push_str("&#13;"),
                '\0'..' ' if c != '\t' && c != '\n' => {}
                _ => out.push(c),
            }
        }
        out
    };
    let name = tree.tag(id).map_or("", |tag| &tag.full);
    let is_whole = tree.is_element(id) && !opened.contains(&id);
    if is_whole {
        out.extend(["<", name]);
        let tag = name;
        for (name, value) in tree.attrs(id) {
            if IS_SET.contains(&&**name) || tree.tag(id).is_some_and(|tag| tag.bare.contains(name)) {
                out.extend([" ", name]);
                continue;
            }
            let mut value = escape(value);
            if matches!(&**name, "href" | "src" | "action") || **name == *"name" && tag == "a" {
                value = value.trim_start_matches([' ', '\t', '\n', '\r']).into();
                if value.contains(|c: char| !c.is_ascii_graphic()) {
                    let code = |byte: u8| {
                        if byte.is_ascii_graphic() { (byte as char).to_string() } else { format!("%{byte:02X}") }
                    };
                    value = value.bytes().map(code).collect();
                }
            }
            match (value.contains('"'), value.contains('\'')) {
                (true, false) => out.extend([" ", name, "='", &value, "'"]),
                _ => out.extend([" ", name, "=\"", &value.replace('"', "&quot;"), "\""]),
            }
        }
        out.push('>');
    }
    out.push_str(&escape(tree.text(id)));
    tree.nodes(id).for_each(|child| write(tree, child, opened, out));
    // An item needs no end, but libxml2 only leaves it out if nothing is in it.
    let is_open = name == "li" && tree.text(id).is_empty() && tree.nodes(id).next().is_none();
    if is_whole && !is_open && !EMPTY.contains(&name) {
        out.extend(["</", name, ">"]);
    }
    out.push_str(&escape(tree.tail(id)));
}

/// Reads a document. Without a name for the encoding it is what the document
/// says, else Latin-1. `None` if there is nothing in it.
pub fn parse(data: &[u8], encoding: Option<Coding>) -> Option<(Tree, Id)> {
    let (skipped, found) = match (encoding, data) {
        (None, [0xff, 0xfe, 0, 0, ..]) => (4, Some(Coding::Utf32 { is_little: true })),
        (None, [0, 0, 0xfe, 0xff, ..]) => (4, Some(Coding::Utf32 { is_little: false })),
        (None, [b'<', 0, 0, 0, ..]) => (0, Some(Coding::Utf32 { is_little: true })),
        (None, [0, 0, 0, b'<', ..]) => (0, Some(Coding::Utf32 { is_little: false })),
        (None, [0xef, 0xbb, 0xbf, _, ..]) => (3, Some(Coding::Utf8)),
        (None, [0xff, 0xfe, _, _, ..]) => (2, Some(Coding::Utf16 { is_little: true })),
        (None, [0xfe, 0xff, _, _, ..]) => (2, Some(Coding::Utf16 { is_little: false })),
        (None, [b'<', 0, b'?', 0, ..]) => (0, Some(Coding::Utf16 { is_little: true })),
        (None, [0, b'<', 0, b'?', ..]) => (0, Some(Coding::Utf16 { is_little: false })),
        (None, [b'<', b'?', b'x', b'm', ..]) => (0, Some(Coding::Utf8)),
        (encoding, _) => (0, encoding),
    };
    let mut parser = Parser {
        data: data[skipped..].to_vec(),
        at: 0,
        has_encoding: false,
        tree: Tree::default(),
        root: None,
        names: Vec::new(),
        open: Vec::new(),
        mode: Mode::Normal,
        has_head: false,
        has_body: false,
        left_out: 0,
        is_stopped: false,
    };
    if let Some(coding) = found {
        parser.switch(coding);
        // A mark that is left goes, unless there is a mistake after it.
        let start = &data[skipped..data.len().min(skipped + 4000)];
        let is_wide = matches!(coding, Coding::Utf32 { .. });
        let is_named = encoding.is_some() || is_wide && coding.decode(start).chars().count() * 4 == start.len();
        if is_named && parser.data.len() >= 4 && parser.data.starts_with("\u{feff}".as_bytes()) {
            parser.at = 3;
        }
    }
    parser.read_document();
    parser.root.map(|root| (parser.tree, root))
}

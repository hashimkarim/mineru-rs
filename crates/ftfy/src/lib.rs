//! `ftfy.fix_text`.

mod data;

use std::borrow::Cow;
use std::collections::HashMap;
use std::sync::LazyLock;

use regex::{Captures, Regex, bytes};
use unicode_normalization::UnicodeNormalization;

/// Segments are lines, or this many characters of a longer line.
const MAX_SEGMENT: usize = 1_000_000;

/// `fix_text` with its default settings.
pub fn fix_text(text: &str) -> String {
    fix(text, false, true)
}

/// `fix_text(..., uncurl_quotes=False)`
pub fn fix_text_curly(text: &str) -> String {
    fix(text, false, false)
}

/// `fix_text(..., unescape_html=True)`: also replaces character references
/// in what looks like HTML.
pub fn fix_text_unescaped(text: &str) -> String {
    fix(text, true, true)
}

fn fix(text: &str, always_unescape: bool, uncurl: bool) -> String {
    let mut out = String::with_capacity(text.len());
    // A `<` suggests HTML, whose references should stay as they are; that
    // holds for the rest of the text too.
    let mut unescape = true;
    for line in text.split_inclusive('\n') {
        let mut rest = line;
        while !rest.is_empty() {
            let end = rest.char_indices().nth(MAX_SEGMENT).map_or(rest.len(), |(i, _)| i);
            let segment;
            (segment, rest) = rest.split_at(end);
            unescape &= always_unescape || !segment.contains('<');
            out += &fix_segment(segment, unescape, uncurl);
        }
    }
    out
}

fn fix_segment(text: &str, unescape: bool, uncurl: bool) -> String {
    let mut text = text.to_owned();
    loop {
        let before = text.clone();
        if unescape {
            text = unescape_html(&text);
        }
        text = fix_encoding(&text);
        text = fix_c1_controls(&text);
        text = replace_chars(&text, data::LIGATURES);
        text = replace_chars(&text, data::WIDTHS);
        if uncurl {
            text = uncurl_quotes(&text);
        }
        text = text.replace("\r\n", "\n").replace(['\r', '\u{2028}', '\u{2029}', '\u{85}'], "\n");
        text = remove_terminal_escapes(&text);
        text.retain(|c| !is_control(c));
        text = text.nfc().collect();
        if text == before {
            return text;
        }
    }
}

fn unescape_html(text: &str) -> String {
    static REFERENCE: LazyLock<Regex> = LazyLock::new(|| Regex::new("&#?[0-9A-Za-z]{1,24};").unwrap());
    let replace = |c: &Captures| -> String {
        let whole = &c[0];
        if let Some(text) = soup::html5(&whole[1..]) {
            return text.into();
        }
        if let Ok(i) = data::UPPER_REFERENCES.binary_search_by(|(n, _)| (*n).cmp(whole)) {
            return data::UPPER_REFERENCES[i].1.into();
        }
        let text = if whole.starts_with("&#") { soup::unescape(whole) } else { whole.into() };
        // Only accept a result that used the whole reference.
        if text.contains(';') { whole.into() } else { text }
    };
    REFERENCE.replace_all(text, replace).into_owned()
}

fn replace_chars(text: &str, table: &[(char, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match table.binary_search_by_key(&c, |(from, _)| *from) {
            Ok(i) => out.push_str(table[i].1),
            Err(_) => out.push(c),
        }
    }
    out
}

fn uncurl_quotes(text: &str) -> String {
    let straight = |c| match c {
        '\u{201c}'..='\u{201f}' => '"',
        '\u{2bc}' | '\u{2018}'..='\u{201b}' => '\'',
        c => c,
    };
    text.chars().map(straight).collect()
}

fn remove_terminal_escapes(text: &str) -> String {
    static ANSI: LazyLock<Regex> = LazyLock::new(|| Regex::new(r"\x1b\[[\d;]*[a-zA-Z]").unwrap());
    ANSI.replace_all(text, "").into_owned()
}

fn is_control(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0b' | '\x0e'..='\x1f' | '\x7f' | '\u{206a}'..='\u{206f}' | '\u{feff}' | '\u{fff9}'..='\u{fffc}')
}

static BADNESS: LazyLock<Regex> = LazyLock::new(|| Regex::new(data::BADNESS).unwrap());

/// Whether the text looks like it was decoded with the wrong encoding.
pub fn is_bad(text: &str) -> bool {
    BADNESS.is_match(text)
}

/// `ftfy.badness.badness`: how many places look like text in a wrong encoding.
pub fn badness(text: &str) -> usize {
    BADNESS.find_iter(text).count()
}

struct Encoding {
    name: &'static str,
    sloppy: bool,
    bytes: HashMap<char, u8>,
    chars: Vec<char>,
}

static ENCODINGS: LazyLock<Vec<Encoding>> = LazyLock::new(|| {
    let read = |&(name, sloppy, chars): &(&'static str, bool, &'static str)| {
        let bytes = chars.chars().zip(0x80..=0xff).collect();
        Encoding { name, sloppy, bytes, chars: chars.chars().collect() }
    };
    data::ENCODINGS.iter().map(read).collect()
});

impl Encoding {
    /// The bytes this text could have come from.
    fn encode(&self, text: &str) -> Option<Vec<u8>> {
        let encode = |c: char| match c {
            '\u{fffd}' if self.sloppy => Some(0x1a),
            '\x1a' if self.sloppy => None,
            '\0'..='\x7f' => Some(c as u8),
            c => self.bytes.get(&c).copied(),
        };
        text.chars().map(encode).collect()
    }
}

/// `fix_encoding`: repeats single steps until nothing changes.
fn fix_encoding(text: &str) -> String {
    let mut text = text.to_owned();
    loop {
        match fix_encoding_once(&text) {
            Some(fixed) if fixed != text => text = fixed,
            _ => return text,
        }
    }
}

fn fix_encoding_once(text: &str) -> Option<String> {
    if text.is_ascii() || !is_bad(text) {
        return None;
    }
    for encoding in ENCODINGS.iter() {
        let Some(mut bytes) = encoding.encode(text) else { continue };
        if encoding.name != "macroman" && ALTERED_UTF8.is_match(&bytes) {
            bytes = restore_byte_a0(&bytes);
        }
        if encoding.sloppy {
            bytes = LOSSY_UTF8.replace_all(&bytes, "\u{fffd}".as_bytes()).into_owned();
        }
        let decoded = if bytes.contains(&0xed) || bytes.contains(&0xc0) {
            decode_utf8_variants(&bytes)
        } else {
            String::from_utf8(bytes).ok()
        };
        if decoded.is_some() {
            return decoded;
        }
    }
    let fixed = decode_inconsistent_utf8(text);
    if fixed != text {
        return Some(fixed);
    }
    if text.chars().all(|c| c <= '\u{ff}') {
        // Latin-1 that Windows-1252 explains better, if it can.
        let unassigned = |c| matches!(c, '\u{81}' | '\u{8d}' | '\u{8f}' | '\u{90}' | '\u{9d}');
        let fixed = fix_c1_controls(text);
        if !text.contains(unassigned) && fixed != text {
            return Some(fixed);
        }
    }
    Some(fix_c1_controls(text))
}

/// Reads the C1 controls as Windows-1252, as browsers do.
fn fix_c1_controls(text: &str) -> String {
    let windows = &ENCODINGS[1];
    debug_assert_eq!(windows.name, "sloppy-windows-1252");
    let fix = |c| if matches!(c, '\u{80}'..='\u{9f}') { windows.chars[c as usize - 0x80] } else { c };
    text.chars().map(fix).collect()
}

fn byte_regex(pattern: &str) -> bytes::Regex {
    bytes::Regex::new(&format!("(?s-u){pattern}")).unwrap()
}

/// UTF-8 in which a space took the place of byte A0.
static ALTERED_UTF8: LazyLock<bytes::Regex> = LazyLock::new(|| {
    byte_regex(concat!(
        r"(?:[\xc2\xc3\xc5\xce\xd0\xd9][ ]",
        r"|[\xe2\xe3][ ][\x80-\x84\x86-\x9f\xa1-\xbf]",
        r"|[\xe0-\xe3][\x80-\x84\x86-\x9f\xa1-\xbf][ ]",
        r"|[\xf0][ ][\x80-\xbf][\x80-\xbf]",
        r"|[\xf0][\x80-\xbf][ ][\x80-\xbf]",
        r"|[\xf0][\x80-\xbf][\x80-\xbf][ ])",
    ))
});

/// UTF-8 in which bytes were replaced by 1A or a question mark.
static LOSSY_UTF8: LazyLock<bytes::Regex> = LazyLock::new(|| {
    byte_regex(concat!(
        r"(?:[\xc2-\xdf][\x1a]",
        r"|[\xc2-\xc3][?]",
        r"|\xed[\xa0-\xaf][\x1a?]\xed[\xb0-\xbf][\x1a?\x80-\xbf]",
        r"|\xed[\xa0-\xaf][\x1a?\x80-\xbf]\xed[\xb0-\xbf][\x1a?]",
        r"|[\xe0-\xef][\x1a?][\x1a\x80-\xbf]",
        r"|[\xe0-\xef][\x1a\x80-\xbf][\x1a?]",
        r"|[\xf0-\xf4][\x1a?][\x1a\x80-\xbf][\x1a\x80-\xbf]",
        r"|[\xf0-\xf4][\x1a\x80-\xbf][\x1a?][\x1a\x80-\xbf]",
        r"|[\xf0-\xf4][\x1a\x80-\xbf][\x1a\x80-\xbf][\x1a?]",
        r"|\x1a)",
    ))
});

fn restore_byte_a0(bytes: &[u8]) -> Vec<u8> {
    // `à` as a word of its own keeps the space after it, except in
    // Portuguese words that start with it.
    let mut out = Vec::with_capacity(bytes.len() + 8);
    let mut i = 0;
    while i < bytes.len() {
        if let Some(rest) = bytes[i..].strip_prefix(b"\xc3 ")
            && ![&b" "[..], b"quele", b"quela", b"quilo", b"s "].iter().any(|w| rest.starts_with(w))
        {
            out.extend(b"\xc3\xa0 ");
            i += 2;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    let restore =
        |c: &bytes::Captures| -> Vec<u8> { c[0].iter().map(|b| if *b == b' ' { 0xa0 } else { *b }).collect() };
    ALTERED_UTF8.replace_all(&out, restore).into_owned()
}

/// UTF-8 that may also hold CESU-8 surrogate pairs and Java's null.
fn decode_utf8_variants(mut input: &[u8]) -> Option<String> {
    let mut out = String::new();
    // Python's `$` also matches before a newline at the end.
    let at_end = |s: &[u8], i: usize| i >= s.len() || i + 1 == s.len() && s[i] == b'\n';
    // Matches one byte range per item, where the input may end early.
    let matches = |s: &[u8], ranges: &[(u8, u8)]| {
        let mut i = 1;
        ranges.iter().all(|(low, high)| {
            let hit = s.get(i).is_some_and(|b| (*low..=*high).contains(b));
            i += hit as usize;
            hit || at_end(s, i)
        })
    };
    const TAIL: (u8, u8) = (0x80, 0xbf);
    while !input.is_empty() {
        let special = |s: &[u8]| match s[0] {
            0xc0 => matches(s, &[(0x80, 0x80)]),
            0xed => matches(s, &[(0xa0, 0xbf), TAIL]),
            _ => false,
        };
        let cutoff = (0..input.len()).find(|&i| special(&input[i..])).unwrap_or(input.len());
        if cutoff > 0 {
            out += std::str::from_utf8(&input[..cutoff]).ok()?;
            input = &input[cutoff..];
        } else if input[0] == 0xc0 {
            input = input.get(2..)?;
            out.push('\0');
        } else {
            let pair = [(0xa0, 0xaf), TAIL, (0xed, 0xed), (0xb0, 0xbf), TAIL];
            if input.len() < 6 || !matches(input, &pair) {
                return None;
            }
            let bits = |i: usize, mask: u8| (input[i] & mask) as u32;
            let code = (bits(1, 0xf) << 16) + (bits(2, 0x3f) << 10) + (bits(4, 0xf) << 6) + bits(5, 0x3f);
            out.push(char::from_u32(code + 0x10000)?);
            input = &input[6..];
        }
    }
    Some(out)
}

fn is_in(table: &[(char, char)], c: char) -> bool {
    table.iter().any(|(a, b)| (*a..=*b).contains(&c))
}

/// Fixes the parts that look like misread UTF-8 on their own.
fn decode_inconsistent_utf8(text: &str) -> String {
    let chars: Vec<(usize, char)> = text.char_indices().collect();
    let offset = |i: usize| chars.get(i).map_or(text.len(), |c| c.0);
    // The length of one misread character at `i`.
    let one = |i: usize| {
        let first = chars.get(i)?.1;
        let firsts = [(data::FIRST_OF_2, 1), (data::FIRST_OF_3, 2), (data::FIRST_OF_4, 3)];
        firsts.iter().find_map(|(table, n)| {
            let rest = chars.get(i + 1..i + 1 + n)?;
            (is_in(table, first) && rest.iter().all(|c| is_in(data::CONTINUATION, c.1))).then_some(n + 1)
        })
    };
    let mut out = String::with_capacity(text.len());
    let mut i = 0;
    while i < chars.len() {
        let mut end = i;
        if i == 0 || !is_in(data::CONTINUATION_STRICT, chars[i - 1].1) {
            while let Some(n) = one(end) {
                end += n;
            }
        }
        if end == i {
            out.push(chars[i].1);
            i += 1;
            continue;
        }
        let part = &text[offset(i)..offset(end)];
        // A match of the whole text would recurse for ever.
        let fixed = if part.len() < text.len() && is_bad(part) { fix_encoding(part).into() } else { Cow::from(part) };
        out += &fixed;
        i = end;
    }
    out
}

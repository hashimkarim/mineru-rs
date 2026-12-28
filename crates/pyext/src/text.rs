use crate::unicode_data::{GREEK, RANGES};

fn entry(c: char) -> &'static (u32, [u8; 2], u16) {
    &RANGES[RANGES.partition_point(|r| r.0 <= c as u32) - 1]
}

/// Two-letter Unicode category, as `unicodedata.category` returns it.
pub fn category(c: char) -> &'static str {
    std::str::from_utf8(&entry(c).1).unwrap()
}

/// `str.isspace` for one character. Differs from [`char::is_whitespace`] in
/// the four ASCII separators U+001C..U+001F.
pub fn is_space(c: char) -> bool {
    c.is_whitespace() || ('\u{1c}'..='\u{1f}').contains(&c)
}

/// `str.isalpha` for one character.
pub fn is_alpha(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_alphabetic() } else { entry(c).1[0] == b'L' }
}

/// `str.isdigit` for one character.
pub fn is_digit(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { entry(c).2 & 1 != 0 }
}

/// `str.isnumeric` for one character.
pub fn is_numeric(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { entry(c).2 & 2 != 0 }
}

/// `str.isalnum` for one character.
pub fn is_alnum(c: char) -> bool {
    is_alpha(c) || is_numeric(c)
}

/// `str.isprintable` for one character.
pub fn is_printable(c: char) -> bool {
    entry(c).2 & 8 != 0
}

/// `str.isupper` for one character.
pub fn is_upper(c: char) -> bool {
    entry(c).2 & (1 << 10) != 0
}

/// `str.islower` for one character.
pub fn is_lower(c: char) -> bool {
    entry(c).2 & (1 << 11) != 0
}

/// Whether `unicodedata.name(c)` starts with "LATIN".
pub fn is_latin_named(c: char) -> bool {
    entry(c).2 & (1 << 4) != 0
}

/// Whether `unicodedata.east_asian_width(c)` is W or F.
pub fn is_wide(c: char) -> bool {
    entry(c).2 & (1 << 8) != 0
}

/// Whether `unicodedata.combining(c)` is not zero.
pub fn is_combining(c: char) -> bool {
    entry(c).2 & (1 << 9) != 0
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Bidi {
    Other,
    L,
    R,
    Al,
    En,
    An,
}

/// The strong and number classes of `unicodedata.bidirectional`.
pub fn bidirectional(c: char) -> Bidi {
    match entry(c).2 >> 5 & 7 {
        1 => Bidi::L,
        2 => Bidi::R,
        3 => Bidi::Al,
        4 => Bidi::En,
        5 => Bidi::An,
        _ => Bidi::Other,
    }
}

/// `unicodedata.lookup("GREEK SMALL LETTER " + name.upper())`.
pub fn greek_small_letter(name: &str) -> Option<char> {
    GREEK.iter().find(|(n, _)| *n == name).map(|&(_, c)| c)
}

/// `s.strip()`.
pub fn strip(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `s.rstrip()`.
pub fn rstrip(s: &str) -> &str {
    s.trim_end_matches(is_space)
}

/// `s.lstrip()`.
pub fn lstrip(s: &str) -> &str {
    s.trim_start_matches(is_space)
}

/// `s.split()`.
pub fn split_ws(s: &str) -> impl Iterator<Item = &str> {
    s.split(is_space).filter(|part| !part.is_empty())
}

/// `s.splitlines(True)`
pub fn split_lines_keep(s: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let mut rest = s;
    while let Some(at) = rest.find(is_line_end) {
        let end = if rest[at..].starts_with("\r\n") { 2 } else { rest[at..].chars().next().unwrap().len_utf8() };
        let (line, after) = rest.split_at(at + end);
        out.push(line);
        rest = after;
    }
    if !rest.is_empty() {
        out.push(rest);
    }
    out
}

/// `s.splitlines()`
pub fn split_lines(s: &str) -> Vec<&str> {
    let without_end = |line: &'_ str| line.find(is_line_end).unwrap_or(line.len());
    split_lines_keep(s).into_iter().map(|line| &line[..without_end(line)]).collect()
}

fn is_line_end(c: char) -> bool {
    matches!(c, '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

/// `len(s)`.
pub fn len(s: &str) -> usize {
    s.chars().count()
}

/// `s[start:end]` by character, with non-negative clamped bounds.
pub fn slice(s: &str, start: usize, end: usize) -> &str {
    if end <= start {
        return "";
    }
    let mut indices = s.char_indices().map(|(i, _)| i).chain(std::iter::once(s.len()));
    let Some(from) = indices.nth(start) else { return "" };
    let to = indices.nth(end - start - 1).unwrap_or(s.len());
    &s[from..to]
}

/// `html.escape(s, quote=False)`.
pub fn html_escape_text(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// `html.escape(s, quote=True)`.
pub fn html_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#x27;"),
            _ => out.push(c),
        }
    }
    out
}

/// `repr(text)`
pub fn str_repr(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') { '"' } else { '\'' };
    let mut out = String::from(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => out.extend(['\\', c]),
            c if is_printable(c) => out.push(c),
            c if (c as u32) < 0x100 => out += &format!("\\x{:02x}", c as u32),
            c if (c as u32) < 0x10000 => out += &format!("\\u{:04x}", c as u32),
            c => out += &format!("\\U{:08x}", c as u32),
        }
    }
    out.push(quote);
    out
}

/// `str.casefold`
pub fn casefold(s: &str) -> String {
    use crate::casefold_data::CASEFOLD;
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match CASEFOLD.binary_search_by_key(&c, |e| e.0) {
            Ok(i) => out.push_str(CASEFOLD[i].1),
            Err(_) => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// The value of a decimal digit of any script. Unicode lists them in runs
/// from 0 to 9.
pub fn digit_value(c: char) -> Option<u32> {
    if !is_decimal(c) {
        return None;
    }
    let before = (0..c as u32).rev().take_while(|p| char::from_u32(*p).is_some_and(is_decimal)).count();
    Some(before as u32 % 10)
}

/// `str.isdecimal` for one character.
pub fn is_decimal(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { category(c) == "Nd" }
}

/// Whether the text is not empty and `test` holds for every character, as in
/// `str.isalpha` and its like.
pub fn all(s: &str, test: impl Fn(char) -> bool) -> bool {
    !s.is_empty() && s.chars().all(test)
}

/// `str.expandtabs`: blanks up to the next multiple of `size` for each tab.
pub fn expand_tabs(text: &str, size: usize) -> String {
    let mut out = String::with_capacity(text.len());
    let mut column = 0;
    for c in text.chars() {
        match c {
            '\t' => {
                let count = size - column % size;
                out.extend(std::iter::repeat_n(' ', count));
                column += count;
            }
            '\n' | '\r' => {
                out.push(c);
                column = 0;
            }
            _ => {
                out.push(c);
                column += 1;
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slicing_is_by_character() {
        assert_eq!(slice("aébc", 1, 3), "éb");
        assert_eq!(slice("abc", 1, 99), "bc");
        assert_eq!(slice("abc", 5, 9), "");
        assert_eq!(slice("abc", 2, 1), "");
    }

    #[test]
    fn tabs_reach_the_next_stop() {
        assert_eq!(expand_tabs("a\tb\n\tc\t", 4), "a   b\n    c   ");
        assert_eq!(expand_tabs("é模\t|", 4), "é模  |");
    }
}

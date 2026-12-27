use crate::entities::HTML5;

/// The text of a named reference; names include their semicolon when they
/// need one.
pub fn html5(name: &str) -> Option<&'static str> {
    HTML5.binary_search_by(|(n, _)| (*n).cmp(name)).ok().map(|i| HTML5[i].1)
}

/// The Windows-1252 characters that references 0x80 to 0x9f stand for.
pub(crate) fn windows_1252(code: u32) -> Option<char> {
    const TABLE: [u32; 32] = [
        0x20ac, 0, 0x201a, 0x192, 0x201e, 0x2026, 0x2020, 0x2021, 0x2c6, 0x2030, 0x160, 0x2039, 0x152, 0, 0x17d, 0, 0,
        0x2018, 0x2019, 0x201c, 0x201d, 0x2022, 0x2013, 0x2014, 0x2dc, 0x2122, 0x161, 0x203a, 0x153, 0, 0x17e, 0x178,
    ];
    let found = *TABLE.get(code.checked_sub(0x80)? as usize)?;
    if found == 0 { None } else { char::from_u32(found) }
}

/// The value of a run of digits, saturating: anything too large is outside
/// Unicode either way.
pub(crate) fn number(digits: &str, radix: u32) -> u32 {
    digits.chars().fold(0u32, |n, c| n.saturating_mul(radix).saturating_add(c.to_digit(radix).unwrap()))
}

fn numeric(code: u32) -> Option<char> {
    match code {
        0 => Some('\u{fffd}'),
        0x0d => Some('\r'),
        0x80..=0x9f => windows_1252(code).or(char::from_u32(code)),
        0x1..=0x8 | 0xb | 0xe..=0x1f | 0x7f | 0xfdd0..=0xfdef => None,
        _ if code & 0xfffe == 0xfffe && code <= 0x10ffff => None,
        _ => Some(char::from_u32(code).unwrap_or('\u{fffd}')),
    }
}

/// `html.unescape`.
pub fn unescape(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut rest = s;
    while let Some(i) = rest.find('&') {
        out.push_str(&rest[..i]);
        rest = &rest[i + 1..];
        let after_semicolon = |n: usize| if rest[n..].starts_with(';') { n + 1 } else { n };
        if let Some(tail) = rest.strip_prefix('#') {
            let (skip, radix) = if tail.starts_with(['x', 'X']) { (1, 16) } else { (0, 10) };
            let digits = tail[skip..].bytes().take_while(|b| (*b as char).is_digit(radix)).count();
            if digits == 0 {
                out.push('&');
                continue;
            }
            out.extend(numeric(number(&tail[skip..skip + digits], radix)));
            rest = &rest[after_semicolon(1 + skip + digits)..];
            continue;
        }
        let end = rest
            .char_indices()
            .take(32)
            .take_while(|(_, c)| !matches!(c, '\t' | '\n' | '\x0c' | ' ' | '<' | '&' | '#' | ';'))
            .last()
            .map_or(0, |(i, c)| i + c.len_utf8());
        if end == 0 {
            out.push('&');
            continue;
        }
        let end = after_semicolon(end);
        let name = &rest[..end];
        rest = &rest[end..];
        if let Some(text) = html5(name) {
            out.push_str(text);
            continue;
        }
        let ends: Vec<usize> = name.char_indices().skip(2).map(|(i, _)| i).collect();
        let prefix = ends.into_iter().rev().find_map(|i| Some((html5(&name[..i])?, i)));
        match prefix {
            Some((text, i)) => {
                out.push_str(text);
                out.push_str(&name[i..]);
            }
            None => {
                out.push('&');
                out.push_str(name);
            }
        }
    }
    out.push_str(rest);
    out
}

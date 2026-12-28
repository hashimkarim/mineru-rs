//! Items of lists and lines of contents: the port of
//! `render/_internal/common/{list_items,index}.py`.

use blocks::block::{Block, Content};
use blocks::span::{self, Span};
use pyext::re;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Numerals {
    Decimal,
    LowerAlpha,
    UpperAlpha,
    LowerRoman,
    UpperRoman,
}

/// The mark at the start of an item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    None,
    Bullet,
    Number(i64, Numerals),
    /// One that no list of a document format would write by itself.
    Other,
}

pub struct Item {
    pub mark: Mark,
    /// The mark as it stands in the text.
    pub sign: String,
    pub body: Vec<Span>,
    pub before: String,
    pub after: String,
}

pub fn parse(spans: &[Span]) -> Item {
    let spans = span::normalize(spans.to_vec());
    let text = span::plain(&spans);
    let form = re!(concat!(
        r"^(\s*)(?:([-*+])|(\d+\.|[A-Za-z]\.|[IVXLCDMivxlcdm]{2,}\.)",
        r"|(\d+\)|\(\d+[.)]|[A-Za-z]\)|[IVXLCDMivxlcdm]{2,}\)|\[[^\]\n]+\]))(\s+)"
    ));
    let Some(found) = form.captures(&text) else {
        let before = &text[..text.len() - text.trim_start_matches([' ', '\t']).len()];
        let body = span::slice(&spans, before.len(), usize::MAX);
        return Item { mark: Mark::None, sign: String::new(), body, before: before.into(), after: String::new() };
    };
    let part = |i: usize| found.get(i).map(|m| m.as_str().to_string());
    let (mark, sign) = match (part(2), part(3), part(4)) {
        (Some(sign), _, _) => (Mark::Bullet, sign),
        (_, Some(sign), _) => (number(&sign[..sign.len() - 1]), sign),
        (_, _, sign) => (Mark::Other, sign.unwrap_or_default()),
    };
    Item {
        mark,
        sign,
        body: span::slice(&spans, pyext::len(&found[0]), usize::MAX),
        before: part(1).unwrap_or_default(),
        after: part(5).unwrap_or_default(),
    }
}

fn number(stem: &str) -> Mark {
    if re!(r"^(?:0|[1-9][0-9]*)\Z").is_match(stem) {
        return match stem.parse() {
            Ok(value) if value <= 1_000_000 => Mark::Number(value, Numerals::Decimal),
            _ => Mark::Other,
        };
    }
    let is_upper = pyext::all(stem, pyext::is_upper);
    if re!(r"(?i)^[IVXLCDM]+\Z").is_match(stem) {
        let upper = stem.to_uppercase();
        if !re!(r"^M{0,3}(?:CM|CD|D?C{0,3})(?:XC|XL|L?X{0,3})(?:IX|IV|V?I{0,3})\Z").is_match(&upper) {
            return Mark::Other;
        }
        return Mark::Number(roman(&upper), if is_upper { Numerals::UpperRoman } else { Numerals::LowerRoman });
    }
    match stem.as_bytes() {
        [letter] if letter.is_ascii_alphabetic() => Mark::Number(
            i64::from(letter.to_ascii_lowercase() - b'a') + 1,
            if is_upper { Numerals::UpperAlpha } else { Numerals::LowerAlpha },
        ),
        _ => Mark::Other,
    }
}

fn roman(numeral: &str) -> i64 {
    let (mut total, mut last) = (0, 0);
    for letter in numeral.chars().rev() {
        let value = match letter {
            'I' => 1,
            'V' => 5,
            'X' => 10,
            'L' => 50,
            'C' => 100,
            'D' => 500,
            _ => 1000,
        };
        if value < last {
            total -= value;
        } else {
            total += value;
            last = value;
        }
    }
    total
}

/// Whether most entries of a list of references have no number.
pub fn needs_bullets(list: &Block) -> bool {
    if list.sub_type.as_deref() != Some("ref_text") {
        return false;
    }
    let texts = list.children().iter().filter(|c| matches!(c.content, Content::Spans(_))).map(Block::plain);
    let texts: Vec<String> = texts.map(|t| pyext::lstrip(&t).to_string()).filter(|t| !t.is_empty()).collect();
    let numbered = texts.iter().filter(|t| re!(r"^\D{0,4}\d").is_match(t)).count();
    !texts.is_empty() && numbered * 2 <= texts.len()
}

/// A line of contents without its page number.
pub fn without_page(spans: &[Span]) -> Vec<Span> {
    let mut spans = span::normalize(spans.to_vec());
    let text = span::plain(&spans);
    let Some(tab) = text.rfind('\t') else { return spans };
    if is_page(pyext::strip(&text[tab + 1..])) {
        spans = span::slice(&spans, 0, pyext::len(&text[..tab]));
    }
    span::map_text(spans, &|text| text.replace('\t', " "))
}

fn is_page(text: &str) -> bool {
    !text.is_empty()
        && pyext::len(text) <= 12
        && (pyext::all(text, pyext::is_digit) || re!(r"(?i)^(?:[ivxlcdm]+|[A-Za-z])\Z").is_match(text))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn marks() {
        let mark = |text: &str| parse(&[Span::text(text)]).mark;
        assert_eq!(mark("- a"), Mark::Bullet);
        assert_eq!(mark("12. a"), Mark::Number(12, Numerals::Decimal));
        assert_eq!(mark("12.a"), Mark::None);
        assert_eq!(mark("xiv. a"), Mark::Number(14, Numerals::LowerRoman));
        assert_eq!(mark("I. a"), Mark::Number(1, Numerals::UpperRoman));
        assert_eq!(mark("b. a"), Mark::Number(2, Numerals::LowerAlpha));
        assert_eq!([mark("iix. a"), mark("01. a"), mark("(3) a"), mark("[Kn] a")], [Mark::Other; 4]);
        assert_eq!(span::plain(&parse(&[Span::text("  1.  a b")]).body), "a b");
    }
}

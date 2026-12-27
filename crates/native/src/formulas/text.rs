//! What the text of a line says about formulas.

use std::collections::BTreeSet;

use pyext::re;
use unicode_normalization::UnicodeNormalization;

use crate::model::{Char, Line};
use crate::roles;

macro_rules! number {
    () => {
        concat!(
            r"[(（﹙]\s*(?:(?:[A-Za-z]\s*\.?\s*)?\d+(?:\s*",
            "[.．\\-－\u{e000}-\u{f8ff}\u{f0000}-\u{ffffd}\u{100000}-\u{10fffd}]",
            r"\s*\d+)*\s*[a-z]?|[ivx]{1,4}|[IVX]{1,4}|[Ⅰ-Ⅻⅰ-ⅻ]|\*)\s*[)）﹚]"
        )
    };
}

/// A formula's number as the whole text.
pub fn is_number(text: &str) -> bool {
    re!(concat!("^(?:", number!(), r")\Z")).is_match(text)
}

/// Splits the number of a formula from the text before it.
pub fn split_number(text: &str) -> Option<(&str, &str)> {
    let found = re!(concat!(r"^(?:(?P<prefix>.*[\s.…·•—\-]))?(?P<marker>", number!(), r")\Z"));
    let found = found.captures(pyext::strip(text))?;
    let prefix = found.name("prefix").map_or("", |m| m.as_str());
    Some((pyext::rstrip(prefix), found.name("marker")?.as_str()))
}

/// The number, if the text is nothing else.
pub fn lone_number(text: &str) -> Option<&str> {
    split_number(text).filter(|(prefix, _)| prefix.is_empty()).map(|(_, marker)| marker)
}

/// Whether only leaders stand before the number.
pub fn is_led_number(text: &str) -> bool {
    split_number(text).is_some_and(|(prefix, _)| !re!(r"[^\s.…·•—-]").is_match(prefix))
}

/// The places of a number at the end that follows a bracket or a bar.
pub fn number_after_bracket(text: &str) -> Option<std::ops::Range<usize>> {
    re!(concat!(r"(?<=[|)）\]}])", number!(), r"\Z")).find(text)
}

pub fn is_operator(c: char) -> bool {
    "=<>≤≥≠≈∝∈∑∫√±×÷−".contains(c)
}

pub fn has_operator(text: &str) -> bool {
    let is_fraction = |c| matches!(c, '¼'..='¾' | '⅐'..='⅞' | '↉');
    text.chars().any(|c| is_operator(c) || is_fraction(c) || pyext::category(c) == "Sm")
}

/// Whether the text has words as a sentence does.
pub fn has_words(text: &str) -> bool {
    roles::has_prose(text, 3)
}

pub fn count_cjk(text: &str) -> usize {
    re!(r"[\u3400-\u9fff]").count(text)
}

/// Whether a line of math has words that math does not have.
pub fn has_prose(text: &str) -> bool {
    if count_cjk(text) >= 2 {
        return true;
    }
    let is_word = |word: &str| word.chars().filter(char::is_ascii_lowercase).count() >= 3;
    if re!(r"\b([A-Za-z]{4,})-\d+\b").captures_all(text).iter().any(|c| c.get(1).is_some_and(|w| is_word(w.as_str()))) {
        return true;
    }
    let is_known = |word: &str| {
        matches!(
            word.to_ascii_lowercase().as_str(),
            "lim" | "sin" | "cos" | "tan" | "log" | "exp" | "min" | "max" | "with" | "and" | "for"
        )
    };
    let rest = roles::without_formulas(text);
    let words = re!(r"\b[A-Za-z]{3,}\b(?!\s*[(\[])").find_all(&rest);
    words.into_iter().any(|word| !is_known(word) && !re!(r"^[a-z]{0,2}[A-Z]{2,}\Z").is_match(word))
}

/// Whether the text before an operator has words.
pub fn is_prose_prefix(prefix: &str) -> bool {
    let rest = roles::without_formulas(prefix);
    let rest = re!(r"[({\[（［【｛][^)}\]）］】｝]*[)}\]）］】｝]").sub(" ", &rest);
    count_cjk(&rest) >= 2 || pyext::split_ws(&rest).filter(|word| re!(r"[A-Za-z]{2,}").is_match(word)).count() >= 2
}

pub fn has_solid_prose(text: &str) -> bool {
    let rest = roles::without_formulas(text);
    has_words(text) && (count_cjk(&rest) >= 4 || re!(r"\b[a-zA-Z]{2,}\b").count(&rest) >= 3)
}

/// The text before the first operator, `None` without one.
pub fn before_operator(text: &str) -> Option<String> {
    let text: String = text.nfkc().collect();
    let text = pyext::strip(&text);
    text.find(is_operator).map(|at| text[..at].to_string())
}

/// Short words set as symbols, in italics or partly lowered.
pub fn math_words(line: &Line) -> BTreeSet<String> {
    let mut words = line.math_words.clone();
    let shown: Vec<&Char> =
        line.chars.iter().map(|c| &**c).filter(|c| c.text.chars().all(pyext::is_printable)).collect();
    let mut text = String::new();
    // The character that each letter of the text comes from by its place.
    for char in &shown {
        text.push_str(&char.text);
    }
    let word = re!(r"\b[a-z]{3,4}\b");
    let mut at = 0;
    while let Some(found) = word.find_from(&text, at) {
        at = found.end;
        let start = text[..found.start].chars().count();
        let own = shown.iter().skip(start).take(found.len());
        let fonts: Vec<(f64, i32)> = own.map(|c| (c.font.size, c.font.flags)).collect();
        if fonts.is_empty() {
            continue;
        }
        let low = fonts.iter().map(|f| f.0).fold(f64::INFINITY, f64::min);
        let high = fonts.iter().map(|f| f.0).fold(f64::NEG_INFINITY, f64::max);
        if fonts.iter().all(|f| f.1 & 64 != 0) || low > 0.0 && low <= 0.85 * high {
            words.insert(text[found].to_string());
        }
    }
    words
}

/// The same for a line that may stand apart from its formula.
pub fn is_prose_line(line: &Line) -> bool {
    if line.ends_paragraph && line.text.ends_with('▲') {
        return true;
    }
    let words = math_words(line);
    let replace = |c: &pyext::re::Captures| {
        let word = c.get(0).map_or("", |m| m.as_str());
        if words.contains(word) { "x" } else { word }.to_string()
    };
    has_prose(&re!(r"\b[a-z]{3,4}\b").sub_with(&line.text, replace))
}

/// The whole of a formula with its number as a tag, `None` if one is empty.
pub fn tagged(formula: &str, number: &str) -> Option<String> {
    let formula = formula.strip_prefix(r"\[").unwrap_or(formula);
    let formula = pyext::strip(formula.strip_suffix(r"\]").unwrap_or(formula));
    let half = |c| match c {
        '！'..='～' => char::from_u32(u32::from(c) - 65248).unwrap_or(c),
        c => c,
    };
    let number: String = pyext::strip(number).chars().map(half).collect();
    let number = number.strip_prefix(['(', '﹙']).map_or(&*number, pyext::strip);
    let number = number.strip_suffix([')', '﹚']).map_or(number, pyext::strip);
    (!formula.is_empty() && !number.is_empty()).then(|| format!(r"{formula}\tag{{{number}}}"))
}

const TAG: &str = r"\\tag\{[^{}]+\}";

pub fn tags(text: &str) -> Vec<&str> {
    re!(TAG).find_all(text)
}

pub fn has_tag(text: &str) -> bool {
    text.contains(r"\tag{")
}

pub fn without_tags(text: &str) -> String {
    re!(TAG).sub("", text).into_owned()
}

/// Joins two parts of a formula; the tags come last. `nested` tells that one
/// may repeat the other.
pub fn join(first: &str, second: &str, nested: bool) -> String {
    let mut all: Vec<&str> = Vec::new();
    for tag in tags(first).into_iter().chain(tags(second)) {
        if !all.contains(&tag) {
            all.push(tag);
        }
    }
    let (a, b) = (without_tags(first), without_tags(second));
    let (a, b) = (pyext::strip(&a), pyext::strip(&b));
    let mut body = if nested && holds(a, b) {
        a.to_string()
    } else if nested && holds(b, a) {
        b.to_string()
    } else {
        pyext::strip(&format!("{a} {b}")).to_string()
    };
    body.extend(all);
    body
}

/// Whether `part` stands in the text without touching letters or digits.
fn holds(text: &str, part: &str) -> bool {
    let is_word = |c: char| c == '_' || pyext::is_alnum(c);
    !part.is_empty()
        && text.char_indices().any(|(at, _)| {
            text[at..].starts_with(part)
                && !text[..at].chars().next_back().is_some_and(is_word)
                && !text[at + part.len()..].chars().next().is_some_and(is_word)
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers() {
        assert_eq!(split_number("a = b … (3.1a)"), Some(("a = b …", "(3.1a)")));
        assert_eq!(lone_number(" (12) "), Some("(12)"));
        assert_eq!(lone_number("(12"), None);
        assert_eq!(tagged(r"\[x\]", "（1）").as_deref(), Some(r"x\tag{1}"));
    }

    #[test]
    fn joined_parts() {
        assert_eq!(join(r"a + b\tag{1}", "b", true), r"a + b\tag{1}");
        assert_eq!(join(r"a\tag{1}", "bc", true), r"a bc\tag{1}");
    }

    #[test]
    fn words() {
        assert!(has_prose("the rate of change"));
        assert!(!has_prose("sin x + max(y) = LTE"));
        assert!(!is_prose_prefix("f(some words here) "));
    }
}

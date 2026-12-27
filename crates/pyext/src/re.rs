//! Regular expressions that mean what they do in Python's `re`.
//!
//! `\s`, `\w`, `\d`, `\b` and `$` differ between Python and Rust, mostly
//! outside ASCII. [`Re`] compiles an expression twice: a fast form for ASCII
//! text without a final line break, where both agree, and an exact one.

use std::borrow::Cow;
use std::ops::Range;
use std::sync::LazyLock;

pub use fancy_regex::Captures;
use fancy_regex::{Regex, RegexBuilder};

pub struct Re {
    pattern: &'static str,
    fast: LazyLock<Regex, Box<dyn FnOnce() -> Regex + Send>>,
    exact: LazyLock<Regex, Box<dyn FnOnce() -> Regex + Send>>,
}

fn translate(pattern: &str, exact: bool) -> String {
    const WORD: [&str; 2] = ["0-9A-Za-z_", r"\p{L}\p{N}_"];
    const DIGIT: [&str; 2] = ["0-9", r"\p{Nd}"];
    const SPACE: &str = r"\s\x1c-\x1f";
    let (word, digit) = (WORD[usize::from(exact)], DIGIT[usize::from(exact)]);
    let flags = pattern.strip_prefix("(?").and_then(|p| p.split_once(')')).map_or("", |p| p.0);
    let is_multiline = flags.chars().all(|c| c.is_ascii_alphabetic()) && flags.contains('m');
    let mut out = String::with_capacity(pattern.len() * 2);
    let mut chars = pattern.chars().peekable();
    let mut in_class = false;
    while let Some(c) = chars.next() {
        match c {
            '\\' => {
                let next = chars.next().expect("a backslash escapes something");
                let set = match next {
                    's' | 'S' => SPACE,
                    'w' | 'W' => word,
                    'd' | 'D' => digit,
                    'b' if !in_class => {
                        if exact {
                            out += &format!("(?:(?<=[{word}])(?![{word}])|(?<![{word}])(?=[{word}]))");
                        } else {
                            out += r"\b";
                        }
                        continue;
                    }
                    'Z' => {
                        out += r"\z";
                        continue;
                    }
                    _ => {
                        out.extend(['\\', next]);
                        continue;
                    }
                };
                match (next.is_ascii_uppercase(), in_class) {
                    (false, true) => out += set,
                    (false, false) => out += &format!("[{set}]"),
                    (true, false) => out += &format!("[^{set}]"),
                    (true, true) => out += &format!("[^{set}]"),
                }
            }
            '[' if !in_class => {
                in_class = true;
                out.push('[');
                if chars.next_if_eq(&'^').is_some() {
                    out.push('^');
                }
                if chars.next_if_eq(&']').is_some() {
                    out += r"\]";
                }
            }
            ']' if in_class => {
                in_class = false;
                out.push(']');
            }
            '[' | '&' | '~' if in_class => out.extend(['\\', c]),
            '$' if !in_class && !is_multiline => out += if exact { r"(?=\n?\z)" } else { r"\z" },
            _ => out.push(c),
        }
    }
    out
}

fn compile(pattern: &str) -> Regex {
    let built = RegexBuilder::new(pattern).backtrack_limit(usize::MAX).build();
    built.unwrap_or_else(|e| panic!("{pattern}: {e}"))
}

impl Re {
    pub fn new(pattern: &'static str) -> Self {
        Self {
            pattern,
            fast: LazyLock::new(Box::new(|| compile(&translate(pattern, false)))),
            exact: LazyLock::new(Box::new(|| compile(&translate(pattern, true)))),
        }
    }

    pub fn as_str(&self) -> &str {
        self.pattern
    }

    fn of(&self, text: &str) -> &Regex {
        if text.is_ascii() && !text.ends_with('\n') { &self.fast } else { &self.exact }
    }

    /// `re.search(pattern, text) is not None`
    pub fn is_match(&self, text: &str) -> bool {
        self.of(text).is_match(text).expect("there is no limit to backtracking")
    }

    /// The range that `re.search` finds.
    pub fn find(&self, text: &str) -> Option<Range<usize>> {
        self.find_from(text, 0)
    }

    pub fn find_from(&self, text: &str, at: usize) -> Option<Range<usize>> {
        self.of(text).find_from_pos(text, at).expect("there is no limit to backtracking").map(|m| m.range())
    }

    /// `re.search(pattern, text)`
    pub fn captures<'t>(&self, text: &'t str) -> Option<Captures<'t>> {
        self.captures_from(text, 0)
    }

    pub fn captures_from<'t>(&self, text: &'t str, at: usize) -> Option<Captures<'t>> {
        self.of(text).captures_from_pos(text, at).expect("there is no limit to backtracking")
    }

    /// `[m.group() for m in re.finditer(pattern, text)]`
    pub fn find_all<'t>(&self, text: &'t str) -> Vec<&'t str> {
        self.of(text).find_iter(text).map(|m| m.expect("there is no limit to backtracking").as_str()).collect()
    }

    /// The matches of `re.finditer`.
    pub fn captures_all<'t>(&self, text: &'t str) -> Vec<Captures<'t>> {
        self.of(text).captures_iter(text).map(|m| m.expect("there is no limit to backtracking")).collect()
    }

    /// `len(re.findall(pattern, text))`
    pub fn count(&self, text: &str) -> usize {
        self.of(text).find_iter(text).count()
    }

    /// `re.sub(pattern, new, text)` with plain text for `new`.
    pub fn sub<'t>(&self, new: &str, text: &'t str) -> Cow<'t, str> {
        self.of(text).replace_all(text, fancy_regex::NoExpand(new))
    }

    /// `re.sub` with a function.
    pub fn sub_with<'t>(&self, text: &'t str, mut new: impl FnMut(&Captures) -> String) -> Cow<'t, str> {
        self.of(text).replace_all(text, |c: &Captures| new(c))
    }

    /// `re.split(pattern, text)` for an expression without groups.
    pub fn split<'t>(&self, text: &'t str) -> Vec<&'t str> {
        self.of(text).split(text).map(|m| m.expect("there is no limit to backtracking")).collect()
    }
}

/// The compiled form of a literal expression, made at first use.
#[macro_export]
macro_rules! re {
    ($pattern:expr) => {{
        static RE: std::sync::LazyLock<$crate::re::Re> = std::sync::LazyLock::new(|| $crate::re::Re::new($pattern));
        &*RE
    }};
}

#[cfg(test)]
mod tests {
    #[test]
    fn python_rules() {
        // CPython 3.12: re.search(r'\b[A-Za-z]+\b', 'm²') is None
        assert!(!re!(r"\b[A-Za-z]+\b").is_match("m²"));
        assert!(re!(r"\b[A-Za-z]+\b").is_match("m 2"));
        assert!(re!(r"^a$").is_match("a\n"));
        assert!(!re!(r"^a$").is_match("a\nb"));
        assert_eq!(re!(r"\w+").find_all("x½_é ·y"), ["x½_é", "y"]);
        assert_eq!(re!(r"[^\s()[\]{}]+").find_all("a (b) [c]{d}"), ["a", "b", "c", "d"]);
        assert_eq!(re!(r"\s+").sub(" ", "a\u{1c} \u{a0}b"), "a b");
        assert_eq!(re!(r"\d").count("1٣²"), 2);
    }
}

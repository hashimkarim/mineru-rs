//! How two lines of text become one.

pub use blocks::text::{boundary, ends_with_hyphen};

/// Lines of a paragraph, with their text as it comes from the file, as one.
pub fn raw_lines<'a>(texts: impl IntoIterator<Item = &'a str>) -> String {
    let texts: Vec<String> = texts.into_iter().map(crate::lines::normalize_run).collect();
    blocks::text::lines(texts.iter().map(String::as_str))
}

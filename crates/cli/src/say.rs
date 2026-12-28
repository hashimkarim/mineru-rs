//! Texts for people, in English or Chinese: the port of `utils/i18n.py`.

use std::collections::HashMap;
use std::sync::LazyLock;

/// The language of the first variable that asks for one.
fn is_chinese(variable: impl Fn(&str) -> Option<String>) -> bool {
    for name in ["MINERU_LANG", "LC_ALL", "LC_MESSAGES", "LANG"] {
        let text = variable(name).unwrap_or_default();
        let text = text.trim().split('@').next().unwrap_or_default();
        let (language, encoding) = text.split_once('.').unwrap_or((text, ""));
        match language.trim().to_lowercase().as_str() {
            "" => {}
            // `C.UTF-8` is set for the encoding alone.
            "c" | "posix" if !encoding.is_empty() => {}
            language => return language.starts_with("zh"),
        }
    }
    false
}

/// The Chinese texts, if they are wanted.
static CHINESE: LazyLock<Option<HashMap<String, String>>> = LazyLock::new(|| {
    is_chinese(|name| std::env::var(name).ok())
        .then(|| serde_json::from_str(include_str!("../assets/zh.json")).expect("the table is right"))
});

/// A text in the language of the user, with values in the place of their
/// names in braces.
pub fn told(text: &str, values: &[(&str, &str)]) -> String {
    let text = CHINESE.as_ref().and_then(|table| table.get(text)).map_or(text, String::as_str);
    fill(text, values)
}

fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some((before, after)) = rest.split_once('{') {
        out += before;
        let value = after.split_once('}').and_then(|(name, after)| {
            let value = values.iter().find(|value| value.0 == name)?;
            Some((value.1, after))
        });
        (out, rest) = match value {
            Some((value, after)) => (out + value, after),
            None => (out + "{", after),
        };
    }
    out + rest
}

/// `say!("Written to {path}", path)`
macro_rules! say {
    ($text:expr $(, $name:ident $(= $value:expr)?)* $(,)?) => {
        $crate::say::told($text, &[$((stringify!($name), &$crate::say::say!(@value $name $(= $value)?).to_string())),*])
    };
    (@value $name:ident) => { $name };
    (@value $name:ident = $value:expr) => { $value };
}
pub(crate) use say;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn languages() {
        let is_chinese = |values: &[(&str, &str)]| {
            super::is_chinese(|name| values.iter().find(|value| value.0 == name).map(|value| value.1.to_string()))
        };
        assert!(is_chinese(&[("LANG", "zh_CN.UTF-8")]) && is_chinese(&[("MINERU_LANG", "zh"), ("LC_ALL", "en_US")]));
        assert!(is_chinese(&[("LC_ALL", "C.UTF-8"), ("LANG", "zh_TW")]));
        assert!(!is_chinese(&[("LC_ALL", "C"), ("LANG", "zh_TW")]) && !is_chinese(&[]));
    }

    #[test]
    fn values_in_texts() {
        assert_eq!(fill("{a} and {b} {c}", &[("a", "{b}"), ("b", "2")]), "{b} and 2 {c}");
    }
}

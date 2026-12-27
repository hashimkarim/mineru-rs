//! Keeps text from being read as Markdown: the port of
//! `render/_internal/markdown/escaping.py`.

use pyext::re;

/// `reference` as it reads, if a browser would take it for a character.
pub fn entity(reference: &str) -> String {
    let name = &reference[1..];
    if name.starts_with('#') || soup::html5(name).is_some() || soup::unescape(reference) != reference {
        return format!("&amp;{name}");
    }
    reference.to_string()
}

pub fn entities(text: &str) -> String {
    if !text.contains('&') {
        return text.to_string();
    }
    re!(r"&([A-Za-z][A-Za-z0-9]*;|#[0-9]+;|#[xX][0-9A-Fa-f]+;)").sub_with(text, |m| entity(&m[0])).into_owned()
}

/// The signs that would start a style, code or formula.
pub fn signs(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut is_escaped = false;
    for c in text.chars() {
        if matches!(c, '*' | '_' | '`' | '~' | '$') && !is_escaped {
            out.push('\\');
        }
        is_escaped = c == '\\' && !is_escaped;
        out.push(c);
    }
    out
}

/// A paragraph that begins like a heading or a list item.
pub fn start(text: String) -> String {
    match re!(r"^[ \t]{0,3}(#{1,6}|[+-])(?=[ \t])").captures(&text).and_then(|m| m.get(1)) {
        Some(marker) => format!("{}\\{}", &text[..marker.start()], &text[marker.start()..]),
        None => text,
    }
}

/// A line of only `_` or only `-`, which would be a rule.
pub fn rule(text: String) -> String {
    let is_rule = !text.is_empty() && (text.chars().all(|c| c == '_') || text.chars().all(|c| c == '-'));
    if is_rule { format!("\\{text}") } else { text }
}

/// An address inside a Markdown link.
pub fn address(url: &str) -> String {
    url.replace('\\', "%5C").replace(' ', "%20").replace('(', "%28").replace(')', "%29")
}

/// Code between backticks.
pub fn code(content: &str) -> String {
    let content = content.replace("\r\n", " ").replace(['\r', '\n'], " ");
    let fence = "`".repeat(longest_ticks(&content) + 1);
    let space = if content.starts_with(['`', ' ']) || content.ends_with(['`', ' ']) { " " } else { "" };
    format!("{fence}{space}{content}{space}{fence}")
}

/// A block of code, or of text that must stay as it is.
pub fn fenced(content: &str, language: &str) -> String {
    let fence = "`".repeat((longest_ticks(content) + 1).max(3));
    let end = if content.ends_with('\n') { "" } else { "\n" };
    format!("{fence}{language}\n{content}{end}{fence}")
}

fn longest_ticks(text: &str) -> usize {
    text.split(|c| c != '`').map(str::len).max().unwrap_or(0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_stays_text() {
        assert_eq!(signs(r"a*b \* \\* $"), r"a\*b \* \\\* \$");
        assert_eq!(entities("&amp; &nope; &#12; &x &copyx;"), "&amp;amp; &nope; &amp;#12; &x &amp;copyx;");
        assert_eq!(start("  - a".into()), "  \\- a");
        assert_eq!(start("#a".into()), "#a");
        assert_eq!(rule("__".into()), "\\__");
        assert_eq!(rule("_-".into()), "_-");
        assert_eq!(code("a`b`"), "`` a`b` ``");
        assert_eq!(fenced("a", "txt"), "```txt\na\n```");
    }
}

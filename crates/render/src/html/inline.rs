//! The pieces of a line of text: the port of `html/inline.py`.

use std::collections::HashMap;
use std::net::IpAddr;

use blocks::span::{Span, Styles};
use fancy::Captures;
use pyext::re::{self as fancy, Re};
use pyext::url::Url;
use pyext::{html_escape, html_escape_text, re};

use super::sanitize;

/// What to do with the text besides its styles.
#[derive(Clone, Copy)]
pub struct Look<'a> {
    /// The `id` of each name; without them all links into the document stay.
    pub ids: Option<&'a HashMap<String, String>>,
    /// Makes links of addresses in the text.
    pub has_links: bool,
    /// A space between formulas that stand side by side.
    pub parts_formulas: bool,
    pub keeps_lines: bool,
}

impl Default for Look<'_> {
    fn default() -> Self {
        Self { ids: None, has_links: true, parts_formulas: false, keeps_lines: false }
    }
}

pub fn render(spans: &[Span], look: Look) -> String {
    let mut out = String::new();
    let mut was_formula = false;
    for span in spans {
        let written = one(span, look);
        if written.is_empty() {
            continue;
        }
        let is_formula = matches!(span, Span::Equation { .. });
        if look.parts_formulas && was_formula && is_formula {
            out.push(' ');
        }
        out += &written;
        was_formula = is_formula;
    }
    out
}

pub fn formula(latex: &str, is_block: bool) -> String {
    let latex = pyext::strip(latex);
    if latex.is_empty() {
        return String::new();
    }
    let source = html_escape(&clean(latex));
    let text = escape(&without_end(latex, if is_block { ']' } else { ')' }));
    let (tag, look) = if is_block { ("div", "block") } else { ("span", "inline") };
    let text = if is_block { format!("\\[\n{text}\n\\]") } else { format!("\\({text}\\)") };
    format!(
        "<{tag} class=\"docvortex-math docvortex-math--{look}\" data-block-type=\"equation\" \
         data-formula-display=\"{look}\" data-docvortex-latex=\"{source}\">{text}</{tag}>"
    )
}

/// Keeps the sign that ends a formula out of the formula.
fn without_end(latex: &str, end: char) -> String {
    let signs = if end == ']' { re!(r"(\\+)\]") } else { re!(r"(\\+)\)") };
    let change = |found: &Captures| {
        let count = found[1].len();
        if count.is_multiple_of(2) {
            return found[0].to_string();
        }
        format!("{}\\mathclose{{{end}}}", "\\".repeat(count - 1))
    };
    signs.sub_with(latex, change).into_owned()
}

fn one(span: &Span, look: Look) -> String {
    match span {
        Span::Text { content, styles } => {
            let text = tags(text(content, look), *styles);
            let needs_space = content != content.trim_matches([' ', '\t', '\n'])
                || content.contains("  ")
                || content.contains(['\t', '\n']);
            if !styles.is_empty() && needs_space {
                return format!("<span class=\"docvortex-preserve-whitespace\">{text}</span>");
            }
            text
        }
        Span::Code { content } => format!("<code>{}</code>", escape(content)),
        Span::Equation { content } => formula(content, false),
        Span::Link { url, content } => {
            let content = render(content, Look { ids: None, has_links: false, parts_formulas: false, ..look });
            let Some(mut url) = sanitize::link(url).filter(|url| url != ".") else { return content };
            if let (Some(name), Some(ids)) = (url.strip_prefix('#'), look.ids) {
                let Some(id) = ids.get(pyext::strip(&pyext::unquote(name))) else { return content };
                url = format!("#{}", quote(id));
            }
            format!("<a href=\"{}\" rel=\"noopener noreferrer\">{content}</a>", html_escape(&url))
        }
    }
}

/// For use after `#`.
pub fn quote(id: &str) -> String {
    pyext::quote(id.as_bytes()).replace('/', "%2F")
}

fn tags(mut text: String, styles: Styles) -> String {
    if text.is_empty() {
        return text;
    }
    let place = if styles.has(Styles::SUPERSCRIPT) { (Styles::SUPERSCRIPT, "sup") } else { (Styles::SUBSCRIPT, "sub") };
    let names = [
        place,
        (Styles::UNDERLINE, "u"),
        (Styles::BOLD, "strong"),
        (Styles::ITALIC, "em"),
        (Styles::STRIKETHROUGH, "s"),
    ];
    for (_, tag) in names.into_iter().filter(|(style, _)| styles.has(*style)) {
        text = format!("<{tag}>{text}</{tag}>");
    }
    if styles.has(Styles::EMPHASIS) {
        text = format!("<span class=\"docvortex-text-emphasis\">{text}</span>");
    }
    text
}

fn clean(text: &str) -> String {
    super::visible(&text.replace("\r\n", "\n").replace('\r', "\n"))
}

fn escape(text: &str) -> String {
    html_escape_text(&clean(text))
}

fn with_breaks(text: &str, look: Look) -> String {
    let text = escape(text);
    if look.keeps_lines { text } else { text.replace('\n', "<br>\n") }
}

macro_rules! domain {
    () => {
        r"(?:[A-Za-z0-9](?:[A-Za-z0-9-]{0,61}[A-Za-z0-9])?\.){1,10}(?:[A-Za-z]{2,63}|xn--[A-Za-z0-9-]{2,59})"
    };
}
macro_rules! tail {
    () => {
        r"(?::\d{1,5})?(?:[/?#](?:(?!https?://)[A-Za-z0-9._~:/?#\[\]@!$&()*+,;=%-])*)?"
    };
}

/// Addresses: 1 of mail, 2 with a scheme, 3 with `www.`, 4 others.
fn addresses() -> &'static Re {
    re!(concat!(
        r"(?i)(?:((?<![A-Za-z0-9._%+@-])[A-Za-z0-9!#$%&'*+/=?^_{|}~-]",
        r"(?:[A-Za-z0-9.!#$%&'*+/=?^_{|}~-]{0,62}[A-Za-z0-9!#$%&'*+/=?^_{|}~-])?@",
        domain!(),
        r")|(https?://(?:",
        domain!(),
        r"|localhost|(?:\d{1,3}\.){3}\d{1,3}|\[[0-9A-Fa-f:.]+\])",
        tail!(),
        r")|((?<![A-Za-z0-9._%+@-])www\.",
        domain!(),
        tail!(),
        r")|((?<![A-Za-z0-9._%+@-])",
        domain!(),
        tail!(),
        "))"
    ))
}

fn text(content: &str, look: Look) -> String {
    // Each address has one of these.
    if !look.has_links || !content.contains(['.', ':', '@']) {
        return with_breaks(content, look);
    }
    let mut out = String::new();
    let mut at = 0;
    for found in addresses().captures_all(content) {
        let whole = found.get(0).expect("there is a match");
        let shown = without_end_signs(whole.as_str());
        if shown.is_empty() || is_part(content, &found, shown) {
            continue;
        }
        let Some(target) = target(&found, shown) else { continue };
        out += &with_breaks(&content[at..whole.start()], look);
        let label = with_breaks(shown, look);
        out += &format!("<a href=\"{}\" rel=\"noopener noreferrer\">{label}</a>", html_escape(&target));
        at = whole.start() + shown.len();
    }
    out + &with_breaks(&content[at..], look)
}

/// Without marks after an address that belong to the sentence.
fn without_end_signs(address: &str) -> &str {
    let mut out = address.trim_end_matches(['.', ',', ';', ':', '!', '?', '，', '。', '；', '：', '！', '？', '、']);
    while let Some(close) = out.chars().next_back() {
        let open = match close {
            ')' => '(',
            ']' => '[',
            '}' => '{',
            '）' => '（',
            '】' => '【',
            '》' => '《',
            _ => break,
        };
        if out.matches(close).count() <= out.matches(open).count() {
            break;
        }
        out = &out[..out.len() - close.len_utf8()];
    }
    out
}

/// Whether what looks like an address is part of something else.
fn is_part(content: &str, found: &Captures, shown: &str) -> bool {
    if found.get(2).is_some() {
        return false;
    }
    let before = &content[..found.get(0).map_or(0, |m| m.start())];
    let start = before.char_indices().rev().nth(31).map_or(0, |(at, _)| at);
    if re!(r"[A-Za-z][A-Za-z0-9+.-]*:[^\s]*$").is_match(&before[start..]) {
        return true;
    }
    if found.get(1).is_some() {
        return false;
    }
    let host = shown.split(['/', '?', '#', ':']).next().unwrap_or_default();
    before.ends_with(['/', '\\']) || host.parse::<IpAddr>().is_ok()
}

/// Endings that are more likely an address than the name of a file.
const ENDINGS: &[&str] = &[
    "ai", "app", "au", "biz", "br", "ca", "cloud", "cn", "com", "de", "dev", "edu", "eu", "fr", "gov", "hk", "in",
    "info", "io", "jp", "kr", "net", "nl", "nz", "online", "org", "ru", "sg", "shop", "site", "store", "tech", "tw",
    "uk", "xyz",
];

fn target(found: &Captures, shown: &str) -> Option<String> {
    let address = if found.get(1).is_some() {
        if shown.rsplit_once('@').is_some_and(|(name, _)| name.contains("..")) {
            return None;
        }
        format!("mailto:{shown}")
    } else if found.get(2).is_some() {
        shown.to_string()
    } else {
        if found.get(4).is_some() {
            let place = shown.split(['/', '?', '#']).next().unwrap_or_default();
            let host = place.rsplit_once(':').map_or(place, |(host, _)| host);
            let ending = host.rsplit('.').next().unwrap_or_default().to_lowercase();
            if !ENDINGS.contains(&ending.as_str()) {
                return None;
            }
        }
        format!("https://{shown}")
    };
    let url = Url::split(&address).filter(Url::is_port_valid)?;
    if re!(r"^\d+(?:\.\d+){3}\Z").is_match(url.host()) && url.host().parse::<IpAddr>().is_err() {
        return None;
    }
    sanitize::link(&address)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plain(text: &str) -> String {
        render(&[Span::text(text)], Look::default())
    }

    #[test]
    fn addresses_become_links() {
        let link = |target: &str, text: &str| format!("<a href=\"{target}\" rel=\"noopener noreferrer\">{text}</a>");
        assert_eq!(plain("see www.a.org/b."), format!("see {}.", link("https://www.a.org/b", "www.a.org/b")));
        assert_eq!(plain("(a.b@c.com)"), format!("({})", link("mailto:a.b@c.com", "a.b@c.com")));
        assert_eq!(plain("http://1.2.3.4:80/(x)"), link("http://1.2.3.4:80/%28x%29", "http://1.2.3.4:80/(x)"));
        for text in ["main.rs", "a..b@c.com", "ftp://x.com", "http://1.2.3.400/", "/x.com", "http://a.org:99999"] {
            assert_eq!(plain(text), text);
        }
    }

    #[test]
    fn formulas_cannot_end_early() {
        let html = formula(r"a\) \\) <", false);
        assert!(html.ends_with(r">\(a\mathclose{)} \\) &lt;\)</span>"), "{html}");
    }

    #[test]
    fn styles_nest() {
        let span = Span::Text { content: "a ".into(), styles: Styles::BOLD.with(Styles::SUPERSCRIPT) };
        let expected = "<span class=\"docvortex-preserve-whitespace\"><strong><sup>a </sup></strong></span>";
        assert_eq!(render(&[span], Look::default()), expected);
    }
}

//! The pieces of a line of text: the port of
//! `render/_internal/markdown/inline.py`.

use blocks::span::{Span, Styles};
use pyext::re;

use super::escape;
use crate::Delimiters;

/// The signs for looks that Markdown itself has.
fn wrapper(styles: Styles) -> Option<&'static str> {
    const BOTH: Styles = Styles::BOLD.with(Styles::ITALIC);
    match styles {
        Styles::BOLD => Some("**"),
        Styles::ITALIC => Some("*"),
        Styles::STRIKETHROUGH => Some("~~"),
        BOTH => Some("***"),
        _ => None,
    }
}

pub fn needs_html(styles: Styles) -> bool {
    !styles.is_empty() && wrapper(styles).is_none()
}

pub fn render(spans: &[Span], delimiters: &Delimiters) -> String {
    spans.iter().map(|span| one(span, delimiters)).collect()
}

fn formula(latex: &str, delimiters: &Delimiters) -> String {
    let [left, right] = &delimiters.inline;
    format!("{left}{latex}{right}")
}

fn one(span: &Span, delimiters: &Delimiters) -> String {
    match span {
        Span::Text { content, styles } => styled(&plain(content), content, *styles),
        Span::Code { content } => escape::code(content),
        Span::Equation { content } => formula(content, delimiters),
        Span::Link { url, content } => {
            let is_html = content.iter().any(|s| matches!(s, Span::Text { styles, .. } if needs_html(*styles)));
            link(&render(content, delimiters), url, is_html)
        }
    }
}

/// The same where the text around it is HTML.
pub fn render_html(spans: &[Span], delimiters: &Delimiters) -> String {
    let one = |span: &Span| match span {
        Span::Text { content, styles } => tags(pyext::html_escape_text(content), *styles),
        Span::Code { content } => format!("<code>{}</code>", pyext::html_escape_text(content)),
        Span::Equation { content } => pyext::html_escape_text(&formula(content, delimiters)),
        Span::Link { url, content } => link(&render_html(content, delimiters), url, true),
    };
    spans.iter().map(one).collect()
}

/// Escapes text, and what looks like HTML as a whole.
fn plain(text: &str) -> String {
    let tag = re!(r"</?[A-Za-z][^<>\n]*>|<!--.*?-->|<![A-Za-z][^<>\n]*>|<\?[^<>\n]*\?>");
    let escape = |text: &str| escape::entities(&escape::signs(text));
    let mut out = String::with_capacity(text.len() + 8);
    let mut at = 0;
    while let Some(found) = tag.find_from(text, at) {
        out += &escape(&text[at..found.start]);
        out += &pyext::html_escape_text(&text[found.clone()]);
        at = found.end;
    }
    out + &escape(&text[at..])
}

fn styled(content: &str, plain: &str, styles: Styles) -> String {
    if content.is_empty() || styles.is_empty() {
        return content.to_string();
    }
    if let Some(shown) = visible_ends(content, plain, styles) {
        return shown;
    }
    let marks_space = [Styles::UNDERLINE, Styles::STRIKETHROUGH, Styles::EMPHASIS].iter().any(|s| styles.has(*s));
    if pyext::strip(plain).is_empty() && marks_space {
        return tags(visible_space(plain), styles);
    }
    wrap(content, styles, false)
}

/// Underlined and struck spaces at the ends as `_` and `-`, because they
/// would not show.
fn visible_ends(content: &str, plain: &str, styles: Styles) -> Option<String> {
    let (own, mark) = if styles.has(Styles::UNDERLINE) {
        (Styles::UNDERLINE, "_")
    } else if styles.has(Styles::STRIKETHROUGH) {
        (Styles::STRIKETHROUGH, "-")
    } else {
        return None;
    };
    let is_html = needs_html(styles);
    if plain.bytes().all(|b| b == b' ') {
        return Some(wrap(&mark.repeat(plain.len()), styles.without(own), is_html));
    }
    let before = plain.len() - plain.trim_start_matches(' ').len();
    let after = plain.len() - plain.trim_end_matches(' ').len();
    if before + after == 0 {
        return None;
    }
    let core = content.strip_prefix(&" ".repeat(before))?.strip_suffix(&" ".repeat(after))?;
    Some(wrap(&format!("{}{core}{}", mark.repeat(before), mark.repeat(after)), styles, is_html))
}

/// White space that shows its look, with tabs up to every fourth column.
fn visible_space(text: &str) -> String {
    let mut out = String::new();
    let mut column = 0;
    for c in text.chars() {
        let width = match c {
            '\n' => {
                out += "<br>";
                column = 0;
                continue;
            }
            '\t' => 4 - column % 4,
            _ => 1,
        };
        out += &"&nbsp;".repeat(width);
        column = if c == '\r' { 0 } else { column + width };
    }
    out
}

/// Puts the signs or tags of a look around the text, inside its spaces.
pub fn wrap(content: &str, styles: Styles, is_html: bool) -> String {
    let core = content.trim_matches([' ', '\t']);
    if core.is_empty() || styles.is_empty() {
        return content.to_string();
    }
    let start = content.len() - content.trim_start_matches([' ', '\t']).len();
    let (before, after) = (&content[..start], &content[start + core.len()..]);
    match wrapper(styles) {
        Some(sign) if !is_html => format!("{before}{sign}{core}{sign}{after}"),
        _ => format!("{before}{}{after}", tags(core.to_string(), styles)),
    }
}

pub fn tags(mut content: String, styles: Styles) -> String {
    let raised = if styles.has(Styles::SUPERSCRIPT) { Styles::SUPERSCRIPT } else { Styles::SUBSCRIPT };
    const DOTS: &str = r#"span style="text-emphasis: dot; text-emphasis-position: under;""#;
    for (style, tag) in [
        (raised, if raised == Styles::SUPERSCRIPT { "sup" } else { "sub" }),
        (Styles::UNDERLINE, "u"),
        (Styles::BOLD, "strong"),
        (Styles::ITALIC, "em"),
        (Styles::STRIKETHROUGH, "s"),
        (Styles::EMPHASIS, DOTS),
    ] {
        if styles.has(style) {
            let name = tag.split(' ').next().unwrap_or(tag);
            content = format!("<{tag}>{content}</{name}>");
        }
    }
    content
}

fn link(label: &str, url: &str, is_html: bool) -> String {
    if label.is_empty() || url.is_empty() || url == "." {
        return label.to_string();
    }
    if is_html {
        return format!("<a href=\"{}\">{label}</a>", pyext::html_escape(url));
    }
    format!("[{}]({})", escape_label(label), escape::address(url))
}

/// A link to a name in the document.
pub fn link_inside(label: &str, anchor: &str) -> String {
    let anchor = anchor.replace(' ', "%20").replace('(', "%28").replace(')', "%29");
    format!("[{}](#{anchor})", escape_label(label))
}

fn escape_label(label: &str) -> String {
    let mut out = String::with_capacity(label.len());
    for c in label.chars() {
        if matches!(c, '[' | ']') && !out.ends_with('\\') {
            out.push('\\');
        }
        out.push(c);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn looks() {
        let text =
            |content: &str, styles| render(&[Span::Text { content: content.into(), styles }], &Delimiters::default());
        assert_eq!(text(" a*b ", Styles::BOLD), r" **a\*b** ");
        assert_eq!(text("  ", Styles::UNDERLINE), "__");
        assert_eq!(text(" a", Styles::UNDERLINE), "<u>_a</u>");
        assert_eq!(text("\t", Styles::EMPHASIS.with(Styles::BOLD)).matches("&nbsp;").count(), 4);
        assert_eq!(text("2", Styles::SUPERSCRIPT.with(Styles::BOLD)), "<strong><sup>2</sup></strong>");
        assert_eq!(text("<b>&amp;", Styles::NONE), "&lt;b&gt;&amp;amp;");
    }

    #[test]
    fn links() {
        let link = |styles| Span::Link {
            url: "http://a (b)".into(),
            content: vec![Span::Text { content: "[x]".into(), styles }],
        };
        let show = |styles| render(&[link(styles)], &Delimiters::default());
        assert_eq!(show(Styles::NONE), r"[\[x\]](http://a%20%28b%29)");
        assert_eq!(show(Styles::UNDERLINE), r#"<a href="http://a (b)"><u>[x]</u></a>"#);
    }
}

//! The pieces of a line of text: plain or styled text, formulas, code, links.

use serde::ser::SerializeSeq;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

/// How a piece of text looks, as a set.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Styles(u8);

impl Styles {
    pub const NONE: Self = Self(0);
    pub const BOLD: Self = Self(1);
    pub const ITALIC: Self = Self(2);
    pub const UNDERLINE: Self = Self(4);
    pub const EMPHASIS: Self = Self(8);
    pub const STRIKETHROUGH: Self = Self(16);
    pub const SUPERSCRIPT: Self = Self(32);
    pub const SUBSCRIPT: Self = Self(64);

    /// In the order in which they are written.
    pub const ALL: [(Self, &'static str); 7] = [
        (Self::BOLD, "bold"),
        (Self::ITALIC, "italic"),
        (Self::UNDERLINE, "underline"),
        (Self::EMPHASIS, "emphasis"),
        (Self::STRIKETHROUGH, "strikethrough"),
        (Self::SUPERSCRIPT, "superscript"),
        (Self::SUBSCRIPT, "subscript"),
    ];

    /// The set as a number, and back.
    pub const fn bits(self) -> u8 {
        self.0
    }

    pub const fn from_bits(bits: u8) -> Self {
        Self(bits)
    }

    pub const fn with(self, other: Self) -> Self {
        Self(self.0 | other.0)
    }

    pub const fn without(self, other: Self) -> Self {
        Self(self.0 & !other.0)
    }

    pub const fn and(self, other: Self) -> Self {
        Self(self.0 & other.0)
    }

    pub const fn has(self, all: Self) -> bool {
        self.0 & all.0 == all.0
    }

    pub const fn is_empty(&self) -> bool {
        self.0 == 0
    }

    pub fn names(self) -> impl Iterator<Item = &'static str> {
        Self::ALL.into_iter().filter(move |(style, _)| self.has(*style)).map(|(_, name)| name)
    }

    pub fn named(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|(_, n)| *n == name).map(|(style, _)| style)
    }
}

impl Serialize for Styles {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut list = serializer.serialize_seq(None)?;
        self.names().try_for_each(|name| list.serialize_element(name))?;
        list.end()
    }
}

impl<'de> Deserialize<'de> for Styles {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        Vec::<String>::deserialize(deserializer)?.iter().try_fold(Self::NONE, |all, name| {
            Self::named(name).map(|s| all.with(s)).ok_or_else(|| serde::de::Error::custom("an unknown style"))
        })
    }
}

/// A piece of text. Links do not stand in links.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Span {
    #[serde(rename = "text")]
    Text {
        content: String,
        #[serde(default, skip_serializing_if = "Styles::is_empty")]
        styles: Styles,
    },
    #[serde(rename = "equation_inline")]
    Equation { content: String },
    #[serde(rename = "code_inline")]
    Code { content: String },
    #[serde(rename = "hyperlink")]
    Link { url: String, content: Vec<Span> },
}

impl Span {
    pub fn text(content: impl Into<String>) -> Self {
        Self::Text { content: content.into(), styles: Styles::NONE }
    }

    fn collect_plain(&self, out: &mut String) {
        match self {
            Self::Text { content, .. } | Self::Equation { content } | Self::Code { content } => out.push_str(content),
            Self::Link { content, .. } => content.iter().for_each(|span| span.collect_plain(out)),
        }
    }
}

/// The text of the pieces without their styles.
pub fn plain(spans: &[Span]) -> String {
    let mut out = String::new();
    spans.iter().for_each(|span| span.collect_plain(&mut out));
    out
}

/// Adds text, to the last piece if that looks the same.
pub fn push_text(out: &mut Vec<Span>, text: &str, look: Styles) {
    if text.is_empty() {
        return;
    }
    match out.last_mut() {
        Some(Span::Text { content, styles }) if *styles == look => content.push_str(text),
        _ => out.push(Span::Text { content: text.to_string(), styles: look }),
    }
}

/// Adds a formula, unless it is blank.
pub fn push_equation(out: &mut Vec<Span>, latex: &str) {
    let content = pyext::strip(latex);
    if !content.is_empty() {
        out.push(Span::Equation { content: content.to_string() });
    }
}

pub fn extend(out: &mut Vec<Span>, spans: Vec<Span>) {
    for span in spans {
        match span {
            Span::Text { content, styles } => push_text(out, &content, styles),
            other => out.push(other),
        }
    }
}

/// Adds a link, or just its text if it leads nowhere.
pub fn push_link(out: &mut Vec<Span>, mut content: Vec<Span>, url: &str) {
    let url = pyext::strip(url);
    if url.is_empty() {
        return extend(out, content);
    }
    content.retain(|span| !matches!(span, Span::Link { .. }));
    if !content.is_empty() {
        out.push(Span::Link { url: url.to_string(), content });
    }
}

/// Joins neighbours that look the same or lead to the same place.
pub fn normalize(spans: Vec<Span>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::with_capacity(spans.len());
    for span in spans {
        match span {
            Span::Text { content, styles } => match out.last_mut() {
                Some(Span::Text { content: last, styles: look }) if *look == styles => last.push_str(&content),
                _ => out.push(Span::Text { content, styles }),
            },
            Span::Link { url, content } => {
                let mut content = normalize(content);
                content.retain(|span| !matches!(span, Span::Link { .. }));
                if content.is_empty() {
                    continue;
                }
                match out.last_mut() {
                    Some(Span::Link { url: last, content: all }) if *last == url => {
                        all.append(&mut content);
                        *all = normalize(std::mem::take(all));
                    }
                    _ => out.push(Span::Link { url, content }),
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// Changes the text outside formulas and code; text that becomes empty goes.
pub fn map_text(spans: Vec<Span>, change: &dyn Fn(&str) -> String) -> Vec<Span> {
    let mut out = Vec::with_capacity(spans.len());
    for span in normalize(spans) {
        match span {
            Span::Text { content, styles } => {
                let content = change(&content);
                if !content.is_empty() {
                    out.push(Span::Text { content, styles });
                }
            }
            Span::Link { url, content } => {
                let content = map_text(content, change);
                if !content.is_empty() {
                    out.push(Span::Link { url, content });
                }
            }
            other => out.push(other),
        }
    }
    normalize(out)
}

/// The characters from `start` to `end` of the text.
pub fn slice(spans: &[Span], start: usize, end: usize) -> Vec<Span> {
    let mut out = Vec::new();
    let mut at = 0;
    for span in normalize(spans.to_vec()) {
        let text = plain(std::slice::from_ref(&span));
        let length = text.chars().count();
        let (from, to) = (start.clamp(at, at + length) - at, end.clamp(at, at + length) - at);
        at += length;
        if from >= to {
            continue;
        }
        let part = pyext::slice(&text, from, to).to_string();
        match span {
            Span::Text { styles, .. } => out.push(Span::Text { content: part, styles }),
            Span::Equation { .. } if pyext::strip(&part).is_empty() => {}
            Span::Equation { .. } => out.push(Span::Equation { content: part }),
            Span::Code { .. } => out.push(Span::Code { content: part }),
            Span::Link { url, content } => {
                let content = slice(&content, from, to);
                if !content.is_empty() {
                    out.push(Span::Link { url, content });
                }
            }
        }
    }
    normalize(out)
}

/// Without spaces around the text.
pub fn strip(spans: &[Span]) -> Vec<Span> {
    let text = plain(spans);
    let start = pyext::len(&text) - pyext::len(pyext::lstrip(&text));
    slice(spans, start, pyext::len(pyext::rstrip(&text)))
}

/// The text at the start or end, unless a formula or code stands there.
fn edge_text(spans: &mut [Span], from_end: bool) -> Option<&mut String> {
    let shows = |span: &Span| !plain(std::slice::from_ref(span)).is_empty();
    let at = if from_end { spans.iter().rposition(shows) } else { spans.iter().position(shows) }?;
    match &mut spans[at] {
        Span::Text { content, .. } => Some(content),
        Span::Link { content, .. } => edge_text(content, from_end),
        _ => None,
    }
}

fn drop_empty(spans: &mut Vec<Span>) {
    spans.retain_mut(|span| match span {
        Span::Text { content, .. } => !content.is_empty(),
        Span::Link { content, .. } => {
            drop_empty(content);
            !content.is_empty()
        }
        _ => true,
    });
}

/// Paragraphs that go on in each other as one.
pub fn join<'a>(parts: impl IntoIterator<Item = &'a [Span]>) -> Vec<Span> {
    let mut out: Vec<Span> = Vec::new();
    for part in parts {
        let mut next = normalize(part.to_vec());
        drop_empty(&mut next);
        if next.is_empty() {
            continue;
        }
        let tail = out.len().saturating_sub(2);
        let (before, after) = (plain(&out), plain(&next));
        let (before, after) = (pyext::rstrip(&before), pyext::lstrip(&after));
        if !before.is_empty() && !after.is_empty() {
            let (kept, separator) = crate::text::boundary(before, after);
            if let Some(last) = edge_text(&mut out, true) {
                last.truncate(pyext::rstrip(last).len());
                let hyphen = &before[kept.len()..];
                if !hyphen.is_empty() && last.ends_with(hyphen) {
                    last.truncate(last.len() - hyphen.len());
                }
            }
            if let Some(first) = edge_text(&mut next, false) {
                *first = pyext::lstrip(first).to_string();
            }
            if !separator.is_empty() {
                out.push(Span::text(separator));
            }
        }
        out.extend(next);
        let mut end = out.split_off(tail);
        drop_empty(&mut end);
        out.extend(normalize(end));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn neighbours_join() {
        let link = |text: &str| Span::Link { url: "a".into(), content: vec![Span::text(text)] };
        let spans =
            vec![Span::text("a"), Span::text("b"), link("c"), link("d"), Span::Equation { content: "x".into() }];
        let joined = normalize(spans);
        assert_eq!(joined, [Span::text("ab"), link("cd"), Span::Equation { content: "x".into() }]);
        assert_eq!(plain(&joined), "abcdx");
    }

    #[test]
    fn parts_of_text() {
        let link = Span::Link { url: "a".into(), content: vec![Span::text("cde")] };
        let spans = [Span::text("ab"), link];
        assert_eq!(plain(&slice(&spans, 1, 4)), "bcd");
        assert_eq!(
            plain(&join([&[Span::text("exam- ")][..], &[Span::text(" ple")], &[Span::text("two")]])),
            "example two"
        );
    }

    #[test]
    fn written_as_python_writes_it() {
        let span = Span::Text { content: "a".into(), styles: Styles::SUBSCRIPT.with(Styles::BOLD) };
        let json = r#"{"type":"text","content":"a","styles":["bold","subscript"]}"#;
        assert_eq!(serde_json::to_string(&span).unwrap(), json);
        assert_eq!(serde_json::from_str::<Span>(json).unwrap(), span);
        assert_eq!(serde_json::to_string(&Span::text("a")).unwrap(), r#"{"type":"text","content":"a"}"#);
    }
}

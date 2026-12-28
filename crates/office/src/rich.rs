//! Text with styles and links, as spans or as HTML: the port of
//! `rich_text.py`.

use blocks::span::{Span, Styles, extend, normalize, push_link, push_text};
use pyext::url::{Local, OFFICE_LINK_SCHEMES, safe_link};

/// Text that looks the same and leads to the same place.
#[derive(Clone, Debug, PartialEq)]
pub struct Segment {
    pub text: String,
    pub styles: Styles,
    pub link: Option<String>,
}

/// The styles that show on spaces too.
pub const VISIBLE: Styles = Styles::UNDERLINE.with(Styles::EMPHASIS).with(Styles::STRIKETHROUGH);

pub fn is_blank(text: &str) -> bool {
    pyext::strip(text).is_empty()
}

/// The address, if a document may lead there.
pub fn link(address: &str) -> Option<String> {
    safe_link(address, OFFICE_LINK_SCHEMES, Local::BELOW)
}

impl Segment {
    fn shows_spaces(&self) -> bool {
        !self.styles.and(VISIBLE).is_empty()
    }
}

/// Drops the plain spaces at both ends of a paragraph.
fn trim(mut segments: Vec<Segment>) -> Vec<Segment> {
    let shows = |segment: &Segment| !is_blank(&segment.text) || segment.shows_spaces();
    let Some(first) = segments.iter().position(shows) else { return Vec::new() };
    segments.drain(..first);
    segments.truncate(segments.iter().rposition(shows).map_or(0, |last| last + 1));
    if let Some(first) = segments.first_mut().filter(|segment| !segment.shows_spaces()) {
        first.text = pyext::lstrip(&first.text).to_string();
    }
    if let Some(last) = segments.last_mut().filter(|segment| !segment.shows_spaces()) {
        last.text = pyext::rstrip(&last.text).to_string();
    }
    segments
}

fn plain_lines(text: &str) -> String {
    text.replace("\r\n", "\n").replace('\r', "\n")
}

pub fn spans(segments: Vec<Segment>, trims: bool) -> Vec<Span> {
    let used = segments.into_iter().filter(|segment| !segment.text.is_empty());
    let safe = used.map(|segment| Segment { link: segment.link.as_deref().and_then(link), ..segment });
    let safe: Vec<Segment> = safe.collect();
    let mut out = Vec::new();
    let mut group: Vec<Span> = Vec::new();
    let mut target: Option<String> = None;
    let mut last: Option<Segment> = None;
    // Text without links is joined first: its lines may end in the next one.
    let mut joined: Vec<Segment> = Vec::new();
    for segment in if trims { trim(safe) } else { safe } {
        match &mut last {
            Some(before) if before.link.is_none() && segment.link.is_none() && before.styles == segment.styles => {
                before.text += &segment.text;
            }
            _ => joined.extend(last.replace(segment)),
        }
    }
    joined.extend(last);
    let close = |group: &mut Vec<Span>, target: &mut Option<String>, out: &mut Vec<Span>| {
        if let Some(target) = target.take() {
            let mut link = Vec::new();
            push_link(&mut link, std::mem::take(group), &target);
            extend(out, link);
        }
    };
    for segment in joined {
        if target != segment.link {
            close(&mut group, &mut target, &mut out);
        }
        match segment.link {
            Some(link) => {
                push_text(&mut group, &segment.text, segment.styles);
                target = Some(link);
            }
            None => push_text(&mut out, &plain_lines(&segment.text), segment.styles),
        }
    }
    close(&mut group, &mut target, &mut out);
    normalize(out)
}

/// The same for the cells of tables.
pub fn html(segments: Vec<Segment>, trims: bool) -> String {
    let mut out = String::new();
    for segment in if trims { trim(segments) } else { segments } {
        if segment.text.is_empty() {
            continue;
        }
        let mut text = plain_lines(&pyext::html_escape_text(&segment.text));
        let has = |style| segment.styles.has(style);
        let script = if has(Styles::SUPERSCRIPT) { Some("sup") } else { has(Styles::SUBSCRIPT).then_some("sub") };
        let tags = [
            script,
            has(Styles::UNDERLINE).then_some("u"),
            has(Styles::BOLD).then_some("strong"),
            has(Styles::ITALIC).then_some("em"),
            has(Styles::STRIKETHROUGH).then_some("s"),
        ];
        for tag in tags.into_iter().flatten() {
            text = format!("<{tag}>{text}</{tag}>");
        }
        match segment.link.as_deref().and_then(link) {
            Some(link) => out += &format!("<a href=\"{}\">{text}</a>", pyext::html_escape(&link)),
            None => out += &text,
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn segment(text: &str, styles: Styles, link: Option<&str>) -> Segment {
        Segment { text: text.into(), styles, link: link.map(Into::into) }
    }

    #[test]
    fn joins_what_looks_the_same() {
        let parts = vec![
            segment("  a\r", Styles::NONE, None),
            segment("\nb", Styles::NONE, Some("javascript:x")),
            segment("c", Styles::NONE, Some("https://x.org")),
            segment("d", Styles::BOLD, Some("https://x.org")),
            segment(" ", Styles::BOLD, None),
        ];
        let found = spans(parts.clone(), true);
        let [Span::Text { content, .. }, Span::Link { content: inner, url }] = &found[..] else { panic!("{found:?}") };
        assert_eq!((content.as_str(), inner.len(), url.as_str()), ("a\nb", 2, "https://x.org"));
        assert!(html(parts, true).ends_with("<a href=\"https://x.org\"><strong>d</strong></a>"));
    }
}

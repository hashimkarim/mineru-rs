//! Letters, digits and some signs of full width become those of half width:
//! the port of `content/normalization.py`.

use pyext::re;
use soup::{AttrValue, Id, Soup, StrKind};

use crate::block::{Block, Content, Kind};
use crate::span::Span;
use crate::text::half_width;

fn is_needed(text: &str) -> bool {
    re!(r"[Ａ-Ｚａ-ｚ０-９：．／＼－＿％＋＝＠＃＆＊]").is_match(text)
}

fn normalize_plain(text: &str) -> String {
    let narrow = |c: char| {
        if "：．／＼－＿％＋＝＠＃＆＊".contains(c) {
            half_width(&c.to_string(), true)
        } else {
            c.to_string()
        }
    };
    half_width(text, false).chars().map(narrow).collect()
}

/// All of the text but its formulas.
pub fn normalize_text(text: &str) -> String {
    if !is_needed(text) {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(start) = [rest.find("\\("), rest.find("\\[")].into_iter().flatten().min() {
        out.push_str(&normalize_plain(&rest[..start]));
        let closing = if rest[start..].starts_with("\\(") { "\\)" } else { "\\]" };
        let Some(end) = rest[start + 2..].find(closing) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let end = start + 2 + end + 2;
        out.push_str(&rest[start..end]);
        rest = &rest[end..];
    }
    out.push_str(&normalize_plain(rest));
    out
}

/// Parts of one text, so that a formula may begin in one and end in another.
fn normalize_parts(parts: &[String]) -> Option<Vec<String>> {
    let source = parts.concat();
    let normalized = normalize_text(&source);
    if source == normalized {
        return None;
    }
    let mut chars = normalized.chars();
    Some(parts.iter().map(|part| chars.by_ref().take(part.chars().count()).collect()).collect())
}

fn normalize_spans(spans: &mut [Span]) {
    fn visit(spans: &mut [Span], step: &mut dyn FnMut(Option<&mut String>)) {
        for span in spans {
            match span {
                Span::Text { content, .. } => step(Some(content)),
                Span::Link { content, .. } => visit(content, step),
                _ => step(None),
            }
        }
    }
    let mut parts = Vec::new();
    visit(spans, &mut |text| parts.push(text.map_or("\0".to_string(), |t| t.clone())));
    if let Some(parts) = normalize_parts(&parts) {
        let mut parts = parts.into_iter();
        visit(spans, &mut |text| {
            let part = parts.next().unwrap_or_default();
            if let Some(text) = text {
                *text = part;
            }
        });
    }
}

/// Formulas, code and the like, whose text stays as it is.
fn is_opaque(soup: &Soup, id: Id) -> bool {
    let name = soup.name(id).unwrap_or_default().rsplit(':').next().unwrap_or_default().to_lowercase();
    let is_formula = |value: &AttrValue| match value {
        AttrValue::Text(text) => text.contains("docvortex-math"),
        AttrValue::List(items) => items.iter().any(|i| i == "docvortex-math"),
    };
    matches!(
        name.as_str(),
        "eq" | "math"
            | "pre"
            | "code"
            | "script"
            | "style"
            | "svg"
            | "template"
            | "textarea"
            | "object"
            | "embed"
            | "canvas"
            | "iframe"
    ) || matches!(
        soup.attr_str(id, "data-block-type"),
        Some("equation" | "code" | "code_body" | "algorithm" | "algorithm_body")
    ) || soup.attr(id, "data-docvortex-latex").is_some()
        || soup.attr(id, "data-formula-display").is_some()
        || soup.attr(id, "class").is_some_and(is_formula)
}

pub fn normalize_table(markup: &str) -> String {
    if !is_needed(markup) && !markup.contains("&#") {
        return markup.to_string();
    }
    let mut soup = Soup::parse(markup);
    let mut is_changed = false;
    for cell in soup.find_all(0, &["td", "th"]) {
        let mut around = std::iter::successors(Some(cell), |id| soup.parent(*id));
        if around.any(|id| is_opaque(&soup, id)) {
            continue;
        }
        let mut parts: Vec<(Option<Id>, String)> = Vec::new();
        let mut stack: Vec<Id> = soup.children(cell).iter().rev().copied().collect();
        while let Some(id) = stack.pop() {
            if soup.name(id).is_none() {
                if soup.string_kind(id) == Some(StrKind::Text) {
                    parts.push((Some(id), soup.string(id).unwrap_or_default().to_string()));
                }
            } else if is_opaque(&soup, id) || matches!(soup.name(id), Some("table" | "br" | "hr" | "img")) {
                parts.push((None, "\0".into()));
            } else {
                stack.extend(soup.children(id).iter().rev());
            }
        }
        let texts: Vec<String> = parts.iter().map(|p| p.1.clone()).collect();
        for ((id, before), after) in parts.iter().zip(normalize_parts(&texts).into_iter().flatten()) {
            if let Some(id) = id.filter(|_| *before != after) {
                let new = soup.new_string(StrKind::Text, after);
                soup.replace_with(id, new);
                is_changed = true;
            }
        }
    }
    if is_changed { soup.to_string() } else { markup.to_string() }
}

/// The text of the blocks of a page.
pub fn normalize(blocks: &mut [Block]) {
    use Kind::*;
    for block in blocks {
        match (block.kind, &mut block.content) {
            (Table | TableBody, Content::Plain(text)) => *text = normalize_table(text),
            (Image | ImageBody | Chart | ChartBody | Code | CodeBody | AlgorithmBody | Equation | Algorithm, _) => {}
            (FormulaNumber | Table | TableBody, _) => {}
            (_, Content::Plain(text)) => *text = normalize_text(text),
            (_, Content::Spans(spans)) => normalize_spans(spans),
            (_, Content::Blocks(_)) => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formulas_stay() {
        assert_eq!(normalize_text("Ａ：１\\(Ａ\\)＊"), "A:1\\(Ａ\\)*");
        assert_eq!(normalize_text("Ａ\\(Ａ"), "A\\(Ａ");
        let mut spans = vec![Span::text("\\(Ａ"), Span::text("Ａ\\)Ａ")];
        normalize_spans(&mut spans);
        assert_eq!(spans, [Span::text("\\(Ａ"), Span::text("Ａ\\)A")]);
        assert_eq!(
            normalize_table("<table><tr><td>１<math>１</math></td></tr></table>"),
            "<table><tr><td>1<math>１</math></td></tr></table>"
        );
    }
}

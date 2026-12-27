//! Whole blocks: the port of `render/_internal/markdown/blocks.py`.

use std::collections::HashSet;

use blocks::block::{Block, Content, Kind};
use blocks::span::{self, Span};
use pyext::re;

use super::{Options, anchor, escape, inline, is_annotation, table};
use crate::Delimiters;
use crate::assets;
use crate::plan::Planned;

pub struct Writer<'a> {
    pub options: &'a Options<'a>,
    /// The names that links can lead to; `None` if they are not known.
    pub targets: Option<HashSet<String>>,
    /// Those that stand in the text already.
    pub written: HashSet<String>,
}

impl Writer<'_> {
    pub fn block(&mut self, planned: &Planned) -> String {
        let block = &*planned.block;
        match block.kind {
            Kind::Text => {
                let text = self.inline(&span::join(planned.parts.iter().copied()));
                let text = escape::rule(escape::start(text));
                self.with_anchor(text, block)
            }
            Kind::RefText => escape::rule(self.inline(&span::join(planned.parts.iter().copied()))),
            Kind::DocTitle | Kind::ParagraphTitle => {
                let marks = "#".repeat(block.level.unwrap_or(1).clamp(1, 6) as usize);
                let title = format!("{marks} {}", self.inline(block.spans()));
                self.with_anchor(title, block)
            }
            Kind::PageFootnote => self.note(block),
            Kind::Equation => self.equation(block),
            Kind::List => self.list(block, 0),
            Kind::Index => self.index(block, 0),
            Kind::Image | Kind::Table | Kind::Chart | Kind::Code => {
                let parts = block.children().iter().map(|child| {
                    if is_annotation(child.kind) {
                        let text = escape::rule(self.inline(child.spans()));
                        self.with_anchor(text, child)
                    } else {
                        self.body(block, child)
                    }
                });
                let shown = parts.filter(|part| !pyext::strip(part).is_empty());
                shown.map(|part| part.trim_matches('\n').to_string()).collect::<Vec<_>>().join("\n\n")
            }
            _ => escape::rule(escape::start(self.inline(block.spans()))),
        }
    }

    fn inline(&self, spans: &[Span]) -> String {
        inline::render(spans, &self.options.delimiters)
    }

    /// The name of a block, the first time that it is written.
    fn claim(&mut self, block: &Block) -> Option<String> {
        let name = anchor(block)?;
        self.written.insert(name.to_string()).then(|| pyext::html_escape(name))
    }

    fn with_anchor(&mut self, text: String, block: &Block) -> String {
        if pyext::strip(&text).is_empty() {
            return text;
        }
        match self.claim(block) {
            Some(name) => format!("<a id=\"{name}\"></a>\n{text}"),
            None => text,
        }
    }

    fn note(&mut self, block: &Block) -> String {
        let text = escape::rule(escape::start(self.inline(block.spans())));
        if pyext::strip(&text).is_empty() {
            return String::new();
        }
        let text = text.replace("\r\n", "\n").replace(['\r', '\n'], "<br>");
        let id = self.claim(block).map(|name| format!("id=\"{name}\" ")).unwrap_or_default();
        const LOOK: &str = r#"class="docvortex-page-footnote" data-block-type="page_footnote" style="color:#6b7280""#;
        format!("<small><span {id}{LOOK}>{text}</span></small>")
    }

    fn picture(&self, block: &Block, body: &Block) -> String {
        match self.options.picture {
            Some(write) => write(block),
            None => assets::picture(assets::source(body, &self.options.base)),
        }
    }

    fn equation(&self, block: &Block) -> String {
        let latex = block.plain();
        let latex = pyext::strip(&latex);
        if latex.is_empty() {
            return self.picture(block, block);
        }
        let [left, right] = &self.options.delimiters.display;
        format!("{left}\n{latex}\n{right}")
    }

    fn list(&self, block: &Block, depth: usize) -> String {
        let has_bullets = needs_bullets(block);
        let indent = "    ".repeat(depth);
        let mut lines: Vec<String> = Vec::new();
        for child in block.children() {
            if child.kind == Kind::List {
                lines.extend(pyext::split_lines(&self.list(child, depth + 1)).into_iter().map(str::to_string));
                continue;
            }
            let item = escape::rule(self.inline(child.spans()));
            if item.is_empty() {
                continue;
            }
            let is_bulleted = has_bullets && !re!(r"^[ \t]*-[ \t]+").is_match(&child.plain());
            for (number, line) in pyext::split_lines(&item).into_iter().enumerate() {
                let mark = match (is_bulleted, number) {
                    (false, _) => "",
                    (true, 0) => "- ",
                    (true, _) => "  ",
                };
                lines.push(format!("{indent}{mark}{line}"));
            }
        }
        lines.join("\n")
    }

    fn index(&self, block: &Block, depth: usize) -> String {
        let mut lines: Vec<String> = Vec::new();
        for child in block.children() {
            if child.kind == Kind::Index {
                lines.extend(pyext::split_lines(&self.index(child, depth + 1)).into_iter().map(str::to_string));
                continue;
            }
            let label = self.inline(&without_page(child.spans()));
            let label = pyext::strip(&label);
            if label.is_empty() {
                continue;
            }
            let anchor = child.anchor.as_deref().map_or("", pyext::strip);
            let has_target = !anchor.is_empty() && self.targets.as_ref().is_none_or(|t| t.contains(anchor));
            let label = if has_target { inline::link_inside(label, anchor) } else { label.to_string() };
            lines.push(format!("{}- {label}", "    ".repeat(depth)));
        }
        lines.join("\n")
    }

    /// What the body of a figure, table, chart or listing says.
    pub fn reading(&self, block: &Block, body: &Block) -> String {
        match body.kind {
            Kind::ImageBody => self.embedded(&body.plain()),
            Kind::ChartBody => self.chart(&body.plain()),
            Kind::TableBody => {
                let content = self.without_pictures(body.plain());
                if content.is_empty() {
                    return content;
                }
                table::render(&content, &self.options.base, &self.options.delimiters)
                    .unwrap_or_else(|| escape::fenced(&content, ""))
            }
            Kind::AlgorithmBody => self.algorithm(body.spans(), inline::render),
            _ => {
                let language = pyext::strip(block.language.as_deref().unwrap_or_default());
                let is_valid = re!(r"^[A-Za-z0-9_.+#-]+\Z").is_match(language);
                escape::fenced(&body.plain(), if is_valid { language } else { "txt" })
            }
        }
    }

    fn body(&self, block: &Block, body: &Block) -> String {
        match body.kind {
            Kind::ImageBody => {
                let parts = [self.picture(block, body), details(&self.reading(block, body), block, "image content")];
                parts.into_iter().filter(|part| !part.is_empty()).collect::<Vec<_>>().join("\n\n")
            }
            Kind::ChartBody => {
                let content = self.reading(block, body);
                let picture = self.picture(block, body);
                if content.is_empty() || picture.is_empty() {
                    return content + &picture;
                }
                format!("{picture}\n\n{}", details(&content, block, "chart content"))
            }
            Kind::TableBody => {
                let content = self.reading(block, body);
                if content.is_empty() { self.picture(block, body) } else { content }
            }
            Kind::AlgorithmBody => {
                let text = self.algorithm(body.spans(), inline::render_html);
                if pyext::strip(&text).is_empty() {
                    return String::new();
                }
                const LOOK: &str =
                    r#"class="docvortex-algorithm" style="white-space: pre-wrap; font-family:monospace;""#;
                format!("<div {LOOK}>\n{text}\n</div>")
            }
            _ => self.reading(block, body),
        }
    }

    fn without_pictures(&self, html: String) -> String {
        if self.options.picture.is_some() { table::without_pictures(html) } else { html }
    }

    /// What a model read in a picture.
    fn embedded(&self, content: &str) -> String {
        let content = self.without_pictures(content.to_string());
        table::with_formulas(pyext::strip(&content), &self.options.base, &self.options.delimiters)
    }

    fn chart(&self, content: &str) -> String {
        let content = self.without_pictures(content.to_string());
        let content = pyext::strip(&content);
        table::render(content, &self.options.base, &self.options.delimiters)
            .unwrap_or_else(|| table::with_formulas(content, &self.options.base, &self.options.delimiters))
    }

    fn algorithm(&self, spans: &[Span], write: fn(&[Span], &Delimiters) -> String) -> String {
        let mut text = String::new();
        let is_formula = |span: &Span| matches!(span, Span::Equation { .. });
        for (i, span) in spans.iter().enumerate() {
            if i > 0 && is_formula(span) && is_formula(&spans[i - 1]) {
                text.push(' ');
            }
            text += &write(std::slice::from_ref(span), &self.options.delimiters);
        }
        text
    }
}

fn details(content: &str, block: &Block, name: &str) -> String {
    if content.is_empty() {
        return String::new();
    }
    let name = block.sub_type.as_deref().filter(|t| !t.is_empty()).unwrap_or(name);
    let (name, content) = (pyext::html_escape_text(name), pyext::strip(content));
    format!("<details>\n<summary>{name}</summary>\n\n{content}\n</details>")
}

/// Whether most entries of a list of references have no number.
fn needs_bullets(block: &Block) -> bool {
    if block.sub_type.as_deref() != Some("ref_text") {
        return false;
    }
    let texts = block.children().iter().filter(|c| matches!(c.content, Content::Spans(_))).map(Block::plain);
    let texts: Vec<String> = texts.map(|t| pyext::lstrip(&t).to_string()).filter(|t| !t.is_empty()).collect();
    let numbered = texts.iter().filter(|t| re!(r"^\D{0,4}\d").is_match(t)).count();
    !texts.is_empty() && numbered * 2 <= texts.len()
}

/// A line of contents without its page number.
fn without_page(spans: &[Span]) -> Vec<Span> {
    let mut spans = span::normalize(spans.to_vec());
    let text = span::plain(&spans);
    let Some(tab) = text.rfind('\t') else { return spans };
    if is_page(pyext::strip(&text[tab + 1..])) {
        spans = span::slice(&spans, 0, pyext::len(&text[..tab]));
    }
    span::map_text(spans, &|text| text.replace('\t', " "))
}

fn is_page(text: &str) -> bool {
    !text.is_empty()
        && pyext::len(text) <= 12
        && (pyext::all(text, pyext::is_digit) || re!(r"(?i)^(?:[ivxlcdm]+|[A-Za-z])\Z").is_match(text))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown::render;
    use blocks::post::Page;

    fn text(kind: Kind, content: &str) -> Block {
        Block::new(kind, None, Content::Spans(vec![Span::text(content)]))
    }

    #[test]
    fn text_goes_on_over_pages() {
        let next = Block { continues: Some(true), ..text(Kind::Text, "ple.") };
        let pages = [
            Page { index: 0, blocks: vec![text(Kind::Text, "An exam-"), text(Kind::Footer, "foot")] },
            Page { index: 1, blocks: vec![next, text(Kind::Text, "# b")] },
        ];
        assert_eq!(render(&pages, &Options::default()), "An example.\n\n\\# b");
        let full = Options { mode: crate::Mode::Full, ..Options::default() };
        assert_eq!(render(&pages, &full), "An exam-\n\nfoot\n\n---\n\nple.\n\n\\# b");
    }

    #[test]
    fn contents_lead_to_titles() {
        let mut title = text(Kind::ParagraphTitle, "One");
        (title.level, title.anchor) = (Some(2), Some("a b".into()));
        let entry = Block { anchor: Some("a b".into()), ..text(Kind::Text, "One\t12") };
        let index = Block::new(Kind::Index, None, Content::Blocks(vec![entry, text(Kind::Text, "Two\tof")]));
        let pages = [Page { index: 0, blocks: vec![index, title] }];
        let expected = "- [One](#a%20b)\n- Two of\n\n<a id=\"a b\"></a>\n## One";
        assert_eq!(render(&pages, &Options::default()), expected);
    }

    #[test]
    fn references_get_bullets() {
        let mut list = Block::new(
            Kind::List,
            None,
            Content::Blocks(vec![text(Kind::RefText, "Knuth, 1984"), text(Kind::RefText, "- b")]),
        );
        list.sub_type = Some("ref_text".into());
        let pages = [Page { index: 0, blocks: vec![list] }];
        assert_eq!(render(&pages, &Options::default()), "- Knuth, 1984\n- b");
    }
}

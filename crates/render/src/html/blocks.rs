//! Whole blocks: the port of `html/renderer.py`.

use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Kind, Picture};
use blocks::span::{self, Span};
use pyext::{html_escape, html_escape_text, re};
use soup::Soup;

use super::inline::{self, Look};
use super::{Options, sanitize, table, visible};
use crate::Mode;
use crate::anchors::{anchor, is_annotation};
use crate::items::{self, Item, Mark, Numerals};
use crate::plan::Planned;

pub struct Writer<'a> {
    pub options: &'a Options,
    /// The `id` of each name that links can lead to.
    pub ids: HashMap<String, String>,
    /// The names that stand in the text already.
    pub written: HashSet<String>,
    /// The places that do.
    pub placed: HashSet<String>,
}

/// How the entries of a list are marked.
#[derive(Clone, Copy, PartialEq)]
pub enum Marks {
    References,
    Bullets,
    Numbers(Numerals),
    /// The marks stand in the text.
    Written,
    None,
}

impl Marks {
    pub fn of(items: &[Item], has_bullets: bool) -> Self {
        if has_bullets {
            return Self::References;
        }
        let Some(first) = items.first() else { return Self::Written };
        let all = |test: &dyn Fn(Mark) -> bool| items.iter().all(|item| test(item.mark));
        match first.mark {
            Mark::Bullet if all(&|mark| mark == Mark::Bullet) => Self::Bullets,
            Mark::Number(_, numerals) if all(&|mark| matches!(mark, Mark::Number(_, n) if n == numerals)) => {
                Self::Numbers(numerals)
            }
            Mark::None if all(&|mark| mark == Mark::None) => Self::None,
            _ => Self::Written,
        }
    }

    pub fn class(self) -> &'static str {
        match self {
            Self::References => "docvortex-list--reference",
            Self::Bullets => "docvortex-list--unordered",
            Self::Numbers(_) => "docvortex-list--ordered",
            Self::Written => "docvortex-list--explicit",
            Self::None => "docvortex-list--unmarked",
        }
    }
}

/// An entry of a list with the lists below it.
struct Entry {
    content: String,
    attributes: Vec<String>,
    nested: String,
}

const ORPHAN: &str = "class=\"docvortex-list-item--orphan\"";

/// Adds a list to the entry before it.
fn nest(entries: &mut Vec<Entry>, list: String) {
    if list.is_empty() {
        return;
    }
    match entries.last_mut() {
        Some(last) => last.nested += &list,
        None => entries.push(Entry { content: String::new(), attributes: vec![ORPHAN.into()], nested: list }),
    }
}

fn write_entries(entries: &[Entry]) -> String {
    let shown = entries.iter().filter(|entry| !entry.content.is_empty() || !entry.nested.is_empty());
    let write = |entry: &Entry| {
        let space = if entry.attributes.is_empty() { "" } else { " " };
        format!("<li{space}{}>{}{}</li>", entry.attributes.join(" "), entry.content, entry.nested)
    };
    shown.map(write).collect()
}

fn figure(kind: &str, parts: &str) -> String {
    if parts.is_empty() {
        return String::new();
    }
    format!("<figure class=\"docvortex-figure docvortex-figure--{kind}\">{parts}</figure>")
}

fn image(source: &str, alt: &str, class: &str) -> String {
    format!("<img class=\"{class}\" src=\"{}\" alt=\"{}\">", html_escape(source), html_escape(&visible(alt)))
}

fn details(content: &str, name: &str) -> String {
    let name = html_escape_text(&visible(name));
    format!("<details class=\"docvortex-details\"><summary>{name}</summary>{content}</details>")
}

fn fallback(content: &str) -> String {
    format!("<pre class=\"docvortex-raw-fallback\">{}</pre>", html_escape_text(&visible(content)))
}

impl Writer<'_> {
    /// A block on a page; empty if it is not shown.
    pub fn top(&mut self, planned: &Planned) -> String {
        let block = &*planned.block;
        if planned.is_removed || self.options.mode == Mode::Default && block.kind.is_auxiliary() {
            return String::new();
        }
        let content = self.block(planned);
        if pyext::strip(&content).is_empty() {
            return String::new();
        }
        let attributes = self.attributes(block).join(" ");
        format!("<div class=\"docvortex-block\" data-page-idx=\"{}\" {attributes}>\n{content}\n</div>", planned.page)
    }

    fn block(&mut self, planned: &Planned) -> String {
        let block = &*planned.block;
        match block.kind {
            Kind::Text => {
                let text = self.inline(&span::join(planned.parts.iter().copied()));
                self.paragraph(block, "p", "class=\"docvortex-text\"", &text)
            }
            Kind::RefText => {
                let text = self.inline(&span::join(planned.parts.iter().copied()));
                if text.is_empty() { text } else { format!("<p class=\"docvortex-ref-text\">{text}</p>") }
            }
            Kind::DocTitle | Kind::ParagraphTitle => {
                let own = block.level.unwrap_or(1);
                let level = own.clamp(1, 6);
                let look =
                    format!("class=\"docvortex-heading docvortex-heading--{level}\" data-heading-level=\"{own}\"");
                let text = self.inline(block.spans());
                self.paragraph(block, &format!("h{level}"), &look, &text)
            }
            Kind::PageFootnote => {
                let text = self.inline(block.spans());
                let look = "class=\"docvortex-page-footnote\" data-block-type=\"page_footnote\"";
                self.paragraph(block, "div", look, &text)
            }
            Kind::Equation => {
                let latex = block.plain();
                if !pyext::strip(&latex).is_empty() {
                    return inline::formula(&latex, true);
                }
                self.source(block).map(|s| image(&s, "formula", "docvortex-equation-image")).unwrap_or_default()
            }
            Kind::List => self.list(block),
            Kind::Index => {
                let entries = self.contents(block);
                if entries.is_empty() {
                    return entries;
                }
                let attributes = self.attributes(block).join(" ");
                let look = "class=\"docvortex-index\" aria-label=\"Table of contents\"";
                format!("<nav {look} {attributes}><ul>{entries}</ul></nav>")
            }
            Kind::Image | Kind::Table | Kind::Chart | Kind::Code => {
                let mut parts = String::new();
                for child in block.children() {
                    parts += &if is_annotation(child.kind) { self.annotation(child) } else { self.body(block, child) };
                }
                figure(block.kind.name(), &parts)
            }
            _ => {
                let text = self.inline(block.spans());
                if text.is_empty() {
                    return text;
                }
                let name = block.kind.name().replace('_', "-");
                format!("<div class=\"docvortex-page-aux docvortex-page-aux--{name}\">{text}</div>")
            }
        }
    }

    fn inline(&self, spans: &[Span]) -> String {
        inline::render(spans, Look { ids: Some(&self.ids), ..Look::default() })
    }

    /// Text in an element that links can lead to.
    fn paragraph(&mut self, block: &Block, tag: &str, look: &str, text: &str) -> String {
        if text.is_empty() {
            return String::new();
        }
        let mut id = String::new();
        if let Some(name) = anchor(block)
            && self.written.insert(name.to_string())
            && let Some(own) = self.ids.get(name)
        {
            id = format!(" id=\"{}\"", html_escape(own));
        }
        format!("<{tag} {look}{id}>{text}</{tag}>")
    }

    fn attributes(&mut self, block: &Block) -> Vec<String> {
        let mut out = vec![format!("data-block-type=\"{}\"", block.kind.name())];
        if let Some(index) = block.index {
            out.push(format!("data-block-index=\"{index}\""));
        }
        if let Some(kind) = &block.sub_type {
            out.push(format!("data-block-sub-type=\"{}\"", html_escape(kind)));
        }
        if let Some(language) = block.language.as_deref().filter(|language| !language.is_empty()) {
            out.push(format!("data-guess-lang=\"{}\"", html_escape(language)));
        }
        if let Some(anchor) = block.anchor.as_deref().filter(|anchor| !anchor.is_empty()) {
            out.push(format!("data-anchor=\"{}\"", html_escape(&visible(anchor))));
        }
        if let Some(level) = block.level {
            out.push(format!("data-level=\"{level}\""));
        }
        if let Some(name) = block.hints.places.first().map(|place| place.name())
            && self.placed.insert(name.clone())
        {
            let places = crate::output::dense_json(&block.hints.places).expect("places can be written");
            out.push(format!("data-docvortex-trace-id=\"{name}\""));
            out.push(format!("data-docvortex-sources=\"{}\"", html_escape(&places)));
        }
        out
    }

    fn list(&mut self, block: &Block) -> String {
        let has_bullets = items::needs_bullets(block);
        let leaves = block.children().iter().filter(|child| child.kind != Kind::List);
        let shown = leaves.filter(|child| !pyext::strip(&child.plain()).is_empty());
        let parsed: Vec<Item> = shown.map(|child| items::parse(child.spans())).collect();
        let marks = Marks::of(&parsed, has_bullets);
        let mut entries: Vec<Entry> = Vec::new();
        let mut expected = None;
        for child in block.children() {
            if child.kind == Kind::List {
                let list = self.list(child);
                nest(&mut entries, list);
                continue;
            }
            let item = items::parse(child.spans());
            let (body, sign) = match (marks, item.mark) {
                (Marks::References, Mark::Bullet) => (item.body, None),
                (Marks::References, _) => {
                    let start = format!("{}{}{}", item.before, item.sign, item.after);
                    let start = (!start.is_empty()).then(|| Span::text(start));
                    (span::normalize(start.into_iter().chain(item.body).collect()), None)
                }
                (Marks::Written, mark) => (item.body, (mark != Mark::None).then_some(item.sign)),
                (_, Mark::Other) => (item.body, Some(item.sign)),
                _ => (item.body, None),
            };
            let text = self.inline(&body);
            let mut attributes = self.attributes(child);
            if text.is_empty() && sign.is_none() {
                attributes.insert(0, "class=\"docvortex-list-item--markerless\"".into());
                entries.push(Entry { content: String::new(), attributes, nested: String::new() });
                continue;
            }
            if marks == Marks::Written {
                attributes.push("class=\"docvortex-list-item--explicit\"".into());
            }
            if let (Marks::Numbers(_), Mark::Number(value, _)) = (marks, item.mark) {
                if value != *expected.get_or_insert(value) {
                    attributes.push(format!("value=\"{value}\""));
                }
                expected = Some(value + 1);
            }
            let sign = match sign {
                Some(sign) => html_escape_text(&visible(&sign)),
                None if marks == Marks::Written => String::new(),
                None => {
                    let content = format!("<span class=\"docvortex-list-content\">{text}</span>");
                    entries.push(Entry { content, attributes, nested: String::new() });
                    continue;
                }
            };
            let content = format!(
                "<span class=\"docvortex-list-marker\">{sign}</span><span class=\"docvortex-list-content\">{text}</span>"
            );
            entries.push(Entry { content, attributes, nested: String::new() });
        }
        let entries = write_entries(&entries);
        if entries.is_empty() {
            return entries;
        }
        let mut attributes = vec![format!("class=\"docvortex-list {}\"", marks.class())];
        attributes.extend(self.attributes(block));
        let tag = if let Marks::Numbers(numerals) = marks {
            let kind = match numerals {
                Numerals::Decimal => None,
                Numerals::LowerAlpha => Some('a'),
                Numerals::UpperAlpha => Some('A'),
                Numerals::LowerRoman => Some('i'),
                Numerals::UpperRoman => Some('I'),
            };
            attributes.extend(kind.map(|kind| format!("type=\"{kind}\"")));
            if let Some(Item { mark: Mark::Number(value, _), .. }) = parsed.first()
                && *value != 1
            {
                attributes.push(format!("start=\"{value}\""));
            }
            "ol"
        } else {
            "ul"
        };
        format!("<{tag} {}>{entries}</{tag}>", attributes.join(" "))
    }

    /// The entries of a table of contents.
    fn contents(&mut self, block: &Block) -> String {
        let mut entries = Vec::new();
        for child in block.children() {
            if child.kind == Kind::Index {
                let inner = self.contents(child);
                if !inner.is_empty() {
                    let attributes = self.attributes(child).join(" ");
                    nest(&mut entries, format!("<ul {attributes}>{inner}</ul>"));
                }
                continue;
            }
            let mut content = self.inline(&items::without_page(child.spans()));
            let name = child.anchor.as_deref().map_or("", pyext::strip);
            if !content.is_empty()
                && let Some(id) = self.ids.get(name)
            {
                content = format!("<a href=\"#{}\">{content}</a>", inline::quote(id));
            }
            let attributes = self.attributes(child);
            entries.push(Entry { content, attributes, nested: String::new() });
        }
        write_entries(&entries)
    }

    fn annotation(&mut self, block: &Block) -> String {
        let text = self.inline(block.spans());
        if text.is_empty() {
            return text;
        }
        let name = block.kind.name().replace('_', "-");
        let role = if name.ends_with("caption") { "docvortex-caption" } else { "docvortex-footnote" };
        let look = format!("class=\"{role} {role}--{name}\" {}", self.attributes(block).join(" "));
        self.paragraph(block, "p", &look, &text)
    }

    fn body(&mut self, block: &Block, body: &Block) -> String {
        let content = match body.kind {
            Kind::ImageBody => self.picture(block, body),
            Kind::TableBody => self.table(body),
            Kind::ChartBody => self.chart(block, body),
            Kind::AlgorithmBody => {
                let look = Look { ids: Some(&self.ids), has_links: false, parts_formulas: true, keeps_lines: true };
                let text = inline::render(body.spans(), look);
                if text.is_empty() { text } else { format!("<div class=\"docvortex-algorithm\">{text}</div>") }
            }
            _ => code(&body.plain(), block.language.as_deref().unwrap_or_default()),
        };
        let attributes = self.attributes(body).join(" ");
        let kind = block.kind.name();
        format!("<div class=\"docvortex-visual-body docvortex-visual-body--{kind}\" {attributes}>{content}</div>")
    }

    /// The address of the picture of a block, if it is safe.
    fn source(&self, block: &Block) -> Option<String> {
        let set = |text: &Option<String>| text.clone().filter(|text| !text.is_empty());
        if let Some(path) = set(&block.image.path) {
            return sanitize::picture(&path, &self.options.base);
        }
        let address = block.image.inline.as_ref().map(Picture::uri).or_else(|| set(&block.image.url))?;
        sanitize::picture(&address, "")
    }

    fn picture(&self, block: &Block, body: &Block) -> String {
        let content = body.plain();
        let source = self.source(body);
        let kind = block.sub_type.as_deref().filter(|kind| !kind.is_empty());
        let is_flowchart = kind == Some("flowchart");
        if is_flowchart && let Some(chart) = flowchart(&content) {
            let chart = html_escape_text(&chart);
            let image = source.map(|s| image(&s, "flowchart", "docvortex-image")).unwrap_or_default();
            let (open, hidden) = if image.is_empty() { (" open", "") } else { ("", " hidden") };
            return format!(
                "{image}<details class=\"docvortex-details docvortex-flowchart-details\"{open}>\
                 <summary>flowchart</summary><div class=\"docvortex-flowchart\" data-mermaid-state=\"pending\">\
                 <div class=\"docvortex-flowchart-canvas\" role=\"img\" aria-label=\"flowchart\"></div></div>\
                 <pre class=\"docvortex-flowchart-source\"{hidden}><code>{chart}</code></pre></details>"
            );
        }
        let text = self.embedded(&content, !is_flowchart);
        let Some(source) = source else { return text };
        let alt = if sanitize::is_markup(&content) {
            Soup::parse(&content).text(0, " ", true)
        } else {
            pyext::strip(&content).to_string()
        };
        let alt = if alt.is_empty() { kind.unwrap_or("image") } else { &alt };
        let details = if text.is_empty() { text } else { details(&text, kind.unwrap_or("image content")) };
        image(&source, alt, "docvortex-image") + &details
    }

    fn table(&self, body: &Block) -> String {
        let content = visible(&body.plain());
        let html = pyext::strip(&content);
        let picture = || self.source(body).map(|s| image(&s, "table", "docvortex-table-image"));
        if html.is_empty() {
            return picture().unwrap_or_default();
        }
        if Soup::parse(html).find(0, "table").is_none() {
            return format!("<pre class=\"docvortex-table-text\">{}</pre>", html_escape_text(&content));
        }
        let table = self.embedded(html, true);
        let soup = Soup::parse(&table);
        if soup.find_all(0, &["td", "th"]).iter().any(|cell| soup.has_ancestor(*cell, &["table"])) {
            return table;
        }
        picture().unwrap_or_else(|| fallback(html))
    }

    fn chart(&self, block: &Block, body: &Block) -> String {
        let content = body.plain();
        let html = pyext::strip(&content);
        let text = if html.is_empty() {
            String::new()
        } else if sanitize::is_markup(html) {
            self.embedded(html, true)
        } else if table::is_table(html) {
            table::render(html).unwrap_or_else(|| fallback(&content))
        } else {
            self.inline(&[Span::text(content.clone())])
        };
        let Some(source) = self.source(body) else { return text };
        let kind = block.sub_type.as_deref().filter(|kind| !kind.is_empty());
        let details = if text.is_empty() { text } else { details(&text, kind.unwrap_or("chart content")) };
        image(&source, kind.unwrap_or("chart"), "docvortex-chart-image") + &details
    }

    /// Text or HTML that a model or a file gives.
    fn embedded(&self, content: &str, has_links: bool) -> String {
        let html = pyext::strip(content);
        if html.is_empty() {
            return String::new();
        }
        if !sanitize::is_markup(html) {
            return inline::render(&[Span::text(content)], Look { has_links, ..Look::default() });
        }
        let mut soup = Soup::parse(&sanitize::html(html, &self.options.base));
        for id in soup.find_all(0, &["eq"]) {
            let formula = Soup::parse(&inline::formula(&soup.text(id, "", false), false));
            soup.replace_with_all(id, formula);
        }
        soup.to_string()
    }
}

fn code(content: &str, language: &str) -> String {
    if content.is_empty() {
        return "<pre class=\"docvortex-code\"><code></code></pre>".into();
    }
    let content = html_escape_text(&visible(content));
    match language_name(language) {
        Some(name) => {
            format!(
                "<pre class=\"docvortex-code language-{name}\"><code class=\"language-{name}\">{content}</code></pre>"
            )
        }
        None => format!("<pre class=\"docvortex-code\"><code>{content}</code></pre>"),
    }
}

/// The name of a language as Prism knows it.
fn language_name(language: &str) -> Option<String> {
    let name = pyext::strip(language).to_lowercase();
    let name = match name.as_str() {
        "c#" => "csharp".into(),
        "c++" => "cpp".into(),
        "html" | "xml" => "markup".into(),
        "js" => "javascript".into(),
        "py" => "python".into(),
        "sh" | "shell" => "bash".into(),
        "ts" => "typescript".into(),
        "yml" => "yaml".into(),
        "none" | "text" | "txt" | "constructor" | "prototype" => return None,
        _ => name.replace('_', "-"),
    };
    re!(r"^[a-z0-9][a-z0-9-]{0,31}\Z").is_match(&name).then_some(name)
}

/// The text of a flowchart in Mermaid's language, without the fence around it.
fn flowchart(content: &str) -> Option<String> {
    let content = visible(content).replace("\r\n", "\n").replace('\r', "\n");
    let lines: Vec<&str> = pyext::strip(&content).split('\n').collect();
    let [first, inner @ .., last] = lines.as_slice() else { return None };
    let fence = re!(r"(?i)^(`{3,})[ \t]*mermaid[ \t]*\Z").captures(first)?;
    let end = last.trim_end_matches([' ', '\t']);
    if inner.is_empty() || end.len() < fence[1].len() || !end.bytes().all(|b| b == b'`') {
        return None;
    }
    let text = inner.join("\n");
    let text = text.trim_matches('\n');
    if text.is_empty() || pyext::len(text) > 50_000 || pyext::lstrip(text).starts_with("---") || text.contains("%%{") {
        return None;
    }
    let mut lines = pyext::split_lines(text).into_iter().map(pyext::strip);
    let start = lines.find(|line| !line.is_empty() && !line.starts_with("%%"))?;
    re!(r"(?i)^(?:graph|flowchart)\s+(?:TB|TD|BT|RL|LR)\b").is_match(start).then(|| text.to_string())
}

#[cfg(test)]
mod tests {
    use blocks::block::Content;
    use blocks::post::Page;

    use super::*;
    use crate::html::render;

    fn article(blocks: Vec<Block>) -> String {
        let options = Options { is_whole: false, ..Options::default() };
        render(&[Page { index: 0, blocks }], &options)
    }

    fn text(kind: Kind, content: &str) -> Block {
        Block::new(kind, None, Content::Spans(vec![Span::text(content)]))
    }

    #[test]
    fn numbers_that_go_on_are_not_written() {
        let items = ["2. a", "3. b", "5. c"].map(|item| text(Kind::Text, item)).to_vec();
        let html = article(vec![Block::new(Kind::List, None, Content::Blocks(items))]);
        let item = |attributes: &str, text: &str| {
            format!(
                "<li data-block-type=\"text\"{attributes}><span class=\"docvortex-list-content\">{text}</span></li>"
            )
        };
        let items = item("", "a") + &item("", "b") + &item(" value=\"5\"", "c");
        let look = "class=\"docvortex-list docvortex-list--ordered\" data-block-type=\"list\" start=\"2\"";
        assert!(html.contains(&format!("<ol {look}>{items}</ol>")), "{html}");
    }

    #[test]
    fn flowcharts() {
        assert_eq!(flowchart("```mermaid\ngraph TD\nA-->B\n```").unwrap(), "graph TD\nA-->B");
        assert_eq!(flowchart("```mermaid\npie\n```"), None);
        assert_eq!(flowchart("````mermaid\ngraph TD\n```"), None);
    }

    #[test]
    fn names_of_titles() {
        let mut title = text(Kind::ParagraphTitle, "x");
        (title.level, title.anchor) = (Some(2), Some("a b".into()));
        let html = article(vec![title.clone(), title]);
        assert_eq!(html.matches("id=\"a-b\"").count(), 1);
        assert_eq!(html.matches("data-anchor=\"a b\"").count(), 2);
    }
}

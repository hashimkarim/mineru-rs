//! Tables as HTML with only what tables need.

use blocks::block::{Block, Kind};
use blocks::span::Styles;
use pyext::{html_escape, html_escape_text};

use super::{Context, Projector, SKIPPED, line, line_text, one_space, plain};
use crate::style::Look;
use crate::tree::Id;

const KEPT: &[&str] = &[
    "a", "b", "br", "code", "col", "colgroup", "em", "i", "img", "math", "p", "s", "span", "strong", "sub", "sup",
    "table", "tbody", "td", "tfoot", "th", "thead", "tr", "u",
];
/// What a cell may hold that is a link as a whole.
const SIMPLE: &[&str] = &["b", "br", "code", "em", "i", "s", "span", "strong", "sub", "sup", "u"];
const MAX_SPAN: u64 = 1000;

/// How many columns or rows a cell covers, if that is a sensible number.
fn cell_span(value: &str) -> Option<u64> {
    if value.is_empty() || !pyext::all(value, pyext::is_digit) {
        return None;
    }
    let number = value.trim_start_matches('0');
    let span = pyext::parse_int(number).filter(|_| pyext::len(number) <= 4)?;
    u64::try_from(span).ok().filter(|span| (1..=MAX_SPAN).contains(span))
}

fn styled(text: &str, look: Look) -> String {
    let mut out = html_escape_text(&one_space(text));
    if out.is_empty() || look.is_hidden {
        return String::new();
    }
    for (style, tag) in [
        (Styles::BOLD, "strong"),
        (Styles::ITALIC, "em"),
        (Styles::UNDERLINE, "u"),
        (Styles::STRIKETHROUGH, "s"),
        (Styles::SUPERSCRIPT, "sup"),
        (Styles::SUBSCRIPT, "sub"),
    ] {
        if look.styles.has(style) {
            out = format!("<{tag}>{out}</{tag}>");
        }
    }
    out
}

impl<C: Context> Projector<'_, C> {
    pub(super) fn table(&self, id: Id, look: Look) -> Vec<Block> {
        let html = self.table_node(id, look, None);
        if html.is_empty() {
            return Vec::new();
        }
        let mut blocks = vec![plain(Kind::Table, html)];
        if let Some(caption) = self.tree.children(id).find(|child| self.tree.name(*child) == "caption") {
            let look = self.look(caption, look);
            let text = if look.is_gone { String::new() } else { self.visible_line(caption, look) };
            if !text.is_empty() {
                blocks.push(line(Kind::TableCaption, &text));
            }
        }
        blocks
    }

    /// An element of a table; `row_link` is where its row leads.
    fn table_node(&self, id: Id, outer: Look, row_link: Option<&str>) -> String {
        let look = self.look(id, outer);
        let name = self.tree.name(id);
        if look.is_gone || name == "caption" || SKIPPED.contains(&name) {
            return String::new();
        }
        if !KEPT.contains(&name) {
            return self.table_children(id, look, row_link);
        }
        let attr = |name: &str| self.tree.attr(id, name).unwrap_or_default();
        match name {
            "br" | "math" | "img" if look.is_hidden => return String::new(),
            "br" => return "<br>".into(),
            "math" => {
                return match self.formula(id) {
                    Some(formula) => format!("<eq>{}</eq>", html_escape_text(&formula.latex)),
                    None => html_escape_text(&self.visible_line(id, look)),
                };
            }
            "img" => {
                let alt = pyext::strip(attr("alt"));
                let Some(found) = self.context.picture(attr("src"), alt) else { return html_escape_text(alt) };
                let source = found.picture.map(|picture| picture.uri()).or(found.url);
                let alt = html_escape(if found.alt.is_empty() { alt } else { &found.alt });
                return match source {
                    Some(source) => format!("<img src=\"{}\" alt=\"{alt}\">", html_escape(&source)),
                    None => alt,
                };
            }
            _ => {}
        }
        let own_link = (name == "tr").then(|| self.contents_link(id));
        let row_link = own_link.as_ref().map_or(row_link, |link| link.as_deref());
        let mut attrs = String::new();
        let mut add = |name: &str, value: &str| attrs.extend([" ", name, "=\"", value, "\""]);
        match name {
            "td" | "th" => {
                for name in ["colspan", "rowspan", "scope"] {
                    let value = pyext::strip(attr(name));
                    if name == "scope" && ["col", "colgroup", "row", "rowgroup"].contains(&value) {
                        add(name, value);
                    } else if let Some(span) = cell_span(value) {
                        add(name, &span.to_string());
                    }
                }
            }
            "col" | "colgroup" => {
                if let Some(span) = cell_span(pyext::strip(attr("span"))) {
                    add("span", &span.to_string());
                }
            }
            "a" => {
                if let Some(target) = self.context.link(attr("href")) {
                    add("href", &html_escape(&target));
                }
            }
            _ => {}
        }
        let mut inner = self.table_children(id, look, row_link);
        if look.is_hidden && inner.is_empty() {
            return String::new();
        }
        if ["td", "th"].contains(&name)
            && let Some(link) = row_link
            && self.can_be_link(id)
        {
            inner = format!("<a href=\"{}\">{inner}</a>", html_escape(link));
        }
        format!("<{name}{attrs}>{inner}</{name}>")
    }

    fn table_children(&self, id: Id, look: Look, row_link: Option<&str>) -> String {
        let mut out = styled(self.tree.text(id), look);
        for child in self.tree.nodes(id) {
            if self.tree.is_element(child) {
                out += &self.table_node(child, look, row_link);
            } else {
                out += &styled(&self.tree.entity(child), look);
            }
            out += &styled(self.tree.tail(child), look);
        }
        out
    }

    /// The heading that a row of a table of contents leads to: all its links
    /// lead there, and its text is that of the heading.
    fn contents_link(&self, row: Id) -> Option<String> {
        let href = |id: Id| pyext::strip(self.tree.attr(id, "href").unwrap_or_default()).to_string();
        let links: Vec<Id> =
            self.tree.all(row).filter(|id| self.tree.name(*id) == "a" && !href(*id).is_empty()).collect();
        let targets = links.iter().map(|id| {
            let target = self.context.link(self.tree.attr(*id, "href").unwrap_or_default());
            target.filter(|target| target.starts_with('#'))
        });
        let targets: Vec<String> = targets.collect::<Option<_>>()?;
        let target = targets.first().filter(|first| targets.iter().all(|target| target == *first))?;
        let title = self.context.heading_label(&target[1..])?;
        let cells = self.tree.children(row).filter(|cell| ["td", "th"].contains(&self.tree.name(*cell)));
        let texts: Vec<String> = cells.map(|cell| line_text(self.tree, cell)).filter(|text| !text.is_empty()).collect();
        let folded = |text: &str| pyext::casefold(pyext::strip(&one_space(&soup::unescape(text))));
        let label = folded(&texts.join(" "));
        (!label.is_empty() && label == folded(title)).then(|| target.clone())
    }

    fn can_be_link(&self, cell: Id) -> bool {
        !line_text(self.tree, cell).is_empty()
            && self.tree.all_nodes(cell).skip(1).all(|id| SIMPLE.contains(&self.tree.name(id)))
    }
}

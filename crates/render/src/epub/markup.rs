//! HTML in a document as XHTML: the port of the parts of `epub/renderer.py`
//! that clean it.

use pyext::re;
use soup::{Id, Soup, StrKind};

use super::Writer;
use super::element::Element;
use crate::html::sanitize::{has_markup, integer};
use crate::html::visible;

const TAGS: &[&str] = &[
    "a",
    "b",
    "blockquote",
    "br",
    "caption",
    "code",
    "col",
    "colgroup",
    "details",
    "div",
    "em",
    "eq",
    "i",
    "img",
    "kbd",
    "li",
    "mark",
    "ol",
    "p",
    "pre",
    "s",
    "span",
    "strong",
    "sub",
    "summary",
    "sup",
    "table",
    "tbody",
    "td",
    "tfoot",
    "th",
    "thead",
    "tr",
    "u",
    "ul",
];
/// These go with all that is in them.
const DROPPED: &[&str] = &[
    "audio", "button", "canvas", "embed", "form", "head", "iframe", "input", "math", "noscript", "object", "script",
    "select", "style", "svg", "template", "textarea", "video",
];
/// Elements in which no blocks may stand.
const PHRASES: &[&str] = &["a", "b", "code", "em", "i", "kbd", "mark", "p", "s", "span", "strong", "sub", "sup", "u"];

pub fn is_markup(text: &str) -> bool {
    has_markup(text, |name| TAGS.contains(&name) || DROPPED.contains(&name), &["br", "col", "img"])
}

/// The text of what may be HTML.
pub fn plain(content: &str) -> String {
    if is_markup(content) {
        return Soup::parse(content).text(0, " ", true);
    }
    pyext::strip(&visible(content)).to_string()
}

/// The elements in which this one of a table may stand.
fn parents(name: &str) -> Option<&'static [&'static str]> {
    Some(match name {
        "caption" | "colgroup" | "tbody" | "tfoot" | "thead" => &["table"],
        "col" => &["colgroup"],
        "td" | "th" => &["tr"],
        "tr" => &["table", "tbody", "tfoot", "thead"],
        _ => return None,
    })
}

fn attribute(soup: &Soup, id: Id, name: &str) -> String {
    soup.attr(id, name).map(|value| value.joined()).unwrap_or_default()
}

/// The element with those of its attributes that are kept.
fn element(soup: &Soup, id: Id, name: &str) -> Element {
    let mut element = Element::new(name);
    let mut number = |name: &str, range: std::ops::RangeInclusive<i64>| {
        if let Some(number) = integer(&attribute(soup, id, name)).filter(|number| range.contains(number)) {
            element.put(name, number.to_string());
        }
    };
    match name {
        "td" | "th" => ["colspan", "rowspan"].into_iter().for_each(|name| number(name, 1..=1000)),
        "col" => number("span", 1..=1000),
        "colgroup" if !soup.children(id).iter().any(|child| soup.name(*child) == Some("col")) => {
            number("span", 1..=1000);
        }
        "ol" => number("start", -1_000_000..=1_000_000),
        "li" => number("value", -1_000_000..=1_000_000),
        _ => {}
    }
    let scope = attribute(soup, id, "scope");
    if name == "th" && matches!(scope.as_str(), "col" | "colgroup" | "row" | "rowgroup") {
        element.put("scope", scope);
    }
    element
}

impl Writer<'_> {
    pub fn markup(&mut self, parent: &mut Element, markup: &str) {
        let soup = Soup::parse(&visible(markup));
        self.nodes(parent, &soup, 0);
    }

    fn nodes(&mut self, parent: &mut Element, soup: &Soup, id: Id) {
        for &child in soup.children(id) {
            self.node(parent, soup, child);
        }
    }

    fn node(&mut self, parent: &mut Element, soup: &Soup, id: Id) {
        let Some(name) = soup.name(id) else {
            if !matches!(soup.string_kind(id), Some(StrKind::Comment | StrKind::Doctype | StrKind::Instruction)) {
                parent.push_text(&super::clean(soup.string(id).unwrap_or_default()));
            }
            return;
        };
        if DROPPED.contains(&name) {
            return;
        }
        let around = parent.name.as_str();
        let in_phrase = PHRASES.contains(&around);
        let is_block = matches!(name, "blockquote" | "details" | "div" | "ol" | "p" | "pre" | "table" | "ul" | "li");
        if !TAGS.contains(&name)
            || parents(name).is_some_and(|parents| !parents.contains(&around))
            || in_phrase && is_block
            || name == "a" && around == "a"
        {
            return self.nodes(parent, soup, id);
        }
        match name {
            "li" if !matches!(around, "ol" | "ul") => {
                let mut item = element(soup, id, name);
                self.nodes(&mut item, soup, id);
                parent.push(Element::new("ul").with(item));
            }
            "ol" | "ul" => {
                let mut list = element(soup, id, name);
                for &child in soup.children(id) {
                    if soup.name(child).is_none() && pyext::strip(soup.string(child).unwrap_or_default()).is_empty() {
                        continue;
                    }
                    if soup.name(child) == Some("li") {
                        self.node(&mut list, soup, child);
                        continue;
                    }
                    let mut item = Element::new("li");
                    self.node(&mut item, soup, child);
                    list.push(item);
                }
                parent.push(list);
            }
            "eq" => self.formula(parent, &soup.text(id, "", false), false),
            "img" => {
                let name = visible(&attribute(soup, id, "alt"));
                if let Some(source) = self.pictures.at(&attribute(soup, id, "src")) {
                    let title = visible(&attribute(soup, id, "title"));
                    let mut image = Element::new("img").set("src", source).set("alt", name);
                    if !title.is_empty() {
                        image.put("title", title);
                    }
                    parent.push(image);
                } else {
                    parent.push_lines(&super::clean(&name));
                }
            }
            "a" => {
                let Some(mut link) = self.link(&attribute(soup, id, "href")) else {
                    return self.nodes(parent, soup, id);
                };
                let title = visible(&attribute(soup, id, "title"));
                if !title.is_empty() {
                    link.put_second("title", title);
                }
                self.nodes(&mut link, soup, id);
                parent.push(link);
            }
            _ => {
                let mut element = element(soup, id, name);
                if !matches!(name, "br" | "col") {
                    self.nodes(&mut element, soup, id);
                }
                parent.push(element);
            }
        }
    }
}

/// The name of a language for a class.
pub fn language(name: &str) -> Option<String> {
    let name = pyext::strip(name).to_lowercase().replace('_', "-");
    re!(r"^[a-z0-9][a-z0-9-]{0,31}\Z").is_match(&name).then_some(name)
}

//! What the styles of an OpenDocument file say about its texts.

use std::collections::{HashMap, HashSet};

use blocks::span::Styles;
use pyext::casefold;
use pyext::log::Logger;
use xml::Element;

use super::{DRAW, FO, PRESENTATION, STYLE, TABLE, TEXT};

/// What a style changes: which looks it sets, and those of them that it turns
/// on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Change {
    set: Styles,
    on: Styles,
}

impl Change {
    fn add(&mut self, style: Styles, is_on: bool) {
        self.set = self.set.with(style);
        if is_on {
            self.on = self.on.with(style);
        }
    }

    fn over(self, before: Styles) -> Styles {
        before.without(self.set).with(self.on)
    }

    fn after(self, before: Self) -> Self {
        Self { set: before.set.with(self.set), on: self.over(before.on) }
    }
}

struct Style {
    parent: String,
    display_name: String,
    change: Change,
    master_page: Option<String>,
    shows_table: Option<bool>,
    shows_page: Option<bool>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Level {
    pub is_ordered: bool,
    pub start: i64,
}

const BULLETS: Level = Level { is_ordered: false, start: 1 };

#[derive(Default)]
pub struct StyleSheet<'a> {
    styles: HashMap<(&'a str, &'a str), Style>,
    defaults: HashMap<&'a str, Change>,
    lists: HashMap<&'a str, HashMap<i64, Level>>,
    masters: Vec<(&'a str, &'a Element)>,
}

fn is_bold(weight: &str) -> bool {
    let weight = casefold(pyext::strip(weight));
    let number = Some(&weight).filter(|w| w.len() <= 4 && w.bytes().all(|c| c.is_ascii_digit()));
    match number.and_then(|w| w.parse::<u32>().ok()).filter(|w| (1..=1000).contains(w)) {
        Some(weight) => weight >= 600,
        None => weight == "bold",
    }
}

fn change(style: &Element) -> Change {
    let mut out = Change::default();
    let Some(properties) = style.child(STYLE, "text-properties") else { return out };
    if let Some(weight) = properties.attr_ns(FO, "font-weight") {
        out.add(Styles::BOLD, is_bold(weight));
    }
    if let Some(look) = properties.attr_ns(FO, "font-style") {
        out.add(Styles::ITALIC, ["italic", "oblique"].contains(&casefold(look).as_str()));
    }
    if let Some(line) = properties.attr_ns(STYLE, "text-underline-style") {
        out.add(Styles::UNDERLINE, casefold(line) != "none");
    }
    if let Some(line) = properties.attr_ns(STYLE, "text-line-through-style") {
        out.add(Styles::STRIKETHROUGH, casefold(line) != "none");
    }
    let position = casefold(pyext::strip(properties.attr_ns(STYLE, "text-position").unwrap_or_default()));
    if !position.is_empty() {
        let raised = pyext::parse_float(position.split('%').next().unwrap_or_default()).unwrap_or(0.0);
        out.add(Styles::SUPERSCRIPT, position.starts_with("super") || raised > 0.0);
        out.add(Styles::SUBSCRIPT, position.starts_with("sub") || raised < 0.0);
    }
    out
}

fn levels(list: &Element) -> HashMap<i64, Level> {
    let mut out = HashMap::new();
    for e in list.elements() {
        if !["list-level-style-number", "list-level-style-bullet", "list-level-style-image"].contains(&&*e.name) {
            continue;
        }
        let number = |name| e.attr_ns(TEXT, name).map_or(Some(1), crate::int).unwrap_or(1).max(1);
        let is_ordered = &*e.name == "list-level-style-number" && e.attr_ns(STYLE, "num-format") != Some("");
        out.insert(number("level") - 1, Level { is_ordered, start: number("start-value") });
    }
    out
}

impl<'a> StyleSheet<'a> {
    /// Adds the styles of a file. They come before those of the same name.
    pub fn add(&mut self, root: &'a Element) {
        for e in std::iter::once(root).chain(root.descendants()) {
            let name = e.attr_ns(STYLE, "name").filter(|name| !name.is_empty());
            let family = e.attr_ns(STYLE, "family").filter(|family| !family.is_empty());
            if e.is(STYLE, "default-style")
                && let Some(family) = family
            {
                self.defaults.insert(family, change(e));
            } else if e.is(STYLE, "style")
                && let (Some(name), Some(family)) = (name, family)
            {
                let get = |name| e.attr_ns(STYLE, name).map(str::to_string);
                let differs = |part, ns, name, off| Some(casefold(e.child(STYLE, part)?.attr_ns(ns, name)?) != off);
                let style = Style {
                    parent: get("parent-style-name").unwrap_or_default(),
                    display_name: get("display-name").unwrap_or_default(),
                    change: change(e),
                    master_page: get("master-page-name"),
                    shows_table: differs("table-properties", TABLE, "display", "false"),
                    shows_page: differs("drawing-page-properties", PRESENTATION, "visibility", "hidden"),
                };
                self.styles.insert((family, name), style);
            } else if e.is(TEXT, "list-style")
                && let Some(name) = name
            {
                self.lists.insert(name, levels(e));
            } else if e.is(STYLE, "master-page")
                && let Some(name) = name
            {
                match self.masters.iter_mut().find(|(known, _)| *known == name) {
                    Some(known) => known.1 = e,
                    None => self.masters.push((name, e)),
                }
            }
        }
    }

    /// A style and those it is made from. The last one may not be there.
    fn chain<'b>(&'b self, family: &'b str, name: &'b str) -> impl Iterator<Item = (&'b str, Option<&'b Style>)> {
        let mut seen = HashSet::new();
        let mut next = Some(name);
        std::iter::from_fn(move || {
            let name = next.take().filter(|name| !name.is_empty())?;
            if !seen.insert(name) {
                Logger("office").warning(&format!("the style {name:?} is made from itself"));
                return None;
            }
            let style = self.styles.get(&(family, name));
            next = style.map(|style| style.parent.as_str());
            Some((name, style))
        })
    }

    fn find<T>(&self, family: &str, name: &str, get: impl Fn(&Style) -> Option<T>) -> Option<T> {
        self.chain(family, name).find_map(|(_, style)| get(style?))
    }

    /// The look of a text of this style, inside one that looks another way.
    pub fn look(&self, family: &str, name: Option<&str>, outside: Styles) -> Styles {
        let mut out = Change::default();
        for (_, style) in self.chain(family, name.unwrap_or_default()) {
            if let Some(style) = style {
                out = out.after(style.change);
            }
        }
        let default = self.defaults.get(family).copied().unwrap_or_default();
        out.after(default).over(outside)
    }

    /// The kind of page that a paragraph asks for.
    pub fn master_name(&self, paragraph: &Element) -> Option<String> {
        self.find("paragraph", paragraph.attr_ns(TEXT, "style-name")?, |style| style.master_page.clone())
    }

    /// Whether a paragraph is the title of the document.
    pub fn is_title(&self, paragraph: &Element) -> bool {
        let is_title = |name: &str| {
            let name = name.replace("_20_", " ").replace('_', " ");
            ["title", "document title", "标题"].contains(&casefold(pyext::strip(&name)).as_str())
        };
        self.chain("paragraph", paragraph.attr_ns(TEXT, "style-name").unwrap_or_default())
            .any(|(name, style)| is_title(name) || style.is_some_and(|style| is_title(&style.display_name)))
    }

    /// How the items of a list are marked. `None` if they are not.
    pub fn list_level(&self, name: Option<&str>, depth: usize) -> Option<Level> {
        match name.and_then(|name| self.lists.get(name)) {
            Some(levels) if levels.is_empty() => None,
            Some(levels) => Some(levels.get(&(depth as i64)).copied().unwrap_or(BULLETS)),
            None => Some(BULLETS),
        }
    }

    /// Whether a sheet is not hidden.
    pub fn shows_table(&self, table: &Element) -> bool {
        table.attr_ns(TABLE, "display").is_none_or(|value| casefold(value) != "false")
            && self
                .find("table", table.attr_ns(TABLE, "style-name").unwrap_or_default(), |style| style.shows_table)
                .unwrap_or(true)
    }

    /// Whether a slide is not hidden.
    pub fn shows_page(&self, page: &Element) -> bool {
        if let Some(value) = page.attr_ns(PRESENTATION, "visibility") {
            return casefold(value) != "hidden";
        }
        let name = page.attr_ns(DRAW, "style-name").unwrap_or_default();
        self.find("drawing-page", name, |style| style.shows_page).unwrap_or(true)
    }

    /// The kind of page of this name, or the first one.
    pub fn master(&self, name: Option<&str>) -> Option<&'a Element> {
        let found = self.masters.iter().find(|(known, _)| Some(*known) == name).or(self.masters.first());
        found.map(|(_, page)| *page)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn inherited_looks() {
        let data = format!(
            r#"<a xmlns:s="{STYLE}" xmlns:f="{FO}"><s:default-style s:family="text"><s:text-properties
            f:font-weight="700"/></s:default-style><s:style s:name="A" s:family="text"><s:text-properties
            f:font-style="italic" s:text-position="super 58%"/></s:style><s:style s:name="B" s:family="text"
            s:parent-style-name="A"><s:text-properties f:font-weight="400" s:text-position="-33% 58%"/></s:style>
            <s:style s:name="My_20_Title" s:family="paragraph" s:display-name="My Title"
            s:parent-style-name="Title"/></a>"#
        );
        let root = xml::parse(data.as_bytes()).unwrap();
        let mut sheet = StyleSheet::default();
        sheet.add(&root);
        assert_eq!(sheet.look("text", None, Styles::NONE), Styles::BOLD);
        let look = Styles::BOLD.with(Styles::ITALIC).with(Styles::SUPERSCRIPT);
        assert_eq!(sheet.look("text", Some("A"), Styles::NONE), look);
        let look = Styles::ITALIC.with(Styles::SUBSCRIPT).with(Styles::UNDERLINE);
        assert_eq!(sheet.look("text", Some("B"), Styles::UNDERLINE.with(Styles::SUPERSCRIPT)), look);
        let paragraph = format!(r#"<p xmlns:t="{TEXT}" t:style-name="My_20_Title"/>"#);
        assert!(sheet.is_title(&xml::parse(paragraph.as_bytes()).unwrap()));
    }
}

//! The part of CSS that says how text looks and what is hidden.

use std::collections::HashMap;

use blocks::span::Styles;

use crate::tree::{Id, Tree};

/// How the text in an element looks, and whether it shows.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub styles: Styles,
    /// The element is not there, with all that is in it.
    pub is_gone: bool,
    /// Its text does not show; that of elements in it may.
    pub is_hidden: bool,
}

const FIELDS: usize = 9;
const LOOKS: [Styles; 6] =
    [Styles::BOLD, Styles::ITALIC, Styles::UNDERLINE, Styles::STRIKETHROUGH, Styles::SUPERSCRIPT, Styles::SUBSCRIPT];
const BOLD: usize = 0;
const ITALIC: usize = 1;
const UNDERLINE: usize = 2;
const STRIKE: usize = 3;
const SUPER: usize = 4;
const SUB: usize = 5;
const DISPLAY: usize = 6;
const VISIBILITY: usize = 7;
const OPACITY: usize = 8;

/// What declarations say: whether it is important, and the value.
type Declared = [Option<(bool, bool)>; FIELDS];

fn weight(value: &str) -> Option<bool> {
    match value {
        "bold" | "bolder" => return Some(true),
        "normal" | "lighter" => return Some(false),
        _ => {}
    }
    let is_number = value.bytes().all(|c| c.is_ascii_digit()) && (1..=4).contains(&value.len());
    let weight = value.parse::<u32>().ok().filter(|weight| is_number && (1..=1000).contains(weight));
    weight.map(|weight| weight >= 600)
}

fn read_declarations(text: &str) -> Declared {
    let mut out = Declared::default();
    for part in text.split(';') {
        let Some((name, value)) = part.split_once(':') else { continue };
        let name = pyext::casefold(pyext::strip(name));
        let important = pyext::re!(r"(?i)!\s*important\s*$").find(value);
        let is_important = important.is_some();
        let value = pyext::casefold(pyext::strip(&value[..important.map_or(value.len(), |found| found.start)]));
        let mut set = |field: usize, value: bool| {
            if out[field].is_none_or(|(old, _)| is_important || !old) {
                out[field] = Some((is_important, value));
            }
        };
        match name.as_str() {
            "font-weight" => weight(&value).into_iter().for_each(|is_bold| set(BOLD, is_bold)),
            "font-style" => set(ITALIC, value == "italic" || value == "oblique"),
            "text-decoration" | "text-decoration-line" => {
                set(UNDERLINE, value.contains("underline"));
                set(STRIKE, value.contains("line-through"));
            }
            "vertical-align" => {
                set(SUPER, value == "super" || value == "text-top");
                set(SUB, value == "sub" || value == "text-bottom");
            }
            "display" => set(DISPLAY, value == "none"),
            "visibility" => match value.as_str() {
                "hidden" | "collapse" => set(VISIBILITY, true),
                "visible" | "initial" => set(VISIBILITY, false),
                _ => {}
            },
            "opacity" => pyext::parse_float(&value).into_iter().for_each(|value| set(OPACITY, value <= 0.0)),
            _ => {}
        }
    }
    out
}

/// For each field whether it is important, where it was declared, the value.
#[derive(Clone, Debug, Default)]
struct Rule([Option<(bool, usize, bool)>; FIELDS]);

impl Rule {
    fn add(&mut self, declared: &Declared, order: usize) {
        for (slot, new) in self.0.iter_mut().zip(declared) {
            if let Some((is_important, value)) = *new
                && slot.is_none_or(|(old, before, _)| (is_important, order) >= (old, before))
            {
                *slot = Some((is_important, order, value));
            }
        }
    }
}

/// The rules for elements by name, by class, or by both.
#[derive(Clone, Debug, Default)]
pub struct Stylesheet {
    names: HashMap<String, Rule>,
    classes: HashMap<String, Rule>,
    both: HashMap<(String, String), Rule>,
    order: usize,
}

impl Stylesheet {
    pub fn add(&mut self, css: &str) {
        let css = pyext::re!(r"(?s)/\*.*?\*/").sub("", css);
        for part in css.split('}') {
            let Some((selectors, declarations)) = part.split_once('{') else { continue };
            let declared = read_declarations(declarations);
            if declared.iter().all(Option::is_none) {
                continue;
            }
            for selector in selectors.split(',') {
                let selector = pyext::strip(selector);
                if selector.is_empty() || selector.contains([' ', '>', '+', '~', ':', '[', '#']) {
                    continue;
                }
                let rule = match selector.split_once('.') {
                    None => self.names.entry(pyext::casefold(selector)).or_default(),
                    Some((_, class)) if class.is_empty() || class.contains('.') => continue,
                    Some(("", class)) => self.classes.entry(class.into()).or_default(),
                    Some((name, class)) => self.both.entry((pyext::casefold(name), class.into())).or_default(),
                };
                rule.add(&declared, self.order);
                self.order += 1;
            }
        }
    }

    /// How an element looks inside one that looks like `outer`.
    pub fn look(&self, tree: &Tree, id: Id, outer: Look) -> Look {
        let name = tree.name(id);
        let of_tag = match name {
            "b" | "strong" => Styles::BOLD,
            "cite" | "dfn" | "em" | "i" | "var" => Styles::ITALIC,
            "del" | "s" | "strike" => Styles::STRIKETHROUGH,
            "sup" => Styles::SUPERSCRIPT,
            "sub" => Styles::SUBSCRIPT,
            _ => Styles::NONE,
        };
        let mut rules: Vec<(u32, &Rule)> = self.names.get(name).map(|rule| (1, rule)).into_iter().collect();
        if !(self.classes.is_empty() && self.both.is_empty()) {
            for class in pyext::split_ws(tree.attr(id, "class").unwrap_or_default()) {
                rules.extend(self.classes.get(class).map(|rule| (10, rule)));
                rules.extend(self.both.get(&(name.into(), class.into())).map(|rule| (11, rule)));
            }
        }
        let inline = tree.attr(id, "style").map(read_declarations).unwrap_or_default();
        let value = |field: usize| {
            let declared = rules.iter().filter_map(|(weight, rule)| {
                rule.0[field].map(|(is_important, order, value)| ((is_important, *weight, order), value))
            });
            let own = inline[field].map(|(is_important, value)| ((is_important, 1000, self.order), value));
            declared.chain(own).max_by_key(|(key, _)| *key).map(|(_, value)| value)
        };
        let mut styles = outer.styles.with(of_tag);
        for (field, style) in LOOKS.into_iter().enumerate() {
            styles = match value(field) {
                Some(true) => styles.with(style),
                Some(false) => styles.without(style),
                None => styles,
            };
        }
        let is_marked = tree.attr(id, "hidden").is_some()
            || tree.attr(id, "aria-hidden").is_some_and(|value| pyext::casefold(value) == "true");
        Look {
            styles,
            is_gone: is_marked || value(DISPLAY) == Some(true) || value(OPACITY) == Some(true),
            is_hidden: value(VISIBILITY).unwrap_or(outer.is_hidden),
        }
    }

    /// The text of an element without what is hidden, as it stands there.
    pub fn visible_text(&self, tree: &Tree, id: Id, look: Look) -> String {
        let mut out = String::new();
        self.collect_visible(tree, id, look, &mut out);
        out
    }

    fn collect_visible(&self, tree: &Tree, id: Id, look: Look, out: &mut String) {
        if !look.is_hidden {
            out.push_str(tree.text(id));
        }
        for child in tree.nodes(id) {
            if tree.is_element(child) {
                let look = self.look(tree, child, look);
                if !look.is_gone {
                    self.collect_visible(tree, child, look, out);
                }
            } else if !look.is_hidden {
                out.push_str(&tree.entity(child));
            }
            if !look.is_hidden {
                out.push_str(tree.tail(child));
            }
        }
    }

    /// The look of an element that stands in the elements `chain`, from the
    /// outermost. `None` if one of them is gone.
    pub fn look_in(&self, tree: &Tree, chain: &[Id]) -> Option<Look> {
        chain.iter().try_fold(Look::default(), |outer, id| {
            let look = self.look(tree, *id, outer);
            (!look.is_gone).then_some(look)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rules_count_by_weight_and_order() {
        let mut sheet = Stylesheet::default();
        sheet.add("p { font-weight: 700 !important } .a { font-weight: normal; font-style: italic } p.a{display:none}");
        let mut tree = Tree::default();
        let id = tree.element("P");
        tree.set(id, "class", "a");
        tree.set(id, "style", "text-decoration: underline; display: block");
        let look = sheet.look(&tree, id, Look::default());
        assert_eq!(look.styles, Styles::BOLD.with(Styles::ITALIC).with(Styles::UNDERLINE));
        assert!(!look.is_gone);
    }
}

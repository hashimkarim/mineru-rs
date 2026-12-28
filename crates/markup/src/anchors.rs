//! Names for headings and notes, and where links in a document lead.

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use crate::project::{BLOCKS, HEADINGS, SKIPPED, XML_ID, one_space};
use crate::style::{Look, Stylesheet};
use crate::tree::{Id, Tree};

/// The `id` of an element, without spaces around it.
pub fn element_id(tree: &Tree, id: Id) -> Option<&str> {
    let values = ["id", XML_ID].into_iter().filter_map(|name| tree.attr(id, name));
    values.into_iter().find(|value| !value.is_empty()).map(pyext::strip).filter(|value| !value.is_empty())
}

pub fn name(prefix: &str, key: &str, identity: &str) -> String {
    let digest = Sha256::digest(format!("{key}#{identity}"));
    let code: String = digest.iter().take(10).map(|byte| format!("{byte:02x}")).collect();
    format!("{prefix}-{code}")
}

/// The elements around one and itself, from the outermost.
fn chain(tree: &Tree, id: Id) -> Vec<Id> {
    let mut out: Vec<Id> = std::iter::once(id).chain(tree.ancestors(id)).collect();
    out.reverse();
    out
}

/// What a kind of document has of its own.
pub trait Policy {
    const PREFIX: &'static str;
    /// Whether what is around the body can hide text, and which spaces count.
    const IS_XHTML: bool;

    fn heading_identity(tree: &Tree, id: Id, number: usize) -> String;
    fn note_identity(tree: &Tree, id: Id, number: usize) -> String;
    /// Whether an element is a note whose text will be there.
    fn is_note(tree: &Tree, id: Id, sheet: &Stylesheet) -> bool;
}

fn visible_line<P: Policy>(tree: &Tree, id: Id, sheet: &Stylesheet) -> String {
    let mut chain = chain(tree, id);
    if P::IS_XHTML
        && let Some(body) = chain[..chain.len() - 1].iter().position(|id| tree.name(*id) == "body")
    {
        chain.drain(..body);
    }
    let Some(look) = sheet.look_in(tree, &chain) else { return String::new() };
    let text = sheet.visible_text(tree, id, look);
    if P::IS_XHTML {
        pyext::strip(&one_space(&soup::unescape(&text))).into()
    } else {
        pyext::split_ws(&text).collect::<Vec<_>>().join(" ")
    }
}

/// The names in one document.
#[derive(Clone, Debug, Default)]
pub struct Anchors {
    headings: HashMap<Id, String>,
    notes: HashMap<Id, String>,
    /// The first heading.
    pub start: Option<String>,
    /// What stands at an `id`.
    targets: HashMap<String, String>,
    labels: HashMap<String, String>,
}

impl Anchors {
    pub fn new<P: Policy>(tree: &Tree, root: Id, sheet: &Stylesheet, key: &str) -> Self {
        let mut out = Self::default();
        let headings = tree.all(root).filter(|id| HEADINGS.contains(&tree.name(*id)));
        let headings = headings.map(|id| (id, visible_line::<P>(tree, id, sheet))).filter(|(_, text)| !text.is_empty());
        for (number, (id, label)) in headings.enumerate() {
            let anchor = name(P::PREFIX, key, &P::heading_identity(tree, id, number));
            out.start.get_or_insert_with(|| anchor.clone());
            out.labels.insert(anchor.clone(), label);
            out.headings.insert(id, anchor);
        }
        for (number, id) in tree.all(root).filter(|id| P::is_note(tree, *id, sheet)).enumerate() {
            out.notes.insert(id, name(P::PREFIX, key, &P::note_identity(tree, id, number)));
        }
        for id in tree.all(root) {
            if let Some(fragment) = element_id(tree, id)
                && !out.targets.contains_key(fragment)
                && let Some(anchor) = out.target_at(tree, id)
            {
                let anchor = anchor.to_string();
                out.targets.insert(fragment.into(), anchor);
            }
        }
        out
    }

    fn own(&self, id: Id) -> Option<&str> {
        self.headings.get(&id).or_else(|| self.notes.get(&id)).map(String::as_str)
    }

    /// The name of the element, of the nearest around it or the first in it.
    fn target_at(&self, tree: &Tree, id: Id) -> Option<&str> {
        if self.headings.is_empty() && self.notes.is_empty() {
            return None;
        }
        let around = std::iter::once(id).chain(tree.ancestors(id)).find_map(|id| self.own(id));
        around.or_else(|| tree.inner(id).find_map(|id| self.own(id)))
    }

    /// Names a place that has none, for the `id` of an element whose text is
    /// there. `old` is the name of that place.
    pub fn add_text<P: Policy>(&mut self, key: &str, fragment: &str, old: Option<&str>) -> Option<String> {
        if self.targets.contains_key(fragment) {
            return None;
        }
        let anchor = old.map_or_else(|| name(P::PREFIX, key, &format!("text-{fragment}")), str::to_string);
        self.targets.insert(fragment.into(), anchor.clone());
        Some(anchor)
    }

    pub fn heading(&self, id: Id) -> Option<&str> {
        self.headings.get(&id).map(String::as_str)
    }

    pub fn label(&self, anchor: &str) -> Option<&str> {
        self.labels.get(anchor).map(String::as_str)
    }

    pub fn note(&self, id: Id) -> Option<&str> {
        self.notes.get(&id).map(String::as_str)
    }

    pub fn target(&self, fragment: &str) -> Option<&str> {
        self.targets.get(fragment).map(String::as_str)
    }
}

/// Whether an element is a footnote or an endnote.
pub fn is_note(tree: &Tree, id: Id) -> bool {
    let words = |name: &str| crate::formula::words(tree, id, name);
    let folded = pyext::casefold(tree.attr(id, "data-block-type").unwrap_or_default());
    if folded == "page_footnote" || words("class").iter().any(|word| word == "docvortex-page-footnote") {
        return true;
    }
    let is_type = |name: &str| {
        let bare = match name.strip_prefix('{') {
            Some(name) => name.rsplit_once('}').map_or(name, |(_, name)| name),
            None => name.split_once(':').map_or(name, |(_, name)| name),
        };
        bare == "type"
    };
    let mut types = tree.attrs(id).iter().filter(|(name, _)| is_type(name));
    words("role").iter().any(|word| ["doc-footnote", "doc-endnote"].contains(&word.as_str()))
        || types.any(|(_, value)| {
            let value = pyext::casefold(value);
            pyext::split_ws(&value).any(|word| ["footnote", "endnote", "rearnote"].contains(&word))
        })
}

/// Names in HTML files.
pub struct Html;

impl Policy for Html {
    const PREFIX: &'static str = "html";
    const IS_XHTML: bool = false;

    fn heading_identity(tree: &Tree, id: Id, number: usize) -> String {
        let own = element_id(tree, id).map_or_else(|| format!("heading-{number}"), str::to_string);
        format!("heading-{own}-{number}")
    }

    fn note_identity(tree: &Tree, id: Id, number: usize) -> String {
        let own = element_id(tree, id).map_or_else(|| format!("note-{number}"), str::to_string);
        format!("note-{own}-{number}")
    }

    fn is_note(tree: &Tree, id: Id, sheet: &Stylesheet) -> bool {
        is_note(tree, id) && sheet.look_in(tree, &chain(tree, id)).is_some_and(|look| makes_text(tree, id, sheet, look))
    }
}

/// Whether an element will give a text that is not in another block.
fn makes_text(tree: &Tree, id: Id, sheet: &Stylesheet, look: Look) -> bool {
    const OTHERS: &[&str] = &["figure", "hr", "math", "ol", "pre", "svg", "table", "ul"];
    let shows = |text: &str| !look.is_hidden && !pyext::strip(text).is_empty();
    shows(tree.text(id))
        || tree.nodes(id).any(|child| {
            let makes = || {
                let look = sheet.look(tree, child, look);
                let has_text = || !pyext::strip(&sheet.visible_text(tree, child, look)).is_empty();
                match tree.name(child) {
                    _ if look.is_gone => false,
                    "p" => has_text(),
                    name if BLOCKS.contains(&name) => {
                        !OTHERS.contains(&name) && !HEADINGS.contains(&name) && makes_text(tree, child, sheet, look)
                    }
                    name => !SKIPPED.contains(&name) && has_text(),
                }
            };
            tree.is_element(child) && makes() || shows(tree.tail(child))
        })
}

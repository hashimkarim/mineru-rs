//! The names of the places in a book that links lead to.

use std::collections::{HashMap, HashSet};

use blocks::block::{Block, Kind};
use blocks::post::Page;
use pyext::re;

use crate::anchors::is_annotation;
use crate::html::visible;

pub struct Title {
    pub text: String,
    pub level: i64,
    pub id: String,
}

#[derive(Default)]
pub struct Anchors {
    /// By page, number and kind.
    blocks: HashMap<(usize, usize, Kind), String>,
    names: HashMap<String, String>,
    annotations: HashMap<String, String>,
    notes: HashSet<String>,
    pub titles: Vec<Title>,
}

fn key(anchor: Option<&str>) -> &str {
    pyext::strip(anchor.unwrap_or_default())
}

impl Anchors {
    pub fn new(pages: &[Page]) -> Self {
        let mut anchors = Self::default();
        let mut used = HashSet::from(["content-start".to_string()]);
        let mut id = |anchor: &str, other: String| {
            let name = visible(anchor);
            let name = re!(r"\s+").sub("-", pyext::strip(&name)).into_owned();
            let name = re!(r"[^\w.:-]+").sub("-", &name).trim_matches('-').to_string();
            let base = if name.is_empty() { other } else { name };
            let more = (2..).map(|number| format!("{base}-{number}"));
            let id = std::iter::once(base.clone()).chain(more).find(|id| !used.contains(id)).expect("there are more");
            used.insert(id.clone());
            id
        };
        let (mut texts, mut notes) = (0, 0);
        for (page, block) in pages.iter().flat_map(|page| page.blocks.iter().map(move |block| (page.index, block))) {
            let name = key(block.anchor.as_deref());
            let text = block.plain();
            let text = pyext::strip(&text);
            let id = match block.kind {
                Kind::DocTitle | Kind::ParagraphTitle if !text.is_empty() => {
                    let id = id(name, format!("heading-{}", anchors.titles.len() + 1));
                    let level = block.level.unwrap_or(1);
                    anchors.titles.push(Title { text: text.into(), level, id: id.clone() });
                    id
                }
                Kind::Text if !text.is_empty() && !name.is_empty() => {
                    texts += 1;
                    id(name, format!("text-{texts}"))
                }
                Kind::PageFootnote if !text.is_empty() => {
                    notes += 1;
                    let id = id(name, format!("footnote-{notes}"));
                    anchors.notes.insert(id.clone());
                    id
                }
                _ => {
                    for child in block.children().iter().filter(|child| is_annotation(child.kind)) {
                        let name = key(child.anchor.as_deref());
                        let is_blank = pyext::strip(&child.plain()).is_empty();
                        if !name.is_empty() && !is_blank && !anchors.names.contains_key(name) {
                            let id = id(name, "annotation".into());
                            anchors.annotations.insert(name.into(), id.clone());
                            anchors.names.insert(name.into(), id);
                        }
                    }
                    continue;
                }
            };
            if !name.is_empty() {
                anchors.names.entry(name.into()).or_insert_with(|| id.clone());
            }
            anchors.blocks.insert((page, block.index.unwrap_or_default(), block.kind), id);
        }
        anchors
    }

    pub fn of_block(&self, page: usize, block: &Block) -> Option<&str> {
        self.blocks.get(&(page, block.index?, block.kind)).map(String::as_str)
    }

    pub fn get(&self, anchor: Option<&str>) -> Option<&str> {
        self.names.get(key(anchor)).map(String::as_str)
    }

    /// The name of a caption or note, the first time that it is there.
    pub fn take_annotation(&mut self, anchor: Option<&str>) -> Option<String> {
        self.annotations.remove(key(anchor))
    }

    pub fn is_note(&self, id: &str) -> bool {
        self.notes.contains(id)
    }
}

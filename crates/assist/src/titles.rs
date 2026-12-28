//! The levels of titles.

use blocks::block::Kind;
use blocks::post::Page;
use serde_json::Value;

use crate::{answer, joined, quoted};

/// Titles that belong together, by page and block.
pub struct Group {
    places: Vec<(usize, usize)>,
    texts: Vec<String>,
}

/// The titles between those of documents, whose level becomes 1.
pub fn groups(pages: &mut [Page]) -> Vec<Group> {
    let mut out = Vec::new();
    let mut group = Group { places: Vec::new(), texts: Vec::new() };
    for (at, page) in pages.iter_mut().enumerate() {
        for (number, block) in page.blocks.iter_mut().enumerate() {
            match block.kind {
                Kind::DocTitle => {
                    block.level = Some(1);
                    let next = Group { places: Vec::new(), texts: Vec::new() };
                    out.push(std::mem::replace(&mut group, next));
                }
                Kind::ParagraphTitle => {
                    group.places.push((at, number));
                    group.texts.push(block.plain());
                }
                _ => {}
            }
        }
    }
    out.push(group);
    out.retain(|group| !group.places.is_empty());
    out
}

impl Group {
    pub fn prompt(&self) -> String {
        let titles = joined(self.texts.iter().enumerate().map(|(i, text)| format!("\"{i}\": {}", quoted(text))));
        include_str!("titles.txt").replacen("{titles}", &format!("{{{titles}}}"), 1)
    }

    pub fn levels(&self, value: &Value) -> Option<Vec<i64>> {
        answer::levels(value, self.places.len())
    }

    pub fn put(&self, pages: &mut [Page], levels: &[i64]) {
        for ((page, block), level) in self.places.iter().zip(levels) {
            pages[*page].blocks[*block].level = Some((*level).max(2));
        }
    }
}

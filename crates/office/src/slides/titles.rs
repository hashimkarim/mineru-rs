//! Which paragraphs of a slide are titles: the port of `titles.py`.

use blocks::block::{Block, Kind};

/// What a paragraph is besides text.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Role {
    /// The title in the middle of a slide.
    Center,
    /// A title of this level.
    Title(i64),
    Subtitle,
}

impl Role {
    fn level(self) -> i64 {
        if let Self::Title(level) = self { level } else { 2 }
    }
}

/// A block of a slide, with how its text looks.
pub struct Made {
    pub block: Block,
    /// The size of its largest letters.
    pub size: Option<f64>,
    pub is_bold: bool,
    pub role: Option<Role>,
}

impl From<Block> for Made {
    fn from(block: Block) -> Self {
        Self { block, size: None, is_bold: false, role: None }
    }
}

impl Made {
    /// The size of text that is no title yet.
    fn text_size(&self, is_bold: bool) -> Option<f64> {
        let is_text = self.block.kind == Kind::Text && self.role.is_none() && self.is_bold == is_bold;
        self.size.filter(|_| is_text)
    }

    pub fn finish(self, is_first: bool) -> Block {
        let mut block = self.block;
        match self.role {
            Some(Role::Center) if is_first => (block.kind, block.level) = (Kind::DocTitle, Some(1)),
            Some(role @ (Role::Center | Role::Title(_))) => {
                (block.kind, block.level) = (Kind::ParagraphTitle, Some(role.level()));
            }
            Some(Role::Subtitle) | None => {}
        }
        block
    }
}

/// The size that most text has, the smallest of several.
fn usual(sizes: &[f64]) -> Option<f64> {
    let count = |size: f64| sizes.iter().filter(|other| **other == size).count();
    sizes.iter().copied().min_by(|a, b| count(*b).cmp(&count(*a)).then(a.total_cmp(b)))
}

/// Different sizes, the largest first.
fn sizes(all: impl Iterator<Item = f64>) -> Vec<f64> {
    let mut out: Vec<f64> = all.collect();
    out.sort_by(|a, b| b.total_cmp(a));
    out.dedup();
    out
}

/// Finds titles by their look.
pub fn find(blocks: &mut [Made]) {
    let body = usual(&blocks.iter().filter_map(|made| made.text_size(false)).collect::<Vec<_>>());
    let bold = sizes(blocks.iter().filter_map(|made| made.text_size(true)));
    if let Some(largest) = bold.first() {
        let mut found = blocks.iter_mut().filter(|made| made.text_size(true) == Some(*largest));
        if let (Some(only), None) = (found.next(), found.next())
            && body.is_none_or(|body| *largest >= body + 4.0)
            && bold.get(1).is_none_or(|second| *largest >= second + 2.0)
        {
            only.role = Some(Role::Title(2));
        }
    }
    let titles = blocks.iter().filter(|made| made.role.is_some_and(|role| role.level() == 2));
    let Some(upper) = titles.filter_map(|made| made.size).max_by(f64::total_cmp) else { return };
    let bold = blocks.iter().filter_map(|made| made.text_size(true)).filter(|size| *size < upper);
    let (Some(body), Some(size)) = (body, bold.max_by(f64::total_cmp)) else { return };
    if size >= body + 2.0 && upper >= size + 2.0 {
        for made in blocks.iter_mut().filter(|made| made.text_size(true) == Some(size)) {
            made.role = Some(Role::Title(3));
        }
    }
}

#[cfg(test)]
mod tests {
    use blocks::block::Content;

    use super::*;

    #[test]
    fn titles_by_size() {
        let made = |size, is_bold| Made {
            size: Some(size),
            is_bold,
            ..Block::new(Kind::Text, None, Content::Spans(Vec::new())).into()
        };
        let mut all = [made(30.0, true), made(12.0, false), made(20.0, true), made(20.0, true), made(12.0, false)];
        find(&mut all);
        assert_eq!(all.map(|made| made.role), [2, 0, 3, 3, 0].map(|n| (n > 0).then_some(Role::Title(n))));
    }
}

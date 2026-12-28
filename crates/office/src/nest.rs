//! Lists or tables of contents, one in the other, of which some are open.

use blocks::block::{Block, Content};

#[derive(Default)]
pub struct Nest {
    /// Where the outer one is on the page.
    at: usize,
    /// How many are open.
    pub depth: usize,
}

fn inner(block: &mut Block) -> &mut Vec<Block> {
    let Content::Blocks(inner) = &mut block.content else { unreachable!("a list has blocks") };
    inner
}

impl Nest {
    /// What is in the one with this number, which is open.
    pub fn inside<'a>(&self, page: &'a mut [Block], number: usize) -> &'a mut Vec<Block> {
        let mut inside = inner(&mut page[self.at]);
        for _ in 0..number {
            inside = inner(inside.last_mut().expect("the list is open"));
        }
        inside
    }

    /// The one with this number, if it is open.
    pub fn get<'a>(&self, page: &'a mut [Block], number: usize) -> Option<&'a Block> {
        match number.checked_sub(1) {
            _ if number >= self.depth => None,
            None => page.get(self.at),
            Some(around) => self.inside(page, around).last(),
        }
    }

    /// Closes what is deeper than a level, and opens what is missing up to it.
    pub fn open(&mut self, page: &mut Vec<Block>, level: usize, make: impl Fn() -> Block) {
        self.depth = self.depth.min(level + 1);
        while self.depth <= level {
            if self.depth == 0 {
                self.at = page.len();
                page.push(make());
            } else {
                self.inside(page, self.depth - 1).push(make());
            }
            self.depth += 1;
        }
    }
}

//! Footnotes that the structure calls paragraphs.

use blocks::block::{BBox, Kind};
use native::geom;
use pdfdoc::paths::Orientation;
use pyext::re;

use super::spans::raised_numbers;
use super::{Assembler, Tagged, bbox, indices};

impl Assembler<'_> {
    /// Makes paragraphs notes that stand below a short line, with a raised
    /// number that also stands in the text above.
    pub(super) fn promote_notes(&mut self, blocks: &mut [Tagged]) {
        let is_candidate = |tagged: &Tagged| {
            tagged.block.kind == Kind::Text
                && bbox(tagged)[1] > 0.72
                && tagged.node.is_some_and(|id| self.node(id).role == "P")
                && re!(r"^[1-9]\d?(?!\d)").is_match(pyext::lstrip(&tagged.block.plain()))
        };
        let candidates: Vec<usize> = (0..blocks.len()).filter(|i| is_candidate(&blocks[*i])).collect();
        for &at in &candidates {
            if !self.is_note(blocks, at, &candidates) {
                continue;
            }
            blocks[at].block.kind = Kind::PageFootnote;
            let owned = blocks[at].node.and_then(|id| self.members.get(&id));
            for index in owned.into_iter().flat_map(|members| indices(members.iter())) {
                self.out.body.remove(&index);
            }
        }
    }

    fn numbers(&self, tagged: &Tagged) -> Vec<(usize, String)> {
        let members = tagged.node.and_then(|id| self.members.get(&id));
        members.map(|members| raised_numbers(members)).unwrap_or_default()
    }

    fn is_note(&self, blocks: &[Tagged], at: usize, candidates: &[usize]) -> bool {
        let note = &blocks[at];
        let Some((_, number)) = self.numbers(note).into_iter().find(|(start, _)| *start == 0) else { return false };
        let [width, height] = self.page.size;
        let (left, top) = (bbox(note)[0] * width, bbox(note)[1] * height);
        let owned = note.node.and_then(|id| self.members.get(&id));
        let mut chars = owned.into_iter().flat_map(|members| members.iter()).flat_map(|object| &object.chars);
        let em = chars.find_map(|c| c.loose).map_or(0.0, |b| geom::height(&b));
        let (rules, _) = self.drawings();
        let is_separator = |bar: &&BBox| {
            let gap = top - bar[3];
            let length = geom::width(bar);
            (bar[0] - left).abs() < em
                && 0.0 <= gap
                && gap <= 2.0 * em
                && 3.0 * em < length
                && length < 0.5 * width
        };
        let of = |orientation| rules.iter().filter(move |rule| rule.orientation == orientation).map(|rule| &rule.bbox);
        let is_free = |bar: &BBox| {
            let meets = |v: &BBox| {
                v[1] - 1.0 <= bar[3] && bar[3] <= v[3] + 1.0 && bar[0] - 1.0 <= v[0] && v[0] <= bar[2] + 1.0
            };
            let is_over = |b: &BBox| b[0] * width < bar[2] && b[2] * width > bar[0];
            let is_between = |(i, tagged): (usize, &Tagged)| {
                let b = bbox(tagged);
                i != at && bar[3] <= b[1] * height && b[1] * height < top && b[3] * height <= top && is_over(&b)
            };
            let is_in_table = |tagged: &Tagged| {
                let b = bbox(tagged);
                tagged.block.kind == Kind::Table
                    && b[1] * height - 1.0 <= bar[3]
                    && bar[3] <= b[3] * height + 1.0
                    && is_over(&b)
            };
            !of(Orientation::Vertical).any(meets)
                && !blocks.iter().enumerate().any(is_between)
                && !blocks.iter().any(is_in_table)
        };
        if !of(Orientation::Horizontal).filter(is_separator).any(is_free) {
            return false;
        }
        let refers = |tagged: &Tagged| {
            let kind = tagged.block.kind;
            (matches!(kind, Kind::Text | Kind::Caption | Kind::ImageCaption | Kind::TableCaption) || kind.is_title())
                && bbox(tagged)[3] < bbox(note)[1]
                && tagged.block.plain().contains(&number)
                && self.numbers(tagged).iter().any(|(_, other)| *other == number)
        };
        blocks.iter().enumerate().any(|(i, tagged)| !candidates.contains(&i) && refers(tagged))
    }
}

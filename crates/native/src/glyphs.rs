//! Sets of characters of a page, as ranges of their numbers.

use crate::model::{Char, Line};

/// Ascending ranges that do not touch.
pub type Glyphs = Vec<(usize, usize)>;

pub fn from_indices(indices: impl IntoIterator<Item = usize>) -> Glyphs {
    merge([indices.into_iter().map(|i| (i, i + 1)).collect()])
}

pub fn merge(sets: impl IntoIterator<Item = Glyphs>) -> Glyphs {
    let mut ranges: Glyphs = sets.into_iter().flatten().collect();
    ranges.sort_unstable();
    let mut out: Glyphs = Vec::with_capacity(ranges.len());
    for (start, end) in ranges {
        match out.last_mut() {
            Some(last) if start <= last.1 => last.1 = last.1.max(end),
            _ => out.push((start, end)),
        }
    }
    out
}

/// The visible characters.
pub fn of_chars<'a>(chars: impl IntoIterator<Item = &'a Char>) -> Glyphs {
    from_indices(chars.into_iter().filter(|c| !c.is_generated && c.is_visible()).map(|c| c.index))
}

pub fn of_line(line: &Line) -> Glyphs {
    if line.glyphs.is_empty() { of_chars(line.chars.iter().map(|c| &**c)) } else { line.glyphs.clone() }
}

pub fn of_lines(lines: &[&Line]) -> Glyphs {
    merge(lines.iter().map(|line| of_line(line)))
}

pub fn count(glyphs: &Glyphs) -> usize {
    glyphs.iter().map(|(start, end)| end - start).sum()
}

pub fn contains(glyphs: &Glyphs, index: usize) -> bool {
    glyphs.get(glyphs.partition_point(|(_, end)| *end <= index)).is_some_and(|(start, _)| *start <= index)
}

pub fn common(a: &Glyphs, b: &Glyphs) -> Glyphs {
    let (mut i, mut j) = (0, 0);
    let mut out = Vec::new();
    while let (Some(x), Some(y)) = (a.get(i), b.get(j)) {
        let (start, end) = (x.0.max(y.0), x.1.min(y.1));
        if start < end {
            out.push((start, end));
        }
        if x.1 <= y.1 { i += 1 } else { j += 1 }
    }
    out
}

pub fn overlap(a: &Glyphs, b: &Glyphs) -> bool {
    !common(a, b).is_empty()
}

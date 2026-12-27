//! Lines with characters whose value the file does not give, read from the
//! picture of the page: the port of `unicode_error_repair.py`.

use std::collections::{HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use pdfdoc::Document;
use pyext::difflib::{SequenceMatcher, Tag};
use smol_str::SmolStr;

use crate::geom::{self, BBox, Size};
use crate::lines;
use crate::model::{Char, Line, chars_of};

/// A line to be read.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub bbox: BBox,
    /// The turn that puts it upright.
    pub angle: i32,
}

pub trait Transcriber {
    /// The text of each line, where it can be read with certainty.
    fn read(&self, document: &Document, page: usize, size: Size, lines: &[Candidate]) -> Vec<Option<String>>;
}

/// The characters of a text that lack a value.
struct Unmapped(HashSet<usize>);

impl Unmapped {
    fn holds(&self, c: &Char) -> bool {
        self.0.contains(&c.index)
    }

    /// Has text, or ink where the text is missing.
    fn is_visible(&self, c: &Char) -> bool {
        c.has_text() || (self.holds(c) && c.tight.and_then(geom::coerce).is_some())
    }
}

/// The box of the visible characters, as high as the line.
fn visible_box(line: &Line, visible: &[&Arc<Char>], size: Size) -> Option<BBox> {
    let Some(bbox) = visible.iter().filter_map(|c| geom::coerce(c.bbox)).reduce(|a, b| geom::union(&a, &b)) else {
        return geom::clip(line.ink.and_then(geom::coerce).or_else(|| geom::coerce(line.bbox))?, size);
    };
    let [mut x0, mut y0, mut x1, mut y1] = bbox;
    if line.angle % 180 == 0 {
        (y0, y1) = (y0.min(line.bbox[1]), y1.max(line.bbox[3]));
    } else {
        (x0, x1) = (x0.min(line.bbox[0]), x1.max(line.bbox[2]));
    }
    geom::clip([x0, y0, x1, y1], size)
}

/// Spreads a transcription over the characters of a line. Gives those that change.
fn patches(old: &[Arc<Char>], text: &str, unmapped: &Unmapped) -> Vec<(usize, SmolStr)> {
    let mut patched: Vec<String> = old.iter().map(|c| c.text.to_string()).collect();
    let (mut kept, mut rest) = (0..old.len(), text);
    while let Some(c) = patched[kept.clone()].first().filter(|c| !c.is_empty()) {
        let Some(after) = rest.strip_prefix(&**c) else { break };
        rest = after;
        kept.start += 1;
    }
    while let Some(c) = patched[kept.clone()].last().filter(|c| !c.is_empty()) {
        let Some(before) = rest.strip_suffix(&**c) else { break };
        rest = before;
        kept.end -= 1;
    }
    let new: Vec<char> = rest.chars().collect();
    let middle: Option<Vec<char>> = old[kept.clone()].iter().map(|c| c.single()).collect();
    let changes: Vec<(Tag, Range<usize>, Range<usize>)> = match &middle {
        Some(middle) => SequenceMatcher::new(middle, &new, false).opcodes(),
        None => vec![(Tag::Replace, 0..kept.len(), 0..new.len())],
    };
    for (tag, from, to) in changes {
        let from = kept.start + from.start..kept.start + from.end;
        let part = &new[to];
        match tag {
            Tag::Equal => continue,
            Tag::Insert if from.start > 0 => patched[from.start - 1].extend(part),
            Tag::Insert => patched[0].insert_str(0, &part.iter().collect::<String>()),
            Tag::Delete | Tag::Replace => patched[from.clone()].iter_mut().for_each(String::clear),
        }
        if tag == Tag::Replace {
            let visible: Vec<usize> = from.clone().filter(|i| unmapped.is_visible(&old[*i])).collect();
            let slots = if visible.is_empty() { from.collect() } else { visible };
            for (at, slot) in slots.iter().enumerate() {
                // The last one takes all that is left.
                let end = if at + 1 == slots.len() { part.len() } else { part.len().min(at + 1) };
                patched[*slot] = part[at.min(end)..end].iter().collect();
            }
        }
    }
    let changed = old.iter().zip(patched).filter(|(c, new)| c.text != *new);
    changed.map(|(c, new)| (c.index, new.into())).collect()
}

/// Repairs the lines of a page and its characters.
pub fn repair(
    lines: &mut [Line],
    chars: &mut [Arc<Char>],
    document: &Document,
    index: usize,
    size: Size,
    unmapped: &[usize],
    transcriber: &dyn Transcriber,
) -> pdfium::Result<()> {
    let unmapped = Unmapped(unmapped.iter().copied().collect());
    let mut targets: Vec<(&mut Line, Range<usize>)> = Vec::new();
    let mut candidates = Vec::new();
    for line in lines {
        let is_visible = |c: &&Arc<Char>| unmapped.is_visible(c);
        if !line.chars.iter().any(|c| unmapped.holds(c) && is_visible(&c)) {
            continue;
        }
        let visible: Vec<&Arc<Char>> = line.chars.iter().filter(is_visible).collect();
        let Some(bbox) = visible_box(line, &visible, size) else { continue };
        let first = line.chars.iter().position(|c| is_visible(&c)).unwrap_or(0);
        let last = line.chars.iter().rposition(|c| is_visible(&c)).unwrap_or(0);
        candidates.push(Candidate { bbox, angle: line.angle });
        targets.push((line, first..last + 1));
    }
    if targets.is_empty() {
        return Ok(());
    }
    let mut found: HashMap<usize, SmolStr> = HashMap::new();
    let mut repaired = Vec::new();
    for ((line, part), text) in targets.into_iter().zip(transcriber.read(document, index, size, &candidates)) {
        let Some(text) = text.filter(|text| !text.is_empty() && text != pyext::strip(&line.text)) else { continue };
        found.extend(patches(&line.chars[part], &text, &unmapped));
        line.text = text;
        repaired.push(line);
    }
    if repaired.is_empty() {
        return Ok(());
    }
    // Which spaces belong between characters depends on their text.
    let Some(mut text) = document.read_text(index)?.map(|text| text.snapshot) else { return Ok(()) };
    for c in &mut text.chars {
        if let Some(new) = found.get(&c.index) {
            c.text = new.to_string();
        }
    }
    let new: HashMap<usize, Arc<Char>> = chars_of(text).into_iter().map(|c| (c.index, c)).collect();
    let replace = |chars: &mut [Arc<Char>]| {
        for c in chars {
            if let Some(new) = new.get(&c.index) {
                *c = new.clone();
            }
        }
    };
    if !found.is_empty() {
        replace(chars);
    }
    for line in repaired {
        replace(&mut line.chars);
        line.read_markers();
        line.ends_paragraph = lines::ends_sentence(line);
    }
    Ok(())
}

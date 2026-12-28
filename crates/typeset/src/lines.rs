//! Text broken into lines.

use std::collections::VecDeque;
use std::rc::Rc;

use crate::Failed;
use crate::fragment::{Fragment, Kind};
use crate::words::{self, Class, Piece, Word};

/// How far a line may be too long.
pub(crate) const TOLERANCE: f64 = 1e-6;

/// The part of its width that a blank may lose.
const SHRINKAGE: f64 = 0.05;

/// A line of text with several looks.
#[derive(Clone, Debug)]
pub(crate) struct Line {
    /// The width that is left; less than nothing if blanks have to shrink.
    pub extra: f64,
    pub word_count: usize,
    pub fragments: Vec<Fragment>,
    /// The largest size of text in it.
    pub size: f64,
    pub ascent: f64,
    pub descent: f64,
    /// The number of its first word in the paragraph.
    pub first: usize,
}

/// A word of text that has one look, with what `Class` says of it.
#[derive(Clone, Debug)]
pub(crate) struct PlainWord {
    pub piece: Piece,
    pub class: Class,
}

impl PlainWord {
    pub fn new(text: impl Into<String>, class: Class) -> PlainWord {
        PlainWord { piece: Piece::plain(text), class }
    }
}

/// The room that is left and the words.
pub(crate) type PlainLine = (f64, Vec<PlainWord>);

/// Largest size and reach of what is in a line.
#[derive(Clone, Copy)]
struct Extent {
    size: f64,
    ascent: f64,
    descent: f64,
}

impl Extent {
    fn add(&mut self, fragment: &Fragment, has_pictures: bool) {
        let (ascent, descent) = fragment.reach(has_pictures);
        self.size = self.size.max(fragment.look.size);
        self.ascent = self.ascent.max(ascent);
        self.descent = self.descent.min(descent);
    }
}

/// Breaks text with one look.
pub(crate) fn plain(look: &Fragment, words: Vec<PlainWord>, widths: [f64; 2]) -> Vec<PlainLine> {
    let mut words: VecDeque<PlainWord> = words.into();
    let mut lines: Vec<PlainLine> = Vec::new();
    let space = look.width(" ");
    let hyphen = look.width("-");
    let width_of = |text: &str| look.width(text);
    let mut line: Vec<PlainWord> = Vec::new();
    let mut used = -space;
    let mut is_forced = false;
    let mut most = widths[0];
    while let Some(mut word) = words.pop_front() {
        if word.piece.text.is_empty() && word.class.is_part() {
            is_forced = true;
        } else if word.piece.text.contains('\u{ad}') {
            word = PlainWord { piece: Piece::read(&word.piece.text), class: Class::Soft };
        }
        let width = width_of(&word.piece.text);
        let mut end = used + space + width;
        let limit = most + SHRINKAGE * space * line.len() as f64;
        let mut word = Some(word);
        if end > limit && !is_forced {
            let this = word.as_ref().expect("a word");
            if let Some(hyphens) = this.piece.hyphens.as_ref().filter(|_| this.class.is_soft()) {
                let halves = |start: f64, most: f64| {
                    let fits = |at: &&usize| start + width_of(&this.piece.text[..**at]) <= most;
                    let last = hyphens.iter().rev().find(fits)?;
                    Some(halves(&this.piece, hyphens, *last))
                };
                if let Some((head, tail)) = halves(used + space + hyphen - 1e-8, limit) {
                    words.push_front(tail);
                    words.push_front(head);
                    is_forced = true;
                    continue;
                }
                // It goes into the next line if a part of it fits there.
                let first = hyphens.first().map_or(f64::INFINITY, |&at| width_of(&this.piece.text[..at]));
                let next = widths[lines.len().min(1)];
                if !line.is_empty() && first + hyphen + 1e-8 <= next && halves(0.0 + hyphen - 1e-8, next).is_some() {
                    words.extend(word.take());
                    words.rotate_right(1);
                    is_forced = true;
                    end = used;
                }
            }
            if let Some(this) = &word
                && !this.class.is_part()
                && width > widths[lines.len().min(1)]
            {
                let parts = split_long(look, &this.piece.text, used + space, widths, lines.len());
                parts.into_iter().rev().for_each(|part| words.push_front(part));
                is_forced = true;
                continue;
            }
        }
        if end <= limit || line.is_empty() || is_forced {
            line.extend(word.filter(|word| !word.piece.text.is_empty()));
            if is_forced {
                is_forced = false;
                lines.push((most - end, std::mem::take(&mut line)));
                used = -space;
                most = widths[lines.len().min(1)];
            } else {
                used = end;
            }
        } else {
            lines.push((most - used, std::mem::take(&mut line)));
            line.extend(word);
            used = width;
            most = widths[lines.len().min(1)];
        }
    }
    if !line.is_empty() {
        lines.push((most - used, line));
    }
    lines
}

/// The two halves of a word at one of its soft hyphens.
fn halves(piece: &Piece, hyphens: &[usize], at: usize) -> (PlainWord, PlainWord) {
    let count = hyphens.iter().rposition(|&other| other == at).unwrap_or(0);
    let head = Piece { text: format!("{}-", &piece.text[..at]), hyphens: Some(hyphens[..count].to_vec()) };
    let tail = Piece {
        text: piece.text[at..].into(),
        hyphens: Some(hyphens[count + 1..].iter().map(|other| other - at).collect()),
    };
    let soft = |piece| PlainWord { piece, class: Class::Soft };
    (soft(head), soft(tail))
}

/// Splits a word that is wider than a line, wherever the lines end.
fn split_long(look: &Fragment, word: &str, mut used: f64, widths: [f64; 2], mut line: usize) -> Vec<PlainWord> {
    let mut parts = Vec::new();
    let mut text = String::new();
    for character in word.chars() {
        let width = look.look.font.char_width(character, look.look.size);
        used += width;
        if used > widths[line.min(1)] && (!text.is_empty() || width <= widths[(line + 1).min(1)]) {
            parts.push(PlainWord::new(std::mem::take(&mut text), Class::Part));
            line += 1;
            used = width;
        }
        text.push(character);
    }
    parts.push(PlainWord::new(text, Class::Last));
    parts
}

/// Breaks text with several looks. Also gives its words, with long ones split.
pub(crate) fn mixed(words: Vec<Word>, widths: [f64; 2], has_pictures: bool) -> Result<(Vec<Line>, Vec<Word>), Failed> {
    let mut rest: VecDeque<Word> = words.into();
    let mut done: Vec<Word> = Vec::new();
    let mut lines: Vec<Line> = Vec::new();
    let mut line: Vec<Fragment> = Vec::new();
    let (mut count, mut space, mut used, mut first) = (0, 0.0, 0.0, 0);
    let mut extent = Extent { size: 0.0, ascent: 0.0, descent: 0.0 };
    let mut most = widths[0];
    let to_front = |rest: &mut VecDeque<Word>, words: [Word; 3]| {
        words.into_iter().rev().for_each(|word| rest.push_front(word));
    };
    while let Some(word) = rest.pop_front() {
        // Python stops here when nothing follows the last soft hyphen of a word.
        let (Some((fragment, piece)), Some((last, _))) = (word.parts.first(), word.parts.last()) else {
            return Err(Failed);
        };
        if line.is_empty() {
            (count, space, used) = (0, 0.0, 0.0);
            let (ascent, descent) = last.look.font.reach(last.look.size);
            extent = Extent { size: last.look.size, ascent, descent };
        }
        let end = if word.width > 0.0 { used + space + word.width } else { used };
        let is_break = fragment.is_break();
        let mut limit = most;
        let mut shrinkable = space;
        for fragment in line.iter().filter(|fragment| fragment.is_text()) {
            let blanks = fragment.text.matches(' ').count();
            if blanks > 0 {
                shrinkable += blanks as f64 * fragment.width(" ");
            }
        }
        limit += shrinkable * SHRINKAGE;
        if !is_break && end > limit && !word.class.is_fixed() && !fragment.is_object() {
            let width = widths[lines.len().min(1)];
            if word.class.is_soft() {
                let (halves, to_hyphen) = words::hyphenate(&word, end, limit);
                if let Some((head, tail)) = halves {
                    to_front(&mut rest, [head, Word::injected(fragment), tail]);
                    continue;
                }
                if !done.is_empty()
                    && to_hyphen + 1e-8 <= width
                    && words::hyphenate(&word, word.width, width).0.is_some()
                {
                    let injected = Word::injected(fragment);
                    rest.push_front(word);
                    rest.push_front(injected);
                    continue;
                }
            }
            if !word.class.is_part() && word.width > width {
                let parts = words::split_long(&word, most - space - used, widths, lines.len());
                let injected = Word::injected(fragment);
                for (i, part) in parts.into_iter().enumerate().rev() {
                    if i == 0 {
                        rest.push_front(injected.clone());
                    }
                    rest.push_front(part);
                }
                continue;
            }
        }
        let has_space = word.class.has_space();
        if !(end > limit && count > 0 || is_break) {
            if !piece.text.is_empty() {
                count += 1;
            }
            extent.add(fragment, has_pictures);
            let shown = &piece.text;
            match line.last_mut() {
                Some(open) if open.is_like(fragment) => {
                    if space != 0.0 && !open.text.ends_with(' ') {
                        open.text.push(' ');
                    }
                    open.text += shown;
                }
                Some(_) => {
                    if space != 0.0
                        && let Some(text) = line.iter_mut().rev().find(|fragment| fragment.is_text())
                        && !text.text.ends_with(' ')
                    {
                        text.text.push(' ');
                    }
                    line.push(fragment.with_text(shown.clone()));
                }
                None => line.push(fragment.with_text(shown.clone())),
            }
            // As in ReportLab: the font of the last piece in the size of the first.
            space = if has_space { last.look.font.width(" ", fragment.look.size) } else { 0.0 };
            let mut has_more = false;
            for (fragment, piece) in &word.parts[1..] {
                has_more |= !piece.text.is_empty();
                line.push(fragment.with_text(piece.text.clone()));
                extent.add(fragment, has_pictures);
            }
            if shown.is_empty() && has_more {
                count += 1;
            }
            used = end;
            done.push(word);
            continue;
        }
        if is_break {
            line.push((**fragment).clone());
        }
        lines.push(Line {
            extra: most - used,
            word_count: count,
            fragments: std::mem::take(&mut line),
            size: extent.size,
            ascent: extent.ascent,
            descent: extent.descent,
            first,
        });
        first = done.len();
        most = widths[lines.len().min(1)];
        if !is_break {
            space = if has_space { last.width(" ") } else { 0.0 };
            used = word.width;
            count = 1;
            // The reach of the line before counts on if a picture comes first.
            extent.size = fragment.look.size;
            if !(has_pictures && fragment.as_picture().is_some()) {
                (extent.ascent, extent.descent) = fragment.reach(has_pictures);
            }
            for (i, (fragment, piece)) in word.parts.iter().enumerate() {
                line.push(fragment.with_text(piece.text.clone()));
                if i > 0 {
                    extent.add(fragment, has_pictures);
                }
            }
        }
        done.push(word);
    }
    if !line.is_empty() {
        lines.push(Line {
            extra: most - used,
            word_count: count,
            fragments: line,
            size: extent.size,
            ascent: extent.ascent,
            descent: extent.descent,
            first,
        });
    }
    Ok((lines, done))
}

/// A character of Chinese, Japanese or Korean text, or something else that
/// stands in it.
pub(crate) struct Unit {
    character: Option<char>,
    fragment: Rc<Fragment>,
    width: f64,
}

/// The units of a line and the room that is left.
type Break = (std::ops::Range<usize>, f64);

/// Characters that do not start a line.
const NOT_FIRST: &str =
    "!',.:;?!\")]、。」』】〕］】）々―ぁぃぅぇぉっゃゅょゎァィゥェォッャュョヮーヵヶ゛゜・ヽヾゝゞ―‐°′″℃￠％‰";

/// From here on characters are as wide as they are high.
const WIDE: char = '\u{3000}';

pub(crate) fn units(fragments: &[Rc<Fragment>]) -> Vec<Unit> {
    let mut units = Vec::new();
    for fragment in fragments {
        let (font, size) = (fragment.look.font, fragment.look.size);
        units.extend(fragment.text.chars().map(|character| Unit {
            character: Some(character),
            fragment: fragment.clone(),
            width: font.char_width(character, size),
        }));
        if fragment.text.is_empty() {
            let fragment = match &fragment.kind {
                Kind::Picture(picture) => {
                    Rc::new(Fragment { kind: Kind::Picture(picture.natural()), ..(**fragment).clone() })
                }
                _ => fragment.clone(),
            };
            let width = fragment.as_picture().map_or(0.0, |picture| picture.width);
            units.push(Unit { character: None, fragment, width });
        }
    }
    units
}

/// Where lines of such text end: their units and the room that is left.
/// The last line is one that nothing ended, unless there is no such line.
/// Pictures and ends of lines are looked at only if `has_objects`.
fn cjk_breaks(units: &mut [Unit], widths: [f64; 2], has_objects: bool) -> (Vec<Break>, bool) {
    let mut lines: Vec<Break> = Vec::new();
    let (mut start, mut at, mut used) = (0, 0, 0.0);
    let mut most = widths[0];
    while at < units.len() {
        if has_objects
            && used == 0.0
            && let Kind::Picture(picture) = &units[at].fragment.kind
            && let Some(picture) = picture.fitted(most)
        {
            units[at].width = picture.width;
            units[at].fragment = Rc::new(Fragment { kind: Kind::Picture(picture), ..(*units[at].fragment).clone() });
        }
        let Unit { mut character, mut width, .. } = units[at];
        at += 1;
        used += width;
        let is_forced = has_objects && units[at - 1].fragment.is_break();
        if !(used > most + TOLERANCE && used > 0.0 || is_forced) {
            continue;
        }
        let mut extra = most - used;
        if !is_forced {
            if character.is_some_and(|c| c < WIDE) {
                // Words of other scripts are kept whole if a break is not far.
                let is_place = |i: &usize| {
                    units[*i].character.is_some_and(|c| c >= WIDE || pyext::category(c) == "Zs") && i + 1 < at
                };
                if let Some(place) = ((start + at) / 2 + 1..at).rev().find(is_place) {
                    let next = place + 2;
                    extra += pyext::pysum(units[next.min(at)..at].iter().map(|unit| unit.width));
                    (character, width) = (units[place + 1].character, units[place + 1].width);
                    at = next;
                }
            }
            if !character.is_some_and(|c| NOT_FIRST.contains(c)) && at > start + 1 {
                at -= 1;
                extra += width;
            }
        }
        lines.push((start..at, extra));
        most = widths[lines.len().min(1)];
        start = at;
        used = 0.0;
    }
    let has_rest = if has_objects { start < units.len() } else { used > 0.0 };
    if has_rest {
        lines.push((start..units.len(), most - used));
    }
    (lines, has_rest)
}

/// Breaks such text with one look.
pub(crate) fn cjk_plain(look: &Rc<Fragment>, text: &str, widths: [f64; 2]) -> Vec<PlainLine> {
    let mut units = units(&[Rc::new(look.with_text(text))]);
    if text.is_empty() {
        return Vec::new();
    }
    let (lines, has_rest) = cjk_breaks(&mut units, widths, false);
    let count = lines.len();
    let shown = |(i, (range, extra)): (usize, Break)| {
        let is_last = has_rest && i + 1 == count;
        let text: String = units[range].iter().filter_map(|unit| unit.character).collect();
        let text = if is_last { text } else { pyext::strip(&text).to_string() };
        (extra, vec![PlainWord::new(text, Class::Plain)])
    };
    lines.into_iter().enumerate().map(shown).collect()
}

/// Breaks such text with several looks.
pub(crate) fn cjk_mixed(
    fragments: &[Rc<Fragment>],
    widths: [f64; 2],
    has_objects: bool,
    has_pictures: bool,
) -> Vec<Line> {
    let mut units = units(fragments);
    let (breaks, _) = cjk_breaks(&mut units, widths, has_objects);
    let line = |(range, extra): Break| {
        let mut extent = Extent { size: 0.0, ascent: 0.0, descent: 0.0 };
        let mut shown: Vec<Fragment> = Vec::new();
        for unit in &units[range] {
            extent.add(&unit.fragment, has_pictures);
            match shown.last_mut() {
                Some(last) if last.is_like(&unit.fragment) => last.text.extend(unit.character),
                _ => shown.push(unit.fragment.with_text(unit.character.map(String::from).unwrap_or_default())),
            }
        }
        let Extent { size, ascent, descent } = extent;
        Line { extra, word_count: 1, fragments: shown, size, ascent, descent, first: 0 }
    };
    breaks.into_iter().map(line).collect()
}

//! Text of several looks split into words, and long words into parts.

use std::rc::Rc;

use crate::fragment::{Fragment, Kind};

const SOFT_HYPHEN: char = '\u{ad}';

/// The blanks at which ReportLab splits text. A no-break space is not one of
/// them, but a zero width space is.
pub(crate) fn is_blank(c: char) -> bool {
    matches!(c, '\t'..='\r' | '\u{1c}'..=' ' | '\u{85}' | '\u{1680}' | '\u{2000}'..='\u{200b}')
        || matches!(c, '\u{2028}' | '\u{2029}' | '\u{202f}' | '\u{205f}' | '\u{3000}')
}

fn is_ascii_blank(c: char) -> bool {
    matches!(c, ' ' | '\t'..='\r')
}

/// The words of a text. Text with a no-break space is split by other rules:
/// there may be empty words at its ends.
pub(crate) fn split(text: &str) -> Vec<&str> {
    if !text.contains('\u{a0}') {
        return pyext::split_ws(text).collect();
    }
    let mut words = Vec::new();
    let mut rest = text;
    while let Some(start) = rest.find(is_blank) {
        words.push(&rest[..start]);
        rest = rest[start..].trim_start_matches(is_blank);
    }
    words.push(rest);
    words
}

/// Text without the soft hyphens in it, but with their places.
#[derive(Clone, Debug, Default)]
pub(crate) struct Piece {
    pub text: String,
    /// Places in bytes, if there may be some.
    pub hyphens: Option<Vec<usize>>,
}

impl Piece {
    pub fn plain(text: impl Into<String>) -> Piece {
        Piece { text: text.into(), hyphens: None }
    }

    /// Takes the soft hyphens out of a text.
    pub fn read(text: &str) -> Piece {
        if !text.contains(SOFT_HYPHEN) {
            return Piece::plain(text);
        }
        let mut piece = Piece { text: String::with_capacity(text.len()), hyphens: None };
        let mut hyphens = Vec::new();
        for (i, part) in text.split(SOFT_HYPHEN).enumerate() {
            if i > 0 {
                hyphens.push(piece.text.len());
            }
            piece.text += part;
        }
        piece.hyphens = Some(hyphens);
        piece
    }

    fn join(&mut self, other: Piece) {
        let start = self.text.len();
        self.text += &other.text;
        if let Some(hyphens) = other.hyphens {
            self.hyphens.get_or_insert_default().extend(hyphens.iter().map(|at| at + start));
        }
    }
}

/// What a word is to the breaking of lines.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Class {
    Plain,
    /// A blank follows.
    Spaced,
    /// The end of a line between parts of a word.
    Injected,
    /// Part of a word that was too long, before the last one.
    Part,
    Last,
    LastSpaced,
    /// A word with soft hyphens.
    Soft,
    /// What is before a soft hyphen that became visible.
    SoftPart,
    SoftSpaced,
}

impl Class {
    pub fn is_part(self) -> bool {
        matches!(self, Class::Part | Class::Last | Class::LastSpaced | Class::SoftPart | Class::SoftSpaced)
    }

    pub fn has_space(self) -> bool {
        matches!(self, Class::Spaced | Class::LastSpaced | Class::SoftSpaced)
    }

    /// Whether it stays in its line though it is too long.
    pub fn is_fixed(self) -> bool {
        matches!(self, Class::Last | Class::SoftPart)
    }

    pub fn is_soft(self) -> bool {
        matches!(self, Class::Soft | Class::SoftPart | Class::SoftSpaced)
    }

    /// Of a word whose last part has this class.
    fn of_whole(self) -> Class {
        match (self.is_soft(), self.has_space()) {
            (true, true) => Class::SoftSpaced,
            (true, false) => Class::Soft,
            (false, true) => Class::Spaced,
            (false, false) => Class::Plain,
        }
    }
}

#[derive(Clone, Debug)]
pub(crate) struct Word {
    pub width: f64,
    pub class: Class,
    pub parts: Vec<(Rc<Fragment>, Piece)>,
}

impl Word {
    /// The end of a line that a long word needs.
    pub fn injected(like: &Fragment) -> Word {
        let fragment = Fragment { look: like.look.clone(), kind: Kind::Break, text: String::new() };
        Word { width: 0.0, class: Class::Injected, parts: vec![(Rc::new(fragment), Piece::default())] }
    }
}

/// Puts words together from the ends of the fragments and the blanks in them.
#[derive(Default)]
struct Reader {
    words: Vec<Word>,
    parts: Vec<(Rc<Fragment>, Piece)>,
    width: f64,
    is_soft: bool,
}

impl Reader {
    fn add(&mut self, fragment: &Rc<Fragment>, text: &str) {
        let piece = Piece::read(text);
        self.is_soft |= piece.hyphens.is_some();
        self.width += fragment.width(&piece.text);
        self.parts.push((fragment.clone(), piece));
    }

    fn end(&mut self, plain: Class, soft: Class) {
        let class = if self.is_soft { soft } else { plain };
        self.words.push(Word { width: self.width, class, parts: std::mem::take(&mut self.parts) });
        self.width = 0.0;
        self.is_soft = false;
    }

    fn follows_space(&self) -> bool {
        self.words.last().is_some_and(|word| word.class.has_space())
    }
}

/// The words of a paragraph.
pub(crate) fn read(fragments: &[Rc<Fragment>]) -> Vec<Word> {
    let mut reader = Reader::default();
    let mut at_start = true;
    for fragment in fragments {
        match &fragment.kind {
            Kind::Text => {
                let mut text = fragment.text.as_str();
                if at_start {
                    text = text.trim_start_matches(is_blank);
                }
                if text.is_empty() {
                    continue;
                }
                at_start = false;
                let mut found = split(text);
                if text.starts_with(is_ascii_blank) || found.is_empty() {
                    let follows_space = if reader.parts.is_empty() {
                        reader.follows_space()
                    } else {
                        reader.end(Class::Plain, Class::Soft);
                        false
                    };
                    if !follows_space {
                        found.insert(0, "");
                    } else if found.is_empty() {
                        continue;
                    }
                }
                let last = found.pop().unwrap_or("");
                for word in found {
                    reader.add(fragment, word);
                    reader.end(Class::Spaced, Class::SoftSpaced);
                }
                reader.add(fragment, last);
                if text.ends_with(is_ascii_blank) {
                    reader.end(Class::Spaced, Class::Soft);
                }
            }
            Kind::Break => {
                if !reader.parts.is_empty() {
                    reader.end(Class::Plain, Class::Plain);
                }
                reader.parts.push((fragment.clone(), Piece::default()));
                reader.end(Class::Plain, Class::Plain);
                at_start = true;
            }
            _ => match fragment.as_picture() {
                Some(picture) => {
                    if !reader.parts.is_empty() {
                        reader.end(Class::Plain, Class::Plain);
                    }
                    reader.width = picture.width;
                    reader.parts.push((fragment.clone(), Piece::default()));
                    reader.end(Class::Plain, Class::Plain);
                    at_start = false;
                }
                None => {
                    let part = (fragment.clone(), Piece::default());
                    match reader.words.last_mut() {
                        Some(word) if reader.parts.is_empty() && word.class.has_space() => word.parts.push(part),
                        _ => reader.parts.push(part),
                    }
                }
            },
        }
    }
    if !reader.parts.is_empty() {
        reader.end(Class::Plain, Class::Soft);
    }
    if reader.words.is_empty()
        && let Some(first) = fragments.first()
    {
        reader.parts.push((first.clone(), Piece::default()));
        reader.end(Class::Plain, Class::Plain);
    }
    reader.words
}

/// The words of a paragraph that was broken into lines before: parts of long
/// words are put together again.
pub(crate) fn rejoined(words: &[Word]) -> Vec<Word> {
    let mut out = Vec::with_capacity(words.len());
    let mut open: Vec<&Word> = Vec::new();
    let flush = |open: &mut Vec<&Word>, out: &mut Vec<Word>| {
        if !open.is_empty() {
            out.push(whole(open));
            open.clear();
        }
    };
    for word in words.iter().filter(|word| word.class != Class::Injected) {
        if word.class.is_part() {
            open.push(word);
            if word.class.has_space() {
                flush(&mut open, &mut out);
            }
        } else {
            flush(&mut open, &mut out);
            out.push(word.clone());
        }
    }
    flush(&mut open, &mut out);
    out
}

fn whole(words: &[&Word]) -> Word {
    let mut width = 0.0;
    let mut parts: Vec<(Rc<Fragment>, Piece)> = Vec::new();
    let mut class = Class::Plain;
    for word in words {
        class = word.class.of_whole();
        width += word.width;
        for (i, (fragment, piece)) in word.parts.iter().enumerate() {
            let mut piece = piece.clone();
            if word.class == Class::SoftPart && i + 1 == word.parts.len() {
                let last = piece.text.chars().next_back().map(String::from).unwrap_or_default();
                width -= fragment.width(&last) + 1e-8;
                piece.text.truncate(piece.text.trim_end_matches('-').len());
            }
            match parts.last_mut() {
                Some((last, joined)) if Rc::ptr_eq(last, fragment) => joined.join(piece),
                _ => parts.push((fragment.clone(), piece)),
            }
        }
    }
    Word { width, class, parts }
}

/// Splits a word that is wider than a line, wherever the lines end.
pub(crate) fn split_long(word: &Word, mut most: f64, widths: [f64; 2], mut line: usize) -> Vec<Word> {
    let width_of = |line: usize| widths[line.min(1)];
    let mut next = width_of(line + 1);
    let mut out = Vec::new();
    let mut parts: Vec<(Rc<Fragment>, Piece)> = Vec::new();
    let (mut used, mut width) = (0.0, 0.0);
    let mut text = String::new();
    let mut fragment = word.parts[0].0.clone();
    let mut add = |of: &Rc<Fragment>, character: Option<char>, wide: f64| {
        let mut now = used + wide;
        let is_too_long = now > most && (width != 0.0 || wide <= next);
        if is_too_long || !Rc::ptr_eq(of, &fragment) {
            parts.push((Rc::new(fragment.with_text(text.clone())), Piece::plain(std::mem::take(&mut text))));
            if is_too_long {
                out.push(Word { width, class: Class::Part, parts: std::mem::take(&mut parts) });
                line += 1;
                most = next;
                next = width_of(line + 1);
                now = wide;
                width = 0.0;
            }
            fragment = of.clone();
        }
        width += wide;
        text.extend(character);
        used = now;
    };
    for (of, piece) in &word.parts {
        if of.is_object() || piece.text.is_empty() {
            add(of, None, of.as_picture().map_or(0.0, |picture| picture.width));
        } else {
            for character in piece.text.chars() {
                add(of, Some(character), of.look.font.char_width(character, of.look.size));
            }
        }
    }
    parts.push((fragment, Piece::plain(text)));
    let class = if word.class.has_space() { Class::LastSpaced } else { Class::Last };
    out.push(Word { width, class, parts });
    out
}

/// Splits a word at its last soft hyphen that fits: what is before it and what
/// is after it. `end` is where the word would end in the line. Also gives the
/// width up to the first soft hyphen.
pub(crate) fn hyphenate(word: &Word, end: f64, most: f64) -> (Option<(Word, Word)>, f64) {
    if word.width == 0.0 {
        return (None, f64::INFINITY);
    }
    struct Place {
        part: usize,
        hyphen: usize,
        width: f64,
        hyphen_width: f64,
    }
    let start = end - word.width;
    let mut base = start;
    let mut first = None;
    let mut found: Option<Place> = None;
    for (part, (fragment, piece)) in word.parts.iter().enumerate() {
        let mut is_over = false;
        if let Some(hyphens) = &piece.hyphens {
            let hyphen_width = fragment.width("-");
            for (hyphen, &at) in hyphens.iter().enumerate() {
                let width = base + hyphen_width + fragment.width(before(&piece.text, at));
                first.get_or_insert(width);
                is_over = width > most;
                if is_over {
                    break;
                }
                found = Some(Place { part, hyphen, width, hyphen_width });
            }
            base += fragment.width(&piece.text);
        } else {
            base += fragment.width(&piece.text);
            is_over = base > most;
        }
        if is_over && first.is_some() {
            break;
        }
    }
    let first = first.map_or(f64::INFINITY, |width| width - start);
    let Some(Place { part, hyphen, width, hyphen_width }) = found else { return (None, first) };
    let (fragment, piece) = &word.parts[part];
    let hyphens = piece.hyphens.as_deref().unwrap_or_default();
    let left = before(&piece.text, hyphens[hyphen]);
    let right = &piece.text[left.len()..];
    let mut head = word.parts[..part].to_vec();
    head.push((fragment.clone(), Piece { text: format!("{left}-"), hyphens: Some(hyphens[..=hyphen].to_vec()) }));
    let head = Word { width: width - start, class: Class::SoftPart, parts: head };
    let mut tail = Vec::new();
    if !right.is_empty() {
        let hyphens = hyphens[hyphen + 1..].iter().map(|at| at - left.len()).collect();
        tail.push((fragment.clone(), Piece { text: right.into(), hyphens: Some(hyphens) }));
    }
    tail.extend_from_slice(&word.parts[part + 1..]);
    let tail = Word { width: word.width - head.width + hyphen_width, class: Class::SoftSpaced, parts: tail };
    (Some((head, tail)), first)
}

fn before(text: &str, at: usize) -> &str {
    &text[..at.min(text.len())]
}

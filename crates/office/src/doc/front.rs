//! The front of a Word file, which says where everything is, and its text.

use codec::CodePage;

use super::looks::{Prms, plc};
use crate::legacy::{Counter, part, u16_at, u32_at};
use crate::{Result, wrong};

/// The parts of a file by their place in the front.
#[derive(Clone, Copy)]
pub enum Part {
    Styles = 1,
    FootnoteMarks = 2,
    Footnotes = 3,
    Sections = 6,
    Headers = 11,
    CharacterRuns = 12,
    ParagraphRuns = 13,
    Fonts = 15,
    BookmarkNames = 21,
    BookmarkStarts = 22,
    BookmarkEnds = 23,
    Pieces = 33,
    Shapes = 40,
    EndnoteMarks = 46,
    Endnotes = 47,
    Drawings = 50,
    Lists = 73,
    ListOverrides = 74,
}

pub struct Front {
    flags: u16,
    language: u16,
    first: usize,
    last: usize,
    /// The places and sizes of the parts in the table stream.
    parts: Vec<(usize, usize)>,
    /// How long the stories are: the main one, footnotes, headers, macros,
    /// comments, endnotes, text boxes, and those of headers.
    stories: [usize; 8],
}

fn numbers(data: &[u8], at: &mut usize, count: usize, width: usize) -> Result<Vec<u32>> {
    let Some(found) = part(data, *at, count * width) else { return wrong("the front of the file is cut") };
    *at += found.len();
    let read = |i: usize| if width == 2 { u16_at(found, i * 2).map(u32::from) } else { u32_at(found, i * 4) };
    Ok((0..count).map_while(read).collect())
}

/// A number, and as many numbers after it.
fn counted(data: &[u8], at: &mut usize, width: usize, times: usize) -> Result<Vec<u32>> {
    let Some(count) = u16_at(data, *at) else { return wrong("the front of the file is cut") };
    *at += 2;
    numbers(data, at, usize::from(count) * times, width)
}

fn pairs(numbers: &[u32]) -> Vec<(usize, usize)> {
    numbers.as_chunks().0.iter().map(|[at, size]| (*at as usize, *size as usize)).collect()
}

impl Front {
    pub fn read(data: &[u8]) -> Result<Self> {
        let word = |at| u16_at(data, at).unwrap_or(0);
        if data.len() < 34 || word(0) != 0xa5ec {
            return wrong("this is not a Word file");
        }
        if word(2) < 193 {
            return wrong("files of Word 95 and before cannot be read");
        }
        let mut at = 32;
        let words = counted(data, &mut at, 2, 1)?;
        let mut longs = counted(data, &mut at, 4, 1)?;
        let mut parts = pairs(&counted(data, &mut at, 4, 2)?);
        if at + 2 <= data.len() {
            counted(data, &mut at, 2, 1)?;
        }
        if longs.len() <= 3 {
            if data.len() < 108 {
                return wrong("the file does not say how long its text is");
            }
            longs = numbers(data, &mut 64, 11, 4)?;
            if parts.is_empty() && data.len() >= 898 {
                parts = pairs(&numbers(data, &mut 154, 186, 4)?);
            }
        }
        let flags = word(10);
        // East Asian files name another language for text without Unicode.
        let eastern = [word(60), words.get(13).map_or(0, |word| *word as u16)].into_iter().find(|word| *word != 0);
        Ok(Self {
            flags,
            language: eastern.filter(|_| flags & 0x4000 != 0).unwrap_or(word(6)),
            first: u32_at(data, 24).unwrap_or(0) as usize,
            last: u32_at(data, 28).unwrap_or(0) as usize,
            parts,
            stories: std::array::from_fn(|i| longs.get(i + 3).map_or(0, |count| *count as usize)),
        })
    }

    pub fn has_password(&self) -> bool {
        self.flags & 0x8100 != 0
    }

    pub fn is_complex(&self) -> bool {
        self.flags & 4 != 0
    }

    /// The names of the table stream: the usual one, and the other one.
    pub fn tables(&self) -> [&'static str; 2] {
        if self.flags & 0x200 != 0 { ["1Table", "0Table"] } else { ["0Table", "1Table"] }
    }

    pub fn part<'a>(&self, table: &'a [u8], which: Part) -> Option<&'a [u8]> {
        let (at, size) = self.place(which);
        part(table, at, size)
    }

    pub fn place(&self, which: Part) -> (usize, usize) {
        self.parts.get(which as usize).copied().unwrap_or_default()
    }

    /// Where the main text ends.
    pub fn main_end(&self) -> usize {
        self.stories[0]
    }

    fn end(&self) -> usize {
        self.stories.iter().sum()
    }

    /// Where the text of footnotes, headers and endnotes begins.
    pub fn story_starts(&self) -> [usize; 3] {
        [1, 2, 5].map(|story| self.stories[..story].iter().sum())
    }

    /// The code page of text without Unicode, by its language.
    fn page(&self) -> CodePage {
        let number = match self.language & 1023 {
            17 => 932,
            18 => 949,
            4 if [1028, 3076, 5124, 31748].contains(&self.language) => 950,
            4 => 936,
            1 | 32 | 41 => 1256,
            2 | 25 | 34 | 35 => 1251,
            5 | 14 | 21 | 24 | 26 | 27 | 36 => 1250,
            8 => 1253,
            13 => 1255,
            30 => 874,
            31 | 44 => 1254,
            37..=39 => 1257,
            42 => 1258,
            _ => 1252,
        };
        CodePage::new(number).unwrap_or(CodePage::WESTERN)
    }
}

/// Text that is in one place of the file.
struct Piece {
    start: usize,
    end: usize,
    at: usize,
    is_narrow: bool,
    /// What changes the look of all of it.
    prm: Prms,
}

/// A character, its place in the text and in the file, and its piece.
#[derive(Clone, Copy)]
pub struct Char {
    pub c: char,
    pub cp: u32,
    pub fc: u32,
    piece: u32,
}

pub struct Text {
    pub chars: Vec<Char>,
    pieces: Vec<Piece>,
}

/// The change that a piece names with a few bits.
fn short_change(prm: u16) -> Prms {
    let code: u16 = match prm >> 1 & 127 {
        12 => 9738,
        24 => 9238,
        25 => 9239,
        85 => 2101,
        86 => 2102,
        87 => 2103,
        120 => 9792,
        _ => return Prms::default(),
    };
    let [low, high] = code.to_le_bytes();
    Prms::from([low, high, (prm >> 8) as u8].as_slice())
}

fn pieces(data: &[u8], counter: &Counter) -> Result<Vec<Piece>> {
    let mut changes: Vec<Prms> = Vec::new();
    let mut rest = data;
    loop {
        match rest {
            [1, tail @ ..] => {
                let found = u16_at(tail, 0).and_then(|size| part(tail, 2, size.into()));
                let Some(found) = found else { return wrong("the pieces of the text are cut") };
                counter.count()?;
                changes.push(found.into());
                rest = &tail[2 + found.len()..];
            }
            [2, tail @ ..] => {
                let found = u32_at(tail, 0).and_then(|size| part(tail, 4, size as usize));
                rest = found.filter(|found| found.len() >= 16).unwrap_or_default();
                break;
            }
            _ => return wrong("the pieces of the text are not known"),
        }
    }
    let Some((places, items)) = plc(rest, 8, counter)? else { return wrong("the pieces of the text are wrong") };
    let mut last = 0;
    let mut out = Vec::new();
    for (ends, item) in places.windows(2).zip(items) {
        let (start, end) = (ends[0] as usize, ends[1] as usize);
        if start < last || end < start {
            return wrong("the pieces of the text have no order");
        }
        last = end;
        let (at, prm) = (u32_at(item, 2).unwrap_or(0), u16_at(item, 6).unwrap_or(0));
        let is_narrow = at & 1 << 30 != 0;
        let at = (at & 0x3fff_ffff) as usize;
        let prm = match prm & 1 {
            0 => short_change(prm),
            _ => changes.get(usize::from(prm >> 1)).cloned().unwrap_or_default(),
        };
        out.push(Piece { start, end, at: if is_narrow { at / 2 } else { at }, is_narrow, prm });
    }
    Ok(out)
}

impl Text {
    pub fn read(data: &[u8], table: &[u8], front: &Front, counter: &Counter) -> Result<Self> {
        let pieces = if front.place(Part::Pieces).1 > 0 {
            match front.part(table, Part::Pieces) {
                Some(found) => pieces(found, counter)?,
                None => return wrong("the pieces of the text are not there"),
            }
        } else if front.is_complex() {
            return wrong("the pieces of the text are not there");
        } else {
            let end = front.last.saturating_sub(front.first).min(front.main_end());
            let whole = Piece { start: 0, end, at: front.first, is_narrow: true, prm: Prms::default() };
            (end > 0).then_some(whole).into_iter().collect()
        };
        if pieces.is_empty() && front.end() > 0 {
            return wrong("the file has no text");
        }
        let page = front.page();
        let mut chars = Vec::new();
        for (i, piece) in (0..).zip(&pieces) {
            if piece.start >= front.end() {
                break;
            }
            let size = piece.end.min(front.end()) - piece.start;
            let Some(found) = part(data, piece.at, if piece.is_narrow { size } else { size * 2 }) else { continue };
            counter.add(size)?;
            let mut push = |c, unit: usize, byte: usize| {
                chars.push(Char { c, cp: (piece.start + unit) as u32, fc: (piece.at + byte) as u32, piece: i });
            };
            if piece.is_narrow {
                let mut at = 0;
                while at < found.len() {
                    let width = if is_lead(page, found[at]) && at + 1 < found.len() { 2 } else { 1 };
                    page.decode_lossy(&found[at..at + width]).chars().for_each(|c| push(c, at, at));
                    at += width;
                }
            } else {
                let mut at = 0;
                for c in char::decode_utf16(found.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit))) {
                    let c = c.unwrap_or(char::REPLACEMENT_CHARACTER);
                    push(c, at, at * 2);
                    at += c.len_utf16();
                }
            }
        }
        Ok(Self { chars, pieces })
    }

    /// The first character at or after a place in the text.
    pub fn index_of(&self, cp: usize) -> usize {
        self.chars.partition_point(|c| (c.cp as usize) < cp)
    }

    /// What changes the look of the piece with this character.
    pub fn change(&self, i: usize) -> &Prms {
        &self.pieces[self.chars[i].piece as usize].prm
    }
}

/// Whether a byte begins a character of two.
fn is_lead(page: CodePage, byte: u8) -> bool {
    match page.number() {
        932 => matches!(byte, 129..=159 | 224..=252),
        936 | 949 | 950 => matches!(byte, 129..=254),
        _ => false,
    }
}

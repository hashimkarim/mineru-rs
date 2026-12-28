//! The records of a workbook, and the texts in them.

use codec::CodePage;

use super::{RichText, Style};
use crate::Result;
use crate::legacy::{Counter, clean, part, u16_at, u32_at};

pub const START: u16 = 0x809;
pub const END: u16 = 0x0a;
const CONTINUE: u16 = 0x3c;

#[derive(Clone, Copy)]
pub struct Record<'a> {
    pub at: usize,
    pub kind: u16,
    pub data: &'a [u8],
    /// Where the next one is.
    pub next: usize,
}

/// The record at a place, if all of it is there.
pub fn record(data: &[u8], at: usize) -> Option<Record<'_>> {
    let (kind, size) = (u16_at(data, at)?, u16_at(data, at + 2)?);
    let content = part(data, at + 4, size.into())?;
    Some(Record { at, kind, data: content, next: at + 4 + content.len() })
}

/// The same for a record that counts.
pub fn counted<'a>(data: &'a [u8], at: usize, counter: &Counter) -> Result<Option<Record<'a>>> {
    let found = record(data, at);
    if found.is_some() {
        counter.count()?;
    }
    Ok(found)
}

/// All records from a place on, without the zeros at the end of the file.
pub fn records(data: &[u8], at: usize) -> impl Iterator<Item = Record<'_>> {
    let end = data.iter().rposition(|b| *b != 0).map_or(0, |last| last + 1);
    let first = Some(at).filter(|at| *at < end).and_then(|at| record(data, at));
    std::iter::successors(first, move |last| record(data, last.next).filter(|_| last.next < end))
}

/// A record with the ones that continue it, and where the next one is.
pub fn continued<'a>(data: &'a [u8], base: &Record<'a>, counter: &Counter) -> Result<(Vec<&'a [u8]>, usize)> {
    let mut parts = vec![base.data];
    let mut at = base.next;
    while let Some(record) = record(data, at).filter(|record| record.kind == CONTINUE) {
        counter.count()?;
        parts.push(record.data);
        at = record.next;
    }
    Ok((parts, at))
}

/// Reads through the parts of a record.
pub struct Reader<'a, 'b> {
    parts: &'b [&'a [u8]],
    i: usize,
    at: usize,
}

impl<'a, 'b> Reader<'a, 'b> {
    pub fn new(parts: &'b [&'a [u8]]) -> Self {
        Self { parts, i: 0, at: 0 }
    }

    fn left(&self) -> usize {
        self.parts.get(self.i).map_or(0, |part| part.len() - self.at)
    }

    /// Bytes that must be in one part.
    fn read(&mut self, size: usize) -> Option<&'a [u8]> {
        while self.i < self.parts.len() && self.left() == 0 {
            (self.i, self.at) = (self.i + 1, 0);
        }
        let out = self.parts.get(self.i)?.get(self.at..self.at + size)?;
        self.at += size;
        Some(out)
    }

    fn read_across(&mut self, mut size: usize) -> Option<Vec<u8>> {
        let mut out = Vec::new();
        while size > 0 {
            self.read(0)?;
            let read = self.read(self.left().min(size))?;
            out.extend_from_slice(read);
            size -= read.len();
        }
        Some(out)
    }

    fn u8(&mut self) -> Option<u8> {
        self.read(1).map(|data| data[0])
    }

    pub fn u16(&mut self) -> Option<u16> {
        u16_at(self.read(2)?, 0)
    }

    pub fn u32(&mut self) -> Option<u32> {
        u32_at(self.read(4)?, 0)
    }

    fn count(&mut self, is_short: bool) -> Option<usize> {
        if is_short { self.u8().map(usize::from) } else { self.u16().map(usize::from) }
    }

    /// Places in a text, and the numbers of the fonts that begin there.
    pub fn fonts(&mut self, count: u16) -> Vec<(u16, u16)> {
        let pair = |_| self.read_across(4).map(|run| (u16_at(&run, 0).unwrap_or(0), u16_at(&run, 2).unwrap_or(0)));
        (0..count).map_while(pair).collect()
    }

    /// A text of Excel 97 and later. `None` if it is cut.
    pub fn unicode(&mut self, is_short: bool, is_rich: bool) -> Option<Decoded> {
        let (count, flags) = (self.count(is_short)?, self.u8()?);
        let mut is_wide = flags & 1 != 0;
        let runs = if is_rich && flags & 8 != 0 { self.u16()? } else { 0 };
        let more = if is_rich && flags & 4 != 0 { self.u32()? } else { 0 };
        let mut units = Vec::with_capacity(count);
        while units.len() < count {
            if self.left() == 0 {
                // Each part begins with flags of its own.
                (self.i, self.at) = (self.i + 1, 0);
                is_wide = self.u8()? & 1 != 0;
            }
            let size = if is_wide { 2 } else { 1 };
            let take = (self.left() / size).min(count - units.len());
            if take == 0 {
                return None;
            }
            push_units(&mut units, self.read(take * size)?, is_wide);
        }
        let mut fonts = self.fonts(runs);
        fonts.retain(|(at, _)| usize::from(*at) <= count);
        if more > 0 {
            self.skip(more as usize);
        }
        Some(Decoded { text: text_of(units), fonts })
    }

    fn skip(&mut self, mut size: usize) {
        while size > 0 && self.read(0).is_some() {
            let step = self.left().min(size);
            self.at += step;
            size -= step;
        }
    }

    /// A text of older versions.
    pub fn bytes(&mut self, is_short: bool, encoding: Encoding) -> Option<Decoded> {
        let count = self.count(is_short)?;
        let text = clean(&encoding.decode(&self.read_across(count)?));
        Some(Decoded { text, fonts: Vec::new() })
    }
}

fn push_units(units: &mut Vec<u16>, data: &[u8], is_wide: bool) {
    match is_wide {
        true => units.extend(data.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit))),
        false => units.extend(data.iter().map(|byte| u16::from(*byte))),
    }
}

fn text_of(units: Vec<u16>) -> String {
    clean(&char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect::<String>())
}

/// How the bytes of a text are to be read.
#[derive(Clone, Copy)]
pub enum Encoding {
    Page(CodePage),
    Utf16,
}

impl Encoding {
    pub fn new(page: u16) -> Self {
        Self::Page(match page {
            932 => CodePage::SHIFT_JIS,
            949 => CodePage::EUC_KR,
            950 => CodePage::BIG5,
            1200 => return Self::Utf16,
            874 | 936 | 1250..=1258 => CodePage::new(page.into()).unwrap_or(CodePage::WESTERN),
            _ => CodePage::WESTERN,
        })
    }

    fn decode(self, data: &[u8]) -> String {
        match self {
            Self::Page(page) => page.decode_lossy(data),
            Self::Utf16 => codec::utf16_lossy(data),
        }
    }
}

/// A text, and where fonts begin in it, in units of UTF-16.
#[derive(Clone, Default)]
pub struct Decoded {
    pub text: String,
    pub fonts: Vec<(u16, u16)>,
}

impl Decoded {
    pub fn rich(&self, fonts: &[Style]) -> RichText {
        let mut out = RichText { text: self.text.clone(), runs: Vec::new() };
        if self.fonts.is_empty() || self.text.is_empty() {
            return out;
        }
        let mut starts = self.fonts.clone();
        starts.sort_by_key(|(at, _)| *at);
        // The characters where the runs begin; the text may be shorter now.
        let mut places = Vec::with_capacity(starts.len() + 1);
        let (mut units, mut count) = (0, 0);
        for c in self.text.chars() {
            while starts.get(places.len()).is_some_and(|(at, _)| units >= usize::from(*at)) {
                places.push(count);
            }
            units += c.len_utf16();
            count += 1;
        }
        places.resize(starts.len() + 1, count);
        for (i, (_, font)) in starts.iter().enumerate() {
            // There is no font with the number 4.
            let font = usize::from(*font);
            let style = fonts.get(if font < 4 { font } else { font - 1 }).copied().unwrap_or_default();
            if places[i] < places[i + 1] && style != Style::default() {
                out.runs.push((places[i], places[i + 1], style));
            }
        }
        out
    }
}

/// The text of a box: a record and the ones that continue it.
pub fn box_text(parts: &[&[u8]], fonts: &[Style]) -> Option<RichText> {
    let base = parts.first().filter(|base| base.len() >= 14)?;
    let (count, size) = (u16_at(base, 10)?, u16_at(base, 12)?);
    if count == 0 {
        return Some(RichText::default());
    }
    let mut units = Vec::new();
    let mut rest = &parts[1..];
    while let [part, tail @ ..] = rest
        && units.len() < count.into()
    {
        rest = tail;
        if let [flags, data @ ..] = part {
            let is_wide = flags & 1 != 0;
            let data = if is_wide { &data[..data.len() / 2 * 2] } else { data };
            push_units(&mut units, data, is_wide);
            units.truncate(count.into());
        }
    }
    let mut runs = rest.concat();
    runs.truncate(size.into());
    let run = |run: &[u8; 8]| (u16::from_le_bytes([run[0], run[1]]), u16::from_le_bytes([run[2], run[3]]));
    let runs = runs.as_chunks().0.iter().map(run).filter(|(at, _)| *at <= count).collect();
    Some(Decoded { text: text_of(units), fonts: runs }.rich(fonts))
}

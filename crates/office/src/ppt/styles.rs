//! How the text of a presentation looks: the port of `style_text.py`.

use crate::legacy::{i16_at, u16_at, u32_at};

/// Deeper paragraphs count as these.
const DEEPEST: u16 = 8;
const MAX_LEVELS: u16 = 10;

/// What some characters set.
#[derive(Clone, Copy, Default)]
pub struct Look {
    pub bold: Option<bool>,
    pub italic: Option<bool>,
    pub underline: Option<bool>,
    pub strike: Option<bool>,
    /// How far they are above the line, in percent.
    pub raised: Option<i16>,
    /// Which of the numberings of PowerPoint 2000 their paragraph has.
    pub numbering: u16,
}

/// What some paragraphs set.
#[derive(Clone, Copy, Default)]
pub struct Paragraph {
    pub depth: usize,
    pub has_bullet: Option<bool>,
}

/// Looks, and for how many units of UTF-16 each holds.
pub struct Runs<T>(Vec<(u64, T)>);

impl<T> Default for Runs<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T: Copy + Default> Runs<T> {
    /// The looks of places that are asked for in order.
    pub fn places(&self) -> Places<'_, T> {
        Places { rest: &self.0, start: 0 }
    }
}

pub struct Places<'a, T> {
    rest: &'a [(u64, T)],
    start: u64,
}

impl<T: Copy + Default> Places<'_, T> {
    pub fn at(&mut self, place: u64) -> T {
        while let [(count, look), rest @ ..] = self.rest {
            if place < self.start + count {
                return *look;
            }
            self.start += count;
            self.rest = rest;
        }
        T::default()
    }
}

#[derive(Default)]
pub struct Styles {
    pub paragraphs: Runs<Paragraph>,
    pub characters: Runs<Look>,
}

/// A level of the text of a master.
#[derive(Clone, Copy, Default)]
pub struct Level {
    pub has_bullet: Option<bool>,
    pub look: Look,
}

/// Reads what a paragraph sets, and moves behind it. `None` if it is cut.
fn paragraph(data: &[u8], at: &mut usize) -> Option<Option<bool>> {
    let mask = u32_at(data, *at)?;
    let mut end = *at + 4;
    let mut has_bullet = None;
    if mask & 15 != 0 {
        let flags = u16_at(data, end)?;
        has_bullet = (mask & 1 != 0).then_some(flags & 1 != 0);
        end += 2;
    }
    // The sign, its font, its size and color, how the text is set, and the
    // distances around it.
    end += (mask & 0xfdd0).count_ones() as usize * 2 + if mask & 0x20 != 0 { 4 } else { 0 };
    if mask & 0x10_0000 != 0 {
        end += 2 + usize::from(u16_at(data, end)?) * 4;
    }
    end += [0x1_0000, 0xe_0000, 0x20_0000].iter().filter(|part| mask & **part != 0).count() * 2;
    *at = Some(end).filter(|end| *end <= data.len())?;
    Some(has_bullet)
}

/// The same for characters.
fn look(data: &[u8], at: &mut usize) -> Option<Look> {
    let mask = u32_at(data, *at)?;
    let mut end = *at + 4;
    let mut out = Look::default();
    if mask & 0xffff != 0 {
        let flags = u16_at(data, end)?;
        let flag = |bit: u16| (mask & u32::from(bit) != 0).then_some(flags & bit != 0);
        (out.bold, out.italic, out.underline, out.strike) = (flag(1), flag(2), flag(4), flag(256));
        out.numbering = flags >> 10 & 15;
        end += 2;
    }
    // The fonts, the size, and the color.
    end += (mask & 0xe3_0000).count_ones() as usize * 2 + if mask & 0x4_0000 != 0 { 4 } else { 0 };
    if mask & 0x8_0000 != 0 {
        out.raised = Some(i16_at(data, end)?);
        end += 2;
    }
    *at = Some(end).filter(|end| *end <= data.len())?;
    Some(out)
}

impl Styles {
    /// Reads the looks of a text of this length.
    pub fn read(data: &[u8], length: u64) -> Self {
        let mut out = Self::default();
        let mut at = 0;
        let mut covered = 0;
        while covered <= length
            && let (Some(count), Some(depth)) = (u32_at(data, at), u16_at(data, at + 4))
        {
            at += 6;
            let Some(has_bullet) = paragraph(data, &mut at) else { return out };
            out.paragraphs.0.push((count.into(), Paragraph { depth: depth.min(DEEPEST).into(), has_bullet }));
            covered += u64::from(count);
            if count == 0 {
                break;
            }
        }
        covered = 0;
        while covered <= length
            && let Some(count) = u32_at(data, at)
        {
            at += 4;
            let Some(look) = look(data, &mut at) else { break };
            out.characters.0.push((count.into(), look));
            covered += u64::from(count);
            if count == 0 {
                break;
            }
        }
        out
    }
}

/// The levels of a kind of text in a master.
pub fn levels(data: &[u8], kind: u16) -> Vec<Level> {
    let mut at = 2;
    let mut out = Vec::new();
    for _ in 0..u16_at(data, 0).unwrap_or(0).min(MAX_LEVELS) {
        if kind >= 5 {
            at += 2;
        }
        let Some(has_bullet) = paragraph(data, &mut at) else { break };
        let Some(look) = look(data, &mut at) else { break };
        out.push(Level { has_bullet, look });
    }
    out
}

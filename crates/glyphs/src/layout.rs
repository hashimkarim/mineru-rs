//! Which glyphs show a text and where: the parts of libraqm that matter for one
//! line in one font, with HarfBuzz's rules from `rustybuzz`.

use rustybuzz::ttf_parser::{GlyphId, Tag};
use rustybuzz::{BufferFlags, Direction, Script, UnicodeBuffer, script};
use unicode_bidi::{BidiClass, BidiInfo, Level, bidi_class};
use unicode_script::UnicodeScript;

use crate::Face;

/// A glyph with 26.6 numbers. `y` goes up.
pub(crate) struct Glyph {
    pub index: u32,
    pub x_offset: i32,
    pub y_offset: i32,
    pub x_advance: i32,
    pub y_advance: i32,
}

/// Brackets and quotes in pairs, by their numbers.
const PAIRS: [u32; 34] = [
    0x28, 0x29, 0x3c, 0x3e, 0x5b, 0x5d, 0x7b, 0x7d, 0xab, 0xbb, 0x2018, 0x2019, 0x201c, 0x201d, 0x2039, 0x203a, 0x3008,
    0x3009, 0x300a, 0x300b, 0x300c, 0x300d, 0x300e, 0x300f, 0x3010, 0x3011, 0x3014, 0x3015, 0x3016, 0x3017, 0x3018,
    0x3019, 0x301a, 0x301b,
];

/// Marks belong to the script of what is before them.
fn own_script(c: char) -> Script {
    if pyext::category(c) == "Mn" {
        return script::INHERITED;
    }
    let name = UnicodeScript::script(&c).short_name();
    let tag = <[u8; 4]>::try_from(name.as_bytes()).map(|name| Tag::from_bytes(&name));
    tag.ok().and_then(Script::from_iso15924_tag).unwrap_or(script::UNKNOWN)
}

/// The script of each character. Those of no script get that of what is before
/// them; brackets get the same on both sides.
fn scripts(text: &[char]) -> Vec<Script> {
    let mut out: Vec<Script> = text.iter().map(|&c| own_script(c)).collect();
    let mut last: Option<Script> = None;
    let mut done = 0;
    let mut open: Vec<(Script, usize)> = Vec::new();
    for at in 0..text.len() {
        let own = out[at];
        match last {
            Some(before) if own == script::COMMON || own == script::INHERITED => {
                out[at] = before;
                if own == script::COMMON
                    && let Ok(pair) = PAIRS.binary_search(&(text[at] as u32))
                {
                    if pair % 2 == 0 {
                        open.push((before, pair));
                    } else {
                        while open.last().is_some_and(|(_, opened)| *opened != pair - 1) {
                            open.pop();
                        }
                        if let Some((opened, _)) = open.last() {
                            out[at] = *opened;
                            last = Some(*opened);
                        }
                    }
                }
            }
            _ => {
                out[done..at].fill(own);
                last = Some(own);
            }
        }
        done = at + 1;
    }
    for at in (0..text.len().saturating_sub(1)).rev() {
        if out[at] == script::COMMON || out[at] == script::INHERITED {
            out[at] = out[at + 1];
        }
    }
    out
}

/// Characters after each other with one direction and script.
struct Run {
    start: usize,
    end: usize,
    is_backward: bool,
    script: Script,
}

/// The parts of a line in the order in which they are shown.
fn runs(text: &[char]) -> Vec<Run> {
    let whole: String = text.iter().collect();
    let info = BidiInfo::new(&whole, None);
    let base = info.paragraphs.first().map_or(Level::ltr(), |paragraph| paragraph.level);
    let mut levels: Vec<Level> = whole.char_indices().map(|(at, _)| info.levels[at]).collect();
    let is_blank = |c: char| {
        use BidiClass::*;
        matches!(bidi_class(c), LRE | RLE | LRO | RLO | PDF | LRI | RLI | FSI | PDI | BN | WS)
    };
    for (level, _) in levels.iter_mut().zip(text).rev().take_while(|(_, c)| is_blank(**c)) {
        *level = base;
    }
    let mut parts: Vec<(Level, usize, usize)> = Vec::new();
    for (at, level) in levels.iter().enumerate() {
        match parts.last_mut().filter(|part| part.0 == *level) {
            Some(part) => part.2 = at + 1,
            None => parts.push((*level, at, at + 1)),
        }
    }
    let highest = levels.iter().max().map_or(0, |level| level.number());
    for level in (1..=highest).rev() {
        for part in parts.chunk_by_mut(|a, b| (a.0.number() >= level) == (b.0.number() >= level)) {
            if part[0].0.number() >= level {
                part.reverse();
            }
        }
    }
    let scripts = scripts(text);
    let mut out = Vec::new();
    for (level, start, end) in parts {
        let mut own: Vec<Run> = Vec::new();
        for (at, own_script) in scripts.iter().enumerate().take(end).skip(start) {
            match own.last_mut().filter(|run| run.script == *own_script) {
                Some(run) => run.end = at + 1,
                None => own.push(Run { start: at, end: at + 1, is_backward: level.is_rtl(), script: *own_script }),
            }
        }
        if level.is_rtl() {
            own.reverse();
        }
        out.extend(own);
    }
    out
}

impl Face {
    /// A length of the font in 1/64 pixels.
    fn scaled(&self, v: i32) -> i32 {
        // HarfBuzz scales with the size of the whole em.
        let em = (self.scale * self.units + (1 << 15)) >> 16;
        ((i64::from(v) * ((em << 16) / self.units.max(1)) + (1 << 15)) >> 16) as i32
    }

    fn plain_layout(&self, text: &[char]) -> Vec<Glyph> {
        let mut out: Vec<Glyph> = Vec::with_capacity(text.len());
        for c in text {
            let index = self.index(*c);
            if let Some(last) = out.last_mut().filter(|last| last.index != 0 && index != 0) {
                // Pillow takes whole pixels for 1/64 pixels here.
                last.x_advance += crate::pixel(self.kerning(last.index, index));
            }
            out.push(Glyph { index, x_offset: 0, y_offset: 0, x_advance: self.hinted_advance(index), y_advance: 0 });
        }
        out
    }

    pub(crate) fn layout(&self, text: &str) -> Vec<Glyph> {
        let text: Vec<char> = text.chars().collect();
        if self.is_plain {
            return self.plain_layout(&text);
        }
        let Some(font) = rustybuzz::Face::from_slice(&self.data, 0) else {
            // Fonts without tables have no rules either.
            let plain = |&c: &char| {
                let index = self.index(c);
                Glyph { index, x_offset: 0, y_offset: 0, x_advance: self.advance(index), y_advance: 0 }
            };
            return text.iter().map(plain).collect();
        };
        let mut out = Vec::with_capacity(text.len());
        for run in runs(&text) {
            let mut buffer = UnicodeBuffer::new();
            buffer.set_pre_context(&text[..run.start].iter().collect::<String>());
            for (cluster, c) in text[run.start..run.end].iter().enumerate() {
                buffer.add(*c, cluster as u32);
            }
            buffer.set_post_context(&text[run.end..].iter().collect::<String>());
            buffer.set_direction(if run.is_backward { Direction::RightToLeft } else { Direction::LeftToRight });
            buffer.set_script(run.script);
            buffer.set_flags(BufferFlags::BEGINNING_OF_TEXT | BufferFlags::END_OF_TEXT);
            let shaped = rustybuzz::shape(&font, &[], buffer);
            for (info, place) in shaped.glyph_infos().iter().zip(shaped.glyph_positions()) {
                let own = font.glyph_hor_advance(GlyphId(info.glyph_id as u16)).unwrap_or(0);
                let x_advance = match place.x_advance {
                    0 => 0,
                    advance if advance == i32::from(own) => self.advance(info.glyph_id),
                    advance => self.advance(info.glyph_id) + self.scaled(advance - i32::from(own)),
                };
                out.push(Glyph {
                    index: info.glyph_id,
                    x_offset: self.scaled(place.x_offset),
                    y_offset: self.scaled(place.y_offset),
                    x_advance,
                    y_advance: self.scaled(place.y_advance),
                });
            }
        }
        out
    }
}

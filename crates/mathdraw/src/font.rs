//! The font for formulas, STIX Two Math, as ziafont and ziamath read it.

use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::rc::Rc;

use crate::{Failed, Result};

const DATA: &[u8] = include_bytes!("data/STIXTwoMath-Regular.ttf");

/// The units of the em.
pub const UNITS: f64 = 1000.0;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bounds {
    pub xmin: f64,
    pub xmax: f64,
    pub ymin: f64,
    pub ymax: f64,
}

impl Bounds {
    pub const fn new(xmin: f64, xmax: f64, ymin: f64, ymax: f64) -> Bounds {
        Bounds { xmin, xmax, ymin, ymax }
    }

    pub fn width(&self) -> f64 {
        self.xmax - self.xmin
    }
}

pub type Point = (f64, f64);

#[derive(Clone, Copy, Debug)]
pub enum Stroke {
    Move(Point),
    Line(Point),
    Curve(Point, Point),
}

impl Stroke {
    pub fn map(self, f: impl Fn(Point) -> Point) -> Stroke {
        match self {
            Stroke::Move(p) => Stroke::Move(f(p)),
            Stroke::Line(p) => Stroke::Line(f(p)),
            Stroke::Curve(p, q) => Stroke::Curve(f(p), f(q)),
        }
    }
}

pub struct Glyph {
    /// Built glyphs have numbers that no table knows.
    pub index: i64,
    pub bounds: Bounds,
    pub outline: Outline,
}

pub enum Outline {
    Simple(Vec<Stroke>),
    /// Parts with their distance along the glyph, and its width.
    Built {
        parts: Vec<(Rc<Glyph>, f64)>,
        is_vertical: bool,
        advance: f64,
    },
}

fn u16_at(at: usize) -> Result<usize> {
    let bytes = DATA.get(at..at + 2).ok_or(Failed)?;
    Ok(usize::from(u16::from_be_bytes([bytes[0], bytes[1]])))
}

fn i16_at(at: usize) -> Result<f64> {
    let bytes = DATA.get(at..at + 2).ok_or(Failed)?;
    Ok(f64::from(i16::from_be_bytes([bytes[0], bytes[1]])))
}

fn u32_at(at: usize) -> Result<usize> {
    Ok(u16_at(at)? << 16 | u16_at(at + 2)?)
}

/// Where a table starts.
fn table(tag: &[u8; 4]) -> Result<usize> {
    let count = u16_at(4)?;
    let entry = (0..count).map(|i| 12 + 16 * i).find(|at| &DATA[*at..at + 4] == tag).ok_or(Failed)?;
    u32_at(entry + 8)
}

/// The place of a glyph in the list of glyphs at `at`.
fn covered(at: usize, glyph: i64) -> Option<usize> {
    let glyph = usize::try_from(glyph).ok()?;
    let count = u16_at(at + 2).ok()?;
    if u16_at(at).ok()? == 1 {
        return (0..count).find(|i| u16_at(at + 4 + 2 * i) == Ok(glyph));
    }
    (0..count).find_map(|i| {
        let range = at + 4 + 6 * i;
        let (start, end) = (u16_at(range).ok()?, u16_at(range + 2).ok()?);
        (start..=end).contains(&glyph).then(|| u16_at(range + 4).unwrap_or(0) + glyph - start)
    })
}

fn class_of(at: usize, glyph: usize) -> usize {
    let word = |offset: usize| u16_at(at + offset).unwrap_or(0);
    if word(0) == 1 {
        return if (word(2)..word(2) + word(4)).contains(&glyph) { word(6 + 2 * (glyph - word(2))) } else { 0 };
    }
    let range = (0..word(2)).map(|i| 4 + 6 * i).find(|r| (word(*r)..=word(r + 2)).contains(&glyph));
    range.map_or(0, |r| word(r + 4))
}

/// The subtables of the lookups that a feature of a script has, with their kinds.
fn lookups(tag: &[u8; 4], script: &[u8; 4], feature: &[u8; 4]) -> Result<Vec<usize>> {
    let start = table(tag)?;
    let (scripts, features, lookups) =
        (start + u16_at(start + 4)?, start + u16_at(start + 6)?, start + u16_at(start + 8)?);
    let entry = |list: usize, tag: &[u8; 4]| -> Result<Option<usize>> {
        let mut entries = (0..u16_at(list)?).map(|i| list + 2 + 6 * i);
        entries.find(|at| &DATA[*at..at + 4] == tag).map(|at| Ok(list + u16_at(at + 4)?)).transpose()
    };
    let Some(script) = entry(scripts, script)? else { return Ok(Vec::new()) };
    let language = script + u16_at(script)?;
    let mut found = Vec::new();
    for i in 0..u16_at(language + 4)? {
        let at = features + 2 + 6 * u16_at(language + 6 + 2 * i)?;
        if &DATA[at..at + 4] != feature {
            continue;
        }
        let list = features + u16_at(at + 4)?;
        for j in 0..u16_at(list + 2)? {
            let lookup = lookups + u16_at(lookups + 2 + 2 * u16_at(list + 4 + 2 * j)?)?;
            for k in 0..u16_at(lookup + 4)? {
                found.push(lookup + u16_at(lookup + 6 + 2 * k)?);
            }
        }
        break;
    }
    Ok(found)
}

/// Lengths of the `MATH` table, by their place in it.
#[derive(Clone, Copy)]
pub enum Length {
    ScriptPercent = 0,
    LargeOperator = 3,
    Leading = 4,
    Axis = 5,
    SubDown = 8,
    SubTopMax = 9,
    SubDropMin = 10,
    SuperUp = 11,
    SuperBottomMin = 13,
    SuperDropMax = 14,
    ScriptGap = 15,
    UpperGap = 18,
    LowerGap = 20,
    NumeratorUp = 32,
    NumeratorUpDisplay = 33,
    DenominatorDown = 34,
    DenominatorDownDisplay = 35,
    NumeratorGap = 36,
    NumeratorGapDisplay = 37,
    FractionRule = 38,
    DenominatorGap = 39,
    DenominatorGapDisplay = 40,
    OverGap = 43,
    OverRule = 44,
    UnderGap = 46,
    UnderRule = 47,
    RadicalGap = 49,
    RadicalGapDisplay = 50,
    RadicalRule = 51,
    KernBeforeDegree = 53,
    KernAfterDegree = 54,
    DegreeRaise = 55,
}

/// One way to write a character larger.
struct Construction {
    /// Lengths with their glyphs.
    variants: Vec<(f64, i64)>,
    /// Glyph, whole length, and whether it may come more than once.
    parts: Option<Vec<(i64, f64, bool)>>,
}

pub struct Font {
    math: usize,
    glyphs: RefCell<HashMap<i64, Rc<Glyph>>>,
    /// The characters are those of a text instead of a formula. This stays so
    /// if the layout of a text fails.
    pub is_text: Cell<bool>,
    scripts: Vec<usize>,
    kerns: Vec<usize>,
}

impl Default for Font {
    fn default() -> Self {
        Self::new()
    }
}

impl Font {
    pub fn new() -> Font {
        let read = || -> Result<Font> {
            Ok(Font {
                math: table(b"MATH")?,
                glyphs: RefCell::default(),
                is_text: Cell::new(false),
                scripts: lookups(b"GSUB", b"math", b"ssty")?,
                kerns: lookups(b"GPOS", b"DFLT", b"kern")?,
            })
        };
        read().expect("the font belongs to this program")
    }

    pub fn length(&self, length: Length) -> f64 {
        let at = self.math + u16_at(self.math + 4).unwrap_or(0);
        let offset = match length as usize {
            place @ 0..4 => 2 * place,
            // Each other value has an offset for devices after it.
            place => 8 + 4 * (place - 4),
        };
        let read = if matches!(length, Length::LargeOperator) {
            u16_at(at + offset).map(|v| v as f64)
        } else {
            i16_at(at + offset)
        };
        read.expect("the font has all lengths")
    }

    pub fn index(&self, c: char) -> i64 {
        let code = c as usize;
        let find = || -> Result<usize> {
            let cmap = table(b"cmap")?;
            for i in 0..u16_at(cmap + 2)? {
                let at = cmap + u32_at(cmap + 4 + 8 * i + 4)?;
                if u16_at(at)? != 12 {
                    continue;
                }
                let group = (0..u32_at(at + 12)?).map(|g| at + 16 + 12 * g).find(|g| {
                    u32_at(*g).is_ok_and(|start| start <= code) && u32_at(g + 4).is_ok_and(|end| code <= end)
                });
                return group.map_or(Ok(0), |g| Ok(u32_at(g + 8)? + code - u32_at(g)?));
            }
            Err(Failed)
        };
        find().map_or(0, |index| index as i64)
    }

    pub fn glyph(&self, c: char) -> Result<Rc<Glyph>> {
        self.by_index(self.index(c))
    }

    pub fn by_index(&self, index: i64) -> Result<Rc<Glyph>> {
        if let Some(glyph) = self.glyphs.borrow().get(&index) {
            return Ok(glyph.clone());
        }
        let glyph = Rc::new(self.read(index)?);
        self.glyphs.borrow_mut().insert(index, glyph.clone());
        Ok(glyph)
    }

    fn read(&self, index: i64) -> Result<Glyph> {
        let place = usize::try_from(index).map_err(|_| Failed)?;
        let loca = table(b"loca")?;
        let offset = |i: usize| -> Result<usize> {
            if u16_at(table(b"head")? + 50)? == 1 { u32_at(loca + 4 * i) } else { Ok(2 * u16_at(loca + 2 * i)?) }
        };
        let (start, end) = (offset(place)?, offset(place + 1)?);
        if start == end {
            let bounds = Bounds::new(0.0, 0.0, 0.0, 0.0);
            return Ok(Glyph { index, bounds, outline: Outline::Simple(Vec::new()) });
        }
        let at = table(b"glyf")? + start;
        let bounds = Bounds::new(i16_at(at + 2)?, i16_at(at + 6)?, i16_at(at + 4)?, i16_at(at + 8)?);
        let count = i16_at(at)?;
        let strokes = if count < 0.0 { self.compound(at + 10)? } else { simple(at + 10, count as usize)? };
        Ok(Glyph { index, bounds, outline: Outline::Simple(strokes) })
    }

    fn compound(&self, mut at: usize) -> Result<Vec<Stroke>> {
        let part = |at: usize| Ok(i16_at(at)? / 16384.0);
        let mut strokes = Vec::new();
        loop {
            let (flags, glyph) = (u16_at(at)?, u16_at(at + 2)?);
            at += 4;
            if flags & 2 == 0 {
                return Err(Failed);
            }
            let (e, f);
            if flags & 1 != 0 {
                (e, f) = (i16_at(at)?, i16_at(at + 2)?);
                at += 4;
            } else {
                (e, f) = (f64::from(DATA[at] as i8), f64::from(DATA[at + 1] as i8));
                at += 2;
            }
            let (a, b, c, d, size) = match flags & (8 | 64 | 128) {
                8 => (part(at)?, 0.0, 0.0, part(at)?, 2),
                64 => (part(at)?, 0.0, 0.0, part(at + 2)?, 4),
                128 => (part(at)?, part(at + 2)?, part(at + 4)?, part(at + 6)?, 8),
                _ => (1.0, 0.0, 0.0, 1.0, 0),
            };
            at += size;
            let near = |p: f64, q: f64| (p.abs() - q.abs()).abs() <= 33.0 / 65536.0;
            let (m, n) = (a.abs().max(b.abs()), c.abs().max(d.abs()));
            let (m, n) = (if near(a, c) { 2.0 * m } else { m }, if near(b, d) { 2.0 * n } else { n });
            let moved = |(x, y): Point| (m * (a / m * x + c / m * y + e), n * (b / n * x + d / n * y + f));
            let Outline::Simple(outline) = &self.by_index(glyph as i64)?.outline else { return Err(Failed) };
            strokes.extend(outline.iter().map(|stroke| stroke.map(moved)));
            if flags & 32 == 0 {
                return Ok(strokes);
            }
        }
    }

    /// How far the next glyph is.
    pub fn advance(&self, glyph: &Glyph, next: Option<&Glyph>) -> Result<f64> {
        if let Outline::Built { is_vertical, advance, .. } = &glyph.outline {
            return Ok(if *is_vertical { *advance } else { glyph.bounds.xmax });
        }
        let (hhea, hmtx) = (table(b"hhea")?, table(b"hmtx")?);
        let index = usize::try_from(glyph.index).map_err(|_| Failed)?;
        let width = if index < u16_at(hhea + 34)? { u16_at(hmtx + 4 * index)? } else { u16_at(hhea + 10)? };
        let kern = match next.map(|next| usize::try_from(next.index)) {
            Some(Ok(next)) if self.is_text.get() => {
                self.kerns.iter().map(|at| kern(*at, index, next)).sum::<Result<f64>>()?
            }
            _ => 0.0,
        };
        Ok(width as f64 + kern)
    }

    /// The form of a glyph for scripts.
    pub fn small(&self, glyph: Rc<Glyph>) -> Result<Rc<Glyph>> {
        if self.is_text.get() {
            return Ok(glyph);
        }
        for at in &self.scripts {
            if let Some(place) = covered(at + u16_at(at + 2)?, glyph.index) {
                return self.by_index(u16_at(at + u16_at(at + 6 + 2 * place)? + 2)? as i64);
            }
        }
        Ok(glyph)
    }

    /// The value for a glyph from one of the lists of the glyph information.
    fn glyph_value(&self, list: usize, glyph: i64) -> Option<f64> {
        let info = self.math + u16_at(self.math + 6).ok()?;
        let at = info + u16_at(info + list).ok()?;
        let place = covered(at + u16_at(at).ok()?, glyph)?;
        i16_at(at + 4 + 4 * place).ok().filter(|value| *value != 0.0)
    }

    pub fn italics(&self, glyph: i64) -> Option<f64> {
        self.glyph_value(0, glyph)
    }

    pub fn accent_place(&self, glyph: i64) -> Option<f64> {
        self.glyph_value(2, glyph)
    }

    /// The kerning of a corner of a glyph: 0 right above, 1 left above, 2
    /// right below, 3 left below.
    fn corner(&self, glyph: i64, corner: usize, height: f64) -> f64 {
        let find = || -> Result<Option<f64>> {
            let info = self.math + u16_at(self.math + 6)?;
            let list = info + u16_at(info + 6)?;
            let Some(place) = covered(list + u16_at(list)?, glyph) else { return Ok(None) };
            let offset = u16_at(list + 4 + 8 * place + 2 * corner)?;
            if offset == 0 {
                return Ok(None);
            }
            let at = list + offset;
            let count = u16_at(at)?;
            let step = (0..count).find(|i| i16_at(at + 2 + 4 * i).is_ok_and(|h| h > height)).unwrap_or(count);
            i16_at(at + 2 + 4 * count + 4 * step).map(Some)
        };
        find().ok().flatten().unwrap_or(0.0)
    }

    /// The kerning and the shift of a superscript.
    pub fn super_kern(&self, base: &Glyph, script: &Glyph) -> (f64, f64) {
        let info = self.math + u16_at(self.math + 6).unwrap_or(0);
        let is_extended = covered(info + u16_at(info + 4).unwrap_or(0), base.index).is_some();
        let up = self.length(Length::SuperUp);
        let shift = if is_extended { base.bounds.ymax - up / 2.0 } else { up };
        let first = shift + script.bounds.ymin * self.length(Length::ScriptPercent) / 100.0;
        let second = base.bounds.ymax - shift;
        let at = |height| self.corner(base.index, 0, height) + self.corner(script.index, 3, height);
        (at(first).min(at(second)), shift)
    }

    pub fn sub_kern(&self, base: &Glyph, script: &Glyph) -> f64 {
        let shift = self.length(Length::SubDown) - base.bounds.ymin;
        let first = -shift + script.bounds.ymax * self.length(Length::ScriptPercent) / 100.0;
        let second = base.bounds.ymin + shift;
        let at = |height| self.corner(base.index, 2, height) + self.corner(script.index, 1, height);
        at(first).min(at(second))
    }

    fn construction(&self, glyph: i64, is_vertical: bool) -> Result<Option<Construction>> {
        let list = self.math + u16_at(self.math + 8)?;
        let (coverage, first) = if is_vertical { (2, 0) } else { (4, u16_at(list + 6)?) };
        let Some(place) = covered(list + u16_at(list + coverage)?, glyph) else { return Ok(None) };
        let at = list + u16_at(list + 10 + 2 * (first + place))?;
        let mut variants: Vec<(f64, i64)> = Vec::new();
        for i in 0..u16_at(at + 2)? {
            let (glyph, length) = (u16_at(at + 4 + 4 * i)? as i64, u16_at(at + 6 + 4 * i)? as f64);
            match variants.iter_mut().find(|(old, _)| *old == length) {
                Some((_, old)) => *old = glyph,
                None => variants.push((length, glyph)),
            }
        }
        let parts = match u16_at(at)? {
            0 => None,
            offset => {
                let at = at + offset;
                let part = |i| {
                    let part = at + 6 + 10 * i;
                    Ok((u16_at(part)? as i64, u16_at(part + 6)? as f64, u16_at(part + 8)? != 0))
                };
                Some((0..u16_at(at + 4)?).map(part).collect::<Result<_>>()?)
            }
        };
        Ok(Some(Construction { variants, parts }))
    }

    /// The form of a glyph with at least this length.
    pub fn variant(&self, glyph: i64, size: f64, is_vertical: bool) -> Result<Rc<Glyph>> {
        let Some(found) = self.construction(glyph, is_vertical)? else { return self.by_index(glyph) };
        let large = found.variants.iter().filter(|(length, _)| *length >= size);
        if let Some((_, glyph)) = large.min_by(|a, b| a.0.total_cmp(&b.0)) {
            return self.by_index(*glyph);
        }
        match &found.parts {
            Some(parts) => self.assemble(parts, size, is_vertical),
            None => self.by_index(found.variants.iter().max_by(|a, b| a.0.total_cmp(&b.0)).ok_or(Failed)?.1),
        }
    }

    /// The form of a glyph that covers these heights.
    pub fn variant_between(&self, glyph: i64, ymin: f64, ymax: f64) -> Result<Rc<Glyph>> {
        let Some(found) = self.construction(glyph, true)? else { return self.by_index(glyph) };
        let glyphs = found.variants.iter().map(|(_, glyph)| self.by_index(*glyph)).collect::<Result<Vec<_>>>()?;
        if let Some(glyph) = glyphs.iter().find(|g| g.bounds.ymin <= ymin && g.bounds.ymax >= ymax) {
            return Ok(glyph.clone());
        }
        let last = glyphs.last().ok_or(Failed)?;
        match &found.parts {
            Some(parts) if ymax - ymin > last.bounds.ymax - last.bounds.ymin => {
                let axis = self.length(Length::Axis);
                self.assemble(parts, (-2.0 * (ymin + axis)).max(2.0 * (ymax - axis)), true)
            }
            _ => Ok(last.clone()),
        }
    }

    fn assemble(&self, parts: &[(i64, f64, bool)], wanted: f64, is_vertical: bool) -> Result<Rc<Glyph>> {
        const MAX_PARTS: usize = 100_000;
        let overlap = u16_at(self.math + u16_at(self.math + 8)?)? as f64;
        let (mut size, mut used) = (0.0, Vec::new());
        for repeats in 0.. {
            if size >= wanted {
                break;
            }
            let copies = |part: &(i64, f64, bool)| std::iter::repeat_n(*part, if part.2 { repeats } else { 1 });
            used = parts.iter().flat_map(copies).collect::<Vec<_>>();
            if used.len() > MAX_PARTS || (repeats > 1 && !parts.iter().any(|part| part.2)) {
                return Err(Failed);
            }
            size =
                used.iter().enumerate().fold(0.0, |y, (i, part)| if i > 0 { y - overlap + part.1 } else { y + part.1 });
        }
        if used.is_empty() {
            return Err(Failed);
        }
        let gaps = (used.len() - 1) as f64;
        let more = if gaps == 0.0 { size - wanted } else { (size - wanted) / gaps };
        let mut y = if is_vertical { -wanted / 2.0 + self.length(Length::Axis) } else { 0.0 };
        let mut placed = Vec::new();
        for (i, (glyph, length, _)) in used.iter().enumerate() {
            if i > 0 {
                y -= overlap + more;
            }
            let glyph = self.by_index(*glyph)?;
            let offset = if is_vertical { y - glyph.bounds.ymin } else { y };
            placed.push((glyph, offset));
            y += length;
        }
        let (first, last) = (&placed[0], &placed[placed.len() - 1]);
        let bounds = placed.iter().map(|(glyph, _)| glyph.bounds);
        let low = |value: fn(&Bounds) -> f64| bounds.clone().map(|b| value(&b)).fold(f64::INFINITY, f64::min);
        let high = |value: fn(&Bounds) -> f64| bounds.clone().map(|b| value(&b)).fold(f64::NEG_INFINITY, f64::max);
        let bounds = if is_vertical {
            let (bottom, top) = (first.0.bounds.ymin + first.1, last.0.bounds.ymax + last.1);
            Bounds::new(low(|b| b.xmin), high(|b| b.xmax), bottom.trunc(), top.trunc())
        } else {
            let right = (last.0.bounds.xmax + last.1).trunc();
            Bounds::new(first.0.bounds.xmin, right, low(|b| b.ymin), high(|b| b.ymax))
        };
        let index = -((used[0].0 + wanted as i64) << 16);
        let advances = placed.iter().map(|(glyph, _)| self.advance(glyph, None)).collect::<Result<Vec<_>>>()?;
        let advance = advances.into_iter().fold(f64::NEG_INFINITY, f64::max);
        Ok(Rc::new(Glyph { index, bounds, outline: Outline::Built { parts: placed, is_vertical, advance } }))
    }
}

/// The kerning of two glyphs in one subtable.
fn kern(at: usize, first: usize, second: usize) -> Result<f64> {
    let Some(place) = covered(at + u16_at(at + 2)?, first as i64) else { return Ok(0.0) };
    if u16_at(at)? == 1 {
        let set = at + u16_at(at + 10 + 2 * place)?;
        let pair = (0..u16_at(set)?).map(|i| set + 2 + 4 * i).find(|pair| u16_at(*pair) == Ok(second));
        return pair.map_or(Ok(0.0), |pair| i16_at(pair + 2));
    }
    let class = |offset: usize, glyph| Ok(class_of(at + u16_at(at + offset)?, glyph));
    let (row, column) = (class(8, first)?, class(10, second)?);
    i16_at(at + 16 + 2 * (row * u16_at(at + 14)? + column))
}

fn simple(at: usize, contours: usize) -> Result<Vec<Stroke>> {
    let ends = (0..contours).map(|i| u16_at(at + 2 * i)).collect::<Result<Vec<_>>>()?;
    let count = ends.iter().max().ok_or(Failed)? + 1;
    let mut at = at + 2 * contours;
    at += 2 + u16_at(at)?;
    let mut flags = Vec::new();
    while flags.len() < count {
        let flag = DATA[at];
        let repeats = if flag & 8 != 0 { usize::from(DATA[at + 1]) + 1 } else { 1 };
        at += if flag & 8 != 0 { 2 } else { 1 };
        flags.extend(std::iter::repeat_n(flag, repeats));
    }
    let mut axis = |short: u8, same: u8| -> Result<Vec<f64>> {
        let mut value = 0.0;
        let next = |flag: &u8| {
            if flag & short != 0 {
                value += if flag & same != 0 { f64::from(DATA[at]) } else { -f64::from(DATA[at]) };
                at += 1;
            } else if flag & same == 0 {
                value += i16_at(at)?;
                at += 2;
            }
            Ok(value)
        };
        flags.iter().map(next).collect()
    };
    let (xs, ys) = (axis(2, 16)?, axis(4, 32)?);
    let middle = |p: Point, q: Point| ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
    let (mut strokes, mut start) = (Vec::new(), 0);
    for end in ends {
        let points: Vec<Point> = (start..=end).map(|i| (xs[i], ys[i])).collect();
        let is_control: Vec<bool> = flags[start..=end].iter().map(|flag| flag & 1 == 0).collect();
        start = end + 1;
        let last = points.len().checked_sub(1).ok_or(Failed)?;
        strokes.push(Stroke::Move(match (is_control[0], is_control[last]) {
            (true, true) => middle(points[0], points[last]),
            (true, false) => points[last],
            _ => points[0],
        }));
        let mut i = 0;
        while i <= last {
            if !is_control[i] {
                strokes.push(Stroke::Line(points[i]));
            } else if i == last {
                let to = if is_control[0] { middle(points[0], points[last]) } else { points[0] };
                strokes.push(Stroke::Curve(points[i], to));
            } else if is_control[i + 1] {
                strokes.push(Stroke::Curve(points[i], middle(points[i], points[i + 1])));
            } else {
                strokes.push(Stroke::Curve(points[i], points[i + 1]));
                i += 1;
            }
            i += 1;
        }
    }
    Ok(strokes)
}

//! What of a font file is needed to find the boxes of its characters: names are
//! numbers here, everything else follows fontTools (MIT). A font with any mistake
//! in these tables is not used at all, as there.

mod characters;
mod glyphs;

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::io::Read;

use crate::geometry::BBox;

/// The numbers of characters and glyphs, in the order of the file.
type Characters = Vec<(u32, u32)>;

fn array<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..)?.first_chunk().copied()
}

fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    array(data, at).map(u16::from_be_bytes)
}

fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    array(data, at).map(i16::from_be_bytes)
}

fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    array(data, at).map(u32::from_be_bytes)
}

/// The tables of a file (`sfnt`), by name.
struct Tables<'a> {
    data: &'a [u8],
    is_packed: bool,
    /// Place, length, and length when unpacked.
    entries: HashMap<[u8; 4], [usize; 3]>,
}

impl<'a> Tables<'a> {
    fn open(data: &'a [u8]) -> Option<Self> {
        let is_packed = data.starts_with(b"wOFF");
        let version = array::<4>(data, if is_packed { 4 } else { 0 })?;
        if ![*b"\0\x01\0\0", *b"OTTO", *b"true"].contains(&version) {
            return None;
        }
        let (count_at, start, size) = if is_packed { (12, 44, 20) } else { (4, 12, 16) };
        let mut entries = HashMap::new();
        data.get(..start)?;
        for i in 0..usize::from(u16_at(data, count_at)?) {
            let at = start + i * size;
            let entry = data.get(at..at + size)?;
            let number = |i: usize| u32_at(entry, 4 * i).map(|n| n as usize);
            let place =
                if is_packed { [number(1)?, number(2)?, number(3)?] } else { [number(2)?, number(3)?, number(3)?] };
            entries.insert(array(entry, 0)?, place);
        }
        Some(Self { data, is_packed, entries })
    }

    fn has(&self, name: &[u8; 4]) -> bool {
        self.entries.contains_key(name)
    }

    fn get(&self, name: &[u8; 4]) -> Option<Vec<u8>> {
        let [at, length, full] = *self.entries.get(name)?;
        let data = self.data.get(at..at.checked_add(length)?)?;
        if !self.is_packed || length == full {
            return Some(data.to_vec());
        }
        let mut out = Vec::new();
        let limit = full.min(300 << 20) as u64 + 1;
        flate2::read::ZlibDecoder::new(data).take(limit).read_to_end(&mut out).ok()?;
        (out.len() == full).then_some(out)
    }
}

enum Outlines {
    /// Where each glyph begins in the table, and the last one ends.
    TrueType { data: Vec<u8>, starts: Vec<usize> },
    /// The table `CFF `.
    Compact(Vec<u8>),
}

pub struct Font {
    outlines: Outlines,
    /// How many glyphs have names.
    count: u32,
    pub units: f64,
    /// Widths and the free space on the left.
    metrics: Vec<(u16, i16)>,
    /// The glyph for each character.
    glyphs: HashMap<u32, u32>,
    /// The first character for each glyph.
    characters: HashMap<u32, char>,
    bounds: RefCell<HashMap<u32, BBox>>,
    damaged: RefCell<HashSet<u32>>,
}

/// `hmtx` or `vmtx`: sizes and the free space before each glyph.
fn metrics(tables: &Tables, name: &[u8; 4], header: &[u8; 4], count: usize) -> Option<Vec<(u16, i16)>> {
    let data = tables.get(name)?;
    let long = if tables.has(header) {
        let header = tables.get(header).filter(|header| header.len() == 36)?;
        usize::from(u16_at(&header, 34)?).min(count)
    } else {
        count
    };
    let mut out = Vec::with_capacity(count);
    for i in 0..long {
        out.push((u16_at(&data, 4 * i)?, i16_at(&data, 4 * i + 2)?));
    }
    let last = out.last()?.0;
    for i in 0..count - long {
        out.push((last, i16_at(&data, 4 * long + 2 * i)?));
    }
    Some(out)
}

/// Whether `post` can be read. What it says does not matter, as names are only
/// compared with each other.
fn is_post_valid(data: &[u8], count: usize) -> bool {
    let names = || {
        let count = count.min(usize::from(u16_at(data, 32)?));
        data.get(34..34 + 2 * count)
    };
    let is_whole = data.len() >= 32;
    match u32_at(data, 0) {
        Some(0x0001_0000 | 0x0003_0000) => is_whole,
        Some(0x0002_0000) => is_whole && names().is_some(),
        Some(0x0004_0000) => is_whole && data.len().is_multiple_of(2),
        _ => false,
    }
}

impl Font {
    pub fn read(data: &[u8]) -> Option<Self> {
        let tables = Tables::open(data)?;
        let maxp = tables.get(b"maxp")?;
        let count = usize::from(u16_at(&maxp, 4)?);
        if maxp.len() != if maxp.starts_with(&[0, 0, 0x50, 0]) { 6 } else { 32 } {
            return None;
        }
        let head = tables.get(b"head");
        let is_head_valid = |head: &Vec<u8>| head.len() == 54 || head.len() == 56 && head.ends_with(&[0, 0]);
        if tables.has(b"head") && !head.as_ref().is_some_and(is_head_valid) {
            return None;
        }
        let mut named = count;
        let outlines = if tables.has(b"CFF ") {
            let data = tables.get(b"CFF ")?;
            named = usize::from(ttf_parser::cff::Table::parse(&data)?.number_of_glyphs());
            Outlines::Compact(data)
        } else {
            if tables.has(b"post") && !is_post_valid(&tables.get(b"post")?, count) {
                return None;
            }
            let (data, places) = (tables.get(b"glyf")?, tables.get(b"loca")?);
            let is_long = i16_at(head.as_ref()?, 50)? != 0;
            let size = if is_long { 4 } else { 2 };
            if places.len() % size != 0 {
                return None;
            }
            let place = |at: &[u8]| match at {
                [a, b] => 2 * usize::from(u16::from_be_bytes([*a, *b])),
                _ => u32_at(at, 0).map_or(0, |n| n as usize),
            };
            let starts: Vec<usize> = places.chunks_exact(size).map(place).collect();
            if starts.is_empty() || !starts.is_sorted() || starts.len() > 1 && starts.last() > Some(&data.len()) {
                return None;
            }
            Outlines::TrueType { data, starts }
        };
        if count == 0 || named < count {
            return None;
        }
        let metrics = metrics(&tables, b"hmtx", b"hhea", count)?;
        if tables.has(b"vmtx") {
            self::metrics(&tables, b"vmtx", b"vhea", count)?;
        }
        let listed = if tables.has(b"cmap") { characters::read(&tables.get(b"cmap")?)? } else { Vec::new() };
        let units = head.as_ref().and_then(|head| u16_at(head, 18)).map_or(1000.0, f64::from).max(1.0);
        let (mut order, mut glyphs) = (Vec::new(), HashMap::new());
        for (character, glyph) in listed {
            if glyphs.insert(character, glyph).is_none() {
                order.push(character);
            }
        }
        let mut characters = HashMap::new();
        for character in order {
            if let (Some(glyph), Some(character)) = (glyphs.get(&character), char::from_u32(character)) {
                characters.entry(*glyph).or_insert(character);
            }
        }
        let count = named as u32;
        Some(Self {
            outlines,
            count,
            units,
            metrics,
            glyphs,
            characters,
            bounds: RefCell::default(),
            damaged: RefCell::default(),
        })
    }

    pub fn has(&self, glyph: u64) -> bool {
        glyph < u64::from(self.count)
    }

    /// The character that a glyph is for.
    pub fn character(&self, glyph: u64) -> Option<char> {
        self.characters.get(&u32::try_from(glyph).ok().filter(|glyph| *glyph < self.count)?).copied()
    }

    pub fn glyph(&self, character: char) -> Option<u32> {
        self.glyphs.get(&(character as u32)).copied()
    }

    /// Whether there is a drawing for a glyph, even an empty one.
    pub fn is_drawn(&self, glyph: u32) -> bool {
        glyph < self.count
            && match &self.outlines {
                Outlines::TrueType { starts, .. } => (glyph as usize) < starts.len() - 1,
                Outlines::Compact(_) => true,
            }
    }

    pub fn width(&self, glyph: u32) -> f64 {
        self.metrics.get(glyph as usize).map_or(self.units, |(width, _)| f64::from(*width))
    }

    /// The box around what a glyph draws, in units of the font.
    pub fn bounds(&self, glyph: u32) -> Option<BBox> {
        if let Some(known) = self.bounds.borrow().get(&glyph) {
            return Some(*known);
        }
        let found = match &self.outlines {
            Outlines::Compact(data) => glyphs::compact(data, glyph),
            Outlines::TrueType { data, starts } => {
                let (metrics, count, damaged) = (&self.metrics, self.count, &self.damaged);
                glyphs::TrueType { data, starts, metrics, count, damaged }.bounds(glyph)
            }
        }?;
        self.bounds.borrow_mut().insert(glyph, found);
        Some(found)
    }
}

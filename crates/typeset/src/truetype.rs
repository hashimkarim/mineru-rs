//! DejaVu Sans, of which a PDF file gets only the characters it uses.

use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

const DATA: &[u8] = include_bytes!("data/DejaVuSans.ttf");

pub(crate) static FACE: LazyLock<Face> = LazyLock::new(Face::new);

/// Flags of the parts of a glyph made from others.
const HAS_WORDS: u16 = 1;
const HAS_SCALE: u16 = 1 << 3;
const HAS_MORE: u16 = 1 << 5;
const HAS_TWO_SCALES: u16 = 1 << 6;
const HAS_MATRIX: u16 = 1 << 7;

/// What a PDF file says about a font. Lengths are in thousandths of its size.
pub(crate) struct Face {
    pub ascent: f64,
    pub descent: f64,
    pub bounds: [f64; 4],
    pub stem: i64,
    pub default_width: f64,
    glyphs: HashMap<u32, u16>,
    widths: HashMap<u32, f64>,
    /// Width and left edge of each glyph.
    metrics: Vec<(u16, u16)>,
    /// Where each glyph starts.
    places: Vec<usize>,
}

fn u16_at(data: &[u8], at: usize) -> u16 {
    u16::from_be_bytes([data[at], data[at + 1]])
}

fn u32_at(data: &[u8], at: usize) -> u32 {
    u32::from_be_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]])
}

fn table(tag: &str) -> &'static [u8] {
    let count = usize::from(u16_at(DATA, 4));
    let entry = (0..count).map(|i| 12 + 16 * i).find(|&at| &DATA[at..at + 4] == tag.as_bytes()).expect("a table");
    let start = u32_at(DATA, entry + 8) as usize;
    &DATA[start..start + u32_at(DATA, entry + 12) as usize]
}

impl Face {
    fn new() -> Face {
        let (head, os2, hhea) = (table("head"), table("OS/2"), table("hhea"));
        let factor = 1000.0 / f64::from(u16_at(head, 18));
        let scaled = |data: &[u8], at: usize| f64::from(u16_at(data, at) as i16) * factor;
        let count = usize::from(u16_at(table("maxp"), 4));
        let measured = usize::from(u16_at(hhea, 34));
        let hmtx = table("hmtx");
        let metrics: Vec<(u16, u16)> = (0..count)
            .map(|glyph| {
                let edge = if glyph < measured { 4 * glyph + 2 } else { 4 * measured + 2 * (glyph - measured) };
                (u16_at(hmtx, 4 * glyph.min(measured - 1)), u16_at(hmtx, edge))
            })
            .collect();
        let mut glyphs = characters();
        glyphs.insert(0xa0, glyphs[&0x20]);
        let widths =
            glyphs.iter().map(|(&code, &glyph)| (code, f64::from(metrics[usize::from(glyph)].0) * factor)).collect();
        let loca = table("loca");
        Face {
            ascent: scaled(os2, 68),
            descent: scaled(os2, 70),
            bounds: [36, 38, 40, 42].map(|at| scaled(head, at)),
            stem: 50 + (f64::from(u16_at(os2, 4)) / 65.0).powi(2) as i64,
            default_width: f64::from(metrics[0].0) * factor,
            glyphs,
            widths,
            metrics,
            places: (0..=count).map(|i| u32_at(loca, 4 * i) as usize).collect(),
        }
    }

    pub fn width(&self, character: char) -> f64 {
        self.code_width(character.into())
    }

    fn code_width(&self, code: u32) -> f64 {
        self.widths.get(&code).copied().unwrap_or(self.default_width)
    }

    fn glyph(&self, number: u16) -> &'static [u8] {
        &table("glyf")[self.places[usize::from(number)]..self.places[usize::from(number) + 1]]
    }

    /// A font file with the glyphs of these characters.
    pub fn subset(&self, codes: &[u32]) -> Vec<u8> {
        let mut kept: Vec<u16> = vec![0];
        let mut places: HashMap<u16, u16> = HashMap::from([(0, 0)]);
        let mut keep = |glyph: u16, kept: &mut Vec<u16>| {
            *places.entry(glyph).or_insert_with(|| {
                kept.push(glyph);
                kept.len() as u16 - 1
            })
        };
        let of_codes: Vec<u16> =
            codes.iter().map(|code| keep(self.glyphs.get(code).copied().unwrap_or(0), &mut kept)).collect();
        let (mut glyf, mut loca) = (Vec::new(), Vec::new());
        let mut n = 0;
        while n < kept.len() {
            let mut data = self.glyph(kept[n]).to_vec();
            for at in parts(&data) {
                let place = keep(u16_at(&data, at), &mut kept);
                data[at..at + 2].copy_from_slice(&place.to_be_bytes());
            }
            loca.push(glyf.len());
            glyf.extend(data);
            glyf.resize(glyf.len().next_multiple_of(4), 0);
            n += 1;
        }
        loca.push(glyf.len());

        let mut tables: BTreeMap<&str, Vec<u8>> = BTreeMap::new();
        for tag in ["name", "OS/2", "cvt ", "fpgm", "prep"] {
            tables.insert(tag, table(tag).to_vec());
        }
        tables.insert("post", [&[0, 3, 0, 0], &table("post")[4..16], &[0; 16]].concat());
        let changed = |tag: &str, at: usize, value: u16| {
            let mut data = table(tag).to_vec();
            data[at..at + 2].copy_from_slice(&value.to_be_bytes());
            data
        };
        let metrics: Vec<(u16, u16)> = kept.iter().map(|&glyph| self.metrics[usize::from(glyph)]).collect();
        // The last glyphs that are equally wide share one number.
        let last = metrics[metrics.len() - 1].0;
        let measured = metrics.iter().rposition(|metric| metric.0 != last).map_or(1, |i| i + 2);
        let words = metrics[..measured].iter().flat_map(|&(width, edge)| [width, edge]);
        tables.insert("hmtx", packed(words.chain(metrics[measured..].iter().map(|metric| metric.1))));
        tables.insert("hhea", changed("hhea", 34, measured as u16));
        tables.insert("maxp", changed("maxp", 4, kept.len() as u16));
        let count = codes.len() as u16;
        tables.insert("cmap", packed([0, 1, 1, 0, 0, 12, 6, 10 + count * 2, 0, 0, count].into_iter().chain(of_codes)));
        let is_long = glyf.len().div_ceil(2) > 0xffff;
        let places = loca.iter();
        tables.insert(
            "loca",
            if is_long {
                places.flat_map(|&at| (at as u32).to_be_bytes()).collect()
            } else {
                places.flat_map(|&at| ((at / 2) as u16).to_be_bytes()).collect()
            },
        );
        tables.insert("glyf", glyf);
        let mut head = changed("head", 50, u16::from(is_long));
        head[8..12].fill(0);
        tables.insert("head", head);
        file(&tables)
    }
}

/// Where the numbers of other glyphs stand in a glyph made from them.
fn parts(data: &[u8]) -> Vec<usize> {
    let mut found = Vec::new();
    if data.len() <= 2 || (u16_at(data, 0) as i16) >= 0 {
        return found;
    }
    let (mut at, mut flags) = (10, HAS_MORE);
    while flags & HAS_MORE != 0 {
        flags = u16_at(data, at);
        found.push(at + 2);
        at += if flags & HAS_WORDS != 0 { 8 } else { 6 };
        at += match flags {
            _ if flags & HAS_SCALE != 0 => 2,
            _ if flags & HAS_TWO_SCALES != 0 => 4,
            _ if flags & HAS_MATRIX != 0 => 8,
            _ => 0,
        };
    }
    found
}

fn packed(words: impl Iterator<Item = u16>) -> Vec<u8> {
    words.flat_map(u16::to_be_bytes).collect()
}

/// The glyph of each character, from the last table with all of Unicode.
fn characters() -> HashMap<u32, u16> {
    let cmap = table("cmap");
    let entries = (0..usize::from(u16_at(cmap, 2))).map(|i| 4 + 8 * i);
    let is_unicode = |at: &usize| match (u16_at(cmap, *at), u16_at(cmap, *at + 2)) {
        (3, _) => true,
        (0, encoding) => encoding != 5,
        _ => false,
    };
    let start =
        entries.filter(is_unicode).last().map(|at| u32_at(cmap, at + 4) as usize).expect("a table of characters");
    let groups = &cmap[start..];
    assert_eq!(u16_at(groups, 0), 12, "the font of this crate has such a table");
    let mut glyphs = HashMap::new();
    for i in 0..u32_at(groups, 12) as usize {
        let at = 16 + 12 * i;
        let (first, last, glyph) = (u32_at(groups, at), u32_at(groups, at + 4), u32_at(groups, at + 8));
        glyphs.extend((first..=last).map(|code| (code, (glyph + code - first) as u16)));
    }
    glyphs
}

fn checksum(data: &[u8]) -> u32 {
    let word = |chunk: &[u8]| {
        let mut bytes = [0; 4];
        bytes[..chunk.len()].copy_from_slice(chunk);
        u32::from_be_bytes(bytes)
    };
    data.chunks(4).fold(0, |sum, chunk| sum.wrapping_add(word(chunk)))
}

fn file(tables: &BTreeMap<&str, Vec<u8>>) -> Vec<u8> {
    let count = tables.len() as u16;
    let power = count.ilog2() as u16;
    let range = 16 << power;
    let mut out = [&[0, 1, 0, 0][..], &packed([count, range, power, count * 16 - range].into_iter())].concat();
    let mut start = 12 + 16 * tables.len();
    let mut head = 0;
    for (tag, data) in tables {
        if *tag == "head" {
            head = start;
        }
        out.extend(tag.as_bytes());
        for number in [checksum(data), start as u32, data.len() as u32] {
            out.extend(number.to_be_bytes());
        }
        start += data.len().next_multiple_of(4);
    }
    for data in tables.values() {
        out.extend(data);
        out.resize(out.len().next_multiple_of(4), 0);
    }
    let sum = 0xb1b0_afba_u32.wrapping_sub(checksum(&out));
    out[head + 8..head + 12].copy_from_slice(&sum.to_be_bytes());
    out
}

/// The characters of the font that a file uses, in sets of up to 256. The
/// first set keeps the characters of ASCII at their places.
pub(crate) struct Subsets {
    places: HashMap<u32, usize>,
    pub sets: Vec<Vec<u32>>,
    next: usize,
}

impl Subsets {
    pub fn new() -> Subsets {
        let mut places: HashMap<u32, usize> =
            (32..128).filter(|code| FACE.glyphs.contains_key(code)).map(|code| (code, code as usize)).collect();
        places.insert(0, 0);
        Subsets { places, sets: vec![[vec![0; 32], (32..128).collect()].concat()], next: 1 }
    }

    /// Text as bytes of the sets: the number of a set with its bytes.
    pub fn split(&mut self, text: &str) -> Vec<(usize, Vec<u8>)> {
        let mut runs: Vec<(usize, Vec<u8>)> = Vec::new();
        for character in text.chars() {
            let place = self.place(if character == '\u{a0}' { 32 } else { character.into() });
            let (set, byte) = (place >> 8, (place & 0xff) as u8);
            match runs.last_mut() {
                Some((last, bytes)) if *last == set => bytes.push(byte),
                _ => runs.push((set, vec![byte])),
            }
        }
        runs
    }

    fn place(&mut self, code: u32) -> usize {
        if let Some(&place) = self.places.get(&code) {
            return place;
        }
        if !FACE.glyphs.contains_key(&code) {
            return 0;
        }
        if self.next < 32 {
            self.sets[0][self.next] = code;
        } else {
            // Each set has a blank at its place, and nothing at place 0.
            if self.next & 0xff == 32 {
                self.sets[self.next >> 8].push(32);
                self.next += 1;
            }
            if self.next & 0xff == 0 {
                self.sets.push(vec![0]);
                self.next += 1;
            }
            self.sets[self.next >> 8].push(code);
        }
        let place = self.next;
        self.places.insert(code, place);
        self.next = if place == 31 { 128 } else { place + 1 };
        place
    }
}

/// The table that says which character each byte of a set is.
pub(crate) fn to_unicode(name: &str, set: &[u32]) -> String {
    let mut out = format!(
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap\n/CIDSystemInfo\n<< /Registry ({name})\n\
         /Ordering ({name})\n/Supplement 0\n>> def\n/CMapName /{name} def\n/CMapType 2 def\n1 begincodespacerange\n\
         <00> <{:02X}>\nendcodespacerange\n{} beginbfchar\n",
        set.len() - 1,
        set.len()
    );
    for (i, code) in set.iter().enumerate() {
        out += &format!("<{i:02X}> <{code:04X}>\n");
    }
    out + "endbfchar\nendcmap\nCMapName currentdict /CMap defineresource pop\nend\nend"
}

/// The name of a set: its number in letters, then the font.
pub(crate) fn subset_name(number: usize) -> String {
    let digits = format!("{number:06}");
    let letter = |digit: u8| char::from(b"ABCDEFGIJK"[usize::from(digit - b'0')]);
    digits.bytes().map(letter).collect::<String>() + "+DejaVuSans"
}

pub(crate) fn code_widths(set: &[u32]) -> Vec<f64> {
    set.iter().map(|&code| FACE.code_width(code)).collect()
}

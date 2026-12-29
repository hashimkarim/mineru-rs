//! The characters of a page as DocVortex's core cleans them up: hidden and
//! doubled text removed, each with its box, font and direction.

use std::collections::{HashMap, HashSet};

use docvortex_core::extraction;
use docvortex_core::text_snapshot::{self as snapshot, Angle, Glyph, InputCharacter, Properties};
use docvortex_pdfium::{Record, text_colors};
use pdfium::TextPage;
use unicode_normalization::UnicodeNormalization;

use crate::geom::BBox;
use crate::objects::addresses;

pub use docvortex_core::text_snapshot::{Character, Font, TextSnapshot};

/// The text of a page.
pub struct PageText {
    pub snapshot: TextSnapshot,
    /// Characters PDFium's text page has.
    pub raw_count: usize,
    /// Characters whose Unicode value the file does not give.
    pub unmapped: Vec<usize>,
}

/// Text objects by address: whether they are seen, and the clip on them.
pub type Visibility = HashMap<usize, (bool, Option<BBox>)>;

/// The names Python 3.12 gives the ideographs of Unicode 15.0.
pub fn is_han(c: char) -> bool {
    matches!(c as u32,
        0x3400..=0x4DBF | 0x4E00..=0x9FFF | 0x20000..=0x2A6DF | 0x2A700..=0x2B739 | 0x2B740..=0x2B81D
        | 0x2B820..=0x2CEA1 | 0x2CEB0..=0x2EBE0 | 0x30000..=0x3134A | 0x31350..=0x323AF)
}

/// The ideograph that a radical stands for.
fn radical(c: char) -> Option<char> {
    static TABLE: std::sync::LazyLock<HashMap<char, char>> = std::sync::LazyLock::new(|| {
        let code = |hex: &str| u32::from_str_radix(hex, 16).ok().and_then(char::from_u32);
        let entry = |line: &str| line.split_once(' ').and_then(|(a, b)| Some((code(a)?, code(b)?)));
        include_str!("../data/radicals.txt").lines().filter(|l| !l.starts_with('#')).filter_map(entry).collect()
    });
    TABLE.get(&c).copied()
}

/// One form for the variants of an ideograph.
fn canonical(text: &str) -> String {
    let mut chars = text.chars();
    match (chars.next(), chars.next()) {
        (Some(c), None) if (0x2E80..=0x2FDF).contains(&(c as u32)) => radical(c).unwrap_or(c).to_string(),
        (Some(_), None) => text.nfkc().collect(),
        _ => text.to_string(),
    }
}

fn describe(properties: &mut HashMap<String, Properties>, text: String) {
    if properties.contains_key(&text) {
        return;
    }
    let mut chars = text.chars();
    let only = chars.next().filter(|_| chars.next().is_none());
    let space = !text.is_empty() && text.chars().all(pyext::is_space);
    let value = Properties { space, canonical: text.clone(), han: only.is_some_and(is_han) };
    properties.insert(text, value);
}

fn number_key(value: f64) -> u64 {
    if value == 0.0 { 0 } else { value.to_bits() }
}

fn angles(glyphs: &[Glyph]) -> HashMap<u64, Angle> {
    let angle = |v: f64| Angle {
        cos: v.cos(),
        sin: v.sin(),
        rounded: number_key(pyext::round_n(v, 3)),
        bucket: pyext::round0(v * 1000.0) as i64,
    };
    glyphs.iter().map(|g| (g.angle.to_bits(), angle(g.angle))).collect()
}

/// Values that a page can sensibly have.
fn is_usable(r: &Record) -> bool {
    let ordinary = |v: f64| v.is_finite() && v.abs() <= 1e12;
    let bbox = |b: Option<(f64, f64, f64, f64)>| b.is_none_or(|b| [b.0, b.1, b.2, b.3].into_iter().all(ordinary));
    ordinary(r.1) && ordinary(r.5) && bbox(r.2) && bbox(r.3) && r.9.is_none_or(|p| ordinary(p.0) && ordinary(p.1))
}

fn char_of(code: u32) -> char {
    char::from_u32(code).unwrap_or('\u{fffd}')
}

/// Characters with an unknown value that were neither repaired nor merged.
fn unmapped(chars: &[Character], mut errors: HashMap<usize, u32>) -> Vec<usize> {
    for source in chars.iter().filter(|c| c.sources.len() > 1).flat_map(|c| &c.sources) {
        errors.remove(source);
    }
    let is_error = |c: &&Character| {
        let code = errors.get(&c.index).copied();
        c.sources == [c.index] && code.is_some_and(|code| code != 2 && c.text.chars().map(u32::from).eq([code]))
    };
    let mut found: Vec<usize> = chars.iter().filter(is_error).map(|c| c.index).collect();
    found.sort_unstable();
    found.dedup();
    found
}

/// Reads a text page. `frame` is the page's box as PDFium gives it, and
/// `repair` finds the values of characters that have none.
pub fn read(
    text: &TextPage,
    frame: BBox,
    rotation: i32,
    visibility: Option<&Visibility>,
    repair: impl FnOnce(&[usize]) -> HashMap<usize, u32>,
) -> Option<PageText> {
    let fns = text.fns();
    let count = text.count_chars().ok()?;
    let functions = addresses![fns;
        FPDFText_GetUnicode, FPDFText_GetCharAngle, FPDFText_GetLooseCharBox, FPDFText_GetCharBox,
        FPDFText_GetFontInfo, FPDFText_GetFontSize, FPDFText_GetFontWeight, FPDFText_GetTextObject,
        FPDFTextObj_GetTextRenderMode, FPDFText_GetCharOrigin, FPDFText_IsGenerated, FPDFTextObj_GetFont,
        FPDFFont_GetIsEmbedded, FPDFFont_GetFontData, FPDFText_HasUnicodeMapError,
    ];
    let handle = text.raw() as usize;
    let mut errors = HashMap::new();
    // SAFETY: the addresses are those of PDFium's functions with the types that are
    // expected, and what they read is open.
    let read = unsafe { docvortex_pdfium::read_characters(functions, handle, count, true, Some(&mut errors)) };
    let (mut records, fonts) = read.ok()?;
    crate::unicode::repair(&mut records, &fonts, repair);

    let mut properties = HashMap::new();
    let mut texts: HashSet<char> = records.iter().map(|r| char_of(r.0)).collect();
    texts.extend(records.windows(2).filter_map(|pair| {
        let (high, low) = (pair[0].0, pair[1].0);
        let is_pair = (0xD800..=0xDBFF).contains(&high) && (0xDC00..=0xDFFF).contains(&low);
        is_pair.then(|| char_of(0x10000 + ((high - 0xD800) << 10) + low - 0xDC00))
    }));
    texts.into_iter().for_each(|c| describe(&mut properties, c.to_string()));

    let names: Vec<(String, i32)> =
        fonts.iter().map(|(name, flags)| (String::from_utf8_lossy(name).into_owned(), *flags)).collect();
    let rows = records.iter().map(|r| {
        let selected = if r.1 == 0.0 { r.2 } else { r.3 };
        (selected.unwrap_or_default().into(), r.2.map(Into::into), r.3.map(Into::into), r.9.map(Into::into))
    });
    let size = [(frame[2] - frame[0]).abs().ceil(), (frame[3] - frame[1]).abs().ceil()];
    let geometry = extraction::materialize(rows.collect(), frame, size, rotation);

    let mut fonts: Vec<Font> = Vec::new();
    let mut font_ids = HashMap::new();
    let mut objects = HashMap::new();
    let mut input = Vec::with_capacity(records.len());
    for (index, (r, (bbox, loose, tight, origin))) in records.into_iter().zip(geometry).enumerate() {
        let (name, flags) = &names[r.4];
        let font = *font_ids.entry((name.as_str(), *flags, number_key(r.5), r.6)).or_insert_with(|| {
            fonts.push(Font { name: name.clone(), name_id: r.4, flags: *flags, size: r.5, weight: r.6 });
            fonts.len() - 1
        });
        let next = objects.len();
        let object = (r.7 != 0).then(|| *objects.entry(r.7).or_insert(next));
        let (seen, clip) = visibility.and_then(|v| v.get(&r.7)).copied().unwrap_or((true, None));
        input.push(InputCharacter {
            admitted: seen && is_usable(&r),
            clip,
            character: Character {
                text: char_of(r.0).to_string(),
                bbox,
                rotation: r.1,
                font,
                index,
                sources: vec![index],
                code: r.0,
                generated: r.10,
                object,
                mode: r.8,
                writing_angle: f64::from(rotation) * (std::f64::consts::PI / 180.0) - r.1,
                origin,
                loose,
                tight,
                visible: None,
            },
        });
    }
    let mut chars = snapshot::initialize(input, &properties);

    let mut runs = snapshot::writing_runs(&chars);
    let mut directions = HashMap::new();
    loop {
        let requested = snapshot::advance_writing_angles(&mut chars, &mut runs, &directions);
        if requested.is_empty() {
            break;
        }
        for (dx, dy) in requested {
            let (x, y) = (f64::from_bits(dx), f64::from_bits(dy));
            let valid = pyext::hypot(x, y) > 0.001;
            directions.insert((dx, dy), (valid, if valid { y.atan2(x) } else { 0.0 }));
        }
    }
    if chars.iter().any(|c| c.mode == Some(3)) {
        let mut queries = Vec::new();
        let mut asked = HashMap::new();
        for c in &chars {
            if let Some(object) = c.object {
                asked.entry(object).or_insert_with(|| {
                    queries.push((c.index, c.mode));
                    queries.len() - 1
                });
            }
        }
        let colors = [fns.FPDFText_GetFillColor as usize, fns.FPDFText_GetStrokeColor as usize];
        // SAFETY: the addresses are those of PDFium's functions with the types that are
        // expected, and what they read is open.
        let visible = unsafe { text_colors::read_visible(colors, handle, &queries) }.ok()?;
        for c in &mut chars {
            c.visible = Some(c.object.is_some_and(|o| visible[asked[&o]]));
        }
    }

    let chars = snapshot::restore_surrogates(chars, count).ok()?;
    for text in snapshot::mapping_metadata(&chars, &properties) {
        let value = canonical(&text);
        describe(&mut properties, value.clone());
        describe(&mut properties, text.clone());
        properties.entry(text).or_default().canonical = value;
    }
    let glyphs = snapshot::mapping_groups(chars, &properties);
    let turns = angles(&glyphs);
    let glyphs = snapshot::collapse_paints(glyphs, &turns, &properties).ok()?;
    let pairs = snapshot::hidden_pairs(&glyphs, &turns, &properties).ok()?;
    let mut normalized = HashMap::new();
    for indices in pairs.iter().flat_map(|(a, b)| [a, b]) {
        let text: String = indices.iter().map(|i| glyphs[*i].text.as_str()).collect();
        normalized.entry(text).or_insert_with_key(|text| {
            let value: String = text.nfkc().filter(|c| !pyext::is_space(*c)).collect();
            value.chars().for_each(|c| describe(&mut properties, c.to_string()));
            value
        });
    }
    let chars = snapshot::suppress_hidden(glyphs, pairs, &normalized, &properties);
    let unmapped = unmapped(&chars, errors);
    let snapshot = TextSnapshot { chars, fonts, extended: true, visible_only: visibility.is_some() };
    Some(PageText { snapshot, raw_count: count, unmapped })
}

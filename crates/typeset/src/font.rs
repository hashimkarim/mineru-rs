//! The fonts of PDF files: the standard ones, which every reader has, those for
//! Chinese, Japanese and Korean, and one that is put into the file.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::truetype;

/// One of the ten standard fonts with a sort of its own, of the three for East
/// Asian text, or DejaVu Sans.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Font {
    Standard(u8),
    Cid(u8),
    Unicode,
}

struct Standard {
    name: &'static str,
    ascent: f64,
    descent: f64,
    widths: Vec<u32>,
    /// The byte for each character.
    codes: &'static HashMap<char, u8>,
    /// The name of the encoding, if the file says it.
    encoding: Option<&'static str>,
}

struct Cid {
    #[cfg(test)]
    name: &'static str,
    ascent: f64,
    descent: f64,
    /// Of characters that are not 1000 wide.
    widths: HashMap<char, u32>,
    /// The font in a PDF file, with a place for its name there.
    object: &'static str,
}

static ENCODINGS: LazyLock<Vec<HashMap<char, u8>>> = LazyLock::new(|| {
    let lines = include_str!("data/encodings.tsv").lines().skip(1);
    lines
        .map(|line| pairs(line.split('\t').nth(1).unwrap_or(""), 16).map(|(c, code)| (c, code as u8)).collect())
        .collect()
});

static STANDARD: LazyLock<Vec<Standard>> = LazyLock::new(|| {
    let lines = include_str!("data/fonts.tsv").lines().skip(1);
    lines
        .map(|line| {
            let fields: Vec<&'static str> = line.split('\t').collect();
            let encoding = ["Symbol", "ZapfDingbats"].iter().position(|name| *name == fields[0]).map_or(0, |i| i + 1);
            Standard {
                name: fields[0],
                ascent: fields[1].parse().expect("a number"),
                descent: fields[2].parse().expect("a number"),
                widths: fields[3].split(' ').map(|width| width.parse().expect("a number")).collect(),
                codes: &ENCODINGS[encoding],
                encoding: (encoding == 0).then_some("WinAnsiEncoding"),
            }
        })
        .collect()
});

static CID: LazyLock<Vec<Cid>> = LazyLock::new(|| {
    let lines = include_str!("data/cid_fonts.tsv").lines().skip(1);
    lines
        .map(|line| {
            let fields: Vec<&'static str> = line.split('\t').collect();
            Cid {
                #[cfg(test)]
                name: fields[0],
                ascent: fields[1].parse().expect("a number"),
                descent: fields[2].parse().expect("a number"),
                widths: pairs(fields[3], 10).collect(),
                object: fields[4],
            }
        })
        .collect()
});

/// Characters in hexadecimal with a number each.
fn pairs(text: &'static str, radix: u32) -> impl Iterator<Item = (char, u32)> {
    text.split(' ').map(move |pair| {
        let (character, value) = pair.split_once(':').expect("a pair");
        let character = u32::from_str_radix(character, 16).ok().and_then(char::from_u32);
        (character.expect("a character"), u32::from_str_radix(value, radix).expect("a number"))
    })
}

/// Text in the bytes of a standard font.
pub(crate) struct Run {
    pub font: Font,
    pub bytes: Vec<u8>,
}

impl Font {
    pub const HELVETICA: Font = Font::Standard(0);
    pub const HELVETICA_BOLD: Font = Font::Standard(1);
    pub const COURIER: Font = Font::Standard(4);
    const SYMBOL: Font = Font::Standard(8);
    const DINGBATS: Font = Font::Standard(9);
    pub const CHINESE: Font = Font::Cid(0);
    pub const JAPANESE: Font = Font::Cid(1);
    pub const KOREAN: Font = Font::Cid(2);

    /// The font of the same family that is bold and italic or not; most
    /// families have only one.
    pub fn with(self, is_bold: bool, is_italic: bool) -> Font {
        match self {
            Font::Standard(i @ 0..8) => Font::Standard(i / 4 * 4 + u8::from(is_bold) + 2 * u8::from(is_italic)),
            other => other,
        }
    }

    /// Whether it is bold and italic. Families with one font count as both.
    pub fn style(self) -> (bool, bool) {
        match self {
            Font::Standard(i @ 0..8) => (i % 2 == 1, i % 4 >= 2),
            Font::Standard(_) => (false, false),
            _ => (true, true),
        }
    }

    #[cfg(test)]
    fn name(self) -> &'static str {
        match self {
            Font::Standard(i) => STANDARD[usize::from(i)].name,
            Font::Cid(i) => CID[usize::from(i)].name,
            Font::Unicode => "DocVortex-DejaVuSans",
        }
    }

    /// How far it reaches above and below the line, for a size.
    pub(crate) fn reach(self, size: f64) -> (f64, f64) {
        let (ascent, descent) = match self {
            Font::Standard(i) => (STANDARD[usize::from(i)].ascent, STANDARD[usize::from(i)].descent),
            Font::Cid(i) => (CID[usize::from(i)].ascent, CID[usize::from(i)].descent),
            Font::Unicode => (truetype::FACE.ascent, truetype::FACE.descent),
        };
        (ascent * size / 1000.0, descent * size / 1000.0)
    }

    pub fn width(self, text: &str, size: f64) -> f64 {
        match self {
            Font::Unicode => text.chars().map(|c| truetype::FACE.width(c)).sum::<f64>() * 0.001 * size,
            _ => self.scaled(text.chars().map(|c| self.units(c)).sum(), size),
        }
    }

    pub(crate) fn char_width(self, character: char, size: f64) -> f64 {
        match self {
            Font::Unicode => truetype::FACE.width(character) * 0.001 * size,
            _ => self.scaled(self.units(character), size),
        }
    }

    fn scaled(self, units: u32, size: f64) -> f64 {
        if matches!(self, Font::Cid(_)) { size * 0.001 * f64::from(units) } else { f64::from(units) * 0.001 * size }
    }

    /// The width of a character in thousandths of the size.
    fn units(self, character: char) -> u32 {
        match self {
            Font::Cid(i) => CID[usize::from(i)].widths.get(&character).copied().unwrap_or(1000),
            Font::Standard(i) => {
                let width = |i: u8| {
                    let font = &STANDARD[usize::from(i)];
                    font.codes.get(&character).map(|&code| font.widths[usize::from(code)])
                };
                let square = || STANDARD[9].widths[usize::from(b'n')];
                width(i).or_else(|| width(8)).or_else(|| width(9)).unwrap_or_else(square)
            }
            Font::Unicode => 0,
        }
    }

    /// Text split into the parts that this standard font has, that Symbol has
    /// and that ZapfDingbats has. What none has becomes a black square.
    pub(crate) fn runs(self, text: &str) -> Vec<Run> {
        let mut runs = Vec::new();
        encode(text, &[self, Font::SYMBOL, Font::DINGBATS], &mut runs);
        runs
    }

    /// The object of a font that is not put into the file.
    pub(crate) fn object(self, name: &str) -> String {
        match self {
            Font::Standard(i) => {
                let font = &STANDARD[usize::from(i)];
                let encoding = font.encoding.map(|name| format!(" /Encoding /{name}")).unwrap_or_default();
                format!("<<\n/BaseFont /{}{encoding} /Name /{name} /Subtype /Type1 /Type /Font\n>>", font.name)
            }
            Font::Cid(i) => CID[usize::from(i)].object.replace("\\n", "\n").replace("{name}", name),
            Font::Unicode => unreachable!("DejaVu Sans is put into the file"),
        }
    }
}

fn encode(text: &str, fonts: &[Font], runs: &mut Vec<Run>) {
    let Some((&font, others)) = fonts.split_first() else {
        runs.push(Run { font: Font::DINGBATS, bytes: vec![b'n'; text.chars().count()] });
        return;
    };
    let Font::Standard(i) = font else { return };
    let codes = STANDARD[usize::from(i)].codes;
    let mut rest = text;
    while !rest.is_empty() {
        let is_known = |c: &char| codes.contains_key(c);
        let known: usize = rest.chars().take_while(is_known).map(char::len_utf8).sum();
        if known > 0 {
            runs.push(Run { font, bytes: rest[..known].chars().map(|c| codes[&c]).collect() });
            rest = &rest[known..];
        }
        let unknown: usize = rest.chars().take_while(|c| !is_known(c)).map(char::len_utf8).sum();
        if unknown > 0 {
            encode(&rest[..unknown], others, runs);
            rest = &rest[unknown..];
        }
    }
}

/// The byte of a character in the encoding PDF files have for texts about them.
pub(crate) fn document_code(character: char) -> Option<u8> {
    ENCODINGS[3].get(&character).copied()
}

/// Bytes as they stand between brackets in a PDF file.
pub(crate) fn escape(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len());
    for &byte in bytes {
        match byte {
            b'\\' | b'(' | b')' => out.extend(['\\', char::from(byte)]),
            b' '..=b'~' => out.push(char::from(byte)),
            _ => out += &format!("\\{byte:03o}"),
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_text_by_fonts() {
        let shown = |text: &str| {
            let show = |run: &Run| format!("{} {}", run.font.name(), escape(&run.bytes));
            Font::HELVETICA.runs(text).iter().map(show).collect::<Vec<_>>().join(", ")
        };
        assert_eq!(shown("a(€)"), "Helvetica a\\(\\200\\)");
        assert_eq!(shown("α\u{200b}βz"), "Symbol a, ZapfDingbats n, Symbol b, Helvetica z");
        assert_eq!(shown("\u{81}\u{1}"), "ZapfDingbats nn");
    }

    #[test]
    fn fonts_of_a_family() {
        assert_eq!(Font::COURIER.with(true, true).name(), "Courier-BoldOblique");
        assert_eq!(Font::HELVETICA_BOLD.with(false, true).name(), "Helvetica-Oblique");
        assert_eq!(Font::CHINESE.with(true, false).name(), "STSong-Light");
    }
}

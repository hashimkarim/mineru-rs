//! The code pages of DOS and Windows, as Python decodes them. The tables come
//! from `tools/gen_codepages.py`.

use std::collections::BTreeMap;
use std::io::Read;
use std::sync::LazyLock;

/// What a byte is that stands for no character.
const NONE: u16 = 0xffff;
/// What the first byte of a pair is.
const LEAD: u16 = 0xfffe;

struct Table {
    single: Vec<u16>,
    pairs: BTreeMap<u8, Vec<u16>>,
}

static TABLES: LazyLock<BTreeMap<u16, Table>> = LazyLock::new(|| {
    let mut data = Vec::new();
    flate2::read::DeflateDecoder::new(&include_bytes!("codepages.bin")[..]).read_to_end(&mut data).expect("good data");
    let units = |data: &[u8]| data.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit)).collect::<Vec<_>>();
    let mut tables = BTreeMap::new();
    let mut rest = &data[..];
    while let [a, b, count, tail @ ..] = rest {
        let (single, mut tail) = tail.split_at(512);
        let mut pairs = BTreeMap::new();
        for _ in 0..*count {
            pairs.insert(tail[0], units(&tail[1..513]));
            tail = &tail[513..];
        }
        tables.insert(u16::from_le_bytes([*a, *b]), Table { single: units(single), pairs });
        rest = tail;
    }
    tables
});

/// A code page that Python knows by its number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CodePage(u16);

impl CodePage {
    pub const WESTERN: Self = Self(1252);
    /// These are smaller than Microsoft's 932, 950 and 936, or larger.
    pub const SHIFT_JIS: Self = Self(65101);
    pub const BIG5: Self = Self(65102);
    pub const GB18030: Self = Self(65103);
    pub const MAC_ROMAN: Self = Self(65104);
    pub const EUC_KR: Self = Self(65105);

    pub fn new(number: i64) -> Option<Self> {
        let number = u16::try_from(number).ok()?;
        (number <= 65001 && (number == 65001 || TABLES.contains_key(&number))).then_some(Self(number))
    }

    pub fn number(self) -> u16 {
        self.0
    }

    /// The text, with `None` for each mistake.
    fn chars(self, data: &[u8]) -> Vec<Option<char>> {
        let Some(table) = TABLES.get(&self.0) else {
            let chunks = data.utf8_chunks();
            return chunks
                .flat_map(|c| c.valid().chars().map(Some).chain((!c.invalid().is_empty()).then_some(None)))
                .collect();
        };
        let mut out = Vec::with_capacity(data.len());
        let mut rest = data;
        while let [first, tail @ ..] = rest {
            let mut after = tail;
            let mut unit = table.single[usize::from(*first)];
            if self == Self::GB18030 && *first >= 0x80 && rest.len() < 4 && tail.first().is_some_and(u8::is_ascii_digit)
            {
                // Four bytes that are cut off are one mistake.
                out.push(None);
                break;
            }
            if unit == LEAD {
                if self == Self::GB18030
                    && let Some(c) = four_bytes(rest)
                {
                    out.push(Some(c));
                    rest = &tail[3..];
                    continue;
                }
                unit = tail.first().map_or(NONE, |second| table.pairs[first][usize::from(*second)]);
                if unit != NONE {
                    after = &tail[1..];
                }
            }
            rest = after;
            out.push(if unit == NONE { None } else { char::from_u32(unit.into()) });
        }
        out
    }

    /// The text, or `None` if it has mistakes.
    pub fn decode(self, data: &[u8]) -> Option<String> {
        self.chars(data).into_iter().collect()
    }

    /// The text up to the first mistake.
    pub fn decode_start(self, data: &[u8]) -> String {
        self.chars(data).into_iter().map_while(|c| c).collect()
    }

    /// The text with a sign for each mistake.
    pub fn decode_lossy(self, data: &[u8]) -> String {
        self.chars(data).into_iter().map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect()
    }
}

/// A character of GB 18030 that takes four bytes.
fn four_bytes(data: &[u8]) -> Option<char> {
    let data = data.first_chunk::<4>().filter(|data| data[1].is_ascii_digit() && data[3].is_ascii_digit())?;
    let (text, has_mistakes) = encoding_rs::GB18030.decode_without_bom_handling(data);
    text.chars().next().filter(|_| !has_mistakes && text.chars().count() == 1)
}

/// UTF-16 with the low byte first, with a sign for each mistake.
pub fn utf16_lossy(data: &[u8]) -> String {
    let (pairs, rest) = data.as_chunks();
    let units = pairs.iter().map(|pair| u16::from_le_bytes(*pair));
    let mut out: String = char::decode_utf16(units).map(|c| c.unwrap_or(char::REPLACEMENT_CHARACTER)).collect();
    // A pair that is cut in its second half is one mistake.
    let is_cut_pair = pairs.last().is_some_and(|pair| (0xd8..0xdc).contains(&pair[1]));
    if !rest.is_empty() && !is_cut_pair {
        out.push(char::REPLACEMENT_CHARACTER);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(number: i64) -> CodePage {
        CodePage::new(number).unwrap()
    }

    #[test]
    fn as_python_decodes() {
        assert_eq!(page(1252).decode_lossy(b"\x80\x81"), "€\u{fffd}");
        assert_eq!(page(437).decode(b"\x80\xff").unwrap(), "Ç\u{a0}");
        assert_eq!(page(932).decode_lossy(b"\x81\xffA"), "\u{fffd}\u{f8f3}A");
        assert_eq!(page(936).decode_lossy(b"\xff\x81A\x81"), "\u{fffd}\u{4e04}\u{fffd}");
        assert_eq!(page(950).decode_lossy(b"\xff\x81A"), "\u{fffd}\u{fffd}A");
        assert_eq!(page(1361).decode_lossy(b"\xa0A"), "\u{3141}");
        assert_eq!(page(65001).decode_lossy(b"\xc3\xa9\xff"), "é\u{fffd}");
        assert_eq!(page(1252).decode(b"\x81"), None);
        assert_eq!(CodePage::GB18030.decode_lossy(b"\x81\x30\x81\x30\x81\x30\x81"), "\u{80}\u{fffd}");
        assert_eq!(CodePage::new(1200), None);
    }

    #[test]
    fn wide() {
        assert_eq!(utf16_lossy(b"a\0\x3d\xd8\0"), "a\u{fffd}");
        assert_eq!(utf16_lossy(b"a\0b"), "a\u{fffd}");
    }
}

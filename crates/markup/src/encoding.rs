//! The encodings that documents name.

use codec::CodePage;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coding {
    Utf8,
    Latin1,
    Ascii,
    Utf16 {
        is_little: bool,
    },
    Utf32 {
        is_little: bool,
    },
    Page(CodePage),
    /// The two bytes of a character are both above 0xa0.
    PairPage(CodePage),
    Other(&'static encoding_rs::Encoding),
}

impl Coding {
    /// By the names that `iconv` knows.
    pub fn named(name: &str) -> Option<Self> {
        let name = name.trim_end_matches('/').to_ascii_lowercase();
        let page = |number: &str| CodePage::new(number.parse().ok()?).map(Self::Page);
        let other = |label: &str| encoding_rs::Encoding::for_label(label.as_bytes()).map(Self::Other);
        match name.as_str() {
            "utf-8" | "utf8" => Some(Self::Utf8),
            "iso-8859-1" | "iso8859-1" | "iso_8859-1" | "iso88591" | "8859_1" | "latin1" | "latin-1" | "l1"
            | "iso-latin-1" | "iso latin 1" | "iso-ir-100" => Some(Self::Latin1),
            "ascii" | "us-ascii" | "us" | "ansi_x3.4-1968" | "iso646-us" => Some(Self::Ascii),
            "utf-16" | "utf16" | "utf-16le" | "ucs-2" | "ucs2" | "ucs-2le" => Some(Self::Utf16 { is_little: true }),
            "utf-16be" | "ucs-2be" => Some(Self::Utf16 { is_little: false }),
            "utf-32le" | "ucs-4le" => Some(Self::Utf32 { is_little: true }),
            "utf-32be" | "ucs-4be" => Some(Self::Utf32 { is_little: false }),
            "gb2312" | "euc-cn" | "euccn" => CodePage::new(936).map(Self::PairPage),
            "gbk" | "cp936" | "ms936" | "windows-936" => page("936"),
            "big5" | "big-5" | "big-five" | "cn-big5" | "cp950" => page("950"),
            "euc-kr" | "euckr" => CodePage::new(949).map(Self::PairPage),
            "uhc" | "cp949" => page("949"),
            "shift_jis" | "shift-jis" | "sjis" | "ms_kanji" | "csshiftjis" => page("932"),
            "ms932" | "cp932" | "windows-31j" | "ibm943" => page("932"),
            "gb18030" | "euc-jp" | "eucjp" | "iso-2022-jp" | "koi8-r" | "koi8-u" | "macintosh" | "tis-620" => {
                other(&name)
            }
            _ => {
                if let Some(number) = name.strip_prefix("windows-").or_else(|| name.strip_prefix("cp")) {
                    return page(number);
                }
                let number = name.strip_prefix("iso-8859-").or_else(|| name.strip_prefix("iso8859-"))?;
                match number {
                    "9" => page("28599"),
                    "11" => other("tis-620"),
                    _ => other(&format!("iso-8859-{number}")),
                }
            }
        }
    }

    /// The text up to the first mistake.
    pub fn decode(self, data: &[u8]) -> String {
        match self {
            Self::Utf8 => data.utf8_chunks().next().map_or(String::new(), |chunk| chunk.valid().to_string()),
            Self::Latin1 => data.iter().map(|c| char::from(*c)).collect(),
            Self::Ascii => data.iter().take_while(|c| c.is_ascii()).map(|c| char::from(*c)).collect(),
            Self::Utf16 { is_little } => {
                let read = if is_little { u16::from_le_bytes } else { u16::from_be_bytes };
                let units = data.as_chunks().0.iter().map(|unit| read(*unit));
                char::decode_utf16(units).map_while(Result::ok).collect()
            }
            Self::Utf32 { is_little } => {
                let read = if is_little { u32::from_le_bytes } else { u32::from_be_bytes };
                data.as_chunks().0.iter().map_while(|unit| char::from_u32(read(*unit))).collect()
            }
            Self::Page(page) if page.number() == 932 => {
                // Python has signs for single bytes that `iconv` refuses.
                let text = page.decode_start(data);
                text.split(|c| matches!(c, '\u{80}' | '\u{a0}' | '\u{f8f1}'..='\u{f8f3}'))
                    .next()
                    .unwrap_or("")
                    .to_string()
            }
            Self::Page(page) => page.decode_start(data),
            Self::PairPage(page) => {
                let mut end = 0;
                while let Some(first) = data.get(end) {
                    let is_pair = matches!(data.get(end..end + 2), Some([0xa1..=0xfe, 0xa1..=0xfe]));
                    if !first.is_ascii() && !is_pair {
                        break;
                    }
                    end += 1 + usize::from(is_pair);
                }
                page.decode_start(&data[..end])
            }
            Self::Other(encoding) => {
                let mut decoder = encoding.new_decoder_without_bom_handling();
                let mut out = String::with_capacity(data.len() * 3 + 16);
                let _ = decoder.decode_to_string_without_replacement(data, &mut out, true);
                out
            }
        }
    }
}

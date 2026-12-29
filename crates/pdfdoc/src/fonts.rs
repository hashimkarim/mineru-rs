//! The font for Chinese, Japanese and Korean text whose own font is not in the
//! file. Without it the result would depend on the fonts of the machine.

use std::cell::Cell;
use std::collections::HashMap;

use docvortex_pdfium::fonts::FontProvider;

static FONT: &[u8] = include_bytes!("../data/DroidSansFallbackFull.ttf");

/// Names of common fonts by the number of their character set.
const ALIASES: [(i32, &[&str]); 4] = [
    // Japanese
    (
        128,
        &[
            "heiseiminw3",
            "heiseikakugow5",
            "kozminpro",
            "msmincho",
            "mspmincho",
            "msgothic",
            "mspgothic",
            "yumincho",
            "yugothic",
            "meiryo",
            "notosanscjkjp",
            "notoserifcjkjp",
        ],
    ),
    // Korean
    (129, &["hygothic", "hysmyeongjo", "gulim", "batang", "dotum", "malgungothic", "notosanscjkkr", "notoserifcjkkr"]),
    // Simplified Chinese
    (
        134,
        &[
            "stsong",
            "simsun",
            "nsimsun",
            "simhei",
            "fangsong",
            "kaiti",
            "microsoftyahei",
            "songtisc",
            "heitisc",
            "droidsansfallbackfull",
            "droidsansfallback",
            "notosanscjksc",
            "notoserifcjksc",
            "宋体",
            "新宋体",
            "黑体",
            "仿宋",
            "楷体",
            "微软雅黑",
        ],
    ),
    // Traditional Chinese
    (
        136,
        &[
            "msung",
            "mhei",
            "mingliu",
            "pmingliu",
            "dfkaisb",
            "microsoftjhenghei",
            "songtitc",
            "heititc",
            "notosanscjktc",
            "notoserifcjktc",
            "新細明體",
            "細明體",
            "標楷體",
            "微軟正黑體",
        ],
    ),
];

const STYLES: [&str; 11] = [
    "bolditalic",
    "boldoblique",
    "semibold",
    "demibold",
    "regular",
    "medium",
    "normal",
    "italic",
    "oblique",
    "light",
    "bold",
];

/// The character set of a font whose name is not ASCII, or -1.
unsafe extern "C" fn classify(face: *const u8, size: usize, charset: i32) -> i32 {
    // SAFETY: PDFium gives the name of a font with its length.
    let face = unsafe { std::slice::from_raw_parts(face, size) };
    if !matches!(charset, 0 | 1) {
        return -1;
    }
    let encodings =
        [encoding_rs::UTF_8, encoding_rs::GB18030, encoding_rs::BIG5, encoding_rs::SHIFT_JIS, encoding_rs::EUC_KR];
    for encoding in encodings {
        let Some(name) = encoding.decode_without_bom_handling_and_without_replacement(face) else { continue };
        let name = name.trim_start_matches('@');
        let is_part = name.as_bytes().get(6) == Some(&b'+') && name.as_bytes()[..6].iter().all(u8::is_ascii_uppercase);
        let name = if is_part { &name[7..] } else { name };
        let plain = name.chars().filter(|c| !pyext::is_space(*c) && !matches!(c, ',' | '_' | '-'));
        let name = plain.collect::<String>().to_lowercase();
        let short = STYLES.iter().filter_map(|style| name.strip_suffix(style));
        for name in std::iter::once(name.as_str()).chain(short) {
            if let Some((charset, _)) = ALIASES.iter().find(|(_, names)| names.contains(&name)) {
                return *charset;
            }
            for (end, charset) in [("gb2312", 134), ("gbk", 134), ("big5", 136)] {
                if name.ends_with(end) {
                    return charset;
                }
            }
        }
    }
    -1
}

/// Where the tables of the font are, by name.
fn tables() -> HashMap<u32, (usize, usize)> {
    let long = |at: usize| u32::from_be_bytes([FONT[at], FONT[at + 1], FONT[at + 2], FONT[at + 3]]);
    let count = usize::from(u16::from_be_bytes([FONT[4], FONT[5]]));
    let entry = |i: usize| (long(12 + i * 16), (long(20 + i * 16) as usize, long(24 + i * 16) as usize));
    (0..count).map(entry).collect()
}

/// This thread's PDFium, with the font.
pub fn library() -> pdfium::Result<pdfium::Lib> {
    thread_local!(static INSTALLED: Cell<bool> = const { Cell::new(false) });
    let library = pdfium::Lib::shared()?;
    if !INSTALLED.replace(true) {
        let fns = library.fns();
        let addresses = [
            fns.FPDF_GetDefaultSystemFontInfo as usize,
            fns.FPDF_FreeDefaultSystemFontInfo as usize,
            fns.FPDF_SetSystemFontInfo as usize,
        ];
        let aliases = ALIASES.iter().flat_map(|(charset, names)| names.iter().map(|n| (n.to_string(), *charset)));
        // SAFETY: the addresses are those of PDFium's functions with the types that are
        // expected, and the provider goes before the library.
        let provider = unsafe {
            FontProvider::new(
                addresses,
                FONT.to_vec(),
                tables(),
                b"mineru-rs-droid-cjk-v1".to_vec(),
                aliases.collect(),
                STYLES.map(String::from).to_vec(),
                classify as *const () as usize,
            )
        };
        provider.and_then(|p| p.install()).map_err(|message| pdfium::Error { message, code: None })?;
    }
    Ok(library)
}

//! Characters of old symbol fonts: the port of `decode_office_symbol` in
//! `foundation/_symbol_fonts.py`.

/// The slots of Adobe's Symbol font, by runs.
const SYMBOL: &[(u32, &str)] = &[
    (0x20, " !∀#∃%&∋()∗+,−./"),
    (0x30, "0123456789:;<=>?"),
    (0x40, "≅ΑΒΧΔΕΦΓΗΙϑΚΛΜΝΟ"),
    (0x50, "ΠΘΡΣΤΥςΩΞΨΖ[∴]⊥_"),
    (0x61, "αβχδεφγηιϕκλμνο"),
    (0x70, "πθρστυϖωξψζ{|}∼"),
    (0xA0, "€ϒ′≤⁄∞ƒ♣♦♥♠↔←↑→↓"),
    (0xB0, "°±″≥×∝∂•÷≠≡≈…"),
    (0xBF, "↵"),
    (0xC0, "ℵℑℜ℘⊗⊕∅∩∪⊃⊇⊄⊂⊆∈∉"),
    (0xD0, "∠∇®©™∏√⋅¬∧∨⇔⇐⇑⇒⇓"),
    (0xE0, "◊〈®©™∑"),
    (0xF1, "〉∫⌠"),
    (0xF5, "⌡"),
];

const MT_EXTRA: &[(u32, &str)] = &[
    (0x20, " "),
    (0x3C, "◃"),
    (0x3E, "▹"),
    (0x43, "∐ƛ"),
    (0x49, "∩"),
    (0x4B, "…⋯⋮⋰⋱"),
    (0x51, "∵"),
    (0x55, "∪"),
    (0x60, "‵↦↕⇕"),
    (0x66, "≻"),
    (0x68, "ℏ"),
    (0x6C, "ℓ∓"),
    (0x6F, "∘≺"),
];

fn slot(table: &[(u32, &str)], code: u32) -> Option<char> {
    let (start, text) = table.iter().rev().find(|(start, _)| *start <= code)?;
    text.chars().nth((code - start) as usize)
}

fn is_shown(c: char) -> bool {
    c >= ' ' && c != '\u{fffd}' && !pyext::category(c).starts_with('C')
}

/// The name without what tells a subset or a style.
fn family(font: &str) -> String {
    let name = pyext::re!(r"^[A-Z]{6}\+").sub("", pyext::strip(font)).into_owned();
    let style = pyext::re!(
        r"[,-]\s*(?:[rR][eE][gG][uU][lL][aA][rR]|[bB][oO][lL][dD]|[iI][tT][aA][lL][iI][cC]|[oO][bB][lL][iI][qQ][uU][eE]|[bB][oO][lL][dD][iI][tT][aA][lL][iI][cC]|[bB][oO][lL][dD][oO][bB][lL][iI][qQ][uU][eE]|[mM][eE][dD][iI][uU][mM]|[rR][oO][mM][aA][nN])$"
    );
    let name = style.sub("", pyext::strip(&name)).into_owned();
    pyext::strip(&name).to_lowercase().replace([' ', '-'], "")
}

/// The character with this code in a font. Other fonts than those for symbols
/// have Unicode codes, which count if `allows_others`.
pub fn decode(font: &str, code: u32, allows_others: bool) -> Option<char> {
    let name = family(font);
    let low = if (0xF020..=0xF0FF).contains(&code) { code & 0xFF } else { code };
    let dingbats = match name.as_str() {
        "symbol" | "symbolmt" | "symbolps" | "standardsymbolsl" | "standardsymbolsps" => return slot(SYMBOL, low),
        "mtextra" => return slot(MT_EXTRA, low),
        "wingdings" => "Wingdings",
        "wingdings2" => "Wingdings 2",
        "wingdings3" => "Wingdings 3",
        "webdings" => "Webdings",
        _ => {
            let is_text = allows_others && !pyext::strip(font).is_empty() && name != "opensymbol" && code <= 0xFFFF;
            return char::from_u32(code).filter(|c| is_text && is_shown(*c));
        }
    };
    let private = || (0xF000..=0xF0FF).contains(&code).then(|| mammoth::symbol(dingbats, code & 0xFF)).flatten();
    mammoth::symbol(dingbats, code).or_else(private).filter(|c| is_shown(*c))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes() {
        assert_eq!(decode("Symbol", 0xF061, false), Some('α'));
        assert_eq!(decode("ABCDEF+Symbol,Bold", 0x60, false), None);
        assert_eq!(decode("MT Extra", 0x4C, false), Some('⋯'));
        assert_eq!(decode("Wingdings", 0xF0FC, false), Some('✓'));
        assert_eq!(decode("Arial", 0x41, false), None);
        assert_eq!(decode("Arial", 0x41, true), Some('A'));
    }
}

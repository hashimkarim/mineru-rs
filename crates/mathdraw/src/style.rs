//! Styles of the elements of a formula, and the letters for them.

use crate::layout::Element;
use crate::{Failed, Result};

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Letters {
    #[default]
    Serif,
    Sans,
    Script,
    Double,
    Mono,
    Fraktur,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct Variant {
    pub letters: Letters,
    pub is_italic: bool,
    pub is_bold: bool,
    pub is_normal: bool,
}

#[derive(Clone, Debug)]
pub struct Style {
    pub variant: Variant,
    /// Large signs and fractions, as in a formula on its own.
    pub is_display: bool,
    pub color: String,
    pub background: String,
    pub size: String,
    pub level: i64,
}

impl Variant {
    fn read(text: &str, parent: Variant) -> Variant {
        let name = text.replace("bold", "").replace("italic", "");
        let letters = match pyext::strip(&name) {
            "serif" => Letters::Serif,
            "sans" => Letters::Sans,
            "script" => Letters::Script,
            "double" => Letters::Double,
            "mono" => Letters::Mono,
            "fraktur" => Letters::Fraktur,
            _ => parent.letters,
        };
        Variant {
            letters,
            is_italic: text.contains("italic") || parent.is_italic,
            is_bold: text.contains("bold") || parent.is_bold,
            is_normal: text.contains("normal") || parent.is_normal,
        }
    }
}

impl Style {
    pub fn read(element: &Element, parent: Option<&Style>) -> Result<Style> {
        let inherited = |name: &str, own: fn(&Style) -> &String, usual: &str| {
            let value = element.attr(name).map(str::to_owned);
            value.unwrap_or_else(|| parent.map_or(usual.to_owned(), |parent| own(parent).clone()))
        };
        let mut style = Style {
            variant: Variant::read(
                element.attr("mathvariant").unwrap_or(""),
                parent.map(|p| p.variant).unwrap_or_default(),
            ),
            is_display: match (element.attr("displaystyle"), parent) {
                (Some(value), _) => value == "true",
                (None, Some(parent)) => parent.is_display,
                (None, None) => element.attr("display") != Some("inline"),
            },
            color: inherited("mathcolor", |style| &style.color, "black"),
            background: inherited("mathbackground", |style| &style.background, "none"),
            size: inherited("mathsize", |style| &style.size, ""),
            level: match element.attr("scriptlevel") {
                Some(level) => integer(level).ok_or(Failed)?,
                None => parent.map_or(0, |parent| parent.level),
            },
        };
        for rule in element.attr("style").unwrap_or("").split(';').filter(|rule| !rule.is_empty()) {
            let mut parts = rule.split(':');
            let (Some(name), Some(value), None) = (parts.next(), parts.next(), parts.next()) else {
                return Err(Failed);
            };
            match pyext::strip(name).to_lowercase().as_str() {
                "background" => style.background = pyext::strip(value).to_owned(),
                "color" => style.color = pyext::strip(value).to_owned(),
                _ => {}
            }
        }
        Ok(style)
    }
}

/// `int(text)`
fn integer(text: &str) -> Option<i64> {
    let text = pyext::strip(text);
    match text.strip_prefix('-') {
        Some(rest) => pyext::parse_int(rest).map(|n| -n),
        None => pyext::parse_int(text.strip_prefix('+').unwrap_or(text)),
    }
}

/// Letters that are italic by themselves.
pub fn is_letter(c: char) -> bool {
    matches!(c as u32, 945..=976 | 97..=122 | 65..=90)
}

/// The character for a letter in a style.
pub fn styled(c: char, variant: Variant) -> char {
    use Letters::*;
    // Greek signs that follow the alphabet.
    let code = match c {
        'ϴ' => 913 + 17,
        '∇' => 913 + 25,
        '∂' => 945 + 25,
        'ϵ' => 945 + 26,
        'ϑ' => 945 + 27,
        'ϰ' => 945 + 28,
        'ϕ' => 945 + 29,
        'ϱ' => 945 + 30,
        'ϖ' => 945 + 31,
        _ => c as u32,
    };
    // For upright, bold, italic and both; 0 stands for the letter itself.
    let (first, starts) = match (code, variant.letters) {
        (65..=90, Serif) => (65, [0, 119808, 119860, 119912]),
        (65..=90, Sans) => (65, [120224, 120276, 120328, 120380]),
        (65..=90, Script) => (65, [119964, 120016, 119964, 120016]),
        (65..=90, Fraktur) => (65, [120068, 120172, 120068, 120172]),
        (65..=90, Mono) => (65, [120432; 4]),
        (65..=90, Double) => (65, [120120; 4]),
        (97..=122, Serif) => (97, [0, 119834, 119886, 119938]),
        (97..=122, Sans) => (97, [120250, 120302, 120354, 120406]),
        (97..=122, Script) => (97, [119990, 120042, 119990, 120042]),
        (97..=122, Fraktur) => (97, [120094, 120198, 120094, 120198]),
        (97..=122, Mono) => (97, [120458; 4]),
        (97..=122, Double) => (97, [120146; 4]),
        (913..=938, Sans) => (913, [0, 120662, 0, 120720]),
        (913..=938, _) => (913, [0, 120488, 120546, 120604]),
        (945..=976, Sans) => (945, [0, 120688, 0, 120746]),
        (945..=976, _) => (945, [0, 120514, 120572, 120630]),
        (48..=57, Double) => (48, [120792; 4]),
        (48..=57, Mono) => (48, [120822; 4]),
        (48..=57, Sans) => (48, [120802, 120812, 120802, 120812]),
        (48..=57, _) => (48, [0, 120782, 0, 0]),
        _ => return c,
    };
    let start = starts[usize::from(variant.is_bold) + 2 * usize::from(variant.is_italic)];
    let styled = if start == 0 { c } else { char::from_u32(code - first + start).unwrap_or(c) };
    match styled as u32 {
        119965 => 'ℬ',
        119968 => 'ℰ',
        119969 => 'ℱ',
        119971 => 'ℋ',
        119972 => 'ℐ',
        119975 => 'ℒ',
        119976 => 'ℳ',
        119981 => 'ℛ',
        120070 => 'ℭ',
        120075 => 'ℌ',
        120076 => 'ℑ',
        120085 => 'ℜ',
        120093 => 'ℨ',
        120122 => 'ℂ',
        120127 => 'ℍ',
        120133 => 'ℕ',
        120135 => 'ℙ',
        120136 => 'ℚ',
        120137 => 'ℝ',
        120145 => 'ℤ',
        119893 => 'ℎ',
        119994 => 'ℯ',
        119996 => 'ℊ',
        120004 => 'ℴ',
        _ => styled,
    }
}

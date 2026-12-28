//! What an RTF file defines before its text: fonts, styles, lists and what it
//! says about itself. The port of the first part of `parser.py`.

use std::collections::HashMap;

use blocks::span::Styles;
use codec::CodePage;

use super::lexer::{after, destination, groups, leading_number, named_groups, number_of, signed_number_of, text_of};
use crate::{Result, wrong};

/// The deepest level of a list, counted from 0.
pub const LAST_LEVEL: i64 = 8;

/// How many styles may be based on each other. Python stops near this.
const LONGEST_CHAIN: usize = 900;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Look {
    #[default]
    Normal,
    Code,
    Quote,
}

#[derive(Clone, Copy, Default)]
pub struct Style {
    pub outline: Option<i64>,
    pub is_title: bool,
    pub look: Look,
    base: Option<i64>,
    pub styles: Styles,
    /// The styles that it sets, on or off.
    own: Styles,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Marker {
    Decimal,
    Roman { is_upper: bool },
    Letter { is_upper: bool },
    Bullet,
    Nothing,
}

impl Marker {
    fn numbered(format: i64) -> Option<Self> {
        Some(match format {
            0 => Self::Decimal,
            1 | 2 => Self::Roman { is_upper: format == 1 },
            3 | 4 => Self::Letter { is_upper: format == 3 },
            23 => Self::Bullet,
            255 => Self::Nothing,
            _ => return None,
        })
    }

    pub fn is_ordered(self) -> bool {
        !matches!(self, Self::Bullet | Self::Nothing)
    }

    pub fn show(self, value: i64) -> String {
        let (upper, is_upper) = match self {
            Self::Roman { is_upper } => (roman(value), is_upper),
            Self::Letter { is_upper } => (letters(value), is_upper),
            _ => return value.to_string(),
        };
        if is_upper { upper } else { upper.to_lowercase() }
    }
}

fn roman(value: i64) -> String {
    if !(1..=3999).contains(&value) {
        return value.to_string();
    }
    let signs = [
        (1000, "M"),
        (900, "CM"),
        (500, "D"),
        (400, "CD"),
        (100, "C"),
        (90, "XC"),
        (50, "L"),
        (40, "XL"),
        (10, "X"),
        (9, "IX"),
        (5, "V"),
        (4, "IV"),
        (1, "I"),
    ];
    let mut out = String::new();
    let mut rest = value;
    for (number, sign) in signs {
        while rest >= number {
            out += sign;
            rest -= number;
        }
    }
    out
}

fn letters(value: i64) -> String {
    if value <= 0 {
        return value.to_string();
    }
    let mut out = Vec::new();
    let mut rest = value;
    while rest > 0 {
        out.push(char::from(b'A' + ((rest - 1) % 26) as u8));
        rest = (rest - 1) / 26;
    }
    out.iter().rev().collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub marker: Marker,
    pub start: i64,
}

impl Level {
    pub const fn new(marker: Marker) -> Self {
        Self { marker, start: 1 }
    }
}

const DECIMAL: Level = Level::new(Marker::Decimal);

#[derive(Default)]
pub struct Info {
    pub title: Option<String>,
    pub author: Option<String>,
    pub subject: Option<String>,
    pub keywords: Option<String>,
}

pub struct Prelude {
    pub page: CodePage,
    pub fonts: HashMap<i64, CodePage>,
    pub styles: HashMap<i64, Style>,
    /// The levels of each list, never none.
    pub lists: HashMap<i64, Vec<Level>>,
    pub info: Info,
}

fn has_word(data: &[u8], name: &str) -> bool {
    after(data, name).any(|rest| !rest.first().is_some_and(u8::is_ascii_digit))
}

fn code_page(number: i64, other: CodePage) -> CodePage {
    CodePage::new(number).unwrap_or(other)
}

fn default_page(data: &[u8]) -> CodePage {
    let start = data[..data.len().min(65536)].to_ascii_lowercase();
    if let Some(number) = number_of(&start, "ansicpg") {
        return code_page(number, CodePage::WESTERN);
    }
    let start = &start[..start.len().min(1024)];
    if has_word(start, "mac") {
        CodePage::MAC_ROMAN
    } else if has_word(start, "pca") {
        code_page(850, CodePage::WESTERN)
    } else if has_word(start, "pc") {
        code_page(437, CodePage::WESTERN)
    } else {
        CodePage::WESTERN
    }
}

fn charset(number: i64) -> Option<CodePage> {
    let page = match number {
        0 | 2 => 1252,
        77 => return Some(CodePage::MAC_ROMAN),
        128 => 932,
        129 => 949,
        130 => 1361,
        134 => return Some(CodePage::GB18030),
        136 => return Some(CodePage::BIG5),
        161 => 1253,
        162 => 1254,
        163 => 1258,
        177 => 1255,
        178 => 1256,
        186 => 1257,
        204 => 1251,
        222 => 874,
        238 => 1250,
        255 => 437,
        _ => return None,
    };
    CodePage::new(page)
}

fn fonts(table: Option<&&[u8]>, default: CodePage) -> Result<HashMap<i64, CodePage>> {
    let mut out = HashMap::new();
    for font in table.map_or(Ok(Vec::new()), |table| groups(table, true))? {
        let Some(id) = number_of(font, "f") else { continue };
        let page = match number_of(font, "cpg") {
            Some(number) => code_page(number, default),
            None => number_of(font, "fcharset").and_then(charset).unwrap_or(default),
        };
        out.insert(id, page);
    }
    Ok(out)
}

/// Whether a style sets something on or off, by the last control word for it.
fn switch(lowered: &[u8], name: &str) -> Option<bool> {
    let read = |rest: &[u8]| {
        let is_end = |rest: &[u8]| !rest.first().is_some_and(u8::is_ascii_alphabetic);
        match leading_number(rest, true) {
            Some((value, tail)) if is_end(tail) => Some(value != 0),
            // A letter follows, and Python gives the last digit back.
            Some((value, tail)) => {
                let digits = rest.len() - tail.len() - usize::from(rest[0] == b'-');
                Some(digits == 1 || value / 10 != 0)
            }
            None => is_end(rest).then_some(true),
        }
    };
    after(lowered, name).filter_map(read).last()
}

fn style(group: &[u8], page: CodePage) -> Result<Style> {
    let text = text_of(group, page)?;
    let name = pyext::strip(pyext::strip(&text).trim_end_matches(';')).to_string();
    let name = pyext::casefold(&name);
    let heading = || {
        let found = pyext::re!(r"\Aheading\s+([1-9])\Z").captures(&name)?;
        found.get(1)?.as_str().parse::<i64>().ok().map(|level| level - 1)
    };
    let look = if name.contains("code")
        || ["macro", "macro text", "html preformatted", "preformatted text"].contains(&name.as_str())
    {
        Look::Code
    } else if name.contains("quote") || ["block text", "quotation", "quotations"].contains(&name.as_str()) {
        Look::Quote
    } else {
        Look::Normal
    };
    let lowered = group.to_ascii_lowercase();
    let mut out = Style {
        outline: number_of(group, "outlinelevel").or_else(heading),
        is_title: name == "document title" || name == "title",
        look,
        base: signed_number_of(group, "sbasedon"),
        ..Style::default()
    };
    let switches =
        [("b", Styles::BOLD), ("i", Styles::ITALIC), ("ul", Styles::UNDERLINE), ("strike", Styles::STRIKETHROUGH)];
    for (word, kind) in switches {
        if let Some(is_on) = switch(&lowered, word) {
            out.own = out.own.with(kind);
            if is_on {
                out.styles = out.styles.with(kind);
            }
        }
    }
    Ok(out)
}

/// The styles with what they take over from those that they are based on.
struct Resolver {
    raw: HashMap<i64, Style>,
    done: HashMap<i64, Style>,
}

impl Resolver {
    fn resolve(&mut self, id: i64, around: &mut Vec<i64>) -> Result<Style> {
        if let Some(style) = self.done.get(&id) {
            return Ok(*style);
        }
        if around.len() > LONGEST_CHAIN {
            return wrong("too many RTF styles are based on each other");
        }
        let mut style = self.raw.get(&id).copied().unwrap_or_default();
        if let Some(base) = style.base.filter(|base| !around.contains(base)) {
            around.push(id);
            let base = self.resolve(base, around)?;
            around.pop();
            style.outline = style.outline.or(base.outline);
            style.is_title |= base.is_title;
            if style.look == Look::Normal {
                style.look = base.look;
            }
            style.styles = style.styles.with(base.styles.without(style.own));
        }
        self.done.insert(id, style);
        Ok(style)
    }
}

fn styles(table: Option<&&[u8]>, page: CodePage) -> Result<HashMap<i64, Style>> {
    let mut order = Vec::new();
    let mut raw = HashMap::new();
    for group in table.map_or(Ok(Vec::new()), |table| groups(table, true))? {
        let Some(id) = signed_number_of(group, "s") else { continue };
        if raw.insert(id, style(group, page)?).is_none() {
            order.push(id);
        }
    }
    let mut resolver = Resolver { raw, done: HashMap::new() };
    for id in order {
        resolver.resolve(id, &mut Vec::new())?;
    }
    Ok(resolver.done)
}

fn lists(table: Option<&&[u8]>, overrides: Option<&&[u8]>) -> Result<HashMap<i64, Vec<Level>>> {
    let mut by_id = HashMap::new();
    for list in table.map_or(Ok(Vec::new()), |table| named_groups(table, "list"))? {
        let Some(id) = signed_number_of(list, "listid") else { continue };
        let read = |level: &[u8]| Level {
            marker: Marker::numbered(number_of(level, "levelnfc").unwrap_or(0)).unwrap_or(Marker::Decimal),
            start: signed_number_of(level, "levelstartat").unwrap_or(1).max(0),
        };
        let levels = named_groups(list, "listlevel")?.into_iter().take(LAST_LEVEL as usize + 1);
        by_id.insert(id, levels.map(read).collect::<Vec<_>>());
    }
    let mut out = HashMap::new();
    for group in overrides.map_or(Ok(Vec::new()), |table| named_groups(table, "listoverride"))? {
        let (Some(id), Some(number)) = (signed_number_of(group, "listid"), number_of(group, "ls")) else { continue };
        let mut levels = by_id.get(&id).filter(|levels| !levels.is_empty()).cloned().unwrap_or_else(|| vec![DECIMAL]);
        for (i, own) in named_groups(group, "lfolevel")?.into_iter().enumerate() {
            if levels.len() <= i {
                levels.push(DECIMAL);
            }
            if let Some(start) = signed_number_of(own, "levelstartat") {
                levels[i].start = start.max(0);
            }
            if let Some(marker) = number_of(own, "levelnfc").and_then(Marker::numbered) {
                levels[i].marker = marker;
            }
        }
        out.insert(number, levels);
    }
    Ok(out)
}

fn info(group: Option<&&[u8]>, page: CodePage) -> Result<Info> {
    let Some(group) = group else { return Ok(Info::default()) };
    let read = |name| {
        let found = named_groups(group, name)?;
        let text = found.first().map_or(Ok(String::new()), |group| text_of(group, page))?;
        Ok(Some(pyext::strip(&text).to_string()).filter(|text| !text.is_empty()))
    };
    Ok(Info { title: read("title")?, author: read("author")?, subject: read("subject")?, keywords: read("keywords")? })
}

impl Prelude {
    pub fn read(data: &[u8]) -> Result<Self> {
        let page = default_page(data);
        let names = ["fonttbl", "stylesheet", "listtable", "listoverridetable", "info"];
        let mut tables = [None; 5];
        for group in groups(data, false)? {
            let Some(name) = destination(group) else { continue };
            if let Some(i) = names.iter().position(|known| *known == name) {
                tables[i] = tables[i].or(Some(group));
            }
        }
        Ok(Self {
            page,
            fonts: fonts(tables[0].as_ref(), page)?,
            styles: styles(tables[1].as_ref(), page)?,
            lists: lists(tables[2].as_ref(), tables[3].as_ref())?,
            info: info(tables[4].as_ref(), page)?,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_take_over_from_others() {
        let data = br"{\rtf1{\stylesheet{\s1\b Heading 1;}{\s2\sbasedon1\b0\i My Code;}{\s3\sbasedon9 x;}}}";
        let prelude = Prelude::read(data).unwrap();
        let style = prelude.styles[&2];
        assert_eq!((style.outline, style.look, style.styles), (Some(0), Look::Code, Styles::ITALIC));
        assert!(prelude.styles.contains_key(&9));
    }

    #[test]
    fn switches_as_a_pattern_finds_them() {
        assert_eq!(switch(br"\b\b0 x", "b"), Some(false));
        assert_eq!(switch(br"\bxy", "b"), None);
        assert_eq!(
            [switch(br"\b0a", "b"), switch(br"\b01a", "b"), switch(br"\b10a", "b")],
            [Some(true), Some(false), Some(true)]
        );
    }

    #[test]
    fn shows_markers() {
        let show = |marker: Marker, value| marker.show(value);
        assert_eq!(show(Marker::Roman { is_upper: false }, 1994), "mcmxciv");
        assert_eq!(show(Marker::Letter { is_upper: true }, 703), "AAA");
    }
}

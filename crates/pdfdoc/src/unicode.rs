//! Characters whose font gives no usable Unicode value, found again through
//! the names of their glyphs.
//!
//! Which code of the font a character on the page has cannot be asked from
//! PDFium. So the page is written again with a marker as the value of each
//! code that can be repaired, and the two texts are compared.

use std::collections::{BTreeMap, HashMap, HashSet};

use docvortex_pdfium::{Fonts, Record};
use pdfium::TextPage;
use pdfobj::{Dict, File, Id, Lexer, Object, Stream, Token};
use unicode_normalization::UnicodeNormalization;

const MAX_CMAP_BYTES: usize = 1 << 20;
const MAX_FONT_BYTES: usize = 2 << 20;

/// Codes that symbol fonts use without meaning a character.
fn is_symbol_code(code: u32) -> bool {
    (0xF020..=0xF0FF).contains(&code)
}

fn table(text: &'static str) -> impl Iterator<Item = (&'static str, Vec<u32>)> {
    text.lines().filter(|l| !l.starts_with('#')).filter_map(|line| {
        let (key, codes) = line.split_once(' ')?;
        Some((key, codes.split(' ').filter_map(|c| u32::from_str_radix(c, 16).ok()).collect()))
    })
}

/// The Unicode value of a code of the Symbol font.
fn symbol(code: u32) -> Option<u32> {
    static TABLE: std::sync::LazyLock<HashMap<u32, u32>> = std::sync::LazyLock::new(|| {
        let entry = |(key, codes): (&str, Vec<u32>)| Some((u32::from_str_radix(key, 16).ok()?, *codes.first()?));
        table(include_str!("../data/symbol.txt")).filter_map(entry).collect()
    });
    TABLE.get(&code).copied()
}

/// The text that a glyph's name stands for in the Adobe Glyph List.
fn glyph_text(name: &str) -> String {
    static TABLE: std::sync::LazyLock<HashMap<&'static str, String>> = std::sync::LazyLock::new(|| {
        let text = |codes: Vec<u32>| codes.into_iter().filter_map(char::from_u32).collect();
        table(include_str!("../data/agl.txt")).map(|(name, codes)| (name, text(codes))).collect()
    });
    let hex = |digits: &str| {
        let upper = digits.bytes().all(|b| matches!(b, b'0'..=b'9' | b'A'..=b'F'));
        upper.then(|| u32::from_str_radix(digits, 16).ok().and_then(char::from_u32)).flatten()
    };
    let component = |name: &str| {
        if let Some(text) = TABLE.get(name) {
            return text.clone();
        }
        if let Some(digits) = name.strip_prefix("uni")
            && !digits.is_empty()
            && digits.len().is_multiple_of(4)
            && digits.is_ascii()
            && let Some(text) = (0..digits.len()).step_by(4).map(|i| hex(&digits[i..i + 4])).collect::<Option<String>>()
        {
            return text;
        }
        let digits = name.strip_prefix('u').filter(|d| (4..=6).contains(&d.len()));
        digits.and_then(hex).map(String::from).unwrap_or_default()
    };
    name.split('.').next().unwrap_or("").split('_').map(component).collect()
}

fn single(text: &str) -> Option<char> {
    let mut chars = text.chars();
    chars.next().filter(|_| chars.next().is_none())
}

/// Not a control character, nor one that has no meaning.
fn is_plain(c: char) -> bool {
    c != '\u{fffd}' && !pyext::category(c).starts_with('C')
}

/// The one character a glyph's name clearly stands for.
fn glyph_char(name: &str) -> Option<char> {
    let known = match name {
        "prime" => Some('′'),
        "parenleftbig" => Some('('),
        "parenrightbig" => Some(')'),
        _ => None,
    };
    if name.split('.').next().is_some_and(|n| n.contains('_')) {
        return None;
    }
    known.or_else(|| single(&glyph_text(name))).filter(|c| is_plain(*c) && c.to_string().nfkc().count() == 1)
}

/// Whether this is the name of the Symbol font, perhaps of a part of it.
pub fn is_symbol_font(name: &str) -> bool {
    let mut name = name.trim();
    let bytes = name.as_bytes();
    if bytes.get(6) == Some(&b'+') && bytes[..6].iter().all(u8::is_ascii_uppercase) {
        name = name[7..].trim();
    }
    const STYLES: [&str; 8] = ["regular", "bold", "italic", "oblique", "bolditalic", "boldoblique", "medium", "roman"];
    if let Some((base, style)) = name.rsplit_once([',', '-'])
        && STYLES.iter().any(|s| style.trim().eq_ignore_ascii_case(s))
    {
        name = base.trim();
    }
    let plain = name.to_lowercase().replace([' ', '-'], "");
    ["symbol", "symbolmt", "symbolps", "standardsymbolsl", "standardsymbolsps"].contains(&plain.as_str())
}

/// Asks `find` for the values of the characters without a usable one.
pub(crate) fn repair(records: &mut [Record], fonts: &Fonts, find: impl FnOnce(&[usize]) -> HashMap<usize, u32>) {
    let symbols: Vec<bool> = fonts.iter().map(|(n, _)| std::str::from_utf8(n).is_ok_and(is_symbol_font)).collect();
    let needs = |r: &Record| {
        let own_encoding = fonts[r.4].1 & 4 != 0 || symbols[r.4];
        let unknown = r.0 == 0 || (is_symbol_code(r.0) && symbols[r.4]) || (r.0 <= 0xFF && own_encoding);
        unknown && r.7 != 0 && r.10 == Some(false)
    };
    let indices: Vec<usize> = records.iter().enumerate().filter(|(_, r)| needs(r)).map(|(i, _)| i).collect();
    if indices.is_empty() {
        return;
    }
    for (index, code) in find(&indices) {
        records[index].0 = code;
    }
}

// ---- fonts ----

/// What to change in the encoding of a font with one-byte codes.
#[derive(Clone, Debug)]
pub struct FontRepair {
    /// The text of each code as big-endian UTF-16.
    mapping: BTreeMap<u8, Vec<u8>>,
    ranges: Vec<(u8, u8)>,
    /// Codes with the value PDFium gives them now and the right one.
    slots: Vec<(u8, u32, u32)>,
}

/// Repairs by font, kept for the whole document.
pub type Repairs = HashMap<Id, Option<FontRepair>>;

/// The text of each code, and the ranges of codes.
type SimpleMap = (BTreeMap<u8, Vec<u8>>, Vec<(u8, u8)>);

/// Reads a `ToUnicode` map with one-byte codes, `None` if it is not a simple
/// one.
fn simple_map(data: &[u8]) -> Option<SimpleMap> {
    if data.len() > MAX_CMAP_BYTES {
        return None;
    }
    enum Item {
        Text(Vec<u8>),
        List(Vec<Vec<u8>>),
        Number(i64),
        Word(Vec<u8>),
        Other,
    }
    let mut lexer = Lexer::new(data, 0);
    let mut items = Vec::new();
    while let Some(token) = lexer.token(false) {
        items.push(match token {
            Token::Object(Object::Str(text)) => Item::Text(text),
            Token::Object(Object::Int(value)) => Item::Number(value),
            Token::Object(Object::Array(list)) => {
                let texts = list.into_iter().map(|o| if let Object::Str(s) = o { Some(s) } else { None });
                texts.collect::<Option<_>>().map_or(Item::Other, Item::List)
            }
            Token::Object(_) => Item::Other,
            Token::Word(word) => Item::Word(word),
        });
    }
    let places = |word: &[u8]| -> Vec<usize> {
        let is = |i: &Item| matches!(i, Item::Word(w) if w == word);
        items.iter().enumerate().filter(|(_, i)| is(i)).map(|(n, _)| n).collect()
    };
    let ([begin], [end]) = (&places(b"begincmap")[..], &places(b"endcmap")[..]) else { return None };
    if [&b"usecmap"[..], b"begincidchar", b"begincidrange"].iter().any(|w| !places(w).is_empty()) {
        return None;
    }
    let (mut mapping, mut ranges) = (BTreeMap::new(), Vec::new());
    let mut at = begin + 1;
    while at < *end {
        let Item::Word(section) = &items[at] else {
            at += 1;
            continue;
        };
        let finish: &[u8] = match &section[..] {
            b"begincodespacerange" => b"endcodespacerange",
            b"beginbfchar" => b"endbfchar",
            b"beginbfrange" => b"endbfrange",
            _ => {
                at += 1;
                continue;
            }
        };
        let Item::Number(count @ 0..=256) = items[at - 1] else { return None };
        at += 1;
        for _ in 0..count {
            let (Item::Text(first), Item::Text(second)) = (items.get(at)?, items.get(at + 1)?) else { return None };
            at += 2;
            let &[start] = &first[..] else { return None };
            let mut pairs = Vec::new();
            if finish == b"endbfchar" {
                pairs.push((start, second.clone()));
            } else {
                let &[stop] = &second[..] else { return None };
                if stop < start {
                    return None;
                }
                if finish == b"endcodespacerange" {
                    ranges.push((start, stop));
                    continue;
                }
                match items.get(at)? {
                    Item::List(texts) if texts.len() == usize::from(stop - start) + 1 => {
                        pairs.extend((start..=stop).zip(texts.iter().cloned()));
                    }
                    Item::Text(base) => {
                        for code in start..=stop {
                            let mut text = base.clone();
                            let mut carry = u32::from(code - start);
                            for byte in text.iter_mut().rev() {
                                carry += u32::from(*byte);
                                *byte = carry as u8;
                                carry >>= 8;
                            }
                            if carry != 0 {
                                return None;
                            }
                            pairs.push((code, text));
                        }
                    }
                    _ => return None,
                }
                at += 1;
            }
            for (code, text) in pairs {
                if text.is_empty() || text.len() % 2 == 1 || text.len() > 512 || mapping.insert(code, text).is_some() {
                    return None;
                }
            }
        }
        if !matches!(items.get(at)?, Item::Word(w) if w == finish) {
            return None;
        }
        at += 1;
    }
    let declared = |code: &u8| ranges.iter().any(|(lo, hi)| (lo..=hi).contains(&code));
    (!ranges.is_empty() && mapping.keys().all(declared)).then_some((mapping, ranges))
}

fn write_map(mapping: &BTreeMap<u8, Vec<u8>>, ranges: &[(u8, u8)]) -> Vec<u8> {
    let mut lines = vec![
        "/CIDInit /ProcSet findresource begin\n12 dict begin\nbegincmap".to_string(),
        "/CIDSystemInfo << /Registry (Adobe) /Ordering (UCS) /Supplement 0 >> def".to_string(),
        "/CMapName /GlyphNames def\n/CMapType 2 def".to_string(),
        format!("{} begincodespacerange", ranges.len()),
    ];
    lines.extend(ranges.iter().map(|(lo, hi)| format!("<{lo:02x}><{hi:02x}>")));
    lines.push("endcodespacerange".to_string());
    let entries: Vec<_> = mapping.iter().collect();
    for batch in entries.chunks(100) {
        lines.push(format!("{} beginbfchar", batch.len()));
        let hex = |text: &[u8]| text.iter().map(|b| format!("{b:02x}")).collect::<String>();
        lines.extend(batch.iter().map(|(code, text)| format!("<{code:02x}><{}>", hex(text))));
        lines.push("endbfchar".to_string());
    }
    lines.push("endcmap\nCMapName currentdict /CMap defineresource pop\nend\nend".to_string());
    lines.join("\n").into_bytes()
}

/// The glyph names that a font's `Encoding` lists, `None` if they are damaged.
fn differences(file: &File, font: &Dict) -> Option<BTreeMap<u8, String>> {
    let mut names = BTreeMap::new();
    let listed = file.get(font, "Encoding").and_then(|e| file.get(e.dict()?, "Differences"));
    let Some(listed) = listed else { return Some(names) };
    let mut code = -1;
    for item in listed.array()? {
        match file.resolve(item) {
            Object::Int(value) => code = value,
            Object::Name(name) => {
                let name = String::from_utf8_lossy(&name).into_owned();
                if names.insert(u8::try_from(code).ok()?, name).is_some() {
                    return None;
                }
                code += 1;
            }
            _ => return None,
        }
    }
    Some(names)
}

/// The names of the glyphs in an embedded Type 1 font.
fn type1_names(file: &File, descriptor: &Dict) -> Option<HashSet<String>> {
    if let Some(Object::Stream(stream)) = file.get(descriptor, "FontFile") {
        let length = |key: &str| file.get(&stream.dict, key).and_then(|v| v.int()).unwrap_or(0);
        let lengths = [length("Length1"), length("Length2"), length("Length3")];
        let total = lengths.iter().sum::<i64>();
        if lengths[0] == 0 || lengths[1] == 0 || lengths.iter().any(|l| *l < 0) || total > MAX_FONT_BYTES as i64 {
            return None;
        }
        return char_string_names(&file.decode(&stream).filter(|d| d.len() <= MAX_FONT_BYTES)?);
    }
    let Some(Object::Stream(stream)) = file.get(descriptor, "FontFile3") else { return None };
    if !file.get(&stream.dict, "Subtype").is_some_and(|s| s.is_name("Type1C")) {
        return None;
    }
    let data = file.decode(&stream).filter(|d| d.len() <= MAX_FONT_BYTES)?;
    let font = ttf_parser::cff::Table::parse(&data)?;
    let glyphs = (0..font.number_of_glyphs()).filter_map(|g| font.glyph_name(ttf_parser::GlyphId(g)));
    Some(glyphs.map(String::from).collect())
}

fn find(data: &[u8], word: &[u8]) -> Option<usize> {
    data.windows(word.len()).position(|w| w == word)
}

/// The keys of the `CharStrings` in the encrypted part of a Type 1 font.
fn char_string_names(data: &[u8]) -> Option<HashSet<String>> {
    let mut start = find(data, b"eexec")? + 5;
    while data.get(start).is_some_and(|b| matches!(b, b' ' | b'\t' | b'\r' | b'\n')) {
        start += 1;
    }
    let sealed = &data[start..];
    let is_hex = sealed.len() >= 4 && sealed[..4].iter().all(u8::is_ascii_hexdigit);
    let sealed = if is_hex {
        let digits: Vec<u32> = sealed.iter().filter_map(|b| (*b as char).to_digit(16)).collect();
        digits.chunks_exact(2).map(|p| (p[0] * 16 + p[1]) as u8).collect()
    } else {
        sealed.to_vec()
    };
    let mut key = 55665u16;
    let open = |b: &u8| {
        let plain = b ^ (key >> 8) as u8;
        key = u16::from(*b).wrapping_add(key).wrapping_mul(52845).wrapping_add(22719);
        plain
    };
    let plain: Vec<u8> = sealed.iter().map(open).collect();
    let mut at = find(&plain, b"/CharStrings")? + 12;
    let mut names = HashSet::new();
    // `/name 123 RD ` and 123 bytes for each glyph, then `end`.
    while let Some(slash) = plain[at..].iter().position(|b| *b == b'/') {
        if !names.is_empty() && find(&plain[at..at + slash], b"end").is_some() {
            break;
        }
        at += slash + 1;
        let rest = &plain[at..];
        let mut words = rest.splitn(4, |b| *b == b' ');
        let (Some(name), Some(length), Some(operator)) = (words.next(), words.next(), words.next()) else { break };
        let length: usize = std::str::from_utf8(length).ok()?.parse().ok()?;
        names.insert(String::from_utf8_lossy(name).into_owned());
        at += name.len() + 1 + words_len(length) + 1 + operator.len() + 1 + length;
        if at > plain.len() {
            return None;
        }
    }
    (!names.is_empty()).then_some(names)
}

fn words_len(number: usize) -> usize {
    number.to_string().len()
}

fn number(text: &[u8]) -> Option<u32> {
    let &[high, low] = text else { return None };
    Some(u32::from(high) << 8 | u32::from(low))
}

fn repaired_differences(file: &File, font: &Dict, names: &BTreeMap<u8, String>) -> Option<FontRepair> {
    let Some(Object::Stream(stream)) = file.get(font, "ToUnicode") else {
        if font.has("ToUnicode") {
            return None;
        }
        let descriptor = file.get_dict(font, "FontDescriptor").unwrap_or_default();
        let flags = file.get(&descriptor, "Flags").and_then(|f| f.int()).unwrap_or(0);
        if !file.get(font, "Subtype").is_some_and(|s| s.is_name("Type1")) || flags & 4 == 0 {
            return None;
        }
        let proposed = names.iter().filter_map(|(code, name)| Some((*code, glyph_char(name)? as u32)));
        let proposed: Vec<_> = proposed.filter(|(code, value)| u32::from(*code) != *value).collect();
        if proposed.is_empty() {
            return None;
        }
        let available = type1_names(file, &descriptor)?;
        let slots: Vec<_> = proposed
            .into_iter()
            .filter(|(code, _)| available.contains(&names[code]))
            .map(|(code, value)| (code, u32::from(code), value))
            .collect();
        return (!slots.is_empty()).then(|| FontRepair { mapping: BTreeMap::new(), ranges: vec![(0, 255)], slots });
    };
    let (mapping, ranges) = simple_map(&file.decode(&stream)?)?;
    let empty = names.iter().filter(|(code, _)| mapping.get(code).is_some_and(|t| t == &[0, 0]));
    let slots: Vec<_> = empty
        .filter_map(|(code, name)| single(&glyph_text(name)).filter(|c| is_plain(*c)).map(|c| (*code, 0, c as u32)))
        .collect();
    (!slots.is_empty()).then_some(FontRepair { mapping, ranges, slots })
}

/// The characters that the glyph names of an embedded Symbol font give, and
/// whether some names contradict each other.
fn symbol_glyphs(file: &File, font: &Dict, codes: impl Iterator<Item = u8>) -> (BTreeMap<u8, u32>, bool) {
    let none = (BTreeMap::new(), false);
    let descriptor = file.get_dict(font, "FontDescriptor").unwrap_or_default();
    let Some(Object::Stream(stream)) = file.get(&descriptor, "FontFile2") else { return none };
    let Some(data) = file.decode(&stream).filter(|d| d.len() <= MAX_FONT_BYTES) else { return none };
    let Ok(face) = ttf_parser::Face::parse(&data, 0) else { return none };
    let tables = face.tables();
    let (Some(cmap), Some(post)) = (tables.cmap, tables.post) else { return none };
    let names: Vec<&str> = post.names().collect();
    if names.is_empty() {
        return none;
    }
    let (mut glyphs, mut conflict) = (BTreeMap::new(), false);
    for code in codes {
        let mut found: HashSet<&str> = HashSet::new();
        for table in cmap.subtables {
            let slots = match (table.platform_id, table.encoding_id) {
                (ttf_parser::PlatformId::Macintosh, 0) => vec![u32::from(code)],
                (ttf_parser::PlatformId::Windows, 0) => vec![u32::from(code), 0xF000 | u32::from(code)],
                _ if table.is_unicode() => vec![u32::from(code), 0xF000 | u32::from(code)],
                _ => continue,
            };
            found.extend(slots.iter().filter_map(|s| names.get(usize::from(table.glyph_index(*s)?.0)).copied()));
        }
        let resolve = |name: &&str| {
            let plain = *name != ".notdef" && !name.starts_with("glyph");
            // Letters rather than the signs that look like them.
            let letter = |c| match c {
                'Ω' => 'Ω',
                '∆' => 'Δ',
                'µ' => 'μ',
                c => c,
            };
            plain.then(|| glyph_char(name)).flatten().map(|c| letter(c) as u32)
        };
        let targets: HashSet<Option<u32>> = found.iter().map(resolve).collect();
        match targets.iter().next() {
            Some(Some(target)) if targets.len() == 1 => {
                glyphs.insert(code, *target);
            }
            _ => conflict |= found.len() > 1,
        }
    }
    (glyphs, conflict)
}

fn base_font(file: &File, font: &Dict) -> String {
    let name = file.get(font, "BaseFont");
    name.and_then(|n| n.name().map(|n| String::from_utf8_lossy(n).into_owned())).unwrap_or_default()
}

fn repaired_font(file: &File, font: &Dict) -> Option<FontRepair> {
    let kind = file.get(font, "Subtype")?;
    if !kind.is_name("Type1") && !kind.is_name("TrueType") {
        return None;
    }
    let names = differences(file, font)?;
    if !names.is_empty()
        && let Some(repair) = repaired_differences(file, font, &names)
    {
        return Some(repair);
    }
    if !kind.is_name("TrueType") || font.has("Encoding") || !is_symbol_font(&base_font(file, font)) {
        return None;
    }
    let (mapping, ranges) = simple_map(&file.decode(file.get(font, "ToUnicode")?.stream()?)?)?;
    let (glyphs, _) = symbol_glyphs(file, font, mapping.keys().copied());
    let slots: Vec<_> = glyphs
        .into_iter()
        .filter_map(|(code, target)| number(&mapping[&code]).map(|original| (code, original, target)))
        .filter(|(_, original, target)| target != original && (*original <= 0xFF || is_symbol_code(*original)))
        .collect();
    (!slots.is_empty()).then_some(FontRepair { mapping, ranges, slots })
}

/// The fonts of a page and of the forms on it, each once.
fn page_fonts(file: &File, page: &Dict) -> Vec<Id> {
    fn visit(file: &File, holder: &Dict, seen: &mut HashSet<Id>, fonts: &mut Vec<Id>, depth: usize) {
        if let Some(Object::Ref(id)) = holder.raw("Resources")
            && !seen.insert(*id)
        {
            return;
        }
        let Some(resources) = file.get_dict(holder, "Resources").filter(|_| depth < 32) else { return };
        for (_, font) in file.get_dict(&resources, "Font").unwrap_or_default().0 {
            if let Object::Ref(id) = font
                && !fonts.contains(&id)
            {
                fonts.push(id);
            }
        }
        for (_, object) in file.get_dict(&resources, "XObject").unwrap_or_default().0 {
            let Object::Ref(id) = object else { continue };
            let object = file.object(id);
            let form = object.dict().filter(|d| file.get(d, "Subtype").is_some_and(|s| s.is_name("Form")));
            if let Some(form) = form
                && seen.insert(id)
            {
                visit(file, form, seen, fonts, depth + 1);
            }
        }
    }
    let mut fonts = Vec::new();
    visit(file, page, &mut HashSet::new(), &mut fonts, 0);
    fonts
}

/// No Symbol font of the page has an encoding that says something else.
fn allows_symbol_codes(file: &File, fonts: &[Id]) -> bool {
    fonts.iter().all(|id| {
        let font = file.object(*id);
        let Some(font) = font.dict().filter(|f| is_symbol_font(&base_font(file, f))) else { return true };
        let kind = file.get(font, "Subtype");
        let is = |name: &str| kind.as_ref().is_some_and(|k| k.is_name(name));
        if (is("Type1") || is("TrueType")) && font.has("Encoding") {
            return false;
        }
        if !is("TrueType") || !font.has("ToUnicode") {
            return true;
        }
        let map = file.get(font, "ToUnicode").and_then(|m| file.decode(m.stream()?)).and_then(|d| simple_map(&d));
        map.is_some_and(|(mapping, _)| !symbol_glyphs(file, font, mapping.keys().copied()).1)
    })
}

/// Characters that have a code of the Symbol font as their value.
fn symbol_characters(text: &TextPage, indices: &[usize]) -> HashMap<usize, u32> {
    let mut buffer = Vec::new();
    let mut value = |index: usize| {
        let code = text.unicode(index);
        if !is_symbol_code(code) || text.is_generated(index) != 0 {
            return None;
        }
        let (name, _) = text.font_info(index, &mut buffer);
        is_symbol_font(&String::from_utf8_lossy(name)).then(|| symbol(code & 0xFF)).flatten()
    };
    indices.iter().filter_map(|i| value(*i).map(|v| (*i, v))).collect()
}

/// The right values of those of the given characters that can be repaired.
pub fn recover(
    text: &TextPage,
    indices: &[usize],
    source: Option<(&File, &Dict)>,
    repairs: &mut Repairs,
) -> HashMap<usize, u32> {
    let mut found = symbol_characters(text, indices);
    let Some((file, page)) = source else { return found };
    let fonts = page_fonts(file, page);
    if !found.is_empty() && !allows_symbol_codes(file, &fonts) {
        found.clear();
    }
    let known: Vec<(Id, FontRepair)> = fonts
        .into_iter()
        .filter_map(|id| {
            let repair = repairs.entry(id).or_insert_with(|| repaired_font(file, file.object(id).dict()?));
            repair.clone().map(|r| (id, r))
        })
        .collect();
    if !known.is_empty() {
        found.extend(compare(text, indices, file, page, known).unwrap_or_default());
    }
    found
}

fn compare(
    text: &TextPage,
    indices: &[usize],
    file: &File,
    page: &Dict,
    known: Vec<(Id, FontRepair)>,
) -> Option<HashMap<usize, u32>> {
    let count = text.count_chars().ok()?;
    let original: Vec<u32> = (0..count).map(|i| text.unicode(i)).collect();
    let occupied: HashSet<u32> = original.iter().copied().collect();
    let mut free = (0xE000..0xF900).filter(|code| !occupied.contains(code));
    let mut markers = HashMap::new();
    // New objects count down from the highest number.
    let mut maps: HashMap<Id, (Id, Vec<u8>)> = HashMap::new();
    for (number, (font, repair)) in known.into_iter().enumerate() {
        let mut mapping = repair.mapping;
        for (code, now, right) in repair.slots {
            let marker: u32 = free.next()?;
            markers.insert(marker, (now, right));
            mapping.insert(code, vec![(marker >> 8) as u8, marker as u8]);
        }
        maps.insert(font, ((u32::MAX - number as u32, 0), write_map(&mapping, &repair.ranges)));
    }
    let mut page = page.clone();
    page.remove("Annots");
    page.remove("B");
    let added: HashMap<Id, Vec<u8>> = maps.values().cloned().collect();
    let data = pdfobj::write(file, &page, |id, object| {
        let Some(id) = id else { return };
        if let Some(data) = added.get(&id) {
            *object = Object::Stream(Stream { dict: Dict::default(), raw: data.clone() });
        } else if let (Some((map, _)), Object::Dict(font)) = (maps.get(&id), object) {
            font.set(b"ToUnicode", Object::Ref(*map));
        }
    });
    let document = crate::library().ok()?.open_bytes(data, None).ok()?;
    let other = document.page(0).ok()?.text_page().ok()?;
    if other.count_chars().ok()? != count {
        return None;
    }
    let candidate: Vec<u32> = (0..count).map(|i| other.unicode(i)).collect();
    let is_changed = |i: usize| original[i] != candidate[i];
    if (0..count).any(|i| is_changed(i) && !markers.contains_key(&candidate[i])) {
        return None;
    }
    let same_place = |i: usize| {
        text.char_box(i) == other.char_box(i)
            && text.loose_char_box(i) == other.loose_char_box(i)
            && text.angle(i) == other.angle(i)
            && text.is_generated(i) == 0
            && other.is_generated(i) == 0
    };
    let mut found = HashMap::new();
    for &i in indices.iter().filter(|i| is_changed(**i)) {
        let (now, right) = markers[&candidate[i]];
        if (original[i] == 0 || original[i] == now) && original[i] != right && same_place(i) {
            found.insert(i, right);
        }
    }
    Some(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn glyph_names() {
        assert_eq!(glyph_text("alpha.alt"), "α");
        assert_eq!(glyph_text("f_i"), "fi");
        assert_eq!(glyph_text("uni00410042"), "AB");
        assert_eq!(glyph_text("u1F600"), "😀");
        assert_eq!(glyph_text("uniD800"), "");
        assert_eq!(glyph_char("prime"), Some('′'));
        assert_eq!(glyph_char("f_i"), None);
    }

    #[test]
    fn simple_maps() {
        let map = |body: &str| {
            simple_map(format!("begincmap 1 begincodespacerange <00> <FF> endcodespacerange {body} endcmap").as_bytes())
        };
        let (mapping, _) = map("2 beginbfrange <01><03><0041> <05><06>[<0061><0062>] endbfrange").unwrap();
        assert_eq!(mapping[&3], [0, 0x43]);
        assert_eq!(mapping[&6], [0, 0x62]);
        assert!(map("1 beginbfchar <0001> <0041> endbfchar").is_none());
        assert!(map("2 beginbfchar <01> <0041> <01> <0042> endbfchar").is_none());
        let (mapping, ranges) = simple_map(&write_map(&mapping, &[(0, 255)])).unwrap();
        assert_eq!((mapping[&5].as_slice(), ranges.as_slice()), (&[0, 0x61][..], &[(0, 255)][..]));
    }
}

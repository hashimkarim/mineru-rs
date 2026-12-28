//! Fonts whose characters cannot be trusted, and how much a page uses them.

use std::collections::{HashMap, HashSet};

use pdfobj::{Dict, File, Id, Object};
use pyext::{re, strip};

use crate::classify::is_cjk;

/// What one page uses.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Fonts {
    /// Characters in fonts that do not say what their characters mean.
    pub unmapped: usize,
    /// Fonts whose glyphs have the names of Latin letters.
    pub latin: Vec<String>,
}

fn text_of(bytes: &[u8]) -> String {
    bytes.utf8_chunks().map(|chunk| chunk.valid()).collect()
}

/// The name of a font without the letters that mark a subset.
pub fn plain_name(name: &[u8]) -> String {
    let name = text_of(name);
    re!(r"^[A-Z]{6}\+").sub("", strip(&name).trim_start_matches('/')).into_owned()
}

/// `None` if a part that is needed cannot be read.
pub fn read(file: &File, pages: &[usize]) -> Option<HashMap<usize, Fonts>> {
    file.carefully(|file| read_pages(file, pages))
}

fn read_pages(file: &File, pages: &[usize]) -> Option<HashMap<usize, Fonts>> {
    let mut found = HashMap::new();
    for &index in pages {
        let page = &file.pages.get(index)?.dict;
        let Some(resources) = part(file, page, "Resources")? else { continue };
        let mut fonts = Fonts { unmapped: 0, latin: latin_fonts(file, &resources)? };
        let mut search = Search { file, forms: HashSet::new(), resources: HashSet::new() };
        if search.has_unmapped(&resources)? {
            fonts.unmapped = match file.get(page, "Contents") {
                None | Some(Object::Null) => 0,
                Some(_) => count(file, &file.content(page)?, &resources, None, &mut Vec::new())?,
            };
        }
        found.insert(index, fonts);
    }
    Some(found)
}

/// The file has nothing with the number that is asked for.
fn is_missing(file: &File, value: &Object) -> bool {
    matches!(value, Object::Ref(id) if !file.has(*id))
}

/// A dictionary that may be missing or empty but nothing else, not even null.
fn part(file: &File, dict: &Dict, key: &str) -> Option<Option<Dict>> {
    let Some(value) = dict.raw(key).filter(|v| !is_missing(file, v)) else { return Some(None) };
    let value = file.resolve(value);
    let dict = value.dict()?;
    Some((!dict.0.is_empty()).then(|| dict.clone()))
}

fn entries(file: &File, resources: &Dict, key: &str) -> Option<Dict> {
    Some(part(file, resources, key)?.unwrap_or_default())
}

fn font(file: &File, value: &Object) -> Option<Dict> {
    file.resolve(value).dict().filter(|d| !d.0.is_empty()).cloned()
}

fn name_of(font: &Dict, key: &[u8]) -> String {
    plain_name(match font.raw("BaseFont") {
        Some(Object::Name(name)) => name,
        _ => key,
    })
}

/// Two bytes per character, and nothing says which characters they are.
fn is_unmapped(font: &Dict) -> bool {
    let is_name = |key: &str, name: &str| font.raw(key).is_some_and(|v| v.is_name(name));
    is_name("Subtype", "Type0")
        && (is_name("Encoding", "Identity-H") || is_name("Encoding", "Identity-V"))
        && font.has("DescendantFonts")
        && !font.has("ToUnicode")
}

fn is_latin(file: &File, font: &Dict) -> bool {
    if !font.raw("Subtype").is_some_and(|v| v.is_name("Type1")) || file.get(font, "ToUnicode").is_none() {
        return false;
    }
    let Some(descriptor) = file.get_dict(font, "FontDescriptor") else { return false };
    let Some(Object::Str(names)) = descriptor.raw("CharSet") else { return false };
    // White space ends a name; what comes before the first slash is none.
    let names = text_of(names);
    let names: HashSet<&str> =
        re!(r"/([^/\s]+)").captures_all(&names).iter().filter_map(|c| Some(c.get(1)?.as_str())).collect();
    let is_letter = |name: &&&str| name.len() == 1 && name.as_bytes()[0].is_ascii_alphabetic();
    let is_chinese = |name: &&str| {
        let found = re!(r"^(?:uni([0-9A-Fa-f]{4,6})|u([0-9A-Fa-f]{4,6}))\Z").captures(name);
        let digits = found.and_then(|c| Some(c.get(1).or(c.get(2))?.as_str().to_owned()));
        digits.is_some_and(|digits| u32::from_str_radix(&digits, 16).is_ok_and(is_cjk))
    };
    let letters = names.iter().filter(is_letter).count();
    letters >= 10 && letters as f64 / names.len() as f64 >= 0.5 && !names.iter().any(is_chinese)
}

/// The Latin fonts of a page that share their name with no other font.
fn latin_fonts(file: &File, resources: &Dict) -> Option<Vec<String>> {
    let mut found: Vec<(String, Vec<Id>, usize, bool)> = Vec::new();
    for (key, value) in &entries(file, resources, "Font")?.0 {
        let font = font(file, value)?;
        let name = name_of(&font, key);
        if name.is_empty() {
            continue;
        }
        let at = found.iter().position(|f| f.0 == name).unwrap_or_else(|| {
            found.push((name, Vec::new(), 0, false));
            found.len() - 1
        });
        let entry = &mut found[at];
        if let Object::Ref(id) = value {
            if entry.1.contains(id) {
                continue;
            }
            entry.1.push(*id);
        }
        entry.2 += 1;
        entry.3 = is_latin(file, &font);
    }
    Some(found.into_iter().filter(|f| f.2 == 1 && f.3).map(|f| f.0).collect())
}

/// Looks for unmapped fonts in resources and those of the forms in them.
struct Search<'a> {
    file: &'a File,
    forms: HashSet<Id>,
    resources: HashSet<Id>,
}

impl Search<'_> {
    fn has_unmapped(&mut self, resources: &Dict) -> Option<bool> {
        for (_, value) in &entries(self.file, resources, "Font")?.0 {
            if is_unmapped(&font(self.file, value)?) {
                return Some(true);
            }
        }
        for (_, value) in &entries(self.file, resources, "XObject")?.0 {
            if is_missing(self.file, value) {
                continue;
            }
            let object = self.file.resolve(value);
            let form = object.dict()?;
            if !is_form(form) {
                continue;
            }
            if matches!(value, Object::Ref(id) if !self.forms.insert(*id)) {
                continue;
            }
            if matches!(form.raw("Resources"), Some(Object::Ref(id)) if !self.resources.insert(*id)) {
                continue;
            }
            if let Some(resources) = part(self.file, form, "Resources")?
                && self.has_unmapped(&resources)?
            {
                return Some(true);
            }
        }
        Some(false)
    }
}

fn is_form(object: &Dict) -> bool {
    object.raw("Subtype").is_some_and(|v| v.is_name("Form"))
}

/// The characters that a content stream shows in unmapped fonts. `inherited`
/// says whether the font it starts with is one, if there is a font.
fn count(file: &File, data: &[u8], resources: &Dict, inherited: Option<bool>, active: &mut Vec<Id>) -> Option<usize> {
    let fonts = entries(file, resources, "Font")?;
    let objects = entries(file, resources, "XObject")?;
    let find = |dict: &Dict, name: &Object| {
        let name = name.name()?;
        dict.0.iter().find(|(key, _)| key == name).map(|(_, value)| value.clone())
    };
    let mut current = inherited;
    let mut saved = Vec::new();
    let mut step = |operator: &[u8], operands: &[Object]| -> Option<usize> {
        match operator {
            b"q" => saved.push(current),
            b"Q" => current = saved.pop().unwrap_or(inherited),
            b"Tf" => current = Some(is_unmapped(&font(file, &find(&fonts, operands.first()?)?)?)),
            b"Tj" | b"'" | b"\"" if current? => return shown(operands.last()?),
            b"TJ" if current? => {
                let parts = operands.first()?.array()?;
                return parts.iter().filter(|p| p.number().is_none()).map(shown).sum();
            }
            b"Do" => {
                let value = find(&objects, operands.first()?)?;
                let object = file.resolve(&value);
                let form = object.dict().filter(|d| !d.0.is_empty())?;
                if !is_form(form) {
                    return Some(0);
                }
                let Object::Ref(id) = value else { return None };
                if active.contains(&id) {
                    return None;
                }
                let own = match form.raw("Resources") {
                    Some(value) => Some(file.resolve(value).dict()?.clone()),
                    None => None,
                };
                let data = file.decode(object.stream()?)?;
                active.push(id);
                let found = count(file, &data, own.as_ref().unwrap_or(resources), current, active);
                active.pop();
                return found;
            }
            _ => {}
        }
        Some(0)
    };
    pdfobj::operators(data)?.iter().map(|operation| step(operation.operator, &operation.operands)).sum()
}

/// Two bytes are a character.
fn shown(text: &Object) -> Option<usize> {
    let Object::Str(bytes) = text else { return None };
    bytes.len().is_multiple_of(2).then_some(bytes.len() / 2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain_names_have_no_subset_mark() {
        assert_eq!(plain_name(b" /ABCDEF+Times "), "Times");
        assert_eq!(plain_name(b"ABCDE+Times"), "ABCDE+Times");
    }
}

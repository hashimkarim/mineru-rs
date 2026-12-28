//! The parts of a Word file that others refer to: styles, numbering and
//! content types.

use std::collections::HashMap;

use crate::Result;
use crate::document::Level;
use crate::xml::Element;

/// Everything the reader of a body looks things up in.
#[derive(Default)]
pub struct Parts {
    pub styles: Styles,
    pub numbering: Numbering,
    pub content_types: ContentTypes,
}

#[derive(Default)]
pub struct Styles {
    /// The names of styles, by kind and identifier.
    names: HashMap<(String, String), Option<String>>,
    /// The numbering that numbering styles use.
    numbers: HashMap<String, Option<String>>,
}

impl Styles {
    pub fn read(root: &Element) -> Result<Styles> {
        let mut out = Styles::default();
        for e in root.find_all("w:style") {
            let kind = e.required("w:type")?;
            let id = e.required("w:styleId")?.to_string();
            if kind == "numbering" {
                let number = e.child("w:pPr").child("w:numPr").child("w:numId").attr("w:val");
                out.numbers.entry(id).or_insert_with(|| number.map(str::to_string));
            } else {
                let name = e.child("w:name").attr("w:val").map(str::to_string);
                out.names.entry((kind.to_string(), id)).or_insert(name);
            }
        }
        Ok(out)
    }

    pub fn name(&self, kind: &str, id: &str) -> Option<&str> {
        self.names.get(&(kind.to_string(), id.to_string()))?.as_deref()
    }
}

struct AbstractLevel {
    index: String,
    is_ordered: bool,
    style: Option<String>,
}

#[derive(Default)]
struct AbstractNumber {
    levels: Vec<AbstractLevel>,
    style_link: Option<String>,
}

#[derive(Default)]
pub struct Numbering {
    /// In the order of the file; the last of several with the same key counts.
    abstract_numbers: Vec<(Option<String>, AbstractNumber)>,
    numbers: HashMap<Option<String>, String>,
}

/// Sets a value; a key that is already there keeps its place.
fn insert<K: PartialEq, V>(map: &mut Vec<(K, V)>, key: K, value: V) {
    match map.iter_mut().find(|(k, _)| *k == key) {
        Some(entry) => entry.1 = value,
        None => map.push((key, value)),
    }
}

impl Numbering {
    pub fn read(root: &Element) -> Result<Numbering> {
        let mut out = Numbering::default();
        for e in root.find_all("w:abstractNum") {
            let number = AbstractNumber {
                levels: read_levels(e),
                style_link: e.child("w:numStyleLink").attr("w:val").map(str::to_string),
            };
            insert(&mut out.abstract_numbers, e.attr("w:abstractNumId").map(str::to_string), number);
        }
        for e in root.find_all("w:num") {
            let id = e.child("w:abstractNumId").attr("w:val").ok_or_else(|| pyext::str_repr("w:val"))?;
            out.numbers.insert(e.attr("w:numId").map(str::to_string), id.to_string());
        }
        Ok(out)
    }

    pub fn level(&self, id: &str, index: &str, styles: &Styles) -> Result<Option<Level>> {
        let mut seen = Vec::new();
        let mut id = Some(id.to_string());
        loop {
            if seen.contains(&id) {
                return Ok(None);
            }
            let number = self.numbers.get(&id);
            let found = number.and_then(|n| self.abstract_numbers.iter().find(|(k, _)| k.as_ref() == Some(n)));
            let Some((_, number)) = found else { return Ok(None) };
            let Some(link) = &number.style_link else {
                let level = number.levels.iter().find(|l| l.index == index);
                return Ok(level.map(|l| Level { index: l.index.clone(), is_ordered: l.is_ordered }));
            };
            seen.push(id);
            let style = styles.numbers.get(link).ok_or("'NoneType' object has no attribute 'num_id'")?;
            id = style.clone();
        }
    }

    pub fn level_of_style(&self, style: &str) -> Option<Level> {
        let mut levels = self.abstract_numbers.iter().flat_map(|(_, n)| &n.levels);
        let level = levels.rfind(|l| l.style.as_deref() == Some(style))?;
        Some(Level { index: level.index.clone(), is_ordered: level.is_ordered })
    }
}

fn read_levels(e: &Element) -> Vec<AbstractLevel> {
    let mut levels: Vec<(String, AbstractLevel)> = Vec::new();
    let mut unnumbered = None;
    for level in e.find_all("w:lvl") {
        let index = level.attr("w:ilvl");
        let read = AbstractLevel {
            index: index.unwrap_or("0").to_string(),
            is_ordered: level.child("w:numFmt").attr("w:val") != Some("bullet"),
            style: level.child("w:pStyle").attr("w:val").map(str::to_string),
        };
        match index {
            Some(index) => insert(&mut levels, index.to_string(), read),
            None => unnumbered = Some(read),
        }
    }
    let mut levels: Vec<AbstractLevel> = levels.into_iter().map(|(_, l)| l).collect();
    if let Some(level) = unnumbered.filter(|_| levels.iter().all(|l| l.index != "0")) {
        levels.push(level);
    }
    levels
}

#[derive(Default)]
pub struct ContentTypes {
    by_extension: HashMap<String, String>,
    by_name: HashMap<String, String>,
}

impl ContentTypes {
    pub fn read(root: &Element) -> Result<ContentTypes> {
        let mut out = ContentTypes::default();
        for e in root.find_all("content-types:Default") {
            out.by_extension.insert(e.required("Extension")?.into(), e.required("ContentType")?.into());
        }
        for e in root.find_all("content-types:Override") {
            let name = e.required("PartName")?.trim_start_matches('/');
            out.by_name.insert(name.into(), e.required("ContentType")?.into());
        }
        Ok(out)
    }

    pub fn find(&self, path: &str) -> Option<String> {
        let extension = path.rsplit('.').next().unwrap_or_default();
        if let Some(found) = self.by_name.get(path).or_else(|| self.by_extension.get(extension)) {
            return Some(found.clone());
        }
        let known = match extension.to_lowercase().as_str() {
            "png" => "image/png",
            "gif" => "image/gif",
            "jpeg" | "jpg" => "image/jpeg",
            "tif" | "tiff" => "image/tiff",
            "bmp" => "image/bmp",
            _ => return None,
        };
        Some(known.to_string())
    }
}

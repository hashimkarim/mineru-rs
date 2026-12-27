//! Makes new PDF files, with objects of other files where they are needed.

use std::collections::{HashMap, VecDeque};

use crate::write::{references, serialize};
use crate::{Dict, File, Id, Object, Stream};

/// A number as the reference writes it: with about eight digits.
pub fn rounded(value: f64) -> f64 {
    if value == 0.0 {
        return 0.0;
    }
    let digits = (8 - value.abs().log10() as i32).max(1) as usize;
    format!("{value:.digits$}").parse().unwrap_or(value)
}

pub fn name(text: &str) -> Object {
    Object::Name(text.as_bytes().to_vec())
}

pub fn dict(entries: Vec<(&str, Object)>) -> Dict {
    Dict(entries.into_iter().map(|(key, value)| (key.as_bytes().to_vec(), value)).collect())
}

pub fn numbers(values: &[f64]) -> Object {
    Object::Array(values.iter().map(|v| Object::Real(*v)).collect())
}

/// A PDF file that grows. Its first object is the catalogue, the second the
/// list of pages.
pub struct Builder {
    objects: Vec<Object>,
    pages: Vec<Id>,
    catalog: Dict,
    info: Dict,
}

/// Takes objects out of a file. What two pages share is copied once.
pub struct Copier<'f> {
    pub file: &'f File,
    places: HashMap<u32, Id>,
}

impl<'f> Copier<'f> {
    pub fn new(file: &'f File) -> Self {
        Self { file, places: HashMap::new() }
    }

    /// A value of the file for the new one, which also gets all it leads to.
    pub fn copy(&mut self, value: &Object, to: &mut Builder) -> Object {
        let mut pending = VecDeque::new();
        let mut value = value.clone();
        self.renumber(&mut value, to, &mut pending);
        while let Some((from, id)) = pending.pop_front() {
            let mut object = (*self.file.object(from)).clone();
            // other pages would bring the whole file with them
            let is_page =
                |d: &Dict| ["Page", "Pages", "Catalog"].iter().any(|t| d.raw("Type").is_some_and(|v| v.is_name(t)));
            if object.dict().is_some_and(is_page) {
                object = Object::Null;
            }
            self.renumber(&mut object, to, &mut pending);
            to.set(id, object);
        }
        value
    }

    fn renumber(&mut self, value: &mut Object, to: &mut Builder, pending: &mut VecDeque<(Id, Id)>) {
        references(value, &mut |id| {
            *id = *self.places.entry(id.0).or_insert_with(|| {
                let new = to.add(Object::Null);
                pending.push_back((*id, new));
                new
            });
        });
    }

    /// Copies a page. Links to pages that are not copied lead nowhere.
    pub fn copy_page(&mut self, index: usize, to: &mut Builder) {
        let page = &self.file.pages[index];
        let id = to.add(Object::Null);
        if let Some(old) = page.id {
            self.places.insert(old.0, id);
        }
        let mut dict = page.dict.clone();
        dict.remove("Parent");
        let Object::Dict(dict) = self.copy(&Object::Dict(dict), to) else { return };
        to.set_page(id, dict);
    }
}

impl Default for Builder {
    fn default() -> Self {
        Self::new()
    }
}

impl Builder {
    pub fn new() -> Self {
        Self { objects: vec![Object::Null; 2], pages: Vec::new(), catalog: Dict::default(), info: Dict::default() }
    }

    pub fn add(&mut self, object: Object) -> Id {
        self.objects.push(object);
        (self.objects.len() as u32, 0)
    }

    fn set(&mut self, id: Id, object: Object) {
        self.objects[id.0 as usize - 1] = object;
    }

    pub fn get(&self, id: Id) -> &Object {
        &self.objects[id.0 as usize - 1]
    }

    fn set_page(&mut self, id: Id, mut page: Dict) {
        page.set(b"Type", name("Page"));
        page.set(b"Parent", Object::Ref((2, 0)));
        self.set(id, Object::Dict(page));
        self.pages.push(id);
    }

    pub fn add_page(&mut self, page: Dict) {
        let id = self.add(Object::Null);
        self.set_page(id, page);
    }

    pub fn page_count(&self) -> usize {
        self.pages.len()
    }

    /// An entry of the catalogue.
    pub fn set_root(&mut self, key: &str, value: Object) {
        self.catalog.set(key.as_bytes(), value);
    }

    /// An entry of the document's properties.
    pub fn set_info(&mut self, key: &str, value: Object) {
        self.info.set(key.as_bytes(), value);
    }

    pub fn finish(mut self) -> Vec<u8> {
        self.catalog.set(b"Type", name("Catalog"));
        self.catalog.set(b"Pages", Object::Ref((2, 0)));
        self.objects[0] = Object::Dict(std::mem::take(&mut self.catalog));
        let kids = Object::Array(self.pages.iter().map(|id| Object::Ref(*id)).collect());
        let count = Object::Int(self.pages.len() as i64);
        self.objects[1] = Object::Dict(dict(vec![("Type", name("Pages")), ("Kids", kids), ("Count", count)]));
        let info = (!self.info.0.is_empty()).then(|| {
            let info = Object::Dict(std::mem::take(&mut self.info));
            self.add(info)
        });
        let mut out = b"%PDF-1.7\n%\xe2\xe3\xcf\xd3\n".to_vec();
        let mut offsets = Vec::with_capacity(self.objects.len());
        for (index, mut object) in std::mem::take(&mut self.objects).into_iter().enumerate() {
            round(&mut object);
            offsets.push(out.len());
            out.extend(format!("{} 0 obj\n", index + 1).as_bytes());
            serialize(&object, &mut out);
            out.extend(b"\nendobj\n");
        }
        let start = out.len();
        let size = offsets.len() + 1;
        out.extend(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
        for offset in offsets {
            out.extend(format!("{offset:010} 00000 n \n").as_bytes());
        }
        let info = info.map_or(String::new(), |id| format!(" /Info {} 0 R", id.0));
        out.extend(format!("trailer\n<< /Size {size} /Root 1 0 R{info} >>\nstartxref\n{start}\n%%EOF\n").as_bytes());
        out
    }
}

fn round(object: &mut Object) {
    match object {
        Object::Real(value) => *value = rounded(*value),
        Object::Array(items) => items.iter_mut().for_each(round),
        Object::Dict(dict) | Object::Stream(Stream { dict, .. }) => dict.0.iter_mut().for_each(|(_, v)| round(v)),
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn numbers_have_eight_digits() {
        assert_eq!(rounded(595.275590551), 595.275591);
        assert_eq!(rounded(-0.000012345678901), -0.000012345679);
        assert_eq!(rounded(123_456_789.123_4), 123_456_789.1);
        assert_eq!(rounded(612.0), 612.0);
    }

    #[test]
    fn copies_pages_with_what_they_share() {
        let mut first = Builder::new();
        let font = first.add(Object::Dict(dict(vec![("Size", Object::Real(1.5))])));
        for width in [100.0, 200.0] {
            let resources = Object::Dict(dict(vec![("Font", Object::Ref(font))]));
            first.add_page(dict(vec![("MediaBox", numbers(&[0.0, 0.0, width, 50.0])), ("Resources", resources)]));
        }
        first.set_info("Title", Object::Str(b"a (b)".to_vec()));
        let first = File::open(first.finish()).unwrap();
        let mut copier = Copier::new(&first);
        let mut second = Builder::new();
        copier.copy_page(1, &mut second);
        copier.copy_page(0, &mut second);
        let second = File::open(second.finish()).unwrap();
        assert_eq!(second.pages.len(), 2);
        let font = |page: usize| second.get_dict(&second.pages[page].dict, "Resources").unwrap().raw("Font").cloned();
        assert_eq!(font(0), font(1));
        assert_eq!(second.numbers(&second.pages[0].dict, "MediaBox"), Some(vec![0.0, 0.0, 200.0, 50.0]));
        let info = first.get_dict(&first.trailer, "Info").unwrap();
        assert_eq!(first.get(&info, "Title"), Some(Object::Str(b"a (b)".to_vec())));
    }
}

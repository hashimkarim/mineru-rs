//! The parts of a Word file: those that are always there, and the pictures and
//! addresses that a document brings.

use std::collections::BTreeMap;
use std::sync::Arc;

use super::escape;

/// A document without anything in it, made by `tools/gen_docx_template.py`.
const EMPTY: &[u8] = include_bytes!("empty.docx");
/// How many relations the empty document has.
const OWN_RELATIONS: usize = 8;
const START: &str = "<?xml version='1.0' encoding='UTF-8' standalone='yes'?>\n";

#[derive(Default)]
pub struct Package {
    relations: Vec<Relation>,
    /// All pictures so far, also those that nothing shows any more.
    pictures: Vec<File>,
}

struct File {
    name: String,
    format: &'static str,
    data: Arc<[u8]>,
}

#[derive(PartialEq)]
enum Relation {
    Link(String),
    /// The number of a picture.
    Picture(usize),
    Drawing {
        name: String,
        data: Arc<[u8]>,
    },
}

impl Package {
    /// The name by which a part of the text refers to something.
    fn relate(&mut self, relation: Relation) -> String {
        let is_known = |known: &Relation| *known == relation && !matches!(known, Relation::Drawing { .. });
        let at = self.relations.iter().position(is_known).unwrap_or(self.relations.len());
        if at == self.relations.len() {
            self.relations.push(relation);
        }
        format!("rId{}", OWN_RELATIONS + 1 + at)
    }

    pub fn link(&mut self, address: &str) -> String {
        self.relate(Relation::Link(address.into()))
    }

    pub fn picture(&mut self, format: &'static str, data: Arc<[u8]>) -> String {
        let at = self.pictures.iter().position(|known| known.data == data).unwrap_or(self.pictures.len());
        if at == self.pictures.len() {
            let name = format!("media/image{}.{format}", at + 1);
            self.pictures.push(File { name, format, data });
        }
        self.relate(Relation::Picture(at))
    }

    /// An SVG file.
    pub fn drawing(&mut self, data: Arc<[u8]>) -> String {
        let drawings = self.relations.iter().filter(|relation| matches!(relation, Relation::Drawing { .. })).count();
        self.relate(Relation::Drawing { name: format!("media/image{}.svg", drawings + 1), data })
    }

    pub fn relations(&self) -> usize {
        self.relations.len()
    }

    /// Forgets the relations after the first ones.
    pub fn forget(&mut self, count: usize) {
        self.relations.truncate(count);
    }

    /// The whole file with this text.
    pub fn finish(self, body: &str) -> Vec<u8> {
        let empty = pack::Zip::open(EMPTY).expect("an own file");
        let text = |name: &str| String::from_utf8(empty.read(name).expect("an own part")).expect("text");
        let mut relations = String::new();
        let mut files: Vec<(&str, &Arc<[u8]>)> = Vec::new();
        let mut formats = BTreeMap::new();
        let mut drawings = Vec::new();
        for (at, relation) in self.relations.iter().enumerate() {
            const KIND: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
            let (kind, target, mode) = match relation {
                Relation::Link(address) => ("hyperlink", address, " TargetMode=\"External\""),
                Relation::Picture(at) => {
                    let File { name, format, data } = &self.pictures[*at];
                    files.push((name, data));
                    formats.insert(*format, if *format == "jpg" { "jpeg" } else { format });
                    ("image", name, "")
                }
                Relation::Drawing { name, data } => {
                    files.push((name, data));
                    drawings.push(format!("/word/{name}"));
                    ("image", name, "")
                }
            };
            relations += &format!(
                "<Relationship Id=\"rId{}\" Type=\"{KIND}/{kind}\" Target=\"{}\"{mode}/>",
                OWN_RELATIONS + 1 + at,
                escape(target)
            );
        }
        let mut parts: Vec<(String, Vec<u8>)> = Vec::new();
        for entry in &empty.entries {
            let name = entry.name.as_str();
            let part = match name {
                "[Content_Types].xml" => types(&text(name), &formats, drawings.clone()).into_bytes(),
                "word/_rels/document.xml.rels" => {
                    text(name).replace("</Relationships>", &format!("{relations}</Relationships>")).into_bytes()
                }
                "word/document.xml" => text(name).replace("<w:sectPr ", &format!("{body}<w:sectPr ")).into_bytes(),
                _ => empty.read(name).expect("an own part"),
            };
            if name == "docProps/thumbnail.jpeg" {
                parts.extend(files.iter().map(|(name, data)| (format!("word/{name}"), data.to_vec())));
            }
            parts.push((name.into(), part));
        }
        let mut zip = pack::Writer::new(None);
        parts.iter().for_each(|(name, data)| zip.add(name, data));
        zip.finish()
    }
}

/// The list of types with those of the pictures, in the order of the names.
fn types(own: &str, formats: &BTreeMap<&str, &str>, mut drawings: Vec<String>) -> String {
    let start = own.find("<Default").expect("an own part");
    let (head, rest) = own.split_at(start);
    let (defaults, overrides) = rest.split_at(rest.find("<Override").expect("an own part"));
    let overrides = overrides.strip_suffix("</Types>").expect("an own part");
    let entries = |list: &str| list.split_inclusive("/>").map(str::to_owned).collect::<Vec<_>>();
    let mut defaults = entries(defaults);
    defaults.extend(
        formats.iter().map(|(name, kind)| format!("<Default Extension=\"{name}\" ContentType=\"image/{kind}\"/>")),
    );
    // The names come first in the entries, and a quote before all letters.
    defaults.sort();
    drawings.sort();
    let mut overrides = entries(overrides);
    let kind = "ContentType=\"image/svg+xml\"/>";
    overrides.extend(drawings.iter().map(|name| format!("<Override PartName=\"{name}\" {kind}")));
    overrides.sort();
    debug_assert!(head.starts_with(START));
    [head, &defaults.concat(), &overrides.concat(), "</Types>"].concat()
}

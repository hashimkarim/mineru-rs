//! Which parts of the archive belong to which.

use crate::xml::{self, Element};
use crate::{Result, Source};

pub struct Relationship {
    pub id: String,
    pub target: String,
    pub kind: String,
}

fn from_xml(root: &Element) -> Result<Vec<Relationship>> {
    let read = |e: &Element| {
        Ok(Relationship {
            id: e.required("Id")?.to_string(),
            target: e.required("Target")?.to_string(),
            kind: e.required("Type")?.to_string(),
        })
    };
    root.find_all("relationships:Relationship").map(|e| read(e)).collect()
}

/// The relationships of a part, or of the archive for an empty name.
pub fn of_part(source: &dyn Source, name: &str) -> Result<Vec<Relationship>> {
    let (folder, base) = name.rsplit_once('/').unwrap_or(("", name));
    let path = join(&[folder, "_rels", &format!("{base}.rels")]);
    if source.has(&path) { from_xml(&*xml::from(source.xml(&path)?)?) } else { Ok(Vec::new()) }
}

/// Joins the parts that are not empty, from the last absolute one on.
pub fn join(parts: &[&str]) -> String {
    let start = parts.iter().rposition(|p| p.starts_with('/')).unwrap_or(0);
    let parts: Vec<&str> = parts[start..].iter().copied().filter(|p| !p.is_empty()).collect();
    parts.join("/")
}

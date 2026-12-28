//! Limits for merged cells, checked before a file is read: the port of
//! `resource_budget.py`.

use pack::{Zip, path};
use xml::Element;

use crate::sheet::relations_of;
use crate::{Error, Result};

const MAX_AREAS: usize = 100_000;
const MAX_AREA: i64 = 100_000;
const MAX_CELLS: i64 = 500_000;

fn wrong<T>(what: String) -> Result<T> {
    Err(Error::Corrupted(what))
}

/// A part, which must be good XML without a document type.
fn read(zip: &Zip, name: &str) -> Result<Option<Element>> {
    if !zip.has(name) {
        return Ok(None);
    }
    // What is packed wrongly counts as a file that cannot be used.
    let data = zip.read(name).map_err(|e| match e {
        Error::Limit(_) => e,
        e => Error::Unusable(e.to_string()),
    })?;
    match xml::read(&data, xml::Options::default()) {
        Ok(document) if document.has_doctype => wrong(format!("{name:?} has a document type")),
        Ok(document) => Ok(Some(document.root)),
        Err(e) => wrong(format!("{name:?}: {e}")),
    }
}

fn resolve(part: &str, target: &str) -> String {
    match target.strip_prefix('/') {
        Some(target) => target.to_string(),
        None => path::normalize(&path::join(path::folder(part), target)),
    }
}

fn workbook(zip: &Zip) -> Result<Option<String>> {
    if let Some(types) = read(zip, "[Content_Types].xml")? {
        for kind in crate::sheet::WORKBOOKS {
            let is_kind = |e: &&Element| &*e.name == "Override" && e.attr("ContentType") == Some(kind);
            if let Some(e) = types.elements().find(is_kind) {
                return Ok(Some(e.attr("PartName").unwrap_or_default().trim_start_matches('/').to_string()));
            }
        }
        let is_known = |kind: &str| crate::sheet::WORKBOOKS.contains(&kind);
        if types.elements().any(|e| &*e.name == "Default" && e.attr("ContentType").is_some_and(is_known)) {
            return Ok(Some("xl/workbook.xml".into()));
        }
    }
    let Some(root) = read(zip, "_rels/.rels")? else { return Ok(None) };
    let is_main = |e: &&Element| e.attr("Type").unwrap_or_default().trim_end_matches('/').ends_with("/officeDocument");
    Ok(root.elements().find(is_main).map(|e| resolve("", e.attr("Target").unwrap_or_default())))
}

/// The elements with a name directly inside those with another name.
fn inside<'a>(root: &'a Element, outer: &'a str, name: &'a str) -> impl Iterator<Item = &'a Element> {
    let outer = std::iter::once(root).chain(root.descendants()).filter(move |e| &*e.name == outer);
    outer.flat_map(move |e| e.elements().filter(move |e| &*e.name == name))
}

fn sheets(zip: &Zip) -> Result<Vec<String>> {
    let Some(workbook) = workbook(zip)?.filter(|name| zip.has(name)) else { return Ok(Vec::new()) };
    let Some(relations) = read(zip, &relations_of(&workbook))? else { return Ok(Vec::new()) };
    let mut targets = Vec::new();
    for e in relations.elements() {
        let [id, target] = ["Id", "Target"].map(|name| e.attr(name).unwrap_or_default());
        if id.is_empty() || target.is_empty() || e.attr("Type").unwrap_or_default().contains("chartsheet") {
            continue;
        }
        let is_external = e.attr("TargetMode") == Some("External");
        let target = if is_external { target.to_string() } else { resolve(&workbook, target) };
        if zip.has(&target) {
            targets.push((id, target));
        }
    }
    let Some(root) = read(zip, &workbook)? else { return Ok(Vec::new()) };
    let mut out = Vec::new();
    for sheet in inside(&root, "sheets", "sheet") {
        let ids = sheet.attrs.iter().filter(|attr| &*attr.name == "id");
        for id in ids.filter(|attr| attr.ns.as_deref().is_some_and(|ns| RELATIONS.contains(&ns))) {
            out.extend(targets.iter().filter(|target| target.0 == id.value).map(|target| target.1.clone()));
        }
    }
    Ok(out)
}

const RELATIONS: [&str; 2] = [crate::sheet::R, "http://purl.oclc.org/ooxml/officeDocument/relationships"];

/// How many cells an area has.
fn size(area: &str) -> Option<i64> {
    let found =
        pyext::re!(r"^\$?([A-Za-z]{1,3})\$?([0-9]{1,7})(?::\$?([A-Za-z]{1,3})\$?([0-9]{1,7}))?\z").captures(area)?;
    let text = |i: usize| found.get(i).map(|m| m.as_str());
    let columns = [text(1)?, text(3).or(text(1))?].map(crate::sheet::column_number);
    let [Some(left), Some(right)] = columns else { return None };
    let (top, bottom): (i64, i64) = (text(2)?.parse().ok()?, text(4).or(text(2))?.parse().ok()?);
    let is_good = 1 <= top && top <= bottom && bottom <= 1_048_576 && left <= right && right <= 16_384;
    is_good.then(|| (bottom - top + 1) * (right - left + 1))
}

pub fn check(zip: &Zip) -> Result<()> {
    let limit = |what: &str| Err(Error::Limit(format!("the file has too many {what}")));
    let (mut areas, mut cells) = (0, 0);
    for name in sheets(zip)? {
        let Some(root) = read(zip, &name)? else { continue };
        for e in inside(&root, "mergeCells", "mergeCell") {
            areas += 1;
            if areas > MAX_AREAS {
                return limit("merged areas");
            }
            let area = e.attr("ref").unwrap_or_default();
            let Some(size) = size(area) else { return wrong(format!("{name:?} has the wrong merged area {area:?}")) };
            cells += size;
            if size > MAX_AREA || cells > MAX_CELLS {
                return limit("merged cells");
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes() {
        assert_eq!(size("A1:$B$3"), Some(6));
        assert_eq!(size("xfd7"), Some(1));
        for wrong in ["B1:A1", "A0", "A1:XFE1", "A:B", "A1:B2 "] {
            assert_eq!(size(wrong), None, "{wrong}");
        }
    }
}

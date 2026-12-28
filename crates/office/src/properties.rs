//! What Office files say about themselves: the port of
//! `analyzers/native/office/metadata.py`.

use blocks::document::{Properties, text, values};
use pack::ole::{self, Ole, Value};
use pack::{Zip, path};
use xml::Element;

use crate::{Error, Result};

const DC: &str = "http://purl.org/dc/elements/1.1/";
const TERMS: &str = "http://purl.org/dc/terms/";
const CORE: &str = "http://schemas.openxmlformats.org/package/2006/metadata/core-properties";
const EXTENDED: &str = "http://schemas.openxmlformats.org/officeDocument/2006/extended-properties";

/// Reads a part of a package as XML. `None` if there is no such part.
pub fn part(package: &Zip, name: &str) -> Result<Option<Element>> {
    if !package.has(name) {
        return Ok(None);
    }
    let options = xml::Options { keeps_entities: true, ..Default::default() };
    let document = xml::read(&package.read(name)?, options).map_err(Error::Corrupted)?;
    Ok(Some(document.root))
}

/// A number of pages or the like.
fn count(value: &str) -> Option<usize> {
    let value = value.strip_prefix('+').unwrap_or(value);
    pyext::parse_int(value).and_then(|count| count.try_into().ok())
}

/// Those of a package of Office since 2007.
pub fn of_package(package: &Zip, kind: &str) -> Result<Properties> {
    let mut out = Properties::default();
    if part(package, "[Content_Types].xml")?.is_none() {
        return Err(Error::Corrupted("Missing OOXML content types".into()));
    }
    let mut main = match kind {
        "docx" => "word/document.xml",
        "pptx" => "ppt/presentation.xml",
        _ => "xl/workbook.xml",
    }
    .to_string();
    let mut parts = ["docProps/core.xml".to_string(), "docProps/app.xml".to_string()];
    for relation in part(package, "_rels/.rels")?.iter().flat_map(Element::elements) {
        if relation.attr("TargetMode") == Some("External") {
            continue;
        }
        let target = path::normalize(relation.attr("Target").unwrap_or_default().trim_start_matches('/'));
        if target.starts_with("../") || target.contains('\\') {
            return Err(Error::Corrupted("Invalid OOXML relationship target".into()));
        }
        match relation.attr("Type").unwrap_or_default().rsplit('/').next() {
            Some("officeDocument") => main = target,
            Some("core-properties") => parts[0] = target,
            Some("extended-properties") => parts[1] = target,
            _ => {}
        }
    }
    if !package.has(&main) {
        return Err(Error::Corrupted(format!("Missing OOXML document part: {main}")));
    }
    let [core, extended] = parts.map(|name| {
        part(package, &name).unwrap_or_else(|e| {
            out.damage.push(format!("{name}: {e}"));
            None
        })
    });
    let find = |root: &Option<Element>, ns: &str, name: &str| {
        let mut found = root.iter().flat_map(Element::descendants).filter(|e| e.is(ns, name));
        found.find_map(|e| text(&e.full_text()))
    };
    let find_all = |ns, name| values(find(&core, ns, name).as_deref());
    out.title = find(&core, DC, "title");
    out.authors = find_all(DC, "creator");
    out.subject = find(&core, DC, "subject");
    out.description = find(&core, DC, "description");
    out.keywords = find_all(CORE, "keywords");
    out.languages = find_all(DC, "language");
    out.identifiers = find_all(DC, "identifier");
    out.created_at = find(&core, TERMS, "created").and_then(|value| out.date(&value));
    out.modified_at = find(&core, TERMS, "modified").and_then(|value| out.date(&value));
    out.creator_application = find(&extended, EXTENDED, "Application");
    if kind == "docx" {
        out.page_count = find(&extended, EXTENDED, "Pages").and_then(|value| count(&value));
        out.page_count_kind = out.page_count.map(|_| "declared");
        return Ok(out);
    }
    let (name, unit, namespaces) = if kind == "pptx" {
        let namespaces = [
            "http://schemas.openxmlformats.org/presentationml/2006/main",
            "http://purl.oclc.org/ooxml/presentationml/main",
        ];
        ("sldId", "slide", namespaces)
    } else {
        let namespaces = [
            "http://schemas.openxmlformats.org/spreadsheetml/2006/main",
            "http://purl.oclc.org/ooxml/spreadsheetml/main",
        ];
        ("sheet", "sheet", namespaces)
    };
    let root = part(package, &main)?;
    let pages = root.iter().flat_map(Element::descendants);
    out.page_count = Some(pages.filter(|e| namespaces.iter().any(|ns| e.is(ns, name))).count());
    out.page_count_kind = Some(unit);
    Ok(out)
}

/// A time as text, in UTC.
fn time(tenths: u64) -> String {
    let micros = tenths / 10;
    let (seconds, micros) = (micros / 1_000_000, micros % 1_000_000);
    let (days, seconds) = ((seconds / 86400) as i64, seconds % 86400);
    // The civil date of a number of days, counted from March of the year 0.
    let days = days + 584_694;
    let era = days.div_euclid(146_097);
    let day = days.rem_euclid(146_097);
    let year = (day - day / 1460 + day / 36524 - day / 146_096) / 365;
    let day = day - (365 * year + year / 4 - year / 100);
    let month = (5 * day + 2) / 153;
    let (day, month) = (day - (153 * month + 2) / 5 + 1, if month < 10 { month + 3 } else { month - 9 });
    let year = era * 400 + year + i64::from(month <= 2);
    let fraction = if micros > 0 { format!(".{micros:06}") } else { String::new() };
    let (hour, minute, second) = (seconds / 3600, seconds / 60 % 60, seconds % 60);
    format!("{year:04}-{month:02}-{day:02}T{hour:02}:{minute:02}:{second:02}{fraction}+00:00")
}

/// Those of a file of Office before 2007.
pub fn of_compound(file: &Ole, kind: &str) -> Result<Properties> {
    let read = |name: &str| Ok::<_, Error>(file.read(name)?.map(|data| ole::properties(&data)).unwrap_or_default());
    let summary = read("\x05SummaryInformation")?;
    let more = read("\x05DocumentSummaryInformation")?;
    let get =
        |set: &[(u32, Value)], id: u32| set.iter().find(|(known, _)| *known == id).map(|(_, value)| value.clone());
    let page = |set| match get(set, 1) {
        Some(Value::Number(page)) if page > 0 => Some(codec::CodePage::new(page).unwrap_or(codec::CodePage::WESTERN)),
        _ => None,
    };
    let own = page(&summary).unwrap_or(codec::CodePage::WESTERN);
    let words = |value: Option<Value>, page: codec::CodePage| match value? {
        Value::Bytes(data) => text(&page.decode_lossy(&data)),
        Value::Text(value) => text(&value),
        _ => None,
    };
    let named = |id| words(get(&summary, id), own);
    let mut out = Properties::default();
    let mut moment = |id| match get(&summary, id) {
        // The year 10000 is one too many for Python.
        Some(Value::Time(tenths)) if tenths < 2_650_467_744_000_000_000 => Some(time(tenths)),
        Some(value) => words(Some(value), own).and_then(|value| out.date(&value)),
        None => None,
    };
    let (created_at, modified_at) = (moment(12), moment(13));
    let pages = if kind == "ppt" { get(&more, 7) } else { get(&summary, 14) };
    let pages = match pages {
        Some(Value::Number(pages)) => usize::try_from(pages).ok(),
        _ => None,
    };
    Ok(Properties {
        title: named(2),
        subject: named(3),
        authors: named(4).into_iter().collect(),
        keywords: named(5).into_iter().collect(),
        description: named(6),
        creator_application: named(18),
        languages: words(get(&more, 27), page(&more).unwrap_or(own)).into_iter().collect(),
        created_at,
        modified_at,
        page_count: pages,
        page_count_kind: pages.map(|_| "declared"),
        ..out
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn times() {
        assert_eq!(time(0), "1601-01-01T00:00:00+00:00");
        assert_eq!(time(130_000_000_000_000_010), "2012-12-14T23:06:40.000001+00:00");
        assert_eq!(time(125_963_424_000_000_000), "2000-03-01T00:00:00+00:00");
        assert_eq!(time(125_962_560_000_000_000), "2000-02-29T00:00:00+00:00");
    }
}

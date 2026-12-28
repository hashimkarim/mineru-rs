//! What DocVortex checks before anything reads an Office package: the port of
//! `foundation/ooxml_zip.py`.

use std::collections::HashSet;

use flate2::{Decompress, FlushDecompress, Status};

use crate::{Entry, Error, Result, Zip, u16_at, u32_at, u64_at};

const MAX_ENTRY: u64 = 256 << 20;
const MAX_TOTAL: u64 = 4096 << 20;
const MAX_ENTRIES: u64 = 1_000_000;
const MAX_DIRECTORY: u64 = 32 << 20;
const MAX_CONTROL_XML: u64 = 16 << 20;
const CHUNK: usize = 64 << 10;

const MARKS: &[&str] =
    &["[Content_Types].xml", "_rels/.rels", "word/document.xml", "xl/workbook.xml", "ppt/presentation.xml"];

fn limit(why: impl Into<String>) -> Error {
    Error::Limit(why.into())
}

fn bad(why: impl Into<String>) -> Error {
    Error::Corrupted(why.into())
}

/// Where the record for large files stands, whose first field may be longer
/// than usual.
fn large_record(data: &[u8], locator: usize, listed: u64) -> Result<usize> {
    let fits = |at: usize| {
        let is_record = at + 56 <= locator && data[at..].starts_with(b"PK\x06\x06");
        is_record
            && u64_at(data, at + 4) >= 44
            && (at as u64 + 12).checked_add(u64_at(data, at + 4)) == Some(locator as u64)
    };
    let usual = [usize::try_from(listed).ok(), locator.checked_sub(56)];
    for at in usual.into_iter().flatten().filter(|at| fits(at.min(&locator).to_owned())) {
        if u64_at(data, at + 4) > MAX_DIRECTORY {
            return Err(limit("the directory of the package is too large"));
        }
        return Ok(at);
    }
    let lowest = locator.saturating_sub(MAX_DIRECTORY as usize + 12);
    (lowest..locator).rev().find(|at| fits(*at)).ok_or_else(|| bad("Missing ZIP64 end record"))
}

/// Checks the directory before it is read. `None` if this is no ZIP file.
fn check_directory(data: &[u8]) -> Result<Option<()>> {
    let from = data.len().saturating_sub(0xffff + 22);
    let Some(mut end) = data[from..].windows(4).rposition(|part| part == b"PK\x05\x06").map(|at| from + at) else {
        return Ok(None);
    };
    if end + 22 > data.len() {
        return Ok(None);
    }
    if end + 22 + u16_at(data, end + 20) as usize > data.len() {
        return Err(bad("Truncated ZIP comment"));
    }
    if u32_at(data, end + 4) != 0 {
        return Err(bad("Multi-disk ZIP packages are not supported"));
    }
    let mut counts = [8, 10].map(|at| u16_at(data, end + at));
    let (mut size, mut offset) = (u32_at(data, end + 12), u32_at(data, end + 16));
    let locator = end.checked_sub(20).filter(|at| data[*at..].starts_with(b"PK\x06\x07"));
    if let Some(locator) = locator {
        if u32_at(data, locator + 4) != 0 || u32_at(data, locator + 16) != 1 {
            return Err(bad("Multi-disk ZIP64 packages are not supported"));
        }
        end = large_record(data, locator, u64_at(data, locator + 8))?;
        if u64_at(data, end + 16) != 0 {
            return Err(bad("Multi-disk ZIP64 packages are not supported"));
        }
        counts = [24, 32].map(|at| u64_at(data, end + at));
        (size, offset) = (u64_at(data, end + 40), u64_at(data, end + 48));
    } else if size == 0xffff_ffff || offset == 0xffff_ffff {
        return Err(bad("Missing ZIP64 locator"));
    }
    if counts[0] != counts[1] {
        return Err(bad("Inconsistent ZIP member counts"));
    }
    if size > MAX_DIRECTORY || counts[1] > MAX_ENTRIES {
        return Err(limit("the package has too many members"));
    }
    let start = end.checked_sub(size as usize).filter(|start| offset <= *start as u64);
    let mut at = start.ok_or_else(|| bad("Invalid ZIP central-directory bounds"))?;
    let mut count = 0;
    while at < end {
        if !data[at..].starts_with(b"PK\x01\x02") || at + 46 > data.len() {
            return Err(bad("Invalid central-directory record"));
        }
        at += 46 + [28, 30, 32].iter().map(|field| u16_at(data, at + field) as usize).sum::<usize>();
        count += 1;
        if at > end {
            return Err(bad("Truncated central-directory record"));
        }
    }
    if count == counts[1] { Ok(Some(())) } else { Err(bad("Inconsistent ZIP central-directory count")) }
}

fn entry_limit(entry: &Entry) -> u64 {
    if entry.name == "[Content_Types].xml" || entry.name.ends_with(".rels") { MAX_CONTROL_XML } else { MAX_ENTRY }
}

fn packed_limit(size: u64) -> u64 {
    size + size / 100 + CHUNK as u64
}

/// Unpacks an entry without keeping it, and compares its size with the listed
/// one. Entries that cannot be read are left to those that need them.
fn unpacked_size(zip: &Zip, entry: &Entry, left: u64) -> Result<u64> {
    let max = entry_limit(entry).min(left);
    let too_large = || limit(format!("{:?} unpacks to too much", entry.name));
    let Some((start, mut packed)) = zip.packed(entry).filter(|_| !entry.is_encrypted()) else { return Ok(0) };
    if start as i64 + entry.packed_size as i64 > zip.directory {
        return Ok(0);
    }
    let size = if entry.method == 0 {
        if packed.len() as u64 > max {
            return Err(too_large());
        }
        packed.len() as u64
    } else {
        let mut inflate = Decompress::new(false);
        let mut buffer = vec![0; CHUNK];
        loop {
            let (read, written) = (inflate.total_in(), inflate.total_out());
            let Ok(status) = inflate.decompress(packed, &mut buffer, FlushDecompress::None) else {
                return Ok(inflate.total_out());
            };
            packed = &packed[(inflate.total_in() - read) as usize..];
            if inflate.total_out() > max {
                return Err(too_large());
            }
            if status == Status::StreamEnd {
                if !packed.is_empty() {
                    return Err(bad(format!("Unexpected data after OOXML Deflate stream: {}", entry.name)));
                }
                break;
            }
            // It ends too early.
            if inflate.total_in() == read && inflate.total_out() == written {
                return Ok(inflate.total_out());
            }
        }
        inflate.total_out()
    };
    if size != entry.size {
        return Err(bad(format!("OOXML member size disagrees with decompressed data: {}", entry.name)));
    }
    Ok(size)
}

fn check_entries(zip: &Zip) -> Result<()> {
    let names: HashSet<&str> = zip.entries.iter().map(|entry| entry.name.as_str()).collect();
    if names.len() != zip.entries.len() {
        return Err(bad("Duplicate OOXML ZIP member names"));
    }
    let (mut total, mut packed) = (0u64, 0u64);
    for entry in &zip.entries {
        total = total.saturating_add(entry.size);
        packed = packed.saturating_add(entry.packed_size);
        let max = entry_limit(entry);
        let is_large = entry.size > max || entry.packed_size > packed_limit(max);
        if is_large || total > MAX_TOTAL || packed > packed_limit(MAX_TOTAL) {
            return Err(limit(format!("{:?} makes the package too large", entry.name)));
        }
        if !entry.is_common() {
            return Err(bad("OOXML ZIP supports only Stored and Deflate compression"));
        }
    }
    let mut left = MAX_TOTAL;
    for entry in &zip.entries {
        left -= unpacked_size(zip, entry, left)?;
    }
    Ok(())
}

/// What a package looks like by the names in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Word, Excel or PowerPoint, since 2007.
    Office,
    /// Pages, Numbers or Keynote.
    IWork,
    Other,
}

/// Opens a package, and checks it if it is one of Office. `None` if this is no
/// ZIP file, or one that only this check would take.
pub fn check(data: &[u8]) -> Result<Option<(Zip<'_>, Kind)>> {
    if check_directory(data)?.is_none() {
        return Ok(None);
    }
    let Ok(zip) = Zip::open(data) else { return Ok(None) };
    if MARKS.iter().any(|name| zip.has(name)) {
        check_entries(&zip)?;
        return Ok(Some((zip, Kind::Office)));
    }
    let kind = if zip.has("Index/Document.iwa") { Kind::IWork } else { Kind::Other };
    Ok(Some((zip, kind)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::zip::tests::stored;

    #[test]
    fn packages() {
        let data = stored(&[("_rels/.rels", b"<a/>")]);
        assert_eq!(check(&data).unwrap().unwrap().1, Kind::Office);
        let data = stored(&[("x", b"1"), ("x", b"1")]);
        assert_eq!(check(&data).unwrap().unwrap().1, Kind::Other);
        let data = stored(&[("_rels/.rels", b"1"), ("_rels/.rels", b"1")]);
        assert!(matches!(check(&data), Err(Error::Corrupted(_))));
        assert!(check(b"text").unwrap().is_none());
        let mut data = stored(&[("_rels/.rels", b"<a/>")]);
        let end = data.len() - 22;
        data[end + 10] = 2;
        assert!(matches!(check(&data), Err(Error::Corrupted(_))));
    }
}

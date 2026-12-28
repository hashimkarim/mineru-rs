//! Formulas that MathType hides in the comments of WMF and GIF pictures.

use std::collections::HashMap;

use sha2::{Digest, Sha256};

use crate::{Limit, mtef};

const MAX_ENTRY: usize = 128 << 20;
/// How large all candidates of a document may be together.
const MAX_CANDIDATES: usize = 128 << 20;
const MAX_RECORDS: usize = 100_000;
const MAX_BLOCKS: usize = 16_000_000;
/// The largest comment that fits a WMF record.
const MAX_COMMENT: usize = 0x7ffe;
const PLACEABLE: &[u8] = b"\xd7\xcd\xc6\x9a";
const APPS: &[u8] = b"AppsMFCC";

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum Kind {
    Wmf,
    Gif,
}

enum Fail {
    Wrong,
    Limit(Limit),
}

type Result<T> = std::result::Result<T, Fail>;

fn limit<T>(why: &str) -> Result<T> {
    Err(Fail::Limit(Limit(why.into())))
}

fn check(is_good: bool) -> Result<()> {
    if is_good { Ok(()) } else { Err(Fail::Wrong) }
}

fn u16_at(data: &[u8], at: usize) -> usize {
    u16::from_le_bytes([data[at], data[at + 1]]).into()
}

fn u32_at(data: &[u8], at: usize) -> usize {
    u16_at(data, at) | u16_at(data, at + 2) << 16
}

fn is_gif(data: &[u8]) -> bool {
    data.starts_with(b"GIF87a") || data.starts_with(b"GIF89a")
}

pub fn is_wmf(data: &[u8]) -> bool {
    data.starts_with(PLACEABLE) || data.starts_with(b"\x01\0\x09\0") || data.starts_with(b"\x02\0\x09\0")
}

/// The extension of a name with its dot, in small letters.
pub fn suffix(name: &str) -> String {
    let name = name.trim_end_matches('/').rsplit('/').next().unwrap_or_default();
    let at = name.rfind('.').filter(|at| *at > 0 && *at + 1 < name.len() && !name[..*at].chars().all(|c| c == '.'));
    at.map_or_else(String::new, |at| name[at..].to_lowercase())
}

/// The kind of a picture by its content, name or MIME type.
fn kind(data: &[u8], name: &str, media_type: &str) -> Option<Kind> {
    if is_gif(data) {
        return Some(Kind::Gif);
    }
    if is_wmf(data) {
        return Some(Kind::Wmf);
    }
    let media_type = media_type.split(';').next().unwrap_or_default();
    let media_type = pyext::strip(media_type).to_lowercase();
    match (suffix(name).as_str(), media_type.as_str()) {
        (".gif", _) | (_, "image/gif") => Some(Kind::Gif),
        (".wmf", _) | (_, "image/wmf" | "image/x-wmf" | "application/x-msmetafile") => Some(Kind::Wmf),
        _ => None,
    }
}

/// A piece of a formula that goes on in the next comments.
struct Piece {
    key: Vec<String>,
    total: usize,
    data: Vec<u8>,
}

/// Divides a signature at slashes. `None` if it is wrong.
fn signature_parts(text: &str) -> Option<Vec<String>> {
    let mut out = vec![String::new()];
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let last = out.last_mut()?;
        match c {
            '\\' => last.push(chars.next()?),
            '/' => out.push(String::new()),
            c => last.push(c),
        }
    }
    out.iter().all(|part| !part.is_empty()).then_some(out)
}

/// Reads a comment of newer versions. `None` if it is about something else.
fn piece(comment: &[u8]) -> Result<Option<Piece>> {
    if !comment.starts_with(APPS) {
        return Ok(None);
    }
    check((19..=MAX_COMMENT).contains(&comment.len()))?;
    let (total, size) = (u32_at(comment, 10), u32_at(comment, 14));
    check(u16_at(comment, 8) == 1 && size > 0 && size <= total && total <= MAX_ENTRY)?;
    let end = comment[18..].iter().take(4097).position(|c| *c == 0).ok_or(Fail::Wrong)? + 18;
    let signature = std::str::from_utf8(&comment[18..end]).ok().filter(|text| text.is_ascii()).ok_or(Fail::Wrong)?;
    let parts = signature_parts(signature).ok_or(Fail::Wrong)?;
    let mut key: Vec<String> = parts.iter().map(|part| pyext::strip(part).to_lowercase()).collect();
    let is_formula = match &key[..] {
        [only] => ["design science", "design science, inc.", "wiris"].contains(&only.as_str()),
        [_, kind, ..] => kind == "mtef",
        [] => false,
    };
    if !is_formula {
        return Ok(None);
    }
    key.truncate(2);
    let data = comment.get(end + 1..end + 1 + size).ok_or(Fail::Wrong)?.to_vec();
    check(comment[end + 1 + size..].iter().all(|c| *c == 0))?;
    Ok(Some(Piece { key, total, data }))
}

/// The formula in a comment of older versions.
fn old_formula(comment: &[u8]) -> Result<Option<&[u8]>> {
    if !comment.starts_with(b"MathType") {
        return Ok(None);
    }
    check((12..=MAX_COMMENT).contains(&comment.len()))?;
    if u16_at(comment, 8) != 0x5555 {
        return Ok(None);
    }
    let end = 12 + u16_at(comment, 10);
    let formula = comment.get(12..end).ok_or(Fail::Wrong)?;
    check(comment[end..].iter().all(|c| *c == 0))?;
    Ok(Some(formula))
}

fn wmf_comments(data: &[u8]) -> Result<Vec<&[u8]>> {
    const ESCAPE: usize = 0x0626;
    const COMMENT: usize = 0x000f;
    let start = if data.starts_with(PLACEABLE) { 22 } else { 0 };
    if start + 18 > data.len() || ![1, 2].contains(&u16_at(data, start)) || u16_at(data, start + 2) != 9 {
        return Ok(Vec::new());
    }
    let end = start + u32_at(data, start + 6) * 2;
    check((start + 18..=data.len()).contains(&end))?;
    let mut out = Vec::new();
    let mut at = start + 18;
    let mut records = 0;
    while at < end {
        records += 1;
        if records > MAX_RECORDS {
            return limit("a picture has too many records");
        }
        check(at + 6 <= end)?;
        let (words, function) = (u32_at(data, at), u16_at(data, at + 4));
        let next = at + words * 2;
        check(words >= 3 && next <= end)?;
        if function == 0 {
            check(next == end && data[end..].iter().all(|c| *c == 0))?;
            return Ok(out);
        }
        if function == ESCAPE {
            check(at + 10 <= next)?;
            let last = at + 10 + u16_at(data, at + 8);
            check(last <= next)?;
            if u16_at(data, at + 6) == COMMENT {
                out.push(&data[at + 10..last]);
            }
        }
        at = next;
    }
    Err(Fail::Wrong)
}

fn wmf_formulas(data: &[u8]) -> Result<Vec<Vec<u8>>> {
    let mut out = Vec::new();
    let mut pending: Option<Piece> = None;
    for comment in wmf_comments(data)? {
        if let Some(formula) = old_formula(comment)? {
            out.push(formula.to_vec());
            continue;
        }
        let new = match piece(comment) {
            Ok(Some(new)) => new,
            Ok(None) if !comment.starts_with(APPS) => continue,
            Ok(None) | Err(Fail::Wrong) => {
                pending = None;
                continue;
            }
            Err(e) => return Err(e),
        };
        let whole = match pending.take() {
            Some(mut old) if old.key == new.key && old.total == new.total => {
                old.data.extend(new.data);
                old
            }
            _ => new,
        };
        if whole.data.len() == whole.total {
            out.push(whole.data);
        } else if whole.data.len() < whole.total {
            pending = Some(whole);
        }
    }
    Ok(out)
}

/// Walks through the blocks of a GIF file.
struct Gif<'a> {
    data: &'a [u8],
    at: usize,
    blocks: usize,
}

impl<'a> Gif<'a> {
    fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }

    fn bytes(&mut self, count: usize) -> Result<&'a [u8]> {
        let out = self.data.get(self.at..self.at + count).ok_or(Fail::Wrong)?;
        self.at += count;
        Ok(out)
    }

    /// Goes past a table of colours if there is one. Its end is not checked
    /// here.
    fn skip_colors(&mut self, flags: u8) {
        if flags & 0x80 != 0 {
            self.at += 3 << ((flags & 7) + 1);
        }
    }

    /// Reads blocks up to an empty one, and keeps up to `left` bytes of them
    /// if they are wanted.
    fn content(&mut self, left: Option<usize>) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            self.blocks += 1;
            if self.blocks > MAX_BLOCKS {
                return limit("a picture has too many blocks");
            }
            let size = self.u8()? as usize;
            if size == 0 {
                return Ok(out);
            }
            let block = self.bytes(size)?;
            if let Some(left) = left {
                if out.len() + size > left.min(MAX_ENTRY) {
                    return limit("the formulas in pictures are too large");
                }
                out.extend(block);
            }
        }
    }
}

fn gif_formulas(data: &[u8], mut left: usize) -> Result<Vec<Vec<u8>>> {
    if data.len() < 13 || !is_gif(data) {
        return Ok(Vec::new());
    }
    let mut gif = Gif { data, at: 13, blocks: 0 };
    gif.skip_colors(data[10]);
    let mut out = Vec::new();
    let mut records = 0;
    loop {
        // Without an end this is wrong as well.
        check(gif.at < data.len())?;
        records += 1;
        if records > MAX_RECORDS {
            return limit("a picture has too many records");
        }
        match gif.u8()? {
            0x3b => break,
            0x2c => {
                let flags = gif.bytes(9)?[8];
                gif.skip_colors(flags);
                gif.u8()?;
                gif.content(None)?;
            }
            0x21 => {
                let mut is_formula = false;
                if gif.u8()? == 0xff {
                    let size = gif.u8()? as usize;
                    is_formula = gif.bytes(size)? == b"MathType001";
                }
                let content = gif.content(is_formula.then_some(left))?;
                if is_formula {
                    left -= content.len();
                    out.push(content);
                }
            }
            _ => return Err(Fail::Wrong),
        }
    }
    check(data[gif.at..].iter().all(|c| *c == 0))?;
    Ok(out)
}

/// Finds the formulas in the pictures of a document, and remembers them.
#[derive(Default)]
pub struct Pictures {
    known: HashMap<(Kind, [u8; 32]), std::result::Result<Option<String>, Limit>>,
    bytes: usize,
}

impl Pictures {
    /// The formula that a picture shows, by its name and MIME type. An error
    /// if the picture is not safe to be read.
    pub fn formula(&mut self, data: &[u8], name: &str, media_type: &str) -> std::result::Result<Option<String>, Limit> {
        let Some(kind) = kind(data, name, media_type) else { return Ok(None) };
        let key = (kind, Sha256::digest(data).into());
        if let Some(known) = self.known.get(&key) {
            return known.clone();
        }
        let found = match self.read(kind, data) {
            Ok(found) => Ok(found),
            Err(Fail::Wrong) => Ok(None),
            Err(Fail::Limit(limit)) => Err(limit),
        };
        self.known.insert(key, found.clone());
        found
    }

    fn read(&mut self, kind: Kind, data: &[u8]) -> Result<Option<String>> {
        let formulas = match kind {
            Kind::Wmf if data.len() > MAX_ENTRY => return limit("a picture is too large"),
            Kind::Wmf => wmf_formulas(data)?,
            Kind::Gif => gif_formulas(data, MAX_CANDIDATES - self.bytes)?,
        };
        let bytes = self.bytes + formulas.iter().map(Vec::len).sum::<usize>();
        if bytes > MAX_CANDIDATES {
            return limit("the formulas in pictures are too large");
        }
        self.bytes = bytes;
        let mut out: Option<String> = None;
        for formula in &formulas {
            let Some(latex) = mtef::decode(formula).map_err(Fail::Limit)? else { continue };
            // Formulas that differ say nothing.
            if out.as_ref().is_some_and(|known| *known != latex) {
                return Ok(None);
            }
            out = Some(latex);
        }
        Ok(out)
    }
}

//! Compound files, in which Office kept documents before 2007 and still keeps
//! what is embedded in others. Damaged ones are read as far as `olefile`
//! reads them.

use std::collections::HashSet;

use crate::{Error, Result, u16_at, u32_at, u64_at};

pub const MARK: &[u8] = b"\xd0\xcf\x11\xe0\xa1\xb1\x1a\xe1";
const END: u32 = 0xffff_fffe;
const FREE: u32 = 0xffff_ffff;
const MAX_STREAM: u64 = 128 << 20;
const MAX_TOTAL: u64 = 512 << 20;
/// Streams smaller than this share sectors.
const SMALL: u64 = 4096;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    Storage,
    Stream,
    Root,
    Other,
}

struct Item {
    name: String,
    kind: Kind,
    left: u32,
    right: u32,
    child: u32,
    start: u32,
    size: u64,
}

struct Stream {
    /// The names of the storages that it is in and its own, with `/` between.
    path: String,
    start: u32,
    size: u64,
}

pub struct Ole<'a> {
    data: &'a [u8],
    sector: usize,
    small_sector: usize,
    table: Vec<u32>,
    small_table: Vec<u32>,
    /// The stream that holds the small ones.
    small: Vec<u8>,
    streams: Vec<Stream>,
    left: std::cell::Cell<u64>,
}

fn bad(why: &str) -> Error {
    Error::Unusable(why.into())
}

fn numbers(data: &[u8]) -> Vec<u32> {
    data.as_chunks().0.iter().map(|unit| u32::from_le_bytes(*unit)).collect()
}

/// Follows a chain of sectors for `size` bytes, or to its end.
fn follow(data: &[u8], offset: usize, sector: usize, table: &[u32], start: u32, size: Option<u64>) -> Vec<u8> {
    let count = size.map_or(table.len() as u64, |size| size.div_ceil(sector as u64));
    let mut out = Vec::new();
    let mut at = start;
    for _ in 0..count {
        let Some(next) = table.get(at as usize) else { break };
        let from = (offset + sector * at as usize).min(data.len());
        out.extend_from_slice(&data[from..(from + sector).min(data.len())]);
        at = *next;
    }
    if let Some(size) = size {
        out.truncate(size as usize);
    }
    out
}

impl<'a> Ole<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self> {
        if data.len() < 512 || !data.starts_with(MARK) {
            return Err(bad("not an OLE2 structured storage file"));
        }
        let shift = |at: usize| u16_at(data, at) as u32;
        let (sector, small_sector) = (1usize.checked_shl(shift(30)), 1usize.checked_shl(shift(32)));
        let sector = sector.filter(|size| (4..=1 << 20).contains(size)).ok_or_else(|| bad("incorrect sector size"))?;
        let small_sector = small_sector.filter(|size| (1..=1 << 20).contains(size));
        let small_sector = small_sector.ok_or_else(|| bad("incorrect sector size"))?;
        let table = Self::read_table(data, sector)?;
        let mut ole = Self {
            data,
            sector,
            small_sector,
            table,
            small_table: Vec::new(),
            small: Vec::new(),
            streams: Vec::new(),
            left: MAX_TOTAL.into(),
        };
        let folder = follow(data, sector, sector, &ole.table, u32_at(data, 48) as u32, None);
        let items: Vec<Item> = folder.as_chunks::<128>().0.iter().map(|item| Item::read(item, sector == 512)).collect();
        let root = items.first().ok_or_else(|| bad("the directory is empty"))?;
        ole.streams = streams(&items);
        // The table of the small sectors, and the stream that they are in.
        let size = u32_at(data, 64) * sector as u64;
        let small_table = follow(data, sector, sector, &ole.table, u32_at(data, 60) as u32, Some(size));
        ole.small_table = numbers(&small_table);
        ole.small_table.truncate(root.size.div_ceil(small_sector as u64) as usize);
        ole.small = follow(data, sector, sector, &ole.table, root.start, Some(root.size));
        Ok(ole)
    }

    /// The table that says for each sector which one follows.
    fn read_table(data: &[u8], sector: usize) -> Result<Vec<u32>> {
        let count = (data.len().div_ceil(sector)).saturating_sub(1);
        let sector_at = |at: u32| {
            let from = sector.checked_mul(at as usize + 1).filter(|from| from + sector <= data.len());
            from.map(|from| &data[from..from + sector]).ok_or_else(|| bad("incomplete OLE sector"))
        };
        let mut table = Vec::new();
        let mut add = |parts: &[u32]| -> Result<()> {
            for part in parts.iter().take_while(|part| **part != END && **part != FREE) {
                table.extend(numbers(sector_at(*part)?));
                // What is more than the file has sectors does not count.
                if table.len() > 2 * count + sector {
                    break;
                }
            }
            Ok(())
        };
        add(&numbers(&data[76..512]))?;
        let more = u32_at(data, 72);
        if more != 0 {
            let per_sector = sector as i64 / 4 - 1;
            let expected = (u32_at(data, 44) as i64 - 109 + per_sector - 1).div_euclid(per_sector);
            let mut at = u32_at(data, 68) as u32;
            if at as usize >= count || expected != more as i64 {
                return Err(bad("incorrect DIFAT"));
            }
            for _ in 0..expected {
                let mut parts = numbers(sector_at(at)?);
                at = parts.pop().unwrap_or(END);
                add(&parts)?;
            }
            if at != END && at != FREE {
                return Err(bad("incorrect end of DIFAT"));
            }
        }
        table.truncate(count);
        Ok(table)
    }

    /// The names of the streams, in order.
    pub fn names(&self) -> impl Iterator<Item = &str> {
        self.streams.iter().map(|stream| stream.path.as_str())
    }

    fn stream(&self, name: &str) -> Option<&Stream> {
        let name = name.to_lowercase();
        self.streams.iter().find(|stream| stream.path.to_lowercase() == name)
    }

    /// Whether there is a stream of this name, in capital or small letters.
    pub fn has(&self, name: &str) -> bool {
        self.stream(name).is_some()
    }

    /// The content of a stream. `None` if there is none of this name.
    pub fn read(&self, name: &str) -> Result<Option<Vec<u8>>> {
        let Some(stream) = self.stream(name) else { return Ok(None) };
        let left = self.left.get().checked_sub(stream.size).filter(|_| stream.size <= MAX_STREAM);
        let left = left.ok_or_else(|| Error::Unusable(format!("stream {name:?} is too large")))?;
        let size = Some(stream.size);
        let out = if stream.size < SMALL {
            follow(&self.small, 0, self.small_sector, &self.small_table, stream.start, size)
        } else {
            follow(self.data, self.sector, self.sector, &self.table, stream.start, size)
        };
        self.left.set(left);
        Ok(Some(out))
    }
}

impl Item {
    fn read(data: &[u8], has_short_sizes: bool) -> Self {
        let length = (u16_at(data, 64) as usize).min(64);
        let name = match length {
            0 | 1 => &data[..62 + length],
            _ => &data[..length - 2],
        };
        let name = codec::utf16_lossy(name);
        let kind = match data[66] {
            1 => Kind::Storage,
            2 => Kind::Stream,
            5 => Kind::Root,
            _ => Kind::Other,
        };
        let link = |at: usize| u32_at(data, at) as u32;
        let size = if has_short_sizes { u32_at(data, 120) } else { u64_at(data, 120) };
        Self { name, kind, left: link(68), right: link(72), child: link(76), start: link(116), size }
    }
}

/// The streams in the storages, by name in each of them.
fn streams(items: &[Item]) -> Vec<Stream> {
    let mut seen: HashSet<u32> = HashSet::from([0]);
    let mut out = Vec::new();
    // What is still to be listed, from the end.
    let mut open: Vec<(String, u32)> = vec![(String::new(), 0)];
    while let Some((path, index)) = open.pop() {
        let item = &items[index as usize];
        if item.kind == Kind::Stream && index != 0 {
            out.push(Stream { path, start: item.start, size: item.size });
            continue;
        }
        if item.kind != Kind::Storage && index != 0 {
            continue;
        }
        let mut kids: Vec<u32> = Vec::new();
        // The items of a storage are a tree of their own.
        let mut stack = vec![(item.child, false)];
        while let Some((index, is_visited)) = stack.pop() {
            if is_visited {
                kids.push(index);
            } else if let Some(item) = items.get(index as usize).filter(|_| seen.insert(index)) {
                stack.extend([(item.right, false), (index, true), (item.left, false)]);
            }
        }
        kids.sort_by(|a, b| items[*a as usize].name.cmp(&items[*b as usize].name));
        let place = |index: u32| {
            let name = &items[index as usize].name;
            (if path.is_empty() { name.clone() } else { format!("{path}/{name}") }, index)
        };
        open.extend(kids.into_iter().rev().map(place));
    }
    out
}

/// A value in a set of properties.
#[derive(Clone, Debug, PartialEq)]
pub enum Value {
    Number(i64),
    /// In the code page that the first property names.
    Bytes(Vec<u8>),
    Text(String),
    /// In tenths of a microsecond since the year 1601.
    Time(u64),
    Other,
}

/// The properties in a stream such as `\x05SummaryInformation`, by number.
pub fn properties(data: &[u8]) -> Vec<(u32, Value)> {
    let mut out: Vec<(u32, Value)> = Vec::new();
    let from = u32_at(data, 44) as usize;
    if data.len() < 48 || from + 8 > data.len() {
        return out;
    }
    // The places in it count from its size.
    let size = u32_at(data, from) as usize;
    let end = if size < 4 { data.len() } else { from.saturating_add(size).min(data.len()) };
    let set = &data[from..end.max(from)];
    let count = (u32_at(set, 4) as usize).min(set.len() / 8);
    for index in 0..count {
        let id = u32_at(set, 8 + 8 * index) as u32;
        let at = u32_at(set, 12 + 8 * index) as usize;
        let Some(value) = set.get(at..).filter(|_| 16 + 8 * index <= set.len()).and_then(Value::read) else { continue };
        match out.iter_mut().find(|(known, _)| *known == id) {
            Some(known) => known.1 = value,
            None => out.push((id, value)),
        }
    }
    out
}

impl Value {
    fn read(data: &[u8]) -> Option<Self> {
        let (kind, data) = data.split_at_checked(4)?;
        let has = |size: usize| (data.len() >= size).then_some(());
        let part = |from: usize, size: usize| &data[from.min(data.len())..from.saturating_add(size).min(data.len())];
        Some(match u32_at(kind, 0) {
            2 => Self::Number((has(2).map(|()| u16_at(data, 0))? as u16 as i16).into()),
            18 => Self::Number(has(2).map(|()| u16_at(data, 0))? as i64),
            3 | 10 | 19 | 22 | 23 => Self::Number(has(4).map(|()| u32_at(data, 0))? as i64),
            8 | 30 => {
                let count = has(4).map(|()| u32_at(data, 0))? as usize;
                // Without the zero at its end.
                let text = part(4, count.saturating_sub(1));
                Self::Bytes(text.iter().copied().filter(|b| *b != 0).collect())
            }
            31 => {
                let count = has(8).map(|()| u32_at(data, 4))? as usize;
                Self::Text(codec::utf16_lossy(part(4, count.saturating_mul(2))))
            }
            64 => Self::Time(has(8).map(|()| u64_at(data, 0))?),
            _ => Self::Other,
        })
    }
}

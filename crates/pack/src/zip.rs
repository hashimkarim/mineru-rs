//! ZIP files, read as Python's `zipfile` reads them: names count as they stand
//! in the directory at the end, and what does not fit together is refused.

use std::collections::HashMap;
use std::io::{Read, Write};

use flate2::Compression;
use flate2::read::DeflateDecoder;
use flate2::write::DeflateEncoder;
use pyext::date::Time;

use crate::{Error, Result, u16_at, u32_at, u64_at};

/// A file in a ZIP file.
#[derive(Clone, Debug)]
pub struct Entry {
    pub name: String,
    /// The name before anything replaced it, which its own header repeats.
    listed_name: String,
    /// The size that the directory gives.
    pub size: u64,
    pub packed_size: u64,
    /// 0 if it is stored as it is, 8 if it is deflated.
    pub method: u16,
    pub flags: u16,
    crc: u32,
    /// Where its header stands. Files that something was put before may give
    /// places that do not exist.
    pub offset: i64,
    /// Where the next one begins.
    end: i64,
}

impl Entry {
    pub fn is_encrypted(&self) -> bool {
        self.flags & 1 != 0
    }

    pub fn is_folder(&self) -> bool {
        self.name.ends_with('/')
    }

    /// Whether it is packed in one of the two ways that all programs know.
    pub fn is_common(&self) -> bool {
        matches!(self.method, 0 | 8)
    }
}

pub struct Zip<'a> {
    data: &'a [u8],
    pub entries: Vec<Entry>,
    /// The last entry of each name.
    by_name: HashMap<String, usize>,
    /// Where the directory begins.
    pub directory: i64,
}

const END: &[u8] = b"PK\x05\x06";

fn bad(why: &str) -> Error {
    Error::Corrupted(why.into())
}

/// Where the record at the end stands.
fn find_end(data: &[u8]) -> Option<usize> {
    let last = data.len().checked_sub(22)?;
    if data[last..].starts_with(END) && data.ends_with(&[0, 0]) {
        return Some(last);
    }
    let from = last.saturating_sub(0xffff);
    let at = from + data[from..].windows(4).rposition(|part| part == END)?;
    (at <= last).then_some(at)
}

/// Where the directory ends, its size, and where it should begin.
fn directory(data: &[u8]) -> Result<(usize, u64, u64)> {
    let end = find_end(data).ok_or_else(|| bad("File is not a zip file"))?;
    let plain = (end, u32_at(data, end + 12), u32_at(data, end + 16));
    let Some(locator) = end.checked_sub(20).filter(|at| data[*at..].starts_with(b"PK\x06\x07")) else {
        return Ok(plain);
    };
    if u32_at(data, locator + 4) != 0 || u32_at(data, locator + 16) > 1 {
        return Err(bad("zipfiles that span multiple disks are not supported"));
    }
    let listed = u64_at(data, locator + 8);
    let expected = locator.checked_sub(56).filter(|at| listed <= *at as u64);
    let expected = expected.ok_or_else(|| bad("Corrupt zip64 end of central directory locator"))?;
    let is_record = |at: usize| data[at..].starts_with(b"PK\x06\x06");
    let record = if is_record(listed as usize) { listed as usize } else { expected };
    if !is_record(record) {
        return Err(bad("Zip64 end of central directory record not found"));
    }
    let extra = expected - record;
    let (size, offset) = (u64_at(data, record + 40), u64_at(data, record + 48));
    let is_right =
        offset.checked_add(size) == Some(listed) && u64_at(data, record + 4).checked_add(12) == Some(56 + extra as u64);
    if !is_right {
        return Err(bad("Corrupt zip64 end of central directory record"));
    }
    Ok((record, size, offset))
}

/// The upper half of code page 437.
const CP437: &str = "ÇüéâäàåçêëèïîìÄÅÉæÆôöòûùÿÖÜ¢£¥₧ƒáíóúñÑªº¿⌐¬½¼¡«»░▒▓│┤╡╢╖╕╣║╗╝╜╛┐└┴┬├─┼╞╟╚╔╩╦╠═╬╧╨╤╥╙╘╒╓╫╪┘┌█▄▌▐▀αßΓπΣσµτΦΘΩδ∞φε∩≡±≥≤⌠⌡÷≈°∙·√ⁿ²■\u{a0}";

fn name_of(data: &[u8], flags: u16) -> Result<String> {
    if flags & 0x800 != 0 {
        return String::from_utf8(data.to_vec()).map_err(|_| Error::Unusable("a name in it is not UTF-8".into()));
    }
    let upper = |b: u8| CP437.chars().nth(usize::from(b) - 128).unwrap_or('?');
    Ok(data.iter().map(|b| if b.is_ascii() { char::from(*b) } else { upper(*b) }).collect())
}

fn until_zero(name: &str) -> &str {
    name.split('\0').next().unwrap_or_default()
}

impl Entry {
    /// Large sizes and other names stand in extra fields.
    fn read_extra(&mut self, mut extra: &[u8], raw_name: &[u8]) -> Result<()> {
        while extra.len() >= 4 {
            let (kind, length) = (u16_at(extra, 0), u16_at(extra, 2) as usize);
            let field = extra.get(4..4 + length).ok_or_else(|| bad("Corrupt extra field"))?;
            extra = &extra[4 + length..];
            if kind == 1 {
                let mut numbers = field.chunks(8);
                let mut next = |what: &str| match numbers.next() {
                    Some(number) if number.len() == 8 => Ok(u64_at(number, 0)),
                    _ => Err(bad(&format!("Corrupt zip64 extra field. {what} not found."))),
                };
                if self.size == 0xffff_ffff || self.size == u64::MAX {
                    self.size = next("File size")?;
                }
                if self.packed_size == 0xffff_ffff {
                    self.packed_size = next("Compress size")?;
                }
                if self.offset == 0xffff_ffff {
                    self.offset = next("Header offset")? as i64;
                }
            } else if kind == 0x7075 {
                let wrong = || bad("Corrupt unicode path extra field (0x7075)");
                let (head, name) = field.split_at_checked(5).ok_or_else(wrong)?;
                if head[0] == 1 && u32_at(head, 1) == u64::from(crc32fast::hash(raw_name)) {
                    let name = until_zero(std::str::from_utf8(name).map_err(|_| wrong())?);
                    if !name.is_empty() {
                        self.name = name.to_string();
                    }
                }
            }
        }
        Ok(())
    }
}

impl<'a> Zip<'a> {
    pub fn open(data: &'a [u8]) -> Result<Self> {
        let (end, size, offset) = directory(data)?;
        let start = end as i64 - size as i64;
        // Something may stand before the file itself.
        let shift = start.wrapping_sub(offset as i64);
        if start < 0 {
            return Err(bad("Bad offset for central directory"));
        }
        let mut list = &data[start as usize..end];
        let mut entries = Vec::new();
        while !list.is_empty() {
            if list.len() < 46 {
                return Err(bad("Truncated central directory"));
            }
            if !list.starts_with(b"PK\x01\x02") {
                return Err(bad("Bad magic number for central directory"));
            }
            let [name, extra, comment] = [28, 30, 32].map(|at| u16_at(list, at) as usize);
            let part = |from: usize, length: usize| &list[from.min(list.len())..(from + length).min(list.len())];
            let raw_name = part(46, name);
            let flags = u16_at(list, 8) as u16;
            let listed_name = name_of(raw_name, flags)?;
            if list[6] > 63 {
                return Err(Error::Unusable("a later version of ZIP".into()));
            }
            let mut entry = Entry {
                name: until_zero(&listed_name).to_string(),
                listed_name,
                size: u32_at(list, 24),
                packed_size: u32_at(list, 20),
                method: u16_at(list, 10) as u16,
                flags,
                crc: u32_at(list, 16) as u32,
                offset: u32_at(list, 42) as i64,
                end: start,
            };
            entry.read_extra(part(46 + name, extra), raw_name)?;
            entry.offset = entry.offset.wrapping_add(shift);
            entries.push(entry);
            list = part(46 + name + extra + comment, usize::MAX / 2);
        }
        let mut order: Vec<usize> = (0..entries.len()).collect();
        order.sort_by_key(|i| entries[*i].offset);
        for pair in order.windows(2) {
            entries[pair[0]].end = entries[pair[1]].offset;
        }
        let by_name = entries.iter().enumerate().map(|(i, entry)| (entry.name.clone(), i)).collect();
        Ok(Self { data, entries, by_name, directory: start })
    }

    pub fn entry(&self, name: &str) -> Option<&Entry> {
        self.by_name.get(name).map(|i| &self.entries[*i])
    }

    pub fn has(&self, name: &str) -> bool {
        self.by_name.contains_key(name)
    }

    /// Where the bytes of an entry begin, and those that there are.
    pub(crate) fn packed(&self, entry: &Entry) -> Option<(usize, &'a [u8])> {
        let at = usize::try_from(entry.offset).ok()?;
        let header = self.data.get(at..at.checked_add(30)?).filter(|h| h.starts_with(b"PK\x03\x04"))?;
        let from = at + 30 + u16_at(header, 26) as usize + u16_at(header, 28) as usize;
        let end = from.checked_add(usize::try_from(entry.packed_size).ok()?)?;
        Some((from, self.data.get(from.min(self.data.len())..end.min(self.data.len()))?))
    }

    pub fn read(&self, name: &str) -> Result<Vec<u8>> {
        let entry = self.entry(name).ok_or_else(|| Error::Unusable(format!("There is no item named {name:?}")))?;
        self.read_entry(entry)
    }

    pub fn read_entry(&self, entry: &Entry) -> Result<Vec<u8>> {
        let name = &entry.name;
        let (start, packed) = self.packed(entry).ok_or_else(|| bad("Bad magic number for file header"))?;
        if entry.flags & 0x60 != 0 {
            return Err(Error::Unusable(format!("{name:?} is packed in an unusual way")));
        }
        let header = &self.data[entry.offset as usize..];
        let own = header.get(30..30 + u16_at(header, 26) as usize).ok_or_else(|| bad("Truncated file header"))?;
        let own = name_of(own, u16_at(header, 6) as u16)?;
        if own != entry.listed_name {
            return Err(bad(&format!("File name in directory {:?} and header {own:?} differ.", entry.listed_name)));
        }
        let is_overlapping = start as i64 + entry.packed_size as i64 > entry.end;
        if is_overlapping && entry.end != entry.offset {
            return Err(bad(&format!("Overlapped entries: {name:?} (possible zip bomb)")));
        }
        if entry.is_encrypted() {
            return Err(Error::Unusable(format!("File {name:?} is encrypted, password required for extraction")));
        }
        let mut out = Vec::new();
        match entry.method {
            0 => out.extend_from_slice(&packed[..packed.len().min(entry.size as usize)]),
            8 => {
                let read = DeflateDecoder::new(packed).take(entry.size).read_to_end(&mut out);
                // What ends too early shows in the sum.
                read.or_else(|e| if e.kind() == std::io::ErrorKind::UnexpectedEof { Ok(0) } else { Err(e) })
                    .map_err(|e| Error::Packing(format!("{name:?}: {e}")))?;
            }
            _ => return Err(Error::Unusable("That compression method is not supported".into())),
        }
        if crc32fast::hash(&out) != entry.crc {
            return Err(bad(&format!("Bad CRC-32 for file {name:?}")));
        }
        Ok(out)
    }
}

/// Writes a ZIP file.
pub struct Writer {
    out: Vec<u8>,
    list: Vec<u8>,
    count: u16,
    /// The time and the date of all files, as in DOS.
    time: [u16; 2],
}

impl Writer {
    /// Without a time the files are of the 1st of January 1980.
    pub fn new(time: Option<Time>) -> Self {
        let time = time.map_or([0, 0x21], |time| {
            let year = time.year.clamp(1980, 2107);
            // The 29th of February is not in every year.
            let is_leap = year % 4 == 0 && (year % 100 != 0 || year % 400 == 0);
            let day = if time.month == 2 && !is_leap { time.day.min(28) } else { time.day };
            let clock = (time.hour << 11) | (time.minute << 5) | (time.second / 2);
            [clock as u16, (((year - 1980) << 9) | (time.month << 5) | day) as u16]
        });
        Self { out: Vec::new(), list: Vec::new(), count: 0, time }
    }

    /// Adds a file, packed.
    pub fn add(&mut self, name: &str, data: &[u8]) {
        let mut encoder = DeflateEncoder::new(Vec::new(), Compression::default());
        let packed = encoder.write_all(data).and_then(|()| encoder.finish()).expect("memory takes all");
        self.put(name, data, &packed, 8);
    }

    /// Adds a file as it is.
    pub fn store(&mut self, name: &str, data: &[u8]) {
        self.put(name, data, data, 0);
    }

    fn put(&mut self, name: &str, data: &[u8], packed: &[u8], method: u16) {
        // Version 2.0, names in UTF-8.
        let mut head = [20, 0x800, method, self.time[0], self.time[1]].map(u16::to_le_bytes).concat();
        head.extend([crc32fast::hash(data), packed.len() as u32, data.len() as u32].map(u32::to_le_bytes).concat());
        head.extend([name.len() as u16, 0].map(u16::to_le_bytes).concat());
        // Made on Unix, as a plain file that its owner can write to.
        self.list.extend(b"PK\x01\x02\x14\x03");
        self.list.extend(&head);
        self.list.extend([0; 6]);
        self.list.extend([0o100_644 << 16, self.out.len() as u32].map(u32::to_le_bytes).concat());
        self.list.extend(name.as_bytes());
        self.out.extend(b"PK\x03\x04");
        self.out.extend(head);
        self.out.extend(name.as_bytes());
        self.out.extend(packed);
        self.count += 1;
    }

    pub fn finish(mut self) -> Vec<u8> {
        let sizes = [self.list.len() as u32, self.out.len() as u32];
        self.out.extend(self.list);
        self.out.extend(b"PK\x05\x06\0\0\0\0");
        self.out.extend([self.count, self.count].map(u16::to_le_bytes).concat());
        self.out.extend(sizes.map(u32::to_le_bytes).concat());
        self.out.extend([0, 0]);
        self.out
    }
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// A file with stored entries.
    pub fn stored(files: &[(&str, &[u8])]) -> Vec<u8> {
        let (mut out, mut list) = (Vec::new(), Vec::new());
        for (name, data) in files {
            let mut common = vec![20, 0, 0, 8, 0, 0, 0, 0, 0, 0];
            common.extend(crc32fast::hash(data).to_le_bytes());
            common.extend([data.len() as u32, data.len() as u32].iter().flat_map(|n| n.to_le_bytes()));
            common.extend((name.len() as u16).to_le_bytes());
            common.extend([0, 0]);
            list.extend(b"PK\x01\x02\x14\0");
            list.extend(&common);
            list.extend([0; 10]);
            list.extend((out.len() as u32).to_le_bytes());
            list.extend(name.as_bytes());
            out.extend(b"PK\x03\x04");
            out.extend(common);
            out.extend(name.as_bytes());
            out.extend(*data);
        }
        let count = (files.len() as u16).to_le_bytes();
        let start = out.len() as u32;
        out.extend(&list);
        out.extend(b"PK\x05\x06\0\0\0\0");
        out.extend([count, count].concat());
        out.extend((list.len() as u32).to_le_bytes());
        out.extend(start.to_le_bytes());
        out.extend([0, 0]);
        out
    }

    #[test]
    fn written_files() {
        let mut writer = Writer::new(Some(Time::from_unix(1_582_934_400)));
        writer.store("a/ü", b"one");
        writer.add("c", b"");
        let data = writer.finish();
        let zip = Zip::open(&data).unwrap();
        assert_eq!(zip.read("a/ü").unwrap(), b"one");
        assert_eq!(zip.read("c").unwrap(), b"");
    }

    #[test]
    fn stored_files() {
        let data = stored(&[("a/b", b"one"), ("c", b"two")]);
        let zip = Zip::open(&data).unwrap();
        assert_eq!(zip.read("a/b").unwrap(), b"one");
        assert_eq!(zip.read("c").unwrap(), b"two");
        assert!(zip.read("d").is_err());
        // With something before it.
        let data = [b"xyz", &data[..]].concat();
        assert_eq!(Zip::open(&data).unwrap().read("c").unwrap(), b"two");
    }

    #[test]
    fn mistakes() {
        let mut data = stored(&[("a", b"one")]);
        data[31] = b'O';
        assert_eq!(Zip::open(&data).unwrap().read("a").unwrap_err(), bad("Bad CRC-32 for file \"a\""));
        data[30] = b'b';
        assert!(Zip::open(&data).unwrap().read("a").is_err());
        assert!(Zip::open(b"PK").is_err());
    }
}

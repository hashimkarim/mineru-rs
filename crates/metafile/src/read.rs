//! Numbers and slices out of a file, checked against its end, and its records.

use crate::limits::MAX_RECORDS;
use crate::{Error, Result, malformed};

/// Little-endian numbers at any place in some bytes.
#[derive(Clone, Copy)]
pub struct Reader<'a>(pub &'a [u8]);

impl<'a> Reader<'a> {
    fn array<const N: usize>(&self, at: usize) -> Result<[u8; N]> {
        let bytes = self.0.get(at..).and_then(|rest| rest.first_chunk::<N>());
        bytes.copied().ok_or(Error::Malformed("a field goes past the end of its record"))
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }

    pub fn u8(&self, at: usize) -> Result<u8> {
        self.array::<1>(at).map(|[v]| v)
    }

    pub fn u16(&self, at: usize) -> Result<u16> {
        self.array(at).map(u16::from_le_bytes)
    }

    pub fn i16(&self, at: usize) -> Result<i16> {
        self.array(at).map(i16::from_le_bytes)
    }

    pub fn u32(&self, at: usize) -> Result<u32> {
        self.array(at).map(u32::from_le_bytes)
    }

    pub fn i32(&self, at: usize) -> Result<i32> {
        self.array(at).map(i32::from_le_bytes)
    }

    pub fn f32(&self, at: usize) -> Result<f64> {
        self.array(at).map(|bytes| f64::from(f32::from_le_bytes(bytes)))
    }

    /// The `u32` at `at` as a place or a length.
    pub fn size(&self, at: usize) -> Result<usize> {
        self.u32(at).map(|v| v as usize)
    }

    pub fn bytes(&self, at: usize, size: usize) -> Result<&'a [u8]> {
        let end = at.checked_add(size);
        end.and_then(|end| self.0.get(at..end)).ok_or(Error::Malformed("a field goes past the end of its record"))
    }

    pub fn part(&self, at: usize, size: usize) -> Result<Reader<'a>> {
        self.bytes(at, size).map(Reader)
    }

    /// How many bytes follow `at`.
    pub fn rest(&self, at: usize) -> Result<usize> {
        self.len().checked_sub(at).ok_or(Error::Malformed("a field goes past the end of its record"))
    }
}

/// One record of a drawing with its header.
pub struct Record<'a> {
    pub kind: u32,
    pub data: Reader<'a>,
}

/// The records from `at` to the one that ends the drawing. `size` reads the
/// kind and the length of the one at a place.
pub struct Records<'a> {
    data: Reader<'a>,
    at: usize,
    count: usize,
    is_emf: bool,
    is_done: bool,
}

impl<'a> Records<'a> {
    pub fn new(data: &'a [u8], start: usize, end: usize, is_emf: bool) -> Result<Self> {
        Ok(Self { data: Reader(data).part(0, end)?, at: start, count: 0, is_emf, is_done: false })
    }

    fn read(&mut self) -> Result<Record<'a>> {
        if self.at >= self.data.len() {
            return malformed("no record ends the drawing");
        }
        let smallest = if self.is_emf { 8 } else { 6 };
        let head = self.data.part(self.at, smallest)?;
        let (kind, size) =
            if self.is_emf { (head.u32(0)?, head.size(4)?) } else { (u32::from(head.u16(4)?), head.size(0)? * 2) };
        self.count += 1;
        if self.count > MAX_RECORDS {
            return Err(Error::Limit("too many records"));
        }
        if size < smallest || size > self.data.len() - self.at || self.is_emf && size % 4 != 0 {
            return malformed("a record has a wrong length");
        }
        let record = Record { kind, data: self.data.part(self.at, size)? };
        self.at += size;
        self.is_done = kind == if self.is_emf { 14 } else { 0 };
        Ok(record)
    }
}

impl<'a> Iterator for Records<'a> {
    type Item = Result<Record<'a>>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.is_done {
            return None;
        }
        let record = self.read();
        self.is_done |= record.is_err();
        Some(record)
    }
}

//! Reading numbers from a file's bytes, and rows of small pixels.

use crate::{Error, Result};

/// A place in the file. Reading past the end is an unknown file: Pillow
/// refuses files whose header is cut.
#[derive(Clone)]
pub struct Reader<'a> {
    pub data: &'a [u8],
    pub at: usize,
    pub is_big: bool,
}

impl<'a> Reader<'a> {
    pub fn little(data: &'a [u8]) -> Self {
        Reader { data, at: 0, is_big: false }
    }

    pub fn big(data: &'a [u8]) -> Self {
        Reader { data, at: 0, is_big: true }
    }

    pub fn take(&mut self, n: usize) -> Result<&'a [u8]> {
        let end = self.at.checked_add(n).ok_or(Error::Unknown)?;
        let out = self.data.get(self.at..end).ok_or(Error::Unknown)?;
        self.at = end;
        Ok(out)
    }

    fn number(&mut self, n: usize) -> Result<u64> {
        let bytes = self.take(n)?;
        let add = |sum: u64, b: &u8| sum << 8 | u64::from(*b);
        Ok(if self.is_big { bytes.iter().fold(0, add) } else { bytes.iter().rev().fold(0, add) })
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.number(1)? as u8)
    }

    pub fn u16(&mut self) -> Result<u16> {
        Ok(self.number(2)? as u16)
    }

    pub fn u32(&mut self) -> Result<u32> {
        Ok(self.number(4)? as u32)
    }

    pub fn u64(&mut self) -> Result<u64> {
        self.number(8)
    }
}

/// The `w` samples of `bits` bits in a row, highest bits first.
pub fn unpack(row: &[u8], bits: u32, w: usize) -> impl Iterator<Item = u8> + '_ {
    let mask = (0xffu32 >> (8 - bits)) as u8;
    (0..w).map(move |x| {
        let bit = x * bits as usize;
        row.get(bit / 8).map_or(0, |b| b >> (8 - bits as usize - bit % 8) & mask)
    })
}

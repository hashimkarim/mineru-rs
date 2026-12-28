//! What the files of Office before 2007 have in common: the port of `legacy/`.

pub mod art;

use std::cell::Cell;

use crate::{Error, Result};

/// How many records a file may have.
const MAX_RECORDS: u32 = 16_000_000;

pub fn bytes_at<const N: usize>(data: &[u8], at: usize) -> Option<[u8; N]> {
    data.get(at..)?.first_chunk().copied()
}

pub fn u16_at(data: &[u8], at: usize) -> Option<u16> {
    bytes_at(data, at).map(u16::from_le_bytes)
}

pub fn i16_at(data: &[u8], at: usize) -> Option<i16> {
    bytes_at(data, at).map(i16::from_le_bytes)
}

pub fn u32_at(data: &[u8], at: usize) -> Option<u32> {
    bytes_at(data, at).map(u32::from_le_bytes)
}

pub fn i32_at(data: &[u8], at: usize) -> Option<i32> {
    bytes_at(data, at).map(i32::from_le_bytes)
}

pub fn f64_at(data: &[u8], at: usize) -> Option<f64> {
    bytes_at(data, at).map(f64::from_le_bytes)
}

/// `size` bytes from a place that is given as a number of the file.
pub fn part(data: &[u8], at: usize, size: usize) -> Option<&[u8]> {
    data.get(at..at.checked_add(size)?)
}

pub fn limit<T>(what: impl Into<String>) -> Result<T> {
    Err(Error::Limit(what.into()))
}

/// Counts the records of a file.
#[derive(Default)]
pub struct Counter(Cell<u32>);

impl Counter {
    pub fn count(&self) -> Result<()> {
        self.add(1)
    }

    pub fn add(&self, more: usize) -> Result<()> {
        self.0.set(self.0.get().saturating_add(u32::try_from(more).unwrap_or(u32::MAX)));
        if self.0.get() > MAX_RECORDS {
            return limit(format!("a file has more than {MAX_RECORDS} records"));
        }
        Ok(())
    }
}

/// Text without characters that control something, and with plain line ends.
pub fn clean(text: &str) -> String {
    let text = text.replace("\r\n", "\n").replace('\r', "\n");
    let text = text.trim_end_matches('\0');
    text.chars().filter(|c| *c >= ' ' || matches!(c, '\t' | '\n')).collect()
}

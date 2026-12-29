//! Messages of several threads on one connection.

use std::io::{self, IoSlice, Read, Write};

/// A message: which question it belongs to, what it is, and its value.
#[derive(Debug, PartialEq)]
pub struct Frame {
    pub number: u32,
    pub kind: u8,
    pub value: Vec<u8>,
}

const HEAD: usize = 13;

pub fn send(to: &mut impl Write, number: u32, kind: u8, value: &[u8]) -> io::Result<()> {
    let mut head = [0; HEAD];
    head[..8].copy_from_slice(&(value.len() as u64).to_le_bytes());
    head[8..12].copy_from_slice(&number.to_le_bytes());
    head[12] = kind;
    // In one call, as most messages are small.
    let sent = to.write_vectored(&[IoSlice::new(&head), IoSlice::new(value)])?;
    if sent < HEAD {
        to.write_all(&head[sent..])?;
    }
    to.write_all(&value[sent.saturating_sub(HEAD)..])
}

/// The next message, or `None` at the end. `check` says whether one of some
/// length is taken.
pub fn receive(from: &mut impl Read, check: impl FnOnce(u64) -> io::Result<()>) -> io::Result<Option<Frame>> {
    let mut head = [0; HEAD];
    let mut there = 0;
    while there < HEAD {
        match from.read(&mut head[there..]) {
            Ok(0) if there == 0 => return Ok(None),
            Ok(0) => return Err(io::ErrorKind::UnexpectedEof.into()),
            Ok(count) => there += count,
            Err(e) if e.kind() == io::ErrorKind::Interrupted => {}
            Err(e) => return Err(e),
        }
    }
    let [length, number] = [0..8, 8..12].map(|part| {
        let mut bytes = [0; 8];
        bytes[..part.len()].copy_from_slice(&head[part]);
        u64::from_le_bytes(bytes)
    });
    check(length)?;
    // Room is only made for what comes.
    let mut value = Vec::with_capacity(length.min(64 << 20) as usize);
    if from.take(length).read_to_end(&mut value)? as u64 != length {
        return Err(io::ErrorKind::UnexpectedEof.into());
    }
    Ok(Some(Frame { number: number as u32, kind: head[12], value }))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn messages_come_back() {
        let mut line = Vec::new();
        send(&mut line, 7, 2, b"abc").unwrap();
        send(&mut line, 8, 0, b"").unwrap();
        let mut from = &line[..];
        assert_eq!(receive(&mut from, |_| Ok(())).unwrap(), Some(Frame { number: 7, kind: 2, value: b"abc".into() }));
        assert_eq!(receive(&mut from, |_| Ok(())).unwrap(), Some(Frame { number: 8, kind: 0, value: Vec::new() }));
        assert_eq!(receive(&mut from, |_| Ok(())).unwrap(), None);
        assert!(receive(&mut &line[..15], |_| Ok(())).is_err());
        assert!(receive(&mut &line[..], |length| if length > 2 { Err(io::Error::other("")) } else { Ok(()) }).is_err());
    }
}

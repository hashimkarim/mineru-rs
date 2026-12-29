//! Values as bytes, for the way between the processes of one program. Both
//! ends are the same build, so nothing says what a value is.

mod frame;

pub use frame::{Frame, receive, send};

use std::collections::BTreeSet;
use std::ffi::OsString;
use std::fmt;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, PoisonError};

use cores::Content;
use half::f16;
use imgops::Image;

/// The bytes are no such value.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Broken;

impl fmt::Display for Broken {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("another process sent something that is not understood")
    }
}

impl std::error::Error for Broken {}

pub type Result<T> = std::result::Result<T, Broken>;

/// What is left to read.
pub struct Bytes<'a>(&'a [u8]);

impl<'a> Bytes<'a> {
    pub fn take(&mut self, count: usize) -> Result<&'a [u8]> {
        let (taken, rest) = self.0.split_at_checked(count).ok_or(Broken)?;
        self.0 = rest;
        Ok(taken)
    }

    pub fn get<T: Wire>(&mut self) -> Result<T> {
        T::get(self)
    }
}

pub trait Wire: Sized {
    fn put(&self, out: &mut Vec<u8>);
    fn get(from: &mut Bytes) -> Result<Self>;

    /// Several one after the other, which some types can do at once.
    fn put_all(items: &[Self], out: &mut Vec<u8>) {
        items.iter().for_each(|item| item.put(out));
    }

    fn get_all(count: usize, from: &mut Bytes) -> Result<Vec<Self>> {
        (0..count).map(|_| Self::get(from)).collect()
    }
}

pub fn bytes_of(value: &impl Wire) -> Vec<u8> {
    let mut out = Vec::new();
    value.put(&mut out);
    out
}

/// Reads a value that takes all of the bytes.
pub fn value_of<T: Wire>(bytes: &[u8]) -> Result<T> {
    read(bytes, T::get)
}

/// The same for what `get` reads.
pub fn read<T>(bytes: &[u8], get: impl FnOnce(&mut Bytes) -> Result<T>) -> Result<T> {
    let mut from = Bytes(bytes);
    let out = get(&mut from)?;
    if from.0.is_empty() { Ok(out) } else { Err(Broken) }
}

/// The names of formats and the like are part of the program. There are few,
/// so those that come from the other process are kept for good.
pub fn known(name: &str) -> &'static str {
    static NAMES: Mutex<BTreeSet<&'static str>> = Mutex::new(BTreeSet::new());
    let mut names = NAMES.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(name) = names.get(name) {
        return name;
    }
    let name: &'static str = String::from(name).leak();
    names.insert(name);
    name
}

/// Numbers, which are written with their lowest byte first.
macro_rules! numbers {
    ($($kind:ty: $size:literal,)*) => {$(
        impl Wire for $kind {
            fn put(&self, out: &mut Vec<u8>) {
                out.extend_from_slice(&self.to_le_bytes());
            }

            fn get(from: &mut Bytes) -> Result<Self> {
                Ok(Self::from_le_bytes(from.take($size)?.try_into().map_err(|_| Broken)?))
            }

            fn put_all(items: &[Self], out: &mut Vec<u8>) {
                out.reserve(items.len() * $size);
                items.iter().for_each(|item| out.extend_from_slice(&item.to_le_bytes()));
            }

            fn get_all(count: usize, from: &mut Bytes) -> Result<Vec<Self>> {
                let bytes = from.take(count.checked_mul($size).ok_or(Broken)?)?;
                Ok(bytes.as_chunks::<$size>().0.iter().map(|b| Self::from_le_bytes(*b)).collect())
            }
        }
    )*};
}

numbers! { u32: 4, i32: 4, u64: 8, i64: 8, f16: 2, f32: 4, f64: 8, }

impl Wire for u8 {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(*self);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(from.take(1)?[0])
    }

    fn put_all(items: &[Self], out: &mut Vec<u8>) {
        out.extend_from_slice(items);
    }

    fn get_all(count: usize, from: &mut Bytes) -> Result<Vec<Self>> {
        Ok(from.take(count)?.to_vec())
    }
}

impl Wire for usize {
    fn put(&self, out: &mut Vec<u8>) {
        (*self as u64).put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        usize::try_from(from.get::<u64>()?).map_err(|_| Broken)
    }
}

impl Wire for bool {
    fn put(&self, out: &mut Vec<u8>) {
        out.push(u8::from(*self));
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(from.get::<u8>()? != 0)
    }
}

impl Wire for () {
    fn put(&self, _: &mut Vec<u8>) {}

    fn get(_: &mut Bytes) -> Result<Self> {
        Ok(())
    }
}

impl Wire for String {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend_from_slice(self.as_bytes());
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        String::from_utf8(from.get()?).map_err(|_| Broken)
    }
}

impl Wire for &'static str {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend_from_slice(self.as_bytes());
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(known(&from.get::<String>()?))
    }
}

impl<T: Wire> Wire for Vec<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        T::put_all(self, out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let count = from.get()?;
        T::get_all(count, from)
    }
}

impl Wire for Arc<[u8]> {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend_from_slice(self);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let count = from.get()?;
        Ok(from.take(count)?.into())
    }
}

impl Wire for Content {
    fn put(&self, out: &mut Vec<u8>) {
        self.len().put(out);
        out.extend_from_slice(self);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(Self::Bytes(from.get()?))
    }
}

/// Names of files are bytes, and not always text.
#[cfg(unix)]
impl Wire for PathBuf {
    fn put(&self, out: &mut Vec<u8>) {
        let name = std::os::unix::ffi::OsStrExt::as_bytes(self.as_os_str());
        name.len().put(out);
        out.extend_from_slice(name);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let name: OsString = std::os::unix::ffi::OsStringExt::from_vec(from.get()?);
        Ok(name.into())
    }
}

/// On Windows they are pairs of bytes, which are not always text either.
#[cfg(windows)]
impl Wire for PathBuf {
    fn put(&self, out: &mut Vec<u8>) {
        let name = std::os::windows::ffi::OsStrExt::encode_wide(self.as_os_str());
        name.flat_map(u16::to_le_bytes).collect::<Vec<u8>>().put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let name: Vec<u8> = from.get()?;
        let (pairs, rest) = name.as_chunks();
        let name: Vec<u16> = pairs.iter().map(|pair| u16::from_le_bytes(*pair)).collect();
        let name: OsString = std::os::windows::ffi::OsStringExt::from_wide(&name);
        if rest.is_empty() { Ok(name.into()) } else { Err(Broken) }
    }
}

impl<T: Wire> Wire for Option<T> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_some().put(out);
        if let Some(value) = self {
            value.put(out);
        }
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(if from.get()? { Some(from.get()?) } else { None })
    }
}

impl<T: Wire, E: Wire> Wire for std::result::Result<T, E> {
    fn put(&self, out: &mut Vec<u8>) {
        self.is_ok().put(out);
        match self {
            Ok(value) => value.put(out),
            Err(why) => why.put(out),
        }
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(if from.get()? { Ok(from.get()?) } else { Err(from.get()?) })
    }
}

impl<T: Wire> Wire for Box<T> {
    fn put(&self, out: &mut Vec<u8>) {
        (**self).put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok(Box::new(from.get()?))
    }
}

impl<T: Wire, const N: usize> Wire for [T; N] {
    fn put(&self, out: &mut Vec<u8>) {
        T::put_all(self, out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        T::get_all(N, from)?.try_into().map_err(|_| Broken)
    }
}

impl<A: Wire, B: Wire> Wire for (A, B) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok((from.get()?, from.get()?))
    }
}

impl<A: Wire, B: Wire, C: Wire> Wire for (A, B, C) {
    fn put(&self, out: &mut Vec<u8>) {
        self.0.put(out);
        self.1.put(out);
        self.2.put(out);
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        Ok((from.get()?, from.get()?, from.get()?))
    }
}

impl Wire for Image<[u8; 3]> {
    fn put(&self, out: &mut Vec<u8>) {
        (self.w, self.h).put(out);
        out.extend_from_slice(self.data.as_flattened());
    }

    fn get(from: &mut Bytes) -> Result<Self> {
        let (w, h): (usize, usize) = from.get()?;
        let size = w.checked_mul(h).and_then(|n| n.checked_mul(3)).ok_or(Broken)?;
        Ok(Image::from_vec(w, h, from.take(size)?.as_chunks().0.to_vec()))
    }
}

/// `Wire` for a struct: all its fields in a row.
#[macro_export]
macro_rules! record {
    ($($kind:ident { $($field:ident),* $(,)? })*) => {$(
        impl $crate::Wire for $kind {
            fn put(&self, out: &mut Vec<u8>) {
                // Without `..`, so that a new field cannot be forgotten.
                let Self { $($field),* } = self;
                $($crate::Wire::put($field, out);)*
            }

            fn get(from: &mut $crate::Bytes) -> $crate::Result<Self> {
                $(let $field = from.get()?;)*
                Ok(Self { $($field),* })
            }
        }
    )*};
}

/// `Wire` for an enum whose variants hold nothing.
#[macro_export]
macro_rules! choice {
    ($($kind:ident { $($name:ident),* $(,)? })*) => {$(
        impl $crate::Wire for $kind {
            fn put(&self, out: &mut Vec<u8>) {
                // The match makes sure that no variant is forgotten.
                let all = [$(Self::$name),*];
                match self { $(Self::$name => {})* }
                let same = |kind: &Self| std::mem::discriminant(kind) == std::mem::discriminant(self);
                out.push(all.iter().position(same).unwrap_or_default() as u8);
            }

            fn get(from: &mut $crate::Bytes) -> $crate::Result<Self> {
                let at: u8 = from.get()?;
                [$(Self::$name),*].into_iter().nth(at.into()).ok_or($crate::Broken)
            }
        }
    )*};
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, PartialEq)]
    struct Thing {
        name: String,
        numbers: Vec<f64>,
        kind: Kind,
        more: Option<Box<Thing>>,
    }

    #[derive(Debug, PartialEq)]
    enum Kind {
        One,
        Two,
    }

    record! { Thing { name, numbers, kind, more } }
    choice! { Kind { One, Two } }

    #[test]
    fn values_come_back() {
        let inner = Thing { name: "ä".into(), numbers: vec![], kind: Kind::Two, more: None };
        let thing =
            Thing { name: String::new(), numbers: vec![0.1, -0.0, 1e300], kind: Kind::One, more: Some(inner.into()) };
        let bytes = bytes_of(&thing);
        assert_eq!(value_of::<Thing>(&bytes).unwrap(), thing);
        assert_eq!(value_of::<Thing>(&bytes[1..]), Err(Broken));
        assert_eq!(value_of::<Thing>(&bytes[..bytes.len() - 1]), Err(Broken));
        let image = Image::from_vec(2, 1, vec![[1, 2, 3], [4, 5, 6]]);
        assert_eq!(value_of::<Image<[u8; 3]>>(&bytes_of(&image)).unwrap().data, image.data);
    }

    #[test]
    fn names_of_files_come_back() {
        let mut names = vec![PathBuf::from("a b/ä𝒳")];
        #[cfg(unix)]
        names.push(<OsString as std::os::unix::ffi::OsStringExt>::from_vec(vec![b'/', 0xff, b'a']).into());
        #[cfg(windows)]
        names.push(<OsString as std::os::windows::ffi::OsStringExt>::from_wide(&[0x43, 0x3a, 0xd800, 0x61]).into());
        for name in names {
            assert_eq!(value_of::<PathBuf>(&bytes_of(&name)).unwrap(), name);
        }
    }

    #[test]
    fn a_wrong_length_takes_no_memory() {
        assert_eq!(value_of::<Vec<u64>>(&u64::MAX.to_le_bytes()), Err(Broken));
        assert_eq!(value_of::<Vec<String>>(&u64::MAX.to_le_bytes()), Err(Broken));
    }
}

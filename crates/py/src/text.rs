//! Python's `str`: immutable, indexed by code point, with its hash and a
//! wide copy kept once they are needed.

use std::cell::{Cell, OnceCell};
use std::ops::Deref;
use std::rc::Rc;

struct Data {
    text: Box<str>,
    ascii: bool,
    hash: Cell<Option<i64>>,
    wide: OnceCell<Box<[char]>>,
}

#[derive(Clone)]
pub struct Str(Rc<Data>);

/// Python strings can hold lone surrogates and Rust's cannot, so those are
/// kept as the last 2048 private characters, which no file uses.
const SURROGATES: u32 = 0x10F800;

/// `ord`
pub fn code(c: char) -> u32 {
    match c as u32 {
        c @ SURROGATES.. => c - SURROGATES + 0xD800,
        c => c,
    }
}

/// `chr`
pub fn chr(code: u32) -> Option<char> {
    match code {
        0xD800..=0xDFFF => char::from_u32(code - 0xD800 + SURROGATES),
        _ => char::from_u32(code),
    }
}

pub fn is_surrogate(c: char) -> bool {
    c as u32 >= SURROGATES
}

thread_local! {
    static SINGLE: [Str; 128] = std::array::from_fn(|i| Str::make((i as u8 as char).to_string().into(), true));
    static EMPTY: Str = Str::make("".into(), true);
}

impl Str {
    fn make(text: Box<str>, ascii: bool) -> Str {
        Str(Rc::new(Data { text, ascii, hash: Cell::new(None), wide: OnceCell::new() }))
    }

    pub fn new(text: impl Into<Box<str>>) -> Str {
        let text = text.into();
        match text.as_bytes() {
            [] => EMPTY.with(Str::clone),
            [b @ 0..128] => SINGLE.with(|s| s[*b as usize].clone()),
            bytes => {
                let ascii = bytes.is_ascii();
                Str::make(text, ascii)
            }
        }
    }

    pub fn from_char(c: char) -> Str {
        if c.is_ascii() { SINGLE.with(|s| s[c as usize].clone()) } else { Str::make(c.to_string().into(), false) }
    }

    pub fn is_ascii(&self) -> bool {
        self.0.ascii
    }

    /// The characters of a string that is not ASCII.
    pub fn wide(&self) -> &[char] {
        self.0.wide.get_or_init(|| self.0.text.chars().collect())
    }

    /// `len(s)`
    pub fn count(&self) -> usize {
        if self.0.ascii { self.0.text.len() } else { self.wide().len() }
    }

    pub fn char_at(&self, i: usize) -> Option<char> {
        if self.0.ascii { self.0.text.as_bytes().get(i).map(|b| *b as char) } else { self.wide().get(i).copied() }
    }

    /// `s[from:to]` with bounds that are already in range.
    pub fn sub(&self, from: usize, to: usize) -> Str {
        if from >= to {
            Str::new("")
        } else if from == 0 && to >= self.count() {
            self.clone()
        } else if self.0.ascii {
            Str::new(&self.0.text[from..to])
        } else {
            Str::new(self.wide()[from..to].iter().collect::<String>())
        }
    }

    /// The code point index of a byte offset.
    pub fn index_of_byte(&self, byte: usize) -> usize {
        if self.0.ascii { byte } else { self.0.text[..byte].chars().count() }
    }

    /// The byte offset of a code point index.
    pub fn byte_of_index(&self, index: usize) -> usize {
        if self.0.ascii {
            index.min(self.0.text.len())
        } else {
            self.0.text.char_indices().nth(index).map_or(self.0.text.len(), |(b, _)| b)
        }
    }

    pub fn hash(&self) -> i64 {
        if let Some(h) = self.0.hash.get() {
            return h;
        }
        let h = crate::hash::text(&self.0.text, self.0.ascii);
        self.0.hash.set(Some(h));
        h
    }

    pub fn same(&self, other: &Str) -> bool {
        Rc::ptr_eq(&self.0, &other.0)
    }

    pub fn address(&self) -> usize {
        Rc::as_ptr(&self.0) as usize
    }
}

impl Deref for Str {
    type Target = str;
    #[inline(always)]
    fn deref(&self) -> &str {
        &self.0.text
    }
}

impl PartialEq for Str {
    fn eq(&self, other: &Str) -> bool {
        self.same(other) || self.0.text == other.0.text
    }
}

impl std::fmt::Display for Str {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.pad(self)
    }
}

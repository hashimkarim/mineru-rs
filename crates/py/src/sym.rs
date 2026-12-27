//! Names of attributes, methods and keywords as numbers. Those that the
//! translated code uses are constants; others get a number when they appear.

use crate::Str;
use crate::names::NAMES;
use std::cell::RefCell;
use std::collections::HashMap;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, PartialOrd, Ord)]
pub struct Sym(pub u32);

/// Numbers that are already spread well enough.
#[derive(Default)]
pub struct SymHasher(u64);

impl Hasher for SymHasher {
    fn finish(&self) -> u64 {
        self.0
    }
    fn write(&mut self, bytes: &[u8]) {
        for b in bytes {
            self.0 = self.0.rotate_left(8) ^ *b as u64;
        }
    }
    fn write_u32(&mut self, n: u32) {
        self.0 = (n as u64).wrapping_mul(0x9E3779B97F4A7C15);
    }
    fn write_u64(&mut self, n: u64) {
        self.0 = n.wrapping_mul(0x9E3779B97F4A7C15);
    }
    fn write_usize(&mut self, n: usize) {
        self.write_u64(n as u64);
    }
}

pub type SymMap<V> = HashMap<Sym, V, BuildHasherDefault<SymHasher>>;

struct Table {
    by_name: HashMap<Str2, Sym>,
    names: Vec<Str>,
}

#[derive(PartialEq, Eq, Hash)]
struct Str2(Box<str>);

impl std::borrow::Borrow<str> for Str2 {
    fn borrow(&self) -> &str {
        &self.0
    }
}

thread_local! {
    static TABLE: RefCell<Table> = RefCell::new(Table {
        by_name: NAMES.iter().enumerate().map(|(i, n)| (Str2((*n).into()), Sym(i as u32))).collect(),
        names: NAMES.iter().map(|n| Str::new(*n)).collect(),
    });
}

impl Sym {
    pub fn new(name: &str) -> Sym {
        TABLE.with_borrow_mut(|t| {
            if let Some(s) = t.by_name.get(name) {
                return *s;
            }
            let sym = Sym(t.names.len() as u32);
            t.names.push(Str::new(name));
            t.by_name.insert(Str2(name.into()), sym);
            sym
        })
    }

    pub fn name(self) -> Str {
        TABLE.with_borrow(|t| t.names[self.0 as usize].clone())
    }
}

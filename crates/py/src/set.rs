//! CPython's set: the same table, probing and growth, because programs see
//! the order in which it iterates.

use crate::{R, Val, eq, hash_of};

#[derive(Clone)]
enum Slot {
    Empty,
    Dummy,
    Full(i64, Val),
}

#[derive(Clone)]
pub struct Set {
    table: Vec<Slot>,
    fill: usize,
    used: usize,
    /// Where `pop` looks next.
    finger: usize,
}

const PROBES: usize = 9;

impl Default for Set {
    fn default() -> Set {
        Set { table: vec![Slot::Empty; 8], fill: 0, used: 0, finger: 0 }
    }
}

impl Set {
    pub fn new() -> Set {
        Set::default()
    }

    pub fn len(&self) -> usize {
        self.used
    }

    pub fn is_empty(&self) -> bool {
        self.used == 0
    }

    pub fn mask(&self) -> usize {
        self.table.len() - 1
    }

    pub fn fill(&self) -> usize {
        self.fill
    }

    pub fn iter(&self) -> impl Iterator<Item = &Val> {
        self.entries().map(|(_, v)| v)
    }

    pub fn entries(&self) -> impl Iterator<Item = (i64, &Val)> {
        self.table.iter().filter_map(|s| if let Slot::Full(h, v) = s { Some((*h, v)) } else { None })
    }

    /// The first entry at or after a position of the table, and its position.
    pub fn at_or_after(&self, from: usize) -> Option<(usize, Val)> {
        (from..self.table.len())
            .find_map(|i| if let Slot::Full(_, v) = &self.table[i] { Some((i, v.clone())) } else { None })
    }

    /// The position of a key, or of the empty slot where it would go.
    fn find(&self, hash: i64, key: &Val) -> R<(usize, bool)> {
        let mask = self.mask();
        let mut perturb = hash as u64 as usize;
        let mut i = perturb & mask;
        // A new key goes to the last deleted entry on the way, if there is one.
        let mut free = None;
        loop {
            let last = if i + PROBES <= mask { i + PROBES } else { i };
            for at in i..=last {
                match &self.table[at] {
                    Slot::Empty => return Ok((free.unwrap_or(at), false)),
                    Slot::Dummy => free = Some(at),
                    Slot::Full(h, v) if *h == hash && (v.is(key) || eq(v, key)?) => return Ok((at, true)),
                    _ => {}
                }
            }
            perturb >>= 5;
            i = i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb) & mask;
        }
    }

    pub fn add_hashed(&mut self, hash: i64, key: Val) -> R<bool> {
        let (at, found) = self.find(hash, &key)?;
        if found {
            return Ok(false);
        }
        self.used += 1;
        if matches!(std::mem::replace(&mut self.table[at], Slot::Full(hash, key)), Slot::Dummy) {
            return Ok(true);
        }
        self.fill += 1;
        if self.fill * 5 >= self.mask() * 3 {
            self.resize(if self.used > 50000 { self.used * 2 } else { self.used * 4 });
        }
        Ok(true)
    }

    pub fn add(&mut self, key: Val) -> R<bool> {
        self.add_hashed(hash_of(&key)?, key)
    }

    pub fn contains_hashed(&self, hash: i64, key: &Val) -> R<bool> {
        Ok(self.used > 0 && self.find(hash, key)?.1)
    }

    pub fn contains(&self, key: &Val) -> R<bool> {
        self.contains_hashed(hash_of(key)?, key)
    }

    pub fn remove(&mut self, key: &Val) -> R<bool> {
        self.remove_hashed(hash_of(key)?, key)
    }

    pub fn remove_hashed(&mut self, hash: i64, key: &Val) -> R<bool> {
        let (at, found) = self.find(hash, key)?;
        if found {
            self.table[at] = Slot::Dummy;
            self.used -= 1;
        }
        Ok(found)
    }

    pub fn pop(&mut self) -> Option<Val> {
        if self.used == 0 {
            return None;
        }
        let mask = self.mask();
        let mut at = self.finger & mask;
        while !matches!(self.table[at], Slot::Full(..)) {
            at = if at + 1 > mask { 0 } else { at + 1 };
        }
        self.finger = at + 1;
        self.used -= 1;
        match std::mem::replace(&mut self.table[at], Slot::Dummy) {
            Slot::Full(_, v) => Some(v),
            _ => None,
        }
    }

    fn insert_clean(&mut self, hash: i64, key: Val) {
        let mask = self.mask();
        let mut perturb = hash as u64 as usize;
        let mut i = perturb & mask;
        loop {
            let last = if i + PROBES <= mask { i + PROBES } else { i };
            if let Some(at) = (i..=last).find(|&at| matches!(self.table[at], Slot::Empty)) {
                self.table[at] = Slot::Full(hash, key);
                return;
            }
            perturb >>= 5;
            i = i.wrapping_mul(5).wrapping_add(1).wrapping_add(perturb) & mask;
        }
    }

    fn resize(&mut self, least: usize) {
        let mut size = 8;
        while size <= least {
            size <<= 1;
        }
        let old = std::mem::replace(&mut self.table, vec![Slot::Empty; size]);
        for slot in old {
            if let Slot::Full(h, v) = slot {
                self.insert_clean(h, v);
            }
        }
        self.fill = self.used;
    }

    /// `self |= other` for another set.
    pub fn merge(&mut self, other: &Set) -> R<()> {
        if other.used == 0 {
            return Ok(());
        }
        if (self.fill + other.used) * 5 >= self.mask() * 3 {
            self.resize((self.used + other.used) * 2);
        }
        if self.fill == 0 && self.mask() == other.mask() && other.fill == other.used {
            self.table = other.table.clone();
            (self.fill, self.used) = (other.fill, other.used);
        } else if self.fill == 0 {
            for (h, v) in other.entries() {
                self.insert_clean(h, v.clone());
            }
            (self.fill, self.used) = (other.used, other.used);
        } else {
            for (h, v) in other.entries() {
                self.add_hashed(h, v.clone())?;
            }
        }
        Ok(())
    }

    /// `set(other)` or `other.copy()`
    pub fn copy(&self) -> R<Set> {
        let mut out = Set::new();
        out.merge(self)?;
        Ok(out)
    }

    pub fn from_vals(items: impl IntoIterator<Item = Val>) -> R<Set> {
        let mut out = Set::new();
        for v in items {
            out.add(v)?;
        }
        Ok(out)
    }

    /// `self & other`: iterates over the smaller one.
    pub fn intersection(&self, other: &Set) -> R<Set> {
        let (walk, probe) = if other.used > self.used { (self, other) } else { (other, self) };
        let mut out = Set::new();
        for (h, v) in walk.entries() {
            if probe.contains_hashed(h, v)? {
                out.add_hashed(h, v.clone())?;
            }
        }
        Ok(out)
    }

    /// `self - other`: copies and removes if `other` is much smaller.
    pub fn difference(&self, other: &Set) -> R<Set> {
        if self.used >> 2 > other.used {
            let mut out = self.copy()?;
            for (h, v) in other.entries() {
                out.remove_hashed(h, v)?;
            }
            return Ok(out);
        }
        let mut out = Set::new();
        for (h, v) in self.entries() {
            if !other.contains_hashed(h, v)? {
                out.add_hashed(h, v.clone())?;
            }
        }
        Ok(out)
    }

    /// `self -= other`
    pub fn difference_update(&mut self, other: &Set) -> R<()> {
        for (h, v) in other.entries() {
            self.remove_hashed(h, v)?;
        }
        self.after_difference_update();
        Ok(())
    }

    /// CPython rebuilds a table in which many dummies are left.
    pub fn after_difference_update(&mut self) {
        if (self.fill - self.used) * 5 >= self.mask() {
            self.resize(if self.used > 50000 { self.used * 2 } else { self.used * 4 });
        }
    }

    /// `self ^ other`: starts from a copy of `other`, as CPython does.
    pub fn symmetric_difference(&self, other: &Set) -> R<Set> {
        let mut out = other.copy()?;
        for (h, v) in self.entries() {
            if !out.remove_hashed(h, v)? {
                out.add_hashed(h, v.clone())?;
            }
        }
        Ok(out)
    }

    pub fn is_subset(&self, other: &Set) -> R<bool> {
        if self.used > other.used {
            return Ok(false);
        }
        for (h, v) in self.entries() {
            if !other.contains_hashed(h, v)? {
                return Ok(false);
            }
        }
        Ok(true)
    }

    pub fn is_disjoint(&self, other: &Set) -> R<bool> {
        let (walk, probe) = if other.used > self.used { (self, other) } else { (other, self) };
        for (h, v) in walk.entries() {
            if probe.contains_hashed(h, v)? {
                return Ok(false);
            }
        }
        Ok(true)
    }
}

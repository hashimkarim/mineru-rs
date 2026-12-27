//! A dict that keeps the order of insertion.

use crate::{R, Val, eq, hash_of};
use hashbrown::HashTable;

pub struct Entry {
    pub hash: i64,
    pub key: Val,
    pub value: Val,
}

/// Entries in order, with holes where one was removed, and an index by hash.
#[derive(Default)]
pub struct Dict {
    entries: Vec<Option<Entry>>,
    index: HashTable<usize>,
}

fn mix(hash: i64) -> u64 {
    (hash as u64).wrapping_mul(0x9E3779B97F4A7C15).rotate_left(26)
}

impl Dict {
    pub fn new() -> Dict {
        Dict::default()
    }

    pub fn with_capacity(n: usize) -> Dict {
        Dict { entries: Vec::with_capacity(n), index: HashTable::with_capacity(n) }
    }

    pub fn len(&self) -> usize {
        self.index.len()
    }

    pub fn is_empty(&self) -> bool {
        self.index.is_empty()
    }

    pub fn iter(&self) -> impl DoubleEndedIterator<Item = &Entry> {
        self.entries.iter().flatten()
    }

    pub fn keys(&self) -> impl DoubleEndedIterator<Item = &Val> {
        self.iter().map(|e| &e.key)
    }

    pub fn values(&self) -> impl DoubleEndedIterator<Item = &Val> {
        self.iter().map(|e| &e.value)
    }

    /// The first entry at or after a position, for iterators.
    pub fn at_or_after(&self, from: usize) -> Option<(usize, &Entry)> {
        (from..self.entries.len()).find_map(|i| self.entries[i].as_ref().map(|e| (i, e)))
    }

    pub fn find(&self, hash: i64, key: &Val) -> R<Option<usize>> {
        let mut failure = None;
        let found = self.index.find(mix(hash), |&i| {
            let Some(e) = &self.entries[i] else { return false };
            e.hash == hash
                && (e.key.is(key)
                    || eq(&e.key, key).unwrap_or_else(|x| {
                        failure = Some(x);
                        true
                    }))
        });
        let found = found.copied();
        match failure {
            Some(x) => Err(x),
            None => Ok(found),
        }
    }

    pub fn get(&self, key: &Val) -> R<Option<&Val>> {
        if self.is_empty() {
            hash_of(key)?;
            return Ok(None);
        }
        Ok(self.find(hash_of(key)?, key)?.and_then(|i| self.entries[i].as_ref()).map(|e| &e.value))
    }

    /// For keys known to be text: neither hashing nor comparing can fail.
    pub fn get_str(&self, key: &str) -> Option<&Val> {
        self.get(&Val::from(key)).ok().flatten()
    }

    pub fn contains(&self, key: &Val) -> R<bool> {
        Ok(self.get(key)?.is_some())
    }

    pub fn insert(&mut self, key: Val, value: Val) -> R<Option<Val>> {
        let hash = hash_of(&key)?;
        if let Some(i) = self.find(hash, &key)? {
            let e = self.entries[i].as_mut().expect("the index has only live entries");
            return Ok(Some(std::mem::replace(&mut e.value, value)));
        }
        if self.entries.len() > 32 && self.entries.len() > 2 * self.index.len() {
            self.compact();
        }
        let at = self.entries.len();
        self.entries.push(Some(Entry { hash, key, value }));
        let entries = &self.entries;
        self.index.insert_unique(mix(hash), at, |&i| mix(entries[i].as_ref().map_or(0, |e| e.hash)));
        Ok(None)
    }

    pub fn remove(&mut self, key: &Val) -> R<Option<Entry>> {
        let hash = hash_of(key)?;
        let Some(at) = self.find(hash, key)? else { return Ok(None) };
        Ok(self.remove_at(at))
    }

    fn remove_at(&mut self, at: usize) -> Option<Entry> {
        let entry = self.entries[at].take()?;
        if let Ok(slot) = self.index.find_entry(mix(entry.hash), |&i| i == at) {
            slot.remove();
        }
        while let Some(None) = self.entries.last() {
            self.entries.pop();
        }
        Some(entry)
    }

    pub fn pop_last(&mut self) -> Option<Entry> {
        let at = self.entries.iter().rposition(Option::is_some)?;
        self.remove_at(at)
    }

    pub fn pop_first(&mut self) -> Option<Entry> {
        let at = self.entries.iter().position(Option::is_some)?;
        let entry = self.remove_at(at);
        // Queues are emptied from the front: do not walk over the holes again.
        if at > 32 && at * 2 > self.entries.len() {
            self.compact();
        }
        entry
    }

    pub fn move_to_end(&mut self, key: &Val, last: bool) -> R<bool> {
        let Some(entry) = self.remove(key)? else { return Ok(false) };
        if last {
            self.insert(entry.key, entry.value)?;
        } else {
            self.entries.insert(0, Some(entry));
            self.compact();
        }
        Ok(true)
    }

    fn compact(&mut self) {
        self.entries.retain(Option::is_some);
        self.index.clear();
        let entries = &self.entries;
        for (i, e) in entries.iter().enumerate() {
            let hash = |i: &usize| mix(entries[*i].as_ref().map_or(0, |e| e.hash));
            self.index.insert_unique(mix(e.as_ref().map_or(0, |e| e.hash)), i, hash);
        }
    }

    pub fn clear(&mut self) {
        self.entries.clear();
        self.index.clear();
    }

    pub fn copy(&self) -> Dict {
        let mut out = Dict::with_capacity(self.len());
        out.entries =
            self.iter().map(|e| Some(Entry { hash: e.hash, key: e.key.clone(), value: e.value.clone() })).collect();
        out.compact();
        out
    }
}

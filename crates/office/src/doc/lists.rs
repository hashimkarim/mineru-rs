//! Lists and how their items are counted.

use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use super::front::{Front, Part};
use crate::Result;
use crate::legacy::{Counter, part, u16_at, u32_at};
use crate::markers::Marker;

pub const LEVELS: usize = 9;

/// A part of the label of an item: the number of a level, or text.
#[derive(Clone)]
enum Token {
    Level(usize),
    Text(String),
}

#[derive(Clone)]
struct Level {
    marker: Marker,
    start: u32,
    /// It begins again after items of the levels before this one.
    restart: Option<u8>,
    label: Vec<Token>,
}

const BULLET: Level = Level { marker: Marker::Bullet, start: 1, restart: None, label: Vec::new() };

type Levels = [Level; LEVELS];

/// A list as paragraphs name it.
struct Definition {
    id: u32,
    levels: Levels,
    /// Where the levels begin that are counted on their own.
    starts: [Option<u32>; LEVELS],
}

#[derive(Default)]
pub struct Lists {
    definitions: HashMap<u16, Rc<Definition>>,
    /// The last number of each level, by list.
    counts: HashMap<u32, [Option<u32>; LEVELS]>,
    used: HashSet<(u16, usize)>,
}

/// What makes a paragraph an item.
#[derive(Clone)]
pub struct Item {
    pub list: u32,
    pub level: usize,
    pub is_ordered: bool,
    pub start: i64,
    pub label: Option<String>,
}

fn level(data: &[u8], at: usize) -> Option<(Level, usize)> {
    let header = part(data, at, 28)?;
    let marker = Marker::numbered(header[4].into()).unwrap_or(Marker::Decimal);
    let at = at + 28 + usize::from(header[24]) + usize::from(header[25]);
    let text = part(data, at + 2, usize::from(u16_at(data, at)?) * 2)?;
    let mut label = Vec::new();
    if marker.is_ordered() {
        let units = text.as_chunks().0.iter().map(|unit| u16::from_le_bytes(*unit));
        for (i, unit) in units.enumerate() {
            if unit <= 8 && header[6..15].iter().any(|place| *place != 0 && usize::from(*place) == i + 1) {
                label.push(Token::Level(unit.into()));
            } else if let Some(c) = char::from_u32(unit.into()).filter(|c| *c >= ' ') {
                match label.last_mut() {
                    Some(Token::Text(text)) => text.push(c),
                    _ => label.push(Token::Text(c.into())),
                }
            }
        }
    }
    let restart = (header[5] & 8 != 0).then_some(header[26]);
    Some((Level { marker, start: u32_at(header, 0)?, restart, label }, at + 2 + text.len()))
}

/// The levels of the lists by their identities.
fn all_levels(data: &[u8], size: usize, counter: &Counter) -> Result<HashMap<u32, Levels>> {
    let mut out = HashMap::new();
    let count = usize::from(u16_at(data, 0).unwrap_or(0));
    let Some(entries) = part(data, 2, count * 28).filter(|_| size >= 2 + count * 28) else { return Ok(out) };
    counter.add(count)?;
    let mut at = size;
    for entry in entries.as_chunks::<28>().0 {
        let is_simple = entry[26] & 1 != 0;
        let mut levels = [BULLET; LEVELS];
        for own in levels.iter_mut().take(if is_simple { 1 } else { LEVELS }) {
            let Some((level, next)) = level(data, at) else { return Ok(out) };
            counter.count()?;
            (*own, at) = (level, next);
        }
        if is_simple {
            levels = std::array::from_fn(|_| levels[0].clone());
        }
        out.insert(u32_at(entry, 0).unwrap_or(0), levels);
    }
    Ok(out)
}

impl Lists {
    pub fn read(table: &[u8], front: &Front, counter: &Counter) -> Result<Self> {
        let (at, size) = front.place(Part::Lists);
        let known = all_levels(table.get(at..).unwrap_or_default(), size, counter)?;
        let mut out = Self::default();
        let data = front.part(table, Part::ListOverrides).unwrap_or_default();
        let count = u32_at(data, 0).unwrap_or(0) as usize;
        let Some(entries) = part(data, 4, count * 16) else { return Ok(out) };
        counter.add(count)?;
        let mut at = 4 + entries.len();
        for (i, entry) in entries.as_chunks::<16>().0.iter().enumerate() {
            let id = u32_at(entry, 0).unwrap_or(0);
            let mut levels = known.get(&id).cloned().unwrap_or([BULLET; LEVELS]);
            let mut starts = [None; LEVELS];
            for _ in 0..entry[12] {
                let Some(change) = part(data, at, 8) else { break };
                at += 8;
                counter.count()?;
                let (own, has_start) = (usize::from(change[4] & 15), change[4] & 16 != 0);
                if change[4] & 32 != 0 {
                    let Some((level, next)) = level(data, at) else { break };
                    at = next;
                    if own < LEVELS {
                        starts[own] = has_start.then_some(level.start).or(starts[own]);
                        levels[own] = level;
                    }
                } else if has_start && own < LEVELS {
                    levels[own].start = u32_at(change, 0).unwrap_or(0);
                    starts[own] = Some(levels[own].start);
                }
            }
            if let Ok(number) = u16::try_from(i + 1) {
                out.definitions.insert(number, Rc::new(Definition { id, levels, starts }));
            }
        }
        Ok(out)
    }

    /// Counts a paragraph with this list and level.
    pub fn item(&mut self, number: u16, level: u8) -> Option<Item> {
        if matches!(number, 0 | 0xf801) {
            return None;
        }
        let level = usize::from(level).min(LEVELS - 1);
        let item = |list| Item { list, level, is_ordered: false, start: 1, label: None };
        let Some(list) = self.definitions.get(&number).cloned() else { return Some(item(!u32::from(number))) };
        let own = &list.levels[level];
        match own.marker {
            Marker::Nothing => return None,
            Marker::Bullet => return Some(item(list.id)),
            _ => {}
        }
        let counts = self.counts.entry(list.id).or_default();
        let first = list.starts[level].filter(|_| !self.used.contains(&(number, level)));
        self.used.insert((number, level));
        let value = first.unwrap_or(counts[level].map_or(own.start, |last| last.saturating_add(1)));
        counts[level] = Some(value);
        for (deeper, count) in list.levels.iter().zip(counts.iter_mut()).skip(level + 1) {
            if deeper.restart.is_none_or(|restart| level < restart.into()) {
                *count = None;
            }
        }
        let show = |token: &Token| match token {
            Token::Text(text) => text.clone(),
            Token::Level(level) => {
                let own = &list.levels[*level];
                own.marker.show(counts[*level].unwrap_or(own.start).into())
            }
        };
        let label = match own.label.is_empty() {
            true => format!("{}.", own.marker.show(value.into())),
            false => pyext::strip(&own.label.iter().map(show).collect::<String>()).to_string(),
        };
        let label = Some(label).filter(|label| !label.is_empty());
        Some(Item { is_ordered: true, start: value.into(), label, ..item(list.id) })
    }
}

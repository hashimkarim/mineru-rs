//! Writes a formula token by token. The model proposes the tokens after the
//! next one, and checks its earlier proposals at the same time: the port of
//! `onnx_draft.py` and of the repetition checks in `utils.py`.

use std::collections::{HashMap, HashSet};

use super::END;
use crate::session::{Bound, Session};
use crate::{Result, Tensor};

/// The longest formula.
pub const LIMIT: usize = 2560;
/// The memory grows by this many tokens at a time.
const STEP: usize = 128;
/// Keys and values of six layers.
pub const TENSORS: usize = 12;
/// How far back repetitions are looked for.
const HISTORY: usize = 1024;

/// Tokens of the model's own vocabulary.
mod token {
    pub const AND: i64 = 28;
    pub const EQUALS: i64 = 51;
    pub const BACKSLASH: i64 = 82;
    pub const OPEN: i64 = 113;
    pub const END: i64 = 492;
    pub const QUAD: i64 = 2105;
    pub const BEGIN: i64 = 2601;
}

/// `3_1` for the second tensor of the fourth layer.
pub fn key(i: usize) -> String {
    format!("{}_{}", i / 2, i % 2)
}

/// A formula that is being written.
pub struct Row {
    /// Starts with the mark for the start.
    pub ids: Vec<i64>,
    /// What the model proposed after the last token.
    pub ahead: Vec<i64>,
    pub is_done: bool,
}

impl Row {
    pub fn new(ahead: usize) -> Self {
        Self { ids: vec![0], ahead: vec![1; ahead], is_done: false }
    }

    /// Takes proposals as long as they were right, and the first correction.
    /// Tells how many tokens that were.
    pub fn accept(&mut self, right: &[i64]) -> usize {
        let mut take = 1;
        if self.ids.len() > 1 {
            take += right.iter().zip(&self.ahead).take_while(|(r, a)| **r != END && r == a).count();
        }
        for word in &right[..take] {
            self.ids.push(*word);
            let at = self.ids.len() - 1;
            if at >= LIMIT || *word != END && is_stuck(&self.ids) {
                self.ids[at] = END;
            }
            if self.ids[at] == END {
                self.is_done = true;
                break;
            }
        }
        take
    }
}

/// `x[n:] == x[:-n]`
fn repeats<T: PartialEq>(x: &[T], n: usize) -> bool {
    x[n..] == x[..x.len() - n]
}

/// Whether the model writes the same again and again.
pub fn is_stuck(ids: &[i64]) -> bool {
    let at = ids.len() - 1;
    if at < 512 || !at.is_multiple_of(256) {
        return false;
    }
    let recent = &ids[at - 255..];
    let is_short = if at.is_multiple_of(512) {
        (1..33).any(|period| repeats(recent, period))
    } else {
        let quad = [token::BACKSLASH, token::QUAD];
        (0..2).any(|turn| recent.iter().enumerate().all(|(i, id)| *id == quad[(i + turn) % 2]))
    };
    is_short || at >= 768 && has_repeating_tail(&ids[(at + 1 - HISTORY.min(at))..])
}

/// How often `\begin{` and `\end{` occur.
fn environments(ids: &[i64]) -> (usize, usize) {
    let count = |word| ids.windows(3).filter(|w| **w == [token::BACKSLASH, word, token::OPEN]).count();
    (count(token::BEGIN), count(token::END))
}

fn has_repeating_tail(ids: &[i64]) -> bool {
    let n = ids.len();
    if n < 768 {
        return false;
    }
    let tail = &ids[n - 256..];
    let previous: HashSet<i64> = ids[n - 768..n - 256].iter().copied().collect();
    let current: HashSet<i64> = tail.iter().copied().collect();
    if !current.is_subset(&previous) {
        return false;
    }
    let count = |ids: &[i64], id| ids.iter().filter(|i| **i == id).count();
    // In an alignment only whole equations that come again count, not the
    // cells of a matrix.
    if ids[n - 128..].contains(&token::AND) {
        let (begins, ends) = environments(tail);
        return count(tail, token::EQUALS) >= 2 && begins.min(ends) >= 2 && is_replayed(ids);
    }
    // arrays are opened again and again, but not closed
    if count(ids, token::BEGIN) >= 16 {
        let (begins, ends) = environments(ids);
        if begins >= ends + 16 {
            return true;
        }
    }
    // few different tokens, and one phrase very often
    if current.len() * 2 <= previous.len() {
        let mut phrases: HashMap<&[i64], usize> = HashMap::new();
        tail.windows(8).for_each(|w| *phrases.entry(w).or_default() += 1);
        if phrases.len() <= 128 && phrases.values().any(|n| *n >= 16) {
            return true;
        }
    }
    // the same for 512 tokens and four periods, but not from further back
    let is_periodic = |period: usize| {
        let span = 512.max(4 * period);
        let last = |len: usize| &ids[n.saturating_sub(len)..];
        ids[n - 1] == ids[n - 1 - period] && repeats(last(span), period) && !repeats(last(span + 256), period)
    };
    (33..192).any(is_periodic) || !ids[n - 512..].contains(&token::AND) && is_replayed(ids)
}

/// Whether the last 256 tokens were there before as a whole, without a
/// period in all of them and without anything new.
fn is_replayed(ids: &[i64]) -> bool {
    const WIDTH: usize = 12;
    let n = ids.len();
    if n != 768 && n != HISTORY {
        return false;
    }
    let tail = &ids[n - 256..];
    let most = if n == 768 { 129 } else { n - 256 };
    for offset in 33..most {
        if ids[n - offset - 256..n - offset] != *tail {
            continue;
        }
        if repeats(ids, offset) {
            return false;
        }
        let phrases: Vec<&[i64]> = ids.windows(WIDTH).collect();
        let count = phrases.len();
        let old: HashSet<&[i64]> = phrases[..count - 512].iter().copied().collect();
        let new: HashSet<&[i64]> = phrases[count - 512..].iter().copied().filter(|p| !old.contains(p)).collect();
        if new.is_empty() {
            return true;
        }
        let before: HashSet<&[i64]> = phrases[..count - 256].iter().copied().collect();
        let is_known = phrases[count - 256..].iter().all(|p| before.contains(p));
        return n == HISTORY && offset < 256 && new.len() < WIDTH && is_known;
    }
    false
}

/// The tokens of each formula, up to and with the end. `seen` is what the
/// encoder made of the images, `width` how many tokens are proposed.
pub fn decode(model: &Session, seen: Vec<Tensor<f32>>, count: usize, width: usize) -> Result<Vec<Vec<i64>>> {
    let fixed = seen.into_iter().enumerate().map(|(i, t)| (format!("encoder/cross_{}", key(i)), t)).collect();
    let empty = |i| {
        let names = [format!("past_{}", key(i)), format!("decoder/present_{}", key(i))];
        (names, Tensor::zeros(&[count, 16, STEP, 32]))
    };
    let kept = (0..TENSORS).map(empty).collect();
    let mut bound = Bound::new(model, fixed, kept, &["lite_argmax", "next_proposals"])?;

    let mut rows: Vec<Row> = (0..count).map(|_| Row::new(width)).collect();
    let mut active: Vec<usize> = (0..count).collect();
    let mut capacity = STEP;
    loop {
        let column =
            |f: &dyn Fn(&Row) -> i64| Tensor::new(&[active.len(), 1], active.iter().map(|r| f(&rows[*r])).collect());
        let cursor = column(&|row| row.ids.len() as i64 - 1);
        let current = column(&|row| row.ids[row.ids.len() - 1]);
        let ahead = Tensor::new(&[active.len(), width], active.iter().flat_map(|r| &rows[*r].ahead).copied().collect());
        let mut out = bound.run(&[("cursor", &cursor), ("current_token", &current), ("proposals", &ahead)])?;
        let (right, ahead) = (out.i64(0), out.i64(1));
        for (i, r) in active.iter().enumerate() {
            rows[*r].accept(right.at(i));
            rows[*r].ahead.copy_from_slice(ahead.at(i));
        }
        let going: Vec<usize> = (0..active.len()).filter(|i| !rows[active[*i]].is_done).collect();
        if going.is_empty() {
            return Ok(rows.into_iter().map(|row| row.ids).collect());
        }
        let needed = going.iter().map(|i| rows[active[*i]].ids.len()).max().unwrap_or(0) + width;
        let new_capacity = capacity.max(needed.next_multiple_of(STEP));
        if going.len() < active.len() || new_capacity > capacity {
            bound.change(|name, shape, data| {
                if name.starts_with("past") {
                    grow(shape, data, &going, new_capacity)
                } else {
                    take(shape, data, &going)
                }
            })?;
            active = going.into_iter().map(|i| active[i]).collect();
            capacity = new_capacity;
        }
    }
}

fn take(shape: &[usize], data: &[f32], rows: &[usize]) -> Tensor<f32> {
    let n = data.len() / shape[0];
    let data = rows.iter().flat_map(|r| &data[r * n..(r + 1) * n]).copied().collect();
    Tensor::new(&[&[rows.len()], &shape[1..]].concat(), data)
}

/// Some rows with room for more tokens.
fn grow(shape: &[usize], data: &[f32], rows: &[usize], capacity: usize) -> Tensor<f32> {
    let [_, heads, old, size] = *shape else { panic!("the memory has four axes") };
    let mut out = Tensor::zeros(&[rows.len(), heads, capacity, size]);
    let heads_of = rows.iter().flat_map(|r| r * heads..(r + 1) * heads);
    for (new, head) in out.data.chunks_mut(capacity * size).zip(heads_of) {
        new[..old * size].copy_from_slice(&data[head * old * size..(head + 1) * old * size]);
    }
    out
}

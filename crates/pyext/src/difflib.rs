//! `difflib.SequenceMatcher`.

use std::collections::HashMap;
use std::hash::Hash;
use std::ops::Range;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tag {
    Equal,
    Replace,
    Delete,
    Insert,
}

pub struct SequenceMatcher<'a, T> {
    a: &'a [T],
    b: &'a [T],
    /// where each element of `b` occurs, without the popular ones
    positions: HashMap<&'a T, Vec<usize>>,
}

impl<'a, T: Eq + Hash> SequenceMatcher<'a, T> {
    /// `SequenceMatcher(None, a, b, autojunk=autojunk)`
    pub fn new(a: &'a [T], b: &'a [T], autojunk: bool) -> Self {
        let mut positions: HashMap<&T, Vec<usize>> = HashMap::new();
        for (i, item) in b.iter().enumerate() {
            positions.entry(item).or_default().push(i);
        }
        if autojunk && b.len() >= 200 {
            let limit = b.len() / 100 + 1;
            positions.retain(|_, at| at.len() <= limit);
        }
        SequenceMatcher { a, b, positions }
    }

    fn longest_match(&self, a: Range<usize>, b: Range<usize>, lengths: &mut [Vec<usize>; 2]) -> (usize, usize, usize) {
        let (mut best_i, mut best_j, mut best) = (a.start, b.start, 0);
        // lengths[k][j + 1]: the match that ends at the previous / this row and column j
        let [mut previous, mut current] = std::mem::take(lengths);
        let mut touched: [Vec<usize>; 2] = [Vec::new(), Vec::new()];
        for i in a.clone() {
            if let Some(at) = self.positions.get(&self.a[i]) {
                for &j in at {
                    if j < b.start {
                        continue;
                    }
                    if j >= b.end {
                        break;
                    }
                    let k = previous[j] + 1;
                    current[j + 1] = k;
                    touched[1].push(j + 1);
                    if k > best {
                        (best_i, best_j, best) = (i + 1 - k, j + 1 - k, k);
                    }
                }
            }
            for &j in &touched[0] {
                previous[j] = 0;
            }
            touched[0].clear();
            std::mem::swap(&mut previous, &mut current);
            touched.swap(0, 1);
        }
        for &j in &touched[0] {
            previous[j] = 0;
        }
        *lengths = [previous, current];
        // popular elements extend a match on both sides
        while best_i > a.start && best_j > b.start && self.a[best_i - 1] == self.b[best_j - 1] {
            (best_i, best_j, best) = (best_i - 1, best_j - 1, best + 1);
        }
        while best_i + best < a.end && best_j + best < b.end && self.a[best_i + best] == self.b[best_j + best] {
            best += 1;
        }
        (best_i, best_j, best)
    }

    /// `get_matching_blocks()`, with the closing empty block.
    pub fn matching_blocks(&self) -> Vec<(usize, usize, usize)> {
        let (la, lb) = (self.a.len(), self.b.len());
        let mut lengths = [vec![0; lb + 1], vec![0; lb + 1]];
        let mut queue = vec![(0..la, 0..lb)];
        let mut found = Vec::new();
        while let Some((a, b)) = queue.pop() {
            let (i, j, k) = self.longest_match(a.clone(), b.clone(), &mut lengths);
            if k > 0 {
                found.push((i, j, k));
                if a.start < i && b.start < j {
                    queue.push((a.start..i, b.start..j));
                }
                if i + k < a.end && j + k < b.end {
                    queue.push((i + k..a.end, j + k..b.end));
                }
            }
        }
        found.sort_unstable();
        let mut out: Vec<(usize, usize, usize)> = Vec::new();
        for (i, j, k) in found {
            match out.last_mut() {
                Some(last) if last.0 + last.2 == i && last.1 + last.2 == j => last.2 += k,
                _ => out.push((i, j, k)),
            }
        }
        out.push((la, lb, 0));
        out
    }

    /// `get_opcodes()`
    pub fn opcodes(&self) -> Vec<(Tag, Range<usize>, Range<usize>)> {
        let (mut i, mut j) = (0, 0);
        let mut out = Vec::new();
        for (ai, bj, size) in self.matching_blocks() {
            let tag = match (i < ai, j < bj) {
                (true, true) => Some(Tag::Replace),
                (true, false) => Some(Tag::Delete),
                (false, true) => Some(Tag::Insert),
                (false, false) => None,
            };
            if let Some(tag) = tag {
                out.push((tag, i..ai, j..bj));
            }
            (i, j) = (ai + size, bj + size);
            if size > 0 {
                out.push((Tag::Equal, ai..i, bj..j));
            }
        }
        out
    }

    /// `ratio()`
    pub fn ratio(&self) -> f64 {
        let length = self.a.len() + self.b.len();
        if length == 0 {
            return 1.0;
        }
        let matches: usize = self.matching_blocks().iter().map(|m| m.2).sum();
        2.0 * matches as f64 / length as f64
    }
}

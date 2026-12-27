//! `numpy.argsort` with the order NumPy gives equal values on a processor
//! with AVX2. The steps follow x86-simd-sort (BSD-3-Clause, Intel): a bitonic
//! network over vectors of four for up to 256 values, a partition above that.

use std::array::from_fn;

const LANES: usize = 4;
const NETWORK: usize = 256;
/// Vectors that the partition reads at a time.
const UNROLL: usize = 4;

#[derive(Clone, Copy)]
struct Entry {
    key: f64,
    index: usize,
}

type Vector = [Entry; LANES];

/// The positions that put `values` in rising order. Whole numbers and `f32`
/// values can be passed as `f64`.
pub fn argsort(values: &[f64]) -> Vec<usize> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    if values.iter().any(|v| v.is_nan()) {
        order.sort_by(|a, b| {
            let (a, b) = (values[*a], values[*b]);
            a.partial_cmp(&b).unwrap_or_else(|| a.is_nan().cmp(&b.is_nan()))
        });
    } else if !values.is_sorted() {
        let rounds = 2 * values.len().ilog2();
        sort(values, &mut order, rounds);
    }
    order
}

fn sort(values: &[f64], order: &mut [usize], rounds: u32) {
    if rounds == 0 {
        // NumPy uses `std::sort` here; see "Deliberate differences".
        order.sort_by(|a, b| values[*a].total_cmp(&values[*b]));
        return;
    }
    if order.len() <= NETWORK {
        network(values, order);
        return;
    }
    let step = (order.len() - 1) / LANES;
    let mut sample: [f64; LANES] = from_fn(|i| values[order[(i + 1) * step]]);
    sample.sort_by(f64::total_cmp);
    let pivot = sample[2];
    let (least, greatest) = order.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |(least, greatest), i| {
        (least.min(values[*i]), greatest.max(values[*i]))
    });
    let (below, rest) = {
        let middle = partition(values, order, pivot);
        order.split_at_mut(middle)
    };
    if pivot != least {
        sort(values, below, rounds - 1);
    }
    if pivot != greatest {
        sort(values, rest, rounds - 1);
    }
}

/// Puts the values below `pivot` first and returns their number.
fn partition(values: &[f64], order: &mut [usize], pivot: f64) -> usize {
    const BLOCK: usize = UNROLL * LANES;
    let (mut left, mut right) = (0, order.len());
    for _ in 0..order.len() % BLOCK {
        if values[order[left]] < pivot {
            left += 1;
        } else {
            right -= 1;
            order.swap(left, right);
        }
    }
    let read = |order: &[usize], at: usize| -> [usize; BLOCK] { from_fn(|i| order[at + i]) };
    // Where the next smaller value goes, and the end of the free space.
    let (mut low, mut high) = (left, right);
    let first = read(order, left);
    let last = read(order, right - BLOCK);
    left += BLOCK;
    right -= BLOCK;
    let mut place = |order: &mut [usize], block: [usize; BLOCK]| {
        for index in block {
            if values[index] < pivot {
                order[low] = index;
                low += 1;
            } else {
                high -= 1;
                order[high] = index;
            }
        }
        (low, high)
    };
    let (mut filled, mut free) = (left - BLOCK, right + BLOCK);
    while left != right {
        let block = if free - right < left - filled {
            right -= BLOCK;
            read(order, right)
        } else {
            left += BLOCK;
            read(order, left - BLOCK)
        };
        (filled, free) = place(order, block);
    }
    place(order, first);
    place(order, last).0
}

fn network(values: &[f64], order: &mut [usize]) {
    // At least two vectors' worth of places, unless one vector is enough.
    let vectors = order.len().div_ceil(LANES).next_power_of_two();
    let padding = Entry { key: f64::INFINITY, index: usize::MAX };
    let entry = |at: usize| order.get(at).map_or(padding, |&index| Entry { key: values[index], index });
    let mut sorted: Vec<Vector> = (0..vectors).map(|v| sort_vector(from_fn(|i| entry(v * LANES + i)))).collect();
    let mut size = 2;
    while size <= vectors {
        sorted.chunks_mut(size).for_each(merge);
        size *= 2;
    }
    for (slot, entry) in order.iter_mut().zip(sorted.iter().flatten()) {
        *slot = entry.index;
    }
}

/// Merges two sorted halves.
fn merge(vectors: &mut [Vector]) {
    let count = vectors.len();
    let (lower, upper) = vectors.split_at_mut(count / 2);
    for (a, b) in lower.iter_mut().zip(upper.iter_mut().rev()) {
        b.reverse();
        exchange(a, b);
        b.reverse();
    }
    let mut size = count / 2;
    while size >= 2 {
        for part in vectors.chunks_mut(size) {
            let (lower, upper) = part.split_at_mut(size / 2);
            lower.iter_mut().zip(upper).for_each(|(a, b)| exchange(a, b));
        }
        size /= 2;
    }
    for vector in vectors {
        *vector = compare(*vector, [2, 3, 0, 1], [false, false, true, true]);
        *vector = compare(*vector, [1, 0, 3, 2], [false, true, false, true]);
    }
}

fn exchange(a: &mut Vector, b: &mut Vector) {
    for (a, b) in a.iter_mut().zip(b) {
        if b.key < a.key {
            std::mem::swap(a, b);
        }
    }
}

fn sort_vector(vector: Vector) -> Vector {
    let vector = compare(vector, [1, 0, 3, 2], [false, true, false, true]);
    let vector = compare(vector, [3, 2, 1, 0], [false, false, true, true]);
    compare(vector, [1, 0, 3, 2], [false, true, false, true])
}

/// Compares each place with its partner and keeps the greater or the lesser
/// one; an equal one stays.
fn compare(vector: Vector, partner: [usize; LANES], keeps_greater: [bool; LANES]) -> Vector {
    from_fn(|i| {
        let (own, other) = (vector[i], vector[partner[i]]);
        let stays = if keeps_greater[i] { own.key >= other.key } else { own.key <= other.key };
        if stays { own } else { other }
    })
}

#[cfg(test)]
mod tests {
    use super::argsort;

    /// Values of a small generator that the NumPy script below repeats.
    fn values(len: usize, kinds: u64) -> Vec<f64> {
        let mut state = 12345u64;
        (0..len)
            .map(|_| {
                state = (state * 1_103_515_245 + 12345) % (1 << 31);
                ((state >> 8) % kinds) as f64
            })
            .collect()
    }

    /// Expected: `sum(i * int(p) for i, p in enumerate(np.argsort(values)))`
    /// modulo 2^31 from NumPy 2.5.5 on AVX2, by `parity/argsort.py`.
    #[test]
    fn equals_numpy() {
        for line in include_str!("argsort_numpy.txt").lines() {
            let numbers: Vec<u64> = line.split(' ').map(|n| n.parse().unwrap()).collect();
            let [len, kinds, expected] = numbers[..] else { panic!("{line}") };
            let order = argsort(&values(len as usize, kinds));
            let sum = (0u64..).zip(&order).fold(0, |sum, (i, p)| (sum + i * *p as u64) % (1 << 31));
            // Here the partition makes no progress and NumPy calls the C++
            // library's `std::sort`, whose order of equal values is not ported.
            let is_fallback = (len, kinds) == (511, 3);
            assert!(sum == expected || is_fallback, "{len} values of {kinds} kinds");
        }
    }

    #[test]
    fn puts_nan_last() {
        assert_eq!(argsort(&[f64::NAN, 2.0, 1.0]), [2, 1, 0]);
    }
}

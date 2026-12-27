//! The sort of CPython's lists. Any stable sort gives the same result while
//! the comparison is consistent; this one also never panics when it is not.

use crate::R;

type Less<'a, X> = &'a mut dyn FnMut(&X, &X) -> R<bool>;

/// The length of the run at the start of `a`; a falling one is reversed.
fn count_run<X>(a: &mut [X], less: Less<X>) -> R<usize> {
    if a.len() < 2 {
        return Ok(a.len());
    }
    let mut n = 2;
    if less(&a[1], &a[0])? {
        while n < a.len() && less(&a[n], &a[n - 1])? {
            n += 1;
        }
        a[..n].reverse();
    } else {
        while n < a.len() && !less(&a[n], &a[n - 1])? {
            n += 1;
        }
    }
    Ok(n)
}

/// Inserts the items from `start` on into the sorted ones before them.
fn insert_rest<X>(a: &mut [X], start: usize, less: Less<X>) -> R<()> {
    for i in start.max(1)..a.len() {
        let (mut l, mut r) = (0, i);
        while l < r {
            let p = l + (r - l) / 2;
            if less(&a[i], &a[p])? { r = p } else { l = p + 1 }
        }
        a[l..=i].rotate_right(1);
    }
    Ok(())
}

fn min_run(mut n: usize) -> usize {
    let mut r = 0;
    while n >= 64 {
        r |= n & 1;
        n >>= 1;
    }
    n + r
}

pub fn sort<X: Clone>(a: &mut [X], less: Less<X>) -> R<()> {
    let least = min_run(a.len());
    // Runs of the array, merged when two neighbours are of similar size.
    let mut runs: Vec<(usize, usize)> = vec![];
    let mut at = 0;
    while at < a.len() {
        let rest = &mut a[at..];
        let mut n = count_run(rest, less)?;
        if n < least {
            let to = least.min(rest.len());
            insert_rest(&mut rest[..to], n, less)?;
            n = to;
        }
        runs.push((at, n));
        at += n;
        while runs.len() > 1 && runs[runs.len() - 2].1 <= 2 * runs[runs.len() - 1].1 {
            merge_last(a, &mut runs, less)?;
        }
    }
    while runs.len() > 1 {
        merge_last(a, &mut runs, less)?;
    }
    Ok(())
}

fn merge_last<X: Clone>(a: &mut [X], runs: &mut Vec<(usize, usize)>, less: Less<X>) -> R<()> {
    let ((from, n), (mid, m)) = (runs[runs.len() - 2], runs[runs.len() - 1]);
    runs.pop();
    if let Some(last) = runs.last_mut() {
        last.1 = n + m;
    }
    let (left, right) = (a[from..mid].to_vec(), a[mid..mid + m].to_vec());
    let (mut i, mut j) = (0, 0);
    for slot in &mut a[from..mid + m] {
        let take_right = i == n || j < m && less(&right[j], &left[i])?;
        *slot = if take_right { right[j].clone() } else { left[i].clone() };
        if take_right { j += 1 } else { i += 1 }
    }
    Ok(())
}

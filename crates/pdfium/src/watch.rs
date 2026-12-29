//! How long PDFium has been at work. A file can keep it busy for ever, and a
//! call into it cannot be stopped; only its whole process can.

use std::collections::BTreeMap;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

#[derive(Default)]
struct Work {
    next: u64,
    begun: BTreeMap<u64, Instant>,
}

static WORK: Mutex<Work> = Mutex::new(Work { next: 0, begun: BTreeMap::new() });

fn work() -> MutexGuard<'static, Work> {
    WORK.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A piece of work, such as a page from loading to closing it, until this is
/// dropped.
pub(crate) struct Working(u64);

pub(crate) fn begin() -> Working {
    let mut work = work();
    work.next += 1;
    let number = work.next;
    work.begun.insert(number, Instant::now());
    Working(number)
}

impl Drop for Working {
    fn drop(&mut self) {
        work().begun.remove(&self.0);
    }
}

/// How long the oldest piece of work that still goes on has taken.
pub fn longest() -> Option<Duration> {
    // The numbers are in the order of the beginnings.
    work().begun.values().next().map(Instant::elapsed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_oldest_counts() {
        assert_eq!(longest(), None);
        let first = begin();
        std::thread::sleep(Duration::from_millis(20));
        let second = begin();
        assert!(longest().is_some_and(|time| time >= Duration::from_millis(20)));
        drop(first);
        assert!(longest().is_some_and(|time| time < Duration::from_millis(20)));
        drop(second);
        assert_eq!(longest(), None);
    }
}

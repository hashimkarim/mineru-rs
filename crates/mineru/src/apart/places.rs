//! What memory and which cores the processes get that read files.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Condvar, Mutex, MutexGuard, PoisonError};

use blocks::document::Tier;
use cores::memory;

/// With less memory for it, a file waits until another one is done.
const LEAST: u64 = 1 << 30;
/// What stays with the system, which needs memory for each process too.
const SPARE: u64 = 64 << 20;

/// What a small task gets at least, and what is kept free for them where
/// several files may be read.
const SMALL: u64 = 512 << 20;

/// How many files are read at a time.
static MOST: AtomicUsize = AtomicUsize::new(1);

/// Says how many files this process will have read at the same time.
pub fn expect(files: usize) {
    MOST.store(files.max(1), Ordering::Relaxed);
}

struct Running {
    /// The process, once it is started.
    id: Option<u32>,
    limit: u64,
}

#[derive(Default)]
struct State {
    next: u64,
    running: Vec<(u64, Running)>,
    /// How many wait until nothing else runs.
    alone: usize,
    /// How many small tasks run.
    small: usize,
}

static STATE: Mutex<State> = Mutex::new(State { next: 0, running: Vec::new(), alone: 0, small: 0 });
static CHANGED: Condvar = Condvar::new();

fn state() -> MutexGuard<'static, State> {
    STATE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// What is left of the memory for one more file.
fn free(state: &State, tier: Tier) -> u64 {
    let promised = |(_, r): &(u64, Running)| r.limit.saturating_sub(r.id.and_then(memory::used_by).unwrap_or(0));
    let promised: u64 = state.running.iter().map(promised).sum();
    // Room for the models that are not in memory yet.
    let own = memory::used_by(std::process::id()).unwrap_or(0);
    let free = memory::available() / 20 * 19;
    let coming = models(tier).saturating_sub(own).min(free / 2);
    free.saturating_sub(promised + coming + SPARE)
}

/// The memory that the models of a tier take, about, when all are loaded.
fn models(tier: Tier) -> u64 {
    match tier {
        Tier::Flash => 512 << 20,
        Tier::Basic => 1536 << 20,
        Tier::Standard | Tier::Advanced | Tier::PaddleOcrVl => 4 << 30,
    }
}

/// The share of `free` memory for one more file, if so many run and there are
/// at most `most` at a time. Nobody knows what comes next, so where others may
/// come it is half of it.
fn share(free: u64, running: usize, most: usize) -> u64 {
    if running + 1 < most { free / 2 } else { free }
}

/// A place for a process, until it is dropped.
pub struct Place {
    /// `None` if it is one for a small task.
    number: Option<u64>,
    pub cores: usize,
    /// The memory it may take.
    pub limit: u64,
    /// Whether this is all there is.
    pub is_all: bool,
}

impl Place {
    /// Waits for a place. `alone` waits until no other file is read, for all
    /// the memory.
    pub fn take(tier: Tier, alone: bool) -> Self {
        let most = MOST.load(Ordering::Relaxed);
        let mut state = state();
        state.alone += usize::from(alone);
        loop {
            let running = state.running.len();
            let is_turn = if alone { running == 0 } else { state.alone == 0 };
            if is_turn {
                let free = free(&state, tier).saturating_sub(if most > 1 && !alone { SMALL } else { 0 });
                let limit = if alone { free } else { share(free, running, most) };
                if running == 0 || limit >= LEAST {
                    state.alone -= usize::from(alone);
                    let number = state.next;
                    state.next += 1;
                    let limit = limit.max(LEAST / 2);
                    state.running.push((number, Running { id: None, limit }));
                    let cores = (cores::allowed() / (running + 1)).max(1);
                    return Self { number: Some(number), cores, limit, is_all: running == 0 && limit >= free };
                }
            }
            state = CHANGED.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
    }

    /// A place for something short that somebody waits for. This does not wait
    /// for files that are converted, only for others of its kind.
    pub fn small() -> Self {
        let mut state = state();
        while state.small >= cores::allowed().max(2) {
            state = CHANGED.wait(state).unwrap_or_else(PoisonError::into_inner);
        }
        state.small += 1;
        let running = state.running.len() + state.small;
        let limit = free(&state, Tier::Flash).max(SMALL);
        Self { number: None, cores: (cores::allowed() / running).max(1), limit, is_all: false }
    }

    /// Notes which process has it.
    pub fn give(&self, process: u32) {
        if let Some((_, running)) = state().running.iter_mut().find(|(number, _)| Some(*number) == self.number) {
            running.id = Some(process);
        }
    }
}

impl Drop for Place {
    fn drop(&mut self) {
        let mut state = state();
        match self.number {
            Some(own) => state.running.retain(|(number, _)| *number != own),
            None => state.small -= 1,
        }
        drop(state);
        CHANGED.notify_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shares() {
        assert_eq!(share(100, 0, 1), 100);
        assert_eq!([share(100, 0, 3), share(50, 1, 3), share(25, 2, 3)], [50, 25, 25]);
    }

    #[test]
    fn one_alone_waits_for_the_others() {
        expect(4);
        let first = Place::take(Tier::Flash, false);
        assert!(!first.is_all);
        let (give, take) = std::sync::mpsc::channel();
        std::thread::scope(|scope| {
            scope.spawn(|| {
                let place = Place::take(Tier::Flash, true);
                give.send(place.is_all).unwrap();
            });
            assert!(take.recv_timeout(std::time::Duration::from_millis(50)).is_err());
            // Something short waits for neither.
            assert!(!Place::small().is_all);
            drop(first);
            assert!(take.recv().unwrap());
        });
    }
}

//! How many processor cores the port uses, and work on several of them.

pub mod children;
pub mod content;
#[cfg(target_os = "macos")]
mod macos;
pub mod memory;
#[cfg(windows)]
mod windows;

pub use content::Content;

use std::sync::OnceLock;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::thread::available_parallelism;

/// Memory that reading one page can take, in bytes.
const PAGE_MEMORY: u64 = 1_500_000_000;

/// The processor cores, without those that hyper-threading adds.
pub fn physical() -> Option<usize> {
    #[cfg(target_os = "macos")]
    {
        macos::number(c"hw.physicalcpu").map(|cores| cores as usize).filter(|n| *n > 0)
    }
    #[cfg(windows)]
    {
        windows::cores()
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let mut cores = std::collections::HashSet::new();
        for entry in std::fs::read_dir("/sys/devices/system/cpu").ok()?.flatten() {
            let topology = entry.path().join("topology");
            let list = std::fs::read(topology.join("core_cpus_list"));
            cores.extend(list.or_else(|_| std::fs::read(topology.join("thread_siblings_list"))));
        }
        Some(cores.len()).filter(|n| *n > 0)
    }
}

/// The length of a list such as `0-3,8`.
pub fn listed(list: &str) -> Option<usize> {
    let number = |text: &str| text.trim().parse::<usize>().ok();
    let count = |part: &str| match part.split_once('-') {
        Some((first, last)) => Some(number(last)?.checked_sub(number(first)?)? + 1),
        None => number(part).map(|_| 1),
    };
    list.split(',').map(count).sum()
}

/// The processors that this process may use, as the system counts them.
/// Unlike with `available_parallelism`, a part of one counts as one.
pub fn usable() -> usize {
    let status = std::fs::read_to_string("/proc/self/status").unwrap_or_default();
    let allowed = status.lines().find_map(|line| listed(line.strip_prefix("Cpus_allowed_list:")?));
    let count = allowed.unwrap_or_else(|| available_parallelism().map_or(1, usize::from));
    let limit = std::fs::read_to_string("/sys/fs/cgroup/cpu.max").unwrap_or_default();
    let numbers: Vec<f64> = limit.split_whitespace().map_while(|n| n.parse().ok()).collect();
    match numbers[..] {
        [quota, period] if quota > 0.0 && period > 0.0 => count.min((quota / period).ceil() as usize),
        _ => count,
    }
}

/// The cores that this process was given by the one that started it; 0 if it
/// finds out itself.
static GIVEN: AtomicUsize = AtomicUsize::new(0);

/// Has this process use so many cores, whatever memory there is.
pub fn give(cores: usize) {
    GIVEN.store(cores, Ordering::Relaxed);
}

/// The cores that reading pages may use: those the process may run on, fewer
/// where memory was short when it began.
pub fn allowed() -> usize {
    let usable = available_parallelism().map_or(1, usize::from);
    let given = GIVEN.load(Ordering::Relaxed);
    if given > 0 {
        return given;
    }
    let cores = physical().map_or(usable, |p| p.min(usable));
    static MEMORY: OnceLock<u64> = OnceLock::new();
    cores.min((MEMORY.get_or_init(memory::available) / PAGE_MEMORY) as usize).max(1)
}

/// The threads that [`each`] uses now.
static BUSY: AtomicUsize = AtomicUsize::new(0);

/// Threads that count as busy until this is dropped.
struct Busy(usize);

impl Busy {
    /// This thread and up to `more` others, as far as cores are free.
    fn take(cores: usize, more: usize) -> Busy {
        let mut taken = 0;
        let _ = BUSY.try_update(Ordering::Relaxed, Ordering::Relaxed, |busy| {
            taken = 1 + cores.saturating_sub(busy + 1).min(more);
            Some(busy + taken)
        });
        Busy(taken)
    }
}

impl Drop for Busy {
    fn drop(&mut self) {
        BUSY.fetch_sub(self.0, Ordering::Relaxed);
    }
}

/// Runs a step, and says how long it took if `MINERU_RS_TIMES` is set.
pub fn timed<T>(step: &str, f: impl FnOnce() -> T) -> T {
    static IS_ON: OnceLock<bool> = OnceLock::new();
    if !IS_ON.get_or_init(|| std::env::var_os("MINERU_RS_TIMES").is_some()) {
        return f();
    }
    let start = std::time::Instant::now();
    let out = f();
    eprintln!("{:8.3} s {step}", start.elapsed().as_secs_f64());
    out
}

/// `[f(0), f(1), ..., f(n - 1)]`, computed on several threads with at least
/// `least` items for each. A thread first calls `start` for what `f` needs and
/// threads cannot share; it is told how many cores there are for each thread.
/// An error stops the work; the first one is returned.
pub fn each<S, T: Send, E: Send>(
    n: usize,
    least: usize,
    start: impl Fn(usize) -> Result<S, E> + Sync,
    f: impl Fn(&S, usize) -> Result<T, E> + Sync,
) -> Result<Vec<T>, E> {
    if n == 0 {
        return Ok(Vec::new());
    }
    let cores = allowed();
    let busy = Busy::take(cores, (n / least).max(1) - 1);
    let next = AtomicUsize::new(0);
    let work = || {
        let mut done = Vec::new();
        let own = match start((cores / busy.0).max(1)) {
            Ok(own) => own,
            Err(e) => return vec![(0, Err(e))],
        };
        loop {
            let i = next.fetch_add(1, Ordering::Relaxed);
            if i >= n {
                return done;
            }
            let out = f(&own, i);
            if out.is_err() {
                next.store(n, Ordering::Relaxed);
            }
            done.push((i, out));
        }
    };
    let mut done = std::thread::scope(|scope| {
        let others: Vec<_> = (1..busy.0).map(|_| scope.spawn(work)).collect();
        let mut done = work();
        for other in others {
            done.extend(other.join().unwrap_or_else(|e| std::panic::resume_unwind(e)));
        }
        done
    });
    done.sort_by_key(|d| d.0);
    done.into_iter().map(|d| d.1).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_the_order() {
        let out = each(1000, 1, |_| Ok::<_, ()>(2), |k, i| Ok(k * i));
        assert_eq!(out, Ok((0..1000).map(|i| 2 * i).collect()));
        assert_eq!(each(0, 1, |_| Ok::<_, ()>(()), |(), i| Ok(i)), Ok(Vec::new()));
    }

    #[test]
    fn returns_the_first_error() {
        let out = each(100, 1, |_| Ok(()), |(), i| if i % 40 == 39 { Err(i) } else { Ok(i) });
        assert_eq!(out, Err(39));
        assert_eq!(each(3, 1, |_| Err::<(), _>("no"), |(), i| Ok(i)), Err("no"));
    }
}

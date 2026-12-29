//! How much memory there is, and buffers whose size comes from a file.
//!
//! Rust ends the process when an allocation fails, and Linux ends it when
//! memory runs out later. So a size that a file names is checked first, and
//! only that file fails.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};

/// What a machine is taken to have free if it does not say.
const UNKNOWN: u64 = 4 << 30;
/// From this size buffers are made one at a time, so that several threads do
/// not count on the same free memory.
const LARGE: usize = 64 << 20;

/// The memory that this process can still take without swapping, in bytes:
/// what the system has available, or what is left of its control group's limit
/// (as in a container) if that is less.
pub fn available() -> u64 {
    system().unwrap_or(UNKNOWN).min(group(Path::new("/")).unwrap_or(u64::MAX)).min(own())
}

/// What is left of this process's own limit, see [`limit`].
fn own() -> u64 {
    #[cfg(target_os = "linux")]
    {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: fills the structure.
        let is_known = unsafe { libc::getrlimit(libc::RLIMIT_DATA, &mut limit) } == 0;
        if is_known && limit.rlim_cur != libc::RLIM_INFINITY {
            return limit.rlim_cur.saturating_sub(used_by(std::process::id()).unwrap_or(0));
        }
    }
    u64::MAX
}

/// The memory that a process has asked for, as [`limit`] counts it. `None` where
/// the system does not tell.
pub fn used_by(process: u32) -> Option<u64> {
    field(&std::fs::read_to_string(format!("/proc/{process}/status")).ok()?, "VmData:")
}

/// Limits the memory of this process. When it is used up, a request for more
/// fails, which ends a Rust program. False where there is no such limit: only
/// Linux counts all memory of a process for it.
pub fn limit(bytes: u64) -> bool {
    #[cfg(target_os = "linux")]
    {
        let mut limit = libc::rlimit { rlim_cur: 0, rlim_max: 0 };
        // SAFETY: fills the structure, and then reads it.
        unsafe {
            if libc::getrlimit(libc::RLIMIT_DATA, &mut limit) != 0 {
                return false;
            }
            limit.rlim_cur = bytes.min(limit.rlim_max);
            libc::setrlimit(libc::RLIMIT_DATA, &limit) == 0
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = bytes;
        false
    }
}

/// A number of `/proc/meminfo` or a process's `status`, in bytes.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn field(info: &str, name: &str) -> Option<u64> {
    let value = info.lines().find_map(|l| l.strip_prefix(name))?;
    value.split_whitespace().next()?.parse::<u64>().ok().map(|kb| kb * 1024)
}

#[cfg(target_os = "macos")]
fn system() -> Option<u64> {
    // macOS has no single number for what is free; half of all is a safe guess.
    let output = std::process::Command::new("sysctl").args(["-n", "hw.memsize"]).output().ok()?;
    String::from_utf8_lossy(&output.stdout).trim().parse::<u64>().ok().map(|total| total / 2)
}

#[cfg(not(target_os = "macos"))]
fn system() -> Option<u64> {
    available_in(&std::fs::read_to_string("/proc/meminfo").ok()?)
}

/// `MemAvailable` of `/proc/meminfo`. Kernels before 3.14 do not have it.
#[cfg_attr(target_os = "macos", allow(dead_code))]
fn available_in(info: &str) -> Option<u64> {
    field(info, "MemAvailable:").or_else(|| Some(field(info, "MemFree:")? + field(info, "Cached:")?))
}

fn number(path: PathBuf) -> Option<u64> {
    std::fs::read_to_string(path).ok()?.trim().parse().ok()
}

/// What is left of the limits of the control groups that this process is in.
/// `root` is `/`, or a copy of the files in tests.
fn group(root: &Path) -> Option<u64> {
    let groups = std::fs::read_to_string(root.join("proc/self/cgroup")).ok()?;
    let mut left: Option<u64> = None;
    for line in groups.lines() {
        let mut fields = line.splitn(3, ':');
        let (Some(_), Some(controllers), Some(path)) = (fields.next(), fields.next(), fields.next()) else { continue };
        // Version 2 has one tree for all controllers, version 1 one for each.
        let (mount, limit, used, cache) = if controllers.is_empty() {
            ("sys/fs/cgroup", "memory.max", "memory.current", "inactive_file ")
        } else if controllers.split(',').any(|c| c == "memory") {
            ("sys/fs/cgroup/memory", "memory.limit_in_bytes", "memory.usage_in_bytes", "total_inactive_file ")
        } else {
            continue;
        };
        // Limits of the groups above count, too. In a container the path may be
        // the one outside, which does not exist here; the mount itself does.
        for folder in Path::new(path.trim_start_matches('/')).ancestors() {
            let folder = root.join(mount).join(folder);
            // "max", for no limit, is no number.
            let Some(limit) = number(folder.join(limit)) else { continue };
            let Some(used) = number(folder.join(used)) else { continue };
            // Files that the kernel keeps in memory go when it is needed.
            let stat = std::fs::read_to_string(folder.join("memory.stat")).unwrap_or_default();
            let kept = stat.lines().find_map(|l| l.strip_prefix(cache)?.trim().parse().ok()).unwrap_or(0);
            let free = limit.saturating_sub(used.saturating_sub(kept));
            left = Some(left.map_or(free, |l| l.min(free)));
        }
    }
    left
}

/// Checks that there is room for `bytes`, and for the copies that work on them
/// makes.
pub fn check(bytes: usize) -> Result<(), String> {
    const COPIES: u64 = 3;
    let free = available();
    if (bytes as u64).saturating_mul(COPIES) > free {
        return Err(format!("not enough memory: {bytes} bytes for one buffer, {free} bytes are available"));
    }
    Ok(())
}

/// A buffer of `width * height * depth` bytes, all of them `value`. An error
/// if there is no room for it.
pub fn buffer(width: usize, height: usize, depth: usize, value: u8) -> Result<Vec<u8>, String> {
    static ONE: Mutex<()> = Mutex::new(());
    let bytes = width.checked_mul(height).and_then(|n| n.checked_mul(depth));
    let bytes = bytes.ok_or_else(|| format!("not enough memory: a buffer of {width} x {height} x {depth} bytes"))?;
    // Writing a large buffer takes it from the available memory for the next.
    let _one = (bytes >= LARGE).then(|| ONE.lock().unwrap_or_else(PoisonError::into_inner));
    check(bytes)?;
    let mut out = Vec::new();
    out.try_reserve_exact(bytes).map_err(|e| format!("not enough memory: {e}"))?;
    out.resize(bytes, value);
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_what_is_available() {
        assert_eq!(
            available_in("MemTotal: 100 kB\nMemFree: 10 kB\nMemAvailable:  40 kB\nCached: 20 kB\n"),
            Some(40960)
        );
        assert_eq!(available_in("MemTotal: 100 kB\nMemFree: 10 kB\nBuffers: 1 kB\nCached: 20 kB\n"), Some(30720));
        assert_eq!(available_in(""), None);
        assert!(available() > 0);
    }

    fn files(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = std::env::temp_dir().join(format!("cores-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        for (path, text) in files {
            let path = root.join(path);
            std::fs::create_dir_all(path.parent().unwrap()).unwrap();
            std::fs::write(path, text).unwrap();
        }
        root
    }

    #[test]
    fn follows_control_groups() {
        // Version 2: the group has no limit, the one above has.
        let root = files(
            "v2",
            &[
                ("proc/self/cgroup", "0::/a/b\n"),
                ("sys/fs/cgroup/a/b/memory.max", "max\n"),
                ("sys/fs/cgroup/a/b/memory.current", "5\n"),
                ("sys/fs/cgroup/a/memory.max", "1000\n"),
                ("sys/fs/cgroup/a/memory.current", "700\n"),
                ("sys/fs/cgroup/a/memory.stat", "anon 5\ninactive_file 200\n"),
            ],
        );
        assert_eq!(group(&root), Some(500));
        std::fs::remove_dir_all(root).unwrap();
        // Version 1 in a container: the path is that of the host.
        let root = files(
            "v1",
            &[
                ("proc/self/cgroup", "7:cpu:/x\n4:memory:/docker/abc\n0::/\n"),
                ("sys/fs/cgroup/memory/memory.limit_in_bytes", "2000\n"),
                ("sys/fs/cgroup/memory/memory.usage_in_bytes", "1500\n"),
            ],
        );
        assert_eq!(group(&root), Some(500));
        std::fs::remove_dir_all(root).unwrap();
        assert_eq!(group(&files("none", &[("proc/self/cgroup", "0::/\n")])), None);
    }

    #[test]
    fn refuses_what_does_not_fit() {
        assert_eq!(buffer(3, 2, 2, 7), Ok(vec![7; 12]));
        assert!(buffer(1_000_000, 1_000_000, 4, 0).is_err());
        assert!(buffer(usize::MAX, 2, 1, 0).is_err());
    }
}

//! Programs that must not outlive the one that started them.

use std::process::Child;

/// What makes a child end with this process. Whoever waited for the child drops
/// this first.
pub struct Tie {
    /// macOS cannot do it. A shell waits there until its input ends, as it does
    /// when this process is gone, and then ends the child.
    #[cfg(target_os = "macos")]
    guard: Option<Child>,
}

/// Has a child end when this process does, however that is. Linux needs to know
/// it before the child starts: see `PR_SET_PDEATHSIG`.
pub fn tie(child: &Child) -> Tie {
    #[cfg(target_os = "macos")]
    {
        use std::process::{Command, Stdio};
        const WAIT: &str = "trap '' INT HUP TERM; read -r line; kill -9 \"$1\"";
        let mut guard = Command::new("/bin/sh");
        guard.args(["-c", WAIT, "guard", &child.id().to_string()]);
        Tie { guard: guard.stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().ok() }
    }
    #[cfg(windows)]
    {
        let _ = crate::windows::tie(child);
        Tie {}
    }
    #[cfg(not(any(target_os = "macos", windows)))]
    {
        let _ = child;
        Tie {}
    }
}

/// Keeps the standard input and output of this program from programs that it
/// starts for others. Windows would give them to every child, and who reads the
/// output of this program would wait for the end of all.
pub fn keep_output() {
    #[cfg(windows)]
    crate::windows::keep_output();
}

#[cfg(target_os = "macos")]
impl Drop for Tie {
    fn drop(&mut self) {
        // Before its input ends, as another process may have the number by now.
        if let Some(guard) = &mut self.guard {
            let _ = guard.kill();
            let _ = guard.wait();
        }
    }
}

#[cfg(all(test, any(target_os = "macos", windows)))]
mod tests {
    use std::io::{BufRead, BufReader};
    use std::process::{Command, Stdio};
    use std::time::{Duration, Instant};

    use super::*;
    use crate::memory::used_by;

    /// The test starts itself, and that a third one, which waits.
    #[test]
    fn children_end_with_their_parent() {
        const ROLE: &str = "CORES_TEST_ROLE";
        let own = || {
            let mut command = Command::new(std::env::current_exe().unwrap());
            command.args(["--exact", "children::tests::children_end_with_their_parent", "--nocapture"]);
            command.stdin(Stdio::null()).stdout(Stdio::piped());
            command
        };
        match std::env::var(ROLE).as_deref() {
            Ok("child") => std::thread::sleep(Duration::from_secs(60)),
            Ok(_) => {
                let mut child = own().env(ROLE, "child").stdout(Stdio::null()).spawn().unwrap();
                let _tie = tie(&child);
                println!("\nchild {}", child.id());
                child.wait().unwrap();
            }
            Err(_) => {
                let mut parent = own().env(ROLE, "parent").spawn().unwrap();
                let lines = BufReader::new(parent.stdout.take().unwrap()).lines();
                let child = lines.map_while(Result::ok).find_map(|line| line.strip_prefix("child ")?.parse().ok());
                let child: u32 = child.unwrap();
                assert!(used_by(child).is_some());
                parent.kill().unwrap();
                parent.wait().unwrap();
                let start = Instant::now();
                while used_by(child).is_some() {
                    assert!(start.elapsed() < Duration::from_secs(10), "{child} still runs");
                    std::thread::sleep(Duration::from_millis(20));
                }
            }
        }
    }
}

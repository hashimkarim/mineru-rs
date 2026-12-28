//! Parse servers that the router starts itself.

use std::fs;
use std::io;
use std::net::TcpListener;
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

use pyext::log::Logger;

use crate::ENDS_WITH_INPUT;
use crate::time::token;

const LOG: Logger = Logger("mineru.router");
/// How long a server may take to end.
const END: Duration = Duration::from_secs(10);

/// How such a server is started.
#[derive(Clone, Debug)]
pub struct Setup {
    /// `mineru-kit`
    pub program: PathBuf,
    pub host: String,
    pub tier: String,
    pub concurrency: usize,
    pub task_timeout: u64,
    pub retention: u64,
    pub loads_models: bool,
    /// The graphics card that it may use, if one was chosen.
    pub card: Option<String>,
}

/// The address at which a server on this host is reached.
fn reachable(host: &str) -> String {
    let host = host.trim().trim_start_matches('[').trim_end_matches(']');
    match host {
        "" | "0.0.0.0" => "127.0.0.1".into(),
        "::" => "[::1]".into(),
        _ if host.contains(':') => format!("[{host}]"),
        _ => host.into(),
    }
}

/// A running server. It ends when this is dropped.
pub struct Process {
    child: Child,
    folder: PathBuf,
    pub url: String,
}

impl Process {
    pub fn start(setup: &Setup) -> io::Result<Self> {
        let host = setup.host.trim().trim_start_matches('[').trim_end_matches(']');
        let host = if host.is_empty() { "127.0.0.1" } else { host };
        let port = TcpListener::bind((host, 0))?.local_addr()?.port();
        let folder = std::env::temp_dir().join(format!("mineru-worker-{}", token(8)));
        let own = folder.join("tmp");
        fs::create_dir_all(&own)?;
        let mut command = Command::new(&setup.program);
        command.args(["api-server", "--host", host, "--port", &port.to_string(), "--upload-dir"]);
        command.arg(folder.join("uploads"));
        command.args(["--tier", &setup.tier, "--concurrency", &setup.concurrency.to_string()]);
        command.args(["--task-timeout", &setup.task_timeout.to_string()]);
        command.args(["--retention-seconds", &setup.retention.to_string(), "--log-level", "warning"]);
        if setup.loads_models {
            command.arg("--preload-models");
        }
        for name in ["TMPDIR", "TEMP", "TMP"] {
            command.env(name, &own);
        }
        if let Some(card) = &setup.card {
            command.env("CUDA_VISIBLE_DEVICES", card).env("GGML_VK_VISIBLE_DEVICES", card);
        }
        // The server ends when this program does, as its input then ends.
        command.env(ENDS_WITH_INPUT, "1").stdin(Stdio::piped());
        let child = match command.spawn() {
            Ok(child) => child,
            Err(e) => {
                let _ = fs::remove_dir_all(&folder);
                return Err(e);
            }
        };
        LOG.info(&format!("started a worker, process {}", child.id()));
        Ok(Self { child, folder, url: format!("http://{}:{port}", reachable(&setup.host)) })
    }

    pub fn is_running(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }
}

impl Drop for Process {
    fn drop(&mut self) {
        drop(self.child.stdin.take());
        let end = Instant::now() + END;
        while self.is_running() && Instant::now() < end {
            thread::sleep(Duration::from_millis(50));
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        if let Err(e) = fs::remove_dir_all(&self.folder) {
            LOG.warning(&format!("{} cannot be deleted: {e}", self.folder.display()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses() {
        let known = ["0.0.0.0", "::", "[::]", "::1", "10.0.0.1", ""].map(reachable);
        assert_eq!(known, ["127.0.0.1", "[::1]", "[::1]", "[::1]", "10.0.0.1", "127.0.0.1"]);
    }
}

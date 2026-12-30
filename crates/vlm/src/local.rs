//! Runs the model on this computer: starts the `llama-server` that comes with
//! the port when the first question is asked, and stops it at the end.

use std::collections::VecDeque;
use std::io::{BufRead, BufReader};
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError, mpsc};
use std::thread;
use std::time::Duration;

use pyext::log::Logger;

use crate::client::{Client, agent};
use crate::{Engine, Request, Result, gguf};

const LOG: Logger = Logger("vlm");

/// How many questions the server works on at the same time.
pub const SLOTS: u32 = 4;
/// What MinerU's model ends its answers with.
const END: &str = "<|im_end|>";

/// The model on this computer does not run (any more).
#[derive(Debug)]
pub struct Unavailable(pub String);

impl std::fmt::Display for Unavailable {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Unavailable {}

/// What is started.
#[derive(Clone, Debug)]
pub struct Setup {
    pub program: PathBuf,
    pub model: PathBuf,
    /// The part that looks at pictures.
    pub eyes: PathBuf,
    pub place: Place,
    pub style: Style,
}

/// How a model wants to be run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Style {
    MinerU,
    /// As PaddleOCR-VL gave the results that are compared.
    PaddleOcr,
}

/// The variable that makes llama.cpp wait between its orders to a card.
pub const PAUSES: &str = "GGML_VK_SERIALIZE_SUBMISSIONS";

/// Where llama.cpp runs the model.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Processor,
    Card {
        /// Whether it gets its work piece by piece, as some cards hang else.
        needs_pauses: bool,
    },
}

impl Place {
    /// The place that `MINERU_LLAMA_CPP_BACKEND` names, if it does.
    pub fn named(name: Option<&str>) -> Result<Option<Self>> {
        Ok(match name {
            None | Some("auto") => None,
            Some("cpu") => Some(Self::Processor),
            Some("vulkan" | "metal") => Some(Self::Card { needs_pauses: false }),
            Some(_) => return Err("MINERU_LLAMA_CPP_BACKEND must be auto, cpu, vulkan or metal".into()),
        })
    }
}

/// The program next to this one, or the one in `MINERU_LLAMA_SERVER`.
pub fn program() -> Result<PathBuf> {
    if let Some(path) = std::env::var_os("MINERU_LLAMA_SERVER") {
        return Ok(path.into());
    }
    let name = if cfg!(windows) { "llama-server.exe" } else { "llama-server" };
    let own = pyext::path::program()?;
    let path = own.parent().unwrap_or(Path::new(".")).join("llama/bin").join(name);
    if path.is_file() { Ok(path) } else { Err(Unavailable(format!("{} is missing", path.display())).into()) }
}

/// The server while it runs.
struct Server {
    child: Mutex<Child>,
    /// Taken at the end.
    tie: Option<cores::children::Tie>,
    /// The end of what it wrote.
    said: Arc<Mutex<VecDeque<String>>>,
    client: Client,
}

fn held<T>(place: &Mutex<T>) -> MutexGuard<'_, T> {
    place.lock().unwrap_or_else(PoisonError::into_inner)
}

/// A word that nobody else knows, so that only this process can ask.
fn secret() -> Result<String> {
    use std::hash::{BuildHasher, Hasher, RandomState};
    // each has keys from the system's random numbers
    Ok((0..4).map(|_| format!("{:016x}", RandomState::new().build_hasher().finish())).collect())
}

impl Setup {
    fn command(&self, port: u16, key: &str) -> Command {
        let mut command = Command::new(&self.program);
        // settings meant for other servers
        for (name, _) in std::env::vars_os() {
            if name.to_string_lossy().starts_with("LLAMA_") {
                command.env_remove(name);
            }
        }
        command.env("LLAMA_API_KEY", key);
        command.arg("--model").arg(&self.model).arg("--mmproj").arg(&self.eyes);
        command.args(["--host", "127.0.0.1", "--port", &port.to_string(), "--offline", "--no-webui", "--no-slots"]);
        // nothing is taken out of answers
        command.arg("--skip-chat-parsing");
        // how long a question may be with its answer
        let length = match self.style {
            Style::MinerU => {
                // with the marks in answers
                command.arg("--special");
                gguf::context_length(&self.model).unwrap_or(0)
            }
            Style::PaddleOcr => 8192,
        };
        command.args(["--parallel", &SLOTS.to_string(), "--no-kv-unified", "--cache-ram", "0"]);
        command.args(["--ctx-size", &(length * SLOTS).to_string()]);
        let threads = if let Place::Card { needs_pauses } = self.place {
            command.args(["--n-gpu-layers", "99"]);
            if needs_pauses && std::env::var_os(PAUSES).is_none() {
                command.env(PAUSES, "1");
            }
            4
        } else {
            command.args(["--n-gpu-layers", "0", "--device", "none", "--no-op-offload", "--no-mmproj-offload"]);
            let usable = thread::available_parallelism().map_or(1, usize::from);
            cores::physical().map_or(usable, |cores| cores.min(usable))
        };
        command.args(["--threads", &threads.to_string()]);
        command.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::piped());
        command
    }

    fn start(&self) -> Result<Server> {
        for path in [&self.program, &self.model, &self.eyes] {
            if !path.is_file() {
                return Err(Unavailable(format!("{} is missing", path.display())).into());
            }
        }
        let port = TcpListener::bind("127.0.0.1:0")?.local_addr()?.port();
        let key = secret()?;
        let mut command = self.command(port, &key);
        let said = Arc::new(Mutex::new(VecDeque::new()));
        let (give, take) = mpsc::channel();
        let heard = said.clone();
        // This thread lives as long as the server, which the system ends
        // together with the thread that started it.
        thread::Builder::new().name("llama-server".into()).spawn(move || {
            #[cfg(target_os = "linux")]
            {
                use std::os::unix::process::CommandExt;
                // SAFETY: `prctl` may be called between fork and exec.
                unsafe {
                    command.pre_exec(|| {
                        libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL);
                        Ok(())
                    })
                };
            }
            #[cfg(windows)]
            {
                use std::os::windows::process::CommandExt;
                /// Ctrl-C is for this program, which then ends the server.
                const CREATE_NEW_PROCESS_GROUP: u32 = 0x200;
                command.creation_flags(CREATE_NEW_PROCESS_GROUP);
            }
            let mut child = command.spawn();
            let output = child.as_mut().ok().and_then(|child| child.stderr.take());
            if give.send(child).is_err() {
                return;
            }
            let mut lines = output.into_iter().flat_map(|output| BufReader::new(output).split(b'\n'));
            while let Some(Ok(line)) = lines.next() {
                let mut heard = held(&heard);
                if heard.len() == 40 {
                    heard.pop_front();
                }
                heard.push_back(String::from_utf8_lossy(&line).into_owned());
            }
        })?;
        let child = take.recv()??;
        let base = format!("http://127.0.0.1:{port}");
        let end = if self.style == Style::MinerU { END } else { "" };
        let client = Client::local(format!("{base}/v1"), key, end.into(), SLOTS as usize + 1);
        let tie = Some(cores::children::tie(&child));
        let server = Server { child: Mutex::new(child), tie, said, client };
        let quick = agent(Duration::from_secs(1), Duration::from_secs(1));
        while !quick.get(format!("{base}/health")).call().is_ok_and(|answer| answer.status() == 200) {
            server.check()?;
            thread::sleep(Duration::from_millis(50));
        }
        server.check()?;
        Ok(server)
    }
}

impl Server {
    /// Fails if the server has ended.
    fn check(&self) -> Result<()> {
        let Some(status) = held(&self.child).try_wait()? else { return Ok(()) };
        let said = held(&self.said);
        let end: Vec<&str> = said.iter().map(String::as_str).collect();
        Err(Unavailable(format!("the model's server ended ({status}):\n{}", end.join("\n"))).into())
    }
}

impl Drop for Server {
    fn drop(&mut self) {
        self.tie = None;
        let mut child = held(&self.child);
        // it holds nothing that has to be kept
        let _ = child.kill();
        let _ = child.wait();
    }
}

/// The model on this computer.
pub struct Local {
    setup: Setup,
    server: Mutex<Option<Arc<Server>>>,
}

impl Local {
    pub fn new(setup: Setup) -> Self {
        Self { setup, server: Mutex::new(None) }
    }

    fn server(&self) -> Result<Arc<Server>> {
        let mut place = held(&self.server);
        if let Some(server) = &*place {
            match server.check() {
                Ok(()) => return Ok(server.clone()),
                Err(why) => LOG.warning(&format!("{why}; starting it again")),
            }
        }
        let server = cores::timed("starting the model's server", || self.setup.start())?;
        LOG.info("the model's server is ready");
        Ok(place.insert(Arc::new(server)).clone())
    }
}

impl Engine for Local {
    fn answer(&self, requests: Vec<Request>) -> Result<Vec<String>> {
        let server = self.server()?;
        server.client.answer(requests).map_err(|why| server.check().err().unwrap_or(why))
    }
}

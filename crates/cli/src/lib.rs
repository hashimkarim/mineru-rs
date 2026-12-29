//! MinerU's commands.

mod api_server;
mod args;
#[cfg(any(windows, test))]
mod expand;
mod file_parse_server;
mod hardware;
mod library;
mod models;
mod parse;
mod router;
mod say;
mod vlm_server;

use std::ffi::OsString;
use std::fmt;
use std::process::ExitCode;

use mineru::device;
use mineru::error::{Code, Error};

const KIT_HELP: &str = "\
Usage: mineru-kit [OPTIONS] COMMAND [ARGS]...

  MinerU Kit — batch parsing and service tools

Options:
  --version  Show the version and exit.
  --help     Show this message and exit.

Commands:
  parse              Parse files or directories into markdown, middle JSON,
                     or zip outputs.
  api-server         Start the self-hosted MinerU parsing API service.
  file-parse-server  Start a server that answers with the result of one file.
  vlm-server         Start the local VLM server with OpenAI-compatible chat
                     completions.
  router             Start a server that spreads files over several parse
                     servers.
  models             Download, inspect, and verify local MinerU models.
  hardware           Detect recommended tiers or inspect hardware and runtime
                     information.
  version            Print the version of MinerU.
";

/// Lets the allocator keep the memory of large tensors, which are made again
/// for every page.
fn keep_memory() {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    // SAFETY: sets two numbers of the allocator.
    unsafe {
        libc::mallopt(libc::M_MMAP_THRESHOLD, 1 << 30);
        libc::mallopt(libc::M_TRIM_THRESHOLD, 1 << 29);
    }
}

/// Why a command of `mineru-kit` ends.
#[derive(Debug)]
enum End {
    /// The command line cannot be understood.
    Misuse(String),
    Failed(Error),
}

impl fmt::Display for End {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Misuse(message) => f.write_str(message),
            Self::Failed(e) => e.fmt(f),
        }
    }
}

impl<E: Into<Error>> From<E> for End {
    fn from(e: E) -> Self {
        Self::Failed(e.into())
    }
}

fn misuse(message: String) -> End {
    End::Misuse(message)
}

fn usage(message: String) -> Error {
    Error::new(Code::InvalidRequest, message)
}

/// Says which commands there are, as Click does if none was given.
fn no_command(help: &str) -> ExitCode {
    eprint!("{}", say::help(help));
    ExitCode::from(2)
}

/// Some commands have programs of their own, which are links to this one, or
/// start it on Windows.
fn command_of(program: &str) -> &'static [&'static str] {
    match std::path::Path::new(program).file_stem().and_then(|name| name.to_str()) {
        Some("mineru-api") => &["api-server"],
        Some("mineru-models-download") => &["models", "download"],
        Some("mineru-openai-server") => &["vlm-server"],
        Some("mineru-router") => &["router"],
        _ => &[],
    }
}

/// Whether the program is `mineru`, which is a link too.
fn is_library(program: &str) -> bool {
    std::path::Path::new(program).file_stem().is_some_and(|name| name == "mineru")
}

/// `mineru-kit`, and `mineru`
pub fn kit() -> ExitCode {
    let status = run();
    mineru::apart::finish();
    status
}

fn run() -> ExitCode {
    // Before anything else, while there is one thread.
    vision::prepare();
    keep_memory();
    if let Some(status) = mineru::apart::work() {
        return status;
    }
    cores::children::keep_output();
    let args: Vec<OsString> = std::env::args_os().collect();
    #[cfg(windows)]
    let args = {
        let mut args = args;
        // `crates/launcher` runs this for the other names.
        if args.len() > 2 && args[1] == "run-as" {
            args.drain(..2);
        }
        expand::words(args, &|name| std::env::var(name).ok())
    };
    let (program, args) =
        args.split_first().map_or(("", &[][..]), |(own, rest)| (own.to_str().unwrap_or_default(), rest));
    let mut words = command_of(program).to_vec();
    if words.is_empty() && !is_library(program) && args.first().is_some_and(|word| word == "parse") {
        // Files may have names that are no text.
        return ended(parse::run(&args[1..]));
    }
    for word in args {
        let Some(word) = word.to_str() else {
            return ended(Err(misuse(format!("Not text: '{}'", word.display()))));
        };
        words.push(word);
    }
    if is_library(program) && words.first() != Some(&"library-server") {
        return library::run(&words);
    }
    let result = match words[..] {
        [] => Ok(no_command(KIT_HELP)),
        ["--help", ..] => {
            print!("{}", say::help(KIT_HELP));
            Ok(ExitCode::SUCCESS)
        }
        // the same as of `mineru`
        ["--version" | "version", ..] => return library::run(&words),
        ["api-server", ref rest @ ..] => api_server::run(rest),
        ["file-parse-server", ref rest @ ..] => file_parse_server::run(rest),
        ["vlm-server", ref rest @ ..] => vlm_server::run(rest),
        ["router", ref rest @ ..] => router::run(rest),
        ["library-server"] => library::serve().map_err(End::from),
        [device::COMMAND, model, card] => device::run_measurement(model, card).map_err(|e| Error::failed(e).into()),
        ["models", ref rest @ ..] => models::run(rest),
        ["hardware", ref rest @ ..] => hardware::run(rest),
        [other, ..] => Err(misuse(format!("No such command '{other}'."))),
    };
    ended(result)
}

/// How the program ends, after it said why it failed.
fn ended(result: Result<ExitCode, End>) -> ExitCode {
    result.unwrap_or_else(|end| {
        match &end {
            End::Misuse(message) => eprintln!("Error: {message}"),
            End::Failed(e) => eprintln!("{} {e}", say::say!("Error:")),
        }
        ExitCode::from(if matches!(end, End::Misuse(_)) { 2 } else { 1 })
    })
}

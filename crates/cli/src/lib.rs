//! MinerU's commands.

mod api_server;
mod args;
mod file_parse_server;
mod models;
mod parse;
mod router;
mod vlm_server;

use std::process::ExitCode;

use mineru::error::{Code, Error};

const VERSION: &str = "4.5.6";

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
  version            Print the version.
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

fn usage(message: String) -> Error {
    Error::new(Code::InvalidRequest, message)
}

/// Some commands have programs of their own, which are links to this one.
fn command_of(program: &str) -> &'static [&'static str] {
    match std::path::Path::new(program).file_stem().and_then(|name| name.to_str()) {
        Some("mineru-api") => &["api-server"],
        Some("mineru-models-download") => &["models", "download"],
        Some("mineru-openai-server") => &["vlm-server"],
        Some("mineru-router") => &["router"],
        _ => &[],
    }
}

/// `mineru-kit`
pub fn kit() -> ExitCode {
    // Before anything else, while there is one thread.
    vision::prepare();
    keep_memory();
    let args: Vec<String> = std::env::args().collect();
    let mut args = args.iter().map(String::as_str);
    let mut words = command_of(args.next().unwrap_or_default()).to_vec();
    words.extend(args);
    let result = match words[..] {
        [] | ["--help", ..] => {
            print!("{KIT_HELP}");
            Ok(ExitCode::SUCCESS)
        }
        ["--version" | "version", ..] => {
            println!("mineru {VERSION}");
            Ok(ExitCode::SUCCESS)
        }
        ["parse", ref rest @ ..] => parse::run(rest),
        ["api-server", ref rest @ ..] => api_server::run(rest),
        ["file-parse-server", ref rest @ ..] => file_parse_server::run(rest),
        ["vlm-server", ref rest @ ..] => vlm_server::run(rest),
        ["router", ref rest @ ..] => router::run(rest),
        ["models", ref rest @ ..] => models::run(rest),
        [other, ..] => Err(usage(format!("No such command '{other}'."))),
    };
    result.unwrap_or_else(|e| {
        eprintln!("Error: {e}");
        ExitCode::FAILURE
    })
}

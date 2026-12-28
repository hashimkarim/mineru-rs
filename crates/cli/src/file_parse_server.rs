//! `mineru-kit file-parse-server`: the port of
//! `kit/commands/file_parse_server.py`.

use std::process::ExitCode;

use mineru::error::{Error, Result};
use server::file_parse::{self, Setup};
use url::Url;

use crate::api_server::number;
use crate::args::{Args, Opt};
use crate::{End, misuse, usage};

const HELP: &str = "\
Usage: mineru-kit file-parse-server [OPTIONS]

  Start a server that takes one file per request and answers with the result.
  Another parse server does the work.

Options:
  --api-url TEXT                  Upstream Tasks API base URL  [required]
                                  [env var: MINERU_API_URL]
  --api-key TEXT                  Upstream Bearer API key
                                  [env var: MINERU_API_KEY]
  --host TEXT                     Server host  [default: 127.0.0.1]
  --port INTEGER                  Server port  [default: 8003]
  --state-dir PATH                File parse recovery state directory
  --retention-seconds INTEGER     Terminal retention seconds (default 86400; 0
                                  disables collection)
  --help                          Show this message and exit.
";

const OPTIONS: &[Opt] = &[
    Opt { names: &["--api-url"], has_value: true },
    Opt { names: &["--api-key"], has_value: true },
    Opt { names: &["--host"], has_value: true },
    Opt { names: &["--port"], has_value: true },
    Opt { names: &["--state-dir"], has_value: true },
    Opt { names: &["--retention-seconds"], has_value: true },
    Opt { names: &["--help"], has_value: false },
];

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    let args = Args::read(words, OPTIONS)?;
    if args.has("--help") {
        print!("{}", crate::say::help(HELP));
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(word) = args.rest.first() {
        return Err(misuse(format!("Got unexpected extra argument ({word})")));
    }
    let given = |name: &str, variable: &str| {
        let own = || pyext::env::var(variable).filter(|own| !own.is_empty());
        args.value(name).map(String::from).or_else(own)
    };
    let url = given("--api-url", "MINERU_API_URL").ok_or_else(|| misuse("Missing option '--api-url'.".into()))?;
    let is_plain = Url::parse(&url).is_ok_and(|url| url.query().is_none() && url.fragment().is_none());
    if !is_plain || client::origin(&url).is_none() {
        return Err(usage("The API URL must be one of HTTP(S) without a password, query or fragment".into()).into());
    }
    let key = given("--api-key", "MINERU_API_KEY").unwrap_or_default();
    if key.contains(['\r', '\n']) {
        return Err(usage("The API key must not contain line breaks".into()).into());
    }
    let port = number(&args, "--port", 8003, 1)?;
    let setup = Setup {
        host: args.value("--host").unwrap_or("127.0.0.1").into(),
        port,
        url,
        key,
        folder: args.value("--state-dir").map_or_else(|| config::home().join("file-parse"), config::expand),
        retention: number(&args, "--retention-seconds", 86400, 0)?,
    };
    file_parse::run(&setup).map_err(Error::failed)?;
    Ok(ExitCode::SUCCESS)
}

//! `mineru-kit router`: the port of `kit/router/cli.py`.

use std::process::ExitCode;

use blocks::document::Tier;
use mineru::error::{Error, Result};
use server::router::{self, Setup, WorkerSetup, normalize_url};

use crate::api_server::{number, retention};
use crate::args::{Args, Opt};
use crate::say::say;
use crate::{End, misuse, usage};

const HELP: &str = "\
Usage: mineru-kit router [OPTIONS]

  Start a server that spreads files over several parse servers.

Options:
  --host TEXT                     Server host  [default: 127.0.0.1]
  --port INTEGER                  Server port  [default: 8002]
  --upstream-url TEXT             Existing MinerU V1 API base URL; repeat to
                                  add upstreams
  --local-gpus TEXT               Local workers: auto, inherit, none, or GPU
                                  CSV  [default: auto]
  --worker-host TEXT              Host for managed api-server workers
                                  [default: 127.0.0.1]
  --worker-tier TEXT              Managed worker tier ceiling: auto, flash,
                                  basic, standard, advanced  [default: auto]
  --worker-concurrency INTEGER    Concurrency per managed worker  [default: 1]
  --task-timeout INTEGER          Maximum execution seconds per file
                                  [default: 3600]
  --retention-seconds INTEGER     Terminal retention seconds (default 86400; 0
                                  disables collection)
                                  [env var: MINERU_API_RETENTION_SECONDS]
  --preload-models                Preload models in managed workers
  --admin-api-key TEXT            Bearer key enabling Router upstream
                                  management APIs
                                  [env var: MINERU_ROUTER_ADMIN_API_KEY]
  --help                          Show this message and exit.
";

const fn with_value(names: &'static [&'static str]) -> Opt {
    Opt { names, has_value: true }
}

const OPTIONS: &[Opt] = &[
    with_value(&["--host"]),
    with_value(&["--port"]),
    with_value(&["--upstream-url"]),
    with_value(&["--local-gpus"]),
    with_value(&["--worker-host"]),
    with_value(&["--worker-tier"]),
    with_value(&["--worker-concurrency"]),
    with_value(&["--task-timeout"]),
    with_value(&["--retention-seconds"]),
    Opt { names: &["--preload-models"], has_value: false },
    with_value(&["--admin-api-key"]),
    Opt { names: &["--help"], has_value: false },
];

/// The workers to start: the name of each and its graphics card.
fn read_cards(given: &str) -> Result<Vec<(String, Option<String>)>> {
    match given.trim().to_lowercase().as_str() {
        "none" => return Ok(Vec::new()),
        "inherit" => return Ok(vec![("local-inherit-1".into(), None)]),
        "auto" => return Ok(vec![("local-cpu-1".into(), None)]),
        _ => {}
    }
    let cards = given.split(',').map(str::trim).filter(|card| !card.is_empty());
    let cards: Vec<_> =
        cards.enumerate().map(|(at, card)| (format!("local-{card}-{}", at + 1), Some(card.into()))).collect();
    if cards.is_empty() {
        return Err(usage("--local-gpus must be auto, inherit, none, or a non-empty CSV".into()));
    }
    Ok(cards)
}

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    let args = Args::read(words, OPTIONS)?;
    if args.has("--help") {
        print!("{}", crate::say::help(HELP));
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(word) = args.rest.first() {
        return Err(misuse(format!("Got unexpected extra argument ({word})")));
    }
    let tier = args.value("--worker-tier").unwrap_or("auto");
    if tier != "auto" && Tier::named(tier).is_none() {
        let known = "auto, flash, basic, standard, advanced";
        return Err(
            usage(say!("Unsupported worker tier '{tier}'. Supported tiers: {tiers}", tier, tiers = known)).into()
        );
    }
    let mut urls = Vec::new();
    for url in args.values("--upstream-url") {
        let wrong = || usage("Upstream must be an HTTP(S) base URL without credentials, query, or fragment".into());
        let url = normalize_url(url).ok_or_else(wrong)?;
        if !urls.contains(&url) {
            urls.push(url);
        }
    }
    let retention = retention(&args)?;
    let setup = WorkerSetup {
        program: std::env::current_exe().and_then(|path| path.canonicalize()).map_err(Error::failed)?,
        host: args.value("--worker-host").unwrap_or("127.0.0.1").into(),
        tier: tier.into(),
        concurrency: number(&args, "--worker-concurrency", 1, 1)?,
        task_timeout: number(&args, "--task-timeout", 3600, 1)?,
        retention,
        loads_models: args.has("--preload-models"),
        card: None,
    };
    let cards = read_cards(args.value("--local-gpus").unwrap_or("auto"))?;
    let workers = cards.into_iter().map(|(id, card)| (id, WorkerSetup { card, ..setup.clone() })).collect();
    let own = pyext::env::var("MINERU_ROUTER_ADMIN_API_KEY");
    let setup = Setup {
        host: args.value("--host").unwrap_or("127.0.0.1").into(),
        port: number(&args, "--port", 8002, 0)?,
        urls,
        workers,
        retention,
        folder: None,
        key: args.value("--admin-api-key").map(String::from).or(own).unwrap_or_default().trim().into(),
    };
    router::run(setup).map_err(Error::failed)?;
    Ok(ExitCode::SUCCESS)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cards() {
        let names = |given| read_cards(given).unwrap().into_iter().map(|(name, _)| name).collect::<Vec<_>>();
        assert_eq!(names("AUTO"), ["local-cpu-1"]);
        assert_eq!(names(" 0, ,2"), ["local-0-1", "local-2-2"]);
        assert!(names("none").is_empty() && read_cards(" ,").is_err());
    }
}

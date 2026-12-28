//! `mineru-kit api-server`: the port of `kit/commands/api_server.py` and of
//! the command in `parser/api_server.py`.

use std::path::PathBuf;
use std::process::ExitCode;
use std::time::Duration;

use blocks::document::Tier;
use mineru::error::{Error, Result};
use mineru::{device, settings};
use pyext::log;
use server::{Place, Settings, usual_tiers};

use crate::args::{Args, Opt};
use crate::{End, misuse, usage};

const HELP: &str = "\
Usage: mineru-kit api-server [OPTIONS]

  Start the self-hosted MinerU parsing API service.

Options:
  --host TEXT                     Server host  [default: 127.0.0.1]
  --port INTEGER                  Server port  [default: 8000]
  --upload-dir TEXT               Upload directory
  --tier TEXT                     PDF/image tier ceiling: flash, basic,
                                  standard, advanced; or auto  [default: auto]
  --retention-seconds INTEGER     Terminal retention seconds (default 86400; 0
                                  disables collection)
                                  [env var: MINERU_API_RETENTION_SECONDS]
  --concurrency INTEGER           Maximum concurrent parse jobs  [default: 1]
  --task-timeout INTEGER          Maximum execution seconds per file
                                  [default: 3600]
  --url-timeout INTEGER           Timeout for URL source downloads
                                  [default: 60]
  --max-url-bytes INTEGER         Maximum bytes downloaded for URL sources
                                  [default: 209715200]
  --allow-http-source             Allow URL sources to use plain HTTP
  --disable-image-analysis        Disable image analysis
  --preload-models                Initialize the models at startup
  --api-key TEXT                  Optional fixed API key
  --vlm-server-url TEXT           Remote VLM URL; empty value selects local VLM
  --vlm-api-key TEXT              Bearer key for the remote VLM server
  --vlm-model TEXT                Remote VLM model name; empty value enables
                                  discovery
  --vlm-http-timeout INTEGER      VLM HTTP timeout in seconds (default: 600)
  --vlm-max-concurrency INTEGER   VLM inference concurrency (default: 100)
  --log-level TEXT                API service log level: critical, error,
                                  warning, info, debug, trace; default: global
                                  log.level
  --help                          Show this message and exit.
";

const fn with_value(names: &'static [&'static str]) -> Opt {
    Opt { names, has_value: true }
}

const fn flag(names: &'static [&'static str]) -> Opt {
    Opt { names, has_value: false }
}

const OPTIONS: &[Opt] = &[
    with_value(&["--host"]),
    with_value(&["--port"]),
    with_value(&["--upload-dir"]),
    with_value(&["--tier"]),
    with_value(&["--retention-seconds"]),
    with_value(&["--concurrency"]),
    with_value(&["--task-timeout"]),
    with_value(&["--url-timeout"]),
    with_value(&["--max-url-bytes"]),
    flag(&["--allow-http-source"]),
    flag(&["--disable-image-analysis"]),
    flag(&["--preload-models"]),
    with_value(&["--api-key"]),
    with_value(&["--vlm-server-url"]),
    with_value(&["--vlm-api-key"]),
    with_value(&["--vlm-model"]),
    with_value(&["--vlm-http-timeout"]),
    with_value(&["--vlm-max-concurrency"]),
    with_value(&["--log-level"]),
    flag(&["--help"]),
];

/// A whole number that is not less than `least`.
pub fn number<T: std::str::FromStr + PartialOrd>(args: &Args, name: &str, usual: T, least: T) -> Result<T, End> {
    let Some(value) = args.value(name) else { return Ok(usual) };
    let number = value.trim().parse().ok().filter(|number| *number >= least);
    number.ok_or_else(|| misuse(format!("Invalid value for '{name}': '{value}'.")))
}

/// How long results are kept.
pub fn retention(args: &Args) -> Result<u64, End> {
    const NAME: &str = "MINERU_API_RETENTION_SECONDS";
    let own = pyext::env::var(NAME).filter(|_| !args.has("--retention-seconds"));
    match own.map(|own| own.trim().parse()) {
        Some(own) => own.map_err(|_| usage(format!("{NAME} must be a non-negative integer")).into()),
        None => number(args, "--retention-seconds", 86400, 0),
    }
}

pub fn set_log_level(args: &Args) -> Result<(), End> {
    let Some(level) = args.value("--log-level") else { return Ok(()) };
    match level.to_lowercase().as_str() {
        level @ ("critical" | "error" | "warning" | "info" | "debug") => log::set_level(&level.to_uppercase()),
        "trace" => log::set_level("DEBUG"),
        _ => return Err(usage(format!("Invalid value for '--log-level': '{level}'.")).into()),
    }
    Ok(())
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
    let mut config = settings::load()?;
    set_log_level(&args)?;
    let vlm = &mut config.model.vlm;
    let texts = [
        ("--vlm-server-url", &mut vlm.server_url),
        ("--vlm-api-key", &mut vlm.api_key),
        ("--vlm-model", &mut vlm.model),
    ];
    for (name, place) in texts {
        if let Some(value) = args.value(name) {
            *place = value.into();
        }
    }
    vlm.http_timeout = number(&args, "--vlm-http-timeout", vlm.http_timeout, 1)?;
    vlm.max_concurrency = number(&args, "--vlm-max-concurrency", vlm.max_concurrency, 1)?;
    let tier = args.value("--tier").unwrap_or("auto").trim().to_lowercase();
    let tiers = if tier == "auto" {
        let selection = device::selection(&settings::store(&config));
        usual_tiers(cores::usable(), selection.card.is_some()).to_vec()
    } else {
        let best = Tier::named(&tier).ok_or_else(|| usage(format!("Unsupported tier: {tier}")))?;
        Tier::ALL.into_iter().take_while(|tier| *tier as u8 <= best as u8).collect()
    };
    let best = *tiers.last().unwrap_or(&Tier::Flash);
    let mut options = settings::options(&config, best)?;
    options.describes_pictures = !args.has("--disable-image-analysis");
    let models = settings::models(&config, best)?;
    let settings = Settings {
        tiers,
        is_automatic: tier == "auto",
        concurrency: number(&args, "--concurrency", 1, 1)?,
        task_timeout: Duration::from_secs(number(&args, "--task-timeout", 3600, 1)?),
        url_timeout: Duration::from_secs(number(&args, "--url-timeout", 60, 1)?),
        max_url_bytes: number(&args, "--max-url-bytes", 209_715_200, 0)?,
        allows_http: args.has("--allow-http-source"),
        options,
        delimiters: settings::delimiters(&config),
    };
    let place = Place {
        host: args.value("--host").unwrap_or("127.0.0.1").into(),
        port: number(&args, "--port", 8000, 0)?,
        folder: args.value("--upload-dir").filter(|folder| !folder.is_empty()).map(PathBuf::from),
        retention: retention(&args)?,
        key: args.value("--api-key").unwrap_or_default().into(),
    };
    server::run_api(&place, settings, models, args.has("--preload-models")).map_err(Error::failed)?;
    Ok(ExitCode::SUCCESS)
}

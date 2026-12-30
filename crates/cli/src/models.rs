//! `mineru-kit models`: the port of `kit/commands/models.py`.

use std::process::ExitCode;

use blocks::document::Tier;
use config::{LargeEngine, SmallBackend};
use fetch::{LARGE, LARGE_TORCH, PADDLE, REPOS, Repo, SMALL, SMALL_TORCH, Source};
use mineru::error::{Error, Result};

use crate::args::{Args, Opt};
use mineru::settings;

use crate::say::say;
use crate::{End, misuse, no_command, usage};

const HELP: &str = "\
Usage: mineru-kit models [OPTIONS] COMMAND [ARGS]...

  Download, inspect, and verify local MinerU models.

Options:
  --help  Show this message and exit.

Commands:
  download  Download an explicit repo or the tier resources required by the
            current backend combination.
  show      Show configuration sources, effective backends, and tier
            resources.
  verify    Verify local resources for an explicit repo or the current backend
            combination.
";

const DOWNLOAD_HELP: &str = "\
Usage: mineru-kit models download [OPTIONS] [REPO]

  Download an explicit repo or the tier resources required by the current
  backend combination.

Arguments:
  REPO  Model repo: MinerU-4.5_models_torch, MinerU-4.5_models_onnx, or a VLM
        repo

Options:
  --tier TEXT           Model tier to prepare: basic, standard or paddleocr-vl
  --small-backend TEXT  Small model backend: auto, onnx, torch. Ignored when
                        REPO is given.
  --vlm-engine TEXT     Local VLM engine: auto, llama-cpp, vllm, lmdeploy, mlx.
                        Ignored when REPO is given.
  -s, --source TEXT     Model source: auto, huggingface, or modelscope
  -v, --verbose         Verbose output
  --help                Show this message and exit.
";

const SHOW_HELP: &str = "\
Usage: mineru-kit models show [OPTIONS]

  Show configuration sources, effective backends, and tier resources.

Options:
  --small-backend TEXT  Small model backend: auto, onnx, torch.
  --vlm-engine TEXT     Local VLM engine: auto, llama-cpp, vllm, lmdeploy, mlx.
  --help                Show this message and exit.
";

const VERIFY_HELP: &str = "\
Usage: mineru-kit models verify [OPTIONS] [REPO]

  Verify local resources for an explicit repo or the current backend
  combination.

Arguments:
  REPO  Optional model repo name

Options:
  --tier TEXT           Optional model tier: basic, standard or paddleocr-vl
  --small-backend TEXT  Small model backend: auto, onnx, torch. Ignored when
                        REPO is given.
  --vlm-engine TEXT     Local VLM engine: auto, llama-cpp, vllm, lmdeploy, mlx.
                        Ignored when REPO is given.
  --help                Show this message and exit.
";

const OPTIONS: &[Opt] = &[
    Opt { names: &["--small-backend"], has_value: true },
    Opt { names: &["--vlm-engine"], has_value: true },
    Opt { names: &["--help"], has_value: false },
    Opt { names: &["--tier"], has_value: true },
    Opt { names: &["-s", "--source"], has_value: true },
    Opt { names: &["-v", "--verbose"], has_value: false },
];

/// The tiers that a server can be set up for.
const TIERS: [&str; 2] = ["basic", "standard"];

/// What runs the models.
struct Backends {
    small: SmallBackend,
    /// `None` for a server elsewhere.
    large: Option<LargeEngine>,
}

impl Backends {
    fn read(args: &Args, config: &config::Config) -> Result<Self> {
        let model = &config.model;
        let small = match args.value("--small-backend") {
            Some(name) => SmallBackend::named(name).ok_or_else(|| {
                usage(format!("Unsupported small model backend '{name}'. Expected one of: auto, onnx, torch."))
            })?,
            None => model.small_backend,
        };
        let large = match args.value("--vlm-engine") {
            Some(name) => Some(LargeEngine::named(name).ok_or_else(|| {
                let known = "auto, llama-cpp, vllm, lmdeploy, mlx";
                usage(format!("Unsupported VLM engine '{name}'. Expected one of: {known}."))
            })?),
            None if model.vlm.server_url.is_empty() => Some(model.vlm.engine),
            None => None,
        };
        let known = |engine| if engine == LargeEngine::Auto { LargeEngine::LlamaCpp } else { engine };
        let small = if small == SmallBackend::Auto { SmallBackend::Onnx } else { small };
        Ok(Self { small, large: large.map(known) })
    }

    /// The models for a tier.
    fn repos(&self, tier: &str) -> Result<Vec<&'static Repo>> {
        let name = pyext::strip(tier).to_lowercase();
        if name == Tier::PaddleOcrVl.name() {
            return Ok(vec![&SMALL, &PADDLE]);
        }
        if !TIERS.contains(&name.as_str()) {
            let known = TIERS.join(", ");
            return Err(usage(format!("Unsupported model tier '{tier}'. Supported model tiers: {known}.")));
        }
        let mut repos = vec![if self.small == SmallBackend::Torch { &SMALL_TORCH } else { &SMALL }];
        match self.large {
            Some(LargeEngine::LlamaCpp) if name == "standard" => repos.push(&LARGE),
            Some(_) if name == "standard" => repos.push(&LARGE_TORCH),
            _ => {}
        }
        Ok(repos)
    }
}

fn repo(name: &str) -> Result<&'static Repo> {
    fetch::repo(name).ok_or_else(|| {
        let known: Vec<&str> = REPOS.iter().map(|repo| repo.name).collect();
        usage(format!("Unsupported model repo '{name}'. Available repos: {}.", known.join(", ")))
    })
}

fn download(args: &Args, config: &config::Config) -> Result<ExitCode, End> {
    let mut store = settings::store(config);
    if store.source == Source::Local {
        store.source = Source::Auto;
    }
    if let Some(name) = args.value("--source") {
        store.source = Source::named(name).filter(|source| *source != Source::Local).ok_or_else(|| {
            let expected = "auto, huggingface, modelscope";
            usage(say!("Unsupported source '{source}'. Expected one of: {expected}.", source = name, expected))
        })?;
    }
    let (repos, label) = match (args.rest.first(), args.value("--tier")) {
        (Some(_), Some(_)) => return Err(usage(say!("Pass either a model repo name or --tier, not both.")).into()),
        (None, None) => return Err(usage(say!("Pass a model repo name or --tier.")).into()),
        (Some(name), None) => {
            let repo = repo(name)?;
            (vec![repo], repo.name.to_string())
        }
        (None, Some(tier)) => (Backends::read(args, config)?.repos(tier)?, say!("tier {tier}", tier)),
    };
    for repo in repos {
        let failed = |e| Error::failed(format!("Failed to download {}: {e}", repo.name));
        let place = store.fetch(repo).map_err(failed)?;
        if args.has("--verbose") {
            println!("{}: {}", repo.name, place.display());
        }
    }
    println!("{}", say!("Downloaded models for {label}.", label));
    Ok(ExitCode::SUCCESS)
}

fn show(args: &Args, loaded: &config::Loaded) -> Result<ExitCode, End> {
    let model = &loaded.config.model;
    let backends = Backends::read(args, &loaded.config)?;
    let source = std::env::var("MINERU_MODEL_SOURCE").ok().filter(|source| !source.is_empty());
    println!("{}", say!("Config: {path}", path = loaded.file.display()));
    println!("{}", say!("Config exists: {value}", value = loaded.has_file));
    println!("MINERU_MODEL_SOURCE={}", source.as_deref().unwrap_or("(unset)"));
    for (name, value) in [
        ("base_dir", model.base_dir.as_str()),
        ("source", &model.source),
        ("small_backend", model.small_backend.name()),
        ("onnx_device", model.onnx_device.name()),
        ("vlm.engine", model.vlm.engine.name()),
    ] {
        println!("model.{name}: {value}");
        println!("model.{name}.source: {}", loaded.source(&format!("model.{name}")).name());
    }
    println!("{}", say!("Effective small backend: {backend}", backend = backends.small.name()));
    let engine = backends.large.map_or("http-client", LargeEngine::name);
    println!("{}", say!("Effective VLM engine: {engine}", engine));
    println!("{}", say!("Repos:"));
    let store = settings::store(&loaded.config);
    for repo in REPOS {
        let state = if store.missing(repo, false).is_empty() { say!("ready") } else { say!("missing") };
        println!("  {}: {state} ({})", repo.name, store.place(repo).display());
    }
    println!("{}", say!("Model tiers:"));
    for tier in TIERS {
        let names: Vec<&str> = backends.repos(tier)?.iter().map(|repo| repo.name).collect();
        println!("  {tier}: {}", names.join(", "));
    }
    Ok(ExitCode::SUCCESS)
}

fn verify(args: &Args, config: &config::Config) -> Result<ExitCode, End> {
    let repos = match (args.rest.first(), args.value("--tier")) {
        (Some(_), Some(_)) => return Err(usage(say!("Pass either a model repo name or --tier, not both.")).into()),
        (Some(name), None) => vec![repo(name)?],
        (None, tier) => Backends::read(args, config)?.repos(tier.unwrap_or("standard"))?,
    };
    let store = settings::store(config);
    let mut is_good = true;
    for repo in repos {
        let missing = store.missing(repo, true);
        if missing.is_empty() {
            println!("{}", say!("{repo}: ok", repo = repo.name));
        } else {
            is_good = false;
            println!(
                "{}",
                say!("{repo}: missing key paths: {missing}", repo = repo.name, missing = missing.join(", "))
            );
        }
    }
    Ok(if is_good { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    // the options of each command, from the start of the list
    let (help, options, most) = match words.first() {
        None => return Ok(no_command(HELP)),
        Some(&"--help") => {
            print!("{}", crate::say::help(HELP));
            return Ok(ExitCode::SUCCESS);
        }
        Some(&"download") => (DOWNLOAD_HELP, OPTIONS, 1),
        Some(&"show") => (SHOW_HELP, &OPTIONS[..3], 0),
        Some(&"verify") => (VERIFY_HELP, &OPTIONS[..4], 1),
        Some(other) => return Err(misuse(format!("No such command '{other}'."))),
    };
    let args = Args::read(&words[1..], options)?;
    if args.has("--help") {
        print!("{}", crate::say::help(help));
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(extra) = args.rest.get(most) {
        return Err(misuse(format!("Got unexpected extra argument ({extra})")));
    }
    let loaded = settings::load_with_sources()?;
    match words[0] {
        "download" => download(&args, &loaded.config),
        "show" => show(&args, &loaded),
        _ => verify(&args, &loaded.config),
    }
}

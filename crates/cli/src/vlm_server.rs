//! `mineru-kit vlm-server`: llama.cpp's server with the settings that the
//! large model needs, as far as the user has not set them. The port of
//! `kit/vlm_server/llama_cpp_server.py`.

use std::cell::Cell;
use std::path::Path;
use std::process::{Command, ExitCode};

use fetch::{LARGE, LARGE_FILES, Source};
use mineru::error::{Error, Result};

use mineru::{device, settings};

use crate::say::say;
use crate::{End, misuse, usage};

const HELP: &str = "\
Usage: mineru-kit vlm-server [OPTIONS]

  Start the local VLM server with OpenAI-compatible chat completions.
  Other options are given to llama-server.

Options:
  --engine TEXT  VLM serving engine: auto, llama-cpp [default: auto]
  --help         Show this message and exit.
";

// All spellings of an option count: the last one wins, so that a default after
// one that was overlooked would replace it.
const GRAMMAR: &[&str] = &["--grammar", "--grammar-file", "-j", "--json-schema", "-jf", "--json-schema-file"];
const MODEL: &[&str] = &["-m", "--model", "-hf", "-hfr", "--hf-repo", "-mu", "--model-url", "-dr", "--docker-repo"];
const MODEL_VARIABLES: &[&str] =
    &["LLAMA_ARG_MODEL", "LLAMA_ARG_HF_REPO", "LLAMA_ARG_MODEL_URL", "LLAMA_ARG_DOCKER_REPO"];
/// With these the server finds models by itself.
const ROUTER: &[&str] = &["--models-dir", "--models-preset"];
const ROUTER_VARIABLES: &[&str] = &["LLAMA_ARG_MODELS_DIR", "LLAMA_ARG_MODELS_PRESET"];
const EYES: &[&str] = &["-mm", "--mmproj", "-mmu", "--mmproj-url"];
const EYES_VARIABLES: &[&str] = &["LLAMA_ARG_MMPROJ", "LLAMA_ARG_MMPROJ_URL"];
const LAYERS: &[&str] = &["--n-gpu-layers", "-ngl", "--gpu-layers"];
const DEVICE: &[&str] = &["--device", "-dev"];
const EYES_DEVICE: &[&str] = &["--mmproj-device", "-mmdev"];
const OFFLOADS: &[&str] = &["--mmproj-offload", "--no-mmproj-offload"];
const KV_UNIFIED: &[&str] = &["-kvu", "--kv-unified", "-no-kvu", "--no-kv-unified"];
/// Say something and end; they need no model.
const QUESTIONS: &[&str] =
    &["-h", "--help", "--usage", "--version", "-cl", "--cache-list", "--completion-bash", "--list-devices"];
const SECRETS: &[&str] = &["--api-key", "-hft", "--hf-token"];

const SLOTS: u32 = 4;

/// Where the model runs.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    Cpu,
    Gpu,
    /// The part for pictures on a graphics card, the rest where it was said.
    OnlyEyes,
}

/// The options for the server, and the variables that count for them.
struct Options<'a> {
    args: Vec<String>,
    variable: &'a dyn Fn(&str) -> Option<String>,
    /// Whether the other models run on a graphics card; may be told to use
    /// only what is on this computer to find out.
    has_card: &'a dyn Fn(bool) -> bool,
}

impl Options<'_> {
    fn has(&self, names: &[&str]) -> bool {
        self.args.iter().any(|arg| names.contains(&arg.split_once('=').map_or(arg.as_str(), |(name, _)| name)))
    }

    /// A variable that is set to something.
    fn set(&self, name: &str) -> Option<String> {
        (self.variable)(name).filter(|value| !value.is_empty())
    }

    fn has_variable(&self, names: &[&str]) -> bool {
        names.iter().any(|name| self.set(name).is_some())
    }

    /// The value that was given last.
    fn value(&self, names: &[&str]) -> Option<&str> {
        let mut found = None;
        for (at, arg) in self.args.iter().enumerate() {
            match arg.split_once('=') {
                Some((name, value)) if names.contains(&name) => found = Some(value),
                _ if names.contains(&arg.as_str()) => {
                    found = self.args.get(at + 1).map(String::as_str).or(found);
                }
                _ => {}
            }
        }
        found
    }

    fn add(&mut self, args: &[&str]) {
        self.args.extend(args.iter().map(|arg| arg.to_string()));
    }

    /// Replaces an option in all its spellings.
    fn replace(&mut self, names: &[&str], value: &str) {
        let mut kept = Vec::new();
        let mut args = std::mem::take(&mut self.args).into_iter();
        while let Some(arg) = args.next() {
            if names.contains(&arg.as_str()) {
                args.next();
            } else if !arg.split_once('=').is_some_and(|(name, _)| names.contains(&name)) {
                kept.push(arg);
            }
        }
        self.args = kept;
        self.add(&[names[0], value]);
    }

    fn layers(&self) -> Option<String> {
        self.value(LAYERS).map(String::from).or_else(|| self.set("LLAMA_ARG_N_GPU_LAYERS"))
    }

    fn device(&self) -> Option<String> {
        self.value(DEVICE).map(String::from).or_else(|| self.set("LLAMA_ARG_DEVICE"))
    }

    fn is_offline(&self) -> bool {
        self.has(&["--offline"])
            || (self.variable)("LLAMA_ARG_OFFLINE").is_some_and(|v| matches!(&*v, "1" | "true" | "on" | "enabled"))
    }

    fn has_offload(&self) -> bool {
        self.has(OFFLOADS) || self.has_variable(&["LLAMA_ARG_MMPROJ_OFFLOAD"])
    }

    fn place(&self) -> Result<Place> {
        let asked = self.args.iter().rev().find(|arg| OFFLOADS.contains(&arg.as_str())).map(|arg| arg == OFFLOADS[0]);
        let offload = self.set("LLAMA_ARG_MMPROJ_OFFLOAD").map(|value| value.to_lowercase());
        let asked = asked.or(offload.map(|v| matches!(v.as_str(), "1" | "true" | "yes" | "on")));
        let eyes = self.value(EYES_DEVICE).map(String::from).or_else(|| self.set("MTMD_BACKEND_DEVICE"));
        if eyes.as_deref() != Some("none") && (asked == Some(true) || eyes.is_some() && asked != Some(false)) {
            return Ok(Place::OnlyEyes);
        }
        let backend = (self.variable)("MINERU_LLAMA_CPP_BACKEND");
        let backend = backend.as_deref().unwrap_or("auto");
        if !matches!(backend, "auto" | "cpu" | "vulkan" | "metal") {
            return Err(usage("MINERU_LLAMA_CPP_BACKEND must be auto, cpu, vulkan or metal".into()));
        }
        let (layers, device) = (self.layers(), self.device());
        let is_none = layers.as_deref().and_then(whole) == Some(0) || device.as_deref() == Some("none");
        let says_nothing = backend == "auto" && layers.is_none() && device.is_none();
        let is_cpu = is_none || backend == "cpu" || says_nothing && !(self.has_card)(self.is_offline());
        Ok(if is_cpu { Place::Cpu } else { Place::Gpu })
    }

    fn put_place(&mut self, place: Place) {
        match place {
            Place::Cpu => {
                self.replace(LAYERS, "0");
                self.replace(DEVICE, "none");
                self.replace(EYES_DEVICE, "none");
                self.add(&["--no-op-offload"]);
                if !self.has_offload() {
                    self.add(&["--no-mmproj-offload"]);
                }
            }
            Place::OnlyEyes => {
                let is_none = self.layers().as_deref().and_then(whole) == Some(0)
                    || self.device().as_deref() == Some("none")
                    || (self.variable)("MINERU_LLAMA_CPP_BACKEND").as_deref() == Some("cpu");
                if is_none {
                    self.replace(LAYERS, "0");
                    self.add(&["--no-op-offload"]);
                }
                if !self.has_offload() {
                    self.add(&["--mmproj-offload"]);
                }
            }
            Place::Gpu => {}
        }
        let uses_gpu = place == Place::Gpu || place == Place::OnlyEyes && self.value(LAYERS) != Some("0");
        if uses_gpu && !self.has(&["-t", "--threads"]) && !self.has_variable(&["LLAMA_ARG_THREADS"]) {
            // the processor has little to do
            self.add(&["--threads", "4"]);
        }
    }

    /// Adds what the user has not set. `find` tells where the usual model is,
    /// and may be told to look for it only here.
    fn complete(&mut self, find: impl Fn(bool) -> Result<[String; 2]>) -> Result<()> {
        if !self.has(&["--port"]) && !self.has_variable(&["LLAMA_ARG_PORT"]) {
            self.add(&["--port", "30000"]);
        }
        if !self.has(GRAMMAR) {
            // only whole characters
            self.add(&["--grammar", "root ::= .*"]);
        }
        if !self.has(&["-sp", "--special"]) {
            // the marks in answers
            self.add(&["--special"]);
        }
        let has_model = self.has(MODEL)
            || self.has(ROUTER)
            || self.has_variable(MODEL_VARIABLES)
            || self.has_variable(ROUTER_VARIABLES);
        let has_eyes = self.has(EYES) || self.has_variable(EYES_VARIABLES);
        let own = ["-m", "--model"];
        let mut model = self.value(&own).filter(|path| !path.is_empty()).map(String::from);
        if !self.has(&own) && !has_model {
            if has_eyes {
                return Err(usage(
                    "Only a projector was given (--mmproj, --mmproj-url or their variables). Name its model too \
                     (-m, -hf, --model-url, -dr, --models-dir or --models-preset), or leave the projector out."
                        .into(),
                ));
            }
            let [path, eyes] = find(self.is_offline())?;
            self.add(&["-m", &path]);
            if !self.has(&["--no-mmproj"]) {
                self.add(&["--mmproj", &eyes]);
            }
            if !self.has(&["-a", "--alias"]) && !self.has_variable(&["LLAMA_ARG_ALIAS"]) {
                self.add(&["--alias", LARGE.name]);
            }
            model = Some(path);
        }
        let place = self.place()?;
        self.put_place(place);
        let has_slots = self.has(&["-np", "--parallel"]) || self.has_variable(&["LLAMA_ARG_N_PARALLEL"]);
        let has_length = self.has(&["-c", "--ctx-size"]) || self.has_variable(&["LLAMA_ARG_CTX_SIZE"]);
        if !has_slots && model.is_some() {
            self.add(&["--parallel", &SLOTS.to_string()]);
        }
        if self.layers().is_none() {
            self.add(&["--n-gpu-layers", "99"]);
        }
        if !self.has_offload() && self.layers().as_deref().and_then(whole).is_some_and(|layers| layers <= 0) {
            self.add(&["--no-mmproj-offload"]);
        }
        if !self.has(KV_UNIFIED) && !self.has_variable(&["LLAMA_ARG_KV_UNIFIED"]) {
            self.add(&["--no-kv-unified"]);
        }
        if !self.has(&["--cache-ram", "-cram"]) && !self.has_variable(&["LLAMA_ARG_CACHE_RAM"]) {
            self.add(&["--cache-ram", "0"]);
        }
        // each question has the whole length for itself
        if let Some(model) = model.filter(|_| !has_length && !has_slots)
            && let Some(length) = vlm::gguf::context_length(Path::new(&model))
        {
            self.add(&["--ctx-size", &(u64::from(length) * u64::from(SLOTS)).to_string()]);
        }
        Ok(())
    }

    /// The options as they may be shown.
    fn shown(&self) -> String {
        let mut out: Vec<&str> = Vec::new();
        let mut hides = false;
        for arg in &self.args {
            let secret = SECRETS.iter().find(|name| arg.strip_prefix(**name).is_some_and(|rest| rest.starts_with('=')));
            match secret {
                _ if std::mem::take(&mut hides) => out.push("***"),
                Some(name) => out.extend([name, "=***"]),
                None => {
                    hides = SECRETS.contains(&arg.as_str());
                    out.push(arg);
                }
            }
        }
        out.join(" ").replace(" =***", "=***")
    }
}

/// A number of layers; words such as `all` are none.
fn whole(text: &str) -> Option<i64> {
    pyext::strip(text).parse().ok()
}

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    let mut args = Vec::new();
    let mut engine = "auto";
    let mut words = words.iter();
    while let Some(word) = words.next() {
        match word.split_once('=') {
            _ if *word == "--help" => {
                print!("{}", crate::say::help(HELP));
                return Ok(ExitCode::SUCCESS);
            }
            _ if *word == "--engine" => {
                engine = words.next().ok_or_else(|| misuse("Option '--engine' requires an argument.".into()))?;
            }
            Some(("--engine", name)) => engine = name,
            // what follows is for the server alone
            _ if *word == "--" => args.extend(words.by_ref().map(|word| word.to_string())),
            _ => args.push(word.to_string()),
        }
    }
    match engine {
        "auto" | "llama-cpp" => {}
        "vllm" | "lmdeploy" | "mlx" => {
            return Err(usage(format!("Engine '{engine}' is not supported; use llama-cpp.")).into());
        }
        other => return Err(usage(say!("Unsupported engine '{engine}'.", engine = other)).into()),
    }
    let config = settings::load()?;
    let program = vlm::program().map_err(|e| Error::failed(e.to_string()))?;
    let variable = |name: &str| std::env::var(name).ok();
    let store = |is_offline: bool| {
        let mut store = settings::store(&config);
        if is_offline {
            store.source = Source::Local;
        }
        store
    };
    let needs_pauses = Cell::new(false);
    let has_card = |is_offline: bool| {
        let card = device::selection(&store(is_offline)).card.as_ref();
        let place = card.map(device::of_large_model);
        needs_pauses.set(matches!(place, Some(vlm::Place::Card { needs_pauses: true })));
        card.is_some()
    };
    let mut options = Options { args, variable: &variable, has_card: &has_card };
    if !options.has(QUESTIONS) {
        options.complete(|is_offline| {
            let folder = store(is_offline).need(&LARGE, "").map_err(|e| Error::failed(e.to_string()))?;
            Ok(LARGE_FILES.map(|name| folder.join(name).to_string_lossy().into_owned()))
        })?;
    }
    println!("start llama.cpp server: {} {}", program.display(), options.shown());
    let mut command = Command::new(&program);
    command.args(&options.args);
    if needs_pauses.get() && std::env::var_os(vlm::PAUSES).is_none() {
        command.env(vlm::PAUSES, "1");
    }
    #[cfg(unix)]
    let failure = std::os::unix::process::CommandExt::exec(&mut command);
    #[cfg(not(unix))]
    let failure = match command.spawn() {
        Ok(mut server) => {
            let _tie = cores::children::tie(&server);
            let status = server.wait().map_err(Error::failed)?;
            return Ok(if status.success() { ExitCode::SUCCESS } else { ExitCode::FAILURE });
        }
        Err(e) => e,
    };
    Err(Error::failed(format!("{}: {failure}", program.display())).into())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn secrets_are_hidden() {
        let args = ["--api-key", "a", "--hf-token=b", "--api-key-file", "c", "-hft"].map(String::from).to_vec();
        let shown = Options { args, variable: &|_| None, has_card: &|_| false }.shown();
        assert_eq!(shown, "--api-key *** --hf-token=*** --api-key-file c -hft");
    }
}

//! `mineru-kit hardware`: the port of `kit/commands/hardware.py` and of the
//! modules behind it.

mod show;
mod system;

use std::collections::BTreeMap;
use std::path::PathBuf;
use std::process::{Command, ExitCode};

use blocks::document::{Tier, VERSION};
use config::{Device, Loaded, SmallBackend};
use gpus::{Identity, Kind, vulkan};
use mineru::device::{self, Reason, Record, Selection};
use mineru::error::{Error, Result};
use mineru::settings;
use serde::Serialize;
use vision::card::{self, Card};

use crate::args::{Args, Opt};
use crate::{End, misuse, no_command, usage};
use system::{Memory, Processor, System};

const HELP: &str = "\
Usage: mineru-kit hardware [OPTIONS] COMMAND [ARGS]...

  Detect recommended tiers or inspect hardware and runtime information.

Options:
  --help  Show this message and exit.

Commands:
  detect  Recommend the API tier ceiling using hardware and applicable OCR
          calibration.
  info    Read hardware, installed versions and runtime diagnostics without
          calibration.
";

const DETECT_HELP: &str = "\
Usage: mineru-kit hardware detect [OPTIONS]

  Recommend the API tier ceiling using hardware and applicable OCR
  calibration.

Options:
  --json  JSON output
  --help  Show this message and exit.
";

const INFO_HELP: &str = "\
Usage: mineru-kit hardware info [OPTIONS]

  Read hardware, installed versions and runtime diagnostics without
  calibration.

Options:
  --json  JSON output
  --help  Show this message and exit.
";

const OPTIONS: &[Opt] = &[Opt { names: &["--json"], has_value: false }, Opt { names: &["--help"], has_value: false }];

/// The kept times of the two devices.
#[derive(Default, Serialize)]
struct Times {
    path: PathBuf,
    status: &'static str,
    matches_environment: Option<bool>,
    decision_valid: Option<bool>,
    outputs_match: Option<bool>,
    cpu_elapsed: Option<f64>,
    gpu_elapsed: Option<f64>,
    ratio: Option<f64>,
    threshold: Option<f64>,
    model_sha256: Option<String>,
    error: Option<String>,
}

impl Times {
    /// `cards` are those that they may be for, if that is known.
    fn read(loaded: &Loaded, cards: Option<&[Card]>) -> Self {
        let path = loaded.calibration_file();
        let record = match Record::read(&path) {
            Ok(Some(record)) => record,
            Ok(None) => return Self { path, status: "missing", ..Self::default() },
            Err(why) => return Self { path, status: "invalid", error: Some(why), ..Self::default() },
        };
        Self {
            path,
            status: "present",
            matches_environment: cards.map(|cards| cards.iter().any(|card| record.is_for(card))),
            decision_valid: Some(record.decision_valid),
            outputs_match: Some(record.outputs_match),
            cpu_elapsed: Some(record.cpu_elapsed),
            gpu_elapsed: Some(record.gpu_elapsed),
            ratio: Some(record.ratio()),
            threshold: Some(record.threshold),
            model_sha256: Some(record.model_sha256),
            error: None,
        }
    }
}

#[derive(Serialize)]
struct Calibration {
    status: &'static str,
    reason: &'static str,
    evidence: Times,
}

/// Which tiers suit this computer.
#[derive(Serialize)]
struct Advice {
    ceiling: &'static str,
    pdf_image_tiers: Vec<&'static str>,
    default_request_tier: &'static str,
    reason: &'static str,
    cpu_count: usize,
    small_backend: &'static str,
    vlm_engine: &'static str,
    device: &'static str,
    calibration: Calibration,
    warnings: Vec<String>,
    schema_version: u8,
    /// Always empty, as in the reference.
    gpu_memory: Option<u64>,
}

/// What runs the large model.
fn engine(loaded: &Loaded) -> &'static str {
    if loaded.config.model.vlm.server_url.is_empty() { "llama-cpp" } else { "http-client" }
}

fn advise(loaded: &Loaded) -> Advice {
    let selection = device::selection(&settings::store(&loaded.config));
    let cores = cores::usable();
    let tiers = server::usual_tiers(cores, selection.card.is_some());
    let has = |tier: &Tier| tiers.contains(tier);
    let usual = [Tier::Standard, Tier::Basic, Tier::Flash].into_iter().find(has).unwrap_or(Tier::Flash);
    let mut warnings = Vec::new();
    let status = match selection.reason {
        Reason::Measured => "completed",
        Reason::Failed | Reason::Unsteady => {
            warnings.push(format!("ONNX selection used CPU: {}", selection.reason.name()));
            "failed"
        }
        _ => "skipped",
    };
    let is_measured = selection.card.is_some() && selection.reason == Reason::Measured;
    let evidence = Times::read(loaded, selection.card.as_ref().map(std::slice::from_ref));
    Advice {
        ceiling: tiers[tiers.len() - 1].name(),
        pdf_image_tiers: tiers.iter().map(|tier| tier.name()).collect(),
        default_request_tier: usual.name(),
        reason: if is_measured { "ocr_calibrated_gpu" } else { selection.reason.name() },
        cpu_count: cores,
        small_backend: "onnx",
        vlm_engine: engine(loaded),
        device: if selection.card.is_some() { "webgpu:gpu" } else { "cpu" },
        calibration: Calibration { status, reason: selection.reason.name(), evidence },
        warnings,
        schema_version: 1,
        gpu_memory: None,
    }
}

#[derive(Serialize)]
struct About {
    name: String,
    release: String,
    version: String,
    os_version: String,
    distribution: String,
    architecture: &'static str,
}

impl About {
    #[cfg(windows)]
    fn read() -> Self {
        let (release, version) = system::windows::about();
        let os_version = version.clone();
        let distribution = String::new();
        Self { name: "Windows".into(), release, version, os_version, distribution, architecture: "AMD64" }
    }

    #[cfg(target_os = "macos")]
    fn read() -> Self {
        let [release, version, os_version] = system::macos::about();
        let distribution = String::new();
        Self { name: "Darwin".into(), release, version, os_version, distribution, architecture: "arm64" }
    }

    #[cfg(not(any(target_os = "macos", windows)))]
    fn read() -> Self {
        let kernel = |name: &str| {
            let text = std::fs::read_to_string(format!("/proc/sys/kernel/{name}")).unwrap_or_default();
            text.trim().to_string()
        };
        let release = std::fs::read_to_string("/etc/os-release").unwrap_or_default();
        let distribution = release.lines().find_map(|line| line.strip_prefix("PRETTY_NAME="));
        let name = kernel("ostype");
        Self {
            name: if name.is_empty() { std::env::consts::OS.into() } else { name },
            release: kernel("osrelease"),
            version: kernel("version"),
            os_version: kernel("osrelease"),
            distribution: distribution.unwrap_or_default().trim_matches('"').into(),
            architecture: std::env::consts::ARCH,
        }
    }
}

#[derive(Serialize)]
struct Program {
    version: &'static str,
    module_path: PathBuf,
}

/// A part that this program comes with.
#[derive(Serialize)]
struct Package {
    name: &'static str,
    version: String,
    location: PathBuf,
}

/// Whether something that runs models works, and what it says.
#[derive(Serialize)]
struct Probe {
    name: &'static str,
    status: &'static str,
    data: Data,
    error: Option<String>,
}

#[derive(Serialize)]
#[serde(untagged)]
enum Data {
    Nothing {},
    Choice(Choice),
    Models(Box<Models>),
    Large { devices: Vec<LargeDevice> },
    Vulkan { devices: Vec<Seen> },
}

#[derive(Clone, Copy, Serialize)]
struct Choice {
    small_backend: &'static str,
    vlm_engine: &'static str,
}

/// What ONNX Runtime says.
#[derive(Default, Serialize)]
struct Models {
    version: String,
    module_path: PathBuf,
    providers: Vec<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    backend: Option<&'static str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    adapters: Option<Vec<Adapter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    selected_adapter: Option<Option<Adapter>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    adapter_error: Option<String>,
    selected_device: Selected,
}

#[derive(Default, Serialize)]
struct Selected {
    device: Option<&'static str>,
    /// This and `backend` are left out if the cards could not be asked.
    #[serde(skip_serializing_if = "Option::is_none")]
    adapter: Option<Option<Adapter>>,
    reason: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    backend: Option<Option<&'static str>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    warning: Option<String>,
}

#[derive(Clone, Serialize)]
struct Adapter {
    #[serde(serialize_with = "system::kind")]
    kind: Kind,
    kind_source: &'static str,
    unified_memory: Option<bool>,
    vendor_id: u32,
    device_id: u32,
    metadata: Vec<(String, String)>,
    vulkan_device: Option<[u32; 2]>,
    dedicated_memory_bytes: Option<u64>,
}

impl From<&Card> for Adapter {
    fn from(card: &Card) -> Self {
        Self {
            kind: card.kind.unwrap_or_default(),
            kind_source: card.kind.map_or("unknown", |_| "vulkan"),
            unified_memory: None,
            vendor_id: card.vendor,
            device_id: card.device,
            metadata: card.facts.clone(),
            vulkan_device: card.is_only.then_some([card.vendor, card.device]),
            dedicated_memory_bytes: card.memory,
        }
    }
}

#[derive(Serialize)]
struct Seen {
    #[serde(serialize_with = "system::kind")]
    kind: Kind,
    kind_source: &'static str,
    unified_memory: Option<bool>,
    vendor_id: u32,
    device_id: u32,
    name: String,
    index: usize,
    dedicated_memory_bytes: Option<u64>,
}

#[derive(Serialize)]
struct LargeDevice {
    #[serde(serialize_with = "system::kind")]
    kind: Kind,
    kind_source: &'static str,
    name: String,
    description: String,
    backend: String,
    vendor_id: Option<u32>,
    device_id: Option<u32>,
    vulkan_index: Option<usize>,
}

fn is_ok(probe: std::result::Result<Data, String>, name: &'static str) -> Probe {
    match probe {
        Ok(data) => Probe { name, status: "ok", data, error: None },
        Err(why) => Probe { name, status: "error", data: Data::Nothing {}, error: Some(why) },
    }
}

/// Asks ONNX Runtime which card it would use, without using it. Also gives
/// the cards that kept times may be for.
fn probe_models(asked: Device) -> std::result::Result<(Models, Option<Vec<Card>>), String> {
    let failed = |e: vision::Error| e.to_string();
    let mut models = Models {
        version: card::versions().map_err(failed)?.0,
        module_path: std::env::var_os("ORT_DYLIB_PATH").unwrap_or_default().into(),
        providers: card::providers().map_err(failed)?,
        ..Models::default()
    };
    if !device::runs_on_cards() {
        models.selected_device = Selected::from(&device::inspect(asked, &[], None));
        return Ok((models, None));
    }
    let found = card::cards().and_then(|cards| {
        let chosen = card::choose(&cards, asked == Device::Auto)?;
        Ok((cards, chosen))
    });
    match found {
        Ok((cards, chosen)) => {
            models.backend = Some("webgpu");
            models.adapters = Some(cards.iter().map(Adapter::from).collect());
            models.selected_adapter = Some(chosen.as_ref().map(Adapter::from));
            models.selected_device = Selected::from(&device::inspect(asked, &cards, chosen.clone()));
            Ok((models, Some(chosen.into_iter().collect())))
        }
        Err(why) => {
            models.adapter_error = Some(why.to_string());
            models.selected_device = if asked == Device::Cpu {
                Selected::from(&device::inspect(asked, &[], None))
            } else {
                Selected {
                    reason: "selection_unavailable",
                    warning: models.adapter_error.clone(),
                    ..Selected::default()
                }
            };
            Ok((models, None))
        }
    }
}

impl From<&Selection> for Selected {
    fn from(selection: &Selection) -> Self {
        let device = match (&selection.card, selection.reason) {
            (_, Reason::Unmeasured) => None,
            (Some(_), _) => Some("gpu"),
            (None, _) => Some("cpu"),
        };
        Self {
            device,
            adapter: Some(selection.card.as_ref().map(Adapter::from)),
            reason: selection.reason.name(),
            backend: Some(selection.backend()),
            warning: None,
        }
    }
}

/// Asks llama.cpp for its devices. A line is `  Vulkan0: Name (8438 MiB, 3821
/// MiB free)`.
fn probe_large(seen: &[vulkan::Card]) -> std::result::Result<Data, String> {
    let program = vlm::program().map_err(|e| e.to_string())?;
    let output = Command::new(program).arg("--list-devices").output().map_err(|e| e.to_string())?;
    if !output.status.success() {
        return Err(format!("llama.cpp ended with {}", output.status));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let device = |line: &str| {
        let (name, rest) = line.strip_prefix("  ")?.split_once(": ")?;
        let description = rest.rsplit_once(" (").map_or(rest, |(description, _)| description);
        Some((name.to_string(), description.to_string()))
    };
    let devices: Vec<(String, String)> = text.lines().filter_map(device).collect();
    let identity = |(_, name): &(String, String)| Identity { name: Some(name.clone()), ..Identity::default() };
    let theirs: Vec<Identity> = devices.iter().map(identity).collect();
    let ours: Vec<Identity> = seen.iter().map(vulkan::Card::identity).collect();
    let pairs = gpus::pair(&theirs, &ours, true);
    let device = |((name, description), pair): ((String, String), Option<usize>)| {
        let card = pair.map(|at| &seen[at]);
        LargeDevice {
            kind: card.map_or(Kind::Unknown, |card| card.kind),
            kind_source: card.map_or("unknown", |_| "vulkan"),
            backend: name.trim_end_matches(|c: char| c.is_ascii_digit()).to_lowercase(),
            name,
            description,
            vendor_id: card.map(|card| card.vendor),
            device_id: card.map(|card| card.device),
            vulkan_index: card.map(|card| card.index),
        }
    };
    Ok(Data::Large { devices: devices.into_iter().zip(pairs).map(device).collect() })
}

#[derive(Serialize)]
struct Setting {
    value: &'static str,
    source: &'static str,
}

#[derive(Serialize)]
struct DeviceSettings {
    #[serde(rename = "model.small_backend")]
    small_backend: Setting,
    #[serde(rename = "model.onnx_device")]
    onnx_device: Setting,
    #[serde(rename = "model.vlm.engine")]
    vlm_engine: Setting,
}

#[derive(Serialize)]
struct RemoteModel {
    enabled: bool,
    source: &'static str,
}

/// What is set.
#[derive(Serialize)]
struct Settings {
    config_file: PathBuf,
    settings: DeviceSettings,
    remote_vlm: RemoteModel,
    environment: BTreeMap<&'static str, String>,
    resolved: Choice,
}

/// Variables that change which devices are used and how.
const VARIABLES: [&str; 18] = [
    "MINERU_LLAMA_CPP_BACKEND",
    "MINERU_CPU_NUM_THREADS",
    "MINERU_INTRA_OP_NUM_THREADS",
    "MINERU_INTER_OP_NUM_THREADS",
    "OMP_NUM_THREADS",
    "MKL_NUM_THREADS",
    "CUDA_VISIBLE_DEVICES",
    "HIP_VISIBLE_DEVICES",
    "ROCR_VISIBLE_DEVICES",
    "ZE_AFFINITY_MASK",
    "ASCEND_RT_VISIBLE_DEVICES",
    "GGML_VK_VISIBLE_DEVICES",
    "VK_DRIVER_FILES",
    "VK_ICD_FILENAMES",
    "VK_LOADER_VENDOR_ID_FILTER",
    "VK_LOADER_DEVICE_ID_FILTER",
    "MESA_VK_DEVICE_SELECT",
    "GGML_VK_SERIALIZE_SUBMISSIONS",
];

impl Settings {
    fn new(loaded: &Loaded) -> Self {
        let model = &loaded.config.model;
        let setting = |name, value| Setting { value, source: loaded.source(name).name() };
        Self {
            config_file: loaded.file.clone(),
            settings: DeviceSettings {
                small_backend: setting("model.small_backend", model.small_backend.name()),
                onnx_device: setting("model.onnx_device", model.onnx_device.name()),
                vlm_engine: setting("model.vlm.engine", model.vlm.engine.name()),
            },
            remote_vlm: RemoteModel {
                enabled: !model.vlm.server_url.is_empty(),
                source: loaded.source("model.vlm.server_url").name(),
            },
            environment: VARIABLES.iter().filter_map(|name| Some((*name, std::env::var(name).ok()?))).collect(),
            resolved: Choice { small_backend: "onnx", vlm_engine: engine(loaded) },
        }
    }
}

/// All that is known about the computer and this program.
#[derive(Serialize)]
struct Info {
    system: About,
    mineru: Program,
    cpu: Processor,
    memory: Memory,
    gpus: Vec<system::Card>,
    packages: Vec<Package>,
    runtimes: Vec<Probe>,
    effective_config: Settings,
    calibration: Times,
    warnings: Vec<String>,
    schema_version: u8,
}

fn collect(loaded: &Loaded) -> Result<Info> {
    let program = std::env::current_exe().map_err(Error::failed)?;
    let mut system = System::read();
    let vulkan = vulkan::cards();
    if let Ok(seen) = &vulkan {
        system.add_vulkan(seen);
    }
    let mut runtimes = Vec::new();
    let settings = Settings::new(loaded);
    runtimes.push(is_ok(Ok(Data::Choice(settings.resolved)), "selection"));
    let (models, cards) = match probe_models(loaded.config.model.onnx_device) {
        Ok((models, cards)) => {
            if let Some(why) = &models.adapter_error {
                system.warnings.push(format!("ONNX adapter inventory is incomplete: {why}"));
            }
            (Ok(Data::Models(Box::new(models))), cards)
        }
        Err(why) => (Err(why), None),
    };
    runtimes.push(is_ok(models, "onnx"));
    runtimes.push(is_ok(probe_large(vulkan.as_deref().unwrap_or_default()), "llama-cpp"));
    let seen = |card: vulkan::Card| Seen {
        kind: card.kind,
        kind_source: "vulkan",
        unified_memory: None,
        vendor_id: card.vendor,
        device_id: card.device,
        name: card.name,
        index: card.index,
        dedicated_memory_bytes: card.memory,
    };
    let vulkan = vulkan.map(|cards| Data::Vulkan { devices: cards.into_iter().map(seen).collect() });
    runtimes.push(is_ok(vulkan.map_err(|e| e.to_string()), "vulkan"));
    let failed = runtimes.iter().filter_map(|probe| Some(format!("{}: {}", probe.name, probe.error.as_ref()?)));
    system.warnings.extend(failed);

    let mut packages = vec![
        Package { name: "mineru", version: VERSION.into(), location: program.clone() },
        Package { name: "docvortex", version: "0.10.0".into(), location: program.clone() },
    ];
    if let Ok((runtime, webgpu)) = card::versions() {
        let location = std::env::var_os("ORT_DYLIB_PATH").unwrap_or_default().into();
        packages.push(Package { name: "onnxruntime", version: runtime, location });
        if let Some((version, location)) = webgpu.zip(card::library()) {
            packages.push(Package { name: "onnxruntime-ep-webgpu", version, location });
        }
    }
    Ok(Info {
        system: About::read(),
        mineru: Program { version: VERSION, module_path: program },
        cpu: system.processor,
        memory: system.memory,
        gpus: system.cards,
        packages,
        runtimes,
        effective_config: settings,
        calibration: Times::read(loaded, cards.as_deref()),
        warnings: system.warnings,
        schema_version: 1,
    })
}

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    let (help, rest) = match words {
        [] => return Ok(no_command(HELP)),
        ["--help", ..] => {
            print!("{}", crate::say::help(HELP));
            return Ok(ExitCode::SUCCESS);
        }
        ["detect", rest @ ..] => (DETECT_HELP, rest),
        ["info", rest @ ..] => (INFO_HELP, rest),
        [other, ..] => return Err(misuse(format!("No such command '{other}'."))),
    };
    let args = Args::read(rest, OPTIONS)?;
    if args.has("--help") {
        print!("{}", crate::say::help(help));
        return Ok(ExitCode::SUCCESS);
    }
    if let Some(word) = args.rest.first() {
        return Err(misuse(format!("Got unexpected extra argument ({word})")));
    }
    let loaded = settings::load_with_sources()?;
    if loaded.config.model.small_backend == SmallBackend::Torch {
        return Err(usage("model.small_backend 'torch' is not supported; use onnx".into()).into());
    }
    let is_json = args.has("--json");
    let json = |value: serde_json::Result<String>| value.map_err(Error::failed);
    let text = if words[0] == "detect" {
        let advice = advise(&loaded);
        if is_json { json(serde_json::to_string_pretty(&advice))? } else { show::advice(&advice) }
    } else {
        let info = collect(&loaded)?;
        if is_json { json(serde_json::to_string_pretty(&info))? } else { show::info(&info) }
    };
    println!("{text}");
    Ok(ExitCode::SUCCESS)
}

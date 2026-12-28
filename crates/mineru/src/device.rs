//! Decides whether the models run on a graphics card: the port of
//! `onnx_device.py` and `device_state.py`. Discrete cards with enough memory
//! are used. Others are only used if they read text faster than the
//! processor, which is measured once and noted in the settings.

use std::io::Read;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use config::{Device, Loaded, Source};
use fetch::{SMALL, Store};
use gpus::Kind;
use pyext::log::Logger;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use vision::Result;
use vision::card::{self, Card};
use vision::text::calibration::{self, Outcome};

const LOG: Logger = Logger("device");

/// The share of the processor's time that a card may take.
const THRESHOLD: f64 = 0.8;
/// The memory that a discrete card needs, in whole gigabytes.
const LEAST_MEMORY: u64 = 6;
/// The command of this program that measures, with the model and the card
/// after it.
pub const COMMAND: &str = "measure-card";

/// Why a device was chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    ConfiguredCpu,
    ConfiguredGpu,
    UnsupportedPlatform,
    /// The cards here are too old.
    TooOld,
    NoCard,
    Discrete,
    MemoryUnknown,
    MemorySmall,
    /// It has to be measured.
    Unmeasured,
    Measured,
    /// The times differ too much.
    Unsteady,
    Failed,
}

impl Reason {
    pub fn name(self) -> &'static str {
        match self {
            Self::ConfiguredCpu => "configured_cpu",
            Self::ConfiguredGpu => "configured_gpu",
            Self::UnsupportedPlatform => "unsupported_platform",
            Self::TooOld => "webgpu_architecture_policy",
            Self::NoCard => "no_hardware_gpu",
            Self::Discrete => "discrete_gpu",
            Self::MemoryUnknown => "discrete_gpu_memory_unavailable",
            Self::MemorySmall => "discrete_gpu_memory_insufficient",
            Self::Unmeasured => "calibration_required",
            Self::Measured => "rec_calibration",
            Self::Unsteady => "calibration_unstable",
            Self::Failed => "selection_failed",
        }
    }
}

/// Where the models run.
#[derive(Clone, Debug, PartialEq)]
pub struct Selection {
    /// `None` for the processor.
    pub card: Option<Card>,
    pub reason: Reason,
}

impl Selection {
    fn processor(reason: Reason) -> Self {
        Self { card: None, reason }
    }

    pub fn device(&self) -> &'static str {
        if self.card.is_some() { "gpu" } else { "cpu" }
    }

    /// The way models run on a card, if one was considered.
    pub fn backend(&self) -> Option<&'static str> {
        use Reason::{ConfiguredCpu, Failed, NoCard, UnsupportedPlatform};
        (!matches!(self.reason, ConfiguredCpu | UnsupportedPlatform | NoCard | Failed)).then_some("webgpu")
    }
}

/// Whether models can run on graphics cards with this system. Elsewhere the
/// reference uses other libraries. The library for it can be left out.
pub fn runs_on_cards() -> bool {
    cfg!(target_os = "linux") && card::library().is_some()
}

/// What the settings and the cards say, before anything is measured. `chosen`
/// is the best of `cards`.
pub fn inspect(asked: Device, cards: &[Card], chosen: Option<Card>) -> Selection {
    if asked == Device::Cpu {
        return Selection::processor(Reason::ConfiguredCpu);
    }
    if !runs_on_cards() {
        return Selection::processor(Reason::UnsupportedPlatform);
    }
    let Some(card) = chosen else {
        return Selection::processor(if cards.is_empty() { Reason::NoCard } else { Reason::TooOld });
    };
    if asked == Device::Gpu {
        return Selection { card: Some(card), reason: Reason::ConfiguredGpu };
    }
    if card.kind == Some(Kind::Discrete) && card.is_only {
        return match card.memory.map(|memory| (memory + (1 << 29)) >> 30) {
            None => Selection::processor(Reason::MemoryUnknown),
            Some(..LEAST_MEMORY) => Selection::processor(Reason::MemorySmall),
            Some(_) => Selection { card: Some(card), reason: Reason::Discrete },
        };
    }
    Selection::processor(Reason::Unmeasured)
}

/// Looks for the best card without measuring.
pub fn look(asked: Device) -> Result<(Vec<Card>, Selection, Option<Card>)> {
    if asked == Device::Cpu || !runs_on_cards() {
        return Ok((Vec::new(), inspect(asked, &[], None), None));
    }
    let cards = card::cards()?;
    let chosen = card::choose(&cards, asked == Device::Auto)?;
    let selection = inspect(asked, &cards, chosen.clone());
    Ok((cards, selection, chosen))
}

/// How long reading some text took, as it is kept next to the settings.
#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Record {
    schema_version: u8,
    fingerprint: Value,
    pub cpu_elapsed: f64,
    pub gpu_elapsed: f64,
    pub threshold: f64,
    pub outputs_match: bool,
    pub decision_valid: bool,
    pub model_sha256: String,
}

/// What the measured times depend on.
fn fingerprint(card: &Card) -> Result<Value> {
    let (runtime, webgpu) = card::versions()?;
    let system = |name: &str| {
        let text = std::fs::read_to_string(format!("/proc/sys/kernel/{name}")).unwrap_or_default();
        text.trim().to_string()
    };
    let threads = |name: &str, usual: u32| pyext::env::number(name).ok().flatten().filter(|n| *n > 0).unwrap_or(usual);
    Ok(json!({
        "adapter": {
            "vendor_id": card.vendor,
            "device_id": card.device,
            "metadata": card.facts,
            "vulkan_device": card.is_only.then_some([card.vendor, card.device]),
        },
        "backend": "webgpu",
        "runtime": runtime,
        "ep": webgpu,
        "system": system("ostype"),
        "release": system("osrelease"),
        "machine": std::env::consts::ARCH,
        "processor": "",
        "cpu_count": cores::usable(),
        "intra_threads": threads("MINERU_INTRA_OP_NUM_THREADS", 4),
        "inter_threads": threads("MINERU_INTER_OP_NUM_THREADS", 1),
    }))
}

impl Record {
    /// The record next to the settings; `None` if there is none.
    pub fn read(path: &Path) -> std::result::Result<Option<Self>, String> {
        let text = match std::fs::read_to_string(path) {
            Ok(text) => text,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
            Err(e) => return Err(e.to_string()),
        };
        let record: Self = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let is_time = |time: f64| time.is_finite() && time > 0.0;
        let is_right = record.schema_version == 1
            && record.outputs_match
            && is_time(record.cpu_elapsed)
            && is_time(record.gpu_elapsed)
            && record.threshold > 0.0
            && record.threshold < 1.0;
        if is_right { Ok(Some(record)) } else { Err("the times are not valid".into()) }
    }

    pub fn ratio(&self) -> f64 {
        self.gpu_elapsed / self.cpu_elapsed
    }

    /// Whether it was made on this computer as it is now.
    pub fn is_for(&self, card: &Card) -> bool {
        fingerprint(card).is_ok_and(|now| now == self.fingerprint)
    }
}

/// How a card is told to the process that measures.
#[derive(Deserialize, Serialize)]
struct Told {
    vendor: u32,
    device: u32,
    facts: Vec<(String, String)>,
    is_only: bool,
}

/// Measures in a process of its own, as drivers may hang or crash.
fn measure(model: &Path, card: &Card) -> Result<Outcome> {
    let told = Told { vendor: card.vendor, device: card.device, facts: card.facts.clone(), is_only: card.is_only };
    let program = std::env::current_exe()?;
    let mut child = Command::new(program)
        .arg(COMMAND)
        .arg(model)
        .arg(serde_json::to_string(&told)?)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .spawn()?;
    let start = Instant::now();
    let status = loop {
        if let Some(status) = child.try_wait()? {
            break status;
        }
        if start.elapsed() > Duration::from_secs(calibration::LIMIT) {
            child.kill()?;
            child.wait()?;
            return Err("measuring the graphics card takes too long".into());
        }
        std::thread::sleep(Duration::from_millis(20));
    };
    let mut text = String::new();
    if let Some(mut output) = child.stdout.take() {
        output.read_to_string(&mut text)?;
    }
    if !status.success() {
        return Err(format!("the graphics card could not be measured ({status})").into());
    }
    let numbers: (f64, f64, bool) = serde_json::from_str(text.trim())?;
    let (processor, card, is_steady) = numbers;
    Ok(Outcome { processor, card, is_steady })
}

/// The command that [`measure`] starts.
pub fn run_measurement(model: &str, told: &str) -> Result<ExitCode> {
    let Told { vendor, device, facts, is_only } = serde_json::from_str(told)?;
    card::set(Card { vendor, device, facts, kind: None, memory: None, is_only }, || ());
    let outcome = calibration::measure(Path::new(model), THRESHOLD)?;
    println!("{}", json!([outcome.processor, outcome.card, outcome.is_steady]));
    Ok(ExitCode::SUCCESS)
}

/// Measures the card and keeps the times.
fn measured(loaded: &Loaded, store: &Store, card: Card) -> Result<Selection> {
    let place = loaded.calibration_file();
    if let Err(e) = std::fs::remove_file(&place)
        && e.kind() != std::io::ErrorKind::NotFound
    {
        LOG.warning(&format!("{}: {e}", place.display()));
    }
    let model = store.need(&SMALL, "OCR/paddleocr/ch_PP-OCRv6_small_rec_infer.onnx")?;
    let outcome = measure(&model, &card)?;
    LOG.info(&format!("text took {:.4} s on the processor, {:.4} s on the card", outcome.processor, outcome.card));
    let record = Record {
        schema_version: 1,
        fingerprint: fingerprint(&card)?,
        cpu_elapsed: outcome.processor,
        gpu_elapsed: outcome.card,
        threshold: THRESHOLD,
        outputs_match: true,
        decision_valid: outcome.is_steady,
        model_sha256: fetch::digest(&model)?,
    };
    if let Err(e) = config::write_private(&place, &serde_json::to_string(&record)?) {
        LOG.warning(&format!("the times cannot be kept: {}: {e}", place.display()));
    }
    if !outcome.is_steady {
        LOG.warning("the times differ too much; the processor is used");
        return Ok(Selection::processor(Reason::Unsteady));
    }
    let is_faster = record.ratio() <= THRESHOLD;
    Ok(Selection { card: is_faster.then_some(card), reason: Reason::Measured })
}

fn save(loaded: &Loaded, device: Device) {
    if let Err(why) = loaded.save_device(device) {
        LOG.warning(&format!("the choice of a device cannot be kept: {why}"));
    }
}

fn select(store: &Store) -> Result<Selection> {
    let mut loaded = Loaded::load()?;
    let is_open = |loaded: &Loaded| {
        loaded.config.model.onnx_device == Device::Auto && loaded.source("model.onnx_device") != Source::Environment
    };
    // others that start at the same time wait for what this one finds out
    let lock = is_open(&loaded).then(|| loaded.hold_device().ok()).flatten();
    if lock.is_some() {
        loaded = Loaded::load()?;
    }
    let (_, selection, chosen) = look(loaded.config.model.onnx_device)?;
    match (selection.reason, chosen) {
        (Reason::Unmeasured, Some(card)) => {
            let selection = measured(&loaded, store, card)?;
            if selection.reason == Reason::Measured && is_open(&loaded) {
                save(&loaded, if selection.card.is_some() { Device::Gpu } else { Device::Cpu });
            }
            Ok(selection)
        }
        (Reason::MemoryUnknown | Reason::MemorySmall, _) => {
            LOG.warning("the graphics card has less than 6 GB of memory; the processor is used");
            Ok(selection)
        }
        _ => Ok(selection),
    }
}

static SELECTION: OnceLock<Selection> = OnceLock::new();

/// What `selection` has decided, if it was asked.
pub fn selected() -> Option<&'static Selection> {
    SELECTION.get()
}

/// Decides once for this process where models run, and makes them do so.
/// `store` has the model that is measured with.
pub fn selection(store: &Store) -> &'static Selection {
    SELECTION.get_or_init(|| {
        let selection = select(store).unwrap_or_else(|why| {
            LOG.warning(&format!("no graphics card can be chosen; the processor is used: {why}"));
            Selection::processor(Reason::Failed)
        });
        LOG.info(&format!("the models run on: {} ({})", selection.device(), selection.reason.name()));
        if let Some(card) = &selection.card {
            let is_new = selection.reason == Reason::Discrete;
            let note = move || {
                // it is noted once a model works on it
                if let Ok(loaded) = Loaded::load()
                    && is_new
                    && loaded.config.model.onnx_device == Device::Auto
                    && loaded.source("model.onnx_device") != Source::Environment
                {
                    save(&loaded, Device::Gpu);
                }
            };
            card::set(card.clone(), note);
        }
        selection
    })
}

/// Where llama.cpp runs if the other models run on a card.
pub fn of_large_model(card: &Card) -> vlm::Place {
    vlm::Place::Card { needs_pauses: gpus::intel::needs_pauses(card.vendor, card.device) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(target_os = "linux")]
    #[test]
    fn decisions() {
        let card = |kind, memory: Option<u64>| Card {
            vendor: gpus::vendor::NVIDIA,
            device: 1,
            facts: Vec::new(),
            kind: Some(kind),
            memory,
            is_only: true,
        };
        let reason = |asked, card: Option<Card>, count| {
            let cards = vec![self::card(); count];
            let selection = inspect(asked, &cards, card);
            (selection.reason, selection.card.is_some())
        };
        let gigabytes = |n: f64| Some((n * f64::from(1 << 30)) as u64);
        let large = card(Kind::Discrete, gigabytes(5.6));
        assert_eq!(reason(Device::Auto, Some(large.clone()), 1), (Reason::Discrete, true));
        assert_eq!(reason(Device::Cpu, Some(large), 1), (Reason::ConfiguredCpu, false));
        let small = card(Kind::Discrete, gigabytes(5.4));
        assert_eq!(reason(Device::Auto, Some(small.clone()), 1), (Reason::MemorySmall, false));
        assert_eq!(reason(Device::Gpu, Some(small), 1), (Reason::ConfiguredGpu, true));
        assert_eq!(reason(Device::Auto, Some(card(Kind::Discrete, None)), 1), (Reason::MemoryUnknown, false));
        assert_eq!(reason(Device::Auto, Some(card(Kind::Integrated, None)), 1), (Reason::Unmeasured, false));
        assert_eq!(reason(Device::Auto, None, 1), (Reason::TooOld, false));
        assert_eq!(reason(Device::Gpu, None, 0), (Reason::NoCard, false));
    }

    fn card() -> Card {
        Card { vendor: 1, device: 1, facts: Vec::new(), kind: None, memory: None, is_only: false }
    }
}

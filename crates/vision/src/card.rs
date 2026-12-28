//! Runs models on a graphics card, with the part of ONNX Runtime that uses
//! WebGPU: the port of `webgpu.py`. All of a process use the same card, one
//! after the other.

use std::ffi::{CStr, c_char};
use std::path::{Path, PathBuf};
use std::ptr::{null, null_mut};
use std::sync::{Mutex, MutexGuard, OnceLock, PoisonError};

use gpus::{Identity, Kind, intel, vulkan};
use ort::AsPointer;
use ort::device::Device;
use ort::environment::Environment;
use ort::memory::{Allocator, DeviceType};
use ort::session::Session;
use ort::session::builder::SessionBuilder;
use ort::sys::{OrtKeyValuePairs, OrtValue};

use crate::{Error, Result};

const PROVIDER: &str = "WebGpuExecutionProvider";
/// Without the name of the provider in front.
const OPTIONS: [(&str, &str); 4] = [
    ("preferredLayout", "NHWC"),
    ("enableGraphCapture", "0"),
    ("dawnBackendType", "Vulkan"),
    ("powerPreference", "high-performance"),
];

/// A graphics card as ONNX Runtime sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub vendor: u32,
    pub device: u32,
    /// What else ONNX Runtime knows, sorted by name.
    pub facts: Vec<(String, String)>,
    /// What Vulkan says, once it was asked.
    pub kind: Option<Kind>,
    pub memory: Option<u64>,
    /// Whether Vulkan must not offer others.
    pub is_only: bool,
}

/// Names and texts, sorted by name.
///
/// # Safety
/// `pairs` must belong to a device of the environment, which is never dropped.
unsafe fn facts(pairs: *const OrtKeyValuePairs) -> Vec<(String, String)> {
    let (mut names, mut values, mut count) = (null::<*const c_char>(), null::<*const c_char>(), 0);
    // SAFETY: both lists have `count` texts that end with a zero, and live as
    // long as the pairs.
    let mut facts: Vec<(String, String)> = unsafe {
        (ort::api().GetKeyValuePairs)(pairs, &raw mut names, &raw mut values, &raw mut count);
        let text = |list: *const *const c_char, i| CStr::from_ptr(*list.add(i)).to_string_lossy().into_owned();
        (0..count).map(|i| (text(names, i), text(values, i))).collect()
    };
    facts.sort();
    facts
}

impl Card {
    fn read(device: &Device) -> Self {
        let hardware = device.hardware_device();
        let api = ort::api();
        // SAFETY: `hardware` belongs to the environment.
        let facts = unsafe { facts((api.HardwareDevice_Metadata)(hardware.ptr())) };
        // SAFETY: as above.
        let vendor = unsafe { (api.HardwareDevice_VendorId)(hardware.ptr()) };
        Self { vendor, device: hardware.id(), facts, kind: None, memory: None, is_only: false }
    }

    pub fn identity(&self) -> Identity {
        let place = self.facts.iter().find(|(name, _)| name == "pci_bus_id").map(|(_, place)| place.clone());
        Identity { model: Some((self.vendor, self.device)), place, name: None }
    }

    fn is_same(&self, other: &Self) -> bool {
        (self.vendor, self.device, &self.facts) == (other.vendor, other.device, &other.facts)
    }
}

/// The library with the part of ONNX Runtime for graphics cards: the one that
/// `MINERU_WEBGPU_LIBRARY` names, or the one next to ONNX Runtime itself.
pub fn library() -> Option<PathBuf> {
    let name = match std::env::consts::OS {
        "macos" => "libonnxruntime_providers_webgpu.dylib",
        "windows" => "onnxruntime_providers_webgpu.dll",
        _ => "libonnxruntime_providers_webgpu.so",
    };
    let named = std::env::var_os("MINERU_WEBGPU_LIBRARY").map(PathBuf::from);
    let near = || Some(Path::new(&std::env::var_os("ORT_DYLIB_PATH")?).with_file_name(name));
    named.or_else(near).filter(|path| path.is_file())
}

/// The environment of ONNX Runtime; a process has one.
pub fn environment() -> Result<&'static Environment> {
    static ENVIRONMENT: OnceLock<std::result::Result<Environment, String>> = OnceLock::new();
    let environment = ENVIRONMENT.get_or_init(|| ort::init().with_telemetry(false).build().map_err(|e| e.to_string()));
    environment.as_ref().map_err(|e| Error::from(e.as_str()))
}

/// Waits until nobody else uses a card.
pub fn turn() -> MutexGuard<'static, ()> {
    static TURN: Mutex<()> = Mutex::new(());
    TURN.lock().unwrap_or_else(PoisonError::into_inner)
}

/// The cards of ONNX Runtime, which has to load its part for them first.
fn devices() -> Result<Vec<Device<'static>>> {
    static LOADED: OnceLock<std::result::Result<(), String>> = OnceLock::new();
    let environment = environment()?;
    let load = || {
        let library = library().ok_or("the library for graphics cards is missing")?;
        environment.register_ep_library(PROVIDER, library).map_err(|e| e.to_string())
    };
    LOADED.get_or_init(load).as_ref().map_err(String::as_str)?;
    let is_card = |device: &Device| {
        device.ep().is_ok_and(|name| name == PROVIDER)
            && device.hardware_device().ty() == DeviceType::GPU
            && Card::read(device).vendor != 0
    };
    Ok(environment.devices().filter(is_card).collect())
}

/// The cards that ONNX Runtime finds.
pub fn cards() -> Result<Vec<Card>> {
    let _turn = turn();
    Ok(devices()?.iter().map(Card::read).collect())
}

/// The versions of ONNX Runtime and of its part for graphics cards, if that
/// was loaded.
pub fn versions() -> Result<(String, Option<String>)> {
    let environment = environment()?;
    let version = |name: &str| {
        let device = environment.devices().find(|device| device.ep().is_ok_and(|ep| ep == name))?;
        // SAFETY: the device belongs to the environment.
        let facts = unsafe { facts((ort::api().EpDevice_EpMetadata)(device.ptr())) };
        facts.into_iter().find(|(name, _)| name == "version").map(|(_, version)| version)
    };
    Ok((version("CPUExecutionProvider").unwrap_or_default(), version(PROVIDER)))
}

/// What ONNX Runtime can run models with by itself.
pub fn providers() -> Result<Vec<String>> {
    environment()?;
    let (mut names, mut count) = (null_mut(), 0);
    // SAFETY: the list has `count` texts that end with a zero, and is given
    // back after they were copied.
    unsafe {
        ort::Error::result_from_status((ort::api().GetAvailableProviders)(&raw mut names, &raw mut count))?;
        let text = |i: usize| CStr::from_ptr(*names.add(i)).to_string_lossy().into_owned();
        let all = (0..count as usize).map(text).collect();
        ort::Error::result_from_status((ort::api().ReleaseAvailableProviders)(names, count))?;
        Ok(all)
    }
}

/// The card to use. With `by_memory` a wrong answer about the kind or the
/// memory is worse than none.
pub fn choose(cards: &[Card], by_memory: bool) -> Result<Option<Card>> {
    let Some(first) = cards.first() else { return Ok(None) };
    let fit: Vec<&Card> = cards.iter().filter(|card| intel::runs_webgpu(card.vendor, card.device)).collect();
    if fit.is_empty() {
        return Ok(None);
    }
    let seen = match vulkan::cards() {
        Ok(seen) => seen,
        Err(why) if by_memory || fit.len() < cards.len() => return Err(why.into()),
        Err(_) => return Ok(Some(first.clone())),
    };
    Ok(best(&fit, &seen, by_memory, fit.len() < cards.len()))
}

fn best(fit: &[&Card], seen: &[vulkan::Card], by_memory: bool, some_are_unfit: bool) -> Option<Card> {
    let seen_as: Vec<Identity> = seen.iter().map(vulkan::Card::identity).collect();
    let identities: Vec<Identity> = fit.iter().map(|card| card.identity()).collect();
    let pairs = gpus::pair(&identities, &seen_as, false);
    let mut found: Vec<(Kind, usize, Card)> = Vec::new();
    for ((card, identity), pair) in fit.iter().zip(&identities).zip(pairs) {
        let same: Vec<&vulkan::Card> =
            seen.iter().zip(&seen_as).filter(|(_, other)| identity.matches(other)).map(|(card, _)| card).collect();
        let Some(first) = same.first() else { continue };
        let mut card = Card { kind: pair.map(|at| seen[at].kind), memory: None, ..(*card).clone() };
        if by_memory && same.iter().all(|card| card.kind == Kind::Discrete) {
            // of several that look the same, the one with the least
            card.kind = Some(Kind::Discrete);
            card.memory = same.iter().map(|card| card.memory).min().flatten();
        }
        let kind = card.kind.unwrap_or_default();
        card.is_only = kind == Kind::Discrete || seen.len() > 1 || some_are_unfit;
        found.push((kind, first.index, card));
    }
    found.into_iter().min_by_key(|(kind, index, _)| (*kind, *index)).map(|(.., card)| card)
}

/// The card that this process uses, and what to do once a model works on it.
struct Used {
    card: Card,
    then: Mutex<Option<Box<dyn FnOnce() + Send>>>,
}

static USED: OnceLock<Used> = OnceLock::new();

/// Makes all models that are loaded from now on run on a card, as far as they
/// can. `then` is called when the first of them works.
pub fn set(card: Card, then: impl FnOnce() + Send + 'static) {
    // the first choice stays
    let _ = USED.set(Used { card, then: Mutex::new(Some(Box::new(then))) });
}

/// The card that the models use.
pub fn used() -> Option<&'static Card> {
    USED.get().map(|used| &used.card)
}

/// To be called when a model has been loaded on the card.
pub(crate) fn works() {
    let then = USED.get().and_then(|used| used.then.lock().unwrap_or_else(PoisonError::into_inner).take());
    if let Some(then) = then {
        then();
    }
}

/// Lets a session use a card. The caller has the [`turn`] until the session is
/// made.
pub(crate) fn attach(builder: SessionBuilder, card: &Card) -> Result<SessionBuilder> {
    if card.is_only {
        static RESTRICTED: OnceLock<std::result::Result<(), String>> = OnceLock::new();
        let restrict = || vulkan::restrict(card.vendor, card.device).map_err(|e| e.to_string());
        RESTRICTED.get_or_init(restrict).as_ref().map_err(String::as_str)?;
    }
    let device = devices()?.into_iter().find(|device| Card::read(device).is_same(card));
    let device = device.ok_or("the graphics card is not there any more")?;
    let options = OPTIONS.map(|(name, value)| (format!("{PROVIDER}.{name}"), value.to_string()));
    Ok(builder.with_devices([device], Some(&options)).map_err(ort::Error::<()>::from)?)
}

/// Gives memory on the card to a session.
pub(crate) fn allocator(session: &Session, card: &Card) -> Result<Allocator> {
    let device = devices()?.into_iter().find(|device| Card::read(device).is_same(card));
    let device = device.ok_or("the graphics card is not there any more")?;
    Ok(Allocator::new(session, device.memory_info(false))?)
}

/// Copies a tensor to a place of the same shape on the card.
pub(crate) fn copy(from: &impl AsPointer<Sys = OrtValue>, to: &mut impl AsPointer<Sys = OrtValue>) -> Result<()> {
    let environment = environment()?;
    // SAFETY: the values live until after the call, and nobody else has the
    // one that is written.
    unsafe {
        let (from, mut to) = (from.ptr(), to.ptr());
        let status =
            (ort::api().CopyTensors)(environment.ptr().cast_mut(), &raw const from, &raw mut to, null_mut(), 1);
        ort::Error::result_from_status(status)?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn card(vendor: u32, device: u32) -> Card {
        Card { vendor, device, facts: Vec::new(), kind: None, memory: None, is_only: false }
    }

    fn seen(vendor: u32, device: u32, kind: Kind, index: usize, memory: Option<u64>) -> vulkan::Card {
        vulkan::Card { vendor, device, name: format!("{device}"), kind, index, memory }
    }

    #[test]
    fn discrete_cards_come_first() {
        let (small, large) = (card(gpus::vendor::INTEL, 0x7d55), card(gpus::vendor::NVIDIA, 1));
        let both = [
            seen(small.vendor, small.device, Kind::Integrated, 0, None),
            seen(large.vendor, large.device, Kind::Discrete, 1, Some(8)),
        ];
        let chosen = best(&[&small, &large], &both, true, false).unwrap();
        assert_eq!(
            (chosen.device, chosen.kind, chosen.memory, chosen.is_only),
            (1, Some(Kind::Discrete), Some(8), true)
        );
        let chosen = best(&[&small, &large], &both[..1], true, false).unwrap();
        assert_eq!((chosen.device, chosen.kind, chosen.is_only), (0x7d55, Some(Kind::Integrated), false));
        assert_eq!(best(&[&large], &both[..1], true, false), None);
    }

    #[test]
    fn two_alike_count_with_the_smaller_memory() {
        let one = card(gpus::vendor::AMD, 1);
        let two = [seen(one.vendor, 1, Kind::Discrete, 0, Some(8)), seen(one.vendor, 1, Kind::Discrete, 1, Some(4))];
        let chosen = best(&[&one], &two, true, false).unwrap();
        assert_eq!((chosen.kind, chosen.memory), (Some(Kind::Discrete), Some(4)));
        assert_eq!(best(&[&one], &two, false, false).unwrap().kind, None);
    }
}

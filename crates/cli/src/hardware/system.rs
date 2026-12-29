//! What the system knows about its processor, memory and graphics cards: the
//! port of `hardware_system.py`.

#[cfg(any(not(any(target_os = "macos", windows)), test))]
mod linux;
#[cfg(any(target_os = "macos", test))]
pub mod macos;
#[cfg(any(windows, test))]
pub mod windows;

use std::process::Command;

use gpus::{Identity, Kind, vendor, vulkan};
use serde::Serialize;

#[derive(Default, Serialize)]
pub struct Processor {
    pub model: Option<String>,
    pub physical_cores: Option<usize>,
    pub logical_cores: Option<usize>,
    pub available_cores: Option<usize>,
    pub base_mhz: Option<f64>,
    pub current_mhz: Option<f64>,
    pub max_mhz: Option<f64>,
}

#[derive(Default, Serialize)]
pub struct Memory {
    pub total_bytes: Option<u64>,
    pub available_bytes: Option<u64>,
}

#[derive(Default, Serialize)]
pub struct Card {
    pub name: Option<String>,
    pub vendor: Option<String>,
    pub device_id: Option<String>,
    #[serde(serialize_with = "kind")]
    pub kind: Kind,
    pub kind_source: &'static str,
    pub bus_id: Option<String>,
    pub driver: Option<String>,
    pub dedicated_memory_bytes: Option<u64>,
    pub shared_memory_bytes: Option<u64>,
    pub unified_memory: Option<bool>,
    pub source: &'static str,
}

pub fn kind<S: serde::Serializer>(kind: &Kind, to: S) -> Result<S::Ok, S::Error> {
    to.serialize_str(kind.name())
}

impl Card {
    fn identity(&self) -> Identity {
        let number = |text: &str| u32::from_str_radix(text.trim_start_matches("0x"), 16).ok();
        let model = self.device_id.as_deref().and_then(|id| id.split_once(':'));
        Identity {
            model: model.and_then(|(vendor, device)| number(vendor).zip(number(device))),
            place: self.bus_id.clone(),
            name: self.name.clone(),
        }
    }
}

#[derive(Default)]
pub struct System {
    pub processor: Processor,
    pub memory: Memory,
    pub cards: Vec<Card>,
    pub warnings: Vec<String>,
}

/// The groups of a pattern where a text fits to it.
#[cfg(any(target_os = "macos", windows, test))]
fn texts<'t>(pattern: &pyext::re::Re, text: &'t str) -> Option<Vec<&'t str>> {
    let found = pattern.captures(text)?;
    found.iter().skip(1).map(|group| group.map(|group| group.as_str())).collect()
}

/// What a program writes, or a note about why it does not. `is_partial` if what
/// it writes counts although it fails.
fn output_of(program: &str, words: &[&str], is_partial: bool, warnings: &mut Vec<String>) -> String {
    match Command::new(program).args(words).output() {
        Ok(output) if output.status.success() => return String::from_utf8_lossy(&output.stdout).into_owned(),
        // most computers do not have all of these programs
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => warnings.push(format!("{program} unavailable: {e}")),
        Ok(output) => {
            let why = String::from_utf8_lossy(&output.stderr);
            let code = output.status.code().unwrap_or(-1);
            warnings.push(format!("{program} exited {code}: {}", why.trim().chars().take(300).collect::<String>()));
            if is_partial {
                return String::from_utf8_lossy(&output.stdout).into_owned();
            }
        }
    }
    String::new()
}

impl System {
    pub fn read() -> Self {
        let mut system = Self::default();
        system.processor.available_cores = Some(cores::usable());
        #[cfg(target_os = "macos")]
        system.read_macos();
        #[cfg(windows)]
        system.read_windows();
        #[cfg(not(any(target_os = "macos", windows)))]
        system.read_linux();
        system.add_driver();
        system
    }

    /// What the driver of NVIDIA says.
    fn add_driver(&mut self) {
        let query = ["--query-gpu=pci.bus_id,name,driver_version,memory.total", "--format=csv,noheader,nounits"];
        let output = output_of("nvidia-smi", &query, false, &mut self.warnings);
        let rows: Vec<Vec<&str>> = output.lines().map(|line| line.split(',').map(str::trim).collect()).collect();
        let rows: Vec<[&str; 4]> = rows.into_iter().filter_map(|row| row.try_into().ok()).collect();
        let theirs: Vec<Identity> = rows
            .iter()
            .map(|[place, name, ..]| Identity { model: None, place: Some((*place).into()), name: Some((*name).into()) })
            .collect();
        let ours: Vec<Identity> = self.cards.iter().map(Card::identity).collect();
        let pairs = gpus::pair(&theirs, &ours, true);
        for (([place, name, driver, memory], identity), pair) in rows.into_iter().zip(&theirs).zip(pairs) {
            let at = match pair {
                Some(at) => at,
                None if ours.iter().any(|other| identity.matches_by_name(other)) => continue,
                None => {
                    self.cards.push(Card {
                        vendor: Some("NVIDIA".into()),
                        kind_source: "unknown",
                        source: "nvidia-smi",
                        ..Card::default()
                    });
                    self.cards.len() - 1
                }
            };
            let card = &mut self.cards[at];
            card.name = Some(name.into());
            card.driver = Some(driver.into());
            card.bus_id = Some(place.into());
            if let Ok(megabytes) = memory.parse::<f64>() {
                card.dedicated_memory_bytes = Some((megabytes * f64::from(1 << 20)) as u64);
            }
        }
    }

    /// What Vulkan says.
    pub fn add_vulkan(&mut self, seen: &[vulkan::Card]) {
        let theirs: Vec<Identity> = seen.iter().map(vulkan::Card::identity).collect();
        let ours: Vec<Identity> = self.cards.iter().map(Card::identity).collect();
        let pairs = gpus::pair(&theirs, &ours, false);
        let is_only = gpus::pair(&theirs, &theirs, false);
        for (i, card) in seen.iter().enumerate() {
            let at = match pairs[i] {
                Some(at) => at,
                None if ours.iter().any(|other| theirs[i].matches(other)) => continue,
                None => {
                    let name = vendor::name(card.vendor).map_or_else(|| format!("{:#x}", card.vendor), String::from);
                    self.cards.push(Card {
                        vendor: Some(name),
                        device_id: Some(format!("0x{:04x}:0x{:04x}", card.vendor, card.device)),
                        source: "vulkan",
                        ..Card::default()
                    });
                    self.cards.len() - 1
                }
            };
            let target = &mut self.cards[at];
            target.name = target.name.take().or_else(|| Some(card.name.clone()));
            target.kind = if is_only[i].is_some() { card.kind } else { Kind::Unknown };
            target.kind_source = "vulkan";
            target.dedicated_memory_bytes = card.memory.or(target.dedicated_memory_bytes);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lists_are_joined() {
        let mut system = System::default();
        system.cards.push(Card { device_id: Some("0x10de:0x0001".into()), ..Card::default() });
        let seen = |vendor, device| vulkan::Card {
            vendor,
            device,
            name: "x".into(),
            kind: Kind::Discrete,
            index: 0,
            memory: Some(5),
        };
        system.add_vulkan(&[seen(0x10de, 1), seen(0x8086, 0x7d55)]);
        let [one, two] = &system.cards[..] else { panic!("two cards") };
        assert_eq!((one.name.as_deref(), one.kind, one.dedicated_memory_bytes), (Some("x"), Kind::Discrete, Some(5)));
        assert_eq!((two.vendor.as_deref(), two.device_id.as_deref()), (Some("Intel"), Some("0x8086:0x7d55")));
    }
}

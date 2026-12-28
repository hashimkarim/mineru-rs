//! What the system knows about its processor, memory and graphics cards: the
//! port of `hardware_system.py`.

use std::fs;
use std::path::Path;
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

fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|text| text.trim().to_string())
}

/// What a program writes, or a note about why it does not.
fn output_of(program: &str, words: &[&str], warnings: &mut Vec<String>) -> String {
    match Command::new(program).args(words).output() {
        Ok(output) if output.status.success() => return String::from_utf8_lossy(&output.stdout).into_owned(),
        // most computers do not have all of these programs
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        Err(e) => warnings.push(format!("{program} unavailable: {e}")),
        Ok(output) => {
            let why = String::from_utf8_lossy(&output.stderr);
            let code = output.status.code().unwrap_or(-1);
            warnings.push(format!("{program} exited {code}: {}", why.trim().chars().take(300).collect::<String>()));
        }
    }
    String::new()
}

/// The largest number in a file of all processors, in megahertz.
fn frequency(name: &str) -> Option<f64> {
    let cores = fs::read_dir("/sys/devices/system/cpu").ok()?.flatten();
    let values = cores.filter_map(|core| read(core.path().join("cpufreq").join(name))?.parse::<f64>().ok());
    values.reduce(f64::max).map(|kilohertz| kilohertz / 1000.0)
}

impl Processor {
    /// Reads what Linux writes in `/proc/cpuinfo`.
    fn from_info(info: &str) -> Self {
        let field = |line: &str, names: &[&str]| {
            let (name, value) = line.split_once(':')?;
            names.contains(&name.trim()).then(|| value.trim().to_string())
        };
        let mut cores: Vec<[String; 2]> = Vec::new();
        for block in info.split("\n\n") {
            let find = |name| block.lines().find_map(|line| field(line, &[name]));
            cores.extend(find("physical id").zip(find("core id")).map(|(package, core)| [package, core]));
        }
        cores.sort();
        cores.dedup();
        let speeds: Vec<f64> = info.lines().filter_map(|line| field(line, &["cpu MHz"])?.parse().ok()).collect();
        Self {
            model: info
                .lines()
                .find_map(|line| field(line, &["model name", "Hardware"]).filter(|name| !name.is_empty())),
            physical_cores: Some(cores.len()).filter(|n| *n > 0),
            current_mhz: (!speeds.is_empty()).then(|| speeds.iter().sum::<f64>() / speeds.len() as f64),
            ..Self::default()
        }
    }
}

impl Memory {
    /// Reads what Linux writes in `/proc/meminfo`.
    fn from_info(info: &str) -> Self {
        let find = |name: &str| {
            let line = info.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?;
            line.trim().strip_suffix("kB")?.trim().parse::<u64>().ok().map(|kilobytes| kilobytes * 1024)
        };
        Self { total_bytes: find("MemTotal"), available_bytes: find("MemAvailable") }
    }
}

/// The parts of a line of `lspci -mm`, some of which are in quotation marks.
fn parts(line: &str) -> Vec<String> {
    let mut parts = vec![String::new()];
    let (mut is_quoted, mut is_escaped) = (false, false);
    for c in line.chars() {
        let last = parts.len() - 1;
        match c {
            _ if is_escaped => {
                parts[last].push(c);
                is_escaped = false;
            }
            '\\' => is_escaped = true,
            '"' => is_quoted = !is_quoted,
            ' ' if !is_quoted => parts.push(String::new()),
            c => parts[last].push(c),
        }
    }
    parts
}

impl System {
    pub fn read() -> Self {
        let mut system = Self::default();
        if !cfg!(target_os = "linux") {
            system.warnings.push(format!("Native hardware inventory is unsupported on {}", std::env::consts::OS));
        }
        system.processor = Processor::from_info(&read("/proc/cpuinfo").unwrap_or_default());
        system.processor.logical_cores = read("/sys/devices/system/cpu/online").and_then(|list| cores::listed(&list));
        system.processor.available_cores = Some(cores::usable());
        system.processor.base_mhz = frequency("base_frequency");
        system.processor.max_mhz = frequency("cpuinfo_max_freq");
        system.memory = Memory::from_info(&read("/proc/meminfo").unwrap_or_default());
        system.add_bus();
        system.add_driver();
        system
    }

    /// The cards on the PCI bus.
    fn add_bus(&mut self) {
        let Ok(devices) = fs::read_dir("/sys/bus/pci/devices") else {
            self.warnings.push("PCI inventory is unavailable; GPU inventory may be incomplete".into());
            return;
        };
        let mut paths: Vec<_> = devices.flatten().map(|entry| entry.path()).collect();
        paths.sort();
        for path in paths {
            if !read(path.join("class")).is_some_and(|class| class.starts_with("0x03")) {
                continue;
            }
            let (maker, chip) = (read(path.join("vendor")), read(path.join("device")));
            let number = |text: &String| u32::from_str_radix(text.trim_start_matches("0x"), 16).ok();
            let driver = path.join("driver").canonicalize().ok();
            self.cards.push(Card {
                vendor: maker.as_ref().and_then(number).and_then(vendor::name).map(String::from).or(maker.clone()),
                device_id: maker.zip(chip).map(|(maker, chip)| format!("{maker}:{chip}")),
                kind_source: "unknown",
                bus_id: path.file_name().map(|name| name.to_string_lossy().into_owned()),
                driver: driver.and_then(|path| Some(path.file_name()?.to_string_lossy().into_owned())),
                dedicated_memory_bytes: read(path.join("mem_info_vram_total")).and_then(|bytes| bytes.parse().ok()),
                source: "sysfs",
                ..Card::default()
            });
        }
        for line in output_of("lspci", &["-D", "-mm"], &mut self.warnings).lines() {
            let parts = parts(line);
            let card = self.cards.iter_mut().find(|card| card.bus_id.as_ref() == parts.first());
            if let (Some(card), [_, _, maker, name, ..]) = (card, &parts[..]) {
                card.name = Some(format!("{maker} {name}"));
            }
        }
    }

    /// What the driver of NVIDIA says.
    fn add_driver(&mut self) {
        let query = ["--query-gpu=pci.bus_id,name,driver_version,memory.total", "--format=csv,noheader,nounits"];
        let output = output_of("nvidia-smi", &query, &mut self.warnings);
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
    fn processors() {
        let one = |package: u32, core: u32, speed: f64| {
            format!("model name\t: A \u{e4} CPU\ncpu MHz\t\t: {speed}\nphysical id\t: {package}\ncore id\t\t: {core}\n")
        };
        let info = [one(0, 0, 1000.0), one(0, 0, 2000.0), one(0, 1, 3000.0), one(1, 0, 4000.0)].join("\n");
        let processor = Processor::from_info(&info);
        assert_eq!(processor.model.as_deref(), Some("A \u{e4} CPU"));
        assert_eq!((processor.physical_cores, processor.current_mhz), (Some(3), Some(2500.0)));
        assert_eq!(Processor::from_info("").physical_cores, None);
        let memory = Memory::from_info("MemTotal:       32770284 kB\nMemFree: 1 kB\n");
        assert_eq!((memory.total_bytes, memory.available_bytes), (Some(32_770_284 * 1024), None));
    }

    #[test]
    fn quoted_parts() {
        let line = r#"0000:2d:00.0 "VGA compatible controller" "NVIDIA Corporation" "TU104 [\"x\"]" -ra1 "" """#;
        let parts = parts(line);
        assert_eq!(parts[..4], ["0000:2d:00.0", "VGA compatible controller", "NVIDIA Corporation", "TU104 [\"x\"]"]);
    }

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

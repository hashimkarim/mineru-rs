//! What Linux knows, from the files of its kernel.

#[cfg(not(any(target_os = "macos", windows)))]
use std::fs;
#[cfg(not(any(target_os = "macos", windows)))]
use std::path::Path;

#[cfg(not(any(target_os = "macos", windows)))]
use gpus::vendor;

#[cfg(not(any(target_os = "macos", windows)))]
use super::{Card, System, output_of};
use super::{Memory, Processor};

#[cfg(not(any(target_os = "macos", windows)))]
fn read(path: impl AsRef<Path>) -> Option<String> {
    fs::read_to_string(path).ok().map(|text| text.trim().to_string())
}

/// The largest number in a file of all processors, in megahertz.
#[cfg(not(any(target_os = "macos", windows)))]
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

#[cfg(not(any(target_os = "macos", windows)))]
impl System {
    pub(super) fn read_linux(&mut self) {
        let processor = Processor::from_info(&read("/proc/cpuinfo").unwrap_or_default());
        self.processor = Processor {
            logical_cores: read("/sys/devices/system/cpu/online").and_then(|list| cores::listed(&list)),
            available_cores: self.processor.available_cores,
            base_mhz: frequency("base_frequency"),
            max_mhz: frequency("cpuinfo_max_freq"),
            ..processor
        };
        self.memory = Memory::from_info(&read("/proc/meminfo").unwrap_or_default());
        self.add_bus();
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
        for line in output_of("lspci", &["-D", "-mm"], false, &mut self.warnings).lines() {
            let parts = parts(line);
            let card = self.cards.iter_mut().find(|card| card.bus_id.as_ref() == parts.first());
            if let (Some(card), [_, _, maker, name, ..]) = (card, &parts[..]) {
                card.name = Some(format!("{maker} {name}"));
            }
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
}

//! What macOS knows, asked with its own programs as in Python.

use std::collections::HashMap;

use gpus::Kind;
use serde_json::Value;

use super::{Card, System, texts};

/// A size with its unit: `8 GB`.
fn size(text: &str) -> Option<u64> {
    let parts = texts(pyext::re!(r"(?i)([\d.]+)\s*(bytes|[KMGT]i?B)\b"), text)?;
    let unit = match parts[1].to_lowercase().as_bytes()[0] {
        b'b' => 1.0,
        b'k' => 1024.0,
        b'm' => f64::from(1 << 20),
        b'g' => f64::from(1 << 30),
        _ => 1024.0 * f64::from(1 << 30),
    };
    Some((parts[0].parse::<f64>().ok()? * unit) as u64)
}

impl System {
    #[cfg(target_os = "macos")]
    pub(super) fn read_macos(&mut self) {
        const NAMES: [&str; 7] = [
            "machdep.cpu.brand_string",
            "hw.physicalcpu",
            "hw.logicalcpu",
            "hw.cpufrequency",
            "hw.cpufrequency_max",
            "hw.memsize",
            "hw.pagesize",
        ];
        let values = super::output_of("sysctl", &NAMES, true, &mut self.warnings);
        let pages = super::output_of("vm_stat", &[], false, &mut self.warnings);
        self.add_values(&values, &pages);
        let words = ["SPDisplaysDataType", "-json"];
        let cards = super::output_of("system_profiler", &words, false, &mut self.warnings);
        if !cards.is_empty() {
            match serde_json::from_str(&cards) {
                Ok(cards) => self.add_displays(&cards, std::env::consts::ARCH == "aarch64"),
                Err(e) => self.warnings.push(format!("Native hardware inventory is incomplete: {e}")),
            }
        }
    }

    /// Takes over what `sysctl` and `vm_stat` wrote.
    fn add_values(&mut self, values: &str, pages: &str) {
        let values: HashMap<&str, &str> = values.lines().filter_map(|line| line.split_once(": ")).collect();
        let number = |name: &str| values.get(name)?.trim().parse::<f64>().ok().filter(|n| *n >= 0.0);
        let own = &mut self.processor;
        own.model = values.get("machdep.cpu.brand_string").map(ToString::to_string);
        own.physical_cores = number("hw.physicalcpu").map(|n| n as usize);
        own.logical_cores = number("hw.logicalcpu").map(|n| n as usize).or(own.logical_cores);
        own.base_mhz = number("hw.cpufrequency").map(|hertz| hertz / 1e6);
        own.max_mhz = number("hw.cpufrequency_max").map(|hertz| hertz / 1e6);
        self.memory.total_bytes = number("hw.memsize").map(|n| n as u64);
        let count = |name: &str| {
            let line = pages.lines().find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))?;
            line.trim().trim_end_matches('.').parse::<u64>().ok()
        };
        let free = ["Pages free", "Pages inactive", "Pages speculative"].map(count);
        let free = free.into_iter().sum::<Option<u64>>().zip(number("hw.pagesize"));
        self.memory.available_bytes = free.map(|(pages, size)| pages * size as u64);
    }

    /// Takes over the cards that `system_profiler` lists.
    fn add_displays(&mut self, found: &Value, is_arm: bool) {
        for row in found["SPDisplaysDataType"].as_array().into_iter().flatten() {
            let text = |name: &str| row[name].as_str().map(String::from);
            let vendor = text("spdisplays_vendor").map(|name| name.trim_start_matches("sppci_vendor_").to_string());
            let vendor = vendor.filter(|name| !name.is_empty());
            // The card of these processors has no memory of its own.
            let is_unified = is_arm && vendor.as_deref() == Some("Apple");
            let is_integrated = is_unified || text("spdisplays_integrated").as_deref() == Some("spdisplays_yes");
            let given = |name: &str| text(name).filter(|size| !size.is_empty());
            let (own, shared) = (given("spdisplays_vram"), given("spdisplays_vram_shared"));
            let has_shared = shared.is_some();
            let memory = own.or(shared).and_then(|text| size(&text));
            self.cards.push(Card {
                name: given("sppci_model").or_else(|| text("_name")),
                vendor,
                device_id: text("spdisplays_device-id"),
                kind: if is_integrated { Kind::Integrated } else { Kind::Unknown },
                kind_source: "system_profiler",
                bus_id: text("sppci_bus"),
                driver: text("spdisplays_driver_version"),
                dedicated_memory_bytes: memory.filter(|_| !is_unified && !has_shared),
                shared_memory_bytes: match is_unified {
                    true => self.memory.total_bytes,
                    false => memory.filter(|_| has_shared),
                },
                unified_memory: is_unified.then_some(true),
                source: "system_profiler",
            });
        }
    }
}

/// The number of the kernel's release, how it calls itself, and the number of
/// the system.
#[cfg(target_os = "macos")]
pub fn about() -> [String; 3] {
    [("uname", "-r"), ("uname", "-v"), ("sw_vers", "-productVersion")]
        .map(|(program, word)| super::output_of(program, &[word], false, &mut Vec::new()).trim().into())
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn answers_of_the_system() {
        let mut system = System::default();
        let values = "machdep.cpu.brand_string: Apple M1 (Virtual)\nhw.physicalcpu: 3\nhw.logicalcpu: 3\n\
                      hw.memsize: 7516192768\nhw.pagesize: 16384\n";
        let pages = "Mach Virtual Memory Statistics: (page size of 16384 bytes)\nPages free:      10.\n\
                     Pages active:  7.\nPages inactive:   20.\nPages speculative: 3.\n";
        system.add_values(values, pages);
        assert_eq!(system.processor.model.as_deref(), Some("Apple M1 (Virtual)"));
        assert_eq!((system.processor.physical_cores, system.processor.base_mhz), (Some(3), None));
        assert_eq!(system.memory.available_bytes, Some(33 * 16384));
        system.add_displays(
            &json!({"SPDisplaysDataType": [
                {"_name": "Apple M1", "sppci_model": "Apple M1", "spdisplays_vendor": "sppci_vendor_Apple"},
                {"_name": "x", "spdisplays_vendor": "Intel", "spdisplays_vram_shared": "1536 MB",
                 "spdisplays_integrated": "spdisplays_yes"},
                {"_name": "y", "spdisplays_vram": "8 GB"},
            ]}),
            true,
        );
        let memory: Vec<_> =
            system.cards.iter().map(|card| (card.dedicated_memory_bytes, card.shared_memory_bytes)).collect();
        assert_eq!(memory, [(None, Some(7_516_192_768)), (None, Some(1536 << 20)), (Some(8 << 30), None)]);
        let kinds: Vec<_> = system.cards.iter().map(|card| (card.kind, card.unified_memory)).collect();
        assert_eq!(kinds, [(Kind::Integrated, Some(true)), (Kind::Integrated, None), (Kind::Unknown, None)]);
    }
}

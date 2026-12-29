//! What Windows knows, asked with its PowerShell as in Python.

use serde_json::{Value, json};

use super::{Card, System, texts};

impl System {
    #[cfg(windows)]
    pub(super) fn read_windows(&mut self) {
        const QUERIES: [(&str, &str); 3] = [
            (
                "cpus",
                "Win32_Processor | Select-Object \
                 Name,NumberOfCores,NumberOfLogicalProcessors,CurrentClockSpeed,MaxClockSpeed",
            ),
            ("memory", "Win32_OperatingSystem | Select-Object TotalVisibleMemorySize,FreePhysicalMemory"),
            ("gpus", "Win32_VideoController | Select-Object Name,AdapterCompatibility,PNPDeviceID,DriverVersion"),
        ];
        let mut found = json!({});
        for (name, query) in QUERIES {
            let script = format!(
                "[Console]::OutputEncoding = [System.Text.UTF8Encoding]::new(); $ErrorActionPreference = 'Stop'; \
                 Get-CimInstance {query} | ConvertTo-Json -Depth 4 -Compress"
            );
            let words = ["-NoProfile", "-NonInteractive", "-Command", &script];
            let output = super::output_of("powershell.exe", &words, false, &mut self.warnings);
            let output = output.trim_start_matches('\u{feff}').trim();
            if output.is_empty() {
                continue;
            }
            match serde_json::from_str(output) {
                Ok(value) => found[name] = value,
                Err(e) => self.warnings.push(format!("CIM {name} returned invalid data: {e}")),
            }
        }
        self.add_windows(&found);
    }

    /// Takes over what the system answered. It has 32 bits for the memory of a
    /// card, so that is not said.
    fn add_windows(&mut self, found: &Value) {
        // One of a kind is no list.
        let rows = |name: &str| match &found[name] {
            Value::Array(rows) => rows.clone(),
            Value::Null => Vec::new(),
            one => vec![one.clone()],
        };
        let text = |row: &Value, name: &str| row[name].as_str().map(String::from);
        let chips = rows("cpus");
        if !chips.is_empty() {
            let mut names: Vec<String> = Vec::new();
            for name in chips.iter().map(|row| text(row, "Name").unwrap_or_default().trim().to_string()) {
                if !names.contains(&name) {
                    names.push(name);
                }
            }
            let sum = |name: &str| chips.iter().map(|row| row[name].as_u64().map(|n| n as usize)).sum();
            let most = |name: &str| chips.iter().filter_map(|row| row[name].as_f64()).reduce(f64::max);
            let own = &mut self.processor;
            own.model = Some(names.join("; ")).filter(|name| !name.is_empty());
            own.physical_cores = sum("NumberOfCores");
            own.logical_cores = sum("NumberOfLogicalProcessors").or(own.logical_cores);
            (own.current_mhz, own.max_mhz) = (most("CurrentClockSpeed"), most("MaxClockSpeed"));
        }
        let bytes = |name: &str| found["memory"][name].as_u64().map(|kilobytes| kilobytes * 1024);
        self.memory.total_bytes = bytes("TotalVisibleMemorySize");
        self.memory.available_bytes = bytes("FreePhysicalMemory");
        for row in rows("gpus") {
            let place = text(&row, "PNPDeviceID").unwrap_or_default();
            let ids = texts(pyext::re!(r"(?i)VEN_([0-9A-F]{4})&DEV_([0-9A-F]{4})"), &place);
            self.cards.push(Card {
                name: text(&row, "Name"),
                vendor: text(&row, "AdapterCompatibility"),
                device_id: ids.map(|ids| format!("0x{}:0x{}", ids[0].to_lowercase(), ids[1].to_lowercase())),
                driver: text(&row, "DriverVersion"),
                kind_source: "unknown",
                source: "cim",
                ..Card::default()
            });
        }
    }
}

/// The name of a release as Python gives it, by its build.
#[cfg_attr(not(windows), allow(dead_code))]
fn release(build: u32, is_server: bool) -> &'static str {
    match build {
        26100.. if is_server => "2025Server",
        20348.. if is_server => "2022Server",
        17763.. if is_server => "2019Server",
        _ if is_server => "2016Server",
        22000.. => "11",
        _ => "10",
    }
}

/// The name of the release, and its number.
#[cfg(windows)]
pub fn about() -> (String, String) {
    use windows_sys::Wdk::System::SystemServices::RtlGetVersion;
    use windows_sys::Win32::System::SystemInformation::{OSVERSIONINFOEXW, OSVERSIONINFOW};
    const WORKSTATION: u8 = 1;
    // SAFETY: zeros are valid, and the call gets the size of the structure.
    let known = unsafe {
        let mut known: OSVERSIONINFOEXW = std::mem::zeroed();
        known.dwOSVersionInfoSize = size_of::<OSVERSIONINFOEXW>() as u32;
        RtlGetVersion((&raw mut known).cast::<OSVERSIONINFOW>());
        known
    };
    let number = format!("{}.{}.{}", known.dwMajorVersion, known.dwMinorVersion, known.dwBuildNumber);
    (release(known.dwBuildNumber, known.wProductType != WORKSTATION).into(), number)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn answers_of_the_system() {
        let mut system = System::default();
        system.add_windows(&json!({
            "cpus": {"Name": "A CPU ", "NumberOfCores": 2, "NumberOfLogicalProcessors": 4, "CurrentClockSpeed": 2445,
                     "MaxClockSpeed": 3000},
            "memory": {"TotalVisibleMemorySize": 16776740, "FreePhysicalMemory": 1000},
            "gpus": [{"Name": "Basic", "AdapterCompatibility": "Microsoft", "PNPDeviceID": "VMBUS\\X"},
                     {"Name": "Card", "AdapterCompatibility": "NVIDIA", "DriverVersion": "1.2",
                      "PNPDeviceID": "PCI\\VEN_10DE&DEV_1B80&SUBSYS_1"}],
        }));
        let own = &system.processor;
        assert_eq!((own.model.as_deref(), own.physical_cores, own.logical_cores), (Some("A CPU"), Some(2), Some(4)));
        assert_eq!((own.current_mhz, own.max_mhz), (Some(2445.0), Some(3000.0)));
        assert_eq!(system.memory.available_bytes, Some(1_024_000));
        let ids: Vec<_> = system.cards.iter().map(|card| card.device_id.as_deref()).collect();
        assert_eq!(ids, [None, Some("0x10de:0x1b80")]);
        assert_eq!([release(26200, false), release(26100, true), release(19045, false)], ["11", "2025Server", "10"]);
    }
}

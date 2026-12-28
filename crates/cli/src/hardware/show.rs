//! The same for people to read. The reference has these texts in one language
//! each.

use std::fmt::Display;

use super::{Advice, Data, Info, Models, Probe, Selected, Times};

pub fn advice(advice: &Advice) -> String {
    let calibration = &advice.calibration;
    let mut lines = vec![
        format!("推荐启动上限：{}", advice.ceiling),
        format!("PDF/图片档位：{}", advice.pdf_image_tiers.join(", ")),
        format!("请求默认档位：{}", advice.default_request_tier),
        format!("推荐依据：{}", advice.reason),
        format!("可用 CPU：{}", advice.cpu_count),
        format!("小模型后端：{}", advice.small_backend),
        format!("VLM 引擎：{}", advice.vlm_engine),
        format!("实际设备：{}", advice.device),
        format!("校准状态：{} ({})", calibration.status, calibration.reason),
    ];
    lines.extend(advice.warnings.iter().map(|warning| format!("提示：{warning}")));
    lines.join("\n")
}

fn known<T: Display>(value: Option<T>) -> String {
    value.map(|value| value.to_string()).filter(|text| !text.is_empty()).unwrap_or_else(|| "unknown".into())
}

fn number(value: Option<f64>) -> String {
    known(value.map(pyext::float_repr))
}

fn gigabytes(bytes: Option<u64>) -> String {
    known(bytes.map(|bytes| format!("{:.3} GiB", bytes as f64 / f64::from(1 << 30))))
}

fn yes(value: bool) -> &'static str {
    if value { "True" } else { "False" }
}

/// `{a: 1, b: 2}`
fn listed(pairs: impl Iterator<Item = (String, String)>) -> String {
    format!("{{{}}}", pairs.map(|(name, value)| format!("{name}: {value}")).collect::<Vec<_>>().join(", "))
}

pub fn info(info: &Info) -> String {
    let (system, cpu) = (&info.system, &info.cpu);
    let mut lines = vec![
        format!("System: {} {} ({})", system.name, system.release, system.architecture),
        format!("OS version: {}", known(Some(&system.os_version))),
        format!("Distribution: {}", known(Some(&system.distribution))),
        format!("MinerU: {}", info.mineru.version),
        format!("CPU: {}", known(cpu.model.as_ref())),
        format!(
            "CPU cores: physical {}, logical {}, available to process {}",
            known(cpu.physical_cores),
            known(cpu.logical_cores),
            known(cpu.available_cores)
        ),
        format!(
            "CPU frequency (MHz): base {}, current {}, max {}",
            number(cpu.base_mhz),
            number(cpu.current_mhz),
            number(cpu.max_mhz)
        ),
        format!(
            "Memory: total {}, available {}",
            gigabytes(info.memory.total_bytes),
            gigabytes(info.memory.available_bytes)
        ),
        "Installed packages:".into(),
    ];
    lines.extend(info.packages.iter().map(|package| format!("  {} {}", package.name, package.version)));
    lines.push("System GPUs:".into());
    if info.gpus.is_empty() {
        lines.push("  None found; see warnings for any probe errors".into());
    }
    for card in &info.gpus {
        let (name, vendor, id) =
            (known(card.name.as_ref()), known(card.vendor.as_ref()), known(card.device_id.as_ref()));
        lines.push(format!("  {name} [{}], vendor {vendor}, ID {id}", card.kind.name()));
        let (driver, bus) = (known(card.driver.as_ref()), known(card.bus_id.as_ref()));
        lines.push(format!("    Source {}, driver {driver}, bus {bus}", card.source));
        lines.push(format!(
            "    Dedicated memory {}, shared memory {}, unified memory {}",
            gigabytes(card.dedicated_memory_bytes),
            gigabytes(card.shared_memory_bytes),
            known(card.unified_memory.map(yes))
        ));
    }
    lines.push("Runtimes:".into());
    info.runtimes.iter().for_each(|probe| add_probe(probe, &mut lines));
    add_settings(info, &mut lines);
    add_selection(info, &mut lines);
    lines.extend(info.warnings.iter().map(|warning| format!("Warning: {warning}")));
    lines.join("\n")
}

fn add_probe(probe: &Probe, lines: &mut Vec<String>) {
    let label = match probe.name {
        "selection" => "Backend selection",
        "onnx" => "ONNX Runtime",
        "llama-cpp" => "llama.cpp",
        _ => return,
    };
    match &probe.data {
        Data::Choice(choice) => {
            let (small, large) = (choice.small_backend, choice.vlm_engine);
            lines.push(format!("  Small model backend: {small}; VLM engine: {large}"));
        }
        Data::Models(models) => {
            lines.push(format!("  {label}: {}, {}", models.version, probe.status));
            add_models(models, lines);
        }
        Data::Large { devices } => {
            lines.push(format!("  {label}: {}", probe.status));
            let head = if devices.is_empty() { "    No visible GPU found" } else { "    Visible devices:" };
            lines.push(head.into());
            lines.extend(devices.iter().map(|device| format!("      {}: {}", device.name, device.description)));
        }
        Data::Vulkan { .. } | Data::Nothing {} => {
            lines.push(format!("  {label}: {}", probe.status));
            lines.extend(probe.error.iter().map(|why| format!("    {why}")));
        }
    }
}

fn is_unmeasured(selected: &Selected) -> bool {
    selected.reason == "calibration_required"
}

fn add_models(models: &Models, lines: &mut Vec<String>) {
    let short = |name: &String| match name.trim_end_matches("ExecutionProvider") {
        "Dml" => "DirectML".to_string(),
        "WebGpu" => "WebGPU".to_string(),
        name => name.to_string(),
    };
    let providers: Vec<String> = models.providers.iter().map(short).collect();
    if !providers.is_empty() {
        lines.push(format!("    Available providers: {}", providers.join(", ")));
    }
    let device = match &models.selected_device {
        selected if is_unmeasured(selected) => "pending calibration",
        Selected { device: Some("gpu"), .. } => "webgpu:gpu",
        selected => selected.device.unwrap_or("unknown"),
    };
    lines.push(format!("    Device selection: {device}"));
    lines.extend(models.adapter_error.iter().map(|why| format!("    Warning: {why}")));
}

fn add_settings(info: &Info, lines: &mut Vec<String>) {
    let settings = &info.effective_config;
    let pair = |name: &str, value: &str| (name.to_string(), value.to_string());
    let devices = &settings.settings;
    let all = [
        ("model.small_backend", &devices.small_backend),
        ("model.onnx_device", &devices.onnx_device),
        ("model.vlm.engine", &devices.vlm_engine),
    ];
    let all = all.into_iter().map(|(name, setting)| {
        let values = [pair("value", setting.value), pair("source", setting.source)];
        pair(name, &listed(values.into_iter()))
    });
    let remote = &settings.remote_vlm;
    let remote = [pair("enabled", yes(remote.enabled)), pair("source", remote.source)];
    let resolved = &settings.resolved;
    let resolved = [pair("small_backend", resolved.small_backend), pair("vlm_engine", resolved.vlm_engine)];
    lines.push("Effective configuration:".into());
    lines.push(format!("  config_file: {}", settings.config_file.display()));
    lines.push(format!("  settings: {}", listed(all)));
    lines.push(format!("  remote_vlm: {}", listed(remote.into_iter())));
    let environment = settings.environment.iter().map(|(name, value)| pair(name, value));
    lines.push(format!("  environment: {}", listed(environment)));
    lines.push(format!("  resolved: {}", listed(resolved.into_iter())));
}

/// Why a device was selected, in a sentence.
fn reason(name: &str) -> &str {
    match name {
        "configured_cpu" => "CPU selected by configuration",
        "configured_gpu" => "GPU selected by configuration; automatic benchmarking skipped",
        "discrete_gpu" => "The confirmed discrete GPU candidate meets the rules for skipping calibration",
        "discrete_gpu_memory_insufficient" => {
            "Discrete GPU total memory rounds to less than 6 GB; using CPU without calibration"
        }
        "discrete_gpu_memory_unavailable" => "Discrete GPU total memory is unavailable; using CPU without calibration",
        "unsupported_platform" => "ONNX GPU execution is unsupported on this platform; using CPU",
        "no_hardware_gpu" => "No usable ONNX GPU found; using CPU",
        "webgpu_architecture_policy" => "No GPU passed the WebGPU architecture and visibility checks; using CPU",
        "calibration_required" => "The candidate GPU requires OCR calibration before final device selection",
        "selection_unavailable" => "Device probing failed; selection could not be determined",
        other => other,
    }
}

fn add_selection(info: &Info, lines: &mut Vec<String>) {
    lines.push("Device selection and calibration:".into());
    lines.push("  Small model backend: onnx".into());
    let probe = info.runtimes.iter().find(|probe| probe.name == "onnx");
    let selected = match probe.map(|probe| &probe.data) {
        Some(Data::Models(models)) => &models.selected_device,
        _ => {
            lines.push("  Selected device: unknown".into());
            let why = known(probe.and_then(|probe| probe.error.as_ref()));
            lines.push(format!("  Selection reason: error, {why}"));
            add_times(&info.calibration, true, lines);
            return;
        }
    };
    let device = match selected.device {
        _ if is_unmeasured(selected) => "pending calibration",
        Some("gpu") => "webgpu:gpu",
        device => device.unwrap_or("unknown"),
    };
    lines.push(format!("  Selected device: {device}"));
    lines.push(format!("  Selection reason: {} ({})", reason(selected.reason), selected.reason));
    lines.extend(selected.warning.iter().map(|why| format!("  Device warning: {why}")));
    if selected.device == Some("gpu") {
        let scope = "read-only selection; GPU inference session has not been validated";
        lines.push(format!("  Validation scope: {scope}"));
    }
    let is_skipped = matches!(selected.reason, "discrete_gpu" | "configured_gpu");
    if is_skipped {
        lines.push("  Calibration: skipped".into());
    } else if is_unmeasured(selected) {
        lines.push("  Calibration: pending (info performs read-only checks without benchmarking)".into());
    } else if selected.device == Some("cpu") {
        lines.push("  Calibration: not performed (CPU is currently selected)".into());
    }
    add_times(&info.calibration, !is_skipped, lines);
}

fn add_times(times: &Times, is_expected: bool, lines: &mut Vec<String>) {
    match times.status {
        "present" => {
            lines.push("  ONNX calibration record:".into());
            let pairs = [
                ("path", Some(times.path.display().to_string())),
                ("status", Some(times.status.into())),
                ("matches_environment", times.matches_environment.map(|value| yes(value).into())),
                ("decision_valid", times.decision_valid.map(|value| yes(value).into())),
                ("outputs_match", times.outputs_match.map(|value| yes(value).into())),
                ("cpu_elapsed", times.cpu_elapsed.map(pyext::float_repr)),
                ("gpu_elapsed", times.gpu_elapsed.map(pyext::float_repr)),
                ("ratio", times.ratio.map(pyext::float_repr)),
                ("threshold", times.threshold.map(pyext::float_repr)),
                ("model_sha256", times.model_sha256.clone()),
            ];
            let known = pairs.into_iter().filter_map(|(name, value)| Some(format!("    {name}: {}", value?)));
            lines.extend(known);
        }
        "invalid" => {
            lines.push("  Calibration record: unavailable".into());
            lines.push(format!("    path: {}", times.path.display()));
            lines.push(format!("    error: {}", known(times.error.as_ref())));
        }
        _ if is_expected => lines.push("  Calibration record: no detailed record".into()),
        _ => {}
    }
}

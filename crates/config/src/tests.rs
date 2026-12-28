use super::*;

fn load(content: &str, variables: &[(&str, &str)]) -> Result<Loaded> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let name = format!("mineru-config-{}-{}.yaml", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed));
    let path = std::env::temp_dir().join(name);
    std::fs::write(&path, content).unwrap();
    let mut all: Vec<(String, String)> = variables.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect();
    all.push(("MINERU_CONFIG".into(), path.to_string_lossy().into_owned()));
    let known = all.clone();
    let get = move |name: &str| known.iter().find(|(n, _)| n == name).map(|(_, v)| v.clone());
    let out = Loaded::with(&get, all);
    std::fs::remove_file(path).unwrap();
    out
}

#[test]
fn environment_goes_before_file() {
    let file =
        "model:\n  onnx_device: gpu\n  vlm:\n    server_url: ' http://a.example/x/v1/ '\n    max_concurrency: 7\n";
    let variables = [("MINERU_MODEL_ONNX_DEVICE", "cpu"), ("MINERU_MODEL_VLM_HTTP_TIMEOUT", " 30 ")];
    let loaded = load(file, &variables).unwrap();
    let model = &loaded.config.model;
    assert_eq!(model.onnx_device, Device::Cpu);
    assert_eq!((model.vlm.server_url.as_str(), model.vlm.max_concurrency), ("http://a.example/x/", 7));
    assert_eq!(model.vlm.http_timeout, 30);
    assert_eq!(loaded.source("model.onnx_device"), Source::Environment);
    assert_eq!(loaded.source("model.vlm.server_url"), Source::File);
    assert_eq!(loaded.source("model.vlm.engine"), Source::Default);
}

#[test]
fn long_names_with_underscores() {
    let loaded = load(
        "{}",
        &[
            ("MINERU_DOCLIB_MANAGED_PARSE_SERVER_PORT", "1"),
            ("MINERU_DOCLIB_PARSE_SERVER_PROBE_TIMEOUT_SEC", "2"),
            ("MINERU_LLM_AIDED_API_KEY", "k"),
            ("MINERU_DOCLIB_TCP_ENABLED", "off"),
            ("MINERU_NOTHING", "3"),
        ],
    );
    let config = loaded.unwrap().config;
    assert_eq!((config.doclib.managed_parse_server.port, config.doclib.parse_server_probe_timeout_sec), (1, 2));
    assert_eq!((config.llm_aided.api_key.as_str(), config.doclib.tcp.enabled), ("k", Switch::Is(false)));
}

#[test]
fn variables_in_the_file() {
    let file = "model: {base_dir: '${ROOT}/m', source: \"${EMPTY:-'local'}\", vlm: {model: '${EMPTY-x}'}}";
    let model = load(file, &[("ROOT", "/r"), ("EMPTY", "")]).unwrap().config.model;
    assert_eq!((model.base_dir.as_str(), model.source.as_str(), model.vlm.model.as_str()), ("/r/m", "local", ""));
    assert!(load("model: {source: '${GONE}'}", &[]).is_err());
}

#[test]
fn mistakes() {
    for file in [
        "model: {stack: x}",
        "model: {onnx_device: tpu}",
        "model: {vlm: {server_url: 'ftp://x'}}",
        "model: {vlm: {server_url: 'http://a:b@x'}}",
        "model: {vlm: {max_concurrency: true}}",
        "flash: {layout_confidence_threshold: 2}",
        "llm_aided: {features: {title_leveling: yes}}",
        "render: {latex_delimiters: {inline: {left: '', right: x}}}",
    ] {
        assert!(load(file, &[]).is_err(), "{file}");
    }
    assert!(load("", &[]).is_ok());
    assert!(load("log: {level: ' Debug '}\nother: 1", &[]).is_ok_and(|l| l.config.log.level == Level::Debug));
}

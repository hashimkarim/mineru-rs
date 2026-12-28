//! MinerU's settings: the defaults, then `config.yaml`, then the environment.
//! The port of `config.py`.

mod lax;
mod place;
mod text;
mod token;
mod update;
mod yaml;

use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

pub use place::{expand, home, home_file};
pub use token::{is_token, load_for_library};
pub use update::write_private;

pub type Error = String;
pub type Result<T> = std::result::Result<T, Error>;

/// What a setting comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Default,
    File,
    Environment,
}

impl Source {
    pub fn name(self) -> &'static str {
        match self {
            Self::Default => "default",
            Self::File => "file",
            Self::Environment => "env",
        }
    }
}

/// Settings that are on, off or left to the program.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Switch {
    #[default]
    Auto,
    Is(bool),
}

macro_rules! names {
    ($(#[$meta:meta])* $kind:ident { $first:ident = $text:literal, $($more:ident = $name:literal),* $(,)? }) => {
        $(#[$meta])*
        #[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
        pub enum $kind {
            #[default]
            #[serde(rename = $text)]
            $first,
            $(#[serde(rename = $name)] $more,)*
        }

        impl $kind {
            pub const ALL: &[Self] = &[Self::$first, $(Self::$more),*];

            pub fn name(self) -> &'static str {
                match self {
                    Self::$first => $text,
                    $(Self::$more => $name,)*
                }
            }

            pub fn named(name: &str) -> Option<Self> {
                Self::ALL.iter().copied().find(|kind| kind.name() == name)
            }
        }
    };
}

names! {
    /// How much is logged.
    Level { Info = "info", Trace = "trace", Debug = "debug", Warning = "warning", Error = "error", Critical = "critical" }
}
names! {
    /// Where the small models run.
    Device { Auto = "auto", Cpu = "cpu", Gpu = "gpu" }
}
names! {
    /// What runs the small models.
    SmallBackend { Auto = "auto", Onnx = "onnx", Torch = "torch" }
}
names! {
    /// What runs the large model.
    LargeEngine { Auto = "auto", LlamaCpp = "llama-cpp", Vllm = "vllm", Lmdeploy = "lmdeploy", Mlx = "mlx" }
}
names! {
    /// Where versions of the program are looked up.
    Index { Auto = "auto", Pypi = "pypi", Tuna = "tuna" }
}

/// Settings with their values if nobody sets them.
macro_rules! settings {
    ($($(#[$meta:meta])* $kind:ident { $($(#[$field_meta:meta])* $field:ident: $type:ty = $default:expr),* $(,)? })*) => {
        $(
            $(#[$meta])*
            #[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
            #[serde(default)]
            pub struct $kind {
                $($(#[$field_meta])* pub $field: $type,)*
            }

            impl Default for $kind {
                fn default() -> Self {
                    Self { $($field: $default,)* }
                }
            }
        )*
    };
}

settings! {
    Config {
        log: Log = Log::default(),
        update_check: UpdateCheck = UpdateCheck::default(),
        flash: Flash = Flash::default(),
        doclib: Doclib = Doclib::default(),
        render: Render = Render::default(),
        llm_aided: LlmAided = LlmAided::default(),
        model: Model = Model::default(),
    }

    Log {
        #[serde(deserialize_with = "lax::level")]
        level: Level = Level::Info,
    }

    UpdateCheck {
        #[serde(with = "lax::switch")]
        enabled: Switch = Switch::Auto,
        source: Index = Index::Auto,
    }

    Flash {
        /// Pages whose own text is trusted less are read as pictures.
        #[serde(deserialize_with = "lax::share")]
        layout_confidence_threshold: f64 = 0.90,
    }

    Render {
        latex_delimiters: Delimiters = Delimiters::default(),
    }

    Delimiters {
        display: Delimiter = Delimiter { left: "$$".into(), right: "$$".into() },
        inline: Delimiter = Delimiter { left: "$".into(), right: "$".into() },
    }

    /// Help of a language model, which is off unless a feature is on.
    LlmAided {
        #[serde(skip_serializing)]
        api_key: String = String::new(),
        base_url: String = "https://dashscope.aliyuncs.com/compatible-mode/v1".into(),
        model: String = "qwen3.8-flash".into(),
        #[serde(deserialize_with = "lax::maybe_bool")]
        enable_thinking: Option<bool> = None,
        #[serde(deserialize_with = "lax::count")]
        max_concurrency: u32 = 16,
        #[serde(deserialize_with = "lax::bool")]
        allow_partial_title_leveling: bool = false,
        features: LlmFeatures = LlmFeatures::default(),
    }

    LlmFeatures {
        #[serde(deserialize_with = "lax::bool")]
        title_leveling: bool = false,
        #[serde(deserialize_with = "lax::bool")]
        cross_page_table_cell_merge: bool = false,
    }

    Model {
        base_dir: String = home_file("models"),
        source: String = "auto".into(),
        small_backend: SmallBackend = SmallBackend::Auto,
        onnx_device: Device = Device::Auto,
        /// Whether pictures of bent or turned pages are made straight.
        #[serde(deserialize_with = "lax::bool")]
        page_rectification: bool = true,
        vlm: Vlm = Vlm::default(),
    }

    /// The large model. A server goes before an engine on this computer.
    Vlm {
        engine: LargeEngine = LargeEngine::Auto,
        server_url: String = String::new(),
        #[serde(skip_serializing)]
        api_key: String = String::new(),
        model: String = String::new(),
        #[serde(deserialize_with = "lax::count")]
        http_timeout: u32 = 600,
        #[serde(deserialize_with = "lax::count")]
        max_concurrency: u32 = 100,
    }

    /// The document library.
    Doclib {
        auth: Auth = Auth::default(),
        uds: Uds = Uds::default(),
        tcp: Tcp = Tcp::default(),
        log: DoclibLog = DoclibLog::default(),
        sqlite: Sqlite = Sqlite::default(),
        endpoint_path: String = home_file("doclib.endpoint.json"),
        data_dir: String = home_file("doclib"),
        managed_parse_server: ManagedServer = ManagedServer::default(),
        #[serde(deserialize_with = "lax::int")]
        ingest_workers: i64 = 2,
        #[serde(deserialize_with = "lax::int")]
        parse_workers: i64 = 2,
        #[serde(deserialize_with = "lax::int")]
        scan_interval_sec: i64 = 300,
        #[serde(deserialize_with = "lax::int")]
        device_check_interval_sec: i64 = 5,
        #[serde(deserialize_with = "lax::int")]
        ingest_lock_timeout_sec: i64 = 60,
        #[serde(deserialize_with = "lax::int")]
        parse_lock_timeout_sec: i64 = 1800,
        #[serde(deserialize_with = "lax::int")]
        scan_lock_timeout_sec: i64 = 1800,
        #[serde(deserialize_with = "lax::int")]
        compaction_interval_sec: i64 = 3600,
        #[serde(deserialize_with = "lax::int")]
        parse_server_health_check_interval_sec: i64 = 30,
        #[serde(deserialize_with = "lax::int")]
        parse_server_probe_timeout_sec: i64 = 10,
        #[serde(deserialize_with = "lax::int")]
        parse_server_startup_grace_sec: i64 = 30,
        #[serde(deserialize_with = "lax::int")]
        parse_server_startup_timeout_sec: i64 = 600,
        #[serde(deserialize_with = "lax::int")]
        parse_server_stop_timeout_sec: i64 = 10,
    }

    Auth {
        token: Option<String> = None,
    }

    Uds {
        #[serde(with = "lax::switch")]
        enabled: Switch = Switch::Auto,
        path: String = home_file("doclib.sock"),
        #[serde(deserialize_with = "lax::int")]
        permission: i64 = 0o600,
    }

    Tcp {
        #[serde(with = "lax::switch")]
        enabled: Switch = Switch::Auto,
        host: String = "127.0.0.1".into(),
        #[serde(deserialize_with = "lax::int")]
        port: i64 = 15980,
        #[serde(deserialize_with = "lax::bool")]
        strict_port: bool = false,
        #[serde(deserialize_with = "lax::positive")]
        port_probe_count: u32 = 100,
        #[serde(deserialize_with = "lax::int")]
        backlog: i64 = 128,
        #[serde(deserialize_with = "lax::int")]
        timeout: i64 = 600,
    }

    DoclibLog {
        dir: String = home_file("logs"),
        app_path: Option<String> = None,
        access_path: Option<String> = None,
        stdout_path: Option<String> = None,
        stderr_path: Option<String> = None,
        parse_server_stdout_path: Option<String> = None,
        parse_server_stderr_path: Option<String> = None,
        #[serde(deserialize_with = "lax::maybe_level")]
        level: Option<Level> = None,
    }

    Sqlite {
        path: String = home_file("doclib.db"),
        #[serde(deserialize_with = "lax::natural")]
        busy_timeout_ms: u32 = 5000,
        #[serde(deserialize_with = "lax::natural")]
        lock_retry_attempts: u32 = 3,
        #[serde(deserialize_with = "lax::natural")]
        lock_retry_base_delay_ms: u32 = 50,
        #[serde(deserialize_with = "lax::int")]
        mmap_size: i64 = 268_435_456,
        #[serde(deserialize_with = "lax::int")]
        cache_size: i64 = -20_000,
        #[serde(deserialize_with = "lax::int")]
        wal_autocheckpoint: i64 = 1000,
        #[serde(deserialize_with = "lax::int")]
        journal_size_limit: i64 = 33_554_432,
        temp_store: String = "memory".into(),
        synchronous: String = "NORMAL".into(),
    }

    ManagedServer {
        host: String = "127.0.0.1".into(),
        #[serde(deserialize_with = "lax::int")]
        port: i64 = 16580,
        #[serde(deserialize_with = "lax::bool")]
        strict_port: bool = false,
        #[serde(deserialize_with = "lax::positive")]
        port_probe_count: u32 = 100,
    }
}

/// What stands around a formula.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Delimiter {
    pub left: String,
    pub right: String,
}

impl Doclib {
    /// Whether it can be reached by a socket on this computer.
    pub fn has_socket(&self) -> bool {
        match self.uds.enabled {
            Switch::Auto => cfg!(unix),
            Switch::Is(on) => on,
        }
    }

    /// Whether it can be reached over a port.
    pub fn has_port(&self) -> bool {
        match self.tcp.enabled {
            Switch::Auto => cfg!(windows),
            Switch::Is(on) => on,
        }
    }
}

impl DoclibLog {
    fn file(&self, own: &Option<String>, name: &str) -> String {
        own.clone().filter(|path| !path.is_empty()).unwrap_or_else(|| place::join(&self.dir, name))
    }

    pub fn app(&self) -> String {
        self.file(&self.app_path, "doclib.log")
    }

    pub fn access(&self) -> String {
        self.file(&self.access_path, "doclib.access.log")
    }

    pub fn stdout(&self) -> String {
        self.file(&self.stdout_path, "doclib.stdout.log")
    }

    pub fn stderr(&self) -> String {
        self.file(&self.stderr_path, "doclib.stderr.log")
    }

    pub fn parse_server_stdout(&self) -> String {
        self.file(&self.parse_server_stdout_path, "doclib.parse-server.stdout.log")
    }

    pub fn parse_server_stderr(&self) -> String {
        self.file(&self.parse_server_stderr_path, "doclib.parse-server.stderr.log")
    }
}

impl Vlm {
    /// Older names of the same settings must not say something else.
    pub fn check_environment(&self) -> Result<()> {
        if self.server_url.is_empty() {
            return Ok(());
        }
        let known = |name: &str| std::env::var(name).unwrap_or_default();
        let (key, model) = (known("MINERU_VL_API_KEY"), known("MINERU_VL_MODEL_NAME"));
        for (name, actual, expected, field) in [
            ("MINERU_VL_API_KEY", pyext::strip(&key), &self.api_key, "api_key"),
            ("MINERU_VL_MODEL_NAME", &model, &self.model, "model"),
        ] {
            if !actual.is_empty() && actual != expected {
                return Err(format!("{name} conflicts with model.vlm.{field}; unset the legacy environment variable"));
            }
        }
        Ok(())
    }
}

/// The settings and where they come from.
#[derive(Clone, Debug)]
pub struct Loaded {
    pub config: Config,
    pub file: PathBuf,
    pub has_file: bool,
    in_file: Value,
    in_environment: Value,
}

impl Loaded {
    /// Where a setting such as `model.onnx_device` comes from.
    pub fn source(&self, path: &str) -> Source {
        let is_in = |tree: &Value| path.split('.').try_fold(tree, |tree, name| tree.get(name)).is_some();
        match () {
            () if is_in(&self.in_environment) => Source::Environment,
            () if is_in(&self.in_file) => Source::File,
            () => Source::Default,
        }
    }

    pub fn load() -> Result<Loaded> {
        Self::with(&|name| std::env::var(name).ok(), std::env::vars())
    }

    fn with(
        variable: &dyn Fn(&str) -> Option<String>,
        all_variables: impl IntoIterator<Item = (String, String)>,
    ) -> Result<Loaded> {
        if variable("MINERU_MODEL_STACK").is_some() {
            let instead = "MINERU_MODEL_SMALL_BACKEND and MINERU_MODEL_VLM_ENGINE";
            return Err(format!("MINERU_MODEL_STACK was removed; use {instead}"));
        }
        let (file, has_file) = match variable("MINERU_CONFIG").filter(|path| !path.is_empty()) {
            Some(path) => {
                let path = place::expand(&path);
                if !path.is_file() {
                    return Err(format!("MinerU config file [{}] does not exist.", path.display()));
                }
                (path, true)
            }
            None => {
                let path = PathBuf::from(home_file("config.yaml"));
                let exists = path.is_file();
                (path, exists)
            }
        };
        let in_file = if has_file { read(&file, variable)? } else { Value::Object(Map::new()) };
        // a mistake in the file is one even if the environment says otherwise
        let mut all = Config::from_value(in_file.clone())?.tree();
        let in_environment = overrides(all_variables)?;
        merge(&mut all, in_environment.clone());
        Ok(Loaded { config: Config::from_value(all)?, file, has_file, in_file, in_environment })
    }
}

/// The settings in a file.
fn read(path: &Path, variable: &dyn Fn(&str) -> Option<String>) -> Result<Value> {
    let failed = |why: String| format!("{}: {why}", path.display());
    let content = std::fs::read_to_string(path).map_err(|e| failed(e.to_string()))?;
    match yaml::read(&content, &|text| text::filled(text, variable)).map_err(failed)? {
        tree @ Value::Object(_) => Ok(tree),
        _ => {
            pyext::log::Logger("config")
                .warning(&format!("MinerU config file [{}] is empty or invalid.", path.display()));
            Ok(Value::Object(Map::new()))
        }
    }
}

/// The settings among the variables: `MINERU_MODEL_VLM_SERVER_URL` is
/// `model.vlm.server_url`.
fn overrides(variables: impl IntoIterator<Item = (String, String)>) -> Result<Value> {
    let known = Config::default().tree();
    let mut out = Value::Object(Map::new());
    for (name, value) in variables {
        let Some(name) = name.strip_prefix("MINERU_").filter(|name| !matches!(*name, "" | "CONFIG")) else { continue };
        let Some(path) = find(&name.to_lowercase(), &known) else { continue };
        let mut place = &mut out;
        for part in path {
            if place.is_string() {
                return Err(format!("MINERU_{name} sets a part of what another variable sets as a whole"));
            }
            place = &mut place[part];
        }
        *place = Value::String(value);
    }
    Ok(out)
}

/// The path of a setting whose parts are joined by `_`.
fn find<'k>(name: &str, known: &'k Value) -> Option<Vec<&'k str>> {
    let mut fields: Vec<(&String, &Value)> = known.as_object()?.iter().collect();
    // the longest name first
    fields.sort_by_key(|(field, _)| std::cmp::Reverse(field.len()));
    fields.into_iter().find_map(|(field, inner)| {
        if name == field {
            return Some(vec![field.as_str()]);
        }
        let mut path = find(name.strip_prefix(field.as_str())?.strip_prefix('_')?, inner)?;
        path.insert(0, field);
        Some(path)
    })
}

fn merge(base: &mut Value, over: Value) {
    match (base, over) {
        (Value::Object(base), Value::Object(over)) => {
            for (name, value) in over {
                match base.get_mut(&name) {
                    Some(place) => merge(place, value),
                    None => {
                        base.insert(name, value);
                    }
                }
            }
        }
        (base, over) => *base = over,
    }
}

impl Config {
    /// All settings, also those that are not written.
    pub fn tree(&self) -> Value {
        let mut all = serde_json::to_value(self).expect("settings are JSON");
        all["llm_aided"]["api_key"] = self.llm_aided.api_key.clone().into();
        all["model"]["vlm"]["api_key"] = self.model.vlm.api_key.clone().into();
        all
    }

    fn from_value(tree: Value) -> Result<Config> {
        if tree["model"].get("stack").is_some() {
            return Err("model.stack was removed; use model.small_backend and model.vlm.engine".into());
        }
        let mut config: Config = serde_json::from_value(tree).map_err(|e| format!("invalid configuration: {e}"))?;
        let vlm = &mut config.model.vlm;
        vlm.api_key = pyext::strip(&vlm.api_key).into();
        vlm.model = pyext::strip(&vlm.model).into();
        vlm.server_url = text::server(&vlm.server_url)
            .ok_or("model.vlm.server_url must be an HTTP(S) service URL without credentials, query or fragment")?;
        let help = &config.llm_aided;
        if help.features.title_leveling || help.features.cross_page_table_cell_merge {
            for (name, value) in [("api_key", &help.api_key), ("base_url", &help.base_url), ("model", &help.model)] {
                if pyext::strip(value).is_empty() {
                    return Err(format!("llm_aided.{name} must be a non-empty string when an LLM feature is enabled"));
                }
            }
        }
        let marks = &config.render.latex_delimiters;
        if [&marks.display, &marks.inline].iter().any(|mark| mark.left.is_empty() || mark.right.is_empty()) {
            return Err("render.latex_delimiters must not be empty".into());
        }
        Ok(config)
    }
}

#[cfg(test)]
mod tests;

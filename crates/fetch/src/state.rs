//! What is known about files that are here.

use std::collections::BTreeMap;
use std::fs::{self, File};
use std::io::{self, Read, Write};
use std::path::Path;

use serde_json::{Value, json};
use sha2::{Digest, Sha256};

/// Says that a folder has all files that are listed in it.
const COMPLETE: &str = ".mineru_complete";

#[derive(Clone, Debug, PartialEq)]
pub struct Known {
    pub size: u64,
    /// SHA-256 as text.
    pub digest: Option<String>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Files(pub BTreeMap<String, Known>);

pub fn digest(path: &Path) -> io::Result<String> {
    let mut file = File::open(path)?;
    let mut digest = Sha256::new();
    let mut buffer = vec![0; 1 << 20];
    loop {
        match file.read(&mut buffer)? {
            0 => return Ok(hex(&digest.finalize())),
            n => digest.update(&buffer[..n]),
        }
    }
}

pub fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|b| format!("{b:02x}")).collect()
}

impl Known {
    pub fn matches(&self, path: &Path, reads_all: bool) -> bool {
        fs::metadata(path).is_ok_and(|data| data.is_file() && data.len() == self.size)
            && (!reads_all
                || self.digest.as_ref().is_none_or(|expected| digest(path).is_ok_and(|found| found == *expected)))
    }
}

/// Whether a name is one of a file inside of a folder, and not one that
/// belongs to those who load files.
pub fn is_payload(name: &str) -> bool {
    let mut parts = name.split('/').peekable();
    let last = name.rsplit('/').next().unwrap_or_default();
    parts.peek().is_some()
        && parts.all(|part| !matches!(part, "" | "." | ".." | ".cache" | "._____temp"))
        && !name.contains(['\\', ':'])
        && !name.chars().any(|c| c < ' ')
        && !last.starts_with(COMPLETE)
        && !matches!(last, ".mineru_files.json" | ".msc" | ".mdl" | ".mv")
}

impl Files {
    /// The files of a list that comes with the program.
    pub fn release(list: &str) -> Self {
        let list: Value = serde_json::from_str(list).expect("the list is JSON");
        let file = |file: &Value| {
            let known = Known { size: file["size"].as_u64()?, digest: Some(file["sha256"].as_str()?.into()) };
            Some((file["path"].as_str()?.to_owned(), known))
        };
        Self(list["files"].as_array().into_iter().flatten().filter_map(file).collect())
    }

    pub fn within(mut self, path: &str) -> Self {
        self.0.retain(|name, _| crate::is_in(name, path));
        self
    }

    pub fn only(&self, names: &[String]) -> Self {
        Self(self.0.iter().filter(|(name, _)| names.contains(name)).map(|(n, k)| (n.clone(), k.clone())).collect())
    }
}

pub fn missing(place: &Path, files: &Files, reads_all: bool) -> Vec<String> {
    let is_missing = |(name, known): &(&String, &Known)| !known.matches(&place.join(name), reads_all);
    files.0.iter().filter(is_missing).map(|(name, _)| name.clone()).collect()
}

/// What keeps a folder from being complete, by the list in it.
pub fn unready(place: &Path) -> Vec<String> {
    let marker = place.join(COMPLETE);
    let Ok(text) = fs::read(&marker) else { return vec![COMPLETE.into()] };
    if text.is_empty() {
        // MinerU 4.4 and older left an empty one
        let models: Vec<_> = fs::read_dir(place).into_iter().flatten().flatten().map(|entry| entry.path()).collect();
        let is_model = |path: &&std::path::PathBuf| {
            path.extension().is_some_and(|e| ["gguf", "safetensors", "onnx", "bin"].iter().any(|known| e == *known))
        };
        let models: Vec<_> = models.iter().filter(is_model).collect();
        let is_whole = !models.is_empty() && models.iter().all(|path| path.metadata().is_ok_and(|m| m.len() > 0));
        return if is_whole { Vec::new() } else { vec![COMPLETE.into()] };
    }
    let list: Value = serde_json::from_slice(&text).unwrap_or_default();
    let files = list["files"].as_object().filter(|files| list["version"] == 1 && !files.is_empty());
    let file = |(name, size): (&String, &Value)| {
        let known = Known { size: size.as_u64()?, digest: None };
        is_payload(name).then(|| (name.clone(), known))
    };
    let files: Option<BTreeMap<_, _>> = files.and_then(|files| files.iter().map(file).collect());
    files.map_or_else(|| vec![COMPLETE.into()], |files| missing(place, &Files(files), false))
}

/// Says that all files are there.
pub fn write(place: &Path, files: &Files) -> io::Result<()> {
    let sizes: BTreeMap<_, _> = files.0.iter().map(|(name, known)| (name, known.size)).collect();
    let new = place.join(format!("{COMPLETE}.{}.tmp", std::process::id()));
    let mut file = File::create(&new)?;
    writeln!(file, "{}", json!({"files": sizes, "version": 1}))?;
    file.sync_all()?;
    fs::rename(new, place.join(COMPLETE))
}

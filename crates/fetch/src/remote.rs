//! Hugging Face and ModelScope.

use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::thread;
use std::time::Duration;

use serde_json::Value;
use ureq::Agent;

use crate::state::{Files, Known, is_payload};
use crate::{LOG, Result};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Site {
    HuggingFace = 0,
    ModelScope = 1,
}

fn variable(name: &str) -> Option<String> {
    std::env::var(name).ok().map(|value| pyext::strip(&value).to_owned()).filter(|value| !value.is_empty())
}

impl Site {
    pub fn name(self) -> &'static str {
        match self {
            Self::HuggingFace => "huggingface",
            Self::ModelScope => "modelscope",
        }
    }

    fn address(self) -> String {
        let own = match self {
            Self::HuggingFace => variable("HF_ENDPOINT"),
            Self::ModelScope => variable("MODELSCOPE_ENDPOINT").or_else(|| variable("MODELSCOPE_DOMAIN")),
        };
        let own = own.map(|own| if own.contains("://") { own } else { format!("https://{own}") });
        let usual = || match self {
            Self::HuggingFace => "https://huggingface.co".into(),
            Self::ModelScope => "https://www.modelscope.cn".into(),
        };
        own.map_or_else(usual, |own| own.trim_end_matches('/').to_owned())
    }

    /// Who asks, if the user has said so.
    fn key(self) -> Option<String> {
        match self {
            Self::HuggingFace => variable("HF_TOKEN").map(|key| format!("Bearer {key}")),
            Self::ModelScope => None,
        }
    }
}

fn agent(seconds: u64) -> Agent {
    let wait = Some(Duration::from_secs(seconds));
    let config = Agent::config_builder()
        .http_status_as_error(false)
        .timeout_connect(wait)
        .timeout_recv_response(wait)
        .user_agent("mineru-rs");
    config.build().into()
}

/// Hugging Face if it can be reached.
pub fn nearest() -> Site {
    let agent = agent(3);
    let mut why = String::new();
    for _ in 0..2 {
        match agent.get(format!("{}/models", Site::HuggingFace.address())).call() {
            Ok(answer) if answer.status().as_u16() < 400 => return Site::HuggingFace,
            Ok(answer) => why = format!("status {}", answer.status()),
            Err(e) => why = e.to_string(),
        }
    }
    LOG.warning(&format!("Hugging Face cannot be reached ({why}); using ModelScope"));
    Site::ModelScope
}

/// The files of a repository as they are at one time.
pub struct Remote {
    pub site: Site,
    repo: String,
    revision: String,
    pub files: Files,
}

fn ask(site: Site, url: &str) -> Result<Value> {
    let agent = agent(30);
    let mut request = agent.get(url);
    if let Some(key) = site.key() {
        request = request.header("Authorization", key);
    }
    let mut answer = request.call()?;
    if answer.status() != 200 {
        return Err(format!("{url}: status {}", answer.status()).into());
    }
    let text = answer.body_mut().with_config().limit(1 << 26).read_to_string()?;
    Ok(serde_json::from_str(&text)?)
}

fn is_revision(text: &str) -> bool {
    (7..=64).contains(&text.len()) && text.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// The newest commit on ModelScope, by the address of its files.
fn newest(files: &str, repo: &str) -> Result<String> {
    let answer = ask(Site::ModelScope, &format!("{files}?Revision=master&Recursive=False"))?;
    let commit = &answer["Data"]["LatestCommitter"];
    let given = ["Id", "ShortId"].iter().filter_map(|name| commit[name].as_str());
    let short = given.into_iter().find(|id| !id.is_empty()).unwrap_or_default();
    // a file may tell the whole of a short one
    let of_files = answer["Data"]["Files"].as_array().into_iter().flatten().filter_map(|f| f["Revision"].as_str());
    let revision = of_files.into_iter().find(|id| id.len() >= 40 && id.starts_with(short)).unwrap_or(short);
    if !is_revision(revision) {
        return Err(format!("ModelScope did not return a fixed commit for {repo}").into());
    }
    Ok(revision.to_owned())
}

/// The files of a commit, or those of the newest.
pub fn list(site: Site, repo: &str, wanted: Option<&str>) -> Result<Remote> {
    let address = site.address();
    let (revision, found): (Option<String>, Vec<_>) = match site {
        Site::HuggingFace => {
            let at = wanted.map(|commit| format!("/revision/{commit}"));
            let answer = ask(site, &format!("{address}/api/models/{repo}{}?blobs=true", at.unwrap_or_default()))?;
            let file = |file: &Value| {
                let digest = file["lfs"]["sha256"].as_str().map(String::from);
                Some((file["rfilename"].as_str()?.to_owned(), file["size"].as_u64(), digest))
            };
            let files = answer["siblings"].as_array().into_iter().flatten().filter_map(file).collect();
            (answer["sha"].as_str().map(String::from), files)
        }
        Site::ModelScope => {
            let files = format!("{address}/api/v1/models/{repo}/repo/files");
            let revision = wanted.map_or_else(|| newest(&files, repo), |commit| Ok(commit.into()))?;
            let answer = ask(site, &format!("{files}?Revision={revision}&Recursive=True"))?;
            let file = |file: &Value| {
                let digest = file["Sha256"].as_str().filter(|d| d.len() == 64).map(String::from);
                let is_file = file["Type"] != "tree";
                Some((file["Path"].as_str().filter(|_| is_file)?.to_owned(), file["Size"].as_u64(), digest))
            };
            let files = answer["Data"]["Files"].as_array().into_iter().flatten().filter_map(file).collect();
            (Some(revision), files)
        }
    };
    let revision = revision.filter(|r| is_revision(r)).ok_or_else(|| format!("{repo} has no revision"))?;
    let mut files = Files::default();
    for (name, size, digest) in found {
        if is_payload(&name) {
            let size = size.ok_or_else(|| format!("{} does not tell the size of {name}", site.name()))?;
            files.0.insert(name, Known { size, digest });
        }
    }
    if files.0.is_empty() {
        return Err(format!("{repo} has no files on {}", site.name()).into());
    }
    Ok(Remote { site, repo: repo.into(), revision, files })
}

/// A path in an address.
fn quoted(path: &str, keeps_slash: bool) -> String {
    let is_plain = |b: u8| b.is_ascii_alphanumeric() || b"-._~".contains(&b) || keeps_slash && b == b'/';
    path.bytes().map(|b| if is_plain(b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect()
}

impl Remote {
    fn url(&self, name: &str) -> String {
        let (address, repo, revision) = (self.site.address(), &self.repo, &self.revision);
        match self.site {
            Site::HuggingFace => format!("{address}/{repo}/resolve/{revision}/{}", quoted(name, true)),
            Site::ModelScope => {
                format!("{address}/api/v1/models/{repo}/repo?Revision={revision}&FilePath={}", quoted(name, false))
            }
        }
    }

    /// Loads a file. One that was cut off goes on where it ended.
    pub fn load(&self, name: &str, expected: &Known, to: &Path) -> Result<()> {
        const TRIES: u32 = 5;
        let mut part = to.as_os_str().to_owned();
        part.push(".part");
        let part = PathBuf::from(part);
        let mut failure = String::new();
        for tries in 0..TRIES {
            if tries > 0 {
                LOG.warning(&format!("{name}: {failure}; trying again"));
                thread::sleep(Duration::from_secs(1 << (tries - 1)));
            }
            match self.go_on(name, expected, &part) {
                Ok(()) if expected.matches(&part, true) => {
                    fs::rename(&part, to)?;
                    return Ok(());
                }
                Ok(()) => {
                    failure = "the file is not what it should be".into();
                    fs::remove_file(&part)?;
                }
                Err(e) => failure = e.to_string(),
            }
        }
        Err(format!("cannot load {name} of {} from {}: {failure}", self.repo, self.site.name()).into())
    }

    fn go_on(&self, name: &str, expected: &Known, part: &Path) -> Result<()> {
        let mut have = fs::metadata(part).map_or(0, |data| data.len());
        if have > expected.size {
            fs::remove_file(part)?;
            have = 0;
        }
        if have == expected.size && have > 0 {
            return Ok(());
        }
        let agent = agent(30);
        let mut request = agent.get(self.url(name));
        if let Some(key) = self.site.key() {
            request = request.header("Authorization", key);
        }
        if have > 0 {
            request = request.header("Range", format!("bytes={have}-"));
        }
        let mut answer = request.call()?;
        let mut file = match answer.status().as_u16() {
            206 => File::options().append(true).open(part)?,
            200 => File::create(part)?,
            status => return Err(format!("status {status}").into()),
        };
        // one byte more shows that it is too long
        let left = expected.size - if answer.status() == 206 { have } else { 0 } + 1;
        let mut body = answer.body_mut().with_config().limit(u64::MAX).reader().take(left);
        let mut buffer = vec![0; 1 << 18];
        loop {
            match body.read(&mut buffer)? {
                0 => break,
                n => file.write_all(&buffer[..n])?,
            }
        }
        file.sync_all()?;
        match fs::metadata(part)?.len() {
            have if have < expected.size => Err(format!("ended after {have} of {} bytes", expected.size).into()),
            _ => Ok(()),
        }
    }
}

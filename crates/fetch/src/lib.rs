//! Which files MinerU's models have, and how they get here: the port of
//! `model/registry.py` and `model/download.py`. The folders can be shared with
//! Python's MinerU.

mod remote;
mod state;

use std::fmt;
use std::fs::{self, File};
use std::path::{Path, PathBuf};

use pyext::log::Logger;

pub use remote::Site;
use state::Files;
pub use state::digest;

const LOG: Logger = Logger("models");

pub type Error = Box<dyn std::error::Error + Send + Sync>;
pub type Result<T> = std::result::Result<T, Error>;

/// Files of models that are neither here nor where they are loaded from.
#[derive(Debug)]
pub struct Missing(String);

impl fmt::Display for Missing {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Missing {}

/// A set of models that is published together.
#[derive(Debug)]
pub struct Repo {
    pub name: &'static str,
    /// Its names on Hugging Face and ModelScope.
    sites: [&'static str; 2],
    /// The files with their digests, if they belong to this version.
    release: Option<&'static str>,
    /// The commits on the two sites that are used. `None` for the newest.
    revisions: Option<[&'static str; 2]>,
}

pub static SMALL_TORCH: Repo = Repo {
    name: "MinerU-4.5_models_torch",
    sites: ["opendatalab/MinerU-4.5_models_torch", "OpenDataLab/MinerU-4.5_models_torch"],
    release: Some(include_str!("../data/MinerU-4.5_models_torch.json")),
    revisions: None,
};
/// The small models, as the port uses them.
pub static SMALL: Repo = Repo {
    name: "MinerU-4.5_models_onnx",
    sites: ["opendatalab/MinerU-4.5_models_onnx", "OpenDataLab/MinerU-4.5_models_onnx"],
    release: Some(include_str!("../data/MinerU-4.5_models_onnx.json")),
    revisions: None,
};
pub static LARGE_TORCH: Repo = Repo {
    name: "MinerU2.5-Pro-2605-1.2B",
    sites: ["opendatalab/MinerU2.5-Pro-2605-1.2B", "OpenDataLab/MinerU2.5-Pro-2605-1.2B"],
    release: None,
    revisions: None,
};
/// The large model for llama.cpp.
pub static LARGE: Repo = Repo {
    name: "MinerU2.5-Pro-2605-1.2B-GGUF",
    sites: ["jinzhenj/MinerU2.5-Pro-2605-1.2B-GGUF", "jinzhenj/MinerU2.5-Pro-2605-1.2B-GGUF"],
    release: None,
    revisions: None,
};
/// The large model of the tier `paddleocr-vl`, which is not one of MinerU's.
pub static PADDLE: Repo = Repo {
    name: "PaddleOCR-VL-1.8-GGUF",
    sites: ["PaddlePaddle/PaddleOCR-VL-1.8-GGUF", "PaddlePaddle/PaddleOCR-VL-1.8-GGUF"],
    release: Some(include_str!("../data/PaddleOCR-VL-1.8-GGUF.json")),
    revisions: Some(["160d75aebaf1c56c6bd3b8b195e14d2a2b9b52a2", "c4d04eb93b9ddd7f36bac9343710b4419affeb23"]),
};
/// Those of MinerU.
pub static REPOS: [&Repo; 4] = [&SMALL_TORCH, &SMALL, &LARGE_TORCH, &LARGE];

/// The file of the large model, and that of the part that looks at pictures.
pub const LARGE_FILES: [&str; 2] = ["MinerU2.5-Pro-2605-1.2B-Q8_0.gguf", "mmproj-MinerU2.5-Pro-2605-1.2B-Q8_0.gguf"];
/// The same of [`PADDLE`].
pub const PADDLE_FILES: [&str; 2] = ["PaddleOCR-VL-1.8-GGUF.gguf", "PaddleOCR-VL-1.8-GGUF-mmproj.gguf"];

/// Where models are taken from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    /// Hugging Face if it can be reached, else ModelScope.
    Auto,
    Site(Site),
    /// Nowhere: what is missing is an error.
    Local,
}

impl Source {
    pub fn named(name: &str) -> Option<Self> {
        match pyext::strip(name).to_lowercase().as_str() {
            "auto" | "" => Some(Self::Auto),
            "huggingface" => Some(Self::Site(Site::HuggingFace)),
            "modelscope" => Some(Self::Site(Site::ModelScope)),
            "local" => Some(Self::Local),
            _ => None,
        }
    }
}

/// The folder with all models.
#[derive(Clone, Debug)]
pub struct Store {
    pub folder: PathBuf,
    pub source: Source,
}

pub fn repo(name: &str) -> Option<&'static Repo> {
    REPOS.into_iter().chain([&PADDLE]).find(|repo| repo.name == name)
}

impl Repo {
    /// Its files on a site.
    fn on(&self, site: Site) -> Result<remote::Remote> {
        remote::list(site, self.sites[site as usize], self.revisions.map(|both| both[site as usize]))
    }
}

/// Whether a file is `path` or in the folder `path`.
fn is_in(name: &str, path: &str) -> bool {
    path.is_empty() || name.strip_prefix(path).is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
}

impl Store {
    pub fn place(&self, repo: &Repo) -> PathBuf {
        self.folder.join(repo.name)
    }

    /// The files that are not there or not whole. Their digests are only
    /// looked at if `reads_all` is set.
    pub fn missing(&self, repo: &Repo, reads_all: bool) -> Vec<String> {
        let place = self.place(repo);
        match repo.release {
            Some(release) => state::missing(&place, &Files::release(release), reads_all),
            None => state::unready(&place),
        }
    }

    /// Makes sure that a model is there: a file or folder of `repo`, or all
    /// of it for an empty path.
    pub fn need(&self, repo: &Repo, path: &str) -> Result<PathBuf> {
        let place = self.place(repo);
        self.get(repo, path, false)?;
        Ok(if path.is_empty() { place } else { place.join(path) })
    }

    /// Fetches what is missing or broken.
    pub fn fetch(&self, repo: &Repo) -> Result<PathBuf> {
        self.get(repo, "", true)?;
        Ok(self.place(repo))
    }

    fn lock(&self, repo: &Repo) -> Result<File> {
        let folder = self.folder.join(".locks");
        fs::create_dir_all(&folder)?;
        // Windows only locks what may also be read.
        let file =
            File::options().create(true).read(true).append(true).open(folder.join(format!("{}.lock", repo.name)))?;
        file.lock()?;
        Ok(file)
    }

    fn get(&self, repo: &Repo, path: &str, checks_all: bool) -> Result<()> {
        let place = self.place(repo);
        let Some(release) = repo.release else { return self.get_all(repo, checks_all) };
        let files = Files::release(release).within(path);
        if files.0.is_empty() {
            return Err(format!("Unknown model path in {}: {path}", repo.name).into());
        }
        if !checks_all && state::missing(&place, &files, false).is_empty() {
            return Ok(());
        }
        let _lock = self.lock(repo)?;
        let missing = state::missing(&place, &files, checks_all);
        if missing.is_empty() {
            return Ok(());
        }
        let site = self.site(repo, &missing)?;
        let remote = repo.on(site)?;
        self.load(repo, &remote, &files.only(&missing))
    }

    /// The same for models whose files are only known to the site.
    fn get_all(&self, repo: &Repo, checks_all: bool) -> Result<()> {
        let place = self.place(repo);
        if !checks_all && state::unready(&place).is_empty() {
            return Ok(());
        }
        let _lock = self.lock(repo)?;
        let missing = state::unready(&place);
        if !checks_all && missing.is_empty() {
            return Ok(());
        }
        let site = self.site(repo, &missing)?;
        let remote = repo.on(site)?;
        let missing = state::missing(&place, &remote.files, checks_all);
        self.load(repo, &remote, &remote.files.only(&missing))?;
        state::write(&place, &remote.files)?;
        Ok(())
    }

    fn site(&self, repo: &Repo, missing: &[String]) -> Result<Site> {
        match self.source {
            Source::Site(site) => Ok(site),
            Source::Auto => Ok(remote::nearest()),
            Source::Local => Err(Missing(format!(
                "Model repo {} is not ready under {}; missing or invalid: {}. Run: mineru-kit models download {}",
                repo.name,
                self.place(repo).display(),
                missing.join(", "),
                repo.name
            ))
            .into()),
        }
    }

    /// Files are loaded next to the models and moved once they are whole.
    fn load(&self, repo: &Repo, remote: &remote::Remote, wanted: &Files) -> Result<()> {
        let (place, waiting) = (self.place(repo), self.folder.join(".downloads").join(repo.name));
        for (name, expected) in &wanted.0 {
            if !remote.files.0.contains_key(name) {
                return Err(Missing(format!("{} of {} is not on {}", name, repo.name, remote.site.name())).into());
            }
            let (part, target) = (waiting.join(name), place.join(name));
            for path in [&part, &target] {
                fs::create_dir_all(path.parent().unwrap_or(Path::new(".")))?;
            }
            if !expected.matches(&part, true) {
                LOG.info(&format!("loading {name} of {} from {}", repo.name, remote.site.name()));
                remote.load(name, expected, &part)?;
            }
            fs::rename(&part, &target)?;
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests;

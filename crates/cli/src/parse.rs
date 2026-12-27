//! `mineru-kit parse`: the port of `kit/commands/parse.py`, `kit/common.py`
//! and `kit/batch_parse.py`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use blocks::document::Tier;
use mineru::error::{Code, Error, Result};
use mineru::input;
use mineru::models::Models;
use mineru::pdf::{Ocr, Options};
use mineru::selection::Selection;

use crate::args::{Args, Opt};
use crate::{output, usage};

const HELP: &str = "\
Usage: mineru-kit parse [OPTIONS] INPUTS...

  Parse files or directories into markdown, middle JSON, or zip outputs.

Options:
  -o, --output PATH         Output path; required
  -p, --pages TEXT          PDF pages: '1-5,8', 'r3-r1' (counted from the end),
                            or 'all'; default: all pages
  -f, --format TEXT         Output format: markdown, middle_json, zip
                            [default: markdown]
  -v, --verbose             Verbose output
  --tier TEXT               Parse tier: flash, basic, standard, advanced
  --remote                  Use mineru.net official remote parse service
  --remote-url TEXT         Use a custom remote parse service URL
  --api-key TEXT            API key for remote parse service
  --ocr-mode TEXT           OCR mode: auto, txt, ocr [default: auto]
  --disable-image-analysis  Disable image analysis
  --help                    Show this message and exit.
";

const OPTIONS: &[Opt] = &[
    Opt { names: &["-o", "--output"], has_value: true },
    Opt { names: &["-p", "--pages"], has_value: true },
    Opt { names: &["-f", "--format"], has_value: true },
    Opt { names: &["-v", "--verbose"], has_value: false },
    Opt { names: &["--tier"], has_value: true },
    Opt { names: &["--remote"], has_value: false },
    Opt { names: &["--remote-url"], has_value: true },
    Opt { names: &["--api-key"], has_value: true },
    Opt { names: &["--ocr-mode"], has_value: true },
    Opt { names: &["--disable-image-analysis"], has_value: false },
    Opt { names: &["--help"], has_value: false },
];

/// Extensions of the files that can be converted.
const EXTENSIONS: &[&str] = &["pdf", "png", "jpg", "jpeg", "webp", "gif", "bmp", "tiff", "jp2"];

#[derive(Clone, Copy, PartialEq)]
enum Format {
    Markdown,
    MiddleJson,
    Zip,
}

impl Format {
    fn named(name: &str) -> Result<Self> {
        match name {
            "markdown" => Ok(Self::Markdown),
            "middle_json" => Ok(Self::MiddleJson),
            "zip" => Ok(Self::Zip),
            _ => Err(usage(format!("Unsupported format: {name}"))),
        }
    }

    fn name(self) -> &'static str {
        match self {
            Self::Markdown => "markdown",
            Self::MiddleJson => "middle_json",
            Self::Zip => "zip",
        }
    }

    fn extension(self) -> &'static str {
        match self {
            Self::Markdown => ".md",
            Self::MiddleJson => ".json",
            Self::Zip => ".zip",
        }
    }
}

fn tier(name: &str) -> Result<Tier> {
    match name {
        "flash" => Ok(Tier::Flash),
        "basic" => Ok(Tier::Basic),
        "standard" => Ok(Tier::Standard),
        "advanced" => Ok(Tier::Advanced),
        _ => Err(usage(format!("Unsupported tier: {name}"))),
    }
}

/// The name without its extension and the extension, as Python splits them.
fn split_name(path: &Path) -> (String, String) {
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    match name.rfind('.') {
        Some(at) if at > 0 && at + 1 < name.len() => (name[..at].into(), name[at + 1..].into()),
        _ => (name, String::new()),
    }
}

fn home(path: &str) -> PathBuf {
    match (path.strip_prefix('~'), std::env::var_os("HOME")) {
        (Some(""), Some(home)) => home.into(),
        (Some(rest), Some(home)) if rest.starts_with('/') => Path::new(&home).join(&rest[1..]),
        _ => path.into(),
    }
}

/// The files, and those in the folders that can be converted.
fn expand(inputs: &[PathBuf]) -> Result<Vec<PathBuf>> {
    let mut out = Vec::new();
    for path in inputs {
        if !path.is_dir() {
            out.push(path.clone());
            continue;
        }
        let entries = fs::read_dir(path).map_err(|e| usage(format!("{}: {e}", path.display())))?;
        let mut children: Vec<PathBuf> = entries.flatten().map(|entry| entry.path()).collect();
        children.sort();
        children.retain(|child| {
            // One that cannot be looked at is reported later.
            EXTENSIONS.contains(&split_name(child).1.to_lowercase().as_str())
                && fs::metadata(child).map_or(true, |data| data.is_file())
        });
        out.extend(children);
    }
    Ok(out)
}

/// Where the result for each file goes.
fn destinations(paths: &[PathBuf], output: &Path, format: Format, is_batch: bool) -> Result<Vec<PathBuf>> {
    if is_batch && output.exists() && !output.is_dir() {
        return Err(usage("When input is multiple files or directories, --output must be a directory path.".into()));
    }
    let real = |path: &Path| {
        let of = |path: &Path| fs::canonicalize(path).ok();
        let in_parent = || Some(of(path.parent()?)?.join(path.file_name()?));
        of(path).or_else(in_parent).unwrap_or_else(|| std::path::absolute(path).unwrap_or(path.into()))
    };
    let sources: Vec<PathBuf> = paths.iter().map(|path| real(path)).collect();
    let is_folder = is_batch || output.is_dir() || !output.exists() && split_name(output).1.is_empty();
    let mut seen: HashMap<PathBuf, &PathBuf> = HashMap::new();
    let mut out = Vec::new();
    for source in paths {
        let own = || output.join(format!("{}{}", split_name(source).0, format.extension()));
        let to = if is_folder { own() } else { output.to_path_buf() };
        let place = real(&to);
        if sources.contains(&place) {
            return Err(usage(format!("Output path must not be the same as the input file: {}", source.display())));
        }
        if let Some(other) = seen.insert(place, source) {
            return Err(usage(format!(
                "Output name collision: {} and {} both map to {}",
                other.display(),
                source.display(),
                to.display()
            )));
        }
        out.push(to);
    }
    Ok(out)
}

/// The folder with the models.
fn models() -> PathBuf {
    let base = std::env::var_os("MINERU_MODEL_BASE_DIR").map(PathBuf::from).unwrap_or_else(|| {
        let own = std::env::var_os("MINERU_HOME").map(PathBuf::from);
        own.unwrap_or_else(|| home("~/.mineru")).join("models")
    });
    base.join("MinerU-4.5_models_onnx")
}

fn convert(path: &Path, models: &Models, options: &Options) -> Result<blocks::document::Document> {
    let failed = |e: std::io::Error| {
        let code = match e.kind() {
            std::io::ErrorKind::NotFound => Code::FileNotFound,
            std::io::ErrorKind::PermissionDenied => Code::FilePermissionDenied,
            _ => Code::ParseFailed,
        };
        Error::new(code, format!("{}: {e}", path.display()))
    };
    let is_known = EXTENSIONS.contains(&split_name(path).1.to_lowercase().as_str());
    if !fs::metadata(path).map_err(failed)?.is_file() || !is_known {
        return Err(Error::new(Code::FileTypeUnsupported, format!("Unsupported file type: {}", path.display())));
    }
    input::convert(fs::read(path).map_err(failed)?, &split_name(path).1, models, options)
}

fn save(document: blocks::document::Document, to: &Path, format: Format) -> Result<()> {
    let content = match format {
        Format::Markdown => output::markdown(&document).into_bytes(),
        Format::MiddleJson => output::middle_json(document).map_err(Error::failed)?.into_bytes(),
        Format::Zip => output::zip(document).map_err(Error::failed)?,
    };
    fs::write(to, content).map_err(|e| Error::failed(format!("{}: {e}", to.display())))
}

/// Whether the other files are still worth a try after this error.
fn is_about_file(code: Code) -> bool {
    use Code::*;
    matches!(code, FileCorrupted | FileEncrypted | ResourceLimit | FileNotFound | FilePermissionDenied)
}

pub fn run(words: &[&str]) -> Result<ExitCode> {
    let args = Args::read(words, OPTIONS)?;
    if args.has("--help") {
        print!("{HELP}");
        return Ok(ExitCode::SUCCESS);
    }
    let output = args.value("--output").ok_or_else(|| usage("Missing option '-o' / '--output'.".into()))?;
    let mut options = Options::new(tier(args.value("--tier").unwrap_or("standard"))?);
    options.long_pages = input::long_pages()?;
    let models = Models::new(models());
    options.ocr = match args.value("--ocr-mode").unwrap_or("auto") {
        "auto" => Ocr::Auto,
        "txt" => Ocr::Txt,
        "ocr" => Ocr::Ocr,
        other => return Err(usage(format!("Unsupported OCR mode: {other}"))),
    };
    let format = Format::named(args.value("--format").unwrap_or("markdown"))?;
    options.pages = Selection::parse(args.value("--pages").unwrap_or_default())?;
    if args.has("--remote") || args.has("--remote-url") {
        return Err(usage("Remote services are not supported yet.".into()));
    }
    if args.rest.is_empty() {
        return Err(usage("At least one input path is required.".into()));
    }
    let inputs: Vec<PathBuf> = args.rest.iter().map(|path| home(path)).collect();
    let is_batch = inputs.len() > 1 || inputs[0].is_dir();
    let paths = expand(&inputs)?;
    if paths.is_empty() {
        return Err(usage("No input files found.".into()));
    }
    let destinations = destinations(&paths, &home(output), format, is_batch)?;
    let folder = destinations[0].parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(|e| usage(format!("{}: {e}", folder.display())))?;
    let (mut succeeded, mut skipped, mut failed, mut is_stopped) = (0, 0, 0, false);
    for (path, to) in paths.iter().zip(&destinations) {
        let result = convert(path, &models, &options);
        let document = match result {
            Ok(document) => document,
            Err(e) if !is_batch => {
                return Err(Error::new(e.code, format!("Failed to parse {}: {e}", path.display())));
            }
            Err(e) if e.code == Code::FileTypeUnsupported => {
                skipped += 1;
                println!("Skipped {}: [{}] {e}", path.display(), e.code.name());
                continue;
            }
            Err(e) => {
                failed += 1;
                eprintln!("Error: Failed to parse {}: [{}] {e}", path.display(), e.code.name());
                is_stopped = !is_about_file(e.code);
                if is_stopped {
                    break;
                }
                continue;
            }
        };
        if let Err(e) = save(document, to, format) {
            if !is_batch {
                return Err(e);
            }
            failed += 1;
            is_stopped = true;
            eprintln!("Error: Failed to write {}: {e}", to.display());
            break;
        }
        succeeded += 1;
        if args.has("--verbose") {
            println!("{} -> {} ({})", path.display(), to.display(), format.name());
        }
    }
    if !is_batch {
        println!("Parsed {succeeded} input(s).");
        return Ok(ExitCode::SUCCESS);
    }
    let left = paths.len() - succeeded - skipped - failed;
    println!("Batch finished: succeeded={succeeded}, skipped={skipped}, failed={failed}, unprocessed={left}.");
    let is_good = succeeded > 0 && failed == 0 && !is_stopped;
    Ok(if is_good { ExitCode::SUCCESS } else { ExitCode::FAILURE })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names_are_split_as_in_python() {
        let split = |name: &str| split_name(Path::new(name));
        assert_eq!(split("a/b.c.pdf"), ("b.c".into(), "pdf".into()));
        assert_eq!(split(".pdf"), (".pdf".into(), String::new()));
        assert_eq!(split("a."), ("a.".into(), String::new()));
    }
}

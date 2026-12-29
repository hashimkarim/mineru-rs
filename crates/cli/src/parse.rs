//! `mineru-kit parse`: the port of `kit/commands/parse.py`, `kit/common.py`
//! and `kit/batch_parse.py`.

use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use blocks::document::{Document, Tier};
use client::{Failure, OFFICIAL, Order, Remote};
use config::expand as expand_user;
use mineru::error::{Code, Error, Result};
use mineru::input::{self, split_name};
use mineru::models::Models;
use mineru::pdf::{Ocr, Options};
use mineru::selection::Selection;
use mineru::settings;
use render::{Delimiters, output};

use crate::args::{Args, Opt};
use crate::say::say;
use crate::{End, misuse, usage};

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
            _ => Err(usage(say!("Unsupported format: {format}", format = name))),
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
    Tier::named(name).ok_or_else(|| usage(format!("Unsupported tier: {name}")))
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
            input::is_convertible(&split_name(child).1.to_lowercase())
                && fs::metadata(child).map_or(true, |data| data.is_file())
        });
        out.extend(children);
    }
    Ok(out)
}

/// Where the result for each file goes.
fn destinations(paths: &[PathBuf], output: &Path, format: Format, is_batch: bool) -> Result<Vec<PathBuf>> {
    if is_batch && output.exists() && !output.is_dir() {
        return Err(usage(say!("When input is multiple files or directories, --output must be a directory path.")));
    }
    let real = |path: &Path| {
        let of = |path: &Path| fs::canonicalize(path).ok();
        let in_parent = || Some(of(path.parent()?)?.join(path.file_name()?));
        of(path).or_else(in_parent).unwrap_or_else(|| std::path::absolute(path).unwrap_or(path.into()))
    };
    let sources: Vec<PathBuf> = paths.iter().map(|path| real(path)).collect();
    let name = |path: &PathBuf| path.file_name().unwrap_or_default().to_string_lossy().into_owned();
    let is_folder = is_batch || output.is_dir() || !output.exists() && split_name(output).1.is_empty();
    let mut seen: HashMap<PathBuf, &PathBuf> = HashMap::new();
    let mut out = Vec::new();
    for source in paths {
        let own = || output.join(format!("{}{}", split_name(source).0, format.extension()));
        let to = if is_folder { own() } else { output.to_path_buf() };
        let place = real(&to);
        if sources.contains(&place) {
            return Err(usage(say!(
                "Output path must not be the same as the input file: {path}",
                path = source.display()
            )));
        }
        if let Some(other) = seen.insert(place, source) {
            return Err(usage(say!(
                "Output name collision: {existing} and {source} both map to {dest}",
                existing = name(other),
                source = name(source),
                dest = to.display(),
            )));
        }
        out.push(to);
    }
    Ok(out)
}

/// Who converts the files.
enum Converter {
    Here { models: Box<Models>, options: Box<Options> },
    There { server: Box<Remote>, order: Order },
}

/// Reads a file, if it is of a kind that can be converted.
fn check(path: &Path) -> Result<()> {
    let failed = |e: std::io::Error| {
        let code = match e.kind() {
            std::io::ErrorKind::NotFound => Code::FileNotFound,
            std::io::ErrorKind::PermissionDenied => Code::FilePermissionDenied,
            _ => Code::ParseFailed,
        };
        Error::new(code, format!("{}: {e}", path.display()))
    };
    let is_known = input::is_convertible(&split_name(path).1.to_lowercase());
    if !fs::metadata(path).map_err(failed)?.is_file() || !is_known {
        return Err(Error::new(
            Code::FileTypeUnsupported,
            say!("Unsupported file type: {path}", path = path.display()),
        ));
    }
    Ok(())
}

/// Why a file was not converted.
struct Miss {
    why: Failure,
    /// It ended the process that read it. The next file gets a new one.
    is_fatal: bool,
}

impl From<Error> for Miss {
    fn from(e: Error) -> Self {
        Self { is_fatal: e.is_fatal, why: e.into() }
    }
}

impl From<Failure> for Miss {
    fn from(why: Failure) -> Self {
        Self { why, is_fatal: false }
    }
}

impl Converter {
    fn convert(&self, path: &Path) -> std::result::Result<Document, Miss> {
        check(path)?;
        match self {
            Self::Here { models, options } => {
                let data = fs::read(path).map_err(|e| Error::failed(format!("{}: {e}", path.display())))?;
                Ok(input::convert(data, path, models, options)?)
            }
            Self::There { server, order } => Ok(server.convert(path, order, |_| {})?.document),
        }
    }
}

/// The address of the server, if one is to convert the files.
fn server_url(args: &Args) -> Result<Option<&str>> {
    match (args.has("--remote"), args.value("--remote-url").filter(|url| !url.is_empty())) {
        (true, Some(_)) => Err(usage(say!("--remote and --remote-url are mutually exclusive."))),
        (true, None) => Ok(Some(OFFICIAL)),
        (false, url) => Ok(url),
    }
}

/// Files of other kinds than PDF and pictures cannot be read more carefully.
fn check_tier(path: &Path, tier: Tier) -> Result<()> {
    let extension = split_name(path).1.to_lowercase();
    if tier != Tier::Flash && input::FLASH_ONLY.contains(&extension.as_str()) {
        let tier = tier.name();
        return Err(Error::failed(format!(
            "Tier '{tier}' is only supported for PDF and image files; '{extension}' files use tier 'flash'."
        )));
    }
    Ok(())
}

fn save(document: Document, to: &Path, format: Format, delimiters: &Delimiters) -> Result<()> {
    let content = match format {
        Format::Markdown => output::markdown(&document, delimiters).into_bytes(),
        Format::MiddleJson => output::middle_json(document).map_err(Error::failed)?.into_bytes(),
        Format::Zip => output::zip(document, delimiters).map_err(Error::failed)?,
    };
    fs::write(to, content).map_err(|e| Error::failed(format!("{}: {e}", to.display())))
}

/// The errors after which the other files are still worth a try.
const ABOUT_FILE: [&str; 6] = [
    "file_corrupted",
    "file_encrypted",
    // Only servers say that.
    "file_too_large",
    "resource_limit",
    "file_not_found",
    "file_permission_denied",
];

pub fn run(words: &[&str]) -> Result<ExitCode, End> {
    let args = Args::read(words, OPTIONS)?;
    if args.has("--help") {
        print!("{}", crate::say::help(HELP));
        return Ok(ExitCode::SUCCESS);
    }
    let output = args.value("--output").ok_or_else(|| misuse("Missing option '-o' / '--output'.".into()))?;
    let config = settings::load()?;
    let given = args.value("--tier").map(tier).transpose()?;
    let mode = args.value("--ocr-mode").unwrap_or("auto");
    let ocr = Ocr::named(mode).ok_or_else(|| usage(say!("Unsupported OCR mode: {mode}", mode)))?;
    let format = Format::named(args.value("--format").unwrap_or("markdown"))?;
    let pages = Selection::parse(args.value("--pages").unwrap_or_default())?;
    let delimiters = settings::delimiters(&config);
    let converter = match server_url(&args)? {
        Some(url) => {
            let server = Remote::new(Some(url), args.value("--api-key")).map_err(|e| usage(e.message))?;
            let order = Order { tier: given, ocr: Some(ocr.name()), pages: pages.normalized() };
            Converter::There { server: Box::new(server), order }
        }
        None => {
            let mut options = settings::options(&config, given.unwrap_or(Tier::Standard))?;
            (options.ocr, options.pages) = (ocr, pages);
            options.describes_pictures = !args.has("--disable-image-analysis");
            let models = settings::models(&config, options.tier)?;
            Converter::Here { models: models.into(), options: options.into() }
        }
    };
    if args.rest.is_empty() {
        return Err(usage(say!("At least one input path is required.")).into());
    }
    let inputs: Vec<PathBuf> = args.rest.iter().map(|path| expand_user(path)).collect();
    let is_batch = inputs.len() > 1 || inputs[0].is_dir();
    let paths = expand(&inputs)?;
    if paths.is_empty() {
        return Err(usage(say!("No input files found.")).into());
    }
    let destinations = destinations(&paths, &expand_user(output), format, is_batch)?;
    let folder = destinations[0].parent().filter(|p| !p.as_os_str().is_empty()).unwrap_or(Path::new("."));
    fs::create_dir_all(folder).map_err(|e| usage(format!("{}: {e}", folder.display())))?;
    if let (false, Converter::Here { .. }, Some(tier)) = (is_batch, &converter, given) {
        check_tier(&paths[0], tier)?;
    }
    let (mut succeeded, mut skipped, mut failed, mut is_stopped) = (0, 0, 0, false);
    for (path, to) in paths.iter().zip(&destinations) {
        // what a file is that cannot be converted, its content says; the user knows it by its name
        let why = |e: &Failure| match e.code == Code::FileTypeUnsupported.name() {
            true => say!("Unsupported file type: {path}", path = path.display()),
            false => e.to_string(),
        };
        let document = match converter.convert(path) {
            Ok(document) => document,
            Err(Miss { why: e, .. }) if !is_batch => {
                return Err(Error::failed(say!(
                    "Failed to parse {path}: {error}",
                    path = path.display(),
                    error = why(&e)
                ))
                .into());
            }
            Err(Miss { why: e, .. }) if e.code == Code::FileTypeUnsupported.name() => {
                skipped += 1;
                println!(
                    "{}",
                    say!("Skipped {path}: [{code}] {error}", path = path.display(), code = e.code, error = why(&e))
                );
                continue;
            }
            Err(Miss { why: e, is_fatal }) => {
                failed += 1;
                eprintln!(
                    "{} {}",
                    say!("Error:"),
                    say!(
                        "Failed to parse {path}: {error}",
                        path = path.display(),
                        error = format!("[{}] {}", e.code, why(&e))
                    )
                );
                is_stopped = !is_fatal && !ABOUT_FILE.contains(&e.code.as_str());
                if is_stopped {
                    break;
                }
                continue;
            }
        };
        if let Err(e) = save(document, to, format, &delimiters) {
            if !is_batch {
                return Err(e.into());
            }
            failed += 1;
            is_stopped = true;
            eprintln!("{} {}", say!("Error:"), say!("Failed to write {path}: {error}", path = to.display(), error = e));
            break;
        }
        succeeded += 1;
        if args.has("--verbose") {
            // as Python shows a dictionary
            let parts = [("input", path.display().to_string()), ("output", to.display().to_string())];
            let parts = parts.iter().map(|(name, value)| format!("'{name}': {}", pyext::str_repr(value)));
            let parts: Vec<String> = parts.chain([format!("'format': '{}'", format.name())]).collect();
            println!("{{{}}}", parts.join(", "));
        }
    }
    if !is_batch {
        println!("{}", say!("Parsed {count} input(s).", count = succeeded));
        return Ok(ExitCode::SUCCESS);
    }
    let left = paths.len() - succeeded - skipped - failed;
    println!(
        "{}",
        say!(
            "Batch finished: succeeded={succeeded}, skipped={skipped}, failed={failed}, unprocessed={unprocessed}.",
            succeeded,
            skipped,
            failed,
            unprocessed = left
        )
    );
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

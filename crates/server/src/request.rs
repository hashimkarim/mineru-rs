//! What a task is asked for: the port of the checks in `tasks/contracts.py`
//! and `tasks/http.py`. If more than one thing is wrong, the same one is
//! reported as there.

use blocks::document::Tier;
use mineru::pdf::Ocr;
use mineru::selection::Selection;
use render::output::Format;
use serde_json::{Map, Value};
use url::Url;

use crate::problem::{Problem, Result};

pub const MAX_FILES: usize = 100;

/// What holds for all files of a task.
#[derive(Clone, Debug)]
pub struct Options {
    /// `None` until the server has chosen one.
    pub tier: Option<Tier>,
    pub ocr: Ocr,
    pub formats: Vec<Format>,
}

/// A file that is to be converted.
#[derive(Clone, Debug, PartialEq)]
pub struct Input {
    pub name: String,
    pub bytes: Option<u64>,
    pub url: Option<String>,
    pub sha256: Option<String>,
    /// In its usual form; empty if none were chosen.
    pub pages: String,
}

/// The extension in lower case. A name without a dot is one itself.
pub fn extension(name: &str) -> String {
    let (_, extension) = mineru::input::split_name(name.as_ref());
    if extension.is_empty() { name.to_lowercase().trim_start_matches('.').into() } else { extension.to_lowercase() }
}

fn wrong(at: &str, why: &str) -> Problem {
    if at.is_empty() {
        return Problem::invalid(format!("Invalid request: {why}"));
    }
    Problem::invalid(format!("Invalid request: {at}: {why}")).at(at)
}

/// An object whose fields are taken one by one, in the order in which they
/// are checked.
struct Fields<'a> {
    object: &'a Map<String, Value>,
    place: String,
    known: Vec<&'static str>,
}

impl<'a> Fields<'a> {
    fn new(value: &'a Value, place: &str) -> Result<Self> {
        let object = value.as_object().ok_or_else(|| wrong(place, "Input should be an object"))?;
        Ok(Self { object, place: place.into(), known: Vec::new() })
    }

    fn place(&self, name: &str) -> String {
        if self.place.is_empty() { name.into() } else { format!("{}.{name}", self.place) }
    }

    fn take(&mut self, name: &'static str) -> Option<&'a Value> {
        self.known.push(name);
        self.object.get(name)
    }

    /// `None` for a field that is missing or null.
    fn given(&mut self, name: &'static str) -> Option<&'a Value> {
        self.take(name).filter(|value| !value.is_null())
    }

    fn text(&self, name: &str, value: &'a Value) -> Result<&'a str> {
        value.as_str().ok_or_else(|| wrong(&self.place(name), "Input should be a string"))
    }

    fn one_of<T>(&self, name: &str, value: &Value, read: impl Fn(&str) -> Option<T>) -> Result<T> {
        value.as_str().and_then(read).ok_or_else(|| wrong(&self.place(name), "Input is none of the possible values"))
    }

    fn finish(self) -> Result<()> {
        match self.object.keys().find(|key| !self.known.contains(&key.as_str())) {
            Some(key) => Err(wrong(&self.place(key), "Extra inputs are not permitted")),
            None => Ok(()),
        }
    }
}

pub fn check_name(name: &str) -> std::result::Result<(), &'static str> {
    if !(1..=1024).contains(&pyext::len(name)) || name == "." || name == ".." {
        return Err("a name has 1 to 1024 characters and is not '.' or '..'");
    }
    if name.contains(['/', '\\', ':']) {
        return Err("a name has no '/', '\\' or ':'");
    }
    if name.chars().any(char::is_control) {
        return Err("a name has no control characters");
    }
    Ok(())
}

/// The address of a page if it can be one.
pub fn web_address(text: &str) -> Option<Url> {
    Url::parse(text).ok().filter(|url| matches!(url.scheme(), "http" | "https") && url.has_host())
}

/// The pages of a file are not checked yet. `None` if there are none.
fn read_input(value: &Value, place: &str) -> Result<(Input, Option<String>)> {
    let mut fields = Fields::new(value, place)?;
    let name = fields.take("file_name").ok_or_else(|| wrong(&fields.place("file_name"), "Field required"))?;
    let name = fields.text("file_name", name)?;
    check_name(name).map_err(|why| wrong(&fields.place("file_name"), why))?;
    let count = |value: &Value| value.as_u64().filter(|count| *count > 0);
    let bytes = match fields.given("bytes") {
        Some(value) => Some(count(value).ok_or_else(|| wrong(&fields.place("bytes"), "not a number of bytes"))?),
        None => None,
    };
    let url = fields.given("url").map(|value| fields.text("url", value)).transpose()?;
    let sha256 = fields.given("sha256sum").map(|value| fields.text("sha256sum", value)).transpose()?;
    let is_hash = |text: &str| text.len() == 64 && text.bytes().all(|c| matches!(c, b'0'..=b'9' | b'a'..=b'f'));
    if sha256.is_some_and(|text| !is_hash(text)) {
        return Err(wrong(&fields.place("sha256sum"), "not a SHA-256 sum in lower case"));
    }
    let pages = fields.given("page_range").map(|value| fields.text("page_range", value)).transpose()?;
    fields.finish()?;
    if url.is_none() && bytes.is_none() {
        return Err(wrong(place, "bytes is required when url is not supplied"));
    }
    if url.is_some_and(|url| web_address(url).is_none()) {
        return Err(wrong(place, "not a web address"));
    }
    let owned = |text: Option<&str>| text.map(String::from);
    let input = Input { name: name.into(), bytes, url: owned(url), sha256: owned(sha256), pages: String::new() };
    Ok((input, owned(pages)))
}

/// Page ranges in their usual form.
fn normalize_pages(given: &str, place: &str) -> Result<String> {
    let selection = Selection::parse(given).map_err(|e| Problem::new(400, e.code.name(), e.message).at(place))?;
    Ok(selection.normalized())
}

pub fn read(body: &[u8]) -> Result<(Options, Vec<Input>)> {
    let body: Value = serde_json::from_slice(body).map_err(|e| Problem::invalid(e.to_string()))?;
    let mut fields = Fields::new(&body, "")?;
    let tier = fields.given("tier").map(|value| fields.one_of("tier", value, Tier::named)).transpose()?;
    let ocr = fields.take("ocr_mode").map(|value| fields.one_of("ocr_mode", value, Ocr::named)).transpose()?;
    let pages = fields.take("page_range").map(|value| fields.text("page_range", value)).transpose()?;
    let mut formats = Vec::new();
    match fields.take("output_formats") {
        None => formats.push(Format::Default),
        Some(Value::Array(names)) if !names.is_empty() => {
            for (at, name) in names.iter().enumerate() {
                let format = fields.one_of(&format!("output_formats.{at}"), name, Format::named)?;
                if !formats.contains(&format) {
                    formats.push(format);
                }
            }
        }
        Some(_) => return Err(wrong("output_formats", "Input should be a list with at least one format")),
    }
    let files = match fields.take("files") {
        Some(Value::Array(files)) if (1..=MAX_FILES).contains(&files.len()) => files,
        Some(_) => return Err(wrong("files", "Input should be a list with 1 to 100 files")),
        None => return Err(wrong("files", "Field required")),
    };
    let read = |(at, file)| read_input(file, &format!("files.{at}"));
    let files: Vec<_> = files.iter().enumerate().map(read).collect::<Result<_>>()?;
    fields.finish()?;
    let pages = normalize_pages(pages.unwrap_or_default(), "page_range")?;
    let choose = |(at, (input, own)): (usize, (Input, Option<String>))| {
        let own = own.map(|own| normalize_pages(&own, &format!("files.{at}.page_range"))).transpose()?;
        Ok(Input { pages: own.unwrap_or_else(|| pages.clone()), ..input })
    };
    let files = files.into_iter().enumerate().map(choose).collect::<Result<_>>()?;
    Ok((Options { tier, ocr: ocr.unwrap_or_default(), formats }, files))
}

/// The tier for the files, of those that there are.
pub fn choose_tier(options: &Options, inputs: &[Input], tiers: &[Tier]) -> Result<Tier> {
    if inputs.iter().all(|input| is_flash_only(&input.name)) {
        return Ok(Tier::Flash);
    }
    if let Some(tier) = options.tier {
        let missing = || Problem::invalid(format!("Tier '{}' is not available", tier.name())).at("tier");
        return if tiers.contains(&tier) { Ok(tier) } else { Err(missing()) };
    }
    let order = [Tier::Standard, Tier::Basic, Tier::Flash, Tier::Advanced];
    let first = order.into_iter().find(|tier| tiers.contains(tier));
    first.ok_or_else(|| {
        Problem::new(503, "quality_tier_unavailable", "No parsing tier is available for PDF/image tasks")
    })
}

/// Whether files with this name only have one way to be read.
pub fn is_flash_only(name: &str) -> bool {
    mineru::input::FLASH_ONLY.contains(&extension(name).as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn param(body: &str) -> Option<String> {
        read(body.as_bytes()).unwrap_err().detail.param
    }

    #[test]
    fn the_first_fault_is_reported() {
        assert_eq!(param("[]"), None);
        assert_eq!(param(r#"{"x": 1}"#).as_deref(), Some("files"));
        assert_eq!(param(r#"{"files": [{"file_name": "a/b", "y": 1}], "tier": "x"}"#).as_deref(), Some("tier"));
        assert_eq!(param(r#"{"files": [{"file_name": "a", "bytes": 1.0}]}"#).as_deref(), Some("files.0.bytes"));
        assert_eq!(param(r#"{"files": [{"file_name": "a"}]}"#).as_deref(), Some("files.0"));
        assert_eq!(param(r#"{"files": [{"file_name": "a", "bytes": 1}], "x": 1}"#).as_deref(), Some("x"));
    }

    #[test]
    fn pages_of_the_task_hold_for_files_without_their_own() {
        let body = r#"{"page_range": "3,1-2", "files": [{"file_name": "a", "bytes": 1},
            {"file_name": "b", "bytes": 1, "page_range": ""}], "output_formats": ["html", "html"]}"#;
        let (options, files) = read(body.as_bytes()).unwrap();
        assert_eq!([files[0].pages.as_str(), files[1].pages.as_str()], ["1-3", ""]);
        assert_eq!(options.formats, [Format::Html]);
    }
}

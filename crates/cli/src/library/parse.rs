//! `mineru parse`: the port of `cli/commands/parse.py`.

use std::collections::HashSet;
use std::path::Path;
use std::time::{Duration, Instant};

use library::fault::{Fault, Result};
use library::kinds;
use library::names::ParseStatus;
use library::pages::{self, Pages};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::own;
use super::{Answer, Client, Given, JSON, Node, as_json, command, flag, normal, notice, number, text, tier, word};
use crate::say::say;

pub const COMMAND: Node = command(
    "parse",
    "Parse a document file.",
    &[("path", "Path to the document file")],
    &[
        tier("Parse tier: flash, basic, standard, advanced (default: server decides)"),
        text(
            &["-p", "--pages"],
            "PDF pages: '1-5,8', 'r3-r1' (counted from the end), or 'all'; default: first 10 pages",
        ),
        text(&["--after"], "Continue reading after a content cursor from earlier output"),
        number(&["--limit"], "", "Soft character limit for printed content"),
        word(&["-f", "--format"], &["markdown"], "Output format: markdown"),
        flag(&["--force"], "Force re-parse, ignore cache"),
        flag(&["--remote"], "Use the mineru.net official remote parse service"),
        number(&["--wait"], "60", "Max seconds to wait for parse to complete"),
        flag(&["--no-wait"], "Don't wait — return immediately"),
        text(&["-o", "--output"], "Output path; creates parent directories"),
        flag(&["--no-marker"], "Omit document structure markers from output"),
        JSON,
        flag(&["-v", "--verbose"], "Verbose output"),
    ],
    run,
);

/// What the server said to the order.
#[derive(Clone, Deserialize)]
struct Receipt {
    coordinate_page_count: Option<i64>,
    sha256: String,
    tier: String,
    page_range: String,
    status: ParseStatus,
    wait_parse_ids: Vec<i64>,
    tip: Option<String>,
}

#[derive(Deserialize)]
struct Jobs {
    pagination_source_pages: Option<Vec<i64>>,
    parses: Vec<Job>,
}

#[derive(Deserialize)]
struct Job {
    id: i64,
    status: ParseStatus,
    page_range: String,
    error_code: Option<String>,
    error_msg: Option<String>,
}

#[derive(Deserialize)]
pub struct Content {
    pub content: Option<String>,
    pub format: String,
    pub content_ranges: Vec<Value>,
    pub asset: Option<Asset>,
    pub next_request: Option<Next>,
}

#[derive(Deserialize)]
pub struct Asset {
    pub path: String,
}

/// How to go on reading.
#[derive(Deserialize)]
pub struct Next {
    pub locator: Option<String>,
    pub page_range: Option<String>,
    pub after: Option<String>,
}

/// The order, and what the server said as it is.
struct Parse<'a> {
    given: &'a Given,
    client: Client,
    path: String,
    is_paged: bool,
    data: Value,
    receipt: Receipt,
}

fn read<T: serde::de::DeserializeOwned>(data: &Value) -> Result<T> {
    T::deserialize(data).map_err(own)
}

/// A path to write to, whose folder is there. `-` is the output.
pub fn output_path(given: &Given) -> Result<Option<String>> {
    let Some(path) = given.text("--output") else { return Ok(None) };
    if path == "-" {
        return Ok(None);
    }
    let path = normal(&path);
    if let Some(folder) = Path::new(&path).parent() {
        std::fs::create_dir_all(folder).map_err(own)?;
    }
    Ok(Some(path))
}

/// A text, and after an empty line how to go on.
pub fn with_marker(text: &str, marker: &str) -> String {
    let lines = text.len() - text.trim_end_matches('\n').len();
    format!("{text}{}{marker}", "\n".repeat(2_usize.saturating_sub(lines)))
}

/// A word as a shell reads it.
fn quoted(word: &str) -> String {
    let is_plain = |c: char| c.is_ascii_alphanumeric() || "@%+=:,./-_".contains(c);
    if !word.is_empty() && word.chars().all(is_plain) {
        word.into()
    } else {
        format!("'{}'", word.replace('\'', "'\"'\"'"))
    }
}

/// Text that was read, or a remark that there is none.
pub fn content_answer(content: &Content, marker: Option<String>) -> Answer {
    let text = content.content.as_deref().unwrap_or_default();
    if text.is_empty() && !content.content_ranges.is_empty() {
        let message = say!("No renderable content in requested pages.");
        return match marker {
            Some(marker) => Answer::text(with_marker(&message, &marker)),
            None => Answer { notices: vec![message], ..Answer::default() },
        };
    }
    Answer::text(marker.map_or_else(|| text.into(), |marker| with_marker(text, &marker)))
}

fn run(given: &Given) -> Result<Answer> {
    let path = normal(given.place(0));
    if !Path::new(&path).exists() {
        return Err(Fault::new("file_not_found", say!("File not found: {path}", path)).at("path"));
    }
    let pages = pages::normalized(given.text("--pages").as_deref())?;
    let wait = given.number("--wait").unwrap_or(60);
    let client = Client::new((wait + 30).max(1) as u64)?;
    let order = json!({"path": path, "tier": given.text("--tier"), "page_range": pages,
        "force": given.has("--force"), "remote": given.has("--remote")});
    let data = client.post(&["parses"], &order)?;
    let receipt: Receipt = read(&data)?;
    let is_paged = kinds::extension(&path) == "pdf";
    let parse = Parse { given, client, path, is_paged, data, receipt };
    let is_verbose = given.has("--verbose");
    if parse.receipt.status == ParseStatus::Done {
        if is_verbose {
            notice(&say!("Cache hit — returning cached result."));
        }
        return parse.result();
    }
    if given.has("--no-wait") || parse.receipt.wait_parse_ids.is_empty() {
        let shown = parse.summary(None);
        return Ok(Answer { data: Some(parse.payload(None)), ..Answer::text(shown) });
    }
    if is_verbose {
        let tier = &parse.receipt.tier;
        notice(&say!("Parse queued (tier={tier}). Waiting up to {wait}s...", tier, wait));
    }
    parse.wait(wait, pages.as_deref())
}

impl Parse<'_> {
    fn payload(&self, content: Option<&Value>) -> Value {
        json!({"parse": self.data, "content": content})
    }

    /// Puts what is known now into the server's words.
    fn note(&mut self) {
        self.data["status"] = json!(self.receipt.status);
        self.data["page_range"] = json!(self.receipt.page_range);
        self.data["coordinate_page_count"] = json!(self.receipt.coordinate_page_count);
    }

    /// The batches that are waited for.
    fn jobs(&self) -> Result<(Vec<Job>, Option<Vec<i64>>)> {
        let ids = &self.receipt.wait_parse_ids;
        let (mut jobs, mut sources) = (Vec::new(), None);
        for ids in ids.chunks(50) {
            let answer = self.client.get_with(&["parses"], &json!(ids))?;
            let answer: Jobs = read(&answer)?;
            sources = sources.or(answer.pagination_source_pages.filter(|pages| !pages.is_empty()));
            jobs.extend(answer.parses);
        }
        jobs.retain(|job| ids.contains(&job.id));
        Ok((jobs, sources))
    }

    fn wait(mut self, wait: i64, wanted: Option<&str>) -> Result<Answer> {
        let is_verbose = self.given.has("--verbose") && !self.given.has("--json");
        let end = Instant::now() + Duration::from_secs(wait.max(0) as u64);
        let mut pause = 0.5;
        let mut latest = self.receipt.status;
        while Instant::now() < end {
            std::thread::sleep(Duration::from_secs_f64(pause));
            pause = f64::min(pause * 1.2, 3.0);
            // The server may be there again next time.
            let Ok((jobs, sources)) = self.jobs() else { continue };
            let status = [ParseStatus::Failed, ParseStatus::Parsing, ParseStatus::Pending]
                .into_iter()
                .find(|status| jobs.iter().any(|job| job.status == *status))
                .unwrap_or(ParseStatus::Done);
            let mut done = self.receipt.clone();
            if status == ParseStatus::Done {
                if !self.is_covered(&jobs, sources, wanted, &mut done)? {
                    let Some(next) = self.follow_up(wanted)? else { continue };
                    (done.page_range, done.coordinate_page_count) = (next.page_range, next.coordinate_page_count);
                }
                done.status = status;
            }
            if is_verbose {
                notice(&say!("  Parse status: {status}", status = status.name()));
            }
            match status {
                ParseStatus::Done => {
                    self.receipt = done;
                    self.note();
                    return self.result();
                }
                ParseStatus::Failed => {
                    let failed = jobs.into_iter().find(|job| job.status == status);
                    let (code, message) = failed.map(|job| (job.error_code, job.error_msg)).unwrap_or_default();
                    let code = code.filter(|code| !code.is_empty()).unwrap_or_else(|| "parse_failed".into());
                    let message = message.filter(|text| !text.is_empty()).unwrap_or_else(|| say!("Parse failed."));
                    let fault = Fault::new(&code, message);
                    let is_key = code == "invalid_api_key";
                    return Err(if is_key { fault.at("parse_server.remote.api_key") } else { fault });
                }
                _ => latest = status,
            }
        }
        self.receipt.status = latest;
        self.data["status"] = json!(latest);
        let shown = self.summary(Some(wait));
        self.data["tip"] = say!("Re-run the same command to continue waiting.").into();
        let message = say!("Parse did not finish within {seconds} seconds.", seconds = wait);
        let mut data = self.payload(None);
        data["error"] = as_json(&Fault::new("parse_wait_timeout", message).at("wait"));
        Ok(Answer { data: Some(data), has_failed: true, ..Answer::text(shown) })
    }

    /// Works out which pages there are now. False if the server is to be
    /// asked whether these are all.
    fn is_covered(
        &self,
        jobs: &[Job],
        sources: Option<Vec<i64>>,
        wanted: Option<&str>,
        done: &mut Receipt,
    ) -> Result<bool> {
        let ids: HashSet<i64> = jobs.iter().map(|job| job.id).collect();
        let mut is_covered = self.receipt.wait_parse_ids.iter().all(|id| ids.contains(id))
            && jobs.iter().all(|job| job.status != ParseStatus::Superseded);
        let mut completed = Pages::default();
        for job in jobs {
            completed = completed.with(&Pages::read(&job.page_range)?);
        }
        let divided = sources.filter(|pages| pages.iter().max().copied() == self.receipt.coordinate_page_count);
        if let Some(sources) = divided {
            // Long pages were divided, so that they have other numbers now.
            let selected = Pages::read(&self.receipt.page_range)?;
            let chosen = (1..).zip(&sources).filter(|(_, source)| selected.has(**source)).map(|(page, _)| page);
            let chosen = Pages::of(chosen);
            is_covered &= completed.covers(&chosen);
            done.page_range = chosen.to_string();
            done.coordinate_page_count = Some(sources.len() as i64);
        } else if !self.is_paged {
            done.page_range = completed.to_string();
        } else if wanted == Some("all") {
            done.page_range = completed.with(&Pages::read(&self.receipt.page_range)?).to_string();
        }
        Ok(is_covered)
    }

    /// Orders again what was not read. `None` if that is to be waited for.
    fn follow_up(&mut self, wanted: Option<&str>) -> Result<Option<Receipt>> {
        let mut order = json!({"path": self.path, "tier": self.receipt.tier, "remote": self.given.has("--remote")});
        if self.is_paged {
            order["page_range"] = wanted.filter(|pages| *pages == "all").unwrap_or(&self.receipt.page_range).into();
            order["coordinate_page_count"] = json!(self.receipt.coordinate_page_count);
        }
        let data = self.client.post(&["parses"], &order)?;
        let next: Receipt = read(&data)?;
        if next.sha256 != self.receipt.sha256 {
            let message = say!("Source file changed while waiting for parsing.");
            return Err(Fault::new("stale_cache", message).at("path"));
        }
        if next.wait_parse_ids.is_empty() {
            return Ok(Some(next));
        }
        (self.data, self.receipt) = (data, next);
        Ok(None)
    }

    /// What was read, or that it was written.
    fn result(&self) -> Result<Answer> {
        let (given, receipt) = (self.given, &self.receipt);
        let pages = self.is_paged.then(|| receipt.page_range.clone());
        let format = given.text("--format").unwrap_or_else(|| "markdown".into());
        let is_plain = given.has("--no-marker");
        if let Some(path) = output_path(given)? {
            let order = json!({"tier": receipt.tier, "page_range": pages, "format": format, "output": path,
                "no_marker": is_plain});
            let answer = self.client.post(&["docs", &receipt.sha256, "exports"], &order)?;
            let path = answer["output"].as_str().unwrap_or(&path);
            let mut data = self.payload(None);
            data["output"] = json!({"status": "written", "path": path});
            return Ok(Answer { data: Some(data), ..Answer::text(say!("Written to {path}", path)) });
        }
        let limit = given.number("--limit");
        let query = [
            ("tier", Some(receipt.tier.clone())),
            ("page_range", pages),
            ("after", given.text("--after")),
            ("limit", Some(limit.unwrap_or(library::read::LIMIT).to_string())),
            ("format", Some(format)),
            ("no_marker", Some(is_plain.to_string())),
        ];
        let data = self.client.get(&["docs", &receipt.sha256, "content"], &query)?;
        let content: Content = read(&data)?;
        let is_empty = content.content.as_deref().unwrap_or_default().is_empty();
        if is_empty && content.format == "markdown" && content.content_ranges.is_empty() {
            return Err(Fault::new("parse_empty", say!("No content returned from parse.")));
        }
        let next = content.next_request.as_ref().filter(|_| !is_plain);
        let marker = next.map(|next| self.marker(next, limit));
        Ok(Answer { data: Some(self.payload(Some(&data))), ..content_answer(&content, marker) })
    }

    /// The command to go on with.
    fn marker(&self, next: &Next, limit: Option<i64>) -> String {
        let mut words = vec!["mineru".into(), "parse".into(), self.path.clone()];
        let mut add = |name: &str, value: Option<String>| {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                words.extend([name.into(), value]);
            }
        };
        add("--tier", self.given.text("--tier"));
        if self.given.has("--remote") {
            words.push("--remote".into());
        }
        let mut add = |name: &str, value: Option<String>| {
            if let Some(value) = value.filter(|value| !value.is_empty()) {
                words.extend([name.into(), value]);
            }
        };
        add("--limit", limit.map(|limit| limit.to_string()));
        add("--pages", next.page_range.clone());
        add("--after", next.after.clone());
        let words: Vec<String> = words.iter().map(|word| quoted(word)).collect();
        format!("<!-- Next: {} -->", words.join(" "))
    }

    /// How far the work is.
    fn summary(&self, waited: Option<i64>) -> String {
        let Receipt { tier, status, wait_parse_ids: ids, tip, .. } = &self.receipt;
        let tip = tip.as_deref().unwrap_or_default();
        if !matches!(status, ParseStatus::Pending | ParseStatus::Parsing) {
            return say!("Parse complete (tier={tier}) {tip}", tier, tip);
        }
        let elapsed = waited.map(|seconds| format!(" {}", say!("after {seconds}s", seconds))).unwrap_or_default();
        let mut lines = vec![say!("Parse still in progress{elapsed} (tier={tier}).", elapsed, tier)];
        let names: Vec<String> = ids.iter().map(ToString::to_string).collect();
        if !names.is_empty() {
            let label = if names.len() == 1 { say!("Parse ID") } else { say!("Parse IDs") };
            lines.push(say!("{label}: {ids}", label, ids = names.join(", ")));
            match &names[..] {
                [name] => lines.push(format!("Check status: mineru show parse {name}")),
                names => {
                    lines.push("Check status:".into());
                    lines.extend(names.iter().map(|name| format!("  mineru show parse {name}")));
                }
            }
        }
        if !tip.is_empty() {
            lines.push(tip.into());
        }
        lines.join("\n")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn markers() {
        assert_eq!(with_marker("a", "b"), "a\n\nb");
        assert_eq!(with_marker("a\n\n\n", "b"), "a\n\n\nb");
        assert_eq!(
            (quoted("a b"), quoted("it's"), quoted("/a-1.pdf")),
            ("'a b'".into(), "'it'\"'\"'s'".into(), "/a-1.pdf".into())
        );
    }
}

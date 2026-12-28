//! `mineru usage` and `mineru telemetry`: the port of the files of those
//! names in `cli/commands`.

use library::fault::Result;
use library::settings::REMOTE_URL;
use serde::Deserialize;
use serde_json::{Value, json};

use super::{Answer, Client, Given, JSON, Node, command, guidance};
use crate::say::say;

pub const USAGE: Node = command("usage", "Show remote parse service usage and limits.", &[], &[JSON], usage);

pub const TELEMETRY: &[Node] = &[
    command("status", "Show telemetry status.", &[], &[JSON], status),
    command("preview", "Print the next telemetry request body without sending it.", &[], &[JSON], preview),
    command("enable", "Enable telemetry.", &[], &[JSON], |_| act("enable")),
    command("disable", "Disable telemetry and clear pending local aggregates.", &[], &[JSON], |_| act("disable")),
    command("flush", "Flush pending telemetry now when telemetry is enabled.", &[], &[JSON], |_| act("flush")),
];

#[derive(Deserialize)]
struct Usage {
    access_level: String,
    billing_period: Period,
    current: Counted,
    limits: Limits,
}

#[derive(Deserialize)]
struct Period {
    start: String,
    end: Option<String>,
}

#[derive(Deserialize)]
struct Counted {
    pages_processed: i64,
    files_processed: i64,
    jobs_created: i64,
}

#[derive(Deserialize)]
struct Limits {
    max_pages_per_file: Option<i64>,
    max_file_size_bytes: Option<i64>,
    max_files_per_job: i64,
    max_concurrent_jobs: Option<i64>,
    max_file_retention_days: Option<i64>,
}

/// A time as `2026-01-01 00:00 UTC`.
fn time(text: &str) -> String {
    let Some(time) = pyext::date::Time::read(text) else { return text.into() };
    let pyext::date::Time { year, month, day, hour, minute, .. } = time;
    format!("{year:04}-{month:02}-{day:02} {hour:02}:{minute:02} UTC")
}

fn count(number: Option<i64>, other: &str) -> String {
    number.map_or_else(|| other.into(), |number| number.to_string())
}

fn usage(_: &Given) -> Result<Answer> {
    let client = Client::new(30)?;
    let url = client.get(&["configs", REMOTE_URL], &[])?["value"].as_str().unwrap_or_default().to_string();
    let data = client.get(&["remote-usage"], &[])?;
    let is_stranger = data["access_level"] == "anonymous";
    let advice = is_stranger.then(|| guidance::for_strangers(&url)).flatten();
    let mut answer = Answer::of(data.clone(), |usage: Usage| {
        let Period { start, end } = usage.billing_period;
        let start = time(&start);
        let period = match end {
            None => say!("{start} - ongoing", start),
            Some(end) => format!("{start} - {}", time(&end)),
        };
        let (current, limits) = (usage.current, usage.limits);
        let size = limits.max_file_size_bytes.map(|size| size as f64 / 1_048_576.0);
        let size = size.map_or_else(|| say!("unlimited"), |size| format!("{} MiB", pyext::general(size)));
        let retention = match limits.max_file_retention_days {
            None => say!("not specified"),
            Some(1) => say!("{days} day", days = 1),
            Some(days) => say!("{days} days", days),
        };
        let pages = count(limits.max_pages_per_file, &say!("unlimited"));
        let jobs = count(limits.max_concurrent_jobs, "None");
        let lines = [
            say!("Remote Parse Service Usage"),
            String::new(),
            say!("Remote URL: {url}", url = &url),
            say!("Access level: {level}", level = usage.access_level),
            say!("Billing period: {period}", period),
            String::new(),
            say!("Current"),
            format!("  {}", say!("Pages processed: {count}", count = current.pages_processed)),
            format!("  {}", say!("Files processed: {count}", count = current.files_processed)),
            format!("  {}", say!("Jobs created: {count}", count = current.jobs_created)),
            String::new(),
            say!("Limits"),
            format!("  {}", say!("Max pages per file: {count}", count = pages)),
            format!("  {}", say!("Max file size: {size}", size)),
            format!("  {}", say!("Max files per job: {count}", count = limits.max_files_per_job)),
            format!("  {}", say!("Max concurrent jobs: {count}", count = jobs)),
            format!("  {}", say!("File retention: {retention}", retention)),
        ];
        vec![lines.join("\n").into()]
    })?;
    if let Some(advice) = &advice {
        answer.shown.push(advice.text.clone().into());
    }
    answer.data = Some(json!({"remote_url": url, "usage": data, "guidance": advice.map(|advice| advice.data)}));
    Ok(answer)
}

fn status(_: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Status {
        state: String,
        source: String,
        installation_id: String,
        pending_periods: i64,
        pending_metrics: i64,
        last_flush_at: Option<i64>,
    }
    Answer::of(Client::new(30)?.get(&["telemetry", "status"], &[])?, |status: Status| {
        let lines = [
            say!("state: {state}", state = status.state),
            say!("source: {source}", source = status.source),
            say!("installation_id: {id}", id = status.installation_id),
            say!("pending_periods: {n}", n = status.pending_periods),
            say!("pending_metrics: {n}", n = status.pending_metrics),
            say!("last_flush_at: {value}", value = count(status.last_flush_at, &say!("never"))),
        ];
        vec![lines.join("\n").into()]
    })
}

/// The same with the names in their order.
fn sorted(value: &Value) -> Value {
    match value {
        Value::Object(items) => {
            let mut items: Vec<_> = items.iter().map(|(name, value)| (name.clone(), sorted(value))).collect();
            items.sort_by(|a, b| a.0.cmp(&b.0));
            Value::Object(items.into_iter().collect())
        }
        Value::Array(items) => items.iter().map(sorted).collect(),
        other => other.clone(),
    }
}

fn preview(_: &Given) -> Result<Answer> {
    let body = Client::new(30)?.get(&["telemetry", "preview"], &[])?["body"].take();
    let text = super::json_text(&sorted(&body));
    Ok(Answer { data: Some(body), ..Answer::text(text) })
}

fn act(action: &str) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Done {
        action: String,
        state: String,
        reason: Option<String>,
    }
    Answer::of(Client::new(30)?.act(&["telemetry", "actions", action])?, |done: Done| {
        let text = if done.reason.as_deref() == Some("environment_override") {
            say!("Telemetry preference saved as enabled; MINERU_TELEMETRY_DISABLED still disables this server.")
        } else if done.action == "flush" {
            say!("telemetry flush: {reason}", reason = done.reason.as_deref().unwrap_or("success"))
        } else {
            say!("telemetry {state}", state = done.state)
        };
        vec![text.into()]
    })
}

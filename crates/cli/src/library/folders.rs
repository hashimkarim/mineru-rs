//! `mineru scan`, `watch`, `invalidate`, `forget` and `cleanup`: the port of
//! the files of those names in `cli/commands`.

use std::path::Path;
use std::time::{Duration, Instant};

use library::fault::{Fault, Result};
use serde::Deserialize;
use serde_json::{Value, json};

use super::client::own;
use super::show::{Column, Show, Table};
use super::{
    Answer, Client, DRY, Given, JSON, NOT_DRY, Node, Param, command, flag, normal, number, or_dash, text, tier,
    yes_or_no,
};
use crate::say::say;

const WAIT: Param = number(&["--wait"], "30", "Max seconds to wait for scan completion");
const NO_WAIT: Param = flag(&["--no-wait"], "Return immediately after creating the scan");

pub const SCAN: Node = command(
    "scan",
    "Scan a file or directory into the document library.",
    &[("path", "File or directory path to scan")],
    &[WAIT, NO_WAIT, JSON],
    scan,
);

pub const WATCH: &[Node] = &[
    command(
        "add",
        "Add a directory to watch.",
        &[("path", "Directory path to watch")],
        &[flag(&["--removable"], "Removable device"), text(&["--label"], "Label for this watch"), JSON],
        add_watch,
    ),
    command("list", "List watched directories.", &[], &[JSON], list_watches),
    command(
        "remove",
        "Remove a watched directory.",
        &[("target", "Watch id or exact watch root path to remove")],
        &[JSON],
        remove_watch,
    ),
    command(
        "rescan",
        "Create a watch scan task for an existing watch target.",
        &[("target", "Watch id or exact watch root path")],
        &[WAIT, NO_WAIT, JSON],
        rescan,
    ),
];

pub const INVALIDATE: Node = command(
    "invalidate",
    "Invalidate cached parse results so the next run parses again.",
    &[("path", "Path to the document file")],
    &[tier("Parse tier to invalidate (omit = all tiers)")],
    invalidate,
);

pub const FORGET: Node = command(
    "forget",
    "Remove file records and cached results from the document library.",
    &[("path", "File or directory path to forget from the document library")],
    &[DRY, NOT_DRY, JSON],
    forget,
);

pub const CLEANUP: &[Node] = &[
    command(
        "deleted-files",
        "Remove all file rows already marked as deleted.",
        &[],
        &[DRY, NOT_DRY, JSON],
        forget_deleted,
    ),
    command(
        "orphan-docs",
        "Remove docs that are no longer referenced by any file row.",
        &[],
        &[DRY, NOT_DRY, JSON],
        forget_orphans,
    ),
    command(
        "temp",
        "Remove old process temp files.",
        &[],
        &[number(&["--older-than"], "7", "Days threshold for temp cleanup"), JSON],
        remove_temporary,
    ),
];

#[derive(Deserialize)]
pub struct Scan {
    pub id: i64,
    pub path: String,
    pub kind: String,
    pub source: String,
    pub status: String,
    pub files_seen: i64,
    pub files_refreshed: i64,
    pub files_new: i64,
    pub files_changed: i64,
    pub files_deleted: i64,
    pub files_unreachable: i64,
    pub files_excluded: i64,
    pub files_unsupported: i64,
    pub files_error: i64,
    pub error_code: Option<String>,
    pub error_msg: Option<String>,
}

impl Scan {
    fn failure(&self) -> Option<String> {
        let text = |text: &Option<String>| text.clone().unwrap_or_default();
        let (code, msg) = (text(&self.error_code), text(&self.error_msg));
        (self.status == "failed").then(|| say!("Scan failed: {code} {msg}", code, msg))
    }

    /// In one line.
    fn told(&self) -> String {
        let text = "Scan {id} {status}: seen={seen}, refreshed={refreshed}, new={new}, changed={changed}, \
                    deleted={deleted}, unreachable={unreachable}, excluded={excluded}, unsupported={unsupported}";
        self.failure().unwrap_or_else(|| {
            say!(
                text,
                id = self.id,
                status = self.status,
                seen = self.files_seen,
                refreshed = self.files_refreshed,
                new = self.files_new,
                changed = self.files_changed,
                deleted = self.files_deleted,
                unreachable = self.files_unreachable,
                excluded = self.files_excluded,
                unsupported = self.files_unsupported,
            )
        })
    }

    /// As a table.
    pub fn shown(&self) -> Show {
        if let Some(failure) = self.failure() {
            return failure.into();
        }
        let mut table = Table::counts(say!("Scan {id}: {status}", id = self.id, status = self.status));
        table.pair(say!("Seen"), self.files_seen);
        table.pair(say!("Refreshed"), self.files_refreshed);
        table.pair(say!("New"), self.files_new);
        table.pair(say!("Changed"), self.files_changed);
        table.pair(say!("Deleted"), self.files_deleted);
        table.pair(say!("Unreachable"), self.files_unreachable);
        table.pair(say!("Excluded"), self.files_excluded);
        table.pair(say!("Unsupported"), self.files_unsupported);
        table.into()
    }
}

/// Orders a scan, and waits for it if that is wanted.
fn scanned(client: &Client, given: &Given, order: &Value) -> Result<Answer> {
    let mut data = client.post(&["scans"], order)?;
    let wait = given.number("--wait").unwrap_or(30);
    let waits = !given.has("--no-wait");
    if waits && wait > 0 {
        let end = Instant::now() + Duration::from_secs(wait as u64);
        let id = data["id"].to_string();
        data = client.get(&["scans", &id], &[])?;
        while matches!(data["status"].as_str(), Some("pending" | "running")) && Instant::now() < end {
            std::thread::sleep(Duration::from_millis(500));
            data = client.get(&["scans", &id], &[])?;
        }
    }
    let has_failed = waits && data["status"] == "failed";
    Ok(Answer { has_failed, ..Answer::of(data, |scan: Scan| vec![scan.told().into()])? })
}

fn scan(given: &Given) -> Result<Answer> {
    let path = normal(given.place(0));
    if !Path::new(&path).exists() {
        return Err(Fault::new("file_not_found", say!("File or directory not found: {path}", path)).at("path"));
    }
    let order = json!({"path": path, "kind": "manual", "source": "cli", "watch_id": null});
    scanned(&Client::new(30)?, given, &order)
}

#[derive(Deserialize)]
pub struct Watch {
    id: i64,
    path: String,
    removable: bool,
    label: Option<String>,
    status: String,
}

fn add_watch(given: &Given) -> Result<Answer> {
    let order = json!({"path": normal(given.place(0)), "removable": given.has("--removable"),
        "label": given.text("--label")});
    Answer::of(Client::new(30)?.post(&["watches"], &order)?, |watch: Watch| {
        vec![say!("Watch added: {path} (id={id})", path = watch.path, id = watch.id).into()]
    })
}

#[derive(Deserialize)]
struct Watches {
    watches: Vec<Watch>,
}

fn list_watches(_: &Given) -> Result<Answer> {
    Answer::of(Client::new(30)?.get(&["watches"], &[])?, |Watches { watches }| {
        if watches.is_empty() {
            return vec![say!("No watches configured.").into()];
        }
        let columns = vec![
            Column::new(say!("ID")).right().whole(),
            Column::new(say!("Status")).green().whole(),
            Column::new(say!("Removable")).whole(),
            Column::new(say!("Label")),
            Column::new(say!("Path")).cyan(),
        ];
        let mut table = Table::new(say!("Watches"), columns);
        for watch in watches {
            let label = or_dash(&watch.label);
            table.add([watch.id.to_string(), watch.status, yes_or_no(watch.removable), label, watch.path]);
        }
        vec![table.into()]
    })
}

/// A watched folder by its number or its path.
fn watch(client: &Client, name: &str) -> Result<Watch> {
    let Watches { watches } = Watches::deserialize(client.get(&["watches"], &[])?).map_err(own)?;
    if !name.is_empty() && name.bytes().all(|byte| byte.is_ascii_digit()) {
        let missing = || Fault::new("watch_not_found", say!("Watch id {watch_id} not found.", watch_id = name));
        let id: Option<i64> = name.parse().ok();
        return watches.into_iter().find(|watch| Some(watch.id) == id).ok_or_else(|| missing().at("watch_id"));
    }
    let path = normal(name);
    let found = watches.into_iter().find(|watch| normal(&watch.path) == path);
    found.ok_or_else(|| Fault::new("watch_not_found", say!("Watch path {path} not found.", path)).at("path"))
}

fn remove_watch(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Removed {
        watch_id: i64,
        removed: bool,
    }
    let client = Client::new(30)?;
    let id = watch(&client, given.place(0))?.id.to_string();
    Answer::of(client.delete(&["watches", &id])?, |Removed { watch_id, removed }| {
        let text = if removed { "Watch {watch_id} removed." } else { "Watch {watch_id} unchanged." };
        vec![say!(text, watch_id).into()]
    })
}

fn rescan(given: &Given) -> Result<Answer> {
    let client = Client::new(30)?;
    let watch = watch(&client, given.place(0))?;
    scanned(&client, given, &json!({"path": watch.path, "kind": "watch", "source": "cli", "watch_id": watch.id}))
}

fn invalidate(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Done {
        short_id: String,
        tier: Option<String>,
        invalidated_count: i64,
    }
    let path = normal(given.place(0));
    if !Path::new(&path).exists() {
        return Err(Fault::new("file_not_found", say!("File not found: {path}", path)).at("path"));
    }
    let order = json!({"target": "parses", "path": path, "doc_ref": null, "tier": given.text("--tier")});
    Answer::of(Client::new(10)?.post(&["invalidate"], &order)?, |done: Done| {
        let tier_label = done.tier.map(|tier| format!(" (tier={tier})")).unwrap_or_default();
        let text = if done.invalidated_count == 0 {
            "No done batches found for {doc_id}{tier_label}."
        } else {
            "Invalidated {count} batch(es) for {doc_id}{tier_label}. Use 'mineru parse' to re-parse."
        };
        vec![say!(text, count = done.invalidated_count, doc_id = done.short_id, tier_label).into()]
    })
}

fn forget(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Forgotten {
        dry_run: bool,
        forgotten_files: i64,
        matched_as: String,
        warnings: Vec<String>,
    }
    let order = json!({"path": normal(given.place(0)), "dry_run": given.is_dry()});
    let mut notices = Vec::new();
    let answer = Answer::of(Client::new(30)?.post(&["forget"], &order)?, |done: Forgotten| {
        notices = done.warnings;
        let text = if done.dry_run {
            "Would forget {count} file record(s) (matched_as={matched_as}). Use --no-dry-run to proceed."
        } else {
            "Forgot {count} file record(s) (matched_as={matched_as})."
        };
        vec![say!(text, count = done.forgotten_files, matched_as = done.matched_as).into()]
    })?;
    Ok(Answer { notices, ..answer })
}

/// Cleans up, and says how much was, or would be, removed.
fn cleaned(what: &str, order: &Value, count: &str, texts: [&str; 2]) -> Result<Answer> {
    let data = Client::new(30)?.post(&["cleanup", what], order)?;
    let text = if data["dry_run"] == true { texts[0] } else { texts[1] };
    let told = say!(text, count = data[count]);
    Ok(Answer { data: Some(data), ..Answer::text(told) })
}

fn forget_deleted(given: &Given) -> Result<Answer> {
    let texts = [
        "Would remove {count} deleted file record(s). Use --no-dry-run to proceed.",
        "Removed {count} deleted file record(s).",
    ];
    cleaned("deleted-files", &json!({"dry_run": given.is_dry()}), "deleted_files", texts)
}

fn forget_orphans(given: &Given) -> Result<Answer> {
    let texts = ["Would remove {count} orphan doc(s). Use --no-dry-run to proceed.", "Removed {count} orphan doc(s)."];
    cleaned("orphan-docs", &json!({"dry_run": given.is_dry()}), "orphan_docs", texts)
}

fn remove_temporary(given: &Given) -> Result<Answer> {
    let order = json!({"older_than_days": given.number("--older-than")});
    cleaned("temp", &order, "temp_files_removed", ["", "Removed {count} temp file(s)."])
}

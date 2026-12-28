//! `mineru list`, `show`, `search` and `find`: the port of
//! `list_resources.py`, `show.py` and `search.py` in `cli/commands`.

use serde::Deserialize;

use super::client::Pairs;
use super::folders::Scan;
use super::show::{Column, Table};
use super::{
    Answer, Client, Given, JSON, Kind, Node, OFFSET, Param, command, normal, number, or_dash, text, tier, word,
};
use crate::say::say;
use library::fault::Result;

pub const LIST: &[Node] = &[
    command(
        "parses",
        "List parse tasks.",
        &[],
        &[
            word(&["--status"], &["pending", "done", "parsing", "failed", "superseded"], "Parse status filter"),
            tier("Parse tier filter"),
            most("50"),
            OFFSET,
            JSON,
        ],
        list_parses,
    ),
    command(
        "scans",
        "List scan tasks.",
        &[],
        &[
            word(&["--status"], &["pending", "running", "done", "failed"], "Scan status filter"),
            word(&["--kind"], &["manual", "watch"], "Scan kind filter"),
            number(&["--watch-id"], "", "Watch id filter"),
            most("50"),
            OFFSET,
            JSON,
        ],
        list_scans,
    ),
    command(
        "files",
        "List file path records.",
        &[],
        &[
            word(&["--status"], &["active", "deleted", "unreachable"], "File status filter"),
            text(&["--ext"], "File extension filter, e.g. pdf"),
            number(&["--watch-id"], "", "Watch id filter"),
            most("200"),
            OFFSET,
            JSON,
        ],
        list_files,
    ),
    command(
        "docs",
        "List active docs.",
        &[],
        &[text(&["--file-type"], "Document file type filter, e.g. pdf"), most("200"), OFFSET, JSON],
        list_docs,
    ),
];

pub const SHOW: &[Node] = &[
    command("parse", "Show one parse task.", &[("parse_id", "Parse task id")], &[JSON], show_parse),
    command("scan", "Show one scan task.", &[("scan_id", "Scan task id")], &[JSON], show_scan),
    command("file", "Show file, doc, and parse state for a local path.", &[("path", "File path")], &[JSON], show_file),
    command(
        "doc",
        "Show one doc by Doc ID or content hash.",
        &[("doc_ref", "Document Doc ID or SHA-256")],
        &[JSON],
        show_doc,
    ),
];

pub const SEARCH: Node = command(
    "search",
    "Search parsed document content.",
    &[("query", "Search query")],
    &[
        text(&["--type"], "File type filter"),
        tier("Exact search index tier: flash, basic, standard, advanced"),
        Param {
            names: &["--min-tier"],
            value: Kind::Tier,
            help: "Minimum search index tier: flash, basic, standard, advanced",
            usual: "",
        },
        number(&["-n", "--limit"], "20", "Max results"),
        OFFSET,
        JSON,
    ],
    search,
);

pub const FIND: Node = command(
    "find",
    "Search filenames only (not document content).",
    &[("query", "Filename search query")],
    &[text(&["--ext"], "File extension filter"), number(&["-n", "--limit"], "50", "Max results"), OFFSET, JSON],
    find,
);

const fn most(usual: &'static str) -> Param {
    number(&["-n", "--limit"], usual, "Max rows")
}

/// Asks for a part of a list.
fn list(given: &Given, path: &str, seconds: u64, query: Pairs) -> Result<serde_json::Value> {
    let number = |name: &str| given.number(name).map(|number| number.to_string());
    let mut query = query.to_vec();
    query.extend([("limit", number("--limit")), ("offset", number("--offset"))]);
    Client::new(seconds)?.get(&[path], &query)
}

/// How often a program that lists something waits for the server.
const PATIENCE: u64 = 30;

#[derive(Deserialize)]
struct Parse {
    id: i64,
    sha256: String,
    short_id: String,
    tier: String,
    page_range: String,
    status: String,
    #[serde(default)]
    privacy: String,
    error_code: Option<String>,
    error_msg: Option<String>,
}

fn list_parses(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Parses {
        parses: Vec<Parse>,
        total: i64,
    }
    let data = list(given, "parses", PATIENCE, &[("status", given.text("--status")), ("tier", given.text("--tier"))])?;
    Answer::of(data, |Parses { parses, total }| {
        if parses.is_empty() {
            return vec![say!("No parses found.").into()];
        }
        let columns = vec![
            Column::new(say!("ID")).right().whole(),
            Column::new(say!("Status")).green().whole(),
            Column::new(say!("Tier")).cyan().whole(),
            Column::new(say!("Pages")),
            Column::new(say!("Doc ID")).whole(),
        ];
        let mut table = Table::new(say!("Parses ({total} total)", total), columns);
        for item in parses {
            table.add([item.id.to_string(), item.status, item.tier, item.page_range, item.short_id]);
        }
        vec![table.into()]
    })
}

fn watch_id(given: &Given) -> Option<String> {
    given.number("--watch-id").map(|id| id.to_string())
}

fn list_scans(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Scans {
        scans: Vec<Scan>,
        total: i64,
    }
    let query = [("status", given.text("--status")), ("kind", given.text("--kind")), ("watch_id", watch_id(given))];
    Answer::of(list(given, "scans", PATIENCE, &query)?, |Scans { scans, total }| {
        if scans.is_empty() {
            return vec![say!("No scans found.").into()];
        }
        let count = |title: String| Column::new(title).right().whole();
        let columns = vec![
            count(say!("ID")),
            Column::new(say!("Status")).green().whole(),
            Column::new(say!("Kind")).cyan().whole(),
            count(say!("Seen")),
            count(say!("Refreshed")),
            count(say!("Errors")),
            Column::new(say!("Path")).cut(),
        ];
        let mut table = Table::new(say!("Scans ({total} total)", total), columns);
        for item in scans {
            let numbers = [item.files_seen, item.files_refreshed, item.files_error].map(|count| count.to_string());
            let [seen, refreshed, errors] = numbers;
            table.add([item.id.to_string(), item.status, item.kind, seen, refreshed, errors, item.path]);
        }
        vec![table.into()]
    })
}

#[derive(Deserialize)]
struct File {
    path: String,
    filename: Option<String>,
    ext: String,
    size_bytes: Option<u64>,
    short_id: Option<String>,
    status: String,
}

fn list_files(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Files {
        files: Vec<File>,
        total: i64,
    }
    let query = [("status", given.text("--status")), ("ext", given.text("--ext")), ("watch_id", watch_id(given))];
    Answer::of(list(given, "files", PATIENCE, &query)?, |Files { files, total }| {
        if files.is_empty() {
            return vec![say!("No files found.").into()];
        }
        let columns = vec![
            Column::new(say!("Status")).green().whole(),
            Column::new(say!("Ext")).cyan().whole(),
            Column::new(say!("Doc ID")).whole(),
            Column::new(say!("Path")).cut(),
        ];
        let mut table = Table::new(say!("Files ({total} total)", total), columns);
        for item in files {
            let id = or_dash(&item.short_id);
            table.add([item.status, item.ext, id, item.path]);
        }
        vec![table.into()]
    })
}

#[derive(Deserialize)]
struct Doc {
    sha256: String,
    short_id: String,
    file_type: Option<String>,
    title: Option<String>,
    author: Option<String>,
    page_count: Option<i64>,
    is_image_based: Option<bool>,
    #[serde(default)]
    files: Option<Vec<Place>>,
}

/// Where a document is.
#[derive(Deserialize)]
struct Place {
    path: String,
    status: String,
}

fn list_docs(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Docs {
        docs: Vec<Doc>,
        total: i64,
    }
    Answer::of(list(given, "docs", PATIENCE, &[("file_type", given.text("--file-type"))])?, |Docs { docs, total }| {
        if docs.is_empty() {
            return vec![say!("No docs found.").into()];
        }
        let columns = vec![
            Column::new(say!("Doc ID")).whole(),
            Column::new(say!("Type")).cyan().whole(),
            Column::new(say!("Pages")).right().whole(),
            Column::new(say!("Title")),
        ];
        let mut table = Table::new(say!("Docs ({total} total)", total), columns).wide();
        for item in docs {
            let pages = item.page_count.filter(|count| *count != 0);
            let pages = pages.map_or_else(|| "-".into(), |count| count.to_string());
            table.add([item.short_id, or_dash(&item.file_type), pages, or_dash(&item.title)]);
        }
        vec![table.into()]
    })
}

fn show_parse(given: &Given) -> Result<Answer> {
    Answer::of(Client::new(PATIENCE)?.get(&["parses", given.place(0)], &[])?, |parse: Parse| {
        let mut table = Table::pairs(say!("Parse {id}: {status}", id = parse.id, status = parse.status));
        table.pair(say!("SHA-256"), parse.sha256);
        table.pair(say!("Tier"), parse.tier);
        table.pair(say!("Pages"), parse.page_range);
        table.pair(say!("Privacy"), parse.privacy);
        let error = format!("{} {}", parse.error_code.unwrap_or_default(), parse.error_msg.unwrap_or_default());
        if error != " " {
            table.pair(say!("Error"), error.trim_end());
        }
        vec![table.into()]
    })
}

fn show_scan(given: &Given) -> Result<Answer> {
    Answer::of(Client::new(PATIENCE)?.get(&["scans", given.place(0)], &[])?, |scan: Scan| vec![scan.shown()])
}

fn size(bytes: Option<u64>) -> String {
    let Some(mut size) = bytes else { return "?".into() };
    for unit in ["B", "KB", "MB", "GB"] {
        if size < 1024 {
            return format!("{size} {unit}");
        }
        size /= 1024;
    }
    format!("{size} TB")
}

fn show_file(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Read {
        tier: String,
        status: String,
    }
    #[derive(Deserialize)]
    struct About {
        file: Option<File>,
        doc: Option<Doc>,
        parsed_tiers: Vec<Read>,
    }
    let path = normal(given.place(0));
    let data = Client::new(PATIENCE)?.get(&["files", "by-path"], &[("path", Some(path))])?;
    Answer::of(data, |About { file, doc, parsed_tiers }| {
        let Some(file) = file else { return vec![say!("File not found in database.").into()] };
        let or =
            |text: Option<String>, other: &str| text.filter(|text| !text.is_empty()).unwrap_or_else(|| other.into());
        let mut table = Table::pairs(say!("File Info: {name}", name = or(file.filename, "?")));
        table.pair(say!("Path"), or(Some(file.path), "?"));
        table.pair(say!("Type"), or(Some(file.ext), "?"));
        table.pair(say!("Size"), size(file.size_bytes));
        table.pair(say!("Doc ID"), or(file.short_id, "-"));
        let pages = doc.as_ref().map(|doc| doc.page_count.map_or_else(|| "None".into(), |count| count.to_string()));
        table.pair(say!("Page count"), pages.unwrap_or_else(|| "?".into()));
        let (title, author) = doc.map(|doc| (doc.title, doc.author)).unwrap_or_default();
        table.pair(say!("Title"), or(title, "—"));
        table.pair(say!("Author"), or(author, "—"));
        if !parsed_tiers.is_empty() {
            let tiers: Vec<String> = parsed_tiers.iter().map(|read| format!("{}={}", read.tier, read.status)).collect();
            table.pair(say!("Tiers"), tiers.join(", "));
        }
        vec![table.into()]
    })
}

fn show_doc(given: &Given) -> Result<Answer> {
    let data = Client::new(PATIENCE)?.get(&["docs", given.place(0)], &[("expand_files", Some("true".into()))])?;
    Answer::of(data, |doc: Doc| {
        let mut table = Table::pairs(say!("Doc {short_id}", short_id = doc.short_id));
        table.pair(say!("SHA-256"), doc.sha256);
        table.pair(say!("Type"), or_dash(&doc.file_type));
        table.pair(say!("Title"), or_dash(&doc.title));
        table.pair(say!("Pages"), doc.page_count.map_or_else(|| "-".into(), |count| count.to_string()));
        let is_scan = match doc.is_image_based {
            Some(true) => "True",
            Some(false) => "False",
            None => "None",
        };
        table.pair(say!("Image based"), is_scan);
        let files = doc.files.unwrap_or_default();
        if !files.is_empty() {
            let files: Vec<String> = files.iter().map(|file| format!("[{}] {}", file.status, file.path)).collect();
            table.pair(say!("Files"), files.join("\n"));
        }
        vec![table.into()]
    })
}

fn search(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Hit {
        short_id: String,
        title: Option<String>,
        tier: Option<String>,
        snippet: Option<String>,
        files: Vec<Place>,
    }
    #[derive(Deserialize)]
    struct Hits {
        results: Vec<Hit>,
        total: i64,
    }
    let query = [
        ("query", Some(given.place(0).to_string())),
        ("file_type", given.text("--type")),
        ("tier", given.text("--tier")),
        ("min_tier", given.text("--min-tier")),
    ];
    Answer::of(list(given, "search", 10, &query)?, |Hits { results, total }| {
        if results.is_empty() {
            return vec![say!("No results found.").into()];
        }
        let mut lines = vec![say!("Search results ({total} total)", total)];
        let count = results.len();
        for (at, hit) in (1..).zip(results) {
            let title = hit.title.filter(|title| !title.is_empty());
            let title = title.unwrap_or_else(|| say!("Document {short_id}", short_id = hit.short_id));
            let tier = hit.tier.filter(|tier| !tier.is_empty()).map(|tier| format!(" {}", say!("Tier: {tier}", tier)));
            lines.push(format!("{at}. {title}{}", tier.unwrap_or_default()));
            let is_there = |file: &&Place| file.status == "active";
            let has_active = hit.files.iter().any(|file| is_there(&file));
            if hit.files.is_empty() {
                lines.push(format!("   {}", say!("File no longer exists.")));
            } else {
                lines.push(format!("   {}", say!("Files:")));
            }
            for file in hit.files.iter().filter(|file| !has_active || is_there(file)) {
                let status = if is_there(&file) { String::new() } else { format!(" ({})", file.status) };
                lines.push(format!("   {}{status}", file.path));
            }
            let snippet = hit.snippet.unwrap_or_default().replace("\r\n", "\n").replace(['\r', '\n'], "  ");
            if !snippet.is_empty() {
                lines.push(format!("   {snippet}"));
            }
            if at < count {
                lines.push(String::new());
            }
        }
        vec![lines.join("\n").into()]
    })
}

fn find(given: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Hit {
        filename: String,
        paths: Vec<String>,
    }
    #[derive(Deserialize)]
    struct Hits {
        results: Vec<Hit>,
        total: i64,
    }
    let query = [("query", Some(given.place(0).to_string())), ("ext", given.text("--ext"))];
    Answer::of(list(given, "find", 10, &query)?, |Hits { results, total }| {
        if results.is_empty() {
            return vec![say!("No results found.").into()];
        }
        let hits: Vec<String> = (1..)
            .zip(&results)
            .map(|(at, hit)| {
                let path = hit.paths.first().map(|path| format!(" ({path})")).unwrap_or_default();
                format!("{at}. {}{path}", hit.filename)
            })
            .collect();
        vec![format!("{}\n{}", say!("Search results ({total} total)", total), hits.join("\n\n")).into()]
    })
}

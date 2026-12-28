//! `mineru config`: the port of `cli/commands/config.py`.

use std::collections::BTreeMap;

use library::fault::Result;
use library::pages;
use serde::Deserialize;
use serde_json::json;

use super::show::{Column, Table};
use super::{Answer, Client, Given, JSON, Node, command, flag, number, or_dash, text, tier, yes_or_no};
use crate::say::say;

const KEY: (&str, &str) = ("key", "Configuration key");
const RULE: (&str, &str) = ("rule_id", "Rule id to remove");

pub const COMMANDS: &[Node] = &[
    command("show", "Show effective configuration values.", &[], &[JSON], show),
    command("get", "Show one effective configuration value.", &[KEY], &[JSON], get),
    command("set", "Set a configuration override.", &[KEY, ("value", "Configuration value")], &[], set),
    command("unset", "Remove a configuration override and fall back to the default.", &[KEY], &[], unset),
    Node::Group("exclude-rules", "Manage rules that exclude files from the document library.", EXCLUDE_RULES),
    Node::Group("parsing-rules", "Manage parsing defaults applied to matching paths.", PARSING_RULES),
];

const EXCLUDE_RULES: &[Node] = &[
    command(
        "add",
        "Add an exclusion rule.",
        &[("pattern", "Glob pattern to exclude")],
        &[number(&["--priority"], "0", "Rule priority"), JSON],
        add_exclude_rule,
    ),
    command("list", "List exclusion rules.", &[], &[JSON], exclude_rules),
    command("remove", "Remove an exclusion rule.", &[RULE], &[], remove_exclude_rule),
];

const PARSING_RULES: &[Node] = &[
    command(
        "add",
        "Add a parsing rule.",
        &[("pattern", "Glob pattern to match")],
        &[
            tier("Parse tier: flash, basic, standard, advanced"),
            text(&["--pages"], "PDF pages, e.g. all, 1-10, or r3-r1 (counted from the end)"),
            flag(&["--remote"], "Allow remote parsing"),
            text(&["--name"], "Rule name"),
            JSON,
        ],
        add_parsing_rule,
    ),
    command("list", "List parsing rules.", &[], &[JSON], parsing_rules),
    command("remove", "Remove a parsing rule.", &[RULE], &[], remove_parsing_rule),
];

fn client() -> Result<Client> {
    Client::new(30)
}

fn show(_: &Given) -> Result<Answer> {
    #[derive(Deserialize)]
    struct Settings {
        config: BTreeMap<String, String>,
        sources: BTreeMap<String, String>,
    }
    Answer::of(client()?.get(&["configs"], &[])?, |Settings { config, sources }| {
        let columns = vec![
            Column::new(say!("Key")).cyan().whole(),
            Column::new(say!("Source")).whole(),
            Column::new(say!("Value")).green(),
        ];
        let mut table = Table::new(say!("Config"), columns);
        for (key, value) in config {
            let source = sources.get(&key).cloned().unwrap_or_else(|| say!("default"));
            table.add([key, source, value]);
        }
        vec![table.into()]
    })
}

#[derive(Deserialize)]
struct Setting {
    key: String,
    value: String,
    source: String,
    #[serde(default)]
    removed: bool,
}

fn told(setting: Setting) -> Vec<super::Show> {
    let Setting { key, value, source, .. } = setting;
    vec![say!("{key} = {value}  [{source}]", key, value, source).into()]
}

fn get(given: &Given) -> Result<Answer> {
    Answer::of(client()?.get(&["configs", given.place(0)], &[])?, told)
}

fn set(given: &Given) -> Result<Answer> {
    Answer::of(client()?.put(&["configs", given.place(0)], &json!({"value": given.place(1)}))?, told)
}

fn unset(given: &Given) -> Result<Answer> {
    Answer::of(client()?.delete(&["configs", given.place(0)])?, |setting: Setting| {
        let action = if setting.removed { say!("removed") } else { say!("unchanged") };
        let Setting { key, value, source, .. } = setting;
        vec![say!("{key} = {value}  [{source}] ({action})", key, value, source, action).into()]
    })
}

#[derive(Deserialize)]
struct Rules {
    rules: Vec<Rule>,
}

/// A rule of either kind.
#[derive(Deserialize)]
struct Rule {
    id: i64,
    #[serde(default)]
    pattern: String,
    #[serde(default)]
    priority: i64,
    name: Option<String>,
    tier: Option<String>,
    page_range: Option<String>,
    #[serde(default)]
    remote: bool,
}

#[derive(Deserialize)]
struct Removed {
    rule_id: i64,
    removed: bool,
}

fn remove(given: &Given, kind: &str, texts: [&str; 2]) -> Result<Answer> {
    Answer::of(client()?.delete(&[kind, given.place(0)])?, |Removed { rule_id, removed }| {
        vec![say!(if removed { texts[0] } else { texts[1] }, rule_id).into()]
    })
}

fn add_exclude_rule(given: &Given) -> Result<Answer> {
    let order = json!({"pattern": given.place(0), "name": null, "priority": given.number("--priority")});
    Answer::of(client()?.post(&["exclude-rules"], &order)?, |rule: Rule| {
        vec![say!("Exclude rule added: id={id}", id = rule.id).into()]
    })
}

fn exclude_rules(_: &Given) -> Result<Answer> {
    Answer::of(client()?.get(&["exclude-rules"], &[])?, |Rules { rules }| {
        if rules.is_empty() {
            return vec![say!("No exclude rules configured.").into()];
        }
        let columns = vec![
            Column::new(say!("ID")).right().whole(),
            Column::new(say!("Priority")).right().whole(),
            Column::new(say!("Pattern")).cyan(),
        ];
        let mut table = Table::new(say!("Exclude Rules"), columns);
        for rule in rules {
            table.add([rule.id.to_string(), rule.priority.to_string(), rule.pattern]);
        }
        vec![table.into()]
    })
}

fn remove_exclude_rule(given: &Given) -> Result<Answer> {
    remove(given, "exclude-rules", ["Exclude rule {rule_id} removed.", "Exclude rule {rule_id} unchanged."])
}

fn add_parsing_rule(given: &Given) -> Result<Answer> {
    let pages = pages::normalized(given.text("--pages").as_deref())?;
    let order = json!({"pattern": given.place(0), "name": given.text("--name"), "tier": given.text("--tier"),
        "page_range": pages, "remote": given.has("--remote"), "priority": 0});
    Answer::of(client()?.post(&["parsing-rules"], &order)?, |rule: Rule| {
        vec![say!("Parsing rule added: id={id}", id = rule.id).into()]
    })
}

fn parsing_rules(_: &Given) -> Result<Answer> {
    Answer::of(client()?.get(&["parsing-rules"], &[])?, |Rules { rules }| {
        if rules.is_empty() {
            return vec![say!("No parsing rules configured.").into()];
        }
        let columns = vec![
            Column::new(say!("ID")).right().whole(),
            Column::new(say!("Tier")).whole(),
            Column::new(say!("Pages")),
            Column::new(say!("Remote")).whole(),
            Column::new(say!("Name")),
            Column::new(say!("Pattern")).cyan(),
        ];
        let mut table = Table::new(say!("Parsing Rules"), columns);
        for rule in rules {
            let [tier, pages, name] = [&rule.tier, &rule.page_range, &rule.name].map(or_dash);
            table.add([rule.id.to_string(), tier, pages, yes_or_no(rule.remote), name, rule.pattern]);
        }
        vec![table.into()]
    })
}

fn remove_parsing_rule(given: &Given) -> Result<Answer> {
    remove(given, "parsing-rules", ["Parsing rule {rule_id} removed.", "Parsing rule {rule_id} unchanged."])
}

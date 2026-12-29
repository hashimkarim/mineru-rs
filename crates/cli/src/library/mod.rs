//! `mineru`, the program for the document library: the port of `cli/main.py`.

mod client;
mod folders;
mod guidance;
mod lists;
mod parse;
mod read;
mod server;
mod settings;
mod show;
mod usage;

use std::io::Write;
use std::process::ExitCode;

use blocks::document::{Tier, VERSION};
use library::fault::{Fault, Result};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};

use self::client::{Client, own};
use self::show::{DIM, RED, Screen, Show};
use crate::args::{Args, Opt, Word};
use crate::say::say;

/// What a command has to say.
#[derive(Default)]
struct Answer {
    /// For programs.
    data: Option<Value>,
    /// For people.
    shown: Vec<Show>,
    /// Beside the answer.
    notices: Vec<String>,
    has_failed: bool,
}

impl Answer {
    /// What the server said, in words made from its parts.
    fn of<T: DeserializeOwned>(data: Value, show: impl FnOnce(T) -> Vec<Show>) -> Result<Self> {
        let parts = T::deserialize(&data).map_err(own)?;
        Ok(Self { shown: show(parts), data: Some(data), ..Self::default() })
    }

    fn text(text: String) -> Self {
        Self { shown: vec![text.into()], ..Self::default() }
    }
}

/// An option of a command.
struct Param {
    names: &'static [&'static str],
    /// What follows it, if anything does.
    value: Kind,
    help: &'static str,
    usual: &'static str,
}

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Flag,
    Text,
    Number,
    Tier,
    /// One of these.
    Word(&'static [&'static str]),
}

const fn text(names: &'static [&'static str], help: &'static str) -> Param {
    Param { names, value: Kind::Text, help, usual: "" }
}

const fn number(names: &'static [&'static str], usual: &'static str, help: &'static str) -> Param {
    Param { names, value: Kind::Number, help, usual }
}

const fn tier(help: &'static str) -> Param {
    Param { names: &["--tier"], value: Kind::Tier, help, usual: "" }
}

const fn word(names: &'static [&'static str], words: &'static [&'static str], help: &'static str) -> Param {
    Param { names, value: Kind::Word(words), help, usual: "" }
}

const fn flag(names: &'static [&'static str], help: &'static str) -> Param {
    Param { names, value: Kind::Flag, help, usual: "" }
}

const JSON: Param = flag(&["--json"], "JSON output");
const DRY: Param = flag(&["--dry-run"], "Preview only");
const NOT_DRY: Param = flag(&["--no-dry-run"], "");
const OFFSET: Param = number(&["--offset"], "0", "Result offset");

/// What was given to a command.
struct Given {
    args: Args,
    options: &'static [Param],
}

impl Given {
    /// What was given in a place.
    fn place(&self, at: usize) -> &str {
        &self.args.rest[at]
    }

    fn text(&self, name: &str) -> Option<String> {
        self.args.value(name).map(Into::into)
    }

    fn has(&self, name: &str) -> bool {
        self.args.has(name)
    }

    /// Checked before, as far as it was given.
    fn number(&self, name: &str) -> Option<i64> {
        let option = self.options.iter().find(|option| option.names.contains(&name));
        let usual = option.map(|option| option.usual);
        self.args.value(name).or(usual).and_then(|text| text.trim().parse().ok())
    }

    fn is_dry(&self) -> bool {
        self.args.last(&["--dry-run", "--no-dry-run"]) != Some("--no-dry-run")
    }
}

type Run = fn(&Given) -> Result<Answer>;

struct Command {
    name: &'static str,
    help: &'static str,
    /// What is given without a name. Those called `…_id` are numbers.
    places: &'static [(&'static str, &'static str)],
    options: &'static [Param],
    run: Run,
}

enum Node {
    Command(Command),
    Group(&'static str, &'static str, &'static [Node]),
}

const fn command(
    name: &'static str,
    help: &'static str,
    places: &'static [(&'static str, &'static str)],
    options: &'static [Param],
    run: Run,
) -> Node {
    Node::Command(Command { name, help, places, options, run })
}

const ABOUT: &str = "MinerU — your personal document center, built for agents";

const COMMANDS: &[Node] = &[
    parse::COMMAND,
    read::COMMAND,
    folders::SCAN,
    Node::Group("watch", "Manage directories watched for automatic scanning.", folders::WATCH),
    lists::SEARCH,
    lists::FIND,
    usage::USAGE,
    Node::Group("list", "List document library resources.", lists::LIST),
    Node::Group("show", "Show document library resource details.", lists::SHOW),
    Node::Group("telemetry", "Manage anonymous usage telemetry.", usage::TELEMETRY),
    Node::Group("server", "Start, stop, and inspect the local MinerU server.", server::COMMANDS),
    Node::Group("config", "Show or override MinerU configuration values.", settings::COMMANDS),
    folders::INVALIDATE,
    folders::FORGET,
    Node::Group("cleanup", "Clean up local document library records and temp files.", folders::CLEANUP),
    command("version", "Print MinerU and Python versions.", &[], &[JSON], |_| {
        let data = json!({"mineru_version": VERSION, "python_version": ""});
        Ok(Answer { data: Some(data), ..Answer::text(say!("MinerU version: {version}", version = VERSION)) })
    }),
];

impl Node {
    fn name(&self) -> &'static str {
        match self {
            Self::Command(command) => command.name,
            Self::Group(name, ..) => name,
        }
    }

    fn help(&self) -> &'static str {
        match self {
            Self::Command(command) => command.help,
            Self::Group(_, help, _) => help,
        }
    }
}

/// Names on the left, and what they are on the right.
fn listed(title: String, items: &[(String, String)]) -> String {
    if items.is_empty() {
        return String::new();
    }
    let width = items.iter().map(|item| item.0.len()).max().unwrap_or(0).min(26);
    let mut out = format!("\n{title}:\n");
    for (name, help) in items {
        let start = if name.len() > width { format!("  {name}\n  {:width$}", "") } else { format!("  {name:width$}") };
        let lines = Screen::fixed(76 - width).wrapped(help);
        out += &format!("{start}  {}\n", lines.join(&format!("\n{:1$}", "", width + 4)));
    }
    out
}

fn group_help(path: &str, about: &str, nodes: &[Node]) -> String {
    let items: Vec<_> = nodes.iter().map(|node| (node.name().into(), say!(node.help()))).collect();
    let mut options = vec![("--help".to_string(), "Show this message and exit.".to_string())];
    if path == "mineru" {
        options.insert(0, ("--version".into(), say!("Show the version and exit.")));
    }
    let head = format!("Usage: {path} [OPTIONS] COMMAND [ARGS]...\n\n  {}\n", say!(about));
    head + &listed("Options".into(), &options) + &listed("Commands".into(), &items)
}

fn command_help(path: &str, command: &Command) -> String {
    let places: Vec<_> = command.places.iter().map(|(name, help)| (name.to_uppercase(), say!(help))).collect();
    let mut options = Vec::new();
    for option in command.options.iter().filter(|option| !option.help.is_empty()) {
        let mut name = option.names.join(", ");
        name += match option.value {
            Kind::Flag => "",
            Kind::Text | Kind::Word(_) => " TEXT",
            Kind::Number => " INTEGER",
            Kind::Tier => " TIER",
        };
        if option.names == DRY.names {
            name += " / --no-dry-run";
        }
        let usual = if option.usual.is_empty() { String::new() } else { format!("  [default: {}]", option.usual) };
        options.push((name, say!(option.help) + &usual));
    }
    options.push(("--help".into(), "Show this message and exit.".into()));
    let names: String = command.places.iter().map(|place| format!(" {}", place.0.to_uppercase())).collect();
    let head = format!("Usage: {path} [OPTIONS]{names}\n\n  {}\n", say!(command.help));
    head + &listed("Arguments".into(), &places) + &listed("Options".into(), &options)
}

/// Reads what was given to a command.
fn given(command: &'static Command, words: &[&str]) -> std::result::Result<Given, String> {
    let mut known: Vec<Opt> = command
        .options
        .iter()
        .map(|option| Opt { names: option.names, has_value: option.value != Kind::Flag })
        .collect();
    known.push(Opt { names: &["--help"], has_value: false });
    let args = Args::read(words, &known).map_err(|e| e.to_string())?;
    let mut given = Given { args, options: command.options };
    if given.has("--help") {
        return Ok(given);
    }
    for option in command.options {
        let name = option.names[option.names.len() - 1];
        for value in given.args.values(name) {
            let is_right = match option.value {
                Kind::Number => value.trim().parse::<i64>().is_ok(),
                Kind::Tier => Tier::named(value).is_some(),
                Kind::Word(words) => words.contains(&value),
                Kind::Flag | Kind::Text => true,
            };
            if !is_right {
                return Err(format!("Invalid value for '{name}': '{value}'."));
            }
        }
    }
    let count = given.args.rest.len();
    if let Some((name, _)) = command.places.get(count) {
        return Err(format!("Missing argument '{}'.", name.to_uppercase()));
    }
    if let Some(word) = given.args.rest.get(command.places.len()) {
        return Err(format!("Got unexpected extra argument ({word})"));
    }
    for ((name, _), text) in command.places.iter().zip(&mut given.args.rest) {
        if name.ends_with("_id") {
            let number = text.trim().parse::<i64>();
            let refusal = |_| format!("Invalid value for '{}': '{text}' is not a valid integer.", name.to_uppercase());
            *text = Word::new(number.map_err(refusal)?.to_string().as_ref());
        }
    }
    Ok(given)
}

/// Text on the error output, in a colour.
fn notice(text: &str) {
    let screen = Screen::errors();
    for line in screen.wrapped(text) {
        eprintln!("{}", screen.colored(&line, DIM));
    }
}

fn json_text(value: &Value) -> String {
    render::output::python_json(value).unwrap_or_default()
}

fn print_json(value: &Value) {
    println!("{}", json_text(value));
}

fn told(command: &Command, given: &Given) -> ExitCode {
    let is_json = given.has("--json");
    match library::fault::caught(|| (command.run)(given)) {
        Ok(answer) => {
            for text in &answer.notices {
                notice(text);
            }
            match &answer.data {
                Some(data) if is_json => print_json(data),
                _ => answer.shown.iter().for_each(Show::print),
            }
            if answer.has_failed { ExitCode::FAILURE } else { ExitCode::SUCCESS }
        }
        Err(fault) => {
            let asks_remote = command.name == "usage" || command.name == "parse" && given.has("--remote");
            let advice = asks_remote.then(|| guidance::for_fault(&fault)).flatten();
            if is_json {
                let mut data = json!({"error": as_json(&fault)});
                if let Some(advice) = advice {
                    data["guidance"] = advice.data;
                }
                print_json(&data);
            } else {
                let screen = Screen::errors();
                eprintln!("{} {}", screen.colored(&say!("Error:"), RED), fault.message);
                if let Some(advice) = advice {
                    notice(&advice.text);
                }
            }
            ExitCode::FAILURE
        }
    }
}

fn as_json(fault: &Fault) -> Value {
    json!({"type": fault.kind(), "code": fault.code, "message": fault.message, "param": fault.param})
}

/// Says that the words of a command are wrong.
fn refuse(path: &str, message: &str) -> ExitCode {
    eprintln!("Usage: {path} [OPTIONS]\nTry '{path} --help' for help.\n\nError: {message}");
    ExitCode::from(2)
}

/// `mineru`
pub fn run(words: &[&str]) -> ExitCode {
    let mut path = "mineru".to_string();
    let (mut about, mut nodes) = (ABOUT, COMMANDS);
    let mut words = words;
    loop {
        let (first, rest) = match words {
            [first, rest @ ..] => (*first, rest),
            // As Click does.
            [] => {
                let _ = write!(std::io::stderr(), "{}", group_help(&path, about, nodes));
                return ExitCode::from(2);
            }
        };
        match first {
            "--help" => {
                print!("{}", group_help(&path, about, nodes));
                return ExitCode::SUCCESS;
            }
            "--version" if path == "mineru" => {
                println!("{}", say!("MinerU version: {version}", version = VERSION));
                return ExitCode::SUCCESS;
            }
            _ if first.starts_with('-') => return refuse(&path, &format!("No such option: {first}")),
            _ => {}
        }
        let Some(node) = nodes.iter().find(|node| node.name() == first) else {
            return refuse(&path, &format!("No such command '{first}'."));
        };
        path = format!("{path} {first}");
        words = rest;
        match node {
            Node::Group(_, help, below) => (about, nodes) = (help, below),
            Node::Command(command) => {
                return match given(command, words) {
                    Err(message) => refuse(&path, &message),
                    Ok(given) if given.has("--help") => {
                        print!("{}", command_help(&path, command));
                        ExitCode::SUCCESS
                    }
                    Ok(given) => told(command, &given),
                };
            }
        }
    }
}

/// `library-server`, which `mineru server start` starts.
pub use self::server::serve;

/// A path as the library knows it.
fn normal(path: &str) -> String {
    library::place::normal(path)
}

fn yes_or_no(is: bool) -> String {
    if is { say!("yes") } else { say!("no") }
}

fn or_dash(text: &Option<String>) -> String {
    text.clone().filter(|text| !text.is_empty()).unwrap_or_else(|| "-".into())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn each(nodes: &'static [Node], act: &mut dyn FnMut(&'static Command)) {
        for node in nodes {
            match node {
                Node::Group(_, _, below) => each(below, act),
                Node::Command(command) => act(command),
            }
        }
    }

    #[test]
    fn numbers_have_right_defaults() {
        each(COMMANDS, &mut |command| {
            for option in command.options.iter().filter(|option| option.value == Kind::Number) {
                assert!(option.usual.is_empty() || option.usual.parse::<i64>().is_ok(), "{}", command.name);
            }
            assert!(command_help("x", command).contains("--help"));
        });
    }

    #[test]
    fn words_of_commands() {
        let Node::Command(command) = &folders::FORGET else { panic!() };
        assert!(given(command, &["a", "--no-dry-run"]).is_ok_and(|given| !given.is_dry() && given.place(0) == "a"));
        assert!(given(command, &["a", "--no-dry-run", "--dry-run"]).is_ok_and(|given| given.is_dry()));
        assert!(given(command, &[]).is_err() && given(command, &["a", "b"]).is_err());
        let Node::Command(command) = &parse::COMMAND else { panic!() };
        assert!(given(command, &["a", "--tier", "best"]).is_err() && given(command, &["a", "--limit", "x"]).is_err());
    }
}

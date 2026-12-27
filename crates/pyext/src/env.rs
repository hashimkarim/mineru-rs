//! Settings from the environment, as pydantic-settings reads them: names in
//! any case, and a `local.env` file for what is not set.

use std::collections::HashMap;
use std::str::FromStr;
use std::sync::OnceLock;

/// `KEY=value` lines; quotes and `export` are optional.
fn parse(text: &str) -> HashMap<String, String> {
    let entry = |line: &str| {
        let line = line.trim();
        let line = line.strip_prefix("export ").unwrap_or(line);
        let (key, value) = line.split_once('=').filter(|_| !line.starts_with('#'))?;
        let value = value.trim();
        let quoted = ['"', '\''].iter().find_map(|&q| Some(value.strip_prefix(q)?.split_once(q)?.0));
        let value = quoted.unwrap_or_else(|| value.split(" #").next().unwrap_or(value).trim_end());
        Some((key.trim().to_lowercase(), value.to_owned()))
    };
    text.lines().filter_map(entry).collect()
}

/// The `local.env` file of the current folder or the nearest one above it.
fn local() -> &'static HashMap<String, String> {
    static LOCAL: OnceLock<HashMap<String, String>> = OnceLock::new();
    LOCAL.get_or_init(|| {
        let dir = std::env::current_dir().unwrap_or_default();
        let text = dir.ancestors().find_map(|d| std::fs::read_to_string(d.join("local.env")).ok());
        parse(&text.unwrap_or_default())
    })
}

/// The value of a setting, if it is set.
pub fn var(name: &str) -> Option<String> {
    let any_case = || std::env::vars().find(|(k, _)| k.eq_ignore_ascii_case(name)).map(|v| v.1);
    std::env::var(name).ok().or_else(any_case).or_else(|| local().get(&name.to_lowercase()).cloned())
}

/// A setting that is a number.
pub fn number<T: FromStr>(name: &str) -> Result<Option<T>, String> {
    var(name).map(|v| v.trim().parse().map_err(|_| format!("{name}={v:?} is not a number"))).transpose()
}

/// A setting that is on or off.
pub fn flag(name: &str) -> Result<Option<bool>, String> {
    let parse = |v: String| match v.to_lowercase().as_str() {
        "1" | "true" | "t" | "yes" | "y" | "on" => Ok(true),
        "0" | "false" | "f" | "no" | "n" | "off" => Ok(false),
        _ => Err(format!("{name}={v:?} is neither true nor false")),
    };
    var(name).map(parse).transpose()
}

#[cfg(test)]
mod tests {
    #[test]
    fn files() {
        let found = super::parse("# note\nA=1\nexport B = 'x # y' # z\nc=\"q\"\nD=plain # note\nbroken\n");
        let get = |k: &str| found.get(k).map(String::as_str);
        assert_eq!([get("a"), get("b"), get("c"), get("d")], [Some("1"), Some("x # y"), Some("q"), Some("plain")]);
        assert_eq!(found.len(), 4);
    }
}

//! Flow charts that the model wrote in Mermaid: the port of
//! `post_process/mermaid_*.py` and of what is done to them in
//! `image_analysis_postprocess.py`.

use std::collections::{HashMap, HashSet};

use pyext::re;

// ---- answers in which the model got stuck ----

const MOST_REPEATS: usize = 8;

fn unescape_breaks(text: &str) -> String {
    re!(r"(?i)<br\s*/?>").sub("\n", &re!(r"\\+n").sub("\n", text)).into_owned()
}

fn most_common<T: std::hash::Hash + Eq>(items: impl IntoIterator<Item = T>) -> usize {
    let mut counts: HashMap<T, usize> = HashMap::new();
    for item in items {
        *counts.entry(item).or_default() += 1;
    }
    counts.into_values().max().unwrap_or(0)
}

fn longest_run<T: PartialEq>(items: &[T]) -> usize {
    items.chunk_by(|a, b| a == b).map(<[T]>::len).max().unwrap_or(0)
}

/// Whether a name is far too long, or the same pair of letters again and
/// again.
fn is_stuck_name(name: &str) -> bool {
    if pyext::len(name) > 128 {
        return true;
    }
    let pairs = re!("[A-Z][a-z]|[A-Z]{2}").find_all(name);
    if !pairs.is_empty() {
        return most_common(pairs) >= MOST_REPEATS;
    }
    let long = re!("[A-Za-z]{8,}").find_all(name);
    most_common(long.iter().flat_map(|part| part.as_bytes().windows(2))) >= MOST_REPEATS
}

fn is_stuck_label(label: &str) -> bool {
    let label = unescape_breaks(label);
    let lines: Vec<&str> =
        pyext::split_lines(&label).into_iter().map(pyext::strip).filter(|line| !line.is_empty()).collect();
    if lines.is_empty() {
        return false;
    }
    let different = lines.iter().collect::<HashSet<_>>().len();
    longest_run(&lines) >= MOST_REPEATS
        || most_common(&lines) >= 20
        || pyext::len(&label) >= 2000 && different as f64 / lines.len() as f64 <= 0.2
}

/// Whether a line is part of the chart's structure, and not loose text.
fn is_structure(line: &str) -> bool {
    let line = pyext::strip(line).to_lowercase();
    line.is_empty()
        || line == "end"
        || line.contains("-->")
        || ["graph ", "flowchart ", "subgraph ", "direction ", "%%"].iter().any(|start| line.starts_with(start))
}

fn bare_line(line: &str) -> String {
    let line = pyext::strip(line);
    let line = re!(r#"^[\[\]\(\)"'\s>]+"#).sub("", line);
    let line = re!(r#"[\[\]\(\)"'\s,.;:]+$"#).sub("", &line);
    pyext::strip(&re!(r"\s+").sub(" ", &line)).to_string()
}

/// The name at the start of one side of an arrow.
fn name_at_start(side: &str) -> &str {
    let side = pyext::strip(side);
    let from = re!(r"\A\|[^|\n]*\|\s*").find(side).map_or(0, |label| label.end);
    re!(r"\A[A-Za-z0-9_一-龥\-]+").find(&side[from..]).map_or("", |name| &side[from..][name])
}

pub fn is_stuck(text: &str) -> bool {
    let labels = re!(r#"(?s)([A-Za-z0-9_一-龥\-]+)\s*\["((?:[^"\\]|\\.)*)"\]"#).captures_all(text);
    if labels.iter().any(|found| is_stuck_name(&found[1]) || is_stuck_label(&found[2])) {
        return true;
    }
    let text = unescape_breaks(text);
    let lines = pyext::split_lines(&text);
    let edge = re!(concat!(
        r"^\s*([A-Za-z0-9_一-龥\-]+)\s*-->\s*(?:\|[^|\n]*\|\s*)?([A-Za-z0-9_一-龥\-]+)",
        r"(?:\s*(?:\[[^\]]*\]|\([^\)]*\)|\{[^\}]*\}))?\s*$"
    ));
    let edges: Vec<(String, String)> =
        lines.iter().filter_map(|line| edge.captures(line)).map(|e| (e[1].into(), e[2].into())).collect();
    let labelled =
        re!(concat!(r"^\s*[A-Za-z0-9_一-龥\-]+\s*-->\s*[A-Za-z0-9_一-龥\-]+\s*", r#"\["((?:[^"\\]|\\\\.)*)"\]\s*$"#));
    let targets: Vec<String> = lines
        .iter()
        .filter_map(|line| labelled.captures(line))
        .map(|found| pyext::strip(&found[1]).to_string())
        .filter(|label| !label.is_empty())
        .collect();
    let chains = lines.iter().filter(|line| line.matches("-->").count() >= 2);
    if most_common(&edges) >= MOST_REPEATS
        || most_common(&targets) >= MOST_REPEATS
        || edges.iter().any(|(from, to)| is_stuck_name(from) || is_stuck_name(to))
        || chains.flat_map(|line| line.split("-->")).any(|side| is_stuck_name(name_at_start(side)))
    {
        return true;
    }
    let loose: Vec<String> =
        lines.iter().filter(|line| !is_structure(line)).map(|line| bare_line(line)).filter(|l| !l.is_empty()).collect();
    longest_run(&loose) >= MOST_REPEATS || most_common(&loose) >= 20
}

// ---- names of nodes ----

/// Goes through the characters that are not in quotes, and says how deep in
/// brackets and labels they are.
#[derive(Default)]
struct Nesting {
    is_quoted: bool,
    is_escaped: bool,
    brackets: usize,
    is_label: bool,
}

impl Nesting {
    /// Whether the character stands outside of everything.
    fn is_free(&mut self, c: char) -> bool {
        if self.is_escaped {
            self.is_escaped = false;
        } else if self.is_quoted {
            match c {
                '\\' => self.is_escaped = true,
                '"' => self.is_quoted = false,
                _ => {}
            }
        } else {
            match c {
                '"' => self.is_quoted = true,
                '[' | '(' | '{' => self.brackets += 1,
                ']' | ')' | '}' => self.brackets = self.brackets.saturating_sub(1),
                '|' if self.brackets == 0 => self.is_label = !self.is_label,
                _ => return self.brackets == 0 && !self.is_label,
            }
        }
        false
    }
}

/// Splits text where `mark` stands outside of everything.
fn split_free<'t>(text: &'t str, mark: &str) -> Vec<&'t str> {
    let mut out = Vec::new();
    let mut from = 0;
    let mut nesting = Nesting::default();
    for (at, c) in text.char_indices() {
        if at >= from && nesting.is_free(c) && text[at..].starts_with(mark) {
            out.push(&text[from..at]);
            from = at + mark.len();
        }
    }
    out.push(&text[from..]);
    out
}

fn proper_name(raw: &str) -> String {
    let parts = re!("[A-Za-z0-9]+").find_all(raw);
    let mut name = String::new();
    for (at, part) in parts.iter().enumerate() {
        if at == 0 {
            name += part;
        } else {
            name += &part[..1].to_ascii_uppercase();
            name += &part[1..].to_ascii_lowercase();
        }
    }
    if parts.is_empty() {
        name = raw.chars().filter(|c| *c == '_').collect();
    }
    match name.chars().next() {
        None => "node".into(),
        Some(c) if c.is_ascii_digit() => format!("n{name}"),
        Some(_) => name,
    }
}

#[derive(Default)]
struct Names {
    known: HashSet<String>,
    /// The names that were given to others.
    given: HashMap<String, String>,
}

impl Names {
    /// One end of an arrow. One that is not a proper name gets one, and
    /// becomes its label where it stands first.
    fn end(&mut self, text: &str) -> String {
        let raw = pyext::strip(text);
        if raw.is_empty() || raw.contains(['[', ']', '(', ')', '{', '}', '"', '|']) {
            return text.into();
        }
        if re!(r"\A[A-Za-z_][A-Za-z0-9_]*\Z").is_match(raw) {
            return raw.into();
        }
        let name = match self.given.get(raw) {
            Some(name) => name.clone(),
            None => {
                let base = proper_name(raw);
                let mut name = base.clone();
                let mut count = 2;
                while self.known.contains(&name) || self.given.values().any(|given| *given == name) {
                    name = format!("{base}{count}");
                    count += 1;
                }
                self.given.insert(raw.into(), name.clone());
                name
            }
        };
        if self.known.insert(name.clone()) { format!("{name}[\"{raw}\"]") } else { name }
    }

    fn target(&mut self, text: &str) -> String {
        let text = pyext::strip(text);
        let Some(found) = re!(r"^\|(.*?)\|\s*(.+?)\s*$").captures(text) else { return self.end(text) };
        let label = found[1].replace(['(', ')'], "");
        let label = re!(" {2,}").sub(" ", &label);
        format!("|{}| {}", pyext::strip(&label), self.end(&found[2]))
    }

    fn statement(&mut self, text: &str) -> String {
        let text = pyext::strip(text);
        let parts = split_free(text, "-->");
        if text.starts_with("%%") || parts.len() < 2 {
            return text.into();
        }
        let mut out = self.end(pyext::strip(parts[0]));
        for part in &parts[1..] {
            let target = self.target(part);
            out += if target.starts_with('|') { " -->" } else { " --> " };
            out += &target;
        }
        out
    }
}

/// The lines after each was changed. A line break at the end stays.
fn change_lines(text: &str, change: impl FnMut(&str) -> Option<String>) -> String {
    let mut out = pyext::split_lines(text).into_iter().filter_map(change).collect::<Vec<_>>().join("\n");
    if text.ends_with('\n') {
        out.push('\n');
    }
    out
}

fn name_nodes(text: &str) -> String {
    let declared = re!(r"^\s*([A-Za-z_][A-Za-z0-9_]*)\s*[\[\(\{]");
    let known = pyext::split_lines(text).into_iter().filter_map(|line| declared.captures(pyext::strip(line)));
    let mut names = Names { known: known.map(|name| name[1].to_string()).collect(), ..Names::default() };
    change_lines(text, |line| {
        if re!(r"<\s*-\s*-\s*>").is_match(line) || !line.contains("-->") || pyext::strip(line).starts_with("%%") {
            return Some(line.into());
        }
        let mut statements = split_free(line, ";");
        let is_closed = statements.len() > 1 && statements.last().is_some_and(|last| pyext::strip(last).is_empty());
        statements.retain(|statement| !pyext::strip(statement).is_empty());
        if statements.is_empty() {
            return Some(line.into());
        }
        let statements: Vec<String> = statements.into_iter().map(|s| names.statement(s)).collect();
        Some(format!("  {}{}", statements.join("; "), if is_closed { ";" } else { "" }))
    })
}

// ---- lines that Mermaid does not accept ----

fn count_bars(line: &str) -> usize {
    let mut count = 0;
    let mut quote = None;
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match (c, quote) {
            ('\\', _) => {
                chars.next();
            }
            ('\'' | '"', None) => quote = Some(c),
            (_, Some(open)) if c == open => quote = None,
            ('|', None) => count += 1,
            _ => {}
        }
    }
    count
}

/// `A -->b| C`, whose label is not closed.
fn has_open_label(line: &str) -> bool {
    let bare = pyext::strip(line);
    !bare.starts_with("%%")
        && !re!(r"-->\s*\|[^|\n]+\|\s*\S").is_match(line)
        && count_bars(line) == 1
        && re!(r"-->\s*[^|\n]*\|\s*[^|\n]+$").is_match(bare)
}

fn name_subgraphs(text: &str) -> String {
    let mut known: HashSet<String> = HashSet::new();
    change_lines(text, |line| {
        let Some(found) = re!(r"^(\s*)subgraph\s+(.+?)\s*$").captures(line) else { return Some(line.into()) };
        let (indent, title) = (&found[1], &found[2]);
        let explicit = re!(r"^([A-Za-z_][A-Za-z0-9_]*)\s*(?=[\[\(])").captures(pyext::strip(title));
        let first = pyext::split_ws(title).next().unwrap_or("");
        if let Some(name) = explicit {
            known.insert(name[1].into());
            return Some(line.into());
        }
        if first.is_empty() || re!(r"^[A-Za-z_][A-Za-z0-9_]*$").is_match(first) {
            known.insert(first.into());
            return Some(line.into());
        }
        let name = re!("[^A-Za-z0-9]+").sub("_", title);
        let name = name.trim_matches('_');
        let base = match name.chars().next() {
            None => "sg".into(),
            Some(c) if c.is_ascii_digit() => format!("sg_{name}"),
            Some(_) => name.to_string(),
        };
        let mut name = base.clone();
        let mut count = 2;
        while !known.insert(name.clone()) {
            name = format!("{base}_{count}");
            count += 1;
        }
        Some(format!("{indent}subgraph {name}[\"{}\"]", title.replace('"', "\\\"")))
    })
}

// ---- the whole chart ----

/// The code without what stands around it.
fn code_of(text: &str) -> String {
    let text = pyext::strip(text);
    let fenced = re!(r"(?s)```mermaid\s*(.*?)\s*```").captures(text);
    let fenced = fenced.or_else(|| re!(r"(?s)```\s*(.*?)\s*```").captures(text));
    let code = fenced.map_or_else(|| text.to_string(), |found| pyext::strip(&found[1]).to_string());
    let is_named = code.get(..7).is_some_and(|start| start.eq_ignore_ascii_case("mermaid"));
    let code = if is_named { pyext::strip(&code[7..]).to_string() } else { code };
    let code = re!(r"(?i)^(grap|grapg|graphh)\b").sub("graph", &code);
    re!(r"(?i)^(flowchar|flowchartt)\b").sub("flowchart", &code).into_owned()
}

fn repair_arrows(code: &str) -> String {
    const BOTH: &str = "__MERMAID_BIDIR_ARROW__";
    let code = re!(r"<\s*-\s*-\s*>").sub(BOTH, code);
    let code = re!(r"-\s+->").sub("-->", &code);
    let code = re!(r"--\s+>").sub("-->", &code);
    let code = re!(r"-\s+-\s+>").sub("-->", &code);
    re!(r"(?<![-=])\s+->\s+").sub(" --> ", &code).replace(BOTH, "<-->")
}

/// Puts labels in quotes, and gives names no spaces.
fn quote_labels(code: &str) -> String {
    let node = re!(r"(?s)([a-zA-Z0-9_一-龥\-]+(?:[ \t]+[a-zA-Z0-9_一-龥\-]+)*)[ \t]*\[(.*?)\]");
    let quote = |found: &pyext::re::Captures| {
        let (name, label) = (pyext::strip(&found[1]), &found[2]);
        if name.to_lowercase().starts_with("subgraph ") || label.starts_with("\"[") {
            return found[0].into();
        }
        let name = re!(r"[ \t]+").sub("_", name);
        if label.is_empty() {
            return format!("{name}[]");
        }
        let inner = label.strip_prefix('"').and_then(|l| l.strip_suffix('"'));
        // As in Python, a single quotation mark is both the first and the last.
        let label = if label == "\"" { "" } else { inner.unwrap_or(label) };
        format!("{name}[\"{}\"]", label.replace('"', "&quot;").replace('\n', "<br>"))
    };
    node.sub_with(code, quote).into_owned()
}

/// Empty if there is no chart, or the model got stuck.
pub fn repair(text: &str) -> String {
    if pyext::strip(text).is_empty() || is_stuck(text) {
        return String::new();
    }
    let text = change_lines(&name_nodes(text), |line| (!has_open_label(line)).then(|| line.into()));
    let text = name_subgraphs(&text);
    if pyext::strip(&text).is_empty() {
        return String::new();
    }
    format!("```mermaid\n{}\n```", quote_labels(&repair_arrows(&code_of(&text))))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn names() {
        let chart = "graph TD\n  Sun Light --> |Holes (a)| Top Layer\n  Top Layer --> 1x;\n";
        assert_eq!(
            name_nodes(chart),
            "graph TD\n  SunLight[\"Sun Light\"] -->|Holes a| TopLayer[\"Top Layer\"]\n  TopLayer --> n1x[\"1x\"];\n"
        );
        assert_eq!(name_subgraphs("  subgraph 1) Trigger"), "  subgraph sg_1_Trigger[\"1) Trigger\"]");
        assert!(has_open_label("  G -->node(DRAM)| H"));
        assert!(!has_open_label("  A -->|ok| B"));
    }

    #[test]
    fn whole_charts() {
        assert_eq!(repair("graph TD\nA[x \"y\"] - -> B"), "```mermaid\ngraph TD\nA[\"x &quot;y&quot;\"] --> B\n```");
        assert!(is_stuck(&"A --> B\n".repeat(8)));
        assert!(!is_stuck("graph TD\n  A --> B --> C\n"));
    }
}

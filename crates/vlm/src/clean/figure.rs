//! What the model says about a picture: the port of
//! `post_process/image_analysis_postprocess.py`.

use pyext::re;

use super::{chart, mermaid};

pub struct Figure {
    pub class: String,
    pub sub_class: String,
    pub caption: String,
    pub content: String,
}

fn field<'t>(text: &'t str, name: &str) -> &'t str {
    let (start, end) = (format!("<|{name}_start|>"), format!("<|{name}_end|>"));
    text.split_once(&start).and_then(|(_, rest)| rest.split_once(&end)).map_or("", |(inner, _)| pyext::strip(inner))
}

fn is_rule(line: &str) -> bool {
    re!(r"^\s*\|?\s*:?-{3,}:?\s*(\|\s*:?-{3,}:?\s*)+\|?\s*$").is_match(line)
}

/// Whether the bar at the end of a row is one, and not part of a cell.
pub fn ends_with_bar(row: &str) -> bool {
    row.strip_suffix('|').is_some_and(|rest| rest.bytes().rev().take_while(|b| *b == b'\\').count() % 2 == 0)
}

fn cells(line: &str) -> Vec<String> {
    let line = pyext::strip(line);
    let line = line.strip_prefix('|').unwrap_or(line);
    let line = if ends_with_bar(line) { &line[..line.len() - 1] } else { line };
    let mut out = Vec::new();
    let mut cell = String::new();
    let mut chars = line.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => match chars.next() {
                Some('|') => cell.push('|'),
                next => {
                    cell.push('\\');
                    cell.extend(next);
                }
            },
            '|' => out.push(pyext::strip(&std::mem::take(&mut cell)).to_string()),
            _ => cell.push(c),
        }
    }
    out.push(pyext::strip(&cell).to_string());
    out
}

fn is_row(line: &str) -> bool {
    line.contains('|') && cells(line).len() >= 2
}

/// A table in Markdown as HTML. `None` if it is anything else.
pub fn table_html(text: &str) -> Option<String> {
    let lines: Vec<&str> = pyext::split_lines(pyext::strip(text)).into_iter().map(pyext::strip).collect();
    let [head, rule, body @ ..] = &lines[..] else { return None };
    if lines.iter().any(|line| line.is_empty()) || !is_row(head) || !is_rule(rule) {
        return None;
    }
    let head = cells(head);
    if cells(rule).len() != head.len() {
        return None;
    }
    let row = |cells: &[String], tag: &str| {
        let cells: String = cells.iter().map(|c| format!("<{tag}>{}</{tag}>", pyext::html_escape(c))).collect();
        format!("<tr>{cells}</tr>")
    };
    let mut out = format!("<table>{}", row(&head, "th"));
    for line in body {
        let cells = Some(cells(line)).filter(|cells| is_row(line) && cells.len() == head.len())?;
        out += &row(&cells, "td");
    }
    Some(out + "</table>")
}

/// Whether text has something like a table that is not a proper one.
fn has_broken_table(text: &str) -> bool {
    let lines = pyext::split_lines(text);
    let mut has_table = false;
    for (at, rule) in lines.iter().enumerate().filter(|(_, line)| is_rule(line)) {
        let head = lines[..at].iter().rfind(|line| !pyext::strip(line).is_empty()).filter(|line| is_row(line));
        let Some(head) = head else { return true };
        let width = cells(head).len();
        if cells(rule).len() != width {
            return true;
        }
        let mut rows = lines[at + 1..].iter().take_while(|line| is_row(line));
        if rows.any(|row| cells(row).len() != width) {
            return true;
        }
        has_table = true;
    }
    !has_table && lines.iter().filter(|line| is_row(line)).count() >= 2
}

pub fn read(text: &str) -> Figure {
    let class = field(text, "class").to_lowercase();
    let mut content = field(text, "content");
    if content.is_empty() && !text.contains("<|content_end|>") && text.matches("<|content_start|>").count() == 1 {
        // The answer was cut off.
        content = text.split_once("<|content_start|>").map_or("", |(_, rest)| rest);
    }
    let content = match &*class {
        "chemical" => String::new(),
        "flowchart" => mermaid::repair(content),
        "chart" => Some(chart::repair(content)).filter(|text| !has_broken_table(text)).unwrap_or_default(),
        _ => content.into(),
    };
    let own = |name| field(text, name).to_string();
    Figure { sub_class: field(text, "sub_class").to_lowercase(), caption: own("caption"), class, content }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables() {
        assert_eq!(
            table_html("| a | b\\|c |\n|---|---|\n| 1 | 2 |").as_deref(),
            Some("<table><tr><th>a</th><th>b|c</th></tr><tr><td>1</td><td>2</td></tr></table>")
        );
        assert_eq!(table_html("| a | b |\n|---|---|\n| 1 |"), None);
        assert!(has_broken_table("| a | b |\n| 1 | 2 |"));
        assert!(!has_broken_table("text\n\n| a | b |\n|---|---|\n| 1 | 2 |\nmore"));
    }
}

//! Tables in the form of Markdown: the port of `html/table.py`.

use blocks::span::Span;
use pyext::re;

use super::inline::{self, Look};

fn has_bar(line: &str) -> bool {
    line.starts_with('|') || line.as_bytes().windows(2).any(|pair| pair[1] == b'|' && pair[0] != b'\\')
}

fn split(line: &str) -> Vec<&str> {
    let line = line.strip_prefix('|').unwrap_or(line);
    let is_bar = |at: usize| line[at..].starts_with('|') && !line[..at].ends_with('\\');
    let line = if line.ends_with('|') && is_bar(line.len() - 1) { &line[..line.len() - 1] } else { line };
    let mut cells = Vec::new();
    let mut start = 0;
    for (at, _) in line.match_indices('|').filter(|(at, _)| !line[..*at].ends_with('\\')) {
        cells.push(&line[start..at]);
        start = at + 1;
    }
    cells.push(&line[start..]);
    cells
}

/// The lines of the text, if the second one is that under the head.
fn lines(text: &str) -> Option<Vec<&str>> {
    let lines = pyext::split_lines(pyext::strip(text)).into_iter().map(pyext::strip);
    let lines: Vec<&str> = lines.filter(|line| !line.is_empty()).collect();
    let is_rule = |cell: &str| re!(r"^:?-{3,}:?\Z").is_match(pyext::strip(cell));
    let is_table =
        lines.len() > 1 && has_bar(lines[0]) && has_bar(lines[1]) && split(lines[1]).into_iter().all(is_rule);
    is_table.then_some(lines)
}

pub fn is_table(text: &str) -> bool {
    lines(text).is_some()
}

/// The table as HTML, if all rows have as many cells as the head.
pub fn render(text: &str) -> Option<String> {
    let lines = lines(text)?;
    let head = split(lines[0]);
    let rules = split(lines[1]);
    let rows: Vec<Vec<&str>> = lines[2..].iter().map(|line| split(line)).collect();
    if head.len() != rules.len() || rows.iter().any(|row| row.len() != head.len()) {
        return None;
    }
    let looks: Vec<&str> = rules
        .iter()
        .map(|rule| match (pyext::strip(rule).starts_with(':'), pyext::strip(rule).ends_with(':')) {
            (true, true) => " class=\"docvortex-align-center\"",
            (false, true) => " class=\"docvortex-align-right\"",
            (true, false) => " class=\"docvortex-align-left\"",
            (false, false) => "",
        })
        .collect();
    let row = |cells: &[&str], tag: &str| {
        let cell = |(cell, look): (&&str, &&str)| {
            let text = re!(r"(\\+)\|").sub_with(pyext::strip(cell), |m| "\\".repeat((m[1].len() - 1) / 2) + "|");
            let text = if text.is_empty() { text.into() } else { inline::render(&[Span::text(text)], Look::default()) };
            format!("<{tag}{look}>{text}</{tag}>")
        };
        format!("<tr>{}</tr>", cells.iter().zip(&looks).map(cell).collect::<String>())
    };
    let body: String = rows.iter().map(|cells| row(cells, "td")).collect();
    let head = row(&head, "th");
    Some(format!("<table class=\"docvortex-chart-table\"><thead>{head}</thead><tbody>{body}</tbody></table>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables() {
        let html = render("| a | b\\|c |\n|:---:|---|\n|1||").unwrap();
        assert!(html.contains("<th class=\"docvortex-align-center\">a</th><th>b|c</th>"), "{html}");
        assert!(html.ends_with("<tbody><tr><td class=\"docvortex-align-center\">1</td><td></td></tr></tbody></table>"));
        assert!(is_table("a|b\n---|---\n1"));
        assert_eq!(render("a|b\n---|---\n1"), None);
        assert!(!is_table("a|b\n--|--"));
    }
}

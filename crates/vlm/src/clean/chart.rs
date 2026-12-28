//! Tables of charts in which the model got stuck and wrote the same over and
//! over: the port of `post_process/chart_invalid_repetition.py`.

use std::collections::HashMap;

use pyext::re;

use super::figure::ends_with_bar;

/// The cells of a row, with their backslashes. Bars in code do not count.
fn cells(line: &str) -> Option<Vec<&str>> {
    let text = pyext::strip(line);
    if !text.contains('|') {
        return None;
    }
    let text = text.strip_prefix('|').unwrap_or(text);
    let text = if ends_with_bar(text) { &text[..text.len() - 1] } else { text };
    let mut out = Vec::new();
    let mut from = 0;
    let (mut is_escaped, mut is_code) = (false, false);
    for (at, c) in text.char_indices() {
        if is_escaped {
            is_escaped = false;
            continue;
        }
        match c {
            '\\' => is_escaped = true,
            '`' => is_code = !is_code,
            '|' if !is_code => {
                out.push(pyext::strip(&text[from..at]));
                from = at + 1;
            }
            _ => {}
        }
    }
    out.push(pyext::strip(&text[from..]));
    Some(out)
}

fn is_rule<T: AsRef<str>>(cells: &[T]) -> bool {
    !cells.is_empty() && cells.iter().all(|c| re!(r"\A:?-{3,}:?\Z").is_match(&c.as_ref().replace(' ', "")))
}

fn is_rule_line(line: &str) -> bool {
    cells(line).is_some_and(|cells| is_rule(&cells))
}

fn is_noisy(cell: &str) -> bool {
    if pyext::len(cell) > 300 || cell.matches("::").count() > 20 || cell.matches(';').count() > 30 {
        return true;
    }
    let mut counts: HashMap<String, usize> = HashMap::new();
    re!(r"\s*(?:::|;|,|\|)\s*").split(cell).into_iter().any(|part| {
        let part = pyext::strip(&re!(r"\s+").sub(" ", part)).to_lowercase();
        if pyext::len(&part) < 3 {
            return false;
        }
        let count = counts.entry(part).or_default();
        *count += 1;
        *count >= 8
    })
}

/// Whether the text is the same piece several times.
fn is_repeated(text: &str) -> bool {
    let text = re!(r"\s+").sub(" ", text);
    let text = pyext::strip(&text);
    if pyext::len(text) < 80 {
        return false;
    }
    let twice = format!("{text}{text}");
    let first = text.chars().next().map_or(1, char::len_utf8);
    let period = twice[first..].find(text).map_or(0, |at| at + first);
    period < text.len() && text.len().is_multiple_of(period)
}

fn has_noisy_cell(text: &str) -> bool {
    // Whether a table began, and whether its rule was seen.
    let mut state = (false, false);
    for line in pyext::split_lines(text) {
        let Some(cells) = cells(line) else {
            state = (false, false);
            continue;
        };
        match state {
            (false, _) => state = (true, false),
            (true, false) => state.1 = is_rule(&cells),
            (true, true) if cells.iter().any(|cell| is_noisy(cell)) => return true,
            _ => {}
        }
    }
    false
}

/// The lengths of runs of equal items.
fn runs<T: PartialEq>(items: &[T]) -> impl Iterator<Item = &[T]> {
    items.chunk_by(|a, b| a == b)
}

fn repeats(text: &str) -> bool {
    if re!(r"\n{5,}").is_match(text)
        || is_repeated(text)
        || re!(r"([A-Za-z0-9])\1{19,}").is_match(text)
        || has_noisy_cell(text)
    {
        return true;
    }
    let lines: Vec<&str> = pyext::split_lines(text.trim_matches('\n')).into_iter().map(pyext::strip).collect();
    let is_long = |line: &str| pyext::len(line) >= 30;
    if runs(&lines).any(|run| !run[0].is_empty() && (run.len() >= 3 || run.len() == 2 && is_long(run[0]))) {
        return true;
    }
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for line in lines.iter().filter(|line| is_long(line) && !is_rule_line(line)) {
        *counts.entry(line).or_default() += 1;
    }
    if counts.values().any(|count| *count >= 4) {
        return true;
    }
    let text: Vec<&str> = pyext::split_lines(text).into_iter().filter(|line| !is_rule_line(line)).collect();
    let text = text.join("\n");
    let words = re!(r"[A-Za-z0-9]+(?:[-_./][A-Za-z0-9]+)*|[^\s]").find_all(&text);
    let words: Vec<String> = words.into_iter().map(str::to_lowercase).collect();
    runs(&words).any(|run| run.len() >= 8)
}

fn clean_cell(cell: &str) -> String {
    let cell = re!(r"\s+").sub(" ", cell);
    let mut cell = pyext::strip(&cell).to_string();
    if cell.matches('`').count() % 2 == 1 {
        cell.push('`');
    }
    let escape =
        |bar: &pyext::re::Captures| format!("{}{}|", &bar[1], if bar[1].len().is_multiple_of(2) { "\\" } else { "" });
    re!(r"(\\*)\|").sub_with(&cell, escape).into_owned()
}

fn table(head: &[String], rows: &[Vec<String>]) -> String {
    let line = |cells: Vec<String>| format!("| {} |", cells.join(" | "));
    let row = |cells: &[String]| line(cells.iter().map(|cell| clean_cell(cell)).collect());
    let mut out = vec![row(head), line(vec!["---".into(); head.len()])];
    out.extend(rows.iter().map(|cells| row(cells)));
    out.join("\n")
}

/// Whether text is a proper table with rows of one length.
fn is_table(text: &str) -> bool {
    let lines = pyext::split_lines(pyext::strip(text));
    let has_bars = |line: &str| {
        let line = pyext::strip(line);
        line.starts_with('|') && line.ends_with('|')
    };
    let [head, rule, rows @ ..] = &lines[..] else { return false };
    let Some(width) = cells(head).map(|cells| cells.len()) else { return false };
    !rows.is_empty()
        && is_rule_line(rule)
        && lines.iter().all(|line| has_bars(line) && cells(line).is_some_and(|cells| cells.len() == width))
}

/// The rows of the tables in a text, without those that are noise.
fn blocks(text: &str) -> Vec<Vec<Vec<String>>> {
    let mut out: Vec<Vec<Vec<String>>> = Vec::new();
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut has_rule = false;
    for line in pyext::split_lines(text) {
        let line = pyext::strip(line).replace(['\u{ff5c}', '\u{a6}'], "|");
        let Some(cells) = cells(&line).filter(|cells| cells.len() >= 2) else {
            if !rows.is_empty() {
                out.push(std::mem::take(&mut rows));
            }
            has_rule = false;
            continue;
        };
        if rows.is_empty() {
            has_rule = false;
        } else if !has_rule {
            has_rule = is_rule(&cells);
        } else if !is_rule(&cells) && cells.iter().any(|cell| is_noisy(cell)) {
            continue;
        }
        rows.push(cells.into_iter().map(String::from).collect());
    }
    if !rows.is_empty() {
        out.push(rows);
    }
    out
}

/// All tables that can be made from the rows of one.
fn candidates(rows: &[Vec<String>]) -> Vec<String> {
    let mut out = Vec::new();
    for at in 1..rows.len() {
        let head = &rows[at - 1];
        if !is_rule(&rows[at]) || is_rule(head) {
            continue;
        }
        let body = &rows[at + 1..];
        let count = body.iter().take_while(|row| !is_rule(row) && row.len() == head.len()).count();
        if count > 0 {
            out.push(table(head, &body[..count]));
        }
    }
    let mut at = 0;
    while at < rows.len() {
        let head = &rows[at];
        if is_rule(head) {
            at += 1;
            continue;
        }
        let body = &rows[at + 1..];
        let count = body.iter().take_while(|row| !is_rule(row) && row.len() == head.len()).count();
        if count > 0 {
            out.push(table(head, &body[..count]));
        }
        at += 1 + count;
    }
    out.retain(|table| is_table(table));
    out
}

fn largest_table(text: &str) -> Option<String> {
    let size = |table: &str| {
        let lines = pyext::split_lines(table);
        let width = lines.first().and_then(|line| cells(line)).map_or(0, |cells| cells.len());
        (lines.len(), width, pyext::len(table))
    };
    let mut best: Option<String> = None;
    for table in blocks(text).iter().flat_map(|rows| candidates(rows)) {
        if best.as_ref().is_none_or(|best| size(&table) > size(best)) {
            best = Some(table);
        }
    }
    best
}

/// Tables whose bars all have a backslash lose it.
fn unescape(text: &str) -> String {
    let lines = pyext::split_lines_keep(text);
    let is_escaped = |line: &str| line.contains(r"\|") && !re!(r"(?<!\\)\|").is_match(line);
    let mut out = String::with_capacity(text.len());
    for run in lines.chunk_by(|a, b| is_escaped(a) == is_escaped(b)) {
        let plain: Vec<String> = run.iter().map(|line| line.replace(r"\|", "|")).collect();
        let rows: Vec<Vec<&str>> = plain.iter().map(|line| cells(line).unwrap_or_default()).collect();
        let is_table = is_escaped(run[0])
            && rows.len() >= 3
            && rows[0].len() >= 2
            && rows.iter().enumerate().all(|(at, row)| row.len() == rows[0].len() && is_rule(row) == (at == 1));
        if is_table { plain.iter().for_each(|line| out += line) } else { run.iter().for_each(|line| out += line) }
    }
    out
}

pub fn repair(text: &str) -> String {
    let text = unescape(text);
    if repeats(&text) { largest_table(&text).unwrap_or(text) } else { text }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn repetition() {
        let noise = "| a | b |\n|---|---|\n| 1 | 2 |\n| 1 | x; x1x; x1x; x1x; x1x; x1x; x1x; x1x; x1x |\n";
        assert_eq!(repair(noise), "| a | b |\n| --- | --- |\n| 1 | 2 |");
        assert_eq!(repair("| a | b |\n|---|---|\n| 1 | 2 |"), "| a | b |\n|---|---|\n| 1 | 2 |");
        assert_eq!(repair("\\| a \\| b \\|\n\\|---\\|---\\|\n\\| 1 \\| 2 \\|"), "| a | b |\n|---|---|\n| 1 | 2 |");
        assert!(is_repeated(&"abcdefghij".repeat(9)));
    }
}

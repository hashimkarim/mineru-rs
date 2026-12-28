//! Formulas without their `\label{…}`. Only what holds the formula together is
//! read: groups, environments, formulas in formulas, and arguments of commands.

use std::collections::HashMap;
use std::sync::LazyLock;

use crate::{MAX_DEPTH, Result, Unsupported};

static ARGUMENTS: LazyLock<HashMap<&str, &str>> = LazyLock::new(|| {
    include_str!("data/arguments.txt")
        .lines()
        .filter(|line| !line.starts_with('#'))
        .filter_map(|l| l.split_once(' '))
        .collect()
});

pub fn without(latex: &str) -> Result<String> {
    let mut reader = Reader { text: latex, at: 0, depth: 0 };
    let mut parts = reader.parts(None)?;
    if let [Part { kind: Kind::Environment(inner), .. }] = parts.as_mut_slice() {
        parts = std::mem::take(inner);
    }
    let (Some(first), Some(last)) = (parts.first(), parts.last()) else { return Err(Unsupported) };
    let mut body = String::new();
    for part in &parts {
        match part.kind {
            Kind::Label { is_plain: true } => body.push(' '),
            Kind::Label { is_plain: false } => return Err(Unsupported),
            _ => body += &latex[part.start..part.end],
        }
    }
    if pyext::strip(&body).is_empty() {
        return Err(Unsupported);
    }
    Ok([&latex[..first.start], &body, &latex[last.end..]].concat())
}

struct Part {
    start: usize,
    end: usize,
    kind: Kind,
}

enum Kind {
    Text,
    /// `~`, `&` and characters that stand for others.
    Special,
    Group {
        is_plain: bool,
    },
    Environment(Vec<Part>),
    Label {
        is_plain: bool,
    },
    Other,
}

/// What closes the parts that are read.
#[derive(Clone, Copy, PartialEq)]
enum End<'a> {
    Brace,
    Bracket,
    Environment(&'a str),
    Math(&'static str),
}

struct Reader<'a> {
    text: &'a str,
    at: usize,
    depth: usize,
}

impl<'a> Reader<'a> {
    fn rest(&self) -> &'a str {
        &self.text[self.at..]
    }

    fn skip_space(&mut self) {
        self.at = self.text.len() - pyext::lstrip(self.rest()).len();
    }

    fn take(&mut self, start: &str) -> bool {
        let is_there = self.rest().starts_with(start);
        if is_there {
            self.at += start.len();
        }
        is_there
    }

    /// The name of the command that starts here.
    fn command(&self) -> Option<&'a str> {
        let name = self.rest().strip_prefix('\\')?;
        let letters = name.find(|c: char| !c.is_alphabetic()).unwrap_or(name.len());
        let length = if letters == 0 { name.chars().next()?.len_utf8() } else { letters };
        Some(&name[..length])
    }

    fn parts(&mut self, end: Option<End>) -> Result<Vec<Part>> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Unsupported);
        }
        let mut parts: Vec<Part> = Vec::new();
        loop {
            let start = self.at;
            let Some(first) = self.rest().chars().next() else {
                self.depth -= 1;
                return if end.is_none() { Ok(parts) } else { Err(Unsupported) };
            };
            let kind = if first == '\\' {
                match self.command().ok_or(Unsupported)? {
                    "end" => {
                        let name = self.environment("end")?;
                        if end != Some(End::Environment(name)) {
                            return Err(Unsupported);
                        }
                        break;
                    }
                    "begin" => {
                        let name = self.environment("begin")?;
                        self.arguments(name)?;
                        Kind::Environment(self.parts(Some(End::Environment(name)))?)
                    }
                    math @ ("(" | "[") => {
                        self.at += 2;
                        self.parts(Some(End::Math(if math == "(" { r"\)" } else { r"\]" })))?;
                        Kind::Other
                    }
                    ")" | "]" => {
                        if !matches!(end, Some(End::Math(close)) if self.take(close)) {
                            return Err(Unsupported);
                        }
                        break;
                    }
                    name => {
                        self.at += 1 + name.len();
                        if name == "label" {
                            Kind::Label { is_plain: matches!(self.argument()?, Kind::Group { is_plain: true }) }
                        } else {
                            self.arguments(&self.text[start..start + 1 + name.len()])?;
                            Kind::Other
                        }
                    }
                }
            } else if first == '%' {
                self.skip_comment();
                Kind::Other
            } else if first == '{' {
                self.group()?
            } else if first == '}' {
                if end != Some(End::Brace) {
                    return Err(Unsupported);
                }
                self.at += 1;
                break;
            } else if end == Some(End::Bracket) && matches!(first, '[' | ']') {
                self.at += 1;
                if first == ']' {
                    break;
                }
                self.parts(Some(End::Bracket))?;
                Kind::Other
            } else if first == '$' {
                let is_double = self.rest().starts_with("$$") && end != Some(End::Math("$"));
                let sign = if is_double { "$$" } else { "$" };
                self.at += sign.len();
                if end == Some(End::Math(sign)) {
                    break;
                }
                self.parts(Some(End::Math(sign)))?;
                Kind::Other
            } else if let Some(special) = self.special() {
                self.at += special.len();
                Kind::Special
            } else {
                self.at += first.len_utf8();
                match parts.last_mut() {
                    Some(last) if matches!(last.kind, Kind::Text) => {
                        last.end = self.at;
                        continue;
                    }
                    _ => Kind::Text,
                }
            };
            parts.push(Part { start, end: self.at, kind });
        }
        self.depth -= 1;
        Ok(parts)
    }

    fn special(&self) -> Option<&'static str> {
        ["&", "~", "``", "''", "---", "--", "!`", "?`"].into_iter().find(|special| self.rest().starts_with(special))
    }

    fn skip_comment(&mut self) {
        let rest = self.rest();
        self.at += rest.find(['\n', '\r']).map_or(rest.len(), |end| {
            let after = &rest[end + 1..];
            // An empty line after it is not part of the comment.
            if after.starts_with(['\n', '\r']) { end } else { rest.len() - pyext::lstrip(after).len() }
        });
    }

    fn group(&mut self) -> Result<Kind> {
        self.at += 1;
        let parts = self.parts(Some(End::Brace))?;
        Ok(Kind::Group { is_plain: parts.iter().all(|part| matches!(part.kind, Kind::Text)) })
    }

    /// Reads the name in `\begin{…}` or `\end{…}`.
    fn environment(&mut self, command: &str) -> Result<&'a str> {
        let rest = &self.rest()[1 + command.len()..];
        let found = pyext::re!(r"^\s*\{([\w* ._-]+)\}").captures(rest).ok_or(Unsupported)?;
        let name = found.get(1).ok_or(Unsupported)?.range();
        self.at += 1 + command.len() + name.end + 1;
        Ok(&rest[name])
    }

    /// Reads the arguments that a command (`\name`) or an environment has.
    fn arguments(&mut self, name: &str) -> Result<()> {
        for kind in ARGUMENTS.get(name).copied().unwrap_or_default().chars() {
            let before = self.at;
            match kind {
                '{' => {
                    self.argument()?;
                }
                _ => {
                    self.skip_space();
                    let sign = if kind == '*' { "*" } else { "[" };
                    if !self.take(sign) {
                        self.at = before;
                    } else if kind == '[' {
                        self.parts(Some(End::Bracket))?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Reads an argument that has to be there.
    fn argument(&mut self) -> Result<Kind> {
        loop {
            self.skip_space();
            let first = self.rest().chars().next().ok_or(Unsupported)?;
            match first {
                '%' => self.skip_comment(),
                '{' => return self.group(),
                // The argument is empty, and the bracket stays.
                '}' => return Ok(Kind::Other),
                '\\' => {
                    let name = self.command().ok_or(Unsupported)?;
                    self.at += 1 + name.len();
                    return if name == "end" { Err(Unsupported) } else { Ok(Kind::Other) };
                }
                _ => {
                    self.at += self.special().map_or(first.len_utf8(), str::len);
                    return Ok(Kind::Other);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn labels() {
        let without = |latex| super::without(latex).unwrap_or_default();
        assert_eq!(without(r"a\label{eq:1} = b"), "a  = b");
        assert_eq!(without(r"\begin{align}\label {x}a&b\end{align}"), r"\begin{align} a&b\end{align}");
        for wrong in [r"\label{a~b}c", r"\label{a}", r"{x\label{a}", r"\label x", r"\frac{a}}\label{a}"] {
            assert_eq!(without(wrong), "", "{wrong}");
        }
    }
}

//! The pieces of a line of text: the port of `latex/inline.py`.

use std::collections::HashSet;

use blocks::span::{Span, Styles};
use sha2::{Digest, Sha256};

/// The places that links can lead to.
pub struct Targets {
    names: HashSet<String>,
    /// Those that stand in the text already.
    written: HashSet<String>,
}

impl Targets {
    pub fn new(names: Vec<&str>) -> Self {
        Self { names: names.into_iter().map(str::to_string).collect(), written: HashSet::new() }
    }

    /// The name for LaTeX of a place that is in the document.
    pub fn get(&self, name: &str) -> Option<String> {
        let name = pyext::strip(name);
        if !self.names.contains(name) {
            return None;
        }
        let digest: String = Sha256::digest(name)[..12].iter().map(|byte| format!("{byte:02x}")).collect();
        Some(format!("docvortex-{digest}"))
    }

    /// The same, but only the first time.
    pub fn claim(&mut self, name: &str) -> Option<String> {
        self.get(name).filter(|target| self.written.insert(target.clone()))
    }
}

fn is_control(c: char) -> bool {
    matches!(c, '\0'..='\x08' | '\x0b' | '\x0c' | '\x0e'..='\x1f' | '\x7f')
}

pub fn escape(text: &str, keeps_lines: bool) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    for c in text.replace("\r\n", "\n").chars() {
        match c {
            '\n' | '\r' => out += if keeps_lines { "\\DocVortexLineBreak{}" } else { " " },
            '\\' => out += "\\textbackslash{}",
            '~' => out += "\\textasciitilde{}",
            '^' => out += "\\textasciicircum{}",
            '{' | '}' | '$' | '&' | '#' | '_' | '%' => out.extend(['\\', c]),
            c if is_control(c) => out.push('\u{fffd}'),
            c => out.push(c),
        }
    }
    out
}

pub fn escape_url(url: &str) -> String {
    let mut out = String::with_capacity(url.len());
    for c in url.chars() {
        match c {
            '\\' => out.push('/'),
            '~' => out += "\\string~",
            '^' => out += "\\string^",
            '{' | '}' | '$' | '&' | '#' | '_' | '%' => out.extend(['\\', c]),
            c if is_control(c) || matches!(c, '\r' | '\n') => {}
            c => out.push(c),
        }
    }
    out
}

pub fn render(spans: &[Span], targets: &Targets) -> String {
    let one = |span: &Span| match span {
        Span::Text { content, styles } => styled(escape(content, true), *styles),
        Span::Equation { content } => format!("\\({content}\\)"),
        Span::Code { content } => {
            format!("\\texttt{{{}}}", escape(&content.replace('\t', "    "), true).replace(' ', "\\ "))
        }
        Span::Link { url, content } => {
            let label = render(content, targets);
            match url.strip_prefix('#') {
                Some(name) => match targets.get(name) {
                    Some(target) => format!("\\hyperlink{{{target}}}{{{label}}}"),
                    None => label,
                },
                None => format!("\\href{{{}}}{{{label}}}", escape_url(url)),
            }
        }
    };
    spans.iter().map(one).collect()
}

fn styled(mut text: String, styles: Styles) -> String {
    let commands = [
        (Styles::SUBSCRIPT, "\\textsubscript"),
        (Styles::SUPERSCRIPT, "\\textsuperscript"),
        (Styles::STRIKETHROUGH, "\\sout"),
        (Styles::EMPHASIS, "\\CJKunderdot[format=\\normalcolor]"),
        (Styles::UNDERLINE, "\\uline"),
        (Styles::ITALIC, "\\textit"),
        (Styles::BOLD, "\\textbf"),
    ];
    for (_, command) in commands.into_iter().filter(|(style, _)| styles.has(*style)) {
        text = format!("{command}{{{text}}}");
    }
    text
}

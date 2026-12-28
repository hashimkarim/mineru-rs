//! Paragraphs and what stands in them: the port of `docx/inline.py`.

use std::collections::{HashMap, HashSet};

use blocks::span::{Span, Styles};
use pyext::re;
use sha1::{Digest, Sha1};

use super::package::Package;
use super::{clean, escape, escape_text};

const FORMULA: &str = "555555";
const LINK: &str = "0563C1";
const TYPEWRITER: &str = "<w:rFonts w:ascii=\"Courier New\" w:hAnsi=\"Courier New\"/>";

/// The names of the places that links in the document lead to.
#[derive(Default)]
pub struct Bookmarks {
    names: HashMap<String, String>,
    written: HashSet<String>,
}

impl Bookmarks {
    pub fn new(anchors: &[&str]) -> Self {
        let mut names: HashMap<String, String> = HashMap::new();
        let mut used = HashSet::new();
        for anchor in anchors.iter().map(|anchor| pyext::strip(anchor)).filter(|anchor| !anchor.is_empty()) {
            if names.contains_key(anchor) {
                continue;
            }
            let mut base = re!(r"[^A-Za-z0-9_]+").sub("_", anchor).trim_matches('_').to_string();
            if !base.starts_with(|c: char| c.is_ascii_alphabetic()) {
                base.insert_str(0, "b_");
            }
            // At most 40 letters. The names are ASCII.
            let start = |length: usize| &base[..base.len().min(length)];
            let digest = || Sha1::digest(anchor)[..4].iter().map(|byte| format!("{byte:02x}")).collect::<String>();
            let first = std::iter::once_with(|| start(40).to_string());
            let second = std::iter::once_with(|| format!("{}_{}", start(31), digest()));
            let more = (1..).map(|number| format!("_{number}")).map(|end| format!("{}{end}", start(40 - end.len())));
            let name = first.chain(second).chain(more).find(|name| !used.contains(name)).expect("there are more names");
            used.insert(name.clone());
            names.insert(anchor.into(), name);
        }
        Self { names, written: HashSet::new() }
    }

    fn get(&self, anchor: &str) -> Option<&str> {
        self.names.get(pyext::strip(anchor)).map(String::as_str)
    }

    /// The marks before and after a place, the first time that it is there.
    fn claim(&mut self, anchor: &str) -> Option<(String, String)> {
        let name = self.names.get(anchor)?;
        let number = self.written.len();
        self.written.insert(anchor.into()).then(|| {
            let start = format!("<w:bookmarkStart w:id=\"{number}\" w:name=\"{name}\"/>");
            (start, format!("<w:bookmarkEnd w:id=\"{number}\"/>"))
        })
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Look {
    Plain,
    Link,
    Code,
    CodeInLink,
    /// The LaTeX of a formula that Word cannot show.
    Formula,
}

/// The text of a run. Tabs and new lines are elements of their own.
fn text(content: &str, out: &mut String) {
    let mut rest = content;
    while !rest.is_empty() {
        let end = rest.find(['\t', '\n', '\r']).unwrap_or(rest.len());
        let part = &rest[..end];
        if !part.is_empty() {
            let is_padded = pyext::strip(part).len() < part.len();
            *out += if is_padded { "<w:t xml:space=\"preserve\">" } else { "<w:t>" };
            *out += &escape_text(part);
            *out += "</w:t>";
        }
        let Some(mark) = rest[end..].chars().next() else { break };
        *out += if mark == '\t' { "<w:tab/>" } else { "<w:br/>" };
        rest = &rest[end + 1..];
    }
}

/// Word shows no line at spaces at the ends of underlined text.
fn with_hard_spaces(content: &str, styles: Styles) -> String {
    let lines = [Styles::UNDERLINE, Styles::STRIKETHROUGH, Styles::EMPHASIS];
    if !lines.iter().any(|line| styles.has(*line)) {
        return content.into();
    }
    let core = content.trim_matches(' ');
    let start = content.len() - content.trim_start_matches(' ').len();
    let end = content.len() - start - core.len();
    ["\u{a0}".repeat(start), core.into(), "\u{a0}".repeat(end)].concat()
}

fn run(content: &str, styles: Styles, look: Look) -> String {
    let is_link = matches!(look, Look::Link | Look::CodeInLink);
    let is_code = matches!(look, Look::Code | Look::CodeInLink | Look::Formula);
    let mut out = String::from("<w:r><w:rPr>");
    if is_code {
        out += TYPEWRITER;
    }
    for (style, name) in [(Styles::BOLD, "b"), (Styles::ITALIC, "i"), (Styles::STRIKETHROUGH, "strike")] {
        out += &format!("<w:{name}{}/>", if styles.has(style) { "" } else { " w:val=\"0\"" });
    }
    if is_link || look == Look::Formula {
        out += &format!("<w:color w:val=\"{}\"/>", if is_link { LINK } else { FORMULA });
    }
    if is_code {
        out += "<w:sz w:val=\"18\"/>";
    }
    let is_underlined = is_link || styles.has(Styles::UNDERLINE);
    out += &format!("<w:u w:val=\"{}\"/>", if is_underlined { "single" } else { "none" });
    if styles.has(Styles::SUPERSCRIPT) {
        out += "<w:vertAlign w:val=\"superscript\"/>";
    } else if styles.has(Styles::SUBSCRIPT) {
        out += "<w:vertAlign w:val=\"subscript\"/>";
    }
    if styles.has(Styles::EMPHASIS) {
        out += "<w:em w:val=\"underDot\"/>";
    }
    out += "</w:rPr>";
    text(&with_hard_spaces(&clean(content), styles), &mut out);
    out + "</w:r>"
}

#[derive(Clone, Copy)]
pub struct Indent {
    pub left: i64,
    pub hanging: Option<i64>,
}

#[derive(Clone)]
pub struct Paragraph {
    /// Of the paragraph; empty for the usual one.
    pub style: &'static str,
    /// Where text is centred and where it ends.
    pub tabs: Option<(i64, i64)>,
    pub is_cell: bool,
    pub is_formula: bool,
    pub indent: Option<Indent>,
    pub is_centered: bool,
    pub content: String,
}

impl Paragraph {
    pub fn new(style: &'static str) -> Self {
        Self {
            style,
            tabs: None,
            is_cell: false,
            is_formula: false,
            indent: None,
            is_centered: false,
            content: String::new(),
        }
    }

    pub fn cell() -> Self {
        Self { is_cell: true, ..Self::new("") }
    }

    /// Text that looks as the paragraph does.
    pub fn plain(&mut self, content: &str) {
        if content.is_empty() {
            self.content += "<w:r/>";
            return;
        }
        self.content += "<w:r>";
        text(&clean(content), &mut self.content);
        self.content += "</w:r>";
    }

    /// Puts what is there between the marks of a place.
    pub fn mark(&mut self, bookmarks: &mut Bookmarks, anchor: &str) {
        if let Some((start, end)) = bookmarks.claim(anchor) {
            self.content.insert_str(0, &start);
            self.content += &end;
        }
    }

    pub fn spans(&mut self, spans: &[Span], bookmarks: &Bookmarks, package: &mut Package) {
        for span in spans {
            let Span::Link { url, content } = span else {
                self.piece(span, false);
                continue;
            };
            let start = match url.strip_prefix('#') {
                _ if url.is_empty() || url == "." => None,
                Some(anchor) => bookmarks.get(anchor).map(internal),
                None => Some(format!("<w:hyperlink r:id=\"{}\">", package.link(&clean(url)))),
            };
            self.link(start, content);
        }
    }

    /// A line of contents that leads to its place.
    pub fn entry(&mut self, spans: &[Span], anchor: Option<&str>, bookmarks: &Bookmarks, package: &mut Package) {
        let Some(name) = anchor.and_then(|anchor| bookmarks.get(anchor)) else {
            return self.spans(spans, bookmarks, package);
        };
        self.content += &internal(name);
        for span in spans {
            match span {
                Span::Link { content, .. } => content.iter().for_each(|span| self.piece(span, true)),
                _ => self.piece(span, true),
            }
        }
        self.content += "</w:hyperlink>";
    }

    fn link(&mut self, start: Option<String>, spans: &[Span]) {
        let is_link = start.is_some();
        self.content += start.as_deref().unwrap_or_default();
        spans.iter().for_each(|span| self.piece(span, is_link));
        self.content += if is_link { "</w:hyperlink>" } else { "" };
    }

    fn piece(&mut self, span: &Span, in_link: bool) {
        let usual = if in_link { Look::Link } else { Look::Plain };
        let written = match span {
            Span::Text { content, styles } => run(content, *styles, usual),
            Span::Code { content } => run(content, Styles::NONE, if in_link { Look::CodeInLink } else { Look::Code }),
            Span::Equation { content } => {
                let script = re!(r"^\s*([\^_])\s*\{([^{}\\]+)\}\s*\Z").captures(content);
                if let Some(script) = script {
                    let style = if &script[1] == "^" { Styles::SUPERSCRIPT } else { Styles::SUBSCRIPT };
                    run(&script[2], style, usual)
                } else if in_link {
                    run(content, Styles::NONE, usual)
                } else {
                    let math = texmath::omml(content, false);
                    math.map_or_else(|_| run(content, Styles::NONE, Look::Formula), |math| math.to_string())
                }
            }
            // Links do not stand in links.
            Span::Link { .. } => String::new(),
        };
        self.content += &written;
    }

    pub fn write(&self, out: &mut String) {
        let mut look = String::new();
        if !self.style.is_empty() {
            look += &format!("<w:pStyle w:val=\"{}\"/>", self.style);
        }
        if let Some((center, right)) = self.tabs {
            look += &format!(
                "<w:tabs><w:tab w:pos=\"{center}\" w:val=\"center\"/><w:tab w:pos=\"{right}\" w:val=\"right\"/></w:tabs>"
            );
        }
        if self.is_formula {
            look += "<w:spacing w:before=\"80\" w:after=\"100\"/>";
        } else if self.is_cell {
            look += "<w:spacing w:after=\"0\" w:line=\"240\" w:lineRule=\"auto\"/>";
        }
        if let Some(Indent { left, hanging }) = self.indent {
            look += &format!("<w:ind w:left=\"{left}\"");
            look += &hanging.map(|hanging| format!(" w:hanging=\"{hanging}\"")).unwrap_or_default();
            look += "/>";
        }
        if self.is_centered {
            look += "<w:jc w:val=\"center\"/>";
        }
        *out += "<w:p>";
        *out += &if look.is_empty() { "<w:pPr/>".into() } else { format!("<w:pPr>{look}</w:pPr>") };
        *out += &self.content;
        *out += "</w:p>";
    }
}

fn internal(name: &str) -> String {
    format!("<w:hyperlink w:anchor=\"{}\" w:history=\"1\">", escape(name))
}

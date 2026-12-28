//! The text of paragraphs with its look and links: the port of `run_text.py`,
//! `styles.py` and the first half of `fields.py`.

use blocks::span::{self, Span, Styles as Look};
use xml::tree::Node;

use super::styles::{Kind, LOOKS, Style, flags};
use super::{File, R, W, wrong};
use crate::rich::{self, Segment, VISIBLE, is_blank};
use crate::{Result, symbols};

/// What stands directly in a paragraph, or in something that does not show.
#[derive(Clone, Copy)]
pub enum Inline<'a> {
    Run(Node<'a>),
    Link(Node<'a>),
}

/// The character of `w:sym`.
pub fn symbol(node: Node) -> Option<char> {
    let code = pyext::strip(node.attr_ns(W, "char").unwrap_or_default());
    let code = code.strip_prefix("0x").or(code.strip_prefix("0X")).unwrap_or(code);
    let code = u32::from_str_radix(code, 16).ok()?;
    symbols::decode(node.attr_ns(W, "font").unwrap_or_default(), code, false)
}

/// Whether a break stands for the end of a line.
pub fn is_line_break(node: Node) -> bool {
    matches!(node.attr_ns(W, "type"), None | Some("textWrapping"))
}

pub fn run_text(run: Node) -> String {
    let mut out = String::new();
    for node in run.elements().filter(|node| node.ns() == W) {
        match node.name() {
            "t" => out += node.text(),
            "tab" | "ptab" => out.push('\t'),
            "cr" => out.push('\n'),
            "br" if is_line_break(node) => out.push('\n'),
            "noBreakHyphen" => out.push('-'),
            "sym" => out.extend(symbol(node)),
            _ => {}
        }
    }
    out
}

fn runs(link: Node) -> impl Iterator<Item = Node> {
    link.all(W, "r")
}

fn inline_text(inline: &Inline) -> String {
    match inline {
        Inline::Run(run) => run_text(*run),
        Inline::Link(link) => runs(*link).map(run_text).collect(),
    }
}

/// What a paragraph shows, without the containers around it.
pub fn contents<'a>(paragraph: Node<'a>) -> Vec<Inline<'a>> {
    fn collect<'a>(container: Node<'a>, out: &mut Vec<Inline<'a>>) {
        for child in container.elements() {
            match child.name() {
                "r" => out.push(Inline::Run(child)),
                "hyperlink" => out.push(Inline::Link(child)),
                "sdt" => child.child(W, "sdtContent").into_iter().for_each(|inner| collect(inner, out)),
                "bdo" | "customXml" | "dir" | "fldSimple" | "ins" | "moveTo" | "smartTag" => collect(child, out),
                _ => {}
            }
        }
    }
    let mut out = Vec::new();
    collect(paragraph, &mut out);
    out
}

pub fn plain(contents: &[Inline]) -> String {
    contents.iter().map(inline_text).collect()
}

/// How text looks. The kind of line under it only counts for comparing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Format<'a> {
    pub look: Look,
    line: &'a str,
}

const FACE: Look = Look::BOLD.with(Look::ITALIC);

impl Format<'_> {
    fn has(&self, any: Look) -> bool {
        !self.look.and(any).is_empty()
    }
}

fn is_visible(format: Option<Format>) -> bool {
    format.is_some_and(|format| format.has(VISIBLE))
}

/// The look for a text: what does not show on spaces is dropped from them.
fn for_text<'a>(format: Format<'a>, text: &str, keeps_face: bool) -> Option<Format<'a>> {
    if !is_blank(text) {
        return Some(format);
    }
    let mut out = format;
    if out.line == "words" {
        out = Format { look: out.look.without(Look::UNDERLINE), line: "" };
    }
    if !keeps_face {
        out.look = out.look.without(FACE);
    }
    (out.has(VISIBLE) || keeps_face && out.has(FACE)).then_some(out)
}

fn is_hidden(run: Node) -> bool {
    run.child(W, "rPr").is_some_and(|p| p.child(W, "webHidden").or(p.child(W, "vanish")).is_some())
}

/// Text that looks the same and leads to the same place.
#[derive(Clone, Debug, PartialEq)]
pub struct Piece<'a> {
    pub text: String,
    pub format: Option<Format<'a>>,
    pub link: Option<String>,
}

pub fn spans(pieces: &[Piece]) -> Vec<Span> {
    let segment = |piece: &Piece| Segment {
        text: piece.text.clone(),
        styles: piece.format.map_or(Look::NONE, |format| format.look),
        link: piece.link.clone(),
    };
    rich::spans(pieces.iter().map(segment).collect(), false)
}

/// The spans of a paragraph with its formulas between them.
pub fn spans_with(pieces: &[Piece], tokens: &[Token]) -> Vec<Span> {
    let styled = spans(pieces);
    let is_whole = || {
        let text = |token: &Token| if let Token::Text(text) = token { text.clone() } else { String::new() };
        tokens.iter().map(text).collect::<String>() == span::plain(&styled)
    };
    if tokens.is_empty() || !is_whole() {
        return styled;
    }
    let mut out = Vec::new();
    let mut at = 0;
    for token in tokens {
        match token {
            Token::Formula(latex) => span::push_equation(&mut out, latex),
            Token::Text(text) => {
                let end = at + pyext::len(text);
                span::extend(&mut out, span::slice(&styled, at, end));
                at = end;
            }
        }
    }
    span::strip(&out)
}

/// The text of a paragraph that has formulas.
#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Text(String),
    Formula(String),
}

/// Where a field leads to by its instruction, and whether that is a place in
/// the document.
pub fn field_target(instruction: &str) -> Option<(String, bool)> {
    let get = |found: Option<pyext::re::Captures>| found.map(|found| pyext::strip(&found[1]).to_string());
    let address = get(pyext::re!(r#"(?i)\bHYPERLINK\s+"([^"]+)""#).captures(instruction)).unwrap_or_default();
    let place = get(pyext::re!(r#"(?i)\\l\s+"([^"]+)""#).captures(instruction)).unwrap_or_default();
    match (address.is_empty(), place.is_empty()) {
        (true, true) => None,
        (true, false) => Some((format!("#{place}"), true)),
        (false, true) => Some((address, false)),
        (false, false) => Some((format!("{address}#{place}"), false)),
    }
}

/// `str(Path(address))`.
fn as_path(address: &str) -> String {
    let start = match address.len() - address.trim_start_matches('/').len() {
        0 => "",
        2 => "//",
        _ => "/",
    };
    let parts: Vec<&str> = address.split('/').filter(|part| !part.is_empty() && *part != ".").collect();
    let out = format!("{start}{}", parts.join("/"));
    if out.is_empty() { ".".into() } else { out }
}

#[derive(Default)]
struct Field<'a> {
    instruction: String,
    has_result: bool,
    result: Vec<Piece<'a>>,
}

/// A paragraph, or another element read like one, in one of the parts.
#[derive(Clone, Copy)]
pub struct Paragraph<'a> {
    pub file: &'a File<'a>,
    pub part: &'a str,
    pub node: Node<'a>,
}

impl<'a> Paragraph<'a> {
    pub fn text(&self) -> String {
        plain(&contents(self.node))
    }

    /// Where a link leads to, and whether that is a place in the document.
    fn target(&self, link: Node) -> Result<(String, bool)> {
        let address = match link.attr_ns(R, "id").filter(|id| !id.is_empty()) {
            Some(id) => match self.file.address(self.part, id) {
                Some(address) => address,
                None => return wrong(format!("there is no relation {id:?}")),
            },
            None => String::new(),
        };
        let place = link.attr_ns(W, "anchor").unwrap_or_default();
        Ok(match (address.is_empty(), place.is_empty()) {
            (true, true) => (".".into(), false),
            (true, false) => (format!("#{place}"), true),
            (false, true) if address.contains("://") => (address, false),
            (false, true) => (as_path(&address), false),
            (false, false) => {
                let is_place = address.starts_with('#');
                (format!("{address}#{place}"), is_place)
            }
        })
    }

    pub fn format(&self, run: Node<'a>) -> Result<Format<'a>> {
        let own = run.child(W, "rPr");
        let styles = &self.file.styles;
        let mut look = Look::NONE;
        let mut inherited: Option<[Option<&Style>; 2]> = None;
        for (at, flag) in flags(own).into_iter().enumerate() {
            let mut value = flag.get()?;
            if value.is_none() {
                let [of_run, of_paragraph] = match inherited {
                    Some(found) => found,
                    None => {
                        let lower = |text: &Option<String>| text.as_deref().unwrap_or_default().to_lowercase();
                        let is_link = |style: &&Style| {
                            lower(&style.id) == "hyperlink" || lower(&style.name).contains("hyperlink")
                        };
                        let of_run = styles.of(run, "rPr", "rStyle", Kind::Character)?.filter(|style| !is_link(style));
                        *inherited.insert([of_run, styles.of_paragraph(self.node)?])
                    }
                };
                value = match styles.look(of_run, at)? {
                    Some(value) => Some(value),
                    None => styles.look(of_paragraph, at)?,
                };
            }
            if value == Some(true) {
                look = look.with(LOOKS[at]);
            }
        }
        let Some(own) = own else { return Ok(Format { look, line: "" }) };
        if own.child(W, "em").and_then(|em| em.attr_ns(W, "val")).is_some_and(|em| !em.is_empty() && em != "none") {
            look = look.with(Look::EMPHASIS);
        }
        match own.child(W, "vertAlign").map(|node| node.attr_ns(W, "val")) {
            Some(None) => return wrong("text has a wrong height"),
            Some(Some("subscript")) => look = look.with(Look::SUBSCRIPT),
            Some(Some("superscript")) => look = look.with(Look::SUPERSCRIPT),
            _ => {}
        }
        let line = own.child(W, "u").map_or("", |u| u.attr_ns(W, "val").unwrap_or("single"));
        Ok(Format { look, line })
    }

    /// The look of the next text that is not blank, up to a link.
    fn neighbour(&self, mut contents: impl Iterator<Item = Inline<'a>>) -> Result<Option<Format<'a>>> {
        let run = contents.find_map(|inline| match inline {
            Inline::Link(_) => Some(None),
            Inline::Run(run) => (!is_hidden(run) && !is_blank(&run_text(run))).then_some(Some(run)),
        });
        run.flatten().map(|run| self.format(run)).transpose()
    }

    /// Whether spaces keep the look of the text around them.
    fn keeps_face(&self, all: &[Inline<'a>], at: usize, text: &str, format: Format<'a>) -> Result<bool> {
        if text.is_empty() || !is_blank(text) || !format.has(FACE) {
            return Ok(false);
        }
        Ok(self.neighbour(all[..at].iter().rev().copied())? == Some(format)
            || self.neighbour(all[at + 1..].iter().copied())? == Some(format))
    }

    /// All runs with their looks and links, and without the fields around
    /// them.
    fn flatten(&self, all: &[Inline<'a>]) -> Result<Vec<Piece<'a>>> {
        let mut out: Vec<Piece> = Vec::new();
        let mut fields: Vec<Field> = Vec::new();
        let is_index = self.file.styles.index_level(self.node)?.is_some();
        let close = |field: Field<'a>, fields: &mut Vec<Field<'a>>, out: &mut Vec<Piece<'a>>| {
            let mut pieces = field.result;
            if let Some((target, _)) = field_target(&field.instruction).filter(|(_, is_place)| !(*is_place && is_index))
            {
                for piece in &mut pieces {
                    piece.link = piece.link.take().filter(|link| !link.is_empty()).or(Some(target.clone()));
                }
            }
            match fields.last_mut().filter(|field| field.has_result) {
                Some(outer) => outer.result.extend(pieces),
                None => out.extend(pieces),
            }
        };
        for (at, inline) in all.iter().enumerate() {
            let run = match *inline {
                Inline::Run(run) => run,
                Inline::Link(link) => {
                    let (target, is_place) = self.target(link)?;
                    let target = (!(is_place && is_index)).then_some(target);
                    let mut pieces = Vec::new();
                    for run in runs(link).filter(|run| !is_hidden(*run)) {
                        let text = run_text(run);
                        let format = for_text(self.format(run)?, &text, true);
                        if !text.is_empty() || is_visible(format) {
                            pieces.push(Piece { text, format, link: target.clone() });
                        }
                    }
                    match fields.last_mut().filter(|field| field.has_result) {
                        Some(field) => field.result.extend(pieces),
                        None => out.extend(pieces),
                    }
                    continue;
                }
            };
            if let Some(mark) = run.child(W, "fldChar") {
                match mark.attr_ns(W, "fldCharType") {
                    Some("begin") => fields.push(Field::default()),
                    Some("separate") => fields.last_mut().into_iter().for_each(|field| field.has_result = true),
                    Some("end") => {
                        if let Some(field) = fields.pop() {
                            close(field, &mut fields, &mut out);
                        }
                    }
                    _ => {}
                }
                continue;
            }
            if let Some(field) = fields.last_mut().filter(|field| !field.has_result)
                && let Some(part) = run.child(W, "instrText")
            {
                field.instruction += part.text();
                continue;
            }
            let text = run_text(run);
            let format = self.format(run)?;
            let format = for_text(format, &text, self.keeps_face(all, at, &text, format)?);
            let piece = Piece { text, format, link: None };
            match fields.last_mut() {
                None => out.push(piece),
                Some(field) if field.has_result => field.result.push(piece),
                Some(_) => {}
            }
        }
        while let Some(field) = fields.pop() {
            close(field, &mut fields, &mut out);
        }
        Ok(out)
    }

    /// The text in pieces that look the same.
    pub fn pieces(&self) -> Result<Vec<Piece<'a>>> {
        let all = contents(self.node);
        if is_blank(&plain(&all)) {
            let mut shows = false;
            for inline in &all {
                if let Inline::Run(run) = inline
                    && !run_text(*run).is_empty()
                    && is_visible(Some(self.format(*run)?))
                {
                    shows = true;
                    break;
                }
            }
            if !shows {
                return Ok(vec![Piece { text: String::new(), format: None, link: None }]);
            }
        }
        let mut out: Vec<Piece> = Vec::new();
        let mut group = String::new();
        let mut look: Option<Format> = None;
        for Piece { mut text, format, link } in self.flatten(&all)? {
            let has_new_look = format != look;
            let shows = !is_blank(&text) || is_visible(format);
            let has_edge = is_visible(look) || is_visible(format);
            let is_space = !text.is_empty() && is_blank(&text);
            let splits_space = is_space && !group.is_empty() && has_new_look && has_edge;
            if shows && has_new_look || splits_space || link.is_some() {
                if !group.is_empty() && (!is_blank(&group) || has_edge) {
                    out.push(Piece { text: std::mem::take(&mut group), format: look, link: None });
                }
                group.clear();
                if link.is_some() {
                    match out.last_mut() {
                        Some(last) if last.link == link && last.format == format => last.text += &text,
                        _ => out.push(Piece { text: std::mem::take(&mut text), format, link }),
                    }
                    text.clear();
                } else {
                    look = format;
                }
            }
            group += &text;
        }
        if !group.is_empty() && (!is_blank(&group) || is_visible(look)) {
            out.push(Piece { text: group, format: look, link: None });
        }
        Ok(move_spaces(out))
    }
}

/// Takes the spaces at both ends of links out of them.
fn move_spaces(pieces: Vec<Piece>) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut pieces = pieces.into_iter().peekable();
    while let Some(piece) = pieces.next() {
        if piece.link.is_none() {
            out.push(piece);
            continue;
        }
        let mut group = vec![piece];
        while let Some(next) = pieces.next_if(|next| next.link == group[0].link) {
            group.push(next);
        }
        let last = group.len() - 1;
        let looks = [group[0].format, group[last].format];
        let split = |text: &str, at: usize| (text[..at].to_string(), text[at..].to_string());
        let (before, after);
        if last == 0 && is_blank(&group[0].text) {
            before = String::new();
            after = std::mem::take(&mut group[0].text);
        } else {
            let first = &group[0].text;
            (before, group[0].text) = split(first, first.len() - pyext::lstrip(first).len());
            let text = &group[last].text;
            (group[last].text, after) = split(text, pyext::rstrip(text).len());
        }
        if !before.is_empty() && !out.is_empty() {
            out.push(Piece { text: before, format: looks[0], link: None });
        }
        out.extend(group.into_iter().filter(|piece| !piece.text.is_empty()));
        if !after.is_empty() && pieces.peek().is_some() {
            out.push(Piece { text: after, format: looks[1], link: None });
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn targets() {
        assert_eq!(field_target(r#" HYPERLINK "http://a.b" \l "x" "#), Some(("http://a.b#x".into(), false)));
        assert_eq!(field_target(r#"hyperlink \l "_Toc1""#), Some(("#_Toc1".into(), true)));
        assert_eq!(field_target("PAGE"), None);
        assert_eq!(
            (as_path("a//b/./c/"), as_path("mailto:x"), as_path("./")),
            ("a/b/c".into(), "mailto:x".into(), ".".into())
        );
    }

    #[test]
    fn spaces_leave_links() {
        let piece =
            |text: &str, link: Option<&str>| Piece { text: text.into(), format: None, link: link.map(Into::into) };
        let found = move_spaces(vec![piece("a", None), piece(" b ", Some("x")), piece("c", None)]);
        assert_eq!(
            found,
            [piece("a", None), piece(" ", None), piece("b", Some("x")), piece(" ", None), piece("c", None)]
        );
        assert_eq!(move_spaces(vec![piece(" b ", Some("x"))]), [piece("b", Some("x"))]);
    }
}

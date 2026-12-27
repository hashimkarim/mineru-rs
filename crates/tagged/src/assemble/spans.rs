//! The text of elements with its looks, links and formulas.

use std::collections::HashSet;
use std::sync::Arc;

use blocks::span::{self, Span, Styles, plain};
use native::geom;
use native::lines::sanitize;
use native::model::{Char, FORCE_BOLD, ITALIC};
use pdfdoc::links::{self, Allow};
use pyext::re;

use super::{Assembler, Instance, Kept, Rejected};
use crate::lines::ink;
use crate::math::{Math, strip_delimiters};
use crate::page::Object;
use crate::tree::{Child, Decoration, NodeId};

fn styles(c: &Char) -> Styles {
    let mut styles = Styles::NONE;
    if c.font.weight >= 600 || c.font.flags & FORCE_BOLD != 0 {
        styles = styles.with(Styles::BOLD);
    }
    if c.font.flags & ITALIC != 0 {
        styles = styles.with(Styles::ITALIC);
    }
    styles
}

/// Whether links in the text may lead where they do.
fn has_safe_links(spans: &[Span]) -> bool {
    let allow = Allow { ftp: true, relative: true, fragment: true, root_relative: false };
    spans.iter().all(|span| !matches!(span, Span::Link { url, .. } if links::sanitize(url, allow).is_none()))
}

/// Text on several lines as one, with words that a line's end broke whole.
pub fn fold(spans: &[Span]) -> Kept<Vec<Span>> {
    let mut out = Vec::new();
    if let [Span::Text { content, styles }] = spans {
        span::push_text(&mut out, &blocks::text::lines(pyext::split_lines(content)), *styles);
        return Ok(out);
    }
    if !has_safe_links(spans) {
        return Err(Rejected);
    }
    let text = plain(spans);
    let mut at = 0;
    for line in text.split(['\r', '\n']) {
        let start = at + pyext::len(line) - pyext::len(pyext::lstrip(line));
        at += pyext::len(line) + 1;
        let content = pyext::strip(line);
        if content.is_empty() {
            continue;
        }
        let part = span::slice(spans, start, start + pyext::len(content));
        if !out.is_empty() {
            let previous = plain(&out);
            let (kept, separator) = blocks::text::boundary(&previous, content);
            out = span::slice(&out, 0, pyext::len(kept));
            span::push_text(&mut out, separator, Styles::NONE);
        }
        span::extend(&mut out, part);
    }
    Ok(out)
}

/// Whether an object is nothing but a mark that ends the text of the one
/// before it, and has no place in the structure itself.
pub fn is_punctuation_of(before: &Object, object: &Object) -> bool {
    let Some(bbox) = object.bbox else { return false };
    if object.is_artifact
        || !object.marks.is_empty()
        || before.is_artifact
        || before.stream != object.stream
        || before.occurrence != object.occurrence
    {
        return false;
    }
    let mut shown = object.chars.iter().filter(|c| c.has_text());
    let (Some(right), None) = (shown.next(), shown.next()) else { return false };
    let Some(left) = before.chars.iter().rev().find(|c| c.has_text()) else { return false };
    let (Some(from), Some(to)) = (left.origin, right.origin) else { return false };
    if !matches!(&*right.text, "." | "," | ";" | ":") || left.rotation != 0.0 || right.rotation != 0.0 {
        return false;
    }
    let edge = ink(left);
    let em = geom::height(&edge).max(left.font.size);
    let height = geom::height(&bbox);
    let gap = bbox[0] - edge[2];
    0.0 < height && height <= 1.25 * em && -0.1 * em <= gap && gap <= 0.4 * em && (from[1] - to[1]).abs() <= 0.15 * em
}

impl Assembler<'_> {
    /// The LaTeX of a formula, if the file has it.
    pub(super) fn formula(&mut self, id: NodeId) -> Kept<Option<String>> {
        if let Some(latex) = self.formulas.get(&id) {
            return Ok(latex.clone());
        }
        let latex = self.read_formula(id)?;
        self.formulas.insert(id, latex.clone());
        Ok(latex)
    }

    fn read_formula(&mut self, id: NodeId) -> Kept<Option<String>> {
        let node = self.node(id);
        for data in &node.mathml {
            let Ok(root) = xml::parse(data) else { continue };
            let root = Math::from_xml(&root);
            let mut pending = vec![&root];
            while let Some(element) = pending.pop() {
                if element.name == "math"
                    && element.is_known()
                    && let Some(latex) = element.latex()
                {
                    return Ok(Some(strip_delimiters(&latex).to_string()).filter(|latex| !latex.is_empty()));
                }
                if root.name != "math" {
                    pending.extend(element.children.iter().rev());
                }
            }
        }
        let Some(child) = node.child_nodes().find(|child| self.node(*child).role == "math") else { return Ok(None) };
        let latex = self.math(child)?.latex();
        Ok(latex.map(|latex| strip_delimiters(&latex).to_string()))
    }

    /// MathML whose elements are elements of the structure.
    fn math(&mut self, id: NodeId) -> Kept<Math> {
        let node = self.node(id);
        let text = match &node.actual_text {
            Some(text) => text.clone(),
            None if matches!(&*node.role, "mi" | "mn" | "mo" | "mtext") => {
                let objects = self.objects(id)?;
                let spans = self.spans_of(&objects, Some(&mut HashSet::new()));
                pyext::strip(&plain(&spans)).to_string()
            }
            None => String::new(),
        };
        let children = node.child_nodes().map(|child| self.math(child)).collect::<Kept<_>>()?;
        Ok(Math { name: node.role.clone(), attributes: Vec::new(), text, children })
    }

    /// The text that stands for an object with others: whole for the first of
    /// them, and empty for the rest.
    fn replacement<'o>(&mut self, object: &'o Object, groups: Option<&mut HashSet<Instance>>) -> Option<&'o str> {
        let mark = object.marks.iter().find(|mark| mark.actual_text.is_some())?;
        let is_new = match groups {
            Some(groups) => groups.insert(mark.instance.clone()),
            None => {
                self.pending.replaced.insert(object.index);
                let is_known = self.groups.contains(&mark.instance);
                self.pending.groups.insert(mark.instance.clone()) && !is_known
            }
        };
        if is_new { mark.actual_text.as_deref() } else { Some("") }
    }

    /// The text of objects in the order of the page. `groups` keeps apart
    /// which replacements were used, for text that is read twice.
    pub(super) fn spans_of(
        &mut self,
        objects: &[Arc<Object>],
        mut groups: Option<&mut HashSet<Instance>>,
    ) -> Vec<Span> {
        let mut out = Vec::new();
        for object in objects {
            if let Some(text) = self.replacement(object, groups.as_deref_mut()) {
                let look = object.chars.first().map(|c| styles(c)).unwrap_or_default();
                span::push_text(&mut out, text, look);
                let is_space = |c: &&Arc<Char>| c.is_generated && !c.has_text();
                let count = object.chars.iter().rev().take_while(is_space).count();
                let spaces = object.chars[object.chars.len() - count..].iter();
                let spaces: String =
                    spaces.filter(|c| !self.skipped.contains(&c.index)).map(|c| c.text.as_str()).collect();
                span::push_text(&mut out, &spaces, look);
                continue;
            }
            for c in object.chars.iter().filter(|c| !self.skipped.contains(&c.index) && c.text != "\0") {
                span::push_text(&mut out, &c.text.replace("\r\n", "\n").replace('\r', "\n"), styles(c));
            }
        }
        for span in &mut out {
            if let Span::Text { content, .. } = span {
                *content = sanitize(content, true);
            }
        }
        out.retain(|span| !matches!(span, Span::Text { content, .. } if content.is_empty()));
        out
    }

    /// The text of an element, all in one.
    pub(super) fn spans(&mut self, id: NodeId) -> Kept<Vec<Span>> {
        let node = self.node(id);
        let objects = self.objects(id)?;
        if node.role == "Formula"
            && let Some(content) = self.formula(id)?.filter(|latex| !latex.is_empty())
        {
            return Ok(vec![Span::Equation { content }]);
        }
        let mut out = Vec::new();
        match &node.actual_text {
            Some(text) if !objects.is_empty() => span::push_text(&mut out, text, Styles::NONE),
            _ => {
                for child in &node.children {
                    let found = match child {
                        Child::Node(child) => self.spans(*child)?,
                        child => match self.content(child) {
                            Some(objects) => self.spans_of(&objects, None),
                            None => continue,
                        },
                    };
                    span::extend(&mut out, found);
                }
            }
        }
        if node.role == "Link" {
            let target = |child: &Child| match child {
                Child::Object { id: Some(id), .. } => self.page.annotations.get(id)?.1.clone(),
                _ => None,
            };
            let target = node.children.iter().find_map(target).unwrap_or_default();
            let mut linked = Vec::new();
            span::push_link(&mut linked, out, &target);
            return Ok(linked);
        }
        if out.is_empty() && node.role == "Formula" && !objects.is_empty() {
            let texts = [&node.actual_text, &node.alt];
            let text = texts.into_iter().flatten().find(|text| !text.is_empty());
            span::push_text(&mut out, text.map_or("", |text| text), Styles::NONE);
            return Ok(out);
        }
        let mut look = match &*node.role {
            "Strong" => Styles::BOLD,
            "Em" => Styles::ITALIC,
            _ => Styles::NONE,
        };
        look = match node.attributes.decoration {
            Some(Decoration::Underline) => look.with(Styles::UNDERLINE),
            Some(Decoration::LineThrough) => look.with(Styles::STRIKETHROUGH),
            _ => look,
        };
        look = match node.attributes.baseline_shift {
            Some(shift) if shift > 0.0 => look.with(Styles::SUPERSCRIPT),
            Some(_) => look.with(Styles::SUBSCRIPT),
            None => look,
        };
        for span in &mut out {
            if let Span::Text { styles, .. } = span {
                *styles = styles.with(look);
            }
        }
        Ok(out)
    }
}

/// Text in the cells of a table.
pub fn html(spans: &[Span]) -> String {
    let mut out = String::new();
    for span in spans {
        match span {
            Span::Link { url, content } => {
                out += &format!(r#"<a href="{}">{}</a>"#, pyext::html_escape(url), html(content));
            }
            Span::Equation { content } => out += &format!("<eq>{}</eq>", pyext::html_escape(content)),
            Span::Code { content } => out += &pyext::html_escape(content),
            Span::Text { content, styles } => {
                let mut text = pyext::html_escape(content).to_string();
                let tags = [
                    (Styles::BOLD, "b"),
                    (Styles::ITALIC, "i"),
                    (Styles::SUPERSCRIPT, "sup"),
                    (Styles::SUBSCRIPT, "sub"),
                ];
                for (_, tag) in tags.into_iter().filter(|(style, _)| styles.has(*style)) {
                    text = format!("<{tag}>{text}</{tag}>");
                }
                out += &text;
            }
        }
    }
    out
}

/// The one or two digits of each small raised number beside larger text,
/// with their place among the characters that have ink.
pub fn raised_numbers(members: &[Arc<Object>]) -> Vec<(usize, String)> {
    let is_placed = |c: &&Arc<Char>| c.has_text() && c.origin.is_some() && c.loose.is_some();
    let chars: Vec<&Arc<Char>> = members.iter().flat_map(|object| &object.chars).filter(is_placed).collect();
    let origin = |c: &Char| c.origin.map_or(0.0, |o| o[1]);
    let loose = |c: &Char| c.loose.unwrap_or(c.bbox);
    let mut out = Vec::new();
    let mut at = 0;
    while at < chars.len() {
        let start = at;
        at += 1;
        if !re!(r"^[0-9]\z").is_match(&chars[start].text) {
            continue;
        }
        let mut bbox = loose(chars[start]);
        let y = origin(chars[start]);
        while let Some(next) = chars.get(at) {
            let height = geom::height(&bbox);
            let is_digit = !next.text.is_empty() && next.text.bytes().all(|b| b.is_ascii_digit());
            if !is_digit || (origin(next) - y).abs() > 0.1 * height || (loose(next)[0] - bbox[2]).abs() > 0.4 * height {
                break;
            }
            bbox = geom::union(&bbox, &loose(next));
            at += 1;
        }
        if chars[start].text == "0" || at - start > 2 {
            continue;
        }
        let beside = chars[start.saturating_sub(1)..start].iter().chain(chars.get(at));
        let is_raised = |peer: &&&Arc<Char>| {
            let other = loose(peer);
            let em = geom::height(&other);
            let gap = (other[0] - bbox[2]).max(bbox[0] - other[2]).max(0.0);
            let (height, rise) = (geom::height(&bbox), origin(peer) - y);
            0.0 < height && height <= 0.82 * em && 0.2 * em <= rise && rise <= 0.7 * em && gap <= em
        };
        if beside.into_iter().any(|peer| is_raised(&peer)) {
            out.push((start, chars[start..at].iter().map(|c| c.text.as_str()).collect()));
        }
    }
    out
}

//! From a document to HTML.

use crate::document::{Document, Image, Link, Look, Node, NoteKind, Style};
use crate::html::{self, Html, Tag, collapsible, element};
use crate::style_map::{Kind, StyleMap, Subject};
use crate::{Images, Result, Source};

struct Converter<'a> {
    document: &'a Document,
    styles: &'a StyleMap,
    source: &'a dyn Source,
    images: Images<'a>,
    /// The notes referred to so far.
    notes: Vec<(NoteKind, &'a str)>,
    /// The labels and places of the comments referred to so far.
    comments: Vec<(String, usize)>,
}

/// Converts a document, or only one node of it without the notes.
pub fn to_html(
    document: &Document,
    only: Option<&Node>,
    styles: &StyleMap,
    source: &dyn Source,
    images: Images,
) -> Result<String> {
    let mut converter = Converter { document, styles, source, images, notes: Vec::new(), comments: Vec::new() };
    let nodes = match only {
        Some(node) => converter.node(node, false)?,
        None => converter.document()?,
    };
    let mut out = String::new();
    html::write(&html::collapse(html::strip_empty(nodes)), &mut out);
    Ok(out)
}

/// Wraps nodes in the elements of a path, the first outermost.
fn wrap(nodes: Vec<Html>, path: &[Tag]) -> Vec<Html> {
    path.iter().rev().fold(nodes, |nodes, tag| vec![Html::Element(tag.clone(), nodes)])
}

fn simple(name: &str) -> Vec<Tag> {
    vec![Tag { names: vec![name.to_string()], is_collapsible: true, ..Tag::default() }]
}

fn fresh(name: &str) -> Vec<Tag> {
    vec![Tag { names: vec![name.to_string()], ..Tag::default() }]
}

/// The link from the end of a note or comment back to its place in the text.
fn back(id: String) -> Html {
    let link = element("a", &[("href", format!("#{id}"))], vec![Html::Text("↑".into())]);
    collapsible("p", &[], vec![Html::Text(" ".into()), link])
}

impl<'a> Converter<'a> {
    fn document(&mut self) -> Result<Vec<Html>> {
        let document = self.document;
        let mut nodes = self.all(&document.children, false)?;
        let mut notes = Vec::new();
        for (kind, id) in self.notes.clone() {
            let found = document.notes.iter().rev().find(|n| n.kind == kind && n.id == id);
            let note = found.ok_or_else(|| format!("({}, {})", pyext::str_repr(kind.name()), pyext::str_repr(id)))?;
            let mut body = self.all(&note.body, false)?;
            let (name, id) = (note.kind.name(), &note.id);
            body.push(back(format!("{name}-ref-{id}")));
            notes.push(element("li", &[("id", format!("{name}-{id}"))], body));
        }
        nodes.push(element("ol", &[], notes));

        let mut comments = Vec::new();
        let mut done = 0;
        while let Some((label, at)) = self.comments.get(done).cloned() {
            done += 1;
            let comment = &document.comments[at];
            let mut body = self.all(&comment.body, false)?;
            body.push(back(format!("comment-ref-{}", comment.id)));
            let term = vec![Html::Text(format!("Comment {label}"))];
            comments.push(element("dt", &[("id", format!("comment-{}", comment.id))], term));
            comments.push(element("dd", &[], body));
        }
        nodes.push(element("dl", &[], comments));
        Ok(nodes)
    }

    fn all(&mut self, nodes: &'a [Node], is_head: bool) -> Result<Vec<Html>> {
        let mut out = Vec::new();
        for node in nodes {
            out.extend(self.node(node, is_head)?);
        }
        Ok(out)
    }

    /// Wraps in the path of the style, or in the default one if there is none.
    /// Styles may also say to drop the content, which is then not looked at.
    fn styled(
        &mut self,
        kind: Kind,
        subject: Subject,
        default: Vec<Tag>,
        nodes: impl FnOnce(&mut Self) -> Result<Vec<Html>>,
    ) -> Result<Vec<Html>> {
        let styles = self.styles;
        match styles.find(kind, &subject).map(|s| &s.path) {
            Some(None) => Ok(Vec::new()),
            Some(Some(path)) => Ok(wrap(nodes(self)?, path)),
            None => Ok(wrap(nodes(self)?, &default)),
        }
    }

    fn node(&mut self, node: &'a Node, is_head: bool) -> Result<Vec<Html>> {
        Ok(match node {
            Node::Paragraph { children, style, level } => {
                let subject = Subject { level: level.as_ref(), ..named(style) };
                self.styled(Kind::Paragraph, subject, fresh("p"), |c| c.all(children, is_head))?
            }
            Node::Run { children, style, look } => self.run(children, style, look, is_head)?,
            Node::Text(text) => vec![Html::Text(text.clone())],
            Node::Tab => vec![Html::Text("\t".into())],
            Node::Hyperlink { children, link, target_frame } => {
                let href = match link {
                    Link::Href(href) => href.clone(),
                    Link::Anchor(anchor) => format!("#{anchor}"),
                };
                let mut attrs = vec![("href", href)];
                attrs.extend(target_frame.iter().map(|t| ("target", t.clone())));
                vec![collapsible("a", &attrs, self.all(children, is_head)?)]
            }
            Node::Checkbox(is_checked) => {
                let mut attrs = vec![("type", "checkbox".to_string())];
                attrs.extend(is_checked.then(|| ("checked", "checked".to_string())));
                vec![element("input", &attrs, Vec::new())]
            }
            Node::Bookmark(name) => vec![collapsible("a", &[("id", name.clone())], vec![Html::ForceWrite])],
            Node::Table { children, style } => {
                self.styled(Kind::Table, named(style), fresh("table"), |c| c.table(children))?
            }
            Node::Row { children, .. } => {
                let mut nodes = vec![Html::ForceWrite];
                nodes.extend(self.all(children, is_head)?);
                vec![element("tr", &[], nodes)]
            }
            Node::Cell(cell) => {
                let mut attrs = Vec::new();
                attrs.extend((cell.colspan != 1).then(|| ("colspan", cell.colspan.to_string())));
                attrs.extend((cell.rowspan != 1).then(|| ("rowspan", cell.rowspan.to_string())));
                let mut nodes = vec![Html::ForceWrite];
                nodes.extend(self.all(&cell.children, is_head)?);
                vec![element(if is_head { "th" } else { "td" }, &attrs, nodes)]
            }
            Node::Break(kind) => {
                let subject = Subject { value: Some(kind), ..Subject::default() };
                let default = if *kind == "line" { fresh("br") } else { Vec::new() };
                self.styled(Kind::Break, subject, default, |_| Ok(Vec::new()))?
            }
            Node::Image(image) => self.image(image)?,
            Node::NoteReference(kind, id) => {
                self.notes.push((*kind, id));
                let name = kind.name();
                let attrs = [("href", format!("#{name}-{id}")), ("id", format!("{name}-ref-{id}"))];
                let label = vec![Html::Text(format!("[{}]", self.notes.len()))];
                vec![element("sup", &[], vec![element("a", &attrs, label)])]
            }
            Node::CommentReference(id) => self.comment_reference(id)?,
        })
    }

    fn run(&mut self, children: &'a [Node], style: &Style, look: &Look, is_head: bool) -> Result<Vec<Html>> {
        let styles = self.styles;
        let property = |kind, value: Option<&str>, default: Vec<Tag>| {
            let subject = Subject { value, ..Subject::default() };
            styles.find(kind, &subject).map_or(Some(default), |s| s.path.clone())
        };
        let mut paths = Vec::new();
        if let Some(color) = &look.highlight {
            paths.push(property(Kind::Highlight, Some(color), Vec::new()));
        }
        if look.is_small_caps {
            paths.push(property(Kind::SmallCaps, None, Vec::new()));
        }
        if look.is_all_caps {
            paths.push(property(Kind::AllCaps, None, Vec::new()));
        }
        if look.is_strikethrough {
            paths.push(property(Kind::Strikethrough, None, simple("s")));
        }
        if look.is_underline {
            paths.push(property(Kind::Underline, None, Vec::new()));
        }
        match look.vertical.as_deref() {
            Some("subscript") => paths.push(Some(simple("sub"))),
            Some("superscript") => paths.push(Some(simple("sup"))),
            _ => {}
        }
        if look.is_italic {
            paths.push(property(Kind::Italic, None, simple("em")));
        }
        if look.is_bold {
            paths.push(property(Kind::Bold, None, simple("strong")));
        }
        paths.push(styles.find(Kind::Run, &named(style)).map_or(Some(Vec::new()), |s| s.path.clone()));
        // A path further out that drops the run keeps it from being read.
        let Some(paths) = paths.into_iter().collect::<Option<Vec<_>>>() else { return Ok(Vec::new()) };
        let nodes = self.all(children, is_head)?;
        Ok(paths.iter().fold(nodes, |nodes, path| wrap(nodes, path)))
    }

    fn table(&mut self, rows: &'a [Node]) -> Result<Vec<Html>> {
        let is_head = |row: &&Node| matches!(row, Node::Row { is_header: true, .. });
        let head = rows.iter().take_while(is_head).count();
        let mut nodes = vec![Html::ForceWrite];
        if head == 0 {
            nodes.extend(self.all(rows, false)?);
        } else {
            nodes.push(element("thead", &[], self.all(&rows[..head], true)?));
            nodes.push(element("tbody", &[], self.all(&rows[head..], false)?));
        }
        Ok(nodes)
    }

    fn image(&mut self, image: &Image) -> Result<Vec<Html>> {
        let Some(path) = &image.path else { return Ok(Vec::new()) };
        let data = self.source.bytes(path)?;
        let mut attrs = vec![("src", (self.images)(data, image.media_type.as_deref()))];
        attrs.extend(image.alt.iter().filter(|a| !a.is_empty()).map(|a| ("alt", a.clone())));
        Ok(vec![element("img", &attrs, Vec::new())])
    }

    fn comment_reference(&mut self, id: &'a str) -> Result<Vec<Html>> {
        let styles = self.styles;
        let found = styles.find(Kind::CommentReference, &Subject::default());
        let Some(path) = found.and_then(|s| s.path.as_ref()) else { return Ok(Vec::new()) };
        let at = self.document.comments.iter().rposition(|c| c.id == id).ok_or_else(|| pyext::str_repr(id))?;
        let initials = self.document.comments[at].initials.as_deref().unwrap_or_default();
        let label = format!("[{initials}{}]", self.comments.len() + 1);
        self.comments.push((label.clone(), at));
        let attrs = [("href", format!("#comment-{id}")), ("id", format!("comment-ref-{id}"))];
        Ok(wrap(vec![element("a", &attrs, vec![Html::Text(label)])], path))
    }
}

fn named(style: &Style) -> Subject<'_> {
    Subject { id: style.id.as_deref(), name: style.name.as_deref(), ..Subject::default() }
}

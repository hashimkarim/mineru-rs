//! From Word's XML to a document.

use std::collections::HashMap;
use std::rc::Rc;
use std::sync::OnceLock;

use regex::Regex;

use crate::document::{Cell, Image, Level, Link, Look, Node, NoteKind, Style};
use crate::parts::Parts;
use crate::xml::{self, Element, Maybe};
use crate::{Result, py_int};
use crate::{dingbats, relationship};

/// What reading an element gives: nodes, and nodes that go after the
/// paragraph it is in.
#[derive(Default)]
struct Found {
    nodes: Vec<Node>,
    extra: Vec<Node>,
}

impl Found {
    fn one(node: Node) -> Found {
        Found { nodes: vec![node], extra: Vec::new() }
    }

    fn map(self, f: impl FnOnce(Vec<Node>) -> Node) -> Found {
        Found { nodes: vec![f(self.nodes)], extra: self.extra }
    }
}

/// A field that spans several runs.
enum Field {
    Begin(Rc<Element>),
    Link(Link),
    Checkbox(bool),
    Unknown,
}

pub struct Reader<'a> {
    parts: &'a Parts,
    relationships: Vec<relationship::Relationship>,
    instructions: String,
    fields: Vec<Field>,
    /// What deleted paragraphs contain; it belongs to the next one.
    deleted: Vec<Rc<xml::Node>>,
}

fn is_on(value: Option<&str>) -> bool {
    !matches!(value, Some("false" | "0"))
}

fn flag(properties: Maybe, name: &str) -> bool {
    properties.child(name).0.is_some_and(|e| is_on(e.attr("w:val")))
}

impl<'a> Reader<'a> {
    pub fn new(parts: &'a Parts, relationships: Vec<relationship::Relationship>) -> Self {
        Reader { parts, relationships, instructions: String::new(), fields: Vec::new(), deleted: Vec::new() }
    }

    /// Reads the contents of a document, note or comment.
    pub fn body(&mut self, children: &[Rc<xml::Node>]) -> Result<Vec<Node>> {
        Ok(self.read_all(children)?.nodes)
    }

    fn read_all(&mut self, children: &[Rc<xml::Node>]) -> Result<Found> {
        let mut out = Found::default();
        for child in children {
            if let xml::Node::Element(e) = &**child {
                let found = self.read(e)?;
                out.nodes.extend(found.nodes);
                out.extra.extend(found.extra);
            }
        }
        Ok(out)
    }

    fn read(&mut self, e: &Rc<Element>) -> Result<Found> {
        Ok(match e.name.as_str() {
            "w:t" => Found::one(Node::Text(e.inner_text())),
            "w:r" => self.run(e)?,
            "w:p" => self.paragraph(e)?,
            "w:fldChar" => self.field_character(e),
            "w:instrText" => {
                self.instructions += &e.inner_text();
                Found::default()
            }
            "w:tab" => Found::one(Node::Tab),
            "w:noBreakHyphen" => Found::one(Node::Text("\u{2011}".into())),
            "w:softHyphen" => Found::one(Node::Text("\u{ad}".into())),
            "w:sym" => symbol(e)?,
            "w:tbl" => self.table(e)?,
            "w:tr" => self.row(e)?,
            "w:tc" => self.cell(e)?,
            "w:customXml"
            | "w:ins"
            | "w:moveFromRangeEnd"
            | "w:moveFromRangeStart"
            | "w:moveTo"
            | "w:moveToRangeEnd"
            | "w:moveToRangeStart"
            | "w:object"
            | "w:smartTag"
            | "w:drawing"
            | "v:group"
            | "v:rect"
            | "v:roundrect"
            | "v:shape"
            | "v:textbox"
            | "w:txbxContent" => self.read_all(&e.children)?,
            "w:pict" => {
                let mut found = self.read_all(&e.children)?;
                found.extra.append(&mut found.nodes);
                found
            }
            "w:hyperlink" => self.hyperlink(e)?,
            "w:bookmarkStart" => match e.attr("w:name") {
                Some("_GoBack") => Found::default(),
                name => Found::one(Node::Bookmark(name.unwrap_or("None").to_string())),
            },
            "w:br" => match e.attr("w:type") {
                None | Some("" | "textWrapping") => Found::one(Node::Break("line")),
                Some("page") => Found::one(Node::Break("page")),
                Some("column") => Found::one(Node::Break("column")),
                _ => Found::default(),
            },
            "wp:inline" | "wp:anchor" => self.drawing(e)?,
            "v:imagedata" => match e.attr("r:id") {
                Some(id) => {
                    let path = self.embedded(id)?;
                    Found::one(Node::Image(self.image(path, true, e.attr("o:title"))))
                }
                None => Found::default(),
            },
            "w:footnoteReference" => Found::one(Node::NoteReference(NoteKind::Footnote, e.required("w:id")?.into())),
            "w:endnoteReference" => Found::one(Node::NoteReference(NoteKind::Endnote, e.required("w:id")?.into())),
            "w:commentReference" => Found::one(Node::CommentReference(e.required("w:id")?.into())),
            "mc:AlternateContent" => self.read_all(e.child("mc:Fallback").children())?,
            "w:sdt" => self.content_control(e)?,
            _ => Found::default(),
        })
    }

    fn run(&mut self, e: &Element) -> Result<Found> {
        let properties = e.child("w:rPr");
        let value = |name: &str| properties.child(name).attr("w:val").map(str::to_string);
        let look = Look {
            is_bold: flag(properties, "w:b"),
            is_italic: flag(properties, "w:i"),
            is_underline: !matches!(value("w:u").as_deref(), None | Some("false" | "0" | "none")),
            is_strikethrough: flag(properties, "w:strike"),
            is_all_caps: flag(properties, "w:caps"),
            is_small_caps: flag(properties, "w:smallCaps"),
            vertical: value("w:vertAlign"),
            highlight: value("w:highlight").filter(|v| !v.is_empty() && v != "none"),
        };
        let style = self.style(properties, "w:rStyle", "character");
        let mut found = self.read_all(&e.children)?;
        let link = self.fields.iter().rev().find_map(|f| if let Field::Link(l) = f { Some(l) } else { None });
        if let Some(link) = link {
            found = found.map(|children| Node::Hyperlink { children, link: link.clone(), target_frame: None });
        }
        Ok(found.map(|children| Node::Run { children, style, look: Box::new(look) }))
    }

    fn style(&self, properties: Maybe, tag: &str, kind: &str) -> Style {
        let id = properties.child(tag).attr("w:val").map(str::to_string);
        let name = id.as_ref().and_then(|id| self.parts.styles.name(kind, id));
        Style { name: name.map(str::to_string), id }
    }

    fn paragraph(&mut self, e: &Element) -> Result<Found> {
        let properties = e.child("w:pPr");
        if properties.child("w:rPr").child("w:del").0.is_some() {
            self.deleted.extend(e.children.iter().cloned());
            return Ok(Found::default());
        }
        let mut children = std::mem::take(&mut self.deleted);
        children.extend(e.children.iter().cloned());
        let style = self.style(properties, "w:pStyle", "paragraph");
        let found = self.read_all(&children)?;
        let level = self.level(style.id.as_deref(), properties.child("w:numPr"))?;
        let mut nodes = vec![Node::Paragraph { children: found.nodes, style, level }];
        nodes.extend(found.extra);
        Ok(Found { nodes, extra: Vec::new() })
    }

    fn level(&self, style: Option<&str>, e: Maybe) -> Result<Option<Level>> {
        let numbering = &self.parts.numbering;
        let id = e.child("w:numId").attr("w:val");
        let index = e.child("w:ilvl").attr("w:val");
        if let (Some(id), Some(index)) = (id, index) {
            return numbering.level(id, index, &self.parts.styles);
        }
        if let Some(level) = style.and_then(|s| numbering.level_of_style(s)) {
            return Ok(Some(level));
        }
        match id {
            Some(id) => numbering.level(id, "0", &self.parts.styles),
            None => Ok(None),
        }
    }

    fn field_character(&mut self, e: &Rc<Element>) -> Found {
        match e.attr("w:fldCharType") {
            Some("begin") => {
                self.fields.push(Field::Begin(e.clone()));
                self.instructions.clear();
            }
            Some("end") => {
                let mut field = self.fields.pop();
                if let Some(Field::Begin(_)) = field {
                    field = field.map(|f| self.parse_field(&f));
                }
                if let Some(Field::Checkbox(is_checked)) = field {
                    return Found::one(Node::Checkbox(is_checked));
                }
            }
            Some("separate") => {
                if let Some(field) = self.fields.pop() {
                    self.fields.push(self.parse_field(&field));
                }
            }
            _ => {}
        }
        Found::default()
    }

    /// Understands the instructions of a field.
    fn parse_field(&self, field: &Field) -> Field {
        static LINK: OnceLock<Regex> = OnceLock::new();
        let link = LINK
            .get_or_init(|| Regex::new(r#"^\s*HYPERLINK\s+(\\l\s+)?(?:"(.*)"|([^\\]\S*))"#).unwrap())
            .captures(&self.instructions);
        if let Some(link) = link {
            let place = link.get(2).or(link.get(3)).map_or("", |m| m.as_str()).to_string();
            return Field::Link(if link.get(1).is_some() { Link::Anchor(place) } else { Link::Href(place) });
        }
        if !pyext::lstrip(&self.instructions).starts_with("FORMCHECKBOX") {
            return Field::Unknown;
        }
        let begin = if let Field::Begin(e) = field { Some(&**e) } else { None };
        let checkbox = Maybe(begin).child("w:ffData").child("w:checkBox");
        let name = if checkbox.child("w:checked").0.is_some() { "w:checked" } else { "w:default" };
        Field::Checkbox(flag(checkbox, name))
    }

    fn table(&mut self, e: &Element) -> Result<Found> {
        let style = self.style(e.child("w:tblPr"), "w:tblStyle", "table");
        let mut found = self.read_all(&e.children)?;
        join_cells(&mut found.nodes);
        Ok(found.map(|children| Node::Table { children, style }))
    }

    fn row(&mut self, e: &Element) -> Result<Found> {
        let properties = e.child("w:trPr");
        if properties.child("w:del").0.is_some() {
            return Ok(Found::default());
        }
        let is_header = properties.child("w:tblHeader").0.is_some();
        Ok(self.read_all(&e.children)?.map(|children| Node::Row { children, is_header }))
    }

    fn cell(&mut self, e: &Element) -> Result<Found> {
        let properties = e.child("w:tcPr");
        let colspan = properties.child("w:gridSpan").attr("w:val").map_or(Ok(1), py_int)?;
        let merge = properties.child("w:vMerge");
        let is_continued = merge.0.is_some() && matches!(merge.attr("w:val"), None | Some("" | "continue"));
        let found = self.read_all(&e.children)?;
        Ok(found.map(|children| Node::Cell(Cell { children, colspan, rowspan: 1, is_continued })))
    }

    fn target(&self, id: &str) -> Result<&str> {
        let found = self.relationships.iter().rev().find(|r| r.id == id);
        found.map(|r| r.target.as_str()).ok_or_else(|| pyext::str_repr(id))
    }

    fn hyperlink(&mut self, e: &Element) -> Result<Found> {
        let target_frame = e.attr("w:tgtFrame").filter(|f| !f.is_empty()).map(str::to_string);
        let found = self.read_all(&e.children)?;
        let link = match (e.attr("r:id"), e.attr("w:anchor")) {
            (Some(id), None) => Link::Href(self.target(id)?.to_string()),
            (Some(id), Some(anchor)) => {
                let target = self.target(id)?;
                Link::Href(format!("{}#{anchor}", target.split('#').next().unwrap_or_default()))
            }
            (None, Some(anchor)) => Link::Anchor(anchor.to_string()),
            (None, None) => return Ok(found),
        };
        Ok(found.map(|children| Node::Hyperlink { children, link, target_frame }))
    }

    fn drawing(&mut self, e: &Element) -> Result<Found> {
        let properties = e.child("wp:docPr");
        let description = properties.attr("descr").filter(|d| !pyext::strip(d).is_empty());
        let alt = description.or(properties.attr("title"));
        let href = match properties.child("a:hlinkClick").attr("r:id").filter(|id| !id.is_empty()) {
            Some(id) => Some(self.target(id)?.to_string()),
            None => None,
        };
        let mut found = Found::default();
        let mut blips = vec![e];
        for name in ["a:graphic", "a:graphicData", "pic:pic", "pic:blipFill", "a:blip"] {
            blips = blips.into_iter().flat_map(|e| e.elements().filter(|c| c.name == name)).map(|e| &**e).collect();
        }
        for blip in blips {
            let image = match (blip.attr("r:embed"), blip.attr("r:link")) {
                (Some(id), _) => self.image(self.embedded(id)?, true, alt),
                (None, Some(id)) => self.image(self.target(id)?.to_string(), false, alt),
                (None, None) => continue,
            };
            let image = Node::Image(image);
            found.nodes.push(match &href {
                Some(href) => {
                    Node::Hyperlink { children: vec![image], link: Link::Href(href.clone()), target_frame: None }
                }
                None => image,
            });
        }
        Ok(found)
    }

    fn embedded(&self, id: &str) -> Result<String> {
        let target = self.target(id)?;
        Ok(target.strip_prefix('/').map_or_else(|| format!("word/{target}"), str::to_string))
    }

    fn image(&self, path: String, is_embedded: bool, alt: Option<&str>) -> Image {
        let media_type = self.parts.content_types.find(&path);
        Image { alt: alt.map(str::to_string), media_type, path: is_embedded.then_some(path) }
    }

    fn content_control(&mut self, e: &Element) -> Result<Found> {
        let mut found = self.read_all(e.child("w:sdtContent").children())?;
        let Some(checkbox) = e.child("w:sdtPr").child("wordml:checkbox").0 else { return Ok(found) };
        let checked = checkbox.find("wordml:checked");
        let mut checkbox = Some(Node::Checkbox(checked.is_some_and(|c| is_on(c.attr("wordml:val")))));
        replace_first_text(&mut found.nodes, &mut checkbox);
        if let Some(checkbox) = checkbox {
            found.nodes = vec![checkbox];
        }
        Ok(found)
    }
}

/// Puts the node in the place of the first text that is not empty.
fn replace_first_text(nodes: &mut [Node], new: &mut Option<Node>) {
    for node in nodes {
        if let Node::Text(text) = node
            && !text.is_empty()
            && let Some(new) = new.take()
        {
            *node = new;
        }
        if new.is_none() {
            return;
        }
        if let Some(children) = node.children_mut() {
            replace_first_text(children, new);
        }
    }
}

fn symbol(e: &Element) -> Result<Found> {
    let font = e.attr("w:font").unwrap_or_default();
    let code = e.attr("w:char").ok_or("int() can't convert non-string with explicit base")?;
    let number = |digits: &str| {
        let hex = digits.strip_prefix("0x").or(digits.strip_prefix("0X")).unwrap_or(digits);
        u32::from_str_radix(hex, 16)
            .map_err(|_| format!("invalid literal for int() with base 16: {}", pyext::str_repr(digits)))
    };
    let mut found = dingbats::find(font, number(code)?);
    if found.is_none() && code.starts_with("F0") && code.len() >= 4 {
        found = dingbats::find(font, number(&code[2..])?);
    }
    Ok(found.map_or_else(Found::default, |c| Found::one(Node::Text(c.to_string()))))
}

/// Joins cells that continue the one above, unless the table has something
/// unexpected in it.
fn join_cells(rows: &mut [Node]) {
    let is_regular = rows
        .iter()
        .all(|row| matches!(row, Node::Row { children, .. } if children.iter().all(|c| matches!(c, Node::Cell(_)))));
    if !is_regular {
        return;
    }
    // Where the cell that a column belongs to is.
    let mut columns: HashMap<i64, (usize, usize)> = HashMap::new();
    for y in 0..rows.len() {
        let mut column = 0;
        let count = rows[y].children_mut().map_or(0, |c| c.len());
        for x in 0..count {
            let above = columns.get(&column).copied();
            let cell = cell_at(rows, y, x);
            column += cell.colspan;
            match above {
                Some((y, x)) if cell.is_continued => cell_at(rows, y, x).rowspan += 1,
                _ => {
                    cell.is_continued = false;
                    let start = column - cell.colspan;
                    columns.insert(start, (y, x));
                }
            }
        }
    }
    for row in rows {
        if let Some(cells) = row.children_mut() {
            cells.retain(|c| !matches!(c, Node::Cell(cell) if cell.is_continued));
        }
    }
}

fn cell_at(rows: &mut [Node], y: usize, x: usize) -> &mut Cell {
    match rows[y].children_mut().map(|cells| &mut cells[x]) {
        Some(Node::Cell(cell)) => cell,
        _ => unreachable!("only called for tables of rows of cells"),
    }
}

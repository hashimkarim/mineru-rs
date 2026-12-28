//! Formulas, pictures and charts in Word files: the port of `resources.py`.

use std::collections::HashMap;

use blocks::block::{Block, Content, Image, Kind, Picture};
use equations::Objects;
use equations::picture::Pictures;
use xml::tree::Node;

use super::text::{Token, is_line_break, symbol};
use super::{A, File, MC, R, V, W};
use crate::{Error, Result, chart, image};

const CHART: &[&str] = &[
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/chart",
    "http://purl.oclc.org/ooxml/officeDocument/relationships/chart",
];
const PACKAGE: &[&str] = &[
    "http://schemas.openxmlformats.org/officeDocument/2006/relationships/package",
    "http://purl.oclc.org/ooxml/officeDocument/relationships/package",
];

/// Where a formula was found, the best first.
#[derive(Clone, Copy, PartialEq)]
enum Source {
    Math,
    Saved,
    Object,
    Picture,
}

enum Found {
    Text(String),
    Formula(Source, String),
}

/// What a picture shows, by its part.
#[derive(Clone)]
enum Shown {
    Formula(String),
    Other,
    /// It is not safe to be read.
    Unsafe,
}

/// Python does not count this as a limit of the document.
fn too_large<T>(limit: equations::Limit) -> Result<T> {
    Err(Error::Unusable(limit.0))
}

/// Reads formulas and pictures, and remembers what they were.
pub struct Resources<'a> {
    pub file: &'a File<'a>,
    objects: Objects,
    pub pictures: Pictures,
    shown: HashMap<String, Shown>,
    known_objects: HashMap<(String, String), Option<String>>,
}

pub fn is_picture(node: Node) -> bool {
    node.is(A, "blip") || node.is(V, "imagedata")
}

fn relation_id<'a>(picture: Node<'a>) -> Option<&'a str> {
    let id = picture.attr_ns(R, "embed").filter(|id| !id.is_empty());
    id.or_else(|| picture.attr_ns(R, "id").filter(|id| !id.is_empty()))
}

/// What a picture is described with.
pub fn description(picture: Node) -> String {
    let own = |text: Option<&str>| pyext::strip(text.unwrap_or_default()).to_string();
    for node in std::iter::once(picture).chain(picture.ancestors()) {
        if matches!(node.name(), "inline" | "anchor") {
            let mut texts =
                node.elements().filter(|child| child.name() == "docPr").map(|child| own(child.attr("descr")));
            return texts.find(|text| !text.is_empty()).unwrap_or_default();
        }
        if node.is(V, "shape") {
            return own(node.attr("alt"));
        }
    }
    String::new()
}

/// Which of several forms of the same thing is used.
fn best(forms: Vec<Vec<Found>>) -> Vec<Found> {
    let has = |form: &[Found], source| form.iter().any(|token| matches!(token, Found::Formula(s, _) if *s == source));
    let sources = [Source::Math, Source::Saved, Source::Object, Source::Picture];
    let at = sources.into_iter().find_map(|source| forms.iter().position(|form| has(form, source)));
    forms.into_iter().nth(at.unwrap_or(0)).unwrap_or_default()
}

impl<'a> Resources<'a> {
    pub fn new(file: &'a File<'a>) -> Self {
        let (shown, known_objects) = (HashMap::new(), HashMap::new());
        Self { file, objects: Objects::default(), pictures: Pictures::default(), shown, known_objects }
    }

    fn read(&self, part: &str) -> Result<(Vec<u8>, &'a str)> {
        let kind = self.file.parts.get(part).map_or("", |part| part.kind.as_str());
        Ok((self.file.package.read(&part[1..])?, kind))
    }

    /// The part that a picture stands in.
    fn picture_part(&self, picture: Node, part: &str) -> Option<&'a str> {
        self.file.relations(part)?.part(relation_id(picture)?)
    }

    fn look(&mut self, part: &str) -> Result<Shown> {
        if let Some(known) = self.shown.get(part) {
            return Ok(known.clone());
        }
        let (data, kind) = self.read(part)?;
        let shown = match self.pictures.formula(&data, part, kind) {
            Ok(Some(latex)) if !latex.is_empty() => Shown::Formula(latex),
            Ok(_) => Shown::Other,
            Err(_) => Shown::Unsafe,
        };
        self.shown.insert(part.to_string(), shown.clone());
        Ok(shown)
    }

    fn picture_formula(&mut self, picture: Node, part: &str) -> Result<Option<String>> {
        let Some(own) = self.picture_part(picture, part) else { return Ok(None) };
        Ok(if let Shown::Formula(latex) = self.look(own)? { Some(latex) } else { None })
    }

    fn saved_formula(&mut self, shape: Node) -> Result<Option<String>> {
        match shape.attr("equationxml").filter(|_| shape.is(V, "shape")) {
            Some(text) => self.objects.saved(text).or_else(too_large),
            None => Ok(None),
        }
    }

    fn object_formula(&mut self, object: Node, part: &str) -> Result<Option<String>> {
        let own = |name| object.attr(name).filter(|value| !value.is_empty());
        let is = |name, usual: &str, wanted: &str| pyext::strip(own(name).unwrap_or(usual)).to_lowercase() == wanted;
        let program = own("ProgID").or(object.attr("ProgId")).unwrap_or_default();
        if !equations::is_equation(program) || !is("Type", "Embed", "embed") || is("DrawAspect", "Content", "icon") {
            return Ok(None);
        }
        let relation = self.file.relations(part).and_then(|all| all.get(object.attr_ns(R, "id")?));
        let Some(relation) = relation else { return Ok(None) };
        if !relation.kind.trim_end_matches('/').to_lowercase().ends_with("/oleobject") {
            return Ok(None);
        }
        let Some(own) = relation.part() else { return Ok(None) };
        let key = (own.to_string(), program.to_string());
        if let Some(known) = self.known_objects.get(&key) {
            return Ok(known.clone());
        }
        let latex = self.objects.formula(&self.read(own)?.0, program).or_else(too_large)?;
        self.known_objects.insert(key, latex.clone());
        Ok(latex)
    }

    /// Text and formulas in their order.
    fn find(&mut self, node: Node, part: &str, out: &mut Vec<Found>) -> Result<()> {
        let mut text = |text: &str| {
            if node.has_text() || !text.is_empty() {
                out.push(Found::Text(text.to_string()));
            }
        };
        let is_word = node.ns() == W;
        match node.name() {
            "AlternateContent" => {
                let mut forms = Vec::new();
                for child in node.elements().filter(|child| matches!(child.name(), "Choice" | "Fallback")) {
                    let mut form = Vec::new();
                    self.find(child, part, &mut form)?;
                    forms.push(form);
                }
                out.extend(best(forms));
                return Ok(());
            }
            "object" if is_word => {
                let mut forms = Vec::new();
                for child in node.elements() {
                    let mut form = Vec::new();
                    self.find(child, part, &mut form)?;
                    forms.push(form);
                }
                out.extend(best(forms));
                return Ok(());
            }
            "txbxContent" => return Ok(()),
            "del" | "moveFrom" if is_word => return Ok(()),
            "oMath" if node.ns().contains("officeDocument/2006/math") => {
                let latex = equations::omml(node).filter(|latex| !latex.is_empty());
                out.extend(latex.map(|latex| Found::Formula(Source::Math, latex)));
                return Ok(());
            }
            "shape" if node.ns() == V => {
                if let Some(latex) = self.saved_formula(node)? {
                    out.push(Found::Formula(Source::Saved, latex));
                    return Ok(());
                }
            }
            "OLEObject" => {
                let latex = self.object_formula(node, part)?.filter(|latex| !latex.is_empty());
                out.extend(latex.map(|latex| Found::Formula(Source::Object, latex)));
                return Ok(());
            }
            "blip" | "imagedata" if is_picture(node) => {
                let latex = self.picture_formula(node, part)?;
                out.extend(latex.map(|latex| Found::Formula(Source::Picture, latex)));
                return Ok(());
            }
            "sym" if is_word => {
                symbol(node).into_iter().for_each(|c| text(c.encode_utf8(&mut [0; 4])));
                return Ok(());
            }
            "t" if !node.ns().contains("officeDocument/2006/math") => {
                text(node.text());
                return Ok(());
            }
            "tab" | "ptab" if is_word => {
                text("\t");
                return Ok(());
            }
            "cr" if is_word => {
                text("\n");
                return Ok(());
            }
            "br" if is_word => {
                if is_line_break(node) {
                    text("\n");
                }
                return Ok(());
            }
            "noBreakHyphen" if is_word => {
                text("-");
                return Ok(());
            }
            _ => {}
        }
        for child in node.elements() {
            self.find(child, part, out)?;
        }
        Ok(())
    }

    /// The text and the formulas of an element, and whether there are any
    /// formulas.
    pub fn tokens(&mut self, node: Node, part: &str) -> Result<(Vec<Token>, bool)> {
        let mut found = Vec::new();
        self.find(node, part, &mut found)?;
        let has_formula = found.iter().any(|token| matches!(token, Found::Formula(..)));
        let token = |found| match found {
            Found::Text(text) => Token::Text(text),
            Found::Formula(_, latex) => Token::Formula(latex),
        };
        Ok((found.into_iter().map(token).collect(), has_formula))
    }

    /// The tokens of a paragraph with this text. Empty if it has no formula, or
    /// if they do not give the same text.
    pub fn formulas(&mut self, node: Node, part: &str, text: &str) -> Result<Vec<Token>> {
        let (tokens, has_formula) = self.tokens(node, part)?;
        let own = tokens.iter().map(|token| if let Token::Text(text) = token { text.as_str() } else { "" });
        Ok(if has_formula && own.collect::<String>() == text { tokens } else { Vec::new() })
    }

    /// Whether a picture only shows a formula that is known as text.
    fn is_preview(&mut self, picture: Node, part: &str) -> Result<bool> {
        if self.picture_formula(picture, part)?.is_some() {
            return Ok(true);
        }
        for node in picture.ancestors() {
            let is_formula = match node.name() {
                "shape" => self.saved_formula(node)?.is_some_and(|latex| !latex.is_empty()),
                "object" | "AlternateContent" => self.tokens(node, part)?.1,
                _ => false,
            };
            if is_formula {
                return Ok(true);
            }
        }
        Ok(false)
    }

    fn convert(&mut self, part: &str) -> Result<Option<Picture>> {
        if matches!(self.look(part)?, Shown::Unsafe) {
            return Ok(Some(image::limit_placeholder()));
        }
        let (data, kind) = self.read(part)?;
        Ok(image::convert_checked(&data, part, kind))
    }

    /// A picture, unless it shows a formula that is known, or cannot be read.
    pub fn picture(&mut self, node: Node, part: &str) -> Result<Option<Picture>> {
        if self.is_preview(node, part)? {
            return Ok(None);
        }
        match self.picture_part(node, part) {
            Some(own) => self.convert(own),
            None => Ok(None),
        }
    }

    /// The pictures of an element, each part once.
    pub fn picture_blocks(&mut self, nodes: &[Node], part: &str, out: &mut Vec<Block>) -> Result<()> {
        let mut seen: Vec<&str> = Vec::new();
        for node in nodes {
            if self.is_preview(*node, part)? {
                continue;
            }
            if let Some(id) = relation_id(*node) {
                if seen.contains(&id) {
                    continue;
                }
                seen.push(id);
            }
            let Some(own) = self.picture_part(*node, part) else { continue };
            if let Some(picture) = self.convert(own)? {
                let mut block = Block::new(Kind::Image, None, Content::Plain(description(*node)));
                block.image = Image { inline: Some(picture), ..Image::default() };
                out.push(block);
            }
        }
        Ok(())
    }

    /// The table of a chart. Empty if there is none.
    pub fn chart(&self, node: Node, part: &str) -> Result<String> {
        let read = || {
            let relation = self.file.relations(part)?.get(node.attr_ns(R, "id")?)?;
            let own = relation.part().filter(|_| CHART.contains(&relation.kind.as_str()))?;
            let data = self.file.package.read(&own[1..]).ok()?;
            let mut related = self.file.relations(own)?.iter();
            let book = related.find(|relation| PACKAGE.contains(&relation.kind.as_str())).and_then(|r| r.part());
            let book = book.and_then(|book| self.file.package.read(&book[1..]).ok());
            Some(chart::html(&data, book.as_deref()))
        };
        match read() {
            Some(Err(e @ Error::Limit(_))) => Err(e),
            Some(Ok(html)) => Ok(html),
            Some(Err(_)) | None => Ok(String::new()),
        }
    }
}

/// Used by the code for tables: the other form of a choice is not shown there.
pub fn is_fallback(node: Node) -> bool {
    node.is(MC, "Fallback")
}

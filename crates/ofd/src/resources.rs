//! Fonts, pictures, drawings used more than once and ways to draw: the port of
//! `resources.py`.

use std::collections::HashMap;
use std::rc::Rc;

use xml::{Element, Node};

use crate::package::{Package, child, find, is_true, number, resolve, text};
use crate::{Result, limit, wrong};

/// How many ways to draw may build on each other.
const MAX_INHERITANCE: usize = 64;

pub struct Font {
    pub part: Option<String>,
    pub is_bold: bool,
    pub is_italic: bool,
}

/// A drawing that pages show by its number.
struct Composite {
    root: Rc<Element>,
    /// Where it stands in the tree.
    path: Vec<usize>,
}

/// The colour of lines or areas as written.
#[derive(Clone, Debug, Default)]
pub struct Color {
    pub value: Option<Rc<str>>,
    pub alpha: Option<Rc<str>>,
    /// Whether it is a pattern, or of a colour space that has to be looked up.
    pub is_special: bool,
}

/// How something is drawn, as written. What is missing is that of its parents.
#[derive(Clone, Debug, Default)]
pub struct Style {
    pub visible: Option<Rc<str>>,
    pub alpha: Option<Rc<str>>,
    pub weight: Option<Rc<str>>,
    pub italic: Option<Rc<str>>,
    pub fill: Option<Rc<str>>,
    pub stroke: Option<Rc<str>>,
    pub rule: Option<Rc<str>>,
    pub width: Option<Rc<str>>,
    pub cap: Option<Rc<str>>,
    pub join: Option<Rc<str>>,
    pub miter: Option<Rc<str>>,
    pub dash: Option<Rc<str>>,
    pub dash_offset: Option<Rc<str>>,
    pub fill_color: Option<Color>,
    pub stroke_color: Option<Color>,
}

impl Style {
    pub fn of(element: &Element) -> Self {
        let get = |name| element.attr(name).map(Rc::from);
        let color = |name: &str| {
            element.elements().filter(|child| &*child.name == name).fold(None, |known: Option<Color>, child| {
                let mut color = known.unwrap_or_default();
                let has_parts = child.children.iter().any(|node| matches!(node, Node::Element(_) | Node::Other));
                let value = child.attr("Value").map(Rc::from);
                color.is_special |= value.is_none()
                    || has_parts
                    || child.attr("ColorSpace").is_some()
                    || child.attr("Unsupported").is_some();
                color.value = value.or(color.value);
                color.alpha = child.attr("Alpha").map(Rc::from).or(color.alpha);
                Some(color)
            })
        };
        Self {
            visible: get("Visible"),
            alpha: get("Alpha"),
            weight: get("Weight"),
            italic: get("Italic"),
            fill: get("Fill"),
            stroke: get("Stroke"),
            rule: get("Rule"),
            width: get("LineWidth"),
            cap: get("Cap"),
            join: get("Join"),
            miter: get("MiterLimit"),
            dash: get("DashPattern"),
            dash_offset: get("DashOffset"),
            fill_color: color("FillColor"),
            stroke_color: color("StrokeColor"),
        }
    }

    /// This way to draw with what another one changes in it.
    pub fn with(&self, other: Self) -> Self {
        let base = self.clone();
        Self {
            visible: other.visible.or(base.visible),
            alpha: other.alpha.or(base.alpha),
            weight: other.weight.or(base.weight),
            italic: other.italic.or(base.italic),
            fill: other.fill.or(base.fill),
            stroke: other.stroke.or(base.stroke),
            rule: other.rule.or(base.rule),
            width: other.width.or(base.width),
            cap: other.cap.or(base.cap),
            join: other.join.or(base.join),
            miter: other.miter.or(base.miter),
            dash: other.dash.or(base.dash),
            dash_offset: other.dash_offset.or(base.dash_offset),
            fill_color: other.fill_color.or(base.fill_color),
            stroke_color: other.stroke_color.or(base.stroke_color),
        }
    }
}

/// What one part lists, by number.
#[derive(Default)]
struct List {
    fonts: HashMap<u64, Rc<Font>>,
    /// The parts of pictures.
    media: HashMap<u64, String>,
    composites: HashMap<u64, Composite>,
    /// Ways to draw, with the number of the one that each builds on.
    styles: HashMap<u64, (Option<u64>, Style)>,
}

/// The part that a location points to, which may be relative to a folder.
fn asset(part: &str, folder: &str, location: &str) -> Option<String> {
    if location.is_empty() {
        None
    } else if folder.is_empty() {
        resolve(part, location)
    } else {
        resolve(&format!("{}/_", resolve(part, folder)?.trim_end_matches('/')), location)
    }
}

impl List {
    fn read(package: &Package, part: &str) -> Result<Self> {
        let root = Rc::new(package.ofd_xml(part)?);
        let folder = pyext::strip(root.attr("BaseLoc").unwrap_or_default()).to_string();
        let mut out = Self::default();
        out.collect(&root, &root, &mut Vec::new(), part, &folder);
        Ok(out)
    }

    fn collect(&mut self, root: &Rc<Element>, element: &Element, path: &mut Vec<usize>, part: &str, folder: &str) {
        if let Some(id) = number(element.attr("ID")) {
            let file = |name| asset(part, folder, &text(child(element, name)));
            let is_set = |name| is_true(pyext::strip(element.attr(name).unwrap_or_default()));
            match &*element.name {
                "Font" => {
                    let font = Font { part: file("FontFile"), is_bold: is_set("Bold"), is_italic: is_set("Italic") };
                    self.fonts.insert(id, font.into());
                }
                "MultiMedia" => {
                    if let Some(file) = file("MediaFile") {
                        self.media.insert(id, file);
                    }
                }
                "CompositeGraphicUnit" => {
                    self.composites.insert(id, Composite { root: root.clone(), path: path.clone() });
                }
                "DrawParam" => {
                    self.styles.insert(id, (number(element.attr("Relative")), Style::of(element)));
                }
                _ => {}
            }
        }
        for (i, node) in element.children.iter().enumerate() {
            if let Node::Element(child) = node {
                path.push(i);
                self.collect(root, child, path, part, folder);
                path.pop();
            }
        }
    }
}

/// What a page can use: the lists of the document, then those of the page and
/// its template. A later one replaces what has the same number.
#[derive(Clone, Default)]
pub struct Resources(Vec<Rc<List>>);

impl Resources {
    /// With those of one more part.
    pub fn with(&self, package: &Package, part: Option<&str>) -> Result<Self> {
        let mut out = self.clone();
        if let Some(part) = part {
            out.0.push(Rc::new(List::read(package, part)?));
        }
        Ok(out)
    }

    fn find<'a, T>(&'a self, id: Option<u64>, lists: impl Fn(&'a List) -> &'a HashMap<u64, T>) -> Option<&'a T> {
        self.0.iter().rev().find_map(|list| lists(list).get(&id?))
    }

    pub fn font(&self, id: Option<u64>) -> Option<Rc<Font>> {
        self.find(id, |list| &list.fonts).cloned()
    }

    pub fn media(&self, id: Option<u64>) -> Option<&str> {
        self.find(id, |list| &list.media).map(String::as_str)
    }

    /// Whether there is such a drawing, and what it consists of.
    pub fn composite(&self, id: Option<u64>) -> Option<Option<&Element>> {
        let Composite { root, path } = self.find(id, |list| &list.composites)?;
        let element = path.iter().fold(&**root, |element, i| match &element.children[*i] {
            Node::Element(child) => child,
            _ => element,
        });
        Some(find(element, "Content"))
    }

    /// The way to draw of this number, with those it builds on.
    pub fn style(&self, id: Option<u64>) -> Result<Style> {
        let (mut chain, mut seen, mut next) = (Vec::new(), Vec::new(), id);
        while let Some((base, style)) = self.find(next, |list| &list.styles) {
            if seen.contains(&next) {
                return wrong("ways to draw build on themselves");
            }
            if chain.len() >= MAX_INHERITANCE {
                return limit("max_draw_param_inheritance");
            }
            seen.push(next);
            chain.push(style);
            next = *base;
        }
        Ok(chain.into_iter().rev().fold(Style::default(), |all, style| all.with(style.clone())))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn styles_build_on_each_other() {
        let root = xml::parse(
            b"<R><DrawParam ID='1' LineWidth='2' Cap='Round'><FillColor Value='1 2 3' Alpha='9'/></DrawParam>\
              <DrawParam ID='2' Relative='1' LineWidth='3'><FillColor Value='4'/></DrawParam>\
              <DrawParam ID='3' Relative='3'/></R>",
        );
        let root = Rc::new(root.unwrap());
        let mut list = List::default();
        list.collect(&root, &root, &mut Vec::new(), "a/b.xml", "Res");
        let resources = Resources(vec![Rc::new(list)]);
        let style = resources.style(Some(2)).unwrap();
        assert_eq!((style.width.as_deref(), style.cap.as_deref()), (Some("3"), Some("Round")));
        let color = style.fill_color.unwrap();
        assert_eq!((color.value.as_deref(), color.alpha.as_deref(), color.is_special), (Some("4"), None, false));
        assert!(resources.style(Some(3)).is_err());
        assert_eq!(asset("a/b.xml", "Res", "x.png").as_deref(), Some("a/Res/x.png"));
        assert_eq!(asset("a/b.xml", "", "x.png").as_deref(), Some("a/x.png"));
    }
}

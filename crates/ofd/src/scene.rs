//! What is on each page and where: the port of `scene.py`.

use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::rc::Rc;

use pyext::log::Logger;
use xml::Element;

use crate::geometry::{Affine, BBox, common, parse_box, transformed};
use crate::image::{Image, Images};
use crate::lines::upright;
use crate::package::{Package, child, children, find, number, resolve, text};
use crate::path::{self, AxisLine};
use crate::resources::{Resources, Style};
use crate::text::{self, Fonts, Line};
use crate::vector::{self, Clip, VectorPath, clips};
use crate::{Result, limit, wrong};

const LOG: Logger = Logger("ofd");
const MAX_PAGES: usize = 10_000;
const MAX_DEPTH: usize = 64;

pub struct Scene {
    pub index: usize,
    pub page: BBox,
    /// Where the page has its main content.
    pub content: Option<BBox>,
    pub lines: Vec<Line>,
    pub axis_lines: Vec<AxisLine>,
    pub images: Vec<Image>,
    pub paths: Vec<VectorPath>,
    /// Whether there are only paths, and all of them can be drawn.
    pub is_drawing: bool,
}

/// Where an object stands.
#[derive(Clone)]
pub struct Context {
    pub transform: Affine,
    pub clip: BBox,
    pub layer: Rc<str>,
    pub template: Option<u64>,
    style: Style,
    pub clips: Vec<Rc<[Clip]>>,
}

/// The box of this name in the area of a page or of all pages.
fn area(root: &Element, name: &str) -> Option<BBox> {
    let area = find(root, "Area").or_else(|| find(root, "PageArea"))?;
    parse_box(&text(find(area, name)))
}

/// The part that an element names, which must be there.
fn part(package: &Package, base: &str, element: Option<&Element>) -> Result<Option<String>> {
    let Some(element) = element else { return Ok(None) };
    match resolve(base, &text(Some(element))).filter(|part| package.has(part)) {
        Some(part) => Ok(Some(part)),
        None => wrong(format!("{base:?} names a part that is not there")),
    }
}

/// A page that others are drawn on, with what it uses.
struct Template {
    root: Element,
    resources: Option<String>,
}

pub struct Builder<'a> {
    package: &'a Package<'a>,
    text_budget: text::Budget,
    path_budget: path::Budget,
    fonts: Fonts<'a>,
    images: Images<'a>,
    /// How many objects were drawn.
    order: usize,
    /// How many elements with objects in them were seen.
    containers: usize,
    page_count: usize,
}

impl<'a> Builder<'a> {
    pub fn new(package: &'a Package<'a>) -> Self {
        Self {
            package,
            text_budget: text::Budget::default(),
            path_budget: path::Budget::default(),
            fonts: Fonts::new(package),
            images: Images::new(package),
            order: 0,
            containers: 0,
            page_count: 0,
        }
    }

    /// The pages of all documents.
    pub fn build(mut self) -> Result<Vec<Scene>> {
        let root = self.package.root()?;
        let mut out = Vec::new();
        for document in self.package.documents(&root)? {
            self.document(&document.part, &mut out)?;
        }
        Ok(out)
    }

    fn document(&mut self, base: &str, out: &mut Vec<Scene>) -> Result<()> {
        let package = self.package;
        let root = package.ofd_xml(base)?;
        let common_data = find(&root, "CommonData");
        let usual = |name| common_data.and_then(|data| area(data, name));
        let (usual_page, usual_content) = (usual("PhysicalBox"), usual("ContentBox"));
        let list = |name| part(package, base, common_data.and_then(|data| child(data, name)));
        let (public, own) = (list("PublicRes")?, list("DocumentRes")?);
        let resources = Resources::default().with(package, public.as_deref())?.with(package, own.as_deref())?;
        let mut template_parts = HashMap::new();
        for element in common_data.iter().flat_map(|data| data.descendants()) {
            if &*element.name == "TemplatePage"
                && let Some(id) = number(element.attr("ID"))
                && let Some(part) = resolve(base, element.attr("BaseLoc").unwrap_or_default())
            {
                template_parts.insert(id, part);
            }
        }
        let Some(pages) = find(&root, "Pages") else { return wrong(format!("{base:?} has no pages")) };
        let mut parts = Vec::new();
        for page in pages.elements().filter(|page| &*page.name == "Page") {
            self.page_count += 1;
            if self.page_count > MAX_PAGES {
                return limit("max_page_count");
            }
            let part = resolve(base, page.attr("BaseLoc").unwrap_or_default());
            let Some(part) = part.filter(|part| package.has(part)) else {
                return wrong(format!("{base:?} lists a page that is not there"));
            };
            parts.push(part);
        }
        let mut templates: HashMap<u64, Template> = HashMap::new();
        for name in parts {
            let root = package.ofd_xml(&name)?;
            let Some(page) = area(&root, "PhysicalBox").or(usual_page) else {
                return wrong(format!("{name:?} has no size"));
            };
            let list = part(package, &name, find(&root, "PageRes"))?;
            let resources = resources.with(package, list.as_deref())?;
            let mut scene = Drawing {
                scene: Scene {
                    index: out.len(),
                    page,
                    content: area(&root, "ContentBox").or(usual_content),
                    lines: Vec::new(),
                    axis_lines: Vec::new(),
                    images: Vec::new(),
                    paths: Vec::new(),
                    is_drawing: false,
                },
                has_others: false,
                is_unsupported: false,
            };
            let context = Context {
                transform: Affine::NONE,
                clip: page,
                layer: "Body".into(),
                template: None,
                style: Style::default(),
                clips: Vec::new(),
            };
            let uses: Vec<&Element> = root.descendants().filter(|element| &*element.name == "Template").collect();
            for is_front in [false, true] {
                for template in &uses {
                    let order = template.attr("ZOrder").filter(|order| !order.is_empty()).unwrap_or("Background");
                    if (pyext::casefold(order) == "foreground") != is_front {
                        continue;
                    }
                    let id = number(template.attr("TemplateID"));
                    let Some((id, name)) = id.and_then(|id| Some((id, template_parts.get(&id)?))) else {
                        LOG.warning("a template is missing");
                        continue;
                    };
                    if let Entry::Vacant(place) = templates.entry(id) {
                        let root = package.ofd_xml(name)?;
                        let resources = part(package, name, find(&root, "PageRes"))?;
                        place.insert(Template { root, resources });
                    }
                    let template = &templates[&id];
                    let resources = resources.with(package, template.resources.as_deref())?;
                    if let Some(content) = find(&template.root, "Content") {
                        let context = Context { template: Some(id), ..context.clone() };
                        self.walk(content, &context, &resources, &mut scene, 0, &mut Vec::new())?;
                    }
                }
                if !is_front && let Some(content) = find(&root, "Content") {
                    self.walk(content, &context, &resources, &mut scene, 0, &mut Vec::new())?;
                }
            }
            let Drawing { mut scene, has_others, is_unsupported } = scene;
            scene.is_drawing = !has_others && !is_unsupported && !scene.paths.is_empty();
            out.push(scene);
        }
        Ok(())
    }

    fn style(&self, element: &Element, context: &Context, resources: &Resources) -> Result<Style> {
        let named = resources.style(number(element.attr("DrawParam")))?;
        Ok(context.style.with(named).with(Style::of(element)))
    }

    /// The context with the clips that an element has.
    fn clipped(&mut self, element: &Element, mut context: Context, drawing: &mut Drawing) -> Result<Context> {
        match clips(element, &context.transform, &mut self.path_budget) {
            Ok(clips) => context.clips.extend(clips),
            Err(vector::Error::Unsupported(why)) => drawing.refuse(why),
            Err(vector::Error::Fatal(e)) => return Err(e),
        }
        Ok(context)
    }

    fn walk(
        &mut self,
        element: &Element,
        context: &Context,
        resources: &Resources,
        drawing: &mut Drawing,
        depth: usize,
        stack: &mut Vec<u64>,
    ) -> Result<()> {
        if depth > MAX_DEPTH {
            return limit("max_object_recursion");
        }
        let container = self.containers;
        self.containers += 1;
        for (i, child) in children(element) {
            match &*child.name {
                "TextObject" => {
                    drawing.has_others = true;
                    let style = self.style(child, context, resources)?;
                    let (fonts, budget) = (&mut self.fonts, &mut self.text_budget);
                    let mut lines = text::lines(child, context, resources, fonts, budget, self.order, &style)?;
                    if let [(line, has_steps)] = &mut lines[..] {
                        line.given = given_box(child, context, line, *has_steps);
                        line.place = line.given.map(|_| (container, i, i));
                    }
                    self.order += lines.len().max(1);
                    drawing.scene.lines.extend(lines.into_iter().map(|(line, _)| line));
                }
                "PathObject" => {
                    let style = self.style(child, context, resources)?;
                    match vector::path(child, context, style, &mut self.path_budget) {
                        Ok(Some(path)) => {
                            drawing.scene.axis_lines.extend(path::axis_lines(&path, self.order));
                            drawing.scene.paths.push(path);
                        }
                        Ok(None) => {}
                        Err(vector::Error::Unsupported(why)) => drawing.refuse(why),
                        Err(vector::Error::Fatal(e)) => return Err(e),
                    }
                    self.order += 1;
                }
                "ImageObject" => {
                    drawing.has_others = true;
                    let style = self.style(child, context, resources)?;
                    let image = self.images.read(child, context, resources, &style, self.order)?;
                    drawing.scene.images.extend(image);
                    self.order += 1;
                }
                "CompositeObject" => {
                    let id = number(child.attr("ResourceID"));
                    let Some((id, content)) = id.and_then(|n| Some((n, resources.composite(id)?))) else {
                        LOG.warning("a drawing is missing");
                        continue;
                    };
                    if stack.contains(&id) {
                        return wrong("a drawing has itself in it");
                    }
                    let Some(mut inner) = inside(child, context) else { continue };
                    inner.style = self.style(child, context, resources)?;
                    let inner = self.clipped(child, inner, drawing)?;
                    if let Some(content) = content {
                        stack.push(id);
                        self.walk(content, &inner, resources, drawing, depth + 1, stack)?;
                        stack.pop();
                    }
                }
                name @ ("Layer" | "PageBlock") => {
                    let mut inner = if name == "Layer" {
                        let layer = child.attr("Type").filter(|kind| !kind.is_empty()).unwrap_or("Body");
                        Context { layer: layer.into(), ..context.clone() }
                    } else {
                        let Some(inner) = inside(child, context) else { continue };
                        inner
                    };
                    inner.style = self.style(child, context, resources)?;
                    let inner = self.clipped(child, inner, drawing)?;
                    self.walk(child, &inner, resources, drawing, depth + 1, stack)?;
                }
                _ => self.walk(child, context, resources, drawing, depth + 1, stack)?,
            }
        }
        Ok(())
    }
}

/// A page while it is read.
struct Drawing {
    scene: Scene,
    /// Whether there are texts or pictures.
    has_others: bool,
    is_unsupported: bool,
}

impl Drawing {
    fn refuse(&mut self, why: String) {
        LOG.debug(&format!("a path cannot be drawn: {why}"));
        self.is_unsupported = true;
    }
}

/// The context inside of an element with a place. `None` if nothing of it can be
/// seen.
fn inside(element: &Element, context: &Context) -> Option<Context> {
    let own = Affine::parse(element.attr("CTM")).unwrap_or(Affine::NONE);
    let mut out = context.clone();
    if let Some(boundary) = element.attr("Boundary").and_then(parse_box) {
        out.clip = common(context.clip, transformed(boundary, &context.transform)?)?;
        out.transform = context.transform.compose(&Affine::moving(boundary[0], boundary[1]));
    }
    out.transform = out.transform.compose(&own);
    Some(out)
}

/// The box that the file gives for a single line of text, if it is close enough
/// to the text itself.
fn given_box(object: &Element, context: &Context, line: &Line, has_steps: bool) -> Option<BBox> {
    let mut codes = object.elements().filter(|element| &*element.name == "TextCode");
    codes.next()?;
    if codes.next().is_some() || has_steps || line.angle % 90 != 0 || !line.size.is_finite() {
        return None;
    }
    let bbox = transformed(parse_box(object.attr("Boundary")?)?, &context.transform)?;
    let [_, top, _, bottom] = upright(bbox, line.angle);
    if bottom - top > 1.5 * line.size {
        return None;
    }
    let bbox = common(bbox, context.clip)?;
    let axis = if line.angle % 180 == 0 { 1 } else { 0 };
    let bases = || line.glyphs.iter().map(|glyph| glyph.origin[axis]);
    let spread = bases().fold(f64::MIN, f64::max) - bases().fold(f64::MAX, f64::min);
    (spread <= 0.2 * line.size).then_some(bbox)
}

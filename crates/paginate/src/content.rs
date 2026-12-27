//! What a page of a PDF file draws, read within limits: the first half of
//! DocVortex's `document/_vector_pdf.py`. Pages whose drawing instructions
//! cannot be divided are found here.

use std::collections::HashMap;
use std::ops::Range;
use std::rc::Rc;

use pdfdoc::geom::{Matrix, multiply};
use pdfobj::{Dict, File, Object, Page};

use crate::Error;
use crate::stop::{Step, Stop, invalid, limit, unmeasured, unsupported};
use crate::streams::{dict_of, inflate, is_name, is_set, numbers, read};

const MOST_BYTES: usize = 64 << 20;
pub const MOST_OPERATIONS: usize = 100_000;
const MOST_STREAMS: usize = 1024;
const MOST_GLYPHS: usize = 32_768;
const MOST_DEPTH: usize = 16;
const MOST_IN_WRAPPER: usize = 256 << 10;

pub const IDENTITY: Matrix = [1.0, 0.0, 0.0, 1.0, 0.0, 0.0];

/// An object and its number, if it has one.
#[derive(Clone)]
pub struct Node {
    pub id: Option<u32>,
    pub object: Rc<Object>,
}

impl Node {
    pub fn new(file: &File, value: &Object) -> Self {
        let mut id = None;
        let mut object = Rc::new(value.clone());
        for _ in 0..32 {
            let Object::Ref(at) = *object else { break };
            id = Some(at.0);
            object = file.object(at);
        }
        Self { id, object }
    }

    pub fn dict(&self) -> Step<&Dict> {
        self.object.dict().ok_or(Stop::Broken)
    }

    pub fn has_kind(&self, file: &File, kind: &str) -> Step<bool> {
        let dict = self.dict()?;
        if dict.has("Subtype") { Ok(is_name(&file.get(dict, "Subtype"), kind)) } else { Err(Stop::Broken) }
    }
}

/// One of the values of a dictionary that names things.
pub fn named(file: &File, dict: &Dict, operand: Option<&Object>) -> Step<Node> {
    let name = operand.and_then(Object::name).ok_or(Stop::Broken)?;
    let found = dict.0.iter().find(|(key, _)| key == name).ok_or(Stop::Broken)?;
    Ok(Node::new(file, &found.1))
}

/// Resources, with the number of the form that has them; 0 for the page.
#[derive(Clone)]
pub struct Scope {
    pub owner: u32,
    pub resources: Rc<Dict>,
}

impl Scope {
    /// Those of a form, or the ones around it if it has none.
    fn of(file: &File, node: &Node, around: &Scope) -> Self {
        let own = node.object.dict().and_then(|dict| file.get_dict(dict, "Resources"));
        own.map_or_else(|| around.clone(), |own| Scope { owner: node.id.unwrap_or_default(), resources: Rc::new(own) })
    }
}

/// What reading all streams of a page may still take.
struct Budget {
    bytes: usize,
    encoded: usize,
    streams: usize,
    glyphs: usize,
}

impl Budget {
    fn read(&mut self, file: &File, streams: &[Node], is_glyph: bool) -> Step<Vec<u8>> {
        let count = if is_glyph { &mut self.glyphs } else { &mut self.streams };
        match count.checked_sub(streams.len()) {
            Some(left) => *count = left,
            None => return limit("content_stream_count"),
        }
        let mut out = Vec::new();
        let streams: Option<Vec<_>> = streams.iter().map(|node| node.object.stream()).collect();
        for stream in streams.ok_or(Stop::Broken)? {
            let (Some(encoded), Some(most)) = (self.encoded.checked_sub(stream.raw.len()), self.bytes.checked_sub(1))
            else {
                return limit("content_byte_budget");
            };
            self.encoded = encoded;
            let filters = file.get(&stream.dict, "Filter");
            let is_text = matches!(filters.as_ref().and_then(Object::array), Some([a, b])
                if a.is_name("ASCII85Decode") && b.is_name("FlateDecode"))
                && !is_set(file.get(&stream.dict, "DecodeParms"));
            let data = if is_text {
                let zeros = stream.raw.iter().filter(|b| **b == b'z').count();
                if stream.raw.len() + 4 * zeros > MOST_BYTES {
                    return limit("ascii85_byte_budget");
                }
                if !stream.raw.ends_with(b"~>") {
                    return invalid("Ascii85 encoded byte sequences must end with ~>");
                }
                inflate(&pdfobj::ascii85(&stream.raw), most)?
            } else {
                read(file, stream, most)?
            };
            self.bytes = most - data.len();
            out.extend(data);
            out.push(b'\n');
        }
        Ok(out)
    }
}

/// What resources draw. With `fonts` also fonts whose glyphs are drawings.
fn drawings(file: &File, resources: &Dict, fonts: bool) -> Step<Vec<Node>> {
    let nodes = |key: &str| -> Vec<Node> {
        dict_of(file, resources, key).0.iter().map(|(_, value)| Node::new(file, value)).collect()
    };
    let is_type3 = |node: &Node| node.object.dict().is_some_and(|d| is_name(&file.get(d, "Subtype"), "Type3"));
    let mut out = Vec::new();
    for node in nodes("XObject") {
        if is_name(&file.get(node.dict()?, "Subtype"), "Form") {
            out.push(node);
        }
    }
    for node in nodes("Pattern") {
        if is_tiling(file, &node)? {
            out.push(node);
        }
    }
    for state in nodes("ExtGState") {
        let Some(state) = state.object.dict() else { continue };
        if let Some(mask) = file.get_dict(state, "SMask").and_then(|mask| mask.raw("G").cloned()) {
            out.push(Node::new(file, &mask));
        }
        if fonts && let Some(Object::Array(font)) = file.get(state, "Font") {
            out.extend(font.first().map(|font| Node::new(file, font)).filter(is_type3));
        }
    }
    if fonts {
        out.extend(nodes("Font").into_iter().filter(is_type3));
    }
    Ok(out)
}

fn is_tiling(file: &File, pattern: &Node) -> Step<bool> {
    Ok(file.get(pattern.dict()?, "PatternType").and_then(|kind| kind.number()) == Some(1.0))
}

/// Reads all that a page draws once, to know that it stays within limits.
struct Walk<'f> {
    file: &'f File,
    budget: Budget,
    /// How deep the drawings in a drawing go.
    depths: HashMap<u32, usize>,
    /// Those around the current one.
    around: Vec<Option<u32>>,
}

impl Walk<'_> {
    fn enter(&mut self, node: &Node, is_glyph: bool) -> Step<usize> {
        let Some(dict) = node.object.dict() else { return unmeasured("invalid_resource_stream") };
        let is_pattern = dict.has("PatternType");
        if node.id.is_some() && self.around.contains(&node.id) {
            return unmeasured(if is_pattern { "cyclic_pattern" } else { "cyclic_form" });
        }
        let known = node.id.and_then(|id| self.depths.get(&id)).copied();
        if self.around.len() + known.unwrap_or(1) > MOST_DEPTH {
            return unmeasured(if is_pattern { "pattern_depth" } else { "form_depth" });
        }
        if let Some(known) = known {
            return Ok(known);
        }
        let mut glyphs = Vec::new();
        if node.object.stream().is_some() {
            self.budget.read(self.file, std::slice::from_ref(node), is_glyph)?;
        } else if is_name(&self.file.get(dict, "Subtype"), "Type3") {
            let programs = dict_of(self.file, dict, "CharProcs");
            glyphs.extend(programs.0.iter().map(|(_, glyph)| Node::new(self.file, glyph)));
        } else {
            return unmeasured("invalid_resource_stream");
        }
        let children = drawings(self.file, &dict_of(self.file, dict, "Resources"), true)?;
        self.around.push(node.id);
        let mut depth = 0;
        let glyphs = glyphs.iter().map(|glyph| (glyph, true));
        for (child, is_glyph) in glyphs.chain(children.iter().map(|child| (child, false))) {
            depth = depth.max(self.enter(child, is_glyph)?);
        }
        self.around.pop();
        if let Some(id) = node.id {
            self.depths.insert(id, 1 + depth);
        }
        Ok(1 + depth)
    }

    fn appearance(&mut self, annotation: &Object) -> Step<()> {
        const WHY: &str = "invalid_annotation_appearance";
        let Object::Dict(annotation) = self.file.resolve(annotation) else { return unmeasured(WHY) };
        let appearance = dict_of(self.file, &annotation, "AP");
        for mode in ["N", "R", "D"] {
            let Some(state) = appearance.raw(mode).map(|state| Node::new(self.file, state)) else { continue };
            match &*state.object {
                Object::Stream(_) => drop(self.enter(&state, false)?),
                Object::Dict(states) => {
                    for (_, state) in &states.0 {
                        let state = Node::new(self.file, state);
                        if state.object.stream().is_none() {
                            return unmeasured(WHY);
                        }
                        self.enter(&state, false)?;
                    }
                }
                _ => return unmeasured(WHY),
            }
        }
        Ok(())
    }
}

/// The page's own content, after everything else has been measured.
fn measure(file: &File, page: &Dict) -> Step<Vec<u8>> {
    let budget = Budget { bytes: MOST_BYTES, encoded: MOST_BYTES, streams: MOST_STREAMS, glyphs: MOST_GLYPHS };
    let mut walk = Walk { file, budget, depths: HashMap::new(), around: Vec::new() };
    let content: Vec<Node> = match page.raw("Contents").map(|contents| Node::new(file, contents)) {
        None => Vec::new(),
        Some(node) => match &*node.object {
            Object::Array(parts) => parts.iter().map(|part| Node::new(file, part)).collect(),
            _ => vec![node],
        },
    };
    let content = walk.budget.read(file, &content, false)?;
    for node in drawings(file, &dict_of(file, page, "Resources"), true)? {
        walk.enter(&node, false)?;
    }
    match file.get(page, "Annots") {
        None => {}
        Some(Object::Array(annotations)) => {
            for annotation in &annotations {
                walk.appearance(annotation)?;
            }
        }
        Some(_) => return unmeasured("invalid_annotations"),
    }
    Ok(content)
}

pub struct Operation {
    pub operator: Vec<u8>,
    pub operands: Vec<Object>,
    /// Where it is in the content.
    pub at: Range<usize>,
}

/// What a page draws by itself.
pub struct Content {
    pub data: Vec<u8>,
    pub operations: Vec<Operation>,
}

/// Counts down the operations that may still be read.
fn spend(left: &mut usize) -> Step<()> {
    match left.checked_sub(1) {
        Some(rest) => *left = rest,
        None => return unsupported("content_operation_budget"),
    }
    Ok(())
}

/// The content of a form. That it can be read is known.
fn form_content(file: &File, form: &Node, most: usize) -> Step<Vec<u8>> {
    let mut budget = Budget { bytes: most, encoded: most, streams: 1, glyphs: 0 };
    budget.read(file, std::slice::from_ref(form), false)
}

/// Forms and where they are put.
type Placed = Vec<(Node, Matrix)>;

/// Looks for things in forms, each only once.
pub struct Forms<'f> {
    pub file: &'f File,
    /// How many operations may still be read.
    pub left: usize,
    with_text: HashMap<(Option<u32>, u32), bool>,
    wrapped: HashMap<Option<u32>, Option<Rc<Placed>>>,
}

pub fn is_show(operator: &[u8]) -> bool {
    matches!(operator, b"Tj" | b"TJ" | b"'" | b"\"")
}

/// Why a scan of a form ended.
enum Scan {
    Done,
    Stop(Stop),
}

impl From<Stop> for Scan {
    fn from(stop: Stop) -> Self {
        Scan::Stop(stop)
    }
}

impl<'f> Forms<'f> {
    pub fn new(file: &'f File, left: usize) -> Self {
        Self { file, left, with_text: HashMap::new(), wrapped: HashMap::new() }
    }

    pub fn spend(&mut self) -> Step<()> {
        spend(&mut self.left)
    }

    pub fn has_text(&mut self, form: &Node, around: &Scope) -> Step<bool> {
        self.has_text_in(form, around, &mut Vec::new())
    }

    fn has_text_in(&mut self, form: &Node, around: &Scope, above: &mut Vec<(Option<u32>, u32)>) -> Step<bool> {
        let file = self.file;
        let own = form.object.dict().and_then(|dict| file.get_dict(dict, "Resources"));
        let scope = Scope::of(file, form, around);
        let key = (form.id, scope.owner);
        if above.contains(&key) || above.len() >= MOST_DEPTH {
            return unsupported("cyclic_or_deep_form");
        }
        if let Some(known) = self.with_text.get(&key) {
            return Ok(*known);
        }
        above.push(key);
        let content = form_content(file, form, MOST_BYTES)?;
        let scan = pdfobj::operations_until(&content, |operator, operands, _| {
            self.spend()?;
            if operator == b"BT" || is_show(operator) {
                return Err(Scan::Done);
            }
            if operator == b"Do" && own.is_none() {
                let child = named(file, &dict_of(file, &scope.resources, "XObject"), operands.first())?;
                if child.has_kind(file, "Form")? && self.has_text_in(&child, &scope, above)? {
                    return Err(Scan::Done);
                }
            }
            Ok(())
        });
        drop(content);
        let mut found = match scan {
            Err(Scan::Stop(stop)) => return Err(stop),
            Err(Scan::Done) => true,
            Ok(()) => false,
        };
        if !found {
            for child in drawings(file, &own.unwrap_or_default(), false)? {
                if self.has_text_in(&child, &scope, above)? {
                    found = true;
                    break;
                }
            }
        }
        above.pop();
        self.with_text.insert(key, found);
        Ok(found)
    }

    /// The forms in a form that does nothing but place them.
    pub fn unwrapped(&mut self, form: &Node) -> Step<Option<Rc<Placed>>> {
        if let Some(known) = self.wrapped.get(&form.id) {
            return Ok(known.clone());
        }
        let found = self.unwrap(form)?.map(Rc::new);
        self.wrapped.insert(form.id, found.clone());
        Ok(found)
    }

    fn unwrap(&mut self, form: &Node) -> Step<Option<Placed>> {
        let file = self.file;
        let dict = form.dict()?;
        let objects = dict_of(file, &dict_of(file, dict, "Resources"), "XObject");
        if dict.has("Group") || dict.has("OC") || objects.0.is_empty() {
            return Ok(None);
        }
        let bbox = form_box(file, dict)?;
        let content = match form_content(file, form, MOST_IN_WRAPPER) {
            Err(Stop::Fatal(Error::Limit(_))) => return Ok(None),
            content => content?,
        };
        let mut matrix = IDENTITY;
        let mut stack = Vec::new();
        let mut children = Vec::new();
        // the steps `re h W n` of a clip to the form's own box
        let mut clip = 0;
        let mut count = 0;
        let scan = pdfobj::operations_until(&content, |operator, operands, _| {
            self.spend()?;
            count += 1;
            if count > 4096 {
                return Err(Scan::Done);
            }
            match (clip, operator) {
                (1, b"h") => clip = 2,
                (1 | 2, b"W" | b"W*") => clip = 3,
                (3, b"n") => clip = 0,
                (1.., _) => return Err(Scan::Done),
                (_, b"q") if stack.len() < 256 => stack.push(matrix),
                (_, b"Q") if !stack.is_empty() => matrix = stack.pop().unwrap_or(IDENTITY),
                (_, b"cm") => matrix = multiply(&numbers(&operands)?, &matrix),
                (_, b"re") if matrix == IDENTITY => {
                    let [x, y, w, h] = numbers(&operands)?;
                    if normalized([x, y, x + w, y + h]) != bbox {
                        return Err(Scan::Done);
                    }
                    clip = 1;
                }
                (_, b"Do") => {
                    let child = named(file, &objects, operands.first())?;
                    if !child.has_kind(file, "Form")? {
                        return Err(Scan::Done);
                    }
                    children.push((child, matrix));
                }
                _ => return Err(Scan::Done),
            }
            Ok(())
        });
        match scan {
            Err(Scan::Stop(stop)) => Err(stop),
            Ok(()) if !children.is_empty() && stack.is_empty() && clip == 0 => Ok(Some(children)),
            _ => Ok(None),
        }
    }
}

/// With its corners in order.
pub fn normalized([x0, y0, x1, y1]: [f64; 4]) -> [f64; 4] {
    [x0.min(x1), y0.min(y1), x0.max(x1), y0.max(y1)]
}

pub fn resolved(file: &File, dict: &Dict, key: &str) -> Step<Vec<Object>> {
    let value = file.get(dict, key).ok_or(Stop::Broken)?;
    Ok(value.array().ok_or(Stop::Broken)?.iter().map(|v| file.resolve(v)).collect())
}

pub fn form_box(file: &File, form: &Dict) -> Step<[f64; 4]> {
    Ok(normalized(numbers(&resolved(file, form, "BBox")?)?))
}

/// The optional content of a file, `None` if it has none.
pub fn layers(file: &File) -> Option<Object> {
    let root = file.get_dict(&file.trailer, "Root")?;
    root.raw("OCProperties").filter(|value| file.resolve(value) != Object::Null).cloned()
}

/// Whether some layers may be hidden when the file is shown or printed.
pub fn has_hidden_layers(file: &File) -> bool {
    let Some(properties) = layers(file) else { return false };
    let Object::Dict(properties) = file.resolve(&properties) else { return true };
    let Some(Object::Dict(default)) = file.get(&properties, "D") else { return true };
    let is_on = !default.has("BaseState") || is_name(&file.get(&default, "BaseState"), "ON");
    if !is_on || ["OFF", "RBGroups", "AS"].iter().any(|key| is_set(file.get(&default, key))) {
        return true;
    }
    let groups = match file.get(&properties, "OCGs") {
        Some(Object::Array(groups)) => groups,
        None | Some(Object::Null) => return false,
        Some(_) => return true,
    };
    groups.iter().any(|group| {
        let Object::Dict(group) = file.resolve(group) else { return true };
        let usage = dict_of(file, &group, "Usage");
        let is_off = |key: &str, state: &str| is_name(&file.get(&dict_of(file, &usage, key), state), "OFF");
        is_off("View", "ViewState") || is_off("Print", "PrintState")
    })
}

pub fn rotation(file: &File, page: &Dict) -> Step<i64> {
    match file.get(page, "Rotate") {
        None => Ok(0),
        Some(value) => Ok(value.number().ok_or(Stop::Broken)?.rem_euclid(360.0) as i64),
    }
}

/// Whether an annotation is a link without a border, which is not seen.
fn is_unseen(file: &File, annotation: &Object) -> Step<bool> {
    let Object::Dict(annotation) = file.resolve(annotation) else { return Err(Stop::Broken) };
    let border = file.get(&annotation, "Border");
    let has_no_width = border.as_ref().and_then(Object::array).is_some_and(|border| {
        matches!(border.len(), 3 | 4) && border.iter().all(|v| v.number().is_some()) && border[2].number() == Some(0.0)
    });
    let is_plain = match file.get(&annotation, "BS") {
        None => has_no_width,
        Some(Object::Dict(style)) => {
            file.get(&style, "W").and_then(|w| w.number()) == Some(0.0) && (border.is_none() || has_no_width)
        }
        Some(_) => false,
    };
    let is_link = is_name(&file.get(&annotation, "Subtype"), "Link");
    Ok(is_link && dict_of(file, &annotation, "AP").0.is_empty() && is_plain)
}

/// Reads what a page draws. [`Stop::Unsupported`] if it cannot be divided as
/// it is, [`Stop::Unmeasured`] if it cannot be told how much it draws.
pub fn read_content(file: &File, page: &Page) -> Step<Content> {
    let page = &page.dict;
    let data = measure(file, page)?;
    if has_hidden_layers(file) {
        return unsupported("document_layers");
    }
    if page.has("Group") {
        return unsupported("page_group");
    }
    let resources = dict_of(file, page, "Resources");
    let patterns = dict_of(file, &resources, "Pattern");
    let mut forms = Forms::new(file, MOST_OPERATIONS);
    if !patterns.0.is_empty() {
        if rotation(file, page)? != 0 {
            return unsupported("rotated_pattern");
        }
        let scope = Scope { owner: 0, resources: Rc::new(resources) };
        for (_, pattern) in &patterns.0 {
            let pattern = Node::new(file, pattern);
            if is_tiling(file, &pattern)? && forms.has_text(&pattern, &scope)? {
                return unsupported("text_in_pattern");
            }
        }
    }
    let mut operations = Vec::new();
    pdfobj::operations_until(&data, |operator, operands, at| {
        forms.spend()?;
        operations.push(Operation { operator: operator.to_vec(), operands, at });
        Step::Ok(())
    })?;
    if let Some(Object::Array(annotations)) = file.get(page, "Annots") {
        for annotation in &annotations {
            if !is_unseen(file, annotation)? {
                return unsupported("annotation_appearance");
            }
        }
    }
    Ok(Content { data, operations })
}

//! The marked content of a page: which part of the structure tree each drawn
//! object belongs to. The port of `marked_content.py`.

use std::collections::{HashMap, HashSet};
use std::fmt;

use docvortex_pdfium::marked_content;
use pdfium::{PAGEOBJ_FORM, PAGEOBJ_IMAGE, PAGEOBJ_PATH, Page};
use pdfobj::{Dict, File, Id, Object};

use crate::geom::{self, BBox, Frame, IDENTITY, Matrix};
use crate::objects::{self, Raw, addresses};
use crate::text::PageText;
use crate::{Document, forms};

const MAX_DEPTH: usize = 64;
const MOST_OBJECTS: usize = 1_000_000;

/// The content stream that numbers of marked content count in.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Stream {
    /// `None` for a page that is not in the file.
    Page(Option<usize>),
    Object(Id),
    /// A form that is no object of its own, by its place on the page.
    Form(Vec<usize>),
}

impl fmt::Display for Stream {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Page(Some(index)) => write!(f, "page:{index}"),
            Self::Page(None) => write!(f, "page:None"),
            Self::Object((number, generation)) => write!(f, "{number}:{generation}"),
            Self::Form(path) => write!(f, "form:{path:?}"),
        }
    }
}

/// A mark on an object.
#[derive(Clone, Debug, PartialEq)]
pub struct Mark {
    pub is_artifact: bool,
    /// The text that stands for everything with this mark.
    pub actual_text: Option<String>,
    /// Which mark it is, and in which instance of which form it stands.
    pub instance: (usize, Vec<usize>),
}

/// An object as it is drawn on the page.
#[derive(Clone, Debug, PartialEq)]
pub struct MarkedObject {
    pub index: usize,
    /// As PDFium numbers them.
    pub kind: i32,
    pub stream: Stream,
    /// The numbers of the forms that it stands in.
    pub occurrence: Vec<usize>,
    /// The number of its marked content; negative if it has none.
    pub mcid: i32,
    pub bbox: Option<BBox>,
    /// Places in the characters of the page.
    pub chars: Vec<usize>,
    /// Its number among the paths.
    pub path: Option<usize>,
    pub is_artifact: bool,
    pub marks: Vec<Mark>,
}

/// The place of an annotation and where it leads.
pub type Annotation = (BBox, Option<String>);

pub struct MarkedPage {
    pub size: [f64; 2],
    pub objects: Vec<MarkedObject>,
    /// All text, also what cannot be seen.
    pub text: PageText,
    pub annotations: HashMap<Id, Annotation>,
}

struct Seen {
    raw: Raw,
    kind: i32,
    occurrence: Vec<usize>,
    parent: Option<usize>,
    bbox: Option<BBox>,
    path: Option<usize>,
}

struct Walk<'a> {
    page: &'a Page,
    frame: &'a Frame,
    seen: Vec<Seen>,
    paths: usize,
}

/// The objects of the page, or of a form, in the order they are drawn.
fn contents(page: &Page, form: Option<Raw>) -> Vec<Raw> {
    let fns = page.fns();
    // SAFETY: the page is open, and the form is one of its objects.
    unsafe {
        let count = form.map_or_else(|| (fns.FPDFPage_CountObjects)(page.raw()), |f| (fns.FPDFFormObj_CountObjects)(f));
        let get = |i: i32| match form {
            Some(form) => (fns.FPDFFormObj_GetObject)(form, i as _),
            None => (fns.FPDFPage_GetObject)(page.raw(), i),
        };
        (0..count).map(get).filter(|raw| !raw.is_null()).collect()
    }
}

impl Walk<'_> {
    /// `None` if there is too much.
    fn container(
        &mut self,
        form: Option<Raw>,
        at: &[usize],
        matrix: &Matrix,
        parent: Option<usize>,
        clip: Option<BBox>,
    ) -> Option<()> {
        if at.len() >= MAX_DEPTH {
            return None;
        }
        let fns = self.page.fns();
        let mut forms = 0;
        for raw in contents(self.page, form) {
            if self.seen.len() >= MOST_OBJECTS {
                return None;
            }
            // SAFETY: `raw` is an object of the open page.
            let kind = unsafe { (fns.FPDFPageObj_GetType)(raw) };
            let clip = objects::clip_bounds(fns, raw, matrix, clip);
            let own = objects::matrix(fns, raw);
            let seen = if kind == PAGEOBJ_IMAGE {
                own.and_then(|m| objects::image_box(&geom::multiply(&m, matrix), self.frame))
            } else {
                let turn = |b| geom::turned(b, |p| self.frame.point(geom::apply(p, matrix)));
                objects::object_bounds(fns, raw).map(turn)
            };
            let bbox = seen.and_then(|b| objects::clipped(b, clip, self.frame));
            let index = self.seen.len();
            let path = (kind == PAGEOBJ_PATH).then_some(self.paths);
            self.paths += usize::from(path.is_some());
            self.seen.push(Seen { raw, kind, occurrence: at.to_vec(), parent, bbox, path });
            if kind == PAGEOBJ_FORM {
                let mut inside = at.to_vec();
                inside.push(forms);
                forms += 1;
                let combined = geom::multiply(&own.unwrap_or(IDENTITY), matrix);
                self.container(Some(raw), &inside, &combined, Some(index), clip)?;
            }
        }
        Some(())
    }
}

/// All objects of a page in the order in which [`MarkedObject::index`] counts.
pub fn handles(page: &Page) -> Vec<(Raw, i32)> {
    fn add(page: &Page, form: Option<Raw>, depth: usize, out: &mut Vec<(Raw, i32)>) {
        if depth >= MAX_DEPTH {
            return;
        }
        for raw in contents(page, form) {
            // SAFETY: `raw` is an object of the open page.
            let kind = unsafe { (page.fns().FPDFPageObj_GetType)(raw) };
            out.push((raw, kind));
            if kind == PAGEOBJ_FORM {
                add(page, Some(raw), depth + 1, out);
            }
        }
    }
    let mut out = Vec::new();
    add(page, None, 0, &mut out);
    out
}

/// The marks on each object and the number of its marked content.
fn read_marks(page: &Page, objects: &[Seen]) -> Option<Vec<(i32, Vec<Mark>)>> {
    let fns = page.fns();
    let functions = addresses![fns;
        FPDFPageObj_GetMarkedContentID, FPDFPageObj_CountMarks, FPDFPageObj_GetMark,
        FPDFPageObjMark_GetName, FPDFPageObjMark_GetParamBlobValue, FPDFPageObjMark_GetParamIntValue,
    ];
    let handles = objects.iter().map(|o| o.raw as usize).collect();
    // SAFETY: the functions are PDFium's own, and the page is open.
    let (marks, records) = unsafe { marked_content::read(functions, handles) }.ok()?;
    let marks: Vec<(bool, Option<String>, usize)> = marks
        .into_iter()
        .map(|(name, _, actual, _, _, _, id)| (name == "Artifact", actual.map(|text| pdfobj::text(&text)), id))
        .collect();
    let read = |((mcid, own), object): ((i32, Vec<usize>), &Seen)| {
        let mark = |i: usize| {
            let (is_artifact, actual_text, id) = marks[i].clone();
            Mark { is_artifact, actual_text, instance: (id, object.occurrence.clone()) }
        };
        (mcid, own.into_iter().map(mark).collect())
    };
    Some(records.into_iter().zip(objects).map(read).collect())
}

/// The content streams of the forms that the page draws, by their places.
struct Streams<'a> {
    file: &'a File,
    found: HashMap<Vec<usize>, Stream>,
}

impl Streams<'_> {
    fn walk(&mut self, content: &[u8], resources: &Dict, at: &[usize], active: &[Stream]) {
        if at.len() >= MAX_DEPTH {
            return;
        }
        let objects = self.file.get_dict(resources, "XObject").unwrap_or_default();
        let mut index = 0;
        for name in forms::drawn(content) {
            let Some((_, reference)) = objects.0.iter().find(|(key, _)| *key == name) else { continue };
            let object = self.file.resolve(reference);
            let Some(dict) = object.dict() else { continue };
            if !self.file.get(dict, "Subtype").is_some_and(|s| s.is_name("Form")) {
                continue;
            }
            let mut path = at.to_vec();
            path.push(index);
            index += 1;
            let stream = match reference {
                Object::Ref(id) => Stream::Object(*id),
                _ => Stream::Form(path.clone()),
            };
            self.found.insert(path.clone(), stream.clone());
            if active.contains(&stream) {
                continue;
            }
            let Some(content) = object.stream().and_then(|s| self.file.decode(s)) else { continue };
            let inner = self.file.get_dict(dict, "Resources");
            let mut active = active.to_vec();
            active.push(stream);
            self.walk(&content, inner.as_ref().unwrap_or(resources), &path, &active);
        }
    }
}

fn annotations(file: &File, page: &Dict, frame: &Frame) -> HashMap<Id, Annotation> {
    let mut found = HashMap::new();
    let list = file.get(page, "Annots");
    for reference in list.as_ref().and_then(Object::array).unwrap_or_default() {
        let Object::Ref(id) = reference else { continue };
        let object = file.resolve(reference);
        let Some(annotation) = object.dict() else { continue };
        let Some(rect) = file.numbers(annotation, "Rect").and_then(|r| BBox::try_from(r).ok()) else { continue };
        let target = file.get_dict(annotation, "A").and_then(|a| file.get(&a, "URI")).and_then(|uri| match uri {
            Object::Str(text) => Some(pdfobj::text(&text)),
            _ => None,
        });
        found.insert(*id, (frame.visual(rect), target.filter(|t| !t.is_empty())));
    }
    found
}

impl Document {
    /// `None` if the page's content cannot be tied to the structure.
    pub fn read_marked(&self, index: usize) -> Option<MarkedPage> {
        let page = self.pdf.page(index).ok()?;
        let (file, source) = self.source(index)?;
        let mut streams = Streams { file, found: HashMap::new() };
        let resources = file.get_dict(source, "Resources").unwrap_or_default();
        streams.walk(&file.content(source).unwrap_or_default(), &resources, &[], &[]);

        let frame = Self::frame(&page).ok()?;
        let mut walk = Walk { page: &page, frame: &frame, seen: Vec::new(), paths: 0 };
        walk.container(None, &[], &IDENTITY, None, None)?;
        let seen = walk.seen;
        let marks = read_marks(&page, &seen)?;

        let text_page = page.text_page().ok()?;
        let text = self.text_with(&page, &text_page, &frame, index, None).ok()??;
        let by_address = seen.iter().enumerate().map(|(i, o)| (o.raw as usize, i)).collect();
        let owners = forms::character_owners(&text_page, by_address);
        let mut chars = vec![Vec::new(); seen.len()];
        let mut previous = None;
        for (i, c) in text.snapshot.chars.iter().enumerate() {
            let is_blank = c.text.chars().all(pyext::is_space);
            let mut owner = c.sources.iter().find_map(|s| owners.get(*s).copied().flatten());
            if owner.is_none() && (c.generated == Some(true) || is_blank) {
                owner = previous;
            }
            match owner {
                Some(owner) => chars[owner].push(i),
                None if !is_blank => return None,
                None => {}
            }
            previous = owner;
        }

        let mut objects: Vec<MarkedObject> = Vec::with_capacity(seen.len());
        for (i, ((seen, (mut mcid, own)), chars)) in seen.into_iter().zip(marks).zip(chars).enumerate() {
            let parent = seen.parent.map(|p| &objects[p]);
            let mut marks = parent.map(|p| p.marks.clone()).unwrap_or_default();
            let inherited: HashSet<usize> = marks.iter().map(|m| m.instance.0).collect();
            marks.extend(own.into_iter().filter(|m| !inherited.contains(&m.instance.0)));
            let mut stream = streams.found.get(&seen.occurrence).cloned().unwrap_or(Stream::Page(Some(index)));
            if let Some(parent) = parent.filter(|p| mcid < 0 && p.mcid >= 0) {
                (mcid, stream) = (parent.mcid, parent.stream.clone());
            }
            objects.push(MarkedObject {
                index: i,
                kind: seen.kind,
                stream,
                occurrence: seen.occurrence,
                mcid,
                bbox: seen.bbox,
                chars,
                path: seen.path,
                is_artifact: marks.iter().any(|m| m.is_artifact) || parent.is_some_and(|p| p.is_artifact),
                marks,
            });
        }
        Some(MarkedPage { size: frame.size(), objects, text, annotations: annotations(file, source, &frame) })
    }
}

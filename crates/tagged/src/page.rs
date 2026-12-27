//! A page as the structure sees it: drawn objects with their characters.

use std::collections::HashMap;
use std::sync::Arc;

use native::geom::{self, BBox, Size};
use native::model::{Char, chars_of};
use pdfdoc::Document;
use pdfdoc::marks::{Annotation, Mark, Stream};
use pdfium::{PAGEOBJ_IMAGE, PAGEOBJ_PATH, PAGEOBJ_TEXT};
use pdfobj::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Text,
    Path,
    Image,
    Shading,
    Form,
}

/// An object as it is drawn on the page.
#[derive(Clone, Debug)]
pub struct Object {
    /// Its number, in the order in which the page is painted.
    pub index: usize,
    pub kind: Kind,
    pub stream: Stream,
    pub occurrence: Vec<usize>,
    /// The number of its marked content; negative if it has none.
    pub mcid: i64,
    pub bbox: Option<BBox>,
    pub chars: Vec<Arc<Char>>,
    /// Its number among the paths.
    pub path: Option<usize>,
    /// It is no part of the content, such as a header.
    pub is_artifact: bool,
    pub marks: Vec<Mark>,
}

impl Object {
    pub fn has_text(&self) -> bool {
        self.chars.iter().any(|c| c.has_text())
    }
}

pub struct Page {
    pub index: usize,
    pub size: Size,
    pub objects: Vec<Arc<Object>>,
    pub chars: Vec<Arc<Char>>,
    pub annotations: HashMap<Id, Annotation>,
    /// Its content could be tied to the structure.
    pub is_available: bool,
}

impl Page {
    pub fn empty(document: &Document, index: usize) -> Self {
        Self {
            index,
            size: document.page_size(index).unwrap_or_default(),
            objects: Vec::new(),
            chars: Vec::new(),
            annotations: HashMap::new(),
            is_available: false,
        }
    }

    pub fn read(document: &Document, index: usize) -> Self {
        let Some(marked) = document.read_marked(index) else { return Self::empty(document, index) };
        let chars = chars_of(marked.text.snapshot);
        let object = |o: pdfdoc::marks::MarkedObject| {
            let kind = match o.kind {
                PAGEOBJ_TEXT => Kind::Text,
                PAGEOBJ_PATH => Kind::Path,
                PAGEOBJ_IMAGE => Kind::Image,
                pdfium::PAGEOBJ_FORM => Kind::Form,
                _ => Kind::Shading,
            };
            Arc::new(Object {
                index: o.index,
                kind,
                stream: o.stream,
                occurrence: o.occurrence,
                mcid: o.mcid.into(),
                bbox: o.bbox,
                chars: o.chars.into_iter().map(|i| chars[i].clone()).collect(),
                path: o.path,
                is_artifact: o.is_artifact,
                marks: o.marks,
            })
        };
        let objects = marked.objects.into_iter().map(object).collect();
        Self { index, size: marked.size, objects, chars, annotations: marked.annotations, is_available: true }
    }
}

/// The box around objects that have one.
pub fn hull<'a>(objects: impl IntoIterator<Item = &'a Arc<Object>>) -> Option<BBox> {
    let boxes: Vec<BBox> = objects.into_iter().filter_map(|o| geom::valid(o.bbox?)).collect();
    geom::hull(&boxes)
}

/// The box in shares of the page, if some of it is on the page.
pub fn normalized(bbox: &BBox, [width, height]: Size) -> Option<BBox> {
    let share = |value: f64, whole: f64| (value / whole).min(1.0).max(0.0);
    let [left, top, right, bottom] = *bbox;
    let bbox = [share(left, width), share(top, height), share(right, width), share(bottom, height)];
    (bbox[2] > bbox[0] && bbox[3] > bbox[1]).then_some(bbox)
}

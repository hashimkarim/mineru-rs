//! What is known of a page before its blocks are looked for.

use std::collections::BTreeSet;
use std::sync::Arc;

use pdfdoc::forms::FormInfo;
use pdfdoc::images::ImageInfo;
use pdfdoc::paths::PathInfo;

use crate::geom::{BBox, Size};
use crate::model::{Char, Id, Line, Lines, Rule};
use crate::risk::Summary;

/// Values by box, in the order they came.
#[derive(Clone, Debug)]
pub struct BoxMap<T>(Vec<(BBox, T)>);

impl<T> Default for BoxMap<T> {
    fn default() -> Self {
        Self(Vec::new())
    }
}

impl<T> BoxMap<T> {
    pub fn get(&self, bbox: &BBox) -> Option<&T> {
        self.0.iter().find(|(key, _)| key == bbox).map(|(_, value)| value)
    }

    pub fn contains(&self, bbox: &BBox) -> bool {
        self.get(bbox).is_some()
    }

    pub fn insert(&mut self, bbox: BBox, value: T) {
        match self.0.iter_mut().find(|(key, _)| *key == bbox) {
            Some((_, old)) => *old = value,
            None => self.0.push((bbox, value)),
        }
    }

    pub fn remove(&mut self, bbox: &BBox) -> Option<T> {
        let at = self.0.iter().position(|(key, _)| key == bbox)?;
        Some(self.0.remove(at).1)
    }

    pub fn iter(&self) -> impl Iterator<Item = (&BBox, &T)> {
        self.0.iter().map(|(key, value)| (key, value))
    }

    pub fn retain(&mut self, mut test: impl FnMut(&BBox, &T) -> bool) {
        self.0.retain(|(key, value)| test(key, value));
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn len(&self) -> usize {
        self.0.len()
    }
}

impl<T> FromIterator<(BBox, T)> for BoxMap<T> {
    fn from_iter<I: IntoIterator<Item = (BBox, T)>>(items: I) -> Self {
        let mut map = Self::default();
        items.into_iter().for_each(|(key, value)| map.insert(key, value));
        map
    }
}

/// The columns of a table at the end of a page, for the next page.
#[derive(Clone, Debug, PartialEq)]
pub struct ContinuationGrid {
    pub page: usize,
    pub angle: i32,
    pub positions: Vec<f64>,
    pub tolerance: f64,
}

#[derive(Clone, Default, Debug)]
pub struct Source {
    pub size: Size,
    pub index: usize,
    /// All lines, also those that are no longer in `ids`.
    pub lines: Lines,
    pub ids: Vec<Id>,
    pub chars: Vec<Arc<Char>>,
    pub rules: Vec<Rule>,
    pub images: Vec<BBox>,
    pub signatures: Vec<BBox>,
    pub form_boxes: Vec<BBox>,
    pub paths: Vec<PathInfo>,
    /// Where the journal's name and the like are.
    pub publications: Vec<BBox>,
    pub forms: Vec<FormInfo>,
    /// Forms that hold nothing but a watermark or a background.
    pub discarded_forms: BTreeSet<usize>,
    /// The characters and paths that belong to a form's box.
    pub form_chars: BoxMap<BTreeSet<usize>>,
    pub form_paths: BoxMap<BTreeSet<usize>>,
    /// Forms as large as the page that are figures nevertheless.
    pub retained_forms: Vec<BBox>,
    pub is_text_uncertain: bool,
    pub previous_grid: Option<ContinuationGrid>,
    /// Text that the file's own structure vouches for.
    pub trusted: Vec<BBox>,
    /// Images whose labels stand beside them, with the box around both.
    pub callouts: BoxMap<BBox>,
    /// The caption of an image that is repeated throughout the document.
    pub captions: BoxMap<(BBox, String)>,
    /// What the images at the top and bottom of the page show, if the document is long
    /// enough for them to repeat.
    pub fingerprints: Option<BoxMap<[u8; 32]>>,
    /// How much is drawn on it.
    pub drawings: Option<Summary>,
    /// Images that are made of several.
    pub composites: Vec<ImageInfo>,
    /// Images so large that others lie on them.
    pub inset_bases: Vec<BBox>,
}

impl Source {
    /// The lines that are still on the page.
    pub fn lines(&self) -> Vec<&Line> {
        self.lines.view(&self.ids)
    }
}

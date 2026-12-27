//! What the PDF itself shows on a page, read only when it is asked for.

use std::cell::OnceCell;
use std::sync::Arc;

use docvortex_core::text_pipeline::{self, TextChar};
use pdfdoc::paths::{Line, Orientation, PathInfo};

use crate::geom::{BBox, Size};
use crate::lines::unicode_properties;
use crate::model::Char;
use crate::overlays::Reader;

/// Lines and shapes as they are drawn.
#[derive(Clone, Debug, Default)]
pub struct Drawings {
    pub lines: Vec<Line>,
    pub paths: Vec<PathInfo>,
}

impl Drawings {
    pub fn horizontal(&self) -> impl Iterator<Item = &BBox> {
        self.lines.iter().filter(|l| l.orientation == Orientation::Horizontal).map(|l| &l.bbox)
    }

    pub fn vertical(&self) -> impl Iterator<Item = &BBox> {
        self.lines.iter().filter(|l| l.orientation == Orientation::Vertical).map(|l| &l.bbox)
    }
}

/// Characters of one font.
pub struct SourceSpan {
    pub text: String,
    pub rotation: f64,
    pub chars: Vec<Arc<Char>>,
}

/// A line of text before any step of the analysis.
pub struct SourceLine {
    pub bbox: BBox,
    pub rotation: f64,
    pub spans: Vec<SourceSpan>,
}

impl SourceLine {
    pub fn text(&self) -> String {
        self.spans.iter().map(|span| &*span.text).collect()
    }

    pub fn chars(&self) -> impl Iterator<Item = &Arc<Char>> {
        self.spans.iter().flat_map(|span| &span.chars)
    }
}

pub struct Proof<'a> {
    pub size: Size,
    reader: &'a dyn Reader,
    page: usize,
    drawings: OnceCell<Drawings>,
    lines: OnceCell<Vec<SourceLine>>,
}

impl<'a> Proof<'a> {
    pub fn new(size: Size, page: usize, reader: &'a dyn Reader) -> Self {
        Self { size, reader, page, drawings: OnceCell::new(), lines: OnceCell::new() }
    }

    pub fn drawings(&self) -> &Drawings {
        self.drawings.get_or_init(|| self.reader.drawings(self.page))
    }

    pub fn lines(&self) -> &[SourceLine] {
        self.lines.get_or_init(|| group(&self.reader.chars(self.page)))
    }
}

fn group(chars: &[Arc<Char>]) -> Vec<SourceLine> {
    let record = |c: &Arc<Char>| TextChar {
        bbox: c.bbox,
        text: c.text.to_string(),
        rotation: c.rotation,
        font_id: c.font.id,
        font_size: Some(c.font.size),
        signature_id: None,
        font_weight: None,
    };
    let records: Vec<TextChar> = chars.iter().map(record).collect();
    let lines = text_pipeline::group_text_lines(&records, 0.7, 0.1, &unicode_properties(&records));
    let span = |s: text_pipeline::TextSpan| SourceSpan {
        text: s.text,
        rotation: chars[s.start].rotation,
        chars: chars[s.start..s.end].to_vec(),
    };
    let line = |l: text_pipeline::TextLine| SourceLine {
        bbox: l.bbox,
        rotation: chars[l.spans[0].start].rotation,
        spans: l.spans.into_iter().map(span).collect(),
    };
    lines.into_iter().map(line).collect()
}

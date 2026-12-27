//! What the text of a page is made of, for blocks that something else found:
//! the port of DocVortex's `analyzers/pdf.py`.

use std::sync::Arc;

use docvortex_core::text_pipeline::{self, TextChar};
use pdfdoc::Document;
use pdfdoc::links::Link;
use pdfdoc::paths::PathInfo;

use crate::geom::{self, BBox, Size};
use crate::model::{Char, Line, Lines, Rule, chars_of};
use crate::output::Output;
use crate::pipeline::Evidence;
use crate::recover::{Input, engine};
use crate::scripts::{self, ScriptLine};
use crate::tables::styles;
use crate::{evidence, inline, lines, merging, spatial};

/// The page's text may run in any of these directions.
pub const ANGLES: [f64; 4] = [0.0, 90.0, 180.0, 270.0];

/// What the file itself says about a page.
pub struct PageSource {
    pub size: Size,
    pub rotation: i32,
    /// Characters PDFium's text page has.
    pub raw_count: usize,
    /// The visible ones.
    pub chars: Vec<Arc<Char>>,
    /// Characters whose value the file does not give.
    pub unmapped: Vec<usize>,
    rules: Vec<Rule>,
    paths: Vec<PathInfo>,
    links: Vec<Link>,
}

/// Characters on one line, as they follow each other in the file.
pub struct Run {
    pub bbox: BBox,
    /// In radians.
    pub rotation: f64,
    pub text: String,
    pub chars: Vec<Arc<Char>>,
}

impl PageSource {
    /// A page of which the file says nothing.
    pub fn empty(size: Size) -> Self {
        let (chars, unmapped) = Default::default();
        let (rules, paths, links) = Default::default();
        Self { size, rotation: 0, raw_count: 0, chars, unmapped, rules, paths, links }
    }

    pub fn read(document: &Document, index: usize) -> pdfium::Result<Self> {
        let page = document.read_page(index)?;
        let raw_count = page.text.as_ref().map_or(0, |text| text.raw_count);
        let (chars, unmapped) = page.text.map(|text| (chars_of(text.snapshot), text.unmapped)).unwrap_or_default();
        Ok(Self {
            size: page.size,
            rotation: page.rotation,
            raw_count,
            chars,
            unmapped,
            rules: lines::rules_of(&page.lines),
            paths: page.paths,
            links: page.links,
        })
    }

    /// The table in `bbox` as HTML. `None` if its rows and columns are in
    /// doubt.
    pub fn recover(&self, bbox: BBox, angle: i32) -> Option<String> {
        let input = Input { bbox, page: self.size, angle, chars: &self.chars, rules: &self.rules, paths: &self.paths };
        let html = engine::recover(&input).map(|table| styles::html(&table, &input, styles::Options::default()));
        html.filter(|html| !pyext::strip(html).is_empty())
    }

    pub fn runs(&self) -> Vec<Run> {
        let record = |c: &Arc<Char>| TextChar {
            bbox: c.bbox,
            text: c.text.to_string(),
            rotation: c.rotation,
            font_id: c.font.id,
            font_size: Some(c.font.size),
            signature_id: None,
            font_weight: None,
        };
        let records: Vec<TextChar> = self.chars.iter().map(record).collect();
        let unicode = lines::unicode_properties(&records);
        let run = |line: text_pipeline::TextLine| Run {
            bbox: line.bbox,
            rotation: line.rotation,
            chars: line.spans.iter().flat_map(|s| self.chars[s.start..s.end].iter().cloned()).collect(),
            text: line.spans.into_iter().map(|s| s.text).collect(),
        };
        text_pipeline::group_text_lines(&records, 0.7, 0.1, &unicode).into_iter().map(run).collect()
    }

    /// Looks at the text that runs in one of the directions `angles`. Lines
    /// are not joined across `tables`.
    pub fn into_text(self, tables: &[BBox], angles: &[f64]) -> PageText {
        let size = self.size;
        let lines = lines::build_at(&self.chars, size, self.rotation, angles);
        let evidence = Evidence {
            styles: evidence::styles(&lines, &self.rules),
            links: evidence::links(&lines, &self.links),
            spacing: Vec::new(),
        };
        let mut joined = Lines::new(lines.clone());
        let ids: Vec<usize> = joined.ids().collect();
        let ids = merging::join_all(&mut joined, &ids, size, tables);
        let all: Vec<&Char> = self.chars.iter().map(|c| &**c).collect();
        let scripts = scripts::find(&joined.view(&ids), &all, &self.rules, size);
        PageText { source: self, lines, evidence, scripts }
    }
}

pub struct PageText {
    pub source: PageSource,
    pub lines: Vec<Line>,
    pub evidence: Evidence,
    scripts: Vec<ScriptLine>,
}

impl PageText {
    /// Says nothing about the text.
    pub fn silent(source: PageSource) -> Self {
        Self { source, lines: Vec::new(), evidence: Evidence::default(), scripts: Vec::new() }
    }

    /// Reads the visible text of a page. Lines are not joined across `tables`.
    pub fn read(document: &Document, index: usize, tables: &[BBox]) -> pdfium::Result<Self> {
        Ok(PageSource::read(document, index)?.into_text(tables, &ANGLES))
    }

    /// A table as HTML; if its rows and columns are in doubt, its text as it
    /// stands on the page.
    pub fn table(&self, bbox: BBox, angle: i32) -> String {
        self.source.recover(bbox, angle).unwrap_or_else(|| spatial::table_text(&self.source.chars, &bbox, angle))
    }

    /// Forgets raised and lowered text in these boxes, which hold formulas.
    pub fn drop_scripts(&mut self, boxes: &[BBox]) {
        let is_inside = |b: &BBox| boxes.iter().any(|f| geom::contains(f, geom::center_x(b), geom::center_y(b)));
        self.scripts.iter_mut().for_each(|line| line.scripts.retain(|script| !is_inside(&script.bbox)));
    }

    /// Puts links and styles into the text of blocks.
    pub fn apply(&self, blocks: &mut [Output]) {
        inline::apply(blocks, &self.evidence, &self.scripts, self.source.size);
    }
}

//! What the text of a page is made of, for blocks that something else found:
//! the port of DocVortex's `analyzers/pdf.py`.

use std::sync::Arc;

use pdfdoc::Document;
use pdfdoc::paths::PathInfo;

use crate::geom::{BBox, Size};
use crate::model::{Char, Line, Lines, Rule, chars_of};
use crate::output::Output;
use crate::pipeline::Evidence;
use crate::recover::{Input, engine};
use crate::scripts::{self, ScriptLine};
use crate::tables::styles;
use crate::{evidence, inline, lines, merging, spatial};

/// Text may run in any of these directions.
const ANGLES: [f64; 4] = [0.0, 90.0, 180.0, 270.0];

pub struct PageText {
    pub size: Size,
    pub chars: Vec<Arc<Char>>,
    /// Characters whose value the file does not give.
    pub unmapped: Vec<usize>,
    pub lines: Vec<Line>,
    pub evidence: Evidence,
    scripts: Vec<ScriptLine>,
    rules: Vec<Rule>,
    paths: Vec<PathInfo>,
}

impl PageText {
    /// Reads the visible text of a page. Lines are not joined across `tables`.
    pub fn read(document: &Document, index: usize, tables: &[BBox]) -> pdfium::Result<Self> {
        let page = document.read_page(index)?;
        let size = page.size;
        let (chars, unmapped) = page.text.map(|text| (chars_of(text.snapshot), text.unmapped)).unwrap_or_default();
        let lines = lines::build_at(&chars, size, page.rotation, &ANGLES);
        let rules = lines::rules_of(&page.lines);
        let evidence = Evidence {
            styles: evidence::styles(&lines, &rules),
            links: evidence::links(&lines, &page.links),
            spacing: Vec::new(),
        };
        let mut joined = Lines::new(lines.clone());
        let ids: Vec<usize> = joined.ids().collect();
        let ids = merging::join_all(&mut joined, &ids, size, tables);
        let all: Vec<&Char> = chars.iter().map(|c| &**c).collect();
        let scripts = scripts::find(&joined.view(&ids), &all, &rules, size);
        Ok(Self { size, chars, unmapped, lines, evidence, scripts, rules, paths: page.paths })
    }

    /// A table as HTML; if its rows and columns are in doubt, its text as it
    /// stands on the page.
    pub fn table(&self, bbox: BBox, angle: i32) -> String {
        let input = Input { bbox, page: self.size, angle, chars: &self.chars, rules: &self.rules, paths: &self.paths };
        let html = engine::recover(&input).map(|table| styles::html(&table, &input, styles::Options::default()));
        html.filter(|html| !pyext::strip(html).is_empty())
            .unwrap_or_else(|| spatial::table_text(&self.chars, &bbox, angle))
    }

    /// Puts links and styles into the text of blocks.
    pub fn apply(&self, blocks: &mut [Output]) {
        inline::apply(blocks, &self.evidence, &self.scripts, self.size);
    }
}

//! A grid of cells with the text in them: the port of `candidate.py`.

use std::collections::HashSet;

use docvortex_core::tables;

use super::text::{self, Glyph, Text};
use crate::geom::BBox;

/// How a grid was found.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Origin {
    VectorGrid,
    SparseHybrid,
    SparseMultiline,
    SparseGrid,
    TextGrid,
    KeyValue,
}

/// Where a cell is in the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Spec {
    pub row: usize,
    pub col: usize,
    pub rowspan: usize,
    pub colspan: usize,
    pub bbox: BBox,
}

impl Spec {
    /// A cell in one row and one column.
    pub fn single(row: usize, col: usize, bbox: BBox) -> Self {
        Self { row, col, rowspan: 1, colspan: 1, bbox }
    }
}

/// The cells of a plain grid, whose first row and column have these numbers.
pub fn plain_grid(xs: &[f64], ys: &[f64], first_row: usize) -> Vec<Spec> {
    let row = |(row, y): (usize, &[f64])| {
        let cell = |(col, x): (usize, &[f64])| Spec::single(first_row + row, col, [x[0], y[0], x[1], y[1]]);
        xs.windows(2).enumerate().map(cell).collect::<Vec<_>>()
    };
    ys.windows(2).enumerate().flat_map(row).collect()
}

/// The text with the characters replaced that have a meaning in HTML.
pub fn escape(text: &str) -> String {
    text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

#[derive(Clone, Debug, PartialEq)]
pub struct Cell {
    pub spec: Spec,
    pub content: String,
    pub sources: Vec<usize>,
}

#[derive(Clone, Debug)]
pub struct Candidate {
    pub origin: Origin,
    pub rows: usize,
    pub cols: usize,
    pub cells: Vec<Cell>,
    pub score: f64,
    pub capture: f64,
    pub structure: f64,
    pub row_stability: f64,
    pub column_stability: f64,
    pub order: f64,
    /// What speaks for the grid and what is odd about it.
    pub issues: Vec<&'static str>,
    /// The share of glyphs that fit two cells.
    pub ambiguity: f64,
    /// How many tokens stand in more than one cell.
    pub split_tokens: usize,
}

impl Candidate {
    pub fn has(&self, issue: &str) -> bool {
        self.issues.contains(&issue)
    }

    /// Whether every glyph has one cell and all are in order.
    pub fn is_exact(&self) -> bool {
        self.capture >= 1.0 && self.order >= 1.0 && self.ambiguity <= 0.0
    }

    /// The same, and nothing else speaks against the grid.
    pub fn is_sound(&self) -> bool {
        self.is_exact() && self.score >= 0.98
    }

    /// The places of the cells in the grid.
    pub fn topology(&self) -> (usize, usize, Vec<[usize; 4]>) {
        let mut spans: Vec<[usize; 4]> =
            self.cells.iter().map(|c| [c.spec.row, c.spec.col, c.spec.rowspan, c.spec.colspan]).collect();
        spans.sort_unstable();
        (self.rows, self.cols, spans)
    }

    /// The table as HTML, with what `render` makes of each cell.
    pub fn html(&self, render: impl Fn(&Cell) -> String) -> String {
        let mut cells: Vec<&Cell> = self.cells.iter().collect();
        cells.sort_by_key(|c| (c.spec.row, c.spec.col));
        let mut output = String::from("<table><tbody>");
        let mut cells = cells.into_iter().peekable();
        for row in 0..self.rows {
            output.push_str("<tr>");
            while let Some(cell) = cells.next_if(|c| c.spec.row == row) {
                output.push_str("<td");
                for (name, span) in [("rowspan", cell.spec.rowspan), ("colspan", cell.spec.colspan)] {
                    if span > 1 {
                        output.push_str(&format!(" {name}=\"{span}\""));
                    }
                }
                output.push('>');
                output.push_str(&render(cell));
                output.push_str("</td>");
            }
            output.push_str("</tr>");
        }
        output.push_str("</tbody></table>");
        output
    }
}

/// How a grid is judged. The stabilities are 1 if nothing else is known.
#[derive(Clone, Debug)]
pub struct Options {
    pub structure: f64,
    pub row_stability: f64,
    pub column_stability: f64,
    pub issues: Vec<&'static str>,
    pub allows_single_row: bool,
    pub allows_single_column: bool,
    pub needs_whole_tokens: bool,
    pub aligns_rowspans: bool,
    pub uses_index: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            structure: 1.0,
            row_stability: 1.0,
            column_stability: 1.0,
            issues: Vec::new(),
            allows_single_row: false,
            allows_single_column: false,
            needs_whole_tokens: false,
            aligns_rowspans: false,
            uses_index: false,
        }
    }
}

/// Which cell covers each place, if the cells cover each exactly once.
fn owners(rows: usize, cols: usize, specs: &[Spec]) -> Option<Vec<Vec<usize>>> {
    let mut owners = vec![vec![usize::MAX; cols]; rows];
    for (i, spec) in specs.iter().enumerate() {
        let b = &spec.bbox;
        if spec.rowspan < 1
            || spec.colspan < 1
            || spec.row + spec.rowspan > rows
            || spec.col + spec.colspan > cols
            || b[2] <= b[0]
            || b[3] <= b[1]
        {
            return None;
        }
        for row in &mut owners[spec.row..spec.row + spec.rowspan] {
            for owner in &mut row[spec.col..spec.col + spec.colspan] {
                if *owner != usize::MAX {
                    return None;
                }
                *owner = i;
            }
        }
    }
    owners.iter().flatten().all(|o| *o != usize::MAX).then_some(owners)
}

/// The lines between columns and rows, if they are in order.
fn grid_index(rows: usize, cols: usize, specs: &[Spec], owners: &[Vec<usize>]) -> Option<tables::GridIndex> {
    let mut xs = vec![Vec::new(); cols + 1];
    let mut ys = vec![Vec::new(); rows + 1];
    for spec in specs {
        xs[spec.col].push(spec.bbox[0]);
        xs[spec.col + spec.colspan].push(spec.bbox[2]);
        ys[spec.row].push(spec.bbox[1]);
        ys[spec.row + spec.rowspan].push(spec.bbox[3]);
    }
    let tracks = |values: Vec<Vec<f64>>| {
        let mean = |v: Vec<f64>| (!v.is_empty()).then(|| pyext::pysum(v.iter().copied()) / v.len() as f64);
        let tracks: Vec<f64> = values.into_iter().map(mean).collect::<Option<_>>()?;
        tracks.windows(2).all(|w| w[1] > w[0]).then_some(tracks)
    };
    Some((tracks(xs)?, tracks(ys)?, owners.to_vec()))
}

/// The share of neighbours in a row whose cells are in order.
fn order(text: &Text, cell_of: &[Option<usize>], specs: &[Spec], aligns_rowspans: bool) -> f64 {
    let (mut pairs, mut ordered) = (0, 0);
    for row in &text.rows {
        let mut glyphs: Vec<(&Glyph, &Spec)> =
            row.glyphs.iter().filter_map(|i| Some((&text.glyphs[*i], &specs[cell_of[*i]?]))).collect();
        glyphs.sort_by(|a, b| crate::geom::order(a.0.bbox[0], b.0.bbox[0]).then(a.0.id.cmp(&b.0.id)));
        let level = glyphs.iter().map(|(_, s)| s.row).max().filter(|_| aligns_rowspans);
        if level.is_some_and(|level| glyphs.iter().any(|(_, s)| s.row + s.rowspan <= level)) {
            return 0.0;
        }
        let place = |s: &Spec| (level.unwrap_or(s.row), s.col);
        pairs += glyphs.len().saturating_sub(1);
        ordered += glyphs.windows(2).filter(|w| place(w[1].1) >= place(w[0].1)).count();
    }
    if pairs > 0 { ordered as f64 / pairs as f64 } else { 1.0 }
}

/// Fills a grid with the text. `None` if the cells do not fit together or
/// the text does not fit in them.
pub fn build(
    origin: Origin,
    rows: usize,
    cols: usize,
    specs: &[Spec],
    text: &Text,
    options: Options,
) -> Option<Candidate> {
    let least = |allows: bool| if allows { 1 } else { 2 };
    if rows < least(options.allows_single_row)
        || cols < least(options.allows_single_column)
        || rows == 1 && cols == 1
        || specs.is_empty()
    {
        return None;
    }
    let owners = owners(rows, cols, specs)?;
    let index = if options.uses_index { grid_index(rows, cols, specs, &owners) } else { None };
    let boxes = text.glyphs.iter().map(|g| g.bbox).collect();
    let assigned = tables::assign_cells(boxes, specs.iter().map(|s| s.bbox).collect(), index)?;
    let cell_of: Vec<Option<usize>> = assigned.iter().map(|(cell, _)| *cell).collect();
    let mut members: Vec<Vec<&Glyph>> = vec![Vec::new(); specs.len()];
    for (glyph, cell) in text.glyphs.iter().zip(&cell_of) {
        if let Some(cell) = cell {
            members[*cell].push(glyph);
        }
    }
    let count = text.glyphs.len() as f64;
    let share = |n: usize| if count > 0.0 { n as f64 / count } else { 0.0 };
    let capture = share(cell_of.iter().flatten().count());
    let ambiguity = share(assigned.iter().filter(|(cell, is_ambiguous)| cell.is_some() && *is_ambiguous).count());
    let is_split =
        |token: &&text::Token| token.glyphs.iter().filter_map(|i| cell_of[*i]).collect::<HashSet<usize>>().len() > 1;
    let split_tokens = text.rows.iter().flat_map(|r| &r.tokens).filter(is_split).count();
    if capture < 0.98
        || ambiguity > 0.02
        || options.needs_whole_tokens && split_tokens > 0
        || members.iter().any(|glyphs| text::direction(glyphs).is_none())
    {
        return None;
    }
    let cells = specs.iter().zip(&members).map(|(spec, glyphs)| fill(*spec, glyphs, text.em)).collect();
    let order = order(text, &cell_of, specs, options.aligns_rowspans);
    let structure = options.structure.clamp(0.0, 1.0);
    let row_stability = options.row_stability.clamp(0.0, 1.0);
    let column_stability = options.column_stability.clamp(0.0, 1.0);
    Some(Candidate {
        origin,
        rows,
        cols,
        cells,
        score: capture.min(structure).min(row_stability).min(column_stability).min(order),
        capture,
        structure,
        row_stability,
        column_stability,
        order,
        issues: options.issues,
        ambiguity,
        split_tokens,
    })
}

/// A cell with its glyphs' text.
pub fn fill(spec: Spec, glyphs: &[&Glyph], em: f64) -> Cell {
    let parts = text::cell_parts(glyphs, em, Some(&spec.bbox));
    Cell {
        spec,
        content: parts.iter().map(|(text, _)| text.as_str()).collect(),
        sources: parts.iter().filter_map(|(_, source)| *source).collect(),
    }
}

/// A grid that is accepted only if every glyph has exactly one cell.
pub fn build_complete(specs: &[Spec], text: &Text, evidence: &'static str, splits_heads: bool) -> Option<Candidate> {
    let rows = specs.iter().map(|s| s.row + s.rowspan).max()?;
    let cols = specs.iter().map(|s| s.col + s.colspan).max()?;
    let options = Options {
        issues: vec![evidence],
        aligns_rowspans: true,
        needs_whole_tokens: !splits_heads,
        uses_index: true,
        ..Options::default()
    };
    let found = build(Origin::SparseMultiline, rows, cols, specs, text, options)?;
    let sources: Vec<usize> = found.cells.iter().flat_map(|c| c.sources.iter().copied()).collect();
    let unique: HashSet<usize> = sources.iter().copied().collect();
    let is_complete = found.capture >= 1.0
        && found.order >= 1.0
        && found.ambiguity <= 0.0
        && sources.len() == unique.len()
        && unique.len() == text.glyphs.len();
    is_complete.then_some(found)
}

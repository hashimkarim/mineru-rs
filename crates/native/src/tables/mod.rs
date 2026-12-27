//! Tables: where they are, their rows and columns, and their cells. The port
//! of `table_*.py`.

pub mod annotations;
pub mod build;
pub mod conflicts;
pub mod detect;
pub mod filled;
pub mod heads;
pub mod numeric;
pub mod open;
pub mod open_grid;
pub mod periods;
pub mod regions;
pub mod rows;
pub mod rules;
pub mod small;
pub mod styles;
pub mod visual;

use std::collections::BTreeSet;

use docvortex_core::table_merge;

use crate::geom::{self, BBox};
use crate::model::{Kind, Line, Rule};

/// The caption or the notes of a table.
#[derive(Clone, Debug, PartialEq)]
pub struct Annotation {
    pub kind: Kind,
    pub bbox: BBox,
    /// Its lines, each with the part that belongs to it.
    pub lines: Vec<(i64, BBox)>,
}

/// What only some ways of finding a table prove.
#[derive(Clone, Debug, Default)]
pub struct Verified {
    pub region_rows: usize,
    pub region_columns: usize,
    pub region_gutters: Vec<(f64, f64)>,
    pub region_body: Option<(f64, f64)>,
    pub period_columns: usize,
    pub period_dependencies: Vec<BBox>,
    pub grid: Option<(Vec<f64>, Vec<f64>)>,
}

/// A table that was found.
#[derive(Clone, Debug)]
pub struct Table {
    /// With its caption and notes.
    pub bbox: BBox,
    /// The same with the text turned upright.
    pub local: BBox,
    pub angle: i32,
    pub score: f64,
    pub core: Option<BBox>,
    pub lines: BTreeSet<i64>,
    pub annotations: Vec<Annotation>,
    /// Rules that the file does not draw.
    pub grid: Vec<Rule>,
    pub keeps_font_styles: bool,
    pub is_grid_authoritative: bool,
    pub verified: Option<Box<Verified>>,
    /// Captions whose place between tables was settled, and whether they
    /// stand above.
    pub settled_captions: Vec<(BBox, bool)>,
}

impl Table {
    pub fn new(bbox: BBox, local: BBox, angle: i32, score: f64) -> Self {
        Self {
            bbox,
            local,
            angle,
            score,
            core: None,
            lines: BTreeSet::new(),
            annotations: Vec::new(),
            grid: Vec::new(),
            keeps_font_styles: false,
            is_grid_authoritative: false,
            verified: None,
            settled_captions: Vec::new(),
        }
    }

    /// A table without caption whose box is its core.
    pub fn plain(bbox: BBox, score: f64, lines: BTreeSet<i64>) -> Self {
        Self { core: Some(bbox), lines, ..Self::new(bbox, bbox, 0, score) }
    }

    /// Adds annotations and widens the whole box to them.
    pub fn annotated(mut self, annotations: Vec<Annotation>) -> Self {
        self.bbox = annotations.iter().fold(self.bbox, |b, a| geom::union(&b, &a.bbox));
        self.annotations = annotations;
        self
    }

    /// The box without caption and notes.
    pub fn core_or_box(&self) -> BBox {
        self.core.unwrap_or(self.bbox)
    }

    fn to_core(&self, score: f64) -> table_merge::Candidate {
        let annotation = |a: &Annotation| table_merge::Annotation {
            kind: a.kind.name().to_string(),
            bbox: a.bbox,
            members: a.lines.iter().map(|(id, _)| *id).collect(),
            rows: a.lines.clone(),
        };
        table_merge::Candidate {
            bbox: self.bbox,
            local: self.local,
            core: self.core,
            angle: self.angle,
            score,
            members: table_merge::Members::plain(self.lines.iter().copied().collect()),
            annotations: self.annotations.iter().map(annotation).collect(),
        }
    }

    fn from_core(found: table_merge::Candidate, score: f64) -> Self {
        let annotation = |a: table_merge::Annotation| Annotation {
            kind: if a.kind == Kind::Caption.name() { Kind::Caption } else { Kind::Footnote },
            bbox: a.bbox,
            lines: a.rows,
        };
        let mut table = Self::new(found.bbox, found.local, found.angle, score);
        table.core = found.core;
        table.lines = found.members.values().collect();
        table.annotations = found.annotations.into_iter().map(annotation).collect();
        table
    }
}

/// The lines that keep a table's rows and columns apart.
pub fn grid(bounds: &BBox, xs: &[f64], ys: &[f64]) -> Vec<Rule> {
    let down = xs.iter().map(|x| Rule::down(*x, bounds[1], bounds[3]));
    down.chain(ys.iter().map(|y| Rule::across(*y, bounds[0], bounds[2]))).collect()
}

/// Lines on levels from top to bottom, each from left to right. A line is on
/// the level before it if their centers differ by at most `limit`.
pub fn levels<'a>(lines: &[&'a Line], limit: f64) -> Vec<Vec<&'a Line>> {
    let mut lines = lines.to_vec();
    lines.sort_by(|a, b| {
        geom::order(geom::center_y(&a.bbox), geom::center_y(&b.bbox)).then(geom::order(a.bbox[0], b.bbox[0]))
    });
    let mut rows: Vec<Vec<&Line>> = Vec::new();
    for line in lines {
        let center = geom::center_y(&line.bbox);
        let fits =
            |row: &&mut Vec<&Line>| (center - geom::median(row.iter().map(|l| geom::center_y(&l.bbox)))).abs() <= limit;
        match rows.last_mut().filter(fits) {
            Some(row) => row.push(line),
            None => rows.push(vec![line]),
        }
    }
    rows
}

/// The usual height of lines, `None` if there are none with a height.
pub fn usual_em(lines: &[&Line]) -> Option<f64> {
    let heights: Vec<f64> = lines.iter().map(|l| l.height).filter(|h| *h > 0.0).collect();
    (!heights.is_empty()).then(|| geom::median(heights))
}

pub fn sources(lines: &[&Line]) -> BTreeSet<i64> {
    lines.iter().map(|l| l.source).collect()
}

/// Joins tables that overlap, the best first. Only boxes, lines and
/// annotations survive this.
pub fn merge(mut tables: Vec<Table>) -> Vec<Table> {
    tables.sort_by(|a, b| geom::order(b.score, a.score));
    let mut merger = table_merge::Merger::default();
    // The rank stands for the score, which a joined table takes from the best.
    for (i, table) in tables.iter().enumerate() {
        merger.push(table.to_core((tables.len() - i) as f64));
    }
    let score = |rank: f64| tables[tables.len() - rank as usize].score;
    merger.finish().into_iter().map(|c| (score(c.score), c)).map(|(s, c)| Table::from_core(c, s)).collect()
}

//! Which of the grids that can be found for a table is right, if any: the
//! port of `engine.py`.

use super::candidate::{Candidate, Origin, escape};
use super::nested::{self, Region};
use super::text::Text;
use super::vector::{self, Attempt, Evidence, Gate};
use super::{
    Input, aligned, banded, centered, columns, common, corridors, heads, hybrid, multiline, quality, row_groups,
    rule_band, slots, text_grid,
};
use crate::geom;

/// Grids of different shape have to differ this much in their score.
const LEAST_LEAD: f64 = 0.05;

impl Origin {
    fn priority(self) -> u8 {
        match self {
            Self::VectorGrid => 6,
            Self::SparseHybrid => 5,
            Self::SparseGrid => 4,
            Self::KeyValue => 3,
            Self::TextGrid => 2,
            Self::SparseMultiline => 1,
        }
    }

    fn least_score(self) -> f64 {
        if matches!(self, Self::SparseHybrid | Self::SparseMultiline) { 0.98 } else { 0.95 }
    }
}

impl Candidate {
    fn is_drawn_by(&self, evidence: &str) -> bool {
        self.origin == Origin::VectorGrid && self.score >= 0.95 && self.has(evidence) && self.has(vector::UNAMBIGUOUS)
    }

    fn is_verified(&self) -> bool {
        self.score >= self.origin.least_score()
    }
}

/// A table that was read as a whole.
#[derive(Clone, Debug)]
pub struct Table {
    pub grid: Candidate,
    pub text: Text,
}

impl Table {
    pub fn html(&self) -> String {
        self.grid.html(|cell| escape(&cell.content))
    }
}

/// The best grid, if no other is nearly as good.
fn select(candidates: &[Candidate]) -> Option<Candidate> {
    let mut accepted: Vec<&Candidate> = candidates.iter().filter(|c| c.is_verified()).collect();
    let drawn = |evidence: &'static str| accepted.iter().copied().filter(move |c| c.is_drawn_by(evidence));
    let by_lines: Vec<&Candidate> = drawn(vector::LINES).collect();
    if drawn(vector::RECTANGLES).any(|r| by_lines.iter().any(|l| l.topology() != r.topology())) {
        return None;
    }
    if let [only] = by_lines[..] {
        return Some(only.clone());
    }
    accepted.sort_by(|a, b| geom::order(b.score, a.score).then(b.origin.priority().cmp(&a.origin.priority())));
    let (best, rest) = accepted.split_first()?;
    let topology = best.topology();
    let is_rival = |c: &&Candidate| c.topology() != topology && best.score - c.score < LEAST_LEAD;
    (!rest.iter().any(is_rival)).then(|| (*best).clone())
}

/// Leaves out drawn grids where the text shows many more rows or columns.
fn without_coarse(candidates: Vec<Candidate>) -> Vec<Candidate> {
    let is_stable =
        |c: &&Candidate| c.origin != Origin::VectorGrid && c.row_stability >= 0.8 && c.column_stability >= 0.8;
    let sizes: Vec<(usize, usize)> = candidates.iter().filter(is_stable).map(|c| (c.rows, c.cols)).collect();
    let is_coarse = |c: &Candidate| {
        let (rows, cols) = ((1.5 * c.rows as f64).ceil(), (1.3 * c.cols as f64).ceil());
        sizes.iter().any(|size| size.0 as f64 >= rows || size.1 as f64 >= cols)
    };
    let is_kept = |c: &Candidate| c.origin != Origin::VectorGrid || c.is_drawn_by(vector::LINES) || !is_coarse(c);
    candidates.into_iter().filter(is_kept).collect()
}

/// What failed attempts to find a drawn grid say.
struct Drawn {
    /// A drawn row without text that may come from doubled rules.
    has_blank_row: bool,
    lacks_rows: bool,
    /// The columns of a drawn grid that only lacks rows.
    least_cols: usize,
    /// Rules and rectangles draw grids of different size.
    differs: bool,
    /// The size of the grid of rules that only lacks rows.
    short: Option<(usize, usize)>,
}

impl Drawn {
    fn new(attempts: &[Attempt]) -> Self {
        let of = |evidence| attempts.iter().filter(move |a| a.evidence == evidence);
        let all = || of(Evidence::Lines).flat_map(|a| std::iter::once(a).chain(&a.others));
        let sizes = |evidence| of(evidence).filter_map(|a| a.grid);
        let short = of(Evidence::Lines).filter(|a| a.gate == Some(Gate::MissingRows)).find_map(|a| a.grid);
        Self {
            has_blank_row: all().any(|a| a.gate == Some(Gate::EmptyRow) && !a.empty_rows.is_disjoint(&a.alias_rows)),
            lacks_rows: all().any(|a| a.gate == Some(Gate::MissingRows)),
            least_cols: short.map_or(0, |(_, cols)| cols),
            differs: sizes(Evidence::Lines).any(|a| sizes(Evidence::Rectangles).any(|b| a != b)),
            short,
        }
    }

    /// Whether the grid of rectangles has the rows that the rules lack.
    fn is_completed(&self, vectors: &[Candidate], text: &Text) -> bool {
        let mut found = vectors.iter().filter(|c| c.is_drawn_by(vector::RECTANGLES));
        let Some(only) = found.next().filter(|_| found.next().is_none()) else { return false };
        self.short.is_some_and(|(rows, cols)| cols == only.cols && rows < only.rows)
            && only.rows == text.rows.len()
            && only.capture >= 1.0
            && only.order >= 1.0
    }
}

/// Whether a head of `selected` has cells that the aligned grid splits or
/// joins.
fn has_coarse_head(selected: &Candidate, aligned: &Candidate) -> bool {
    let holds = |cell: &super::candidate::Cell| {
        let b = &cell.spec.bbox;
        let is_in = |new: &&super::candidate::Cell| {
            let n = &new.spec.bbox;
            !new.content.is_empty() && b[0] <= n[0] && n[2] <= b[2] && n[1] < b[3] && b[1] < n[3]
        };
        cell.spec.colspan >= 3 && aligned.cells.iter().filter(is_in).count() >= 2
    };
    let head = &selected.cells[..selected.cells.len().min(selected.cols * 2)];
    let is_joined = |new: &super::candidate::Cell| {
        new.spec.row < 2
            && new.spec.colspan >= 2
            && !pyext::strip(&new.content).is_empty()
            && selected.cells.iter().any(|old| old.spec.row < 2 && old.spec.colspan == 1 && old.content == new.content)
    };
    head.iter().any(holds) || aligned.cells.iter().any(is_joined)
}

fn is_much_finer(found: &Candidate, than: &Candidate) -> bool {
    found.rows as f64 >= 1.5 * than.rows as f64 || found.cols > than.cols
}

fn is_readable(input: &Input) -> bool {
    let (b, page) = (&input.bbox, input.page);
    let is_drawn = |bbox| geom::coerce(bbox).is_some_and(|other| common(&other, b).is_some());
    let shapes = input.rules.iter().map(|r| r.bbox).chain(input.paths.iter().map(|p| p.bbox));
    page[0] > 0.0
        && page[1] > 0.0
        && b[0] >= 0.0
        && b[1] >= 0.0
        && b[2] <= page[0]
        && b[3] <= page[1]
        && shapes.filter(|bbox| is_drawn(*bbox)).count() <= vector::MAX_RULES
        && !quality::is_input_garbled(input)
}

/// The rows, columns and cells of a table, if they are beyond doubt.
pub fn recover(input: &Input) -> Option<Table> {
    let input = &Input { bbox: geom::coerce(input.bbox)?, ..*input };
    if !is_readable(input) {
        return None;
    }
    let text = Text::new(input)?;
    let regions = nested::find(input, &text);
    let (grid, uses_regrouped) = choose(input, &text, &regions)?;
    let text = if uses_regrouped { aligned::regroup(&text) } else { text };
    let is_bad =
        quality::is_garbled(grid.cells.iter().map(|c| c.content.as_str())) || quality::has_joined_rows(&grid, &text);
    (!is_bad).then_some(Table { grid, text })
}

/// The grid, and whether it was read with the rows of numbers regrouped.
fn choose(input: &Input, text: &Text, regions: &[Region]) -> Option<(Candidate, bool)> {
    let has_rows = text.rows.len() >= 2;
    let (mut vectors, attempts) = vector::build(input, text);
    let drawn = Drawn::new(&attempts);
    let least = drawn.least_cols;
    let keep = |mut found: Vec<Candidate>| {
        found.retain(|c| c.cols >= least);
        found
    };
    let whole = |mut found: Vec<Candidate>| {
        found.retain(|c| nested::preserves(c, regions));
        found
    };
    vectors.retain(|c| c.cols >= least);
    let regrouped = aligned::regroup(text);
    let aligned = aligned::build(input, &regrouped).filter(|c| c.cols >= least && nested::preserves(c, regions));
    let count = vectors.len();
    if let Some(aligned) = &aligned {
        vectors.retain(|c| !is_much_finer(aligned, c));
    }
    let replaces_vector = vectors.len() < count;
    let is_unclear = vectors.iter().any(|c| c.is_drawn_by(vector::RECTANGLES))
        && drawn.differs
        && !drawn.is_completed(&vectors, text);

    // Grids by rules and text together, if no drawn grid is enough.
    let by_rules = if is_unclear { None } else { select(&whole(vectors.clone())) };
    let is_open = has_rows && by_rules.is_none() && !is_unclear && !drawn.has_blank_row;
    let mut sparse: Vec<Candidate> = Vec::new();
    if is_open {
        sparse.extend(rule_band::build(input, text));
        if keep(sparse.clone()).is_empty() {
            sparse.extend(hybrid::build(input, text));
        }
    }
    let mut texts = Vec::new();
    if has_rows && by_rules.is_none() && select(&keep(sparse.clone())).is_none() {
        texts = text_grid::build(input, text);
    }
    if (vectors.is_empty() || is_unclear) && (drawn.has_blank_row || drawn.lacks_rows) {
        texts.clear();
    }
    let mut found = vectors;
    found.extend(nested::build(input, text, regions));
    found.extend(sparse);
    found.extend(texts);
    let existing = whole(keep(without_coarse(found.clone())));
    if has_rows && !is_unclear && !existing.iter().any(Candidate::is_verified) && !drawn.has_blank_row {
        let mut multiline: Vec<Candidate> = multiline::build(input, text).into_iter().collect();
        if multiline.is_empty() {
            multiline.extend(corridors::build(input, text));
        }
        let numbers = if keep(multiline.clone()).is_empty() { banded::numbers(input, text) } else { None };
        found.extend(multiline);
        found.extend(numbers);
    }
    let mut selected = if is_unclear { None } else { select(&whole(keep(without_coarse(found)))) };

    // Rows that the numbers show better than anything else.
    let mut uses_regrouped = false;
    if let Some(aligned) = aligned.filter(|_| !is_unclear) {
        let is_better = replaces_vector
            || existing.is_empty()
            || selected.as_ref().is_some_and(|s| has_coarse_head(s, &aligned) || is_much_finer(&aligned, s));
        if is_better {
            selected = Some(aligned);
            uses_regrouped = true;
        }
    }
    let current = |uses_regrouped| if uses_regrouped { &regrouped } else { text };
    if is_open
        && let Some(pairs) = banded::pairs(input, current(uses_regrouped), &regrouped)
        && pairs.cols >= least
        && nested::preserves(&pairs, regions)
        && selected.as_ref().is_none_or(|s| s.cols == pairs.cols && s.rows < pairs.rows)
    {
        selected = Some(pairs);
        uses_regrouped = true;
    }
    let text = current(uses_regrouped);
    if !is_unclear && regions.is_empty() {
        if selected.as_ref().is_none_or(|s| s.origin == Origin::VectorGrid && s.rows == 2) {
            let cols = selected.as_ref().map_or(0, |s| s.cols).max(least);
            selected = slots::build(input, text).filter(|c| c.cols >= cols).or(selected);
        }
        if selected.as_ref().is_none_or(|s| s.origin == Origin::SparseMultiline) {
            selected = heads::build(input, text, selected.as_ref()).filter(|c| c.cols >= least).or(selected);
        }
        if selected.is_none() && is_open && least <= 3 {
            selected = centered::build(input, text);
        }
        if is_open && selected.as_ref().is_none_or(|s| s.has(columns::RULE_BAND)) {
            let is_better = |c: &Candidate| selected.as_ref().is_none_or(|s| c.rows < s.rows && c.cols > s.cols);
            selected = row_groups::build(input, text).filter(|c| c.cols >= least && is_better(c)).or(selected);
        }
    }
    let selected = selected?;
    let is_banded = selected.is_drawn_by(vector::LINES)
        || selected.score >= 0.98
            && (selected.has(columns::RULE_BAND) || selected.has("evidence=ruled_interleaved_bands"));
    let refined = if is_banded { banded::refine(input, text, &selected) } else { None };
    Some((refined.unwrap_or(selected), uses_regrouped))
}

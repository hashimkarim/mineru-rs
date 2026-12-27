//! Tables of numbers in bands, and labels that belong to several rows of a
//! band: the port of `banded_numeric.py` and `banded_rowspan.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use super::candidate::{self, Candidate, Cell, Options, Origin, Spec, plain_grid};
use super::columns::{Columns, RULE_BAND};
use super::text::{Glyph, Row, Text, cell_text};
use super::{Input, Stroke, between, clusters, dense, distinct, is_numeric_value};
use crate::geom::{self, BBox};

fn text_of(glyphs: &mut [&Glyph]) -> String {
    glyphs.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
    glyphs.iter().map(|g| g.text.as_str()).collect()
}

/// The middle of the widest space that some rows leave free in a range.
fn shared_gutter(text: &Text, rows: &BTreeSet<usize>, low: f64, high: f64) -> Option<f64> {
    let is_near = |g: &&Glyph| rows.contains(&g.row) && g.bbox[2] > low && g.bbox[0] < high;
    let mut intervals: Vec<(f64, f64)> =
        text.glyphs.iter().filter(is_near).map(|g| (g.bbox[0].max(low), g.bbox[2].min(high))).collect();
    intervals.sort_by(|a, b| geom::order(a.0, b.0).then(geom::order(a.1, b.1)));
    let mut gaps = Vec::new();
    let mut at = low;
    for (start, end) in intervals {
        if start > at {
            gaps.push((at, start));
        }
        at = at.max(end);
    }
    if at < high {
        gaps.push((at, high));
    }
    let (left, right) = geom::first_max(gaps, |(left, right)| right - left)?;
    (right - left >= (0.08 * text.em).max(0.6)).then_some((left + right) / 2.0)
}

/// The columns by filled cells behind the first row.
fn filled_tracks(input: &Input, text: &Text, cols: usize, width: f64) -> Option<Vec<f64>> {
    let head = &text.rows[0];
    let filled = input.paths.iter().filter(|p| p.filled && p.segments == 5);
    let mut boxes: Vec<BBox> = filled
        .filter_map(|p| input.local(&p.bbox))
        .filter(|b| b[1] <= head.bbox[1] && b[3] >= head.bbox[3] && geom::height(b) > text.em)
        .collect();
    boxes.sort_by(|a, b| {
        (0..4).map(|i| geom::order(a[i], b[i])).find(|o| o.is_ne()).unwrap_or(std::cmp::Ordering::Equal)
    });
    let is_apart = |w: &[BBox]| {
        (w[0][2] - w[1][0]).abs() > 1.0 || (w[0][1] - w[1][1]).abs() > 1.0 || (w[0][3] - w[1][3]).abs() > 1.0
    };
    if boxes.len() != cols || boxes.windows(2).any(is_apart) {
        return None;
    }
    let mut tracks = vec![0.0];
    tracks.extend(boxes[..cols - 1].iter().map(|b| b[2]));
    tracks.push(width);
    let is_inside = |(w, t): (&[f64], &super::text::Token)| w[0] <= t.bbox[0] && t.bbox[2] <= w[1];
    tracks.windows(2).zip(&head.tokens).all(is_inside).then_some(tracks)
}

/// The cells of a head whose second row groups columns with a rule below.
fn grouped_head(
    text: &Text,
    tracks: &[f64],
    centers: &[f64],
    horizontal: &[&Stroke],
    tolerance: f64,
) -> Option<HashMap<(usize, usize), (usize, usize)>> {
    let cols = centers.len();
    let mut groups: Vec<Vec<usize>> = Vec::new();
    for t in text.rows[1].tokens.iter().filter(|t| t.bbox[2] >= tracks[1]) {
        let is_below = |r: &&&Stroke| {
            t.bbox[3] < r.at && r.at < text.rows[2].bbox[1] && r.start <= t.bbox[0] && t.bbox[2] <= r.end
        };
        let mut rules = horizontal.iter().filter(is_below);
        let rule = rules.next().filter(|_| rules.next().is_none())?;
        let is_over = |c: &usize| rule.start - tolerance <= centers[*c] && centers[*c] <= rule.end + tolerance;
        let group: Vec<usize> = (1..cols).filter(is_over).collect();
        if group.is_empty() || group[group.len() - 1] - group[0] + 1 != group.len() {
            return None;
        }
        groups.push(group);
    }
    let mut all = groups.concat();
    all.sort_unstable();
    let is_labelled = text.glyphs.iter().any(|g| matches!(g.row, 0 | 2) && g.bbox[0] < tracks[1]);
    if !all.into_iter().eq(1..cols) || is_labelled {
        return None;
    }
    let mut spans = HashMap::from([((0, 0), (3, 1)), ((0, 1), (1, cols - 1))]);
    spans.extend(groups.iter().map(|g| ((1, g[0]), (1, g.len()))));
    Some(spans)
}

/// The grid of a table whose rows are a label and numbers.
pub fn numbers(input: &Input, text: &Text) -> Option<Candidate> {
    let rows = &text.rows;
    let is_dense = |r: &&Row| r.tokens.len() >= 2 && r.tokens[1..].iter().all(|t| is_numeric_value(&t.text));
    let mut data: Vec<&Row> = rows.iter().filter(is_dense).collect();
    if data.len() < 3 {
        return None;
    }
    let count = |cols: usize| data.iter().filter(|r| r.tokens.len() == cols).count();
    let cols = geom::first_max(data.iter().map(|r| r.tokens.len()), |cols| count(*cols) as f64)?;
    if count(cols) < 3 || cols > 20 {
        return None;
    }
    data.retain(|r| r.tokens.len() == cols);
    let first = data[0].index;
    if !(1..=3).contains(&first) || rows.len() < first + 3 {
        return None;
    }
    let [width, height] = input.size();
    let strokes = input.strokes();
    let tolerance = (0.12 * text.em).max(0.6);
    let horizontal: Vec<&Stroke> = strokes.iter().filter(|r| r.is_horizontal).collect();
    let filled = filled_tracks(input, text, cols, width);
    let has_outer = |test: &dyn Fn(f64) -> bool| horizontal.iter().any(|r| r.length() >= 0.9 * width && test(r.at));
    if filled.is_none() && !(has_outer(&|y| y < 3.0 * tolerance) && has_outer(&|y| y > height - 3.0 * tolerance)) {
        return None;
    }
    let center = |c: usize| geom::median(data.iter().map(|r| geom::center_x(&r.tokens[c].bbox)));
    let centers: Vec<f64> = (0..cols).map(center).collect();
    if centers.windows(2).any(|w| w[1] - w[0] < 2.0 * text.width) {
        return None;
    }
    let is_grouped = first == 3 && rows[0].tokens.len() == 1 && rows[2].tokens.len() == cols - 1;
    let leaf = if rows[first - 1].tokens.len() < cols - 1 && first == 2 { 0 } else { first - 1 };
    let tracks = match filled {
        Some(tracks) => tracks,
        None => {
            let mut below: BTreeSet<usize> = (first..rows.len()).collect();
            below.extend(if is_grouped { leaf..leaf + 1 } else { 0..first });
            let mut tracks = vec![0.0];
            for c in 0..cols - 1 {
                let low = geom::largest(data.iter().map(|r| r.tokens[c].bbox[2]))?;
                let high = geom::smallest(data.iter().map(|r| r.tokens[c + 1].bbox[0]))?;
                tracks.push(shared_gutter(text, &below, low, high)?);
            }
            tracks.push(width);
            tracks
        }
    };
    for row in &rows[first..] {
        let mut values: Vec<Vec<&Glyph>> = vec![Vec::new(); cols];
        for glyph in text.members(row) {
            let mut owners = (0..cols).filter(|c| tracks[*c] <= glyph.bbox[0] && glyph.bbox[2] <= tracks[c + 1]);
            let owner = owners.next().filter(|_| owners.next().is_none())?;
            values[owner].push(glyph);
        }
        if values.iter().any(Vec::is_empty) || !values[1..].iter_mut().all(|v| is_numeric_value(&text_of(v))) {
            return None;
        }
    }
    let mut edges = vec![0.0];
    edges.extend(rows.windows(2).map(|w| between(&w[0], &w[1])));
    edges.push(height);
    let spans =
        if is_grouped { grouped_head(text, &tracks, &centers, &horizontal, tolerance)? } else { HashMap::new() };
    let mut specs = Vec::new();
    let mut taken: HashSet<(usize, usize)> = HashSet::new();
    for row in 0..rows.len() {
        for col in 0..cols {
            if taken.contains(&(row, col)) {
                continue;
            }
            let (rowspan, colspan) = spans.get(&(row, col)).copied().unwrap_or((1, 1));
            taken.extend((row..row + rowspan).flat_map(|r| (col..col + colspan).map(move |c| (r, c))));
            let bbox = [tracks[col], edges[row], tracks[col + colspan], edges[row + rowspan]];
            specs.push(Spec { row, col, rowspan, colspan, bbox });
        }
    }
    let is_split = |s: &Spec| {
        text.glyphs.iter().any(|g| {
            let x = geom::center_x(&g.bbox);
            s.row <= g.row
                && g.row < s.row + s.rowspan
                && s.bbox[0] < x
                && x < s.bbox[2]
                && (g.bbox[0] < s.bbox[0] || g.bbox[2] > s.bbox[2])
        })
    };
    if specs.iter().any(is_split) {
        return None;
    }
    let options = Options { issues: vec!["evidence=banded_numeric"], uses_index: true, ..Options::default() };
    let mut found = candidate::build(Origin::SparseHybrid, rows.len(), cols, &specs, text, options)?;
    if found.score < 0.98 || found.capture < 1.0 || found.ambiguity > 0.0 {
        return None;
    }
    for cell in &mut found.cells {
        let content = input.spaced_text(&cell.sources);
        if cell.spec.row >= first && dense(&content) != dense(&cell.content) {
            return None;
        }
        cell.content = content;
    }
    Some(found)
}

/// The grid of a table where each band has one label and two rows of numbers.
/// `refined` has the text with a stricter sense of rows.
pub fn pairs(input: &Input, original: &Text, refined: &Text) -> Option<Candidate> {
    if refined.rows.len() <= original.rows.len() {
        return None;
    }
    let [width, height] = input.size();
    let strokes = input.strokes();
    let tolerance = (0.12 * refined.em).max(0.6);
    let rails = distinct(strokes.iter().filter(|r| r.is_horizontal && r.length() >= 0.9 * width).map(|r| r.at));
    let is_foreign = |r: &Stroke| {
        if r.is_horizontal {
            rails.iter().all(|y| (r.at - y).abs() > tolerance)
        } else {
            tolerance < r.at && r.at < width - tolerance
        }
    };
    if rails.len() < 5
        || rails[0] > tolerance
        || height - rails[rails.len() - 1] > tolerance
        || strokes.iter().any(is_foreign)
    {
        return None;
    }
    let tracks = Columns::new(input, original, &strokes)?.tracks;
    let cols = tracks.len() - 1;
    let mut head = refined.rows.iter().filter(|r| r.bbox[3] <= rails[1]);
    let first = head.next().filter(|_| head.next().is_none())?;
    let fits = |b: &BBox, c: usize| tracks[c] <= b[0] && b[2] <= tracks[c + 1];
    if cols < 3 || first.bbox[1] < rails[0] || refined.glyphs.iter().any(|g| !(0..cols).any(|c| fits(&g.bbox, c))) {
        return None;
    }
    let middle = |glyphs: &[&Glyph]| geom::median(glyphs.iter().map(|g| geom::center_y(&g.bbox)));
    let mut specs = plain_grid(&tracks, &[0.0, rails[1]], 0);
    let mut row = 1;
    for band in rails[1..].windows(2) {
        let (top, bottom) = (band[0], band[1]);
        let is_in = |g: &&Glyph| {
            let y = geom::center_y(&g.bbox);
            top < y && y < bottom
        };
        let members: Vec<&Glyph> = refined.glyphs.iter().filter(is_in).collect();
        let labels: Vec<&Glyph> = members.iter().copied().filter(|g| g.bbox[2] <= tracks[1]).collect();
        let mut rows: BTreeMap<usize, Vec<&Glyph>> = BTreeMap::new();
        for glyph in members.iter().filter(|g| g.bbox[0] >= tracks[1]) {
            rows.entry(glyph.row).or_default().push(glyph);
        }
        let rows: Vec<Vec<&Glyph>> = rows.into_values().collect();
        let [upper, lower] = &rows[..] else { return None };
        if labels.is_empty() || labels.iter().any(|g| g.row != labels[0].row) {
            return None;
        }
        let (a, b, label) = (middle(upper), middle(lower), middle(&labels));
        if !(a < label && label < b)
            || (label - pyext::pysum([a, b]) / 2.0).abs() > tolerance
            || members.iter().any(|g| g.bbox[1] < top || g.bbox[3] > bottom)
        {
            return None;
        }
        for (row, col) in rows.iter().flat_map(|row| (1..cols).map(move |col| (row, col))) {
            let mut own: Vec<&Glyph> = row.iter().copied().filter(|g| fits(&g.bbox, col)).collect();
            if own.is_empty() || !is_numeric_value(&text_of(&mut own)) {
                return None;
            }
        }
        let upper = geom::largest(upper.iter().map(|g| g.bbox[3]))?;
        let lower = geom::smallest(lower.iter().map(|g| g.bbox[1]))?;
        if upper >= lower {
            return None;
        }
        let ys = [top, (upper + lower) / 2.0, bottom];
        specs.push(Spec { rowspan: 2, ..Spec::single(row, 0, [tracks[0], top, tracks[1], bottom]) });
        specs.extend(plain_grid(&tracks, &ys, row).into_iter().filter(|s| s.col > 0));
        row += 2;
    }
    let options = Options { issues: vec!["evidence=banded_rowspan"], uses_index: true, ..Options::default() };
    let found =
        candidate::build(Origin::SparseHybrid, row, cols, &specs, refined, options).filter(Candidate::is_sound)?;
    let sources: Vec<usize> = found.cells.iter().flat_map(|c| c.sources.iter().copied()).collect();
    let unique: HashSet<usize> = sources.iter().copied().collect();
    (sources.len() == unique.len() && sources.len() == refined.glyphs.len()).then_some(found)
}

/// The keys of the rows in a band with one label, and the rows' edges.
fn band_rows(cells: &[Cell], glyphs: &HashMap<usize, &Glyph>, em: f64) -> Option<(Vec<String>, Vec<f64>)> {
    let (top, bottom) = (cells[0].spec.bbox[1], cells[0].spec.bbox[3]);
    if bottom - top < 2.3 * em {
        return None;
    }
    let mut columns: Vec<BTreeMap<usize, Vec<&Glyph>>> = Vec::new();
    for cell in cells {
        let mut rows: BTreeMap<usize, Vec<&Glyph>> = BTreeMap::new();
        for glyph in cell.sources.iter().map(|s| glyphs[s]) {
            if glyph.direction != Some(0) {
                return None;
            }
            rows.entry(glyph.row).or_default().push(glyph);
        }
        columns.push(rows);
    }
    let [label, first, rest @ ..] = &columns[..] else { return None };
    if label.len() != 1 || first.len() < 2 || rest.iter().any(|rows| !rows.keys().eq(first.keys())) {
        return None;
    }
    let keys: Vec<String> =
        first.values().map(|glyphs| pyext::strip(&cell_text(glyphs, em, None)).to_string()).collect();
    if keys.iter().collect::<HashSet<_>>().len() != keys.len()
        || keys.iter().any(String::is_empty)
        || rest.len() < 2 && !keys.iter().all(|k| is_numeric_value(k))
        || !rest.iter().flat_map(|rows| rows.values()).all(|glyphs| is_numeric_value(&cell_text(glyphs, em, None)))
    {
        return None;
    }
    let bounds = |row: &usize| {
        let glyphs = || columns[1..].iter().flat_map(|rows| &rows[row]);
        Some((geom::smallest(glyphs().map(|g| g.bbox[1]))?, geom::largest(glyphs().map(|g| g.bbox[3]))?))
    };
    let bounds: Vec<(f64, f64)> = first.keys().map(bounds).collect::<Option<_>>()?;
    let center = |(a, b): (f64, f64)| (a + b) / 2.0;
    let (low, high) = (center(bounds[0]), center(bounds[bounds.len() - 1]));
    let middle = geom::median(label.values().flatten().map(|g| geom::center_y(&g.bbox)));
    let tolerance = (0.15 * em).max(0.6);
    if !(low < middle && middle < high)
        || (middle - (low + high) / 2.0).abs() > tolerance
        || (middle - (top + bottom) / 2.0).abs() > tolerance
        || bounds.windows(2).any(|w| w[0].1 >= w[1].0)
    {
        return None;
    }
    let mut edges = vec![top];
    edges.extend(bounds.windows(2).map(|w| (w[0].1 + w[1].0) / 2.0));
    edges.push(bottom);
    Some((keys, edges))
}

/// Which column, or row and column, each character is in.
fn owners<T>(found: &Candidate, place: impl Fn(&Spec) -> T) -> HashMap<usize, T> {
    found.cells.iter().flat_map(|c| c.sources.iter().map(|s| (*s, place(&c.spec)))).collect()
}

/// The same columns with one row between each two rules.
fn by_rules(coarse: &Candidate, text: &Text, lines: &[f64], height: f64, tolerance: f64) -> Option<Candidate> {
    let inside = lines.iter().copied().filter(|y| (0.0..=height).contains(y));
    let mut edges: Vec<f64> = clusters(inside, tolerance).into_iter().map(|(y, _)| y).collect();
    let last = edges.len().checked_sub(1).filter(|last| *last >= 3)?;
    if edges[0] > tolerance || height - edges[last] > tolerance {
        return None;
    }
    (edges[0], edges[last]) = (0.0, height);
    let first = &coarse.cells[..coarse.cols];
    let mut xs: Vec<f64> = first.iter().map(|c| c.spec.bbox[0]).collect();
    xs.push(first[coarse.cols - 1].spec.bbox[2]);
    if coarse.cells.iter().any(|c| c.spec.bbox[0] != xs[c.spec.col] || c.spec.bbox[2] != xs[c.spec.col + 1]) {
        return None;
    }
    let options = Options {
        structure: coarse.structure,
        row_stability: coarse.row_stability,
        column_stability: coarse.column_stability,
        issues: coarse.issues.clone(),
        uses_index: true,
        ..Options::default()
    };
    let specs = plain_grid(&xs, &edges, 0);
    let found = candidate::build(coarse.origin, last, coarse.cols, &specs, text, options)?;
    let is_same =
        found.capture >= 1.0 && found.ambiguity == 0.0 && owners(coarse, |s| s.col) == owners(&found, |s| s.col);
    is_same.then_some(found)
}

/// Splits bands that hold one label and the same rows each.
pub fn refine(input: &Input, text: &Text, coarse: &Candidate) -> Option<Candidate> {
    if coarse.rows < 4
        || coarse.cols < 3
        || text.rows.len() < coarse.rows + 3
        || coarse.capture < 1.0
        || coarse.cells.iter().any(|c| c.spec.rowspan != 1 || c.spec.colspan != 1)
    {
        return None;
    }
    let [width, height] = input.size();
    let tolerance = (0.12 * text.em).max(0.6);
    let strokes = input.strokes();
    let is_full = |r: &&Stroke| r.is_horizontal && r.start <= 0.05 * width && r.end >= 0.95 * width;
    let lines = distinct(strokes.iter().filter(is_full).map(|r| r.at));
    if lines.len() < 4 {
        return None;
    }
    let is_loose = coarse.has(RULE_BAND);
    let ruled = if is_loose { Some(by_rules(coarse, text, &lines, height, tolerance)?) } else { None };
    let base = ruled.as_ref().unwrap_or(coarse);
    let glyphs: HashMap<usize, &Glyph> = text.glyphs.iter().map(|g| (g.source, g)).collect();
    let bands: Vec<&[Cell]> = base.cells.chunk_by(|a, b| a.spec.row == b.spec.row).collect();
    let is_near = |y: f64, others: &[f64]| others.iter().any(|other| (y - other).abs() <= tolerance);
    let mut splits = BTreeMap::new();
    for (row, cells) in bands.iter().enumerate() {
        let b = &cells[0].spec.bbox;
        if is_near(b[1], &lines)
            && is_near(b[3], &lines)
            && let Some(split) = band_rows(cells, &glyphs, text.em)
        {
            splits.insert(row, split);
        }
    }
    let ((first, (keys, first_edges)), (last, (_, last_edges))) = (splits.first_key_value()?, splits.last_key_value()?);
    if splits.len() < 3 || last - first + 1 != splits.len() || splits.values().any(|(k, _)| k != keys) {
        return None;
    }
    if is_loose {
        // Outside of the bands, both grids have to have the same rows.
        let (top, bottom) = (first_edges[0], last_edges[last_edges.len() - 1]);
        let edges =
            |c: &Candidate| -> Vec<f64> { c.cells.iter().flat_map(|c| [c.spec.bbox[1], c.spec.bbox[3]]).collect() };
        let (old, new) = (edges(coarse), edges(base));
        let is_lost = |from: &[f64], to: &[f64]| {
            from.iter().any(|y| (*y < top - tolerance || *y > bottom + tolerance) && !is_near(*y, to))
        };
        if is_lost(&old, &new) || is_lost(&new, &old) {
            return None;
        }
    }
    let mut specs = Vec::new();
    let mut old_rows = Vec::new();
    for (row, cells) in bands.iter().enumerate() {
        let start = old_rows.len();
        let b = cells[0].spec.bbox;
        let edges = splits.get(&row).map_or_else(|| vec![b[1], b[3]], |(_, edges)| edges.clone());
        let count = edges.len() - 1;
        old_rows.extend(std::iter::repeat_n(row, count));
        specs.push(Spec { rowspan: count, ..Spec::single(start, 0, b) });
        for (offset, y) in edges.windows(2).enumerate() {
            let cell =
                |c: &Cell| Spec::single(start + offset, c.spec.col, [c.spec.bbox[0], y[0], c.spec.bbox[2], y[1]]);
            specs.extend(cells[1..].iter().map(cell));
        }
    }
    let mut issues = base.issues.clone();
    issues.push("evidence=repeated_body_bands");
    let options = Options {
        structure: base.structure,
        row_stability: base.row_stability,
        column_stability: base.column_stability,
        issues,
        aligns_rowspans: true,
        uses_index: true,
        ..Options::default()
    };
    let found =
        candidate::build(base.origin, old_rows.len(), base.cols, &specs, text, options).filter(Candidate::is_exact)?;
    (owners(base, |s| (s.row, s.col)) == owners(&found, |s| (old_rows[s.row], s.col))).then_some(found)
}

//! The head of a table that stands above its frame: the port of
//! `table_headers.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use pyext::re;

use crate::geom::{self, BBox};
use crate::model::Line;
use crate::recover::candidate::{Candidate, Cell, Spec, fill};
use crate::recover::engine::Table;
use crate::recover::text::{Glyph, Row, Text, cell_text};
use crate::recover::{Input, is_numeric_value};
use crate::source::Source;
use crate::tables::annotations;

pub struct Head<'a> {
    /// The box of the head and the table.
    pub bbox: BBox,
    pub lines: BTreeSet<i64>,
    pub input: Input<'a>,
    pub table: Table,
}

fn is_measure(text: &str) -> bool {
    is_numeric_value(text) && text.chars().any(pyext::is_decimal)
        || re!(r"^0[xX][0-9a-fA-F]+(?:(?:\s*,\s*|\s+)0[xX][0-9a-fA-F]+)*\Z").is_match(pyext::strip(text))
}

/// The cells with numbers in the first rows, by column.
fn measures(body: &Candidate) -> BTreeMap<usize, Vec<&Cell>> {
    let mut found: BTreeMap<usize, Vec<&Cell>> = BTreeMap::new();
    for cell in &body.cells {
        let spec = &cell.spec;
        if spec.row < 3 && spec.colspan == 1 && spec.rowspan == 1 && is_measure(pyext::strip(&cell.content)) {
            found.entry(spec.col).or_default().push(cell);
        }
    }
    found.retain(|_, cells| cells.len() >= 2 && cells.iter().any(|c| c.spec.row == 0));
    found
}

/// Where the columns begin and end.
fn tracks(body: &Candidate, em: f64) -> Option<Vec<f64>> {
    let mut edges: BTreeMap<usize, f64> = BTreeMap::new();
    for spec in body.cells.iter().map(|c| &c.spec) {
        for (col, x) in [(spec.col, spec.bbox[0]), (spec.col + spec.colspan, spec.bbox[2])] {
            if (edges.entry(col).or_insert(x).to_owned() - x).abs() > 0.05 * em {
                return None;
            }
        }
    }
    let tracks: Vec<f64> = edges.into_values().collect();
    (tracks.len() == body.cols + 1 && crate::recover::rises(&tracks)).then_some(tracks)
}

/// The glyphs of a row by column, if they keep to the columns.
fn labels<'a>(row: &Row, text: &'a Text, tracks: &[f64], em: f64) -> Option<BTreeMap<usize, Vec<&'a Glyph>>> {
    let mut found: BTreeMap<usize, Vec<&Glyph>> = BTreeMap::new();
    let mut glyphs = text.members(row);
    glyphs.sort_by(|a, b| geom::order(a.bbox[0], b.bbox[0]));
    let mut previous: Option<(&Glyph, usize)> = None;
    for glyph in glyphs {
        let (left, right) = (glyph.bbox[0], glyph.bbox[2]);
        let center = (left + right) / 2.0;
        let col = tracks.partition_point(|x| *x <= center).checked_sub(1)?;
        if glyph.direction != Some(0)
            || col >= tracks.len() - 1
            || left < tracks[col] - 0.16 * em
            || right > tracks[col + 1] + 0.16 * em
            || previous.is_some_and(|(before, at)| at != col && left - before.bbox[2] < 0.3 * em)
        {
            return None;
        }
        found.entry(col).or_default().push(glyph);
        previous = Some((glyph, col));
    }
    Some(found)
}

/// The columns under a label that a rule spans, and where the rule is.
fn spanned(upper: &Row, lower: &Row, tracks: &[f64], rails: &[BBox], em: f64) -> Option<(usize, usize, f64)> {
    let gap = lower.bbox[1] - upper.bbox[3];
    if gap <= 0.0 || gap > 0.8 * em || upper.tokens.len() != 1 {
        return None;
    }
    let nearest = |x: f64| geom::first_min(0..tracks.len(), |i| (tracks[*i] - x).abs());
    let mut found: Vec<(usize, usize, f64)> = Vec::new();
    for rail in rails {
        let y = geom::center_y(rail);
        let (start, end) = (nearest(rail[0])?, nearest(rail[2])?);
        if upper.bbox[3] <= y
            && y <= lower.bbox[1]
            && start + 2 <= end
            && end - start < tracks.len() - 1
            && (tracks[start] - rail[0]).abs() <= em
            && (tracks[end] - rail[2]).abs() <= em
            && rail[0] <= upper.bbox[0]
            && upper.bbox[2] <= rail[2]
            && ((upper.bbox[0] + upper.bbox[2] - rail[0] - rail[2]) / 2.0).abs() <= 0.5 * em
            && !found.contains(&(start, end, y))
        {
            found.push((start, end, y));
        }
    }
    let [only] = found[..] else { return None };
    Some(only)
}

/// Whether a label stands over its column's numbers.
fn is_over(label: &[&Glyph], track: (f64, f64), cells: &[&Cell], glyphs: &HashMap<usize, &Glyph>, em: f64) -> bool {
    let extent =
        |glyphs: &[&Glyph]| geom::hull(glyphs.iter().map(|g| &g.bbox)).map(|b| [b[0], (b[0] + b[2]) / 2.0, b[2]]);
    let Some(own) = extent(label) else { return false };
    if ((own[0] + own[2] - track.0 - track.1) / 2.0).abs() <= 0.7 * em {
        return true;
    }
    let below = |cell: &&Cell| {
        let own: Vec<&Glyph> = cell.sources.iter().filter_map(|s| glyphs.get(s).copied()).collect();
        extent(&own)
    };
    let Some(anchors) = cells.iter().map(below).collect::<Option<Vec<_>>>() else { return false };
    (0..3).any(|i| anchors.iter().all(|a| (own[i] - a[i]).abs() <= 0.4 * em))
}

/// The lines that hold these glyphs and nothing else.
fn owners(lines: &[&Line], glyphs: &[&Glyph], protected: &BTreeSet<i64>) -> Option<BTreeSet<i64>> {
    let ids: BTreeSet<usize> = glyphs.iter().map(|g| g.source).collect();
    let mut covered: BTreeSet<usize> = BTreeSet::new();
    let mut owners = BTreeSet::new();
    for line in lines {
        let own: BTreeSet<usize> = line.chars.iter().filter(|c| c.has_text()).map(|c| c.index).collect();
        if own.is_disjoint(&ids) {
            continue;
        }
        if protected.contains(&line.source)
            || !own.is_subset(&ids)
            || !own.is_disjoint(&covered)
            || annotations::starts_caption(&line.text)
            || annotations::is_note(&line.text)
        {
            return None;
        }
        covered.extend(own);
        owners.insert(line.source);
    }
    (covered == ids && ids.len() == glyphs.len()).then_some(owners)
}

/// Looks for the head of `body` right above it. It must not be made of the
/// `protected` lines or lie on the `obstacles`.
pub fn find<'a>(
    source: &Source,
    input: &Input<'a>,
    body: &Table,
    protected: &BTreeSet<i64>,
    obstacles: &[BBox],
) -> Option<Head<'a>> {
    let grid = &body.grid;
    if grid.rows < 3 || grid.cols < 3 {
        return None;
    }
    let measures = measures(grid);
    if measures.len() < 2 {
        return None;
    }
    let (page, angle) = (input.page, input.angle);
    let [left, top, right, bottom] = geom::upright(&input.bbox, page, angle);
    let em = body.text.em;
    let limit = (top - 3.2 * em).max(0.0);
    if limit >= top {
        return None;
    }
    let is_across = !matches!(angle, 90 | 270);
    let rails = source.rules.iter().filter(|r| r.is_horizontal == is_across);
    let rails: Vec<BBox> = rails
        .map(|r| geom::upright(&r.bbox, page, angle))
        .filter(|b| (limit..=top + 0.2 * em).contains(&geom::center_y(b)) && right.min(b[2]) > left.max(b[0]))
        .collect();
    let is_top = |b: &BBox| {
        (geom::center_y(b) - top).abs() <= 0.2 * em && right.min(b[2]) - left.max(b[0]) >= 0.95 * (right - left)
    };
    if !rails.iter().any(is_top) {
        return None;
    }
    let tracks = tracks(grid, em)?;
    let search = geom::turned(&[left, limit, right, top], page, angle);
    let lines: Vec<&Line> =
        source.lines().into_iter().filter(|l| l.angle == angle && geom::intersects(&l.bbox, &search)).collect();
    if lines.is_empty() {
        return None;
    }
    let above = Input { bbox: search, ..*input };
    let text = Text::new(&above)?;
    let row = text.rows.last()?;
    let height = top - limit;
    if row.bbox[3] < height - 0.45 * em || !(0.65 * em..=1.35 * em).contains(&geom::height(&row.bbox)) {
        return None;
    }
    let labels = labels(row, &text, &tracks, em)?;
    if (labels.len() as f64) < f64::max(3.0, 0.65 * grid.cols as f64)
        || !measures.keys().all(|col| labels.contains_key(col))
    {
        return None;
    }
    let content: HashMap<usize, String> =
        labels.iter().map(|(col, glyphs)| (*col, cell_text(glyphs, text.em, None))).collect();
    let has_letter = |text: &str| text.chars().any(pyext::is_alpha);
    let glyphs: HashMap<usize, &Glyph> = body.text.glyphs.iter().map(|g| (g.source, g)).collect();
    let fits = |(col, cells): (&usize, &Vec<&Cell>)| {
        is_over(&labels[col], (tracks[*col], tracks[col + 1]), cells, &glyphs, em)
    };
    if !content.values().any(|text| has_letter(text)) || !measures.iter().all(fits) {
        return None;
    }
    let upper = text.rows.len().checked_sub(2).map(|i| &text.rows[i]);
    let local: Vec<BBox> = rails.iter().map(|b| [b[0] - left, b[1] - limit, b[2] - left, b[3] - limit]).collect();
    let mut cells = Vec::new();
    let (peer_row, peer_top, rows): (usize, f64, Vec<&Row>);
    if let Some((upper, (start, end, y))) = upper.and_then(|u| Some((u, spanned(u, row, &tracks, &local, em)?))) {
        let members = text.members(upper);
        if !(start..end).all(|col| labels.contains_key(&col))
            || members.iter().any(|g| g.direction != Some(0))
            || !has_letter(&upper.tokens[0].text)
        {
            return None;
        }
        let bbox = |from: usize, to: usize| [tracks[from], upper.bbox[1], tracks[to], y];
        let span = Spec { row: 0, col: start, rowspan: 1, colspan: end - start, bbox: bbox(start, end) };
        cells.push(fill(span, &members, em));
        let others = (0..grid.cols).filter(|col| !(start..end).contains(col));
        cells.extend(others.map(|col| fill(Spec::single(0, col, bbox(col, col + 1)), &[], em)));
        (peer_row, peer_top, rows) = (1, y, vec![upper, row]);
    } else {
        // Without a label over it, the row has to differ from the numbers.
        let differs = |(col, cells): &(&usize, &Vec<&Cell>)| {
            let label = &content[col];
            !is_measure(label)
                || pyext::all(label, pyext::is_decimal) && cells.iter().all(|cell| cell.content.contains('.'))
        };
        if 2 * measures.iter().filter(differs).count() <= measures.len() {
            return None;
        }
        (peer_row, peer_top, rows) = (0, row.bbox[1], vec![row]);
    }
    let head_top = rows[0].bbox[1];
    cells.extend(tracks.windows(2).enumerate().map(|(col, x)| {
        let own = labels.get(&col).map_or(&[][..], Vec::as_slice);
        fill(Spec::single(peer_row, col, [x[0], peer_top, x[1], height]), own, em)
    }));
    let selected: Vec<&Glyph> = rows.iter().flat_map(|row| text.members(row)).collect();
    let owners = owners(&lines, &selected, protected)?;
    let place = |bottom: f64| geom::turned(&[left, limit + head_top, right, bottom], page, angle);
    if obstacles.iter().any(|b| geom::intersects(&place(top), b))
        || selected.iter().any(|g| glyphs.contains_key(&g.source))
    {
        return None;
    }
    let table = Table {
        grid: Candidate { rows: peer_row + 1, cells, ..grid.clone() },
        text: Text {
            glyphs: selected.into_iter().cloned().collect(),
            rows: rows.into_iter().cloned().collect(),
            width: text.width,
            em: text.em,
        },
    };
    Some(Head { bbox: place(bottom), lines: owners, input: above, table })
}

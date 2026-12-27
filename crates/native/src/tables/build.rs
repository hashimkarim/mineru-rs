//! Makes blocks of the tables that were found, with their cells, captions and
//! notes: the port of `table_materialization.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::sync::Arc;

use pyext::re;

use super::{Annotation, Table, Verified, annotations, heads, rules, styles};
use crate::block::Block;
use crate::geom::{self, BBox};
use crate::model::{Char, Kind, Line, Rule};
use crate::recover::Input;
use crate::recover::candidate::{build_complete, plain_grid};
use crate::recover::engine::{self, Table as Read};
use crate::recover::text::Row;
use crate::source::{ContinuationGrid, Source};
use crate::{algorithm, glyphs, join, lanes, merging, roles, spatial};

/// What became of the tables of a page.
#[derive(Debug, Default)]
pub struct Built {
    pub tables: Vec<Block>,
    /// Their captions and notes.
    pub notes: Vec<Block>,
    /// The lines that are in one of them.
    pub lines: BTreeSet<i64>,
    /// Grids that stand by themselves inside a drawing.
    pub independent: Vec<BBox>,
}

fn center(bbox: &BBox) -> [f64; 2] {
    [geom::center_x(bbox), geom::center_y(bbox)]
}

fn holds(bbox: &BBox, inner: &BBox) -> bool {
    let [x, y] = center(inner);
    (bbox[0]..=bbox[2]).contains(&x) && (bbox[1]..=bbox[3]).contains(&y)
}

/// Whether no cell has text on both sides of a rule that runs through all rows.
fn keeps_to_rails(input: &Input, body: &Read, band: Option<(f64, f64)>) -> bool {
    let [left, top, right, bottom] = input.bbox;
    let em = body.text.em;
    let (first, last) = band.unwrap_or((top, bottom));
    let is_rail = |r: &&Rule| {
        !r.is_horizontal
            && left + 0.5 * em < r.bbox[0]
            && r.bbox[0] <= r.bbox[2]
            && r.bbox[2] < right - 0.5 * em
            && r.bbox[3].min(last) - r.bbox[1].max(first) >= 0.95 * (last - first)
    };
    let rails = input.rules.iter().filter(is_rail);
    let rails: Vec<BBox> =
        rails.map(|r| [r.bbox[0] - left, r.bbox[1] - top, r.bbox[2] - left, r.bbox[3] - top]).collect();
    let boxes: HashMap<usize, &BBox> = body.text.glyphs.iter().map(|g| (g.source, &g.bbox)).collect();
    !body.grid.cells.iter().any(|cell| {
        rails.iter().any(|rail| {
            let own = || {
                let own = cell.sources.iter().filter_map(|s| boxes.get(s));
                own.filter(|b| (rail[1]..=rail[3]).contains(&geom::center_y(b)))
            };
            own().any(|b| b[2] <= rail[0]) && own().any(|b| b[0] >= rail[2])
        })
    })
}

/// Whether the grid is what was proven before and holds exactly these
/// characters.
fn is_as_proven(input: &Input, body: &Read, verified: &Verified, expected: &BTreeSet<usize>) -> bool {
    let grid = &body.grid;
    let (rows, cols) = (verified.region_rows, verified.region_columns);
    if grid.rows != rows || grid.cols < 2 {
        return false;
    }
    let is_empty = |text: &str| !text.chars().any(pyext::is_alnum);
    if cols != 0
        && (grid.cols != cols || grid.cells.len() != rows * cols || grid.cells.iter().any(|c| is_empty(&c.content)))
    {
        return false;
    }
    let assigned: Vec<usize> = grid.cells.iter().flat_map(|c| c.sources.iter().copied()).collect();
    let sources: BTreeSet<usize> = body.text.glyphs.iter().map(|g| g.source).collect();
    assigned.len() == expected.len()
        && sources == *expected
        && assigned.into_iter().collect::<BTreeSet<usize>>() == sources
        && keeps_to_rails(input, body, verified.region_body)
        && (verified.period_columns == 0 || grid.cols == verified.period_columns)
        && !crosses_gutters(input, body, &verified.region_gutters)
        && verified.region_body.is_none_or(|band| !currency_crosses_rules(input, body, band))
}

/// Whether a cell has words on both sides of a gap that all rows have.
fn crosses_gutters(input: &Input, body: &Read, gutters: &[(f64, f64)]) -> bool {
    let left = input.bbox[0];
    let words = body.text.glyphs.iter().filter(|g| g.is_alnum());
    let boxes: HashMap<usize, &BBox> = words.map(|g| (g.source, &g.bbox)).collect();
    body.grid.cells.iter().any(|cell| {
        let mut own: Vec<&BBox> = cell.sources.iter().filter_map(|s| boxes.get(s).copied()).collect();
        own.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        own.windows(2).any(|w| gutters.iter().any(|(a, b)| w[0][2] <= a - left && w[1][0] >= b - left))
    })
}

/// Whether a currency sign is in the column before its amount, which the rules
/// under the columns show.
fn currency_crosses_rules(input: &Input, body: &Read, band: (f64, f64)) -> bool {
    let glyphs = &body.text.glyphs;
    let em = body.text.em;
    let [left, top, ..] = input.bbox;
    let centers: Vec<f64> = body.text.rows.iter().map(|r: &Row| geom::center_y(&r.bbox)).collect();
    let pitches: Vec<f64> = centers.windows(2).filter(|w| w[1] > w[0]).map(|w| w[1] - w[0]).collect();
    let window = if pitches.is_empty() { 2.5 * em } else { (2.5 * em).max(1.6 * geom::median(pitches)) };
    let is_near = |r: &&Rule| {
        r.is_horizontal
            && geom::width(&r.bbox) >= 2.0 * em
            && (band.0 - window..=band.1 + window).contains(&geom::center_y(&r.bbox))
    };
    let rules = input.rules.iter().filter(is_near);
    let rules: Vec<(f64, f64, f64)> =
        rules.map(|r| (r.bbox[0] - left, r.bbox[2] - left, geom::center_y(&r.bbox) - top)).collect();
    if rules.len() < 2 {
        return false;
    }
    let cells = body.grid.cells.iter();
    let owners: HashMap<usize, (usize, usize)> =
        cells.flat_map(|c| c.sources.iter().map(|s| (*s, (c.spec.row, c.spec.col)))).collect();
    let is_sign = |text: &str| {
        let mut chars = text.chars();
        chars.next().is_some_and(|c| pyext::category(c) == "Sc") && chars.next().is_none()
    };
    for sign in glyphs.iter().filter(|g| is_sign(&g.text)) {
        let owner = owners.get(&sign.source);
        let near: Vec<_> = rules.iter().filter(|r| (geom::center_y(&sign.bbox) - r.2).abs() <= window).collect();
        for &&(start, end, y) in &near {
            let span = start..=end;
            if !span.contains(&geom::center_x(&sign.bbox)) {
                continue;
            }
            let mut right_edges: BTreeMap<usize, f64> = BTreeMap::new();
            let (mut amounts, mut before): (Vec<f64>, Vec<f64>) = (Vec::new(), Vec::new());
            for digit in glyphs.iter().filter(|g| pyext::all(&g.text, pyext::is_decimal)) {
                let x = geom::center_x(&digit.bbox);
                if span.contains(&x) {
                    let edge = right_edges.entry(digit.row).or_insert(x);
                    *edge = edge.max(digit.bbox[2]);
                }
                if digit.row != sign.row {
                    continue;
                }
                let other = owners.get(&digit.source);
                if other == owner {
                    before.push(x);
                } else if other.map(|o| o.0) == owner.map(|o| o.0) && span.contains(&x) && digit.bbox[0] > sign.bbox[2]
                {
                    amounts.push(digit.bbox[2]);
                }
            }
            if before.is_empty() || amounts.is_empty() || before.iter().any(|x| span.contains(x)) {
                continue;
            }
            let has_own_rule = near.iter().any(|(begin, edge, rail)| {
                *edge <= start && (rail - y).abs() <= 0.15 * em && before.iter().any(|x| (*begin..=*edge).contains(x))
            });
            let last = geom::largest(amounts.iter().copied()).unwrap_or(0.0);
            if has_own_rule && right_edges.values().filter(|x| (**x - last).abs() <= 0.5 * em).count() >= 3 {
                return true;
            }
        }
    }
    false
}

/// Boxes for characters of fonts whose own boxes are far too high.
fn high_fonts(chars: &[Arc<Char>]) -> HashMap<usize, BBox> {
    let mut fonts: Vec<Vec<&Char>> = Vec::new();
    let mut known: HashMap<(Option<&str>, i32, i32), usize> = HashMap::new();
    for c in chars {
        let font = &c.font;
        let key = (font.signature.as_ref().map(|s| s.name.as_str()), font.weight, font.flags);
        let i = *known.entry(key).or_insert_with(|| {
            fonts.push(Vec::new());
            fonts.len() - 1
        });
        fonts[i].push(c);
    }
    let mut boxes = HashMap::new();
    for own in fonts {
        let is_ideograph =
            |c: &&&Char| matches!(c.single(), Some('\u{4e00}'..='\u{9fff}')) && c.tight.is_some() && c.origin.is_some();
        let anchors: Vec<&Char> = own.iter().filter(is_ideograph).copied().collect();
        if anchors.len() < 20 {
            continue;
        }
        let em = geom::median(anchors.iter().map(|c| geom::width(&c.bbox)));
        let loose = geom::median(anchors.iter().map(|c| geom::height(&c.bbox)));
        let ink = geom::median(anchors.iter().filter_map(|c| c.tight).map(|b| geom::height(&b)));
        if em <= 0.0 || loose < 2.2 * em || !(0.5 * em..=1.4 * em).contains(&ink) {
            continue;
        }
        for c in own.iter().filter(|c| geom::height(&c.bbox) >= 2.0 * em) {
            if let Some([_, y]) = c.origin {
                boxes.insert(c.index, [c.bbox[0], y - 0.85 * em, c.bbox[2], y + 0.15 * em]);
            }
        }
    }
    boxes
}

/// Notes that stand inside the frame of a table, under its last rule.
fn separate_notes(source: &Source, table: &mut Table) {
    if table.angle != 0 || table.annotations.iter().any(|a| a.kind == Kind::Footnote) {
        return;
    }
    let core = table.core_or_box();
    let is_member = |l: &&Line| {
        core[0] - 2.0 <= l.bbox[0]
            && l.bbox[2] <= core[2] + 2.0
            && (core[1]..=core[3]).contains(&geom::center_y(&l.bbox))
    };
    let members: Vec<&Line> = source.lines().into_iter().filter(is_member).collect();
    let is_wide = |r: &&Rule| {
        r.is_horizontal && geom::overlap_x(&r.bbox, &core) >= 0.8 && (core[1]..=core[3]).contains(&r.bbox[1])
    };
    let mut rules: Vec<f64> = source.rules.iter().filter(is_wide).map(|r| r.bbox[1]).collect();
    rules.sort_by(|a, b| geom::order(*a, *b));
    let mut sorted = members.clone();
    sorted.sort_by(|a, b| geom::order(a.bbox[1], b.bbox[1]));
    for first in sorted {
        if !annotations::is_note(&first.text) || geom::width(&first.bbox) < 0.6 * geom::width(&core) {
            continue;
        }
        let em = lanes::scale(first, &first.bbox);
        let above: Vec<f64> = rules.iter().copied().filter(|y| *y <= first.bbox[1] + 0.1 * em).collect();
        if above.len() < 3 || first.bbox[1] - above[above.len() - 1] > 1.5 * em {
            continue;
        }
        let notes: Vec<&&Line> = members.iter().filter(|l| l.bbox[1] >= first.bbox[1] - 0.2 * em).collect();
        if notes.len() < 2
            || rules.iter().any(|y| *y > first.bbox[3] && *y < core[3] - em)
            || notes.iter().any(|l| (l.bbox[0] - first.bbox[0]).abs() > em)
        {
            continue;
        }
        let lines: Vec<(i64, BBox)> = notes.iter().map(|l| (l.source, l.bbox)).collect();
        table.lines.retain(|id| !lines.iter().any(|(own, _)| own == id));
        table.core = Some([core[0], core[1], core[2], above[above.len() - 1]]);
        if let Some(bbox) = geom::hull(lines.iter().map(|(_, b)| b)) {
            table.annotations.push(Annotation { kind: Kind::Footnote, bbox, lines });
        }
        return;
    }
}

/// The dates and the abstract of a paper are often set like a table. Marks
/// their headings and says whether this is what the box holds.
fn restore_front_matter(source: &mut Source, bbox: &BBox) -> bool {
    if source.index != 0 {
        return false;
    }
    let lines: Vec<&Line> = source.lines().into_iter().filter(|l| l.angle == 0 && holds(bbox, &l.bbox)).collect();
    let fields: Vec<&Line> = lines.iter().copied().filter(|l| roles::field(&l.text).is_some()).collect();
    if fields.iter().filter_map(|l| roles::field(&l.text)).collect::<BTreeSet<_>>().len() < 2 {
        return false;
    }
    let em = geom::median(lines.iter().map(|l| lanes::scale(l, &l.bbox)));
    let hull = |lines: &[&Line]| geom::hull(lines.iter().map(|l| &l.bbox));
    let Some(field_box) = hull(&fields) else { return false };
    let is_prose = |l: &&Line| {
        roles::field(&l.text).is_none()
            && roles::section(&l.text).is_none()
            && (pyext::split_ws(&l.text).count() >= 8 || re!(r"[\u3400-\u9fff]").count(&l.text) >= 12)
            && (l.bbox[0] >= field_box[2] + em || l.bbox[2] <= field_box[0] - em)
    };
    let prose: Vec<&Line> = lines.iter().copied().filter(is_prose).collect();
    let Some(prose_box) = hull(&prose) else { return false };
    let is_flush = |l: &&Line| (l.bbox[0] - prose_box[0]).abs() <= em || (l.bbox[2] - prose_box[2]).abs() <= em;
    let is_abstract = |l: &&Line| {
        roles::section(&l.text) == Some(roles::Section::Abstract)
            && geom::overlap_x(&l.bbox, &prose_box) >= 0.5
            && (0.0..=3.0 * em).contains(&(prose_box[1] - l.bbox[3]))
    };
    if !prose.iter().all(is_flush)
        || prose.len() < 3 && !lines.iter().any(is_abstract)
        || field_box[1].max(prose_box[1]) - field_box[3].min(prose_box[3]) > em
    {
        return false;
    }
    let inner = |is_horizontal: bool| {
        let i = usize::from(is_horizontal);
        let inside = move |r: &&Rule| {
            let at = center(&r.bbox)[i];
            r.is_horizontal == is_horizontal && holds(bbox, &r.bbox) && bbox[i] + em < at && at < bbox[i + 2] - em
        };
        source.rules.iter().filter(inside).count()
    };
    if inner(false) > 0 && inner(true) >= 2 {
        return false;
    }
    let is_heading = |line: &Line| {
        line.angle == 0
            && holds(bbox, &line.bbox)
            && matches!(roles::section(&line.text), Some(roles::Section::Metadata | roles::Section::Abstract))
    };
    for id in &source.ids {
        let line = &mut source.lines[*id];
        if is_heading(line) {
            line.kind = Some(Kind::ParagraphTitle);
            line.is_section_title = true;
        }
    }
    true
}

/// Parts a short last line from a wide first one in another font.
fn split_note<'a>(rows: &[(&'a Line, BBox)]) -> Vec<Vec<(&'a Line, BBox)>> {
    let widest = geom::largest(rows.iter().map(|(_, b)| geom::width(b))).unwrap_or(0.0);
    let left = geom::smallest(rows.iter().map(|(_, b)| b[0])).unwrap_or(0.0);
    let splits = |previous: &(&Line, BBox), current: &(&Line, BBox)| {
        let ((a, above), (b, below)) = (previous, current);
        let (first, second) = (lanes::scale(a, above), lanes::scale(b, below));
        let height = first.max(second);
        let switches_font = a.font.is_some()
            && b.font.is_some()
            && a.font_coverage >= 0.6
            && b.font_coverage >= 0.75
            && !lanes::share_family(a.font.as_ref(), b.font.as_ref());
        let size = |line: &Line, height: f64| if line.em != 0.0 { line.em } else { height };
        let sizes = (size(a, first), size(b, second));
        let gap = below[1] - (above[1] + first);
        geom::width(above) <= 0.45 * widest
            && geom::width(below) >= 0.75 * widest
            && below[0] - left <= 3.0 * height
            && (-0.25 * height..=0.75 * height).contains(&gap)
            && (switches_font || sizes.0.max(sizes.1) / sizes.0.min(sizes.1).max(0.1) >= 1.25)
    };
    rows.chunk_by(|a, b| !splits(a, b)).map(<[_]>::to_vec).collect()
}

/// The blocks of a caption or of notes.
fn note_blocks(source: &Source, angle: i32, note: &Annotation) -> Vec<Block> {
    let size = source.size;
    let parts: HashMap<i64, BBox> = note.lines.iter().copied().collect();
    let own = source.lines().into_iter().filter(|l| parts.contains_key(&l.source));
    let mut rows: Vec<(&Line, BBox)> = own.map(|l| (l, geom::upright(&l.bbox, size, angle))).collect();
    rows.sort_by_key(|(line, _)| line.source);
    let mut blocks = Vec::new();
    for group in split_note(&rows) {
        let content = join::raw_lines(group.iter().map(|(line, _)| line.text.as_str()));
        let Some(bbox) = geom::hull(group.iter().map(|(line, _)| &parts[&line.source])) else { continue };
        if content.is_empty() {
            continue;
        }
        let mut block = Block::new(note.kind, bbox, angle, content);
        for (line, bbox) in &group {
            let ink = lanes::ink_box(line, size).map(|b| geom::upright(&b, size, angle));
            block.has_ink |= ink.is_some();
            block.local_lines.push(*bbox);
            block.local_inks.push(ink.unwrap_or(*bbox));
            block.heights.push(lanes::scale(line, bbox));
            if let Some(font) = line.font.as_ref().filter(|f| line.font_coverage >= 0.5 && !block.fonts.contains(f)) {
                block.fonts.push(font.clone());
            }
        }
        block.is_table_note = true;
        block.retain(&group.iter().map(|(line, _)| *line).collect::<Vec<_>>());
        blocks.push(block);
    }
    blocks
}

/// The captions and notes of a table as blocks.
struct Notes {
    blocks: Vec<Block>,
    lines: BTreeSet<i64>,
    /// Those that no block could be made of.
    failed: Vec<BBox>,
}

impl Notes {
    fn new(source: &Source, angle: i32, annotations: &[Annotation]) -> Self {
        let mut sorted: Vec<(BBox, &Annotation)> =
            annotations.iter().map(|a| (geom::upright(&a.bbox, source.size, angle), a)).collect();
        sorted.sort_by(|(a, first), (b, second)| {
            geom::by_top(a, b).then_with(|| first.kind.name().cmp(second.kind.name()))
        });
        let mut notes = Self { blocks: Vec::new(), lines: BTreeSet::new(), failed: Vec::new() };
        for (_, annotation) in sorted {
            let blocks = note_blocks(source, angle, annotation);
            if blocks.is_empty() {
                notes.failed.push(annotation.bbox);
            } else {
                notes.blocks.extend(blocks);
                notes.lines.extend(annotation.lines.iter().map(|(id, _)| *id));
            }
        }
        notes
    }

    /// The box of the table without them.
    fn body(&self, table: &Table) -> BBox {
        if self.failed.len() == table.annotations.len() {
            return table.bbox;
        }
        self.failed.iter().fold(table.core_or_box(), |b, note| geom::union(&b, note))
    }
}

/// The annotations without lines that turned out to be the table's head.
fn without_lines(source: &Source, table: &Table, head: &BTreeSet<i64>) -> Vec<Annotation> {
    let trim = |a: &Annotation| {
        if !a.lines.iter().any(|(id, _)| head.contains(id)) {
            return Some(a.clone());
        }
        let part = |l: &Line| a.lines.iter().find(|(id, _)| *id == l.source && !head.contains(id)).copied();
        let lines: Vec<(i64, BBox)> = source.lines().into_iter().filter_map(part).collect();
        Some(Annotation { kind: a.kind, bbox: geom::hull(lines.iter().map(|(_, b)| b))?, lines })
    };
    table.annotations.iter().filter_map(trim).collect()
}

/// The lines whose text the table shows.
fn lines_of(source: &Source, table: &Table) -> BTreeSet<i64> {
    let mut lines = table.lines.clone();
    let all = source.lines();
    if let Some(core) = &table.core {
        lines.extend(all.iter().filter(|l| holds(core, &l.bbox)).map(|l| l.source));
    }
    let candidates: Vec<&Line> =
        all.into_iter().filter(|l| l.angle == table.angle && holds(&table.bbox, &l.bbox)).collect();
    if table.angle != 0 {
        if let Some(core) = &table.core {
            let turn = |bbox: &BBox| geom::upright(bbox, source.size, table.angle);
            let (whole, core) = (turn(&table.bbox), turn(core));
            let is_inside = |bbox: &BBox| {
                (whole[1]..=whole[3]).contains(&geom::center_y(bbox)) && geom::overlap_x(bbox, &core) >= 0.05
            };
            lines.extend(candidates.iter().filter(|l| is_inside(&turn(&l.bbox))).map(|l| l.source));
        }
        return lines;
    }
    // Lines that go on where one of the table ends.
    let peers: Vec<&Line> = source.lines().into_iter().filter(|l| l.angle == table.angle).collect();
    let continues = |a: &Line, b: &Line| {
        (a.font.is_none() || b.font.is_none() || a.font == b.font)
            && merging::share_baseline((a.bbox, lanes::scale(a, &a.bbox)), (b.bbox, lanes::scale(b, &b.bbox)), None)
    };
    loop {
        let selected: Vec<&&Line> = peers.iter().filter(|l| lines.contains(&l.source)).collect();
        let new = candidates.iter().filter(|l| !lines.contains(&l.source));
        let new: Vec<i64> = new.filter(|l| selected.iter().any(|s| continues(l, s))).map(|l| l.source).collect();
        if new.is_empty() {
            return lines;
        }
        lines.extend(new);
    }
}

/// The cells of a table as HTML.
struct Html {
    content: String,
    /// The characters in its cells.
    chars: Vec<usize>,
    /// The box and the lines of a table with a head that stood above it.
    head: Option<(BBox, BTreeSet<i64>)>,
}

/// What the cells of a table are read from, and what a head above it must not
/// touch.
struct Reading<'a> {
    source: &'a Source,
    input: Input<'a>,
    keeps_font_styles: bool,
    verified: Option<(&'a Verified, BTreeSet<usize>)>,
    protected: BTreeSet<i64>,
    obstacles: Vec<BBox>,
}

impl Reading<'_> {
    fn html(&self) -> Option<Html> {
        let input = &self.input;
        let mut body = engine::recover(input)?;
        if let Some((xs, ys)) = self.verified.as_ref().and_then(|(v, _)| v.grid.as_ref()) {
            let shift = |edges: &[f64], by: f64| edges.iter().map(|e| e - by).collect::<Vec<f64>>();
            let specs = plain_grid(&shift(xs, input.bbox[0]), &shift(ys, input.bbox[1]), 0);
            body.grid = build_complete(&specs, &body.text, "evidence=independent_closed_grid", false)?;
        }
        let keeps_spacing = self.verified.as_ref().is_some_and(|(v, _)| v.period_columns != 0);
        let options = styles::Options { keeps_font_styles: self.keeps_font_styles, keeps_spacing };
        let mut content = styles::html(&body, input, options);
        let sources = |table: &Read| table.grid.cells.iter().flat_map(|c| c.sources.clone()).collect::<Vec<_>>();
        let mut chars = sources(&body);
        if let Some((verified, expected)) = &self.verified {
            return is_as_proven(input, &body, verified, expected).then_some(Html { content, chars, head: None });
        }
        let mut place = None;
        if let Some(head) = heads::find(self.source, input, &body, &self.protected, &self.obstacles) {
            let options = styles::Options { keeps_spacing: false, ..options };
            let upper = styles::html(&head.table, &head.input, options);
            if let (Some(upper), Some(lower)) =
                (upper.strip_suffix("</tbody></table>"), content.strip_prefix("<table><tbody>"))
            {
                content = format!("{upper}{lower}");
                chars.extend(sources(&head.table));
                place = Some((head.bbox, head.lines));
            }
        }
        Some(Html { content, chars, head: place })
    }
}

/// Makes a block of each table, the surest first. `calibrated` are better
/// boxes for some characters.
pub fn build(source: &mut Source, tables: &mut [Table], calibrated: &HashMap<usize, BBox>) -> Built {
    let mut built = Built::default();
    if tables.is_empty() {
        return built;
    }
    let mut boxes = high_fonts(&source.chars);
    boxes.extend(calibrated);
    let mend = |c: &Arc<Char>| match boxes.get(&c.index) {
        Some(bbox) => Arc::new(Char { bbox: *bbox, ..(**c).clone() }),
        None => c.clone(),
    };
    let chars: Vec<Arc<Char>> = source.chars.iter().map(mend).collect();
    let mut order: Vec<usize> = (0..tables.len()).collect();
    order.sort_by(|a, b| geom::order(tables[*b].score, tables[*a].score));
    let mut accepted: Vec<BBox> = Vec::new();
    for i in order {
        if let Some(verified) = &tables[i].verified {
            if verified.period_dependencies.iter().any(|b| !accepted.contains(b)) {
                continue;
            }
        } else {
            separate_notes(source, &mut tables[i]);
        }
        let table = &tables[i];
        if accepted.iter().any(|b| geom::share_of_smaller(&table.bbox, b) >= 0.5) {
            continue;
        }
        let mut notes = Notes::new(source, table.angle, &table.annotations);
        let mut lines = if table.verified.is_some() { table.lines.clone() } else { lines_of(source, table) };
        lines.extend(table.annotations.iter().flat_map(|a| a.lines.iter().map(|(id, _)| *id)));
        lines.retain(|id| !notes.lines.contains(id));
        let mut bbox = notes.body(table);

        let drawn = if table.is_grid_authoritative { &[][..] } else { &source.rules[..] };
        let rules: Vec<Rule> = drawn.iter().chain(&table.grid).copied().collect();
        let expected = || {
            let own = source.lines().into_iter().filter(|l| lines.contains(&l.source));
            own.flat_map(|l| l.chars.iter().filter(|c| c.has_text()).map(|c| c.index)).collect()
        };
        let others = || tables.iter().enumerate().filter(|(j, _)| *j != i).map(|(_, t)| t);
        let own_notes = table.annotations.iter().filter(|a| a.kind != Kind::Caption);
        let taken = others().flat_map(|t| &t.annotations).chain(own_notes);
        let taken = taken.flat_map(|a| a.lines.iter().map(|(id, _)| *id)).chain(built.lines.iter().copied());
        let obstacles = [&source.images, &source.form_boxes, &source.signatures].into_iter().flatten().copied();
        let captions = table.settled_captions.iter().map(|(row, _)| geom::turned(row, source.size, table.angle));
        let reading = Reading {
            source,
            input: Input {
                bbox,
                page: source.size,
                angle: table.angle,
                chars: &chars,
                rules: &rules,
                paths: if table.is_grid_authoritative { &[] } else { &source.paths },
            },
            keeps_font_styles: table.keeps_font_styles || boxes.values().any(|b| holds(&bbox, b)),
            verified: table.verified.as_deref().map(|v| (v, expected())),
            protected: taken.collect(),
            obstacles: obstacles.chain(others().map(Table::core_or_box)).chain(captions).collect(),
        };
        let html = reading.html().filter(|html| !html.content.is_empty());
        let (content, glyphs) = if let Some(html) = html {
            if let Some((whole, head)) = html.head {
                notes = Notes::new(source, table.angle, &without_lines(source, table, &head));
                lines.extend(head);
                bbox = whole;
            }
            (html.content, glyphs::from_indices(html.chars))
        } else {
            if table.verified.is_some() || restore_front_matter(source, &bbox) {
                continue;
            }
            let mut content = spatial::table_text(&source.chars, &bbox, table.angle);
            if table.settled_captions.is_empty() {
                content = algorithm::project(&source.chars, &bbox, table.angle, content);
            }
            (content, glyphs::of_chars(spatial::within(&source.chars, &bbox).into_iter().map(|c| &**c)))
        };
        if pyext::strip(&content).is_empty() {
            continue;
        }
        let mut block = Block::new(Kind::Table, bbox, table.angle, content);
        block.glyphs = glyphs;
        block.caption_rows.clone_from(&table.settled_captions);
        if let Some(verified) = &table.verified {
            block.is_period_table = verified.period_columns != 0;
            if verified.region_columns != 0 {
                built.independent.push(bbox);
            }
        }
        built.tables.push(block);
        built.notes.extend(notes.blocks);
        accepted.push(table.bbox);
        built.lines.extend(lines);
        built.lines.extend(notes.lines);
    }
    built.tables.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    built.notes.sort_by(|a, b| geom::by_top(&a.bbox, &b.bbox));
    built
}

/// The columns of a table that ends the page, if it is drawn as a closed grid.
/// `others` are the boxes of all else but the marginals.
pub fn trailing_grid<'a>(
    source: &Source,
    tables: impl IntoIterator<Item = &'a Block>,
    others: impl IntoIterator<Item = BBox>,
) -> Option<ContinuationGrid> {
    let upright = tables.into_iter().filter(|b| b.kind == Kind::Table && b.angle == 0);
    let bbox = geom::first_max(upright, |b| b.bbox[3])?.bbox;
    let heights: Vec<f64> = source.lines().iter().map(|l| l.height).filter(|h| *h > 0.0).collect();
    let em = if heights.is_empty() { 1.0 } else { geom::median(heights) };
    let slack = (0.25 * em).max(2.0);
    let width = source.size[0];
    if others.into_iter().any(|b| b[3] > bbox[3] + slack) {
        return None;
    }
    let positions = rules::frame_tracks(source, &bbox, em, slack)?;
    let edges = (positions[0] - bbox[0]).abs().max((positions[positions.len() - 1] - bbox[2]).abs());
    (positions.len() >= 3 && edges <= slack).then(|| ContinuationGrid {
        page: source.index,
        angle: 0,
        positions: positions.iter().map(|x| x / width).collect(),
        tolerance: slack / width,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn line(text: &str, bbox: BBox) -> Line {
        Line { height: 10.0, ..Line::new(text.into(), bbox, 0) }
    }

    #[test]
    fn a_short_line_before_a_wide_one_in_a_larger_font_is_a_caption_of_its_own() {
        let title = line("Table 3", [0.0, 0.0, 40.0, 10.0]);
        let body = Line { height: 14.0, ..line("The results of all years", [0.0, 12.0, 200.0, 26.0]) };
        let rows = [(&title, title.bbox), (&body, body.bbox)];
        assert_eq!(split_note(&rows).len(), 2);
        assert_eq!(split_note(&rows[..1]).len(), 1);
        assert!(split_note(&[]).is_empty());
    }
}

//! Tables: from paragraphs with marks to rows and cells.

use std::collections::{BTreeSet, HashMap};
use std::iter::Peekable;
use std::rc::Rc;

use super::looks::{CellLook, RowLook};
use super::parser::Paragraph;
use crate::legacy::Counter;
use crate::{Result, wrong};

/// Python gives up on tables in more tables than this.
const MAX_DEPTH: usize = 900;

pub enum Part {
    Paragraph(Paragraph),
    Table(Table),
}

pub struct Cell {
    pub parts: Vec<Part>,
    pub rows: usize,
    pub columns: usize,
}

#[derive(Default)]
pub struct Row {
    pub cells: Vec<Cell>,
    pub is_header: bool,
}

pub struct Table {
    pub rows: Vec<Row>,
}

/// The cells of a row as they are in the file, and its look.
type RawRow = (Vec<Vec<Part>>, Option<Rc<RowLook>>);

/// Reads a table that is in `depth` tables, itself counted.
pub fn read(
    from: &mut Peekable<impl Iterator<Item = Paragraph>>,
    depth: i64,
    nesting: usize,
    counter: &Counter,
) -> Result<Table> {
    fn next(
        from: &mut Peekable<impl Iterator<Item = Paragraph>>,
        depth: i64,
        nesting: usize,
        counter: &Counter,
    ) -> Result<Option<Part>> {
        let Some(own) = from.peek().map(|paragraph| paragraph.depth).filter(|own| *own > 0 && *own >= depth) else {
            return Ok(None);
        };
        if own > depth {
            return read(from, own, nesting + 1, counter).map(|table| Some(Part::Table(table)));
        }
        Ok(from.next().map(Part::Paragraph))
    }
    if nesting > MAX_DEPTH {
        return wrong("tables are nested too deeply");
    }
    let mut rows: Vec<RawRow> = Vec::new();
    let (mut cells, mut parts) = (Vec::new(), Vec::new());
    while let Some(part) = next(from, depth, nesting, counter)? {
        let Part::Paragraph(paragraph) = part else {
            parts.push(part);
            continue;
        };
        let (ends_row, ends_cell) = (paragraph.ends_row, paragraph.ends_cell);
        let row = paragraph.row.clone();
        if paragraph.is_visible() || !ends_row && !ends_cell {
            parts.push(Part::Paragraph(paragraph));
        }
        if ends_row {
            if !parts.is_empty() {
                cells.push(std::mem::take(&mut parts));
            }
            if !cells.is_empty() {
                rows.push((std::mem::take(&mut cells), row));
            }
        } else if ends_cell {
            cells.push(std::mem::take(&mut parts));
        }
    }
    if !parts.is_empty() {
        cells.push(parts);
    }
    if !cells.is_empty() {
        rows.push((cells, None));
    }
    Ok(Table { rows: merge(rows, counter)? })
}

/// The edges of the cells of a row, counted if the file does not say them, and
/// their looks.
fn looks(row: &RawRow) -> (Vec<i64>, Vec<CellLook>) {
    let count = row.0.len();
    let known = row.1.as_ref().filter(|look| look.edges.len() > count);
    let edges = known.map(|look| look.edges[..=count].iter().map(|edge| (*edge).into()).collect());
    let mut cells = known.map_or(Vec::new(), |look| look.cells.clone());
    cells.resize(count, CellLook::default());
    (edges.unwrap_or_else(|| (0..=count as i64).collect()), cells)
}

/// Puts merged cells together.
fn merge(rows: Vec<RawRow>, counter: &Counter) -> Result<Vec<Row>> {
    let looks: Vec<_> = rows.iter().map(looks).collect();
    let all: BTreeSet<i64> = looks.iter().flat_map(|(edges, _)| edges.iter().copied()).collect();
    let index: HashMap<i64, i64> = all.into_iter().zip(0..).collect();
    // The rows and numbers of the cells that go on below, by their columns.
    let mut origins: HashMap<[i64; 2], (usize, usize)> = HashMap::new();
    let mut out: Vec<Row> = Vec::new();
    for ((cells, look), (edges, looks)) in rows.into_iter().zip(looks) {
        out.push(Row { cells: Vec::new(), is_header: look.is_some_and(|look| look.is_header) });
        let y = out.len() - 1;
        for ((parts, ends), look) in cells.into_iter().zip(edges.windows(2)).zip(looks) {
            let place = [index[&ends[0]], index[&ends[1]]];
            let columns = (place[1] - place[0]).max(1) as usize;
            if look.continues_left
                && let Some(last) = out[y].cells.last_mut()
            {
                last.columns += columns;
                last.parts.extend(parts);
                continue;
            }
            match origins.get(&place).filter(|_| look.continues_up) {
                Some((row, cell)) => out[*row].cells[*cell].rows += 1,
                None => {
                    if look.begins_down {
                        origins.insert(place, (y, out[y].cells.len()));
                    }
                    out[y].cells.push(Cell { parts, rows: 1, columns });
                }
            }
            counter.add(columns)?;
        }
    }
    Ok(out)
}

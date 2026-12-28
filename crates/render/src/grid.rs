//! Tables in HTML as whole grids of cells: the port of
//! `render/_internal/common/html_table.py`.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use soup::{Id, Soup};

/// How deep tables may stand in tables.
pub const MAX_DEPTH: usize = 4;
const MAX_ROWS: usize = 500;
const MAX_COLUMNS: usize = 100;
const MAX_SLOTS: usize = 10_000;
/// The width of the parts of a very wide table.
const PART_COLUMNS: usize = 12;

#[derive(Clone, Copy, Debug)]
pub struct Cell {
    pub id: Id,
    pub row: usize,
    pub column: usize,
    pub rows: usize,
    pub columns: usize,
    pub is_header: bool,
}

/// How large a table may be.
#[derive(Clone, Copy, PartialEq)]
pub enum Size {
    Small,
    /// Large ones are divided.
    Divided,
    /// Whatever Word can show.
    Any,
}

pub struct Grid {
    pub table: Id,
    pub rows: usize,
    pub columns: usize,
    pub cells: Vec<Cell>,
    /// The rows that are headers.
    pub headers: Vec<usize>,
}

impl Grid {
    /// The number of the cell in each place, row by row.
    pub fn places(&self) -> Vec<usize> {
        let mut out = vec![0; self.rows * self.columns];
        for (number, cell) in self.cells.iter().enumerate() {
            for row in cell.row..cell.row + cell.rows {
                let start = row * self.columns + cell.column;
                out[start..start + cell.columns].fill(number);
            }
        }
        out
    }
}

pub fn parent_table(soup: &Soup, id: Id) -> Option<Id> {
    std::iter::successors(soup.parent(id), |id| soup.parent(*id)).find(|id| soup.name(*id) == Some("table"))
}

/// The tables in a tree, or the table `root` itself.
pub fn grids(soup: &Soup, root: Id, size: Size) -> Result<Vec<Grid>, String> {
    let tables: Vec<Id> = if soup.name(root) == Some("table") {
        vec![root]
    } else {
        let outer = parent_table(soup, root);
        soup.find_all(root, &["table"]).into_iter().filter(|id| parent_table(soup, *id) == outer).collect()
    };
    if tables.is_empty() {
        return Err("HTML does not contain a top-level table".into());
    }
    let mut out = Vec::new();
    for table in tables {
        let grid = grid(soup, table, size)?;
        if size == Size::Divided {
            out.extend(parts(grid)?);
        } else {
            out.push(grid);
        }
    }
    Ok(out)
}

fn grid(soup: &Soup, table: Id, size: Size) -> Result<Grid, String> {
    let rows: Vec<Id> =
        soup.find_all(table, &["tr"]).into_iter().filter(|row| parent_table(soup, *row) == Some(table)).collect();
    let (most, most_rows, most_columns) = match size {
        Size::Small => (MAX_SLOTS, MAX_ROWS, MAX_COLUMNS),
        Size::Divided => (MAX_ROWS * MAX_COLUMNS, MAX_ROWS * MAX_COLUMNS, MAX_ROWS * MAX_COLUMNS),
        Size::Any => (5_000_000, 5_000_000, MAX_SLOTS),
    };
    if rows.is_empty() || rows.len() > most_rows {
        return Err(format!("Table row count must be between 1 and {most_rows}"));
    }
    let mut taken: HashMap<(usize, usize), bool> = HashMap::new();
    let mut cells = Vec::new();
    let mut columns = 0;
    for (row, id) in rows.iter().enumerate() {
        let mut column = 0;
        for &cell in soup.children(*id).iter().filter(|id| matches!(soup.name(**id), Some("td" | "th"))) {
            while taken.contains_key(&(row, column)) {
                column += 1;
            }
            let (down, across) = (span(soup, cell, "rowspan")?, span(soup, cell, "colspan")?);
            if row + down > rows.len() {
                return Err(format!("rowspan exceeds table bounds at row={row}, column={column}"));
            }
            if column + across > most_columns || taken.len() + down * across > most {
                return Err(format!("Table occupancy exceeds {most} slots"));
            }
            let is_header = soup.name(cell) == Some("th");
            for place in (row..row + down).flat_map(|row| (column..column + across).map(move |column| (row, column))) {
                if taken.insert(place, is_header).is_some() {
                    return Err(format!("Cell span overlaps row={}, column={}", place.0, place.1));
                }
            }
            cells.push(Cell { id: cell, row, column, rows: down, columns: across, is_header });
            column += across;
            columns = columns.max(column);
        }
    }
    if cells.is_empty() {
        return Err("Table must contain at least one cell".into());
    }
    if taken.len() != rows.len() * columns {
        return Err("Table occupancy is not rectangular".into());
    }
    let is_header = |(row, id): (usize, &Id)| {
        let mut around = std::iter::successors(soup.parent(*id), |id| soup.parent(*id)).take_while(|id| *id != table);
        let is_whole = || (0..columns).all(|column| taken[&(row, column)]);
        (around.any(|id| soup.name(id) == Some("thead")) || is_whole()).then_some(row)
    };
    let headers = rows.iter().enumerate().filter_map(is_header).collect();
    Ok(Grid { table, rows: rows.len(), columns, cells, headers })
}

fn span(soup: &Soup, cell: Id, name: &str) -> Result<usize, String> {
    let Some(value) = soup.attr(cell, name) else { return Ok(1) };
    let value = value.joined();
    let digits = pyext::strip(&value);
    let is_number = !digits.is_empty() && digits.bytes().all(|b| b.is_ascii_digit());
    let span = digits.trim_start_matches('0').parse().ok().filter(|span| is_number && (1..=MAX_SLOTS).contains(span));
    span.ok_or_else(|| format!("Invalid {name}: {value}"))
}

/// Where to cut `size` rows or columns into parts of about `limit`.
fn cuts(size: usize, limit: usize, blocked: &BTreeSet<usize>) -> Vec<usize> {
    let mut cuts = vec![0];
    let mut last = 0;
    while last + limit < size {
        let mut end = last + limit;
        while blocked.contains(&end) {
            end -= 1;
        }
        if end == last {
            end += limit;
            while blocked.contains(&end) {
                end += 1;
            }
        }
        cuts.push(end);
        last = end;
    }
    if last != size {
        cuts.push(size);
    }
    cuts
}

fn parts(grid: Grid) -> Result<Vec<Grid>, String> {
    if grid.columns <= 2 * PART_COLUMNS && grid.rows <= MAX_ROWS && grid.rows * grid.columns <= MAX_SLOTS {
        return Ok(vec![grid]);
    }
    let blocked = |inner: fn(&Cell) -> std::ops::Range<usize>| grid.cells.iter().flat_map(inner).collect();
    let xs = cuts(grid.columns, PART_COLUMNS, &blocked(|c| c.column + 1..c.column + c.columns));
    let widest = xs.windows(2).map(|pair| pair[1] - pair[0]).max().unwrap_or_default();
    if widest > MAX_COLUMNS {
        return Err("Cannot split merged columns within the table limit".into());
    }
    let height = MAX_ROWS.min(MAX_SLOTS / widest);
    let ys = cuts(grid.rows, height, &blocked(|c| c.row + 1..c.row + c.rows));
    if ys.windows(2).any(|pair| pair[1] - pair[0] > height) {
        return Err("Cannot split merged rows within the table limit".into());
    }
    let mut groups: BTreeMap<(usize, usize), Vec<Cell>> = BTreeMap::new();
    for cell in &grid.cells {
        let i = xs.partition_point(|x| *x <= cell.column) - 1;
        let j = ys.partition_point(|y| *y <= cell.row) - 1;
        let moved = Cell { row: cell.row - ys[j], column: cell.column - xs[i], ..*cell };
        groups.entry((i, j)).or_default().push(moved);
    }
    let part = |((i, j), cells): ((usize, usize), Vec<Cell>)| {
        let rows = ys[j]..ys[j + 1];
        let headers = grid.headers.iter().filter(|row| rows.contains(row)).map(|row| row - rows.start).collect();
        Grid { table: grid.table, rows: rows.len(), columns: xs[i + 1] - xs[i], cells, headers }
    };
    Ok(groups.into_iter().map(part).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn read(html: &str) -> Result<Vec<Grid>, String> {
        grids(&Soup::parse(html), 0, Size::Divided)
    }

    #[test]
    fn cells_that_span() {
        let grid =
            &read("<table><tr><th rowspan=2>a</th><th colspan=2>b</th></tr><tr><td>c</td><td>d</td></tr></table>")
                .unwrap()[0];
        assert_eq!((grid.rows, grid.columns, grid.headers.as_slice()), (2, 3, [0].as_slice()));
        assert_eq!(grid.places(), [0, 1, 1, 0, 2, 3]);
        for wrong in
            ["<tr><td rowspan=2>", "<tr><td>a</td></tr><tr><td>b</td><td>c</td></tr>", "<tr><td colspan=0>", ""]
        {
            assert!(read(&format!("<table>{wrong}</table>")).is_err(), "{wrong}");
        }
    }

    #[test]
    fn wide_tables_are_divided() {
        let cells = |n: usize| "<td>x</td>".repeat(n);
        let html =
            format!("<table><tr>{}</tr><tr>{}<td colspan=4>y</td>{}</tr></table>", cells(30), cells(10), cells(16));
        let widths: Vec<usize> = read(&html).unwrap().iter().map(|grid| grid.columns).collect();
        assert_eq!(widths, [10, 12, 8]);
    }
}

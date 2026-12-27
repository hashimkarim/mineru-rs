//! Puts the rows of a table under those of the page before: the port of
//! `content/table/{content,grid}.py`.

use std::collections::{BTreeMap, HashMap, HashSet};

use soup::{AttrValue, Id, Soup, StrKind};

use super::{CELLS, Table, Taken, of_kind, span, spans};
use crate::block::{Block, Content, Kind};
use crate::text;

/// Which column of the merged table each edge between columns became.
#[derive(Clone, Debug, PartialEq)]
pub struct Columns {
    count: i64,
    edges: BTreeMap<i64, i64>,
    new_count: i64,
}

impl Columns {
    fn unchanged(count: i64) -> Self {
        Self { count, edges: (0..=count).map(|i| (i, i)).collect(), new_count: count }
    }

    fn then(&self, next: &Self) -> Option<Self> {
        let edges = self.edges.iter().filter_map(|(from, to)| Some((*from, *next.edges.get(to)?)));
        (self.new_count == next.count).then(|| Self {
            count: self.count,
            edges: edges.collect(),
            new_count: next.new_count,
        })
    }

    /// Flags of the old columns for the new ones.
    fn project(&self, flags: &[u8]) -> Option<Vec<u8>> {
        let (first, last) = (self.edges.first_key_value()?.0, self.edges.last_key_value()?.0);
        if flags.len() as i64 != self.count || flags.iter().any(|f| *f > 1) || (*first, *last) != (0, self.count) {
            return None;
        }
        let mut out = vec![0; usize::try_from(self.new_count).ok()?];
        let edges: Vec<(i64, i64)> = self.edges.iter().map(|(a, b)| (*a, *b)).collect();
        for pair in edges.windows(2) {
            let own = &flags[pair[0].0 as usize..pair[1].0 as usize];
            let flag = own.first().filter(|flag| own.iter().all(|f| f == *flag))?;
            let (start, end) = (pair[0].1, pair[1].1);
            if !(0 <= start && start < end && end <= self.new_count) {
                return None;
            }
            out[start as usize..end as usize].fill(*flag);
        }
        Some(out)
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct Cell {
    id: Id,
    row: usize,
    start: i64,
    end: i64,
}

/// The cells of rows that fill all columns, and for each row the cell of
/// each column. `None` if cells overlap, leave gaps or hold tables.
type Grid = (Vec<Cell>, Vec<HashMap<i64, Cell>>);

fn grid(soup: &Soup, rows: &[Id], columns: i64) -> Option<Grid> {
    if columns <= 0 || rows.is_empty() {
        return None;
    }
    let mut taken: HashMap<usize, HashMap<i64, Cell>> = HashMap::new();
    let (mut cells, mut owners) = (Vec::new(), Vec::new());
    for (index, row) in rows.iter().enumerate() {
        let mut column = 0;
        for id in soup.children(*row).iter().copied().filter(|c| soup.name(*c).is_some_and(|n| CELLS.contains(&n))) {
            while taken.get(&index).is_some_and(|t| t.contains_key(&column)) {
                column += 1;
            }
            let (width, height) = spans(soup, id)?;
            if soup.find(id, "table").is_some() || width <= 0 || height <= 0 || column + width > columns {
                return None;
            }
            let cell = Cell { id, row: index, start: column, end: column + width };
            for offset in 0..height as usize {
                let row = taken.entry(index + offset).or_default();
                for column in cell.start..cell.end {
                    if row.insert(column, cell).is_some() {
                        return None;
                    }
                }
            }
            cells.push(cell);
            column = cell.end;
        }
        let row = taken.remove(&index).unwrap_or_default();
        if row.len() as i64 != columns {
            return None;
        }
        owners.push(row);
    }
    Some((cells, owners))
}

/// How the columns of `table` become those of `wider`, by a row of each with
/// the same cells.
fn by_row(table: &Table, row: usize, wider: &Table, wider_row: usize) -> Option<Columns> {
    let (own, other) = (table.segments(row)?, wider.segments(wider_row)?);
    if own.is_empty() || own.len() != other.len() {
        return None;
    }
    let mut edges = BTreeMap::from([(0, 0)]);
    let mut ends = (0, 0);
    for (a, b) in own.iter().zip(&other) {
        if (a.0, b.0) != ends {
            return None;
        }
        ends = (a.1, b.1);
        edges.insert(a.1, b.1);
    }
    if ends != (table.columns, wider.columns) {
        return None;
    }
    if table.columns == wider.columns {
        return edges.iter().all(|(a, b)| a == b).then(|| Columns::unchanged(table.columns));
    }
    Some(Columns { count: table.columns, edges, new_count: wider.columns })
}

/// Gives both tables the same columns.
fn align(previous: &mut Table, current: &mut Table, headers: usize) -> Option<(Columns, Columns)> {
    let grids = [
        grid(&previous.soup, &previous.rows, previous.columns)?.0,
        grid(&current.soup, &current.rows, current.columns)?.0,
    ];
    let last = previous.rows.len() - 1;
    let (before, after) = if previous.columns >= current.columns {
        (Columns::unchanged(previous.columns), by_row(current, headers, previous, last)?)
    } else {
        (by_row(previous, last, current, headers)?, Columns::unchanged(current.columns))
    };
    for ((table, cells), columns) in [previous, current].into_iter().zip(grids).zip([&before, &after]) {
        let width = |cell: &Cell| Some(columns.edges.get(&cell.end)? - columns.edges.get(&cell.start)?);
        let widths: Vec<i64> = cells.iter().map(width).collect::<Option<_>>()?;
        for (cell, width) in cells.iter().zip(widths).filter(|(cell, width)| cell.end - cell.start != *width) {
            table.soup.set_attr(cell.id, "colspan", &width.to_string());
        }
    }
    Some((before, after))
}

fn has_meaning(soup: &Soup, cell: Id) -> bool {
    let shown = &["img", "svg", "math", "eq", "table", "figure", "object", "embed", "canvas"];
    !soup.text(cell, "", true).is_empty() || !soup.find_all(cell, shown).is_empty()
}

/// The first column of each cell of a row.
fn starts(table: &Table, rows: &[Id], index: usize) -> Option<Vec<i64>> {
    let sources = sources_of(&table.soup, rows, index)?;
    let mut column = 0;
    let mut out = Vec::new();
    for cell in table.soup.find_all(rows[index], CELLS) {
        while sources.get(&column).is_some_and(|row| *row < index) {
            column += 1;
        }
        out.push(column);
        column += span(&table.soup, cell, "colspan")?;
    }
    Some(out)
}

/// For each column of a row the row of the cell that covers it.
fn sources_of(soup: &Soup, rows: &[Id], target: usize) -> Option<HashMap<i64, usize>> {
    let mut taken: HashMap<usize, HashMap<i64, usize>> = HashMap::new();
    for (index, row) in rows.iter().enumerate().take(target + 1) {
        let mut column = 0;
        for cell in soup.find_all(*row, CELLS) {
            while taken.get(&index).is_some_and(|t| t.contains_key(&column)) {
                column += 1;
            }
            let (width, height) = spans(soup, cell)?;
            for offset in 0..usize::try_from(height).unwrap_or(0).min(target + 1 - index) {
                taken.entry(index + offset).or_default().extend((column..column + width).map(|c| (c, index)));
            }
            column += width;
        }
    }
    Some(taken.remove(&target).unwrap_or_default())
}

/// Empty cells that stand where cells of the table above still reach go or
/// become shorter.
fn clip_blank(table: &mut Table, rows: &[Id], tail: &Taken) -> Option<()> {
    if rows.is_empty() || tail.is_empty() {
        return Some(());
    }
    let (mut gone, mut moved) = (Vec::new(), Vec::new());
    for (index, row) in rows.iter().enumerate() {
        let starts = starts(table, rows, index)?;
        for (cell, start) in table.soup.find_all(*row, CELLS).into_iter().zip(starts) {
            let (width, height) = spans(&table.soup, cell)?;
            if height <= 1 || width <= 0 || has_meaning(&table.soup, cell) {
                continue;
            }
            let covered = |offset: &usize| {
                tail.get(&(index + offset)).is_some_and(|t| (start..start + width).all(|c| t.contains(&c)))
            };
            let hidden = (0..height as usize).take_while(covered).count();
            let (left, target) = (height as usize - hidden, index + hidden);
            if hidden == 0 || left > 0 && target >= rows.len() {
                continue;
            }
            gone.push(cell);
            if left > 0 {
                moved.push((target, start, cell, left));
            }
        }
    }
    let soup = &mut table.soup;
    let mut copies = Vec::new();
    for (target, start, cell, left) in moved {
        let copy = soup.copy(cell);
        match left {
            1 => soup.remove_attr(copy, "rowspan"),
            _ => soup.set_attr(copy, "rowspan", &left.to_string()),
        }
        copies.push((target, start, copy));
    }
    gone.into_iter().for_each(|cell| soup.extract(cell));
    copies.sort_by_key(|(target, start, _)| std::cmp::Reverse((*target, *start)));
    for (target, start, cell) in copies {
        let at = starts(table, rows, target)?.iter().position(|s| *s >= start);
        let next = at.map(|i| table.soup.find_all(rows[target], CELLS)[i]);
        let place = next.and_then(|next| Some((table.soup.parent(next)?, next)));
        match place {
            Some((parent, next)) => {
                let at = table.soup.children(parent).iter().position(|c| *c == next).unwrap_or(usize::MAX);
                table.soup.insert(parent, at, cell);
            }
            None => table.soup.append(rows[target], cell),
        }
    }
    Some(())
}

/// The strings at the start or end of a cell up to the first that is no
/// plain text, from the edge on.
fn edge_strings(soup: &Soup, cell: Id, from_end: bool) -> Vec<Id> {
    let is_formula = |id: Id| {
        let class = match soup.attr(id, "class") {
            Some(AttrValue::List(items)) => items.iter().any(|i| i == "docvortex-math"),
            Some(AttrValue::Text(text)) => text.contains("docvortex-math"),
            None => false,
        };
        class
            || matches!(
                soup.attr_str(id, "data-block-type"),
                Some("equation" | "code" | "code_body" | "algorithm" | "algorithm_body")
            )
            || soup.attr(id, "data-docvortex-latex").is_some()
            || soup.attr(id, "data-formula-display").is_some()
    };
    let is_inline = |name: &str| {
        matches!(
            name,
            "a" | "abbr"
                | "b"
                | "bdi"
                | "bdo"
                | "big"
                | "cite"
                | "del"
                | "em"
                | "font"
                | "i"
                | "ins"
                | "mark"
                | "s"
                | "small"
                | "span"
                | "strike"
                | "strong"
                | "sub"
                | "sup"
                | "u"
        )
    };
    let mut out = Vec::new();
    let mut stack = vec![cell];
    while let Some(id) = stack.pop() {
        match soup.name(id) {
            None if soup.string_kind(id) != Some(StrKind::Text) => {}
            None if soup.string(id).is_some_and(|text| !text.is_empty()) => out.push(id),
            None => {}
            Some(name) if is_formula(id) || id != cell && !is_inline(name) => break,
            Some(_) if from_end => stack.extend(soup.children(id)),
            Some(_) => stack.extend(soup.children(id).iter().rev()),
        }
    }
    out
}

fn append_content(soup: &mut Soup, target: Id, source: Id) {
    let text =
        |soup: &Soup, ids: &mut dyn Iterator<Item = &Id>| -> String { ids.filter_map(|id| soup.string(*id)).collect() };
    let ends = edge_strings(soup, target, true);
    let before = text(soup, &mut ends.iter().rev());
    let after = text(soup, &mut edge_strings(soup, source, false).iter());
    if !before.is_empty()
        && !after.is_empty()
        && !before.ends_with(pyext::is_space)
        && !after.starts_with(pyext::is_space)
    {
        let (kept, separator) = text::boundary(&before, &after);
        if kept.len() < before.len() && text::ends_with_hyphen(&before) {
            let last = soup.string(ends[0]).unwrap_or_default();
            let end = last.char_indices().next_back().map_or(0, |(i, _)| i);
            let new = soup.new_string(StrKind::Text, last[..end].to_string());
            soup.replace_with(ends[0], new);
        }
        if !separator.is_empty() {
            let new = soup.new_string(StrKind::Text, separator.to_string());
            soup.append(target, new);
        }
    }
    for child in soup.children(source).to_vec() {
        soup.append(target, child);
    }
}

/// Puts the cells that `flags` say go on into those above. Returns whether
/// there were any, and takes the first row away if nothing is left of it.
fn join_cells(table: &mut Table, below: &mut Vec<Id>, flags: Option<Vec<u8>>) -> Option<bool> {
    let Some(flags) = flags.filter(|flags| flags.len() as i64 == table.columns) else { return Some(false) };
    let Some(first) = below.first().copied() else { return Some(false) };
    let count = table.rows.len();
    let all: Vec<Id> = table.rows.iter().chain(&*below).copied().collect();
    let (cells, owners) = grid(&table.soup, &all, table.columns)?;
    let mut targets = HashSet::new();
    for source in cells.iter().filter(|cell| cell.row == count) {
        let is_same = flags[source.start as usize..source.end as usize].iter().all(|flag| *flag == 1);
        let target = owners[count - 1].get(&source.start).filter(|_| is_same);
        let Some(target) = target.filter(|t| (t.start, t.end) == (source.start, source.end)) else { continue };
        if !targets.insert(target.id) {
            continue;
        }
        if has_meaning(&table.soup, source.id) {
            append_content(&mut table.soup, target.id, source.id);
        }
        let height = source.row as i64 + span(&table.soup, source.id, "rowspan")? - target.row as i64;
        table.soup.set_attr(target.id, "rowspan", &height.to_string());
        table.soup.extract(source.id);
    }
    let is_empty = !table.soup.children(first).iter().any(|c| table.soup.name(*c).is_some_and(|n| CELLS.contains(&n)));
    if !targets.is_empty() && is_empty {
        for cell in cells.iter().filter(|cell| cell.row < count) {
            let height = span(&table.soup, cell.id, "rowspan")?;
            if cell.row as i64 + height <= count as i64 {
                continue;
            }
            match height {
                3.. => table.soup.set_attr(cell.id, "rowspan", &(height - 1).to_string()),
                _ => table.soup.remove_attr(cell.id, "rowspan"),
            }
        }
        table.soup.extract(first);
        below.remove(0);
    }
    Some(!targets.is_empty())
}

/// A table with the rows of the next added.
pub struct Merged {
    pub table: Block,
    /// What became of the columns of the next table.
    pub columns: Columns,
}

/// Adds the rows of `current` to `previous`, whose own columns came from
/// `columns` of the table on the page before. With `is_checked` only if the
/// two belong together.
pub fn merge(previous: &Block, current: &Block, columns: Option<&Columns>, is_checked: bool) -> Option<Merged> {
    let has_anchor = |block: &Block| {
        let mut parts = block.children().iter().filter(|c| matches!(c.kind, Kind::TableCaption | Kind::TableFootnote));
        parts.any(|c| c.anchor.as_deref().is_some_and(|a| !pyext::strip(a).is_empty()))
    };
    if previous.kind != Kind::Table || current.kind != Kind::Table || has_anchor(previous) || has_anchor(current) {
        return None;
    }
    let (mut above, mut below) = (Table::of(previous)?, Table::of(current)?);
    if is_checked && !below.follows(current, &above, previous)? {
        return None;
    }
    let headers = below.whole_headers(above.shared_headers(&below)?)?;
    if headers >= below.rows.len() {
        return None;
    }
    let sources = columns.cloned().unwrap_or_else(|| Columns::unchanged(above.columns));
    let (before, after) = align(&mut above, &mut below, headers)?;
    let flags = current.cell_merge.as_deref().and_then(|flags| sources.then(&before)?.project(flags));
    sources.then(&before)?;
    above.measure()?;
    below.measure()?;
    let mut rows = below.rows[headers..].to_vec();
    clip_blank(&mut below, &rows, &above.tail)?;
    let offset = above.soup.absorb(below.soup);
    rows.iter_mut().for_each(|row| *row += offset);
    let all: Vec<Id> = above.rows.iter().chain(&rows).copied().collect();
    grid(&above.soup, &all, before.new_count)?;
    let is_joined = join_cells(&mut above, &mut rows, flags)?;
    if rows.is_empty() && !is_joined {
        return None;
    }
    for row in rows {
        above.soup.append(above.body, row);
        above.rows.push(row);
    }
    grid(&above.soup, &above.rows, before.new_count)?;
    above.measure()?;
    if above.columns != before.new_count {
        return None;
    }
    let mut table = previous.clone();
    let Content::Blocks(children) = &mut table.content else { return None };
    children.retain(|child| child.kind != Kind::TableFootnote);
    let has_body_index = children.iter().any(|c| c.kind == Kind::TableBody && c.index.is_some());
    let base = children.iter().filter_map(|c| c.index).max().filter(|_| has_body_index);
    for (number, note) in of_kind(current, Kind::TableFootnote).enumerate() {
        children.push(Block { index: Some(base.map_or(0, |base| base + number + 1)), ..note.clone() });
    }
    let body = children.iter_mut().find(|child| child.kind == Kind::TableBody)?;
    body.content = Content::Plain(above.soup.to_string());
    Some(Merged { table, columns: after })
}

//! Tables as the model writes them, a mark before each cell, as HTML: the port
//! of `convert_otsl_to_html`.

const LINE_END: &str = "<nl>";
const FILLED: &str = "<fcel>";
const EMPTY: &str = "<ecel>";
/// It belongs to the cell on its left, above it, or both.
const LEFT: &str = "<lcel>";
const ABOVE: &str = "<ucel>";
const BOTH: &str = "<xcel>";
const MARKS: [&str; 6] = [LINE_END, FILLED, EMPTY, LEFT, ABOVE, BOTH];

/// The marks and the texts between them, one after the other.
fn pieces(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut start, mut at) = (0, 0);
    while let Some(next) = text[at..].find('<') {
        at += next;
        match MARKS.iter().find(|mark| text[at..].starts_with(**mark)) {
            Some(mark) => {
                out.extend([&text[start..at], &text[at..at + mark.len()]]);
                at += mark.len();
                start = at;
            }
            None => at += 1,
        }
    }
    out.push(&text[start..]);
    out.retain(|piece| !piece.is_empty());
    out
}

fn is_mark(piece: &str) -> bool {
    MARKS.contains(&piece)
}

/// The same table with as many cells in each line, as many as fits best.
fn padded(text: &str) -> String {
    let text = pyext::strip(text);
    if !text.contains(LINE_END) {
        return format!("{text}{LINE_END}");
    }
    let mut rows: Vec<Vec<String>> = Vec::new();
    for line in text.split(LINE_END) {
        let mut cells: Vec<String> = Vec::new();
        for piece in pieces(line) {
            match cells.last_mut() {
                _ if is_mark(piece) => cells.push(piece.into()),
                Some(cell) => cell.push_str(piece),
                // Text before the first mark is lost.
                None => {}
            }
        }
        if !cells.is_empty() {
            rows.push(cells);
        }
    }
    let needed = |row: &Vec<String>| row.iter().rposition(|cell| cell.starts_with(FILLED)).map_or(0, |at| at + 1);
    let least = rows.iter().map(needed).max().unwrap_or(0);
    let most = rows.iter().map(Vec::len).max().unwrap_or(0).max(least);
    let cost = |width: &usize| rows.iter().map(|row| row.len().abs_diff(*width)).sum::<usize>();
    let width = (least..=most).min_by_key(cost).unwrap_or(0);
    let mut out = String::new();
    for mut row in rows {
        row.resize(width, EMPTY.into());
        out += &row.concat();
        out += LINE_END;
    }
    if out.is_empty() { LINE_END.into() } else { out }
}

struct Cell {
    text: String,
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
}

fn cells(rows: &[Vec<&str>], pieces: &[&str]) -> Vec<Cell> {
    // Each cell with the text that follows its mark.
    let mut rest = pieces.iter().copied().peekable();
    let mut texts: Vec<&str> = Vec::new();
    for row in rows {
        for mark in row {
            texts.push(mark);
            if rest.next_if_eq(mark).is_some() {
                texts.extend(rest.next_if(|piece| !is_mark(piece)));
            }
        }
        texts.push(LINE_END);
        rest.next_if_eq(&LINE_END);
    }
    let mut out = Vec::new();
    let (mut row, mut column) = (0, 0);
    for (at, piece) in texts.iter().enumerate() {
        if *piece == LINE_END {
            (row, column) = (row + 1, 0);
            continue;
        }
        if !is_mark(piece) {
            continue;
        }
        if [FILLED, EMPTY].contains(piece) {
            // Without a text, the next mark is taken for it.
            let (text, next) = if *piece == FILLED { (texts[at + 1], at + 2) } else { ("", at + 1) };
            let mut cell = Cell { text: pyext::strip(text).into(), row, column, rows: 1, columns: 1 };
            if texts.get(next).is_some_and(|next| [LEFT, BOTH].contains(next)) {
                let others = rows[row].iter().skip(column + 1);
                cell.columns += others.take_while(|mark| [LEFT, BOTH].contains(*mark)).count();
            }
            let below = rows[row + 1..].iter();
            cell.rows += below.take_while(|row| row.get(column).is_some_and(|m| [ABOVE, BOTH].contains(m))).count();
            out.push(cell);
        }
        column += 1;
    }
    out
}

fn escaped(text: &str) -> String {
    let text = text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
    text.replace('"', "&quot;").replace('\'', "&#x27;")
}

/// Empty if there are no cells.
pub fn to_html(text: &str) -> String {
    let text = padded(text);
    let pieces: Vec<&str> = pieces(&text).into_iter().filter(|piece| !pyext::strip(piece).is_empty()).collect();
    let marks: Vec<&str> = pieces.iter().copied().filter(|piece| is_mark(piece)).collect();
    let mut rows: Vec<Vec<&str>> =
        marks.split(|mark| *mark == LINE_END).filter(|row| !row.is_empty()).map(<[_]>::to_vec).collect();
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    rows.iter_mut().for_each(|row| row.resize(width, EMPTY));
    let cells = cells(&rows, &pieces);
    if cells.is_empty() {
        return String::new();
    }
    // Which cell is at each place; later ones win.
    let mut grid: Vec<Option<&Cell>> = vec![None; rows.len() * width];
    for cell in &cells {
        for row in cell.row..(cell.row + cell.rows).min(rows.len()) {
            grid[row * width + cell.column..row * width + (cell.column + cell.columns).min(width)].fill(Some(cell));
        }
    }
    let mut out = String::from("<table>");
    for (row, places) in grid.chunks(width).enumerate() {
        out += "<tr>";
        for (column, cell) in places.iter().enumerate() {
            let Some(cell) = cell else {
                out += "<td></td>";
                continue;
            };
            if (cell.row, cell.column) != (row, column) {
                continue;
            }
            out += "<td";
            if cell.rows > 1 {
                out += &format!(r#" rowspan="{}""#, cell.rows);
            }
            if cell.columns > 1 {
                out += &format!(r#" colspan="{}""#, cell.columns);
            }
            out += &format!(">{}</td>", escaped(&cell.text));
        }
        out += "</tr>";
    }
    out + "</table>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tables() {
        assert_eq!(to_html("only text"), "");
        assert_eq!(
            to_html("<fcel>a<lcel><fcel>b & c<nl><ucel><xcel><ecel><nl><fcel>d<nl>"),
            "<table><tr><td rowspan=\"2\" colspan=\"2\">a</td><td>b &amp; c</td></tr>\
             <tr><td></td></tr><tr><td>d</td><td></td><td></td></tr></table>"
        );
        // A cell that is said to have a text, but has none.
        assert_eq!(to_html("<fcel><fcel>x<nl>"), "<table><tr><td>&lt;fcel&gt;</td><td>x</td></tr></table>");
    }
}

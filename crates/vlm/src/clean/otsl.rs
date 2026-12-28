//! Tables in the model's own notation, where a tag stands for each cell of
//! the grid: the port of `post_process/otsl2html.py`.

use pyext::re;

/// What stands at a place of the grid.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Tag {
    Row,
    Full,
    Empty,
    /// Belongs to the cell on its left.
    Left,
    /// Belongs to the cell above.
    Up,
    /// Belongs to both.
    Cross,
}

impl Tag {
    fn named(text: &str) -> Option<Self> {
        Some(match text {
            "<nl>" => Self::Row,
            "<fcel>" => Self::Full,
            "<ecel>" => Self::Empty,
            "<lcel>" => Self::Left,
            "<ucel>" => Self::Up,
            "<xcel>" => Self::Cross,
            _ => return None,
        })
    }

    fn widens(self) -> bool {
        matches!(self, Self::Left | Self::Cross)
    }

    fn deepens(self) -> bool {
        matches!(self, Self::Up | Self::Cross)
    }
}

enum Part<'t> {
    Tag(Tag),
    Text(&'t str),
}

/// Tags and the text between them. Text of spaces only is left out.
fn parts(text: &str) -> Vec<Part<'_>> {
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(found) = re!("<nl>|<fcel>|<ecel>|<lcel>|<ucel>|<xcel>").find_from(text, at) {
        out.push(Part::Text(&text[at..found.start]));
        out.extend(Tag::named(&text[found.clone()]).map(Part::Tag));
        at = found.end;
    }
    out.push(Part::Text(&text[at..]));
    out.retain(|part| !matches!(part, Part::Text(text) if pyext::strip(text).is_empty()));
    out
}

struct Cell<'t> {
    text: &'t str,
    row: usize,
    column: usize,
    rows: usize,
    columns: usize,
}

/// The rows of the grid, all of the same length, and the text of each place.
fn grid<'t>(parts: &[Part<'t>]) -> (Vec<Vec<Tag>>, Vec<Vec<&'t str>>) {
    let tags: Vec<Tag> = parts.iter().filter_map(|p| if let Part::Tag(tag) = p { Some(*tag) } else { None }).collect();
    let mut rows: Vec<Vec<Tag>> = tags.split(|tag| *tag == Tag::Row).map(<[Tag]>::to_vec).collect();
    rows.retain(|row| !row.is_empty());
    let width = rows.iter().map(Vec::len).max().unwrap_or(0);
    let mut texts = Vec::with_capacity(rows.len());
    // As in Python, texts are only found as long as the tags follow each
    // other as in the rows. After an empty row there are none.
    let mut at = 0;
    let is_at = |at: usize, tag: Tag| matches!(parts.get(at), Some(Part::Tag(found)) if *found == tag);
    for row in &mut rows {
        row.resize(width, Tag::Empty);
        let mut own = vec![""; width];
        for (tag, own) in row.iter().zip(&mut own) {
            if is_at(at, *tag) {
                at += 1;
                if let Some(Part::Text(text)) = parts.get(at) {
                    *own = text;
                    at += 1;
                }
            }
        }
        if is_at(at, Tag::Row) {
            at += 1;
        }
        texts.push(own);
    }
    (rows, texts)
}

/// Empty if the text has no cells.
pub fn to_html(text: &str) -> String {
    if text.starts_with("<table") && text.ends_with("</table>") {
        return text.into();
    }
    let (tags, texts) = grid(&parts(text));
    let (height, width) = (tags.len(), tags.first().map_or(0, Vec::len));
    let mut cells = Vec::new();
    // Which cell a place belongs to.
    let mut owners: Vec<Option<usize>> = vec![None; height * width];
    for (row, line) in tags.iter().enumerate() {
        for (column, tag) in line.iter().enumerate() {
            if !matches!(tag, Tag::Full | Tag::Empty) {
                continue;
            }
            let text = texts[row][column];
            // As in Python, a cell said to be empty is not wide if it has text.
            let is_narrow = *tag == Tag::Empty && !text.is_empty();
            let wide = line[column + 1..].iter().take_while(|t| t.widens() && !is_narrow).count();
            let columns = 1 + wide;
            let rows = 1 + tags[row + 1..].iter().take_while(|line| line[column].deepens()).count();
            for y in row..row + rows {
                owners[y * width + column..][..columns].fill(Some(cells.len()));
            }
            let text = if *tag == Tag::Full { pyext::strip(text) } else { "" };
            cells.push(Cell { text, row, column, rows, columns });
        }
    }
    if cells.is_empty() {
        return String::new();
    }
    let mut out = String::from("<table>");
    for row in 0..height {
        out += "<tr>";
        for column in 0..width {
            let Some(cell) = owners[row * width + column].map(|at| &cells[at]) else {
                out += "<td></td>";
                continue;
            };
            if (cell.row, cell.column) != (row, column) {
                continue;
            }
            out += "<td";
            if cell.rows > 1 {
                out += &format!(" rowspan=\"{}\"", cell.rows);
            }
            if cell.columns > 1 {
                out += &format!(" colspan=\"{}\"", cell.columns);
            }
            out += &format!(">{}</td>", pyext::html_escape(cell.text));
        }
        out += "</tr>";
    }
    out + "</table>"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_and_short_rows() {
        let html = to_html("<fcel>a<lcel><nl><fcel>b<fcel>c < d<nl><ucel><nl>");
        assert_eq!(
            html,
            "<table><tr><td colspan=\"2\">a</td></tr><tr><td rowspan=\"2\">b</td><td>c &lt; d</td></tr>\
             <tr><td></td></tr></table>"
        );
        assert_eq!(to_html("no table"), "");
    }
}

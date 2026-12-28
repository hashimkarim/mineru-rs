//! Cells and tables as HTML: the port of `spreadsheet/html.py`.

use super::{Cell, HashSet, Table, Text};
use crate::rich;

/// How a part of a text looks, as far as it shows in HTML.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Look {
    pub is_bold: bool,
    pub is_italic: bool,
    pub is_struck: bool,
    pub is_underlined: bool,
    /// `sup` or `sub`.
    pub script: Option<&'static str>,
}

fn escaped(text: &str) -> String {
    pyext::html_escape(text).replace("\r\n", "\n").replace('\r', "\n").replace('\n', "<br>")
}

impl Look {
    fn apply(self, text: String) -> String {
        if text.is_empty() {
            return text;
        }
        let mut out = text;
        if self.is_struck || self.is_underlined {
            out = out.replace(' ', "&nbsp;");
        }
        let tags = [
            self.script,
            self.is_struck.then_some("s"),
            self.is_underlined.then_some("u"),
            self.is_italic.then_some("em"),
            self.is_bold.then_some("strong"),
        ];
        for tag in tags.into_iter().flatten() {
            out = format!("<{tag}>{out}</{tag}>");
        }
        out
    }
}

impl Cell {
    /// What the cell shows, and whether that is HTML.
    pub(super) fn html(&self) -> (String, bool) {
        let link = self.link.as_deref().and_then(rich::link);
        let (text, is_html) = match &*self.text {
            Text::Plain(text) if link.is_none() || text.is_empty() => (text.clone(), false),
            Text::Plain(text) => (escaped(text), true),
            Text::Rich(runs) => (runs.iter().map(|run| run.look.apply(escaped(&run.text))).collect(), true),
        };
        match link.filter(|_| !text.is_empty()) {
            Some(link) => (format!("<a href=\"{}\">{text}</a>", pyext::html_escape(&link)), true),
            None => (text, is_html),
        }
    }
}

fn has_paragraphs(html: &str) -> bool {
    pyext::re!(r"(?i)<\s*(p|ul|ol|li|div|table|blockquote|pre|h[1-6])\b").is_match(html)
}

impl Table {
    pub(super) fn html(&self) -> String {
        let mut covered = HashSet::new();
        let mut cells = self.cells.iter().peekable();
        let mut out = String::from("<table>\n");
        for row in 0..self.rows {
            out += "  <tr>\n";
            for column in 0..self.columns {
                // The cells are in order.
                let cell = cells.next_if(|cell| (cell.row, cell.column) == (row, column));
                if covered.contains(&(row, column)) {
                    continue;
                }
                let Some(cell) = cell else {
                    out += "    <td></td>\n";
                    continue;
                };
                let tag = if row == 0 { "th" } else { "td" };
                out += &format!("    <{tag}");
                if cell.rows > 1 {
                    out += &format!(" rowspan=\"{}\"", cell.rows);
                }
                if cell.columns > 1 {
                    out += &format!(" colspan=\"{}\"", cell.columns);
                }
                if cell.rows > 1 || cell.columns > 1 {
                    let rows = row..row + cell.rows;
                    covered.extend(rows.flat_map(|row| (column..column + cell.columns).map(move |x| (row, x))));
                }
                let mut inner = if cell.is_html { cell.text.clone() } else { pyext::html_escape(&cell.text) };
                if !cell.media.is_empty() {
                    if !inner.is_empty() {
                        inner += "<br>";
                    }
                    inner += &cell.media.join("<br>");
                }
                for latex in &cell.formulas {
                    inner += &format!("<eq>{latex}</eq>");
                }
                if cell.is_html && has_paragraphs(&inner) {
                    out += &format!(">{inner}</{tag}>\n");
                } else {
                    out += &format!("><p>{inner}</p></{tag}>\n");
                }
            }
            out += "  </tr>\n";
        }
        out + "</table>"
    }
}

#[cfg(test)]
mod tests {
    use super::super::{Rc, Run};
    use super::*;

    #[test]
    fn cells() {
        let look = Look { is_bold: true, is_struck: true, script: Some("sup"), ..Look::default() };
        let runs = vec![Run { text: "a b".into(), look }, Run { text: "\r\n<".into(), look: Look::default() }];
        let mut cell = Cell { text: Rc::new(Text::Rich(runs)), link: None };
        let html = "<strong><s><sup>a&nbsp;b</sup></s></strong><br>&lt;";
        assert_eq!(cell.html(), (html.to_string(), true));
        cell.link = Some("#A1".into());
        assert_eq!(cell.html().0, format!("<a href=\"#A1\">{html}</a>"));
        let cell = Cell { text: Rc::new(Text::Plain("a\nb".into())), link: Some("javascript:x".into()) };
        assert_eq!(cell.html(), ("a\nb".to_string(), false));
    }
}

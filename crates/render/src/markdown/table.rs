//! Tables as Markdown if they are simple, else as HTML: the port of
//! `render/_internal/markdown/table.py`.

use blocks::span::Styles;
use pyext::re;
use soup::{Id, Soup};

use super::{Options, escape, inline};
use crate::{Delimiters, assets};

/// What may stand in a cell of a table in Markdown.
const INLINE: [&str; 14] = ["a", "b", "br", "code", "em", "eq", "i", "p", "s", "span", "strong", "sub", "sup", "u"];

fn style(tag: &str) -> Styles {
    match tag {
        "b" | "strong" => Styles::BOLD,
        "em" | "i" => Styles::ITALIC,
        "u" => Styles::UNDERLINE,
        "s" => Styles::STRIKETHROUGH,
        "sup" => Styles::SUPERSCRIPT,
        "sub" => Styles::SUBSCRIPT,
        _ => Styles::NONE,
    }
}

/// The HTML without its pictures; nothing if there is no text in it.
pub fn without_pictures(html: String) -> String {
    let mut soup = Soup::parse(&html);
    let pictures = soup.find_all(0, &["img"]);
    if pictures.is_empty() {
        return html;
    }
    pictures.into_iter().for_each(|picture| soup.extract(picture));
    if soup.text(0, "", true).is_empty() { String::new() } else { soup.to_string() }
}

/// HTML with its formulas as the text around it has them.
pub fn with_formulas(html: &str, base: &str, delimiters: &Delimiters) -> String {
    let [left, right] = &delimiters.inline;
    let formula = |latex: &str| format!(" {left}{}{right} ", pyext::strip(&soup::unescape(latex)));
    re!(r"(?is)<eq>(.*?)</eq>").sub_with(&assets::with_base(html, base), |m| formula(&m[1])).into_owned()
}

/// `None` if there is no table in it.
pub fn render(content: &str, Options { base, delimiters, keeps_tables, .. }: &Options) -> Option<String> {
    let html = assets::with_base(content, base);
    if !re!(r"(?i)<table(?=[\s/>])").is_match(&html) {
        return None;
    }
    let soup = Soup::parse(&html);
    let tables = soup.find_all(0, &["table"]);
    let table = *tables.first()?;
    let simple = (!keeps_tables && tables.len() == 1 && !is_complex(&soup, table))
        .then(|| simple(&soup, table, delimiters))
        .flatten();
    simple.or_else(|| Some(pyext::strip(&with_formulas(&html, "", delimiters)).to_string()))
}

fn rows_in(soup: &Soup, parent: Id) -> usize {
    soup.children(parent).iter().filter(|c| soup.name(**c) == Some("tr")).count()
}

/// Whether Markdown has no way to write it.
fn is_complex(soup: &Soup, table: Id) -> bool {
    if soup.find(table, "thead").is_some_and(|head| rows_in(soup, head) > 1) {
        return true;
    }
    soup.find_all(table, &["th", "td"]).into_iter().any(|cell| {
        soup.attr(cell, "rowspan").is_some()
            || soup.attr(cell, "colspan").is_some()
            || soup.find_all(cell, &["p"]).len() > 1
            || soup.find_all(cell, &[]).into_iter().any(|tag| {
                let name = soup.name(tag).unwrap_or_default();
                !INLINE.contains(&name) || (name == "span" && !soup.attrs(tag).is_empty())
            })
    })
}

fn simple(soup: &Soup, table: Id, delimiters: &Delimiters) -> Option<String> {
    let mut rows: Vec<Vec<String>> = Vec::new();
    let mut header = None;
    for (number, row) in soup.find_all(table, &["tr"]).into_iter().enumerate() {
        let is_cell = |id: &&Id| matches!(soup.name(**id), Some("th" | "td"));
        let cells: Vec<Id> = soup.children(row).iter().filter(is_cell).copied().collect();
        if cells.is_empty() {
            return None;
        }
        if header.is_none() && cells.iter().all(|cell| soup.name(*cell) == Some("th")) {
            header = Some(number);
        }
        rows.push(cells.iter().map(|cell| tidy(&cell_text(soup, *cell, delimiters, Styles::NONE))).collect());
    }
    let width = rows.iter().map(Vec::len).max()?;
    rows.iter_mut().for_each(|row| row.resize(width, String::new()));
    if soup.find(table, "thead").is_some_and(|head| rows_in(soup, head) > 0) {
        header = Some(0);
    }
    let header = rows.remove(header.unwrap_or(0));
    let line = |row: &[String]| format!("| {} |", row.join(" | "));
    let mut lines = vec![line(&header), line(&vec!["---".to_string(); width])];
    lines.extend(rows.iter().map(|row| line(row)));
    Some(lines.join("\n"))
}

fn cell_text(soup: &Soup, node: Id, delimiters: &Delimiters, styles: Styles) -> String {
    let mut parts: Vec<String> = Vec::new();
    for &child in soup.children(node) {
        let Some(name) = soup.name(child) else {
            let text = soup.string(child).unwrap_or_default();
            let text = escape::entities(text).replace('<', "&lt;").replace('\\', "\\\\").replace('|', "\\|");
            parts.push(inline::wrap(&escape::signs(&text), styles, false));
            continue;
        };
        let rendered = || cell_text(soup, child, delimiters, styles.with(style(name)));
        parts.push(match name {
            "br" => "<br>".to_string(),
            "code" => escape::code(&soup.text(child, "", false).replace('|', "\\|")),
            "eq" => {
                let [left, right] = &delimiters.inline;
                let latex = soup::unescape(&soup.text(child, "", false));
                match pyext::strip(&latex) {
                    "" => String::new(),
                    latex => format!("{left}{}{right}", escape_pipes(latex)),
                }
            }
            "a" => {
                let address = soup.attr(child, "href").map(|a| a.joined()).unwrap_or_default();
                match pyext::strip(&address) {
                    "" => rendered(),
                    address if has_html_look(soup, child, styles) => {
                        format!("<a href=\"{}\">{}</a>", pyext::html_escape(address), rendered())
                    }
                    address => format!("[{}]({})", rendered(), escape::address(address).replace('|', "%7C")),
                }
            }
            _ => rendered(),
        });
    }
    join(parts)
}

/// Whether some text in it looks as only HTML can write it.
fn has_html_look(soup: &Soup, node: Id, styles: Styles) -> bool {
    soup.children(node).iter().any(|&child| match soup.name(child) {
        Some(name) => has_html_look(soup, child, styles.with(style(name))),
        None => soup.string(child).is_some_and(|s| !s.is_empty()) && inline::needs_html(styles),
    })
}

/// Escapes references to characters that only come about where parts meet.
fn join(parts: Vec<String>) -> String {
    let content = parts.concat();
    if parts.len() < 2 || !content.contains('&') {
        return content;
    }
    let mut end = 0;
    let ends: Vec<usize> = parts
        .iter()
        .map(|part| {
            end += part.len();
            end
        })
        .collect();
    let entity = re!(r"&([A-Za-z][A-Za-z0-9]*;|#[0-9]+;|#[xX][0-9A-Fa-f]+;)");
    let whole = |m: &pyext::re::Captures| m.get(0).map_or(0..0, |m| m.range());
    entity
        .sub_with(&content, |m| {
            let range = whole(m);
            let first = ends[ends.partition_point(|end| *end <= range.start)];
            if first < range.end { escape::entity(&m[0]) } else { m[0].to_string() }
        })
        .into_owned()
}

/// `|` in a formula, so that it does not end the cell.
fn escape_pipes(latex: &str) -> String {
    let mut out = String::with_capacity(latex.len());
    let mut slashes = 0;
    for c in latex.chars() {
        if c == '|' {
            out += &"\\".repeat(slashes + 1);
        }
        slashes = if c == '\\' { slashes + 1 } else { 0 };
        out.push(c);
    }
    out
}

fn tidy(content: &str) -> String {
    let content = re!(r"[ \t\r\f\v]+").sub(" ", content);
    let content = re!(r" *\n+ *").sub(" ", &content);
    let content = re!(r" *<br> *").sub("<br>", &content);
    pyext::strip(&content).to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn show(html: &str) -> Option<String> {
        render(html, &Options::default())
    }

    #[test]
    fn simple_tables() {
        let html = "<table><tr><td>a|b</td><td><b>c</b> <br> d</td></tr><tr><th>x</th></tr></table>";
        assert_eq!(show(html).unwrap(), "| x |  |\n| --- | --- |\n| a\\|b | **c**<br>d |");
        let html = r"<table><tr><td><eq>|x \| y</eq></td><td>&amp;<i></i>lt;</td></tr></table>";
        assert_eq!(show(html).unwrap(), "| $\\|x \\\\\\| y$ | &amp;lt; |\n| --- | --- |");
    }

    #[test]
    fn others_stay_html() {
        let html = "<table><tr><td colspan=\"2\">a <eq>x&lt;y</eq></td></tr></table>";
        assert_eq!(show(html).unwrap(), "<table><tr><td colspan=\"2\">a  $x<y$ </td></tr></table>");
        assert_eq!(show("<table></table>").unwrap(), "<table></table>");
        assert_eq!(show("<tables>"), None);
        assert_eq!(without_pictures("<p><img src=\"a\"/></p>".into()), "");
    }
}

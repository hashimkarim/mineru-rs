//! Tables as HTML: the port of `tables.py`. mammoth converts them; what it
//! leaves out is put in afterwards.

use std::collections::HashSet;

use base64::Engine;
use base64::engine::general_purpose::STANDARD;
use blocks::block::Picture;
use blocks::span::Styles;
use mammoth::Word;
use soup::{Soup, StrKind};
use xml::tree::Node;

use super::pictures::{Resources, description, is_fallback, is_picture};
use super::text::{Paragraph, Token};
use super::{File, MC, R, W, wrong};
use crate::package::Package;
use crate::rich::{self, Segment};
use crate::{Result, image};

const WORD_2010: &str = "http://schemas.microsoft.com/office/word/2010/wordml";

impl mammoth::Source for Package<'_> {
    fn has(&self, name: &str) -> bool {
        Package::has(self, name)
    }

    fn bytes(&self, name: &str) -> mammoth::Result<Vec<u8>> {
        self.read(name).map_err(|e| e.to_string())
    }

    fn xml(&self, name: &str) -> mammoth::Result<xml::Element> {
        self.xml_with(name, false).map_err(|e| e.to_string())
    }
}

/// The address of a picture in a table. Those that readers know stay as they
/// are.
fn address(resources: &mut Resources, data: &[u8], kind: Option<&str>) -> String {
    let is_unsafe = resources.pictures.formula(data, "DOCX table image", kind.unwrap_or_default()).is_err();
    if is_unsafe || image::is_drawing_part("", kind.unwrap_or_default()) || image::is_drawing(data) {
        let picture = if is_unsafe {
            Some(image::limit_placeholder())
        } else {
            image::convert_checked(data, "", kind.unwrap_or_default()).ok().flatten()
        };
        return picture.as_ref().map(Picture::uri).unwrap_or_default();
    }
    format!("data:{};base64,{}", kind.unwrap_or("None"), STANDARD.encode(data))
}

/// What a table has, to find it among those that mammoth gives.
#[derive(Debug)]
struct Signature {
    rows: usize,
    cells: usize,
    images: usize,
    text: String,
}

impl Signature {
    fn matches(&self, other: &Self) -> bool {
        if self.text.is_empty() && other.text.is_empty() {
            return (self.rows, self.cells, self.images) == (other.rows, other.cells, other.images);
        }
        !self.text.is_empty()
            && !other.text.is_empty()
            && (self.text.starts_with(&other.text) || other.text.starts_with(&self.text))
            && (self.cells == other.cells || self.rows == other.rows)
    }

    /// Of a table in the document, with the text that mammoth would show.
    fn of(table: Node) -> Self {
        let mut hidden: HashSet<u32> = HashSet::new();
        let mut hide = |node: Node| {
            hidden.insert(node.id);
            hidden.extend(node.below().map(|node| node.id));
        };
        for node in std::iter::once(table).chain(table.below()) {
            if node.is(W, "tc") {
                let merge = node.child(W, "tcPr").and_then(|own| own.child(W, "vMerge"));
                if merge.is_some_and(|merge| matches!(merge.attr_ns(W, "val"), None | Some("continue"))) {
                    hide(node);
                }
            } else if node.is(MC, "AlternateContent") {
                node.elements().filter(|form| !is_fallback(*form)).for_each(&mut hide);
            } else if node.is(W, "fldSimple") {
                hide(node);
            }
        }
        // The mark of a box to tick stands for its first text.
        for node in table.below().filter(|node| node.is(W, "sdt")) {
            if node.child(W, "sdtPr").is_none_or(|own| own.child(WORD_2010, "checkbox").is_none()) {
                continue;
            }
            let Some(content) = node.child(W, "sdtContent") else { continue };
            let first = content.below().find(|node| !hidden.contains(&node.id) && !shown(*node).is_empty());
            hidden.extend(first.map(|node| node.id));
        }
        let text: String = table.below().filter(|node| !hidden.contains(&node.id)).map(shown).collect();
        let count = |names: &[&str]| table.below().filter(|node| names.contains(&node.name())).count();
        Self { rows: count(&["tr"]), cells: count(&["tc"]), images: count(&["blip", "imagedata"]), text: dense(&text) }
    }

    fn of_html(soup: &Soup, table: usize) -> Self {
        let is_mark = |id: usize| {
            let mut around = std::iter::successors(soup.parent(id), |id| soup.parent(*id));
            let Some(link) = around.find(|id| soup.name(*id) == Some("a")) else { return false };
            if soup.parent(link).and_then(|id| soup.name(id)) != Some("sup") {
                return false;
            }
            let id = soup.attr_str(link, "id").unwrap_or_default();
            pyext::re!(r"^(footnote|endnote)-ref-(\d+)\Z")
                .captures(id)
                .is_some_and(|found| soup.attr_str(link, "href") == Some(&format!("#{}-{}", &found[1], &found[2])))
        };
        let is_text = |id: &usize| soup.string_kind(*id) == Some(StrKind::Text);
        let texts = soup.descendants(table).filter(is_text).filter(|id| !is_mark(*id));
        let text: String = texts.filter_map(|id| soup.string(id)).collect();
        let count = |names: &[&str]| soup.find_all(table, names).len();
        Self { rows: count(&["tr"]), cells: count(&["td", "th"]), images: count(&["img"]), text: dense(&text) }
    }
}

fn dense(text: &str) -> String {
    text.chars().filter(|c| !pyext::is_space(*c)).collect()
}

/// The text of an element for single characters.
fn shown(node: Node) -> String {
    if node.ns() != W {
        return String::new();
    }
    match node.name() {
        "t" => node.text().to_string(),
        "noBreakHyphen" => "\u{2011}".into(),
        "softHyphen" => "\u{ad}".into(),
        "sym" => {
            let get = |name| node.attr_ns(W, name).unwrap_or_default();
            let (font, code) = (get("font"), get("char"));
            let find = |code| mammoth::symbol(font, u32::from_str_radix(code, 16).ok()?);
            let short = || code.strip_prefix("F0").filter(|rest| rest.len() >= 2).and_then(find);
            find(code).or_else(short).map(String::from).unwrap_or_default()
        }
        _ => String::new(),
    }
}

pub struct Tables<'a> {
    word: Result<Word<'a>>,
    /// The tables that mammoth gave for those of the document.
    ready: Vec<Option<String>>,
    next: usize,
}

impl<'a> Tables<'a> {
    /// Converts the tables that stand directly in the body.
    pub fn read(file: &'a File<'a>, body: Node<'a>, resources: &mut Resources<'a>) -> Self {
        let tables: Vec<Node> = body.elements().filter(|node| node.name() == "tbl").collect();
        if tables.is_empty() {
            return Self { word: wrong("there are no tables"), ready: Vec::new(), next: 0 };
        }
        let word = Word::open(file.package).or_else(wrong);
        let ready = word.as_ref().map_err(Clone::clone).and_then(|word| Self::align(word, &tables, resources));
        Self { word, ready: ready.unwrap_or_default(), next: 0 }
    }

    fn align(word: &Word, tables: &[Node<'a>], resources: &mut Resources<'a>) -> Result<Vec<Option<String>>> {
        let html = word.tables(&mut |data, kind| address(resources, &data, kind)).or_else(wrong)?;
        let mut soup = Soup::parse(&html);
        let found = soup.find_all(0, &["table"]);
        let found: Vec<usize> = found.into_iter().filter(|id| !soup.has_ancestor(*id, &["table"])).collect();
        let signatures: Vec<Signature> = found.iter().map(|id| Signature::of_html(&soup, *id)).collect();
        let mut next = 0;
        let mut out = Vec::new();
        for table in tables {
            let own = Signature::of(*table);
            let Some(at) = (next..found.len()).find(|at| own.matches(&signatures[*at])) else {
                out.push(None);
                continue;
            };
            next = at + 1;
            add_formulas(&mut soup, found[at], *table, resources)?;
            out.push(Some(soup.html(found[at])));
        }
        Ok(out)
    }

    /// The HTML of the next table.
    pub fn convert(&mut self, table: Node<'a>, resources: &mut Resources<'a>) -> Result<String> {
        let ready = self.ready.get_mut(self.next).and_then(Option::take);
        self.next += 1;
        let html = match ready {
            Some(html) => even_columns(html),
            None => {
                let word = self.word.as_ref().map_err(Clone::clone)?;
                let html = word.table(table.element(), &mut |data, kind| address(resources, &data, kind));
                let html = even_columns(html.or_else(wrong)?);
                let mut soup = Soup::parse(&html);
                match soup.find(0, "table") {
                    Some(id) => {
                        add_formulas(&mut soup, id, table, resources)?;
                        soup.html(id)
                    }
                    None => html,
                }
            }
        };
        Ok(without_bad_links(html))
    }
}

/// Puts formulas into the cells of a table, if it still has the same form.
fn add_formulas<'a>(soup: &mut Soup, table: usize, source: Node<'a>, resources: &mut Resources<'a>) -> Result<()> {
    let part = resources.file.parts.main.as_str();
    if !resources.tokens(source, part)?.1 {
        return Ok(());
    }
    let rows = soup.find_all(table, &["tr"]);
    let own: Vec<Node> = source.all(W, "tr").collect();
    if rows.len() != own.len() {
        return Ok(());
    }
    for (row, own) in rows.into_iter().zip(own) {
        let cells = soup.find_all(row, &["td", "th"]);
        let own: Vec<Node> = own.all(W, "tc").collect();
        if cells.len() != own.len() {
            continue;
        }
        for (cell, own) in cells.into_iter().zip(own) {
            if !resources.tokens(own, part)?.1 {
                continue;
            }
            let mut html = String::new();
            for node in own.elements().filter(|node| node.name() == "p") {
                let content = Cell { paragraph: Paragraph { file: resources.file, part, node }, resources }
                    .html(node, None, None)?;
                if !content.is_empty() {
                    html += &format!("<p>{content}</p>");
                }
            }
            if html.is_empty() {
                continue;
            }
            for child in soup.children(cell).to_vec() {
                soup.extract(child);
            }
            let root = soup.absorb(Soup::parse(&html));
            for child in soup.children(root).to_vec() {
                soup.append(cell, child);
            }
        }
    }
    Ok(())
}

/// Writes a paragraph that has formulas.
struct Cell<'r, 'a> {
    paragraph: Paragraph<'a>,
    resources: &'r mut Resources<'a>,
}

impl<'a> Cell<'_, 'a> {
    fn inside(&mut self, node: Node<'a>, link: Option<&str>, styles: Option<Styles>) -> Result<String> {
        node.elements().map(|child| self.html(child, link, styles)).collect()
    }

    fn html(&mut self, node: Node<'a>, link: Option<&str>, styles: Option<Styles>) -> Result<String> {
        let part = self.paragraph.part;
        match node.name() {
            "hyperlink" => {
                let id = node.attr_ns(R, "id").filter(|id| !id.is_empty());
                let mut address = id.and_then(|id| self.paragraph.file.address(part, id)).unwrap_or_default();
                if let Some(place) = node.attr_ns(W, "anchor").filter(|place| !place.is_empty()) {
                    address = format!("{address}#{place}");
                }
                return self.inside(node, Some(address.as_str()).filter(|address| !address.is_empty()), styles);
            }
            "r" if node.ns() == W => {
                let look = self.paragraph.format(node)?.look;
                return self.inside(node, link, Some(look));
            }
            "p" | "sdt" | "sdtContent" | "smartTag" | "customXml" => return self.inside(node, link, styles),
            _ => {}
        }
        let (tokens, has_formula) = self.resources.tokens(node, part)?;
        let mut out = String::new();
        for token in tokens {
            match token {
                Token::Text(text) => {
                    let segment = Segment { text, styles: styles.unwrap_or_default(), link: link.map(str::to_string) };
                    out += &rich::html(vec![segment], false).replace('\n', "<br>");
                }
                Token::Formula(latex) => out += &format!("<eq>{latex}</eq>"),
            }
        }
        if !has_formula {
            for node in node.below().filter(|node| is_picture(*node)) {
                if let Some(picture) = self.resources.picture(node, part)? {
                    let text = pyext::html_escape(&description(node));
                    out += &format!("<img src=\"{}\" alt=\"{text}\">", pyext::html_escape(&picture.uri()));
                }
            }
        }
        Ok(out)
    }
}

fn number(soup: &Soup, cell: usize, name: &str) -> Option<i64> {
    soup.attr_str(cell, name).map_or(Some(1), super::int)
}

/// Makes the cells of rows that are too wide narrower. Tables without lines
/// often have widths that only Word's own grid gives a sense to.
fn even_columns(html: String) -> String {
    let mut soup = Soup::parse(&html);
    let mut is_changed = false;
    for table in soup.find_all(0, &["table"]) {
        let rows = soup.find_all(table, &["tr"]);
        let cells = |soup: &Soup, of| soup.find_all(of, &["td", "th"]);
        let mut is_tall = false;
        for cell in cells(&soup, table) {
            match number(&soup, cell, "rowspan") {
                Some(span) => is_tall |= span > 1,
                None => return html,
            }
            if is_tall {
                break;
            }
        }
        if is_tall {
            continue;
        }
        let mut widths = Vec::new();
        for row in &rows {
            let spans: Option<Vec<i64>> =
                cells(&soup, *row).into_iter().map(|cell| number(&soup, cell, "colspan")).collect();
            let Some(spans) = spans else { return html };
            widths.push(spans.iter().sum::<i64>());
        }
        let count = |width: &i64| widths.iter().filter(|other| *other == width).count();
        // The first of the most common ones.
        let Some(usual) = widths.iter().rev().max_by_key(|width| count(width)).copied() else { continue };
        for (row, width) in rows.iter().zip(&widths) {
            let mut left = width - usual;
            for cell in cells(&soup, *row) {
                if left <= 0 {
                    break;
                }
                let span = number(&soup, cell, "colspan").unwrap_or(1);
                if span > 1 {
                    let less = left.min(span - 1);
                    match span - less {
                        1 => soup.remove_attr(cell, "colspan"),
                        span => soup.set_attr(cell, "colspan", &span.to_string()),
                    }
                    left -= less;
                    is_changed = true;
                }
            }
        }
    }
    if is_changed { soup.to_string() } else { html }
}

fn without_bad_links(html: String) -> String {
    let mut soup = Soup::parse(&html);
    let links = soup.find_all(0, &["a"]);
    let is_bad = |id: &usize| soup.attr(*id, "href").is_some_and(|href| rich::link(&href.joined()).is_none());
    let bad: Vec<usize> = links.into_iter().filter(is_bad).collect();
    if bad.is_empty() {
        return html;
    }
    for link in bad {
        soup.unwrap(link);
    }
    soup.to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_become_even() {
        let row = |spans: &[&str]| {
            let cells = spans.iter().map(|span| format!("<td colspan=\"{span}\">x</td>")).collect::<String>();
            format!("<tr>{cells}</tr>")
        };
        let html = format!("<table>{}{}{}</table>", row(&["1", "1"]), row(&["1", "1"]), row(&["3", "1"]));
        let wanted = html.replace(&row(&["3", "1"]), "<tr><td>x</td><td colspan=\"1\">x</td></tr>");
        assert_eq!(
            even_columns(html).replace("<td>x</td><td colspan=\"1\">x</td></tr></table>", "|"),
            wanted.replace("<td>x</td><td colspan=\"1\">x</td></tr></table>", "|")
        );
        assert_eq!(without_bad_links("<a href=\"javascript:x\"><b>y</b></a>".into()), "<b>y</b>");
    }
}

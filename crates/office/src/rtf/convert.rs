//! From the parts of an RTF file to blocks: the port of `converter.py`.

use std::collections::{BTreeSet, HashMap, HashSet};

use blocks::block::{Block as Out, Content, Image, Kind};
use blocks::span::{self, Span, Styles, push_equation};
use equations::picture::{Pictures, is_wmf};
use pyext::{html_escape, html_escape_text, strip};

use super::parser::{Block, Document, Format, Inline, ListItem, Paragraph, Picture};
use super::prelude::Look;
use super::tables::Table;
use crate::Result;
use crate::image::{self, is_emf};
use crate::rich::{self, Segment};

struct Converter<'a> {
    document: &'a Document,
    /// What each note is counted as.
    numbers: Vec<usize>,
    /// The places in headings that links may lead to.
    anchors: HashSet<&'a str>,
    pictures: Pictures,
}

fn plain(kind: Kind, text: impl Into<String>) -> Out {
    Out::new(kind, None, Content::Plain(text.into()))
}

fn spans(kind: Kind, spans: Vec<Span>) -> Out {
    Out::new(kind, None, Content::Spans(spans))
}

fn anchor(paragraph: &Paragraph) -> Option<&str> {
    paragraph.inlines.iter().find_map(|inline| if let Inline::Anchor(name) = inline { Some(&**name) } else { None })
}

fn is_heading(paragraph: &Paragraph) -> bool {
    paragraph.is_title || paragraph.outline.is_some()
}

/// Goes through all paragraphs, also those in tables.
fn visit<'a>(blocks: &'a [Block], see: &mut impl FnMut(&'a Paragraph)) {
    for block in blocks {
        match block {
            Block::Paragraph(paragraph) => see(paragraph),
            Block::Table(table) => {
                table.rows.iter().flat_map(|row| &row.cells).for_each(|cell| visit(&cell.blocks, see));
            }
            Block::Equation(_) => {}
        }
    }
}

fn number_notes(document: &Document) -> Vec<usize> {
    let mut numbers = vec![0; document.notes.len()];
    let mut count = 0;
    let mut number = |i: usize| {
        if numbers[i] == 0 {
            count += 1;
            numbers[i] = count;
        }
    };
    let texts = [&document.blocks, &document.headers, &document.footers];
    for blocks in texts.into_iter().chain(&document.notes) {
        visit(blocks, &mut |paragraph| {
            for inline in &paragraph.inlines {
                if let Inline::Note(i) = inline {
                    number(*i);
                }
            }
        });
    }
    (0..document.notes.len()).for_each(number);
    numbers
}

/// Everything on the one page of a file.
pub fn page(document: &Document) -> Result<Vec<Out>> {
    let mut anchors = HashSet::new();
    visit(&document.blocks, &mut |paragraph| {
        if is_heading(paragraph) {
            anchors.extend(anchor(paragraph));
        }
    });
    let numbers = number_notes(document);
    let mut converter = Converter { document, numbers, anchors, pictures: Pictures::default() };
    let mut out = converter.body()?;
    converter.margin(&document.headers, Kind::Header, &mut out);
    converter.margin(&document.footers, Kind::Footer, &mut out);
    converter.notes(&mut out);
    Ok(out)
}

/// `ensure_bmp_header`: a bitmap with the header that its file would have.
fn with_header(data: &[u8]) -> Vec<u8> {
    let u32_at = |at: usize| data[at..].first_chunk().map_or(0, |bytes| u32::from_le_bytes(*bytes));
    if data.starts_with(b"BM") || data.len() < 4 {
        return data.to_vec();
    }
    let header = u32_at(0) as usize;
    if header < 12 || header > data.len() {
        return data.to_vec();
    }
    let mut colors = 0;
    if header >= 40 && data.len() >= 36 {
        let bits = u16::from_le_bytes([data[14], data[15]]);
        colors = match u32_at(32) as usize {
            0 if bits <= 8 => 1 << bits,
            colors => colors,
        };
    }
    let size = 14 + data.len();
    let pixels = (14 + header + colors * 4).min(size);
    let mut out = b"BM".to_vec();
    out.extend((size as u32).to_le_bytes());
    out.extend([0; 4]);
    out.extend((pixels as u32).to_le_bytes());
    out.extend(data);
    out
}

enum Shown {
    Equation(String),
    Picture(blocks::block::Picture),
}

/// A cell in the grid of a table, with the rows and columns that it covers.
struct Origin<'a> {
    row: usize,
    column: usize,
    blocks: &'a [Block],
    rows: usize,
    columns: usize,
}

impl<'a> Converter<'a> {
    fn text_of(&self, inlines: &[Inline]) -> String {
        let mut out = String::new();
        for inline in inlines {
            match inline {
                Inline::Text { text, .. } | Inline::Equation(text) => out += text,
                Inline::Note(i) => out += &format!("[{}]", self.numbers[*i]),
                Inline::Break => out.push('\n'),
                Inline::Picture(_) | Inline::Anchor(_) => {}
            }
        }
        out
    }

    fn text_of_blocks(&self, blocks: &[Block]) -> String {
        let text = |block: &Block| match block {
            Block::Paragraph(paragraph) => self.text_of(&paragraph.inlines),
            Block::Equation(latex) => latex.clone(),
            Block::Table(table) => self.text_of_table(table),
        };
        blocks.iter().map(text).filter(|text| !rich::is_blank(text)).collect::<Vec<_>>().join("\n")
    }

    fn text_of_table(&self, table: &Table) -> String {
        let row = |cells: Vec<String>| cells.join(" | ");
        let rows =
            table.rows.iter().map(|r| row(r.cells.iter().map(|cell| self.text_of_blocks(&cell.blocks)).collect()));
        rows.collect::<Vec<_>>().join("\n")
    }

    /// The target of a link, unless it leads to a place that is not known.
    fn target<'b>(&self, link: &'b Option<String>) -> Option<&'b str> {
        link.as_deref().filter(|link| link.strip_prefix('#').is_none_or(|name| self.anchors.contains(name)))
    }

    fn spans<'b>(&self, inlines: impl IntoIterator<Item = &'b Inline>) -> Vec<Span> {
        let mut out = Vec::new();
        let mut segments = Vec::new();
        let flush = |segments: &mut Vec<Segment>, out: &mut Vec<Span>| {
            if !segments.is_empty() {
                let is_first = out.is_empty();
                span::extend(out, rich::spans(std::mem::take(segments), is_first));
            }
        };
        let segment = |text: String, styles, link| Segment { text, styles, link };
        for inline in inlines {
            match inline {
                Inline::Text { text, styles, link } => {
                    segments.push(segment(text.clone(), *styles, self.target(link).map(Into::into)));
                }
                Inline::Equation(latex) => {
                    flush(&mut segments, &mut out);
                    push_equation(&mut out, latex);
                }
                Inline::Note(i) => {
                    segments.push(segment(format!("[{}]", self.numbers[*i]), Styles::SUPERSCRIPT, None));
                }
                Inline::Break => segments.push(segment("\n".into(), Styles::NONE, None)),
                Inline::Picture(_) | Inline::Anchor(_) => {}
            }
        }
        flush(&mut segments, &mut out);
        span::strip(&out)
    }

    /// What is shown for a picture, if it can be read.
    fn shown(&mut self, picture: &Picture) -> Result<Option<Shown>> {
        let (name, kind) = match picture.format {
            Format::Unknown => ("pict.bin", "application/octet-stream"),
            Format::Png => ("pict.png", "image/png"),
            Format::Jpeg => ("pict.jpg", "image/jpeg"),
            Format::Emf => ("pict.emf", "image/x-emf"),
            Format::Wmf => ("pict.wmf", "image/x-wmf"),
            Format::Bitmap => ("pict.bmp", "image/bmp"),
        };
        let made;
        let data = match picture.format {
            Format::Emf if !is_emf(&picture.data) => return Ok(None),
            Format::Wmf if !is_wmf(&picture.data) => return Ok(None),
            Format::Bitmap => {
                made = with_header(&picture.data);
                &made
            }
            _ => &picture.data,
        };
        if let Ok(Some(latex)) = self.pictures.formula(data, name, kind) {
            return Ok(Some(Shown::Equation(latex)));
        }
        Ok(image::convert(data, name, kind, &mut self.pictures)?.map(Shown::Picture))
    }

    fn picture(&mut self, picture: &Picture, out: &mut Vec<Out>) -> Result<()> {
        match self.shown(picture)? {
            Some(Shown::Equation(latex)) => out.push(plain(Kind::Equation, latex)),
            Some(Shown::Picture(picture)) => {
                let mut block = plain(Kind::Image, "");
                block.image = Image { inline: Some(picture), ..Image::default() };
                out.push(block);
            }
            None => {}
        }
        Ok(())
    }

    fn text_block(
        &self,
        paragraph: &Paragraph,
        label: &[Inline],
        inlines: &[Inline],
        may_be_title: bool,
    ) -> Option<Out> {
        let content = self.spans(label.iter().chain(inlines));
        if content.is_empty() {
            return None;
        }
        if !may_be_title || !is_heading(paragraph) {
            return Some(spans(Kind::Text, content));
        }
        let mut block = if paragraph.is_title {
            let mut block = spans(Kind::DocTitle, content);
            block.level = Some(1);
            block
        } else {
            let mut block = spans(Kind::ParagraphTitle, content);
            block.level = paragraph.outline.map(|level| level.saturating_add(2).clamp(2, 6));
            block.hints.is_numbered = Some(false);
            block
        };
        block.anchor = anchor(paragraph).map(Into::into);
        Some(block)
    }

    fn paragraph(&mut self, paragraph: &Paragraph, out: &mut Vec<Out>) -> Result<()> {
        let item = paragraph.item.as_ref().filter(|item| item.is_ordered && is_heading(paragraph));
        let label = item.and_then(|item| item.label.as_ref()).map(|label| Inline::Text {
            text: format!("{label} "),
            styles: Styles::NONE,
            link: None,
        });
        let label: Vec<Inline> = label.into_iter().collect();
        let shows_only_formulas = label.is_empty()
            && paragraph.inlines.iter().all(|inline| match inline {
                Inline::Text { text, .. } => rich::is_blank(text),
                Inline::Note(_) => false,
                _ => true,
            });
        if shows_only_formulas && paragraph.inlines.iter().any(|inline| matches!(inline, Inline::Equation(_))) {
            for inline in &paragraph.inlines {
                if let Inline::Equation(latex) = inline {
                    out.push(plain(Kind::Equation, latex));
                }
            }
            return Ok(());
        }
        let mut has_text = false;
        let mut rest = &paragraph.inlines[..];
        let mut label = &label[..];
        loop {
            let end = rest.iter().position(|inline| matches!(inline, Inline::Picture(_)));
            let (text, tail) = rest.split_at(end.unwrap_or(rest.len()));
            if let Some(block) = self.text_block(paragraph, std::mem::take(&mut label), text, !has_text) {
                out.push(block);
                has_text = true;
            }
            let [Inline::Picture(picture), tail @ ..] = tail else { return Ok(()) };
            self.picture(picture, out)?;
            rest = tail;
        }
    }

    /// The pictures of some paragraphs. Says whether there are any.
    fn pictures_of(&mut self, paragraphs: &[&Paragraph], out: &mut Vec<Out>) -> Result<bool> {
        let mut has_any = false;
        for inline in paragraphs.iter().flat_map(|paragraph| &paragraph.inlines) {
            if let Inline::Picture(picture) = inline {
                has_any = true;
                self.picture(picture, out)?;
            }
        }
        Ok(has_any)
    }

    fn body(&mut self) -> Result<Vec<Out>> {
        let mut out = Vec::new();
        // The list that is open, and on how many levels.
        let mut open: Option<(i64, usize)> = None;
        let mut rest = &self.document.blocks[..];
        while let [block, tail @ ..] = rest {
            rest = tail;
            let paragraph = match block {
                Block::Paragraph(paragraph) => paragraph,
                Block::Equation(latex) => {
                    open = None;
                    out.push(plain(Kind::Equation, strip(latex)));
                    continue;
                }
                Block::Table(table) => {
                    open = None;
                    let html = self.table(table)?;
                    out.push(plain(Kind::Table, html));
                    continue;
                }
            };
            if paragraph.look == Look::Code {
                open = None;
                let mut lines = vec![paragraph];
                while let [Block::Paragraph(next), tail @ ..] = rest
                    && next.look == Look::Code
                {
                    lines.push(next);
                    rest = tail;
                }
                let text = |line: &&Paragraph| self.text_of(&line.inlines).trim_end_matches('\n').to_string();
                let text = lines.iter().map(text).collect::<Vec<_>>().join("\n");
                let text = text.trim_matches('\n');
                if !text.is_empty() {
                    out.push(plain(Kind::Code, text));
                }
                self.pictures_of(&lines, &mut out)?;
                continue;
            }
            match paragraph.item.as_ref().filter(|_| !is_heading(paragraph)) {
                Some(item) => {
                    let shown = paragraph.inlines.iter().filter(|inline| !matches!(inline, Inline::Picture(_)));
                    let depth = add_item(&mut out, open, item, self.spans(shown));
                    open = Some((item.list, depth));
                    if self.pictures_of(&[paragraph], &mut out)? {
                        open = None;
                    }
                }
                None => {
                    open = None;
                    self.paragraph(paragraph, &mut out)?;
                }
            }
        }
        Ok(out)
    }

    fn inlines_html(&mut self, inlines: &[Inline]) -> Result<String> {
        let mut out = String::new();
        for inline in inlines {
            match inline {
                Inline::Text { text, styles, link } => {
                    let mut html = html_escape_text(text).replace('\n', "<br>");
                    let tags = [
                        (Styles::SUPERSCRIPT, "sup"),
                        (Styles::SUBSCRIPT, "sub"),
                        (Styles::UNDERLINE, "u"),
                        (Styles::BOLD, "strong"),
                        (Styles::ITALIC, "em"),
                        (Styles::STRIKETHROUGH, "s"),
                    ];
                    for (_, tag) in tags.into_iter().filter(|(style, _)| styles.has(*style)) {
                        html = format!("<{tag}>{html}</{tag}>");
                    }
                    out += &match self.target(link) {
                        Some(target) => format!("<a href=\"{}\">{html}</a>", html_escape(target)),
                        None => html,
                    };
                }
                Inline::Equation(latex) => out += &format!("<eq>{}</eq>", html_escape_text(latex)),
                Inline::Break => out += "<br>",
                Inline::Note(i) => out += &format!("<sup>[{}]</sup>", self.numbers[*i]),
                Inline::Anchor(_) => {}
                Inline::Picture(picture) => match self.shown(picture)? {
                    Some(Shown::Equation(latex)) => out += &format!("<eq>{}</eq>", html_escape_text(&latex)),
                    Some(Shown::Picture(picture)) => {
                        out += &format!("<img src=\"{}\" alt=\"\">", html_escape(&picture.uri()));
                    }
                    None => {}
                },
            }
        }
        Ok(out)
    }

    /// The items of a list, each with its level, which grows by one at most.
    fn list_html(&mut self, items: &[(usize, &Paragraph, &ListItem)]) -> Result<String> {
        let Some((level, _, first)) = items.first() else { return Ok(String::new()) };
        let (tag, start) =
            if first.is_ordered { ("ol", format!(" start=\"{}\"", first.start.max(0))) } else { ("ul", String::new()) };
        let mut out = format!("<{tag}{start}>");
        for group in items.chunk_by(|_, (next, ..)| next > level) {
            let [(_, paragraph, _), inner @ ..] = group else { continue };
            out += &format!("<li>{}{}</li>", self.inlines_html(&paragraph.inlines)?, self.list_html(inner)?);
        }
        Ok(out + &format!("</{tag}>"))
    }

    fn blocks_html(&mut self, blocks: &[Block]) -> Result<String> {
        let mut out = String::new();
        let mut rest = blocks;
        while let [block, tail @ ..] = rest {
            rest = tail;
            let paragraph = match block {
                Block::Paragraph(paragraph) => paragraph,
                Block::Equation(latex) => {
                    out += &format!("<p><eq>{}</eq></p>", html_escape_text(latex));
                    continue;
                }
                Block::Table(table) => {
                    out += &self.table(table)?;
                    continue;
                }
            };
            if let Some(item) = &paragraph.item {
                let mut items = vec![(0, paragraph, item)];
                while let [Block::Paragraph(next), tail @ ..] = rest
                    && let Some(own) = next.item.as_ref().filter(|own| own.list == item.list)
                {
                    let deepest = items.last().map_or(0, |(level, ..)| level + 1);
                    items.push((deepest.min(own.level as usize), next, own));
                    rest = tail;
                }
                out += &self.list_html(&items)?;
                continue;
            }
            let html = self.inlines_html(&paragraph.inlines)?;
            out += &match paragraph.look {
                Look::Code => {
                    format!("<pre><code>{}</code></pre>", html_escape(&self.text_of(&paragraph.inlines)))
                }
                Look::Quote => format!("<blockquote>{html}</blockquote>"),
                Look::Normal => format!("<p>{html}</p>"),
            };
        }
        Ok(out)
    }

    /// The cells of a table, with the number of the one at each place.
    fn grid<'b>(&self, table: &'b Table) -> (Vec<Origin<'b>>, Vec<Vec<usize>>) {
        let sides: BTreeSet<i32> = table.rows.iter().flat_map(|row| &row.cells).filter_map(|cell| cell.right).collect();
        let columns: HashMap<i32, usize> = sides.into_iter().zip(0..).collect();
        let width = match columns.len() {
            0 => table.rows.iter().map(|row| row.cells.len()).max().unwrap_or(0),
            width => width,
        };
        let mut origins: Vec<Origin> = Vec::new();
        let mut grid: Vec<Vec<usize>> = Vec::new();
        for (y, row) in table.rows.iter().enumerate() {
            let mut places: Vec<Option<usize>> = vec![None; width];
            let mut start = 0;
            for (i, cell) in row.cells.iter().enumerate() {
                let end = cell.right.map_or(i, |right| columns[&right]).max(start) + 1;
                // More cells than places have none.
                let end = end.min(width);
                let above = grid.last().and_then(|above| above.get(start)).copied();
                let left = start.checked_sub(1).and_then(|x| places[x]);
                let is_empty = rich::is_blank(&self.text_of_blocks(&cell.blocks));
                let origin = match (above, left) {
                    (Some(above), _) if cell.joins_above && is_empty => {
                        origins[above].rows = origins[above].rows.max(y + 1 - origins[above].row);
                        above
                    }
                    (_, Some(left)) if cell.joins_left && is_empty => {
                        origins[left].columns = origins[left].columns.max(end - origins[left].column);
                        left
                    }
                    _ => {
                        let columns = end.saturating_sub(start).max(1);
                        origins.push(Origin { row: y, column: start, blocks: &cell.blocks, rows: 1, columns });
                        origins.len() - 1
                    }
                };
                places.iter_mut().take(end).skip(start).for_each(|place| *place = Some(origin));
                start = end;
            }
            let mut fill = |(x, place): (usize, Option<usize>)| {
                place.unwrap_or_else(|| {
                    origins.push(Origin { row: y, column: x, blocks: &[], rows: 1, columns: 1 });
                    origins.len() - 1
                })
            };
            grid.push(places.into_iter().enumerate().map(&mut fill).collect());
        }
        (origins, grid)
    }

    fn table(&mut self, table: &Table) -> Result<String> {
        let (origins, grid) = self.grid(table);
        let mut out = String::from("<table>");
        for (y, places) in grid.iter().enumerate() {
            let tag = if table.rows[y].is_header { "th" } else { "td" };
            out += "<tr>";
            for (x, place) in places.iter().enumerate() {
                let origin = &origins[*place];
                if (origin.row, origin.column) != (y, x) {
                    continue;
                }
                out += &format!("<{tag}");
                for (name, count) in [("rowspan", origin.rows), ("colspan", origin.columns)] {
                    if count > 1 {
                        out += &format!(" {name}=\"{count}\"");
                    }
                }
                out += &format!(">{}</{tag}>", self.blocks_html(origin.blocks)?);
            }
            out += "</tr>";
        }
        Ok(out + "</table>")
    }

    /// Headers or footers: each text once, and no numbers of pages.
    fn margin(&self, blocks: &[Block], kind: Kind, out: &mut Vec<Out>) {
        let mut seen = HashSet::new();
        for block in blocks {
            let mut content = Vec::new();
            match block {
                Block::Paragraph(paragraph) => content = self.spans(&paragraph.inlines),
                Block::Equation(latex) => push_equation(&mut content, latex),
                Block::Table(table) => span::push_text(&mut content, &self.text_of_table(table), Styles::NONE),
            }
            let text = span::plain(&content);
            let is_number = !text.is_empty() && text.chars().all(pyext::is_digit);
            if !content.is_empty() && !is_number && seen.insert(text) {
                out.push(spans(kind, content));
            }
        }
    }

    fn notes(&self, out: &mut Vec<Out>) {
        let mut order: Vec<usize> = (0..self.numbers.len()).collect();
        order.sort_by_key(|i| self.numbers[*i]);
        for i in order {
            let text = self.text_of_blocks(&self.document.notes[i]);
            let text = strip(&text);
            if !text.is_empty() {
                out.push(spans(Kind::PageFootnote, vec![Span::text(format!("[{}] {text}", self.numbers[i]))]));
            }
        }
    }
}

/// Adds an item to the list that is open, or to a new one. Returns on how many
/// levels it is open then.
fn add_item(out: &mut Vec<Out>, open: Option<(i64, usize)>, item: &ListItem, content: Vec<Span>) -> usize {
    let level = item.level as usize;
    let mut depth = open.filter(|(list, _)| *list == item.list).map_or(0, |(_, depth)| depth.min(level + 1));
    // The list on a level is the last block of the one around it.
    fn inner(blocks: &mut Vec<Out>, depth: usize) -> &mut Vec<Out> {
        if depth == 0 {
            return blocks;
        }
        match blocks.last_mut() {
            Some(Out { content: Content::Blocks(items), .. }) => inner(items, depth - 1),
            _ => unreachable!("a list is open"),
        }
    }
    if depth == level + 1 && inner(out, level).last().is_some_and(|list| list.hints.is_ordered != item.is_ordered) {
        depth = 0;
    }
    for depth in depth..=level {
        let mut list = Out::new(Kind::List, None, Content::Blocks(Vec::new()));
        list.hints.is_ordered = item.is_ordered;
        list.hints.start = item.is_ordered.then_some(item.start);
        inner(out, depth).push(list);
    }
    if !content.is_empty() {
        let mut block = spans(Kind::Text, content);
        block.hints.label = item.label.clone().filter(|_| item.is_ordered);
        inner(out, level + 1).push(block);
    }
    level + 1
}

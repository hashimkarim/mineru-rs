//! From the sections of a Word file to blocks.

use std::collections::HashSet;

use blocks::block::{Block, Content, Image, Kind};
use blocks::span::{self, Span, Styles, push_equation};
use pyext::{html_escape, html_escape_text, strip};

use super::parser::{Element, Paragraph, Run, Section, Visual};
use super::tables::{Part, Table};
use crate::rich::{self, Segment};
use crate::{Pages, Result};

fn plain(kind: Kind, text: impl Into<String>) -> Block {
    Block::new(kind, None, Content::Plain(text.into()))
}

fn latex(run: &Run) -> String {
    run.text.replace('<', "\\lt ").replace('>', "\\gt ")
}

fn segment(run: &Run) -> Segment {
    let has_both = run.styles.has(Styles::SUPERSCRIPT.with(Styles::SUBSCRIPT));
    let styles = if has_both { run.styles.without(Styles::SUBSCRIPT) } else { run.styles };
    Segment { text: run.text.clone(), styles, link: run.link.as_deref().map(Into::into) }
}

fn spans(runs: &[Run]) -> Vec<Span> {
    let mut out = Vec::new();
    for group in runs.chunk_by(|a, b| !a.is_formula && !b.is_formula) {
        if group[0].is_formula {
            push_equation(&mut out, &latex(&group[0]));
        } else {
            let is_first = out.is_empty();
            span::extend(&mut out, rich::spans(group.iter().map(segment).collect(), is_first));
        }
    }
    span::strip(&out)
}

/// The same for cells. Items of lists lose the spaces around them.
fn spans_html(runs: &[Run], trims: bool) -> String {
    let mut out = String::new();
    for (i, group) in runs.chunk_by(|a, b| !a.is_formula && !b.is_formula).enumerate() {
        if group[0].is_formula {
            out += &format!("<eq>{}</eq>", html_escape_text(&latex(&group[0])));
        } else {
            out += &rich::html(group.iter().map(segment).collect(), trims && i == 0);
        }
    }
    out
}

fn text_of(paragraph: &Paragraph) -> String {
    paragraph.runs.iter().map(|run| run.text.as_str()).collect()
}

/// The block of a picture, a formula or a chart. `None` if it cannot be read.
fn visual(visual: &Visual) -> Result<Option<Block>> {
    let (mut block, shown) = match visual {
        Visual::Picture(shown) => match &shown.latex {
            Some(latex) => return Ok(Some(plain(Kind::Equation, latex))),
            None => (plain(Kind::Image, ""), Some(shown)),
        },
        Visual::Chart(html, preview) => (plain(Kind::Chart, &**html), preview.as_ref()),
    };
    let inline = shown.map_or(Ok(None), |shown| shown.picture())?;
    if inline.is_none() && block.kind == Kind::Image {
        return Ok(None);
    }
    block.image = Image { inline, ..Image::default() };
    Ok(Some(block))
}

/// The LaTeX of a picture that shows a formula.
fn formula(visual: &Visual) -> Option<&str> {
    if let Visual::Picture(shown) = visual { shown.latex.as_deref() } else { None }
}

/// The spans of an entry, with the formulas in its pictures.
fn entry(runs: &[Run], paragraph: &Paragraph) -> Vec<Span> {
    let mut out = spans(runs);
    paragraph.visuals.iter().filter_map(formula).for_each(|latex| push_equation(&mut out, latex));
    out
}

/// Lists or tables of contents, one in the other, of which some are open.
#[derive(Default)]
struct Nest {
    /// Where the outer one is on the page.
    at: usize,
    depth: usize,
}

impl Nest {
    /// What is in the one with this number.
    fn inside<'a>(&self, page: &'a mut [Block], number: usize) -> &'a mut Vec<Block> {
        let mut block = &mut page[self.at];
        for _ in 0..number {
            let Content::Blocks(inner) = &mut block.content else { unreachable!("a list has blocks") };
            block = inner.last_mut().expect("the list is open");
        }
        let Content::Blocks(inner) = &mut block.content else { unreachable!("a list has blocks") };
        inner
    }

    fn open(&mut self, page: &mut Vec<Block>, level: usize, make: impl Fn() -> Block) {
        self.depth = self.depth.min(level + 1);
        while self.depth <= level {
            if self.depth == 0 {
                self.at = page.len();
                page.push(make());
            } else {
                self.inside(page, self.depth - 1).push(make());
            }
            self.depth += 1;
        }
    }
}

#[derive(Default)]
struct Page {
    blocks: Vec<Block>,
    contents: Nest,
    lists: Nest,
    /// The list that is open.
    list: Option<u32>,
}

/// An entry of a table of contents without its page number.
fn without_number(runs: &[Run]) -> Vec<Run> {
    let mut out = runs.to_vec();
    while out.last().is_some_and(|run| pyext::re!(r"^\s*\d+\s*\z").is_match(&run.text)) {
        out.pop();
    }
    if let Some(last) = out.last_mut() {
        let text = pyext::re!(r"\t+\s*\d+\s*$").sub("", &last.text).into_owned();
        if text != last.text {
            (last.text, last.is_formula) = (text, false);
        }
    }
    out
}

impl Page {
    fn contents_entry(&mut self, paragraph: &Paragraph, level: usize) {
        let content = entry(&without_number(&paragraph.runs), paragraph);
        if content.is_empty() {
            return;
        }
        let level = level.min(8);
        self.contents.open(&mut self.blocks, level, || Block::new(Kind::Index, None, Content::Blocks(Vec::new())));
        let mut block = Block::new(Kind::Text, None, Content::Spans(content));
        let links = paragraph.runs.iter().filter_map(|run| run.link.as_deref()?.strip_prefix('#'));
        let own = links.map(String::from).find(|link| !link.is_empty());
        block.anchor = own.or(paragraph.anchor.as_deref().map(Into::into)).filter(|anchor| !anchor.is_empty());
        self.contents.inside(&mut self.blocks, level).push(block);
    }

    fn item(&mut self, paragraph: &Paragraph, item: &super::lists::Item) {
        let content = entry(&paragraph.runs, paragraph);
        if content.is_empty() && paragraph.visuals.is_empty() {
            self.list = self.list.filter(|list| *list != 0).or(Some(item.list));
            return;
        }
        if self.list != Some(item.list) {
            self.lists.depth = 0;
        }
        self.list = Some(item.list);
        let is_open = self.lists.depth > item.level;
        if is_open {
            let around = match item.level {
                0 => self.blocks.get(self.lists.at),
                level => self.lists.inside(&mut self.blocks, level - 1).last(),
            };
            if around.is_some_and(|list| list.hints.is_ordered != item.is_ordered) {
                self.lists.depth = 0;
            }
        }
        self.lists.open(&mut self.blocks, item.level, || {
            let mut list = Block::new(Kind::List, None, Content::Blocks(Vec::new()));
            list.hints.is_ordered = item.is_ordered;
            list.hints.start = item.is_ordered.then_some(item.start);
            list
        });
        if !content.is_empty() {
            let mut block = Block::new(Kind::Text, None, Content::Spans(content));
            block.hints.label = item.label.clone();
            self.lists.inside(&mut self.blocks, item.level).push(block);
        }
    }

    /// The pictures of an entry, without the formulas that are in it already.
    fn visuals(&mut self, paragraph: &Paragraph) -> Result<()> {
        for shown in paragraph.visuals.iter().filter(|shown| formula(shown).is_none()) {
            self.blocks.extend(visual(shown)?);
        }
        Ok(())
    }

    fn close_lists(&mut self) {
        self.lists.depth = 0;
        self.list = None;
    }

    fn element(&mut self, element: &Element) -> Result<()> {
        let paragraph = match element {
            Element::Paragraph(paragraph) => paragraph,
            Element::Picture(shown) => {
                self.contents.depth = 0;
                self.close_lists();
                self.blocks.extend(visual(&Visual::Picture(shown.clone()))?);
                return Ok(());
            }
            Element::Table(table) => {
                self.contents.depth = 0;
                self.close_lists();
                self.blocks.push(plain(Kind::Table, table_html(table)?));
                return Ok(());
            }
        };
        if let Some(level) = paragraph.contents {
            self.close_lists();
            self.contents_entry(paragraph, level);
            return self.visuals(paragraph);
        }
        self.contents.depth = 0;
        if let Some(item) = paragraph.item.as_ref().filter(|_| !paragraph.is_heading()) {
            self.item(paragraph, item);
            return self.visuals(paragraph);
        }
        self.close_lists();
        self.paragraph(paragraph)
    }

    fn paragraph(&mut self, paragraph: &Paragraph) -> Result<()> {
        let mut content = spans(&paragraph.runs);
        let is_heading = paragraph.is_heading();
        let item = paragraph.item.as_ref().filter(|_| is_heading);
        if let Some(label) = item.and_then(|item| item.label.as_ref()) {
            content.insert(0, Span::text(format!("{label} ")));
        }
        let formulas = paragraph.runs.iter().filter(|run| run.is_formula);
        let has_text = paragraph.runs.iter().any(|run| !run.is_formula && !rich::is_blank(&run.text));
        if formulas.clone().next().is_some() && !has_text && !is_heading && !paragraph.is_caption && !paragraph.is_code
        {
            self.blocks.extend(formulas.map(|run| plain(Kind::Equation, &*run.text)));
        } else if !content.is_empty() {
            let content = Content::Spans(content);
            let mut block = if paragraph.is_title {
                let mut block = Block::new(Kind::DocTitle, None, content);
                block.level = Some(1);
                block
            } else if let Some(level) = paragraph.heading {
                let mut block = Block::new(Kind::ParagraphTitle, None, content);
                block.level = Some((level + 1).clamp(2, 6));
                block.hints.is_numbered = Some(false);
                block
            } else if paragraph.is_caption {
                Block::new(Kind::Caption, None, content)
            } else if paragraph.is_code {
                plain(Kind::Code, text_of(paragraph))
            } else {
                Block::new(Kind::Text, None, content)
            };
            if is_heading {
                block.anchor = paragraph.anchor.as_deref().map(Into::into);
            }
            self.blocks.push(block);
        }
        for shown in &paragraph.visuals {
            self.blocks.extend(visual(shown)?);
        }
        Ok(())
    }

    /// What is around the text. The same is only shown once.
    fn margin(&mut self, kind: Kind, paragraphs: &[Paragraph]) {
        let mut seen = HashSet::new();
        for paragraph in paragraphs {
            let content = spans(&paragraph.runs);
            let text = text_of(paragraph);
            let is_number = !strip(&text).is_empty() && strip(&text).chars().all(pyext::is_digit);
            if !content.is_empty() && !is_number && seen.insert(span::plain(&content)) {
                self.blocks.push(Block::new(kind, None, Content::Spans(content)));
            }
        }
    }
}

fn visuals_html(visuals: &[Visual]) -> Result<String> {
    let mut out = String::new();
    for visual in visuals {
        let shown = match visual {
            Visual::Picture(shown) => Some(shown),
            Visual::Chart(_, preview) => preview.as_ref(),
        };
        if let Some(latex) = formula(visual) {
            out += &format!("<eq>{}</eq>", html_escape_text(latex));
        } else if let Some(picture) = shown.map_or(Ok(None), |shown| shown.picture())? {
            out += &format!("<img src=\"{}\"/>", html_escape(&picture.uri()));
        }
        if let Visual::Chart(html, _) = visual {
            out += html;
        }
    }
    Ok(out)
}

fn paragraphs_html(paragraphs: &[&Paragraph]) -> Result<String> {
    let mut out = String::new();
    let mut open: Vec<&str> = Vec::new();
    for paragraph in paragraphs {
        let visuals = visuals_html(&paragraph.visuals)?;
        let Some(item) = &paragraph.item else {
            open.drain(..).rev().for_each(|tag| out += &format!("</{tag}>"));
            let text = spans_html(&paragraph.runs, false);
            if !text.is_empty() {
                out += &format!("<p>{text}</p>");
            }
            out += &visuals;
            continue;
        };
        let tag = if item.is_ordered { "ol" } else { "ul" };
        while open.len() > item.level + 1 {
            out += &format!("</{}>", open.pop().unwrap_or_default());
        }
        while open.len() < item.level + 1 {
            out += &format!("<{tag}>");
            open.push(tag);
        }
        if let Some(last) = open.last_mut().filter(|last| **last != tag) {
            out += &format!("</{last}><{tag}>");
            *last = tag;
        }
        let label = item.label.as_ref().map_or(String::new(), |label| format!("{} ", html_escape(label)));
        out += &format!("<li>{label}{}{visuals}</li>", spans_html(&paragraph.runs, true));
    }
    open.drain(..).rev().for_each(|tag| out += &format!("</{tag}>"));
    Ok(out)
}

fn parts_html(parts: &[Part]) -> Result<String> {
    let mut out = String::new();
    let mut paragraphs = Vec::new();
    for part in parts {
        match part {
            Part::Paragraph(paragraph) => paragraphs.push(paragraph),
            Part::Table(table) => {
                out += &paragraphs_html(&std::mem::take(&mut paragraphs))?;
                out += &table_html(table)?;
            }
        }
    }
    Ok(out + &paragraphs_html(&paragraphs)?)
}

fn table_html(table: &Table) -> Result<String> {
    let mut out = String::from("<table>");
    for row in &table.rows {
        let tag = if row.is_header { "th" } else { "td" };
        out += "<tr>";
        for cell in &row.cells {
            out += &format!("<{tag}");
            for (name, size) in [("rowspan", cell.rows), ("colspan", cell.columns)] {
                if size > 1 {
                    out += &format!(" {name}=\"{size}\"");
                }
            }
            out += &format!(">{}</{tag}>", parts_html(&cell.parts)?);
        }
        out += "</tr>";
    }
    Ok(out + "</table>")
}

pub fn pages(sections: &[Section]) -> Result<Pages> {
    let page = |section: &Section| {
        let mut page = Page::default();
        section.elements.iter().try_for_each(|element| page.element(element))?;
        page.margin(Kind::Header, &section.headers);
        page.margin(Kind::Footer, &section.footers);
        page.margin(Kind::PageFootnote, &section.notes);
        Ok(page.blocks)
    };
    sections.iter().map(page).collect()
}

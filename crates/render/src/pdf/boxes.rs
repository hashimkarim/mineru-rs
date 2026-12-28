//! Blocks in the boxes that they have in the source: the port of
//! `pdf/original.py` and `pdf/formula_layout.py`.

use blocks::block::{Block, Kind};
use blocks::document::Document;
use blocks::span::Span;
use typeset::{Body, ENDLESS, Flow, Info, Placed, Title, Turned, place};

use super::fonts::{place_title, plan_sizes};
use super::inline::{Anchors, Inline};
use super::spatial::{Spatial, place_tables};
use super::style::Styles;
use super::{LOG, Place, Writer, has_picture, plain_text, without_links};
use crate::anchors::{anchor, is_annotation};
use crate::files::Files;
use crate::plan::Planned;
use crate::prepared::{Error, Prepared, Result};

/// Left, top, right, bottom, seen from the upper left corner of the page.
pub type Rect = [f64; 4];

/// Smaller differences do not matter.
pub const SMALL: f64 = 0.001;
/// The room that stays free around blocks.
pub const GAP: f64 = 2.0;

/// Something in a box: set, or a table that is still to be made as large as
/// its box allows.
#[derive(Clone)]
pub enum Part {
    Flow(Flow),
    Table(Spatial),
}

/// How something fits into a box.
pub struct Fit {
    pub scale: f64,
    pub width: f64,
    pub height: f64,
    /// What is in it, with its height and the room above it.
    pub flows: Vec<(Flow, f64, f64)>,
}

/// A block, or a part of one that has its own box.
pub struct Item<'a> {
    pub block: &'a Block,
    pub parts: Vec<Part>,
    pub size: (f64, f64),
    pub rect: Rect,
    /// The kind and level of a title.
    pub group: Option<(Kind, i64)>,
    /// The size of the letters of a title before it is fitted.
    pub base: f64,
    /// The same of text, and its size as it is shown.
    pub body: Option<(f64, f64)>,
    /// The size that a title should have, and that of the text it belongs to.
    pub target: f64,
    pub reference: f64,
    pub reference_rect: Option<Rect>,
    pub fit: Option<Fit>,
    /// Where it stands, if not in its own box.
    pub drawn: Option<Rect>,
}

/// The sizes of all pages in points.
pub fn sizes(document: &Document) -> std::result::Result<Vec<(f64, f64)>, String> {
    let layout = document.layout.as_ref().ok_or("the sizes of the pages are not known")?;
    let size = |page: &blocks::post::Page| {
        let known = layout.iter().find(|known| known.index == page.index);
        let known = known.ok_or_else(|| format!("the size of page {} is not known", page.index))?;
        if page.blocks.iter().any(|block| block.bbox.is_none()) {
            return Err(format!("a block on page {} has no box", page.index));
        }
        Ok((known.width_pt as f64, known.height_pt as f64))
    };
    document.pages.iter().map(size).collect()
}

/// The names of places, in the order of the document.
fn names(blocks: &[Block]) -> Vec<&str> {
    let mut names = Vec::new();
    for block in blocks.iter().filter(|block| block.kind != Kind::Index) {
        let name = if is_annotation(block.kind) { anchor(block) } else { block.anchor.as_deref() };
        names.extend(name.filter(|name| !name.is_empty()));
        if is_container(block.kind) {
            names.extend(self::names(block.children()));
        }
    }
    names
}

fn is_container(kind: Kind) -> bool {
    kind.parts().is_some() || matches!(kind, Kind::List | Kind::Index)
}

pub fn render(document: &Document, files: Option<&Files>, sizes: &[(f64, f64)], info: &Info) -> Result<Vec<u8>> {
    let names: Vec<&str> = document.pages.iter().flat_map(|page| self::names(&page.blocks)).collect();
    let mut inline = Inline::new(&[]);
    inline.anchors = Anchors::new(&names);
    let styles = Styles::new().without_boxes();
    let turns = Vec::new();
    let mut writer = Writer { files, styles, inline, width: 0.0, height: 0.0, is_original: true, turns };
    let mut pages: Vec<Vec<Item>> = Vec::new();
    for (page, &size) in document.pages.iter().zip(sizes) {
        writer.turns = turns_of(document, page.index);
        let mut items = Vec::new();
        for block in &page.blocks {
            writer.prepare_items(block, page.index, size, false, &mut items)?;
        }
        pages.push(items);
    }
    for item in pages.iter_mut().flatten() {
        if item.group.is_none() && item.formula().is_none() && !item.has_table() {
            let fit = fit_box(&mut item.parts, item.size, 1.0, None)?;
            item.body = item.body.map(|(base, _)| (base, base * fit.scale));
            item.fit = Some(fit);
        }
    }
    plan_sizes(&mut pages);
    for (items, size) in pages.iter_mut().zip(sizes) {
        for i in 0..items.len() {
            if items[i].group.is_some() {
                place_title(items, i, *size)?;
            }
        }
    }
    let mut done = Vec::new();
    for ((mut items, &size), page) in pages.into_iter().zip(sizes).zip(&document.pages) {
        writer.turns = turns_of(document, page.index);
        place_formulas(&mut items, size, writer.styles.body.size);
        place_tables(&mut writer, page.index, &mut items, size)?;
        let boxes = items.into_iter().filter_map(|item| {
            let rect = item.drawn.unwrap_or(item.rect);
            item.fit.map(|fit| Placed { at: (rect[0], size.1 - rect[1]), scale: fit.scale, flows: fit.flows })
        });
        done.push((size, boxes.collect()));
    }
    Ok(place(done, info)?)
}

fn turns_of(document: &Document, page: usize) -> Vec<(usize, i32)> {
    let mut layout = document.layout.iter().flatten();
    layout.find(|known| known.index == page).map(|known| known.image_rotations.clone()).unwrap_or_default()
}

impl Item<'_> {
    pub fn has_table(&self) -> bool {
        self.parts.iter().any(|part| matches!(part, Part::Table(_)))
    }

    fn formula(&mut self) -> Option<&mut typeset::Display> {
        match &mut self.parts[..] {
            [Part::Flow(Flow { body: Body::Formula(formula), .. })] => Some(formula),
            _ => None,
        }
    }

    /// Whether it is text long enough to say how wide a column is.
    fn is_body(&self) -> bool {
        let is_text = matches!(self.block.kind, Kind::Text | Kind::RefText);
        self.body.is_some() && is_text && pyext::split_ws(&self.block.plain()).map(pyext::len).sum::<usize>() >= 20
    }
}

/// Text that says where columns are, with the size of its letters.
pub fn bodies(items: &[Item]) -> Vec<(Rect, f64)> {
    items.iter().filter(|item| item.is_body()).filter_map(|item| Some((item.rect, item.body?.1))).collect()
}

/// The text in the column of a box.
pub fn column(rect: Rect, bodies: &[(Rect, f64)]) -> Vec<(Rect, f64)> {
    let is_same = |body: &Rect| {
        let shared = rect[2].min(body[2]) - rect[0].max(body[0]);
        let middle = (rect[0] + rect[2]) / 2.0;
        body[0] - SMALL <= middle
            && middle <= body[2] + SMALL
            && shared >= 0.5 * (rect[2] - rect[0]).min(body[2] - body[0])
    };
    bodies.iter().filter(|body| is_same(&body.0)).copied().collect()
}

pub fn middle(values: impl Iterator<Item = f64>) -> f64 {
    pyext::median(&values.collect::<Vec<_>>())
}

/// The free room around a block between two edges. Nothing if another block
/// is beside it there.
pub fn free_area(items: &[Item], own: usize, page_height: f64, left: f64, right: f64) -> Option<Rect> {
    let rect = items[own].rect;
    let (mut top, mut bottom) = (GAP, page_height - GAP);
    for other in items.iter().enumerate().filter(|(i, _)| *i != own).map(|(_, item)| item) {
        let other = other.drawn.unwrap_or(other.rect);
        if right.min(other[2]) <= left.max(other[0]) - GAP + SMALL {
            continue;
        }
        if other[3] <= rect[1] + SMALL {
            top = top.max(other[3] + GAP);
        } else if other[1] >= rect[3] - SMALL {
            bottom = bottom.min(other[1] - GAP);
        } else {
            return None;
        }
    }
    (bottom > top && right > left).then_some([left, top, right, bottom])
}

/// Makes formulas as large as the text around them, if there is room.
fn place_formulas(items: &mut [Item], page: (f64, f64), usual: f64) {
    let bodies = bodies(items);
    let usual = if bodies.is_empty() { usual } else { middle(bodies.iter().map(|body| body.1)) };
    for i in 0..items.len() {
        if items[i].formula().is_none() {
            continue;
        }
        let rect = items[i].rect;
        let column = column(rect, &bodies);
        let (mut size, mut left, mut right) = (usual, rect[0], rect[2]);
        if !column.is_empty() {
            size = middle(column.iter().map(|body| body.1));
            left = middle(column.iter().map(|body| body.0[0])).max(0.0);
            right = page.0.min(middle(column.iter().map(|body| body.0[2])));
        }
        let area = free_area(items, i, page.1, left, right);
        let area = area.or_else(|| free_area(items, i, page.1, rect[0], rect[2])).unwrap_or(rect);
        let item = &mut items[i];
        let Some(formula) = item.formula() else { continue };
        formula.fit(area[2] - area[0], size, Some(area[3] - area[1]));
        let (width, height) = (formula.width, formula.height);
        let flows = vec![(Flow::from(formula.clone()), height, 0.0)];
        let top = ((rect[1] + rect[3] - height) / 2.0).max(area[1]).min(area[3] - height);
        item.drawn = Some([area[0], top, area[2], top + height]);
        item.fit = Some(Fit { scale: 1.0, width, height, flows });
    }
}

fn flows(parts: &mut [Part]) -> impl Iterator<Item = &mut Flow> {
    parts.iter_mut().filter_map(|part| match part {
        Part::Flow(flow) => Some(flow),
        Part::Table(_) => None,
    })
}

/// Sets parts below each other in a width.
pub fn measure(parts: &mut [Part], width: f64) -> Result<Fit> {
    let mut fit = Fit { scale: 1.0, width: 0.0, height: 0.0, flows: Vec::new() };
    let mut after = 0.0f64;
    for flow in flows(parts) {
        let (own_width, height) = flow.wrap(width, ENDLESS)?;
        let gap = if fit.flows.is_empty() { 0.0 } else { after.max(flow.space_before()) };
        fit.height += gap + height;
        fit.width = fit.width.max(own_width);
        after = flow.space_after();
        fit.flows.push((flow.clone(), height, gap));
    }
    Ok(fit)
}

impl Fit {
    pub fn scaled(self, scale: f64) -> Fit {
        Fit { scale, width: self.width * scale, height: self.height * scale, ..self }
    }
}

/// Makes parts smaller until they fit into a box. `base` is the size of their
/// letters, if it is not that of the smallest.
pub fn fit_box(parts: &mut [Part], (width, height): (f64, f64), start: f64, base: Option<f64>) -> Result<Fit> {
    let smallest = flows(parts).flat_map(|flow| flow.letter_sizes()).filter(|size| *size > 0.0).reduce(f64::min);
    let least = (6.0 / base.or(smallest).unwrap_or(6.0)).min(1.0);
    let mut scale = start;
    loop {
        let fit = measure(parts, width / scale)?;
        if fit.width * scale <= width + SMALL && fit.height * scale <= height + SMALL {
            return Ok(fit.scaled(scale));
        }
        if scale <= least {
            // Smaller, but with the same lines.
            let scale = scale.min(width / fit.width.max(SMALL)).min(height / fit.height.max(SMALL));
            return Ok(fit.scaled(scale));
        }
        scale = (scale * 0.9).max(least);
    }
}

fn shape_of(prepared: &Prepared) -> (f64, f64) {
    (f64::from(prepared.width), f64::from(prepared.height))
}

impl Writer<'_> {
    /// How a picture is turned on its page, in degrees to the right.
    pub fn turn(&self, index: Option<usize>) -> u16 {
        let turn = self.turns.iter().find(|turn| Some(turn.0) == index);
        turn.map_or(0, |turn| turn.1 as u16)
    }

    pub fn boxed_picture(&self, picture: Prepared, block: Option<&Block>, most: Option<f64>) -> Flow {
        let width = most.unwrap_or(self.width);
        let turn = block.map_or(0, |block| self.turn(block.index));
        let (across, down) = shape_of(&picture);
        let height = width * if matches!(turn, 90 | 270) { across / down } else { down / across };
        let scale = (self.height / height).min(1.0);
        Turned::image(picture.data, width * scale, height * scale, turn).into()
    }

    pub fn boxed_placeholder(&mut self, label: &str, place: Place, width: Option<f64>, url: Option<&str>) -> Flow {
        const LONGEST: usize = 320;
        let mut spans = vec![Span::text(pyext::slice(label, 0, LONGEST))];
        if let Some(url) = url {
            spans = vec![Span::Link { url: url.into(), content: spans }];
        }
        let style = self.styles.placeholder.clone();
        let width = width.unwrap_or(self.width);
        let text =
            super::Text { spans: &spans, style: &style, kind: place.kind, anchor: None, keeps_lines: false, width };
        self.inline.paragraph(text).into()
    }

    /// Makes what is in a block, or in each of its parts if all have boxes.
    fn prepare_items<'b>(
        &mut self,
        block: &'b Block,
        page: usize,
        size: (f64, f64),
        is_entry: bool,
        items: &mut Vec<Item<'b>>,
    ) -> Result<()> {
        if is_container(block.kind) {
            if block.children().iter().all(|child| child.bbox.is_some()) {
                for child in block.children() {
                    self.prepare_items(child, page, size, is_entry || block.kind == Kind::Index, items)?;
                }
                return Ok(());
            }
            LOG.warning(&format!("a part has no box ({})", Place::of(page, block).describe()));
        }
        let Some([x0, y0, x1, y1]) = block.bbox else { return Err(Error::Broken("a block has no box".into())) };
        (self.width, self.height) = ((x1 - x0) * size.0, (y1 - y0) * size.1);
        let (x, y) = (x0 * size.0, (1.0 - y1) * size.1);
        let mut parts = self.parts(block, page, is_entry)?;
        let smallest = |parts: &[Part]| {
            let paragraph = |part: &Part| match part {
                Part::Flow(flow) => {
                    flow.as_paragraph().filter(|paragraph| paragraph.is_visible()).map(|p| p.style.size)
                }
                Part::Table(_) => None,
            };
            parts.iter().filter_map(paragraph).reduce(f64::min)
        };
        let (mut group, mut base, mut body) = (None, 0.0, None);
        if block.kind.is_title()
            && !is_entry
            && let Some(size) = smallest(&parts)
        {
            base = size;
            group = Some((block.kind, block.level.unwrap_or(1)));
            for part in &mut parts {
                if let Part::Flow(Flow { body, .. }) = part
                    && let Body::Paragraph(paragraph) = body
                {
                    *body = Body::Title(Title::new(paragraph.clone()));
                }
            }
        }
        if matches!(block.kind, Kind::Text | Kind::RefText) && !is_entry {
            body = smallest(&parts).map(|size| (size, size));
        }
        items.push(Item {
            block,
            parts,
            size: (self.width, self.height),
            rect: [x, size.1 - y - self.height, x + self.width, size.1 - y],
            group,
            base,
            body,
            target: 0.0,
            reference: 0.0,
            reference_rect: None,
            fit: None,
            drawn: None,
        });
        Ok(())
    }

    fn parts(&mut self, block: &Block, page: usize, is_entry: bool) -> Result<Vec<Part>> {
        let place = Place::of(page, block);
        let kind = block.kind;
        let flow = match kind {
            Kind::Text | Kind::DocTitle | Kind::ParagraphTitle if is_entry => {
                let mut spans = block.spans().to_vec();
                if let Some(name) = block.anchor.as_deref().filter(|name| !name.is_empty() && !spans.is_empty()) {
                    spans = vec![Span::Link { url: format!("#{name}"), content: without_links(&spans) }];
                }
                self.paragraph(&spans, &self.styles.body.clone(), place, None)
            }
            Kind::TableBody => return Ok(vec![Spatial::new(self, block, page)?]),
            Kind::ImageBody | Kind::ChartBody => {
                let prepared = if has_picture(block) { self.prepare(block, place)? } else { None };
                if let Some(prepared) = prepared {
                    self.boxed_picture(prepared, Some(block), None)
                } else {
                    if kind == Kind::ChartBody {
                        let html = block.plain();
                        if html.to_lowercase().contains("<table") {
                            match self.tables(&html, place) {
                                Ok(tables) => return Ok(tables.into_iter().map(Part::Flow).collect()),
                                Err(Error::Refused(why)) => LOG.warning(&why),
                                Err(error) => return Err(error),
                            }
                        }
                        if !pyext::strip(&html).is_empty() {
                            let style = self.styles.plain_table.clone();
                            return Ok(vec![Part::Flow(self.plain(&plain_text(&html), &style, place))]);
                        }
                    }
                    let width = self.width;
                    self.placeholder("image unavailable", place, Some(width), None)
                }
            }
            Kind::CodeBody => self.plain(&block.plain(), &self.styles.code.clone(), place),
            Kind::AlgorithmBody => self.lines(block.spans(), &self.styles.code.clone(), place, self.width).into(),
            _ if kind.is_auxiliary() => self.paragraph(block.spans(), &self.styles.footnote.clone(), place, None),
            _ if is_annotation(kind) => self.note(block, page),
            Kind::Image | Kind::Table | Kind::Chart | Kind::Code | Kind::Index => {
                let is_entry = kind == Kind::Index;
                let mut parts = Vec::new();
                for child in block.children() {
                    parts.extend(self.parts(child, page, is_entry)?);
                }
                return Ok(parts);
            }
            _ => return Ok(self.block(&Planned::new(page, block))?.into_iter().map(Part::Flow).collect()),
        };
        Ok(vec![Part::Flow(flow)])
    }
}

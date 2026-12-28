//! What a text is made of: paragraphs, tables, pictures and groups of them.

use std::sync::Arc;

use crate::Failed;
use crate::canvas::Canvas;
use crate::display::Display;
use crate::lines::TOLERANCE;
use crate::paragraph::{Paragraph, Split};
use crate::table::{Cell, Table};
use crate::title::Title;

#[derive(Clone, Debug)]
pub struct Flow {
    pub body: Body,
    /// Whether it did not fit on the page before.
    pub(crate) is_postponed: bool,
    /// Whether it may be alone at the end of a page after all.
    pub(crate) is_free: bool,
}

#[derive(Clone, Debug)]
pub enum Body {
    Paragraph(Paragraph),
    Title(Title),
    Table(Box<Table>),
    Image(Image),
    Formula(Box<Display>),
    Turned(Box<Turned>),
    Group(Group),
    Space(f64, f64),
}

/// A picture file, at a size.
#[derive(Clone, Debug)]
pub struct Image {
    pub file: Arc<[u8]>,
    pub width: f64,
    pub height: f64,
    /// The room above and below.
    pub space: f64,
}

/// Something made smaller and turned to the right by 0, 90, 180 or 270 degrees.
#[derive(Clone, Debug)]
pub struct Turned {
    pub content: Content,
    pub angle: u16,
    pub scale: f64,
    /// Its size as it is on the page.
    pub width: f64,
    pub height: f64,
}

#[derive(Clone, Debug)]
pub enum Content {
    Image(Image),
    /// Tables below each other with their heights.
    Tables(Vec<(Table, f64)>),
    /// What stands for a table that cannot be shown. It is not turned.
    Other(Box<Flow>),
}

/// Flows that stay on one page if they can.
#[derive(Clone, Debug)]
pub struct Group {
    kind: Kind,
    flows: Vec<Flow>,
    width: f64,
    height: f64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Kind {
    /// Shown in one piece, or one after the other on the next page.
    Together,
    /// Flows that must not be at the end of a page, and what follows them.
    Run,
    /// A table with the texts of its title and notes; the table is the one
    /// at this place.
    Table(usize),
}

/// What becomes of a flow that does not fit.
pub(crate) enum Parts {
    /// No part of it fits.
    Nothing(Flow),
    /// All of it fits.
    Whole(Flow),
    Some(Vec<Flow>),
    /// What was in a group, on the next page or on this one.
    Apart(Vec<Flow>, Next),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Next {
    Here,
    /// On this page, but not before looking at them one by one.
    Again,
    Page,
}

/// The height of a page without an end.
pub const ENDLESS: f64 = 1_000_000_000.0;

const HIGH: f64 = 268_435_455.0;

impl From<Body> for Flow {
    fn from(body: Body) -> Flow {
        Flow { body, is_postponed: false, is_free: false }
    }
}

impl From<Paragraph> for Flow {
    fn from(paragraph: Paragraph) -> Flow {
        Body::Paragraph(paragraph).into()
    }
}

impl From<Table> for Flow {
    fn from(table: Table) -> Flow {
        Body::Table(Box::new(table)).into()
    }
}

impl From<Image> for Flow {
    fn from(image: Image) -> Flow {
        Body::Image(image).into()
    }
}

impl From<Display> for Flow {
    fn from(formula: Display) -> Flow {
        Body::Formula(Box::new(formula)).into()
    }
}

impl From<Turned> for Flow {
    fn from(turned: Turned) -> Flow {
        Body::Turned(Box::new(turned)).into()
    }
}

impl From<Title> for Flow {
    fn from(title: Title) -> Flow {
        Body::Title(title).into()
    }
}

impl From<Group> for Flow {
    fn from(group: Group) -> Flow {
        Body::Group(group).into()
    }
}

impl Flow {
    pub fn is_table(&self) -> bool {
        matches!(self.body, Body::Table(_))
    }

    pub fn as_paragraph(&self) -> Option<&Paragraph> {
        match &self.body {
            Body::Paragraph(paragraph) => Some(paragraph),
            _ => None,
        }
    }

    /// The sizes of all letters in it, before it was broken into lines.
    pub fn letter_sizes(&self) -> Vec<f64> {
        let paragraph = |paragraph: &Paragraph| [vec![paragraph.style.size], paragraph.sizes()].concat();
        match &self.body {
            Body::Paragraph(own) => paragraph(own),
            Body::Title(title) => paragraph(&title.paragraph),
            Body::Table(table) => {
                let cells = table.rows().iter().flatten();
                let flows = cells.flat_map(|cell| if let Cell::Flows(flows) = cell { &flows[..] } else { &[] });
                flows.flat_map(Flow::letter_sizes).collect()
            }
            _ => Vec::new(),
        }
    }

    pub(crate) fn into_table(self) -> Option<Table> {
        match self.body {
            Body::Table(table) => Some(*table),
            _ => None,
        }
    }

    pub fn space_before(&self) -> f64 {
        match &self.body {
            Body::Paragraph(paragraph) => paragraph.style.space_before,
            Body::Title(title) => title.paragraph.style.space_before,
            Body::Table(table) => table.space,
            Body::Image(image) => image.space,
            Body::Formula(_) => Display::BEFORE,
            Body::Group(group) => group.flows.first().map_or(0.0, Flow::space_before),
            Body::Turned(_) | Body::Space(..) => 0.0,
        }
    }

    pub fn space_after(&self) -> f64 {
        match &self.body {
            Body::Paragraph(paragraph) => paragraph.style.space_after,
            Body::Title(title) => title.paragraph.style.space_after,
            Body::Table(table) => table.space,
            Body::Image(image) => image.space,
            Body::Formula(_) => Display::AFTER,
            Body::Group(group) => group.flows.last().map_or(0.0, Flow::space_after),
            Body::Turned(_) | Body::Space(..) => 0.0,
        }
    }

    /// Whether a page must not end after it.
    pub fn keeps_with_next(&self) -> bool {
        self.as_paragraph().is_some_and(|paragraph| paragraph.style.keep_with_next) && !self.is_free
    }

    /// Whether it can be kept together with others.
    pub(crate) fn is_run(&self) -> bool {
        matches!(&self.body, Body::Group(group) if group.kind == Kind::Run)
    }

    /// Fits it into a width and gives its size.
    pub fn wrap(&mut self, width: f64, height: f64) -> Result<(f64, f64), Failed> {
        match &mut self.body {
            Body::Paragraph(paragraph) => paragraph.wrap(width),
            Body::Title(title) => title.wrap(width),
            Body::Table(table) => table.wrap(height),
            Body::Image(image) => Ok((image.width, image.height)),
            Body::Formula(formula) => {
                formula.fit(width, formula.size, None);
                Ok((formula.width, formula.height))
            }
            Body::Turned(turned) => Ok((turned.width, turned.height)),
            Body::Space(width, height) => Ok((*width, *height)),
            Body::Group(group) => {
                (group.width, group.height) = wrap_all(&mut group.flows, width)?;
                let height = if group.kind == Kind::Run { 16_777_215.0 } else { group.height };
                Ok((group.width, height))
            }
        }
    }

    /// The parts of it on two pages. `at_top` says whether there is nothing
    /// above it.
    pub(crate) fn split(self, width: f64, height: f64, at_top: bool) -> Result<Parts, Failed> {
        let Flow { body, is_postponed, is_free } = self;
        let flow = |body| Flow { body, is_postponed, is_free };
        let parts = match body {
            Body::Paragraph(mut paragraph) => match paragraph.split(width, height)? {
                Split::Nothing => Parts::Nothing(flow(Body::Paragraph(paragraph))),
                Split::Whole => Parts::Whole(flow(Body::Paragraph(paragraph))),
                Split::Parts(parts) => Parts::Some(parts.map(Flow::from).into()),
            },
            Body::Table(table) => match table.split(height, at_top)? {
                Parts::Nothing(table) => Parts::Nothing(flow(table.body)),
                Parts::Whole(table) => Parts::Whole(flow(table.body)),
                parts => parts,
            },
            Body::Group(Group { kind: Kind::Table(place), flows, .. }) => {
                match split_table(flows, place, width, height, at_top)? {
                    Parts::Nothing(group) => Parts::Nothing(flow(group.body)),
                    parts => parts,
                }
            }
            Body::Group(mut group) => {
                let mut first = 0.0;
                let (_, all) = wrap_with(&mut group.flows, width, |i, height| {
                    if i == 0 {
                        first = height
                    }
                })?;
                let is_high = all > height;
                let next = match is_high || first > height {
                    false => Next::Here,
                    true if is_high && at_top => Next::Again,
                    true => Next::Page,
                };
                Parts::Apart(group.flows, next)
            }
            other => Parts::Nothing(flow(other)),
        };
        Ok(parts)
    }

    /// Whether it can be drawn as it is.
    pub fn is_sound(&mut self) -> bool {
        self.draw(&mut Canvas::new((1.0, 1.0)), 0.0, 0.0).is_ok()
    }

    /// Draws it with its lower left corner at a point.
    pub(crate) fn draw(&mut self, canvas: &mut Canvas, x: f64, y: f64) -> Result<(), Failed> {
        if let Body::Group(group) = &mut self.body {
            return group.draw(canvas, x, y);
        }
        canvas.save();
        canvas.translate(x, y);
        match &mut self.body {
            Body::Paragraph(paragraph) => paragraph.draw(canvas)?,
            Body::Title(title) => title.draw(canvas)?,
            Body::Table(table) => table.draw(canvas)?,
            Body::Image(image) => image.draw(canvas)?,
            Body::Formula(formula) => formula.draw(canvas),
            Body::Turned(turned) => turned.draw(canvas)?,
            Body::Group(_) | Body::Space(..) => {}
        }
        canvas.restore();
        Ok(())
    }
}

/// Wraps flows below each other and gives the size of all.
pub fn wrap_all(flows: &mut [Flow], width: f64) -> Result<(f64, f64), Failed> {
    wrap_with(flows, width, |_, _| {})
}

fn wrap_with(flows: &mut [Flow], width: f64, mut seen: impl FnMut(usize, f64)) -> Result<(f64, f64), Failed> {
    let (mut most, mut total, mut after) = (0.0f64, 0.0, 0.0);
    let mut is_first = true;
    for (i, flow) in flows.iter_mut().enumerate() {
        let (flow_width, height) = flow.wrap(width, HIGH)?;
        seen(i, height);
        if height <= TOLERANCE {
            continue;
        }
        most = most.max(flow_width.min(width));
        total += height;
        if !std::mem::take(&mut is_first) {
            total += (flow.space_before() - after).max(0.0);
        }
        after = flow.space_after();
        total += after;
    }
    Ok((most, total - after))
}

fn split_table(mut flows: Vec<Flow>, place: usize, width: f64, height: f64, at_top: bool) -> Result<Parts, Failed> {
    let (_, table_height) = flows[place].wrap(width, 16_777_215.0)?;
    let before = wrap_all(&mut flows[..=place], width)?.1 - table_height;
    let after = wrap_all(&mut flows[place..], width)?.1 - table_height;
    let mut room = height - before;
    if table_height <= room + 1e-6 {
        room -= after;
    }
    let mut tail = flows.split_off(place);
    let table = tail.remove(0);
    let table = if room <= 0.0 { Parts::Nothing(table) } else { table.split(width, room, at_top)? };
    match table {
        Parts::Some(mut parts) if parts.len() > 1 => {
            let Some(last) = parts.pop() else { return Err(Failed) };
            flows.extend(parts);
            tail.insert(0, last);
            Ok(Parts::Some(vec![Group::together(flows).into(), Group::table(tail, 0).into()]))
        }
        Parts::Nothing(table) | Parts::Whole(table) => {
            flows.push(table);
            flows.extend(tail);
            Ok(Parts::Nothing(Group::table(flows, place).into()))
        }
        _ => Err(Failed),
    }
}

impl Group {
    fn new(kind: Kind, flows: Vec<Flow>) -> Group {
        Group { kind, flows, width: 0.0, height: 0.0 }
    }

    pub fn together(flows: Vec<Flow>) -> Group {
        Group::new(Kind::Together, flows)
    }

    /// Texts and the table at `place`, which may be split.
    pub fn table(flows: Vec<Flow>, place: usize) -> Group {
        Group::new(Kind::Table(place), flows)
    }

    pub(crate) fn run(flows: Vec<Flow>) -> Group {
        Group::new(Kind::Run, flows)
    }

    fn draw(&mut self, canvas: &mut Canvas, x: f64, bottom: f64) -> Result<(), Failed> {
        let top = bottom + self.height;
        let (mut y, mut after) = (top, 0.0);
        let count = self.flows.len();
        for (i, flow) in self.flows.iter_mut().enumerate() {
            let (_, mut height) = flow.wrap(self.width, HIGH)?;
            if height < TOLERANCE {
                continue;
            }
            if y != top {
                height += (flow.space_before() - after).max(0.0);
            }
            y -= height;
            after = flow.space_after();
            flow.draw(canvas, x, y)?;
            if i + 1 < count {
                y -= after;
            }
        }
        Ok(())
    }
}

impl Image {
    fn draw(&self, canvas: &mut Canvas) -> Result<(), Failed> {
        canvas.image(&self.file, 0.0, 0.0, self.width, self.height).then_some(()).ok_or(Failed)
    }
}

impl Turned {
    /// A picture as it is on the page after it was turned.
    pub fn image(file: Arc<[u8]>, width: f64, height: f64, angle: u16) -> Turned {
        let (across, along) = if matches!(angle, 90 | 270) { (height, width) } else { (width, height) };
        let image = Image { file, width: across, height: along, space: 0.0 };
        Turned { content: Content::Image(image), angle, scale: 1.0, width, height }
    }

    fn turn(&self, canvas: &mut Canvas) {
        match self.angle {
            90 => {
                canvas.translate(0.0, self.height);
                canvas.rotate(-90.0);
            }
            270 => {
                canvas.translate(self.width, 0.0);
                canvas.rotate(90.0);
            }
            180 => {
                canvas.translate(self.width, self.height);
                canvas.rotate(180.0);
            }
            _ => {}
        }
    }

    fn draw(&mut self, canvas: &mut Canvas) -> Result<(), Failed> {
        if let Content::Image(image) = &self.content {
            self.turn(canvas);
            return Flow::from(image.clone()).draw(canvas, 0.0, 0.0);
        }
        canvas.save();
        if !matches!(self.content, Content::Other(_)) {
            self.turn(canvas);
        }
        canvas.scale(self.scale, self.scale);
        match &mut self.content {
            Content::Tables(tables) => {
                let mut y = pyext::pysum(tables.iter().map(|table| table.1)) + 2.0 * (tables.len() as f64 - 1.0);
                for (table, height) in tables {
                    y -= *height;
                    canvas.save();
                    canvas.translate(0.0, y);
                    table.draw(canvas)?;
                    canvas.restore();
                    y -= 2.0;
                }
            }
            Content::Other(flow) => flow.draw(canvas, 0.0, 0.0)?,
            Content::Image(_) => {}
        }
        canvas.restore();
        Ok(())
    }
}

//! Tables that are made to fit into boxes: the port of `pdf/table_layout.py`.

use std::rc::Rc;

use blocks::block::Block;
use blocks::span::Span;
use soup::Soup;
use typeset::{Body, Content, ENDLESS, Flow, Table, Turned};

use super::boxes::{Fit, Item, Part, Rect, SMALL, bodies, column, free_area, middle};
use super::table::{self, Form, broken};
use super::{LOG, Place, Writer, has_picture, plain_text};
use crate::prepared::{Error, Result};

/// The size of letters in tables.
const USUAL: f64 = 8.5;
const LEAST: f64 = 6.0;
/// A small part of a share.
const TINY: f64 = 1e-8;

#[derive(Clone)]
pub struct Spatial {
    block: Rc<Source>,
    /// Whether it cannot be shown as a table.
    has_failed: bool,
}

struct Source {
    block: Block,
    soup: Soup,
    page: usize,
}

/// Tables with letters of one size, made smaller.
struct Trial {
    tables: Vec<(Table, f64)>,
    scale: f64,
    /// Their height, and the part of the width that they take.
    height: f64,
    share: f64,
}

fn height(tables: &[(Table, f64)]) -> f64 {
    pyext::pysum(tables.iter().map(|table| table.1)) + 2.0 * (tables.len() as f64 - 1.0)
}

impl Spatial {
    /// The table in a block, or what stands for it.
    pub fn new(writer: &mut Writer, block: &Block, page: usize) -> Result<Part> {
        let soup = Soup::parse(&block.plain());
        match table::check(&soup) {
            Ok(()) => {
                let block = Rc::new(Source { block: block.clone(), soup, page });
                Ok(Part::Table(Spatial { block, has_failed: false }))
            }
            Err(Error::Refused(why)) => {
                LOG.warning(&why);
                let (width, height) = (writer.width, writer.height);
                Ok(Part::Flow(fallback(writer, block, page, width, height)?))
            }
            Err(error) => Err(error),
        }
    }

    /// Makes it as large as a box allows, and gives the size of its letters.
    fn fit(&mut self, writer: &mut Writer, width: f64, height: f64) -> Result<(Flow, f64)> {
        let (width, height) = (width.max(SMALL), height.max(SMALL));
        let source = self.block.clone();
        let angle = writer.turn(source.block.index);
        if !self.has_failed {
            let is_lying = matches!(angle, 90 | 270);
            let (across, along) = if is_lying { (height, width) } else { (width, height) };
            if let Ok((trial, size)) = search(writer, &source, across, along) {
                let (width, height) = if is_lying { (trial.height, across) } else { (across, trial.height) };
                let scale = trial.scale;
                let mut flow =
                    Flow::from(Turned { content: Content::Tables(trial.tables), angle, scale, width, height });
                if flow.is_sound() {
                    return Ok((flow, size * scale));
                }
            }
            LOG.warning(&format!("cannot fit a table ({})", Place::of(source.page, &source.block).describe()));
            self.has_failed = true;
        }
        let mut flow = fallback(writer, &source.block, source.page, width, height)?;
        let (own_width, own_height) = flow.wrap(width, ENDLESS)?;
        let scale = (width / own_width.max(SMALL)).min(1.0).min(height / own_height.max(SMALL));
        let (width, height) = (own_width * scale, own_height * scale);
        Ok((Turned { content: Content::Other(Box::new(flow)), angle: 0, scale, width, height }.into(), USUAL))
    }
}

/// Tries smaller letters, and then all of it smaller, until it fits.
fn search(writer: &mut Writer, source: &Source, width: f64, height: f64) -> Result<(Trial, f64)> {
    let mut attempt = |size: f64, scale: f64| trial(writer, source, width, size, scale);
    let mut last = None;
    for size in (60..=85).rev().map(|size| f64::from(size) / 10.0) {
        let trial = attempt(size, 1.0)?;
        if trial.height <= height + SMALL && trial.share <= 1.0 + TINY {
            return Ok((trial, size));
        }
        last = Some(trial);
    }
    let last = last.ok_or_else(broken)?;
    let (mut high, mut low) = (1.0, f64::min(0.5, height / last.height).min(1.0 / last.share));
    let fits = |trial: &Trial| trial.height <= height && trial.share <= 1.0 + TINY;
    let mut best = attempt(LEAST, low)?;
    while !fits(&best) {
        low /= 2.0;
        best = attempt(LEAST, low)?;
    }
    for _ in 0..18 {
        let middle = (low + high) / 2.0;
        let trial = attempt(LEAST, middle)?;
        if fits(&trial) {
            (low, best) = (middle, trial);
        } else {
            high = middle;
        }
    }
    Ok((best, LEAST))
}

fn trial(writer: &mut Writer, source: &Source, width: f64, size: f64, scale: f64) -> Result<Trial> {
    let place = Place::of(source.page, &source.block);
    let flows = table::tables(writer, &source.soup, place, width / scale, Form::Fitted(size))?;
    let mut tables = Vec::new();
    let mut share = 0.0f64;
    for flow in flows {
        let Body::Table(mut table) = flow.body else { return Err(broken()) };
        let (own_width, own_height) = table.wrap(ENDLESS)?;
        if !(own_width + own_height).is_finite() || own_width <= 0.0 || own_height <= 0.0 {
            return Err(broken());
        }
        share = share.max(own_width * scale / width);
        tables.push((*table, own_height));
    }
    Ok(Trial { height: height(&tables) * scale, tables, scale, share })
}

/// What stands for a table: its picture or its text.
fn fallback(writer: &mut Writer, block: &Block, page: usize, width: f64, height: f64) -> Result<Flow> {
    let place = Place::of(page, block);
    if has_picture(block)
        && let Some(prepared) = writer.prepare(block, place)?
    {
        let angle = writer.turn(block.index);
        let (across, down) = (f64::from(prepared.width), f64::from(prepared.height));
        let own = width * if matches!(angle, 90 | 270) { across / down } else { down / across };
        let scale = (height / own.max(SMALL)).min(1.0);
        return Ok(Turned::image(prepared.data, width * scale, own * scale, angle).into());
    }
    let html = block.plain();
    if !pyext::strip(&html).is_empty() {
        let style = writer.styles.plain_table.clone();
        return Ok(writer.lines(&[Span::text(plain_text(&html))], &style, place, width).into());
    }
    Ok(writer.placeholder("table unavailable", place, Some(width), None))
}

/// Fits the tables in an item and what is around them into an area. Gives the
/// size of the smallest letters too.
fn fit_group(writer: &mut Writer, item: &mut Item, area: Rect) -> Result<(Fit, f64)> {
    let (width, height) = (area[2] - area[0], area[3] - area[1]);
    let count = item.parts.iter().filter(|part| matches!(part, Part::Table(_))).count();
    let mut scale = 1.0;
    let mut gaps = Vec::new();
    let mut fixed = 0.0;
    for _ in 0..80 {
        let mut after = 0.0f64;
        fixed = 0.0;
        gaps.clear();
        for (i, part) in item.parts.iter_mut().enumerate() {
            let (before, own, next) = match part {
                Part::Flow(flow) => {
                    let (width, height) = flow.wrap(width / scale, ENDLESS)?;
                    (flow.space_before(), (width, height), flow.space_after())
                }
                Part::Table(_) => (0.0, (0.0, 0.0), 0.0),
            };
            let gap = if i > 0 { after.max(before) } else { 0.0 };
            gaps.push((gap, own));
            fixed += own.1 + gap;
            after = next;
        }
        if fixed * scale < height * 0.75 {
            break;
        }
        scale *= 0.8;
    }
    let share = (height / scale - fixed).max(SMALL) / count as f64;
    let mut smallest = f64::INFINITY;
    let mut fit = Fit { scale: 1.0, width: 0.0, height: 0.0, flows: Vec::new() };
    let mut total = Vec::new();
    for (part, (gap, own)) in item.parts.iter_mut().zip(gaps) {
        let (flow, (width, height)) = match part {
            Part::Flow(flow) => (flow.clone(), own),
            Part::Table(table) => {
                let (mut flow, size) = table.fit(writer, width / scale, share)?;
                smallest = smallest.min(if table.has_failed { USUAL } else { size * scale });
                let own = flow.wrap(0.0, 0.0)?;
                (flow, own)
            }
        };
        fit.width = fit.width.max(width);
        total.push(height + gap);
        fit.flows.push((flow, height, gap));
    }
    fit.height = pyext::pysum(total);
    Ok((fit.scaled(scale), smallest))
}

/// Makes tables as large as their boxes allow, or larger if there is room
/// around them.
pub fn place_tables(writer: &mut Writer, page: usize, items: &mut [Item], size: (f64, f64)) -> Result<()> {
    let bodies = bodies(items);
    let shown = || items.iter().filter(|item| !item.block.kind.is_auxiliary()).map(|item| item.rect);
    let first = shown().map(|rect| rect[1]).reduce(f64::min).unwrap_or(0.0);
    let last = shown().map(|rect| rect[3]).reduce(f64::max).unwrap_or(0.0);
    for i in 0..items.len() {
        if !items[i].has_table() {
            continue;
        }
        let rect = items[i].rect;
        let mut area = rect;
        let (mut fit, quality) = fit_group(writer, &mut items[i], rect)?;
        if quality < USUAL - SMALL {
            let column = column(rect, &bodies);
            let (mut left, mut right) = (rect[0], rect[2]);
            if !column.is_empty() {
                left = left.min(middle(column.iter().map(|body| body.0[0])));
                right = right.max(middle(column.iter().map(|body| body.0[2])));
            }
            let free = free_area(items, i, size.1, left.max(0.0), right.min(size.0));
            if free.is_none() {
                LOG.warning(&format!("no room around a table on page {page}"));
            }
            let free = free.map(|area| [area[0], area[1].max(first), area[2], area[3].min(last)]);
            if let Some(free) = free.filter(|free| free[3] > free[1] && *free != rect) {
                let (trial, better) = fit_group(writer, &mut items[i], free)?;
                if better > quality + SMALL {
                    (area, fit) = (free, trial);
                }
            }
        }
        let top = rect[1].max(area[1]).min(area[3] - fit.height);
        items[i].drawn = Some([area[0], top, area[0] + fit.width, top + fit.height]);
        items[i].fit = Some(fit);
    }
    Ok(())
}

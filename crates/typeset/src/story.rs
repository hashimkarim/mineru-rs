//! Puts flows on pages, one page after the other.

use std::collections::VecDeque;

use crate::Failed;
use crate::canvas::Canvas;
use crate::flow::{Flow, Group, Next, Parts};
use crate::lines::TOLERANCE;
use crate::pdf::Info;

/// The size of pages and the empty edges around the text.
#[derive(Clone, Copy, Debug)]
pub struct Sheet {
    pub width: f64,
    pub height: f64,
    pub margin: f64,
    /// More room between the edge and the text.
    pub padding: f64,
}

/// How many pages without anything there may be.
const MAX_EMPTY: usize = 10;

struct Pages {
    canvas: Canvas,
    left: f64,
    bottom: f64,
    width: f64,
    top: f64,
    y: f64,
    at_top: bool,
    /// The room that the last flow wants below it.
    after: f64,
    is_open: bool,
    count: usize,
    empty: usize,
}

/// The file of flows on pages.
pub fn build(flows: Vec<Flow>, sheet: Sheet, info: &Info) -> Result<Vec<u8>, Failed> {
    let Sheet { width, height, margin, padding } = sheet;
    let frame = (width - 2.0 * margin, height - 2.0 * margin);
    let top = margin + frame.1 - padding;
    let mut pages = Pages {
        canvas: Canvas::new((width, height)),
        left: margin + padding,
        bottom: margin + padding,
        width: margin + frame.0 - margin - padding - padding,
        top,
        y: top,
        at_top: true,
        after: 0.0,
        is_open: false,
        count: 0,
        empty: 0,
    };
    let mut flows = VecDeque::from(flows);
    while !flows.is_empty() {
        pages.begin();
        gather(&mut flows);
        let Some(mut flow) = flows.pop_front() else { break };
        if pages.add(&mut flow)? {
            pages.count += 1;
            continue;
        }
        let parts = match pages.room(&flow) {
            Some(room) => flow.split(pages.width, room, pages.at_top)?,
            None => Parts::Nothing(flow),
        };
        match parts {
            Parts::Nothing(flow) if flow.is_postponed => return Err(Failed),
            Parts::Nothing(mut flow) => {
                flow.is_postponed = true;
                flows.push_front(flow);
                pages.end()?;
            }
            Parts::Whole(flow) => pages.start(vec![flow], &mut flows)?,
            Parts::Some(parts) | Parts::Apart(parts, Next::Here) => pages.start(parts, &mut flows)?,
            Parts::Apart(parts, next) => {
                if next == Next::Page {
                    pages.end()?;
                } else if let [flow] = &parts[..]
                    && flow.keeps_with_next()
                {
                    // Python tries this forever.
                    return Err(Failed);
                }
                put_back(parts, &mut flows);
            }
        }
    }
    if pages.is_open {
        pages.end()?;
    }
    pages.canvas.finish(info).ok_or(Failed)
}

fn put_back(parts: Vec<Flow>, flows: &mut VecDeque<Flow>) {
    parts.into_iter().rev().for_each(|flow| flows.push_front(flow));
}

/// Joins flows that must not end a page with the one after them.
fn gather(flows: &mut VecDeque<Flow>) {
    let mut count = flows.iter().take_while(|flow| flow.keeps_with_next()).count();
    if count == 0 {
        return;
    }
    count += usize::from(flows.get(count).is_some_and(|flow| !flow.is_run()));
    let mut run: Vec<Flow> = flows.drain(..count).collect();
    run[..count - 1].iter_mut().for_each(|flow| flow.is_free = true);
    flows.push_front(Group::run(run).into());
}

impl Pages {
    fn begin(&mut self) {
        if !std::mem::replace(&mut self.is_open, true) {
            (self.y, self.at_top, self.after, self.count) = (self.top, true, 0.0, 0);
        }
    }

    fn end(&mut self) -> Result<(), Failed> {
        self.empty = if self.count == 0 { self.empty + 1 } else { 0 };
        if self.empty >= MAX_EMPTY {
            return Err(Failed);
        }
        self.canvas.show_page();
        self.is_open = false;
        Ok(())
    }

    /// The room above a flow.
    fn gap(&self, flow: &Flow) -> f64 {
        if self.at_top { 0.0 } else { (flow.space_before() - self.after).max(0.0) }
    }

    /// The height that is left for a flow.
    fn room(&self, flow: &Flow) -> Option<f64> {
        Some(self.y - self.bottom - self.gap(flow)).filter(|room| *room > 0.0)
    }

    /// Draws a flow if it fits.
    fn add(&mut self, flow: &mut Flow) -> Result<bool, Failed> {
        let Some(room) = self.room(flow) else { return Ok(false) };
        let gap = self.gap(flow);
        let (_, height) = flow.wrap(self.width, room)?;
        let mut y = self.y - (height + gap);
        if y < self.bottom - TOLERANCE {
            return Ok(false);
        }
        flow.draw(&mut self.canvas, self.left, y)?;
        self.after = flow.space_after();
        y -= self.after;
        self.at_top &= y == self.y;
        self.y = y;
        Ok(true)
    }

    /// Draws the first of some flows and leaves the others for later.
    fn start(&mut self, parts: Vec<Flow>, flows: &mut VecDeque<Flow>) -> Result<(), Failed> {
        let mut parts = parts.into_iter();
        let mut first = parts.next().ok_or(Failed)?;
        if !self.add(&mut first)? {
            return Err(Failed);
        }
        self.count += 1;
        put_back(parts.collect(), flows);
        Ok(())
    }
}

/// Flows in a box on a page, each with its height and the room above it.
#[derive(Clone, Debug)]
pub struct Placed {
    /// The upper left corner, seen from the lower left one of the page.
    pub at: (f64, f64),
    pub scale: f64,
    pub flows: Vec<(Flow, f64, f64)>,
}

/// The file of pages with flows in boxes.
pub fn place(pages: Vec<((f64, f64), Vec<Placed>)>, info: &Info) -> Result<Vec<u8>, Failed> {
    let mut canvas = Canvas::new((595.2755905511812, 841.8897637795277));
    for (size, boxes) in pages {
        canvas.set_page_size(size);
        for Placed { at, scale, flows } in boxes {
            canvas.save();
            canvas.translate(at.0, at.1);
            canvas.scale(scale, scale);
            let mut y = 0.0;
            for (mut flow, height, gap) in flows {
                y -= gap + height;
                flow.draw(&mut canvas, 0.0, y)?;
            }
            canvas.restore();
        }
        canvas.show_page();
    }
    canvas.finish(info).ok_or(Failed)
}

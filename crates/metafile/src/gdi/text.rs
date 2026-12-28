//! Texts inside of drawings.

use std::rc::Rc;

use pyext::hypot;

use super::Player;
use super::objects::decode;
use crate::draw::{Across, Along, Command, Text};
use crate::fonts::{clean, length};
use crate::limits::MAX_POINTS_PER_RECORD;
use crate::read::Reader;
use crate::shape::{Clip, Mix, Point, Rect, Rule, rectangle};
use crate::{Error, Result, malformed};

/// What the rectangle of a text is for, and what its letters are.
const OPAQUE: u32 = 0x2;
const CLIPPED: u32 = 0x4;
const GLYPHS: u32 = 0x10;
const HAS_DY: u32 = 0x2000;

struct Source {
    text: String,
    at: Point,
    options: u32,
    bounds: Option<Rect>,
    /// How far each letter moves the next one.
    steps: Vec<Point>,
}

pub fn across(align: u32) -> Across {
    if align & 6 == 6 {
        Across::Center
    } else if align & 2 != 0 {
        Across::Right
    } else {
        Across::Left
    }
}

pub fn along(align: u32) -> Along {
    if align & 24 == 24 {
        Along::Baseline
    } else if align & 8 != 0 {
        Along::Bottom
    } else {
        Along::Top
    }
}

fn add(player: &mut Player, source: Source) -> Result<()> {
    let Source { mut text, at, options, bounds, steps } = source;
    if text.is_empty() {
        return Ok(());
    }
    if options & GLYPHS != 0 {
        player.drawing.skip();
        text = "□".repeat(text.chars().count());
    }
    let moves = player.state.text_align & 1 != 0;
    let from = if moves { player.state.position } else { at };
    let origin = player.map(from)?;
    let font = player.state.font.clone();
    let mut positions = Vec::new();
    let mut end = None;
    let whole = text;
    let text = clean(&whole);
    if !steps.is_empty() {
        let mut place = from;
        let mut steps = steps.into_iter();
        for c in whole.chars() {
            let mapped = player.map(place)?;
            if !crate::fonts::is_unsafe(c) {
                positions.push(mapped);
            }
            if let Some([x, y]) = steps.next() {
                place = [place[0] + x, place[1] + y];
            }
        }
        end = Some(player.map(place)?);
        if moves {
            player.state.position = place;
        }
    } else if moves {
        let length = length(&font, &text)?;
        let angle = (font.escapement / 10.0).to_radians();
        player.state.position = [from[0] + length * angle.cos(), from[1] - length * angle.sin()];
    }
    if text.is_empty() && !(bounds.is_some() && options & OPAQUE != 0) {
        return Ok(());
    }
    let [x, y] = player.map_vector([0.0, if font.height == 0.0 { -12.0 } else { font.height }])?;
    let height = hypot(x, y).max(1.0);
    let [x, y] = player.map_vector([1.0, 0.0])?;
    let rotation = y.atan2(x).to_degrees() + font.escapement / 10.0;
    let bounds = match bounds.filter(|_| options & (OPAQUE | CLIPPED) != 0) {
        Some(rect) => Rect::around(player.map_rect(rect)?),
        None => None,
    };
    let mut clips = Rc::clone(&player.state.clips);
    if let Some(rect) = bounds.filter(|_| options & CLIPPED != 0) {
        clips = player.with_clip(Clip { path: Rc::new(rectangle(rect)), mix: Mix::And, rule: Rule::EvenOdd })?;
    }
    let state = &player.state;
    let text = Text {
        text: text.into_owned(),
        origin,
        positions,
        font,
        height,
        rotation,
        across: across(state.text_align),
        along: along(state.text_align),
        color: state.text_color,
        background: state.background,
        is_opaque: options & OPAQUE != 0 || state.background_mode == 2,
        bounds,
        clips,
        end,
    };
    player.drawing.add(Command::Text(Box::new(text)))
}

pub fn emf(player: &mut Player, is_wide: bool, record: &Reader) -> Result<()> {
    let at = [record.i32(36)?.into(), record.i32(40)?.into()];
    let count = record.size(44)?;
    if count > MAX_POINTS_PER_RECORD {
        return Err(Error::Limit("a text is too long"));
    }
    let options = record.u32(52)?;
    let bounds = Rect::new(record.i32(56)?, record.i32(60)?, record.i32(64)?, record.i32(68)?);
    let steps_at = record.size(72)?;
    let raw = record.bytes(record.size(48)?, if is_wide { count * 2 } else { count })?;
    let text = if is_wide { codec::utf16_lossy(raw) } else { decode(raw, player.state.font.charset) };
    let mut steps = Vec::new();
    if steps_at != 0 {
        let numbers = if options & HAS_DY != 0 { 2 } else { 1 };
        let numbers_at = record.bytes(steps_at, count * numbers * 4)?;
        let values = numbers_at.as_chunks().0.iter().map(|bytes| f64::from(i32::from_le_bytes(*bytes)));
        let values: Vec<f64> = values.collect();
        steps = values.chunks(numbers).map(|step| [step[0], step.get(1).copied().unwrap_or(0.0)]).collect();
    }
    player.drawing.budget.points(count)?;
    add(player, Source { text, at, options, bounds: Some(bounds), steps })
}

pub fn wmf_plain(player: &mut Player, record: &Reader) -> Result<()> {
    let count = usize::from(record.u16(0)?);
    let raw = record.bytes(2, count)?;
    let after = 2 + count + count % 2;
    let at = [record.i16(after + 2)?.into(), record.i16(after)?.into()];
    player.drawing.budget.points(count)?;
    let text = decode(raw, player.state.font.charset);
    add(player, Source { text, at, options: 0, bounds: None, steps: Vec::new() })
}

pub fn wmf(player: &mut Player, record: &Reader) -> Result<()> {
    let at = [record.i16(2)?.into(), record.i16(0)?.into()];
    let count = usize::from(record.u16(4)?);
    let options = u32::from(record.u16(6)?);
    let (mut place, mut bounds) = (8, None);
    if options & (OPAQUE | CLIPPED) != 0 {
        bounds = Some(Rect::new(record.i16(8)?, record.i16(10)?, record.i16(12)?, record.i16(14)?));
        place = 16;
    }
    let raw = record.bytes(place, count)?;
    place += count + count % 2;
    let Ok(rest) = record.rest(place) else {
        return malformed("a text is not followed by a whole word");
    };
    let mut steps = Vec::new();
    if rest >= count * 2 {
        let values = record.bytes(place, count * 2)?.as_chunks().0.iter();
        steps = values.map(|bytes| [f64::from(i16::from_le_bytes(*bytes)), 0.0]).collect();
    }
    player.drawing.budget.points(count)?;
    let text = decode(raw, player.state.font.charset);
    add(player, Source { text, at, options, bounds, steps })
}

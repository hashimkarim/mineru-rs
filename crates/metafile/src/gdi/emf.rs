//! The records of EMF files.

use super::objects::{brush, emf_font, pen};
use super::picture::Kind;
use super::{Object, Player, picture, text};
use crate::limits::{MAX_OBJECTS, MAX_PICTURE_BYTES, MAX_POINTS_PER_RECORD};
use crate::read::Reader;
use crate::shape::{
    Brush, Builder, Color, Ends, Fill, Matrix, Point, Rect, arc, close_all, ellipse, rectangle, round_rectangle,
    transform,
};
use crate::{Error, Result, malformed};

fn point(record: &Reader, at: usize) -> Result<Point> {
    Ok([record.i32(at)?.into(), record.i32(at + 4)?.into()])
}

fn rect(record: &Reader, at: usize) -> Result<Rect> {
    let ([left, top], [right, bottom]) = (point(record, at)?, point(record, at + 8)?);
    Ok(Rect { left, top, right, bottom })
}

fn matrix(record: &Reader, at: usize) -> Result<Matrix> {
    let mut out = [0.0; 6];
    for (i, v) in out.iter_mut().enumerate() {
        *v = record.f32(at + i * 4)?;
    }
    super::check(out).map(Matrix::new)
}

fn points(record: &Reader, count: usize, at: usize, is_short: bool) -> Result<Vec<Point>> {
    if count > MAX_POINTS_PER_RECORD {
        return malformed("a line has too many points");
    }
    let bytes = record.bytes(at, count * if is_short { 4 } else { 8 })?;
    let numbers: Vec<f64> = if is_short {
        bytes.as_chunks().0.iter().map(|v| i16::from_le_bytes(*v).into()).collect()
    } else {
        bytes.as_chunks().0.iter().map(|v| i32::from_le_bytes(*v).into()).collect()
    };
    Ok(numbers.as_chunks().0.to_vec())
}

/// Lines, polygons and curves, with points of 32 or 16 bits.
fn poly(player: &mut Player, kind: u32, record: &Reader) -> Result<()> {
    let is_short = kind >= 85;
    let kind = if is_short { kind - 83 } else { kind };
    let count = record.size(24)?;
    if kind < 7 {
        player.drawing.budget.points(count)?;
        let points = points(record, count, 28, is_short)?;
        return match kind {
            2 => player.curves(&points),
            3 | 4 => player.poly(&points, &[count], kind == 3),
            5 => player.curves_to(&points),
            _ => player.lines_to(&points),
        };
    }
    let all = record.size(28)?;
    if count > MAX_POINTS_PER_RECORD {
        return malformed("too many lines");
    }
    let counts = record.bytes(32, count * 4)?.as_chunks().0.iter();
    let counts: Vec<usize> = counts.map(|bytes| u32::from_le_bytes(*bytes) as usize).collect();
    if counts.iter().sum::<usize>() != all {
        return malformed("the points are not as many as those of all lines");
    }
    player.drawing.budget.points(all)?;
    player.poly(&points(record, all, 32 + count * 4, is_short)?, &counts, kind == 8)
}

/// A clipping region of rectangles.
fn region(player: &mut Player, record: &Reader) -> Result<()> {
    let (size, mode) = (record.size(8)?, record.u32(12)?);
    if size == 0 {
        if mode == 5 {
            player.state.clips = super::Clips::default();
        } else {
            player.drawing.skip();
        }
        return Ok(());
    }
    if size < 32 {
        return malformed("a region is too short");
    }
    let region = record.part(16, size)?;
    let (head, count) = (region.size(0)?, region.size(8)?);
    if head < 32 || region.u32(4)? != 1 || count > MAX_POINTS_PER_RECORD {
        return malformed("a region is wrong");
    }
    region.part(head, region.size(12)?)?;
    region.part(head, count * 16)?;
    player.drawing.budget.points(count * 4)?;
    let mut builder = Builder::default();
    for i in 0..count {
        let matrix = player.matrix()?;
        builder.extend(&transform(&rectangle(rect(&region, head + i * 16)?), &matrix));
    }
    let path = builder.build();
    if path.is_empty() { Ok(()) } else { player.clip(path, mode) }
}

/// Keeps an object under the number that the record gives it.
fn keep(player: &mut Player, record: &Reader, object: Object) -> Result<()> {
    let number = record.u32(8)?;
    if number == 0 || number as usize > MAX_OBJECTS {
        return Err(Error::Limit("the number of an object is too large"));
    }
    player.named.insert(number, object);
    Ok(())
}

fn extended_pen(record: &Reader) -> Result<Object> {
    let mut pen = pen(record.u32(28)?, record.u32(32)?.into(), record.u32(40)?, true);
    let count = record.size(48)?;
    if count > 0 && count <= record.rest(52)? / 4 {
        pen.dashes = (0..count).map(|i| Ok(f64::from(record.u32(52 + i * 4)?).max(1.0))).collect::<Result<_>>()?;
    }
    Ok(Object::Pen(pen))
}

/// A brush that repeats a picture. Only its first look is kept: white.
fn picture_brush(record: &Reader) -> Result<Object> {
    let (header, bits) = (record.size(20)?, record.size(28)?);
    if header + bits <= MAX_PICTURE_BYTES {
        record.part(record.size(16)?, header)?;
        record.part(record.size(24)?, bits)?;
    }
    Ok(Object::Brush(Brush { fill: Fill::Pattern, color: Color::WHITE, hatch: 0 }))
}

/// A part of a circle around a point.
fn circle_arc(player: &mut Player, record: &Reader) -> Result<()> {
    let [x, y] = point(record, 8)?;
    let radius = f64::from(record.u32(16)?);
    let (start, sweep) = (record.f32(20)?, record.f32(24)?);
    if !start.is_finite() || !sweep.is_finite() {
        return malformed("an angle is not a number");
    }
    let at = |angle: f64| [x + radius * angle.to_radians().cos(), y - radius * angle.to_radians().sin()];
    let rect = Rect { left: x - radius, top: y - radius, right: x + radius, bottom: y + radius };
    player.arc_to(&arc(rect, at(start), at(start + sweep), sweep >= 0.0, Ends::Open))
}

/// Reads one record. `data` begins with its header.
pub fn play(player: &mut Player, kind: u32, data: &Reader) -> Result<()> {
    match kind {
        // The first and the last record, comments, and what changes nothing
        // that is shown.
        1 | 14 | 70 => {}
        16 | 23 | 48..=52 | 98..=101 | 104 | 107 | 109..=113 | 115 | 117 | 119 => {}
        2..=8 | 85..=91 => poly(player, kind, data)?,
        9 => player.state.window_extent = point(data, 8)?,
        10 => player.state.window_origin = point(data, 8)?,
        11 => player.state.viewport_extent = point(data, 8)?,
        12 => player.state.viewport_origin = point(data, 8)?,
        // Where patterns begin, which are never shown.
        13 => drop(point(data, 8)?),
        15 => player.pixel(point(data, 8)?, Color::from_gdi(data.u32(16)?))?,
        17 => player.state.map_mode = data.i32(8)?,
        18 => player.state.background_mode = data.u32(8)?,
        19 => player.state.fill_mode = data.u32(8)?,
        20 => player.set_rop2(data.u32(8)?),
        21 => player.state.stretch_mode = data.u32(8)?,
        22 => player.state.text_align = data.u32(8)?,
        24 => player.state.text_color = Color::from_gdi(data.u32(8)?),
        25 => player.state.background = Color::from_gdi(data.u32(8)?),
        26 => {
            let [x, y] = player.map_vector(point(data, 8)?)?;
            player.state.clips = crate::shape::moved(&player.state.clips, x, y);
        }
        27 => player.move_to(point(data, 8)?)?,
        28 => player.state.clips = super::Clips::default(),
        29 => player.clip_rect(rect(data, 8)?, 4)?,
        30 => player.clip_rect(rect(data, 8)?, 1)?,
        31 | 32 => player.scale(kind == 32, [data.i32(8)?, data.i32(12)?, data.i32(16)?, data.i32(20)?]),
        33 => player.save()?,
        34 => player.restore(data.i32(8)?),
        35 => player.state.world = matrix(data, 8)?,
        36 => {
            let (new, old) = (matrix(data, 8)?, player.state.world);
            match data.u32(32)? {
                1 => player.state.world = Matrix::IDENTITY,
                2 => player.state.world = old.then(&new),
                3 => player.state.world = new.then(&old),
                4 => player.state.world = new,
                _ => player.drawing.skip(),
            }
        }
        37 => player.select_named(data.u32(8)?),
        38 => {
            let pen = pen(data.u32(12)?, data.i32(16)?.into(), data.u32(24)?, false);
            keep(player, data, Object::Pen(pen))?;
        }
        39 => keep(player, data, Object::Brush(brush(data.u32(12)?, data.u32(16)?, data.u32(20)?)))?,
        40 => {
            player.named.remove(&data.u32(8)?);
        }
        82 => keep(player, data, Object::Font(emf_font(data)?))?,
        94 => {
            keep(player, data, picture_brush(data)?)?;
            player.drawing.skip();
        }
        95 => keep(player, data, extended_pen(data)?)?,
        120 => player.state.brush.color = Color::from_gdi(data.u32(8)?),
        121 => player.state.pen.color = Color::from_gdi(data.u32(8)?),
        41 => circle_arc(player, data)?,
        42 => player.emit_logical(&ellipse(rect(data, 8)?), true, true)?,
        43 => player.emit_logical(&rectangle(rect(data, 8)?), true, true)?,
        44 => {
            let [x, y] = point(data, 24)?;
            player.emit_logical(&round_rectangle(rect(data, 8)?, x.abs() / 2.0, y.abs() / 2.0), true, true)?;
        }
        45 | 46 | 47 | 55 => {
            let ends = match kind {
                46 => Ends::Chord,
                47 => Ends::Pie,
                _ => Ends::Open,
            };
            let is_backward = player.state.arc_direction == 1;
            let path = arc(rect(data, 8)?, point(data, 24)?, point(data, 32)?, is_backward, ends);
            if kind == 55 {
                player.arc_to(&path)?;
            } else {
                player.emit_logical(&path, true, ends != Ends::Open)?;
            }
        }
        54 => player.lines_to(&[point(data, 8)?])?,
        57 => player.state.arc_direction = data.u32(8)?,
        58 => {
            let limit = data.f32(8)?;
            if limit.is_finite() && limit > 0.0 {
                player.state.miter_limit = limit;
            } else {
                player.drawing.skip();
            }
        }
        59 => player.begin_path(),
        60 => player.end_path(),
        61 => player.close_figure(),
        62 | 64 => {
            let path = player.take_path();
            player.emit(path, kind == 64, kind == 62)?;
        }
        63 => {
            let path = player.take_path();
            player.emit(close_all(&path), true, true)?;
        }
        67 => {
            let path = player.take_path();
            if !path.is_empty() {
                player.clip(path, data.u32(8)?)?;
            }
        }
        68 => player.bracket = super::Bracket::None,
        75 => region(player, data)?,
        76 => picture::emf(player, &Kind::BitBlt, data)?,
        77 => picture::emf(player, &Kind::StretchBlt, data)?,
        80 => picture::emf(player, &Kind::ToDevice, data)?,
        81 => picture::emf(player, &Kind::StretchDib, data)?,
        114 => picture::emf(player, &Kind::AlphaBlend, data)?,
        83 | 84 => text::emf(player, kind == 84, data)?,
        _ => player.drawing.skip(),
    }
    Ok(())
}

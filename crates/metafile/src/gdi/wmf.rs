//! The records of WMF files. Most of their numbers have 16 bits, and those of
//! a record are in reverse order.

use super::objects::{brush, pen, wmf_font};
use super::{Object, Player, picture, text};
use crate::limits::MAX_POINTS_PER_RECORD;
use crate::read::Reader;
use crate::shape::{Color, Ends, Point, Rect, arc, ellipse, rectangle, round_rectangle};
use crate::{Result, malformed};

/// X and y at `at`, which are in reverse order.
fn point(record: &Reader, at: usize) -> Result<Point> {
    Ok([record.i16(at + 2)?.into(), record.i16(at)?.into()])
}

/// The four numbers of a rectangle that begin at `at`, the last one first.
fn rect(record: &Reader, at: usize) -> Result<Rect> {
    let ([right, bottom], [left, top]) = (point(record, at)?, point(record, at + 4)?);
    Ok(Rect { left, top, right, bottom })
}

fn points(record: &Reader, count: usize, at: usize) -> Result<Vec<Point>> {
    if count > MAX_POINTS_PER_RECORD {
        return malformed("a line has too many points");
    }
    let pairs = record.bytes(at, count * 4)?.as_chunks::<4>().0.iter();
    Ok(pairs.map(|[a, b, c, d]| [i16::from_le_bytes([*a, *b]).into(), i16::from_le_bytes([*c, *d]).into()]).collect())
}

/// Reads one record. `data` begins after its kind.
pub fn play(player: &mut Player, kind: u32, data: &Reader) -> Result<()> {
    match kind {
        // The end, and what changes nothing that is shown.
        0 | 0x108 | 0x20a | 0x231 | 0x626 | 0x234 | 0x35 | 0x436 | 0x37 | 0x139 => {}
        0x1e => player.save()?,
        0x127 => player.restore(data.i16(0)?.into()),
        0x102 => player.state.background_mode = data.u16(0)?.into(),
        0x103 => player.state.map_mode = data.i16(0)?.into(),
        0x104 => player.set_rop2(data.u16(0)?.into()),
        0x106 => player.state.fill_mode = data.u16(0)?.into(),
        0x107 => player.state.stretch_mode = data.u16(0)?.into(),
        0x12e => player.state.text_align = data.u16(0)?.into(),
        0x201 => player.state.background = Color::from_gdi(data.u32(0)?),
        0x209 => player.state.text_color = Color::from_gdi(data.u32(0)?),
        0x20b => player.state.window_origin = point(data, 0)?,
        0x20c => player.state.window_extent = point(data, 0)?,
        0x20d => player.state.viewport_origin = point(data, 0)?,
        0x20e => player.state.viewport_extent = point(data, 0)?,
        0x20f | 0x211 => {
            let [x, y] = point(data, 0)?;
            let state = &mut player.state;
            let origin = if kind == 0x20f { &mut state.window_origin } else { &mut state.viewport_origin };
            *origin = [origin[0] + x, origin[1] + y];
        }
        0x410 | 0x412 => {
            let [y, y_by, x, x_by] = [data.i16(0)?, data.i16(2)?, data.i16(4)?, data.i16(6)?];
            player.scale(kind == 0x410, [x, x_by, y, y_by].map(i32::from));
        }
        0x12d => player.select_placed(data.u16(0)?),
        0x1f0 => player.remove(data.u16(0)?.into()),
        0x2fa => player.place(Object::Pen(pen(data.u16(0)?.into(), data.i16(2)?.into(), data.u32(6)?, false)))?,
        0x2fb => player.place(Object::Font(wmf_font(data)?))?,
        0x2fc => player.place(Object::Brush(brush(data.u16(0)?.into(), data.u32(2)?, data.u16(6)?.into())))?,
        0x214 => player.move_to(point(data, 0)?)?,
        0x213 => player.lines_to(&[point(data, 0)?])?,
        0x324 | 0x325 => {
            let count = usize::from(data.u16(0)?);
            player.drawing.budget.points(count)?;
            player.poly(&points(data, count, 2)?, &[count], kind == 0x324)?;
        }
        0x538 => {
            let count = usize::from(data.u16(0)?);
            let counts = data.bytes(2, count * 2)?.as_chunks().0.iter();
            let counts: Vec<usize> = counts.map(|bytes| u16::from_le_bytes(*bytes).into()).collect();
            let all = counts.iter().sum();
            player.drawing.budget.points(all)?;
            player.poly(&points(data, all, 2 + count * 2)?, &counts, true)?;
        }
        0x418 => player.emit_logical(&ellipse(rect(data, 0)?), true, true)?,
        0x41b => player.emit_logical(&rectangle(rect(data, 0)?), true, true)?,
        0x61c => {
            let [x, y] = point(data, 0)?;
            let path = round_rectangle(rect(data, 4)?, x.abs() / 2.0, y.abs() / 2.0);
            player.emit_logical(&path, true, true)?;
        }
        0x817 | 0x81a | 0x830 => {
            let ends = match kind {
                0x817 => Ends::Open,
                0x81a => Ends::Pie,
                _ => Ends::Chord,
            };
            let path = arc(rect(data, 8)?, point(data, 4)?, point(data, 0)?, false, ends);
            player.emit_logical(&path, true, ends != Ends::Open)?;
        }
        0x41f => player.pixel(point(data, 4)?, Color::from_gdi(data.u32(0)?))?,
        0x415 => player.clip_rect(rect(data, 0)?, 4)?,
        0x416 => player.clip_rect(rect(data, 0)?, 1)?,
        0x521 => text::wmf_plain(player, data)?,
        0xa32 => text::wmf(player, data)?,
        0xf43 => picture::wmf(player, data)?,
        _ => player.drawing.skip(),
    }
    Ok(())
}

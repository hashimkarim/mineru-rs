//! Version 3 of the formulas of the equation editor.

use crate::mtef::{Character, Fail, Form, Node, Reader, Result, Sign, check, wrong};

const IS_EMPTY: u8 = 0x10;
const HAS_RULER: u8 = 0x20;
const HAS_MARKS: u8 = 0x20;
const HAS_SPACING: u8 = 0x40;
const IS_MOVED: u8 = 0x80;

/// The objects of a formula.
pub fn parse(data: &[u8]) -> Result<Vec<Node>> {
    check(data.len() >= 5)?;
    list(&mut Reader::new(data, 5))
}

fn skip_ruler(r: &mut Reader) -> Result<()> {
    let count = r.u8()? as usize;
    r.bytes(count * 3).map(|_| ())
}

/// Skips records about how things look. Whether it was one.
fn skip_look(r: &mut Reader, kind: u8) -> Result<bool> {
    match kind {
        7 => skip_ruler(r)?,
        8 => {
            r.bytes(2)?;
            while r.u8()? != 0 {}
        }
        9 => {
            let count = match r.u8()? {
                100 => 3,
                101 => 2,
                _ => 1,
            };
            r.bytes(count)?;
        }
        10..=14 => {}
        _ => return Ok(false),
    }
    Ok(true)
}

fn own_ruler(r: &mut Reader, flags: u8) -> Result<()> {
    if flags & HAS_RULER != 0 {
        check(r.u8()? & 0x0f == 7)?;
        skip_ruler(r)?;
    }
    Ok(())
}

fn line(r: &mut Reader, flags: u8) -> Result<Node> {
    if flags & IS_EMPTY != 0 {
        return Ok(Node::Sequence(Vec::new()));
    }
    if flags & IS_MOVED != 0 {
        r.skip_nudge()?;
    }
    if flags & HAS_SPACING != 0 {
        r.u8()?;
    }
    own_ruler(r, flags)?;
    r.inside(list).map(Node::Sequence)
}

fn marks(r: &mut Reader) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    loop {
        let tag = r.record()?;
        match tag & 0x0f {
            0 => return Ok(out),
            6 => {}
            _ => return wrong(),
        }
        if tag & IS_MOVED != 0 {
            r.skip_nudge()?;
        }
        out.push(r.u8()?);
    }
}

fn matrix(r: &mut Reader) -> Result<Node> {
    r.bytes(3)?;
    let (rows, columns) = (r.u8()? as usize, r.u8()? as usize);
    check(rows > 0 && columns > 0 && rows * columns <= 4096)?;
    for lines in [rows + 1, columns + 1] {
        r.bytes((2 * lines).div_ceil(8))?;
    }
    let cells = r.inside(|r| {
        let mut cells = Vec::new();
        while cells.len() < rows * columns {
            let tag = r.record()?;
            let kind = tag & 0x0f;
            if kind != 0 && !skip_look(r, kind)? {
                cells.push(record(r, kind, tag & 0xf0)?);
            }
        }
        Ok(cells)
    })?;
    if r.peek().is_some_and(|tag| tag & 0x0f == 0) {
        r.record()?;
    }
    Ok(Node::Matrix(columns, cells))
}

fn record(r: &mut Reader, kind: u8, flags: u8) -> Result<Node> {
    if kind == 1 {
        return line(r, flags);
    }
    if (2..=6).contains(&kind) && flags & IS_MOVED != 0 {
        r.skip_nudge()?;
    }
    Ok(match kind {
        2 => {
            // The typeface changes nothing here.
            r.u8()?;
            let sign = Sign::Code(r.u16()?.into());
            let marks = if flags & HAS_MARKS != 0 { marks(r)? } else { Vec::new() };
            Node::Character(Character { sign, marks, style: 0, typeface: 0, starts_function: false })
        }
        3 => {
            let (number, variation) = (r.u8()?, r.u8()?);
            r.u8()?;
            Node::Object(Form::Old(number, variation), r.inside(list)?)
        }
        4 => {
            r.bytes(2)?;
            own_ruler(r, flags)?;
            Node::Pile(r.inside(list)?)
        }
        5 => matrix(r)?,
        6 => {
            r.u8()?;
            Node::Nothing
        }
        _ => return Err(Fail::Wrong),
    })
}

fn list(r: &mut Reader) -> Result<Vec<Node>> {
    let mut out = Vec::new();
    loop {
        let tag = r.record()?;
        let kind = tag & 0x0f;
        if kind == 0 {
            return Ok(out);
        }
        if !skip_look(r, kind)? {
            out.push(record(r, kind, tag & 0xf0)?);
        }
    }
}

//! Version 5 of the formulas of MathType.

use crate::data::{EXTRA_FONT, PRIVATE, SYMBOL_FONT};
use crate::lookup;
use crate::mtef::{Character, Fail, Form, Node, Reader, Result, Sign, check, wrong};

const IS_MOVED: u8 = 0x08;

/// A font and whether it is bold (1) or italic (2).
#[derive(Clone, Copy)]
struct Style {
    font: usize,
    look: u8,
}

struct Formula<'a> {
    r: Reader<'a>,
    encodings: Vec<String>,
    /// The number of the encoding of each font, counted from 1.
    fonts: Vec<usize>,
    /// Counted from 1.
    styles: Vec<Style>,
    /// The styles of the usual typefaces, counted from 1.
    typefaces: Vec<Option<Style>>,
    colors: usize,
}

/// The objects of a formula.
pub fn parse(data: &[u8]) -> Result<Vec<Node>> {
    check(data.len() >= 7 && data[1] <= 1 && data[2] <= 1 && data[3] >= 4)?;
    let mut r = Reader::new(data, 5);
    check(!r.text()?.is_empty())?;
    check(r.u8()? <= 1)?;
    let encodings = ["MTCode", "Unknown", "Symbol", "MTExtra"].map(String::from).to_vec();
    let mut formula = Formula { r, encodings, fonts: Vec::new(), styles: Vec::new(), typefaces: Vec::new(), colors: 0 };
    let nodes = formula.list()?;
    check(formula.r.is_at_end())?;
    Ok(nodes)
}

/// A character by its number in MathType.
fn mathtype_sign(code: u32) -> Result<Sign> {
    let letter = |command: &str, first: u8, from: u32| {
        Ok(Sign::Latex(format!("\\{command}{{{}}}", (first + (code - from) as u8) as char)))
    };
    match code {
        0..0x20 | 0xd800..=0xdfff => wrong(),
        0xf000..=0xf019 => letter("mathfrak", b'A', 0xf000),
        0xf01a..=0xf033 => letter("mathfrak", b'a', 0xf01a),
        0xf080..=0xf099 => letter("mathbb", b'A', 0xf080),
        0xf100..=0xf119 => letter("mathcal", b'A', 0xf100),
        0xe000..=0xf8ff => lookup(&PRIVATE, code).map(|text| Sign::Latex(text.into())).ok_or(Fail::Wrong),
        _ => Ok(Sign::Code(code)),
    }
}

/// A character by its place in a font.
fn font_sign(encoding: &str, place: u32) -> Result<Sign> {
    let code = match pyext::casefold(pyext::strip(encoding)).as_str() {
        "mtcode" => return mathtype_sign(place),
        "symbol" => lookup(&SYMBOL_FONT, place),
        "mtextra" => lookup(&EXTRA_FONT, place),
        "winallbasiccodepages" | "windowsansi" | "windows-1252" | "cp1252" | "unicode" => {
            if place > 0xff {
                return mathtype_sign(place);
            }
            let byte = [place as u8];
            let (text, _) = encoding_rs::WINDOWS_1252.decode_without_bom_handling(&byte);
            // Python has no character for five of the places.
            text.chars().next().map(|c| c as u32).filter(|_| ![0x81, 0x8d, 0x8f, 0x90, 0x9d].contains(&place))
        }
        _ => None,
    };
    code.map(Sign::Code).ok_or(Fail::Wrong)
}

impl Formula<'_> {
    /// A small number, or a larger one after 255.
    fn number(&mut self) -> Result<usize> {
        Ok(match self.r.u8()? {
            255 => self.r.u16()?.into(),
            small => small.into(),
        })
    }

    /// Reads options and where the object was moved. Others than the
    /// `allowed` options are wrong.
    fn options(&mut self, allowed: u8) -> Result<u8> {
        let options = self.r.u8()?;
        check(options & !(allowed | IS_MOVED) == 0)?;
        if options & IS_MOVED != 0 {
            self.r.skip_nudge()?;
        }
        Ok(options)
    }

    fn skip_ruler(&mut self) -> Result<()> {
        for _ in 0..self.r.u8()? {
            check(self.r.u8()? <= 4)?;
            self.r.u16()?;
        }
        Ok(())
    }

    fn own_ruler(&mut self) -> Result<()> {
        check(self.r.record()? == 7)?;
        self.skip_ruler()
    }

    fn skip_size(&mut self) -> Result<()> {
        match self.r.u8()? {
            100 => {
                check(self.r.u8()? <= 7)?;
                self.r.u16().map(|_| ())
            }
            101 => self.r.u16().map(|_| ()),
            size => {
                check(size <= 7)?;
                self.r.u8().map(|_| ())
            }
        }
    }

    /// Skips lengths, written in half bytes.
    fn skip_lengths(&mut self) -> Result<()> {
        let count = self.r.u8()?;
        let mut low = None;
        let mut next = |r: &mut Reader| match low.take() {
            Some(half) => Ok(half),
            None => r.u8().map(|byte| {
                low = Some(byte & 0x0f);
                byte >> 4
            }),
        };
        for _ in 0..count {
            check(next(&mut self.r)? <= 4)?;
            loop {
                match next(&mut self.r)? {
                    0x0f => break,
                    digit => check(digit <= 0x0b)?,
                }
            }
        }
        check(low.is_none_or(|half| half == 0))
    }

    fn style(&mut self, font: usize) -> Result<Style> {
        let look = self.r.u8()?;
        check(look <= 3 && (1..=self.fonts.len()).contains(&font))?;
        Ok(Style { font, look })
    }

    /// Reads a record that shows nothing itself.
    fn setting(&mut self, kind: u8) -> Result<()> {
        match kind {
            7 => self.skip_ruler()?,
            8 => {
                let font = self.number()?;
                let style = self.style(font)?;
                self.styles.push(style);
            }
            9 => self.skip_size()?,
            10..=14 => {}
            15 => {
                let color = self.number()?;
                check((1..=self.colors).contains(&color))?;
            }
            16 => {
                let options = self.r.u8()?;
                check(options <= 7)?;
                for _ in 0..if options & 1 != 0 { 4 } else { 3 } {
                    check(self.r.u16()? <= 1000)?;
                }
                if options & 4 != 0 {
                    self.r.text()?;
                }
                self.colors += 1;
            }
            17 => {
                let encoding = self.number()?;
                check((1..=self.encodings.len()).contains(&encoding))?;
                check(!self.r.text()?.is_empty())?;
                self.fonts.push(encoding);
            }
            18 => {
                check(self.r.u8()? == 0)?;
                self.skip_lengths()?;
                self.skip_lengths()?;
                let mut typefaces = Vec::new();
                for _ in 0..self.r.u8()? {
                    let font = self.number()?;
                    typefaces.push(if font == 0 { None } else { Some(self.style(font)?) });
                }
                self.typefaces = typefaces;
            }
            19 => {
                let name = self.r.text()?;
                check(!name.is_empty())?;
                self.encodings.push(name);
            }
            100.. => {
                let size = self.number()?;
                self.r.bytes(size)?;
            }
            _ => return wrong(),
        }
        Ok(())
    }

    fn marks(&mut self) -> Result<Vec<u8>> {
        let mut out = Vec::new();
        loop {
            match self.r.record()? {
                0 => return Ok(out),
                6 => {}
                _ => return wrong(),
            }
            self.options(0)?;
            let mark = self.r.u8()?;
            check((2..=37).contains(&mark))?;
            out.push(mark);
        }
    }

    fn character(&mut self) -> Result<Node> {
        const HAS_MARKS: u8 = 0x01;
        const STARTS_FUNCTION: u8 = 0x02;
        const HAS_SMALL_PLACE: u8 = 0x04;
        const HAS_LARGE_PLACE: u8 = 0x10;
        const HAS_NO_CODE: u8 = 0x20;
        let both = HAS_SMALL_PLACE | HAS_LARGE_PLACE;
        let options = self.options(HAS_MARKS | STARTS_FUNCTION | HAS_NO_CODE | both)?;
        check(options & both != both)?;
        let typeface = match self.r.u8()? {
            255 => i32::from(self.r.u16()?) - 0x8000,
            small => i32::from(small) - 0x80,
        };
        let style = if typeface < 0 {
            Some(*self.styles.get((-typeface - 1) as usize).ok_or(Fail::Wrong)?)
        } else {
            check(matches!(typeface, 1..=12 | 22..=24))?;
            self.typefaces.get(typeface as usize - 1).copied().flatten()
        };
        let code = if options & HAS_NO_CODE == 0 { Some(self.r.u16()?) } else { None };
        let place = match options & both {
            HAS_SMALL_PLACE => Some(self.r.u8()?.into()),
            HAS_LARGE_PLACE => Some(self.r.u16()?),
            _ => None,
        };
        let sign = match (code, place) {
            (Some(code), _) => mathtype_sign(code.into())?,
            (None, Some(place)) => {
                let encoding = match style {
                    Some(style) => &self.encodings[self.fonts[style.font - 1] - 1],
                    None if (4..=6).contains(&typeface) => "Symbol",
                    None if typeface == 11 => "MTExtra",
                    None => "WinAllBasicCodePages",
                };
                font_sign(encoding, place.into())?
            }
            (None, None) => return wrong(),
        };
        let marks = if options & HAS_MARKS != 0 { self.marks()? } else { Vec::new() };
        let look = style.map_or(0, |style| style.look);
        let starts_function = options & STARTS_FUNCTION != 0;
        Ok(Node::Character(Character { sign, marks, style: look, typeface, starts_function }))
    }

    /// Reads the objects inside another one.
    fn inner(&mut self) -> Result<Vec<Node>> {
        self.r.enter()?;
        let out = self.list();
        self.r.leave();
        out
    }

    fn line(&mut self) -> Result<Node> {
        let options = self.options(0x07)?;
        if options & 0x04 != 0 {
            self.r.u16()?;
        }
        if options & 0x02 != 0 {
            self.own_ruler()?;
        }
        Ok(Node::Sequence(if options & 0x01 != 0 { Vec::new() } else { self.inner()? }))
    }

    fn pile(&mut self) -> Result<Node> {
        let options = self.options(0x02)?;
        check((1..=5).contains(&self.r.u8()?))?;
        check(self.r.u8()? <= 4)?;
        if options & 0x02 != 0 {
            self.own_ruler()?;
        }
        let rows = self.inner()?;
        check(rows.iter().all(|row| matches!(row, Node::Sequence(_))))?;
        Ok(Node::Pile(rows))
    }

    fn matrix(&mut self) -> Result<Node> {
        self.options(0)?;
        let places = self.r.bytes(3)?;
        check(places[0] <= 4 && (1..=5).contains(&places[1]) && places[2] <= 4)?;
        let (rows, columns) = (self.r.u8()? as usize, self.r.u8()? as usize);
        check(rows > 0 && columns > 0 && rows * columns <= 4096)?;
        for lines in [rows + 1, columns + 1] {
            self.r.bytes((2 * lines).div_ceil(8))?;
        }
        let cells = self.inner()?;
        check(cells.len() == rows * columns && cells.iter().all(|cell| matches!(cell, Node::Sequence(_))))?;
        Ok(Node::Matrix(columns, cells))
    }

    fn template(&mut self) -> Result<Node> {
        self.options(0)?;
        let number = self.r.u8()?;
        let mut variation = u16::from(self.r.u8()?);
        if variation & 0x80 != 0 {
            variation = variation & 0x7f | u16::from(self.r.u8()?) << 8;
        }
        let options = self.r.u8()?;
        let parts = self.inner()?;
        template(number, variation, options, parts)
    }

    fn list(&mut self) -> Result<Vec<Node>> {
        let mut out = Vec::new();
        loop {
            match self.r.record()? {
                0 => return Ok(join(out)),
                1 => out.push(self.line()?),
                2 => out.push(self.character()?),
                3 => out.push(self.template()?),
                4 => out.push(self.pile()?),
                5 => out.push(self.matrix()?),
                kind => self.setting(kind)?,
            }
        }
    }
}

/// Joins letters to words of text and names of functions.
fn join(nodes: Vec<Node>) -> Vec<Node> {
    /// A letter without anything special, and its typeface.
    fn plain(node: &Node) -> Option<(char, i32)> {
        match node {
            Node::Character(c) if c.marks.is_empty() && c.style == 0 => match c.sign {
                Sign::Code(code) => Some((char::from_u32(code)?, c.typeface)),
                Sign::Latex(_) => None,
            },
            _ => None,
        }
    }
    let mut out = Vec::new();
    let mut rest = nodes.into_iter().peekable();
    while let Some(node) = rest.next() {
        let starts_function = matches!(&node, Node::Character(c) if c.starts_function);
        let first = plain(&node).filter(|(_, face)| [1, 12].contains(face) || *face == 2 && starts_function);
        let Some((letter, face)) = first else {
            out.push(node);
            continue;
        };
        let mut word = String::from(letter);
        let next = |node: &Node| plain(node).filter(|(_, own)| *own == face).map(|(letter, _)| letter);
        while let Some(letter) = rest.peek().and_then(next) {
            word.push(letter);
            rest.next();
        }
        out.push(if face == 2 { Node::Function(word) } else { Node::Text(word) });
    }
    out
}

fn template(number: u8, variation: u16, options: u8, mut parts: Vec<Node>) -> Result<Node> {
    /// The bits of the variation that are known, and the options.
    fn only(variation: u16, bits: u16, options: u8, max: u8) -> Result<()> {
        check(variation & !bits == 0 && options <= max)
    }
    let has = |bit: u16| variation & bit != 0;
    let form = match number {
        0..=8 => {
            only(variation, 0x03, options, 2)?;
            let (left, right) = [
                ("\\langle", "\\rangle"),
                ("(", ")"),
                ("\\{", "\\}"),
                ("[", "]"),
                ("|", "|"),
                ("\\|", "\\|"),
                ("\\lfloor", "\\rfloor"),
                ("\\lceil", "\\rceil"),
                ("\\llbracket", "\\rrbracket"),
            ][number as usize];
            Form::Fence(if has(1) { left } else { "." }, if has(2) { right } else { "." })
        }
        9 => {
            only(variation, 0x33, options, 2)?;
            parts.truncate(1);
            let side = |bits: u16| ["(", ")", "[", "]"][(bits & 3) as usize];
            Form::Fence(side(variation), side(variation >> 4))
        }
        10 => {
            only(variation, 0x01, options, 0)?;
            Form::Root { has_degree: has(1) }
        }
        11 => {
            only(variation, 0x07, options, 0)?;
            Form::Fraction { is_slanted: has(2) }
        }
        12 | 13 => {
            only(variation, 0x01, options, 0)?;
            Form::Bar { is_below: number == 12, is_double: has(1) }
        }
        14 => {
            only(variation, 0x3f, options, 0)?;
            Form::Arrow(variation)
        }
        15..=22 => {
            only(variation, 0x01ff, options, 1)?;
            let names = ["\\int", "\\sum", "\\prod", "\\coprod", "\\bigcup", "\\bigcap", "", ""];
            Form::LargeOperator(names[number as usize - 15])
        }
        23 => {
            only(variation, 0x01, options, 0)?;
            Form::Limit
        }
        24 | 25 => {
            only(variation, 0x01, options, 0)?;
            Form::HorizontalFence { is_brace: number == 24, is_above: has(1) }
        }
        26 => {
            only(variation, 0x01, options, 0)?;
            Form::LongDivision { has_quotient: has(1) }
        }
        27..=29 => {
            only(variation, 0x01, options, 0)?;
            // The place that this kind does not use shows nothing.
            for (at, unused) in [(0, 28), (1, 27)] {
                if let Some(part) = parts.get_mut(at).filter(|_| number == unused) {
                    *part = Node::Nothing;
                }
            }
            Form::Scripts { is_before: has(1) }
        }
        30 => {
            only(variation, 0x03, options, 0)?;
            Form::Dirac(variation)
        }
        31 => {
            only(variation, 0x0f, options, 0)?;
            check(!(has(8) && variation & 3 == 3))?;
            Form::Vector(variation)
        }
        32..=34 => {
            only(variation, 0, options, 0)?;
            Form::Command(["widetilde", "widehat", "overparen"][number as usize - 32])
        }
        36 => {
            only(variation, 0x06, options, 0)?;
            Form::Command(match variation {
                0 => return wrong(),
                2 => "cancel",
                4 => "bcancel",
                _ => "xcancel",
            })
        }
        37 => {
            check(options == 0 && [0, 0x1e].contains(&variation))?;
            Form::Command("boxed")
        }
        _ => return wrong(),
    };
    Ok(Node::Object(form, parts))
}

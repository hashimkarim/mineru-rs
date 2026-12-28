//! The formulas of MathType and the old equation editor (MTEF): what they are
//! made of and how that is written in LaTeX.

use pack::ole::Ole;

use crate::data::MTEF;
use crate::{Limit, lookup, mtef3, mtef5};

const MAX_RECORDS: usize = 16_000_000;
const MAX_DEPTH: usize = 64;
/// How large a stream of a compound file may be.
const MAX_STREAM: usize = 128 << 20;

/// Why a formula cannot be read.
pub enum Fail {
    Wrong,
    Limit(Limit),
}

pub type Result<T> = std::result::Result<T, Fail>;

pub fn wrong<T>() -> Result<T> {
    Err(Fail::Wrong)
}

/// Fails unless what is read is as it should be.
pub fn check(is_good: bool) -> Result<()> {
    if is_good { Ok(()) } else { wrong() }
}

pub struct Reader<'a> {
    data: &'a [u8],
    at: usize,
    depth: usize,
    records: usize,
}

impl<'a> Reader<'a> {
    pub fn new(data: &'a [u8], at: usize) -> Self {
        Self { data, at, depth: 0, records: 0 }
    }

    pub fn u8(&mut self) -> Result<u8> {
        Ok(self.bytes(1)?[0])
    }

    pub fn u16(&mut self) -> Result<u16> {
        self.bytes(2).map(|pair| u16::from_le_bytes([pair[0], pair[1]]))
    }

    pub fn bytes(&mut self, count: usize) -> Result<&'a [u8]> {
        let out = self.data.get(self.at..self.at + count).ok_or(Fail::Wrong)?;
        self.at += count;
        Ok(out)
    }

    pub fn peek(&self) -> Option<u8> {
        self.data.get(self.at).copied()
    }

    /// Text up to a zero, of at most 4096 bytes.
    pub fn text(&mut self) -> Result<String> {
        let rest = &self.data[self.at..];
        let end = rest.iter().take(4097).position(|c| *c == 0).ok_or(Fail::Wrong)?;
        self.at += end + 1;
        Ok(rest[..end].iter().map(|c| *c as char).collect())
    }

    /// The type of the next record.
    pub fn record(&mut self) -> Result<u8> {
        let kind = self.u8()?;
        self.count()?;
        Ok(kind)
    }

    pub fn count(&mut self) -> Result<()> {
        self.records += 1;
        if self.records > MAX_RECORDS {
            return Err(Fail::Limit(Limit("a formula has too many records".into())));
        }
        Ok(())
    }

    /// Reads something that is inside something else.
    pub fn inside<T>(&mut self, read: impl FnOnce(&mut Self) -> Result<T>) -> Result<T> {
        self.enter()?;
        let out = read(self);
        self.leave();
        out
    }

    pub fn enter(&mut self) -> Result<()> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Fail::Limit(Limit("a formula is nested too deep".into())));
        }
        Ok(())
    }

    pub fn leave(&mut self) {
        self.depth -= 1;
    }

    pub fn is_at_end(&self) -> bool {
        self.at == self.data.len()
    }

    /// Skips how far something was moved by hand.
    pub fn skip_nudge(&mut self) -> Result<()> {
        if self.bytes(2)? == [128, 128] {
            self.bytes(4)?;
        }
        Ok(())
    }
}

/// What a character is, before anything is done to it.
#[derive(Clone)]
pub enum Sign {
    Code(u32),
    Latex(String),
}

#[derive(Clone)]
pub struct Character {
    pub sign: Sign,
    /// Dots, bars and other marks at it.
    pub marks: Vec<u8>,
    /// 1 is bold, 2 italic.
    pub style: u8,
    pub typeface: i32,
    pub starts_function: bool,
}

/// How an object with places for others is written; the places come with it.
pub enum Form {
    /// A template of version 3, by its number and variation.
    Old(u8, u8),
    Fraction {
        is_slanted: bool,
    },
    Root {
        has_degree: bool,
    },
    Scripts {
        is_before: bool,
    },
    Fence(&'static str, &'static str),
    Bar {
        is_below: bool,
        is_double: bool,
    },
    Arrow(u16),
    LargeOperator(&'static str),
    Limit,
    HorizontalFence {
        is_brace: bool,
        is_above: bool,
    },
    LongDivision {
        has_quotient: bool,
    },
    Dirac(u16),
    Vector(u16),
    /// A command around the first place.
    Command(&'static str),
}

pub enum Node {
    Sequence(Vec<Node>),
    Character(Character),
    Text(String),
    Function(String),
    Object(Form, Vec<Node>),
    Pile(Vec<Node>),
    Matrix(usize, Vec<Node>),
    /// Something that shows nothing but takes a place.
    Nothing,
}

const FUNCTIONS: &[&str] = &[
    "arccos", "arcsin", "arctan", "cos", "cosh", "cot", "coth", "csc", "det", "exp", "gcd", "hom", "ker", "lg", "lim",
    "ln", "log", "max", "min", "sec", "sin", "sinh", "sup", "tan", "tanh",
];

fn write_code(code: u32) -> Result<String> {
    let c = char::from_u32(code).ok_or(Fail::Wrong)?;
    if let Some(text) = lookup(&MTEF, code) {
        return Ok(text.into());
    }
    Ok(match c {
        '\\' => "\\backslash ".into(),
        '#' | '$' | '%' | '&' | '_' | '{' | '}' => format!("\\{c}"),
        '~' => "\\sim ".into(),
        '^' => "\\hat{}".into(),
        c if c < ' ' => return wrong(),
        c => c.into(),
    })
}

fn escape_text(text: &str) -> String {
    let mut out = String::new();
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\textbackslash{}"),
            '^' => out.push_str("\\textasciicircum{}"),
            '~' => out.push_str("\\textasciitilde{}"),
            '{' | '}' | '#' | '$' | '%' | '&' | '_' => out.extend(['\\', c]),
            c => out.push(c),
        }
    }
    out
}

fn mark(text: String, mark: u8) -> Result<String> {
    let command = match mark {
        2 => "dot",
        3 => "ddot",
        4 => "overset{\\ldots}",
        5 => return Ok(text + "'"),
        6 => return Ok(text + "''"),
        7 => return Ok(format!("{{}}'{text}")),
        8 => "widetilde",
        9 => "widehat",
        10 => "not",
        11 => "overrightarrow",
        12 => "overleftarrow",
        13 => "overleftrightarrow",
        14 => "overrightharpoon",
        15 => "overleftharpoon",
        16 => "bar",
        17 => "overline",
        18 => return Ok(text + "'''"),
        19 => "overparen",
        20 | 31 => "underparen",
        21 => "xcancel",
        22 => "cancel",
        23 => "bcancel",
        24 => "overset{\\cdots}",
        25 => "underset{\\cdot}",
        26 => "underset{\\cdot\\cdot}",
        27 => "underset{\\cdots}",
        28 => "underset{\\cdots\\cdot}",
        29 => "underline",
        30 => "underset{\\sim}",
        32 => "underset{\\frown}",
        33 => "underrightarrow",
        34 => "underleftarrow",
        35 => "underleftrightarrow",
        36 => "underrightharpoon",
        37 => "underleftharpoon",
        _ => return wrong(),
    };
    Ok(format!("\\{command}{{{text}}}"))
}

fn write_character(c: &Character) -> Result<String> {
    let text = match &c.sign {
        Sign::Code(code) => write_code(*code)?,
        Sign::Latex(text) => text.clone(),
    };
    let mut text = c.marks.iter().try_fold(text, |text, kind| mark(text, *kind))?;
    if [1, 12].contains(&c.typeface) {
        text = format!("\\mathrm{{{text}}}");
    }
    Ok(match c.style {
        1 => format!("\\mathbf{{{text}}}"),
        2 => format!("\\mathit{{{text}}}"),
        3 => format!("\\boldsymbol{{\\mathit{{{text}}}}}"),
        _ => text,
    })
}

/// `_{…}^{…}`, each only if there is something in it.
fn scripts(below: &str, above: &str) -> String {
    let script = |sign: char, text: &str| if text.is_empty() { String::new() } else { format!("{sign}{{{text}}}") };
    script('_', below) + &script('^', above)
}

fn write_object(form: &Form, parts: &[Node]) -> Result<String> {
    // Only what is asked for is written, and can be wrong.
    let part = |at: usize| {
        let text = parts.get(at).map_or(Ok(String::new()), write)?;
        Ok(pyext::strip(&text).to_string())
    };
    Ok(match form {
        Form::Old(number, variation) => return write_old(*number, *variation, &part),
        Form::Fraction { is_slanted: true } => format!("{{{}}}/{{{}}}", part(0)?, part(1)?),
        Form::Fraction { .. } => format!("\\frac{{{}}}{{{}}}", part(0)?, part(1)?),
        Form::Root { has_degree } => {
            let (text, degree) = (part(0)?, part(1)?);
            if *has_degree && !degree.is_empty() {
                format!("\\sqrt[{degree}]{{{text}}}")
            } else {
                format!("\\sqrt{{{text}}}")
            }
        }
        Form::Scripts { is_before } => {
            let scripts = scripts(&part(0)?, &part(1)?);
            if *is_before { format!("{{}}{scripts}") } else { scripts }
        }
        Form::Fence(left, right) => {
            let text = part(0)?;
            let side = |at: usize, usual: &str| {
                let own = Some(part(at)?).filter(|own| !own.is_empty());
                let mut side = own.unwrap_or_else(|| usual.into());
                if pyext::re!(r"\A\\[A-Za-z]+\Z").is_match(&side) {
                    side.push(' ');
                }
                Ok(side)
            };
            let (left, right) = (side(1, left)?, side(2, right)?);
            format!("\\left{left}{text}\\right{right}")
        }
        Form::Bar { is_below, is_double } => {
            let command = if *is_below { "underline" } else { "overline" };
            let text = format!("\\{command}{{{}}}", part(0)?);
            if *is_double { format!("\\{command}{{{text}}}") } else { text }
        }
        Form::Arrow(variation) => {
            let (text, own) = (part(0)?, part(1)?);
            let has = |bit: u16| variation & bit != 0;
            let arrow = match own.as_str() {
                "" if has(0x02) => "\\leftrightharpoons",
                "" if has(0x01) => "\\Leftrightarrow",
                "" if has(0x10) && !has(0x20) => "\\leftarrow",
                "" if has(0x20) && !has(0x10) => "\\rightarrow",
                "" => "\\leftrightarrow",
                own => own,
            };
            if has(0x08) && !has(0x04) {
                format!("\\underset{{{text}}}{{{arrow}}}")
            } else if text.is_empty() {
                arrow.into()
            } else {
                format!("\\overset{{{text}}}{{{arrow}}}")
            }
        }
        Form::LargeOperator(usual) => {
            let (text, above, below) = (part(0)?, part(1)?, part(2)?);
            let own = if ["\\int", ""].contains(usual) { part(3)? } else { String::new() };
            let operator = if own.is_empty() { usual } else { own.as_str() };
            check(!operator.is_empty())?;
            format!("{operator}{}{{{text}}}", scripts(&below, &above))
        }
        Form::Limit => format!("\\lim{}{{{}}}", scripts(&part(1)?, &part(2)?), part(0)?),
        Form::HorizontalFence { is_brace, is_above } => {
            let side = if *is_above { "over" } else { "under" };
            let kind = if *is_brace { "brace" } else { "bracket" };
            let (text, small) = (part(0)?, part(1)?);
            let small = if *is_above { scripts("", &small) } else { scripts(&small, "") };
            format!("\\{side}{kind}{{{text}}}{small}")
        }
        Form::LongDivision { has_quotient } => {
            let (text, quotient) = (part(0)?, part(1)?);
            let line = if *has_quotient { format!("\\overline{{{quotient}}}") } else { String::new() };
            format!("{line}\\smash{{\\big) {text}}}")
        }
        Form::Dirac(variation) => {
            let (left, right) = (part(0)?, part(1)?);
            match variation {
                1 => format!("\\left\\langle {left}\\right|"),
                2 => format!("\\left|{right}\\right\\rangle"),
                _ => format!("\\left\\langle {left}\\middle|{right}\\right\\rangle"),
            }
        }
        Form::Vector(variation) => {
            let has = |bit: u16| variation & bit != 0;
            let direction = match (has(0x08), has(0x01), has(0x02)) {
                (true, true, _) => "leftharpoon",
                (true, false, _) => "rightharpoon",
                (_, true, true) => "leftrightarrow",
                (_, true, _) => "leftarrow",
                _ => "rightarrow",
            };
            format!("\\{}{direction}{{{}}}", if has(0x04) { "under" } else { "over" }, part(0)?)
        }
        Form::Command(command) => format!("\\{command}{{{}}}", part(0)?),
    })
}

/// Writes a template of version 3.
fn write_old(number: u8, variation: u8, part: &dyn Fn(usize) -> Result<String>) -> Result<String> {
    const FENCES: [(&str, &str); 8] = [
        ("\\langle", "\\rangle"),
        ("(", ")"),
        ("\\{", "\\}"),
        ("[", "]"),
        ("|", "|"),
        ("\\|", "\\|"),
        ("\\lfloor", "\\rfloor"),
        ("\\lceil", "\\rceil"),
    ];
    let operator = match number {
        21 | 24 => "\\int",
        22 | 25 => "\\iint",
        23 | 26 => "\\iiint",
        29 | 30 => "\\sum",
        31 | 32 => "\\prod",
        33 | 34 => "\\coprod",
        35 | 36 => "\\bigcup",
        37 | 38 => "\\bigcap",
        _ => "",
    };
    if !operator.is_empty() {
        let (text, above, below) = (part(0)?, part(1)?, part(2)?);
        return Ok(format!("{operator}{}{{{text}}}", scripts(&below, &above)));
    }
    let first = part(0)?;
    Ok(match number {
        0..=7 => {
            let (mut left, mut right) = FENCES[number as usize];
            match variation {
                0 => {}
                1 => right = ".",
                2 => left = ".",
                _ => return wrong(),
            }
            format!("\\left{left}{first}\\right{right}")
        }
        8 => format!("\\left\\{{\\left\\{{{first}"),
        9 => format!("{first}\\right\\}}\\right\\}}"),
        10 => format!("{first}\\right\\}}\\left\\{{"),
        11 => format!("\\left\\{{{first}\\right)"),
        12 => format!("\\left({first}\\right\\}}"),
        13 => match part(1)? {
            degree if variation == 1 && !degree.is_empty() => format!("\\sqrt[{degree}]{{{first}}}"),
            _ => format!("\\sqrt{{{first}}}"),
        },
        14 => format!("\\frac{{{first}}}{{{}}}", part(1)?),
        15 | 44 => scripts(&first, &part(1)?),
        16 => format!("\\underline{{{first}}}"),
        17 => format!("\\overline{{{first}}}"),
        18..=20 => {
            let arrow = ["\\leftarrow", "\\rightarrow", "\\leftrightarrow"][number as usize - 18];
            let side = if variation == 0 { "over" } else { "under" };
            format!("\\{side}set{{{first}}}{{{arrow}}}")
        }
        27 => format!("\\overbrace{{{first}}}^{{{}}}", part(1)?),
        28 => format!("\\underbrace{{{first}}}_{{{}}}", part(1)?),
        39 => format!("\\lim_{{{}}}^{{{}}}{{{first}}}", part(1)?, part(2)?),
        40 => format!("\\overline{{{}}}\\smash{{\\big) {first}}}", part(1)?),
        41 => format!("{{{first}}}/{{{}}}", part(1)?),
        42 | 43 => {
            let own = part(3)?;
            let usual = if number == 42 { "\\int" } else { "\\sum" };
            let operator = if own.is_empty() { usual } else { &own };
            format!("{operator}{}{{{first}}}", scripts(&part(2)?, &part(1)?))
        }
        45 => format!("\\left\\langle {first}\\middle|{}\\right\\rangle", part(1)?),
        46 | 47 => {
            let side = if number == 46 { "under" } else { "over" };
            let direction = ["leftarrow", "rightarrow", "leftrightarrow"].get(variation as usize).ok_or(Fail::Wrong)?;
            format!("\\{side}{direction}{{{first}}}")
        }
        48 => format!("\\overparen{{{first}}}"),
        _ => return wrong(),
    })
}

fn write(node: &Node) -> Result<String> {
    let each = |nodes: &[Node]| -> Result<Vec<String>> {
        nodes.iter().map(|node| Ok(pyext::strip(&write(node)?).to_string())).collect()
    };
    Ok(match node {
        Node::Sequence(nodes) => nodes.iter().map(write).collect::<Result<String>>()?,
        Node::Character(c) => write_character(c)?,
        Node::Text(text) => format!("\\text{{{}}}", escape_text(text)),
        Node::Function(name) if FUNCTIONS.contains(&name.as_str()) => format!("\\{name} "),
        Node::Function(name) => format!("\\operatorname{{{name}}}"),
        Node::Object(form, parts) => write_object(form, parts)?,
        Node::Pile(rows) => format!("\\begin{{gathered}}{}\\end{{gathered}}", each(rows)?.join("\\\\")),
        Node::Matrix(columns, cells) => {
            let rows: Vec<String> = each(cells)?.chunks(*columns).map(|row| row.join("&")).collect();
            format!("\\begin{{matrix}}{}\\end{{matrix}}", rows.join("\\\\"))
        }
        Node::Nothing => String::new(),
    })
}

/// The LaTeX of a formula by its bytes. `None` if it is wrong, or has
/// something that is not known.
pub fn decode(data: &[u8]) -> std::result::Result<Option<String>, Limit> {
    let formula = match data.first() {
        Some(3) => mtef3::parse(data),
        Some(5) => mtef5::parse(data),
        _ => return Ok(None),
    };
    match formula.and_then(|nodes| write(&Node::Sequence(nodes))) {
        Ok(text) => Ok(Some(pyext::strip(&text).to_string()).filter(|text| !text.is_empty())),
        Err(Fail::Wrong) => Ok(None),
        Err(Fail::Limit(limit)) => Err(limit),
    }
}

/// Reads the stream `Equation Native`.
pub fn from_native(data: &[u8]) -> std::result::Result<Option<String>, Limit> {
    let word = |at: usize| u32::from_le_bytes([data[at], data[at + 1], data[at + 2], data[at + 3]]) as usize;
    if data.len() < 28 || word(2) != 0x2_0000 {
        return Ok(None);
    }
    let start = u16::from_le_bytes([data[0], data[1]]) as usize;
    let formula = if start < 28 { None } else { data.get(start..start + word(8)) };
    formula.map_or(Ok(None), decode)
}

/// Reads a compound file with a formula in it.
pub fn from_object(data: &[u8]) -> std::result::Result<Option<String>, Limit> {
    let Some(native) = Ole::open(data).ok().and_then(|file| file.read("Equation Native").ok().flatten()) else {
        return Ok(None);
    };
    if native.len() > MAX_STREAM {
        return Err(Limit("a formula is too large".into()));
    }
    from_native(&native)
}

#[cfg(test)]
mod tests {
    use super::decode;

    #[test]
    fn formulas() {
        // x over 2, in version 3.
        let old = [3, 1, 1, 3, 0, 1, 3, 14, 0, 0, 1, 2, 131, 120, 0, 0, 1, 2, 136, 50, 0, 0, 0, 0, 0];
        assert_eq!(decode(&old).unwrap().unwrap(), "\\frac{x}{2}");
        let new =
            [&b"\x05\x01\x00\x06\x00DSMT6\x00\x00"[..], &[1, 0, 2, 0, 131, 120, 0, 2, 0, 130, 43, 0, 0, 0]].concat();
        assert_eq!(decode(&new).unwrap().unwrap(), "x+");
        assert_eq!(decode(&old[..12]).unwrap(), None);
    }
}

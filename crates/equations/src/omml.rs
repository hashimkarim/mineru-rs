//! The formulas of Word since 2007 (OMML), adapted from DocVortex, which
//! adapted dwml.

use xml::tree::Node;

use crate::data::{ACCENTS, CHARACTERS, OPERATORS, SYMBOLS};
use crate::{lookup, lookup_text};

pub const NS: &str = "http://schemas.openxmlformats.org/officeDocument/2006/math";

/// The characters that LaTeX gives a meaning.
const SPECIAL: &[char] = &['{', '}', '_', '^', '#', '&', '$', '%'];

/// The place of the argument in the name of a function.
const ARGUMENT: &str = "{fe}";

/// The properties of an object.
#[derive(Default)]
struct Properties<'a> {
    chr: Option<&'a str>,
    pos: Option<&'a str>,
    beg_chr: Option<&'a str>,
    end_chr: Option<&'a str>,
    kind: Option<&'a str>,
    /// Line breaks.
    text: String,
}

enum Part<'a> {
    Text(String),
    Properties(Properties<'a>),
}

/// The LaTeX of a formula, which may be empty. `None` if there is something in
/// it that is not understood.
pub fn checked(formula: Node) -> Option<String> {
    let text = text_of(formula)?.replace("  ", " ");
    Some(pyext::strip(&text).to_string())
}

/// The LaTeX of a formula, if it has any that is understood.
pub fn latex(formula: Node) -> Option<String> {
    checked(formula).filter(|text| !text.is_empty())
}

fn properties(node: Node<'_>) -> Option<Properties<'_>> {
    let mut out = Properties::default();
    if node.has_others() {
        return None;
    }
    for child in node.elements().filter(|child| child.ns() == NS) {
        let value = child.attr_ns(NS, "val");
        match child.name() {
            "brk" => out.text.push_str("\\\\"),
            "chr" => out.chr = value,
            "pos" => out.pos = value,
            "begChr" => out.beg_chr = value,
            "endChr" => out.end_chr = value,
            "type" => out.kind = value,
            _ => {}
        }
    }
    Some(out)
}

/// The parts of an object with their names; `None` if one is wrong.
fn parts(node: Node<'_>) -> Option<Vec<(&str, Part<'_>)>> {
    if node.has_others() {
        return None;
    }
    let mut out = Vec::new();
    for child in node.elements().filter(|child| child.ns() == NS) {
        let name = child.name();
        let text = match name {
            "acc" => accent(child)?,
            "r" => run(child),
            "bar" => bar(child)?,
            "sub" => format!("_{{{}}}", text_of(child)?),
            "sup" => format!("^{{{}}}", text_of(child)?),
            "f" => fraction(child)?,
            "func" => function(child)?,
            "fName" => function_name(child)?,
            "groupChr" => group(child)?,
            "d" => delimited(child)?,
            "rad" => radical(child)?,
            "eqArr" => rows(child)?,
            "limLow" => limit(child, false)?,
            "limUpp" => limit(child, true)?,
            "lim" => text_of(child)?.replace("\\rightarrow", "\\to"),
            "m" => format!("\\begin{{matrix}}{}\\end{{matrix}}", texts(child, "mr")?.join("\\\\")),
            "mr" => texts(child, "e")?.join("&"),
            "nary" => large_operator(child)?,
            "box" | "sSub" | "sSup" | "sSubSup" | "num" | "den" | "deg" | "e" => text_of(child)?,
            _ if name.ends_with("Pr") => {
                out.push((name, Part::Properties(properties(child)?)));
                continue;
            }
            _ => continue,
        };
        out.push((name, Part::Text(text)));
    }
    Some(out)
}

fn text_of(node: Node) -> Option<String> {
    let text = |(_, part)| match part {
        Part::Text(text) => text,
        Part::Properties(properties) => properties.text,
    };
    Some(parts(node)?.into_iter().map(text).collect())
}

/// The texts of the parts with a name.
fn texts(node: Node, name: &str) -> Option<Vec<String>> {
    let text = |(known, part)| match part {
        Part::Text(text) if known == name => Some(text),
        _ => None,
    };
    Some(parts(node)?.into_iter().filter_map(text).collect())
}

/// The parts of an object by name, the last of each.
struct Object<'a>(Vec<(&'a str, Part<'a>)>);

impl<'a> Object<'a> {
    fn new(node: Node<'a>) -> Option<Self> {
        parts(node).map(Self)
    }

    fn text(&self, name: &str) -> Option<&str> {
        self.0.iter().rev().find_map(|(known, part)| match part {
            Part::Text(text) if *known == name => Some(text.as_str()),
            _ => None,
        })
    }

    /// As Python writes a missing part.
    fn text_or_none(&self, name: &str) -> &str {
        self.text(name).unwrap_or("None")
    }

    fn properties(&self, name: &str) -> Option<&Properties<'a>> {
        self.0.iter().rev().find_map(|(known, part)| match part {
            Part::Properties(properties) if *known == name => Some(properties),
            _ => None,
        })
    }
}

/// Puts a text into a command. An unknown one is written instead of the text,
/// unless it is a brace.
fn wrap(command: Option<&str>, own: &str, text: &str) -> Option<String> {
    match command {
        Some(command) => Some(format!("{command}{{{text}}}")),
        None => (!own.contains(['{', '}'])).then(|| own.to_string()),
    }
}

fn accent(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let text = parts.text("e")?;
    match parts.properties("accPr")?.chr {
        None => wrap(Some("\\hat"), "", text),
        Some(chr) => wrap(lookup_text(&ACCENTS, chr), chr, text),
    }
}

fn group(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let properties = parts.properties("groupChrPr")?;
    let chr = properties.chr?;
    Some(properties.text.clone() + &wrap(lookup_text(&ACCENTS, chr), chr, parts.text("e")?)?)
}

fn bar(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let properties = parts.properties("barPr")?;
    let command = match properties.pos {
        None | Some("top") => Some("\\overline"),
        Some("bot") => Some("\\underline"),
        Some(_) => None,
    };
    Some(properties.text.clone() + &wrap(command, properties.pos.unwrap_or_default(), parts.text("e")?)?)
}

fn delimited(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let properties = parts.properties("dPr")?;
    let side = |chr: Option<&str>, usual: &str| {
        let chr = chr.unwrap_or(usual);
        match lookup_text(&SYMBOLS, chr).unwrap_or(chr) {
            "" => ".".to_string(),
            "\u{2225}" | "\u{2016}" => escape("\\|"),
            chr => escape(chr),
        }
    };
    let (left, right) = (side(properties.beg_chr, "("), side(properties.end_chr, ")"));
    Some(format!("{}\\left{left}{}\\right{right}", properties.text, parts.text("e")?))
}

fn fraction(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let (above, below) = (parts.text_or_none("num"), parts.text_or_none("den"));
    let properties = parts.properties("fPr");
    let out = match properties.and_then(|properties| properties.kind) {
        None | Some("bar") => format!("\\frac{{{above}}}{{{below}}}"),
        Some("skw") => format!("^{{{above}}}/_{{{below}}}"),
        Some("noBar") => format!("\\genfrac{{}}{{}}{{0pt}}{{}}{{{above}}}{{{below}}}"),
        Some("lin") => format!("{{{above}}}/{{{below}}}"),
        Some(other) => wrap(None, other, "")?,
    };
    Some(properties.map_or(String::new(), |properties| properties.text.clone()) + &out)
}

fn function(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    Some(parts.text("fName")?.replace(ARGUMENT, parts.text("e")?))
}

fn function_name(node: Node) -> Option<String> {
    let mut out = String::new();
    for (name, part) in parts(node)? {
        let Part::Text(text) = part else { continue };
        match text.as_str() {
            "sin" | "cos" | "tan" | "arcsin" | "arccos" | "arctan" | "arccot" | "sinh" | "cosh" | "tanh" | "coth"
            | "sec" | "csc" | "max" | "min"
                if name == "r" =>
            {
                out.extend(["\\", &text, "(", ARGUMENT, ")"]);
            }
            "mod" if name == "r" => out.extend(["\\mod ", ARGUMENT]),
            _ => out.push_str(&text),
        }
    }
    if !out.contains(ARGUMENT) {
        out.push_str(ARGUMENT);
    }
    Some(out)
}

fn radical(node: Node) -> Option<String> {
    let parts = Object::new(node)?;
    let text = parts.text_or_none("e");
    Some(match parts.text("deg").filter(|degree| !degree.is_empty()) {
        Some(degree) => format!("\\sqrt[{degree}]{{{text}}}"),
        None => format!("\\sqrt{{{text}}}"),
    })
}

fn rows(node: Node) -> Option<String> {
    let mut rows = texts(node, "e")?;
    if rows.len() != 1 {
        return Some(format!("\\begin{{array}}{{c}}{}\\end{{array}}", rows.join("\\\\")));
    }
    let row = rows.remove(0);
    // The number of an equation.
    let Some(tag) = pyext::re!(r"\\#\s*\(([^)]*)\)\s*$").captures(&row) else { return Some(row) };
    let start = tag.get(0).map_or(0, |all| all.start());
    Some(format!("{}\\tag{{{}}}", pyext::rstrip(&row[..start]), &tag[1]))
}

fn limit(node: Node, is_above: bool) -> Option<String> {
    let parts = Object::new(node)?;
    let (text, limit) = (parts.text("e").unwrap_or_default(), parts.text("lim").unwrap_or_default());
    if let Some(command) = lookup_text(&ACCENTS, limit) {
        return wrap(Some(command), "", text);
    }
    let has_group = |names: [&str; 3]| {
        let text = pyext::lstrip(text);
        names.iter().any(|name| text.strip_prefix(name).is_some_and(|rest| rest.starts_with('{')))
    };
    Some(if is_above {
        match has_group(["\\overbrace", "\\overbracket", "\\overparen"]) {
            true => format!("{text}^{{{limit}}}"),
            false => format!("\\overset{{{limit}}}{{{text}}}"),
        }
    } else if ["lim", "max", "min"].contains(&text) {
        format!("\\{text}_{{{limit}}}")
    } else if has_group(["\\underbrace", "\\underbracket", "\\underparen"]) {
        format!("{text}_{{{limit}}}")
    } else {
        format!("\\underset{{{limit}}}{{{text}}}")
    })
}

fn large_operator(node: Node) -> Option<String> {
    let mut operator = String::new();
    let mut out = String::new();
    for (name, part) in parts(node)? {
        match part {
            Part::Properties(properties) if name == "naryPr" => {
                let chr = properties.chr.unwrap_or("\u{222b}");
                operator = lookup_text(&OPERATORS, chr).unwrap_or(chr).into();
            }
            Part::Properties(_) => return None,
            Part::Text(text) => out.push_str(&text),
        }
    }
    Some(operator + &out)
}

/// Escapes the characters that mean something, unless they are already.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut last = None;
    for c in text.replace("\\\\", "\\").chars() {
        if SPECIAL.contains(&c) && last != Some('\\') {
            out.push('\\');
        }
        out.push(c);
        last = Some(c);
    }
    out
}

fn run(node: Node) -> String {
    let own = node.child(NS, "t").map_or("", Node::text);
    let mut out = String::new();
    for c in own.chars() {
        match lookup(&CHARACTERS, c as u32) {
            Some(text) => out.push_str(text),
            None => out.push(c),
        }
    }
    let mut out = escape(&out);
    for brace in ['{', '}'] {
        if !own.contains(brace) {
            out = out.replace(&format!("\\{brace}"), brace.encode_utf8(&mut [0; 4]));
        }
    }
    let style = node.child(NS, "rPr").and_then(|style| style.child(NS, "scr"));
    let command = match style.and_then(|style| style.attr_ns(NS, "val")) {
        Some("script") => "\\mathscr",
        Some("fraktur") => "\\mathfrak",
        Some("double-struck") => "\\mathbb",
        Some("sans-serif") => "\\mathsf",
        Some("monospace") => "\\mathtt",
        _ => return out,
    };
    match pyext::strip(&out) {
        "" => out,
        text => format!("{command}{{{text}}}"),
    }
}

#[cfg(test)]
mod tests {
    use xml::tree::Tree;

    #[test]
    fn formulas() {
        let of = |inner: &str| {
            let text = format!("<m:oMath xmlns:m='{}'>{inner}</m:oMath>", super::NS);
            super::latex(Tree::from(xml::parse(text.as_bytes()).unwrap()).root())
        };
        let r = |text: &str| format!("<m:r><m:t>{text}</m:t></m:r>");
        let fraction = format!("<m:f><m:num>{}</m:num><m:den>{}</m:den></m:f>", r("α"), r("2_"));
        assert_eq!(of(&fraction).unwrap(), "\\frac{\\alpha }{2\\_}");
        let sum = format!("<m:nary><m:naryPr><m:chr m:val='∑'/></m:naryPr><m:sub>{}</m:sub></m:nary>", r("i"));
        assert_eq!(of(&sum).unwrap(), "\\sum_{i}");
        assert_eq!(of("<m:acc><m:e/></m:acc>"), None);
    }
}

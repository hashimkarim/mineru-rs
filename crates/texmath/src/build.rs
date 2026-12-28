//! Commands as elements of MathML.

use std::fmt;

use crate::commands::{self, Font, MATRICES, symbol};
use crate::read::{self, BRACES, Node, PRIMES, Place};
use crate::{Result, Unsupported};

/// An element. Characters are references (`&#x…;`) in its text.
#[derive(Default)]
pub struct Tag {
    name: &'static str,
    attrs: Vec<(&'static str, String)>,
    text: String,
    children: Vec<Tag>,
}

impl Tag {
    fn new(name: &'static str, attrs: &[(&'static str, &str)]) -> Tag {
        Tag { name, attrs: attrs.iter().map(|(name, value)| (*name, (*value).to_owned())).collect(), ..Tag::default() }
    }

    fn with(name: &'static str, attrs: &[(&'static str, String)]) -> Tag {
        Tag { name, attrs: attrs.to_vec(), ..Tag::default() }
    }

    fn says(mut self, text: impl Into<String>) -> Tag {
        self.text = text.into();
        self
    }

    fn holds(mut self, children: Vec<Tag>) -> Tag {
        self.children = children;
        self
    }

    fn set(&mut self, name: &'static str, value: impl Into<String>) {
        match self.attrs.iter_mut().find(|(old, _)| *old == name) {
            Some((_, old)) => *old = value.into(),
            None => self.attrs.push((name, value.into())),
        }
    }

    fn variant(mut self, font: Option<&'static str>) -> Tag {
        if let Some(font) = font {
            self.set("mathvariant", font);
        }
        self
    }

    fn add(&mut self, child: Tag) -> &mut Tag {
        self.children.push(child);
        self.children.last_mut().expect("was just added")
    }
}

impl fmt::Display for Tag {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let escape = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        write!(f, "<{}", self.name)?;
        for (name, value) in &self.attrs {
            let value = escape(value).replace('"', "&quot;").replace('\r', "&#13;");
            write!(f, " {name}=\"{}\"", value.replace('\n', "&#10;").replace('\t', "&#09;"))?;
        }
        if self.text.is_empty() && self.children.is_empty() {
            return f.write_str(" />");
        }
        write!(f, ">{}", escape(&self.text))?;
        self.children.iter().try_for_each(|child| child.fmt(f))?;
        write!(f, "</{}>", self.name)
    }
}

pub fn formula(latex: &str, is_block: bool) -> Result<Tag> {
    let nodes = read::read(latex, is_block)?;
    let mut row = Tag::new("mrow", &[]);
    Builder { equations: 0 }.group(&nodes, &mut row, None)?;
    let display = if is_block { "block" } else { "inline" };
    let attrs = [("xmlns", "http://www.w3.org/1998/Math/MathML"), ("display", display)];
    Ok(Tag::new("math", &attrs).holds(vec![row]))
}

struct Builder {
    /// The number of the last equation.
    equations: usize,
}

/// The character of a command; a name that is not known makes a wrong
/// reference, and with it no formula.
fn reference(name: &str) -> String {
    format!("&#x{};", symbol(name).unwrap_or("None"))
}

fn space(width: &str) -> Tag {
    Tag::new("mspace", &[("width", width)])
}

impl Builder {
    fn group(&mut self, nodes: &[Node], parent: &mut Tag, font: Option<Font>) -> Result<()> {
        let mut font = font;
        for (at, node) in nodes.iter().enumerate() {
            let token = node.token.as_str();
            if commands::style(token).is_some() {
                let rest =
                    Node { token: node.token.clone(), children: Some(nodes[at + 1..].to_vec()), ..Node::default() };
                return self.command(&rest, parent, font);
            }
            if token == r"\unicode" {
                let code = match node.children.as_deref().unwrap_or_default().first() {
                    Some(Node { children: Some(inner), .. }) if !inner.is_empty() => {
                        inner.iter().map(|node| node.token.as_str()).collect()
                    }
                    Some(node) => node.token.clone(),
                    None => String::new(),
                };
                parent.add(Tag::new("mi", &[]).says(format!("&#x{};", code.trim_start_matches('x'))));
            } else if token == r"\rule" {
                let attrs = [vec![("mathbackground", "black".to_owned())], node.attrs.clone()].concat();
                parent.add(Tag::with("mspace", &attrs));
            } else if commands::form(token).is_some() {
                self.command(node, parent, font)?;
            } else if let (Some(children), Some(local)) = (&node.children, commands::local_font(token)) {
                self.group(children, parent, Some(local))?;
            } else if let (Some(children), true) = (&node.children, token.starts_with(r"\math")) {
                self.group(children, parent, font)?;
            } else if let Some(global) = commands::global_font(token) {
                font = Some(global);
            } else if let Some(children) = &node.children {
                let row = parent.add(Tag::with("mrow", &node.attrs));
                self.group(children, row, font)?;
            } else {
                parent.add(character(node, font));
            }
        }
        Ok(())
    }

    /// Adds what a command becomes, with what has to be around it.
    fn command(&mut self, node: &Node, parent: &mut Tag, font: Option<Font>) -> Result<()> {
        let style = |is_display, level| Tag::new("mstyle", &[("displaystyle", is_display), ("scriptlevel", level)]);
        let around = match node.token.as_str() {
            r"\substack" | r"\smallmatrix" => Tag::new("mstyle", &[("scriptlevel", "1")]),
            r"\cases" => {
                let attrs = [("stretchy", "true"), ("fence", "true"), ("form", "prefix")];
                Tag::new("mrow", &[]).holds(vec![Tag::new("mo", &attrs).says(reference(r"\{"))])
            }
            r"\dbinom" | r"\dfrac" => style("true", "0"),
            r"\hphantom" => Tag::new("mpadded", &[("height", "0"), ("depth", "0")]),
            r"\vphantom" => Tag::new("mpadded", &[("width", "0")]),
            r"\tbinom" | r"\hbox" | r"\mbox" | r"\tfrac" => style("false", "0"),
            r"\left" => Tag::new("mrow", &[]),
            name => {
                if matches!(name, r"\mod" | r"\pmod" | r"\pod") {
                    parent.add(space("1em"));
                }
                return self.element(node, parent, font);
            }
        };
        self.element(node, parent.add(around), font)
    }

    fn element(&mut self, node: &Node, parent: &mut Tag, font: Option<Font>) -> Result<()> {
        let command = node.token.as_str();
        let (name, attrs) = commands::form(command).ok_or(Unsupported)?;
        let mut tag = Tag::new(name, &attrs);
        if command != r"\skew" {
            for (name, value) in &node.attrs {
                tag.set(name, value.clone());
            }
        }
        add_bracket(node, parent, true)?;
        let (alignment, lines) = columns(node.alignment.as_deref().unwrap_or_default());
        if !lines.is_empty() {
            tag.set("columnlines", lines);
        }
        let is_first = |name| node.children.as_ref().and_then(|c| c.first()).is_some_and(|first| first.token == name);
        tag.name = match (command, node.place) {
            ("_^", Some(Place::Limits | Place::Over | Place::Under)) => "munderover",
            ("_^", _) if is_first(r"\gcd") => "munderover",
            ("^", Some(Place::Limits | Place::Over)) => "mover",
            ("_", Some(Place::Limits | Place::Under)) => "munder",
            _ if commands::arrow(command).is_some() && node.children.as_ref().is_some_and(|c| c.len() == 2) => {
                "munderover"
            }
            _ => name,
        };
        // The element comes before what is added next to it, but is filled
        // after some of that.
        let at = parent.children.len();
        let shape = (tag.name, tag.attrs.clone());
        parent.add(tag);
        match command {
            name if commands::is_limit(name) => parent.children[at].text = name[1..].to_owned(),
            r"\mod" | r"\pmod" => {
                parent.children[at].text = "mod".to_owned();
                parent.add(space("0.333em"));
            }
            r"\pod" => {}
            r"\bmod" => parent.children[at].text = "mod".to_owned(),
            r"\bra" | r"\braket" => {
                parent.children[at].add(Tag::new("mo", &[("stretchy", "false")]).says("&#x27E8;"));
            }
            r"\ket" => {
                parent.children[at].add(Tag::new("mo", &[]).says("&#x2223;"));
            }
            _ => match (commands::arrow(command), &node.text, &node.delimiter) {
                (Some(arrow), ..) => {
                    let style = Tag::new("mstyle", &[("scriptlevel", "0")]);
                    parent.children[at].add(style.holds(vec![Tag::new("mo", &[]).says(arrow)]));
                }
                (_, Some(text), _) => self.text(command, text, parent, at, &shape, font)?,
                (_, None, Some(delimiter)) if !matches!(command, r"\frac" | r"\genfrac") && delimiter != "." => {
                    let is_known = symbol(delimiter).is_some();
                    parent.children[at].text = if is_known { reference(delimiter) } else { delimiter.clone() };
                }
                _ => {}
            },
        }
        if let Some(children) = &node.children {
            if matches!(command, r"\left" | r"\mod" | r"\pmod" | r"\pod") {
                self.group(children, parent, font)?;
            } else {
                self.children(command, node, children, &alignment, &mut parent.children[at], font)?;
            }
        }
        let tag = &mut parent.children[at];
        if let Some((text, attrs)) = commands::accent(command) {
            tag.add(Tag::new("mo", &attrs).says(text));
        }
        match command {
            r"\bra" => _ = tag.add(Tag::new("mo", &[]).says("&#x2223;")),
            r"\ket" | r"\braket" => _ = tag.add(Tag::new("mo", &[("stretchy", "false")]).says("&#x27E9;")),
            _ => {}
        }
        add_bracket(node, parent, false)
    }

    /// The text of a command, in the element at `at`.
    fn text(
        &mut self,
        command: &str,
        text: &str,
        parent: &mut Tag,
        at: usize,
        (name, attrs): &(&'static str, Vec<(&'static str, String)>),
        font: Option<Font>,
    ) -> Result<()> {
        let font = font.and_then(|font| font.text);
        let fill = |tag: &mut Tag, text: String| {
            tag.text = text;
            if let Some(font) = font {
                tag.set("mathvariant", font);
            }
        };
        match command {
            r"\middle" => parent.children[at].text = reference(text),
            r"\hbox" => {
                let mut is_filled = false;
                for (text, is_math) in by_mode(text) {
                    if is_math {
                        let nodes = read::read(&text, false)?;
                        self.group(&nodes, parent.add(Tag::new("mrow", &[])), None)?;
                        continue;
                    }
                    let tag = if is_filled { parent.add(Tag::with(name, attrs)) } else { &mut parent.children[at] };
                    fill(tag, text.replace(' ', "&#x000A0;"));
                    is_filled = true;
                }
            }
            _ => {
                let mut tag = &mut parent.children[at];
                if matches!(command, r"\fbox" | r"\llap" | r"\rlap" | r"\clap" | r"\colorbox" | r"\fcolorbox") {
                    tag = tag.add(Tag::new("mtext", &[]));
                }
                fill(
                    tag,
                    match command {
                        r"\tag" => format!("({text})"),
                        r"\tag*" => text.to_owned(),
                        _ => text.replace(' ', "&#x000A0;"),
                    },
                );
            }
        }
        Ok(())
    }

    fn children(
        &mut self,
        command: &str,
        node: &Node,
        children: &[Node],
        alignment: &str,
        tag: &mut Tag,
        font: Option<Font>,
    ) -> Result<()> {
        match command {
            r"\cases" => self.table(children, tag, command, "l"),
            r"\split" | r"\align" | r"\align*" => self.table(children, tag, command, "rl"),
            name if MATRICES.contains(&name) => self.table(children, tag, command, alignment),
            r"\cfrac" => children.iter().try_for_each(|child| {
                let style = tag.add(Tag::new("mstyle", &[("displaystyle", "false"), ("scriptlevel", "0")]));
                self.group(std::slice::from_ref(child), style, font)
            }),
            r"\sideset" => {
                let [left, right] = children else { return Err(Unsupported) };
                self.group(std::slice::from_ref(left), tag, font)?;
                tag.add(Tag::new("mstyle", &[("scriptlevel", "0")]).holds(vec![space("-0.167em")]));
                self.group(std::slice::from_ref(right), tag, font)
            }
            r"\skew" => {
                let child = children.first().ok_or(Unsupported)?;
                let kern = Node { token: r"\mkern".into(), attrs: node.attrs.clone(), ..Node::default() };
                let inner = [child.children.clone().ok_or(Unsupported)?, vec![kern]].concat();
                let braces = Node { token: BRACES.into(), children: Some(inner), ..Node::default() };
                let new = Node { token: child.token.clone(), children: Some(vec![braces]), ..Node::default() };
                self.group(&[new], tag, font)
            }
            name if commands::arrow(name).is_some() => children.iter().try_for_each(|child| {
                let attrs = [("width", "+0.833em"), ("lspace", "0.556em"), ("voffset", "-.2em"), ("height", "-.2em")];
                let padded = tag.add(Tag::new("mpadded", &attrs));
                self.group(std::slice::from_ref(child), padded, font)?;
                padded.add(Tag::new("mspace", &[("depth", ".25em")]));
                Ok(())
            }),
            _ => self.group(children, tag, font),
        }
    }

    fn table(&mut self, nodes: &[Node], table: &mut Tag, command: &str, alignment: &str) -> Result<()> {
        if nodes.is_empty() {
            return Ok(());
        }
        let alignment: Vec<char> = alignment.chars().collect();
        let is_numbered = command == r"\align";
        let has_pairs = matches!(command, r"\split" | r"\align" | r"\align*");
        // How many cells the row has, if the columns have an alignment.
        let mut column = 0;
        let new_cell = |column: &mut usize| {
            let align = (!alignment.is_empty()).then(|| alignment[*column % alignment.len()]);
            *column += usize::from(align.is_some());
            match align {
                Some('r') => Tag::new("mtd", &[("columnalign", "right")]),
                Some('l') => Tag::new("mtd", &[("columnalign", "left")]),
                Some('c') => Tag::new("mtd", &[("columnalign", "center")]),
                _ => Tag::new("mtd", &[]),
            }
        };
        let mut row = Tag::new("mtr", &[]);
        let mut cell = new_cell(&mut column);
        let (mut most_columns, mut rows) = (0, 0);
        let mut lines: Vec<&str> = Vec::new();
        // For each part of the cell, whether it is `\hfil`.
        let mut fills: Vec<bool> = Vec::new();
        let mut has_number = is_numbered;
        for node in nodes {
            match node.token.as_str() {
                BRACES => self.group(std::slice::from_ref(node), &mut cell, None)?,
                "&" => {
                    align(&mut cell, &mut fills);
                    row.add(std::mem::replace(&mut cell, new_cell(&mut column)));
                    if has_pairs && column % 2 == 0 {
                        cell.add(Tag::new("mi", &[]));
                    }
                }
                r"\\" | r"\cr" => {
                    align(&mut cell, &mut fills);
                    row.add(std::mem::take(&mut cell));
                    if has_number {
                        row.add(self.number());
                    }
                    has_number = is_numbered;
                    rows += 1;
                    most_columns = most_columns.max(column);
                    column = 0;
                    cell = new_cell(&mut column);
                    table.add(std::mem::replace(&mut row, Tag::new("mtr", &[])));
                }
                r"\nonumber" | r"\notag" => has_number = false,
                r"\hline" => lines.push("solid"),
                r"\hdashline" => lines.push("dashed"),
                r"\hfil" => fills.push(true),
                _ => {
                    if rows > lines.len() {
                        lines.push("none");
                    }
                    fills.push(false);
                    self.group(std::slice::from_ref(node), &mut cell, None)?;
                }
            }
        }
        most_columns = most_columns.max(column);
        if lines.iter().any(|line| *line != "none") {
            table.set("rowlines", lines.join(" "));
        }
        if !cell.children.is_empty() {
            row.add(cell);
            if has_number {
                row.add(self.number());
            }
            table.add(row);
        }
        if most_columns > 0 && matches!(command, r"\align" | r"\align*") {
            table.set("columnspacing", vec!["0em 2em"; most_columns / 2].join(" "));
        }
        Ok(())
    }

    /// A cell with the number of the equation.
    fn number(&mut self) -> Tag {
        self.equations += 1;
        Tag::new("mtd", &[]).holds(vec![Tag::new("mtext", &[]).says(format!("({})", self.equations))])
    }
}

/// Moves a cell to where `\hfil` pushes it.
fn align(cell: &mut Tag, fills: &mut Vec<bool>) {
    let fills = std::mem::take(fills);
    if let [first, .., last] = fills[..]
        && first != last
    {
        cell.set("columnalign", if first { "right" } else { "left" });
    }
}

/// The columns of a table without their lines, and the lines.
fn columns(alignment: &str) -> (String, String) {
    let mut out = String::new();
    let mut lines = Vec::new();
    if !alignment.contains('|') {
        return (alignment.to_owned(), String::new());
    }
    for column in alignment.chars() {
        if column == '|' {
            lines.push("solid");
        } else {
            out.push(column);
        }
        if out.len() == lines.len() + 2 {
            lines.push("none");
        }
    }
    (out, lines.join(" "))
}

/// The parts of a text that are inside and outside of `$…$`.
fn by_mode(text: &str) -> Vec<(String, bool)> {
    let mut out = Vec::new();
    let (mut part, mut is_math) = (String::new(), false);
    for found in pyext::re!(r"\\\$|\$|\\?[^\\$]+").find_all(text) {
        if found == "$" {
            out.push((std::mem::take(&mut part), is_math));
            is_math = !is_math;
        } else {
            part += found;
        }
    }
    if !part.is_empty() {
        out.push((part, is_math));
    }
    out
}

/// Adds the bracket before or after a matrix or a fraction.
fn add_bracket(node: &Node, parent: &mut Tag, is_before: bool) -> Result<()> {
    let mut add = |name: &str, attrs: &[(&'static str, &str)]| {
        let text = if symbol(name).is_some() { reference(name) } else { name.to_owned() };
        parent.add(Tag::new("mo", attrs).says(text));
    };
    let pick = |before, after| if is_before { before } else { after };
    let is_small = node.token == r"\tbinom";
    match node.token.as_str() {
        r"\pmatrix" | r"\pmod" | r"\pod" => add(pick(r"\lparen", r"\rparen"), &[]),
        r"\bmatrix" => add(pick(r"\lbrack", r"\rbrack"), &[]),
        r"\Bmatrix" => add(pick(r"\lbrace", r"\rbrace"), &[]),
        r"\vmatrix" => add(r"\vert", &[]),
        r"\Vmatrix" => add(r"\Vert", &[]),
        r"\skew" if !is_before => {
            let width = node.attrs.first().map(|(_, width)| width.as_str()).unwrap_or_default();
            parent.add(space(&format!("-{width}")));
        }
        r"\binom" | r"\dbinom" | r"\tbinom" | r"\frac" | r"\genfrac" => {
            let bracket = match &node.delimiter {
                Some(delimiter) => {
                    let bracket = delimiter.chars().nth(usize::from(!is_before)).ok_or(Unsupported)?;
                    (bracket != '.').then(|| bracket.to_string())
                }
                None if node.token.ends_with("binom") => Some(pick(r"\lparen", r"\rparen").to_owned()),
                None => None,
            };
            if let Some(bracket) = bracket {
                let is_inline = parent.attrs.iter().any(|(name, value)| *name == "displaystyle" && value == "false");
                let size = if is_inline || is_small { "1.2em" } else { "2.047em" };
                let text = if symbol(&bracket).is_some() { reference(&bracket) } else { bracket };
                parent.add(Tag::new("mo", &[("minsize", size), ("maxsize", size)]).says(text));
            }
        }
        _ => {}
    }
    Ok(())
}

/// A character, a number or a command without arguments.
fn character(node: &Node, font: Option<Font>) -> Tag {
    let token = node.token.as_str();
    let code = symbol(token);
    let text = |default: &str| code.map_or(default.to_owned(), |code| format!("&#x{code};"));
    let tag = |name| Tag::with(name, &node.attrs);
    let letters = font.and_then(|font| font.letters);
    let others = font.and_then(|font| font.others);
    let is_sign = code
        .and_then(|code| u32::from_str_radix(code, 16).ok())
        .is_some_and(|code| (0x2200..=0x22FF).contains(&code) || (0x2190..=0x21FF).contains(&code));
    if token == PRIMES {
        let count = node.text.as_deref().and_then(|text| text.parse().ok()).unwrap_or(0);
        return tag("mi").says("&#x02032;".repeat(count));
    }
    if token.starts_with(pyext::is_decimal) {
        return tag("mn").says(token).variant(others);
    }
    if commands::is_operator(token) {
        let mut tag = tag("mo").says(text(token));
        if token == r"\|" {
            tag.set("fence", "false");
        }
        if token == r"\smallint" {
            tag.set("largeop", "false");
        }
        if matches!(token, "(" | ")" | "[" | "]" | "|" | r"\|" | r"\{" | r"\}" | r"\surd") {
            tag.set("stretchy", "false");
            return tag.variant(font.and_then(|font| font.fences));
        }
        return tag.variant(others);
    }
    if is_sign {
        return tag("mo").says(text(token)).variant(others);
    }
    match token {
        r"\ " | "~" | r"\nobreakspace" | r"\space" => {
            return tag("mtext").says("&#x000A0;").variant(font.and_then(|font| font.text));
        }
        r"\not" => {
            return Tag::new("mpadded", &[("width", "0")]).holds(vec![Tag::new("mtext", &[]).says("&#x029F8;")]);
        }
        r"\mathstrut" | r"\strut" => {
            let bracket = Tag::new("mo", &[("stretchy", "false")]).says("&#x00028;");
            let phantom = Tag::new("mphantom", &[]).holds(vec![bracket]);
            return Tag::new("mpadded", &[("width", "0px")]).holds(vec![phantom]);
        }
        r"\idotsint" => {
            let signs = ["&#x0222B;", "&#x022EF;", "&#x0222B;"];
            return tag("mrow").holds(signs.map(|sign| Tag::new("mo", &[]).says(sign)).into());
        }
        r"\LaTeX" | r"\TeX" => return tag("mrow").holds(logo(token == r"\LaTeX", letters)),
        _ => {}
    }
    let with_limits = || {
        let mut tag = Tag::new("mo", &[("movablelimits", "true")]);
        node.attrs.iter().for_each(|(name, value)| tag.set(name, value.clone()));
        tag
    };
    if let Some(text) = commands::limit_text(token) {
        return with_limits().says(text).variant(others);
    }
    if let Some(name) = token.strip_prefix(r"\operatorname") {
        let limits = name.strip_prefix("withlimits").or_else(|| name.strip_prefix('*'));
        let mut inner = limits.unwrap_or(name).chars();
        inner.next();
        inner.next_back();
        return if limits.is_some() { with_limits() } else { tag("mo") }.says(inner.as_str());
    }
    let name = if commands::is_function(token) { &token[1..] } else { token };
    tag("mi").says(if token.starts_with('\\') { text(name) } else { token.to_owned() }).variant(letters)
}

/// The letters of the name of TeX or LaTeX.
fn logo(is_latex: bool, font: Option<&'static str>) -> Vec<Tag> {
    let letter = |letter: &str| Tag::new("mi", &[]).says(letter).variant(font);
    let row = |inner| Tag::new("mrow", &[]).holds(vec![inner]);
    let mut out = Vec::new();
    if is_latex {
        let style =
            Tag::new("mstyle", &[("displaystyle", "false"), ("scriptlevel", "1")]).holds(vec![row(letter("A"))]);
        let raised = [("height", "+.21ex"), ("depth", "-.21ex"), ("voffset", "+.21ex")];
        out.extend([letter("L"), space("-.325em"), Tag::new("mpadded", &raised).holds(vec![style]), space("-.17em")]);
    }
    let lowered = [("height", "-.5ex"), ("depth", "+.5ex"), ("voffset", "-.5ex")];
    out.extend([letter("T"), space("-.14em"), Tag::new("mpadded", &lowered).holds(vec![row(letter("E"))])]);
    out.extend([space("-.115em"), letter("X")]);
    out
}

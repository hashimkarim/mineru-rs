//! MathML as Office Math.

use std::collections::HashMap;
use std::fmt;
use std::sync::LazyLock;

use crate::{MAX_DEPTH, Result, Unsupported};

/// An element of Office Math.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Math {
    name: &'static str,
    /// The value of `m:val`.
    value: Option<String>,
    text: String,
    children: Vec<Math>,
}

/// How deep elements may lie in one another for lxml, with the two around them.
const MAX_LEVELS: usize = 255;

impl Math {
    fn new(name: &'static str, children: Vec<Math>) -> Math {
        Math { name, children, ..Math::default() }
    }

    fn value(name: &'static str, value: impl Into<String>) -> Math {
        Math { name, value: Some(value.into()), ..Math::default() }
    }

    fn text(text: impl Into<String>) -> Math {
        Math { name: "t", text: text.into(), ..Math::default() }
    }

    fn child(&self, name: &str) -> Option<usize> {
        self.children.iter().position(|child| child.name == name)
    }

    fn all_text(&self) -> String {
        self.children.iter().fold(self.text.clone(), |text, child| text + &child.all_text())
    }

    fn first_text(&mut self) -> Option<&mut Math> {
        self.children.iter_mut().find_map(|child| if child.name == "t" { Some(child) } else { child.first_text() })
    }

    fn depth(&self) -> usize {
        1 + self.children.iter().map(Math::depth).max().unwrap_or(0)
    }

    /// Hides the degree of roots that have none.
    fn complete_roots(&mut self) {
        if self.name == "rad" && self.child("deg").is_none() {
            let hidden = Math::new("radPr", vec![Math::value("degHide", "1")]);
            self.children.splice(0..0, [hidden, Math::new("deg", Vec::new())]);
        }
        self.children.iter_mut().for_each(Math::complete_roots);
    }

    /// Gives scripts without a base something to stand at.
    fn complete_bases(&mut self, name: &str) {
        if self.name == name
            && let Some(at) = self.child("e")
            && pyext::strip(&self.children[at].all_text()).is_empty()
        {
            let base = &mut self.children[at];
            match base.first_text() {
                Some(text) => text.text = "\u{200B}".into(),
                None => base.children.push(Math::new("r", vec![Math::text("\u{200B}")])),
            }
        }
        self.children.iter_mut().for_each(|child| child.complete_bases(name));
    }
}

impl fmt::Display for Math {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let escape = |text: &str| text.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;");
        write!(f, "<m:{}", self.name)?;
        if let Some(value) = &self.value {
            write!(f, " m:val=\"{}\"", escape(value).replace('"', "&quot;"))?;
        }
        // An empty text is written like no text.
        if self.text.is_empty() && self.children.is_empty() {
            return f.write_str("/>");
        }
        write!(f, ">{}", escape(&self.text))?;
        self.children.iter().try_for_each(|child| child.fmt(f))?;
        write!(f, "</m:{}>", self.name)
    }
}

/// MathML as an `m:oMath`.
pub fn convert(mathml: &str) -> Result<Math> {
    const TYPE: &str = "<!DOCTYPE math [ <!ENTITY pi \"&#x03C0;\"><!ENTITY ExponentialE \"&#x2147;\"><!ENTITY ee \"&#x2147;\">\
        <!ENTITY ImaginaryI \"&#x2148;\"><!ENTITY ii \"&#x2148;\"><!ENTITY gamma \"&#x03B3;\"><!ENTITY infin \"&#x221E;\">\
        <!ENTITY infty \"&#x221E;\"> ]>";
    let root = xml::parse(format!("{TYPE}{mathml}").as_bytes()).map_err(|_| Unsupported)?;
    let Item::Math(row) = Item::read(&root, 0)? else { return Err(Unsupported) };
    let mut math = Math::new("oMath", boxes(&row)?);
    if math.depth() > MAX_LEVELS {
        return Err(Unsupported);
    }
    math.complete_roots();
    ["sSup", "sSub", "sSubSup"].iter().for_each(|name| math.complete_bases(name));
    Ok(math)
}

/// An element of MathML.
enum Item {
    Math(Vec<Item>),
    Letters(Run),
    Number(Run),
    Operator(Run),
    Text(Run),
    Space(Run),
    Row(Vec<Item>),
    /// What only changes how a row looks.
    Styled(Vec<Item>),
    /// What belongs to an operator, or lies between brackets.
    Group(Vec<Item>),
    Root(Vec<Item>),
    RootOf(Vec<Item>),
    Fraction {
        has_line: bool,
        is_slanted: bool,
        parts: Vec<Item>,
    },
    Hidden(Vec<Item>),
    Framed(Vec<Item>),
    Fence {
        open: String,
        close: String,
        inner: Option<Box<Item>>,
    },
    Script(Script, Vec<Item>),
    Table(Vec<Item>),
    TableRow(Vec<Item>),
    Cell(Vec<Item>),
}

/// Text with its attributes.
struct Run {
    text: String,
    variant: Option<String>,
    attrs: Vec<(String, String)>,
}

#[derive(Clone, Copy, PartialEq)]
enum Script {
    Sub,
    Sup,
    Both,
    Under,
    Over,
    UnderOver,
}

/// What is known of an operator: from its text, and from its attributes.
struct Operator {
    is_fence: bool,
    is_stretchy: bool,
    is_large: bool,
    has_movable_limits: bool,
    is_accent: bool,
    form: String,
}

impl Run {
    fn operator(&self, form: &str) -> Operator {
        static OPERATORS: LazyLock<HashMap<(&str, &str), &str>> = LazyLock::new(|| {
            let lines = include_str!("data/operators.txt").lines().skip(1);
            let parts = lines.filter_map(|line| line.split_once('\t'));
            parts.filter_map(|(text, rest)| rest.split_once('\t').map(|(form, flags)| ((text, form), flags))).collect()
        });
        let text = pyext::strip(&self.text);
        let known = [form, "infix", "prefix", "postfix"]
            .into_iter()
            .find_map(|form| Some((form, *OPERATORS.get(&(text, form))?)));
        let (form, flags) = known.unwrap_or(("infix", ""));
        let attr = |name: &str| self.attrs.iter().find(|(key, _)| key == name).map(|(_, value)| value.as_str());
        let flag = |name, sign| attr(name).map_or(flags.contains(sign), |value| !matches!(value, "" | "false"));
        Operator {
            is_fence: flag("fence", 'f'),
            is_stretchy: flag("stretchy", 's'),
            is_large: flag("largeop", 'l'),
            has_movable_limits: flag("movablelimits", 'm'),
            is_accent: flag("accent", 'a'),
            form: attr("form").unwrap_or(form).to_owned(),
        }
    }

    /// The text without the marks that nobody sees.
    fn visible(&self) -> String {
        self.text.replace(['\u{2061}', '\u{2062}', '\u{2063}', '\u{2064}'], "")
    }

    /// The font, or this style if there is none.
    fn style(&self, default: &str) -> Vec<Math> {
        let Some(variant) = &self.variant else { return vec![Math::value("sty", default)] };
        let scripts = ["script", "fraktur", "sans-serif", "monospace", "double-struck", "roman"];
        let styles = [("bold-italic", "bi"), ("bold", "b"), ("italic", "i"), ("normal", "p")];
        let script = scripts.into_iter().find(|script| variant.contains(script));
        let style = styles.into_iter().find(|(name, _)| variant.contains(name)).map_or(default, |(_, style)| style);
        script.map(|script| Math::value("scr", script)).into_iter().chain([Math::value("sty", style)]).collect()
    }

    fn math(&self, style: Vec<Math>) -> Math {
        let style = (!style.is_empty()).then(|| Math::new("rPr", style));
        Math::new("r", style.into_iter().chain([Math::text(self.visible())]).collect())
    }
}

impl Script {
    fn parts(self) -> usize {
        if matches!(self, Script::Both | Script::UnderOver) { 3 } else { 2 }
    }
}

impl Item {
    fn read(element: &xml::Element, depth: usize) -> Result<Item> {
        if depth > MAX_DEPTH {
            return Err(Unsupported);
        }
        let name: &str = &element.name;
        if matches!(name, "mi" | "mn" | "mo" | "mtext" | "mspace") {
            if element.elements().next().is_some() {
                return Err(Unsupported);
            }
            let attrs = element.attrs.iter().map(|attr| (attr.name.to_string(), attr.value.clone())).collect();
            let variant = element.attr("mathvariant").map(str::to_owned);
            let run = Run { text: element.full_text(), variant, attrs };
            return Ok(match name {
                "mi" => Item::Letters(run),
                "mn" => Item::Number(run),
                "mo" => Item::Operator(run),
                "mtext" => Item::Text(run),
                _ => Item::Space(run),
            });
        }
        let inner = element.elements().map(|child| Item::read(child, depth + 1)).collect::<Result<Vec<_>>>()?;
        let script = |script: Script| {
            let is_nary = inner.first().is_some_and(Item::is_nary);
            let most = script.parts() + usize::from(is_nary);
            if inner.len() > most { Err(Unsupported) } else { Ok(script) }
        };
        Ok(match name {
            "math" => Item::Math(with_fences(inner)),
            "mrow" => Item::Row(with_fences(inner)),
            "mstyle" | "mpadded" => Item::Styled(with_fences(inner)),
            "msqrt" => Item::Root(with_fences(inner)),
            "mphantom" => Item::Hidden(with_fences(inner)),
            "menclose" => Item::Framed(with_fences(inner)),
            "mtd" => Item::Cell(with_fences(inner)),
            "mroot" if inner.len() <= 2 => Item::RootOf(inner),
            "mfrac" if inner.len() <= 2 => {
                let thickness = pyext::strip(element.attr("linethickness").unwrap_or_default());
                let has_line = !pyext::re!(r"^0[^0-9.]+$").is_match(thickness);
                Item::Fraction { has_line, is_slanted: element.attr("bevelled") == Some("true"), parts: inner }
            }
            "msub" => Item::Script(script(Script::Sub)?, inner),
            "msup" => Item::Script(script(Script::Sup)?, inner),
            "msubsup" => Item::Script(script(Script::Both)?, inner),
            "munder" => Item::Script(script(Script::Under)?, inner),
            "mover" => Item::Script(script(Script::Over)?, inner),
            "munderover" => Item::Script(script(Script::UnderOver)?, inner),
            "mtable" if inner.iter().all(|row| matches!(row, Item::TableRow(_))) => Item::Table(inner),
            "mtr" if inner.iter().all(|cell| matches!(cell, Item::Cell(_))) => Item::TableRow(inner),
            _ => return Err(Unsupported),
        })
    }

    /// Whether this is a sum or the like, which can have an operand.
    fn is_nary(&self) -> bool {
        let Item::Operator(run) = self else { return false };
        let operator = run.operator("infix");
        operator.is_large && operator.form == "prefix"
    }

    fn is_space(&self) -> bool {
        match self {
            Item::Text(_) | Item::Space(_) => true,
            Item::Row(inner) | Item::Styled(inner) | Item::Hidden(inner) => inner.iter().all(Item::is_space),
            _ => false,
        }
    }

    /// The only part of a row that is no space.
    fn core(&self) -> Option<&Item> {
        let (Item::Row(inner) | Item::Styled(inner)) = self else { return None };
        let mut parts = inner.iter().filter(|item| !item.is_space());
        parts.next().filter(|first| parts.next().is_none() && first.is_embellished())
    }

    /// Whether this can be an operator with something around it.
    fn is_embellished(&self) -> bool {
        match self {
            Item::Operator(_) | Item::Fraction { .. } | Item::Hidden(_) | Item::Script(..) => true,
            Item::Row(_) | Item::Styled(_) => self.core().is_some(),
            _ => false,
        }
    }

    /// The operator that this is.
    fn operator(&self) -> Option<&Run> {
        match self {
            Item::Operator(run) => Some(run),
            _ => match self.core() {
                Some(Item::Operator(run)) => Some(run),
                _ => None,
            },
        }
    }

    /// As it stands in another element.
    fn math(&self) -> Result<Vec<Math>> {
        let one = |math| Ok(vec![math]);
        Ok(match self {
            Item::Math(_) => return Err(Unsupported),
            Item::RootOf(parts) | Item::Fraction { parts, .. } if parts.len() < 2 => return Err(Unsupported),
            Item::Letters(run) => {
                let is_single = pyext::strip(&run.text).chars().count() == 1;
                vec![run.math(run.style(if is_single { "i" } else { "p" }))]
            }
            Item::Number(run) | Item::Operator(run) => vec![run.math(run.style("p"))],
            Item::Text(run) if run.variant.as_deref().is_none_or(|variant| variant == "normal") => {
                vec![run.math(vec![Math::new("nor", Vec::new())])]
            }
            Item::Text(run) => vec![run.math(run.style("p"))],
            Item::Space(run) => vec![run.math(Vec::new())],
            Item::Row(inner) | Item::Styled(inner) | Item::Cell(inner) | Item::Group(inner) => {
                return one(boxed(inner)?);
            }
            Item::Root(inner) => vec![Math::new("rad", vec![Math::new("e", vec![boxed(inner)?])])],
            Item::RootOf(parts) => {
                let base = parts[0].operand()?;
                vec![Math::new("rad", vec![Math::new("deg", parts[1].argument()?), base])]
            }
            Item::Fraction { has_line, is_slanted, parts } => {
                let kind = if !has_line { Some("noBar") } else { is_slanted.then_some("skw") };
                let mut children: Vec<Math> =
                    kind.map(|kind| Math::new("fPr", vec![Math::value("type", kind)])).into_iter().collect();
                children.extend([Math::new("num", parts[0].argument()?), Math::new("den", parts[1].argument()?)]);
                vec![Math::new("f", children)]
            }
            Item::Hidden(inner) => {
                let hidden = Math::new("phantPr", vec![Math::value("show", "0")]);
                vec![Math::new("phant", vec![hidden, Math::new("e", vec![boxed(inner)?])])]
            }
            Item::Framed(inner) => vec![Math::new("borderBox", vec![Math::new("e", vec![boxed(inner)?])])],
            Item::Fence { open, close, inner } => {
                let marks = Math::new("dPr", vec![Math::value("begChr", open), Math::value("endChr", close)]);
                let inner = inner.as_ref().map_or(Ok(Vec::new()), |inner| inner.math())?;
                vec![Math::new("d", vec![marks, Math::new("e", inner)])]
            }
            Item::Script(script, parts) => vec![script_math(*script, parts)?],
            Item::Table(rows) => {
                let cells = |row: &Item| if let Item::TableRow(cells) = row { cells.len() } else { 0 };
                let most = rows.iter().map(cells).max().unwrap_or(0);
                let row = |row: &Item| {
                    let mut math = row.math()?;
                    let missing = Math::new("e", vec![boxed(&[])?]);
                    math[0].children.extend(vec![missing; most - cells(row)]);
                    Ok(math.remove(0))
                };
                vec![Math::new("m", rows.iter().map(row).collect::<Result<_>>()?)]
            }
            Item::TableRow(cells) => {
                vec![Math::new("mr", cells.iter().map(Item::operand).collect::<Result<_>>()?)]
            }
        })
    }

    /// As an argument of another element.
    fn argument(&self) -> Result<Vec<Math>> {
        if let Item::Group(inner) = self { boxes(inner) } else { self.math() }
    }

    /// As the base or the operand of another element.
    fn operand(&self) -> Result<Math> {
        Ok(Math::new("e", self.argument()?))
    }
}

fn boxes(inner: &[Item]) -> Result<Vec<Math>> {
    Ok(inner.iter().map(Item::math).collect::<Result<Vec<_>>>()?.concat())
}

fn boxed(inner: &[Item]) -> Result<Math> {
    Ok(Math::new("box", vec![Math::new("e", boxes(inner)?)]))
}

fn script_math(script: Script, parts: &[Item]) -> Result<Math> {
    let count = script.parts();
    if parts.len() == count + 1
        && let Item::Operator(run) = &parts[0]
        && parts[0].is_nary()
    {
        let is_at_side = matches!(script, Script::Sub | Script::Sup | Script::Both);
        let place = if is_at_side && !run.operator("infix").has_movable_limits { "subSup" } else { "undOvr" };
        let sign = Math::new("naryPr", vec![Math::value("chr", run.visible()), Math::value("limLoc", place)]);
        let (sub, sup) = match script {
            Script::Sub | Script::Under => (parts[1].argument()?, Vec::new()),
            Script::Sup | Script::Over => (Vec::new(), parts[1].argument()?),
            Script::Both | Script::UnderOver => (parts[1].argument()?, parts[2].argument()?),
        };
        return Ok(Math::new(
            "nary",
            vec![sign, Math::new("sub", sub), Math::new("sup", sup), parts[count].operand()?],
        ));
    }
    if parts.len() != count {
        return Err(Unsupported);
    }
    let base = parts[0].operand()?;
    let accent = |place| {
        let Item::Operator(run) = &parts[1] else { return None };
        let operator = run.operator("infix");
        (operator.is_stretchy && operator.is_accent)
            .then(|| Math::new("groupChrPr", vec![Math::value("chr", run.visible()), Math::value("pos", place)]))
    };
    let first = |name| -> Result<Math> { Ok(Math::new(name, parts[1].argument()?)) };
    Ok(match script {
        Script::Sub => Math::new("sSub", vec![base, first("sub")?]),
        Script::Sup => Math::new("sSup", vec![base, first("sup")?]),
        Script::Both => Math::new("sSubSup", vec![base, first("sub")?, Math::new("sup", parts[2].argument()?)]),
        Script::Under => match accent("bot") {
            Some(accent) => Math::new("groupChr", vec![accent, base]),
            None => Math::new("limLow", vec![base, first("lim")?]),
        },
        Script::Over => match accent("top") {
            Some(accent) => Math::new("groupChr", vec![accent, base]),
            None => Math::new("limUpp", vec![base, first("lim")?]),
        },
        Script::UnderOver => {
            let over = Math::new("limUpp", vec![base, Math::new("lim", parts[2].argument()?)]);
            Math::new("limLow", vec![Math::new("e", vec![over]), first("lim")?])
        }
    })
}

/// A sum or a bracket that waits for what belongs to it.
struct Pending {
    base: Item,
    inner: Vec<Item>,
}

impl Pending {
    fn finish(mut self) -> Item {
        if !self.inner.is_empty() {
            match &mut self.base {
                Item::Fence { inner, .. } => *inner = Some(Box::new(Item::Group(self.inner))),
                Item::Script(_, parts) => parts.push(Item::Group(self.inner)),
                _ => {}
            }
        }
        self.base
    }
}

/// Puts what is between brackets, or after a sum, into them.
fn with_fences(items: Vec<Item>) -> Vec<Item> {
    let mut parts = items.iter().enumerate().filter(|(_, item)| !item.is_space()).map(|(at, _)| at);
    let Some(first) = parts.next() else { return items };
    let Some(last) = parts.next_back() else { return items };
    let mut row = Row { items: Vec::new(), pending: Vec::new(), kept: None };
    let mut after = Vec::new();
    for (at, item) in items.into_iter().enumerate() {
        if at < first {
            row.items.push(item);
        } else if at <= last {
            row.add(
                item,
                if at == first {
                    "prefix"
                } else if at == last {
                    "postfix"
                } else {
                    "infix"
                },
            );
        } else {
            after.push(item);
        }
    }
    while let Some(pending) = row.pending.pop() {
        row.push(pending.finish());
    }
    let mut out = row.kept.unwrap_or(row.items);
    out.extend(after);
    out
}

struct Row {
    items: Vec<Item>,
    /// The innermost comes last.
    pending: Vec<Pending>,
    /// What was there before a bracket that closes nothing. Python loses all
    /// that comes after it.
    kept: Option<Vec<Item>>,
}

impl Row {
    fn push(&mut self, item: Item) {
        match self.pending.last_mut() {
            Some(pending) => pending.inner.push(item),
            None => self.items.push(item),
        }
    }

    fn add(&mut self, item: Item, form: &str) {
        if let Item::Script(script, parts) = &item
            && parts.len() <= script.parts() + 1
            && parts.first().is_some_and(Item::is_nary)
        {
            self.pending.push(Pending { base: item, inner: Vec::new() });
            return;
        }
        let Some(run) = item.operator() else { return self.push(item) };
        let operator = run.operator(form);
        if !(operator.is_fence && operator.is_stretchy) {
            return self.push(item);
        }
        let is_open = self.pending.iter().any(|pending| matches!(pending.base, Item::Fence { .. }));
        match operator.form.as_str() {
            "postfix" => self.close(run.text.clone()),
            "infix" if is_open => self.close(run.text.clone()),
            "prefix" | "infix" => {
                let base = Item::Fence { open: run.text.clone(), close: String::new(), inner: None };
                self.pending.push(Pending { base, inner: Vec::new() });
            }
            _ => self.push(item),
        }
    }

    fn close(&mut self, sign: String) {
        while let Some(mut pending) = self.pending.pop() {
            let is_fence = if let Item::Fence { close, .. } = &mut pending.base {
                *close = sign.clone();
                true
            } else {
                false
            };
            self.push(pending.finish());
            if is_fence {
                return;
            }
        }
        let items = std::mem::take(&mut self.items);
        self.kept.get_or_insert(items);
    }
}

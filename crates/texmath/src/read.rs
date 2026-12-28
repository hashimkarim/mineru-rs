//! LaTeX as a tree of commands and their arguments.

use crate::commands::{self, MATRICES};
use crate::{MAX_DEPTH, Unsupported};

/// What several arguments make: a group in braces.
pub const BRACES: &str = "{}";
/// A subscript and a superscript.
pub const BOTH: &str = "_^";
/// Many primes; their number is in the text.
pub const PRIMES: &str = "multiprimes";

#[derive(Clone, Debug, Default)]
pub struct Node {
    /// A command, a character or a number.
    pub token: String,
    pub children: Option<Vec<Node>>,
    /// The brackets of a command.
    pub delimiter: Option<String>,
    /// The columns of a table.
    pub alignment: Option<String>,
    pub text: Option<String>,
    pub attrs: Vec<(&'static str, String)>,
    pub place: Option<Place>,
}

/// Where a script goes that would otherwise be at the side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    Limits,
    NoLimits,
    /// On an `\overbrace`.
    Over,
    /// Under an `\underbrace`.
    Under,
}

impl Node {
    fn new(token: &str) -> Node {
        Node { token: token.into(), ..Node::default() }
    }

    fn with(token: &str, children: Vec<Node>) -> Node {
        Node { children: Some(children), ..Node::new(token) }
    }

    fn child(&self, at: usize) -> Option<&Node> {
        self.children.as_ref()?.get(at)
    }

    /// The token, or the first one in braces.
    fn unwrapped(&self) -> Result<String> {
        match &self.children {
            Some(children) if self.token == BRACES => Ok(children.first().ok_or(Fault::Other)?.token.clone()),
            _ => Ok(self.token.clone()),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Fault {
    /// The formula ends where something is needed.
    Empty,
    Other,
}

impl From<Fault> for Unsupported {
    fn from(_: Fault) -> Self {
        Unsupported
    }
}

type Result<T> = std::result::Result<T, Fault>;

pub fn read(latex: &str, is_block: bool) -> crate::Result<Vec<Node>> {
    let mut reader = Reader { tokens: tokens(latex).into_iter(), depth: 0 };
    Ok(reader.walk(None, 0, is_block)?)
}

const UNITS: [&str; 12] = ["in", "mm", "cm", "pt", "em", "ex", "pc", "bp", "dd", "cc", "sp", "mu"];

/// The parts of a formula. An error counts only if the reader gets there.
fn tokens(latex: &str) -> Vec<Result<String>> {
    let form = pyext::re!(concat!(
        r"(?P<comment>%[^\n]+)|(?P<letter>[a-zA-Z])|(?P<script>[_^])(?P<script_digit>\d)",
        r"|(?P<dimension>-?\d+(?:\.\d+)?\s*(?:in|mm|cm|pt|em|ex|pc|bp|dd|cc|sp|mu))",
        r"|(?P<number>\d+(?:\.\d+)?)|(?P<decimal>\.\d*)|(?P<escaped>\\[\\\[\]{}\s!,:>;|_%\#$&])",
        r"|(?P<environment>\\(?:begin|end)\s*\{[a-zA-Z]+\*?\})",
        r"|(?P<operator>\\operatorname(?:withlimits|\*)?\s*\{[a-zA-Z\s*]+\*?\s*\})",
        r"|(?P<text>\\(?:cla(?:p|ss)|color(?!box)|emph|fbox|hbox|href|llap|mbox|rlap|style|tag\*?",
        r"|text(?:bf|color|it|md|normal|rm|sf|tt|up)?|underbar))\s*\{(?P<text_inside>[^}]*)\}",
        r"|(?P<fraction>\\[cdt]?frac)\s*(?P<above>[.\d])\s*(?P<below>[.\d])?",
        r"|(?P<font>\\math(?!ring|bin|close|inner|op|open|ord|punct|rel|strut)[a-z]+)(?P<open>\{)(?P<inside>[a-zA-Z])(?P<close>\})",
        r"|(?P<verb>\\verb(?P<sign>.)(?P<verb_inside>.*?)(?P=sign))|(?P<command>\\[a-zA-Z]+)|(?P<char>\S)",
    ));
    let mut out = Vec::new();
    for found in form.captures_all(latex) {
        let parts: Vec<&str> = found.iter().skip(1).flatten().map(|part| part.as_str()).collect();
        if parts[0].starts_with(r"\verb") {
            // The command, the sign around the text, and the text.
            out.push(Ok(r"\verb".to_owned()));
            out.push(parts.get(2).map(|text| (*text).to_owned()).ok_or(Fault::Other));
            continue;
        }
        if parts[0].starts_with(r"\math")
            && !commands::NOT_FONTS.contains(&parts[0])
            && let Some(code) = commands::symbol(&parts.concat())
        {
            out.push(Ok(format!("&#x{code};")));
            continue;
        }
        for part in parts {
            if part.starts_with('%') {
                break;
            }
            let is_length = UNITS.iter().any(|unit| part.ends_with(unit)) && part.starts_with(pyext::is_digit);
            let is_name = [r"\begin", r"\end", r"\operatorname"].iter().any(|start| part.starts_with(start));
            out.push(Ok(if is_length || is_name { part.replace(' ', "") } else { part.to_owned() }));
        }
    }
    out
}

/// How the group goes on after a node.
enum Step {
    Counted,
    /// The limit is not looked at.
    Uncounted,
    /// The node took all there was.
    Last,
}

struct Reader {
    tokens: std::vec::IntoIter<Result<String>>,
    depth: usize,
}

impl Reader {
    fn next(&mut self) -> Result<String> {
        self.tokens.next().unwrap_or(Err(Fault::Other))
    }

    /// What follows until `end`, which is the last node then, or until there
    /// are `limit` nodes, if it is not 0.
    fn walk(&mut self, end: Option<&str>, limit: usize, is_block: bool) -> Result<Vec<Node>> {
        self.depth += 1;
        if self.depth > MAX_DEPTH {
            return Err(Fault::Other);
        }
        let mut group = Vec::new();
        let mut has_tokens = false;
        while let Some(token) = self.tokens.next() {
            let token = token?;
            has_tokens = true;
            if Some(token.as_str()) == end {
                let delimiter = if token == r"\right" { Some(self.next()?) } else { None };
                group.push(Node { delimiter, ..Node::new(&token) });
                break;
            }
            match self.node(token, &mut group, end, is_block)? {
                Step::Last => break,
                Step::Counted if limit > 0 && group.len() >= limit => break,
                Step::Counted | Step::Uncounted => {}
            }
        }
        self.depth -= 1;
        if has_tokens { Ok(group) } else { Err(Fault::Empty) }
    }

    /// Up to `limit` arguments.
    fn arguments(&mut self, end: Option<&str>, limit: usize) -> Result<Vec<Node>> {
        self.walk(end, limit, false)
    }

    fn argument(&mut self, end: Option<&str>) -> Result<Node> {
        self.arguments(end, 1)?.into_iter().next().ok_or(Fault::Other)
    }

    /// All up to `end`, without it, and `end` itself if it is there.
    fn rest(&mut self, end: Option<&str>) -> Result<(Vec<Node>, Option<Node>)> {
        let mut nodes = self.walk(end, 0, false)?;
        let last = nodes.pop_if(|last| Some(last.token.as_str()) == end);
        Ok((nodes, last))
    }

    /// What is up to a closing bracket, or to the end without the last node.
    fn option(&mut self, close: &str) -> Result<Vec<Node>> {
        let mut nodes = self.walk(Some(close), 0, false)?;
        nodes.pop();
        Ok(nodes)
    }

    /// Adds what a token starts to the group.
    fn node(&mut self, token: String, group: &mut Vec<Node>, end: Option<&str>, is_block: bool) -> Result<Step> {
        let node = match token.as_str() {
            r"\right" => return Err(Fault::Other),
            r"\middle" if end != Some(r"\right") => return Err(Fault::Other),
            r"\left" => {
                let delimiter = Some(self.next()?);
                let children = self.walk(Some(r"\right"), 0, false)?;
                if children.last().is_none_or(|last| last.token != r"\right") {
                    return Err(Fault::Other);
                }
                Node { delimiter, ..Node::with(&token, children) }
            }
            "{" => {
                let (children, _) = self.rest(Some("}"))?;
                Node::with(BRACES, children)
            }
            "_" | "^" => self.script(&token, group, end, is_block)?,
            "'" => prime(group.pop().unwrap_or_default())?,
            name if commands::has_two_parameters(name) => {
                let mut children = self.arguments(end, 2)?;
                if matches!(name, r"\overset" | r"\stackrel" | r"\underset") {
                    children.reverse();
                }
                Node::with(name, children)
            }
            name if commands::has_one_parameter(name) => Node::with(name, self.arguments(end, 1)?),
            r"\not" => {
                let next = match self.argument(end) {
                    Ok(next) => next,
                    Err(Fault::Empty) => {
                        group.push(Node::new(&token));
                        return Ok(Step::Counted);
                    }
                    Err(Fault::Other) => return Err(Fault::Other),
                };
                let negated = next.token.strip_prefix('\\').map(|name| format!(r"\n{name}"));
                match negated.filter(|name| commands::symbol(name).is_some()) {
                    Some(name) => group.push(Node::new(&name)),
                    None => group.extend([Node::new(&token), next]),
                }
                return Ok(Step::Uncounted);
            }
            name if commands::arrow(name).is_some() => {
                let mut children = self.arguments(end, 1)?;
                if children.first().ok_or(Fault::Other)?.token == "[" {
                    children = vec![Node::with(BRACES, self.option("]")?)];
                    children.extend(self.arguments(end, 1)?);
                }
                Node::with(name, children)
            }
            r"\hskip" | r"\hspace" | r"\kern" | r"\mkern" | r"\mskip" | r"\mspace" => {
                let width = self.argument(end)?.unwrapped()?;
                Node { attrs: vec![("width", width)], ..Node::new(&token) }
            }
            r"\raise" | r"\lower" | r"\moveleft" | r"\moveright" => {
                let by = self.arguments(end, 1)?.first().map_or(Ok("0".to_owned()), Node::unwrapped)?;
                let children = self.arguments(end, 1)?;
                let attrs = match token.as_str() {
                    r"\raise" => {
                        vec![("voffset", by.clone()), ("height", format!("+{by}")), ("depth", format!("-{by}"))]
                    }
                    r"\lower" => {
                        vec![("voffset", format!("-{by}")), ("height", format!("-{by}")), ("depth", format!("+{by}"))]
                    }
                    r"\moveleft" => vec![("lspace", format!("-{by}"))],
                    _ => vec![("lspace", by)],
                };
                Node { attrs, ..Node::with(&token, children) }
            }
            r"\rule" => {
                let (width, height) = (self.argument(end)?.unwrapped()?, self.argument(end)?.unwrapped()?);
                Node { attrs: vec![("width", width), ("height", height)], ..Node::new(&token) }
            }
            r"\smash" => {
                let mut children = self.arguments(end, 1)?;
                let mut names = ["height", "depth"].as_slice();
                if children.first().ok_or(Fault::Other)?.token == "[" {
                    match self.option("]")?.first().map(|node| node.token.as_str()) {
                        Some("b") => names = &["depth"],
                        Some("t") => names = &["height"],
                        _ => {}
                    }
                    children = self.arguments(end, 1)?;
                }
                let attrs = names.iter().map(|name| (*name, "0px".to_owned())).collect();
                Node { attrs, ..Node::with(&token, children) }
            }
            r"\textcolor" => {
                let attrs = vec![("mathcolor", self.next()?)];
                Node { attrs, ..Node::with(r"\color", self.arguments(end, 1)?) }
            }
            r"\colorbox" | r"\fcolorbox" => {
                let mut texts = Vec::new();
                for _ in 0..if token == r"\fcolorbox" { 3 } else { 2 } {
                    let children = self.argument(end)?.children.unwrap_or_default();
                    texts.push(children.iter().map(|child| child.token.as_str()).collect::<String>());
                }
                let text = texts.pop();
                let names = ["mathbackground", "border-color"].into_iter();
                // The first colour is that of the border, if there is one.
                Node { attrs: names.zip(texts.into_iter().rev()).collect(), text, ..Node::new(&token) }
            }
            r"\color" => {
                let attrs = vec![("mathcolor", self.next()?)];
                let (children, last) = self.rest(end)?;
                group.push(Node { attrs, ..Node::with(&token, children) });
                group.extend(last);
                return Ok(Step::Last);
            }
            r"\leftroot" | r"\uproot" => {
                self.arguments(end, 1)?;
                return Ok(Step::Uncounted);
            }
            r"\mathchoice" => {
                let mut choices = self.arguments(end, 4)?;
                let at = if is_block { 0 } else { 1 };
                if at >= choices.len() {
                    return Err(Fault::Other);
                }
                let mut choice = choices.swap_remove(at);
                match choice.children.take_if(|children| !children.is_empty()) {
                    Some(children) => group.extend(children),
                    None => group.push(choice),
                }
                return Ok(Step::Uncounted);
            }
            r"\class" | r"\style" => {
                let attrs = vec![(if token == r"\class" { "class" } else { "style" }, self.next()?)];
                Node { attrs, ..self.argument(end)? }
            }
            name if commands::has_text(name) => Node { text: Some(self.next()?), ..Node::new(name) },
            r"\href" => {
                let attrs = vec![("href", self.next()?)];
                Node { attrs, ..Node::with(&token, self.arguments(end, 1)?) }
            }
            r"\above" | r"\atop" | r"\abovewithdelims" | r"\atopwithdelims" | r"\brace" | r"\brack" | r"\choose"
            | r"\over" => {
                self.fraction(&token, group, end)?;
                return Ok(Step::Last);
            }
            r"\sqrt" => {
                let mut next = self.argument(None)?;
                let mut root = Vec::new();
                if next.token == "[" {
                    root = self.option("]")?;
                    next = self.argument(None)?;
                }
                match joined(root) {
                    Some(root) => Node::with(r"\root", vec![next, root]),
                    None => Node::with(&token, vec![next]),
                }
            }
            r"\root" => {
                let root = joined(self.option(r"\of")?).unwrap_or_else(|| Node::with(BRACES, Vec::new()));
                Node::with(&token, vec![self.argument(None)?, root])
            }
            name if MATRICES.contains(&name) => {
                let (mut children, last) = self.rest(end)?;
                if let [Node { token, children: Some(inner), .. }] = children.as_mut_slice()
                    && token == BRACES
                    && !inner.is_empty()
                {
                    children = std::mem::take(inner);
                }
                let step = if last.is_some() { Step::Last } else { Step::Counted };
                group.push(Node { alignment: Some(String::new()), ..Node::with(name, children) });
                group.extend(last);
                return Ok(step);
            }
            r"\genfrac" => {
                let delimiter = Some(self.delimiters()?);
                let [thickness, style] = exactly(self.arguments(end, 2)?)?;
                let style = match style.unwrapped()?.as_str() {
                    "0" => r"\displaystyle",
                    "1" => r"\textstyle",
                    "2" => r"\scriptstyle",
                    "3" => r"\scriptscriptstyle",
                    _ => return Err(Fault::Other),
                };
                let attrs = vec![("linethickness", thickness.unwrapped()?)];
                let children = self.arguments(end, 2)?;
                group.extend([Node::new(style), Node { delimiter, attrs, ..Node::with(&token, children) }]);
                return Ok(Step::Last);
            }
            r"\sideset" => {
                let [left, right, operator] = exactly(self.arguments(end, 3)?)?;
                let operator = Node {
                    attrs: vec![("movablelimits", "false".into())],
                    children: operator.children,
                    ..Node::new(&operator.token)
                };
                let side = |script: Node, base: Node| -> Result<Node> {
                    let (token, scripts) = scripts_of(script)?;
                    Ok(Node::with(&token, [vec![base], scripts].concat()))
                };
                let left = side(left, Node::with(r"\vphantom", vec![operator.clone()]))?;
                Node::with(&token, vec![left, side(right, operator)?])
            }
            r"\skew" => {
                let [width, child] = exactly(self.arguments(end, 2)?)?;
                let width = width.unwrapped()?;
                if width.is_empty() || !pyext::all(&width, pyext::is_digit) {
                    return Err(Fault::Other);
                }
                let width: f64 = pyext::parse_float(&width).ok_or(Fault::Other)?;
                Node { attrs: vec![("width", format!("{:.3}em", 0.0555 * width))], ..Node::with(&token, vec![child]) }
            }
            name if name.starts_with(r"\begin") => self.environment(name, is_block)?,
            _ => Node { token, ..Node::default() },
        };
        group.push(node);
        Ok(Step::Counted)
    }

    /// Two brackets as one text.
    fn delimiters(&mut self) -> Result<String> {
        let mut out = String::new();
        for _ in 0..2 {
            out += self.next()?.trim_start_matches('\\');
        }
        Ok(out)
    }

    fn script(&mut self, token: &str, group: &mut Vec<Node>, end: Option<&str>, is_block: bool) -> Result<Node> {
        let mut previous = group.pop().unwrap_or_default();
        let is_prime = |node: &Node| node.child(1).is_some_and(|child| child.token == r"\prime");
        if token == previous.token && (token == "_" || previous.child(1).is_some() && !is_prime(&previous)) {
            return Err(Fault::Other);
        }
        let mut place = None;
        if matches!(previous.token.as_str(), r"\limits" | r"\nolimits") {
            place = Some(if previous.token == r"\limits" { Place::Limits } else { Place::NoLimits });
            previous = group.pop().filter(|node| node.token.starts_with('\\')).ok_or(Fault::Other)?;
        } else if is_block && matches!(previous.token.as_str(), r"\sum" | r"\prod") {
            place = Some(Place::Limits);
        }
        let is_script = previous.children.is_some() && matches!(previous.token.as_str(), "_" | "^");
        if is_script && (token != previous.token || is_prime(&previous)) {
            let children = self.arguments(end, 1)?;
            let mut old = previous.children.unwrap_or_default();
            let (name, children) = if token == "_" {
                if old.len() < 2 {
                    return Err(Fault::Other);
                }
                let above = old.swap_remove(1);
                old.truncate(1);
                (BOTH, [old, children, vec![above]].concat())
            } else if previous.token == "_" {
                (BOTH, [old, children].concat())
            } else {
                let prime = old.swap_remove(1);
                old.truncate(1);
                old.push(Node::with(BRACES, [vec![prime], children].concat()));
                ("^", old)
            };
            return Ok(Node { place: previous.place, ..Node::with(name, children) });
        }
        if is_script && token == previous.token {
            // Python looks at the second child, which is not there.
            return Err(Fault::Other);
        }
        let children = self.arguments(end, 1).map_err(|_| Fault::Other)?;
        place = match previous.token.as_str() {
            r"\overbrace" => Some(Place::Over),
            r"\underbrace" => Some(Place::Under),
            _ => place,
        };
        Ok(Node { place, ..Node::with(token, [vec![previous], children].concat()) })
    }

    /// `… \over …`: what is before it and all that follows.
    fn fraction(&mut self, token: &str, group: &mut Vec<Node>, end: Option<&str>) -> Result<()> {
        let delimiter = match token {
            r"\abovewithdelims" | r"\atopwithdelims" => Some(self.delimiters()?),
            r"\brace" => Some("{}".to_owned()),
            r"\brack" => Some("[]".to_owned()),
            r"\choose" => Some("()".to_owned()),
            _ => None,
        };
        let attrs = match token {
            r"\above" | r"\abovewithdelims" => vec![("linethickness", self.argument(end)?.unwrapped()?)],
            r"\over" => Vec::new(),
            _ => vec![("linethickness", "0".to_owned())],
        };
        let (below, last) = self.rest(end)?;
        let empty = |nodes: Vec<Node>| match joined(nodes) {
            None if matches!(token, r"\brace" | r"\brack") => Ok(Node::with(BRACES, Vec::new())),
            joined => joined.ok_or(Fault::Other),
        };
        let children = vec![empty(std::mem::take(group))?, empty(below)?];
        group.push(Node { attrs, delimiter, ..Node::with(r"\frac", children) });
        group.extend(last);
        Ok(())
    }

    /// `\begin{…}` to its end.
    fn environment(&mut self, token: &str, is_block: bool) -> Result<Node> {
        let mut name = token.split_once('{').ok_or(Fault::Other)?.1.chars();
        name.next_back();
        let name = name.as_str();
        let end = format!(r"\end{{{name}}}");
        let mut children = self.walk(Some(&end), 0, is_block)?;
        if children.pop().is_some_and(|last| last.token != end) {
            return Err(Fault::Other);
        }
        let is_column = |node: &Node| "lcr|".contains(&node.token);
        let mut alignment = String::new();
        match children.first() {
            Some(first) if first.token == "[" => {
                let close = children.iter().position(|node| node.token == "]").unwrap_or(children.len());
                let columns = &children[1..close];
                if !columns.iter().all(is_column) {
                    return Err(Fault::Other);
                }
                alignment = columns.iter().map(|node| node.token.as_str()).collect();
                children.drain(..children.len().min(close + 1));
            }
            Some(Node { token, children: Some(columns), .. }) if token == BRACES && columns.iter().all(is_column) => {
                alignment = columns.iter().map(|node| node.token.as_str()).collect();
                children.remove(0);
            }
            _ => {}
        }
        Ok(Node { alignment: Some(alignment), ..Node::with(&format!("\\{name}"), children) })
    }
}

/// Several nodes as one group.
fn joined(mut nodes: Vec<Node>) -> Option<Node> {
    if nodes.len() > 1 { Some(Node::with(BRACES, nodes)) } else { nodes.pop() }
}

fn exactly<const N: usize>(nodes: Vec<Node>) -> Result<[Node; N]> {
    nodes.try_into().map_err(|_| Fault::Other)
}

/// The sign and the scripts of `{_a^b}`.
fn scripts_of(node: Node) -> Result<(String, Vec<Node>)> {
    if node.token != BRACES {
        return Err(Fault::Other);
    }
    let first = node.children.and_then(|children| children.into_iter().next());
    Ok(match first {
        Some(Node { token, children: Some(mut children), .. })
            if (2..=3).contains(&children.len()) && matches!(token.as_str(), "_" | "^" | BOTH) =>
        {
            children.remove(0);
            (token, children)
        }
        _ => (String::new(), Vec::new()),
    })
}

/// `'` after a node.
fn prime(previous: Node) -> Result<Node> {
    let is_script = previous.token == "^" && previous.child(1).is_some();
    if is_script {
        let mut children = previous.children.unwrap_or_default();
        let old = &children[1];
        let more = |count: usize| Node { text: Some(count.to_string()), ..Node::new(PRIMES) };
        let new = match old.token.as_str() {
            r"\prime" => Node::new(r"\dprime"),
            r"\dprime" => Node::new(r"\trprime"),
            r"\trprime" => Node::new(r"\qprime"),
            r"\qprime" => more(5),
            PRIMES => more(old.text.as_deref().and_then(|text| text.parse().ok()).unwrap_or(0) + 1),
            _ => return Err(Fault::Other),
        };
        children.truncate(1);
        children.push(new);
        return Ok(Node::with("^", children));
    }
    let prime = Node::new(r"\prime");
    Ok(match previous {
        Node { token, children: Some(children), place, .. } if token == "_" => {
            Node { place, ..Node::with(BOTH, [children, vec![prime]].concat()) }
        }
        previous => Node::with("^", vec![previous, prime]),
    })
}

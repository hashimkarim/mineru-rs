//! The mapping from Word's styles to HTML elements, and its small language.

use std::sync::OnceLock;

use regex::Regex;

use crate::document::Level;
use crate::html::Tag;

const DEFAULT: &str = "
p.Heading1 => h1:fresh
p.Heading2 => h2:fresh
p.Heading3 => h3:fresh
p.Heading4 => h4:fresh
p.Heading5 => h5:fresh
p.Heading6 => h6:fresh
p[style-name='Heading 1'] => h1:fresh
p[style-name='Heading 2'] => h2:fresh
p[style-name='Heading 3'] => h3:fresh
p[style-name='Heading 4'] => h4:fresh
p[style-name='Heading 5'] => h5:fresh
p[style-name='Heading 6'] => h6:fresh
p.Heading => h1:fresh
p[style-name='Heading'] => h1:fresh
r[style-name='Strong'] => strong
p[style-name='footnote text'] => p:fresh
r[style-name='footnote reference'] =>
p[style-name='endnote text'] => p:fresh
r[style-name='endnote reference'] =>
p[style-name='annotation text'] => p:fresh
r[style-name='annotation reference'] =>
p[style-name='Footnote'] => p:fresh
r[style-name='Footnote anchor'] =>
p[style-name='Endnote'] => p:fresh
r[style-name='Endnote anchor'] =>
p:unordered-list(1) => ul > li:fresh
p:unordered-list(2) => ul|ol > li > ul > li:fresh
p:unordered-list(3) => ul|ol > li > ul|ol > li > ul > li:fresh
p:unordered-list(4) => ul|ol > li > ul|ol > li > ul|ol > li > ul > li:fresh
p:unordered-list(5) => ul|ol > li > ul|ol > li > ul|ol > li > ul|ol > li > ul > li:fresh
p:ordered-list(1) => ol > li:fresh
p:ordered-list(2) => ul|ol > li > ol > li:fresh
p:ordered-list(3) => ul|ol > li > ul|ol > li > ol > li:fresh
p:ordered-list(4) => ul|ol > li > ul|ol > li > ul|ol > li > ol > li:fresh
p:ordered-list(5) => ul|ol > li > ul|ol > li > ul|ol > li > ul|ol > li > ol > li:fresh
r[style-name='Hyperlink'] =>
p[style-name='Normal'] => p:fresh
p.Body => p:fresh
p[style-name='Body'] => p:fresh
";

/// What a style applies to, apart from its name.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Kind {
    Paragraph,
    Run,
    Table,
    Bold,
    Italic,
    Underline,
    Strikethrough,
    AllCaps,
    SmallCaps,
    Highlight,
    CommentReference,
    Break,
}

/// How a style's name is compared, in upper case.
#[derive(Clone, PartialEq, Debug)]
enum Name {
    Equal(String),
    Start(String),
}

#[derive(Clone, PartialEq, Debug)]
struct Matcher {
    kind: Kind,
    id: Option<String>,
    name: Option<Name>,
    level: Option<Level>,
    /// The colour of a highlight or the type of a break.
    value: Option<String>,
}

/// The elements to wrap something in; `None` drops it.
pub type HtmlPath = Option<Vec<Tag>>;

#[derive(Clone, PartialEq, Debug)]
pub struct Style {
    matcher: Matcher,
    pub path: HtmlPath,
}

/// What styles are looked up by.
#[derive(Default)]
pub struct Subject<'a> {
    pub id: Option<&'a str>,
    pub name: Option<&'a str>,
    pub level: Option<&'a Level>,
    pub value: Option<&'a str>,
}

pub struct StyleMap(Vec<Style>);

impl StyleMap {
    /// The styles the document brings along, then the usual ones.
    pub fn new(embedded: &str) -> StyleMap {
        StyleMap(read(embedded).chain(read(DEFAULT)).collect())
    }

    pub fn find(&self, kind: Kind, subject: &Subject) -> Option<&Style> {
        self.0.iter().find(|s| s.matcher.matches(kind, subject))
    }
}

impl Matcher {
    fn matches(&self, kind: Kind, subject: &Subject) -> bool {
        self.kind == kind
            && self.id.as_deref().is_none_or(|id| subject.id == Some(id))
            && self.level.as_ref().is_none_or(|l| subject.level == Some(l))
            && self.value.as_deref().is_none_or(|v| subject.value == Some(v))
            && self.name.as_ref().is_none_or(|name| {
                subject.name.map(str::to_uppercase).is_some_and(|other| match name {
                    Name::Equal(name) => other == *name,
                    Name::Start(name) => other.starts_with(name),
                })
            })
    }
}

/// Lines that cannot be understood are left out.
fn read(text: &str) -> impl Iterator<Item = Style> {
    let lines = text.split('\n').map(pyext::strip).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.filter_map(|line| Tokens::new(line).style())
}

#[derive(Clone, Copy, PartialEq, Debug)]
enum Type {
    Identifier,
    Symbol,
    Space,
    String,
    Integer,
    Unknown,
    End,
}

struct Tokens<'a> {
    tokens: Vec<(Type, &'a str)>,
    at: usize,
}

impl<'a> Tokens<'a> {
    fn new(line: &'a str) -> Self {
        static RULES: OnceLock<Vec<(Type, Regex)>> = OnceLock::new();
        let rules = RULES.get_or_init(|| {
            let rule = |t, r: &str| (t, Regex::new(&format!("^(?:{r})")).unwrap());
            vec![
                rule(Type::Identifier, r"(?:[a-zA-Z\-_]|\\.)(?:(?:[a-zA-Z\-_]|\\.)|[0-9])*"),
                rule(Type::Symbol, r":|>|=>|\^=|=|\(|\)|\[|\]|\||!|\."),
                rule(Type::Space, r"\s+"),
                rule(Type::String, r"'(?:\\(?:.|$)|[^'\\])*'"),
                rule(Type::Unknown, r"'(?:\\(?:.|$)|[^'\\])*"),
                rule(Type::Integer, r"[0-9]+"),
                rule(Type::Unknown, r"."),
            ]
        });
        let (mut tokens, mut rest) = (Vec::new(), line);
        while let Some((kind, found)) = rules.iter().find_map(|(t, r)| Some((*t, r.find(rest)?.as_str()))) {
            tokens.push((kind, found));
            rest = &rest[found.len()..];
        }
        tokens.push((Type::End, ""));
        Tokens { tokens, at: 0 }
    }

    fn next(&mut self, kind: Type) -> Option<&'a str> {
        let (found, text) = self.tokens[self.at];
        (found == kind).then(|| {
            self.at = (self.at + 1).min(self.tokens.len() - 1);
            text
        })
    }

    /// Goes past the tokens if they come next.
    fn skip(&mut self, wanted: &[(Type, &str)]) -> bool {
        let is_next = self.tokens[self.at..].len() >= wanted.len() && self.tokens[self.at..].starts_with(wanted);
        self.at += if is_next { wanted.len() } else { 0 };
        is_next
    }

    fn symbol(&mut self, symbol: &str) -> bool {
        self.skip(&[(Type::Symbol, symbol)])
    }

    fn word(&mut self, word: &str) -> bool {
        self.skip(&[(Type::Identifier, word)])
    }

    fn identifier(&mut self) -> Option<String> {
        self.next(Type::Identifier).map(unescape)
    }

    fn string(&mut self) -> Option<String> {
        self.next(Type::String).map(|s| unescape(&s[1..s.len() - 1]))
    }

    fn style(&mut self) -> Option<Style> {
        let matcher = self.matcher()?;
        self.next(Type::Space)?;
        self.symbol("=>").then_some(())?;
        self.next(Type::Space);
        let path = if self.symbol("!") { None } else { Some(self.path()?) };
        self.next(Type::End)?;
        Some(Style { matcher, path })
    }

    fn matcher(&mut self) -> Option<Matcher> {
        let kind = match self.next(Type::Identifier)? {
            "p" => Kind::Paragraph,
            "r" => Kind::Run,
            "table" => Kind::Table,
            "b" => Kind::Bold,
            "i" => Kind::Italic,
            "u" => Kind::Underline,
            "strike" => Kind::Strikethrough,
            "all-caps" => Kind::AllCaps,
            "small-caps" => Kind::SmallCaps,
            "highlight" => Kind::Highlight,
            "comment-reference" => Kind::CommentReference,
            "br" => Kind::Break,
            _ => return None,
        };
        let mut matcher = Matcher { kind, id: None, name: None, level: None, value: None };
        match kind {
            Kind::Paragraph | Kind::Run | Kind::Table => {
                if self.symbol(".") {
                    matcher.id = Some(self.identifier()?);
                }
                if self.symbol("[") {
                    self.word("style-name").then_some(())?;
                    let is_start = !self.symbol("=");
                    (!is_start || self.symbol("^=")).then_some(())?;
                    let name = self.string()?.to_uppercase();
                    matcher.name = Some(if is_start { Name::Start(name) } else { Name::Equal(name) });
                    self.symbol("]").then_some(())?;
                }
                if kind == Kind::Paragraph && self.symbol(":") {
                    let is_ordered = match self.next(Type::Identifier)? {
                        "ordered-list" => true,
                        "unordered-list" => false,
                        _ => return None,
                    };
                    self.symbol("(").then_some(())?;
                    let index = self.next(Type::Integer)?.parse::<i64>().ok()? - 1;
                    self.symbol(")").then_some(())?;
                    matcher.level = Some(Level { index: index.to_string(), is_ordered });
                }
            }
            Kind::Highlight if self.symbol("[") => matcher.value = Some(self.setting("color")?),
            Kind::Break => {
                self.symbol("[").then_some(())?;
                let value = self.setting("type")?;
                matcher.value = Some(value).filter(|v| ["line", "page", "column"].contains(&v.as_str()));
                matcher.value.as_ref()?;
            }
            _ => {}
        }
        Some(matcher)
    }

    /// The rest of `[name='value']`.
    fn setting(&mut self, name: &str) -> Option<String> {
        (self.word(name) && self.symbol("=")).then_some(())?;
        let value = self.string()?;
        self.symbol("]").then_some(value)
    }

    fn path(&mut self) -> Option<Vec<Tag>> {
        let mut tags = Vec::new();
        if self.tokens[self.at].0 != Type::Identifier {
            return Some(tags);
        }
        loop {
            tags.push(self.tag()?);
            let is_child =
                self.tokens[self.at].0 == Type::Space && self.tokens.get(self.at + 1) == Some(&(Type::Symbol, ">"));
            if !is_child {
                return Some(tags);
            }
            self.at += 2;
            self.next(Type::Space)?;
        }
    }

    fn tag(&mut self) -> Option<Tag> {
        let mut tag = Tag { names: vec![self.identifier()?], ..Tag::default() };
        while self.symbol("|") {
            tag.names.push(self.identifier()?);
        }
        loop {
            if self.symbol("[") {
                let name = self.identifier()?;
                self.symbol("=").then_some(())?;
                let value = self.string()?;
                self.symbol("]").then_some(())?;
                tag.attrs.insert(name, value);
            } else if self.symbol(".") {
                let class = self.identifier()?;
                let classes = tag.attrs.entry("class".to_string()).or_default();
                *classes = if classes.is_empty() { class } else { format!("{classes} {class}") };
            } else {
                break;
            }
        }
        tag.is_collapsible = !self.skip(&[(Type::Symbol, ":"), (Type::Identifier, "fresh")]);
        if self.skip(&[(Type::Symbol, ":"), (Type::Identifier, "separator")]) {
            self.symbol("(").then_some(())?;
            tag.separator = Some(self.string()?);
            self.symbol(")").then_some(())?;
        }
        Some(tag)
    }
}

fn unescape(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        let is_escaped = c == '\\';
        out.push(match (is_escaped, if is_escaped { chars.next() } else { Some(c) }) {
            (true, Some('n')) => '\n',
            (true, Some('r')) => '\r',
            (true, Some('t')) => '\t',
            (_, Some(c)) => c,
            (_, None) => '\\',
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_default_style_is_understood() {
        let lines = DEFAULT.lines().filter(|l| !l.is_empty()).count();
        assert_eq!(read(DEFAULT).count(), lines);
    }

    #[test]
    fn language() {
        let map = StyleMap::new("p[style-name^='Quo'] => div.a.b[id='x\\'y'] > p:fresh:separator('-')\nbad\nu => !");
        let find = |kind, name| map.find(kind, &Subject { name, ..Subject::default() });
        let path = find(Kind::Paragraph, Some("quote")).unwrap().path.clone().unwrap();
        assert_eq!(path[0].attrs["class"], "a b");
        assert_eq!(path[0].attrs["id"], "x'y");
        assert_eq!(path[1].separator.as_deref(), Some("-"));
        assert_eq!(find(Kind::Underline, None).unwrap().path, None);
    }
}

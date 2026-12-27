//! The engine of `re`: CPython's syntax and meaning, on a backtracking matcher.
//!
//! Positions are indices of code points, or of bytes for patterns over bytes.
//! Text is matched as bytes if it is ASCII and as `char`s otherwise.

use crate::casefix::EXTRA_CASES;
use crate::text;

pub const IGNORECASE: u32 = 2;
pub const LOCALE: u32 = 4;
pub const MULTILINE: u32 = 8;
pub const DOTALL: u32 = 16;
pub const UNICODE: u32 = 32;
pub const VERBOSE: u32 = 64;
pub const DEBUG: u32 = 128;
pub const ASCII: u32 = 256;

const TYPE_FLAGS: u32 = ASCII | LOCALE | UNICODE;
const GLOBAL_FLAGS: u32 = DEBUG;
const MANY: usize = u32::MAX as usize;
const NONE: usize = usize::MAX;

pub struct Error {
    pub message: String,
    pub at: usize,
    /// `OverflowError` and `ValueError` instead of `re.error`.
    pub kind: ErrorKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorKind {
    Pattern,
    Overflow,
    Value,
}

type P<V> = Result<V, Error>;

// ---- characters ------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Kind {
    Digit,
    Space,
    Word,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Category {
    kind: Kind,
    ascii: bool,
    not: bool,
}

fn as_char(c: u32) -> char {
    text::chr(c).unwrap_or('\0')
}

fn is_word(c: u32, ascii: bool) -> bool {
    if c < 128 {
        (c as u8).is_ascii_alphanumeric() || c == b'_' as u32
    } else {
        !ascii && !(0xD800..0xE000).contains(&c) && pyext::is_alnum(as_char(c))
    }
}

impl Category {
    fn has(self, c: u32) -> bool {
        let yes = match self.kind {
            Kind::Word => is_word(c, self.ascii),
            Kind::Digit if c < 128 => (c as u8).is_ascii_digit(),
            Kind::Digit => !self.ascii && pyext::category(as_char(c)) == "Nd" && !(0xD800..0xE000).contains(&c),
            Kind::Space if c < 128 => matches!(c, 9..=13 | 32) || (!self.ascii && matches!(c, 28..=31)),
            Kind::Space => !self.ascii && !(0xD800..0xE000).contains(&c) && pyext::is_space(as_char(c)),
        };
        yes != self.not
    }
}

/// `str.lower` of one character, for those that Unicode 15 has.
pub fn lower(c: u32) -> u32 {
    if c < 128 {
        return (c as u8).to_ascii_lowercase() as u32;
    }
    if c == 0x130 {
        return 0x69;
    }
    simple(c, |ch| {
        let mut l = ch.to_lowercase();
        (l.next(), l.next())
    })
}

fn upper(c: u32) -> u32 {
    simple(c, |ch| {
        let mut l = ch.to_uppercase();
        (l.next(), l.next())
    })
}

fn simple(c: u32, map: impl Fn(char) -> (Option<char>, Option<char>)) -> u32 {
    let ch = as_char(c);
    match map(ch) {
        (Some(l), None) if l != ch && pyext::category(l) != "Cn" && pyext::category(ch) != "Cn" => l as u32,
        _ => c,
    }
}

fn extra(c: u32) -> &'static [u32] {
    EXTRA_CASES.binary_search_by_key(&c, |e| e.0).map_or(&[], |i| EXTRA_CASES[i].1)
}

thread_local! {
    /// For a lowercase character, the characters whose lowercase it is.
    static RAISED: std::collections::HashMap<u32, Vec<u32>> = {
        let mut m = std::collections::HashMap::<u32, Vec<u32>>::new();
        for c in 0..0x1E944u32 {
            let l = lower(c);
            if l != c {
                m.entry(l).or_default().push(c);
            }
        }
        m
    };
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Case {
    Exact,
    Ascii,
    Unicode,
}

#[derive(Clone, PartialEq, Debug)]
struct Set {
    not: bool,
    ranges: Vec<(u32, u32)>,
    categories: Vec<Category>,
    case: Case,
    /// The answers for the first 256 characters.
    low: [u64; 4],
}

impl Set {
    fn new(not: bool, ranges: Vec<(u32, u32)>, categories: Vec<Category>, case: Case) -> Set {
        let mut s = Set { not, ranges, categories, case, low: [0; 4] };
        for c in 0..256 {
            if s.slow(c) {
                s.low[c as usize / 64] |= 1 << (c % 64);
            }
        }
        s
    }

    fn within(&self, c: u32) -> bool {
        self.ranges.iter().any(|(a, b)| *a <= c && c <= *b)
    }

    fn slow(&self, c: u32) -> bool {
        let yes = match self.case {
            Case::Exact => self.within(c) || self.categories.iter().any(|k| k.has(c)),
            Case::Ascii => {
                let up = if (97..=122).contains(&c) { c - 32 } else { c };
                let low = if (65..=90).contains(&c) { c + 32 } else { c };
                self.within(low) || self.within(up) || self.categories.iter().any(|k| k.has(low))
            }
            Case::Unicode => {
                let l = lower(c);
                let from = |l: u32| {
                    (lower(l) == l && self.within(l))
                        || RAISED.with(|m| m.get(&l).is_some_and(|all| all.iter().any(|x| self.within(*x))))
                };
                from(l)
                    || extra(l).iter().any(|x| from(*x))
                    || (l > 0xFFFF && self.within(upper(l)))
                    || self.categories.iter().any(|k| k.has(l))
            }
        };
        yes != self.not
    }

    #[inline]
    fn has(&self, c: u32) -> bool {
        if c < 256 { self.low[c as usize / 64] >> (c % 64) & 1 == 1 } else { self.slow(c) }
    }
}

// ---- parsing ---------------------------------------------------------------

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum At {
    Start,
    LineStart,
    End,
    LineEnd,
    TextEnd,
    Boundary { ascii: bool, not: bool },
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Greed {
    Greedy,
    Lazy,
    Possessive,
}

#[derive(Clone, PartialEq, Debug)]
enum Node {
    Lit(u32),
    NotLit(u32),
    /// `.`, and whether it matches a line break.
    Any(bool),
    Set(Box<Set>),
    At(At),
    /// A group, numbered or with flags of its own.
    Group(Option<usize>, Vec<Node>),
    Branch(Vec<Vec<Node>>),
    Repeat(usize, usize, Greed, Vec<Node>),
    /// With the width of a lookbehind.
    Look {
        behind: Option<usize>,
        not: bool,
        body: Vec<Node>,
    },
    Atomic(Vec<Node>),
    Ref(usize, Case),
    IfGroup(usize, Vec<Node>, Vec<Node>),
}

/// What an item can be before it is known whether it stands in a set.
enum Item {
    One(u32),
    Many(Category),
}

struct Parser<'a> {
    source: &'a [u32],
    text: bool,
    index: usize,
    next: Option<(u32, Option<u32>)>,
    flags: u32,
    names: Vec<(String, usize)>,
    /// The width range of each group once it is closed.
    groups: Vec<Option<(usize, usize)>>,
    /// Groups known when the outermost lookbehind began.
    behind: Option<usize>,
    waiting: Vec<(usize, usize)>,
    /// A lookbehind has no fixed width, which CPython finds after parsing.
    loose: bool,
}

fn shown(chars: &[u32]) -> String {
    chars.iter().map(|c| as_char(*c)).collect()
}

fn quoted(s: &str) -> String {
    pyext::str_repr(s)
}

fn is(c: Option<(u32, Option<u32>)>, x: char) -> bool {
    c == Some((x as u32, None))
}

fn digit(c: Option<(u32, Option<u32>)>, radix: u32) -> Option<u32> {
    match c {
        Some((c, None)) if c < 128 => (c as u8 as char).to_digit(radix),
        _ => None,
    }
}

impl Parser<'_> {
    fn step(&mut self) -> P<()> {
        let Some(&c) = self.source.get(self.index) else {
            self.next = None;
            return Ok(());
        };
        self.index += 1;
        self.next = Some((c, None));
        if c == '\\' as u32 {
            let Some(&d) = self.source.get(self.index) else {
                return Err(Error {
                    message: "bad escape (end of pattern)".into(),
                    at: self.source.len() - 1,
                    kind: ErrorKind::Pattern,
                });
            };
            self.index += 1;
            self.next = Some((c, Some(d)));
        }
        Ok(())
    }

    fn get(&mut self) -> P<Option<(u32, Option<u32>)>> {
        let c = self.next;
        self.step()?;
        Ok(c)
    }

    fn eat(&mut self, c: char) -> P<bool> {
        if !is(self.next, c) {
            return Ok(false);
        }
        self.step()?;
        Ok(true)
    }

    fn tell(&self) -> usize {
        self.index - self.next.map_or(0, |(_, d)| 1 + d.is_some() as usize)
    }

    fn fail<V>(&self, message: impl Into<String>, back: usize) -> P<V> {
        let mut message = message.into();
        if !self.text {
            message = message
                .chars()
                .map(|c| if c.is_ascii() { c.to_string() } else { format!("\\x{:02x}", c as u32) })
                .collect();
        }
        Err(Error { message, at: self.tell().saturating_sub(back), kind: ErrorKind::Pattern })
    }

    fn until(&mut self, end: char, what: &str) -> P<String> {
        let mut out = String::new();
        loop {
            let c = self.next;
            self.step()?;
            match c {
                None if out.is_empty() => return self.fail(format!("missing {what}"), 0),
                None => return self.fail(format!("missing {end}, unterminated name"), out.chars().count()),
                Some((c, None)) if c == end as u32 => {
                    if out.is_empty() {
                        return self.fail(format!("missing {what}"), 1);
                    }
                    return Ok(out);
                }
                Some((c, d)) => {
                    out.push(as_char(c));
                    out.extend(d.map(as_char));
                }
            }
        }
    }

    fn check_name(&self, name: &str, back: usize) -> P<()> {
        if !crate::strs::is_identifier(name) || !(self.text || name.is_ascii()) {
            return self.fail(format!("bad character in group name {}", quoted(name)), name.chars().count() + back);
        }
        Ok(())
    }

    fn digits(&mut self, most: usize, radix: u32) -> P<Vec<u32>> {
        let mut out = vec![];
        while out.len() < most
            && let Some(d) = digit(self.next, radix)
        {
            out.push(d);
            self.step()?;
        }
        Ok(out)
    }

    fn category(&self, c: u32) -> Option<Category> {
        let (kind, not) = match char::from_u32(c)? {
            'd' => (Kind::Digit, false),
            'D' => (Kind::Digit, true),
            's' => (Kind::Space, false),
            'S' => (Kind::Space, true),
            'w' => (Kind::Word, false),
            'W' => (Kind::Word, true),
            _ => return None,
        };
        Some(Category { kind, ascii: self.is_ascii(), not })
    }

    fn is_ascii(&self) -> bool {
        !self.text || self.flags & ASCII != 0
    }

    fn case(&self) -> Case {
        if self.flags & IGNORECASE == 0 {
            Case::Exact
        } else if self.is_ascii() {
            Case::Ascii
        } else {
            Case::Unicode
        }
    }

    /// The escapes that mean the same in and out of a set.
    fn code(&mut self, e: u32, in_set: bool) -> P<Item> {
        let from = self.tell() - 2;
        let len = |p: &Self| p.tell() - from;
        let so_far = |p: &Self| shown(&p.source[from..p.tell()]);
        let c = char::from_u32(e).unwrap_or('\0');
        Ok(Item::One(match c {
            'a' => 7,
            'f' => 12,
            'n' => 10,
            'r' => 13,
            't' => 9,
            'v' => 11,
            '\\' => 92,
            'b' if in_set => 8,
            'x' | 'u' | 'U' if c == 'x' || self.text => {
                let want = match c {
                    'x' => 2,
                    'u' => 4,
                    _ => 8,
                };
                let d = self.digits(want, 16)?;
                if d.len() != want {
                    return self.fail(format!("incomplete escape {}", so_far(self)), len(self));
                }
                let n = d.iter().fold(0u64, |n, d| n * 16 + *d as u64);
                if n > 0x10FFFF {
                    return self.fail(format!("bad escape {}", so_far(self)), len(self));
                }
                n as u32
            }
            'N' if self.text => {
                if !self.eat('{')? {
                    return self.fail("missing {", 0);
                }
                let name = self.until('}', "character name")?;
                return self.fail(format!("undefined character name {}", quoted(&name)), name.chars().count() + 4);
            }
            '0'..='7' if in_set || c == '0' => {
                let mut n = e - 48;
                for d in self.digits(2, 8)? {
                    n = n * 8 + d;
                }
                if n > 0o377 {
                    return self
                        .fail(format!("octal escape value {} outside of range 0-0o377", so_far(self)), len(self));
                }
                n
            }
            c if c.is_ascii_alphanumeric() => return self.fail(format!("bad escape {}", so_far(self)), len(self)),
            _ => e,
        }))
    }

    fn set_escape(&mut self, e: u32) -> P<Item> {
        match self.category(e) {
            Some(c) => Ok(Item::Many(c)),
            None => self.code(e, true),
        }
    }

    fn escape(&mut self, e: u32) -> P<Node> {
        if let Some(c) = self.category(e) {
            return Ok(Node::Set(Box::new(Set::new(false, vec![], vec![c], Case::Exact))));
        }
        let ascii = self.is_ascii();
        match char::from_u32(e) {
            Some('A') => return Ok(Node::At(At::Start)),
            Some('Z') => return Ok(Node::At(At::TextEnd)),
            Some('b') => return Ok(Node::At(At::Boundary { ascii, not: false })),
            Some('B') => return Ok(Node::At(At::Boundary { ascii, not: true })),
            Some('1'..='9') => {
                let from = self.tell() - 2;
                let mut n = e - 48;
                if let Some(d) = digit(self.next, 10) {
                    self.step()?;
                    if n < 8
                        && d < 8
                        && let Some(f) = digit(self.next, 8)
                    {
                        self.step()?;
                        let c = (n * 8 + d) * 8 + f;
                        if c > 0o377 {
                            return self.fail(
                                format!(
                                    "octal escape value {} outside of range 0-0o377",
                                    shown(&self.source[from..self.tell()])
                                ),
                                self.tell() - from,
                            );
                        }
                        return Ok(self.literal(c));
                    }
                    n = n * 10 + d;
                }
                let len = self.tell() - from;
                if n as usize >= self.groups.len() {
                    return self.fail(format!("invalid group reference {n}"), len - 1);
                }
                return self.reference(n as usize, len);
            }
            _ => {}
        }
        match self.code(e, false)? {
            Item::One(c) => Ok(self.literal(c)),
            Item::Many(_) => unreachable!("categories came first"),
        }
    }

    fn reference(&mut self, group: usize, len: usize) -> P<Node> {
        if self.groups.get(group).is_some_and(Option::is_none) {
            return self.fail("cannot refer to an open group", len);
        }
        self.check_behind(group)?;
        Ok(Node::Ref(group, self.case()))
    }

    fn check_behind(&self, group: usize) -> P<()> {
        if let Some(known) = self.behind {
            if self.groups.get(group).is_some_and(Option::is_none) || group >= self.groups.len() {
                return self.fail("cannot refer to an open group", 0);
            }
            if group >= known {
                return self.fail("cannot refer to group defined in the same lookbehind subpattern", 0);
            }
        }
        Ok(())
    }

    fn cased(&self, c: u32) -> bool {
        match self.case() {
            Case::Exact => false,
            Case::Ascii => c < 128 && (c as u8).is_ascii_alphabetic(),
            Case::Unicode => lower(c) != c || upper(c) != c || !extra(c).is_empty(),
        }
    }

    fn literal(&self, c: u32) -> Node {
        if self.cased(c) {
            Node::Set(Box::new(Set::new(false, vec![(c, c)], vec![], self.case())))
        } else {
            Node::Lit(c)
        }
    }

    fn branches(&mut self, nested: usize) -> P<Vec<Node>> {
        let mut all = vec![];
        let whole = self.flags;
        loop {
            all.push(self.sequence(nested + 1, nested == 0 && all.is_empty())?);
            if !self.eat('|')? {
                break;
            }
            // Global flags count from the start; flags of the group too.
            if nested > 0 {
                self.flags = whole;
            }
        }
        if all.len() == 1 {
            return Ok(all.remove(0));
        }
        let mut out = vec![];
        while let Some(first) = all[0].first().cloned()
            && all.iter().all(|b| b.first() == Some(&first))
            && !has_group(&first)
        {
            all.iter_mut().for_each(|b| {
                b.remove(0);
            });
            out.push(first);
        }
        // Single characters make a set.
        let mut set: Option<Set> = None;
        for b in &all {
            let (ranges, categories, case) = match &b[..] {
                [Node::Lit(c)] => (vec![(*c, *c)], vec![], None),
                [Node::Set(s)] if !s.not => (s.ranges.clone(), s.categories.clone(), Some(s.case)),
                _ => {
                    out.push(Node::Branch(all));
                    return Ok(out);
                }
            };
            let have = set.get_or_insert_with(|| Set::new(false, vec![], vec![], Case::Exact));
            match case {
                Some(c) if have.case == Case::Exact && have.ranges.is_empty() && have.categories.is_empty() => {
                    have.case = c
                }
                Some(c) if c == have.case => {}
                None if have.case == Case::Exact => {}
                _ => {
                    out.push(Node::Branch(all));
                    return Ok(out);
                }
            }
            have.ranges.extend(ranges);
            have.categories.extend(categories);
        }
        if let Some(s) = set {
            out.push(Node::Set(Box::new(Set::new(false, s.ranges, s.categories, s.case))));
        }
        Ok(out)
    }

    fn sequence(&mut self, nested: usize, first: bool) -> P<Vec<Node>> {
        let mut out: Vec<Node> = vec![];
        while let Some((c, escaped)) = self.next {
            if escaped.is_none() && (c == '|' as u32 || c == ')' as u32) {
                break;
            }
            self.step()?;
            if let Some(e) = escaped {
                let n = self.escape(e)?;
                out.push(n);
                continue;
            }
            let ch = char::from_u32(c).unwrap_or('\0');
            if self.flags & VERBOSE != 0 {
                if matches!(ch, ' ' | '\t' | '\n' | '\r' | '\x0b' | '\x0c') {
                    continue;
                }
                if ch == '#' {
                    loop {
                        let c = self.get()?;
                        if c.is_none() || is(c, '\n') {
                            break;
                        }
                    }
                    continue;
                }
            }
            match ch {
                '[' => {
                    let n = self.set()?;
                    out.push(n);
                }
                '?' | '*' | '+' | '{' => self.repeat(ch, &mut out)?,
                '.' => out.push(Node::Any(self.flags & DOTALL != 0)),
                '(' => self.group(nested, first, &mut out)?,
                '^' => out.push(Node::At(if self.flags & MULTILINE != 0 { At::LineStart } else { At::Start })),
                '$' => out.push(Node::At(if self.flags & MULTILINE != 0 { At::LineEnd } else { At::End })),
                _ => out.push(self.literal(c)),
            }
        }
        Ok(out)
    }

    fn set(&mut self) -> P<Node> {
        let here = self.tell() - 1;
        let not = self.eat('^')?;
        let (mut ranges, mut categories) = (vec![], vec![]);
        loop {
            let from = self.tell();
            let Some((c, escaped)) = self.get()? else {
                return self.fail("unterminated character set", self.tell() - here);
            };
            if escaped.is_none() && c == ']' as u32 && !(ranges.is_empty() && categories.is_empty()) {
                break;
            }
            let one = match escaped {
                Some(e) => self.set_escape(e)?,
                None => Item::One(c),
            };
            let this = shown(&self.source[from..from + 1 + escaped.is_some() as usize]);
            if self.eat('-')? {
                let Some((c, escaped)) = self.get()? else {
                    return self.fail("unterminated character set", self.tell() - here);
                };
                if escaped.is_none() && c == ']' as u32 {
                    match one {
                        Item::One(c) => ranges.push((c, c)),
                        Item::Many(c) => categories.push(c),
                    }
                    ranges.push((45, 45));
                    break;
                }
                let two = match escaped {
                    Some(e) => self.set_escape(e)?,
                    None => Item::One(c),
                };
                let that = shown(&[Some(c), escaped].into_iter().flatten().collect::<Vec<_>>());
                match (one, two) {
                    (Item::One(a), Item::One(b)) if a <= b => ranges.push((a, b)),
                    _ => {
                        return self.fail(
                            format!("bad character range {this}-{that}"),
                            this.chars().count() + 1 + that.chars().count(),
                        );
                    }
                }
            } else {
                match one {
                    Item::One(c) => ranges.push((c, c)),
                    Item::Many(c) => categories.push(c),
                }
            }
        }
        ranges.sort_unstable();
        ranges.dedup();
        if let ([(a, b)], []) = (&ranges[..], &categories[..])
            && a == b
            && !self.cased(*a)
        {
            return Ok(if not { Node::NotLit(*a) } else { Node::Lit(*a) });
        }
        Ok(Node::Set(Box::new(Set::new(not, ranges, categories, self.case()))))
    }

    fn repeat(&mut self, ch: char, out: &mut Vec<Node>) -> P<()> {
        let here = self.tell();
        let (mut min, mut max) = match ch {
            '?' => (0, 1),
            '+' => (1, MANY),
            _ => (0, MANY),
        };
        if ch == '{' {
            if is(self.next, '}') {
                out.push(Node::Lit(c_of('{')));
                return Ok(());
            }
            let number = |d: &[u32]| d.iter().fold(0usize, |n, d| n.saturating_mul(10).saturating_add(*d as usize));
            let lo = self.digits(usize::MAX, 10)?;
            let hi = if self.eat(',')? { self.digits(usize::MAX, 10)? } else { lo.clone() };
            if !self.eat('}')? {
                out.push(Node::Lit(c_of('{')));
                self.index = here;
                return self.step();
            }
            if number(&lo) >= MANY || number(&hi) >= MANY {
                return Err(Error {
                    message: "the repetition number is too large".into(),
                    at: 0,
                    kind: ErrorKind::Overflow,
                });
            }
            if !lo.is_empty() {
                min = number(&lo);
            }
            if !hi.is_empty() {
                max = number(&hi);
                if max < min {
                    return self.fail("min repeat greater than max repeat", self.tell() - here);
                }
            }
        }
        match out.last() {
            None | Some(Node::At(_)) => return self.fail("nothing to repeat", self.tell() - here + 1),
            Some(Node::Repeat(..)) => return self.fail("multiple repeat", self.tell() - here + 1),
            _ => {}
        }
        let body = match out.pop() {
            Some(Node::Group(None, body)) => body,
            Some(n) => vec![n],
            None => vec![],
        };
        let greed = if self.eat('?')? {
            Greed::Lazy
        } else if self.eat('+')? {
            Greed::Possessive
        } else {
            Greed::Greedy
        };
        out.push(Node::Repeat(min, max, greed, body));
        Ok(())
    }

    fn close(&mut self, start: usize) -> P<()> {
        if self.eat(')')? { Ok(()) } else { self.fail("missing ), unterminated subpattern", self.tell() - start) }
    }

    fn group(&mut self, nested: usize, first: bool, out: &mut Vec<Node>) -> P<()> {
        let start = self.tell() - 1;
        let outside = self.flags;
        let mut capture = true;
        let mut atomic = false;
        let mut name = None;
        if self.eat('?')? {
            let Some((c, escaped)) = self.get()? else { return self.fail("unexpected end of pattern", 0) };
            let whole = shown(&[Some(c), escaped].into_iter().flatten().collect::<Vec<_>>());
            let ch = if escaped.is_some() { '\\' } else { char::from_u32(c).unwrap_or('\0') };
            match ch {
                'P' => {
                    if self.eat('<')? {
                        let n = self.until('>', "group name")?;
                        self.check_name(&n, 1)?;
                        name = Some(n);
                    } else if self.eat('=')? {
                        let n = self.until(')', "group name")?;
                        self.check_name(&n, 1)?;
                        let len = n.chars().count() + 1;
                        let Some(g) = self.group_named(&n) else {
                            return self.fail(format!("unknown group name {}", quoted(&n)), len);
                        };
                        let r = self.reference(g, len)?;
                        out.push(r);
                        return Ok(());
                    } else {
                        let Some((c, d)) = self.get()? else { return self.fail("unexpected end of pattern", 0) };
                        let c = shown(&[Some(c), d].into_iter().flatten().collect::<Vec<_>>());
                        return self.fail(format!("unknown extension ?P{c}"), c.chars().count() + 2);
                    }
                }
                ':' => capture = false,
                '#' => loop {
                    if self.next.is_none() {
                        return self.fail("missing ), unterminated comment", self.tell() - start);
                    }
                    if is(self.get()?, ')') {
                        return Ok(());
                    }
                },
                '=' | '!' | '<' => {
                    let mut ch = ch;
                    let behind = ch == '<';
                    let before = self.behind;
                    if behind {
                        let Some((c, d)) = self.get()? else { return self.fail("unexpected end of pattern", 0) };
                        ch = char::from_u32(c).unwrap_or('\0');
                        if d.is_some() || !matches!(ch, '=' | '!') {
                            let c = shown(&[Some(c), d].into_iter().flatten().collect::<Vec<_>>());
                            return self.fail(format!("unknown extension ?<{c}"), c.chars().count() + 2);
                        }
                        self.behind = self.behind.or(Some(self.groups.len()));
                    }
                    let body = self.branches(nested + 1)?;
                    self.flags = outside;
                    self.behind = before;
                    self.close(start)?;
                    let (lo, hi) = width(&body, &self.groups);
                    if behind {
                        self.loose |= lo != hi;
                    }
                    out.push(Node::Look { behind: behind.then_some(lo), not: ch == '!', body });
                    return Ok(());
                }
                '(' => {
                    let n = self.until(')', "group name")?;
                    let len = n.chars().count() + 1;
                    let g = if !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()) {
                        let g = n.parse::<usize>().unwrap_or(MANY);
                        if g == 0 {
                            return self.fail("bad group number", len);
                        }
                        if g >= 1 << 30 {
                            return self.fail(format!("invalid group reference {n}"), len);
                        }
                        self.waiting.push((g, self.tell() - len));
                        g
                    } else {
                        self.check_name(&n, 1)?;
                        match self.group_named(&n) {
                            Some(g) => g,
                            None => return self.fail(format!("unknown group name {}", quoted(&n)), len),
                        }
                    };
                    self.check_behind(g)?;
                    let yes = self.sequence(nested + 1, false)?;
                    let mut no = vec![];
                    if self.eat('|')? {
                        no = self.sequence(nested + 1, false)?;
                        if is(self.next, '|') {
                            return self.fail("conditional backref with more than two branches", 0);
                        }
                    }
                    self.close(start)?;
                    out.push(Node::IfGroup(g, yes, no));
                    return Ok(());
                }
                '>' => (capture, atomic) = (false, true),
                c if c == '-' || flag_of(c).is_some() => {
                    capture = false;
                    if self.inline_flags(c)? {
                        if !first || !out.is_empty() {
                            return self.fail("global flags not at the start of the expression", self.tell() - start);
                        }
                        return Ok(());
                    }
                }
                _ => return self.fail(format!("unknown extension ?{whole}"), whole.chars().count() + 1),
            }
        }
        let group = capture.then(|| {
            self.groups.push(None);
            self.groups.len() - 1
        });
        if let (Some(g), Some(n)) = (group, &name) {
            if let Some(old) = self.group_named(n) {
                return self.fail(
                    format!("redefinition of group name {} as group {g}; was group {old}", quoted(n)),
                    n.chars().count() + 1,
                );
            }
            self.names.push((n.clone(), g));
        }
        let body = self.branches(nested + 1)?;
        self.flags = outside;
        self.close(start)?;
        if let Some(g) = group {
            self.groups[g] = Some(width(&body, &self.groups));
        }
        out.push(if atomic { Node::Atomic(body) } else { Node::Group(group, body) });
        Ok(())
    }

    fn group_named(&self, name: &str) -> Option<usize> {
        self.names.iter().find(|(n, _)| n == name).map(|(_, g)| *g)
    }

    /// Whether the flags are for the whole pattern. Otherwise they are now set.
    fn inline_flags(&mut self, first: char) -> P<bool> {
        let (mut add, mut del) = (0, 0);
        let plain = |c: Option<(u32, Option<u32>)>| match c {
            Some((c, None)) => char::from_u32(c),
            Some(_) => Some('\\'),
            None => None,
        };
        let mut c = first;
        if c != '-' {
            loop {
                let f = flag_of(c).unwrap_or(0);
                if self.text && c == 'L' {
                    return self.fail("bad inline flags: cannot use 'L' flag with a str pattern", 0);
                }
                if !self.text && c == 'u' {
                    return self.fail("bad inline flags: cannot use 'u' flag with a bytes pattern", 0);
                }
                add |= f;
                if f & TYPE_FLAGS != 0 && add & TYPE_FLAGS != f {
                    return self.fail("bad inline flags: flags 'a', 'u' and 'L' are incompatible", 0);
                }
                let n = self.get()?;
                c = match plain(n) {
                    None => return self.fail("missing -, : or )", 0),
                    Some(c) => c,
                };
                if matches!(c, ')' | '-' | ':') {
                    break;
                }
                if flag_of(c).is_none() {
                    return self.fail(
                        if pyext::is_alpha(c) { "unknown flag" } else { "missing -, : or )" },
                        1 + (c == '\\') as usize,
                    );
                }
            }
        }
        if c == ')' {
            self.flags |= add;
            return Ok(true);
        }
        if add & GLOBAL_FLAGS != 0 {
            return self.fail("bad inline flags: cannot turn on global flag", 1);
        }
        if c == '-' {
            let n = self.get()?;
            let mut c = match plain(n) {
                None => return self.fail("missing flag", 0),
                Some(c) => c,
            };
            if flag_of(c).is_none() {
                return self
                    .fail(if pyext::is_alpha(c) { "unknown flag" } else { "missing flag" }, 1 + (c == '\\') as usize);
            }
            loop {
                let f = flag_of(c).unwrap_or(0);
                if f & TYPE_FLAGS != 0 {
                    return self.fail("bad inline flags: cannot turn off flags 'a', 'u' and 'L'", 0);
                }
                del |= f;
                let n = self.get()?;
                c = match plain(n) {
                    None => return self.fail("missing :", 0),
                    Some(':') => break,
                    Some(c) => c,
                };
                if flag_of(c).is_none() {
                    return self
                        .fail(if pyext::is_alpha(c) { "unknown flag" } else { "missing :" }, 1 + (c == '\\') as usize);
                }
            }
        }
        if del & GLOBAL_FLAGS != 0 {
            return self.fail("bad inline flags: cannot turn off global flag", 1);
        }
        if add & del != 0 {
            return self.fail("bad inline flags: flag turned on and off", 1);
        }
        if add & TYPE_FLAGS != 0 {
            self.flags &= !TYPE_FLAGS;
        }
        self.flags = (self.flags | add) & !del;
        Ok(false)
    }
}

fn c_of(c: char) -> u32 {
    c as u32
}

fn flag_of(c: char) -> Option<u32> {
    Some(match c {
        'i' => IGNORECASE,
        'L' => LOCALE,
        'm' => MULTILINE,
        's' => DOTALL,
        'x' => VERBOSE,
        'a' => ASCII,
        'u' => UNICODE,
        _ => return None,
    })
}

/// Whether a node takes part in numbering, which moving it out would change.
fn has_group(n: &Node) -> bool {
    let any = |b: &[Node]| b.iter().any(has_group);
    match n {
        Node::Group(Some(_), _) => true,
        Node::Group(None, b) | Node::Atomic(b) | Node::Look { body: b, .. } | Node::Repeat(_, _, _, b) => any(b),
        Node::Branch(all) => all.iter().any(|b| any(b)),
        Node::IfGroup(_, a, b) => any(a) || any(b),
        _ => false,
    }
}

/// The least and the greatest number of characters.
fn width(body: &[Node], groups: &[Option<(usize, usize)>]) -> (usize, usize) {
    let mut out = (0usize, 0usize);
    for n in body {
        let (a, b) = match n {
            Node::Lit(_) | Node::NotLit(_) | Node::Any(_) | Node::Set(_) => (1, 1),
            Node::At(_) | Node::Look { .. } => (0, 0),
            Node::Group(_, b) | Node::Atomic(b) => width(b, groups),
            Node::Branch(all) => {
                let w: Vec<_> = all.iter().map(|b| width(b, groups)).collect();
                (w.iter().map(|w| w.0).min().unwrap_or(0), w.iter().map(|w| w.1).max().unwrap_or(0))
            }
            Node::Repeat(lo, hi, _, b) => {
                let w = width(b, groups);
                (w.0.saturating_mul(*lo), w.1.saturating_mul(*hi))
            }
            Node::Ref(g, _) => groups.get(*g).copied().flatten().unwrap_or((0, MANY)),
            Node::IfGroup(_, a, b) => {
                let (a, b) = (width(a, groups), width(b, groups));
                (a.0.min(b.0), a.1.max(b.1))
            }
        };
        out = (out.0.saturating_add(a).min(MANY), out.1.saturating_add(b).min(MANY));
    }
    out
}

// ---- compiling -------------------------------------------------------------

#[derive(Clone, Debug)]
enum One {
    Lit(u32),
    Not(u32),
    NoBreak,
    All,
    Set(u32),
}

#[derive(Clone, Debug)]
enum Op {
    One(One),
    /// Several literals.
    Text(Vec<u32>),
    At(At),
    Save(u32),
    /// Ends a group and makes it the last one.
    Close(u32),
    /// Goes on with the next operation, later perhaps elsewhere.
    Split(u32),
    Jump(u32),
    Many {
        one: One,
        min: u32,
        max: u32,
        greed: Greed,
    },
    Start(u32),
    /// The end of the body of a loop, whose counter and last position are here.
    Loop {
        reg: u32,
        min: u32,
        max: u32,
        lazy: bool,
        body: u32,
    },
    More {
        reg: u32,
        max: u32,
        body: u32,
    },
    Whole {
        min: u32,
        max: u32,
        end: u32,
    },
    Look {
        back: u32,
        not: bool,
        end: u32,
    },
    Atomic(u32),
    Ref(u32, Case),
    Unless(u32, u32),
    /// The end of a body that is matched by itself.
    Done,
    Match,
}

pub struct Regex {
    ops: Vec<Op>,
    sets: Vec<Set>,
    pub groups: usize,
    pub names: Vec<(String, usize)>,
    pub flags: u32,
    regs: usize,
    /// Text that every match starts with.
    prefix: Vec<u32>,
    /// The characters that a match can start with, if it cannot be empty: those
    /// below 256, and whether there can be others.
    first: Option<([bool; 256], bool)>,
    /// Matches only at the start.
    anchored: bool,
}

struct Compiler {
    ops: Vec<Op>,
    sets: Vec<Set>,
    regs: usize,
}

impl Compiler {
    fn one(&mut self, n: &Node) -> Option<One> {
        Some(match n {
            Node::Lit(c) => One::Lit(*c),
            Node::NotLit(c) => One::Not(*c),
            Node::Any(all) => {
                if *all {
                    One::All
                } else {
                    One::NoBreak
                }
            }
            Node::Set(s) => {
                let i = self.sets.iter().position(|t| t == &**s).unwrap_or_else(|| {
                    self.sets.push((**s).clone());
                    self.sets.len() - 1
                });
                One::Set(i as u32)
            }
            Node::Group(None, b) if b.len() == 1 => return self.one(&b[0]),
            _ => return None,
        })
    }

    fn here(&self) -> u32 {
        self.ops.len() as u32
    }

    fn hole(&mut self) -> usize {
        self.ops.push(Op::Done);
        self.ops.len() - 1
    }

    fn body(&mut self, body: &[Node]) {
        for n in body {
            self.node(n);
        }
    }

    fn node(&mut self, n: &Node) {
        match n {
            Node::Lit(c) => match self.ops.last_mut() {
                Some(Op::Text(t)) => t.push(*c),
                _ => self.ops.push(Op::Text(vec![*c])),
            },
            Node::NotLit(_) | Node::Any(_) | Node::Set(_) => {
                let one = self.one(n).expect("a single character");
                self.ops.push(Op::One(one));
            }
            Node::At(a) => self.ops.push(Op::At(*a)),
            Node::Group(None, b) => self.body(b),
            Node::Group(Some(g), b) => {
                self.ops.push(Op::Save(2 * *g as u32));
                self.body(b);
                self.ops.push(Op::Close(*g as u32));
            }
            Node::Branch(all) => {
                let mut ends = vec![];
                for (i, b) in all.iter().enumerate() {
                    let split = (i + 1 < all.len()).then(|| self.hole());
                    // A branch starts a new run of literals.
                    self.barrier();
                    self.body(b);
                    if let Some(at) = split {
                        ends.push(self.hole());
                        self.ops[at] = Op::Split(self.here());
                    }
                }
                let end = self.here();
                ends.into_iter().for_each(|at| self.ops[at] = Op::Jump(end));
                self.barrier();
            }
            Node::Repeat(min, max, greed, b) => {
                let (min, max) = (*min as u32, *max as u32);
                if b.len() == 1
                    && let Some(one) = self.one(&b[0])
                {
                    self.ops.push(Op::Many { one, min, max, greed: *greed });
                    return;
                }
                if *greed == Greed::Possessive {
                    let at = self.hole();
                    self.barrier();
                    self.body(b);
                    self.ops.push(Op::Done);
                    self.ops[at] = Op::Whole { min, max, end: self.here() };
                    return;
                }
                let lazy = *greed == Greed::Lazy;
                if (min, max, lazy) == (0, 1, false) {
                    // The body cannot loop, so no counter is needed.
                    let at = self.hole();
                    self.barrier();
                    self.body(b);
                    self.ops[at] = Op::Split(self.here());
                    self.barrier();
                    return;
                }
                let reg = self.regs as u32;
                self.regs += 2;
                self.ops.push(Op::Start(reg));
                let jump = self.hole();
                let body = self.here();
                self.body(b);
                self.ops[jump] = Op::Jump(self.here());
                self.ops.push(Op::Loop { reg, min, max, lazy, body });
                if lazy {
                    self.ops.push(Op::More { reg, max, body });
                }
            }
            Node::Look { behind, not, body } => {
                let at = self.hole();
                self.barrier();
                self.body(body);
                self.ops.push(Op::Done);
                self.ops[at] = Op::Look { back: behind.unwrap_or(0) as u32, not: *not, end: self.here() };
            }
            Node::Atomic(b) => {
                let at = self.hole();
                self.barrier();
                self.body(b);
                self.ops.push(Op::Done);
                self.ops[at] = Op::Atomic(self.here());
            }
            Node::Ref(g, case) => self.ops.push(Op::Ref(*g as u32, *case)),
            Node::IfGroup(g, yes, no) => {
                let at = self.hole();
                self.barrier();
                self.body(yes);
                if no.is_empty() {
                    self.ops[at] = Op::Unless(*g as u32, self.here());
                } else {
                    let end = self.hole();
                    self.ops[at] = Op::Unless(*g as u32, self.here());
                    self.body(no);
                    self.ops[end] = Op::Jump(self.here());
                }
                self.barrier();
            }
        }
    }

    /// Keeps a literal that is a jump target apart from the text before it.
    fn barrier(&mut self) {
        if matches!(self.ops.last(), Some(Op::Text(_))) {
            self.ops.push(Op::Jump(self.here() + 1));
        }
    }
}

type First = ([bool; 256], bool);

/// Adds what a sequence can start with; false if it can be empty or is unknown.
fn starts(body: &[Node], out: &mut First) -> bool {
    fn add(out: &mut First, has: impl Fn(u32) -> bool, high: bool) -> bool {
        (0..256).for_each(|c| out.0[c as usize] |= has(c));
        out.1 |= high;
        true
    }
    for n in body {
        let taken = match n {
            Node::Lit(c) => add(out, |x| x == *c, *c > 255),
            Node::NotLit(c) => add(out, |x| x != *c, true),
            Node::Any(all) => add(out, |x| *all || x != 10, true),
            Node::Set(s) => {
                let high = s.not
                    || s.case != Case::Exact
                    || s.ranges.iter().any(|r| r.1 > 255)
                    || s.categories.iter().any(|c| c.not || !c.ascii);
                add(out, |x| s.has(x), high)
            }
            Node::At(_) | Node::Look { .. } => false,
            Node::Group(_, b) | Node::Atomic(b) => starts(b, out),
            Node::Branch(all) => all.iter().fold(true, |every, b| starts(b, out) && every),
            Node::Repeat(min, _, _, b) => starts(b, out) && *min > 0,
            Node::Ref(..) | Node::IfGroup(..) => {
                *out = ([true; 256], true);
                return false;
            }
        };
        if taken {
            return true;
        }
    }
    false
}

/// The literals at the start.
fn prefix(body: &[Node], out: &mut Vec<u32>) -> bool {
    for n in body {
        match n {
            Node::Lit(c) => out.push(*c),
            Node::Group(_, b) => {
                if !prefix(b, out) {
                    return false;
                }
            }
            _ => return false,
        }
    }
    true
}

impl Regex {
    /// `source` as code points; bytes count as Latin-1.
    pub fn new(source: &[u32], text: bool, flags: u32) -> P<Regex> {
        let value = |m: &str| Err(Error { message: m.into(), at: 0, kind: ErrorKind::Value });
        let mut p = Parser {
            source,
            text,
            index: 0,
            next: None,
            flags,
            names: vec![],
            groups: vec![Some((0, 0))],
            behind: None,
            waiting: vec![],
            loose: false,
        };
        p.step()?;
        p.groups[0] = None;
        let body = p.branches(0)?;
        let mut flags = p.flags;
        if text {
            if flags & LOCALE != 0 {
                return value("cannot use LOCALE flag with a str pattern");
            }
            if flags & ASCII == 0 {
                flags |= UNICODE;
            } else if flags & UNICODE != 0 {
                return value("ASCII and UNICODE flags are incompatible");
            }
        } else {
            if flags & UNICODE != 0 {
                return value("cannot use UNICODE flag with a bytes pattern");
            }
            if flags & LOCALE != 0 && flags & ASCII != 0 {
                return value("ASCII and LOCALE flags are incompatible");
            }
        }
        if p.next.is_some() {
            return p.fail("unbalanced parenthesis", 0);
        }
        if let Some((g, at)) = p.waiting.iter().find(|(g, _)| *g >= p.groups.len()) {
            return Err(Error { message: format!("invalid group reference {g}"), at: *at, kind: ErrorKind::Pattern });
        }
        if p.loose {
            return Err(Error {
                message: "look-behind requires fixed-width pattern".into(),
                at: NONE,
                kind: ErrorKind::Pattern,
            });
        }
        let groups = p.groups.len() - 1;
        // Two for each group, the last closed group, then the loops.
        let mut c = Compiler { ops: vec![], sets: vec![], regs: 2 * groups + 3 };
        c.body(&body);
        c.ops.push(Op::Match);
        let mut first = ([false; 256], false);
        let known = starts(&body, &mut first);
        let mut literal = vec![];
        prefix(&body, &mut literal);
        Ok(Regex {
            groups,
            names: p.names,
            flags,
            regs: c.regs,
            ops: c.ops,
            sets: c.sets,
            prefix: literal,
            first: known.then_some(first),
            anchored: matches!(body.first(), Some(Node::At(At::Start))),
        })
    }
}

// ---- matching --------------------------------------------------------------

pub trait Unit: Copy + PartialEq {
    fn code(self) -> u32;
}

impl Unit for u8 {
    #[inline(always)]
    fn code(self) -> u32 {
        self as u32
    }
}

impl Unit for char {
    #[inline(always)]
    fn code(self) -> u32 {
        text::code(self)
    }
}

#[derive(Clone, Copy)]
enum Back {
    Go {
        pc: u32,
        pos: usize,
    },
    /// A run of characters that may give up one at a time, down to `least`.
    Less {
        pc: u32,
        least: usize,
        pos: usize,
    },
    /// A run that may take more, up to `most` in all.
    Longer {
        pc: u32,
        pos: usize,
        left: usize,
    },
    Reg {
        at: u32,
        old: usize,
    },
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    /// Where the text starts.
    Match,
    Full,
    Search,
}

struct Run<'a, U> {
    re: &'a Regex,
    s: &'a [U],
    end: usize,
    regs: Vec<usize>,
    stack: Vec<Back>,
    full: bool,
    /// The position at which an empty match does not count.
    not_at: usize,
}

/// The positions of the groups (`usize::MAX` for none) and the last closed one.
pub struct Found {
    pub spans: Vec<usize>,
    pub last: usize,
}

impl Regex {
    fn last_reg(&self) -> usize {
        2 * self.groups + 2
    }

    /// `advance`: an empty match at `from` does not count.
    pub fn run<U: Unit>(&self, s: &[U], from: usize, end: usize, mode: Mode, advance: bool) -> Option<Found> {
        let end = end.min(s.len());
        if from > end {
            return None;
        }
        let mut run = Run {
            re: self,
            s,
            end,
            regs: vec![NONE; self.regs],
            stack: vec![],
            full: mode == Mode::Full,
            not_at: if advance { from } else { NONE },
        };
        let mut at = from;
        loop {
            if mode == Mode::Search {
                at = run.candidate(at)?;
            }
            if let Some(to) = run.go(0, at, 0) {
                let mut spans = run.regs;
                let last = spans[self.last_reg()];
                spans.truncate(2 * self.groups + 2);
                (spans[0], spans[1]) = (at, to);
                // A group that was only opened does not count.
                for g in 1..=self.groups {
                    if spans[2 * g + 1] == NONE {
                        spans[2 * g] = NONE;
                    }
                }
                return Some(Found { spans, last });
            }
            if mode != Mode::Search || at >= end || self.anchored {
                return None;
            }
            at += 1;
            run.not_at = NONE;
            run.regs.fill(NONE);
            run.stack.clear();
        }
    }
}

impl<U: Unit> Run<'_, U> {
    /// The next position at which a match may start.
    fn candidate(&self, mut at: usize) -> Option<usize> {
        if self.re.prefix.len() > 1 {
            let p = &self.re.prefix;
            let first = p[0];
            while at + p.len() <= self.end {
                let skip = self.s[at..=self.end - p.len()].iter().position(|c| c.code() == first)?;
                at += skip;
                if p.iter().zip(&self.s[at..]).all(|(a, b)| *a == b.code()) {
                    return Some(at);
                }
                at += 1;
            }
            return None;
        }
        match &self.re.first {
            None => Some(at),
            Some((low, high)) => self.s[at..self.end]
                .iter()
                .position(|c| {
                    let c = c.code();
                    if c < 256 { low[c as usize] } else { *high }
                })
                .map(|n| at + n),
        }
    }

    #[inline(always)]
    fn one(&self, o: &One, c: U) -> bool {
        let c = c.code();
        match o {
            One::Lit(x) => c == *x,
            One::Not(x) => c != *x,
            One::NoBreak => c != 10,
            One::All => true,
            One::Set(i) => self.re.sets[*i as usize].has(c),
        }
    }

    fn set(&mut self, at: usize, value: usize) {
        self.stack.push(Back::Reg { at: at as u32, old: self.regs[at] });
        self.regs[at] = value;
    }

    fn at(&self, a: At, pos: usize) -> bool {
        let code = |i: usize| self.s[i].code();
        match a {
            At::Start => pos == 0,
            At::LineStart => pos == 0 || code(pos - 1) == 10,
            At::TextEnd => pos == self.end,
            At::End => pos == self.end || (pos + 1 == self.end && code(pos) == 10),
            At::LineEnd => pos == self.end || code(pos) == 10,
            At::Boundary { ascii, not } => {
                if self.end == 0 {
                    return false;
                }
                let before = pos > 0 && is_word(code(pos - 1), ascii);
                let after = pos < self.end && is_word(code(pos), ascii);
                (before != after) != not
            }
        }
    }

    /// How many characters from `pos` match, at most `most`.
    fn count(&self, one: &One, pos: usize, most: usize) -> usize {
        let to = pos.saturating_add(most).min(self.end);
        let s = &self.s[pos..to];
        match one {
            One::All => s.len(),
            One::NoBreak => s.iter().position(|c| c.code() == 10).unwrap_or(s.len()),
            _ => s.iter().position(|c| !self.one(one, *c)).unwrap_or(s.len()),
        }
    }

    /// Forgets the choices made since `base`, but not how to undo registers.
    fn commit(&mut self, base: usize) {
        let mut keep = base;
        for i in base..self.stack.len() {
            if matches!(self.stack[i], Back::Reg { .. }) {
                self.stack[keep] = self.stack[i];
                keep += 1;
            }
        }
        self.stack.truncate(keep);
    }

    /// Matches from an operation on. `base` is where the stack of this run starts.
    fn go(&mut self, pc: usize, pos: usize, base: usize) -> Option<usize> {
        let re = self.re;
        let (mut pc, mut pos) = (pc, pos);
        'next: loop {
            let ok = match &re.ops[pc] {
                Op::Text(t) => {
                    if pos + t.len() <= self.end && t.iter().zip(&self.s[pos..]).all(|(a, b)| *a == b.code()) {
                        pos += t.len();
                        pc += 1;
                        continue 'next;
                    }
                    false
                }
                Op::One(o) => {
                    if pos < self.end && self.one(o, self.s[pos]) {
                        pos += 1;
                        pc += 1;
                        continue 'next;
                    }
                    false
                }
                Op::At(a) => {
                    if self.at(*a, pos) {
                        pc += 1;
                        continue 'next;
                    }
                    false
                }
                Op::Save(r) => {
                    self.set(*r as usize, pos);
                    pc += 1;
                    continue 'next;
                }
                Op::Close(g) => {
                    self.set(2 * *g as usize + 1, pos);
                    self.set(re.last_reg(), *g as usize);
                    pc += 1;
                    continue 'next;
                }
                Op::Split(other) => {
                    self.stack.push(Back::Go { pc: *other, pos });
                    pc += 1;
                    continue 'next;
                }
                Op::Jump(to) => {
                    pc = *to as usize;
                    continue 'next;
                }
                Op::Many { one, min, max, greed } => {
                    let (min, max) = (*min as usize, if *max == u32::MAX { usize::MAX } else { *max as usize });
                    pc += 1;
                    let n = self.count(one, pos, if *greed == Greed::Lazy { min } else { max });
                    if n >= min {
                        if *greed == Greed::Greedy && n > min {
                            self.stack.push(Back::Less { pc: pc as u32, least: pos + min, pos: pos + n });
                        } else if *greed == Greed::Lazy && max > min {
                            self.stack.push(Back::Longer { pc: pc as u32, pos: pos + n, left: max - min });
                        }
                        pos += n;
                        continue 'next;
                    }
                    false
                }
                Op::Start(r) => {
                    self.set(*r as usize, 0);
                    self.set(*r as usize + 1, NONE);
                    pc += 1;
                    continue 'next;
                }
                Op::Loop { reg, min, max, lazy, body } => {
                    let r = *reg as usize;
                    let n = self.regs[r];
                    if n < *min as usize {
                        self.set(r, n + 1);
                        pc = *body as usize;
                    } else if *lazy {
                        self.stack.push(Back::Go { pc: pc as u32 + 1, pos });
                        pc += 2;
                    } else if (n < *max as usize || *max == u32::MAX) && self.regs[r + 1] != pos {
                        self.stack.push(Back::Go { pc: pc as u32 + 1, pos });
                        self.set(r, n + 1);
                        self.set(r + 1, pos);
                        pc = *body as usize;
                    } else {
                        pc += 1;
                    }
                    continue 'next;
                }
                Op::More { reg, max, body } => {
                    let r = *reg as usize;
                    let n = self.regs[r];
                    if (n < *max as usize || *max == u32::MAX) && self.regs[r + 1] != pos {
                        self.set(r, n + 1);
                        self.set(r + 1, pos);
                        pc = *body as usize;
                        continue 'next;
                    }
                    false
                }
                Op::Whole { min, max, end } => {
                    let mut n = 0;
                    loop {
                        if n >= *max {
                            break;
                        }
                        let here = self.stack.len();
                        match self.go(pc + 1, pos, here) {
                            Some(to) => {
                                self.commit(here);
                                n += 1;
                                let same = to == pos;
                                pos = to;
                                if same && n >= *min {
                                    break;
                                }
                            }
                            None => break,
                        }
                    }
                    if n >= *min {
                        pc = *end as usize;
                        continue 'next;
                    }
                    false
                }
                Op::Look { back, not, end } => {
                    let here = self.stack.len();
                    let found = match pos.checked_sub(*back as usize) {
                        Some(from) => self.go(pc + 1, from, here).is_some(),
                        None => false,
                    };
                    if found && !not {
                        self.commit(here);
                    } else {
                        self.undo(here);
                    }
                    if found != *not {
                        pc = *end as usize;
                        continue 'next;
                    }
                    false
                }
                Op::Atomic(end) => {
                    let here = self.stack.len();
                    if let Some(to) = self.go(pc + 1, pos, here) {
                        self.commit(here);
                        pos = to;
                        pc = *end as usize;
                        continue 'next;
                    }
                    false
                }
                Op::Ref(g, case) => {
                    let (a, b) = (self.regs[2 * *g as usize], self.regs[2 * *g as usize + 1]);
                    if a == NONE || b == NONE || b < a {
                        false
                    } else {
                        let n = b - a;
                        let same = |x: U, y: U| match case {
                            Case::Exact => x == y,
                            Case::Ascii => {
                                (x.code() == y.code())
                                    || (x.code() < 128 && y.code() < 128 && lower(x.code()) == lower(y.code()))
                            }
                            Case::Unicode => lower(x.code()) == lower(y.code()),
                        };
                        if pos + n <= self.end && (0..n).all(|i| same(self.s[a + i], self.s[pos + i])) {
                            pos += n;
                            pc += 1;
                            continue 'next;
                        }
                        false
                    }
                }
                Op::Unless(g, other) => {
                    let (a, b) = (self.regs[2 * *g as usize], self.regs[2 * *g as usize + 1]);
                    pc = if a == NONE || b == NONE || b < a { *other as usize } else { pc + 1 };
                    continue 'next;
                }
                Op::Done => return Some(pos),
                Op::Match => {
                    if (self.full && pos != self.end) || pos == self.not_at {
                        false
                    } else {
                        return Some(pos);
                    }
                }
            };
            debug_assert!(!ok);
            // Goes back to the last choice.
            loop {
                if self.stack.len() <= base {
                    return None;
                }
                let top = self.stack.len() - 1;
                match &mut self.stack[top] {
                    Back::Reg { at, old } => {
                        self.regs[*at as usize] = *old;
                        self.stack.pop();
                    }
                    Back::Go { pc: p, pos: at } => {
                        (pc, pos) = (*p as usize, *at);
                        self.stack.pop();
                        continue 'next;
                    }
                    Back::Less { pc: p, least, pos: at } => {
                        let (p, least, mut to) = (*p as usize, *least, *at - 1);
                        // Skips positions at which the next literal is not there.
                        if let Op::Text(t) = &re.ops[p] {
                            let c = t[0];
                            while to > least && !(to < self.end && self.s[to].code() == c) {
                                to -= 1;
                            }
                        }
                        if to == least {
                            self.stack.pop();
                        } else {
                            self.stack[top] = Back::Less { pc: p as u32, least, pos: to };
                        }
                        (pc, pos) = (p, to);
                        continue 'next;
                    }
                    Back::Longer { pc: p, pos: at, left } => {
                        let (p, mut to, mut left) = (*p as usize, *at, *left);
                        let Op::Many { one, .. } = &re.ops[p - 1] else { unreachable!("made by a repeat") };
                        let next = if let Op::Text(t) = &re.ops[p] { Some(t[0]) } else { None };
                        self.stack.pop();
                        loop {
                            if left == 0 || to >= self.end || !self.one(one, self.s[to]) {
                                break;
                            }
                            to += 1;
                            left -= 1;
                            if next.is_none_or(|c| to < self.end && self.s[to].code() == c) {
                                if left > 0 {
                                    self.stack.push(Back::Longer { pc: p as u32, pos: to, left });
                                }
                                (pc, pos) = (p, to);
                                continue 'next;
                            }
                        }
                    }
                }
            }
        }
    }

    fn undo(&mut self, base: usize) {
        while self.stack.len() > base {
            if let Some(Back::Reg { at, old }) = self.stack.pop() {
                self.regs[at as usize] = old;
            }
        }
    }
}

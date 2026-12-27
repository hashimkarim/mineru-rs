//! `re`

use crate::regex::*;
use crate::*;
use std::collections::HashMap;
use std::rc::Rc;

pub struct Pattern {
    regex: Regex,
    source: Val,
}

/// A text, in the form that the engine reads.
enum Text {
    Str(Str),
    Bytes(Rc<Vec<u8>>),
}

impl Text {
    fn len(&self) -> usize {
        match self {
            Text::Str(s) => s.count(),
            Text::Bytes(b) => b.len(),
        }
    }

    fn sub(&self, from: usize, to: usize) -> Val {
        match self {
            Text::Str(s) => Val::Str(s.sub(from, to)),
            Text::Bytes(b) => Val::bytes(if from < to { &b[from..to] } else { &[] }),
        }
    }

    fn join(&self, parts: Vec<Val>) -> R {
        match self {
            Text::Str(_) => {
                let mut out = String::new();
                for p in &parts {
                    match p {
                        Val::Str(s) => out.push_str(s),
                        p => match p.plain() {
                            Val::Str(s) => out.push_str(&s),
                            _ => {
                                return raise(
                                    T::TypeError,
                                    format!("sequence item 0: expected str instance, {} found", type_name(p)),
                                );
                            }
                        },
                    }
                }
                Ok(Val::str(out))
            }
            Text::Bytes(_) => {
                let mut out = vec![];
                for p in &parts {
                    match buffer(p) {
                        Some(b) => out.extend_from_slice(&b),
                        None => {
                            return raise(
                                T::TypeError,
                                format!("sequence item 0: expected a bytes-like object, {} found", type_name(p)),
                            );
                        }
                    }
                }
                Ok(Val::bytes(out))
            }
        }
    }
}

fn text_of(v: &Val) -> R<Text> {
    Ok(match v {
        Val::Str(s) => Text::Str(s.clone()),
        Val::Bytes(b) => Text::Bytes(b.clone()),
        v => match v.plain() {
            Val::Str(s) => Text::Str(s),
            Val::Bytes(b) => Text::Bytes(b),
            p => match buffer(&p) {
                Some(b) => Text::Bytes(Rc::new(b.into_owned())),
                None => {
                    return raise(
                        T::TypeError,
                        format!("expected string or bytes-like object, got '{}'", type_name(v)),
                    );
                }
            },
        },
    })
}

/// The `error` of the module, `error(msg, pattern=None, pos=None)`.
pub fn fill_error(o: &Obj, args: &Args) -> R<()> {
    let get = |i: usize| args.pos.get(i).cloned().unwrap_or(Val::None);
    let (msg, pattern, pos) = (get(0), get(1), get(2));
    let (mut line, mut column, mut shown) = (Val::None, Val::None, msg.clone());
    if !pattern.is_none() && !pos.is_none() {
        let at = index_of(&pos)?.max(0) as usize;
        let codes = codes_of(&pattern)?;
        let before = &codes[..at.min(codes.len())];
        let l = before.iter().filter(|c| **c == 10).count() + 1;
        let c = at + 1 - before.iter().rposition(|c| *c == 10).map_or(0, |i| i + 1);
        let mut m = format!("{} at position {at}", str(&msg)?);
        if codes.contains(&10) {
            m.push_str(&format!(" (line {l}, column {c})"));
        }
        (line, column, shown) = (l.into(), c.into(), Val::str(m));
    }
    for (n, v) in [(S::msg, msg), (S::pattern, pattern), (S::pos, pos), (S::lineno, line), (S::colno, column)] {
        o.set(n, v);
    }
    *o.base.borrow_mut() = Val::tuple([shown]);
    Ok(())
}

fn error(message: &str, source: &Val, at: Option<usize>) -> Exc {
    let mut args = vec![Val::str(message)];
    if let Some(at) = at {
        args.extend([source.clone(), at.into()]);
    }
    match construct(T::ReError, Args::from(args)) {
        Ok(v) => raised(v),
        Err(e) => e,
    }
}

fn codes_of(v: &Val) -> R<Vec<u32>> {
    Ok(match text_of(v)? {
        Text::Str(s) => s.chars().map(text::code).collect(),
        Text::Bytes(b) => b.iter().map(|b| *b as u32).collect(),
    })
}

thread_local! {
    static CACHE: std::cell::RefCell<HashMap<(Vec<u8>, bool, u32), Rc<Pattern>>> = Default::default();
}

fn compiled(pattern: &Val, flags: Option<&Val>) -> R<Val> {
    let flags = match flags {
        None | Some(Val::Unbound) => 0,
        Some(v) => index_of(v)? as u32,
    };
    if pattern.as_native::<Pattern>().is_some() {
        if flags != 0 {
            return raise(T::ValueError, "cannot process flags argument with a compiled pattern");
        }
        return Ok(pattern.clone());
    }
    let source = pattern.plain();
    let (key, text) = match &source {
        Val::Str(s) => (s.as_bytes().to_vec(), true),
        v => match buffer(v) {
            Some(b) => (b.into_owned(), false),
            None => return raise(T::TypeError, "first argument must be string or compiled pattern"),
        },
    };
    let key = (key, text, flags);
    if let Some(p) = CACHE.with(|c| c.borrow().get(&key).cloned()) {
        return Ok(Val::Native(p));
    }
    let regex = match Regex::new(&codes_of(&source)?, text, flags) {
        Ok(r) => r,
        Err(e) => {
            return match e.kind {
                ErrorKind::Overflow => raise(T::OverflowError, e.message),
                ErrorKind::Value => raise(T::ValueError, e.message),
                ErrorKind::Pattern => Err(error(&e.message, &source, (e.at != usize::MAX).then_some(e.at))),
            };
        }
    };
    let p = Rc::new(Pattern { regex, source });
    CACHE.with(|c| c.borrow_mut().insert(key, p.clone()));
    Ok(Val::Native(p))
}

/// Part of a replacement.
enum Piece {
    Text(Val),
    Group(usize),
}

impl Pattern {
    fn is_text(&self) -> bool {
        matches!(self.source, Val::Str(_))
    }

    fn check(&self, text: &Text) -> R<()> {
        match (self.is_text(), text) {
            (true, Text::Bytes(_)) => raise(T::TypeError, "cannot use a string pattern on a bytes-like object"),
            (false, Text::Str(_)) => raise(T::TypeError, "cannot use a bytes pattern on a string-like object"),
            _ => Ok(()),
        }
    }

    fn find(&self, text: &Text, from: usize, end: usize, mode: Mode, advance: bool) -> Option<Found> {
        match text {
            Text::Str(s) if s.is_ascii() => self.regex.run(s.as_bytes(), from, end, mode, advance),
            Text::Str(s) => self.regex.run(s.wide(), from, end, mode, advance),
            Text::Bytes(b) => self.regex.run(b, from, end, mode, advance),
        }
    }

    /// Calls `f` for each match, up to `most` (0 for all).
    fn each(&self, text: &Text, from: usize, end: usize, most: usize, mut f: impl FnMut(Found) -> R<()>) -> R<()> {
        let (mut at, mut advance, mut n) = (from, false, 0);
        while most == 0 || n < most {
            let Some(m) = self.find(text, at, end, Mode::Search, advance) else { break };
            (at, advance) = (m.spans[1], m.spans[0] == m.spans[1]);
            n += 1;
            f(m)?;
        }
        Ok(())
    }

    fn group_index(&self, v: &Val) -> R<usize> {
        let found = match v {
            Val::Int(_) | Val::Bool(_) => {
                index_of(v).ok().filter(|i| (0..=self.regex.groups as i64).contains(i)).map(|i| i as usize)
            }
            Val::Str(s) => self.regex.names.iter().find(|(n, _)| *n == **s).map(|(_, g)| *g),
            _ => None,
        };
        found.ok_or_else(|| exc(T::IndexError, "no such group"))
    }

    fn template(&self, repl: &Val) -> R<Vec<Piece>> {
        let source = codes_of(repl)?;
        let text = matches!(repl.plain(), Val::Str(_));
        let made = |lit: &mut Vec<u32>| {
            let v = if text {
                Val::str(lit.iter().map(|c| text::chr(*c).unwrap_or('\0')).collect::<String>())
            } else {
                Val::bytes(lit.iter().map(|c| *c as u8).collect::<Vec<_>>())
            };
            lit.clear();
            v
        };
        let mut out = vec![];
        let mut lit = vec![];
        let mut i = 0;
        let digit = |i: usize, radix: u32| {
            source.get(i).and_then(|c| char::from_u32(*c)).filter(char::is_ascii).and_then(|c| c.to_digit(radix))
        };
        while i < source.len() {
            if source[i] != 92 {
                lit.push(source[i]);
                i += 1;
                continue;
            }
            let start = i;
            let Some(&c) = source.get(i + 1) else {
                return Err(error("bad escape (end of pattern)", repl, Some(source.len() - 1)));
            };
            i += 2;
            let mut group = None;
            match char::from_u32(c).unwrap_or('\0') {
                'g' => {
                    if source.get(i) != Some(&60) {
                        return Err(error("missing <", repl, Some(i)));
                    }
                    let from = i + 1;
                    let Some(n) = source[from..].iter().position(|c| *c == 62) else {
                        return Err(if from == source.len() {
                            error("missing group name", repl, Some(from))
                        } else {
                            error("missing >, unterminated name", repl, Some(from))
                        });
                    };
                    let name: String = source[from..from + n].iter().map(|c| text::chr(*c).unwrap_or('\0')).collect();
                    i = from + n + 1;
                    if name.is_empty() {
                        return Err(error("missing group name", repl, Some(from)));
                    }
                    if name.bytes().all(|b| b.is_ascii_digit()) {
                        group = Some((name.parse::<usize>().unwrap_or(usize::MAX), from));
                    } else {
                        if !strs::is_identifier(&name) {
                            return Err(error(
                                &format!("bad character in group name {}", pyext::str_repr(&name)),
                                repl,
                                Some(from),
                            ));
                        }
                        match self.regex.names.iter().find(|(n, _)| *n == name) {
                            Some((_, g)) => group = Some((*g, from)),
                            None => {
                                return raise(T::IndexError, format!("unknown group name {}", pyext::str_repr(&name)));
                            }
                        }
                    }
                }
                '0' => {
                    let mut n = 0;
                    for _ in 0..2 {
                        if let Some(d) = digit(i, 8) {
                            n = n * 8 + d;
                            i += 1;
                        }
                    }
                    lit.push(n & 0xff);
                }
                '1'..='9' => {
                    let mut n = c - 48;
                    let mut octal = false;
                    if let Some(d) = digit(i, 10) {
                        i += 1;
                        if n < 8
                            && d < 8
                            && let Some(e) = digit(i, 8)
                        {
                            i += 1;
                            octal = true;
                            let c = (n * 8 + d) * 8 + e;
                            if c > 0o377 {
                                let shown: String =
                                    source[start..i].iter().filter_map(|c| char::from_u32(*c)).collect();
                                return Err(error(
                                    &format!("octal escape value {shown} outside of range 0-0o377"),
                                    repl,
                                    Some(start),
                                ));
                            }
                            lit.push(c);
                        } else {
                            n = n * 10 + d;
                        }
                    }
                    if !octal {
                        group = Some((n as usize, start + 1));
                    }
                }
                'a' => lit.push(7),
                'b' => lit.push(8),
                'f' => lit.push(12),
                'n' => lit.push(10),
                'r' => lit.push(13),
                't' => lit.push(9),
                'v' => lit.push(11),
                '\\' => lit.push(92),
                ch if ch.is_ascii_alphabetic() => return Err(error(&format!("bad escape \\{ch}"), repl, Some(start))),
                _ => lit.extend([92, c]),
            }
            if let Some((g, at)) = group {
                if g > self.regex.groups {
                    return Err(error(&format!("invalid group reference {g}"), repl, Some(at)));
                }
                if !lit.is_empty() {
                    out.push(Piece::Text(made(&mut lit)));
                }
                out.push(Piece::Group(g));
            }
        }
        if !lit.is_empty() {
            out.push(Piece::Text(made(&mut lit)));
        }
        Ok(out)
    }

    fn substitute(self: &Rc<Pattern>, repl: &Val, whole: &Val, most: i64) -> R<(Val, usize)> {
        let text = text_of(whole)?;
        self.check(&text)?;
        let call_it = callable(repl);
        let pieces = if call_it { vec![] } else { self.template(repl)? };
        if !call_it && matches!(repl.plain(), Val::Str(_)) != self.is_text() && !matches!(&pieces[..], []) {
            let e = if self.is_text() {
                "sequence item 1: expected str instance, bytes found"
            } else {
                "sequence item 1: expected a bytes-like object, str found"
            };
            if self.find(&text, 0, usize::MAX, Mode::Search, false).is_some() {
                return raise(T::TypeError, e);
            }
        }
        let (mut out, mut at, mut n) = (vec![], 0, 0);
        self.each(&text, 0, usize::MAX, most.max(0) as usize, |m| {
            let (from, to) = (m.spans[0], m.spans[1]);
            if at < from {
                out.push(text.sub(at, from));
            }
            if call_it {
                let m = Val::native(Match {
                    pattern: self.clone(),
                    text: whole.clone(),
                    found: m,
                    from: 0,
                    end: text.len(),
                });
                let v = call1(repl, m)?;
                if !v.is_none() {
                    out.push(v);
                }
            } else {
                for p in &pieces {
                    match p {
                        Piece::Text(t) => out.push(t.clone()),
                        Piece::Group(g) => {
                            let (a, b) = (m.spans[2 * g], m.spans[2 * g + 1]);
                            if a < b && b != usize::MAX {
                                out.push(text.sub(a, b));
                            }
                        }
                    }
                }
            }
            (at, n) = (to, n + 1);
            Ok(())
        })?;
        if n == 0 {
            return Ok((whole.plain(), 0));
        }
        if at < text.len() {
            out.push(text.sub(at, text.len()));
        }
        Ok((text.join(out)?, n))
    }

    fn call(self: &Rc<Pattern>, name: Sym, args: Args) -> R<Option<Val>> {
        let bounds = |text: &Text, pos: &Val, end: &Val| -> R<(usize, usize)> {
            let at = |v: &Val, default: usize| -> R<usize> {
                Ok(if matches!(v, Val::Unbound) { default } else { index_of(v)?.clamp(0, text.len() as i64) as usize })
            };
            Ok((at(pos, 0)?, at(end, text.len())?))
        };
        let blank = |text: &Text| text.sub(0, 0);
        Ok(Some(match name {
            S::r#match | S::fullmatch | S::search => {
                let mode = match name {
                    S::r#match => Mode::Match,
                    S::fullmatch => Mode::Full,
                    _ => Mode::Search,
                };
                let (string, pos, end) = match &args.pos[..] {
                    [s] if args.kw.is_empty() => (s.clone(), Val::Unbound, Val::Unbound),
                    _ => {
                        let [s, pos, end] = args.bind(&name.name(), ["string", "pos", "endpos"], 1)?;
                        (s, pos, end)
                    }
                };
                let text = text_of(&string)?;
                self.check(&text)?;
                let (from, end) = bounds(&text, &pos, &end)?;
                match self.find(&text, from, end, mode, false) {
                    Some(found) => Val::native(Match { pattern: self.clone(), text: string, found, from, end }),
                    None => Val::None,
                }
            }
            S::findall => {
                let [string, pos, end] = args.bind("findall", ["string", "pos", "endpos"], 1)?;
                let text = text_of(&string)?;
                self.check(&text)?;
                let (from, end) = bounds(&text, &pos, &end)?;
                let mut out = vec![];
                self.each(&text, from, end, 0, |m| {
                    let group = |g: usize| {
                        let (a, b) = (m.spans[2 * g], m.spans[2 * g + 1]);
                        if a == usize::MAX || b == usize::MAX { blank(&text) } else { text.sub(a, b) }
                    };
                    out.push(match self.regex.groups {
                        0 => group(0),
                        1 => group(1),
                        n => Val::tuple((1..=n).map(group).collect::<Vec<_>>()),
                    });
                    Ok(())
                })?;
                Val::list(out)
            }
            S::finditer | S::scanner => {
                let [string, pos, end] = args.bind("finditer", ["string", "pos", "endpos"], 1)?;
                let text = text_of(&string)?;
                self.check(&text)?;
                let (from, end) = bounds(&text, &pos, &end)?;
                let (this, mut at, mut advance, mut done) = (self.clone(), from, false, false);
                Val::iter(It::Fn(Box::new(move || {
                    if done {
                        return Ok(None);
                    }
                    let Some(m) = this.find(&text, at, end, Mode::Search, advance) else {
                        done = true;
                        return Ok(None);
                    };
                    (at, advance) = (m.spans[1], m.spans[0] == m.spans[1]);
                    Ok(Some(Val::native(Match { pattern: this.clone(), text: string.clone(), found: m, from, end })))
                })))
            }
            S::split => {
                let [string, most] = args.bind("split", ["string", "maxsplit"], 1)?;
                let text = text_of(&string)?;
                self.check(&text)?;
                let most = if matches!(most, Val::Unbound) { 0 } else { index_of(&most)? };
                let (mut out, mut last) = (vec![], 0);
                if most >= 0 {
                    self.each(&text, 0, usize::MAX, most as usize, |m| {
                        out.push(text.sub(last, m.spans[0]));
                        for g in 1..=self.regex.groups {
                            let (a, b) = (m.spans[2 * g], m.spans[2 * g + 1]);
                            out.push(if a == usize::MAX || b == usize::MAX { Val::None } else { text.sub(a, b) });
                        }
                        last = m.spans[1];
                        Ok(())
                    })?;
                }
                out.push(text.sub(last, text.len()));
                Val::list(out)
            }
            S::sub | S::subn => {
                let [repl, string, count] = args.bind(&name.name(), ["repl", "string", "count"], 2)?;
                let most = if matches!(count, Val::Unbound) { 0 } else { index_of(&count)? };
                let (v, n) = self.substitute(&repl, &string, most)?;
                if name == S::sub { v } else { Val::tuple([v, n.into()]) }
            }
            _ => return Ok(None),
        }))
    }
}

/// The flags without `re.UNICODE`, in the order in which they are shown.
const FLAGS: [(&str, u32); 7] = [
    ("re.IGNORECASE", IGNORECASE),
    ("re.LOCALE", LOCALE),
    ("re.MULTILINE", MULTILINE),
    ("re.DOTALL", DOTALL),
    ("re.VERBOSE", VERBOSE),
    ("re.DEBUG", DEBUG),
    ("re.ASCII", ASCII),
];

/// The first `n` characters of a repr.
fn cut(v: &Val, n: usize) -> R<String> {
    Ok(repr(v)?.chars().take(n).collect())
}

impl Native for Pattern {
    fn class(&self) -> Rc<Class> {
        thread_class!("Pattern", "re")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(Some(match name {
            S::pattern => self.source.clone(),
            S::flags => (self.regex.flags as i64).into(),
            S::groups => self.regex.groups.into(),
            S::groupindex => {
                let mut d = Dict::default();
                for (n, g) in &self.regex.names {
                    d.insert(Val::str(&**n), (*g).into())?;
                }
                Val::dict(d)
            }
            _ => return Ok(None),
        }))
    }
    fn methods(&self) -> &'static [&'static str] {
        &["match", "fullmatch", "search", "findall", "finditer", "split", "sub", "subn"]
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let Val::Native(n) = this else { return Ok(None) };
        let any: Rc<dyn std::any::Any> = n.clone();
        let Ok(this) = any.downcast::<Pattern>() else { return Ok(None) };
        this.call(name, std::mem::take(args))
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        let Some(o) = other.as_native::<Pattern>() else { return Ok(None) };
        Ok(Some(Val::Bool(self.regex.flags == o.regex.flags && eq(&self.source, &o.source)?)))
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(Some(hash_of(&self.source)? ^ self.regex.flags as i64))
    }
    fn repr(&self) -> R<String> {
        let mut out = format!("re.compile({}", cut(&self.source, 200)?);
        let shown: Vec<_> = FLAGS.iter().filter(|(_, f)| self.regex.flags & f != 0).map(|(n, _)| *n).collect();
        if !shown.is_empty() {
            out.push_str(", ");
            out.push_str(&shown.join("|"));
        }
        Ok(out + ")")
    }
}

pub struct Match {
    pattern: Rc<Pattern>,
    text: Val,
    found: Found,
    from: usize,
    end: usize,
}

impl Match {
    pub fn group(&self, g: usize) -> R<Option<Val>> {
        let (a, b) = (self.found.spans[2 * g], self.found.spans[2 * g + 1]);
        if a == usize::MAX || b == usize::MAX {
            return Ok(None);
        }
        Ok(Some(match &self.text {
            Val::Str(s) => Val::Str(s.sub(a, b)),
            v => text_of(v)?.sub(a, b),
        }))
    }

    fn span(&self, g: usize) -> (i64, i64) {
        let (a, b) = (self.found.spans[2 * g], self.found.spans[2 * g + 1]);
        if a == usize::MAX || b == usize::MAX { (-1, -1) } else { (a as i64, b as i64) }
    }
}

impl Native for Match {
    fn class(&self) -> Rc<Class> {
        thread_class!("Match", "re")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        let last = self.found.last;
        Ok(Some(match name {
            S::string => self.text.clone(),
            S::re => Val::Native(self.pattern.clone()),
            S::pos => self.from.into(),
            S::endpos => self.end.into(),
            S::lastindex => {
                if last == usize::MAX {
                    Val::None
                } else {
                    last.into()
                }
            }
            S::lastgroup => {
                self.pattern.regex.names.iter().find(|(_, g)| *g == last).map_or(Val::None, |(n, _)| Val::str(&**n))
            }
            S::regs => Val::tuple((0..=self.pattern.regex.groups).map(|g| pair(self.span(g))).collect::<Vec<_>>()),
            _ => return Ok(None),
        }))
    }
    fn methods(&self) -> &'static [&'static str] {
        &["group", "groups", "groupdict", "start", "end", "span", "expand"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let args = std::mem::take(args);
        let which = |args: Args| -> R<usize> {
            match args.pos.first() {
                None => Ok(0),
                Some(v) => self.pattern.group_index(v),
            }
        };
        Ok(Some(match name {
            S::group => match &args.pos[..] {
                [] => self.group(0)?.unwrap_or(Val::None),
                [g] => self.group(self.pattern.group_index(g)?)?.unwrap_or(Val::None),
                all => {
                    let mut out = vec![];
                    for g in all {
                        out.push(self.group(self.pattern.group_index(g)?)?.unwrap_or(Val::None));
                    }
                    Val::tuple(out)
                }
            },
            S::groups => {
                let [default] = args.bind("groups", ["default"], 0)?;
                let default = if matches!(default, Val::Unbound) { Val::None } else { default };
                let mut out = vec![];
                for g in 1..=self.pattern.regex.groups {
                    out.push(self.group(g)?.unwrap_or_else(|| default.clone()));
                }
                Val::tuple(out)
            }
            S::groupdict => {
                let [default] = args.bind("groupdict", ["default"], 0)?;
                let default = if matches!(default, Val::Unbound) { Val::None } else { default };
                let mut d = Dict::default();
                for (n, g) in &self.pattern.regex.names {
                    d.insert(Val::str(&**n), self.group(*g)?.unwrap_or_else(|| default.clone()))?;
                }
                Val::dict(d)
            }
            S::start => self.span(which(args)?).0.into(),
            S::end => self.span(which(args)?).1.into(),
            S::span => pair(self.span(which(args)?)),
            S::expand => {
                let mut out = vec![];
                for p in self.pattern.template(&args.pos[0])? {
                    match p {
                        Piece::Text(t) => out.push(t),
                        Piece::Group(g) => out.extend(self.group(g)?),
                    }
                }
                text_of(&self.text)?.join(out)?
            }
            _ => return Ok(None),
        }))
    }
    fn getitem(&self, key: &Val) -> R {
        Ok(self.group(self.pattern.group_index(key)?)?.unwrap_or(Val::None))
    }
    fn repr(&self) -> R<String> {
        let (a, b) = self.span(0);
        Ok(format!("<re.Match object; span=({a}, {b}), match={}>", cut(&self.group(0)?.unwrap_or(Val::None), 50)?))
    }
}

fn pair(p: (i64, i64)) -> Val {
    Val::tuple([p.0.into(), p.1.into()])
}

/// A function of the module: compiles the first argument and calls the method.
fn with(name: Sym, args: Args, names: &[&str], flags_at: usize) -> R {
    let mut args = args;
    let flags = args.take(S::flags).or_else(|| (args.pos.len() > flags_at).then(|| args.pos.remove(flags_at)));
    let pattern = match args.take(S::pattern) {
        Some(p) => p,
        None if args.pos.is_empty() => {
            return raise(T::TypeError, format!("{}() missing 1 required positional argument: 'pattern'", name.name()));
        }
        None => args.pos.remove(0),
    };
    if args.pos.len() > names.len() {
        return raise(
            T::TypeError,
            format!(
                "{}() takes from 2 to {} positional arguments but {} were given",
                name.name(),
                names.len() + 2,
                args.pos.len() + 1
            ),
        );
    }
    let p = compiled(&pattern, flags.as_ref())?;
    let Val::Native(n) = &p else { return raise(T::TypeError, "not a pattern") };
    Ok(n.call_method(&p, name, &mut args)?.unwrap_or(Val::None))
}

pub fn compile(args: Args) -> R {
    let [p, flags] = args.bind("compile", ["pattern", "flags"], 1)?;
    compiled(&p, Some(&flags))
}
pub fn match_(args: Args) -> R {
    with(S::r#match, args, &["string"], 2)
}
pub fn fullmatch(args: Args) -> R {
    with(S::fullmatch, args, &["string"], 2)
}
pub fn search(args: Args) -> R {
    with(S::search, args, &["string"], 2)
}
pub fn findall(args: Args) -> R {
    with(S::findall, args, &["string"], 2)
}
pub fn finditer(args: Args) -> R {
    with(S::finditer, args, &["string"], 2)
}
pub fn split(args: Args) -> R {
    with(S::split, args, &["string", "maxsplit"], 3)
}
pub fn sub(args: Args) -> R {
    with(S::sub, args, &["repl", "string", "count"], 4)
}
pub fn subn(args: Args) -> R {
    with(S::subn, args, &["repl", "string", "count"], 4)
}

pub fn escape(args: Args) -> R {
    let special = |c: char| "()[]{}?*+-|^$\\.&~# \t\n\r\x0b\x0c".contains(c);
    match text_of(&args.pos[0])? {
        Text::Str(s) => {
            let mut out = String::with_capacity(s.len() + 8);
            for c in s.chars() {
                if special(c) {
                    out.push('\\');
                }
                out.push(c);
            }
            Ok(Val::str(out))
        }
        Text::Bytes(b) => {
            let mut out = vec![];
            for c in b.iter() {
                if special(*c as char) {
                    out.push(b'\\');
                }
                out.push(*c);
            }
            Ok(Val::bytes(out))
        }
    }
}

pub fn purge(_: Args) -> R {
    CACHE.with(|c| c.borrow_mut().clear());
    Ok(Val::None)
}

fn others(name: Sym) -> Option<Val> {
    let flag = |f: u32| Some(Val::Int(f as i64));
    match &*name.name() {
        "I" | "IGNORECASE" => flag(IGNORECASE),
        "L" | "LOCALE" => flag(LOCALE),
        "M" | "MULTILINE" => flag(MULTILINE),
        "S" | "DOTALL" => flag(DOTALL),
        "U" | "UNICODE" => flag(UNICODE),
        "X" | "VERBOSE" => flag(VERBOSE),
        "A" | "ASCII" => flag(ASCII),
        "DEBUG" => flag(DEBUG),
        "NOFLAG" => flag(0),
        "RegexFlag" => Some(tval(T::Int)),
        "error" => Some(tval(T::ReError)),
        "Pattern" => Some(Val::Class(thread_class!("Pattern", "re"))),
        "Match" => Some(Val::Class(thread_class!("Match", "re"))),
        _ => None,
    }
}

native_module!("re"; compile, match_ as r#match, fullmatch, search, findall, finditer, split, sub, subn, escape, purge => others);

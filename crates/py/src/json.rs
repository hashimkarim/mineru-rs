//! `json`

use crate::*;
use std::rc::Rc;

struct Style<'a> {
    ascii: bool,
    indent: Option<String>,
    item: String,
    key: String,
    sort: bool,
    nan: bool,
    skip: bool,
    default: Option<&'a Val>,
}

pub fn quote(out: &mut String, s: &str, ascii: bool) {
    out.push('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\u{8}' => out.push_str("\\b"),
            '\u{c}' => out.push_str("\\f"),
            c if (c as u32) < 32 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c if ascii && !c.is_ascii() || c == '\u{7f}' && ascii => match text::code(c) {
                0x7f => out.push(c),
                n if n < 0x10000 => out.push_str(&format!("\\u{n:04x}")),
                _ => c.encode_utf16(&mut [0; 2]).iter().for_each(|u| out.push_str(&format!("\\u{u:04x}"))),
            },
            c => out.push(c),
        }
    }
    out.push('"');
}

fn number(f: f64, style: &Style) -> R<String> {
    if f.is_finite() {
        return Ok(pyext::float_repr(f));
    }
    if !style.nan {
        return raise(
            T::ValueError,
            format!("Out of range float values are not JSON compliant: {}", pyext::float_repr(f)),
        );
    }
    Ok(if f.is_nan() {
        "NaN"
    } else if f > 0.0 {
        "Infinity"
    } else {
        "-Infinity"
    }
    .into())
}

fn write(out: &mut String, v: &Val, style: &Style, depth: usize) -> R<()> {
    if depth > 900 {
        return raise(T::RecursionError, "maximum recursion depth exceeded while encoding a JSON object");
    }
    let line = |out: &mut String, depth: usize| {
        if let Some(i) = &style.indent {
            out.push('\n');
            for _ in 0..depth {
                out.push_str(i);
            }
        }
    };
    match v {
        Val::None => out.push_str("null"),
        Val::Bool(b) => out.push_str(if *b { "true" } else { "false" }),
        Val::Int(i) => out.push_str(&i.to_string()),
        Val::Big(b) => out.push_str(&b.to_string()),
        Val::Float(f) => out.push_str(&number(*f, style)?),
        Val::Str(s) => quote(out, s, style.ascii),
        Val::List(_) | Val::Tuple(_) => {
            let items = to_vec(v)?;
            if items.is_empty() {
                out.push_str("[]");
                return Ok(());
            }
            out.push('[');
            for (i, v) in items.iter().enumerate() {
                if i > 0 {
                    out.push_str(&style.item);
                }
                line(out, depth + 1);
                write(out, v, style, depth + 1)?;
            }
            line(out, depth);
            out.push(']');
        }
        Val::Dict(d) => {
            let mut items: Vec<(Val, Val)> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
            if items.is_empty() {
                out.push_str("{}");
                return Ok(());
            }
            if style.sort {
                let mut keys: Vec<Val> = items.iter().map(|(k, v)| Val::tuple([k.clone(), v.clone()])).collect();
                let by: Vec<Val> = items.iter().map(|(k, _)| k.clone()).collect();
                builtins::sort_by_keys(&mut keys, Some(by), false)?;
                items = keys.iter().map(|p| Ok((at(p, 0)?, at(p, 1)?))).collect::<R<_>>()?;
            }
            out.push('{');
            let mut first = true;
            for (k, v) in &items {
                let key = match k.plain() {
                    Val::Str(s) => s.to_string(),
                    Val::None => "null".into(),
                    Val::Bool(b) => {
                        if b {
                            "true".into()
                        } else {
                            "false".into()
                        }
                    }
                    Val::Int(i) => i.to_string(),
                    Val::Big(b) => b.to_string(),
                    Val::Float(f) => number(f, style)?,
                    _ if style.skip => continue,
                    k => {
                        return raise(
                            T::TypeError,
                            format!("keys must be str, int, float, bool or None, not {}", type_name(&k)),
                        );
                    }
                };
                if !first {
                    out.push_str(&style.item);
                }
                first = false;
                line(out, depth + 1);
                quote(out, &key, style.ascii);
                out.push_str(&style.key);
                write(out, v, style, depth + 1)?;
            }
            line(out, depth);
            out.push('}');
        }
        Val::Obj(o)
            if matches!(
                o.cls.payload.get(),
                Some(T::Str | T::Int | T::Float | T::List | T::Tuple | T::Dict | T::OrderedDict)
            ) =>
        {
            write(out, &v.plain(), style, depth)?
        }
        v => match style.default {
            Some(f) => write(out, &call1(f, v.clone())?, style, depth + 1)?,
            None => return raise(T::TypeError, format!("Object of type {} is not JSON serializable", type_name(v))),
        },
    }
    Ok(())
}

pub fn dumps(args: Args) -> R {
    let mut args = args;
    let flag = |v: Option<Val>, d: bool| v.map_or(Ok(d), |v| truthy(&v));
    let ascii = flag(args.take(S::ensure_ascii), true)?;
    let (sort, nan, skip) = (
        flag(args.take(S::sort_keys), false)?,
        flag(args.take(S::allow_nan), true)?,
        flag(args.take(S::skipkeys), false)?,
    );
    let indent = match args.take(S::indent) {
        None | Some(Val::None) => None,
        Some(Val::Str(s)) => Some(s.to_string()),
        Some(n) => Some(" ".repeat(index_of(&n)?.max(0) as usize)),
    };
    let default = args.take(S::default).filter(|v| !v.is_none());
    let (item, key) = match args.take(S::separators).filter(|v| !v.is_none()) {
        Some(s) => (str(&at(&s, 0)?)?.to_string(), str(&at(&s, 1)?)?.to_string()),
        None => (if indent.is_some() { "," } else { ", " }.into(), ": ".into()),
    };
    args.take(S::cls);
    let mut out = String::new();
    write(&mut out, &args.pos[0], &Style { ascii, indent, item, key, sort, nan, skip, default: default.as_ref() }, 0)?;
    Ok(Val::str(out))
}

pub fn dump(mut args: Args) -> R {
    let file = args.pos.remove(1);
    call_method(&file, S::write, Args::from([dumps(args)?]))?;
    Ok(Val::None)
}

struct Parser<'a> {
    text: &'a str,
    at: usize,
    pairs: Option<Val>,
    hook: Option<Val>,
    float: Option<Val>,
    int: Option<Val>,
    keys: std::collections::HashMap<&'a str, Val>,
}

fn fail<V>(message: &str, text: &str, byte: usize) -> R<V> {
    let at = text[..byte].chars().count();
    Err(raised(construct(T::JsonDecodeError, Args::from([Val::str(message), Val::str(text), at.into()]))?))
}

/// `JSONDecodeError(msg, doc, pos)`
pub fn fill_error(o: &Obj, args: &Args) -> R<()> {
    let [m, doc, pos] = &args.pos[..] else { return Ok(()) };
    let (msg, doc_text, at) = (str(m)?, str(doc)?, index_of(pos)?.max(0) as usize);
    let before: Vec<char> = doc_text.chars().take(at).collect();
    let line = before.iter().filter(|c| **c == '\n').count() + 1;
    let column = at + 1 - before.iter().rposition(|c| *c == '\n').map_or(0, |i| i + 1);
    for (n, v) in [
        (S::msg, m.clone()),
        (S::doc, doc.clone()),
        (S::pos, pos.clone()),
        (S::lineno, line.into()),
        (S::colno, column.into()),
    ] {
        o.set(n, v);
    }
    *o.base.borrow_mut() = Val::tuple([Val::str(format!("{}: line {line} column {column} (char {at})", &*msg))]);
    Ok(())
}

impl<'a> Parser<'a> {
    fn space(&mut self) {
        let b = self.text.as_bytes();
        while matches!(b.get(self.at), Some(b' ' | b'\t' | b'\n' | b'\r')) {
            self.at += 1;
        }
    }

    fn peek(&self) -> Option<u8> {
        self.text.as_bytes().get(self.at).copied()
    }

    fn value(&mut self, depth: usize) -> R {
        if depth > 950 {
            return raise(
                T::RecursionError,
                "maximum recursion depth exceeded while decoding a JSON array from a unicode string",
            );
        }
        let start = self.at;
        match self.peek() {
            Some(b'"') => {
                self.at += 1;
                self.string().map(Val::str)
            }
            Some(b'{') => self.object(depth),
            Some(b'[') => {
                self.at += 1;
                let mut items = vec![];
                self.space();
                if self.peek() == Some(b']') {
                    self.at += 1;
                    return Ok(Val::list(items));
                }
                loop {
                    items.push(self.value(depth + 1)?);
                    self.space();
                    match self.peek() {
                        Some(b',') => self.at += 1,
                        Some(b']') => {
                            self.at += 1;
                            return Ok(Val::list(items));
                        }
                        _ => return fail("Expecting ',' delimiter", self.text, self.at),
                    }
                    self.space();
                }
            }
            Some(b'-' | b'0'..=b'9') => self.number(),
            _ => {
                for (word, v) in [
                    ("null", Val::None),
                    ("true", Val::Bool(true)),
                    ("false", Val::Bool(false)),
                    ("NaN", Val::Float(f64::NAN)),
                    ("Infinity", Val::Float(f64::INFINITY)),
                ] {
                    if self.text[self.at..].starts_with(word) {
                        self.at += word.len();
                        return Ok(v);
                    }
                }
                fail("Expecting value", self.text, start)
            }
        }
    }

    fn number(&mut self) -> R {
        let (b, start) = (self.text.as_bytes(), self.at);
        if self.text[start..].starts_with("-Infinity") {
            self.at += 9;
            return Ok(Val::Float(f64::NEG_INFINITY));
        }
        let mut i = start + (b[start] == b'-') as usize;
        let digits = |mut i: usize| {
            while b.get(i).is_some_and(u8::is_ascii_digit) {
                i += 1;
            }
            i
        };
        match b.get(i) {
            Some(b'0') => i += 1,
            Some(b'1'..=b'9') => i = digits(i),
            _ => return fail("Expecting value", self.text, start),
        }
        let mut whole = true;
        if b.get(i) == Some(&b'.') && b.get(i + 1).is_some_and(u8::is_ascii_digit) {
            (i, whole) = (digits(i + 1), false);
        }
        if matches!(b.get(i), Some(b'e' | b'E')) {
            let j = i + 1 + matches!(b.get(i + 1), Some(b'+' | b'-')) as usize;
            if b.get(j).is_some_and(u8::is_ascii_digit) {
                (i, whole) = (digits(j), false);
            }
        }
        self.at = i;
        let t = &self.text[start..i];
        if whole {
            return match &self.int {
                Some(f) => call1(f, Val::str(t)),
                None => Ok(builtins::parse_int(t, 10).unwrap_or(Val::Int(0))),
            };
        }
        match &self.float {
            Some(f) => call1(f, Val::str(t)),
            None => Ok(Val::Float(t.parse().unwrap_or(0.0))),
        }
    }

    /// The rest of a string after its opening quote.
    fn string(&mut self) -> R<String> {
        let begin = self.at - 1;
        let b = self.text.as_bytes();
        let mut out = String::new();
        loop {
            let from = self.at;
            while b.get(self.at).is_some_and(|c| !matches!(c, b'"' | b'\\' | 0..32)) {
                self.at += 1;
            }
            out.push_str(&self.text[from..self.at]);
            match self.peek() {
                None => return fail("Unterminated string starting at", self.text, begin),
                Some(b'"') => {
                    self.at += 1;
                    return Ok(out);
                }
                Some(b'\\') => {
                    self.at += 1;
                    let c = match self.peek() {
                        None => return fail("Unterminated string starting at", self.text, begin),
                        Some(b'"') => '"',
                        Some(b'\\') => '\\',
                        Some(b'/') => '/',
                        Some(b'b') => '\u{8}',
                        Some(b'f') => '\u{c}',
                        Some(b'n') => '\n',
                        Some(b'r') => '\r',
                        Some(b't') => '\t',
                        Some(b'u') => {
                            let hex = |at: usize| {
                                b.get(at..at + 4)
                                    .filter(|h| h.iter().all(u8::is_ascii_hexdigit))
                                    .and_then(|h| u32::from_str_radix(std::str::from_utf8(h).ok()?, 16).ok())
                            };
                            let Some(mut n) = hex(self.at + 1) else {
                                return fail("Invalid \\uXXXX escape", self.text, self.at + 1);
                            };
                            self.at += 5;
                            if (0xD800..0xDC00).contains(&n)
                                && b.get(self.at..self.at + 2) == Some(b"\\u")
                                && let Some(low @ 0xDC00..0xE000) = hex(self.at + 2)
                            {
                                n = 0x10000 + ((n - 0xD800) << 10) + (low - 0xDC00);
                                self.at += 6;
                            }
                            out.extend(text::chr(n));
                            continue;
                        }
                        Some(_) => return fail("Invalid \\escape", self.text, self.at - 1),
                    };
                    out.push(c);
                    self.at += 1;
                }
                Some(_) => return fail("Invalid control character at", self.text, self.at),
            }
        }
    }

    fn object(&mut self, depth: usize) -> R {
        self.at += 1;
        let mut pairs: Vec<(Val, Val)> = vec![];
        self.space();
        if self.peek() == Some(b'}') {
            self.at += 1;
        } else {
            loop {
                if self.peek() != Some(b'"') {
                    return fail("Expecting property name enclosed in double quotes", self.text, self.at);
                }
                self.at += 1;
                let from = self.at;
                let key = self.string()?;
                let raw = &self.text[from..self.at - 1];
                let key = if raw.len() == key.len() {
                    self.keys.entry(raw).or_insert_with(|| Val::str(key)).clone()
                } else {
                    Val::str(key)
                };
                self.space();
                if self.peek() != Some(b':') {
                    return fail("Expecting ':' delimiter", self.text, self.at);
                }
                self.at += 1;
                self.space();
                let v = self.value(depth + 1)?;
                pairs.push((key, v));
                self.space();
                match self.peek() {
                    Some(b',') => self.at += 1,
                    Some(b'}') => {
                        self.at += 1;
                        break;
                    }
                    _ => return fail("Expecting ',' delimiter", self.text, self.at),
                }
                self.space();
            }
        }
        if let Some(f) = &self.pairs {
            return call1(f, Val::list(pairs.into_iter().map(|(k, v)| Val::tuple([k, v])).collect()));
        }
        let mut d = Dict::with_capacity(pairs.len());
        for (k, v) in pairs {
            d.insert(k, v)?;
        }
        match &self.hook {
            Some(f) => call1(f, Val::dict(d)),
            None => Ok(Val::dict(d)),
        }
    }
}

pub fn loads(mut args: Args) -> R {
    let text = match &args.pos[0] {
        Val::Str(s) => s.clone(),
        v => match buffer(v) {
            Some(b) => {
                let enc = match b[..] {
                    [0xEF, 0xBB, 0xBF, ..] => "utf-8-sig",
                    [0xFF, 0xFE, ..] | [0xFE, 0xFF, ..] => "utf-16",
                    [0, _, ..] => "utf-16-be",
                    [_, 0, ..] => "utf-16-le",
                    _ => "utf-8",
                };
                Str::new(codecs::decode(&b, enc, "surrogatepass")?)
            }
            None => {
                return raise(
                    T::TypeError,
                    format!("the JSON object must be str, bytes or bytearray, not {}", type_name(v)),
                );
            }
        },
    };
    if text.starts_with('\u{feff}') {
        return fail("Unexpected UTF-8 BOM (decode using utf-8-sig)", &text, 0);
    }
    let mut hook = |n: Sym| args.take(n).filter(|v| !v.is_none());
    let mut p = Parser {
        text: &text,
        at: 0,
        pairs: hook(S::object_pairs_hook),
        hook: hook(S::object_hook),
        float: hook(S::parse_float),
        int: hook(S::parse_int),
        keys: Default::default(),
    };
    p.space();
    let v = p.value(0)?;
    p.space();
    if p.at < text.len() {
        return fail("Extra data", &text, p.at);
    }
    Ok(v)
}

pub fn load(mut args: Args) -> R {
    args.pos[0] = call_method(&args.pos[0], S::read, Args::default())?;
    loads(args)
}

/// `json.JSONDecoder().raw_decode(text, at)`
struct Decoder;

impl Native for Decoder {
    fn class(&self) -> Rc<Class> {
        thread_class!("JSONDecoder", "json.decoder")
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        match name {
            S::decode => loads(Args::from([args.pos[0].clone()])).map(Some),
            S::raw_decode => {
                let s = str(&args.pos[0])?;
                let from = args.pos.get(1).or(args.kw.first().map(|(_, v)| v)).map_or(Ok(0), index_of)? as usize;
                let mut p = Parser {
                    text: &s,
                    at: s.byte_of_index(from),
                    pairs: None,
                    hook: None,
                    float: None,
                    int: None,
                    keys: Default::default(),
                };
                let v = p.value(0)?;
                Ok(Some(Val::tuple([v, s.index_of_byte(p.at).into()])))
            }
            _ => Ok(None),
        }
    }
    fn repr(&self) -> R<String> {
        Ok("<json.decoder.JSONDecoder object at 0x7f0000000000>".into())
    }
}

#[allow(non_snake_case)]
pub fn JSONDecoder(_: Args) -> R {
    Ok(Val::native(Decoder))
}

native_module!("json"; dumps, dump, loads, load, JSONDecoder; JSONDecodeError = tval(T::JsonDecodeError));

//! The methods of `str`, `bytes` and `bytearray`.

use crate::*;
use pyext::{is_alnum, is_alpha, is_digit, is_lower, is_numeric, is_printable, is_space, is_upper};
use std::rc::Rc;

fn want<'a>(v: &'a Val, what: &str) -> R<std::borrow::Cow<'a, str>> {
    match v {
        Val::Str(s) => Ok((&**s).into()),
        Val::Obj(_) => match v.plain() {
            Val::Str(s) => Ok(s.to_string().into()),
            _ => raise(T::TypeError, format!("{what} must be str, not {}", type_name(v))),
        },
        _ => raise(T::TypeError, format!("{what} must be str, not {}", type_name(v))),
    }
}

pub fn find_bytes(hay: &[u8], needle: &[u8], from: usize) -> Option<usize> {
    if needle.is_empty() {
        return (from <= hay.len()).then_some(from);
    }
    if from >= hay.len() {
        return None;
    }
    let first = needle[0];
    let last = hay.len().checked_sub(needle.len())?;
    let mut i = from;
    while i <= last {
        i += hay[i..=last].iter().position(|b| *b == first)?;
        if hay[i..].starts_with(needle) {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn rfind_bytes(hay: &[u8], needle: &[u8]) -> Option<usize> {
    (0..=hay.len().checked_sub(needle.len())?).rev().find(|&i| hay[i..].starts_with(needle))
}

/// The optional `start` and `end` of `find`, `count`, `startswith`.
fn window(args: &[Val], len: usize) -> R<(usize, usize, bool)> {
    let none = Val::None;
    let (from, to) = (args.first().unwrap_or(&none), args.get(1).unwrap_or(&none));
    let beyond = matches!(from, Val::Int(i) if *i > len as i64);
    let (a, b, _) = slice_bounds(from, to, &Val::None, len)?;
    Ok((a as usize, b as usize, beyond || a > b))
}

pub fn is_line_end(c: char) -> bool {
    matches!(c, '\n'..='\r' | '\x1c'..='\x1e' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

pub fn lower(s: &str) -> String {
    if s.is_ascii() { s.to_ascii_lowercase() } else { s.to_lowercase() }
}

pub fn upper(s: &str) -> String {
    if s.is_ascii() { s.to_ascii_uppercase() } else { s.to_uppercase() }
}

/// `str.casefold`
pub fn casefold(s: &str) -> String {
    if s.is_ascii() {
        return s.to_ascii_lowercase();
    }
    let mut out = String::with_capacity(s.len());
    for c in s.chars() {
        match unidata::FOLDS.binary_search_by_key(&c, |f| f.0) {
            Ok(i) => out.push_str(unidata::FOLDS[i].1),
            Err(_) => out.extend(c.to_lowercase()),
        }
    }
    out
}

/// The title case of a character.
fn title_char(c: char) -> String {
    match unidata::TITLES.binary_search_by_key(&c, |f| f.0) {
        Ok(i) => unidata::TITLES[i].1.into(),
        Err(_) => c.to_uppercase().collect(),
    }
}

fn is_title_case(c: char) -> bool {
    pyext::category(c) == "Lt"
}

fn is_cased(c: char) -> bool {
    is_upper(c) || is_lower(c) || is_title_case(c)
}

fn title(s: &str) -> String {
    let (mut out, mut inside) = (String::with_capacity(s.len()), false);
    for c in s.chars() {
        if inside {
            out.extend(c.to_lowercase())
        } else {
            out.push_str(&title_char(c))
        }
        inside = is_cased(c);
    }
    out
}

fn capitalize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        Some(c) => title_char(c) + &lower(chars.as_str()),
        None => String::new(),
    }
}

/// The value of a decimal digit of any script.
pub fn decimal_value(c: char) -> Option<u32> {
    if c.is_ascii() || !is_decimal(c) {
        return c.to_digit(10);
    }
    unidata::DIGITS.binary_search_by_key(&c, |d| d.0).ok().map(|i| unidata::DIGITS[i].1 as u32)
}

pub fn is_decimal(c: char) -> bool {
    if c.is_ascii() { c.is_ascii_digit() } else { pyext::category(c) == "Nd" }
}

fn all_of(s: &str, f: fn(char) -> bool) -> Val {
    Val::Bool(!s.is_empty() && s.chars().all(f))
}

/// Whether every cased character passes and there is one.
fn cased(s: &str, wanted: fn(char) -> bool) -> Val {
    let mut any = false;
    for c in s.chars() {
        if wanted(c) {
            any = true;
        } else if is_cased(c) {
            return Val::Bool(false);
        }
    }
    Val::Bool(any)
}

fn is_title(s: &str) -> bool {
    let (mut any, mut before) = (false, false);
    for c in s.chars() {
        if is_upper(c) || is_title_case(c) {
            if before {
                return false;
            }
            (any, before) = (true, true);
        } else if is_lower(c) {
            if !before {
                return false;
            }
            (any, before) = (true, true);
        } else {
            before = false;
        }
    }
    any
}

pub fn is_identifier(s: &str) -> bool {
    let start = |c: char| c == '_' || is_alpha(c) || pyext::category(c) == "Nl";
    let more = |c: char| start(c) || matches!(pyext::category(c), "Mn" | "Mc" | "Nd" | "Pc");
    let mut chars = s.chars();
    chars.next().is_some_and(start) && chars.all(more)
}

fn split(s: &str, sep: &Val, most: i64) -> R<Vec<Val>> {
    if sep.is_none() {
        let mut out = vec![];
        let mut rest = s.trim_start_matches(is_space);
        while !rest.is_empty() {
            if most >= 0 && out.len() as i64 == most {
                out.push(Val::str(rest.trim_end_matches(is_space)));
                break;
            }
            let end = rest.find(is_space).unwrap_or(rest.len());
            out.push(Val::str(&rest[..end]));
            rest = rest[end..].trim_start_matches(is_space);
        }
        return Ok(out);
    }
    let sep = want(sep, "sep")?;
    if sep.is_empty() {
        return raise(T::ValueError, "empty separator");
    }
    Ok(if most < 0 {
        s.split(&*sep).map(Val::str).collect()
    } else {
        s.splitn(most as usize + 1, &*sep).map(Val::str).collect()
    })
}

fn rsplit(s: &str, sep: &Val, most: i64) -> R<Vec<Val>> {
    if most < 0 {
        return split(s, sep, -1);
    }
    let mut out = vec![];
    if sep.is_none() {
        let mut rest = s.trim_end_matches(is_space);
        while !rest.is_empty() {
            if out.len() as i64 == most {
                out.push(Val::str(rest.trim_start_matches(is_space)));
                break;
            }
            let start = rest.char_indices().rev().find(|(_, c)| is_space(*c)).map_or(0, |(i, c)| i + c.len_utf8());
            out.push(Val::str(&rest[start..]));
            rest = rest[..start].trim_end_matches(is_space);
        }
    } else {
        let sep = want(sep, "sep")?;
        if sep.is_empty() {
            return raise(T::ValueError, "empty separator");
        }
        out = s.rsplitn(most as usize + 1, &*sep).map(Val::str).collect();
    }
    out.reverse();
    Ok(out)
}

/// `''.join(...)`
pub fn join(sep: &str, items: &Val) -> R {
    let items = to_vec(items)?;
    if let [Val::Str(only)] = &items[..] {
        return Ok(Val::Str(only.clone()));
    }
    let mut out = String::with_capacity(items.len() * 8);
    for (i, v) in items.iter().enumerate() {
        if i > 0 {
            out.push_str(sep);
        }
        match v {
            Val::Str(s) => out.push_str(s),
            v => match v.plain() {
                Val::Str(s) => out.push_str(&s),
                _ => {
                    return raise(
                        T::TypeError,
                        format!("sequence item {i}: expected str instance, {} found", type_name(v)),
                    );
                }
            },
        }
    }
    Ok(Val::str(out))
}

fn affix(s: &Str, args: &[Val], test: fn(&str, &str) -> bool, name: &str) -> R {
    let (from, to, beyond) = window(&args[1..], s.count())?;
    let part = if from == 0 && to >= s.count() { s.clone() } else { s.sub(from, to) };
    let one = |v: &Val| -> R<bool> {
        match v.plain() {
            Val::Str(a) => Ok(!(beyond && args.len() > 1) && test(&part, &a)),
            _ => raise(T::TypeError, format!("{name} first arg must be str or a tuple of str, not {}", type_name(v))),
        }
    };
    if let Val::Tuple(all) = &args[0] {
        for v in all.iter() {
            if one(v)? {
                return Ok(Val::Bool(true));
            }
        }
        return Ok(Val::Bool(false));
    }
    Ok(Val::Bool(one(&args[0])?))
}

fn pad(s: &Str, args: &[Val], name: Sym) -> R {
    let width = index_of(&args[0])?.max(0) as usize;
    let fill = match args.get(1) {
        Some(Val::Str(f)) if f.count() == 1 => f.to_string(),
        None => " ".into(),
        _ => return raise(T::TypeError, "The fill character must be exactly one character long"),
    };
    let missing = width.saturating_sub(s.count());
    if missing == 0 {
        return Ok(Val::Str(s.clone()));
    }
    let left = match name {
        S::ljust => 0,
        S::rjust => missing,
        _ => missing / 2 + (missing & width & 1),
    };
    Ok(Val::str(format!("{}{}{}", fill.repeat(left), &**s, fill.repeat(missing - left))))
}

fn strip<'a>(s: &'a str, what: Option<&Val>, name: Sym) -> R<&'a str> {
    let (left, right) = (name != S::rstrip, name != S::lstrip);
    let trim = |f: &dyn Fn(char) -> bool| {
        let s = if left { s.trim_start_matches(f) } else { s };
        if right { s.trim_end_matches(f) } else { s }
    };
    Ok(match what {
        None | Some(Val::None) => trim(&is_space),
        Some(v) => {
            let set = want(v, "strip arg")?;
            trim(&|c| set.contains(c))
        }
    })
}

/// Looks for `needle` in a window given by code points; answers a code point index.
fn find(s: &Str, args: &[Val], last: bool) -> R<Option<usize>> {
    let needle = want(&args[0], "argument 1")?;
    let (from, to, beyond) = window(&args[1..], s.count())?;
    if beyond {
        return Ok(None);
    }
    let (a, b) = (s.byte_of_index(from), s.byte_of_index(to));
    let part = &s[a..b];
    let at = if last { part.rfind(&*needle) } else { part.find(&*needle) };
    Ok(at.map(|i| s.index_of_byte(a + i)))
}

/// A method of `str`, or `None` if it has none of that name.
pub fn call(s: &Str, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let own = |r: &str| if r.len() == s.len() { Val::Str(s.clone()) } else { Val::str(r) };
    if !args.kw.is_empty() {
        let kw = std::mem::take(&mut args.kw);
        let names: &[Sym] = match name {
            S::split | S::rsplit => &[S::sep, S::maxsplit],
            S::splitlines => &[S::keepends],
            S::encode => &[S::encoding, S::errors],
            S::expandtabs => &[S::tabsize],
            S::replace => &[S::old, S::new, S::count],
            S::format => {
                return format::format_method(s, &args.pos, &kw).map(|s| Some(Val::str(s)));
            }
            _ => return raise(T::TypeError, format!("str.{}() takes no keyword arguments", &*name.name())),
        };
        for (n, v) in kw {
            let Some(at) = names.iter().position(|x| *x == n) else {
                return raise(
                    T::TypeError,
                    format!("'{}' is an invalid keyword argument for {}()", &*n.name(), &*name.name()),
                );
            };
            while args.pos.len() <= at {
                args.pos.push(Val::None);
            }
            args.pos[at] = v;
        }
    }
    let a = &args.pos[..];
    let need = match name {
        S::join
        | S::startswith
        | S::endswith
        | S::find
        | S::rfind
        | S::index
        | S::rindex
        | S::count
        | S::partition
        | S::rpartition
        | S::removeprefix
        | S::removesuffix
        | S::translate
        | S::ljust
        | S::rjust
        | S::center
        | S::zfill => 1,
        S::replace => 2,
        _ => 0,
    };
    if a.len() < need {
        return raise(T::TypeError, format!("{}() takes at least {need} argument ({} given)", &*name.name(), a.len()));
    }
    let limit = |i: usize| -> R<i64> { a.get(i).map_or(Ok(-1), |v| if v.is_none() { Ok(-1) } else { index_of(v) }) };
    Ok(Some(match name {
        S::strip | S::lstrip | S::rstrip => own(strip(s, a.first(), name)?),
        S::startswith => affix(s, a, |s, a| s.starts_with(a), "startswith")?,
        S::endswith => affix(s, a, |s, a| s.ends_with(a), "endswith")?,
        S::join => join(s, &a[0])?,
        S::split => Val::list(split(s, a.first().unwrap_or(&Val::None), limit(1)?)?),
        S::rsplit => Val::list(rsplit(s, a.first().unwrap_or(&Val::None), limit(1)?)?),
        S::lower => Val::str(lower(s)),
        S::upper => Val::str(upper(s)),
        S::casefold => Val::str(casefold(s)),
        S::title => Val::str(title(s)),
        S::capitalize => Val::str(capitalize(s)),
        S::swapcase => Val::str(
            s.chars()
                .map(|c| {
                    if is_upper(c) {
                        c.to_lowercase().collect::<String>()
                    } else if is_lower(c) {
                        c.to_uppercase().collect()
                    } else {
                        c.to_string()
                    }
                })
                .collect::<String>(),
        ),
        S::replace => {
            let (old, new) = (want(&a[0], "replace() argument 1")?, want(&a[1], "replace() argument 2")?);
            let most = limit(2)?;
            if !s.contains(&*old) {
                Val::Str(s.clone())
            } else if most < 0 {
                Val::str(s.replace(&*old, &new))
            } else {
                Val::str(s.replacen(&*old, &new, most as usize))
            }
        }
        S::find => find(s, a, false)?.map_or(Val::Int(-1), Val::from),
        S::rfind => find(s, a, true)?.map_or(Val::Int(-1), Val::from),
        S::index | S::rindex => match find(s, a, name == S::rindex)? {
            Some(i) => i.into(),
            None => return raise(T::ValueError, "substring not found"),
        },
        S::count => {
            let needle = want(&a[0], "argument 1")?;
            let (from, to, beyond) = window(&a[1..], s.count())?;
            if beyond {
                Val::Int(0)
            } else if needle.is_empty() {
                Val::from(to - from + 1)
            } else {
                Val::from(s[s.byte_of_index(from)..s.byte_of_index(to)].matches(&*needle).count())
            }
        }
        S::isalpha => all_of(s, is_alpha),
        S::isdigit => all_of(s, is_digit),
        S::isdecimal => all_of(s, is_decimal),
        S::isnumeric => all_of(s, is_numeric),
        S::isalnum => all_of(s, is_alnum),
        S::isspace => all_of(s, is_space),
        S::isascii => Val::Bool(s.is_ascii()),
        S::isprintable => Val::Bool(s.chars().all(is_printable)),
        S::isupper => cased(s, is_upper),
        S::islower => cased(s, is_lower),
        S::istitle => Val::Bool(is_title(s)),
        S::isidentifier => Val::Bool(is_identifier(s)),
        S::partition | S::rpartition => {
            let sep = want(&a[0], "sep")?;
            if sep.is_empty() {
                return raise(T::ValueError, "empty separator");
            }
            let found = if name == S::partition { s.split_once(&*sep) } else { s.rsplit_once(&*sep) };
            let empty = Val::str("");
            match found {
                Some((x, y)) => Val::tuple([Val::str(x), Val::str(&*sep), Val::str(y)]),
                None if name == S::partition => Val::tuple([Val::Str(s.clone()), empty.clone(), empty]),
                None => Val::tuple([empty.clone(), empty, Val::Str(s.clone())]),
            }
        }
        S::splitlines => {
            let keep = a.first().is_some_and(|v| truthy(v).unwrap_or(false));
            let lines = if keep { pyext::split_lines_keep(s) } else { pyext::split_lines(s) };
            Val::list(lines.into_iter().map(Val::str).collect())
        }
        S::removeprefix => own(s.strip_prefix(&*want(&a[0], "removeprefix() argument")?).unwrap_or(s)),
        S::removesuffix => own(s.strip_suffix(&*want(&a[0], "removesuffix() argument")?).unwrap_or(s)),
        S::ljust | S::rjust | S::center => pad(s, a, name)?,
        S::zfill => {
            let missing = (index_of(&a[0])?.max(0) as usize).saturating_sub(s.count());
            let sign = s.starts_with(['+', '-']) as usize;
            Val::str(format!("{}{}{}", &s[..sign], "0".repeat(missing), &s[sign..]))
        }
        S::expandtabs => {
            let size = a.first().map_or(Ok(8), index_of)?.max(0) as usize;
            let (mut out, mut column) = (String::new(), 0);
            for c in s.chars() {
                match c {
                    '\t' if size > 0 => {
                        let n = size - column % size;
                        out.extend(std::iter::repeat_n(' ', n));
                        column += n;
                    }
                    '\t' => {}
                    c => {
                        out.push(c);
                        column = if matches!(c, '\n' | '\r') { 0 } else { column + 1 };
                    }
                }
            }
            Val::str(out)
        }
        S::translate => {
            let mut out = String::with_capacity(s.len());
            for c in s.chars() {
                match getitem(&a[0], &Val::Int(text::code(c) as i64)) {
                    Ok(Val::None) => {}
                    Ok(Val::Str(t)) => out.push_str(&t),
                    Ok(v) => out.push(builtins::to_char(index_of(&v)?)?),
                    Err(e) if e.is(T::LookupError) => out.push(c),
                    Err(e) => return Err(e),
                }
            }
            Val::str(out)
        }
        S::encode => {
            let (enc, errors) = (
                a.first().filter(|v| !v.is_none()).map_or(Ok("utf-8".into()), |v| want(v, "encoding"))?,
                a.get(1).filter(|v| !v.is_none()).map_or(Ok("strict".into()), |v| want(v, "errors"))?,
            );
            Val::bytes(codecs::encode(s, &enc, &errors)?)
        }
        S::format => Val::str(format::format_method(s, a, &args.kw)?),
        S::format_map => {
            let mut all = Args::default();
            all.extend_kw(&a[0])?;
            Val::str(format::format_method(s, &[], &all.kw)?)
        }
        S::__len__ => Val::from(s.count()),
        S::__contains__ => Val::Bool(contains(&Val::Str(s.clone()), &a[0])?),
        S::__str__ => Val::Str(s.clone()),
        S::__eq__ => Val::Bool(eq(&Val::Str(s.clone()), &a[0])?),
        S::__hash__ => Val::Int(s.hash()),
        S::__format__ => Val::str(format::format(&Val::Str(s.clone()), &*want(&a[0], "format")?)?),
        S::__getitem__ => getitem(&Val::Str(s.clone()), &a[0])?,
        S::__iter__ => Val::iter(It::Text(s.clone(), 0)),
        S::__add__ => ops::binary(Op::Add, &Val::Str(s.clone()), &a[0])?,
        _ => return Ok(None),
    }))
}

fn same_kind(mutable: bool, data: impl Into<Vec<u8>>) -> Val {
    if mutable { Val::ByteArray(Rc::new(data.into().into())) } else { Val::bytes(data) }
}

/// A method of `bytes` or `bytearray`.
pub fn call_bytes(this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let mutable = matches!(this, Val::ByteArray(_));
    let data = buffer(this).unwrap_or_default();
    let make = |d: &[u8]| same_kind(mutable, d);
    if name == S::decode {
        let [enc, errors] = std::mem::take(args).bind("decode", ["encoding", "errors"], 0)?;
        let enc = if matches!(enc, Val::Unbound) { "utf-8".into() } else { want(&enc, "encoding")? };
        let errors = if matches!(errors, Val::Unbound) { "strict".into() } else { want(&errors, "errors")? };
        return Ok(Some(Val::str(codecs::decode(&data, &enc, &errors)?)));
    }
    let a = &args.pos[..];
    let arg = |i: usize| -> R<Vec<u8>> {
        match a.get(i) {
            Some(Val::Int(n)) if (0..256).contains(n) => Ok(vec![*n as u8]),
            Some(v) => match buffer(v) {
                Some(b) => Ok(b.into_owned()),
                None => raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(v))),
            },
            None => raise(T::TypeError, format!("{}() takes at least 1 argument", &*name.name())),
        }
    };
    let white = |b: &u8| matches!(b, b' ' | b'\t'..=b'\r');
    if let Val::ByteArray(b) = this {
        match name {
            S::append => {
                b.borrow_mut().push(index_of(&a[0])? as u8);
                return Ok(Some(Val::None));
            }
            S::extend => {
                let more = match buffer(&a[0]) {
                    Some(m) => m.into_owned(),
                    None => to_vec(&a[0])?.iter().map(|v| index_of(v).map(|i| i as u8)).collect::<R<_>>()?,
                };
                b.borrow_mut().extend(more);
                return Ok(Some(Val::None));
            }
            S::clear => {
                b.borrow_mut().clear();
                return Ok(Some(Val::None));
            }
            S::pop => {
                return match b.borrow_mut().pop() {
                    Some(x) => Ok(Some(x.into())),
                    None => raise(T::IndexError, "pop from empty bytearray"),
                };
            }
            _ => {}
        }
    }
    Ok(Some(match name {
        S::hex => {
            let sep = a.first().map(|v| str(v)).transpose()?;
            let all: Vec<String> = data.iter().map(|b| format!("{b:02x}")).collect();
            Val::str(all.join(sep.as_deref().unwrap_or("")))
        }
        S::startswith | S::endswith => {
            let (from, to, beyond) = window(&a[1..], data.len())?;
            let part = if beyond { &[][..] } else { &data[from..to] };
            let all = if let Val::Tuple(t) = &a[0] { t.to_vec() } else { vec![a[0].clone()] };
            let mut found = false;
            for v in &all {
                let Some(x) = buffer(v) else {
                    return raise(T::TypeError, "startswith first arg must be bytes or a tuple of bytes");
                };
                found |= if name == S::startswith { part.starts_with(&x) } else { part.ends_with(&x) };
            }
            Val::Bool(found && !beyond)
        }
        S::find | S::rfind | S::index | S::rindex => {
            let x = arg(0)?;
            let (from, to, beyond) = window(&a[1..], data.len())?;
            let at = if beyond {
                None
            } else if matches!(name, S::find | S::index) {
                find_bytes(&data[..to], &x, from)
            } else {
                rfind_bytes(&data[from..to], &x).map(|i| i + from)
            };
            match at {
                Some(i) => i.into(),
                None if matches!(name, S::find | S::rfind) => Val::Int(-1),
                None => return raise(T::ValueError, "subsection not found"),
            }
        }
        S::count => {
            let x = arg(0)?;
            let (from, to, beyond) = window(&a[1..], data.len())?;
            let (mut n, mut i) = (0i64, from);
            if !beyond {
                while let Some(at) = find_bytes(&data[..to], &x, i) {
                    n += 1;
                    i = at + x.len().max(1);
                }
            }
            Val::Int(n)
        }
        S::strip | S::lstrip | S::rstrip => {
            let set = if a.is_empty() || a[0].is_none() { None } else { Some(arg(0)?) };
            let drop = |b: &u8| set.as_ref().map_or_else(|| white(b), |s| s.contains(b));
            let mut d = &data[..];
            while name != S::rstrip && d.first().is_some_and(drop) {
                d = &d[1..];
            }
            while name != S::lstrip && d.last().is_some_and(drop) {
                d = &d[..d.len() - 1];
            }
            make(d)
        }
        S::split => {
            let most = a.get(1).map_or(Ok(-1), index_of)?;
            let mut out = vec![];
            if a.is_empty() || a[0].is_none() {
                let mut d = &data[..];
                loop {
                    d = &d[d.iter().position(|b| !white(b)).unwrap_or(d.len())..];
                    if d.is_empty() {
                        break;
                    }
                    if most >= 0 && out.len() as i64 == most {
                        let end = d.iter().rposition(|b| !white(b)).map_or(0, |i| i + 1);
                        out.push(make(&d[..end]));
                        break;
                    }
                    let end = d.iter().position(white).unwrap_or(d.len());
                    out.push(make(&d[..end]));
                    d = &d[end..];
                }
            } else {
                let sep = arg(0)?;
                if sep.is_empty() {
                    return raise(T::ValueError, "empty separator");
                }
                let mut from = 0;
                while most < 0 || (out.len() as i64) < most {
                    let Some(i) = find_bytes(&data, &sep, from) else { break };
                    out.push(make(&data[from..i]));
                    from = i + sep.len();
                }
                out.push(make(&data[from..]));
            }
            Val::list(out)
        }
        S::splitlines => {
            let keep = a.first().is_some_and(|v| truthy(v).unwrap_or(false));
            let (mut out, mut from) = (vec![], 0);
            while from < data.len() {
                let end = data[from..].iter().position(|b| matches!(b, b'\n' | b'\r')).map_or(data.len(), |i| from + i);
                let next = if data[end..].starts_with(b"\r\n") { end + 2 } else { (end + 1).min(data.len()) };
                out.push(make(&data[from..if keep { next } else { end }]));
                from = next;
            }
            Val::list(out)
        }
        S::partition => {
            let sep = arg(0)?;
            match find_bytes(&data, &sep, 0) {
                Some(i) => Val::tuple([make(&data[..i]), make(&sep), make(&data[i + sep.len()..])]),
                None => Val::tuple([make(&data), make(b""), make(b"")]),
            }
        }
        S::rpartition => {
            let sep = arg(0)?;
            match rfind_bytes(&data, &sep) {
                Some(i) => Val::tuple([make(&data[..i]), make(&sep), make(&data[i + sep.len()..])]),
                None => Val::tuple([make(b""), make(b""), make(&data)]),
            }
        }
        S::replace => {
            let (old, new) = (arg(0)?, arg(1)?);
            let (mut out, mut from) = (Vec::with_capacity(data.len()), 0);
            if old.is_empty() {
                return raise(T::ValueError, "replacing empty bytes is not supported");
            }
            while let Some(i) = find_bytes(&data, &old, from) {
                out.extend_from_slice(&data[from..i]);
                out.extend_from_slice(&new);
                from = i + old.len();
            }
            out.extend_from_slice(&data[from..]);
            make(&out)
        }
        S::join => {
            let mut out = vec![];
            for (i, v) in to_vec(&a[0])?.iter().enumerate() {
                if i > 0 {
                    out.extend_from_slice(&data);
                }
                match buffer(v) {
                    Some(b) => out.extend_from_slice(&b),
                    None => {
                        return raise(
                            T::TypeError,
                            format!("sequence item {i}: expected a bytes-like object, {} found", type_name(v)),
                        );
                    }
                }
            }
            make(&out)
        }
        S::lower => make(&data.to_ascii_lowercase()),
        S::upper => make(&data.to_ascii_uppercase()),
        S::isdigit => Val::Bool(!data.is_empty() && data.iter().all(u8::is_ascii_digit)),
        S::isalpha => Val::Bool(!data.is_empty() && data.iter().all(u8::is_ascii_alphabetic)),
        S::isalnum => Val::Bool(!data.is_empty() && data.iter().all(u8::is_ascii_alphanumeric)),
        S::isspace => Val::Bool(!data.is_empty() && data.iter().all(white)),
        S::isascii => Val::Bool(data.is_ascii()),
        S::removeprefix => {
            let x = arg(0)?;
            make(data.strip_prefix(&x[..]).unwrap_or(&data))
        }
        S::removesuffix => {
            let x = arg(0)?;
            make(data.strip_suffix(&x[..]).unwrap_or(&data))
        }
        S::ljust | S::rjust | S::zfill => {
            let width = index_of(&a[0])?.max(0) as usize;
            let fill = if name == S::zfill {
                b'0'
            } else if a.len() > 1 {
                arg(1)?[0]
            } else {
                b' '
            };
            let more = vec![fill; width.saturating_sub(data.len())];
            make(&if name == S::ljust { [&data[..], &more].concat() } else { [&more, &data[..]].concat() })
        }
        S::translate => {
            let table = if a[0].is_none() { None } else { Some(arg(0)?) };
            let gone = args
                .kw
                .iter()
                .find(|(n, _)| *n == S::delete)
                .map(|(_, v)| v)
                .or(a.get(1))
                .and_then(buffer)
                .map(|b| b.into_owned())
                .unwrap_or_default();
            make(
                &data
                    .iter()
                    .filter(|b| !gone.contains(b))
                    .map(|b| table.as_ref().map_or(*b, |t| t[*b as usize]))
                    .collect::<Vec<_>>(),
            )
        }
        S::copy => make(&data),
        S::tobytes => Val::bytes(data.into_owned()),
        S::__len__ => data.len().into(),
        _ => return Ok(None),
    }))
}

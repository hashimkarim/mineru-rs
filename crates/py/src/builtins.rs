//! The builtin functions and the constructors of the builtin types.

use crate::*;
use num_bigint::BigInt;
use num_traits::{FromPrimitive, Num as _, Signed, ToPrimitive};
use std::rc::Rc;

pub fn default_repr(v: &Val) -> String {
    format!("<{} object at {:#x}>", class_of(v).full_name(), v.address().unwrap_or(0))
}

pub fn ascii(v: &Val) -> R<String> {
    let mut out = String::new();
    for c in repr(v)?.chars() {
        match text::code(c) {
            n @ 0..=0x7f => out.push(n as u8 as char),
            n @ 0x80..=0xff => out.push_str(&format!("\\x{n:02x}")),
            n @ 0x100..=0xffff => out.push_str(&format!("\\u{n:04x}")),
            n => out.push_str(&format!("\\U{n:08x}")),
        }
    }
    Ok(out)
}

pub fn to_char(code: i64) -> R<char> {
    match u32::try_from(code).ok().and_then(text::chr) {
        Some(c) => Ok(c),
        None => raise(T::ValueError, "chr() arg not in range(0x110000)"),
    }
}

pub fn chr(v: &Val) -> R {
    to_char(index_of(v)?).map(|c| Val::Str(Str::from_char(c)))
}

pub fn ord(v: &Val) -> R {
    let (n, got) = match v {
        Val::Str(s) if s.count() == 1 => return Ok(text::code(s.char_at(0).unwrap_or('\0')).into()),
        Val::Bytes(b) if b.len() == 1 => return Ok(b[0].into()),
        Val::Obj(_) if is_a(v, T::Str) => return ord(&v.plain()),
        Val::Str(s) => (s.count(), "string"),
        Val::Bytes(b) => (b.len(), "bytes"),
        v => return raise(T::TypeError, format!("ord() expected string of length 1, but {} found", type_name(v))),
    };
    raise(T::TypeError, format!("ord() expected a character, but {got} of length {n} found"))
}

pub fn abs(v: &Val) -> R {
    Ok(match v {
        Val::Float(f) => Val::Float(f.abs()),
        Val::Int(i) => i.checked_abs().map_or_else(|| big(BigInt::from(*i).abs()), Val::Int),
        Val::Bool(b) => Val::Int(*b as i64),
        Val::Big(b) => big(b.abs()),
        Val::Native(n) => match n.unary(v, 'a')? {
            Some(v) => v,
            None => return raise(T::TypeError, format!("bad operand type for abs(): '{}'", type_name(v))),
        },
        Val::Obj(o) if let Some(f) = o.cls.find(S::__abs__) => call1(&f, v.clone())?,
        Val::Obj(o) if o.cls.payload.get().is_some() => abs(&v.plain())?,
        v => return raise(T::TypeError, format!("bad operand type for abs(): '{}'", type_name(v))),
    })
}

pub fn float_to_int(f: f64) -> R {
    if f.is_nan() {
        return raise(T::ValueError, "cannot convert float NaN to integer");
    }
    if f.is_infinite() {
        return raise(T::OverflowError, "cannot convert float infinity to integer");
    }
    let t = f.trunc();
    Ok(if t.abs() < 9e18 { Val::Int(t as i64) } else { big(BigInt::from_f64(t).unwrap_or_default()) })
}

pub fn parse_int(text: &str, base: u32) -> Option<Val> {
    let t = pyext::strip(text);
    let (negative, t) = match t.strip_prefix('-') {
        Some(r) => (true, r),
        None => (false, t.strip_prefix('+').unwrap_or(t)),
    };
    let lower = t.get(..2).map(str::to_ascii_lowercase);
    let (base, digits) = match (base, lower.as_deref()) {
        (0 | 16, Some("0x")) => (16, &t[2..]),
        (0 | 8, Some("0o")) => (8, &t[2..]),
        (0 | 2, Some("0b")) => (2, &t[2..]),
        (0, _) => (10, t),
        (b, _) => (b, t),
    };
    let digits = if digits.len() < t.len() { digits.strip_prefix('_').unwrap_or(digits) } else { digits };
    if digits.is_empty() || digits.starts_with('_') || digits.ends_with('_') || digits.contains("__") {
        return None;
    }
    let mut plain = String::with_capacity(digits.len());
    for c in digits.chars().filter(|c| *c != '_') {
        match c {
            c if c.is_digit(base) => plain.push(c),
            c if !c.is_ascii() && strs::is_decimal(c) => {
                let d = strs::decimal_value(c)?;
                if d >= base {
                    return None;
                }
                plain.push(char::from_digit(d, 10)?);
            }
            _ => return None,
        }
    }
    let n = match i64::from_str_radix(&plain, base) {
        Ok(n) => return Some(Val::Int(if negative { -n } else { n })),
        Err(_) => BigInt::from_str_radix(&plain, base).ok()?,
    };
    Some(big(if negative { -n } else { n }))
}

pub fn to_int(v: &Val) -> R {
    Ok(match v {
        Val::Int(_) | Val::Big(_) => v.clone(),
        Val::Bool(b) => Val::Int(*b as i64),
        Val::Float(f) => float_to_int(*f)?,
        Val::Str(s) => match parse_int(s, 10) {
            Some(v) => v,
            None => return raise(T::ValueError, format!("invalid literal for int() with base 10: {}", &*repr(v)?)),
        },
        Val::Bytes(b) => match std::str::from_utf8(b).ok().and_then(|s| parse_int(s, 10)) {
            Some(v) => v,
            None => return raise(T::ValueError, format!("invalid literal for int() with base 10: {}", &*repr(v)?)),
        },
        Val::Obj(o) => {
            for name in [S::__int__, S::__index__, S::__trunc__] {
                if let Some(f) = o.cls.find(name) {
                    return call1(&f, v.clone());
                }
            }
            if o.cls.payload.get().is_some() && !o.cls.derives(T::BaseException) {
                return to_int(&v.plain());
            }
            return raise(
                T::TypeError,
                format!(
                    "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                    type_name(v)
                ),
            );
        }
        Val::Native(n) => match n.call_method(v, S::__int__, &mut Args::default())? {
            Some(v) => v,
            None => {
                return raise(
                    T::TypeError,
                    format!(
                        "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                        type_name(v)
                    ),
                );
            }
        },
        v => {
            return raise(
                T::TypeError,
                format!(
                    "int() argument must be a string, a bytes-like object or a real number, not '{}'",
                    type_name(v)
                ),
            );
        }
    })
}

/// A number as a `double`, as C functions take it.
pub fn to_f64(v: &Val) -> R<f64> {
    Ok(match v {
        Val::Float(f) => *f,
        Val::Int(i) => *i as f64,
        Val::Bool(b) => *b as i64 as f64,
        Val::Big(b) => big_to_f64(b)?,
        Val::Obj(o) => {
            for name in [S::__float__, S::__index__] {
                if let Some(f) = o.cls.find(name) {
                    return to_f64(&call1(&f, v.clone())?);
                }
            }
            if matches!(o.cls.payload.get(), Some(T::Int | T::Float)) {
                return to_f64(&v.plain());
            }
            return raise(T::TypeError, format!("must be real number, not {}", type_name(v)));
        }
        Val::Native(n) => match n.call_method(v, S::__float__, &mut Args::default())? {
            Some(v) => return to_f64(&v),
            None => return raise(T::TypeError, format!("must be real number, not {}", type_name(v))),
        },
        v => return raise(T::TypeError, format!("must be real number, not {}", type_name(v))),
    })
}

/// `float(v)`
pub fn float(v: &Val) -> R {
    let bad = |v: &Val| raise(T::ValueError, format!("could not convert string to float: {}", &*repr(v)?));
    match v {
        Val::Float(_) => Ok(v.clone()),
        Val::Str(s) => {
            let plain: String;
            let t = if s.is_ascii() {
                &**s
            } else {
                plain = s
                    .chars()
                    .map(|c| strs::decimal_value(c).and_then(|d| char::from_digit(d, 10)).unwrap_or(c))
                    .collect();
                &plain
            };
            pyext::parse_float(t).map_or_else(|| bad(v), |f| Ok(Val::Float(f)))
        }
        Val::Bytes(b) => match std::str::from_utf8(b).ok().and_then(pyext::parse_float) {
            Some(f) => Ok(Val::Float(f)),
            None => bad(v),
        },
        Val::Obj(o) if o.cls.payload.get() == Some(T::Str) => float(&v.plain()),
        v => match to_f64(v) {
            Err(e) if e.is(T::TypeError) => raise(
                T::TypeError,
                format!("float() argument must be a string or a real number, not '{}'", type_name(v)),
            ),
            r => r.map(Val::Float),
        },
    }
}

pub fn dict_from(v: &Val) -> R<Dict> {
    if let Val::Dict(d) = v {
        return Ok(d.map.borrow().copy());
    }
    let mut out = Dict::new();
    dict_update(&mut out, v)?;
    Ok(out)
}

/// `d.update(v)`
pub fn dict_update(out: &mut Dict, v: &Val) -> R<()> {
    match v {
        Val::Dict(d) => {
            for e in d.map.borrow().iter() {
                out.insert(e.key.clone(), e.value.clone())?;
            }
            return Ok(());
        }
        Val::Obj(o) if o.cls.payload.get().is_some_and(|t| cls(t).derives(T::Dict)) => {
            return dict_update(out, &v.plain());
        }
        _ => {}
    }
    if matches!(v, Val::Obj(_) | Val::Native(_)) && has_attr(v, S::keys)? {
        for k in to_vec(&call_method(v, S::keys, Args::default())?)? {
            let x = getitem(v, &k)?;
            out.insert(k, x)?;
        }
        return Ok(());
    }
    let mut it = iter(v)?;
    let mut i = 0;
    while let Some(pair) = it.next()? {
        let two = to_vec(&pair).map_err(|_| {
            exc(T::TypeError, format!("cannot convert dictionary update sequence element #{i} to a sequence"))
        })?;
        let n = two.len();
        let Ok([k, x]) = <[Val; 2]>::try_from(two) else {
            return raise(
                T::ValueError,
                format!("dictionary update sequence element #{i} has length {n}; 2 is required"),
            );
        };
        out.insert(k, x)?;
        i += 1;
    }
    Ok(())
}

/// A mapping as a dictionary, for `**values`.
pub fn dict_of(v: &Val) -> R<Rc<DictObj>> {
    match v {
        Val::Dict(d) => Ok(d.clone()),
        v => Ok(Rc::new(DictObj { map: dict_from(v)?.into(), kind: DictKind::Plain })),
    }
}

/// `list.extend`
pub fn list_extend(list: &Val, items: &Val) -> R<()> {
    let Val::List(l) = list else { return raise(T::TypeError, "a list is needed") };
    match items {
        Val::List(o) => {
            let all = o.borrow().clone();
            l.borrow_mut().extend(all);
        }
        Val::Tuple(t) => l.borrow_mut().extend(t.iter().cloned()),
        v => {
            let mut it = iter(v)?;
            while let Some(v) = it.next()? {
                l.borrow_mut().push(v);
            }
        }
    }
    Ok(())
}

pub fn set_from(v: &Val) -> R<Set> {
    match v {
        Val::Set(s) => s.borrow().copy(),
        Val::FrozenSet(s) => s.copy(),
        v => {
            let mut out = Set::new();
            let mut it = iter(v)?;
            while let Some(v) = it.next()? {
                out.add(v)?;
            }
            Ok(out)
        }
    }
}

fn bytes_from(args: Args) -> R<Vec<u8>> {
    let [source, encoding, errors] = args.bind("bytes", ["source", "encoding", "errors"], 0)?;
    Ok(match &source {
        Val::Unbound => vec![],
        Val::Str(s) => {
            if matches!(encoding, Val::Unbound) {
                return raise(T::TypeError, "string argument without an encoding");
            }
            let errors = if matches!(errors, Val::Unbound) { Str::new("strict") } else { str(&errors)? };
            codecs::encode(s, &str(&encoding)?, &errors)?
        }
        v @ (Val::Int(_) | Val::Bool(_)) => match usize::try_from(index_of(v)?) {
            Ok(n) => vec![0; n],
            Err(_) => return raise(T::ValueError, "negative count"),
        },
        v => {
            if let Some(b) = buffer(v) {
                return Ok(b.into_owned());
            }
            if let Val::Obj(o) = v
                && let Some(f) = o.cls.find(S::__bytes__)
            {
                return Ok(buffer(&call1(&f, v.clone())?).unwrap_or_default().into_owned());
            }
            if let Val::Native(n) = v
                && let Some(b) = n.call_method(v, S::__bytes__, &mut Args::default())?
            {
                return Ok(buffer(&b).unwrap_or_default().into_owned());
            }
            let mut out = vec![];
            for v in to_vec(v)? {
                match u8::try_from(index_of(&v)?) {
                    Ok(b) => out.push(b),
                    Err(_) => return raise(T::ValueError, "bytes must be in range(0, 256)"),
                }
            }
            out
        }
    })
}

/// `T(...)` for a builtin type.
pub fn construct(t: T, mut args: Args) -> R {
    let one = |args: &Args| -> R<Option<Val>> {
        if args.pos.len() > 1 || !args.kw.is_empty() {
            return raise(
                T::TypeError,
                format!("{} expected at most 1 argument, got {}", &*cls(t).name, args.pos.len() + args.kw.len()),
            );
        }
        Ok(args.pos.first().cloned())
    };
    Ok(match t {
        T::Object => Val::Obj(blank(&cls(T::Object), Val::None)),
        T::Type => match one(&args)? {
            Some(v) => Val::Class(class_of(&v)),
            None => return raise(T::TypeError, "type() takes 1 or 3 arguments"),
        },
        T::Int => {
            let [v, base] = args.bind("int", ["x", "base"], 0)?;
            match (v, base) {
                (Val::Unbound, _) => Val::Int(0),
                (v, Val::Unbound) => to_int(&v)?,
                (v, base) => {
                    let (s, n) = (
                        match &v {
                            Val::Bytes(b) => Str::new(String::from_utf8_lossy(b)),
                            v => str(v)?,
                        },
                        index_of(&base)?,
                    );
                    if n != 0 && !(2..=36).contains(&n) {
                        return raise(T::ValueError, "int() base must be >= 2 and <= 36, or 0");
                    }
                    match parse_int(&s, n as u32) {
                        Some(v) => v,
                        None => {
                            return raise(
                                T::ValueError,
                                format!("invalid literal for int() with base {n}: {}", &*repr(&v)?),
                            );
                        }
                    }
                }
            }
        }
        T::Float => one(&args)?.map_or(Ok(Val::Float(0.0)), |v| float(&v))?,
        T::Bool => Val::Bool(one(&args)?.map_or(Ok(false), |v| truthy(&v))?),
        T::Str => {
            let [v, encoding, errors] = args.bind("str", ["object", "encoding", "errors"], 0)?;
            match (&v, &encoding, &errors) {
                (Val::Unbound, ..) => Val::str(""),
                (_, Val::Unbound, Val::Unbound) => Val::Str(str(&v)?),
                _ => {
                    let Some(data) = buffer(&v) else {
                        return raise(
                            T::TypeError,
                            format!("decoding to str: need a bytes-like object, {} found", type_name(&v)),
                        );
                    };
                    let or = |v: &Val, d: &str| if matches!(v, Val::Unbound) { Ok(Str::new(d)) } else { str(v) };
                    Val::str(codecs::decode(&data, &or(&encoding, "utf-8")?, &or(&errors, "strict")?)?)
                }
            }
        }
        T::Bytes => match &args.pos[..] {
            [b @ Val::Bytes(_)] => b.clone(),
            _ => Val::bytes(bytes_from(args)?),
        },
        T::ByteArray => Val::ByteArray(Rc::new(bytes_from(args)?.into())),
        T::MemoryView => io::memoryview(&args.pos[0])?,
        T::Tuple => match one(&args)? {
            None => Val::tuple([]),
            Some(v @ Val::Tuple(_)) => v,
            Some(v) => Val::tuple(to_vec(&v)?),
        },
        T::List => Val::list(one(&args)?.map_or(Ok(vec![]), |v| to_vec(&v))?),
        T::Dict | T::OrderedDict => {
            let mut d = match args.pos.first() {
                Some(v) => dict_from(v)?,
                None => Dict::new(),
            };
            for (n, v) in args.kw {
                d.insert(Val::Str(n.name()), v)?;
            }
            Val::dict_of(if t == T::Dict { DictKind::Plain } else { DictKind::Ordered }, d)
        }
        T::DefaultDict => {
            let factory = if args.pos.is_empty() { Val::None } else { args.pos.remove(0) };
            let Val::Dict(d) = construct(T::Dict, args)? else { return Ok(Val::None) };
            Val::dict_of(DictKind::Default(factory.into()), d.map.take())
        }
        T::Counter => {
            let map = std::cell::RefCell::new(Dict::new());
            if let Some(v) = args.pos.first().filter(|v| !v.is_none()) {
                collections::count_into(&map, v, 1)?;
            }
            for (n, v) in args.kw {
                map.borrow_mut().insert(Val::Str(n.name()), v)?;
            }
            Val::dict_of(DictKind::Counter, map.into_inner())
        }
        T::Deque => collections::deque(args)?,
        T::Set => Val::set(one(&args)?.map_or(Ok(Set::new()), |v| set_from(&v))?),
        T::FrozenSet => match one(&args)? {
            Some(v @ Val::FrozenSet(_)) => v,
            Some(v) => Val::frozenset(set_from(&v)?),
            None => Val::frozenset(Set::new()),
        },
        T::Range => range(&args.pos)?,
        T::Slice => {
            let mut all = args.pos.to_vec();
            if all.len() == 1 {
                all.insert(0, Val::None);
            }
            all.resize(3, Val::None);
            Val::Slice(Rc::new(all.try_into().unwrap_or_else(|_| [const { Val::None }; 3])))
        }
        T::Property => functools::property(args)?,
        T::StaticMethod => functools::staticmethod(args)?,
        T::ClassMethod => functools::classmethod(args)?,
        T::NoneType => Val::None,
        t if cls(t).derives(T::BaseException) => {
            let o = blank(&cls(t), Val::None);
            let v = Val::Obj(o.clone());
            errors::fill(&o, t, &args)?;
            *o.base.borrow_mut() = Val::tuple(args.pos.to_vec());
            if t == T::JsonDecodeError {
                json::fill_error(&o, &args)?;
            } else if t == T::ReError {
                re::fill_error(&o, &args)?;
            }
            v
        }
        t => return raise(T::TypeError, format!("cannot create '{}' instances", &*cls(t).name)),
    })
}

pub fn range(args: &[Val]) -> R {
    let mut all = [0, 0, 1];
    match args {
        [stop] => all[1] = index_of(stop)?,
        [a, b] => (all[0], all[1]) = (index_of(a)?, index_of(b)?),
        [a, b, c] => all = [index_of(a)?, index_of(b)?, index_of(c)?],
        _ => return raise(T::TypeError, format!("range expected at most 3 arguments, got {}", args.len())),
    }
    if all[2] == 0 {
        return raise(T::ValueError, "range() arg 3 must not be zero");
    }
    Ok(Val::Range(Rc::new(all)))
}

/// `round(v)` and `round(v, digits)`
pub fn round(v: &Val, digits: &Val) -> R {
    match v {
        Val::Float(f) => match digits {
            Val::Unbound | Val::None => float_to_int(pyext::round0(*f)),
            d => {
                let d = index_of(d)?;
                Ok(Val::Float(if d > 323 || !f.is_finite() {
                    *f
                } else if d >= 0 {
                    let r = pyext::round_n(*f, d as usize);
                    if r.is_infinite() {
                        return raise(T::OverflowError, "rounded value too large to represent");
                    }
                    r
                } else if d < -308 {
                    0f64.copysign(*f)
                } else {
                    // The exact value to a power of ten, half to even.
                    let p = 10f64.powi(-d as i32);
                    let q = f / p;
                    pyext::round0(q) * p
                }))
            }
        },
        Val::Int(_) | Val::Bool(_) | Val::Big(_) => match digits {
            Val::Unbound | Val::None => to_int(v),
            d => {
                let d = index_of(d)?;
                if d >= 0 {
                    return to_int(v);
                }
                let p = pow(10, -d)?;
                let (q, r) = (floordiv(v, &p)?, modulo(v, &p)?);
                let twice = mul(&r, 2)?;
                let up = gt(&twice, &p)? || eq(&twice, &p)? && truthy(&modulo(&q, 2)?)?;
                mul(&if up { add(&q, 1)? } else { q }, &p)
            }
        },
        v => {
            let args = if matches!(digits, Val::Unbound) { Args::default() } else { Args::from([digits.clone()]) };
            match v {
                Val::Obj(o) if o.cls.find(S::__round__).is_none() && o.cls.payload.get().is_some() => {
                    round(&v.plain(), digits)
                }
                Val::Obj(_) | Val::Native(_) => call_method(v, S::__round__, args),
                v => raise(T::TypeError, format!("type {} doesn't define __round__ method", type_name(v))),
            }
        }
    }
}

/// `sum(items, start)`: floats are added with compensation since Python 3.12.
pub fn sum(mut it: It, start: Val) -> R {
    let mut acc = start;
    let mut next = it.next()?;
    // Integers first.
    while let (Val::Int(a), Some(Val::Int(b))) = (&acc, &next) {
        match a.checked_add(*b) {
            Some(s) => acc = Val::Int(s),
            None => break,
        }
        next = it.next()?;
    }
    if let (Val::Int(a), Some(Val::Float(_))) = (&acc, &next) {
        acc = Val::Float(*a as f64);
    }
    if let Val::Float(mut total) = acc {
        let mut c = 0.0f64;
        loop {
            let x = match &next {
                Some(Val::Float(x)) => *x,
                Some(Val::Int(i)) => {
                    total += *i as f64;
                    next = it.next()?;
                    continue;
                }
                _ => break,
            };
            let t = total + x;
            if total.abs() >= x.abs() {
                c += (total - t) + x
            } else {
                c += (x - t) + total
            }
            total = t;
            next = it.next()?;
        }
        if c != 0.0 && c.is_finite() {
            total += c;
        }
        acc = Val::Float(total);
    }
    while let Some(v) = next {
        acc = add(&acc, &v)?;
        next = it.next()?;
    }
    Ok(acc)
}

/// `min` and `max` of what an iterator gives.
pub fn extreme(it: &mut It, key: Option<&Val>, default: Option<Val>, op: Cmp) -> R {
    let name = if op == Cmp::Lt { "min" } else { "max" };
    let Some(mut best) = it.next()? else {
        return match default {
            Some(v) => Ok(v),
            None => raise(T::ValueError, format!("{name}() iterable argument is empty")),
        };
    };
    let mut rank = key.map_or(Ok(best.clone()), |k| call1(k, best.clone()))?;
    while let Some(v) = it.next()? {
        let r = key.map_or(Ok(v.clone()), |k| call1(k, v.clone()))?;
        let better = if op == Cmp::Lt { lt(&r, &rank)? } else { gt(&r, &rank)? };
        if better {
            (best, rank) = (v, r);
        }
    }
    Ok(best)
}

fn extreme_of(mut args: Args, op: Cmp) -> R {
    let key = args.take(S::key).filter(|k| !k.is_none());
    let default = args.take(S::default);
    let mut it = if args.pos.len() == 1 { iter(&args.pos[0])? } else { It::Owned(args.pos.into_vec().into_iter()) };
    extreme(&mut it, key.as_ref(), default, op)
}

pub fn min(args: Args) -> R {
    extreme_of(args, Cmp::Lt)
}

pub fn max(args: Args) -> R {
    extreme_of(args, Cmp::Gt)
}

/// `min(a, b)`
#[inline]
pub fn min2(a: Val, b: Val) -> R {
    Ok(if lt(&b, &a)? { b } else { a })
}

#[inline]
pub fn max2(a: Val, b: Val) -> R {
    Ok(if gt(&b, &a)? { b } else { a })
}

pub fn sorted(args: Args) -> R {
    let mut args = args;
    let (key, reverse) = (args.take(S::key), args.take(S::reverse));
    let mut items = to_vec(&args.pos[0])?;
    sort(&mut items, key.as_ref(), reverse.map_or(Ok(false), |v| truthy(&v))?)?;
    Ok(Val::list(items))
}

/// `list.sort`
pub fn sort(items: &mut Vec<Val>, key: Option<&Val>, reverse: bool) -> R<()> {
    let keys = match key.filter(|k| !k.is_none()) {
        Some(k) => Some(items.iter().map(|v| call1(k, v.clone())).collect::<R<Vec<_>>>()?),
        None => None,
    };
    sort_by_keys(items, keys, reverse)
}

/// Sorts items by keys that were computed for them.
pub fn sort_by_keys(items: &mut Vec<Val>, keys: Option<Vec<Val>>, reverse: bool) -> R<()> {
    if items.len() < 2 {
        return Ok(());
    }
    let old = std::mem::take(items);
    let mut pairs: Vec<(Val, Val)> = match keys {
        Some(k) => k.into_iter().zip(old).collect(),
        None => old.into_iter().map(|v| (v, Val::Unbound)).collect(),
    };
    // Reversing twice keeps the order of equal items.
    if reverse {
        pairs.reverse();
    }
    let result = if pairs.iter().all(|p| matches!(p.0, Val::Int(_))) {
        pairs.sort_by_key(|p| if let Val::Int(i) = p.0 { i } else { 0 });
        Ok(())
    } else if pairs.iter().all(|p| matches!(p.0, Val::Float(f) if !f.is_nan())) {
        pairs.sort_by(|a, b| match (&a.0, &b.0) {
            (Val::Float(a), Val::Float(b)) => a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal),
            _ => std::cmp::Ordering::Equal,
        });
        Ok(())
    } else {
        listsort::sort(&mut pairs, &mut |a, b| lt(&a.0, &b.0))
    };
    if reverse {
        pairs.reverse();
    }
    items.extend(pairs.into_iter().map(|(k, v)| if matches!(v, Val::Unbound) { k } else { v }));
    result
}

pub fn enumerate(v: &Val, start: &Val) -> R<It> {
    let mut it = iter(v)?;
    let mut i = if matches!(start, Val::Unbound) { 0 } else { index_of(start)? };
    Ok(It::Fn(Box::new(move || {
        Ok(it.next()?.map(|v| {
            i += 1;
            Val::tuple([Val::Int(i - 1), v])
        }))
    })))
}

pub fn zip(args: Args) -> R<It> {
    let mut args = args;
    let strict = args.take(S::strict).map_or(Ok(false), |v| truthy(&v))?;
    let mut all = args.pos.iter().map(iter).collect::<R<Vec<_>>>()?;
    Ok(It::Fn(Box::new(move || {
        let mut row = Vec::with_capacity(all.len());
        for (i, it) in all.iter_mut().enumerate() {
            match it.next()? {
                Some(v) => row.push(v),
                None if strict && i > 0 => {
                    let s = if i == 1 { " ".into() } else { format!("s 1-{i} ").replace("s 1-", "s 1-") };
                    return raise(
                        T::ValueError,
                        format!(
                            "zip() argument {} is shorter than argument{}",
                            i + 1,
                            if i == 1 { " 1".to_string() } else { s.trim_end().to_string() }
                        ),
                    );
                }
                None if strict => {
                    for (j, it) in all.iter_mut().enumerate().skip(1) {
                        if it.next()?.is_some() {
                            let than = if j == 1 { " 1".into() } else { format!("s 1-{j}") };
                            return raise(
                                T::ValueError,
                                format!("zip() argument {} is longer than argument{than}", j + 1),
                            );
                        }
                    }
                    return Ok(None);
                }
                None => return Ok(None),
            }
        }
        Ok((!row.is_empty()).then(|| Val::tuple(row)))
    })))
}

pub fn map(args: Args) -> R<It> {
    let mut args = args;
    let f = args.pos.remove(0);
    if args.pos.len() == 1 {
        let mut it = iter(&args.pos[0])?;
        return Ok(It::Fn(Box::new(move || it.next()?.map(|v| call1(&f, v)).transpose())));
    }
    let mut rows = zip(args)?;
    Ok(It::Fn(Box::new(move || match rows.next()? {
        Some(Val::Tuple(t)) => call(&f, Args::from(t.to_vec())).map(Some),
        _ => Ok(None),
    })))
}

pub fn filter(f: &Val, items: &Val) -> R<It> {
    let (f, mut it) = (f.clone(), iter(items)?);
    Ok(It::Fn(Box::new(move || {
        while let Some(v) = it.next()? {
            if truthy(&if f.is_none() { v.clone() } else { call1(&f, v.clone())? })? {
                return Ok(Some(v));
            }
        }
        Ok(None)
    })))
}

pub fn reversed(v: &Val) -> R<It> {
    Ok(match v {
        Val::List(l) => {
            let (l, mut i) = (l.clone(), l.borrow().len());
            It::Fn(Box::new(move || {
                if i == 0 {
                    return Ok(None);
                }
                i -= 1;
                Ok(l.borrow().get(i).cloned())
            }))
        }
        Val::Range(r) => {
            let n = range_len(r);
            It::Range(r[0] + r[2] * (n as i64 - 1), n, -r[2])
        }
        Val::Obj(o) if let Some(f) = o.cls.find(S::__reversed__) => iter(&call1(&f, v.clone())?)?,
        v => {
            let mut all = to_vec(v)?;
            all.reverse();
            It::Owned(all.into_iter())
        }
    })
}

pub fn any(it: &mut It) -> R<bool> {
    while let Some(v) = it.next()? {
        if truthy(&v)? {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn all(it: &mut It) -> R<bool> {
    while let Some(v) = it.next()? {
        if !truthy(&v)? {
            return Ok(false);
        }
    }
    Ok(true)
}

/// `next(it)`
pub fn next(v: &Val) -> R {
    match next_of(v)? {
        Some(v) => Ok(v),
        None => {
            let value = match v {
                Val::Iter(i) => match &*i.borrow() {
                    It::Gen(g) => Some(g.result.clone()).filter(|v| !v.is_none()),
                    _ => None,
                },
                _ => None,
            };
            let e = exc(T::StopIteration, "");
            *e.0.base.borrow_mut() = Val::tuple(value.clone().into_iter().collect::<Vec<_>>());
            e.0.set(S::value, value.unwrap_or(Val::None));
            Err(e)
        }
    }
}

pub fn divmod(a: &Val, b: &Val) -> R {
    Ok(Val::tuple([floordiv(a, b)?, modulo(a, b)?]))
}

/// `pow(a, b, m)`
pub fn pow_mod(a: &Val, b: &Val, m: &Val) -> R {
    let to_big = |v: &Val| match v {
        Val::Big(b) => Ok((**b).clone()),
        v => index_of(v).map(BigInt::from),
    };
    let (a, b, m) = (to_big(a)?, to_big(b)?, to_big(m)?);
    if m == BigInt::from(0) {
        return raise(T::ValueError, "pow() 3rd argument cannot be 0");
    }
    if b.is_negative() {
        return match a.modinv(&m) {
            Some(i) => Ok(big(i.modpow(&-b, &m))),
            None => raise(T::ValueError, "base is not invertible for the given modulus"),
        };
    }
    Ok(big(a.modpow(&b, &m)))
}

pub fn radix(v: &Val, base: u32, prefix: &str) -> R {
    let n: BigInt = match v {
        Val::Big(b) => (**b).clone(),
        v => index_of(v)?.into(),
    };
    let sign = if n.is_negative() { "-" } else { "" };
    Ok(Val::str(format!("{sign}{prefix}{}", n.magnitude().to_str_radix(base))))
}

/// `iter(f, end)`
pub fn iter_until(f: &Val, end: &Val) -> It {
    let (f, end) = (f.clone(), end.clone());
    It::Fn(Box::new(move || {
        let v = call0(&f)?;
        Ok(if eq(&v, &end)? { None } else { Some(v) })
    }))
}

pub fn id(v: &Val) -> Val {
    match v {
        Val::Obj(o) => (o.id as i64 * 16 + (1 << 40)).into(),
        v => match v.address() {
            Some(a) => a.into(),
            None => match v {
                Val::Int(i) => Val::Int((1 << 50) + i * 32),
                Val::Float(f) => (f.to_bits() | 1 << 63).into(),
                Val::Bool(b) => Val::Int(16 + *b as i64 * 16),
                _ => Val::Int(8),
            },
        },
    }
}

pub fn print(mut args: Args) -> R {
    let sep = args.take(S::sep).filter(|v| !v.is_none()).map_or(Ok(Str::new(" ")), |v| str(&v))?;
    let end = args.take(S::end).filter(|v| !v.is_none()).map_or(Ok(Str::new("\n")), |v| str(&v))?;
    let mut out = args.pos.iter().map(|v| str(v).map(|s| s.to_string())).collect::<R<Vec<_>>>()?.join(&sep);
    out.push_str(&end);
    let file = args.take(S::file).filter(|v| !v.is_none());
    match file {
        Some(f) => {
            call_method(&f, S::write, Args::from([Val::str(out)]))?;
        }
        None => io::write_out(1, out.as_bytes())?,
    }
    Ok(Val::None)
}

pub fn getattr(args: Args) -> R {
    let name = match &args.pos[1] {
        Val::Str(s) => Sym::new(s),
        v => Sym::new(&*str(v)?),
    };
    match args.pos.get(2) {
        Some(d) => attr_or(&args.pos[0], name, d.clone()),
        None => attr(&args.pos[0], name),
    }
}

pub fn vars(v: &Val) -> R {
    attr(v, S::__dict__)
}

/// A builtin function as a value.
pub fn function(name: Sym) -> Option<Val> {
    macro_rules! table {
        ($($n:ident($a:ident) $body:expr;)*) => {
            match name { $(S::$n => |$a: Args| -> R { $body },)* _ => return None }
        };
    }
    let f: fn(Args) -> R = table! {
        len(a) len(&a.pos[0]).map(Val::Int);
        abs(a) abs(&a.pos[0]);
        min(a) min(a);
        max(a) max(a);
        sum(a) { let [v, s] = a.bind("sum", ["iterable", "start"], 1)?; sum(iter(&v)?, if matches!(s, Val::Unbound) { Val::Int(0) } else { s }) };
        round(a) { let [v, d] = a.bind("round", ["number", "ndigits"], 1)?; round(&v, &d) };
        sorted(a) sorted(a);
        reversed(a) reversed(&a.pos[0]).map(Val::iter);
        enumerate(a) { let [v, s] = a.bind("enumerate", ["iterable", "start"], 1)?; enumerate(&v, &s).map(Val::iter) };
        zip(a) zip(a).map(Val::iter);
        map(a) map(a).map(Val::iter);
        filter(a) filter(&a.pos[0], &a.pos[1]).map(Val::iter);
        any(a) any(&mut iter(&a.pos[0])?).map(Val::Bool);
        all(a) all(&mut iter(&a.pos[0])?).map(Val::Bool);
        isinstance(a) isinstance(&a.pos[0], &a.pos[1]).map(Val::Bool);
        issubclass(a) issubclass(&a.pos[0], &a.pos[1]).map(Val::Bool);
        getattr(a) getattr(a);
        setattr(a) set_attr(&a.pos[0], Sym::new(&*str(&a.pos[1])?), a.pos[2].clone()).map(Into::into);
        delattr(a) del_attr(&a.pos[0], Sym::new(&*str(&a.pos[1])?)).map(Into::into);
        hasattr(a) has_attr(&a.pos[0], Sym::new(&*str(&a.pos[1])?)).map(Val::Bool);
        callable(a) Ok(Val::Bool(callable(&a.pos[0])));
        id(a) Ok(id(&a.pos[0]));
        hash(a) hash_of(&a.pos[0]).map(Val::Int);
        ord(a) ord(&a.pos[0]);
        chr(a) chr(&a.pos[0]);
        hex(a) radix(&a.pos[0], 16, "0x");
        oct(a) radix(&a.pos[0], 8, "0o");
        bin(a) radix(&a.pos[0], 2, "0b");
        divmod(a) divmod(&a.pos[0], &a.pos[1]);
        pow(a) match a.pos.get(2) { Some(m) => pow_mod(&a.pos[0], &a.pos[1], m), None => pow(&a.pos[0], &a.pos[1]) };
        print(a) print(a);
        repr(a) repr(&a.pos[0]).map(Val::Str);
        ascii(a) ascii(&a.pos[0]).map(Val::str);
        iter(a) match a.pos.get(1) { Some(end) => Ok(Val::iter(iter_until(&a.pos[0], end))), None => iter_value(&a.pos[0]) };
        next(a) match next(&a.pos[0]) { Err(e) if a.pos.len() > 1 && e.is(T::StopIteration) => Ok(a.pos[1].clone()), r => r };
        vars(a) vars(&a.pos[0]);
        format(a) format::format(&a.pos[0], &*a.pos.get(1).map_or(Ok(Str::new("")), str)?).map(Val::str);
        open(a) io::open(a);
    };
    Some(Func::raw(&name.name(), f))
}

/// `iter(v)` as a value: an iterator is its own.
pub fn iter_value(v: &Val) -> R {
    match v {
        Val::Iter(_) => Ok(v.clone()),
        v => match iter(v)? {
            It::Object(o) => Ok(o),
            It::Shared(i) => Ok(Val::Iter(i)),
            it => Ok(Val::iter(it)),
        },
    }
}

/// What a big integer is as a byte string and back.
pub fn int_from_bytes(data: &[u8], big_end: bool, signed: bool) -> Val {
    big(match (big_end, signed) {
        (true, false) => BigInt::from_bytes_be(num_bigint::Sign::Plus, data),
        (false, false) => BigInt::from_bytes_le(num_bigint::Sign::Plus, data),
        (true, true) => BigInt::from_signed_bytes_be(data),
        (false, true) => BigInt::from_signed_bytes_le(data),
    })
}

pub fn int_to_bytes(v: &Val, length: usize, big_end: bool, signed: bool) -> R {
    let n: BigInt = match v {
        Val::Big(b) => (**b).clone(),
        v => index_of(v)?.into(),
    };
    if n.is_negative() && !signed {
        return raise(T::OverflowError, "can't convert negative int to unsigned");
    }
    let (mut data, fill) = if signed {
        (n.to_signed_bytes_le(), if n.is_negative() { 255 } else { 0 })
    } else {
        (n.magnitude().to_bytes_le(), 0)
    };
    while data.len() > length && data.last() == Some(&fill) && (!signed || data[data.len() - 2] >> 7 == fill >> 7) {
        data.pop();
    }
    if data.len() > length {
        return raise(T::OverflowError, "int too big to convert");
    }
    data.resize(length, fill);
    if big_end {
        data.reverse();
    }
    Ok(Val::bytes(data))
}

pub fn bit_length(v: &Val) -> R {
    Ok(match v {
        Val::Big(b) => b.bits().into(),
        v => (64 - index_of(v)?.unsigned_abs().leading_zeros()).into(),
    })
}

/// `f.as_integer_ratio()`
pub fn integer_ratio(f: f64) -> R {
    if !f.is_finite() {
        return raise(
            if f.is_nan() { T::ValueError } else { T::OverflowError },
            format!("cannot convert {} to integer ratio", if f.is_nan() { "NaN" } else { "Infinity" }),
        );
    }
    let (m, mut e) = hash::frexp(f);
    let mut n = BigInt::from((m * (1u64 << 53) as f64).to_i64().unwrap_or(0));
    e -= 53;
    let mut d = BigInt::from(1);
    if e > 0 {
        n <<= e as usize
    } else {
        d <<= (-e) as usize
    }
    let shift = n.trailing_zeros().unwrap_or(0).min(d.trailing_zeros().unwrap_or(0));
    if n == BigInt::from(0) {
        return Ok(Val::tuple([Val::Int(0), Val::Int(1)]));
    }
    Ok(Val::tuple([big(n >> shift), big(d >> shift)]))
}

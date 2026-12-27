//! Checks a value against a schema and converts it: `pydantic_core`'s rules.

use crate::errors::{Bad, Line, Loc, V, bad, bad_with, from_raised, line};
use crate::model::{Extra, Info, default_value};
use crate::schema::{Hook, Kind, Of, Schema, joined};
use py::*;
use std::rc::Rc;

/// How closely a value already had the type that was asked for.
#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Exact {
    Lax,
    Strict,
    Exact,
}

pub struct State {
    /// What the caller asked for, over what the types say.
    pub strict: Option<bool>,
    /// Whether the whole input came from JSON.
    pub json: bool,
    /// Only counted inside unions.
    pub exact: Option<Exact>,
    /// How many fields of models were given.
    pub count: Option<usize>,
}

impl State {
    pub fn new(strict: Option<bool>, json: bool) -> State {
        State { strict, json, exact: None, count: None }
    }

    pub fn floor(&mut self, to: Exact) {
        self.exact = self.exact.map(|e| e.min(to));
    }

    fn strict(&self, s: &Schema) -> bool {
        self.strict.unwrap_or(s.strict)
    }

    fn add_count(&mut self, n: usize) {
        *self.count.get_or_insert(0) += n;
    }
}

/// Adds what is wrong in a part of the input; other exceptions go on.
fn collect(all: &mut Vec<Line>, b: Bad, at: &[Loc]) -> V<()> {
    match at.iter().fold(b, |b, l| b.within(l.clone())) {
        Bad::Lines(l) => all.extend(l),
        e => return Err(e),
    }
    Ok(())
}

fn done(errors: Vec<Line>, v: Val) -> V {
    if errors.is_empty() { Ok(v) } else { Err(Bad::Lines(errors)) }
}

fn plural(n: &Val) -> &'static str {
    if matches!(n, Val::Int(1)) { "" } else { "s" }
}

/// A number the way Rust writes it, which is how the messages show it.
fn number(v: &Val) -> String {
    match v {
        Val::Float(f) if f.is_finite() => f.to_string(),
        v => str(v).map_or_else(|_| String::new(), |s| s.to_string()),
    }
}

fn is_instance_of(class: &str, v: &Val) -> Bad {
    bad_with("is_instance_of", format!("Input should be an instance of {class}"), vec![("class", class.into())], v)
}

/// `json`: whether `v` was read from JSON, where some rules differ.
pub fn validate(s: &Schema, v: &Val, json: bool, st: &mut State) -> V {
    let strict = st.strict(s);
    match &s.kind {
        // Not an exact match, so that other choices of a union come first.
        Kind::Any => {
            st.floor(Exact::Lax);
            Ok(v.clone())
        }
        Kind::None => {
            if v.is_none() {
                Ok(Val::None)
            } else {
                Err(bad("none_required", json, v))
            }
        }
        Kind::Bool => boolean(v, strict, json, st).map(Val::Bool),
        Kind::Int => {
            let n = integer(v, strict, json, st)?;
            limits(s, &n, v)?;
            Ok(n)
        }
        Kind::Float => {
            let x = float(v, strict, json, st)?;
            if s.finite && matches!(x, Val::Float(f) if !f.is_finite()) {
                return Err(bad("finite_number", json, v));
            }
            limits(s, &x, v)?;
            Ok(x)
        }
        Kind::Str => {
            let t = text(v, strict, json, st)?;
            text_limits(s, &t, v)?;
            Ok(Val::Str(t))
        }
        Kind::Bytes => bytes(s, v, strict, json, st),
        Kind::DateTime => crate::times::datetime(v, strict, json, st),
        Kind::List(item) => {
            let kind = if matches!(v, Val::List(_)) || is_a(v, T::List) { Some(Exact::Exact) } else { None };
            let items = sequence(v, kind, strict, "list_type", json, st)?;
            if let Some(most) = s.limits.count("max_length")
                && items.len() > most
            {
                return Err(too_long(s, "List", Some(items.len()), v));
            }
            let mut errors = vec![];
            let mut out = Vec::with_capacity(items.len());
            for (i, x) in items.iter().enumerate() {
                match validate(item, x, json, st) {
                    Ok(x) => out.push(x),
                    Err(b) => collect(&mut errors, b, &[Loc::Index(i as i64)])?,
                }
            }
            if errors.is_empty() {
                too_short(s, "List", out.len(), v)?;
            }
            done(errors, Val::list(out))
        }
        Kind::Set(item) | Kind::FrozenSet(item) => {
            let frozen = matches!(s.kind, Kind::FrozenSet(_));
            let own = is_a(v, if frozen { T::FrozenSet } else { T::Set });
            let error = if frozen { "frozen_set_type" } else { "set_type" };
            let kind = own.then_some(Exact::Exact).or(json.then_some(Exact::Strict));
            let items = sequence(v, kind, strict, error, json, st)?;
            let shown = if frozen { "Frozenset" } else { "Set" };
            let mut errors = vec![];
            let mut out = Set::new();
            for (i, x) in items.iter().enumerate() {
                match validate(item, x, json, st) {
                    Ok(y) => {
                        if let Err(e) = out.add(y) {
                            if !e.is(T::TypeError) {
                                return Err(e.into());
                            }
                            let b = bad("set_item_not_hashable", json, x);
                            collect(&mut errors, b, &[Loc::Index(i as i64)])?;
                        } else if s.limits.count("max_length").is_some_and(|m| out.len() > m) {
                            return Err(too_long(s, shown, None, v));
                        }
                    }
                    Err(b) => collect(&mut errors, b, &[Loc::Index(i as i64)])?,
                }
            }
            if errors.is_empty() {
                too_short(s, shown, out.len(), v)?;
            }
            done(errors, if frozen { Val::frozenset(out) } else { Val::set(out) })
        }
        Kind::Tuple(items, rest) => tuple(s, items, *rest, v, strict, json, st),
        Kind::Dict(key, value) => dict(s, key, value, v, strict, json, st),
        Kind::Literal(all) => match literal(all, v)? {
            Some(i) => Ok(all[i].clone()),
            None => {
                let expected = expected(all);
                Err(bad_with(
                    "literal_error",
                    format!("Input should be {expected}"),
                    vec![("expected", expected.into())],
                    v,
                ))
            }
        },
        Kind::Enum(c) => member(c, v, strict, json, st),
        Kind::Instance(c) => {
            if isinstance(v, &Val::Class(c.clone()))? {
                Ok(v.clone())
            } else {
                Err(is_instance_of(&c.qualname, v))
            }
        }
        Kind::Path => path(v, strict, json, st),
        Kind::Secret => secret(v, strict, json, st),
        Kind::Url(c) => crate::url::validate(c, v, strict, json, st),
        Kind::Json => json_value(v, json, st),
        Kind::Nullable(inner) => {
            if v.is_none() {
                Ok(Val::None)
            } else {
                validate(inner, v, json, st)
            }
        }
        Kind::Union(choices) => union(choices, v, json, st),
        Kind::Tagged(name, choices) => tagged(*name, choices, v, json, st),
        Kind::Model(c) => match Info::of(c) {
            Some(info) => model(c, &info, v, json, st),
            None => Err(exc(T::TypeError, format!("{} is not a model", &*c.name)).into()),
        },
        Kind::Dataclass(c) => crate::dataclasses::validate(c, v, json, st),
        Kind::Before(h, inner) => {
            let new = call_hook(h, v.clone()).map_err(|e| from_raised(e, v))?;
            validate(inner, &new, false, st)
        }
        Kind::After(h, inner) => {
            let new = validate(inner, v, json, st)?;
            call_hook(h, new).map_err(|e| from_raised(e, v))
        }
        Kind::Limit(name, limit, inner) => {
            let new = validate(inner, v, json, st)?;
            limit_after(name, limit, &new, v)?;
            Ok(new)
        }
    }
}

pub fn call_hook(h: &Hook, v: Val) -> R {
    if h.info {
        return raise(T::NotImplementedError, "pydantic: ValidationInfo is not ported");
    }
    let mut args = Args::default();
    args.pos.extend(h.class.clone());
    args.push(v);
    call(&h.function, args)
}

/// The text of a `str` or `bytes`, from which numbers can be read.
fn as_text(v: &Val, error: &str) -> V<Option<Str>> {
    match v.plain() {
        Val::Str(s) => Ok(Some(s)),
        Val::Bytes(b) => match std::str::from_utf8(&b) {
            Ok(s) => Ok(Some(Str::new(s))),
            Err(_) => Err(bad(error, false, v)),
        },
        _ => Ok(None),
    }
}

fn boolean(v: &Val, strict: bool, json: bool, st: &mut State) -> V<bool> {
    if let Val::Bool(b) = v {
        return Ok(*b);
    }
    if strict {
        return Err(bad("bool_type", json, v));
    }
    let known = |n: i64| match n {
        0 => Ok(false),
        1 => Ok(true),
        _ => Err(bad("bool_parsing", json, v)),
    };
    let b = if let Some(s) = as_text(v, "bool_parsing")? {
        match &*s.to_ascii_lowercase() {
            "0" | "f" | "n" | "no" | "off" | "false" => false,
            "1" | "t" | "y" | "on" | "yes" | "true" => true,
            _ => return Err(bad("bool_parsing", json, v)),
        }
    } else {
        match v.plain() {
            Val::Int(n) => known(n)?,
            Val::Float(f) => match whole(f, json, v) {
                Ok(Val::Int(n)) => known(n)?,
                _ => return Err(bad("bool_type", json, v)),
            },
            _ => return Err(bad("bool_type", json, v)),
        }
    };
    st.floor(Exact::Lax);
    Ok(b)
}

/// A float without a fraction as an integer.
fn whole(f: f64, json: bool, v: &Val) -> V {
    if !f.is_finite() {
        Err(bad("finite_number", json, v))
    } else if f % 1.0 != 0.0 {
        Err(bad("int_from_float", json, v))
    } else if (i64::MIN as f64) < f && f < (i64::MAX as f64) {
        Ok(Val::Int(f as i64))
    } else {
        Err(bad("int_parsing_size", json, v))
    }
}

fn integer(v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    match v {
        Val::Int(_) | Val::Big(_) => return Ok(v.clone()),
        Val::Bool(b) => {
            if strict {
                return Err(bad("int_type", json, v));
            }
            st.floor(Exact::Lax);
            return Ok(Val::Int(*b as i64));
        }
        Val::Obj(o) if o.cls.payload.get() == Some(T::Int) => {
            st.floor(Exact::Strict);
            return Ok(v.plain());
        }
        _ => {}
    }
    if strict {
        return Err(bad("int_type", json, v));
    }
    let n = if let Some(s) = as_text(v, "int_parsing")? {
        crate::numbers::int(&s).map_err(|kind| bad(kind, json, v))?
    } else {
        match v {
            Val::Float(f) => whole(*f, json, v)?,
            v => {
                if let Ok(f) = builtins::to_f64(v) {
                    whole(f, json, v)?
                } else if let Some(x) = enum_value(v) {
                    x
                } else {
                    return Err(bad("int_type", json, v));
                }
            }
        }
    };
    st.floor(Exact::Lax);
    Ok(n)
}

fn enum_value(v: &Val) -> Option<Val> {
    match v {
        Val::Obj(o) if o.cls.on_enum() => o.get(S::value),
        _ => None,
    }
}

fn float(v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    if matches!(v, Val::Float(_)) {
        return Ok(v.clone());
    }
    if !strict && let Some(s) = as_text(v, "float_parsing")? {
        let x = crate::numbers::float(&s).ok_or_else(|| bad("float_parsing", json, v))?;
        st.floor(Exact::Lax);
        return Ok(Val::Float(x));
    }
    if let Val::Bool(_) = v {
        if strict {
            return Err(bad("float_type", json, v));
        }
        st.floor(Exact::Lax);
    } else {
        st.floor(Exact::Strict);
    }
    match builtins::to_f64(v) {
        Ok(x) => Ok(Val::Float(x)),
        Err(_) => Err(bad("float_type", json, v)),
    }
}

pub fn text(v: &Val, strict: bool, json: bool, st: &mut State) -> V<Str> {
    match v {
        Val::Str(s) => {
            // JSON has no other way to write dates and the like.
            if json {
                st.floor(Exact::Strict);
            }
            return Ok(s.clone());
        }
        Val::Obj(o) if o.cls.payload.get() == Some(T::Str) => {
            st.floor(Exact::Strict);
            return str(&v.plain()).map_err(Bad::Raised);
        }
        _ => {}
    }
    if strict {
        return Err(bad("string_type", json, v));
    }
    let decoded = |b: &[u8]| std::str::from_utf8(b).map(Str::new).map_err(|_| bad("string_unicode", json, v));
    let s = match v {
        Val::Bytes(b) => decoded(b)?,
        Val::ByteArray(b) => decoded(&b.borrow())?,
        v => match enum_value(v) {
            Some(x) => str(&x)?,
            None => return Err(bad("string_type", json, v)),
        },
    };
    st.floor(Exact::Lax);
    Ok(s)
}

fn limits(s: &Schema, n: &Val, input: &Val) -> V<()> {
    for (name, limit) in &s.limits.0 {
        let (kind, words, ok) = match *name {
            "multiple_of" => {
                let ok = match (n, limit) {
                    (Val::Float(a), Val::Float(b)) => (a - (a / b).round() * b).abs() <= 1e-9,
                    _ => !truthy(&binary(Op::Mod, n, limit)?)?,
                };
                ("multiple_of", "a multiple of", ok)
            }
            "le" => ("less_than_equal", "less than or equal to", le(n, limit)?),
            "lt" => ("less_than", "less than", lt(n, limit)?),
            "ge" => ("greater_than_equal", "greater than or equal to", ge(n, limit)?),
            "gt" => ("greater_than", "greater than", gt(n, limit)?),
            _ => continue,
        };
        if !ok {
            let message = format!("Input should be {words} {}", number(limit));
            return Err(bad_with(kind, message, vec![(name, limit.clone())], input));
        }
    }
    Ok(())
}

fn text_limits(s: &Schema, t: &Str, input: &Val) -> V<()> {
    if let Some(n) = s.limits.count("min_length")
        && t.count() < n
    {
        return Err(sized("string_too_short", "String should have at least", "min_length", n, "character", input));
    }
    if let Some(n) = s.limits.count("max_length")
        && t.count() > n
    {
        return Err(sized("string_too_long", "String should have at most", "max_length", n, "character", input));
    }
    if let Some(p) = &s.pattern
        && !p.is_match(t)
    {
        let message = format!("String should match pattern '{}'", p.as_str());
        return Err(bad_with("string_pattern_mismatch", message, vec![("pattern", p.as_str().into())], input));
    }
    Ok(())
}

fn sized(kind: &str, words: &str, name: &'static str, n: usize, unit: &str, input: &Val) -> Bad {
    let n = Val::from(n);
    bad_with(kind, format!("{words} {} {unit}{}", number(&n), plural(&n)), vec![(name, n)], input)
}

fn bytes(s: &Schema, v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let out = match v {
        Val::Bytes(_) => v.clone(),
        v => match v.plain() {
            b @ Val::Bytes(_) => {
                st.floor(Exact::Strict);
                b
            }
            Val::Str(t) if json || !strict => {
                st.floor(if json { Exact::Strict } else { Exact::Lax });
                Val::bytes(t.as_bytes())
            }
            Val::ByteArray(b) if !strict => {
                st.floor(Exact::Lax);
                Val::bytes(b.borrow().clone())
            }
            _ => return Err(bad("bytes_type", json, v)),
        },
    };
    if let Val::Bytes(b) = &out {
        if let Some(n) = s.limits.count("min_length")
            && b.len() < n
        {
            return Err(sized("bytes_too_short", "Data should have at least", "min_length", n, "byte", v));
        }
        if let Some(n) = s.limits.count("max_length")
            && b.len() > n
        {
            return Err(sized("bytes_too_long", "Data should have at most", "max_length", n, "byte", v));
        }
    }
    Ok(out)
}

/// The items of a list, tuple or set. `own` is set if the input already has
/// the type; otherwise most things with items count unless `strict`.
fn sequence(v: &Val, own: Option<Exact>, strict: bool, error: &str, json: bool, st: &mut State) -> V<Vec<Val>> {
    if json && !matches!(v, Val::List(_)) {
        return Err(bad(error, json, v));
    }
    match own {
        Some(e) => st.floor(e),
        None if strict => return Err(bad(error, json, v)),
        None => {
            let fits = match v {
                Val::Obj(o) if matches!(o.cls.payload.get(), Some(T::Str | T::Bytes | T::Dict)) => false,
                Val::Str(_) | Val::Bytes(_) | Val::ByteArray(_) | Val::Dict(_) => false,
                Val::List(_) | Val::Tuple(_) | Val::Set(_) | Val::FrozenSet(_) | Val::Range(_) | Val::Iter(_) => true,
                v => {
                    v.as_native::<collections::View>().is_some()
                        || is_a(v, T::Deque)
                        || matches!(v, Val::Obj(o) if o.cls.payload.get().is_some_and(|t| {
                            matches!(t, T::List | T::Tuple | T::Set | T::FrozenSet)
                        }))
                }
            };
            if !fits {
                return Err(bad(error, json, v));
            }
            st.floor(Exact::Lax);
        }
    }
    Ok(to_vec(v)?)
}

fn too_short(s: &Schema, what: &'static str, n: usize, input: &Val) -> V<()> {
    let Some(least) = s.limits.count("min_length") else { return Ok(()) };
    if n >= least {
        return Ok(());
    }
    let least = Val::from(least);
    Err(bad_with(
        "too_short",
        format!("{what} should have at least {} item{} after validation, not {n}", number(&least), plural(&least)),
        vec![("field_type", what.into()), ("min_length", least), ("actual_length", n.into())],
        input,
    ))
}

fn too_long(s: &Schema, what: &'static str, n: Option<usize>, input: &Val) -> Bad {
    let most = Val::from(s.limits.count("max_length").unwrap_or(0));
    too_long_than(most, what, n, input)
}

fn too_long_than(most: Val, what: &'static str, n: Option<usize>, input: &Val) -> Bad {
    let shown = n.map_or("more".into(), |n| n.to_string());
    bad_with(
        "too_long",
        format!("{what} should have at most {} item{} after validation, not {shown}", number(&most), plural(&most)),
        vec![("field_type", what.into()), ("max_length", most), ("actual_length", n.into())],
        input,
    )
}

fn tuple(s: &Schema, items: &[Of], rest: bool, v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let own = is_a(v, T::Tuple).then_some(Exact::Exact).or(json.then_some(Exact::Strict));
    let given = sequence(v, own, strict, "tuple_type", json, st)?;
    let mut errors = vec![];
    let mut out = Vec::with_capacity(given.len());
    if rest {
        if let Some(most) = s.limits.count("max_length")
            && given.len() > most
        {
            return Err(too_long(s, "Tuple", Some(given.len()), v));
        }
    }
    for (i, x) in given.iter().enumerate() {
        let item = match items.get(i) {
            Some(t) => t,
            None if rest => &items[items.len() - 1],
            None => return Err(too_long_than(items.len().into(), "Tuple", Some(given.len()), v)),
        };
        match validate(item, x, json, st) {
            Ok(x) => out.push(x),
            Err(b) => collect(&mut errors, b, &[Loc::Index(i as i64)])?,
        }
    }
    if !rest {
        for i in given.len()..items.len() {
            collect(&mut errors, bad("missing", json, v), &[Loc::Index(i as i64)])?;
        }
    } else if errors.is_empty() {
        too_short(s, "Tuple", out.len(), v)?;
    }
    done(errors, Val::tuple(out))
}

/// The entries of a mapping, or `None` if it is none.
pub fn entries(v: &Val, strict: bool) -> R<Option<Vec<(Val, Val)>>> {
    let of = |d: &DictObj| d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
    Ok(match v.plain() {
        Val::Dict(d) => Some(of(&d)),
        Val::Obj(o) if !strict && o.cls.find(S::keys).is_some() && o.cls.find(S::__getitem__).is_some() => {
            let mut all = vec![];
            for k in to_vec(&call_method(v, S::keys, Args::default())?)? {
                let x = getitem(v, &k)?;
                all.push((k, x));
            }
            Some(all)
        }
        _ => None,
    })
}

fn dict(s: &Schema, key: &Of, value: &Of, v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let Some(given) = entries(v, strict)? else { return Err(bad("dict_type", json, v)) };
    let mut errors = vec![];
    let mut out = Dict::with_capacity(given.len());
    for (k, x) in &given {
        let at = Loc::of(k);
        let new_key = match validate(key, k, json, st) {
            Ok(k) => Some(k),
            Err(b) => {
                collect(&mut errors, b, &[Loc::name("[key]"), at.clone()])?;
                None
            }
        };
        match validate(value, x, json, st) {
            Ok(x) => {
                if let Some(k) = new_key {
                    out.insert(k, x)?;
                    if s.limits.count("max_length").is_some_and(|m| out.len() > m) {
                        return Err(too_long(s, "Dictionary", Some(out.len()), v));
                    }
                }
            }
            Err(b) => collect(&mut errors, b, &[at])?,
        }
    }
    if errors.is_empty() {
        too_short(s, "Dictionary", out.len(), v)?;
    }
    done(errors, Val::dict(out))
}

/// `1, 'a' or 'b'`
pub fn expected(all: &[Val]) -> String {
    match all {
        [init @ .., last] if !init.is_empty() => {
            format!("{} or {}", joined(init, ", "), joined(std::slice::from_ref(last), ""))
        }
        all => joined(all, ""),
    }
}

/// Which of the values an input is.
fn literal(all: &[Val], v: &Val) -> V<Option<usize>> {
    let find = |f: &dyn Fn(&Val) -> bool| all.iter().position(f);
    if let Val::Bool(b) = v
        && let Some(i) = find(&|x| matches!(x, Val::Bool(c) if c == b))
    {
        return Ok(Some(i));
    }
    if let Val::Int(n) = v
        && let Some(i) = find(&|x| matches!(x, Val::Int(m) if m == n))
    {
        return Ok(Some(i));
    }
    if matches!(v, Val::Big(_)) && find(&|x| matches!(x, Val::Int(_))).is_some() {
        return Err(bad("int_parsing_size", false, v));
    }
    if let Val::Str(s) = v
        && let Some(i) = find(&|x| matches!(x, Val::Str(t) if t == s))
    {
        return Ok(Some(i));
    }
    // Values of other types, such as members of enums, and `None`.
    let Ok(h) = hash_of(v) else { return Ok(None) };
    for (i, x) in all.iter().enumerate() {
        if matches!(x, Val::Bool(_) | Val::Int(_) | Val::Str(_)) {
            continue;
        }
        if hash_of(x)? == h && (x.is(v) || eq(x, v)?) {
            return Ok(Some(i));
        }
    }
    // At last what is merely equal, such as an enum's member to its value.
    for (i, x) in all.iter().enumerate() {
        if matches!(x, Val::Bool(_) | Val::Int(_) | Val::Str(_)) && hash_of(x)? == h && eq(x, v)? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

fn member(c: &Rc<Class>, v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    if matches!(v, Val::Obj(o) if Rc::ptr_eq(&o.cls, c)) {
        return Ok(v.clone());
    }
    if strict && !st.json {
        return Err(is_instance_of(&c.qualname, v));
    }
    st.floor(Exact::Lax);
    let all = enums::members(c);
    let values = all.iter().map(|m| attr(m, S::value)).collect::<R<Vec<_>>>()?;
    let quiet = &mut State::new(None, st.json);
    let same = |x: &Val| values.iter().position(|y| y.is(x) || eq(y, x).unwrap_or(false));
    if c.payload.get() == Some(T::Int) && matches!(v, Val::Big(_)) {
        return Err(bad("int_parsing_size", json, v));
    }
    let as_int = |st: &mut State| integer(v, strict, json, st).ok();
    let as_text = |st: &mut State| text(v, strict, json, st).ok().map(Val::Str);
    let found = match c.payload.get() {
        Some(T::Int) => as_int(quiet).and_then(|x| same(&x)),
        Some(T::Str) => as_text(quiet).and_then(|x| same(&x)),
        Some(T::Float) => float(v, strict, json, quiet).ok().and_then(|x| same(&x)),
        _ => match literal(&values, v)? {
            Some(i) => Some(i),
            None if strict || json => None,
            None if is_a(v, T::Str) => as_text(quiet).and_then(|x| same(&x)),
            None if is_a(v, T::Int) || is_a(v, T::Float) => as_int(quiet).and_then(|x| same(&x)),
            None => None,
        },
    };
    if let Some(i) = found {
        return Ok(all[i].clone());
    }
    match call1(&Val::Class(c.clone()), v.clone()) {
        Ok(m) => Ok(m),
        Err(e) if e.is(T::ValueError) => {
            let expected = expected(&values);
            Err(bad_with("enum", format!("Input should be {expected}"), vec![("expected", expected.into())], v))
        }
        Err(e) => Err(e.into()),
    }
}

fn path(v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let class = pystd::pathlib::g__Path()?;
    if !json && isinstance(v, &class)? {
        return Ok(v.clone());
    }
    if strict && !json {
        return Err(is_instance_of("Path", v));
    }
    let text = match v.plain() {
        Val::Str(s) => Val::Str(s),
        _ => {
            let mut b = line("path_type", "Input is not a valid path for <class 'pathlib.Path'>", vec![], v);
            b.custom = true;
            return Err(Bad::Lines(vec![b]));
        }
    };
    st.floor(Exact::Lax);
    Ok(call1(&class, text)?)
}

fn secret(v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    if !json && crate::secret::is_secret(v) {
        return Ok(v.clone());
    }
    let s = text(v, strict, json, st).map_err(|_| bad("string_type", json, v))?;
    st.floor(Exact::Lax);
    Ok(crate::secret::new(Val::Str(s)))
}

fn json_value(v: &Val, json: bool, st: &mut State) -> V {
    if json {
        return Ok(v.clone());
    }
    let tag = match v.plain() {
        Val::List(_) => "list",
        Val::Dict(_) => "dict",
        x @ (Val::Str(_) | Val::Bool(_) | Val::Int(_) | Val::Big(_) | Val::Float(_)) => return Ok(x),
        Val::None if v.is_none() => return Ok(Val::None),
        _ => {
            let mut l = line("invalid-json-value", "input was not a valid JSON value", vec![], v);
            l.custom = true;
            return Err(Bad::Lines(vec![l]));
        }
    };
    let any = crate::schema::plain(Kind::Json);
    let s = crate::schema::plain(match tag {
        "list" => Kind::List(any),
        _ => Kind::Dict(crate::schema::plain(Kind::Str), any),
    });
    validate(&s, v, json, st).map_err(|b| b.within(Loc::name(tag)))
}

fn union(choices: &[Of], v: &Val, json: bool, st: &mut State) -> V {
    let (old, old_count) = (st.exact, st.count);
    let mut errors = vec![];
    let mut best: Option<(Val, Exact, Option<usize>)> = None;
    for c in choices {
        st.exact = Some(Exact::Exact);
        st.count = None;
        match validate(c, v, json, st) {
            Ok(new) => {
                let (exact, count) = (st.exact.unwrap_or(Exact::Lax), st.count);
                if exact == Exact::Exact && count.is_none() {
                    (st.exact, st.count) = (old, old_count);
                    return Ok(new);
                }
                let better = match &best {
                    None => true,
                    Some((_, e, n)) => match (n, count) {
                        (Some(a), Some(b)) if *a != b => *a < b,
                        _ => *e < exact,
                    },
                };
                if better {
                    best = Some((new, exact, count));
                }
            }
            Err(b) => {
                if best.is_none() || matches!(b, Bad::Raised(_)) {
                    collect(&mut errors, b, &[Loc::name(c.name())])?;
                }
            }
        }
    }
    (st.exact, st.count) = (old, old_count);
    match best {
        Some((new, exact, count)) => {
            st.floor(exact);
            if let Some(n) = count {
                st.add_count(n);
            }
            Ok(new)
        }
        None => Err(Bad::Lines(errors)),
    }
}

fn tagged(name: Sym, choices: &[(Val, Of)], v: &Val, json: bool, st: &mut State) -> V {
    let field = Val::Str(name.name());
    let missing = || {
        let shown = format!("'{}'", &*name.name());
        bad_with(
            "union_tag_not_found",
            format!("Unable to extract tag using discriminator {shown}"),
            vec![("discriminator", shown.into())],
            v,
        )
    };
    let tag = match v.plain() {
        Val::Dict(d) => d.map.borrow().get(&field)?.cloned(),
        _ if json => return Err(bad("model_attributes_type", json, v)),
        x => match entries(v, false)? {
            Some(all) => all.into_iter().find(|(k, _)| matches!(k, Val::Str(s) if *s == name.name())).map(|e| e.1),
            None if matches!(&*class_of(&x).module, "builtins" | "datetime" | "collections")
                && matches!(&*class_of(v).module, "builtins" | "datetime" | "collections") =>
            {
                return Err(bad("model_attributes_type", json, v));
            }
            None => lookup(v, name)?,
        },
    };
    let Some(tag) = tag else { return Err(missing()) };
    let tags: Vec<Val> = choices.iter().map(|(t, _)| t.clone()).collect();
    match literal(&tags, &tag)? {
        Some(i) => validate(&choices[i].1, v, json, st).map_err(|b| b.within(Loc::of(&tag))),
        None => {
            let shown = format!("'{}'", &*name.name());
            let (tag, tags) = (str(&tag)?, joined(&tags, ", "));
            Err(bad_with(
                "union_tag_invalid",
                format!("Input tag '{}' found using {shown} does not match any of the expected tags: {tags}", &*tag),
                vec![("discriminator", shown.into()), ("tag", Val::Str(tag)), ("expected_tags", tags.into())],
                v,
            ))
        }
    }
}

fn limit_after(name: &str, limit: &Val, new: &Val, input: &Val) -> V<()> {
    let refused = |e: Exc| {
        if e.is(T::TypeError) {
            let shown = |v: &Val| repr(v).map_or_else(|_| "?".into(), |s| s.to_string());
            let text = format!("Unable to apply constraint '{name}' to supplied value {}", shown(new));
            return Bad::Raised(exc(T::TypeError, text));
        }
        Bad::Raised(e)
    };
    let s = Schema { limits: crate::fields::Limits(vec![(fixed(name), limit.clone())]), ..Schema::clone(&any()) };
    match name {
        "min_length" => {
            let n = py::len(new).map_err(refused)? as usize;
            too_short(&s, "Value", n, input)
        }
        "max_length" => {
            let n = py::len(new).map_err(refused)? as usize;
            if s.limits.count("max_length").is_some_and(|m| n > m) {
                return Err(too_long(&s, "Value", Some(n), input));
            }
            Ok(())
        }
        "allow_inf_nan" => {
            if matches!(new, Val::Float(f) if !f.is_finite()) {
                return Err(bad("finite_number", false, input));
            }
            Ok(())
        }
        _ => match limits(&s, new, input) {
            Err(Bad::Raised(e)) => Err(refused(e)),
            r => r,
        },
    }
}

fn any() -> Of {
    crate::schema::plain(Kind::Any)
}

fn fixed(name: &str) -> &'static str {
    const ALL: [&str; 7] = ["gt", "ge", "lt", "le", "multiple_of", "min_length", "max_length"];
    ALL.iter().find(|n| **n == name).copied().unwrap_or("")
}

/// The values of a model's fields after validation.
pub struct Values {
    pub fields: Vec<(Sym, Val)>,
    pub set: Set,
    pub extra: Option<Dict>,
}

/// Validates each field of a model or dataclass. The first `positional` ones
/// were given without their names.
pub fn fields(
    info: &Info,
    given: &[(Val, Val)],
    positional: usize,
    input: &Val,
    json: bool,
    st: &mut State,
) -> V<Values> {
    let mut errors: Vec<Line> = vec![];
    let mut out = Values { fields: Vec::with_capacity(info.fields.len()), set: Set::new(), extra: None };
    let mut used = vec![false; given.len()];
    let mut count = 0;
    // With duplicate keys in JSON the last one counts, which the dict did.
    let find = |name: &str| given.iter().position(|(k, _)| matches!(k, Val::Str(s) if &**s == name));
    for f in &info.fields {
        let i = f.info()?;
        let alias = i.input_alias();
        let by_name = alias.is_none() || info.config.by_name;
        let at = alias
            .filter(|_| info.config.by_alias)
            .and_then(|a| find(a).map(|i| (a, i)))
            .or_else(|| if by_name { find(&f.text).map(|i| (&f.text, i)) } else { None });
        let Some((name, at)) = at else {
            if i.required() {
                let name = alias.unwrap_or(&f.text).clone();
                collect(&mut errors, bad("missing", json, input), &[Loc::Name(name)])?;
                continue;
            }
            let v = default_value(&i)?;
            let v = if i.validate_default {
                match validate(&*info.schema(f)?, &v, false, st) {
                    Ok(v) => v,
                    Err(b) => {
                        collect(&mut errors, b, &[Loc::Name(f.text.clone())])?;
                        continue;
                    }
                }
            } else {
                v
            };
            out.fields.push((f.name, v));
            continue;
        };
        used[at] = true;
        match validate(&*info.schema(f)?, &given[at].1, json, st) {
            Ok(v) => {
                out.fields.push((f.name, v));
                out.set.add(Val::Str(f.text.clone()))?;
                count += 1;
            }
            Err(b) => {
                let place = if at < positional { Loc::Index(at as i64) } else { Loc::Name(name.clone()) };
                collect(&mut errors, b, &[place])?;
            }
        }
    }
    if info.config.extra != Extra::Ignore {
        let mut extra = Dict::new();
        for ((k, v), used) in given.iter().zip(used) {
            let Val::Str(name) = k.plain() else {
                collect(&mut errors, bad("invalid_key", json, k), &[Loc::of(k)])?;
                continue;
            };
            if used {
                continue;
            }
            if info.config.extra == Extra::Forbid {
                collect(&mut errors, bad("extra_forbidden", json, v), &[Loc::Name(name)])?;
            } else {
                out.set.add(Val::Str(name.clone()))?;
                extra.insert(Val::Str(name), v.clone())?;
                count += 1;
            }
        }
        out.extra = (info.config.extra == Extra::Allow).then_some(extra);
    }
    if !errors.is_empty() {
        return Err(Bad::Lines(errors));
    }
    st.add_count(count);
    Ok(out)
}

/// Runs the validators that come before the fields, then the fields.
fn inner(class: &Class, info: &Info, v: &Val, json: bool, st: &mut State) -> V<Values> {
    let mut input = v.clone();
    let mut json = json;
    for h in info.before.iter().rev() {
        input = call_hook(h, input.clone()).map_err(|e| from_raised(e, &input))?;
        json = false;
    }
    let strict = st.strict.unwrap_or(info.config.strict);
    let Some(given) = entries(&input, strict)? else {
        let message = if json {
            "Input should be an object".into()
        } else {
            format!("Input should be a valid dictionary or instance of {}", &*class.name)
        };
        return Err(bad_with("model_type", message, vec![("class_name", Val::Str(class.name.clone()))], &input));
    };
    fields(info, &given, 0, &input, json, st)
}

fn fill(o: &Obj, values: Values) {
    for (n, v) in values.fields {
        o.set(n, v);
    }
    o.set(S::__pydantic_fields_set__, Val::set(values.set));
    if let Some(d) = values.extra {
        o.set(S::__pydantic_extra__, Val::dict(d));
    }
}

/// Runs the validators that see the finished model.
fn after(info: &Info, mut made: Val, input: &Val) -> V {
    for h in &info.after {
        made = call_hook(h, made).map_err(|e| from_raised(e, input))?;
    }
    Ok(made)
}

pub fn model(class: &Rc<Class>, info: &Info, v: &Val, json: bool, st: &mut State) -> V {
    if let Val::Obj(o) = v
        && o.cls.is_subclass(class)
    {
        return after(info, v.clone(), v);
    }
    st.floor(Exact::Strict);
    if info.custom_init
        && let Val::Dict(d) = v
    {
        let mut args = Args::default();
        args.extend_kw(&Val::Dict(d.clone()))?;
        let made = instantiate(class, args).map_err(|e| from_raised(e, v))?;
        return after(info, made, v);
    }
    let values = inner(class, info, v, json, st)?;
    let o = blank(class, Val::None);
    fill(&o, values);
    after(info, Val::Obj(o), v)
}

/// Validates for an instance that exists already, from its `__init__`.
pub fn init(o: &Rc<Obj>, info: &Info, data: &Val, st: &mut State) -> V {
    let values = inner(&o.cls, info, data, false, st)?;
    fill(o, values);
    after(info, Val::Obj(o.clone()), data)
}

/// `model.name = value` with `validate_assignment`.
pub fn assign(o: &Rc<Obj>, info: &Info, name: Sym, value: &Val) -> V<()> {
    let st = &mut State::new(None, false);
    let mut d = Dict::new();
    for f in &info.fields {
        if let Some(v) = o.get(f.name) {
            d.insert(Val::Str(f.text.clone()), v)?;
        }
    }
    let shown = name.name();
    d.insert(Val::Str(shown.clone()), value.clone())?;
    let mut all = Val::dict(d);
    for h in info.before.iter().rev() {
        all = call_hook(h, all.clone()).map_err(|e| from_raised(e, &all))?;
    }
    let extra = match info.find(name) {
        Some(f) => {
            let new = validate(&*info.schema(f)?, value, false, st).map_err(|b| b.within(Loc::Name(shown.clone())))?;
            all = dict_with(&all, &shown, new)?;
            false
        }
        None if info.config.extra == Extra::Allow => true,
        None => {
            let message = format!("Object has no attribute '{}'", &*shown);
            let b = bad_with("no_such_attribute", message, vec![("attribute", Val::Str(shown.clone()))], value);
            return Err(b.within(Loc::Name(shown)));
        }
    };
    if extra {
        if let Some(Val::Dict(d)) = o.get(S::__pydantic_extra__) {
            d.map.borrow_mut().insert(Val::Str(shown.clone()), value.clone())?;
        }
    } else if let Val::Dict(d) = &all {
        for f in &info.fields {
            if let Some(v) = d.map.borrow().get(&Val::Str(f.text.clone()))? {
                o.set(f.name, v.clone());
            }
        }
    }
    if let Some(Val::Set(s)) = o.get(S::__pydantic_fields_set__) {
        s.borrow_mut().add(Val::Str(shown))?;
    }
    after(info, Val::Obj(o.clone()), &Val::Obj(o.clone()))?;
    Ok(())
}

fn dict_with(d: &Val, name: &Str, v: Val) -> R {
    let d = dict_of(d)?;
    d.map.borrow_mut().insert(Val::Str(name.clone()), v)?;
    Ok(Val::Dict(d))
}

/// Reads JSON the way `validate_json` does.
pub fn read_json(input: &Val) -> V {
    let data: Vec<u8> = match input.plain() {
        Val::Str(s) => s.as_bytes().to_vec(),
        Val::Bytes(b) => b.to_vec(),
        Val::ByteArray(b) => b.borrow().clone(),
        _ => return Err(bad("json_type", false, input)),
    };
    match jiter::JsonValue::parse(&data, true) {
        Ok(v) => Ok(from_json(&v)?),
        Err(e) => {
            let text = e.description(&data);
            Err(bad_with("json_invalid", format!("Invalid JSON: {text}"), vec![("error", text.into())], input))
        }
    }
}

fn from_json(v: &jiter::JsonValue) -> R {
    use jiter::JsonValue as J;
    Ok(match v {
        J::Null => Val::None,
        J::Bool(b) => Val::Bool(*b),
        J::Int(i) => Val::Int(*i),
        J::BigInt(b) => big(b.clone()),
        J::Float(f) => Val::Float(*f),
        J::Str(s) => Val::str(&**s),
        J::Array(a) => Val::list(a.iter().map(from_json).collect::<R<_>>()?),
        J::Object(o) => {
            let mut d = Dict::with_capacity(o.len());
            for (k, v) in o.iter() {
                d.insert(Val::str(&**k), from_json(v)?)?;
            }
            Val::dict(d)
        }
    })
}

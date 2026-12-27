//! The methods of the builtin types except those of texts.

use crate::*;
use std::cell::RefCell;
use std::rc::Rc;

const STR: &[&str] = &[
    "lower",
    "upper",
    "title",
    "capitalize",
    "casefold",
    "swapcase",
    "strip",
    "lstrip",
    "rstrip",
    "split",
    "rsplit",
    "splitlines",
    "join",
    "replace",
    "find",
    "rfind",
    "index",
    "rindex",
    "count",
    "startswith",
    "endswith",
    "removeprefix",
    "removesuffix",
    "partition",
    "rpartition",
    "isalpha",
    "isdigit",
    "isdecimal",
    "isnumeric",
    "isalnum",
    "isspace",
    "isupper",
    "islower",
    "istitle",
    "isascii",
    "isprintable",
    "isidentifier",
    "ljust",
    "rjust",
    "center",
    "zfill",
    "translate",
    "encode",
    "format",
    "format_map",
    "expandtabs",
];
const BYTES: &[&str] = &[
    "lower",
    "upper",
    "strip",
    "lstrip",
    "rstrip",
    "split",
    "rsplit",
    "splitlines",
    "join",
    "replace",
    "find",
    "rfind",
    "index",
    "rindex",
    "count",
    "startswith",
    "endswith",
    "removeprefix",
    "removesuffix",
    "partition",
    "rpartition",
    "isalpha",
    "isdigit",
    "isalnum",
    "isspace",
    "isascii",
    "ljust",
    "rjust",
    "center",
    "zfill",
    "translate",
    "decode",
    "hex",
];
const LIST: &[&str] =
    &["append", "extend", "insert", "pop", "remove", "clear", "index", "count", "sort", "reverse", "copy"];
const DICT: &[&str] = &["get", "keys", "values", "items", "pop", "popitem", "setdefault", "update", "clear", "copy"];
const SET: &[&str] = &[
    "add",
    "remove",
    "discard",
    "pop",
    "clear",
    "copy",
    "union",
    "intersection",
    "difference",
    "symmetric_difference",
    "update",
    "intersection_update",
    "difference_update",
    "symmetric_difference_update",
    "issubset",
    "issuperset",
    "isdisjoint",
];
const INT: &[&str] = &["bit_length", "to_bytes", "bit_count", "conjugate", "is_integer", "as_integer_ratio"];
const FLOAT: &[&str] = &["is_integer", "hex", "as_integer_ratio", "conjugate"];

fn names(v: &Val) -> &'static [&'static str] {
    match v {
        Val::Str(_) => STR,
        Val::Bytes(_) => BYTES,
        Val::List(_) => LIST,
        Val::Dict(_) => DICT,
        Val::Set(_) => SET,
        Val::FrozenSet(_) => &[
            "copy",
            "union",
            "intersection",
            "difference",
            "symmetric_difference",
            "issubset",
            "issuperset",
            "isdisjoint",
        ],
        Val::Tuple(_) | Val::Range(_) => &["index", "count"],
        Val::Int(_) | Val::Bool(_) | Val::Big(_) => INT,
        Val::Float(_) => FLOAT,
        _ => &[],
    }
}

const SPECIAL: &[Sym] = &[
    S::__len__,
    S::__iter__,
    S::__next__,
    S::__getitem__,
    S::__setitem__,
    S::__delitem__,
    S::__contains__,
    S::__eq__,
    S::__ne__,
    S::__lt__,
    S::__le__,
    S::__gt__,
    S::__ge__,
    S::__hash__,
    S::__repr__,
    S::__str__,
    S::__add__,
    S::__sub__,
    S::__mul__,
    S::__or__,
    S::__and__,
    S::__format__,
    S::__bool__,
    S::__int__,
    S::__float__,
    S::__index__,
];

pub fn has(v: &Val, name: Sym) -> bool {
    let n = name.name();
    if names(v).contains(&&*n) {
        return true;
    }
    match v {
        Val::ByteArray(_) => BYTES.contains(&&*n) || LIST.contains(&&*n),
        Val::Dict(d) => {
            let own = match d.kind {
                DictKind::Ordered => name == S::move_to_end,
                DictKind::Counter => matches!(name, S::most_common | S::elements | S::subtract | S::total),
                _ => false,
            };
            own || special(v, name)
        }
        Val::Iter(i) => {
            matches!(name, S::__next__ | S::__iter__)
                || matches!(name, S::send | S::close | S::throw)
                    && i.try_borrow().map_or(true, |i| matches!(*i, It::Gen(_)))
        }
        v => special(v, name),
    }
}

/// The special methods that the type of `v` really has.
fn special(v: &Val, name: Sym) -> bool {
    if !SPECIAL.contains(&name) {
        return false;
    }
    let number = matches!(v, Val::Int(_) | Val::Big(_) | Val::Bool(_) | Val::Float(_));
    let holds = matches!(
        v,
        Val::Str(_)
            | Val::Bytes(_)
            | Val::ByteArray(_)
            | Val::List(_)
            | Val::Tuple(_)
            | Val::Dict(_)
            | Val::Set(_)
            | Val::FrozenSet(_)
            | Val::Range(_)
    );
    match name {
        S::__len__ | S::__iter__ | S::__contains__ => holds,
        S::__getitem__ => holds && !matches!(v, Val::Set(_) | Val::FrozenSet(_)),
        S::__setitem__ | S::__delitem__ => matches!(v, Val::List(_) | Val::Dict(_) | Val::ByteArray(_)),
        S::__next__ => false,
        S::__int__ | S::__float__ | S::__bool__ | S::__sub__ => {
            number || name == S::__sub__ && matches!(v, Val::Set(_) | Val::FrozenSet(_))
        }
        S::__index__ => number && !matches!(v, Val::Float(_)),
        S::__add__ | S::__mul__ => {
            number || matches!(v, Val::Str(_) | Val::Bytes(_) | Val::ByteArray(_) | Val::List(_) | Val::Tuple(_))
        }
        S::__or__ | S::__and__ => {
            matches!(v, Val::Int(_) | Val::Big(_) | Val::Bool(_) | Val::Set(_) | Val::FrozenSet(_))
                || name == S::__or__ && matches!(v, Val::Dict(_))
        }
        S::__hash__ => hash_of(v).is_ok(),
        _ => true,
    }
}

pub fn has_native(v: &Val, name: Sym) -> bool {
    let Val::Native(n) = v else { return false };
    match name {
        S::__len__ => n.len().is_some(),
        S::__iter__ => iter(v).is_ok(),
        S::__next__ => n.iterates(),
        S::__enter__ | S::__exit__ => true,
        _ => n.methods().contains(&&*name.name()),
    }
}

/// `v.name` as a value that can be called later.
pub fn bound(v: &Val, name: Sym) -> Val {
    let this = v.clone();
    Func::raw(&name.name(), move |mut args| match &this {
        Val::Native(n) => {
            if let Some(r) = n.call_method(&this, name, &mut args)? {
                return Ok(r);
            }
            by_operator(&this, name, &args)?
                .map_or_else(|| raise(T::AttributeError, format!("no method {}", &*name.name())), Ok)
        }
        v => call(v, name, &mut args)?
            .map_or_else(|| raise(T::AttributeError, format!("no method {}", &*name.name())), Ok),
    })
}

/// `str.lower`, `dict.fromkeys`: a method read from its type.
pub fn of_class(c: &Class, name: Sym) -> Option<Val> {
    let t = c.builtin.or(c.payload.get()).unwrap_or(T::Object);
    let n = name.name();
    let class = cls(t);
    let from_class: Option<fn(&Rc<Class>, Args) -> R> = match (t, name) {
        (T::Dict | T::OrderedDict | T::DefaultDict, S::fromkeys) => Some(|c, a| {
            let mut d = Dict::new();
            let v = a.pos.get(1).cloned().unwrap_or(Val::None);
            for k in to_vec(&a.pos[0])? {
                d.insert(k, v.clone())?;
            }
            Ok(Val::dict_of(if c.derives(T::OrderedDict) { DictKind::Ordered } else { DictKind::Plain }, d))
        }),
        (T::Str, S::maketrans) => Some(|_, a| maketrans(&a.pos)),
        (T::Bytes, S::maketrans) => Some(|_, a| {
            let (from, to) = (buffer(&a.pos[0]).unwrap_or_default(), buffer(&a.pos[1]).unwrap_or_default());
            let mut table: Vec<u8> = (0..=255).collect();
            from.iter().zip(to.iter()).for_each(|(f, t)| table[*f as usize] = *t);
            Ok(Val::bytes(table))
        }),
        (T::Bytes | T::ByteArray, S::fromhex) => Some(|c, a| {
            let v = codecs::from_hex(&*str(&a.pos[0])?)?;
            Ok(if c.derives(T::Bytes) { Val::bytes(v) } else { Val::ByteArray(Rc::new(v.into())) })
        }),
        (T::Int, S::from_bytes) => Some(|_, a| {
            let [data, order, signed] = a.bind("from_bytes", ["bytes", "byteorder", "signed"], 1)?;
            let Val::Bytes(data) = construct(T::Bytes, Args::from([data]))? else { return Ok(Val::Int(0)) };
            let big_end = matches!(order, Val::Unbound) || eq_str(&order, "big")?;
            Ok(builtins::int_from_bytes(&data, big_end, !matches!(signed, Val::Unbound) && truthy(&signed)?))
        }),
        (T::Float, S::fromhex) => Some(|_, a| codecs::float_from_hex(&*str(&a.pos[0])?)),
        _ => None,
    };
    if let Some(f) = from_class {
        return Some(Func::raw(&n, move |a| f(&class, a)));
    }
    let known: &[&str] = match t {
        T::Str => STR,
        T::Bytes | T::ByteArray => BYTES,
        T::List => LIST,
        T::Dict | T::OrderedDict | T::Counter | T::DefaultDict => DICT,
        T::Set | T::FrozenSet => SET,
        T::Int | T::Bool => INT,
        T::Float => FLOAT,
        _ => &[],
    };
    if name == S::__new__ {
        return Some(Func::raw("__new__", |mut a| {
            let c = a.pos.remove(0);
            new_object(&c, a)
        }));
    }
    if name == S::__setattr__ {
        return Some(Func::method("__setattr__", |a| {
            set_attr_plain(&a.pos[0], Sym::new(&*str(&a.pos[1])?), a.pos[2].clone()).map(Into::into)
        }));
    }
    if name == S::__getattribute__ {
        return Some(Func::method("__getattribute__", |a| match (&a.pos[0], &a.pos[1]) {
            (Val::Obj(o), Val::Str(n)) if let Some(v) = o.get(Sym::new(n)) => Ok(v),
            (v, n) => attr(v, Sym::new(&*str(n)?)),
        }));
    }
    if name == S::__init__ {
        return Some(Func::method("__init__", |mut a| {
            let this = a.pos.remove(0);
            base_init(&this, a).map(Into::into)
        }));
    }
    let special = SPECIAL.contains(&name) || matches!(name, S::__exit__ | S::__enter__);
    if !known.contains(&&*n) && !special {
        return None;
    }
    if special
        && matches!(name, S::__len__ | S::__iter__ | S::__contains__ | S::__getitem__ | S::__next__)
        && matches!(t, T::Object | T::Int | T::Float | T::Bool)
    {
        return None;
    }
    Some(Func::method(&n, move |mut args| {
        let this = args.pos.remove(0);
        let plain = this.plain();
        if special {
            return match name {
                S::__eq__ if t == T::Object => Ok(Val::Bool(this.is(&args.pos[0]))),
                S::__hash__ if t == T::Object => Ok(builtins::id(&this)),
                S::__repr__ if t == T::Object => Ok(Val::str(builtins::default_repr(&this))),
                _ => by_operator(&plain, name, &args)?.map_or(Ok(Val::NotImplemented), Ok),
            };
        }
        if !is_a(&plain, t) {
            return raise(
                T::TypeError,
                format!(
                    "descriptor '{}' for '{}' objects doesn't apply to a '{}' object",
                    &*name.name(),
                    &*cls(t).name,
                    type_name(&this)
                ),
            );
        }
        call(&plain, name, &mut args)?
            .map_or_else(|| raise(T::AttributeError, format!("no method {}", &*name.name())), Ok)
    }))
}

/// `str.maketrans`
fn maketrans(a: &[Val]) -> R {
    let mut d = Dict::new();
    match a {
        [table] => {
            let Val::Dict(t) = table else {
                return raise(T::TypeError, "if you give only one argument to maketrans it must be a dict");
            };
            for e in t.map.borrow().iter() {
                let k = if let Val::Str(_) = &e.key { builtins::ord(&e.key)? } else { e.key.clone() };
                d.insert(k, e.value.clone())?;
            }
        }
        [from, to, rest @ ..] => {
            let (from, to) = (str(from)?, str(to)?);
            if from.count() != to.count() {
                return raise(T::ValueError, "the first two maketrans arguments must have equal length");
            }
            for (f, t) in from.chars().zip(to.chars()) {
                d.insert(text::code(f).into(), text::code(t).into())?;
            }
            if let Some(gone) = rest.first() {
                for c in str(gone)?.chars() {
                    d.insert(text::code(c).into(), Val::None)?;
                }
            }
        }
        _ => return raise(T::TypeError, "maketrans expected at least 1 argument, got 0"),
    }
    Ok(Val::dict(d))
}

/// Special methods called by name.
fn by_operator(v: &Val, name: Sym, args: &Args) -> R<Option<Val>> {
    let a = |i: usize| match args.pos.get(i) {
        Some(v) => Ok(v),
        None => raise(T::TypeError, format!("{} expected an argument", &*name.name())),
    };
    Ok(Some(match name {
        S::__len__ => Val::Int(len(v)?),
        S::__iter__ => builtins::iter_value(v)?,
        S::__next__ => builtins::next(v)?,
        S::__getitem__ => getitem(v, a(0)?)?,
        S::__setitem__ => {
            setitem(v, a(0)?, a(1)?.clone())?;
            Val::None
        }
        S::__delitem__ => {
            delitem(v, a(0)?)?;
            Val::None
        }
        S::__contains__ => Val::Bool(contains(v, a(0)?)?),
        S::__eq__ => eq_v(v, a(0)?)?,
        S::__ne__ => ne_v(v, a(0)?)?,
        S::__lt__ => lt_v(v, a(0)?)?,
        S::__le__ => le_v(v, a(0)?)?,
        S::__gt__ => gt_v(v, a(0)?)?,
        S::__ge__ => ge_v(v, a(0)?)?,
        S::__hash__ => Val::Int(hash_of(v)?),
        S::__repr__ => Val::Str(repr(v)?),
        S::__str__ => Val::Str(str(v)?),
        S::__add__ => add(v, a(0)?)?,
        S::__sub__ => sub(v, a(0)?)?,
        S::__mul__ => mul(v, a(0)?)?,
        S::__or__ => bitor(v, a(0)?)?,
        S::__and__ => bitand(v, a(0)?)?,
        S::__format__ => Val::str(format::format(v, &*str(a(0)?)?)?),
        S::__bool__ => Val::Bool(truthy(v)?),
        S::__int__ => builtins::to_int(v)?,
        S::__float__ => Val::Float(builtins::to_f64(v)?),
        S::__index__ => Val::Int(index_of(v)?),
        S::__enter__ => match v {
            Val::Native(n) => n.enter(v)?,
            v => v.clone(),
        },
        S::__exit__ => match v {
            Val::Native(n) => {
                let e = args.pos.get(1).filter(|e| !e.is_none()).map(|e| raised(e.clone()));
                Val::Bool(n.exit(v, e.as_ref())?)
            }
            _ => Val::None,
        },
        _ => return Ok(None),
    }))
}

pub fn same_kind(k: &DictKind) -> DictKind {
    match k {
        DictKind::Plain => DictKind::Plain,
        DictKind::Ordered => DictKind::Ordered,
        DictKind::Counter => DictKind::Counter,
        DictKind::Default(f) => DictKind::Default(f.borrow().clone().into()),
    }
}

/// `v.name(args)` for a builtin type; `None` if it has no such method.
#[inline]
pub fn call(v: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let r = match v {
        Val::Str(s) => strs::call(s, name, args)?,
        Val::List(l) => list(l, name, args)?,
        Val::Dict(d) => dict(d, name, args)?,
        Val::Set(s) => set(s, name, args)?,
        Val::FrozenSet(s) => frozen(s, name, args)?,
        Val::Bytes(_) => strs::call_bytes(v, name, args)?,
        Val::ByteArray(b) => match bytearray(b, name, args)? {
            None => strs::call_bytes(v, name, args)?,
            r => r,
        },
        Val::Tuple(t) => sequence(t, "tuple", name, args)?,
        Val::Range(_) => sequence(&to_vec(v)?, "range", name, args)?,
        Val::Int(_) | Val::Bool(_) | Val::Big(_) => int(v, name, args)?,
        Val::Float(f) => float(*f, name)?,
        Val::Iter(i) => generator_method(i, name, args)?,
        _ => None,
    };
    if r.is_none() && SPECIAL.contains(&name) {
        return by_operator(v, name, args);
    }
    Ok(r)
}

fn need(args: &Args, n: usize, name: Sym) -> R<()> {
    if args.pos.len() < n {
        return raise(
            T::TypeError,
            format!(
                "{}() takes at least {n} argument{} ({} given)",
                &*name.name(),
                if n == 1 { "" } else { "s" },
                args.pos.len()
            ),
        );
    }
    Ok(())
}

fn generator_method(i: &Rc<RefCell<It>>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let resumed = |sent: R| -> R<Option<Val>> {
        let Ok(mut it) = i.try_borrow_mut() else { return raise(T::ValueError, "generator already executing") };
        let It::Gen(g) = &mut *it else { return Ok(None) };
        match g.resume(sent)? {
            Some(v) => Ok(Some(v)),
            None => {
                let result = g.result.clone();
                let e = exc(T::StopIteration, "");
                *e.0.base.borrow_mut() = Val::tuple(if result.is_none() { vec![] } else { vec![result.clone()] });
                e.0.set(S::value, result);
                Err(e)
            }
        }
    };
    match name {
        S::send => resumed(Ok(args.pos[0].clone())),
        S::throw => {
            let e = if args.pos.len() > 1 { args.pos[1].clone() } else { args.pos[0].clone() };
            resumed(Err(raised(e)))
        }
        S::close => {
            let Ok(mut it) = i.try_borrow_mut() else { return raise(T::ValueError, "generator already executing") };
            if let It::Gen(g) = &mut *it {
                let r = g.resume_close();
                g.close();
                r?;
            }
            Ok(Some(Val::None))
        }
        _ => Ok(None),
    }
}

fn find_in(items: &[Val], args: &Args) -> R<Option<usize>> {
    let bound = |i: usize, d: usize| -> R<usize> {
        Ok(match args.pos.get(i) {
            Some(v) => {
                let n = index_of(v)?;
                (if n < 0 { (n + items.len() as i64).max(0) } else { n } as usize).min(items.len())
            }
            None => d,
        })
    };
    let (from, to) = (bound(1, 0)?, bound(2, items.len())?);
    for (i, v) in items.iter().enumerate().take(to).skip(from) {
        if v.is(&args.pos[0]) || eq(v, &args.pos[0])? {
            return Ok(Some(i));
        }
    }
    Ok(None)
}

fn count_in(items: &[Val], v: &Val) -> R {
    let mut n = 0;
    for x in items {
        n += (x.is(v) || eq(x, v)?) as i64;
    }
    Ok(Val::Int(n))
}

fn sequence(items: &[Val], what: &str, name: Sym, args: &mut Args) -> R<Option<Val>> {
    Ok(Some(match name {
        S::index => {
            need(args, 1, name)?;
            match find_in(items, args)? {
                Some(i) => i.into(),
                None => return raise(T::ValueError, format!("{what}.index(x): x not in {what}")),
            }
        }
        S::count => count_in(items, &args.pos[0])?,
        _ => return Ok(None),
    }))
}

fn list(l: &Rc<RefCell<Vec<Val>>>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let first = |args: &mut Args| -> R {
        need(args, 1, name)?;
        Ok(std::mem::take(&mut args.pos[0]))
    };
    Ok(Some(match name {
        S::append => {
            let v = first(args)?;
            l.borrow_mut().push(v);
            Val::None
        }
        S::extend => {
            let v = first(args)?;
            builtins::list_extend(&Val::List(l.clone()), &v)?;
            Val::None
        }
        S::insert => {
            need(args, 2, name)?;
            let (i, n) = (index_of(&args.pos[0])?, l.borrow().len() as i64);
            let i = if i < 0 { (i + n).max(0) } else { i.min(n) };
            l.borrow_mut().insert(i as usize, args.pos[1].clone());
            Val::None
        }
        S::pop => {
            let n = l.borrow().len() as i64;
            if n == 0 {
                return raise(T::IndexError, "pop from empty list");
            }
            let i = args.pos.first().map_or(Ok(-1), index_of)?;
            let i = if i < 0 { i + n } else { i };
            if !(0..n).contains(&i) {
                return raise(T::IndexError, "pop index out of range");
            }
            l.borrow_mut().remove(i as usize)
        }
        S::remove => {
            need(args, 1, name)?;
            let items = l.borrow().clone();
            args.pos.truncate(1);
            match find_in(&items, args)? {
                Some(i) => {
                    let gone = l.borrow_mut().remove(i);
                    drop(gone);
                }
                None => return raise(T::ValueError, "list.remove(x): x not in list"),
            }
            Val::None
        }
        S::clear => {
            let gone = l.take();
            drop(gone);
            Val::None
        }
        S::index => {
            need(args, 1, name)?;
            let items = l.borrow().clone();
            match find_in(&items, args)? {
                Some(i) => i.into(),
                None => return raise(T::ValueError, format!("{} is not in list", &*repr(&args.pos[0])?)),
            }
        }
        S::count => {
            let items = l.borrow().clone();
            count_in(&items, &first(args)?)?
        }
        S::sort => {
            let (key, reverse) = (args.take(S::key), args.take(S::reverse));
            let mut items = l.take();
            let r = builtins::sort(&mut items, key.as_ref(), reverse.map_or(Ok(false), |v| truthy(&v))?);
            *l.borrow_mut() = items;
            r?;
            Val::None
        }
        S::reverse => {
            l.borrow_mut().reverse();
            Val::None
        }
        S::copy => Val::list(l.borrow().clone()),
        _ => return Ok(None),
    }))
}

fn dict(d: &Rc<DictObj>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    Ok(Some(match name {
        S::get => {
            need(args, 1, name)?;
            let found = d.map.borrow().get(&args.pos[0])?.cloned();
            match found {
                Some(v) => v,
                None if args.pos.len() > 1 => args.pos[1].clone(),
                None => Val::None,
            }
        }
        S::keys => Val::native(collections::View { map: d.clone(), part: Part::Keys }),
        S::values => Val::native(collections::View { map: d.clone(), part: Part::Values }),
        S::items => Val::native(collections::View { map: d.clone(), part: Part::Items }),
        S::pop => {
            need(args, 1, name)?;
            let gone = d.map.borrow_mut().remove(&args.pos[0])?;
            match gone {
                Some(e) => e.value,
                None => match args.pos.get(1) {
                    Some(v) => v.clone(),
                    None => return key_error(&args.pos[0]),
                },
            }
        }
        S::popitem => {
            let last = args.take(S::last).or_else(|| args.pos.first().cloned()).map_or(Ok(true), |v| truthy(&v))?;
            let mut map = d.map.borrow_mut();
            match if last { map.pop_last() } else { map.pop_first() } {
                Some(e) => Val::tuple([e.key, e.value]),
                None => return key_error(&Val::str("popitem(): dictionary is empty")),
            }
        }
        S::setdefault => {
            need(args, 1, name)?;
            let found = d.map.borrow().get(&args.pos[0])?.cloned();
            match found {
                Some(v) => v,
                None => {
                    let v = args.pos.get(1).cloned().unwrap_or(Val::None);
                    d.map.borrow_mut().insert(args.pos[0].clone(), v.clone())?;
                    v
                }
            }
        }
        S::update => {
            if matches!(d.kind, DictKind::Counter) {
                if let Some(v) = args.pos.first() {
                    collections::count_into(&d.map, v, 1)?;
                }
                for (n, v) in args.kw.drain(..) {
                    let mut one = Dict::new();
                    one.insert(Val::Str(n.name()), v)?;
                    collections::count_into(&d.map, &Val::dict(one), 1)?;
                }
                return Ok(Some(Val::None));
            }
            if let Some(v) = args.pos.first() {
                // `d.update(d)` changes nothing but must not fail.
                let from = builtins::dict_from(v)?;
                let mut map = d.map.borrow_mut();
                for e in from.iter() {
                    map.insert(e.key.clone(), e.value.clone())?;
                }
            }
            for (n, v) in args.kw.drain(..) {
                d.map.borrow_mut().insert(Val::Str(n.name()), v)?;
            }
            Val::None
        }
        S::clear => {
            let gone = d.map.take();
            drop(gone);
            Val::None
        }
        S::copy => Val::dict_of(same_kind(&d.kind), d.map.borrow().copy()),
        S::move_to_end if matches!(d.kind, DictKind::Ordered) => {
            let last = args.take(S::last).or_else(|| args.pos.get(1).cloned()).map_or(Ok(true), |v| truthy(&v))?;
            if !d.map.borrow_mut().move_to_end(&args.pos[0], last)? {
                return key_error(&args.pos[0]);
            }
            Val::None
        }
        S::most_common if matches!(d.kind, DictKind::Counter) => {
            let items = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
            let mut all = collections::most_common(items)?;
            if let Some(n) = args.take(S::n).or_else(|| args.pos.first().cloned()).filter(|v| !v.is_none()) {
                all.truncate(index_of(&n)?.max(0) as usize);
            }
            Val::list(all.into_iter().map(|(k, v)| Val::tuple([k, v])).collect())
        }
        S::elements if matches!(d.kind, DictKind::Counter) => {
            let mut out = vec![];
            for e in d.map.borrow().iter() {
                for _ in 0..index_of(&e.value)? {
                    out.push(e.key.clone());
                }
            }
            Val::iter(It::Owned(out.into_iter()))
        }
        S::total if matches!(d.kind, DictKind::Counter) => {
            builtins::sum(It::Owned(d.map.borrow().values().cloned().collect::<Vec<_>>().into_iter()), Val::Int(0))?
        }
        S::subtract if matches!(d.kind, DictKind::Counter) => {
            if let Some(v) = args.pos.first() {
                collections::count_into(&d.map, v, -1)?;
            }
            Val::None
        }
        _ => return Ok(None),
    }))
}

/// The methods that sets and frozen sets share; the result is a plain `Set`.
fn combined(s: &Set, name: Sym, args: &Args) -> R<Option<Set>> {
    let mut out = s.copy()?;
    for v in &args.pos {
        match name {
            S::union => match v {
                Val::Set(o) => out.merge(&o.borrow())?,
                Val::FrozenSet(o) => out.merge(o)?,
                v => {
                    let mut it = iter(v)?;
                    while let Some(x) = it.next()? {
                        out.add(x)?;
                    }
                }
            },
            S::intersection => out = out.intersection(&builtins::set_from(v)?)?,
            S::difference => out = out.difference(&builtins::set_from(v)?)?,
            S::symmetric_difference => out = out.symmetric_difference(&builtins::set_from(v)?)?,
            _ => return Ok(None),
        }
    }
    Ok(matches!(name, S::union | S::intersection | S::difference | S::symmetric_difference | S::copy).then_some(out))
}

fn compared(s: &Set, name: Sym, args: &Args) -> R<Option<Val>> {
    if !matches!(name, S::issubset | S::issuperset | S::isdisjoint) {
        return Ok(None);
    }
    let o = builtins::set_from(&args.pos[0])?;
    Ok(Some(Val::Bool(match name {
        S::issubset => s.len() <= o.len() && s.is_subset(&o)?,
        S::issuperset => o.len() <= s.len() && o.is_subset(s)?,
        _ => s.is_disjoint(&o)?,
    })))
}

fn frozen(s: &Rc<Set>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    if name == S::copy {
        return Ok(Some(Val::FrozenSet(s.clone())));
    }
    if let Some(v) = compared(s, name, args)? {
        return Ok(Some(v));
    }
    Ok(combined(s, name, args)?.map(Val::frozenset))
}

fn set(s: &Rc<RefCell<Set>>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    match name {
        S::add => {
            need(args, 1, name)?;
            let v = std::mem::take(&mut args.pos[0]);
            s.borrow_mut().add(v)?;
            return Ok(Some(Val::None));
        }
        S::discard | S::remove => {
            need(args, 1, name)?;
            if !s.borrow_mut().remove(&args.pos[0])? && name == S::remove {
                return key_error(&args.pos[0]);
            }
        }
        S::pop => {
            let v = s.borrow_mut().pop();
            return match v {
                Some(v) => Ok(Some(v)),
                None => key_error(&Val::str("pop from an empty set")),
            };
        }
        S::clear => drop(s.take()),
        S::update => {
            for v in &args.pos {
                match v {
                    Val::Set(o) if !Rc::ptr_eq(o, s) => s.borrow_mut().merge(&o.borrow())?,
                    Val::Set(_) => {}
                    Val::FrozenSet(o) => s.borrow_mut().merge(o)?,
                    v => {
                        let mut it = iter(v)?;
                        while let Some(x) = it.next()? {
                            s.borrow_mut().add(x)?;
                        }
                    }
                }
            }
        }
        S::difference_update => {
            for v in &args.pos {
                let o = builtins::set_from(v)?;
                s.borrow_mut().difference_update(&o)?;
            }
        }
        S::intersection_update | S::symmetric_difference_update => {
            let plain = if name == S::intersection_update { S::intersection } else { S::symmetric_difference };
            let new = combined(&s.borrow(), plain, args)?;
            if let Some(n) = new {
                *s.borrow_mut() = n;
            }
        }
        _ => {
            if let Some(v) = compared(&s.borrow(), name, args)? {
                return Ok(Some(v));
            }
            return Ok(combined(&s.borrow(), name, args)?.map(Val::set));
        }
    }
    Ok(Some(Val::None))
}

fn bytearray(b: &Rc<RefCell<Vec<u8>>>, name: Sym, args: &mut Args) -> R<Option<Val>> {
    let byte = |v: &Val| match u8::try_from(index_of(v)?) {
        Ok(b) => Ok(b),
        Err(_) => raise(T::ValueError, "byte must be in range(0, 256)"),
    };
    match name {
        S::append => b.borrow_mut().push(byte(&args.pos[0])?),
        S::extend => {
            let Val::Bytes(more) = construct(T::Bytes, Args::from([args.pos[0].clone()]))? else { return Ok(None) };
            b.borrow_mut().extend_from_slice(&more);
        }
        S::insert => {
            let v = byte(&args.pos[1])?;
            let (i, n) = (index_of(&args.pos[0])?, b.borrow().len() as i64);
            b.borrow_mut().insert((if i < 0 { (i + n).max(0) } else { i.min(n) }) as usize, v);
        }
        S::pop => {
            let n = b.borrow().len() as i64;
            let i = args.pos.first().map_or(Ok(-1), index_of)?;
            let i = if i < 0 { i + n } else { i };
            if !(0..n).contains(&i) {
                return raise(
                    T::IndexError,
                    if n == 0 { "pop from empty bytearray" } else { "pop index out of range" },
                );
            }
            return Ok(Some(b.borrow_mut().remove(i as usize).into()));
        }
        S::clear => b.borrow_mut().clear(),
        S::reverse => b.borrow_mut().reverse(),
        S::copy => return Ok(Some(Val::ByteArray(Rc::new(b.borrow().clone().into())))),
        _ => return Ok(None),
    }
    Ok(Some(Val::None))
}

fn int(v: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
    Ok(Some(match name {
        S::bit_length => builtins::bit_length(v)?,
        S::bit_count => match v {
            Val::Big(b) => b.magnitude().count_ones().into(),
            v => index_of(v)?.unsigned_abs().count_ones().into(),
        },
        S::to_bytes => {
            let [length, order, signed] =
                std::mem::take(args).bind("to_bytes", ["length", "byteorder", "signed"], 0)?;
            let length = if matches!(length, Val::Unbound) { 1 } else { index_of(&length)?.max(0) as usize };
            let big_end = matches!(order, Val::Unbound) || eq_str(&order, "big")?;
            builtins::int_to_bytes(v, length, big_end, !matches!(signed, Val::Unbound) && truthy(&signed)?)?
        }
        S::conjugate => v.clone(),
        S::is_integer => Val::Bool(true),
        S::as_integer_ratio => Val::tuple([v.clone(), Val::Int(1)]),
        _ => return Ok(None),
    }))
}

fn float(f: f64, name: Sym) -> R<Option<Val>> {
    Ok(Some(match name {
        S::is_integer => Val::Bool(f.is_finite() && f.fract() == 0.0),
        S::as_integer_ratio => builtins::integer_ratio(f)?,
        S::conjugate => Val::Float(f),
        S::hex => Val::str(codecs::float_hex(f)),
        _ => return Ok(None),
    }))
}

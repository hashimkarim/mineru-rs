//! `a[i]`, slices, membership and unpacking.

use crate::*;
use std::rc::Rc;

/// The integer that a value stands for as an index.
pub fn index_of(v: &Val) -> R<i64> {
    match v {
        Val::Int(i) => Ok(*i),
        Val::Bool(b) => Ok(*b as i64),
        Val::Big(_) => raise(T::IndexError, "cannot fit 'int' into an index-sized integer"),
        Val::Obj(o) => match o.cls.find(S::__index__) {
            Some(f) => index_of(&call1(&f, v.clone())?),
            None if o.cls.payload.get() == Some(T::Int) => index_of(&v.plain()),
            None => raise(T::TypeError, format!("'{}' object cannot be interpreted as an integer", type_name(v))),
        },
        Val::Native(n) => match n.call_method(v, S::__index__, &mut Args::default())? {
            Some(v) => index_of(&v),
            None => raise(T::TypeError, format!("'{}' object cannot be interpreted as an integer", type_name(v))),
        },
        _ => raise(T::TypeError, format!("'{}' object cannot be interpreted as an integer", type_name(v))),
    }
}

#[inline]
fn place(i: i64, len: usize) -> Option<usize> {
    let i = if i < 0 { i + len as i64 } else { i };
    (0..len as i64).contains(&i).then_some(i as usize)
}

/// `v[i]` for a literal or computed integer.
#[inline]
pub fn at(v: &Val, i: i64) -> R {
    match v {
        Val::Tuple(t) => {
            if let Some(i) = place(i, t.len()) {
                return Ok(t[i].clone());
            }
        }
        Val::List(l) => {
            let l = l.borrow();
            if let Some(i) = place(i, l.len()) {
                return Ok(l[i].clone());
            }
        }
        _ => {}
    }
    at_other(v, i)
}

#[inline(never)]
fn at_other(v: &Val, i: i64) -> R {
    let missing = |what: &str| raise(T::IndexError, format!("{what} index out of range"));
    match v {
        Val::Tuple(_) => missing("tuple"),
        Val::List(_) => missing("list"),
        Val::Str(s) => match place(i, s.count()).and_then(|i| s.char_at(i)) {
            Some(c) => Ok(Val::Str(Str::from_char(c))),
            None => missing("string"),
        },
        Val::Bytes(b) => match place(i, b.len()) {
            Some(i) => Ok(b[i].into()),
            None => raise(T::IndexError, "index out of range"),
        },
        Val::ByteArray(b) => match place(i, b.borrow().len()) {
            Some(i) => Ok(b.borrow()[i].into()),
            None => raise(T::IndexError, "bytearray index out of range"),
        },
        Val::Range(r) => match place(i, range_len(r)) {
            Some(i) => Ok(Val::Int(r[0] + r[2] * i as i64)),
            None => missing("range object"),
        },
        v => getitem(v, &Val::Int(i)),
    }
}

/// `v[key]`
pub fn getitem(v: &Val, key: &Val) -> R {
    match v {
        Val::Dict(d) => {
            if let Some(x) = d.map.borrow().get(key)? {
                return Ok(x.clone());
            }
            match &d.kind {
                DictKind::Counter => Ok(Val::Int(0)),
                DictKind::Default(f) => {
                    let factory = f.borrow().clone();
                    if factory.is_none() {
                        return key_error(key);
                    }
                    let made = call0(&factory)?;
                    d.map.borrow_mut().insert(key.clone(), made.clone())?;
                    Ok(made)
                }
                _ => key_error(key),
            }
        }
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__getitem__) {
                return call(&f, Args::from([v.clone(), key.clone()]));
            }
            if o.cls.payload.get().is_some() {
                let base = v.plain();
                if let (Val::Dict(d), Some(f)) = (&base, o.cls.find(S::__missing__))
                    && !d.map.borrow().contains(key)?
                {
                    return call(&f, Args::from([v.clone(), key.clone()]));
                }
                return getitem(&base, key);
            }
            raise(T::TypeError, format!("'{}' object is not subscriptable", &*o.cls.name))
        }
        Val::Native(n) => n.getitem(key),
        Val::Class(c) => {
            if c.derives(T::Object) && c.on_enum() {
                return enums::by_name(c, key);
            }
            typing::subscript(v, key)
        }
        Val::Tuple(_) | Val::List(_) | Val::Str(_) | Val::Bytes(_) | Val::ByteArray(_) | Val::Range(_) => match key {
            Val::Slice(s) => slice(v, &s[0], &s[1], &s[2]),
            Val::Int(i) => at(v, *i),
            _ => {
                let i = index_of(key).or_else(|_| {
                    raise(
                        T::TypeError,
                        format!("{} indices must be integers or slices, not {}", type_name(v), type_name(key)),
                    )
                })?;
                at(v, i)
            }
        },
        _ => raise(T::TypeError, format!("'{}' object is not subscriptable", type_name(v))),
    }
}

/// `slice.indices(len)`
pub fn slice_bounds(from: &Val, to: &Val, step: &Val, len: usize) -> R<(i64, i64, i64)> {
    let len = len as i64;
    let step = if step.is_none() { 1 } else { index_of(step)? };
    if step == 0 {
        return raise(T::ValueError, "slice step cannot be zero");
    }
    let (low, high) = if step < 0 { (-1, len - 1) } else { (0, len) };
    let bound = |v: &Val, default: i64| -> R<i64> {
        if v.is_none() {
            return Ok(default);
        }
        let i = match v {
            Val::Big(b) => {
                if b.sign() == num_bigint::Sign::Minus {
                    i64::MIN
                } else {
                    i64::MAX
                }
            }
            v => index_of(v)?,
        };
        Ok(if i < 0 { i.saturating_add(len).max(low) } else { i.min(high) })
    };
    let start = bound(from, if step < 0 { high } else { low })?;
    let stop = bound(to, if step < 0 { low } else { high })?;
    Ok((start, stop, step))
}

fn picked<X: Clone>(items: &[X], (start, stop, step): (i64, i64, i64)) -> Vec<X> {
    if step == 1 {
        return if start < stop { items[start as usize..stop as usize].to_vec() } else { vec![] };
    }
    (0..range_len(&[start, stop, step])).map(|i| items[(start + step * i as i64) as usize].clone()).collect()
}

/// `v[from:to:step]`
pub fn slice(v: &Val, from: &Val, to: &Val, step: &Val) -> R {
    Ok(match v {
        Val::Str(s) => {
            let b = slice_bounds(from, to, step, s.count())?;
            if b.2 == 1 {
                Val::Str(s.sub(b.0 as usize, b.1.max(b.0) as usize))
            } else {
                let chars: Vec<char> = s.chars().collect();
                Val::str(picked(&chars, b).into_iter().collect::<String>())
            }
        }
        Val::List(l) => {
            let l = l.borrow();
            Val::list(picked(&l, slice_bounds(from, to, step, l.len())?))
        }
        Val::Tuple(t) => {
            let b = slice_bounds(from, to, step, t.len())?;
            if b == (0, t.len() as i64, 1) { v.clone() } else { Val::tuple(picked(t, b)) }
        }
        Val::Bytes(d) => {
            let b = slice_bounds(from, to, step, d.len())?;
            if b == (0, d.len() as i64, 1) { v.clone() } else { Val::bytes(picked(d, b)) }
        }
        Val::ByteArray(d) => {
            let d = d.borrow();
            Val::ByteArray(Rc::new(picked(&d, slice_bounds(from, to, step, d.len())?).into()))
        }
        Val::Range(r) => {
            let (a, b, s) = slice_bounds(from, to, step, range_len(r))?;
            Val::Range(Rc::new([r[0] + a * r[2], r[0] + b * r[2], r[2] * s]))
        }
        v => getitem(v, &Val::Slice(Rc::new([from.clone(), to.clone(), step.clone()])))?,
    })
}

/// `v[key] = value`
pub fn setitem(v: &Val, key: &Val, value: Val) -> R<()> {
    match v {
        Val::Dict(d) => {
            let old = d.map.borrow_mut().insert(key.clone(), value)?;
            drop(old);
            Ok(())
        }
        Val::List(l) => {
            if let Val::Slice(s) = key {
                let new = if value.is(v) { l.borrow().clone() } else { to_vec(&value)? };
                let mut l = l.borrow_mut();
                let b = slice_bounds(&s[0], &s[1], &s[2], l.len())?;
                return set_slice(&mut l, b, new);
            }
            let i = index_of(key).or_else(|_| {
                raise(T::TypeError, format!("list indices must be integers or slices, not {}", type_name(key)))
            })?;
            let len = l.borrow().len();
            match place(i, len) {
                Some(i) => {
                    let old = std::mem::replace(&mut l.borrow_mut()[i], value);
                    drop(old);
                    Ok(())
                }
                None => raise(T::IndexError, "list assignment index out of range"),
            }
        }
        Val::ByteArray(b) => {
            if let Val::Slice(s) = key {
                let Some(new) = buffer(&value).map(|b| b.into_owned()) else {
                    return raise(
                        T::TypeError,
                        "can assign only bytes, buffers, or iterables of ints in range(0, 256)",
                    );
                };
                let mut b = b.borrow_mut();
                let bounds = slice_bounds(&s[0], &s[1], &s[2], b.len())?;
                return set_slice(&mut b, bounds, new);
            }
            let byte = index_of(&value)?;
            let len = b.borrow().len();
            match (place(index_of(key)?, len), u8::try_from(byte)) {
                (Some(i), Ok(byte)) => {
                    b.borrow_mut()[i] = byte;
                    Ok(())
                }
                (None, _) => raise(T::IndexError, "bytearray index out of range"),
                _ => raise(T::ValueError, "byte must be in range(0, 256)"),
            }
        }
        Val::Native(n) => n.setitem(key, value),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__setitem__) {
                return call(&f, Args::from([v.clone(), key.clone(), value])).map(drop);
            }
            if o.cls.payload.get().is_some() {
                return setitem(&v.plain(), key, value);
            }
            raise(T::TypeError, format!("'{}' object does not support item assignment", &*o.cls.name))
        }
        _ => raise(T::TypeError, format!("'{}' object does not support item assignment", type_name(v))),
    }
}

fn set_slice<X: Clone>(items: &mut Vec<X>, (start, stop, step): (i64, i64, i64), new: Vec<X>) -> R<()> {
    if step == 1 {
        items.splice(start as usize..stop.max(start) as usize, new);
        return Ok(());
    }
    let n = range_len(&[start, stop, step]);
    if n != new.len() {
        return raise(
            T::ValueError,
            format!("attempt to assign sequence of size {} to extended slice of size {n}", new.len()),
        );
    }
    for (i, v) in new.into_iter().enumerate() {
        items[(start + step * i as i64) as usize] = v;
    }
    Ok(())
}

/// `del v[key]`
pub fn delitem(v: &Val, key: &Val) -> R<()> {
    fn from_list<X: Clone>(items: &mut Vec<X>, key: &Val) -> R<()> {
        if let Val::Slice(s) = key {
            let (start, stop, step) = slice_bounds(&s[0], &s[1], &s[2], items.len())?;
            if step == 1 {
                items.drain(start as usize..stop.max(start) as usize);
            } else {
                let mut gone: Vec<usize> =
                    (0..range_len(&[start, stop, step])).map(|i| (start + step * i as i64) as usize).collect();
                gone.sort_unstable();
                for i in gone.into_iter().rev() {
                    items.remove(i);
                }
            }
            return Ok(());
        }
        match place(index_of(key)?, items.len()) {
            Some(i) => {
                items.remove(i);
                Ok(())
            }
            None => raise(T::IndexError, "list assignment index out of range"),
        }
    }
    match v {
        Val::Dict(d) => match d.map.borrow_mut().remove(key)? {
            Some(_) => Ok(()),
            None => key_error(key),
        },
        Val::List(l) => from_list(&mut l.borrow_mut(), key),
        Val::ByteArray(b) => from_list(&mut b.borrow_mut(), key),
        Val::Native(n) => n.delitem(key),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__delitem__) {
                return call(&f, Args::from([v.clone(), key.clone()])).map(drop);
            }
            if o.cls.payload.get().is_some() {
                return delitem(&v.plain(), key);
            }
            raise(T::TypeError, format!("'{}' object doesn't support item deletion", &*o.cls.name))
        }
        _ => raise(T::TypeError, format!("'{}' object doesn't support item deletion", type_name(v))),
    }
}

/// `item in v`
pub fn contains(v: &Val, item: &Val) -> R<bool> {
    match v {
        Val::Dict(d) => d.map.borrow().contains(item),
        Val::Set(s) => match item {
            Val::Set(i) => s.borrow().contains(&Val::frozenset(i.borrow().clone())),
            _ => s.borrow().contains(item),
        },
        Val::FrozenSet(s) => s.contains(item),
        Val::Str(s) => match item.plain() {
            Val::Str(i) => Ok(s.contains(&*i)),
            _ => raise(T::TypeError, format!("'in <string>' requires string as left operand, not {}", type_name(item))),
        },
        Val::Tuple(t) => any_equal(t, item),
        Val::List(l) => {
            // The list may change while its items are compared.
            let mut i = 0;
            while let Some(v) = { l.borrow().get(i).cloned() } {
                if v.is(item) || eq(&v, item)? {
                    return Ok(true);
                }
                i += 1;
            }
            Ok(false)
        }
        Val::Bytes(_) | Val::ByteArray(_) => {
            let b = buffer(v).unwrap_or_default();
            match item {
                Val::Int(i) => Ok(u8::try_from(*i).is_ok_and(|i| b.contains(&i))),
                item => match buffer(item) {
                    Some(i) => Ok(strs::find_bytes(&b, &i, 0).is_some()),
                    None => raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(item))),
                },
            }
        }
        Val::Range(r) => match item {
            Val::Int(_) | Val::Bool(_) => {
                let i = index_of(item)?;
                let inside = if r[2] > 0 { r[0] <= i && i < r[1] } else { r[1] < i && i <= r[0] };
                Ok(inside && (i - r[0]) % r[2] == 0)
            }
            Val::Float(f) if f.fract() == 0.0 => contains(v, &Val::Int(*f as i64)),
            _ => Ok(false),
        },
        Val::Native(n) => n.contains(v, item),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__contains__) {
                return truthy(&call(&f, Args::from([v.clone(), item.clone()]))?);
            }
            if o.cls.find(S::__iter__).is_none() && o.cls.payload.get().is_some() {
                return contains(&v.plain(), item);
            }
            any_in_iter(v, item)
        }
        _ => any_in_iter(v, item),
    }
}

fn any_equal(items: &[Val], item: &Val) -> R<bool> {
    for v in items {
        if v.is(item) || eq(v, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

fn any_in_iter(v: &Val, item: &Val) -> R<bool> {
    let mut it = match iter(v) {
        Ok(it) => it,
        Err(_) => return raise(T::TypeError, format!("argument of type '{}' is not iterable", type_name(v))),
    };
    while let Some(v) = it.next()? {
        if v.is(item) || eq(&v, item)? {
            return Ok(true);
        }
    }
    Ok(false)
}

/// `v in ("a", "b")` for literal texts.
pub fn in_strs(v: &Val, all: &[&str]) -> bool {
    match v {
        Val::Str(s) => all.contains(&&**s),
        Val::Obj(_) => matches!(v.plain(), Val::Str(s) if all.contains(&&*s)),
        _ => false,
    }
}

/// `a, b = v`
pub fn unpack<const N: usize>(v: &Val) -> R<[Val; N]> {
    fn wrong<const N: usize>(n: usize) -> R<[Val; N]> {
        if n > N {
            raise(T::ValueError, format!("too many values to unpack (expected {N})"))
        } else {
            raise(T::ValueError, format!("not enough values to unpack (expected {N}, got {n})"))
        }
    }
    match v {
        Val::Tuple(t) => match <&[Val; N]>::try_from(&t[..]) {
            Ok(a) => Ok(a.clone()),
            Err(_) => wrong(t.len()),
        },
        Val::List(l) => match <&[Val; N]>::try_from(&l.borrow()[..]) {
            Ok(a) => Ok(a.clone()),
            Err(_) => wrong(l.borrow().len()),
        },
        v => {
            let mut it = match iter(v) {
                Ok(it) => it,
                Err(_) => return raise(T::TypeError, format!("cannot unpack non-iterable {} object", type_name(v))),
            };
            let mut out = Vec::with_capacity(N);
            while let Some(x) = it.next()? {
                out.push(x);
                if out.len() > N {
                    return wrong(out.len());
                }
            }
            let n = out.len();
            out.try_into().or_else(|_| wrong(n))
        }
    }
}

/// `a, *rest, b = v`: the values before, the list, and those after.
pub fn unpack_rest(v: &Val, before: usize, after: usize) -> R<Vec<Val>> {
    let mut all = to_vec(v)?;
    if all.len() < before + after {
        return raise(
            T::ValueError,
            format!("not enough values to unpack (expected at least {}, got {})", before + after, all.len()),
        );
    }
    let tail = all.split_off(all.len() - after);
    let middle = all.split_off(before);
    all.push(Val::list(middle));
    all.extend(tail);
    Ok(all)
}

/// `len(v)`
#[inline]
pub fn len(v: &Val) -> R<i64> {
    Ok(match v {
        Val::List(l) => l.borrow().len(),
        Val::Tuple(t) => t.len(),
        Val::Str(s) => s.count(),
        Val::Dict(d) => d.map.borrow().len(),
        Val::Set(s) => s.borrow().len(),
        _ => return len_other(v),
    } as i64)
}

fn len_other(v: &Val) -> R<i64> {
    Ok(match v {
        Val::FrozenSet(s) => s.len(),
        Val::Bytes(b) => b.len(),
        Val::ByteArray(b) => b.borrow().len(),
        Val::Range(r) => range_len(r),
        Val::Native(n) => match n.len() {
            Some(n) => n?,
            None => return raise(T::TypeError, format!("object of type '{}' has no len()", type_name(v))),
        },
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__len__) {
                return index_of(&call1(&f, v.clone())?);
            }
            if o.cls.payload.get().is_some() {
                return len(&v.plain());
            }
            return raise(T::TypeError, format!("object of type '{}' has no len()", type_name(v)));
        }
        Val::Class(c) if c.on_enum() => enums::members(c).len(),
        _ => return raise(T::TypeError, format!("object of type '{}' has no len()", type_name(v))),
    } as i64)
}

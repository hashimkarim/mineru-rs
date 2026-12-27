//! `copy`

use crate::*;
use std::collections::HashMap;

/// `copy.copy(v)`
pub fn shallow(v: &Val) -> R {
    Ok(match v {
        Val::List(l) => Val::list(l.borrow().clone()),
        Val::Dict(d) => Val::dict_of(methods::same_kind(&d.kind), d.map.borrow().copy()),
        Val::Set(s) => Val::set(s.borrow().copy()?),
        Val::ByteArray(b) => Val::ByteArray(std::rc::Rc::new(b.borrow().clone().into())),
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__copy__) {
                return call1(&f, v.clone());
            }
            if o.cls.on_enum() {
                return Ok(v.clone());
            }
            let new = blank(&o.cls, shallow(&o.base.borrow())?);
            *new.slots.borrow_mut() = o.slots.borrow().clone();
            Val::Obj(new)
        }
        Val::Native(n) => match n.call_method(v, S::__copy__, &mut Args::default())? {
            Some(v) => v,
            None => match n.call_method(v, S::copy, &mut Args::default())? {
                Some(v) => v,
                None => v.clone(),
            },
        },
        v => v.clone(),
    })
}

pub fn deep(v: &Val) -> R {
    deep_in(v, &mut HashMap::new())
}

/// Objects that are met twice stay one object in the copy.
fn deep_in(v: &Val, seen: &mut HashMap<usize, (Val, Val)>) -> R {
    match v {
        Val::List(_)
        | Val::Dict(_)
        | Val::Set(_)
        | Val::Tuple(_)
        | Val::Obj(_)
        | Val::ByteArray(_)
        | Val::Native(_) => {}
        v => return Ok(v.clone()),
    }
    let key = v.address().unwrap_or(0);
    if let Some((_, made)) = seen.get(&key) {
        return Ok(made.clone());
    }
    let keep = |made: &Val, seen: &mut HashMap<usize, (Val, Val)>| {
        seen.insert(key, (v.clone(), made.clone()));
    };
    Ok(match v {
        Val::List(l) => {
            let items = l.borrow().clone();
            let new = std::rc::Rc::new(std::cell::RefCell::new(Vec::with_capacity(items.len())));
            keep(&Val::List(new.clone()), seen);
            for x in &items {
                let x = deep_in(x, seen)?;
                new.borrow_mut().push(x);
            }
            Val::List(new)
        }
        Val::Dict(d) => {
            let items: Vec<_> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
            let new = Val::dict_of(methods::same_kind(&d.kind), Dict::with_capacity(items.len()));
            keep(&new, seen);
            for (k, x) in items {
                let (k, x) = (deep_in(&k, seen)?, deep_in(&x, seen)?);
                if let Val::Dict(n) = &new {
                    n.map.borrow_mut().insert(k, x)?;
                }
            }
            new
        }
        Val::Set(s) => {
            let items: Vec<Val> = s.borrow().iter().cloned().collect();
            let made = Val::set(Set::from_vals(items.iter().map(|x| deep_in(x, seen)).collect::<R<Vec<_>>>()?)?);
            keep(&made, seen);
            made
        }
        Val::Tuple(t) => {
            let new = t.iter().map(|x| deep_in(x, seen)).collect::<R<Vec<_>>>()?;
            let same = new.iter().zip(t.iter()).all(|(a, b)| a.is(b));
            let made = if same { v.clone() } else { Val::tuple(new) };
            keep(&made, seen);
            made
        }
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__deepcopy__) {
                let made = call(&f, Args::from([v.clone(), Val::dict(Dict::new())]))?;
                keep(&made, seen);
                return Ok(made);
            }
            if o.cls.on_enum() {
                return Ok(v.clone());
            }
            let base = o.base.borrow().clone();
            let new = blank(&o.cls, deep_in(&base, seen)?);
            keep(&Val::Obj(new.clone()), seen);
            let slots = o.slots.borrow().clone();
            let copied = slots.iter().map(|x| deep_in(x, seen)).collect::<R<Vec<_>>>()?;
            *new.slots.borrow_mut() = copied;
            Val::Obj(new)
        }
        Val::Native(n) => {
            let made = match n.call_method(v, S::__deepcopy__, &mut Args::from([Val::dict(Dict::new())]))? {
                Some(v) => v,
                None if v.as_native::<collections::Deque>().is_some() => {
                    let items = to_vec(v)?.iter().map(|x| deep_in(x, seen)).collect::<R<Vec<_>>>()?;
                    collections::deque(Args::from([Val::list(items), attr(v, S::maxlen)?]))?
                }
                None => v.clone(),
            };
            keep(&made, seen);
            made
        }
        Val::ByteArray(_) => shallow(v)?,
        v => v.clone(),
    })
}

pub fn copy(args: Args) -> R {
    shallow(&args.pos[0])
}

pub fn deepcopy(args: Args) -> R {
    deep(&args.pos[0])
}

native_module!("copy"; copy, deepcopy);

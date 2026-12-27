//! `a.name` and `a.name(...)`.

use crate::*;
use std::rc::Rc;

/// What an attribute found on the class becomes for an instance.
fn bind(found: Val, this: &Val, class: &Rc<Class>) -> R {
    match &found {
        Val::Func(f) if !f.is_builtin() => Ok(Val::Method(Rc::new((this.clone(), found)))),
        Val::Native(_) => functools::bind(&found, Some(this), class),
        Val::Obj(o) if o.cls.find(S::__get__).is_some() => {
            call_method(&found, S::__get__, Args::from([this.clone(), Val::Class(class.clone())]))
        }
        _ => Ok(found),
    }
}

/// `v.name`, or `None` if there is no such attribute.
pub fn lookup(v: &Val, name: Sym) -> R<Option<Val>> {
    match v {
        Val::Obj(o) => {
            if let Some(v) = o.get(name) {
                return Ok(Some(v));
            }
            if let Some(found) = o.cls.find(name) {
                return bind(found, v, &o.cls).map(Some);
            }
            if name == S::__class__ {
                return Ok(Some(Val::Class(o.cls.clone())));
            }
            if name == S::__dict__ {
                let mut d = Dict::new();
                for (n, v) in o.items() {
                    d.insert(Val::Str(n.name()), v)?;
                }
                return Ok(Some(Val::dict(d)));
            }
            if o.cls.derives(T::BaseException) {
                if name == S::args {
                    return Ok(Some(o.base.borrow().clone()));
                }
                if name == S::__cause__
                    || name == S::__context__
                    || name == S::__traceback__
                    || name == S::errno
                    || name == S::strerror
                    || name == S::filename
                {
                    return Ok(Some(Val::None));
                }
                if name == S::with_traceback {
                    let this = v.clone();
                    return Ok(Some(Func::raw("with_traceback", move |_| Ok(this.clone()))));
                }
            }
            if o.cls.custom_getattr.get()
                && let Some(f) = o.cls.find(S::__getattr__)
            {
                return call(&f, Args::from([v.clone(), Val::Str(name.name())])).map(Some);
            }
            if name == S::__init__
                || name == S::__setattr__
                || name == S::__eq__
                || name == S::__hash__
                || name == S::__repr__
                || name == S::__str__
            {
                return Ok(Some(functools::default_method(v, name)));
            }
            if name == S::__getitem__ && o.cls.payload.get() == Some(T::Dict) {
                let this = v.clone();
                return Ok(Some(Func::raw("__getitem__", move |a| getitem(&this, &a.pos[0]))));
            }
            if o.cls.payload.get().is_some() {
                return lookup(&o.base.borrow().clone(), name);
            }
            Ok(None)
        }
        Val::Native(n) => match n.getattr(v, name)? {
            Some(v) => Ok(Some(v)),
            None if name == S::__class__ => Ok(Some(Val::Class(n.class()))),
            None => match n.class().find(name) {
                Some(found) => bind(found, v, &n.class()).map(Some),
                None => Ok(methods::has_native(v, name).then(|| methods::bound(v, name))),
            },
        },
        Val::Class(c) => class_attr(c, name),
        Val::Module(m) => {
            if let Some(v) = m.attrs.borrow().get(&name) {
                return Ok(Some(v.clone()));
            }
            Ok((m.lookup)(name))
        }
        Val::Func(f) => {
            if let Some(v) = f.attrs.borrow().get(&name) {
                return Ok(Some(v.clone()));
            }
            Ok(if name == S::__doc__ {
                Some(Val::None)
            } else if name == S::__name__ {
                Some(Val::str(f.def.name))
            } else if name == S::__qualname__ {
                Some(Val::str(f.def.qualname))
            } else if name == S::__module__ {
                Some(Val::str(f.def.module))
            } else if name == S::__defaults__ {
                Some(Val::tuple(f.defaults.iter().filter(|v| !matches!(v, Val::Unbound)).cloned().collect::<Vec<_>>()))
            } else {
                None
            })
        }
        Val::Method(m) => {
            if name == S::__self__ {
                return Ok(Some(m.0.clone()));
            }
            if name == S::__func__ {
                return Ok(Some(m.1.clone()));
            }
            lookup(&m.1, name)
        }
        Val::Slice(s) => Ok(match name {
            S::start => Some(s[0].clone()),
            S::stop => Some(s[1].clone()),
            S::step => Some(s[2].clone()),
            _ => None,
        }),
        Val::Range(r) => Ok(match name {
            S::start => Some(Val::Int(r[0])),
            S::stop => Some(Val::Int(r[1])),
            S::step => Some(Val::Int(r[2])),
            _ => None,
        }),
        Val::Int(_) | Val::Bool(_) | Val::Big(_) if name == S::real || name == S::numerator => Ok(Some(v.clone())),
        Val::Int(_) | Val::Bool(_) | Val::Big(_) if name == S::denominator => Ok(Some(Val::Int(1))),
        Val::Dict(d) if name == S::default_factory => Ok(match &d.kind {
            DictKind::Default(f) => Some(f.borrow().clone()),
            _ => None,
        }),
        v if name == S::__class__ => Ok(Some(Val::Class(class_of(v)))),
        _ if name == S::__doc__ => Ok(Some(Val::None)),
        v => Ok(methods::has(v, name).then(|| methods::bound(v, name))),
    }
}

fn class_attr(c: &Rc<Class>, name: Sym) -> R<Option<Val>> {
    if let Some(found) = c.find(name) {
        return match &found {
            Val::Native(_) => functools::bind(&found, None, c).map(Some),
            _ => Ok(Some(found)),
        };
    }
    Ok(Some(match name {
        S::__name__ => Val::Str(c.name.clone()),
        S::__qualname__ => Val::Str(c.qualname.clone()),
        S::__module__ => Val::Str(c.module.clone()),
        S::__doc__ => Val::None,
        S::__mro__ => {
            let own = std::iter::once(c.clone()).chain(c.mro.iter().cloned());
            Val::tuple(own.map(Val::Class).collect::<Vec<_>>())
        }
        S::__bases__ => Val::tuple(c.bases.iter().cloned().map(Val::Class).collect::<Vec<_>>()),
        S::__class__ => tval(T::Type),
        S::__subclasses__ => return Ok(None),
        S::__dict__ => {
            let mut d = Dict::new();
            for n in c.order.borrow().iter() {
                if let Some(v) = c.own(*n) {
                    d.insert(Val::Str(n.name()), v)?;
                }
            }
            Val::dict(d)
        }
        S::__annotations__ => {
            let mut d = Dict::new();
            for a in c.annotations.borrow().iter() {
                d.insert(Val::Str(a.name.name()), Val::str(a.text))?;
            }
            Val::dict(d)
        }
        S::__dataclass_fields__ => return dataclass::fields_dict(c),
        S::__members__ if c.on_enum() => enums::members_dict(c)?,
        S::register if c.payload.get().is_none() => typing::register(c),
        _ => match methods::of_class(c, name) {
            Some(v) => v,
            None => return Ok(None),
        },
    }))
}

#[cold]
fn no_attribute<V>(v: &Val, name: Sym) -> R<V> {
    let name = name.name();
    raise(
        T::AttributeError,
        match v {
            // The metaclass of pydantic's models only says the name.
            Val::Class(c) if c.mro.iter().any(|b| &*b.module == "pydantic.main") => name.to_string(),
            Val::Class(c) => format!("type object '{}' has no attribute '{}'", &*c.name, &*name),
            Val::Module(m) => format!("module '{}' has no attribute '{}'", &*m.name, &*name),
            v => format!("'{}' object has no attribute '{}'", type_name(v), &*name),
        },
    )
}

/// `v.name`
#[inline]
pub fn attr(v: &Val, name: Sym) -> R {
    if name == S::__doc__ {
        return Ok(lookup(v, name)?.unwrap_or(Val::None));
    }
    if let Val::Obj(o) = v
        && let Some(v) = o.get(name)
    {
        return Ok(v);
    }
    match lookup(v, name)? {
        Some(v) => Ok(v),
        None => no_attribute(v, name),
    }
}

/// `getattr(v, name, default)`
pub fn attr_or(v: &Val, name: Sym, default: Val) -> R {
    match lookup(v, name) {
        Ok(Some(v)) => Ok(v),
        Ok(None) => Ok(default),
        Err(e) if e.is(T::AttributeError) => Ok(default),
        Err(e) => Err(e),
    }
}

/// `hasattr(v, name)`
pub fn has_attr(v: &Val, name: Sym) -> R<bool> {
    match lookup(v, name) {
        Ok(v) => Ok(v.is_some()),
        Err(e) if e.is(T::AttributeError) => Ok(false),
        Err(e) => Err(e),
    }
}

/// `v.name = value`
pub fn set_attr(v: &Val, name: Sym, value: Val) -> R<()> {
    if name == S::__doc__ {
        return Ok(());
    }
    match v {
        Val::Obj(o) => {
            if o.cls.custom_setattr.get()
                && let Some(f) = o.cls.find(S::__setattr__)
            {
                return call(&f, Args::from([v.clone(), Val::Str(name.name()), value])).map(drop);
            }
            if let Some(f) = &*o.cls.fields.borrow()
                && f.frozen
            {
                return raise(T::FrozenInstanceError, format!("cannot assign to field '{}'", &*name.name()));
            }
            set_attr_plain(v, name, value)
        }
        _ => set_attr_plain(v, name, value),
    }
}

/// `object.__setattr__(v, name, value)`
pub fn set_attr_plain(v: &Val, name: Sym, value: Val) -> R<()> {
    match v {
        Val::Obj(o) => {
            if o.cls.slot(name).is_none()
                && let Some(found) = o.cls.find(name)
            {
                if let Some(p) = found.as_native::<functools::Property>() {
                    return p.set(v, name, value);
                }
                if let Val::Obj(d) = &found
                    && d.cls.find(S::__set__).is_some()
                {
                    return call_method(&found, S::__set__, Args::from([v.clone(), value])).map(drop);
                }
            }
            if name == S::args && o.cls.derives(T::BaseException) {
                *o.base.borrow_mut() = value;
                return Ok(());
            }
            o.set(name, value);
            Ok(())
        }
        Val::Class(c) => {
            c.set(name, value);
            Ok(())
        }
        Val::Module(m) => {
            m.attrs.borrow_mut().insert(name, value);
            Ok(())
        }
        Val::Func(f) => {
            f.attrs.borrow_mut().insert(name, value);
            Ok(())
        }
        Val::Native(n) => {
            if n.setattr(name, value)? {
                return Ok(());
            }
            no_attribute(v, name)
        }
        Val::Dict(d) if name == S::default_factory => match &d.kind {
            DictKind::Default(f) => {
                *f.borrow_mut() = value;
                Ok(())
            }
            _ => no_attribute(v, name),
        },
        _ => no_attribute(v, name),
    }
}

/// `del v.name`
pub fn del_attr(v: &Val, name: Sym) -> R<()> {
    match v {
        Val::Obj(o) => {
            if let Some(f) = o.cls.find(S::__delattr__) {
                return call(&f, Args::from([v.clone(), Val::Str(name.name())])).map(drop);
            }
            if o.get(name).is_none() {
                return no_attribute(v, name);
            }
            o.set(name, Val::Unbound);
            Ok(())
        }
        Val::Module(m) => match m.attrs.borrow_mut().remove(&name) {
            Some(_) => Ok(()),
            None => no_attribute(v, name),
        },
        _ => no_attribute(v, name),
    }
}

/// `v.name(...)`
pub fn call_method(v: &Val, name: Sym, mut args: Args) -> R {
    match v {
        Val::Obj(o) => {
            if let Some(f) = o.get(name) {
                return call(&f, args);
            }
            if let Some(found) = o.cls.find(name) {
                if let Val::Func(f) = &found
                    && !f.is_builtin()
                {
                    args.pos.insert(0, v.clone());
                    return f.call(args);
                }
                return call(&bind(found, v, &o.cls)?, args);
            }
            if o.cls.payload.get().is_some() && !o.cls.custom_getattr.get() {
                let base = o.base.borrow().clone();
                if let Some(r) = methods::call(&base, name, &mut args)? {
                    return Ok(r);
                }
            }
        }
        Val::Native(n) => {
            if let Some(r) = n.call_method(v, name, &mut args)? {
                return Ok(r);
            }
            if let Some(found) = n.class().find(name) {
                return call(&bind(found, v, &n.class())?, args);
            }
        }
        Val::Class(_) | Val::Module(_) | Val::Func(_) | Val::Method(_) => {}
        v => {
            if let Some(r) = methods::call(v, name, &mut args)? {
                return Ok(r);
            }
        }
    }
    match lookup(v, name)? {
        Some(f) => call(&f, args),
        None => no_attribute(v, name),
    }
}

/// `super().name`: looks after a class in the order of the instance's class.
pub fn super_lookup(class: &Val, this: &Val, name: Sym) -> R<Option<Val>> {
    let Val::Class(from) = class else { return raise(T::TypeError, "super() argument 1 must be a type") };
    let own = match this {
        Val::Class(c) => c.clone(),
        v => class_of(v),
    };
    let order = std::iter::once(own.clone()).chain(own.mro.iter().cloned());
    for c in order.skip_while(|c| !Rc::ptr_eq(c, from)).skip(1) {
        if let Some(found) = c.own(name) {
            return match this {
                Val::Class(_) => match &found {
                    Val::Native(_) => functools::bind(&found, None, &own).map(Some),
                    _ => Ok(Some(found)),
                },
                _ => bind(found, this, &own).map(Some),
            };
        }
        if c.fields.borrow().is_some() && name == S::__init__ {
            let this = this.clone();
            return Ok(Some(Func::raw("__init__", move |args| dataclass::init_as(&this, &c, args).map(Into::into))));
        }
    }
    Ok(None)
}

/// `super().name(...)`
pub fn super_call(class: &Val, this: &Val, name: Sym, mut args: Args) -> R {
    if let Some(f) = super_lookup(class, this, name)? {
        if name == S::__new__ {
            return call(&unwrap_static(&f), args);
        }
        return call(&f, args);
    }
    match name {
        S::__init__ => base_init(this, args).map(Into::into),
        S::__new__ => {
            let class = args.pos.remove(0);
            new_object(&class, args)
        }
        S::__init_subclass__ | S::__set_name__ => Ok(Val::None),
        S::__setattr__ => {
            let [n, v] = args.bind("__setattr__", ["name", "value"], 2)?;
            set_attr_plain(this, Sym::new(&*str(&n)?), v).map(Into::into)
        }
        S::__getattribute__ | S::__getattr__ => attr(this, Sym::new(&*str(&args.pos[0])?)),
        S::__eq__ => Ok(Val::Bool(this.is(&args.pos[0]))),
        S::__hash__ => hash_of(&Val::Int(this.address().unwrap_or(0) as i64 >> 4)).map(Val::Int),
        S::__repr__ | S::__str__ => Ok(Val::str(builtins::default_repr(this))),
        S::__enter__ => Ok(this.clone()),
        S::__exit__ => Ok(Val::Bool(false)),
        S::__delattr__ => {
            if let Val::Obj(o) = this {
                o.set(Sym::new(&*str(&args.pos[0])?), Val::Unbound);
            }
            Ok(Val::None)
        }
        _ => match methods::call(&this.plain(), name, &mut args)? {
            Some(v) => Ok(v),
            None => raise(T::AttributeError, format!("'super' object has no attribute '{}'", &*name.name())),
        },
    }
}

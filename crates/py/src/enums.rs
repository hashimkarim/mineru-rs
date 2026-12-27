//! `enum`

use crate::*;
use std::rc::Rc;

thread_local! {
    static CLASSES: [Rc<Class>; 3] = {
        let base = Class::native("Enum", "enum", vec![]);
        base.is_enum.set(true);
        base.on_subclass.set(Some(prepare));
        base.make.set(Some(find));
        let make = |name: &str, t: T| {
            let c = Class::native(name, "enum", vec![cls(t), base.clone()]);
            c.is_enum.set(true);
            c.make.set(Some(find));
            c.set(S::__str__, Func::method("__str__", |a| Ok(Val::Str(str(&a.pos[0].plain())?))));
            c
        };
        let (int, text) = (make("IntEnum", T::Int), make("StrEnum", T::Str));
        [base, int, text]
    };
}

#[allow(non_snake_case)]
pub fn Enum() -> Val {
    CLASSES.with(|c| Val::Class(c[0].clone()))
}

#[allow(non_snake_case)]
pub fn IntEnum() -> Val {
    CLASSES.with(|c| Val::Class(c[1].clone()))
}

#[allow(non_snake_case)]
pub fn StrEnum() -> Val {
    CLASSES.with(|c| Val::Class(c[2].clone()))
}

struct Auto;
functools::simple_native!(Auto, thread_class!("auto", "enum"));

pub fn auto(_: Args) -> R {
    Ok(Val::native(Auto))
}

pub fn unique(args: Args) -> R {
    Ok(args.pos[0].clone())
}

fn is_member(name: Sym, v: &Val) -> bool {
    let n = name.name();
    if n.starts_with("__") && n.ends_with("__") || n.starts_with('_') && n.ends_with('_') {
        return false;
    }
    match v {
        Val::Func(_) => false,
        Val::Native(_) => v.as_native::<Auto>().is_some(),
        Val::Obj(o) => o.cls.find(S::__get__).is_none(),
        _ => true,
    }
}

/// Turns the plain values of a class body into members.
fn prepare(class: &Rc<Class>, ns: &mut Namespace) -> R<()> {
    let (mut by_value, mut all): (Vec<(Val, Val)>, Vec<Val>) = Default::default();
    for (name, value) in ns.attrs.iter_mut() {
        if !is_member(*name, value) {
            continue;
        }
        if value.as_native::<Auto>().is_some() {
            *value = match class.payload.get() {
                Some(T::Str) => Val::str(name.name().to_lowercase()),
                _ => match by_value.last() {
                    Some((v, _)) => add(v, 1)?,
                    None => Val::Int(1),
                },
            };
        }
        let mut same = None;
        for (v, m) in &by_value {
            if eq(v, &*value)? {
                same = Some(m.clone());
            }
        }
        if let Some(m) = same {
            *value = m;
            continue;
        }
        let args = match &*value {
            Val::Tuple(t) => Args::from(t.to_vec()),
            v => Args::from([v.clone()]),
        };
        let base = match class.payload.get() {
            Some(t) => construct(t, args.clone())?,
            None => Val::None,
        };
        let o = blank(class, base);
        o.set(S::_value_, value.clone());
        o.set(S::_name_, Val::Str(name.name()));
        o.set(S::value, value.clone());
        o.set(S::name, Val::Str(name.name()));
        let member = Val::Obj(o);
        by_value.push((value.clone(), member.clone()));
        all.push(member.clone());
        *value = member;
    }
    // An `__init__` in the body takes the value apart.
    if let Some(init) = ns.get(S::__init__) {
        for (v, m) in &by_value {
            let mut args = match v {
                Val::Tuple(t) => Args::from(t.to_vec()),
                v => Args::from([v.clone()]),
            };
            args.pos.insert(0, m.clone());
            call(&init, args)?;
        }
        ns.remove(S::__init__);
    }
    *class.extra.borrow_mut() = Val::list(all);
    Ok(())
}

pub fn members(c: &Class) -> Vec<Val> {
    match &*c.extra.borrow() {
        Val::List(l) => l.borrow().clone(),
        _ => vec![],
    }
}

pub fn members_dict(c: &Class) -> R {
    let mut d = Dict::new();
    for n in c.order.borrow().iter() {
        if let Some(v @ Val::Obj(_)) = c.own(*n) {
            d.insert(Val::Str(n.name()), v)?;
        }
    }
    Ok(Val::dict(d))
}

/// `C["NAME"]`
pub fn by_name(c: &Class, name: &Val) -> R {
    for m in members(c) {
        if eq(&attr(&m, S::_name_)?, name)? {
            return Ok(m);
        }
    }
    if let Val::Str(s) = name
        && let Some(v @ Val::Obj(_)) = c.own(Sym::new(s))
    {
        return Ok(v);
    }
    key_error(name)
}

/// `C(value)`
fn find(class: &Rc<Class>, args: Args) -> R {
    let value = args.pos.first().cloned().unwrap_or(Val::None);
    for m in members(class) {
        if m.is(&value) || eq(&attr(&m, S::_value_)?, &value)? {
            return Ok(m);
        }
    }
    if class.find(S::_missing_).is_some() {
        let v = call_method(&Val::Class(class.clone()), S::_missing_, Args::from([value.clone()]))?;
        if !v.is_none() {
            return Ok(v);
        }
    }
    raise(T::ValueError, format!("{} is not a valid {}", &*repr(&value)?, &*class.qualname))
}

/// `str(member)` and `repr(member)`
pub fn shown(o: &Obj, full: bool) -> R<String> {
    let (name, value) = (o.get(S::_name_).unwrap_or_default(), o.get(S::_value_).unwrap_or_default());
    let name = str(&name)?;
    Ok(if full {
        format!("<{}.{}: {}>", &*o.cls.name, &*name, &*repr(&value)?)
    } else {
        format!("{}.{}", &*o.cls.name, &*name)
    })
}

native_module!("enum"; auto, unique; Enum = Enum(), IntEnum = IntEnum(), StrEnum = StrEnum());

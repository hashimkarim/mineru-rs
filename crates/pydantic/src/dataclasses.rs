//! `pydantic.dataclasses`: dataclasses whose arguments are validated.

use crate::errors::{Bad, Loc, V, bad, bad_with, exception};
use crate::fields::FieldInfo;
use crate::model::{Config, Field, Info};
use crate::validate::{State, Values, entries, fields};
use py::*;
use std::rc::Rc;

pub fn dataclass(mut args: Args) -> R {
    if let Some(c) = args.pos.first() {
        return decorate(c.clone(), Args::default());
    }
    args.pos.clear();
    Ok(Func::raw("dataclass", move |a| decorate(a.pos[0].clone(), args.clone())))
}

fn decorate(class: Val, mut options: Args) -> R {
    let Val::Class(c) = &class else { return raise(T::TypeError, "dataclass() should be called on a class") };
    let config = options.take(S::config).filter(|v| !v.is_none());
    let config = config.map_or(Ok(Config::default()), |c| Config::read(&c))?;
    // What `Field(...)` says stays here; the dataclass sees the default.
    let mut assigned = vec![];
    for a in c.annotations.borrow().clone() {
        let Some(v) = c.own(a.name) else { continue };
        let Some(f) = v.as_native::<FieldInfo>() else { continue };
        assigned.push((a.name, v.clone()));
        match (&f.default, &f.factory) {
            (Val::Unbound, Val::Unbound) => c.unset(a.name),
            (Val::Unbound, factory) => {
                c.set(a.name, dataclass::field(Args::default().with(S::default_factory, factory.clone()))?);
            }
            (default, _) => c.set(a.name, default.clone()),
        }
    }
    let class = call1(&dataclass::dataclass(options)?, class.clone())?;
    let all = c.fields.borrow().clone();
    let mut known = vec![];
    for f in all.iter().flat_map(|f| f.all.iter()).filter(|f| f.init) {
        let inherited = c.mro.iter().filter_map(|b| Info::of_dataclass(b)).find_map(|i| i.find(f.name).cloned());
        let own = c.annotations.borrow().iter().any(|a| a.name == f.name);
        if let Some(g) = inherited.filter(|_| !own) {
            known.push(g);
            continue;
        }
        let value = match assigned.iter().find(|(n, _)| *n == f.name) {
            Some((_, v)) => Some(v.clone()),
            None => match (&f.default, &f.factory) {
                (Val::Unbound, Val::Unbound) => None,
                (Val::Unbound, factory) => {
                    Some(Val::native(FieldInfo { factory: factory.clone(), ..Default::default() }))
                }
                (default, _) => Some(default.clone()),
            },
        };
        known.push(Field::new(&f.annotation, value, c));
    }
    *c.extra.borrow_mut() = Val::native(Info::for_dataclass(config, known, c));
    if c.own(S::__init__).is_none() {
        c.make.set(Some(make));
    }
    Ok(class)
}

/// What an error shows as the input of a call.
struct ArgsKwargs(Args);

impl Native for ArgsKwargs {
    fn class(&self) -> Rc<Class> {
        thread_class!("ArgsKwargs", "pydantic_core._pydantic_core")
    }
    fn repr(&self) -> R<String> {
        let pos = repr(&Val::tuple(self.0.pos.to_vec()))?;
        if self.0.kw.is_empty() {
            return Ok(format!("ArgsKwargs({})", &*pos));
        }
        let mut d = Dict::new();
        for (n, v) in &self.0.kw {
            d.insert(Val::Str(n.name()), v.clone())?;
        }
        Ok(format!("ArgsKwargs({}, {})", &*pos, &*repr(&Val::dict(d))?))
    }
}

fn make(class: &Rc<Class>, args: Args) -> R {
    let Some(info) = Info::of_dataclass(class) else { return raise(T::TypeError, "a dataclass is needed") };
    construct(class, &info, args).map_err(|b| exception(b, &class.name, info.config.hide_input))
}

fn construct(class: &Rc<Class>, info: &Info, args: Args) -> V {
    let input = Val::native(ArgsKwargs(args.clone()));
    let positional = args.pos.len();
    let mut lines = vec![];
    let mut given = vec![];
    for (i, v) in args.pos.into_iter().enumerate() {
        match info.fields.get(i) {
            Some(f) => given.push((Val::Str(f.text.clone()), v)),
            None => lines.push(bad("unexpected_positional_argument", false, &v).within(Loc::Index(i as i64))),
        }
    }
    let count = given.len();
    for (n, v) in args.kw {
        if info.fields[..count].iter().any(|f| f.name == n) {
            lines.push(bad("multiple_argument_values", false, &v).within(Loc::Name(n.name())));
        } else {
            given.push((Val::Str(n.name()), v));
        }
    }
    let r = fields(info, &given, positional, &input, false, &mut State::new(None, false));
    if lines.is_empty() {
        return finish(class, r?);
    }
    let mut all = match r {
        Err(Bad::Lines(l)) => l,
        Err(e) => return Err(e),
        Ok(_) => vec![],
    };
    for b in lines {
        if let Bad::Lines(l) = b {
            all.extend(l);
        }
    }
    Err(Bad::Lines(all))
}

fn finish(class: &Rc<Class>, values: Values) -> V {
    let o = blank(class, Val::None);
    for (n, v) in values.fields {
        o.set(n, v);
    }
    let v = Val::Obj(o);
    if let Some(f) = class.find(S::__post_init__) {
        call1(&f, v.clone())?;
    }
    Ok(v)
}

pub fn validate(class: &Rc<Class>, v: &Val, json: bool, st: &mut State) -> V {
    if matches!(v, Val::Obj(o) if o.cls.is_subclass(class)) {
        return Ok(v.clone());
    }
    let Some(info) = Info::of_dataclass(class) else {
        return Err(exc(T::NotImplementedError, format!("pydantic: the dataclass {} as a type", &*class.name)).into());
    };
    let Some(given) = entries(v, true)? else {
        let message = if json {
            "Input should be an object".into()
        } else {
            format!("Input should be a dictionary or an instance of {}", &*class.name)
        };
        return Err(bad_with("dataclass_type", message, vec![("class_name", Val::Str(class.name.clone()))], v));
    };
    finish(class, fields(&info, &given, 0, v, json, st)?)
}

native_module!("pydantic.dataclasses"; dataclass);

//! Functions as values, and how arguments find their parameters.

use crate::*;
use smallvec::SmallVec;
use std::cell::RefCell;
use std::rc::Rc;

/// The arguments of a call.
#[derive(Clone, Default)]
pub struct Args {
    pub pos: SmallVec<[Val; 4]>,
    pub kw: SmallVec<[(Sym, Val); 2]>,
}

impl<const N: usize> From<[Val; N]> for Args {
    #[inline]
    fn from(items: [Val; N]) -> Args {
        Args { pos: items.into_iter().collect(), kw: SmallVec::new() }
    }
}

impl From<Vec<Val>> for Args {
    fn from(items: Vec<Val>) -> Args {
        Args { pos: items.into(), kw: SmallVec::new() }
    }
}

impl Args {
    pub fn is_empty(&self) -> bool {
        self.pos.is_empty() && self.kw.is_empty()
    }

    pub fn with(mut self, name: Sym, value: Val) -> Args {
        self.kw.push((name, value));
        self
    }

    pub fn push(&mut self, value: Val) {
        self.pos.push(value);
    }

    /// `*values`
    pub fn extend(&mut self, values: &Val) -> R<()> {
        self.pos.extend(to_vec(values)?);
        Ok(())
    }

    /// `**values`
    pub fn extend_kw(&mut self, values: &Val) -> R<()> {
        let map = dict_of(values)?;
        for e in map.map.borrow().iter() {
            let Val::Str(name) = &e.key else { return raise(T::TypeError, "keywords must be strings") };
            self.kw.push((Sym::new(name), e.value.clone()));
        }
        Ok(())
    }

    /// Takes a keyword argument out.
    pub fn take(&mut self, name: Sym) -> Option<Val> {
        let at = self.kw.iter().position(|(n, _)| *n == name)?;
        Some(self.kw.remove(at).1)
    }

    /// Assigns the arguments to the parameters of a function of the runtime.
    /// Those that are missing come back as `Unbound`.
    pub fn bind<const N: usize>(self, function: &str, names: [&str; N], required: usize) -> R<[Val; N]> {
        let mut out = [const { Val::Unbound }; N];
        if self.pos.len() > N {
            return raise(T::TypeError, format!("{function}() takes at most {N} arguments ({} given)", self.pos.len()));
        }
        for (slot, v) in out.iter_mut().zip(self.pos) {
            *slot = v;
        }
        for (name, v) in self.kw {
            let shown = name.name();
            match names.iter().position(|n| *n == &*shown) {
                Some(i) if matches!(out[i], Val::Unbound) => out[i] = v,
                Some(_) => {
                    return raise(
                        T::TypeError,
                        format!("argument for {function}() given by name ('{}') and position", &*shown),
                    );
                }
                None => {
                    return raise(
                        T::TypeError,
                        format!("{function}() got an unexpected keyword argument '{}'", &*shown),
                    );
                }
            }
        }
        if let Some(i) = out[..required].iter().position(|v| matches!(v, Val::Unbound)) {
            return raise(
                T::TypeError,
                format!("{function}() missing required argument '{}' (pos {})", names[i], i + 1),
            );
        }
        Ok(out)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    PositionalOnly,
    Normal,
    /// `*args`
    Rest,
    KeywordOnly,
    /// `**kwargs`
    Keywords,
}

pub struct FnDef {
    pub name: &'static str,
    pub qualname: &'static str,
    pub module: &'static str,
    pub params: &'static [(Sym, Kind)],
}

pub type Code = fn(&mut [Val]) -> R;

pub enum Body {
    Plain(Code),
    /// With variables of the function around it.
    Closure(Rc<dyn Fn(&Val, &mut [Val]) -> R>),
    /// Of the runtime: looks at the arguments itself.
    Raw(Rc<dyn Fn(Args) -> R>),
    /// The same, but it takes the instance first when read from one.
    Method(Rc<dyn Fn(Args) -> R>),
}

pub struct Func {
    pub def: &'static FnDef,
    pub body: Body,
    /// One for each parameter, `Unbound` where there is none.
    pub defaults: Vec<Val>,
    pub attrs: RefCell<SymMap<Val>>,
}

static BUILTIN: FnDef = FnDef { name: "", qualname: "", module: "builtins", params: &[] };

impl Func {
    /// A function of a module.
    pub fn plain(def: &'static FnDef, code: Code, defaults: Vec<Val>) -> Val {
        Val::Func(Rc::new(Func { def, body: Body::Plain(code), defaults, attrs: Default::default() }))
    }

    pub fn closure(def: &'static FnDef, code: impl Fn(&Val, &mut [Val]) -> R + 'static, defaults: Vec<Val>) -> Val {
        Val::Func(Rc::new(Func { def, body: Body::Closure(Rc::new(code)), defaults, attrs: Default::default() }))
    }

    /// A method of the runtime.
    pub fn method(name: &str, code: impl Fn(Args) -> R + 'static) -> Val {
        let f = Func { def: &BUILTIN, body: Body::Method(Rc::new(code)), defaults: vec![], attrs: Default::default() };
        f.attrs.borrow_mut().insert(S::__name__, Val::str(name));
        Val::Func(Rc::new(f))
    }

    pub fn raw(name: &str, code: impl Fn(Args) -> R + 'static) -> Val {
        let f = Func { def: &BUILTIN, body: Body::Raw(Rc::new(code)), defaults: vec![], attrs: Default::default() };
        f.attrs.borrow_mut().insert(S::__name__, Val::str(name));
        Val::Func(Rc::new(f))
    }

    pub fn is_builtin(&self) -> bool {
        matches!(self.body, Body::Raw(_))
    }

    pub fn same_code(&self, other: &Func) -> bool {
        matches!((&self.body, &other.body), (Body::Plain(a), Body::Plain(b)) if std::ptr::fn_addr_eq(*a, *b))
            && std::ptr::eq(self.def, other.def)
    }

    pub fn call(self: &Rc<Func>, args: Args) -> R {
        match &self.body {
            Body::Raw(f) | Body::Method(f) => f(args),
            Body::Plain(f) => f(&mut self.bind(args)?),
            Body::Closure(f) => f(&Val::Func(self.clone()), &mut self.bind(args)?),
        }
    }

    pub fn bind(&self, args: Args) -> R<SmallVec<[Val; 6]>> {
        let params = self.def.params;
        let mut slots: SmallVec<[Val; 6]> = SmallVec::new();
        if args.kw.is_empty()
            && args.pos.len() == params.len()
            && params.iter().all(|p| matches!(p.1, Kind::Normal | Kind::PositionalOnly))
        {
            slots.extend(args.pos);
            return Ok(slots);
        }
        slots.resize(params.len(), Val::Unbound);
        let given = args.pos.len();
        let mut values = args.pos.into_iter();
        for (slot, (_, kind)) in slots.iter_mut().zip(params) {
            match kind {
                Kind::Normal | Kind::PositionalOnly => match values.next() {
                    Some(v) => *slot = v,
                    None => break,
                },
                Kind::Rest => *slot = Val::tuple(values.by_ref().collect::<Vec<_>>()),
                _ => break,
            }
        }
        if values.next().is_some() {
            let most = params.iter().filter(|p| matches!(p.1, Kind::Normal | Kind::PositionalOnly)).count();
            let least = params
                .iter()
                .enumerate()
                .filter(|(i, p)| {
                    matches!(p.1, Kind::Normal | Kind::PositionalOnly)
                        && matches!(self.defaults.get(*i), None | Some(Val::Unbound))
                })
                .count();
            return raise(T::TypeError, too_many(self.def.qualname, least, most, given));
        }
        let mut extra = Dict::new();
        let rest = params.iter().position(|p| p.1 == Kind::Keywords);
        for (name, value) in args.kw {
            let at = params.iter().position(|p| p.0 == name && matches!(p.1, Kind::Normal | Kind::KeywordOnly));
            match at {
                Some(i) if matches!(slots[i], Val::Unbound) => slots[i] = value,
                Some(_) => {
                    return raise(
                        T::TypeError,
                        format!("{}() got multiple values for argument '{}'", self.def.qualname, &*name.name()),
                    );
                }
                None if rest.is_some() => {
                    extra.insert(Val::Str(name.name()), value)?;
                }
                None => {
                    return raise(
                        T::TypeError,
                        format!("{}() got an unexpected keyword argument '{}'", self.def.qualname, &*name.name()),
                    );
                }
            }
        }
        if let Some(i) = rest {
            slots[i] = Val::dict(extra);
        }
        let mut missing = vec![];
        for (i, slot) in slots.iter_mut().enumerate() {
            if matches!(slot, Val::Unbound) {
                match (self.defaults.get(i), params[i].1) {
                    (Some(d), _) if !matches!(d, Val::Unbound) => *slot = d.clone(),
                    (_, Kind::Rest) => *slot = Val::tuple([]),
                    _ => missing.push((format!("'{}'", &*params[i].0.name()), params[i].1)),
                }
            }
        }
        if !missing.is_empty() {
            let positional: Vec<_> = missing.iter().filter(|m| m.1 != Kind::KeywordOnly).map(|m| m.0.clone()).collect();
            let (kind, names) = if positional.is_empty() {
                ("keyword-only", missing.into_iter().map(|m| m.0).collect())
            } else {
                ("positional", positional)
            };
            return raise(
                T::TypeError,
                format!(
                    "{}() missing {} required {kind} argument{}: {}",
                    self.def.qualname,
                    names.len(),
                    if names.len() == 1 { "" } else { "s" },
                    listed(&names)
                ),
            );
        }
        Ok(slots)
    }

    pub fn name(&self) -> Str {
        match self.attrs.borrow().get(&S::__name__) {
            Some(Val::Str(s)) => s.clone(),
            _ => Str::new(self.def.name),
        }
    }
}

/// The message for a call with more positional arguments than there are parameters.
pub fn too_many(name: &str, least: usize, most: usize, given: usize) -> String {
    let count = if least < most { format!("from {least} to {most}") } else { most.to_string() };
    let (s, was) = (if most == 1 { "" } else { "s" }, if given == 1 { "was" } else { "were" });
    format!("{name}() takes {count} positional argument{s} but {given} {was} given")
}

pub fn listed(names: &[String]) -> String {
    match names {
        [a] => a.clone(),
        [a, b] => format!("{a} and {b}"),
        [init @ .., last] => format!("{}, and {last}", init.join(", ")),
        [] => String::new(),
    }
}

/// `f(...)`
pub fn call(f: &Val, mut args: Args) -> R {
    match f {
        Val::Func(f) => f.call(args),
        Val::Method(m) => {
            args.pos.insert(0, m.0.clone());
            call(&m.1, args)
        }
        Val::Class(c) => instantiate(c, args),
        Val::Native(n) => n.call(args),
        Val::Obj(o) => match o.cls.find(S::__call__) {
            Some(m) => {
                args.pos.insert(0, f.clone());
                call(&m, args)
            }
            None => raise(T::TypeError, format!("'{}' object is not callable", &*o.cls.name)),
        },
        _ => raise(T::TypeError, format!("'{}' object is not callable", type_name(f))),
    }
}

pub fn callable(f: &Val) -> bool {
    match f {
        Val::Func(_) | Val::Method(_) | Val::Class(_) => true,
        Val::Obj(o) => o.cls.find(S::__call__).is_some(),
        Val::Native(n) => {
            n.class().find(S::__call__).is_some()
                || f.as_native::<functools::Wrapped>().is_some()
                || f.as_native::<functools::Cached>().is_some()
        }
        _ => false,
    }
}

pub fn call0(f: &Val) -> R {
    call(f, Args::default())
}

pub fn call1(f: &Val, a: Val) -> R {
    call(f, Args::from([a]))
}

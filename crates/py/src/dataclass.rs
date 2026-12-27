//! `dataclasses`

use crate::*;
use std::rc::Rc;

pub struct Field {
    pub name: Sym,
    pub slot: usize,
    pub default: Val,
    pub factory: Val,
    pub init: bool,
    pub repr: bool,
    pub compare: bool,
    pub hash: Option<bool>,
    pub kw_only: bool,
    pub metadata: Val,
    /// `InitVar`: only passed on to `__post_init__`.
    pub init_var: bool,
    pub annotation: Annotation,
}

pub struct Fields {
    pub all: Vec<Rc<Field>>,
    pub frozen: bool,
    pub eq: bool,
    pub order: bool,
    pub repr: bool,
    pub hash: bool,
}

/// What `field(...)` returns while the class body runs.
struct Spec {
    default: Val,
    factory: Val,
    init: bool,
    repr: bool,
    compare: bool,
    hash: Option<bool>,
    kw_only: Option<bool>,
    metadata: Val,
}

/// `dataclasses.Field`, as `fields()` gives them.
struct Shown(Rc<Field>);

struct Missing;

functools::simple_native!(Spec, thread_class!("Field", "dataclasses"));
functools::simple_native!(Missing, thread_class!("_MISSING_TYPE", "dataclasses"));

thread_local! {
    static MISSING_VALUE: Val = Val::native(Missing);
}

#[allow(non_snake_case)]
pub fn MISSING() -> Val {
    MISSING_VALUE.with(Val::clone)
}

impl Native for Shown {
    fn class(&self) -> Rc<Class> {
        thread_class!("Field", "dataclasses")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        let or_missing = |v: &Val| if matches!(v, Val::Unbound) { MISSING() } else { v.clone() };
        let f = &self.0;
        Ok(Some(match name {
            S::name => Val::Str(f.name.name()),
            S::r#type => Val::str(f.annotation.text),
            S::default => or_missing(&f.default),
            S::default_factory => or_missing(&f.factory),
            S::init => f.init.into(),
            S::repr => f.repr.into(),
            S::compare => f.compare.into(),
            S::kw_only => f.kw_only.into(),
            S::metadata => f.metadata.clone(),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("Field(name='{}')", &*self.0.name.name()))
    }
}

pub fn field(mut args: Args) -> R {
    let mut flag = |name: Sym| args.take(name).map(|v| truthy(&v)).transpose();
    let (init, repr, compare, kw_only) = (flag(S::init)?, flag(S::repr)?, flag(S::compare)?, flag(S::kw_only)?);
    let hash = args.take(S::hash).filter(|v| !v.is_none()).map(|v| truthy(&v)).transpose()?;
    Ok(Val::native(Spec {
        default: args.take(S::default).unwrap_or(Val::Unbound),
        factory: args.take(S::default_factory).unwrap_or(Val::Unbound),
        init: init.unwrap_or(true),
        repr: repr.unwrap_or(true),
        compare: compare.unwrap_or(true),
        hash,
        kw_only,
        metadata: args.take(S::metadata).unwrap_or_else(|| Val::dict(Dict::new())),
    }))
}

/// `@dataclass` and `@dataclass(...)`
pub fn dataclass(mut args: Args) -> R {
    if let Some(c) = args.pos.first() {
        return decorate(c.clone(), &Args::default());
    }
    args.pos.clear();
    Ok(Func::raw("dataclass", move |a| decorate(a.pos[0].clone(), &args)))
}

pub fn is_class_var(text: &str) -> bool {
    let t = text.trim_start_matches(['"', '\'']);
    ["ClassVar", "typing.ClassVar", "t.ClassVar"]
        .iter()
        .any(|p| t.strip_prefix(p).is_some_and(|r| r.is_empty() || r.starts_with(['[', '\'', '"'])))
}

fn is_init_var(text: &str) -> bool {
    text.starts_with("InitVar") || text.starts_with("dataclasses.InitVar")
}

fn decorate(class: Val, options: &Args) -> R {
    let Val::Class(c) = &class else { return raise(T::TypeError, "dataclass() should be called on a class") };
    let option =
        |name: Sym, default: bool| options.kw.iter().find(|(n, _)| *n == name).map_or(Ok(default), |(_, v)| truthy(v));
    let (all_kw, frozen, eq, order) =
        (option(S::kw_only, false)?, option(S::frozen, false)?, option(S::eq, true)?, option(S::order, false)?);
    let (repr, init) = (option(S::repr, true)?, option(S::init, true)?);
    let mut all: Vec<Rc<Field>> = vec![];
    let mut put = |f: Rc<Field>| match all.iter_mut().find(|g| g.name == f.name) {
        Some(slot) => *slot = f,
        None => all.push(f),
    };
    for base in c.mro.iter().rev() {
        if base.is_dataclass.get()
            && let Some(f) = &*base.fields.borrow()
        {
            f.all.iter().cloned().for_each(&mut put);
        }
    }
    let mut kw_rest = all_kw;
    for a in c.annotations.borrow().iter() {
        if matches!(a.text, "KW_ONLY" | "dataclasses.KW_ONLY") {
            kw_rest = true;
            continue;
        }
        if is_class_var(a.text) {
            continue;
        }
        let own = c.own(a.name);
        let mut f = Field {
            name: a.name,
            slot: c.slot_or_new(a.name),
            default: Val::Unbound,
            factory: Val::Unbound,
            init: true,
            repr: true,
            compare: true,
            hash: None,
            kw_only: kw_rest,
            metadata: Val::dict(Dict::new()),
            init_var: is_init_var(a.text),
            annotation: a.clone(),
        };
        match own.as_ref().and_then(|v| v.as_native::<Spec>()) {
            Some(s) => {
                (f.default, f.factory, f.init, f.repr) = (s.default.clone(), s.factory.clone(), s.init, s.repr);
                (f.compare, f.hash, f.metadata) = (s.compare, s.hash, s.metadata.clone());
                f.kw_only = s.kw_only.unwrap_or(kw_rest);
                if matches!(f.default, Val::Unbound) { c.unset(a.name) } else { c.set(a.name, f.default.clone()) }
            }
            None => f.default = own.unwrap_or(Val::Unbound),
        }
        if matches!(f.default, Val::List(_) | Val::Dict(_) | Val::Set(_)) {
            return raise(
                T::ValueError,
                format!(
                    "mutable default <class '{}'> for field {} is not allowed: use default_factory",
                    type_name(&f.default),
                    &*a.name.name()
                ),
            );
        }
        put(Rc::new(f));
    }
    let mut needs_default = false;
    for f in all.iter().filter(|f| f.init && !f.kw_only) {
        let has = !matches!((&f.default, &f.factory), (Val::Unbound, Val::Unbound));
        if needs_default && !has {
            return raise(T::TypeError, format!("non-default argument '{}' follows default argument", &*f.name.name()));
        }
        needs_default |= has;
    }
    // Fields whose arguments come by name are last among the parameters.
    let hash = option(S::unsafe_hash, false)? || eq && frozen;
    if eq && !hash && c.own(S::__hash__).is_none() {
        c.set(S::__hash__, Val::None);
    }
    *c.fields.borrow_mut() = Some(Rc::new(Fields { all, frozen, eq, order, repr, hash }));
    c.is_dataclass.set(true);
    if init && c.own(S::__init__).is_none() {
        if c.find(S::__init__).is_some() {
            c.set(
                S::__init__,
                Func::method("__init__", |mut args| {
                    let this = args.pos.remove(0);
                    self::init(&this, args).map(Into::into)
                }),
            );
        }
        if !c.custom_new.get() && c.payload.get().is_none() {
            c.make.set(Some(make));
        }
    }
    // A method of a base class would be found before the generated one.
    let hide = |name: Sym, f: fn(Args) -> R| {
        if c.own(name).is_none() && c.find(name).is_some() {
            c.set(name, Func::method(&name.name(), f));
        }
    };
    if repr {
        hide(S::__repr__, |a| Ok(Val::str(self::repr(&a.pos[0])?.unwrap_or_default())));
    }
    if eq {
        hide(S::__eq__, |a| Ok(equal(&a.pos[0], &a.pos[1])?.map_or(Val::NotImplemented, Val::Bool)));
    }
    if hash {
        hide(S::__hash__, |a| Ok(self::hash(&a.pos[0])?.map_or(Val::None, Val::Int)));
    }
    Ok(class)
}

fn make(class: &Rc<Class>, args: Args) -> R {
    let object = Val::Obj(blank(class, Val::None));
    init(&object, args)?;
    Ok(object)
}

pub fn init(this: &Val, args: Args) -> R<()> {
    let Val::Obj(o) = this else { return Ok(()) };
    init_as(this, &o.cls, args)
}

/// The `__init__` that `class` generated, for an instance of it or of a class
/// that derives from it.
pub fn init_as(this: &Val, class: &Rc<Class>, args: Args) -> R<()> {
    let Val::Obj(o) = this else { return Ok(()) };
    let Some(fields) = class.fields.borrow().clone() else { return base_init(this, args) };
    let same = Rc::ptr_eq(&o.cls, class)
        || o.cls.slot(S::__class__).is_none() && fields.all.iter().all(|f| o.cls.slot(f.name) == Some(f.slot));
    let given = args.pos.len();
    let mut values = args.pos.into_iter();
    let mut kw = args.kw;
    let mut slots = o.slots.borrow().clone();
    slots.resize(slots.len().max(o.cls.names.borrow().len()), Val::Unbound);
    let mut post: Vec<Val> = vec![];
    let mut missing = vec![];
    for f in fields.all.iter() {
        let mut v = if !f.init {
            Val::Unbound
        } else if let Some(at) = kw.iter().position(|(n, _)| *n == f.name) {
            if !f.kw_only && values.len() > 0 {
                return raise(
                    T::TypeError,
                    format!("{}.__init__() got multiple values for argument '{}'", &*class.qualname, &*f.name.name()),
                );
            }
            kw.remove(at).1
        } else if f.kw_only {
            Val::Unbound
        } else {
            values.next().unwrap_or(Val::Unbound)
        };
        if matches!(v, Val::Unbound) {
            v = if !matches!(f.factory, Val::Unbound) {
                call0(&f.factory)?
            } else if matches!(f.default, Val::Unbound) && f.init {
                missing.push(format!("'{}'", &*f.name.name()));
                continue;
            } else {
                // Without `init` the class attribute stands in.
                f.default.clone()
            };
        }
        if f.init_var {
            post.push(v);
            continue;
        }
        let at = if same { f.slot } else { o.cls.slot_or_new(f.name) };
        if slots.len() <= at {
            slots.resize(at + 1, Val::Unbound);
        }
        slots[at] = v;
    }
    if let Some((n, _)) = kw.first() {
        return raise(
            T::TypeError,
            format!("{}.__init__() got an unexpected keyword argument '{}'", &*class.qualname, &*n.name()),
        );
    }
    if values.next().is_some() {
        let positional = || fields.all.iter().filter(|f| f.init && !f.kw_only);
        let least =
            positional().filter(|f| matches!((&f.default, &f.factory), (Val::Unbound, Val::Unbound))).count() + 1;
        return raise(
            T::TypeError,
            func::too_many(&format!("{}.__init__", &*class.qualname), least, positional().count() + 1, given + 1),
        );
    }
    if !missing.is_empty() {
        let n = missing.len();
        return raise(
            T::TypeError,
            format!(
                "{}.__init__() missing {n} required positional argument{}: {}",
                &*class.qualname,
                if n == 1 { "" } else { "s" },
                func::listed(&missing)
            ),
        );
    }
    *o.slots.borrow_mut() = slots;
    if let Some(f) = o.cls.find(S::__post_init__) {
        post.insert(0, this.clone());
        call(&f, Args::from(post))?;
    }
    Ok(())
}

fn fields_of(v: &Val) -> Option<Rc<Fields>> {
    match v {
        Val::Obj(o) => o.cls.fields.borrow().clone(),
        Val::Class(c) => c.fields.borrow().clone(),
        _ => None,
    }
}

pub fn repr(v: &Val) -> R<Option<String>> {
    let Some(fields) = fields_of(v).filter(|f| f.repr) else { return Ok(None) };
    let Val::Obj(o) = v else { return Ok(None) };
    let mut out = format!("{}(", &*o.cls.qualname);
    for (i, f) in fields.all.iter().filter(|f| f.repr && !f.init_var).enumerate() {
        if i > 0 {
            out.push_str(", ");
        }
        out.push_str(&f.name.name());
        out.push('=');
        out.push_str(&*crate::repr(&attr(v, f.name)?)?);
    }
    out.push(')');
    Ok(Some(out))
}

/// The two objects' compared fields, if they are of the same dataclass.
fn pairs(a: &Val, b: &Val) -> Option<Rc<Fields>> {
    match (a, b) {
        (Val::Obj(x), Val::Obj(y)) if Rc::ptr_eq(&x.cls, &y.cls) => fields_of(a),
        _ => None,
    }
}

pub fn equal(a: &Val, b: &Val) -> R<Option<bool>> {
    let Some(fields) = pairs(a, b).filter(|f| f.eq) else { return Ok(None) };
    for f in fields.all.iter().filter(|f| f.compare && !f.init_var) {
        let (x, y) = (attr(a, f.name)?, attr(b, f.name)?);
        if !x.is(&y) && !eq(&x, &y)? {
            return Ok(Some(false));
        }
    }
    Ok(Some(true))
}

pub fn order(op: Cmp, a: &Val, b: &Val) -> R<Option<bool>> {
    let Some(fields) = pairs(a, b).filter(|f| f.order) else { return Ok(None) };
    let all = |v: &Val| {
        fields.all.iter().filter(|f| f.compare && !f.init_var).map(|f| attr(v, f.name)).collect::<R<Vec<_>>>()
    };
    sequence_order(op, &all(a)?, &all(b)?).map(Some)
}

pub fn hash(v: &Val) -> R<Option<i64>> {
    let Some(fields) = fields_of(v).filter(|f| f.hash) else { return Ok(None) };
    let used = fields.all.iter().filter(|f| f.hash.unwrap_or(f.compare) && !f.init_var);
    let all = used.map(|f| attr(v, f.name)).collect::<R<Vec<_>>>()?;
    hash_of(&Val::tuple(all)).map(Some)
}

pub fn fields_dict(c: &Class) -> R<Option<Val>> {
    let Some(fields) = c.fields.borrow().clone() else { return Ok(None) };
    let mut d = Dict::new();
    for f in &fields.all {
        d.insert(Val::Str(f.name.name()), Val::native(Shown(f.clone())))?;
    }
    Ok(Some(Val::dict(d)))
}

pub fn fields(args: Args) -> R {
    match fields_of(&args.pos[0]) {
        Some(f) => Ok(Val::tuple(
            f.all.iter().filter(|f| !f.init_var).map(|f| Val::native(Shown(f.clone()))).collect::<Vec<_>>(),
        )),
        None => raise(T::TypeError, "must be called with a dataclass type or instance"),
    }
}

pub fn is_dataclass(args: Args) -> R {
    Ok(Val::Bool(fields_of(&args.pos[0]).is_some()))
}

pub fn replace(args: Args) -> R {
    let mut args = args;
    let object = args.pos.remove(0);
    let (Val::Obj(o), Some(fields)) = (&object, fields_of(&object)) else {
        return raise(T::TypeError, "replace() should be called on dataclass instances");
    };
    for f in &fields.all {
        let given = args.kw.iter().any(|(n, _)| *n == f.name);
        if !f.init {
            if given {
                return raise(
                    T::TypeError,
                    format!(
                        "field {} is declared with init=False, it cannot be specified with replace()",
                        &*f.name.name()
                    ),
                );
            }
        } else if !given && !f.init_var {
            args.kw.push((f.name, attr(&object, f.name)?));
        }
    }
    instantiate(&o.cls, args)
}

/// Copies everything but keeps dataclasses inside as `one` makes them.
fn convert(v: &Val, factory: Option<&Val>) -> R {
    if let (Val::Obj(_), Some(fields)) = (v, fields_of(v)) {
        let mut d = Dict::new();
        let mut pairs = vec![];
        for f in fields.all.iter().filter(|f| !f.init_var) {
            let made = convert(&attr(v, f.name)?, factory)?;
            match factory {
                Some(_) => pairs.push(Val::tuple([Val::Str(f.name.name()), made])),
                None => drop(d.insert(Val::Str(f.name.name()), made)?),
            }
        }
        return match factory {
            Some(f) => call1(f, Val::list(pairs)),
            None => Ok(Val::dict(d)),
        };
    }
    Ok(match v {
        Val::List(l) => Val::list(l.borrow().clone().iter().map(|v| convert(v, factory)).collect::<R<_>>()?),
        Val::Tuple(t) => Val::tuple(t.iter().map(|v| convert(v, factory)).collect::<R<Vec<_>>>()?),
        Val::Dict(d) => {
            let mut out = Dict::new();
            let entries: Vec<_> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
            for (k, v) in entries {
                out.insert(convert(&k, factory)?, convert(&v, factory)?)?;
            }
            Val::dict(out)
        }
        v => copy::deep(v)?,
    })
}

pub fn asdict(args: Args) -> R {
    let [v, factory] = args.bind("asdict", ["obj", "dict_factory"], 1)?;
    if !matches!(v, Val::Obj(_)) || fields_of(&v).is_none() {
        return raise(T::TypeError, "asdict() should be called on dataclass instances");
    }
    convert(&v, if matches!(factory, Val::Unbound) { None } else { Some(&factory) })
}

pub fn astuple(args: Args) -> R {
    let Some(fields) = fields_of(&args.pos[0]) else {
        return raise(T::TypeError, "astuple() should be called on dataclass instances");
    };
    fields.all.iter().map(|f| convert(&attr(&args.pos[0], f.name)?, None)).collect::<R<Vec<_>>>().map(Val::tuple)
}

native_module!("dataclasses"; dataclass, field, fields, is_dataclass, replace, asdict, astuple; MISSING = MISSING(), FrozenInstanceError = tval(T::FrozenInstanceError), InitVar = Val::str("InitVar"), KW_ONLY = Val::str("KW_ONLY"));

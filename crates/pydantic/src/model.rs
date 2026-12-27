//! `BaseModel`: what a class body says, and the methods of instances.

use crate::dump::Dump;
use crate::errors::{Bad, Loc, bad, exception, getter};
use crate::fields::{FieldInfo, default_copy};
use crate::schema::{Hook, Kind, Of, apply, build};
use crate::validate::{self, State};
use py::*;
use std::cell::{OnceCell, RefCell};
use std::rc::Rc;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Extra {
    Ignore,
    Forbid,
    Allow,
}

/// `model_config`
#[derive(Clone)]
pub struct Config {
    pub extra: Extra,
    pub strict: bool,
    pub frozen: bool,
    pub validate_assignment: bool,
    /// Whether inputs may use the names of fields that have an alias.
    pub by_name: bool,
    pub by_alias: bool,
    pub serialize_by_alias: Option<bool>,
    pub hide_input: bool,
    pub inf_nan: bool,
    pub arbitrary: bool,
    pub title: Option<Str>,
    pub json_schema_extra: Val,
}

impl Default for Config {
    fn default() -> Config {
        Config {
            extra: Extra::Ignore,
            strict: false,
            frozen: false,
            validate_assignment: false,
            by_name: false,
            by_alias: true,
            serialize_by_alias: None,
            hide_input: false,
            inf_nan: true,
            arbitrary: false,
            title: None,
            json_schema_extra: Val::None,
        }
    }
}

impl Config {
    pub fn read(d: &Val) -> R<Config> {
        let mut c = Config::default();
        for e in dict_of(d)?.map.borrow().iter() {
            let (name, v) = (str(&e.key)?, &e.value);
            match &*name {
                "extra" => {
                    c.extra = match &*str(v)? {
                        "forbid" => Extra::Forbid,
                        "allow" => Extra::Allow,
                        _ => Extra::Ignore,
                    }
                }
                "strict" => c.strict = truthy(v)?,
                "frozen" => c.frozen = truthy(v)?,
                "validate_assignment" => c.validate_assignment = truthy(v)?,
                "populate_by_name" | "validate_by_name" => c.by_name = truthy(v)?,
                "validate_by_alias" => c.by_alias = truthy(v)?,
                "serialize_by_alias" => c.serialize_by_alias = Some(truthy(v)?),
                "hide_input_in_errors" => c.hide_input = truthy(v)?,
                "allow_inf_nan" => c.inf_nan = truthy(v)?,
                "arbitrary_types_allowed" => c.arbitrary = truthy(v)?,
                "title" => c.title = Some(str(v)?),
                "json_schema_extra" => c.json_schema_extra = v.clone(),
                "protected_namespaces" => {}
                other => {
                    return raise(T::NotImplementedError, format!("pydantic: the option {other} is not ported"));
                }
            }
        }
        Ok(c)
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Mark {
    FieldBefore,
    FieldAfter,
    ModelBefore,
    ModelAfter,
    ModelWrapSerializer,
    Computed,
}

/// What a decorator leaves in the class body.
struct Marked {
    mark: Mark,
    names: Vec<Sym>,
    function: Val,
}

impl Native for Marked {
    fn class(&self) -> Rc<Class> {
        thread_class!("PydanticDescriptorProxy", "pydantic._internal._decorators")
    }
    fn repr(&self) -> R<String> {
        Ok("<PydanticDescriptorProxy>".into())
    }
}

/// A decorated method. Classes can override what a parent decorated.
#[derive(Clone)]
struct Decorated {
    attr: Sym,
    mark: Mark,
    names: Vec<Sym>,
    hook: Hook,
}

fn mode(args: &mut Args, default: &str) -> R<String> {
    args.take(S::mode).map_or(Ok(default.into()), |v| Ok(str(&v)?.to_string()))
}

fn marker(name: &'static str, mark: Mark, names: Vec<Sym>) -> Val {
    Func::raw(name, move |a| Ok(Val::native(Marked { mark, names: names.clone(), function: a.pos[0].clone() })))
}

fn no_mode<X>(what: &str, mode: &str) -> R<X> {
    raise(T::NotImplementedError, format!("pydantic: {what}(mode={mode:?}) is not ported"))
}

pub fn field_validator(mut args: Args) -> R {
    let mark = match &*mode(&mut args, "after")? {
        "after" => Mark::FieldAfter,
        "before" => Mark::FieldBefore,
        other => return no_mode("field_validator", other),
    };
    let names = args.pos.iter().map(|v| Ok(Sym::new(&*str(v)?))).collect::<R<_>>()?;
    Ok(marker("field_validator", mark, names))
}

pub fn model_validator(mut args: Args) -> R {
    let mark = match &*mode(&mut args, "")? {
        "after" => Mark::ModelAfter,
        "before" => Mark::ModelBefore,
        other => return no_mode("model_validator", other),
    };
    Ok(marker("model_validator", mark, vec![]))
}

pub fn model_serializer(mut args: Args) -> R {
    match &*mode(&mut args, "plain")? {
        "wrap" if args.is_empty() => Ok(marker("model_serializer", Mark::ModelWrapSerializer, vec![])),
        other => no_mode("model_serializer", other),
    }
}

pub fn computed_field(args: Args) -> R {
    match args.pos.first() {
        Some(f) if args.kw.is_empty() => {
            let function = match f.as_native::<functools::Property>() {
                Some(_) => f.clone(),
                None => functools::property(Args::from([f.clone()]))?,
            };
            Ok(Val::native(Marked { mark: Mark::Computed, names: vec![], function }))
        }
        _ => raise(T::NotImplementedError, "pydantic: options of computed_field are not ported"),
    }
}

/// A field as the class body declares it, and what follows from that once
/// all classes are there.
pub struct Field {
    pub name: Sym,
    pub text: Str,
    annotation: fn() -> R,
    assigned: Option<Val>,
    owner: Rc<Class>,
    info: OnceCell<Rc<FieldInfo>>,
    schema: OnceCell<Of>,
}

impl Field {
    pub fn new(a: &Annotation, assigned: Option<Val>, owner: &Rc<Class>) -> Rc<Field> {
        Rc::new(Field {
            name: a.name,
            text: a.name.name(),
            annotation: a.value,
            assigned,
            owner: owner.clone(),
            info: OnceCell::new(),
            schema: OnceCell::new(),
        })
    }

    pub fn info(&self) -> R<Rc<FieldInfo>> {
        if let Some(i) = self.info.get() {
            return Ok(i.clone());
        }
        let made = Rc::new(FieldInfo::new((self.annotation)()?, self.assigned.as_ref()));
        Ok(self.info.get_or_init(|| made).clone())
    }

    /// The same field for another class, whose configuration may differ.
    fn again(&self) -> Rc<Field> {
        Rc::new(Field {
            name: self.name,
            text: self.text.clone(),
            annotation: self.annotation,
            assigned: self.assigned.clone(),
            owner: self.owner.clone(),
            info: self.info.clone(),
            schema: OnceCell::new(),
        })
    }
}

/// What the library keeps with a class.
pub struct Info {
    pub config: Config,
    pub fields: Vec<Rc<Field>>,
    pub dataclass: bool,
    decorated: Vec<Decorated>,
    pub before: Vec<Hook>,
    pub after: Vec<Hook>,
    /// The function, and whether it wants to know how it was called.
    pub serializer: Option<(Val, bool)>,
    pub computed: Vec<Sym>,
    /// `__init__` is not the one of `BaseModel`.
    pub custom_init: bool,
    model_fields: OnceCell<Val>,
}

impl Native for Info {
    fn class(&self) -> Rc<Class> {
        thread_class!("ModelInfo", "pydantic")
    }
    fn repr(&self) -> R<String> {
        Ok("<model>".into())
    }
}

thread_local! {
    /// Every model and dataclass, for annotations that name one before it exists.
    static KNOWN: RefCell<Vec<Rc<Class>>> = const { RefCell::new(vec![]) };
}

impl Info {
    fn any(c: &Class) -> Option<Rc<Info>> {
        let Val::Native(n) = &*c.extra.borrow() else { return None };
        (n.clone() as Rc<dyn std::any::Any>).downcast::<Info>().ok()
    }

    /// What is known about a model.
    pub fn of(c: &Class) -> Option<Rc<Info>> {
        Info::any(c).filter(|i| !i.dataclass)
    }

    /// The same for a dataclass of this library.
    pub fn of_dataclass(c: &Class) -> Option<Rc<Info>> {
        Info::any(c).filter(|i| i.dataclass)
    }

    pub fn for_dataclass(config: Config, fields: Vec<Rc<Field>>, class: &Rc<Class>) -> Info {
        KNOWN.with(|k| k.borrow_mut().push(class.clone()));
        Info {
            config,
            fields,
            dataclass: true,
            decorated: vec![],
            before: vec![],
            after: vec![],
            serializer: None,
            computed: vec![],
            custom_init: false,
            model_fields: OnceCell::new(),
        }
    }

    pub fn named(name: &str, owner: Option<&Rc<Class>>) -> Option<Rc<Class>> {
        let near = |c: &&Rc<Class>| owner.is_some_and(|o| o.module == c.module);
        KNOWN.with(|k| {
            let k = k.borrow();
            let all = || k.iter().rev().filter(|c| &*c.name == name);
            all().find(near).or_else(|| all().next()).cloned()
        })
    }

    pub fn find(&self, name: Sym) -> Option<&Rc<Field>> {
        self.fields.iter().find(|f| f.name == name)
    }

    /// The schema of a field, with the validators around it.
    pub fn schema(&self, f: &Field) -> R<Of> {
        if let Some(s) = f.schema.get() {
            return Ok(s.clone());
        }
        let info = f.info()?;
        let mut s = build(&info.annotation, &self.config, Some(&f.owner))?;
        s = apply(&s, &info.limits, info.discriminator)?;
        for d in &self.decorated {
            if !d.names.iter().any(|n| *n == f.name || &*n.name() == "*") {
                continue;
            }
            let kind = match d.mark {
                Mark::FieldBefore => Kind::Before(d.hook.clone(), s.clone()),
                Mark::FieldAfter => Kind::After(d.hook.clone(), s.clone()),
                _ => continue,
            };
            s = crate::schema::plain(kind);
        }
        Ok(f.schema.get_or_init(|| s).clone())
    }

    pub fn field(&self, name: Sym) -> R<Option<Of>> {
        self.find(name).map(|f| self.schema(f)).transpose()
    }
}

/// The function behind an attribute, ready to be called with a value.
fn hook_of(found: &Val, class: &Rc<Class>) -> R<Hook> {
    let (function, to_class) = match found.as_native::<functools::Wrapped>() {
        Some(w) => (w.function.clone(), w.to_class),
        None => (found.clone(), false),
    };
    let Val::Func(f) = &function else {
        return raise(T::NotImplementedError, "pydantic: validators must be functions");
    };
    let own = usize::from(to_class);
    let info = f.def.params.len() > 1 + own;
    Ok(Hook { class: to_class.then(|| Val::Class(class.clone())), info, name: f.name(), function })
}

/// Reads the body of a class that derives from `BaseModel`.
fn prepare(class: &Rc<Class>, ns: &mut Namespace) -> R<()> {
    let parents: Vec<Rc<Info>> = class.bases.iter().filter_map(|b| Info::of(b)).collect();

    // The configuration: that of the parents, the body's and the keywords.
    let mut config = Dict::new();
    for b in &class.bases {
        if let Some(d @ Val::Dict(_)) = b.find(S::model_config) {
            builtins::dict_update(&mut config, &d)?;
        }
    }
    if let Some(d) = ns.get(S::model_config) {
        builtins::dict_update(&mut config, &d)?;
    }
    for (n, v) in std::mem::take(&mut ns.keywords) {
        config.insert(Val::Str(n.name()), v)?;
    }
    let config = Val::dict(config);
    ns.set(S::model_config, config.clone());
    let config = Config::read(&config)?;

    // Fields: those of the parents keep their places.
    let mut fields: Vec<Rc<Field>> = vec![];
    let mut put = |f: Rc<Field>| match fields.iter_mut().find(|g| g.name == f.name) {
        Some(at) => *at = f,
        None => fields.push(f),
    };
    for p in parents.iter().rev() {
        p.fields.iter().for_each(|f| put(f.again()));
    }
    for a in &ns.annotations.clone() {
        if dataclass::is_class_var(a.text) || a.name == S::model_config || a.name.name().starts_with('_') {
            continue;
        }
        put(Field::new(a, ns.remove(a.name), class));
    }
    if let Some((n, _)) = ns.attrs.iter().find(|(_, v)| v.as_native::<FieldInfo>().is_some()) {
        return raise(T::TypeError, format!("Field '{}' requires a type annotation", &*n.name()));
    }
    for f in &fields {
        class.slot_or_new(f.name);
    }
    class.slot_or_new(S::__pydantic_fields_set__);
    if config.extra == Extra::Allow {
        class.slot_or_new(S::__pydantic_extra__);
    }

    // Decorated methods.
    let mut decorated: Vec<Decorated> = vec![];
    let mut put = |d: Decorated| match decorated.iter_mut().find(|g| g.attr == d.attr) {
        Some(at) => *at = d,
        None => decorated.push(d),
    };
    let mut own = vec![];
    for (n, v) in ns.attrs.iter_mut() {
        if let Some(m) = v.as_native::<Marked>() {
            own.push((*n, m.mark, m.names.clone()));
            let function = m.function.clone();
            *v = function;
        }
    }
    let hook = |attr: Sym, mark: Mark| {
        let found = ns.get(attr).or_else(|| class.mro.iter().find_map(|c| c.own(attr))).unwrap_or_default();
        if mark == Mark::Computed {
            return Ok(Hook { function: found, class: None, info: false, name: attr.name() });
        }
        hook_of(&found, class)
    };
    for p in parents.iter().rev() {
        for d in &p.decorated {
            put(Decorated { hook: hook(d.attr, d.mark)?, ..d.clone() });
        }
    }
    for (attr, mark, names) in own {
        put(Decorated { attr, mark, names, hook: hook(attr, mark)? });
    }
    let all = |mark: Mark| decorated.iter().filter(move |d| d.mark == mark);
    let (before, after) = (all(Mark::ModelBefore), all(Mark::ModelAfter));
    let (before, after) = (before.map(|d| d.hook.clone()).collect(), after.map(|d| d.hook.clone()).collect());
    let serializer = all(Mark::ModelWrapSerializer).last().map(|d| {
        let wants = matches!(&d.hook.function, Val::Func(f) if f.def.params.len() > 2);
        (d.hook.function.clone(), wants)
    });
    let computed = all(Mark::Computed).map(|d| d.attr).collect();

    let base = base_class();
    let has_init = |c: &Rc<Class>| !Rc::ptr_eq(c, &base) && c.own(S::__init__).is_some();
    let custom_init = ns.get(S::__init__).is_some() || class.mro.iter().any(has_init);
    if custom_init {
        class.make.set(None);
    }
    if ns.get(S::model_post_init).is_some() {
        return raise(T::NotImplementedError, "pydantic: model_post_init is not ported");
    }
    if config.frozen && ns.get(S::__hash__).is_none() {
        ns.set(S::__hash__, Func::method("__hash__", hash));
    }
    let info = Info {
        config,
        fields,
        dataclass: false,
        decorated,
        before,
        after,
        serializer,
        computed,
        custom_init,
        model_fields: OnceCell::new(),
    };
    *class.extra.borrow_mut() = Val::native(info);
    KNOWN.with(|k| k.borrow_mut().push(class.clone()));
    Ok(())
}

/// The instance that a method was called on, and what is known about its class.
fn this(args: &Args) -> R<(Rc<Obj>, Rc<Info>)> {
    if let Some(Val::Obj(o)) = args.pos.first()
        && let Some(i) = Info::of(&o.cls)
    {
        return Ok((o.clone(), i));
    }
    raise(T::TypeError, "a model is needed")
}

fn class_arg(args: &mut Args) -> R<(Rc<Class>, Rc<Info>)> {
    if !args.pos.is_empty()
        && let Val::Class(c) = args.pos.remove(0)
        && let Some(i) = Info::of(&c)
    {
        return Ok((c, i));
    }
    raise(T::TypeError, "a model class is needed")
}

fn title(class: &Class, info: &Info) -> Str {
    info.config.title.clone().unwrap_or_else(|| class.name.clone())
}

fn fails(class: &Class, info: &Info) -> impl FnOnce(Bad) -> Exc {
    let (title, hide) = (title(class, info), info.config.hide_input);
    move |b| exception(b, &title, hide)
}

fn make(class: &Rc<Class>, args: Args) -> R {
    let object = Val::Obj(blank(class, Val::None));
    let mut all = args;
    all.pos.insert(0, object.clone());
    init(all)?;
    Ok(object)
}

/// `BaseModel.__init__`
fn init(args: Args) -> R {
    let (o, info) = this(&args)?;
    if args.pos.len() > 1 {
        let n = args.pos.len();
        return raise(T::TypeError, format!("BaseModel.__init__() takes 1 positional argument but {n} were given"));
    }
    let mut data = Dict::with_capacity(args.kw.len());
    for (n, v) in args.kw {
        data.insert(Val::Str(n.name()), v)?;
    }
    validate::init(&o, &info, &Val::dict(data), &mut State::new(None, false)).map_err(fails(&o.cls, &info))?;
    Ok(Val::None)
}

pub fn fields_set(o: &Obj) -> Val {
    o.get(S::__pydantic_fields_set__).unwrap_or_else(|| Val::set(Set::new()))
}

fn mark_set(o: &Obj, name: Val) -> R<()> {
    if let Some(Val::Set(s)) = o.get(S::__pydantic_fields_set__) {
        s.borrow_mut().add(name)?;
        return Ok(());
    }
    o.set(S::__pydantic_fields_set__, Val::set(Set::from_vals([name])?));
    Ok(())
}

fn set_attribute(args: Args) -> R {
    let (o, info) = this(&args)?;
    let [v, name, value] = args.bind("__setattr__", ["self", "name", "value"], 3)?;
    let shown = str(&name)?;
    let name = Sym::new(&shown);
    if shown.starts_with('_') {
        set_attr_plain(&v, name, value)?;
        return Ok(Val::None);
    }
    let known = info.find(name).cloned();
    let class_var =
        |c: &Rc<Class>| c.annotations.borrow().iter().any(|a| a.name == name && dataclass::is_class_var(a.text));
    if known.is_none() && (class_var(&o.cls) || o.cls.mro.iter().any(class_var)) {
        return raise(
            T::AttributeError,
            format!(
                "'{shown}' is a ClassVar of `{}` and cannot be set on an instance. If you want to set a value on the class, use `{}.{shown} = value`.",
                &*o.cls.name,
                &*o.cls.name,
                shown = &*shown
            ),
        );
    }
    let frozen_field = match &known {
        Some(f) => f.info()?.frozen,
        None => false,
    };
    if info.config.frozen || frozen_field {
        let kind = if info.config.frozen { "frozen_instance" } else { "frozen_field" };
        return Err(exception(bad(kind, false, &value).within(Loc::Name(shown)), &o.cls.name, info.config.hide_input));
    }
    if let Some(found) = o.cls.find(name)
        && let Some(p) = found.as_native::<functools::Property>()
    {
        p.set(&v, name, value)?;
        return Ok(Val::None);
    }
    if info.config.validate_assignment {
        validate::assign(&o, &info, name, &value).map_err(fails(&o.cls, &info))?;
        return Ok(Val::None);
    }
    if known.is_none() {
        if info.config.extra != Extra::Allow {
            return raise(T::ValueError, format!("\"{}\" object has no field \"{}\"", &*o.cls.name, &*shown));
        }
        if let Some(Val::Dict(d)) = o.get(S::__pydantic_extra__) {
            d.map.borrow_mut().insert(Val::Str(shown), value)?;
        }
        return Ok(Val::None);
    }
    o.set(name, value);
    mark_set(&o, Val::Str(shown))?;
    Ok(Val::None)
}

/// Finds what `extra="allow"` kept.
fn get_attribute(args: Args) -> R {
    let (o, _) = this(&args)?;
    if let Some(Val::Dict(d)) = o.get(S::__pydantic_extra__)
        && let Some(v) = d.map.borrow().get(&args.pos[1])?
    {
        return Ok(v.clone());
    }
    raise(T::AttributeError, format!("'{}' object has no attribute '{}'", &*o.cls.name, &*str(&args.pos[1])?))
}

fn same(args: Args) -> R {
    let (o, info) = this(&args)?;
    let Val::Obj(other) = &args.pos[1] else { return Ok(Val::NotImplemented) };
    if Info::of(&other.cls).is_none() {
        return Ok(Val::NotImplemented);
    }
    if !Rc::ptr_eq(&o.cls, &other.cls) {
        return Ok(Val::Bool(false));
    }
    let extra = [S::__pydantic_extra__];
    for name in info.fields.iter().map(|f| f.name).chain(extra) {
        let equal = match (o.get(name), other.get(name)) {
            (None, None) => true,
            (Some(a), Some(b)) => a.is(&b) || eq(&a, &b)?,
            _ => false,
        };
        if !equal {
            return Ok(Val::Bool(false));
        }
    }
    Ok(Val::Bool(true))
}

fn hash(args: Args) -> R {
    let (o, info) = this(&args)?;
    let all: Vec<Val> = info.fields.iter().map(|f| o.get(f.name).unwrap_or(Val::None)).collect();
    match &all[..] {
        [one] => hash_of(one),
        _ => hash_of(&Val::tuple(all)),
    }
    .map(Val::Int)
}

fn shown(args: &Args, by: &str) -> R<String> {
    let (o, info) = this(args)?;
    let mut parts = vec![];
    for f in &info.fields {
        if f.info()?.repr
            && let Some(v) = o.get(f.name)
        {
            parts.push(format!("{}={}", &*f.text, &*repr(&v)?));
        }
    }
    if let Some(Val::Dict(d)) = o.get(S::__pydantic_extra__) {
        for e in d.map.borrow().iter() {
            parts.push(format!("{}={}", &*str(&e.key)?, &*repr(&e.value)?));
        }
    }
    for n in &info.computed {
        parts.push(format!("{}={}", &*n.name(), &*repr(&attr(&args.pos[0], *n)?)?));
    }
    Ok(parts.join(by))
}

fn items(args: Args) -> R {
    let (o, info) = this(&args)?;
    let mut all = vec![];
    for f in &info.fields {
        if let Some(v) = o.get(f.name) {
            all.push(Val::tuple([Val::Str(f.text.clone()), v]));
        }
    }
    if let Some(Val::Dict(d)) = o.get(S::__pydantic_extra__) {
        all.extend(d.map.borrow().iter().map(|e| Val::tuple([e.key.clone(), e.value.clone()])));
    }
    builtins::iter_value(&Val::list(all))
}

fn shallow(args: Args) -> R {
    let (o, _) = this(&args)?;
    let new = blank(&o.cls, Val::None);
    *new.slots.borrow_mut() = o.slots.borrow().clone();
    for name in [S::__pydantic_fields_set__, S::__pydantic_extra__] {
        if let Some(v) = o.get(name) {
            new.set(name, copy::shallow(&v)?);
        }
    }
    Ok(Val::Obj(new))
}

fn model_copy(mut args: Args) -> R {
    let (_, info) = this(&args)?;
    let deep = args.take(S::deep).map_or(Ok(false), |v| truthy(&v))?;
    let update = args.take(S::update).filter(|v| !v.is_none());
    let new = if deep { copy::deep(&args.pos[0])? } else { shallow(args)? };
    if let (Some(update), Val::Obj(o)) = (update, &new) {
        for e in dict_of(&update)?.map.borrow().iter() {
            let name = Sym::new(&*str(&e.key)?);
            match o.get(S::__pydantic_extra__) {
                Some(Val::Dict(d)) if info.find(name).is_none() => {
                    d.map.borrow_mut().insert(e.key.clone(), e.value.clone())?;
                }
                _ => o.set(name, e.value.clone()),
            }
            mark_set(o, e.key.clone())?;
        }
    }
    Ok(new)
}

fn model_construct(mut args: Args) -> R {
    let (class, info) = class_arg(&mut args)?;
    let given = args.take(S::_fields_set).filter(|v| !v.is_none());
    let o = blank(&class, Val::None);
    let mut set = Set::new();
    for f in &info.fields {
        let i = f.info()?;
        let alias = i.input_alias().map(|a| Sym::new(a));
        let value = alias.and_then(|a| args.take(a)).or_else(|| args.take(f.name));
        let value = match value {
            Some(v) => {
                set.add(Val::Str(f.text.clone()))?;
                v
            }
            None if i.required() => continue,
            None => default_value(&i)?,
        };
        o.set(f.name, value);
    }
    if info.config.extra == Extra::Allow {
        let mut rest = Dict::new();
        for (n, v) in args.kw {
            set.add(Val::Str(n.name()))?;
            rest.insert(Val::Str(n.name()), v)?;
        }
        o.set(S::__pydantic_extra__, Val::dict(rest));
    }
    o.set(S::__pydantic_fields_set__, given.unwrap_or_else(|| Val::set(set)));
    Ok(Val::Obj(o))
}

/// The default of a field that has one.
pub fn default_value(i: &FieldInfo) -> R {
    match &i.factory {
        Val::Unbound => default_copy(&i.default),
        f => call0(f),
    }
}

/// `strict=...` and the like of the functions that validate.
fn options(args: &mut Args) -> R<Option<bool>> {
    let strict = args.take(S::strict).filter(|v| !v.is_none()).map(|v| truthy(&v)).transpose()?;
    if let Some((n, _)) = args.kw.iter().find(|(_, v)| !v.is_none()) {
        return raise(T::NotImplementedError, format!("pydantic: the argument {} is not ported", &*n.name()));
    }
    args.kw.clear();
    Ok(strict)
}

fn model_validate(mut args: Args) -> R {
    let (class, info) = class_arg(&mut args)?;
    let input = args.take(S::obj).map_or_else(|| Ok(args.pos[0].clone()), Ok)?;
    let strict = options(&mut args)?;
    validate::model(&class, &info, &input, false, &mut State::new(strict, false)).map_err(fails(&class, &info))
}

fn model_validate_json(mut args: Args) -> R {
    let (class, info) = class_arg(&mut args)?;
    let text = args.take(S::json_data).map_or_else(|| Ok(args.pos[0].clone()), Ok)?;
    let strict = options(&mut args)?;
    let run = || {
        let input = validate::read_json(&text)?;
        validate::model(&class, &info, &input, true, &mut State::new(strict, true))
    };
    run().map_err(fails(&class, &info))
}

fn model_dump(mut args: Args) -> R {
    let (o, _) = this(&args)?;
    Dump::new(&mut args)?.root(&Kind::Model(o.cls.clone()), &Val::Obj(o))
}

fn model_dump_json(mut args: Args) -> R {
    let (o, _) = this(&args)?;
    let indent = args.take(S::indent).unwrap_or(Val::None);
    args.kw.push((S::mode, "json".into()));
    let v = Dump::new(&mut args)?.root(&Kind::Model(o.cls.clone()), &Val::Obj(o))?;
    crate::dump::text(&v, &indent).map(Val::str)
}

fn model_fields(class: &Rc<Class>) -> R {
    let Some(info) = Info::of(class) else { return Ok(Val::dict(Dict::new())) };
    if let Some(d) = info.model_fields.get() {
        return Ok(d.clone());
    }
    let mut d = Dict::new();
    for f in &info.fields {
        d.insert(Val::Str(f.text.clone()), Val::native(FieldInfo::clone(&*f.info()?)))?;
    }
    Ok(info.model_fields.get_or_init(|| Val::dict(d)).clone())
}

fn base_class() -> Rc<Class> {
    thread_local! {
        static CLASS: Rc<Class> = {
            let c = Class::native("BaseModel", "pydantic.main", vec![]);
            c.on_subclass.set(Some(prepare));
            c.make.set(Some(make));
            c.set(S::model_config, Val::dict(Dict::new()));
            let methods: [(Sym, fn(Args) -> R); 13] = [
                (S::__init__, init),
                (S::__setattr__, set_attribute),
                (S::__getattr__, get_attribute),
                (S::__eq__, same),
                (S::__iter__, items),
                (S::__copy__, shallow),
                (S::__repr__, |a| {
                    let name = this(&a)?.0.cls.name.clone();
                    Ok(Val::str(format!("{}({})", &*name, shown(&a, ", ")?)))
                }),
                (S::__str__, |a| shown(&a, " ").map(Val::str)),
                (S::model_copy, model_copy),
                (S::model_dump, model_dump),
                (S::model_dump_json, model_dump_json),
                (S::copy, model_copy),
                (S::dict, model_dump),
            ];
            for (name, f) in methods {
                c.set(name, Func::method(&name.name(), f));
            }
            c.set(S::__hash__, Val::None);
            let of_class: [(Sym, fn(Args) -> R); 4] = [
                (S::model_validate, model_validate),
                (S::model_validate_json, model_validate_json),
                (S::model_construct, model_construct),
                (S::model_rebuild, |_| Ok(Val::None)),
            ];
            for (name, f) in of_class {
                let function = Func::raw(&name.name(), f);
                c.set(name, Val::native(functools::Wrapped { function, to_class: true }));
            }
            c.set(S::model_fields, Val::native(functools::ClassProperty(model_fields)));
            c.set(S::model_fields_set, getter(|a| Ok(fields_set(&this(&a)?.0))));
            c.set(S::model_extra, getter(|a| Ok(this(&a)?.0.get(S::__pydantic_extra__).unwrap_or(Val::None))));
            c
        };
    }
    CLASS.with(Rc::clone)
}

#[allow(non_snake_case)]
pub fn BaseModel() -> Val {
    Val::Class(base_class())
}

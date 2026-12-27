//! Turns models and other values into plain Python values and JSON.

use crate::fields::default_copy;
use crate::model::{Info, fields_set};
use crate::schema::{Kind, Of};
use py::*;
use std::fmt::Write;
use std::rc::Rc;

/// How closely a value must have the type of its field. Only unions ask, to
/// find the right choice; elsewhere a value of another type is written as
/// what it is.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Check {
    None,
    Strict,
    Lax,
}

/// The options of one call.
#[derive(Clone)]
pub struct Dump {
    json: bool,
    /// As the caller wrote it, for the information that serializers get.
    mode: Str,
    include: Val,
    exclude: Val,
    by_alias: Option<bool>,
    exclude_unset: bool,
    exclude_defaults: bool,
    exclude_none: bool,
}

/// Which parts of a value to keep: `None` keeps all.
#[derive(Clone)]
struct Filter {
    include: Val,
    exclude: Val,
}

const ALL: Filter = Filter { include: Val::None, exclude: Val::None };

pub fn error(text: impl Into<Box<str>>) -> Exc {
    Exc(blank(&error_class(), Val::tuple([Val::str(text)])))
}

fn error_class() -> Rc<Class> {
    thread_class!("PydanticSerializationError", "pydantic_core._pydantic_core", T::ValueError)
}

#[allow(non_snake_case)]
pub fn SerializationError() -> Val {
    Val::Class(error_class())
}

/// `Ok(None)`: the value does not have the type that was asked for.
type D = R<Option<Val>>;

fn whole(v: &Val) -> R<bool> {
    Ok(match v {
        Val::Ellipsis | Val::Bool(true) => true,
        v => v.is(&crate::fields::PydanticUndefined()),
    })
}

/// What `filter` says about a key: `None` if nothing, else what it says
/// about the parts of the value.
fn part(filter: &Val, keys: &[Val]) -> R<Option<Val>> {
    let all = Val::from("__all__");
    match filter.plain() {
        Val::Dict(d) => {
            let d = d.map.borrow();
            let mut found = None;
            for k in keys {
                found = found.or(d.get(k)?.cloned());
            }
            match (found, d.get(&all)?.cloned()) {
                (None, all) => Ok(all),
                (one, None) => Ok(one),
                (Some(one), Some(all)) => merged(one, all).map(Some),
            }
        }
        v @ (Val::Set(_) | Val::FrozenSet(_)) => {
            for k in keys.iter().chain([&all]) {
                if contains(&v, k)? {
                    return Ok(Some(Val::Ellipsis));
                }
            }
            Ok(None)
        }
        _ => raise(
            T::TypeError,
            "`include` and `exclude` must be of type `dict[str | int, <recursive>] | set[str | int, ...]`",
        ),
    }
}

fn as_dict(v: &Val) -> R<Dict> {
    match v.plain() {
        Val::Dict(d) => Ok(d.map.borrow().copy()),
        v => {
            let mut d = Dict::new();
            for k in to_vec(&v)? {
                d.insert(k, Val::Ellipsis)?;
            }
            Ok(d)
        }
    }
}

fn merged(one: Val, all: Val) -> R {
    if whole(&one)? || whole(&all)? {
        return Ok(Val::Ellipsis);
    }
    let (mut out, one) = (as_dict(&all)?, as_dict(&one)?);
    for e in one.iter() {
        let v = match out.get(&e.key)?.cloned() {
            Some(old) => merged(e.value.clone(), old)?,
            None => e.value.clone(),
        };
        out.insert(e.key.clone(), v)?;
    }
    Ok(Val::dict(out))
}

impl Filter {
    /// The filter for one part, or `None` to leave it out.
    fn of(&self, keys: &[Val]) -> R<Option<Filter>> {
        let mut next = ALL;
        if !self.exclude.is_none()
            && let Some(v) = part(&self.exclude, keys)?
        {
            if whole(&v)? {
                return Ok(None);
            }
            next.exclude = v;
        }
        if !self.include.is_none() {
            match part(&self.include, keys)? {
                None => return Ok(None),
                Some(v) if whole(&v)? => {}
                Some(v) => next.include = v,
            }
        }
        Ok(Some(next))
    }

    fn at(&self, i: usize, n: usize) -> R<Option<Filter>> {
        if self.include.is_none() && self.exclude.is_none() {
            return Ok(Some(ALL));
        }
        self.of(&[Val::from(i), Val::Int(i as i64 - n as i64)])
    }
}

impl Dump {
    /// Reads the arguments of `model_dump` and the like.
    pub fn new(args: &mut Args) -> R<Dump> {
        let mut d = Dump {
            json: false,
            mode: Str::new("python"),
            include: Val::None,
            exclude: Val::None,
            by_alias: None,
            exclude_unset: false,
            exclude_defaults: false,
            exclude_none: false,
        };
        for (n, v) in std::mem::take(&mut args.kw) {
            match n {
                S::mode => d.mode = str(&v)?,
                S::include => d.include = v,
                S::exclude => d.exclude = v,
                S::by_alias => d.by_alias = if v.is_none() { None } else { Some(truthy(&v)?) },
                S::exclude_unset => d.exclude_unset = truthy(&v)?,
                S::exclude_defaults => d.exclude_defaults = truthy(&v)?,
                S::exclude_none => d.exclude_none = truthy(&v)?,
                S::warnings => {}
                n => {
                    let n = n.name();
                    return raise(T::NotImplementedError, format!("pydantic: the argument {} is not ported", &*n));
                }
            }
        }
        d.json = &*d.mode == "json";
        Ok(d)
    }

    pub fn root(&self, kind: &Kind, v: &Val) -> R {
        let f = Filter { include: self.include.clone(), exclude: self.exclude.clone() };
        self.value(&crate::schema::plain(kind.clone()), v, &f)
    }

    /// A value of a field, or as what it is if it has another type.
    fn value(&self, s: &Of, v: &Val, f: &Filter) -> R {
        match self.typed(s, v, f, Check::None)? {
            Some(v) => Ok(v),
            None => self.infer(v, f),
        }
    }

    fn inner(&self, s: &Of, v: &Val, f: &Filter, check: Check) -> D {
        match self.typed(s, v, f, check)? {
            None if check == Check::None => self.infer(v, f).map(Some),
            r => Ok(r),
        }
    }

    fn typed(&self, s: &Of, v: &Val, f: &Filter, check: Check) -> D {
        let exact = |ok: bool| ok.then(|| v.clone());
        Ok(match &s.kind {
            Kind::Any | Kind::Json => Some(self.infer(v, f)?),
            Kind::None => exact(v.is_none()),
            Kind::Bool => exact(matches!(v, Val::Bool(_))),
            Kind::Float => exact(matches!(v, Val::Float(_))),
            Kind::Int | Kind::Str => {
                let t = if matches!(s.kind, Kind::Int) { T::Int } else { T::Str };
                let same = matches!((t, v), (T::Int, Val::Int(_) | Val::Big(_)) | (T::Str, Val::Str(_)));
                if same {
                    Some(v.clone())
                } else if is_a(v, t) && check != Check::Strict {
                    Some(if self.json { self.upcast(v) } else { v.clone() })
                } else {
                    None
                }
            }
            Kind::Bytes => match v.plain() {
                Val::Bytes(_) => Some(self.infer(v, f)?),
                _ => None,
            },
            Kind::DateTime => match isinstance(v, &pystd::datetime::g__datetime()?)? {
                true => Some(self.infer(v, f)?),
                false => None,
            },
            Kind::Path => match isinstance(v, &pystd::pathlib::g__Path()?)? {
                true => Some(self.infer(v, f)?),
                false => None,
            },
            Kind::Secret => match crate::secret::is_secret(v) {
                true => Some(self.infer(v, f)?),
                false => None,
            },
            Kind::Url(c) | Kind::Instance(c) => match isinstance(v, &Val::Class(c.clone()))? {
                true => Some(self.infer(v, f)?),
                false => None,
            },
            Kind::Enum(c) => match v {
                Val::Obj(o) if Rc::ptr_eq(&o.cls, c) => Some(self.infer(v, f)?),
                _ => None,
            },
            Kind::Literal(all) => {
                let mut found = false;
                for x in all.iter() {
                    found |= x.is(v) || eq(x, v)?;
                }
                if found { Some(self.infer(v, f)?) } else { None }
            }
            Kind::List(item) => match v.plain() {
                Val::List(l) => {
                    let items = l.borrow().clone();
                    self.items(&items, |_| item, f, check)?.map(Val::list)
                }
                _ => None,
            },
            Kind::Set(item) | Kind::FrozenSet(item) => {
                let frozen = matches!(s.kind, Kind::FrozenSet(_));
                let items: Vec<Val> = match v.plain() {
                    Val::Set(x) if !frozen => x.borrow().iter().cloned().collect(),
                    Val::FrozenSet(x) if frozen => x.iter().cloned().collect(),
                    _ => return Ok(None),
                };
                let Some(out) = self.items(&items, |_| item, &ALL, check)? else { return Ok(None) };
                Some(if self.json {
                    Val::list(out)
                } else if frozen {
                    Val::frozenset(Set::from_vals(out)?)
                } else {
                    Val::set(Set::from_vals(out)?)
                })
            }
            Kind::Tuple(items, rest) => match v.plain() {
                Val::Tuple(t) if *rest && !items.is_empty() || t.len() == items.len() => {
                    let last = items.len().saturating_sub(1);
                    let out = self.items(&t, |i| &items[i.min(last)], f, check)?;
                    out.map(|out| if self.json { Val::list(out) } else { Val::tuple(out) })
                }
                _ => None,
            },
            Kind::Dict(key, value) => match v.plain() {
                Val::Dict(d) => {
                    let all: Vec<_> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
                    let mut out = Dict::with_capacity(all.len());
                    for (k, x) in all {
                        let Some(next) = f.of(std::slice::from_ref(&k))? else { continue };
                        let new_key = if self.json {
                            self.key(&k)?
                        } else {
                            match self.inner(key, &k, &ALL, check)? {
                                Some(k) => k,
                                None => return Ok(None),
                            }
                        };
                        match self.inner(value, &x, &next, check)? {
                            Some(x) => out.insert(new_key, x)?,
                            None => return Ok(None),
                        };
                    }
                    Some(Val::dict(out))
                }
                _ => None,
            },
            Kind::Nullable(inner) => {
                if v.is_none() {
                    Some(Val::None)
                } else {
                    self.typed(inner, v, f, check)?
                }
            }
            Kind::Before(_, inner) | Kind::After(_, inner) | Kind::Limit(_, _, inner) => {
                self.typed(inner, v, f, check)?
            }
            Kind::Union(choices) => self.choices(choices.iter(), v, f, check)?,
            Kind::Tagged(name, choices) => {
                let tag = match v.plain() {
                    Val::Dict(d) => d.map.borrow().get(&Val::Str(name.name()))?.cloned(),
                    _ => attr_or(v, *name, Val::Unbound).ok().filter(|v| !matches!(v, Val::Unbound)),
                };
                let mut chosen = None;
                if let Some(tag) = tag {
                    for (t, s) in choices.iter() {
                        if t.is(&tag) || eq(t, &tag)? {
                            chosen = Some(s);
                            break;
                        }
                    }
                }
                match chosen {
                    Some(s) => {
                        let first = if check == Check::None { Check::Strict } else { check };
                        match self.typed(s, v, f, first)? {
                            None if check == Check::None => self.typed(s, v, f, Check::Lax)?,
                            r => r,
                        }
                    }
                    None => self.choices(choices.iter().map(|(_, s)| s), v, f, check)?,
                }
            }
            Kind::Model(c) => {
                let Val::Obj(o) = v else { return Ok(None) };
                let fits = match check {
                    Check::Strict => Rc::ptr_eq(&o.cls, c),
                    Check::Lax => o.cls.is_subclass(c),
                    Check::None => Info::of(&o.cls).is_some(),
                };
                if fits { Some(self.model(c, v, f)?) } else { None }
            }
            Kind::Dataclass(c) => match v {
                Val::Obj(o) if o.cls.is_subclass(c) => Some(self.infer(v, f)?),
                _ => None,
            },
        })
    }

    fn choices<'a>(&self, all: impl Iterator<Item = &'a Of> + Clone, v: &Val, f: &Filter, check: Check) -> D {
        let levels: &[Check] = match check {
            Check::None => &[Check::Strict, Check::Lax],
            Check::Strict => &[Check::Strict],
            Check::Lax => &[Check::Lax],
        };
        for level in levels {
            for s in all.clone() {
                if let Some(v) = self.typed(s, v, f, *level)? {
                    return Ok(Some(v));
                }
            }
        }
        Ok(None)
    }

    fn items<'a>(&self, items: &[Val], s: impl Fn(usize) -> &'a Of, f: &Filter, check: Check) -> R<Option<Vec<Val>>> {
        let mut out = Vec::with_capacity(items.len());
        for (i, x) in items.iter().enumerate() {
            let Some(next) = f.at(i, items.len())? else { continue };
            match self.inner(s(i), x, &next, check)? {
                Some(x) => out.push(x),
                None => return Ok(None),
            }
        }
        Ok(Some(out))
    }

    /// A model through its own serializer, if it has one.
    fn model(&self, class: &Rc<Class>, v: &Val, f: &Filter) -> R {
        let Some(info) = Info::of(class) else { return raise(T::TypeError, "a model is needed") };
        let Some((function, wants_info)) = &info.serializer else { return self.fields(class, &info, v, f) };
        let handler = Val::native(Handler { dump: self.clone(), class: class.clone(), filter: f.clone() });
        let mut args = Args::from([v.clone(), handler]);
        if *wants_info {
            args.push(self.info(f)?);
        }
        let out = call(function, args)?;
        self.infer(&out, &ALL)
    }

    /// What a serializer learns about the call.
    fn info(&self, f: &Filter) -> R {
        let mut d = Dict::new();
        d.insert("mode".into(), Val::Str(self.mode.clone()))?;
        d.insert("include".into(), f.include.clone())?;
        d.insert("exclude".into(), f.exclude.clone())?;
        d.insert("by_alias".into(), self.by_alias.map_or(Val::None, Val::Bool))?;
        d.insert("exclude_unset".into(), self.exclude_unset.into())?;
        d.insert("exclude_defaults".into(), self.exclude_defaults.into())?;
        d.insert("exclude_none".into(), self.exclude_none.into())?;
        d.insert("round_trip".into(), false.into())?;
        d.insert("context".into(), Val::None)?;
        Ok(namespace(d))
    }

    fn fields(&self, class: &Rc<Class>, info: &Info, v: &Val, f: &Filter) -> R {
        let Val::Obj(o) = v else { return raise(T::TypeError, "a model is needed") };
        let by_alias = self.by_alias.or(info.config.serialize_by_alias).unwrap_or(false);
        let set = if self.exclude_unset { Some(fields_set(o)) } else { None };
        let _ = class;
        let mut out = Dict::with_capacity(info.fields.len());
        for field in &info.fields {
            let i = field.info()?;
            let name = Val::Str(field.text.clone());
            if i.exclude {
                continue;
            }
            let Some(x) = o.get(field.name) else { continue };
            if let Some(set) = &set
                && !contains(set, &name)?
            {
                continue;
            }
            let Some(next) = f.of(std::slice::from_ref(&name))? else { continue };
            if self.exclude_none && x.is_none() {
                continue;
            }
            if self.exclude_defaults {
                let default = match (&i.default, &i.factory) {
                    (Val::Unbound, Val::Unbound) => None,
                    (Val::Unbound, make) => Some(call0(make)?),
                    (v, _) => Some(default_copy(v)?),
                };
                if let Some(d) = default
                    && (d.is(&x) || eq(&x, &d)?)
                {
                    continue;
                }
            }
            let x = self.value(&info.schema(field)?, &x, &next)?;
            let key = i.output_alias().filter(|_| by_alias).cloned().map_or(name, Val::Str);
            out.insert(key, x)?;
        }
        if let Some(Val::Dict(extra)) = o.get(S::__pydantic_extra__) {
            for e in extra.map.borrow().iter() {
                if self.exclude_none && e.value.is_none() {
                    continue;
                }
                if let Some(next) = f.of(std::slice::from_ref(&e.key))? {
                    out.insert(e.key.clone(), self.infer(&e.value, &next)?)?;
                }
            }
        }
        for n in &info.computed {
            let name = Val::Str(n.name());
            let Some(next) = f.of(std::slice::from_ref(&name))? else { continue };
            let x = attr(v, *n)?;
            if self.exclude_none && x.is_none() {
                continue;
            }
            out.insert(name, self.infer(&x, &next)?)?;
        }
        Ok(Val::dict(out))
    }

    /// The builtin value inside an instance of a class that derives from it.
    fn upcast(&self, v: &Val) -> Val {
        v.plain()
    }

    /// A key of an object in JSON.
    fn key(&self, k: &Val) -> R {
        Ok(match k {
            Val::Str(_) => k.clone(),
            Val::None => "None".into(),
            Val::Bool(b) => if *b { "true" } else { "false" }.into(),
            Val::Int(_) | Val::Big(_) => Val::Str(str(k)?),
            Val::Float(x) => number(*x).into(),
            Val::Obj(o) if o.cls.on_enum() => self.key(&o.get(S::value).unwrap_or(Val::None))?,
            Val::Tuple(t) => {
                let all = t.iter().map(|x| str(&self.key(x)?)).collect::<R<Vec<_>>>()?;
                all.iter().map(|s| &**s).collect::<Vec<_>>().join(",").into()
            }
            k => match self.infer(k, &ALL)? {
                s @ Val::Str(_) => s,
                _ => return raise(T::TypeError, format!("`{}` not valid as object key", type_name(k))),
            },
        })
    }

    /// Writes a value as what it is.
    fn infer(&self, v: &Val, f: &Filter) -> R {
        let each = |items: &[Val], f: &Filter| -> R<Vec<Val>> {
            let mut out = Vec::with_capacity(items.len());
            for (i, x) in items.iter().enumerate() {
                if let Some(next) = f.at(i, items.len())? {
                    out.push(self.infer(x, &next)?);
                }
            }
            Ok(out)
        };
        Ok(match v {
            Val::None | Val::Bool(_) | Val::Int(_) | Val::Big(_) | Val::Float(_) | Val::Str(_) => v.clone(),
            Val::List(l) => Val::list(each(&l.borrow().clone(), f)?),
            Val::Tuple(t) => {
                let out = each(t, f)?;
                if self.json { Val::list(out) } else { Val::tuple(out) }
            }
            Val::Set(_) | Val::FrozenSet(_) => {
                let out = each(&to_vec(v)?, &ALL)?;
                match v {
                    _ if self.json => Val::list(out),
                    Val::Set(_) => Val::set(Set::from_vals(out)?),
                    _ => Val::frozenset(Set::from_vals(out)?),
                }
            }
            Val::Dict(d) => {
                let all: Vec<_> = d.map.borrow().iter().map(|e| (e.key.clone(), e.value.clone())).collect();
                let mut out = Dict::with_capacity(all.len());
                for (k, x) in all {
                    let Some(next) = f.of(std::slice::from_ref(&k))? else { continue };
                    let k = if self.json { self.key(&k)? } else { self.infer(&k, &ALL)? };
                    out.insert(k, self.infer(&x, &next)?)?;
                }
                Val::dict(out)
            }
            Val::Obj(o) if Info::of(&o.cls).is_some() => self.model(&o.cls, v, f)?,
            Val::Obj(o) if o.cls.on_enum() => {
                if self.json {
                    self.infer(&o.get(S::value).unwrap_or(Val::None), f)?
                } else {
                    v.clone()
                }
            }
            Val::Obj(o) if o.cls.fields.borrow().is_some() && o.cls.payload.get().is_none() => {
                let fields = o.cls.fields.borrow().clone();
                let mut out = Dict::new();
                for g in fields.iter().flat_map(|f| f.all.iter()).filter(|g| !g.init_var) {
                    let name = Val::Str(g.name.name());
                    if let Some(next) = f.of(std::slice::from_ref(&name))? {
                        out.insert(name, self.infer(&attr(v, g.name)?, &next)?)?;
                    }
                }
                Val::dict(out)
            }
            v if !self.json => v.clone(),
            v => self.json_of(v, f)?,
        })
    }

    /// The JSON form of the other types that have one.
    fn json_of(&self, v: &Val, f: &Filter) -> R {
        match v.plain() {
            Val::Bytes(b) => return utf8(&b),
            Val::ByteArray(b) => return utf8(&b.borrow()),
            x if matches!(v, Val::Obj(o) if o.cls.payload.get().is_some()) => return self.infer(&x, f),
            _ => {}
        }
        if let Some(s) = crate::times::shown(v)? {
            return Ok(s.into());
        }
        let text = crate::secret::is_secret(v)
            || matches!(v, Val::Obj(o) if crate::url::is_url(&o.cls))
            || isinstance(v, &pystd::pathlib::g__PurePath()?)?;
        if text {
            return str(v).map(Val::Str);
        }
        if matches!(v, Val::Iter(_)) || v.as_native::<collections::View>().is_some() || is_a(v, T::Deque) {
            let all = to_vec(v)?;
            return self.infer(&Val::list(all), f);
        }
        Err(error(format!("Unable to serialize unknown type: {}", &*repr(&Val::Class(class_of(v)))?)))
    }
}

fn utf8(b: &[u8]) -> R {
    match std::str::from_utf8(b) {
        Ok(s) => Ok(s.into()),
        Err(e) => Err(error(e.to_string())),
    }
}

/// The function that a wrapping serializer gets: writes the model as if it
/// had no serializer.
struct Handler {
    dump: Dump,
    class: Rc<Class>,
    filter: Filter,
}

impl Native for Handler {
    fn class(&self) -> Rc<Class> {
        thread_class!("SerializationCallable", "pydantic_core._pydantic_core")
    }
    fn call(&self, args: Args) -> R {
        let v = &args.pos[0];
        match (Info::of(&self.class), v) {
            (Some(info), Val::Obj(o)) if Info::of(&o.cls).is_some() => {
                self.dump.fields(&self.class, &info, v, &self.filter)
            }
            _ => self.dump.infer(v, &self.filter),
        }
    }
    fn repr(&self) -> R<String> {
        Ok(format!("SerializationCallable(serializer={})", &*self.class.name))
    }
}

/// A finite float with the shortest digits, as `ryu` lays them out.
fn number(x: f64) -> String {
    let mut out = format!("{x:?}");
    if let Some(at) = out.find('e')
        && !out[at + 1..].starts_with('-')
    {
        out.insert(at + 1, '+');
    }
    let a = x.abs();
    // Rust changes to exponents outside of 1e-5..1e16.
    if a != 0.0 && (1e-5..1e-4).contains(&a) {
        out = format!("{x}");
    }
    out
}

/// JSON text; numbers that JSON does not have become `null`.
pub fn text(v: &Val, indent: &Val) -> R<String> {
    write_text(v, indent, false)
}

fn write_text(v: &Val, indent: &Val, constants: bool) -> R<String> {
    let indent = if indent.is_none() { None } else { Some(index_of(indent)?.max(0) as usize) };
    let mut out = String::new();
    write(&mut out, v, indent, 0, constants)?;
    Ok(out)
}

fn write(out: &mut String, v: &Val, indent: Option<usize>, depth: usize, constants: bool) -> R<()> {
    let line = |out: &mut String, depth: usize| {
        if let Some(n) = indent {
            out.push('\n');
            out.extend(std::iter::repeat_n(' ', n * depth));
        }
    };
    match v.plain() {
        Val::None => out.push_str("null"),
        Val::Bool(b) => out.push_str(if b { "true" } else { "false" }),
        Val::Int(n) => write!(out, "{n}").unwrap_or_default(),
        Val::Big(n) => write!(out, "{n}").unwrap_or_default(),
        Val::Float(x) if x.is_finite() => out.push_str(&number(x)),
        Val::Float(x) => out.push_str(match x {
            _ if !constants => "null",
            x if x.is_nan() => "NaN",
            x if x > 0.0 => "Infinity",
            _ => "-Infinity",
        }),
        Val::Str(s) => json::quote(out, &s, false),
        Val::List(l) => {
            out.push('[');
            for (i, x) in l.borrow().iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(out, depth + 1);
                write(out, x, indent, depth + 1, constants)?;
            }
            if !l.borrow().is_empty() {
                line(out, depth);
            }
            out.push(']');
        }
        Val::Dict(d) => {
            out.push('{');
            for (i, e) in d.map.borrow().iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                line(out, depth + 1);
                json::quote(out, &*str(&e.key)?, false);
                out.push_str(if indent.is_some() { ": " } else { ":" });
                write(out, &e.value, indent, depth + 1, constants)?;
            }
            if !d.map.borrow().is_empty() {
                line(out, depth);
            }
            out.push('}');
        }
        v => return Err(error(format!("Unable to serialize unknown type: {}", &*repr(&Val::Class(class_of(&v)))?))),
    }
    Ok(())
}

/// Splits off what only the functions below know.
fn plain_dump(args: &mut Args) -> R<Dump> {
    args.kw.push((S::mode, "json".into()));
    Dump::new(args)
}

pub fn to_jsonable_python(mut args: Args) -> R {
    let d = plain_dump(&mut args)?;
    d.root(&Kind::Any, &args.pos[0])
}

pub fn to_json(mut args: Args) -> R {
    let indent = args.take(S::indent).unwrap_or(Val::None);
    let d = plain_dump(&mut args)?;
    let v = d.root(&Kind::Any, &args.pos[0])?;
    Ok(Val::bytes(write_text(&v, &indent, true)?))
}

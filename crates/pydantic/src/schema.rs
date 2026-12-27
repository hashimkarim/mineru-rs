//! What an annotation asks of a value.

use crate::fields::{FieldInfo, Limits};
use crate::model::{Config, Info};
use py::*;
use std::rc::Rc;

/// A function of the user that sees a value before or after its type does.
#[derive(Clone)]
pub struct Hook {
    pub function: Val,
    /// The class for class methods.
    pub class: Option<Val>,
    /// Whether it wants a `ValidationInfo` too.
    pub info: bool,
    pub name: Str,
}

#[derive(Clone)]
pub enum Kind {
    Any,
    None,
    Bool,
    Int,
    Float,
    Str,
    Bytes,
    DateTime,
    List(Of),
    Set(Of),
    FrozenSet(Of),
    /// The item that may repeat, if any, is the last.
    Tuple(Vec<Of>, bool),
    Dict(Of, Of),
    Literal(Rc<Vec<Val>>),
    Enum(Rc<Class>),
    Instance(Rc<Class>),
    Path,
    Secret,
    Url(Rc<Class>),
    Json,
    Nullable(Of),
    Union(Vec<Of>),
    /// The field that tells the choices apart, and the values for each.
    Tagged(Sym, Rc<Vec<(Val, Of)>>),
    Model(Rc<Class>),
    Dataclass(Rc<Class>),
    Before(Hook, Of),
    After(Hook, Of),
    /// A limit on a type that does not know it.
    Limit(&'static str, Val, Of),
}

#[derive(Clone)]
pub struct Schema {
    pub kind: Kind,
    pub strict: bool,
    pub finite: bool,
    pub limits: Limits,
    pub pattern: Option<Rc<regex::Regex>>,
    /// Whether this is a model inside of its own definition.
    pub inside: bool,
}

pub type Of = Rc<Schema>;

pub fn plain(kind: Kind) -> Of {
    Rc::new(Schema { kind, strict: false, finite: false, limits: Limits::default(), pattern: None, inside: false })
}

const PATH: &str = "lax-or-strict[lax=union[json-or-python[json=function-after[path_validator(), str],python=is-instance[Path]],function-after[path_validator(), str]],strict=json-or-python[json=function-after[path_validator(), str],python=is-instance[Path]]]";
const SECRET: &str = "lax-or-strict[lax=json-or-python[json=function-after[SecretStr(), str],python=union[is-instance[SecretStr],function-after[SecretStr(), str]]],strict=json-or-python[json=function-after[SecretStr(), str],python=union[is-instance[SecretStr],function-after[SecretStr(), str]]]]";

pub fn joined(values: &[Val], by: &str) -> String {
    values.iter().map(|v| repr(v).map_or_else(|_| String::new(), |s| s.to_string())).collect::<Vec<_>>().join(by)
}

impl Schema {
    fn limited(&self) -> bool {
        !self.limits.is_empty() || self.pattern.is_some()
    }

    /// The name in the places of errors.
    pub fn name(&self) -> String {
        let all = |v: &[Of]| v.iter().map(|s| s.name()).collect::<Vec<_>>();
        match &self.kind {
            Kind::Any => "any".into(),
            Kind::None => "none".into(),
            Kind::Bool => "bool".into(),
            Kind::Int => if self.limited() { "constrained-int" } else { "int" }.into(),
            Kind::Float => if self.limited() { "constrained-float" } else { "float" }.into(),
            Kind::Str => if self.limited() { "constrained-str" } else { "str" }.into(),
            Kind::Bytes => if self.limited() { "constrained-bytes" } else { "bytes" }.into(),
            Kind::DateTime => "datetime".into(),
            Kind::List(s) => format!("list[{}]", s.name()),
            Kind::Set(s) => format!("set[{}]", s.name()),
            Kind::FrozenSet(s) => format!("frozenset[{}]", s.name()),
            Kind::Tuple(s, rest) => format!("tuple[{}{}]", all(s).join(", "), if *rest { ", ..." } else { "" }),
            Kind::Dict(k, v) => format!("dict[{},{}]", k.name(), v.name()),
            Kind::Literal(v) => format!("literal[{}]", joined(v, ",")),
            Kind::Enum(c) => {
                let kind = match c.payload.get() {
                    Some(T::Int) => "int-enum",
                    Some(T::Str) => "str-enum",
                    Some(T::Float) => "float-enum",
                    _ => "enum",
                };
                format!("{kind}[{}]", &*c.qualname)
            }
            Kind::Instance(c) => format!("is-instance[{}]", &*c.qualname),
            Kind::Path => PATH.into(),
            Kind::Secret => SECRET.into(),
            Kind::Url(_) => "function-wrap[wrap_val()]".into(),
            Kind::Json => {
                "json-or-python[json=any,python=tagged-union[list[...],dict[str,...],str,bool,int,float,none]]".into()
            }
            Kind::Nullable(s) => format!("nullable[{}]", s.name()),
            Kind::Union(s) => format!("union[{}]", all(s).join(",")),
            Kind::Tagged(_, choices) => {
                let mut seen: Vec<&Of> = vec![];
                for (_, s) in choices.iter() {
                    if !seen.iter().any(|x| Rc::ptr_eq(x, s)) || !matches!(s.kind, Kind::Tagged(..)) {
                        seen.push(s);
                    }
                }
                format!("tagged-union[{}]", seen.iter().map(|s| s.name()).collect::<Vec<_>>().join(","))
            }
            Kind::Model(c) => {
                let mut name = c.name.to_string();
                if let Some(info) = Info::of(c) {
                    // The library wraps a model that contains itself twice.
                    let twice = !self.inside && !info.after.is_empty() && contains(c);
                    for h in info.after.iter().chain(info.after.iter().filter(|_| twice)) {
                        name = format!("function-after[{}(), {name}]", &*h.name);
                    }
                }
                name
            }
            Kind::Dataclass(c) => c.name.to_string(),
            Kind::Before(h, s) => format!("function-before[{}(), {}]", &*h.name, s.name()),
            Kind::After(h, s) => format!("function-after[{}(), {}]", &*h.name, s.name()),
            Kind::Limit(n, _, s) => {
                let function = match *n {
                    "gt" => "greater_than_validator",
                    "ge" => "greater_than_or_equal_validator",
                    "lt" => "less_than_validator",
                    "le" => "less_than_or_equal_validator",
                    "min_length" => "min_length_validator",
                    "max_length" => "max_length_validator",
                    _ => "forbid_inf_nan_check",
                };
                format!("function-after[{function}(), {}]", s.name())
            }
        }
    }
}

/// Whether a model has a field that can hold the same model.
fn contains(c: &Rc<Class>) -> bool {
    fn walk(s: &Of, c: &Rc<Class>, seen: &mut Vec<Rc<Class>>) -> bool {
        match &s.kind {
            Kind::List(s) | Kind::Set(s) | Kind::FrozenSet(s) | Kind::Nullable(s) => walk(s, c, seen),
            Kind::Before(_, s) | Kind::After(_, s) | Kind::Limit(_, _, s) => walk(s, c, seen),
            Kind::Dict(k, v) => walk(k, c, seen) || walk(v, c, seen),
            Kind::Tuple(all, _) | Kind::Union(all) => all.iter().any(|s| walk(s, c, seen)),
            Kind::Tagged(_, all) => all.iter().any(|(_, s)| walk(s, c, seen)),
            Kind::Model(d) => Rc::ptr_eq(c, d) || fields(d, c, seen),
            _ => false,
        }
    }
    fn fields(d: &Rc<Class>, c: &Rc<Class>, seen: &mut Vec<Rc<Class>>) -> bool {
        if seen.iter().any(|x| Rc::ptr_eq(x, d)) {
            return false;
        }
        seen.push(d.clone());
        let Some(info) = Info::of(d) else { return false };
        info.fields.iter().any(|f| info.schema(f).is_ok_and(|s| walk(&s, c, seen)))
    }
    fields(c, c, &mut vec![])
}

fn unsupported<X>(what: &str) -> R<X> {
    raise(T::NotImplementedError, format!("pydantic: {what} is not ported"))
}

/// Reads an annotation. `owner` is the class it stands in, whose module
/// knows the names in strings.
pub fn build(t: &Val, config: &Config, owner: Option<&Rc<Class>>) -> R<Of> {
    let go = |t: &Val| build(t, config, owner);
    let make = |kind: Kind| {
        let mut s = Schema {
            kind,
            strict: config.strict,
            finite: false,
            limits: Limits::default(),
            pattern: None,
            inside: false,
        };
        if matches!(s.kind, Kind::Float) {
            s.finite = !config.inf_nan;
        }
        Rc::new(s)
    };
    let any = || plain(Kind::Any);
    match t {
        Val::None => return Ok(make(Kind::None)),
        Val::Str(name) => {
            let class = Info::named(name, owner);
            return match class {
                Some(c) => go(&Val::Class(c)),
                None => raise(T::NameError, format!("name '{}' is not defined", &**name)),
            };
        }
        Val::Class(c) => {
            if let Some(t) = c.builtin {
                return Ok(make(match t {
                    T::Object => Kind::Any,
                    T::Int => Kind::Int,
                    T::Bool => Kind::Bool,
                    T::Float => Kind::Float,
                    T::Str => Kind::Str,
                    T::Bytes => Kind::Bytes,
                    T::NoneType => Kind::None,
                    T::List => Kind::List(any()),
                    T::Set => Kind::Set(any()),
                    T::FrozenSet => Kind::FrozenSet(any()),
                    T::Tuple => Kind::Tuple(vec![any()], true),
                    T::Dict => Kind::Dict(any(), any()),
                    t => return unsupported(&format!("the type {t:?}")),
                }));
            }
            if Info::of(c).is_some() {
                let inside = owner.is_some_and(|o| Rc::ptr_eq(o, c));
                return Ok(Rc::new(Schema { inside, ..Schema::clone(&plain(Kind::Model(c.clone()))) }));
            }
            if c.on_enum() {
                return Ok(make(Kind::Enum(c.clone())));
            }
            if crate::url::is_url(c) {
                return Ok(make(Kind::Url(c.clone())));
            }
            if c.fields.borrow().is_some() {
                return Ok(plain(Kind::Dataclass(c.clone())));
            }
            return Ok(make(match (&*c.module, &*c.name) {
                ("pathlib" | "pathlib._local", "Path") => Kind::Path,
                ("datetime", "datetime") => Kind::DateTime,
                ("pydantic.types", "SecretStr") => Kind::Secret,
                _ if config.arbitrary => Kind::Instance(c.clone()),
                _ => {
                    return raise(
                        T::TypeError,
                        format!(
                            "Unable to generate pydantic-core schema for {}. Set `arbitrary_types_allowed=True` in the model_config to ignore this error",
                            &*repr(t)?
                        ),
                    );
                }
            }));
        }
        _ => {}
    }
    if let Some(s) = t.as_native::<typing::Special>() {
        return match &*s.0 {
            "Any" => Ok(any()),
            "JsonValue" => Ok(plain(Kind::Json)),
            other => unsupported(&format!("typing.{other}")),
        };
    }
    if let Some(u) = t.as_native::<typing::Union>() {
        return union(&u.0, config, owner);
    }
    let Some(a) = t.as_native::<typing::Alias>() else {
        return unsupported(&format!("the annotation {}", &*repr(t)?));
    };
    if let Val::Class(c) = &a.origin {
        let arg = |i: usize| a.args.get(i).map_or(Ok(any()), go);
        return Ok(make(match c.builtin {
            Some(T::List) => Kind::List(arg(0)?),
            Some(T::Set) => Kind::Set(arg(0)?),
            Some(T::FrozenSet) => Kind::FrozenSet(arg(0)?),
            Some(T::Dict) => Kind::Dict(arg(0)?, arg(1)?),
            Some(T::Tuple) => match &a.args[..] {
                [t, Val::Ellipsis] => Kind::Tuple(vec![go(t)?], true),
                all => Kind::Tuple(all.iter().map(go).collect::<R<_>>()?, false),
            },
            _ => return unsupported(&format!("the annotation {}", &*repr(t)?)),
        }));
    }
    match a.origin.as_native::<typing::Special>().map(|s| s.0.to_string()).as_deref() {
        Some("Annotated") => {
            let mut s = go(&a.args[0])?;
            for m in a.args.iter().skip(1) {
                if let Some(f) = m.as_native::<FieldInfo>() {
                    s = apply(&s, &f.limits, f.discriminator)?;
                }
            }
            Ok(s)
        }
        Some("Literal") => Ok(plain(Kind::Literal(Rc::new(literal_values(&a.args))))),
        _ => unsupported(&format!("the annotation {}", &*repr(t)?)),
    }
}

/// The values of a `Literal`, with those of literals inside it.
fn literal_values(args: &[Val]) -> Vec<Val> {
    let mut out = vec![];
    for v in args {
        match v.as_native::<typing::Alias>() {
            Some(a) => out.extend(literal_values(&a.args)),
            None => out.push(v.clone()),
        }
    }
    out
}

fn union(args: &[Val], config: &Config, owner: Option<&Rc<Class>>) -> R<Of> {
    fn flat(args: &[Val], out: &mut Vec<Val>) -> R<()> {
        for t in args {
            if let Some(u) = t.as_native::<typing::Union>() {
                flat(&u.0, out)?;
                continue;
            }
            let mut known = false;
            for x in out.iter() {
                known |= x.is(t) || eq(x, t)?;
            }
            if !known {
                out.push(t.clone());
            }
        }
        Ok(())
    }
    let mut all = vec![];
    flat(args, &mut all)?;
    let is_none = |t: &Val| t.is_none() || matches!(t, Val::Class(c) if c.builtin == Some(T::NoneType));
    let mut choices = all.iter().filter(|t| !is_none(t)).map(|t| build(t, config, owner)).collect::<R<Vec<_>>>()?;
    let nullable = choices.len() < all.len();
    let s = match choices.len() {
        0 => return Ok(plain(Kind::None)),
        1 => choices.remove(0),
        _ => plain(Kind::Union(choices)),
    };
    Ok(if nullable { plain(Kind::Nullable(s)) } else { s })
}

/// Puts the limits of a `Field` on a schema.
pub fn apply(s: &Of, limits: &Limits, discriminator: Option<Sym>) -> R<Of> {
    if limits.is_empty() && discriminator.is_none() {
        return Ok(s.clone());
    }
    let mut new = Schema::clone(s);
    if let Kind::Nullable(inner) = &s.kind {
        new.kind = Kind::Nullable(apply(inner, limits, discriminator)?);
        return Ok(Rc::new(new));
    }
    if let Some(name) = discriminator {
        let mut choices = vec![];
        match &s.kind {
            Kind::Union(all) => {
                for c in all {
                    tags(c, name, c, &mut choices)?;
                }
            }
            _ => tags(s, name, s, &mut choices)?,
        }
        new.kind = Kind::Tagged(name, Rc::new(choices));
    }
    for (name, value) in &limits.0 {
        let fits = match *name {
            "gt" | "ge" | "lt" | "le" | "multiple_of" => matches!(new.kind, Kind::Int | Kind::Float),
            "min_length" | "max_length" => matches!(
                new.kind,
                Kind::Str
                    | Kind::Bytes
                    | Kind::List(_)
                    | Kind::Set(_)
                    | Kind::FrozenSet(_)
                    | Kind::Dict(..)
                    | Kind::Tuple(..)
            ),
            "strict" => {
                new.strict = truthy(value)?;
                continue;
            }
            "allow_inf_nan" => {
                if matches!(new.kind, Kind::Float) {
                    new.finite = !truthy(value)?;
                    continue;
                }
                if truthy(value)? {
                    continue;
                }
                false
            }
            "pattern" => {
                if !matches!(new.kind, Kind::Str) {
                    return unsupported("a pattern on something else than str");
                }
                let text = str(value)?;
                match regex::Regex::new(&text) {
                    Ok(r) => new.pattern = Some(Rc::new(r)),
                    Err(e) => return raise(T::ValueError, e.to_string()),
                }
                new.limits.0.push(("pattern", value.clone()));
                continue;
            }
            other => return unsupported(&format!("Field({other}=...)")),
        };
        if fits {
            let value = if matches!(new.kind, Kind::Float) && !matches!(value, Val::Float(_)) {
                Val::Float(py::builtins::to_f64(value)?)
            } else {
                value.clone()
            };
            new.limits.0.push((name, value));
        } else {
            new = Schema::clone(&plain(Kind::Limit(name, value.clone(), Rc::new(new))));
        }
    }
    Ok(Rc::new(new))
}

/// Finds the values of the field `name` that lead to `target`.
fn tags(s: &Of, name: Sym, target: &Of, out: &mut Vec<(Val, Of)>) -> R<()> {
    match &s.kind {
        Kind::Model(c) => {
            let field = Info::of(c).map(|i| i.field(name)).transpose()?.flatten();
            let Some(field) = field else {
                return raise(
                    T::TypeError,
                    format!("Model '{}' needs a discriminator field for key '{}'", &*c.name, &*name.name()),
                );
            };
            literal_of(&field, &mut |v| {
                out.push((v.clone(), target.clone()));
                Ok(())
            })
        }
        Kind::Tagged(_, inner) => {
            for (v, _) in inner.iter() {
                out.push((v.clone(), target.clone()));
            }
            Ok(())
        }
        Kind::Union(all) => all.iter().try_for_each(|c| tags(c, name, c, out)),
        Kind::Before(_, s) | Kind::After(_, s) | Kind::Nullable(s) | Kind::Limit(_, _, s) => tags(s, name, target, out),
        _ => raise(T::TypeError, format!("'{}' is not a valid discriminated union variant", s.name())),
    }
}

fn literal_of(s: &Of, put: &mut dyn FnMut(&Val) -> R<()>) -> R<()> {
    match &s.kind {
        Kind::Literal(values) => values.iter().try_for_each(put),
        Kind::Enum(c) => enums::members(c).iter().try_for_each(put),
        Kind::Union(all) => all.iter().try_for_each(|c| literal_of(c, put)),
        Kind::Before(_, s) | Kind::After(_, s) | Kind::Nullable(s) => literal_of(s, put),
        _ => raise(T::TypeError, "a discriminator needs to be of type `Literal`"),
    }
}

/// The text for an error, by its type.
pub fn known(kind: &str, json: bool) -> &'static str {
    match kind {
        "missing" => "Field required",
        "none_required" => {
            if json {
                "Input should be null"
            } else {
                "Input should be None"
            }
        }
        "list_type" | "tuple_type" | "set_type" | "frozen_set_type" if json => "Input should be a valid array",
        "dict_type" | "model_attributes_type" if json => "Input should be an object",
        "list_type" => "Input should be a valid list",
        "tuple_type" => "Input should be a valid tuple",
        "set_type" => "Input should be a valid set",
        "frozen_set_type" => "Input should be a valid frozenset",
        "set_item_not_hashable" => "Set items should be hashable",
        "dict_type" => "Input should be a valid dictionary",
        "model_attributes_type" => "Input should be a valid dictionary or object to extract fields from",
        "frozen_field" => "Field is frozen",
        "frozen_instance" => "Instance is frozen",
        "extra_forbidden" => "Extra inputs are not permitted",
        "invalid_key" => "Keys should be strings",
        "finite_number" => "Input should be a finite number",
        "string_type" => "Input should be a valid string",
        "string_unicode" => "Input should be a valid string, unable to parse raw data as a unicode string",
        "bool_type" => "Input should be a valid boolean",
        "bool_parsing" => "Input should be a valid boolean, unable to interpret input",
        "int_type" => "Input should be a valid integer",
        "int_parsing" => "Input should be a valid integer, unable to parse string as an integer",
        "int_from_float" => "Input should be a valid integer, got a number with a fractional part",
        "int_parsing_size" => "Unable to parse input string as an integer, exceeded maximum size",
        "float_type" => "Input should be a valid number",
        "float_parsing" => "Input should be a valid number, unable to parse string as a number",
        "bytes_type" => "Input should be a valid bytes",
        "datetime_type" => "Input should be a valid datetime",
        "url_type" => "URL input should be a string or URL",
        "arguments_type" => "Arguments must be a tuple, list or a dictionary",
        "unexpected_keyword_argument" => "Unexpected keyword argument",
        "unexpected_positional_argument" => "Unexpected positional argument",
        "multiple_argument_values" => "Got multiple values for argument",
        "json_type" => "JSON input should be string, bytes or bytearray",
        _ => "Invalid input",
    }
}

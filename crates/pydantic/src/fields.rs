//! `Field(...)` and what is known about each field of a model.

use py::*;
use std::rc::Rc;

/// Limits on a value, in the order in which they were given.
#[derive(Clone, Default)]
pub struct Limits(pub Vec<(&'static str, Val)>);

impl Limits {
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    pub fn get(&self, name: &str) -> Option<&Val> {
        self.0.iter().rev().find(|(n, _)| *n == name).map(|(_, v)| v)
    }

    pub fn count(&self, name: &str) -> Option<usize> {
        match self.get(name)? {
            Val::Int(n) => usize::try_from(*n).ok(),
            _ => None,
        }
    }
}

#[derive(Clone)]
pub struct FieldInfo {
    /// Without the metadata of `Annotated`.
    pub annotation: Val,
    /// `Unbound` if there is none.
    pub default: Val,
    pub factory: Val,
    pub alias: Option<Str>,
    pub validation_alias: Option<Str>,
    pub serialization_alias: Option<Str>,
    pub title: Val,
    pub description: Val,
    pub examples: Val,
    pub json_schema_extra: Val,
    pub exclude: bool,
    pub repr: bool,
    pub frozen: bool,
    pub validate_default: bool,
    pub discriminator: Option<Sym>,
    pub limits: Limits,
}

impl Default for FieldInfo {
    fn default() -> FieldInfo {
        FieldInfo {
            annotation: Val::Unbound,
            default: Val::Unbound,
            factory: Val::Unbound,
            alias: None,
            validation_alias: None,
            serialization_alias: None,
            title: Val::None,
            description: Val::None,
            examples: Val::None,
            json_schema_extra: Val::None,
            exclude: false,
            repr: true,
            frozen: false,
            validate_default: false,
            discriminator: None,
            limits: Limits::default(),
        }
    }
}

struct Undefined;

impl Native for Undefined {
    fn class(&self) -> Rc<Class> {
        thread_class!("PydanticUndefinedType", "pydantic_core._pydantic_core")
    }
    fn repr(&self) -> R<String> {
        Ok("PydanticUndefined".into())
    }
}

#[allow(non_snake_case)]
pub fn PydanticUndefined() -> Val {
    thread_local! {
        static VALUE: Val = Val::native(Undefined);
    }
    VALUE.with(Val::clone)
}

const LIMITS: [&str; 10] =
    ["gt", "ge", "lt", "le", "multiple_of", "min_length", "max_length", "pattern", "strict", "allow_inf_nan"];

impl FieldInfo {
    pub fn required(&self) -> bool {
        matches!((&self.default, &self.factory), (Val::Unbound, Val::Unbound))
    }

    /// The name of the field in inputs, if it is not its own.
    pub fn input_alias(&self) -> Option<&Str> {
        self.validation_alias.as_ref().or(self.alias.as_ref())
    }

    pub fn output_alias(&self) -> Option<&Str> {
        self.serialization_alias.as_ref().or(self.alias.as_ref())
    }

    /// A field with an annotation and, maybe, what was assigned to it.
    pub fn new(annotation: Val, assigned: Option<&Val>) -> FieldInfo {
        let mut f = FieldInfo::default();
        let mut annotation = annotation;
        if let Some(a) = annotation.as_native::<typing::Alias>()
            && typing::is_annotated(a)
        {
            for m in a.args.iter().skip(1) {
                if let Some(other) = m.as_native::<FieldInfo>() {
                    f.merge(other);
                }
            }
            let inner = a.args[0].clone();
            annotation = inner;
        }
        match assigned {
            Some(v) => match v.as_native::<FieldInfo>() {
                Some(other) => f.merge(other),
                None => {
                    f.default = v.clone();
                    f.factory = Val::Unbound;
                }
            },
            None => {}
        }
        f.annotation = annotation;
        f
    }

    /// Takes over what `other` says.
    fn merge(&mut self, other: &FieldInfo) {
        if !other.required() {
            self.default = other.default.clone();
            self.factory = other.factory.clone();
        }
        for (mine, theirs) in [
            (&mut self.alias, &other.alias),
            (&mut self.validation_alias, &other.validation_alias),
            (&mut self.serialization_alias, &other.serialization_alias),
        ] {
            if theirs.is_some() {
                *mine = theirs.clone();
            }
        }
        for (mine, theirs) in [
            (&mut self.title, &other.title),
            (&mut self.description, &other.description),
            (&mut self.examples, &other.examples),
            (&mut self.json_schema_extra, &other.json_schema_extra),
        ] {
            if !theirs.is_none() {
                *mine = theirs.clone();
            }
        }
        self.exclude |= other.exclude;
        self.repr &= other.repr;
        self.frozen |= other.frozen;
        self.validate_default |= other.validate_default;
        self.discriminator = other.discriminator.or(self.discriminator);
        self.limits.0.extend(other.limits.0.iter().cloned());
    }
}

/// `Field(...)`
#[allow(non_snake_case)]
pub fn Field(mut args: Args) -> R {
    let mut f = FieldInfo::default();
    if let Some(v) = args.pos.first().cloned().or_else(|| args.take(S::default))
        && !matches!(v, Val::Ellipsis)
        && !v.is(&PydanticUndefined())
    {
        f.default = v;
    }
    for (name, v) in args.kw {
        let shown = name.name();
        if let Some(limit) = LIMITS.iter().find(|n| **n == &*shown) {
            if !v.is_none() {
                f.limits.0.push((limit, v));
            }
            continue;
        }
        let text = |v: &Val| if v.is_none() { Ok(None) } else { str(v).map(Some) };
        match &*shown {
            "default_factory" if v.is_none() => {}
            "default_factory" => f.factory = v,
            "alias" => f.alias = text(&v)?,
            "validation_alias" => {
                if !matches!(v, Val::Str(_) | Val::None) {
                    return raise(T::NotImplementedError, "pydantic: AliasPath and AliasChoices are not ported");
                }
                f.validation_alias = text(&v)?;
            }
            "serialization_alias" => f.serialization_alias = text(&v)?,
            "title" => f.title = v,
            "description" => f.description = v,
            "examples" => f.examples = v,
            "json_schema_extra" => f.json_schema_extra = v,
            "exclude" => f.exclude = truthy(&v)?,
            "repr" => f.repr = truthy(&v)?,
            "frozen" => f.frozen = truthy(&v)?,
            "validate_default" => f.validate_default = truthy(&v)?,
            "discriminator" => f.discriminator = text(&v)?.map(|s| Sym::new(&s)),
            other => return raise(T::NotImplementedError, format!("pydantic: Field({other}=...) is not ported")),
        }
    }
    Ok(Val::native(f))
}

/// A type with one limit, such as `PositiveInt`.
pub fn limited(t: T, limit: &'static str, value: Val) -> Val {
    let f = FieldInfo { limits: Limits(vec![(limit, value)]), ..Default::default() };
    typing::annotated(tval(t), Val::native(f))
}

impl Native for FieldInfo {
    fn class(&self) -> Rc<Class> {
        thread_class!("FieldInfo", "pydantic.fields")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        let text = |s: &Option<Str>| s.clone().map_or(Val::None, Val::Str);
        Ok(Some(match name {
            S::annotation => match &self.annotation {
                Val::Unbound | Val::None => tval(T::NoneType),
                v => v.clone(),
            },
            S::default => match &self.default {
                Val::Unbound => PydanticUndefined(),
                v => v.clone(),
            },
            S::default_factory => match &self.factory {
                Val::Unbound => Val::None,
                v => v.clone(),
            },
            S::alias => text(&self.alias),
            S::validation_alias => text(&self.validation_alias.clone().or(self.alias.clone())),
            S::serialization_alias => text(&self.serialization_alias.clone().or(self.alias.clone())),
            S::title => self.title.clone(),
            S::description => self.description.clone(),
            S::examples => self.examples.clone(),
            S::json_schema_extra => self.json_schema_extra.clone(),
            S::discriminator => self.discriminator.map_or(Val::None, |s| Val::Str(s.name())),
            S::exclude => {
                if self.exclude {
                    Val::Bool(true)
                } else {
                    Val::None
                }
            }
            S::repr => self.repr.into(),
            _ => return Ok(None),
        }))
    }
    fn methods(&self) -> &'static [&'static str] {
        &["is_required", "get_default"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        Ok(match name {
            S::is_required => Some(self.required().into()),
            S::get_default => {
                let make = args.take(S::call_default_factory).map_or(Ok(false), |v| truthy(&v))?;
                Some(match (&self.factory, &self.default) {
                    (Val::Unbound, Val::Unbound) => PydanticUndefined(),
                    (Val::Unbound, v) => default_copy(v)?,
                    (f, _) if make => call0(f)?,
                    _ => Val::None,
                })
            }
            _ => None,
        })
    }
    fn repr(&self) -> R<String> {
        let shown = match &self.annotation {
            Val::Class(c) => c.name.to_string(),
            Val::Unbound | Val::None => "NoneType".into(),
            v => repr(v)?.to_string(),
        };
        let mut out =
            format!("FieldInfo(annotation={shown}, required={}", if self.required() { "True" } else { "False" });
        if !matches!(self.default, Val::Unbound) {
            out.push_str(&format!(", default={}", &*repr(&self.default)?));
        }
        out.push(')');
        Ok(out)
    }
}

/// Defaults that could be changed are copied for every use.
pub fn default_copy(v: &Val) -> R {
    match v {
        Val::List(_) | Val::Dict(_) | Val::Set(_) | Val::ByteArray(_) => copy::deep(v),
        Val::Obj(o) if !o.cls.on_enum() && hash_of(v).is_err() => copy::deep(v),
        v => Ok(v.clone()),
    }
}

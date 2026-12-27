//! `AnyUrl` and its variants. The text is parsed again for each part that is
//! asked for, which happens rarely.

use crate::errors::{Bad, V, bad, bad_with, exception, getter};
use crate::validate::{Exact, State, text};
use py::*;
use std::rc::Rc;
use url::Url;

struct Variant {
    class: Rc<Class>,
    schemes: &'static [&'static str],
    longest: Option<usize>,
}

const HTTP: &[&str] = &["http", "https"];

fn url_of(args: &Args) -> R<Url> {
    if let Some(Val::Obj(o)) = args.pos.first()
        && let Some(Val::Str(s)) = o.get(S::_url)
        && let Ok(u) = Url::parse(&s)
    {
        return Ok(u);
    }
    raise(T::TypeError, "a URL is needed")
}

fn shown(args: &Args) -> R<Val> {
    match args.pos.first() {
        Some(Val::Obj(o)) => Ok(o.get(S::_url).unwrap_or(Val::None)),
        _ => raise(T::TypeError, "a URL is needed"),
    }
}

fn part(s: Option<&str>) -> Val {
    s.filter(|s| !s.is_empty()).map_or(Val::None, Val::from)
}

thread_local! {
    static VARIANTS: [Variant; 3] = {
        let base = Class::native("AnyUrl", "pydantic.networks", vec![]);
        base.make.set(Some(make));
        let parts: [(Sym, fn(Args) -> R); 8] = [
            (S::scheme, |a| Ok(url_of(&a)?.scheme().into())),
            (S::username, |a| Ok(part(Some(url_of(&a)?.username())))),
            (S::password, |a| Ok(part(url_of(&a)?.password()))),
            (S::host, |a| Ok(part(url_of(&a)?.host_str()))),
            (S::port, |a| Ok(url_of(&a)?.port_or_known_default().map(i64::from).into())),
            (S::path, |a| Ok(part(Some(url_of(&a)?.path())))),
            (S::query, |a| Ok(url_of(&a)?.query().map_or(Val::None, Val::from))),
            (S::fragment, |a| Ok(url_of(&a)?.fragment().map_or(Val::None, Val::from))),
        ];
        for (name, f) in parts {
            base.set(name, getter(f));
        }
        let methods: [(Sym, fn(Args) -> R); 7] = [
            (S::__str__, |a| shown(&a)),
            (S::encoded_string, |a| shown(&a)),
            (S::__repr__, |a| Ok(format!("{}({})", type_name(&a.pos[0]), &*repr(&shown(&a)?)?).into())),
            (S::__len__, |a| Ok(len(&shown(&a)?)?.into())),
            (S::__hash__, |a| hash_of(&shown(&a)?).map(Val::Int)),
            (S::__eq__, |a| same(&a)),
            (S::__deepcopy__, |a| Ok(a.pos[0].clone())),
        ];
        for (name, f) in methods {
            base.set(name, Func::method(&name.name(), f));
        }
        let derived = |name: &str| Class::native(name, "pydantic.networks", vec![base.clone()]);
        [
            Variant { class: base.clone(), schemes: &[], longest: None },
            Variant { class: derived("AnyHttpUrl"), schemes: HTTP, longest: None },
            Variant { class: derived("HttpUrl"), schemes: HTTP, longest: Some(2083) },
        ]
    };
}

fn same(args: &Args) -> R {
    if !Rc::ptr_eq(&class_of(&args.pos[0]), &class_of(&args.pos[1])) {
        return Ok(Val::NotImplemented);
    }
    let other = Args::from([args.pos[1].clone()]);
    eq_v(&shown(args)?, &shown(&other)?)
}

fn variant(i: usize) -> Val {
    VARIANTS.with(|v| Val::Class(v[i].class.clone()))
}

#[allow(non_snake_case)]
pub fn AnyUrl() -> Val {
    variant(0)
}
#[allow(non_snake_case)]
pub fn AnyHttpUrl() -> Val {
    variant(1)
}
#[allow(non_snake_case)]
pub fn HttpUrl() -> Val {
    variant(2)
}

pub fn is_url(c: &Rc<Class>) -> bool {
    VARIANTS.with(|v| c.is_subclass(&v[0].class))
}

fn make(class: &Rc<Class>, args: Args) -> R {
    let [v] = args.bind(&class.name, ["url"], 1)?;
    let st = &mut State::new(None, false);
    validate(class, &v, false, false, st).map_err(|b| exception(b, "function-wrap[wrap_val()]", false))
}

pub fn validate(class: &Rc<Class>, v: &Val, strict: bool, json: bool, st: &mut State) -> V {
    let mut source = v.clone();
    if let Val::Obj(o) = v {
        if o.cls.is_subclass(class) {
            return Ok(v.clone());
        }
        if is_url(&o.cls) {
            source = o.get(S::_url).unwrap_or(Val::None);
        }
    }
    let quiet = &mut State::new(None, st.json);
    let s = match text(&source, strict, json, quiet) {
        Ok(s) => s,
        Err(Bad::Lines(_)) => return Err(bad("url_type", json, &source)),
        Err(e) => return Err(e),
    };
    let (schemes, longest) = VARIANTS.with(|all| {
        let known = all.iter().rev().find(|k| class.is_subclass(&k.class));
        known.map_or((&[][..], None), |k| (k.schemes, k.longest))
    });
    if let Some(most) = longest.filter(|n| s.len() > *n) {
        let context = vec![("max_length", most.into())];
        return Err(bad_with("url_too_long", format!("URL should have at most {most} characters"), context, &source));
    }
    let wrong = |e: String| {
        bad_with("url_parsing", format!("Input should be a valid URL, {e}"), vec![("error", e.into())], &source)
    };
    if s.is_empty() {
        return Err(wrong("input is empty".into()));
    }
    let odd = std::cell::Cell::new(None);
    let note = |v: url::SyntaxViolation| {
        if v != url::SyntaxViolation::EmbeddedCredentials {
            odd.set(Some(v));
        }
    };
    let options = Url::options().syntax_violation_callback(if strict { Some(&note) } else { None });
    let url = options.parse(&s).map_err(|e| wrong(e.to_string()))?;
    if let Some(o) = odd.get() {
        let e = o.description();
        let message = format!("Input violated strict URL syntax rules, {e}");
        return Err(bad_with("url_syntax_violation", message, vec![("error", e.into())], &source));
    }
    if !schemes.is_empty() && !schemes.contains(&url.scheme()) {
        let names: Vec<Val> = schemes.iter().map(|s| Val::from(*s)).collect();
        let expected = crate::validate::expected(&names);
        let message = format!("URL scheme should be {expected}");
        return Err(bad_with("url_scheme", message, vec![("expected_schemes", expected.into())], &source));
    }
    st.floor(Exact::Lax);
    let o = blank(class, Val::None);
    o.set(S::_url, url.as_str().into());
    Ok(Val::Obj(o))
}

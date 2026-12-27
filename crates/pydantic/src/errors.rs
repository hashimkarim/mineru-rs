//! What can be wrong with a value, and the exception that says so.

use crate::schema::known;
use py::*;
use std::rc::Rc;

#[derive(Clone)]
pub enum Loc {
    Name(Str),
    Index(i64),
}

impl Loc {
    pub fn of(v: &Val) -> Loc {
        match v.plain() {
            Val::Str(s) => Loc::Name(s),
            Val::Int(i) => Loc::Index(i),
            Val::Bool(b) => Loc::Index(b as i64),
            _ => Loc::Name(repr(v).unwrap_or_else(|_| Str::new("<unprintable>"))),
        }
    }

    pub fn name(s: impl Into<Box<str>>) -> Loc {
        Loc::Name(Str::new(s))
    }
}

/// One thing that is wrong.
#[derive(Clone)]
pub struct Line {
    pub kind: Str,
    pub message: String,
    pub context: Vec<(&'static str, Val)>,
    /// The innermost place first.
    pub place: Vec<Loc>,
    pub input: Val,
    pub custom: bool,
}

/// Why a value was not accepted.
pub enum Bad {
    Lines(Vec<Line>),
    /// Some other exception, which ends the validation.
    Raised(Exc),
}

pub type V<T = Val> = Result<T, Bad>;

impl From<Exc> for Bad {
    fn from(e: Exc) -> Bad {
        Bad::Raised(e)
    }
}

impl Bad {
    pub fn within(self, at: Loc) -> Bad {
        match self {
            Bad::Lines(mut lines) => {
                lines.iter_mut().for_each(|l| l.place.push(at.clone()));
                Bad::Lines(lines)
            }
            e => e,
        }
    }
}

pub fn bad_with(kind: &str, message: impl Into<String>, context: Vec<(&'static str, Val)>, input: &Val) -> Bad {
    Bad::Lines(vec![line(kind, message, context, input)])
}

pub fn line(kind: &str, message: impl Into<String>, context: Vec<(&'static str, Val)>, input: &Val) -> Line {
    Line { kind: Str::new(kind), message: message.into(), context, place: vec![], input: input.clone(), custom: false }
}

/// An error without details, whose text depends on whether JSON was read.
pub fn bad(kind: &str, json: bool, input: &Val) -> Bad {
    bad_with(kind, known(kind, json), vec![], input)
}

/// Turns what a validator of the user raised into an error of the value.
pub fn from_raised(e: Exc, input: &Val) -> Bad {
    if let Some(found) = found(&e.0) {
        return Bad::Lines(found.lines.clone());
    }
    let (kind, text) = if e.is(T::ValueError) {
        ("value_error", "Value error, ")
    } else if e.is(T::AssertionError) {
        ("assertion_error", "Assertion failed, ")
    } else {
        return Bad::Raised(e);
    };
    bad_with(kind, format!("{text}{}", e.message()), vec![("error", e.val())], input)
}

/// What a `ValidationError` holds.
pub struct Found {
    pub title: Str,
    pub lines: Vec<Line>,
    pub hide_input: bool,
}

impl Native for Found {
    fn class(&self) -> Rc<Class> {
        thread_class!("Errors", "pydantic_core._pydantic_core")
    }
    fn repr(&self) -> R<String> {
        Ok("<errors>".into())
    }
}

/// The errors inside a `ValidationError`.
fn found(o: &Obj) -> Option<Rc<Found>> {
    let Some(Val::Native(n)) = o.get(S::_found) else { return None };
    (n as Rc<dyn std::any::Any>).downcast::<Found>().ok()
}

const URL: &str = "https://errors.pydantic.dev/2.14/v/";

impl Found {
    fn text(&self) -> String {
        let n = self.lines.len();
        let all: Vec<String> = self.lines.iter().map(|l| l.text(self.hide_input)).collect();
        format!("{n} validation error{} for {}\n{}", if n == 1 { "" } else { "s" }, &*self.title, all.join("\n"))
    }
}

/// `text` with its middle left out if it has more than `most` bytes.
fn shortened(text: &str, most: usize) -> String {
    if text.len() <= most {
        return text.into();
    }
    let middle = most.div_ceil(2);
    let from = text.floor_char_boundary(middle);
    let to = text.ceil_char_boundary(text.len() - (middle - 1));
    format!("{}...{}", &text[..from], &text[to..])
}

impl Line {
    fn text(&self, hide_input: bool) -> String {
        let place: Vec<String> = self
            .place
            .iter()
            .rev()
            .map(|l| match l {
                Loc::Name(s) if s.contains('.') => format!("`{}`", &**s),
                Loc::Name(s) => s.to_string(),
                Loc::Index(i) => i.to_string(),
            })
            .collect();
        let mut out = place.join(".");
        if !place.is_empty() {
            out.push('\n');
        }
        out.push_str(&format!("  {} [type={}", self.message, &*self.kind));
        if !hide_input {
            let shown = repr(&self.input).map_or_else(|_| "<unprintable>".into(), |s| s.to_string());
            out.push_str(&format!(
                ", input_value={}, input_type={}",
                shortened(&shown, 50),
                &*class_of(&self.input).qualname
            ));
        }
        out.push(']');
        if !self.custom {
            out.push_str(&format!("\n    For further information visit {URL}{}", &*self.kind));
        }
        out
    }

    fn dict(&self, url: bool, context: bool, input: bool) -> R {
        let mut d = Dict::new();
        d.insert("type".into(), Val::Str(self.kind.clone()))?;
        let place = self.place.iter().rev().map(|l| match l {
            Loc::Name(s) => Val::Str(s.clone()),
            Loc::Index(i) => Val::Int(*i),
        });
        d.insert("loc".into(), Val::tuple(place.collect::<Vec<_>>()))?;
        d.insert("msg".into(), self.message.as_str().into())?;
        if input {
            d.insert("input".into(), self.input.clone())?;
        }
        if context && !self.context.is_empty() {
            let mut c = Dict::new();
            for (k, v) in &self.context {
                c.insert((*k).into(), v.clone())?;
            }
            d.insert("ctx".into(), Val::dict(c))?;
        }
        if url && !self.custom {
            d.insert("url".into(), format!("{URL}{}", &*self.kind).into())?;
        }
        Ok(Val::dict(d))
    }
}

fn of(args: &Args) -> R<Rc<Found>> {
    match args.pos.first() {
        Some(Val::Obj(o)) => match found(o) {
            Some(f) => Ok(f),
            None => raise(T::TypeError, "No constructor defined"),
        },
        _ => raise(T::TypeError, "a ValidationError is needed"),
    }
}

fn list(mut args: Args) -> R {
    let f = of(&args)?;
    let mut flag = |name: Sym| args.take(name).map_or(Ok(true), |v| truthy(&v));
    let (url, context, input) = (flag(S::include_url)?, flag(S::include_context)?, flag(S::include_input)?);
    Ok(Val::list(f.lines.iter().map(|l| l.dict(url, context, input)).collect::<R<_>>()?))
}

fn class() -> Rc<Class> {
    thread_local! {
        static CLASS: Rc<Class> = {
            let c = Class::native("ValidationError", "pydantic_core._pydantic_core", vec![cls(T::ValueError)]);
            let text = |a: Args| Ok(Val::str(of(&a)?.text()));
            c.set(S::__str__, Func::method("__str__", text));
            c.set(S::__repr__, Func::method("__repr__", text));
            c.set(S::errors, Func::method("errors", list));
            c.set(S::error_count, Func::method("error_count", |a| Ok(of(&a)?.lines.len().into())));
            c.set(S::json, Func::method("json", |mut a| {
                let indent = a.take(S::indent).unwrap_or(Val::None);
                crate::dump::text(&list(a)?, &indent).map(Val::str)
            }));
            c.set(S::title, getter(|a| Ok(Val::Str(of(&a)?.title.clone()))));
            c
        };
    }
    CLASS.with(Rc::clone)
}

/// A read-only property that is written in Rust.
pub fn getter(f: fn(Args) -> R) -> Val {
    Val::native(functools::Property { get: Func::method("getter", f), set: Val::None, doc: Val::None })
}

#[allow(non_snake_case)]
pub fn ValidationError() -> Val {
    Val::Class(class())
}

/// The exception for what `validate` gave back.
#[cold]
pub fn exception(bad: Bad, title: &str, hide_input: bool) -> Exc {
    match bad {
        Bad::Raised(e) => e,
        Bad::Lines(lines) => {
            let o = blank(&class(), Val::tuple([]));
            o.set(S::_found, Val::native(Found { title: Str::new(title), lines, hide_input }));
            Exc(o)
        }
    }
}

//! `email`
pub mod _encoded_words;
pub mod _header_value_parser;
pub mod _parseaddr;
pub mod _policybase;
pub mod base64mime;
pub mod charset;
pub mod contentmanager;
pub mod encoders;
pub mod errors;
pub mod feedparser;
pub mod generator;
pub mod header;
pub mod headerregistry;
pub mod iterators;
pub mod message;
pub mod mime;
pub mod parser;
pub mod policy;
pub mod quoprimime;
pub mod utils;

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email";
fn __part0() -> R<()> {
    __set(
        0,
        Val::list(vec![
            __k(0),
            __k(1),
            __k(2),
            __k(3),
            __k(4),
            __k(5),
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            __k(12),
            __k(13),
            __k(14),
            __k(15),
            __k(16),
        ]),
    );
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0])
}
#[inline]
fn __g(i: usize) -> R {
    p::global(&__G, i, __init, __SLOTS)
}
#[inline]
fn __set(i: usize, v: Val) {
    p::set_global(&__G, i, v)
}
pub fn __default(name: &str) -> R {
    p::global_named(&__G, name, __init, __SLOTS)
}
pub fn g____all__() -> R {
    __g(0)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "message_from_string" => message_from_string__f(),
        "message_from_bytes" => message_from_bytes__f(),
        "message_from_file" => message_from_file__f(),
        "message_from_binary_file" => message_from_binary_file__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(5); static __K: p::Globals = p::Globals::new(17); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("base64mime"),
    || Val::str("charset"),
    || Val::str("encoders"),
    || Val::str("errors"),
    || Val::str("feedparser"),
    || Val::str("generator"),
    || Val::str("header"),
    || Val::str("iterators"),
    || Val::str("message"),
    || Val::str("message_from_file"),
    || Val::str("message_from_binary_file"),
    || Val::str("message_from_string"),
    || Val::str("message_from_bytes"),
    || Val::str("mime"),
    || Val::str("parser"),
    || Val::str("quoprimime"),
    || Val::str("utils"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] =
    &["__all__", "message_from_string", "message_from_bytes", "message_from_file", "message_from_binary_file"];
pub fn message_from_string(mut s: Val, mut args: Val, mut kws: Val) -> R {
    crate::email::parser::__init()?;
    return Ok(p::call_method(
        &p::call(&crate::email::parser::g__Parser()?, {
            let mut a1_ = Args::default();
            a1_.extend(&args)?;
            a1_.extend_kw(&kws)?;
            a1_
        })?,
        S::parsestr,
        Args::from([s.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn message_from_string__v(a: &mut [Val]) -> R {
    message_from_string(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static message_from_string__D: p::FnDef = p::FnDef {
    name: "message_from_string",
    qualname: "message_from_string",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kws, p::Kind::Keywords)],
};
pub fn message_from_string__f() -> Val {
    p::cached(&__G, 1, || p::Func::plain(&message_from_string__D, message_from_string__v, vec![]))
}
pub fn message_from_bytes(mut s: Val, mut args: Val, mut kws: Val) -> R {
    crate::email::parser::__init()?;
    return Ok(p::call_method(
        &p::call(&crate::email::parser::g__BytesParser()?, {
            let mut a2_ = Args::default();
            a2_.extend(&args)?;
            a2_.extend_kw(&kws)?;
            a2_
        })?,
        S::parsebytes,
        Args::from([s.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn message_from_bytes__v(a: &mut [Val]) -> R {
    message_from_bytes(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static message_from_bytes__D: p::FnDef = p::FnDef {
    name: "message_from_bytes",
    qualname: "message_from_bytes",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kws, p::Kind::Keywords)],
};
pub fn message_from_bytes__f() -> Val {
    p::cached(&__G, 2, || p::Func::plain(&message_from_bytes__D, message_from_bytes__v, vec![]))
}
pub fn message_from_file(mut fp: Val, mut args: Val, mut kws: Val) -> R {
    crate::email::parser::__init()?;
    return Ok(p::call_method(
        &p::call(&crate::email::parser::g__Parser()?, {
            let mut a3_ = Args::default();
            a3_.extend(&args)?;
            a3_.extend_kw(&kws)?;
            a3_
        })?,
        S::parse,
        Args::from([fp.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn message_from_file__v(a: &mut [Val]) -> R {
    message_from_file(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static message_from_file__D: p::FnDef = p::FnDef {
    name: "message_from_file",
    qualname: "message_from_file",
    module: __NAME,
    params: &[(S::fp, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kws, p::Kind::Keywords)],
};
pub fn message_from_file__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&message_from_file__D, message_from_file__v, vec![]))
}
pub fn message_from_binary_file(mut fp: Val, mut args: Val, mut kws: Val) -> R {
    crate::email::parser::__init()?;
    return Ok(p::call_method(
        &p::call(&crate::email::parser::g__BytesParser()?, {
            let mut a4_ = Args::default();
            a4_.extend(&args)?;
            a4_.extend_kw(&kws)?;
            a4_
        })?,
        S::parse,
        Args::from([fp.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn message_from_binary_file__v(a: &mut [Val]) -> R {
    message_from_binary_file(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static message_from_binary_file__D: p::FnDef = p::FnDef {
    name: "message_from_binary_file",
    qualname: "message_from_binary_file",
    module: __NAME,
    params: &[(S::fp, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kws, p::Kind::Keywords)],
};
pub fn message_from_binary_file__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&message_from_binary_file__D, message_from_binary_file__v, vec![]))
}

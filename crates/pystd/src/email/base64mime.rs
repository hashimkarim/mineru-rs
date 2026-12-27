//! `email.base64mime`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.base64mime";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5)]));
    __set(1, __k(6));
    __set(2, __k(7));
    __set(3, __k(8));
    __set(4, Val::Int(7i64));
    __set(9, __g(2)?);
    __set(5, decode__f());
    __set(6, decode__f());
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
pub fn g__CRLF() -> R {
    __g(1)
}
pub fn g__NL() -> R {
    __g(2)
}
pub fn g__EMPTYSTRING() -> R {
    __g(3)
}
pub fn g__MISC_LEN() -> R {
    __g(4)
}
pub fn g__body_decode() -> R {
    __g(5)
}
pub fn g__decodestring() -> R {
    __g(6)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "b64encode" => __k(14),
        "b2a_base64" => __k(12),
        "a2b_base64" => __k(15),
        "header_length" => header_length__f(),
        "header_encode" => header_encode__f(),
        "body_encode" => body_encode__f(),
        "decode" => decode__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(12); static __K: p::Globals = p::Globals::new(16); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("body_decode"),
    || Val::str("body_encode"),
    || Val::str("decode"),
    || Val::str("decodestring"),
    || Val::str("header_encode"),
    || Val::str("header_length"),
    || Val::str("\r\n"),
    || Val::str("\n"),
    || Val::str(""),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || Val::str("ascii"),
    || Val::str("=?%s?b?%s?="),
    || p::native_attr(&p::codecs::binascii::module(), S::b2a_base64),
    || Val::str("raw-unicode-escape"),
    || p::native_attr(&p::codecs::base64::module(), S::b64encode),
    || p::native_attr(&p::codecs::binascii::module(), S::a2b_base64),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "CRLF",
    "NL",
    "EMPTYSTRING",
    "MISC_LEN",
    "body_decode",
    "decodestring",
    "header_length",
    "header_encode",
    "body_encode.eol",
    "body_encode",
    "decode",
];
pub fn header_length(mut bytearray: Val) -> R {
    let mut groups_of_3 = Val::Unbound;
    let mut leftover = Val::Unbound;
    let mut n = Val::Unbound;
    let t1_ = p::call(&__k(9), Args::from([Val::Int(p::len(&bytearray)?), Val::Int(3i64)]))?;
    let [t2_, t3_] = p::unpack::<2>(&t1_)?;
    groups_of_3 = t2_;
    leftover = t3_;
    n = p::mul(&groups_of_3, 4i64)?;
    if p::truthy(&leftover)? {
        p::augment(p::Op::Add, Val::Int(4i64), &mut n)?;
    }
    return Ok(n.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn header_length__v(a: &mut [Val]) -> R {
    header_length(std::mem::take(&mut a[0]))
}
static header_length__D: p::FnDef = p::FnDef {
    name: "header_length",
    qualname: "header_length",
    module: __NAME,
    params: &[(S::bytearray, p::Kind::Normal)],
};
pub fn header_length__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&header_length__D, header_length__v, vec![]))
}
pub fn header_encode(mut header_bytes: Val, mut charset: Val) -> R {
    let mut encoded = Val::Unbound;
    if !p::truthy(&header_bytes)? {
        return Ok(__k(8));
    }
    if p::is_a(&header_bytes, T::Str) {
        header_bytes = p::call_method(&header_bytes, S::encode, Args::from([charset.clone()]))?;
    }
    encoded = p::call_method(
        &p::codecs::base64::b64encode(Args::from([header_bytes.clone()]))?,
        S::decode,
        Args::from([__k(10)]),
    )?;
    return Ok(p::modulo(&__k(11), &Val::tuple([charset.clone(), encoded.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn header_encode__v(a: &mut [Val]) -> R {
    header_encode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static header_encode__D: p::FnDef = p::FnDef {
    name: "header_encode",
    qualname: "header_encode",
    module: __NAME,
    params: &[(S::header_bytes, p::Kind::Normal), (S::charset, p::Kind::Normal)],
};
pub fn header_encode__f() -> Val {
    p::cached(&__G, 8, || {
        p::Func::plain(&header_encode__D, header_encode__v, vec![Val::Unbound, Val::str("iso-8859-1")])
    })
}
pub fn body_encode(mut s: Val, mut maxlinelen: Val, mut eol: Val) -> R {
    let mut encvec = Val::Unbound;
    let mut max_unencoded = Val::Unbound;
    let mut i = Val::Unbound;
    let mut enc = Val::Unbound;
    if !p::truthy(&s)? {
        return Ok(__k(8));
    }
    encvec = Val::list(vec![]);
    max_unencoded = p::floordiv(&p::mul(&maxlinelen, 3i64)?, 4i64)?;
    let mut it4_ = p::range_iter(&[Val::Int(0i64), Val::Int(p::len(&s)?), max_unencoded.clone()])?;
    'l6_: while let Some(t5_) = it4_.next()? {
        i = t5_;
        enc = p::call_method(
            &p::call(&__k(12), Args::from([p::slice(&s, &i, &p::add(&i, &max_unencoded)?, &Val::None)?]))?,
            S::decode,
            Args::from([__k(10)]),
        )?;
        if (p::truthy(&p::call_method(&enc, S::endswith, Args::from([__g(2)?]))?)? && p::ne(&eol, &__g(2)?)?) {
            enc = p::add(&p::slice(&enc, &Val::None, &Val::Int((-1i64)), &Val::None)?, &eol)?;
        }
        p::call_method(&encvec, S::append, Args::from([enc.clone()]))?;
    }
    return Ok(p::call_method(&__g(3)?, S::join, Args::from([encvec.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn body_encode__v(a: &mut [Val]) -> R {
    body_encode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static body_encode__D: p::FnDef = p::FnDef {
    name: "body_encode",
    qualname: "body_encode",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::maxlinelen, p::Kind::Normal), (S::eol, p::Kind::Normal)],
};
pub fn body_encode__f() -> Val {
    p::cached(&__G, 10, || {
        p::Func::plain(&body_encode__D, body_encode__v, vec![Val::Unbound, Val::Int(76i64), __g(9).unwrap_or_default()])
    })
}
pub fn decode(mut string: Val) -> R {
    if !p::truthy(&string)? {
        return Ok(p::construct(T::Bytes, Args::default())?);
    } else {
        if p::is_a(&string, T::Str) {
            return Ok(p::codecs::binascii::a2b_base64(Args::from([p::call_method(
                &string,
                S::encode,
                Args::from([__k(13)]),
            )?]))?);
        } else {
            return Ok(p::codecs::binascii::a2b_base64(Args::from([string.clone()]))?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode__v(a: &mut [Val]) -> R {
    decode(std::mem::take(&mut a[0]))
}
static decode__D: p::FnDef =
    p::FnDef { name: "decode", qualname: "decode", module: __NAME, params: &[(S::string, p::Kind::Normal)] };
pub fn decode__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&decode__D, decode__v, vec![]))
}

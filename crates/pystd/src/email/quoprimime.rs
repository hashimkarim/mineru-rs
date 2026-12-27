//! `email.quoprimime`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.quoprimime";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5), __k(6), __k(7), __k(8), __k(9)]));
    crate::string::__init()?;
    __set(1, crate::string::g__ascii_letters()?);
    __set(2, crate::string::g__digits()?);
    __set(3, crate::string::g__hexdigits()?);
    __set(4, __k(10));
    __set(5, __k(11));
    __set(6, __k(12));
    __set(7, {
        let mut v1_: Vec<Val> = vec![];
        let mut it2_ = p::range_iter(&[Val::Int(256i64)])?;
        while let Some(t3_) = it2_.next()? {
            let mut c = Val::Unbound;
            c = t3_;
            v1_.push(p::modulo(&__k(13), &c)?);
        }
        Val::list(v1_)
    });
    __set(8, p::slice(&__g(7)?, &Val::None, &Val::None, &Val::None)?);
    __set(9, p::slice(&__g(7)?, &Val::None, &Val::None, &Val::None)?);
    let mut it4_ = p::iter(&p::add(
        &p::add(&__k(14), &p::call_method(&crate::string::g__ascii_letters()?, S::encode, Args::from([__k(15)]))?)?,
        &p::call_method(&crate::string::g__digits()?, S::encode, Args::from([__k(15)]))?,
    )?)?;
    'l6_: while let Some(t5_) = it4_.next()? {
        __set(10, t5_);
        let t7_ = p::builtins::chr(&__g(10)?)?;
        p::setitem(&__g(8)?, &__g(10)?, t7_)?;
    }
    let t8_ = __k(16);
    p::setitem(&__g(8)?, &p::builtins::ord(&__k(17))?, t8_)?;
    let mut it9_ = p::iter(&__k(18))?;
    'l11_: while let Some(t10_) = it9_.next()? {
        __set(10, t10_);
        let t12_ = p::builtins::chr(&__g(10)?)?;
        p::setitem(&__g(9)?, &__g(10)?, t12_)?;
    }
    __set(11, p::slice(&__g(9)?, &Val::None, &Val::None, &Val::None)?);
    let mut it22_ = p::iter(&__k(21))?;
    'l24_: while let Some(t23_) = it22_.next()? {
        __set(10, t23_);
        let t25_ = p::builtins::chr(&__g(10)?)?;
        p::setitem(&__g(11)?, &__g(10)?, t25_)?;
    }
    __set(10, Val::Unbound);
    __set(22, __g(5)?);
    __set(24, __g(5)?);
    __set(12, decode__f());
    __set(13, decode__f());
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
pub fn g__ascii_letters() -> R {
    __g(1)
}
pub fn g__digits() -> R {
    __g(2)
}
pub fn g__hexdigits() -> R {
    __g(3)
}
pub fn g__CRLF() -> R {
    __g(4)
}
pub fn g__NL() -> R {
    __g(5)
}
pub fn g__EMPTYSTRING() -> R {
    __g(6)
}
pub fn g___QUOPRI_MAP() -> R {
    __g(7)
}
pub fn g___QUOPRI_HEADER_MAP() -> R {
    __g(8)
}
pub fn g___QUOPRI_BODY_MAP() -> R {
    __g(9)
}
pub fn g__c() -> R {
    __g(10)
}
pub fn g___QUOPRI_BODY_ENCODE_MAP() -> R {
    __g(11)
}
pub fn g__body_decode() -> R {
    __g(12)
}
pub fn g__decodestring() -> R {
    __g(13)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "header_check" => header_check__f(),
        "body_check" => body_check__f(),
        "header_length" => header_length__f(),
        "body_length" => body_length__f(),
        "_max_append" => _max_append__f(),
        "unquote" => unquote__f(),
        "quote" => quote__f(),
        "header_encode" => header_encode__f(),
        "body_encode" => body_encode__f(),
        "decode" => decode__f(),
        "_unquote_match" => _unquote_match__f(),
        "header_decode" => header_decode__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(28); static __K: p::Globals = p::Globals::new(27); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("body_decode"),
    || Val::str("body_encode"),
    || Val::str("body_length"),
    || Val::str("decode"),
    || Val::str("decodestring"),
    || Val::str("header_decode"),
    || Val::str("header_encode"),
    || Val::str("header_length"),
    || Val::str("quote"),
    || Val::str("unquote"),
    || Val::str("\r\n"),
    || Val::str("\n"),
    || Val::str(""),
    || Val::str("=%02X"),
    || Val::bytes(b"-!*+/"),
    || Val::str("ascii"),
    || Val::str("_"),
    || Val::str(" "),
    || {
        Val::bytes(
            b" !\x22#$%&'()*+,-./0123456789:;<>?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[\x5c]^_`abcdefghijklmnopqrstuvwxyz{|}~\x09",
        )
    },
    || Val::str("latin1"),
    || Val::str("=?%s?q?%s?="),
    || Val::bytes(b"\x0d\x0a"),
    || Val::str("maxlinelen must be at least 4"),
    || Val::str("="),
    || Val::str(" \t"),
    || Val::str("=[a-fA-F0-9]{2}"),
    || p::native_attr(&p::re::module(), S::ASCII),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "ascii_letters",
    "digits",
    "hexdigits",
    "CRLF",
    "NL",
    "EMPTYSTRING",
    "_QUOPRI_MAP",
    "_QUOPRI_HEADER_MAP",
    "_QUOPRI_BODY_MAP",
    "c",
    "_QUOPRI_BODY_ENCODE_MAP",
    "body_decode",
    "decodestring",
    "header_check",
    "body_check",
    "header_length",
    "body_length",
    "_max_append",
    "unquote",
    "quote",
    "header_encode",
    "body_encode.eol",
    "body_encode",
    "decode.eol",
    "decode",
    "_unquote_match",
    "header_decode",
];
pub fn header_check(mut octet: Val) -> R {
    return Ok(p::ne_v(&p::builtins::chr(&octet)?, &p::getitem(&__g(8)?, &octet)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn header_check__v(a: &mut [Val]) -> R {
    header_check(std::mem::take(&mut a[0]))
}
static header_check__D: p::FnDef =
    p::FnDef { name: "header_check", qualname: "header_check", module: __NAME, params: &[(S::octet, p::Kind::Normal)] };
pub fn header_check__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&header_check__D, header_check__v, vec![]))
}
pub fn body_check(mut octet: Val) -> R {
    return Ok(p::ne_v(&p::builtins::chr(&octet)?, &p::getitem(&__g(9)?, &octet)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn body_check__v(a: &mut [Val]) -> R {
    body_check(std::mem::take(&mut a[0]))
}
static body_check__D: p::FnDef =
    p::FnDef { name: "body_check", qualname: "body_check", module: __NAME, params: &[(S::octet, p::Kind::Normal)] };
pub fn body_check__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&body_check__D, body_check__v, vec![]))
}
pub fn header_length(mut bytearray: Val) -> R {
    return Ok(p::builtins::sum(
        p::owned({
            let mut v13_: Vec<Val> = vec![];
            let mut it14_ = p::iter(&bytearray)?;
            while let Some(t15_) = it14_.next()? {
                let mut octet = Val::Unbound;
                octet = t15_;
                v13_.push(Val::Int(p::len(&p::getitem(&__g(8)?, &octet)?)?));
            }
            v13_
        }),
        Val::Int(0),
    )?);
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
    p::cached(&__G, 16, || p::Func::plain(&header_length__D, header_length__v, vec![]))
}
pub fn body_length(mut bytearray: Val) -> R {
    return Ok(p::builtins::sum(
        p::owned({
            let mut v16_: Vec<Val> = vec![];
            let mut it17_ = p::iter(&bytearray)?;
            while let Some(t18_) = it17_.next()? {
                let mut octet = Val::Unbound;
                octet = t18_;
                v16_.push(Val::Int(p::len(&p::getitem(&__g(9)?, &octet)?)?));
            }
            v16_
        }),
        Val::Int(0),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn body_length__v(a: &mut [Val]) -> R {
    body_length(std::mem::take(&mut a[0]))
}
static body_length__D: p::FnDef = p::FnDef {
    name: "body_length",
    qualname: "body_length",
    module: __NAME,
    params: &[(S::bytearray, p::Kind::Normal)],
};
pub fn body_length__f() -> Val {
    p::cached(&__G, 17, || p::Func::plain(&body_length__D, body_length__v, vec![]))
}
pub fn _max_append(mut L: Val, mut s: Val, mut maxlen: Val, mut extra: Val) -> R {
    if !p::is_a(&s, T::Str) {
        s = p::builtins::chr(&s)?;
    }
    if !p::truthy(&L)? {
        p::call_method(&L, S::append, Args::from([p::call_method(&s, S::lstrip, Args::default())?]))?;
    } else {
        if p::le(&p::add(p::len(&p::at(&L, (-1i64))?)?, p::len(&s)?)?, &maxlen)? {
            let t19_ = L.clone();
            let t20_ = Val::Int((-1i64));
            let t21_ = p::getitem(&t19_, &t20_)?;
            let t21_ = p::inplace(p::Op::Add, &t21_, &p::add(&extra, &s)?)?;
            p::setitem(&t19_, &t20_, t21_)?;
        } else {
            p::call_method(&L, S::append, Args::from([p::call_method(&s, S::lstrip, Args::default())?]))?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _max_append__v(a: &mut [Val]) -> R {
    _max_append(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _max_append__D: p::FnDef = p::FnDef {
    name: "_max_append",
    qualname: "_max_append",
    module: __NAME,
    params: &[
        (S::L, p::Kind::Normal),
        (S::s, p::Kind::Normal),
        (S::maxlen, p::Kind::Normal),
        (S::extra, p::Kind::Normal),
    ],
};
pub fn _max_append__f() -> Val {
    p::cached(&__G, 18, || {
        p::Func::plain(&_max_append__D, _max_append__v, vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::str("")])
    })
}
pub fn unquote(mut s: Val) -> R {
    return Ok(p::builtins::chr(&p::construct(
        T::Int,
        Args::from([p::slice(&s, &Val::Int(1i64), &Val::Int(3i64), &Val::None)?, Val::Int(16i64)]),
    )?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unquote__v(a: &mut [Val]) -> R {
    unquote(std::mem::take(&mut a[0]))
}
static unquote__D: p::FnDef =
    p::FnDef { name: "unquote", qualname: "unquote", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn unquote__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&unquote__D, unquote__v, vec![]))
}
pub fn quote(mut c: Val) -> R {
    return Ok(p::getitem(&__g(7)?, &p::builtins::ord(&c)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn quote__v(a: &mut [Val]) -> R {
    quote(std::mem::take(&mut a[0]))
}
static quote__D: p::FnDef =
    p::FnDef { name: "quote", qualname: "quote", module: __NAME, params: &[(S::c, p::Kind::Normal)] };
pub fn quote__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&quote__D, quote__v, vec![]))
}
pub fn header_encode(mut header_bytes: Val, mut charset: Val) -> R {
    let mut encoded = Val::Unbound;
    if !p::truthy(&header_bytes)? {
        return Ok(__k(12));
    }
    encoded = p::call_method(
        &p::call_method(&header_bytes, S::decode, Args::from([__k(19)]))?,
        S::translate,
        Args::from([__g(8)?]),
    )?;
    return Ok(p::modulo(&__k(20), &Val::tuple([charset.clone(), encoded.clone()]))?);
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
    p::cached(&__G, 21, || {
        p::Func::plain(&header_encode__D, header_encode__v, vec![Val::Unbound, Val::str("iso-8859-1")])
    })
}
pub fn body_encode(mut body: Val, mut maxlinelen: Val, mut eol: Val) -> R {
    let mut soft_break = Val::Unbound;
    let mut maxlinelen1 = Val::Unbound;
    let mut encoded_body = Val::Unbound;
    let mut append = Val::Unbound;
    let mut line = Val::Unbound;
    let mut start = Val::Unbound;
    let mut laststart = Val::Unbound;
    let mut stop = Val::Unbound;
    let mut room = Val::Unbound;
    let mut q = Val::Unbound;
    if p::lt(&maxlinelen, 4i64)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(22)]))?);
            return Err(e);
        }
    }
    if !p::truthy(&body)? {
        return Ok(body.clone());
    }
    body = p::call_method(&body, S::translate, Args::from([__g(11)?]))?;
    soft_break = p::add(&__k(23), &eol)?;
    maxlinelen1 = p::sub(&maxlinelen, 1i64)?;
    encoded_body = Val::list(vec![]);
    append = p::attr(&encoded_body, S::append)?;
    let mut it26_ = p::iter(&p::call_method(&body, S::splitlines, Args::default())?)?;
    'l28_: while let Some(t27_) = it26_.next()? {
        line = t27_;
        start = Val::Int(0i64);
        laststart = p::sub(&p::sub(p::len(&line)?, 1i64)?, &maxlinelen)?;
        'l29_: while p::le(&start, &laststart)? {
            stop = p::add(&start, &maxlinelen1)?;
            if p::eq_str(&p::getitem(&line, &p::sub(&stop, 2i64)?)?, "=")? {
                p::call(&append, Args::from([p::slice(&line, &start, &p::sub(&stop, 1i64)?, &Val::None)?]))?;
                start = p::sub(&stop, 2i64)?;
            } else {
                if p::eq_str(&p::getitem(&line, &p::sub(&stop, 1i64)?)?, "=")? {
                    p::call(&append, Args::from([p::slice(&line, &start, &stop, &Val::None)?]))?;
                    start = p::sub(&stop, 1i64)?;
                } else {
                    p::call(&append, Args::from([p::add(&p::slice(&line, &start, &stop, &Val::None)?, &__k(23))?]))?;
                    start = stop.clone();
                }
            }
        }
        if (p::truthy(&line)? && p::contains(&__k(24), &p::at(&line, (-1i64))?)?) {
            room = p::sub(&start, &laststart)?;
            if p::ge(&room, 3i64)? {
                q = quote(p::at(&line, (-1i64))?)?;
            } else {
                if p::eq(&room, 2i64)? {
                    q = p::add(&p::at(&line, (-1i64))?, &soft_break)?;
                } else {
                    q = p::add(&soft_break, &quote(p::at(&line, (-1i64))?)?)?;
                }
            }
            p::call(&append, Args::from([p::add(&p::slice(&line, &start, &Val::Int((-1i64)), &Val::None)?, &q)?]))?;
        } else {
            p::call(&append, Args::from([p::slice(&line, &start, &Val::None, &Val::None)?]))?;
        }
    }
    if p::contains(&__g(4)?, &p::at(&body, (-1i64))?)? {
        p::call(&append, Args::from([__k(12)]))?;
    }
    return Ok(p::call_method(&eol, S::join, Args::from([encoded_body.clone()]))?);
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
    params: &[(S::body, p::Kind::Normal), (S::maxlinelen, p::Kind::Normal), (S::eol, p::Kind::Normal)],
};
pub fn body_encode__f() -> Val {
    p::cached(&__G, 23, || {
        p::Func::plain(
            &body_encode__D,
            body_encode__v,
            vec![Val::Unbound, Val::Int(76i64), __g(22).unwrap_or_default()],
        )
    })
}
pub fn decode(mut encoded: Val, mut eol: Val) -> R {
    let mut decoded = Val::Unbound;
    let mut line = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut c = Val::Unbound;
    if !p::truthy(&encoded)? {
        return Ok(encoded.clone());
    }
    decoded = __k(12);
    let mut it30_ = p::iter(&p::call_method(&encoded, S::splitlines, Args::default())?)?;
    'l32_: while let Some(t31_) = it30_.next()? {
        line = t31_;
        line = p::call_method(&line, S::rstrip, Args::default())?;
        if !p::truthy(&line)? {
            p::augment(p::Op::Add, eol.clone(), &mut decoded)?;
            continue 'l32_;
        }
        i = Val::Int(0i64);
        n = Val::Int(p::len(&line)?);
        'l33_: while p::lt(&i, &n)? {
            c = p::getitem(&line, &i)?;
            if !p::eq_str(&c, "=")? {
                p::augment(p::Op::Add, c.clone(), &mut decoded)?;
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
            } else {
                if p::eq(&p::add(&i, 1i64)?, &n)? {
                    p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                    continue 'l33_;
                } else {
                    if (p::lt(&p::add(&i, 2i64)?, &n)?
                        && p::contains(&crate::string::g__hexdigits()?, &p::getitem(&line, &p::add(&i, 1i64)?)?)?
                        && p::contains(&crate::string::g__hexdigits()?, &p::getitem(&line, &p::add(&i, 2i64)?)?)?)
                    {
                        p::augment(
                            p::Op::Add,
                            unquote(p::slice(&line, &i, &p::add(&i, 3i64)?, &Val::None)?)?,
                            &mut decoded,
                        )?;
                        p::augment(p::Op::Add, Val::Int(3i64), &mut i)?;
                    } else {
                        p::augment(p::Op::Add, c.clone(), &mut decoded)?;
                        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                    }
                }
            }
            if p::eq(&i, &n)? {
                p::augment(p::Op::Add, eol.clone(), &mut decoded)?;
            }
        }
    }
    if (!p::contains(&__k(10), &p::at(&encoded, (-1i64))?)?
        && p::truthy(&p::call_method(&decoded, S::endswith, Args::from([eol.clone()]))?)?)
    {
        decoded = p::slice(&decoded, &Val::None, &Val::Int((-1i64)), &Val::None)?;
    }
    return Ok(decoded.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode__v(a: &mut [Val]) -> R {
    decode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static decode__D: p::FnDef = p::FnDef {
    name: "decode",
    qualname: "decode",
    module: __NAME,
    params: &[(S::encoded, p::Kind::Normal), (S::eol, p::Kind::Normal)],
};
pub fn decode__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&decode__D, decode__v, vec![Val::Unbound, __g(24).unwrap_or_default()]))
}
pub fn _unquote_match(mut r#match: Val) -> R {
    let mut s = Val::Unbound;
    s = p::call_method(&r#match, S::group, Args::from([Val::Int(0i64)]))?;
    return Ok(unquote(s.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unquote_match__v(a: &mut [Val]) -> R {
    _unquote_match(std::mem::take(&mut a[0]))
}
static _unquote_match__D: p::FnDef = p::FnDef {
    name: "_unquote_match",
    qualname: "_unquote_match",
    module: __NAME,
    params: &[(S::r#match, p::Kind::Normal)],
};
pub fn _unquote_match__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&_unquote_match__D, _unquote_match__v, vec![]))
}
pub fn header_decode(mut s: Val) -> R {
    s = p::call_method(&s, S::replace, Args::from([__k(16), __k(17)]))?;
    return Ok(p::re::sub(Args::from([__k(25), _unquote_match__f(), s.clone()]).with(S::flags, __k(26)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn header_decode__v(a: &mut [Val]) -> R {
    header_decode(std::mem::take(&mut a[0]))
}
static header_decode__D: p::FnDef =
    p::FnDef { name: "header_decode", qualname: "header_decode", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn header_decode__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&header_decode__D, header_decode__v, vec![]))
}

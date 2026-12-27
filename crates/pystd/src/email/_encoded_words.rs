//! `email._encoded_words`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email._encoded_words";
fn __part0() -> R<()> {
    crate::string::__init()?;
    __set(0, crate::string::g__ascii_letters()?);
    __set(1, crate::string::g__digits()?);
    crate::email::__init()?;
    crate::email::errors::__init()?;
    __set(2, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5), __k(6), __k(7)]));
    __set(
        3,
        p::functools::partial(Args::from([
            p::attr(&p::re::compile(Args::from([__k(8)]))?, S::sub)?,
            p::Func::plain(&lambda_1__D, lambda_1__v, vec![]),
        ]))?,
    );
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::safe,
            p::add(
                &p::add(
                    &__k(13),
                    &p::call_method(&crate::string::g__ascii_letters()?, S::encode, Args::from([__k(14)]))?,
                )?,
                &p::call_method(&crate::string::g__digits()?, S::encode, Args::from([__k(14)]))?,
            )?,
        );
        ns.set(S::__missing__, p::Func::plain(&_QByteMap___missing___2__D, _QByteMap___missing___2__v, vec![]));
        let made = p::build_class("_QByteMap", "_QByteMap", __NAME, vec![__k(12)], ns)?;
        made
    });
    __set(5, p::call(&__g(4)?, Args::default())?);
    let t5_ = __k(16);
    p::setitem(&__g(5)?, &p::builtins::ord(&__k(17))?, t5_)?;
    __set(6, {
        let mut d24_ = p::Dict::with_capacity(2);
        d24_.insert(__k(24), decode_q__f())?;
        d24_.insert(__k(25), decode_b__f())?;
        Val::dict(d24_)
    });
    __set(7, {
        let mut d43_ = p::Dict::with_capacity(2);
        d43_.insert(__k(24), encode_q__f())?;
        d43_.insert(__k(25), encode_b__f())?;
        Val::dict(d43_)
    });
    __set(8, {
        let mut d44_ = p::Dict::with_capacity(2);
        d44_.insert(__k(24), len_q__f())?;
        d44_.insert(__k(25), len_b__f())?;
        Val::dict(d44_)
    });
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
pub fn g__ascii_letters() -> R {
    __g(0)
}
pub fn g__digits() -> R {
    __g(1)
}
pub fn g____all__() -> R {
    __g(2)
}
pub fn g___q_byte_subber() -> R {
    __g(3)
}
pub fn g___QByteMap() -> R {
    __g(4)
}
pub fn g___q_byte_map() -> R {
    __g(5)
}
pub fn g___cte_decoders() -> R {
    __g(6)
}
pub fn g___cte_encoders() -> R {
    __g(7)
}
pub fn g___cte_encode_length() -> R {
    __g(8)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "base64" => p::codecs::base64::module(),
        "binascii" => p::codecs::binascii::module(),
        "functools" => p::functools::module(),
        "errors" => crate::email::errors::module(),
        "decode_q" => decode_q__f(),
        "encode_q" => encode_q__f(),
        "len_q" => len_q__f(),
        "decode_b" => decode_b__f(),
        "encode_b" => encode_b__f(),
        "len_b" => len_b__f(),
        "decode" => decode__f(),
        "encode" => encode__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(17); static __K: p::Globals = p::Globals::new(30); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("decode_q"),
    || Val::str("encode_q"),
    || Val::str("decode_b"),
    || Val::str("encode_b"),
    || Val::str("len_q"),
    || Val::str("len_b"),
    || Val::str("decode"),
    || Val::str("encode"),
    || Val::bytes(b"=([a-fA-F0-9]{2})"),
    || p::tval(T::Bytes),
    || Val::bytes(b"_"),
    || Val::bytes(b" "),
    || p::tval(T::Dict),
    || Val::bytes(b"-!*+/"),
    || Val::str("ascii"),
    || Val::str("={:02X}"),
    || Val::str("_"),
    || Val::str(" "),
    || Val::str(""),
    || Val::bytes(b"==="),
    || Val::bytes(b""),
    || p::native_attr(&p::codecs::binascii::module(), S::Error),
    || Val::bytes(b"=="),
    || p::builtins::function(S::divmod).unwrap_or_default(),
    || Val::str("q"),
    || Val::str("b"),
    || Val::str("?"),
    || Val::str("*"),
    || Val::str("surrogateescape"),
    || Val::str("=?{}{}?{}?{}?="),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "ascii_letters",
    "digits",
    "__all__",
    "_q_byte_subber",
    "_QByteMap",
    "_q_byte_map",
    "_cte_decoders",
    "_cte_encoders",
    "_cte_encode_length",
    "decode_q",
    "encode_q",
    "len_q",
    "decode_b",
    "encode_b",
    "len_b",
    "decode",
    "encode",
];
pub fn lambda_1(mut m: Val) -> R {
    Ok(p::call_method(
        &__k(9),
        S::fromhex,
        Args::from([p::call_method(
            &p::call_method(&m, S::group, Args::from([Val::Int(1i64)]))?,
            S::decode,
            Args::default(),
        )?]),
    )?)
}
fn lambda_1__v(a: &mut [Val]) -> R {
    lambda_1(std::mem::take(&mut a[0]))
}
static lambda_1__D: p::FnDef =
    p::FnDef { name: "<lambda>", qualname: "<lambda>", module: __NAME, params: &[(S::m, p::Kind::Normal)] };
pub fn decode_q(mut encoded: Val) -> R {
    encoded = p::call_method(&encoded, S::replace, Args::from([__k(10), __k(11)]))?;
    return Ok(Val::tuple([p::call(&__g(3)?, Args::from([encoded.clone()]))?, Val::list(vec![])]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode_q__v(a: &mut [Val]) -> R {
    decode_q(std::mem::take(&mut a[0]))
}
static decode_q__D: p::FnDef =
    p::FnDef { name: "decode_q", qualname: "decode_q", module: __NAME, params: &[(S::encoded, p::Kind::Normal)] };
pub fn decode_q__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&decode_q__D, decode_q__v, vec![]))
}
pub fn _QByteMap___missing___2(mut self_: Val, mut key: Val) -> R {
    if p::contains(&p::attr(&self_, S::safe)?, &key)? {
        let t3_ = p::builtins::chr(&key)?;
        p::setitem(&self_, &key, t3_)?;
    } else {
        let t4_ = p::call_method(&__k(15), S::format, Args::from([key.clone()]))?;
        p::setitem(&self_, &key, t4_)?;
    }
    return Ok(p::getitem(&self_, &key)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _QByteMap___missing___2__v(a: &mut [Val]) -> R {
    _QByteMap___missing___2(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _QByteMap___missing___2__D: p::FnDef = p::FnDef {
    name: "__missing__",
    qualname: "_QByteMap.__missing__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal)],
};
pub fn encode_q(mut bstring: Val) -> R {
    return Ok(p::call_method(
        &__k(18),
        S::join,
        Args::from([Val::list({
            let mut v6_: Vec<Val> = vec![];
            let mut it7_ = p::iter(&bstring)?;
            while let Some(t8_) = it7_.next()? {
                let mut x = Val::Unbound;
                x = t8_;
                v6_.push(p::getitem(&__g(5)?, &x)?);
            }
            v6_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_q__v(a: &mut [Val]) -> R {
    encode_q(std::mem::take(&mut a[0]))
}
static encode_q__D: p::FnDef =
    p::FnDef { name: "encode_q", qualname: "encode_q", module: __NAME, params: &[(S::bstring, p::Kind::Normal)] };
pub fn encode_q__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&encode_q__D, encode_q__v, vec![]))
}
pub fn len_q(mut bstring: Val) -> R {
    return Ok(p::builtins::sum(
        p::owned({
            let mut v9_: Vec<Val> = vec![];
            let mut it10_ = p::iter(&bstring)?;
            while let Some(t11_) = it10_.next()? {
                let mut x = Val::Unbound;
                x = t11_;
                v9_.push(Val::Int(p::len(&p::getitem(&__g(5)?, &x)?)?));
            }
            v9_
        }),
        Val::Int(0),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn len_q__v(a: &mut [Val]) -> R {
    len_q(std::mem::take(&mut a[0]))
}
static len_q__D: p::FnDef =
    p::FnDef { name: "len_q", qualname: "len_q", module: __NAME, params: &[(S::bstring, p::Kind::Normal)] };
pub fn len_q__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&len_q__D, len_q__v, vec![]))
}
pub fn decode_b(mut encoded: Val) -> R {
    let mut pad_err = Val::Unbound;
    let mut missing_padding = Val::Unbound;
    pad_err = p::modulo(p::len(&encoded)?, 4i64)?;
    missing_padding = (if p::truthy(&pad_err)? {
        p::slice(&__k(19), &Val::None, &p::sub(4i64, &pad_err)?, &Val::None)?
    } else {
        __k(20)
    });
    let r13_: R<()> = 'try12_: {
        return Ok(Val::tuple([
            p::t!('try12_, p::codecs::base64::b64decode(Args::from([p::t!('try12_, p::add(&encoded, &missing_padding))]).with(S::validate, Val::Bool(true)))),
            (if p::t!('try12_, p::truthy(&pad_err)) {
                Val::list(vec![
                    p::t!('try12_, p::call(&p::t!('try12_, crate::email::errors::g__InvalidBase64PaddingDefect()), Args::default())),
                ])
            } else {
                Val::list(vec![])
            }),
        ]));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r13_ {
        Ok(()) => {}
        Err(e14_) => {
            if e14_.matches(&__k(21))? {
                let r16_: R<()> = 'try15_: {
                    return Ok(Val::tuple([
                        p::t!('try15_, p::codecs::base64::b64decode(Args::from([encoded.clone()]).with(S::validate, Val::Bool(false)))),
                        Val::list(vec![
                            p::t!('try15_, p::call(&p::t!('try15_, crate::email::errors::g__InvalidBase64CharactersDefect()), Args::default())),
                        ]),
                    ]));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r16_ {
                    Ok(()) => {}
                    Err(e17_) => {
                        if e17_.matches(&__k(21))? {
                            let r19_: R<()> = 'try18_: {
                                return Ok(Val::tuple([
                                    p::t!('try18_, p::codecs::base64::b64decode(Args::from([p::t!('try18_, p::add(&encoded, &__k(22)))]).with(S::validate, Val::Bool(false)))),
                                    Val::list(vec![
                                        p::t!('try18_, p::call(&p::t!('try18_, crate::email::errors::g__InvalidBase64CharactersDefect()), Args::default())),
                                        p::t!('try18_, p::call(&p::t!('try18_, crate::email::errors::g__InvalidBase64PaddingDefect()), Args::default())),
                                    ]),
                                ]));
                                #[allow(unreachable_code)]
                                Ok(())
                            };
                            match r19_ {
                                Ok(()) => {}
                                Err(e20_) => {
                                    if e20_.matches(&__k(21))? {
                                        return Ok(Val::tuple([
                                            encoded.clone(),
                                            Val::list(vec![p::call(
                                                &crate::email::errors::g__InvalidBase64LengthDefect()?,
                                                Args::default(),
                                            )?]),
                                        ]));
                                    } else {
                                        return Err(e20_);
                                    }
                                }
                            }
                        } else {
                            return Err(e17_);
                        }
                    }
                }
            } else {
                return Err(e14_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode_b__v(a: &mut [Val]) -> R {
    decode_b(std::mem::take(&mut a[0]))
}
static decode_b__D: p::FnDef =
    p::FnDef { name: "decode_b", qualname: "decode_b", module: __NAME, params: &[(S::encoded, p::Kind::Normal)] };
pub fn decode_b__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&decode_b__D, decode_b__v, vec![]))
}
pub fn encode_b(mut bstring: Val) -> R {
    return Ok(p::call_method(
        &p::codecs::base64::b64encode(Args::from([bstring.clone()]))?,
        S::decode,
        Args::from([__k(14)]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_b__v(a: &mut [Val]) -> R {
    encode_b(std::mem::take(&mut a[0]))
}
static encode_b__D: p::FnDef =
    p::FnDef { name: "encode_b", qualname: "encode_b", module: __NAME, params: &[(S::bstring, p::Kind::Normal)] };
pub fn encode_b__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&encode_b__D, encode_b__v, vec![]))
}
pub fn len_b(mut bstring: Val) -> R {
    let mut groups_of_3 = Val::Unbound;
    let mut leftover = Val::Unbound;
    let t21_ = p::call(&__k(23), Args::from([Val::Int(p::len(&bstring)?), Val::Int(3i64)]))?;
    let [t22_, t23_] = p::unpack::<2>(&t21_)?;
    groups_of_3 = t22_;
    leftover = t23_;
    return Ok(p::add(&p::mul(&groups_of_3, 4i64)?, (if p::truthy(&leftover)? { 4i64 } else { 0i64 }))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn len_b__v(a: &mut [Val]) -> R {
    len_b(std::mem::take(&mut a[0]))
}
static len_b__D: p::FnDef =
    p::FnDef { name: "len_b", qualname: "len_b", module: __NAME, params: &[(S::bstring, p::Kind::Normal)] };
pub fn len_b__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&len_b__D, len_b__v, vec![]))
}
pub fn decode(mut ew: Val) -> R {
    let mut __ = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut cte = Val::Unbound;
    let mut cte_string = Val::Unbound;
    let mut lang = Val::Unbound;
    let mut bstring = Val::Unbound;
    let mut defects = Val::Unbound;
    let mut string = Val::Unbound;
    let t25_ = p::call_method(&ew, S::split, Args::from([__k(26)]))?;
    let [t26_, t27_, t28_, t29_, t30_] = p::unpack::<5>(&t25_)?;
    __ = t26_;
    charset = t27_;
    cte = t28_;
    cte_string = t29_;
    __ = t30_;
    let t31_ = p::call_method(&charset, S::partition, Args::from([__k(27)]))?;
    let [t32_, t33_, t34_] = p::unpack::<3>(&t31_)?;
    charset = t32_;
    __ = t33_;
    lang = t34_;
    cte = p::call_method(&cte, S::lower, Args::default())?;
    bstring = p::call_method(&cte_string, S::encode, Args::from([__k(14), __k(28)]))?;
    let t35_ = p::call(&p::getitem(&__g(6)?, &cte)?, Args::from([bstring.clone()]))?;
    let [t36_, t37_] = p::unpack::<2>(&t35_)?;
    bstring = t36_;
    defects = t37_;
    let r39_: R<()> = 'try38_: {
        string = p::t!('try38_, p::call_method(&bstring, S::decode, Args::from([charset.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r39_ {
        Ok(()) => {}
        Err(e40_) => {
            if e40_.is(T::UnicodeDecodeError) {
                p::call_method(
                    &defects,
                    S::append,
                    Args::from([p::call(
                        &crate::email::errors::g__UndecodableBytesDefect()?,
                        Args::from([{
                            let mut s41_ = String::new();
                            s41_.push_str("Encoded word contains bytes not decodable using ");
                            p::piece(&mut s41_, &charset, 'r', "")?;
                            s41_.push_str(" charset");
                            Val::str(s41_)
                        }]),
                    )?]),
                )?;
                string = p::call_method(&bstring, S::decode, Args::from([charset.clone(), __k(28)]))?;
            } else if (e40_.is(T::LookupError) || e40_.is(T::UnicodeEncodeError)) {
                string = p::call_method(&bstring, S::decode, Args::from([__k(14), __k(28)]))?;
                if !p::eq_str(&p::call_method(&charset, S::lower, Args::default())?, "unknown-8bit")? {
                    p::call_method(
                        &defects,
                        S::append,
                        Args::from([p::call(
                            &crate::email::errors::g__CharsetError()?,
                            Args::from([{
                                let mut s42_ = String::new();
                                s42_.push_str("Unknown charset ");
                                p::piece(&mut s42_, &charset, 'r', "")?;
                                s42_.push_str(" in encoded word; decoded as unknown bytes");
                                Val::str(s42_)
                            }]),
                        )?]),
                    )?;
                }
            } else {
                return Err(e40_);
            }
        }
    }
    return Ok(Val::tuple([string.clone(), charset.clone(), lang.clone(), defects.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode__v(a: &mut [Val]) -> R {
    decode(std::mem::take(&mut a[0]))
}
static decode__D: p::FnDef =
    p::FnDef { name: "decode", qualname: "decode", module: __NAME, params: &[(S::ew, p::Kind::Normal)] };
pub fn decode__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&decode__D, decode__v, vec![]))
}
pub fn encode(mut string: Val, mut charset: Val, mut encoding: Val, mut lang: Val) -> R {
    let mut bstring = Val::Unbound;
    let mut qlen = Val::Unbound;
    let mut blen = Val::Unbound;
    let mut encoded = Val::Unbound;
    if p::eq_str(&charset, "unknown-8bit")? {
        bstring = p::call_method(&string, S::encode, Args::from([__k(14), __k(28)]))?;
    } else {
        bstring = p::call_method(&string, S::encode, Args::from([charset.clone()]))?;
    }
    if encoding.is_none() {
        qlen = p::call(&p::getitem(&__g(8)?, &__k(24))?, Args::from([bstring.clone()]))?;
        blen = p::call(&p::getitem(&__g(8)?, &__k(25))?, Args::from([bstring.clone()]))?;
        encoding = (if p::lt(&p::sub(&qlen, &blen)?, 5i64)? { __k(24) } else { __k(25) });
    }
    encoded = p::call(&p::getitem(&__g(7)?, &encoding)?, Args::from([bstring.clone()]))?;
    if p::truthy(&lang)? {
        lang = p::add(&__k(27), &lang)?;
    }
    return Ok(p::call_method(
        &__k(29),
        S::format,
        Args::from([charset.clone(), lang.clone(), encoding.clone(), encoded.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode__v(a: &mut [Val]) -> R {
    encode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static encode__D: p::FnDef = p::FnDef {
    name: "encode",
    qualname: "encode",
    module: __NAME,
    params: &[
        (S::string, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::lang, p::Kind::Normal),
    ],
};
pub fn encode__f() -> Val {
    p::cached(&__G, 16, || {
        p::Func::plain(&encode__D, encode__v, vec![Val::Unbound, Val::str("utf-8"), Val::None, Val::str("")])
    })
}

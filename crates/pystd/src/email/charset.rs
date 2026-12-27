//! `email.charset`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.charset";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3)]));
    crate::email::__init()?;
    crate::email::base64mime::__init()?;
    crate::email::__init()?;
    crate::email::quoprimime::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::encoders::__init()?;
    __set(1, Val::Int(1i64));
    __set(2, Val::Int(2i64));
    __set(3, Val::Int(3i64));
    __set(4, Val::Int(7i64));
    __set(5, __k(4));
    __set(6, __k(5));
    __set(7, __k(6));
    __set(8, {
        let mut d1_ = p::Dict::with_capacity(20);
        d1_.insert(__k(7), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(8), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(9), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(10), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(11), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(12), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(13), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(14), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(15), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(16), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(17), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(18), Val::tuple([__g(1)?, __g(1)?, Val::None]))?;
        d1_.insert(__k(4), __k(19))?;
        d1_.insert(__k(20), Val::tuple([__g(2)?, __g(2)?, Val::None]))?;
        d1_.insert(__k(21), Val::tuple([__g(2)?, __g(2)?, Val::None]))?;
        d1_.insert(__k(22), Val::tuple([__g(2)?, Val::None, __k(23)]))?;
        d1_.insert(__k(24), Val::tuple([__g(2)?, Val::None, __k(23)]))?;
        d1_.insert(__k(23), Val::tuple([__g(2)?, Val::None, Val::None]))?;
        d1_.insert(__k(25), Val::tuple([__g(2)?, __g(2)?, Val::None]))?;
        d1_.insert(__k(26), Val::tuple([__g(3)?, __g(2)?, __k(26)]))?;
        Val::dict(d1_)
    });
    __set(9, {
        let mut d2_ = p::Dict::with_capacity(24);
        d2_.insert(__k(27), __k(7))?;
        d2_.insert(__k(28), __k(7))?;
        d2_.insert(__k(29), __k(8))?;
        d2_.insert(__k(30), __k(8))?;
        d2_.insert(__k(31), __k(9))?;
        d2_.insert(__k(32), __k(9))?;
        d2_.insert(__k(33), __k(10))?;
        d2_.insert(__k(34), __k(10))?;
        d2_.insert(__k(35), __k(11))?;
        d2_.insert(__k(36), __k(11))?;
        d2_.insert(__k(37), __k(12))?;
        d2_.insert(__k(38), __k(12))?;
        d2_.insert(__k(39), __k(13))?;
        d2_.insert(__k(40), __k(13))?;
        d2_.insert(__k(41), __k(14))?;
        d2_.insert(__k(42), __k(14))?;
        d2_.insert(__k(43), __k(15))?;
        d2_.insert(__k(44), __k(15))?;
        d2_.insert(__k(45), __k(16))?;
        d2_.insert(__k(46), __k(16))?;
        d2_.insert(__k(47), __k(48))?;
        d2_.insert(__k(49), __k(22))?;
        d2_.insert(__k(50), __k(51))?;
        d2_.insert(__k(52), __k(4))?;
        Val::dict(d2_)
    });
    __set(10, {
        let mut d3_ = p::Dict::with_capacity(3);
        d3_.insert(__k(21), __k(53))?;
        d3_.insert(__k(20), __k(54))?;
        d3_.insert(__k(4), Val::None)?;
        Val::dict(d3_)
    });
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&Charset___init___7__D, Charset___init___7__v, vec![Val::Unbound, __g(5)?]));
        ns.set(S::__repr__, p::Func::plain(&Charset___repr___21__D, Charset___repr___21__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Charset___eq___22__D, Charset___eq___22__v, vec![]));
        ns.set(
            S::get_body_encoding,
            p::Func::plain(&Charset_get_body_encoding_23__D, Charset_get_body_encoding_23__v, vec![]),
        );
        ns.set(
            S::get_output_charset,
            p::Func::plain(&Charset_get_output_charset_24__D, Charset_get_output_charset_24__v, vec![]),
        );
        ns.set(S::header_encode, p::Func::plain(&Charset_header_encode_26__D, Charset_header_encode_26__v, vec![]));
        ns.set(
            S::header_encode_lines,
            p::Func::plain(&Charset_header_encode_lines_28__D, Charset_header_encode_lines_28__v, vec![]),
        );
        ns.set(S::_get_encoder, p::Func::plain(&Charset__get_encoder_33__D, Charset__get_encoder_33__v, vec![]));
        ns.set(S::body_encode, p::Func::plain(&Charset_body_encode_34__D, Charset_body_encode_34__v, vec![]));
        let made = p::build_class("Charset", "Charset", __NAME, vec![], ns)?;
        made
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
pub fn g____all__() -> R {
    __g(0)
}
pub fn g__QP() -> R {
    __g(1)
}
pub fn g__BASE64() -> R {
    __g(2)
}
pub fn g__SHORTEST() -> R {
    __g(3)
}
pub fn g__RFC2047_CHROME_LEN() -> R {
    __g(4)
}
pub fn g__DEFAULT_CHARSET() -> R {
    __g(5)
}
pub fn g__UNKNOWN8BIT() -> R {
    __g(6)
}
pub fn g__EMPTYSTRING() -> R {
    __g(7)
}
pub fn g__CHARSETS() -> R {
    __g(8)
}
pub fn g__ALIASES() -> R {
    __g(9)
}
pub fn g__CODEC_MAP() -> R {
    __g(10)
}
pub fn g__Charset() -> R {
    __g(11)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "partial" => __k(60),
        "email" => crate::email::module(),
        "errors" => crate::email::errors::module(),
        "encode_7or8bit" => crate::email::encoders::encode_7or8bit__f(),
        "add_charset" => add_charset__f(),
        "add_alias" => add_alias__f(),
        "add_codec" => add_codec__f(),
        "_encode" => _encode__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(16); static __K: p::Globals = p::Globals::new(61); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Charset"),
    || Val::str("add_alias"),
    || Val::str("add_charset"),
    || Val::str("add_codec"),
    || Val::str("us-ascii"),
    || Val::str("unknown-8bit"),
    || Val::str(""),
    || Val::str("iso-8859-1"),
    || Val::str("iso-8859-2"),
    || Val::str("iso-8859-3"),
    || Val::str("iso-8859-4"),
    || Val::str("iso-8859-9"),
    || Val::str("iso-8859-10"),
    || Val::str("iso-8859-13"),
    || Val::str("iso-8859-14"),
    || Val::str("iso-8859-15"),
    || Val::str("iso-8859-16"),
    || Val::str("windows-1252"),
    || Val::str("viscii"),
    || Val::tuple([Val::None, Val::None, Val::None]),
    || Val::str("big5"),
    || Val::str("gb2312"),
    || Val::str("euc-jp"),
    || Val::str("iso-2022-jp"),
    || Val::str("shift_jis"),
    || Val::str("koi8-r"),
    || Val::str("utf-8"),
    || Val::str("latin_1"),
    || Val::str("latin-1"),
    || Val::str("latin_2"),
    || Val::str("latin-2"),
    || Val::str("latin_3"),
    || Val::str("latin-3"),
    || Val::str("latin_4"),
    || Val::str("latin-4"),
    || Val::str("latin_5"),
    || Val::str("latin-5"),
    || Val::str("latin_6"),
    || Val::str("latin-6"),
    || Val::str("latin_7"),
    || Val::str("latin-7"),
    || Val::str("latin_8"),
    || Val::str("latin-8"),
    || Val::str("latin_9"),
    || Val::str("latin-9"),
    || Val::str("latin_10"),
    || Val::str("latin-10"),
    || Val::str("cp949"),
    || Val::str("ks_c_5601-1987"),
    || Val::str("euc_jp"),
    || Val::str("euc_kr"),
    || Val::str("euc-kr"),
    || Val::str("ascii"),
    || Val::str("eucgb2312_cn"),
    || Val::str("big5_tw"),
    || Val::str("SHORTEST not allowed for body_enc"),
    || Val::str("surrogateescape"),
    || Val::str("quoted-printable"),
    || Val::str("base64"),
    || Val::str("latin1"),
    || p::native_attr(&p::functools::module(), S::partial),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "QP",
    "BASE64",
    "SHORTEST",
    "RFC2047_CHROME_LEN",
    "DEFAULT_CHARSET",
    "UNKNOWN8BIT",
    "EMPTYSTRING",
    "CHARSETS",
    "ALIASES",
    "CODEC_MAP",
    "Charset",
    "add_charset",
    "add_alias",
    "add_codec",
    "_encode",
];
pub fn add_charset(mut charset: Val, mut header_enc: Val, mut body_enc: Val, mut output_charset: Val) -> R {
    if p::eq(&body_enc, &__g(3)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(55)]))?);
            return Err(e);
        }
    }
    let t4_ = Val::tuple([header_enc.clone(), body_enc.clone(), output_charset.clone()]);
    p::setitem(&__g(8)?, &charset, t4_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn add_charset__v(a: &mut [Val]) -> R {
    add_charset(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static add_charset__D: p::FnDef = p::FnDef {
    name: "add_charset",
    qualname: "add_charset",
    module: __NAME,
    params: &[
        (S::charset, p::Kind::Normal),
        (S::header_enc, p::Kind::Normal),
        (S::body_enc, p::Kind::Normal),
        (S::output_charset, p::Kind::Normal),
    ],
};
pub fn add_charset__f() -> Val {
    p::cached(&__G, 12, || {
        p::Func::plain(&add_charset__D, add_charset__v, vec![Val::Unbound, Val::None, Val::None, Val::None])
    })
}
pub fn add_alias(mut alias: Val, mut canonical: Val) -> R {
    let t5_ = canonical.clone();
    p::setitem(&__g(9)?, &alias, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn add_alias__v(a: &mut [Val]) -> R {
    add_alias(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static add_alias__D: p::FnDef = p::FnDef {
    name: "add_alias",
    qualname: "add_alias",
    module: __NAME,
    params: &[(S::alias, p::Kind::Normal), (S::canonical, p::Kind::Normal)],
};
pub fn add_alias__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&add_alias__D, add_alias__v, vec![]))
}
pub fn add_codec(mut charset: Val, mut codecname: Val) -> R {
    let t6_ = codecname.clone();
    p::setitem(&__g(10)?, &charset, t6_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn add_codec__v(a: &mut [Val]) -> R {
    add_codec(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static add_codec__D: p::FnDef = p::FnDef {
    name: "add_codec",
    qualname: "add_codec",
    module: __NAME,
    params: &[(S::charset, p::Kind::Normal), (S::codecname, p::Kind::Normal)],
};
pub fn add_codec__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&add_codec__D, add_codec__v, vec![]))
}
pub fn _encode(mut string: Val, mut codec: Val) -> R {
    if p::eq(&codec, &__g(6)?)? {
        return Ok(p::call_method(&string, S::encode, Args::from([__k(52), __k(56)]))?);
    } else {
        return Ok(p::call_method(&string, S::encode, Args::from([codec.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _encode__v(a: &mut [Val]) -> R {
    _encode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _encode__D: p::FnDef = p::FnDef {
    name: "_encode",
    qualname: "_encode",
    module: __NAME,
    params: &[(S::string, p::Kind::Normal), (S::codec, p::Kind::Normal)],
};
pub fn _encode__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&_encode__D, _encode__v, vec![]))
}
pub fn Charset___init___7(mut self_: Val, mut input_charset: Val) -> R {
    let mut henc = Val::Unbound;
    let mut benc = Val::Unbound;
    let mut conv = Val::Unbound;
    let r9_: R<()> = 'try8_: {
        if p::is_a(&input_charset, T::Str) {
            p::t!('try8_, p::call_method(&input_charset, S::encode, Args::from([__k(52)])));
        } else {
            input_charset = p::t!('try8_, p::construct(T::Str, Args::from([input_charset.clone(), __k(52)])));
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r9_ {
        Ok(()) => {}
        Err(e10_) => {
            if e10_.is(T::UnicodeError) {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__CharsetError()?,
                        Args::from([input_charset.clone()]),
                    )?)
                    .during(&e10_);
                    return Err(e);
                }
            } else {
                return Err(e10_);
            }
        }
    }
    input_charset = p::call_method(&input_charset, S::lower, Args::default())?;
    let t11_ = p::call_method(&__g(9)?, S::get, Args::from([input_charset.clone(), input_charset.clone()]))?;
    p::set_attr(&self_, S::input_charset, t11_)?;
    let t12_ = p::call_method(
        &__g(8)?,
        S::get,
        Args::from([p::attr(&self_, S::input_charset)?, Val::tuple([__g(3)?, __g(2)?, Val::None])]),
    )?;
    let [t13_, t14_, t15_] = p::unpack::<3>(&t12_)?;
    henc = t13_;
    benc = t14_;
    conv = t15_;
    if !p::truthy(&conv)? {
        conv = p::attr(&self_, S::input_charset)?;
    }
    let t16_ = henc.clone();
    p::set_attr(&self_, S::header_encoding, t16_)?;
    let t17_ = benc.clone();
    p::set_attr(&self_, S::body_encoding, t17_)?;
    let t18_ = p::call_method(&__g(9)?, S::get, Args::from([conv.clone(), conv.clone()]))?;
    p::set_attr(&self_, S::output_charset, t18_)?;
    let t19_ = p::call_method(
        &__g(10)?,
        S::get,
        Args::from([p::attr(&self_, S::input_charset)?, p::attr(&self_, S::input_charset)?]),
    )?;
    p::set_attr(&self_, S::input_codec, t19_)?;
    let t20_ = p::call_method(
        &__g(10)?,
        S::get,
        Args::from([p::attr(&self_, S::output_charset)?, p::attr(&self_, S::output_charset)?]),
    )?;
    p::set_attr(&self_, S::output_codec, t20_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset___init___7__v(a: &mut [Val]) -> R {
    Charset___init___7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Charset___init___7__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Charset.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::input_charset, p::Kind::Normal)],
};
pub fn Charset___repr___21(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::input_charset)?, S::lower, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset___repr___21__v(a: &mut [Val]) -> R {
    Charset___repr___21(std::mem::take(&mut a[0]))
}
static Charset___repr___21__D: p::FnDef =
    p::FnDef { name: "__repr__", qualname: "Charset.__repr__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Charset___eq___22(mut self_: Val, mut other: Val) -> R {
    return Ok(p::eq_v(
        &Val::Str(p::str(&self_)?),
        &p::call_method(&Val::Str(p::str(&other)?), S::lower, Args::default())?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset___eq___22__v(a: &mut [Val]) -> R {
    Charset___eq___22(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Charset___eq___22__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Charset.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Charset_get_body_encoding_23(mut self_: Val) -> R {
    if !p::ne(&p::attr(&self_, S::body_encoding)?, &__g(3)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if p::eq(&p::attr(&self_, S::body_encoding)?, &__g(1)?)? {
        return Ok(__k(57));
    } else {
        if p::eq(&p::attr(&self_, S::body_encoding)?, &__g(2)?)? {
            return Ok(__k(58));
        } else {
            return Ok(crate::email::encoders::encode_7or8bit__f());
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset_get_body_encoding_23__v(a: &mut [Val]) -> R {
    Charset_get_body_encoding_23(std::mem::take(&mut a[0]))
}
static Charset_get_body_encoding_23__D: p::FnDef = p::FnDef {
    name: "get_body_encoding",
    qualname: "Charset.get_body_encoding",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Charset_get_output_charset_24(mut self_: Val) -> R {
    return Ok({
        let t25_ = p::attr(&self_, S::output_charset)?;
        if !p::truthy(&t25_)? { p::attr(&self_, S::input_charset)? } else { t25_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset_get_output_charset_24__v(a: &mut [Val]) -> R {
    Charset_get_output_charset_24(std::mem::take(&mut a[0]))
}
static Charset_get_output_charset_24__D: p::FnDef = p::FnDef {
    name: "get_output_charset",
    qualname: "Charset.get_output_charset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Charset_header_encode_26(mut self_: Val, mut string: Val) -> R {
    let mut codec = Val::Unbound;
    let mut header_bytes = Val::Unbound;
    let mut encoder_module = Val::Unbound;
    codec = {
        let t27_ = p::attr(&self_, S::output_codec)?;
        if !p::truthy(&t27_)? { __k(4) } else { t27_ }
    };
    header_bytes = _encode(string.clone(), codec.clone())?;
    encoder_module = p::call_method(&self_, S::_get_encoder, Args::from([header_bytes.clone()]))?;
    if encoder_module.is_none() {
        return Ok(string.clone());
    }
    return Ok(p::call_method(&encoder_module, S::header_encode, Args::from([header_bytes.clone(), codec.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset_header_encode_26__v(a: &mut [Val]) -> R {
    Charset_header_encode_26(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Charset_header_encode_26__D: p::FnDef = p::FnDef {
    name: "header_encode",
    qualname: "Charset.header_encode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal)],
};
pub fn Charset_header_encode_lines_28(mut self_: Val, mut string: Val, mut maxlengths: Val) -> R {
    let mut codec = Val::Unbound;
    let mut header_bytes = Val::Unbound;
    let mut encoder_module = Val::Unbound;
    let mut encoder = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut extra = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut current_line = Val::Unbound;
    let mut maxlen = Val::Unbound;
    let mut character = Val::Unbound;
    let mut this_line = Val::Unbound;
    let mut length = Val::Unbound;
    let mut joined_line = Val::Unbound;
    codec = {
        let t29_ = p::attr(&self_, S::output_codec)?;
        if !p::truthy(&t29_)? { __k(4) } else { t29_ }
    };
    header_bytes = _encode(string.clone(), codec.clone())?;
    encoder_module = p::call_method(&self_, S::_get_encoder, Args::from([header_bytes.clone()]))?;
    encoder = p::functools::partial(
        Args::from([p::attr(&encoder_module, S::header_encode)?]).with(S::charset, codec.clone()),
    )?;
    charset = p::call_method(&self_, S::get_output_charset, Args::default())?;
    extra = p::add(p::len(&charset)?, &__g(4)?)?;
    lines = Val::list(vec![]);
    current_line = Val::list(vec![]);
    maxlen = p::sub(&p::builtins::next(&maxlengths)?, &extra)?;
    let mut it30_ = p::iter(&string)?;
    'l32_: while let Some(t31_) = it30_.next()? {
        character = t31_;
        p::call_method(&current_line, S::append, Args::from([character.clone()]))?;
        this_line = p::call_method(&__g(7)?, S::join, Args::from([current_line.clone()]))?;
        length = p::call_method(
            &encoder_module,
            S::header_length,
            Args::from([_encode(this_line.clone(), charset.clone())?]),
        )?;
        if p::gt(&length, &maxlen)? {
            p::call_method(&current_line, S::pop, Args::default())?;
            if (!p::truthy(&lines)? && !p::truthy(&current_line)?) {
                p::call_method(&lines, S::append, Args::from([Val::None]))?;
            } else {
                joined_line = p::call_method(&__g(7)?, S::join, Args::from([current_line.clone()]))?;
                header_bytes = _encode(joined_line.clone(), codec.clone())?;
                p::call_method(
                    &lines,
                    S::append,
                    Args::from([p::call(&encoder, Args::from([header_bytes.clone()]))?]),
                )?;
            }
            current_line = Val::list(vec![character.clone()]);
            maxlen = p::sub(&p::builtins::next(&maxlengths)?, &extra)?;
        }
    }
    joined_line = p::call_method(&__g(7)?, S::join, Args::from([current_line.clone()]))?;
    header_bytes = _encode(joined_line.clone(), codec.clone())?;
    p::call_method(&lines, S::append, Args::from([p::call(&encoder, Args::from([header_bytes.clone()]))?]))?;
    return Ok(lines.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset_header_encode_lines_28__v(a: &mut [Val]) -> R {
    Charset_header_encode_lines_28(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Charset_header_encode_lines_28__D: p::FnDef = p::FnDef {
    name: "header_encode_lines",
    qualname: "Charset.header_encode_lines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal), (S::maxlengths, p::Kind::Normal)],
};
pub fn Charset__get_encoder_33(mut self_: Val, mut header_bytes: Val) -> R {
    let mut len64 = Val::Unbound;
    let mut lenqp = Val::Unbound;
    if p::eq(&p::attr(&self_, S::header_encoding)?, &__g(2)?)? {
        return Ok(crate::email::base64mime::module());
    } else {
        if p::eq(&p::attr(&self_, S::header_encoding)?, &__g(1)?)? {
            return Ok(crate::email::quoprimime::module());
        } else {
            if p::eq(&p::attr(&self_, S::header_encoding)?, &__g(3)?)? {
                len64 = crate::email::base64mime::header_length(header_bytes.clone())?;
                lenqp = crate::email::quoprimime::header_length(header_bytes.clone())?;
                if p::lt(&len64, &lenqp)? {
                    return Ok(crate::email::base64mime::module());
                } else {
                    return Ok(crate::email::quoprimime::module());
                }
            } else {
                return Ok(Val::None);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset__get_encoder_33__v(a: &mut [Val]) -> R {
    Charset__get_encoder_33(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Charset__get_encoder_33__D: p::FnDef = p::FnDef {
    name: "_get_encoder",
    qualname: "Charset._get_encoder",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::header_bytes, p::Kind::Normal)],
};
pub fn Charset_body_encode_34(mut self_: Val, mut string: Val) -> R {
    if !p::truthy(&string)? {
        return Ok(string.clone());
    }
    if p::same(&p::attr(&self_, S::body_encoding)?, &__g(2)?) {
        if p::is_a(&string, T::Str) {
            string = p::call_method(&string, S::encode, Args::from([p::attr(&self_, S::output_charset)?]))?;
        }
        return Ok(crate::email::base64mime::body_encode(
            string.clone(),
            Val::Int(76i64),
            crate::email::base64mime::__default("body_encode.eol")?,
        )?);
    } else {
        if p::same(&p::attr(&self_, S::body_encoding)?, &__g(1)?) {
            if p::is_a(&string, T::Str) {
                string = p::call_method(&string, S::encode, Args::from([p::attr(&self_, S::output_charset)?]))?;
            }
            string = p::call_method(&string, S::decode, Args::from([__k(59)]))?;
            return Ok(crate::email::quoprimime::body_encode(
                string.clone(),
                Val::Int(76i64),
                crate::email::quoprimime::__default("body_encode.eol")?,
            )?);
        } else {
            if p::is_a(&string, T::Str) {
                string = p::call_method(
                    &p::call_method(&string, S::encode, Args::from([p::attr(&self_, S::output_charset)?]))?,
                    S::decode,
                    Args::from([__k(52)]),
                )?;
            }
            return Ok(string.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Charset_body_encode_34__v(a: &mut [Val]) -> R {
    Charset_body_encode_34(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Charset_body_encode_34__D: p::FnDef = p::FnDef {
    name: "body_encode",
    qualname: "Charset.body_encode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::string, p::Kind::Normal)],
};

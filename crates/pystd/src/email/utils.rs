//! `email.utils`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.utils";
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
        ]),
    );
    crate::datetime::__init()?;
    crate::urllib::__init()?;
    crate::urllib::parse::__init()?;
    crate::email::__init()?;
    crate::email::_parseaddr::__init()?;
    crate::email::__init()?;
    crate::email::_parseaddr::__init()?;
    __set(1, crate::email::_parseaddr::g__AddressList()?);
    crate::email::__init()?;
    crate::email::_parseaddr::__init()?;
    crate::email::__init()?;
    crate::email::_parseaddr::__init()?;
    crate::email::__init()?;
    crate::email::charset::__init()?;
    __set(2, crate::email::charset::g__Charset()?);
    __set(3, __k(15));
    __set(4, __k(16));
    __set(5, __k(16));
    __set(6, __k(17));
    __set(7, __k(18));
    __set(8, p::re::compile(Args::from([__k(19)]))?);
    __set(9, p::re::compile(Args::from([__k(20)]))?);
    __set(10, Val::Bool(true));
    __set(11, p::re::compile(Args::from([__k(68), __k(69)]))?);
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
pub fn g___AddressList() -> R {
    __g(1)
}
pub fn g__Charset() -> R {
    __g(2)
}
pub fn g__COMMASPACE() -> R {
    __g(3)
}
pub fn g__EMPTYSTRING() -> R {
    __g(4)
}
pub fn g__UEMPTYSTRING() -> R {
    __g(5)
}
pub fn g__CRLF() -> R {
    __g(6)
}
pub fn g__TICK() -> R {
    __g(7)
}
pub fn g__specialsre() -> R {
    __g(8)
}
pub fn g__escapesre() -> R {
    __g(9)
}
pub fn g__supports_strict_parsing() -> R {
    __g(10)
}
pub fn g__rfc2231_continuation() -> R {
    __g(11)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "re" => p::re::module(),
        "time" => p::time::module(),
        "random" => __k(79),
        "socket" => __k(80),
        "datetime" => crate::datetime::module(),
        "urllib" => crate::urllib::module(),
        "quote" => crate::email::_parseaddr::quote__f(),
        "mktime_tz" => crate::email::_parseaddr::mktime_tz__f(),
        "parsedate" => crate::email::_parseaddr::parsedate__f(),
        "parsedate_tz" => crate::email::_parseaddr::parsedate_tz__f(),
        "_parsedate_tz" => crate::email::_parseaddr::_parsedate_tz__f(),
        "_has_surrogates" => _has_surrogates__f(),
        "_sanitize" => _sanitize__f(),
        "formataddr" => formataddr__f(),
        "_iter_escaped_chars" => _iter_escaped_chars__f(),
        "_strip_quoted_realnames" => _strip_quoted_realnames__f(),
        "getaddresses" => getaddresses__f(),
        "_check_parenthesis" => _check_parenthesis__f(),
        "_pre_parse_validation" => _pre_parse_validation__f(),
        "_post_parse_validation" => _post_parse_validation__f(),
        "_format_timetuple_and_zone" => _format_timetuple_and_zone__f(),
        "formatdate" => formatdate__f(),
        "format_datetime" => format_datetime__f(),
        "make_msgid" => make_msgid__f(),
        "parsedate_to_datetime" => parsedate_to_datetime__f(),
        "parseaddr" => parseaddr__f(),
        "unquote" => unquote__f(),
        "decode_rfc2231" => decode_rfc2231__f(),
        "encode_rfc2231" => encode_rfc2231__f(),
        "decode_params" => decode_params__f(),
        "collapse_rfc2231_value" => collapse_rfc2231_value__f(),
        "localtime" => localtime__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(33); static __K: p::Globals = p::Globals::new(81); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("collapse_rfc2231_value"),
    || Val::str("decode_params"),
    || Val::str("decode_rfc2231"),
    || Val::str("encode_rfc2231"),
    || Val::str("formataddr"),
    || Val::str("formatdate"),
    || Val::str("format_datetime"),
    || Val::str("getaddresses"),
    || Val::str("make_msgid"),
    || Val::str("mktime_tz"),
    || Val::str("parseaddr"),
    || Val::str("parsedate"),
    || Val::str("parsedate_tz"),
    || Val::str("parsedate_to_datetime"),
    || Val::str("unquote"),
    || Val::str(", "),
    || Val::str(""),
    || Val::str("\r\n"),
    || Val::str("'"),
    || Val::str("[][\\\\()<>@,:;\".]"),
    || Val::str("[\\\\\"]"),
    || Val::str("utf-8"),
    || Val::str("surrogateescape"),
    || Val::str("replace"),
    || Val::str("ascii"),
    || Val::str("\""),
    || Val::str("\\\\\\g<0>"),
    || Val::str("%s%s%s <%s>"),
    || Val::str("%s <%s>"),
    || Val::str("\\"),
    || Val::str(","),
    || Val::tuple([Val::str(""), Val::str("")]),
    || Val::str("('', '')"),
    || Val::str("["),
    || Val::str("Mon"),
    || Val::str("Tue"),
    || Val::str("Wed"),
    || Val::str("Thu"),
    || Val::str("Fri"),
    || Val::str("Sat"),
    || Val::str("Sun"),
    || Val::str("Jan"),
    || Val::str("Feb"),
    || Val::str("Mar"),
    || Val::str("Apr"),
    || Val::str("May"),
    || Val::str("Jun"),
    || Val::str("Jul"),
    || Val::str("Aug"),
    || Val::str("Sep"),
    || Val::str("Oct"),
    || Val::str("Nov"),
    || Val::str("Dec"),
    || Val::str("%s, %02d %s %04d %02d:%02d:%02d %s"),
    || Val::str("usegmt option requires a UTC datetime"),
    || Val::str("GMT"),
    || Val::str("-0000"),
    || Val::str("%z"),
    || p::stub("random.getrandbits"),
    || Val::str("."),
    || p::stub("socket.getfqdn"),
    || Val::str("<%d.%d.%d%s@%s>"),
    || Val::str("Invalid date value or format \"%s\""),
    || Val::str("\\\\"),
    || Val::str("\\\""),
    || Val::str("<"),
    || Val::str(">"),
    || Val::str("%s'%s'%s"),
    || Val::str("^(?P<name>\\w+)\\*((?P<num>[0-9]+)\\*?)?$"),
    || p::native_attr(&p::re::module(), S::ASCII),
    || Val::str("*"),
    || Val::str("name"),
    || Val::str("num"),
    || Val::str("\"%s\""),
    || Val::str("latin-1"),
    || Val::str("raw-unicode-escape"),
    || Val::str("The 'isdst' parameter to 'localtime'"),
    || Val::str("{name} is deprecated and slated for removal in Python {remove}"),
    || Val::tuple([Val::Int(3i64), Val::Int(14i64)]),
    || p::stub("random"),
    || p::stub("socket"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "_AddressList",
    "Charset",
    "COMMASPACE",
    "EMPTYSTRING",
    "UEMPTYSTRING",
    "CRLF",
    "TICK",
    "specialsre",
    "escapesre",
    "supports_strict_parsing",
    "rfc2231_continuation",
    "_has_surrogates",
    "_sanitize",
    "formataddr",
    "_iter_escaped_chars",
    "_strip_quoted_realnames",
    "getaddresses",
    "_check_parenthesis",
    "_pre_parse_validation",
    "_post_parse_validation",
    "_format_timetuple_and_zone",
    "formatdate",
    "format_datetime",
    "make_msgid",
    "parsedate_to_datetime",
    "parseaddr",
    "unquote",
    "decode_rfc2231",
    "encode_rfc2231",
    "decode_params",
    "collapse_rfc2231_value",
    "localtime",
];
pub fn _has_surrogates(mut s: Val) -> R {
    let r2_: R<()> = 'try1_: {
        p::t!('try1_, p::call_method(&s, S::encode, Args::default()));
        return Ok(Val::Bool(false));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::UnicodeEncodeError) {
                return Ok(Val::Bool(true));
            } else {
                return Err(e3_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _has_surrogates__v(a: &mut [Val]) -> R {
    _has_surrogates(std::mem::take(&mut a[0]))
}
static _has_surrogates__D: p::FnDef = p::FnDef {
    name: "_has_surrogates",
    qualname: "_has_surrogates",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal)],
};
pub fn _has_surrogates__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&_has_surrogates__D, _has_surrogates__v, vec![]))
}
pub fn _sanitize(mut string: Val) -> R {
    let mut original_bytes = Val::Unbound;
    original_bytes = p::call_method(&string, S::encode, Args::from([__k(21), __k(22)]))?;
    return Ok(p::call_method(&original_bytes, S::decode, Args::from([__k(21), __k(23)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _sanitize__v(a: &mut [Val]) -> R {
    _sanitize(std::mem::take(&mut a[0]))
}
static _sanitize__D: p::FnDef =
    p::FnDef { name: "_sanitize", qualname: "_sanitize", module: __NAME, params: &[(S::string, p::Kind::Normal)] };
pub fn _sanitize__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&_sanitize__D, _sanitize__v, vec![]))
}
pub fn formataddr(mut pair: Val, mut charset: Val) -> R {
    let mut name = Val::Unbound;
    let mut address = Val::Unbound;
    let mut encoded_name = Val::Unbound;
    let mut quotes = Val::Unbound;
    let t4_ = pair.clone();
    let [t5_, t6_] = p::unpack::<2>(&t4_)?;
    name = t5_;
    address = t6_;
    p::call_method(&address, S::encode, Args::from([__k(24)]))?;
    if p::truthy(&name)? {
        let r8_: R<()> = 'try7_: {
            p::t!('try7_, p::call_method(&name, S::encode, Args::from([__k(24)])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r8_ {
            Ok(()) => {
                quotes = __k(16);
                if p::truthy(&p::call_method(&__g(8)?, S::search, Args::from([name.clone()]))?)? {
                    quotes = __k(25);
                }
                name = p::call_method(&__g(9)?, S::sub, Args::from([__k(26), name.clone()]))?;
                return Ok(p::modulo(
                    &__k(27),
                    &Val::tuple([quotes.clone(), name.clone(), quotes.clone(), address.clone()]),
                )?);
            }
            Err(e9_) => {
                if e9_.is(T::UnicodeEncodeError) {
                    if p::is_a(&charset, T::Str) {
                        charset = p::call(&crate::email::charset::g__Charset()?, Args::from([charset.clone()]))?;
                    }
                    encoded_name = p::call_method(&charset, S::header_encode, Args::from([name.clone()]))?;
                    return Ok(p::modulo(&__k(28), &Val::tuple([encoded_name.clone(), address.clone()]))?);
                } else {
                    return Err(e9_);
                }
            }
        }
    }
    return Ok(address.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn formataddr__v(a: &mut [Val]) -> R {
    formataddr(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static formataddr__D: p::FnDef = p::FnDef {
    name: "formataddr",
    qualname: "formataddr",
    module: __NAME,
    params: &[(S::pair, p::Kind::Normal), (S::charset, p::Kind::Normal)],
};
pub fn formataddr__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&formataddr__D, formataddr__v, vec![Val::Unbound, Val::str("utf-8")]))
}
pub fn _iter_escaped_chars(mut addr: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut pos = Val::Unbound;
        let mut escape = Val::Unbound;
        let mut ch = Val::Unbound;
        pos = Val::Int(0i64);
        escape = Val::Bool(false);
        let mut it10_ = p::builtins::enumerate(&addr, &Val::Unbound)?;
        'l12_: while let Some(t11_) = it10_.next()? {
            let [t13_, t14_] = p::unpack::<2>(&t11_)?;
            pos = t13_;
            ch = t14_;
            if p::truthy(&escape)? {
                y__.give(Val::tuple([pos.clone(), p::add(&__k(29), &ch)?])).await?;
                escape = Val::Bool(false);
            } else {
                if p::eq_str(&ch, "\\")? {
                    escape = Val::Bool(true);
                } else {
                    y__.give(Val::tuple([pos.clone(), ch.clone()])).await?;
                }
            }
        }
        if p::truthy(&escape)? {
            y__.give(Val::tuple([pos.clone(), __k(29)])).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _iter_escaped_chars__v(a: &mut [Val]) -> R {
    _iter_escaped_chars(std::mem::take(&mut a[0]))
}
static _iter_escaped_chars__D: p::FnDef = p::FnDef {
    name: "_iter_escaped_chars",
    qualname: "_iter_escaped_chars",
    module: __NAME,
    params: &[(S::addr, p::Kind::Normal)],
};
pub fn _iter_escaped_chars__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&_iter_escaped_chars__D, _iter_escaped_chars__v, vec![]))
}
pub fn _strip_quoted_realnames(mut addr: Val) -> R {
    let mut start = Val::Unbound;
    let mut open_pos = Val::Unbound;
    let mut result = Val::Unbound;
    let mut pos = Val::Unbound;
    let mut ch = Val::Unbound;
    if !p::contains(&addr, &__k(25))? {
        return Ok(addr.clone());
    }
    start = Val::Int(0i64);
    open_pos = Val::None;
    result = Val::list(vec![]);
    let mut it15_ = p::iter(&_iter_escaped_chars(addr.clone())?)?;
    'l17_: while let Some(t16_) = it15_.next()? {
        let [t18_, t19_] = p::unpack::<2>(&t16_)?;
        pos = t18_;
        ch = t19_;
        if p::eq_str(&ch, "\"")? {
            if open_pos.is_none() {
                open_pos = pos.clone();
            } else {
                if p::ne(&start, &open_pos)? {
                    p::call_method(&result, S::append, Args::from([p::slice(&addr, &start, &open_pos, &Val::None)?]))?;
                }
                start = p::add(&pos, 1i64)?;
                open_pos = Val::None;
            }
        }
    }
    if p::lt(&start, p::len(&addr)?)? {
        p::call_method(&result, S::append, Args::from([p::slice(&addr, &start, &Val::None, &Val::None)?]))?;
    }
    return Ok(p::strs::join("", &result)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _strip_quoted_realnames__v(a: &mut [Val]) -> R {
    _strip_quoted_realnames(std::mem::take(&mut a[0]))
}
static _strip_quoted_realnames__D: p::FnDef = p::FnDef {
    name: "_strip_quoted_realnames",
    qualname: "_strip_quoted_realnames",
    module: __NAME,
    params: &[(S::addr, p::Kind::Normal)],
};
pub fn _strip_quoted_realnames__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&_strip_quoted_realnames__D, _strip_quoted_realnames__v, vec![]))
}
pub fn getaddresses(mut fieldvalues: Val, mut strict: Val) -> R {
    let mut all = Val::Unbound;
    let mut a = Val::Unbound;
    let mut addr = Val::Unbound;
    let mut result = Val::Unbound;
    let mut n = Val::Unbound;
    let mut v = Val::Unbound;
    if !p::truthy(&strict)? {
        all = p::call_method(
            &__g(3)?,
            S::join,
            Args::from([Val::list({
                let mut v20_: Vec<Val> = vec![];
                let mut it21_ = p::iter(&fieldvalues)?;
                while let Some(t22_) = it21_.next()? {
                    let mut v = Val::Unbound;
                    v = t22_;
                    v20_.push(Val::Str(p::str(&v)?));
                }
                v20_
            })]),
        )?;
        a = p::call(&crate::email::_parseaddr::g__AddressList()?, Args::from([all.clone()]))?;
        return Ok(p::attr(&a, S::addresslist)?);
    }
    fieldvalues = {
        let mut v23_: Vec<Val> = vec![];
        let mut it24_ = p::iter(&fieldvalues)?;
        while let Some(t25_) = it24_.next()? {
            let mut v = Val::Unbound;
            v = t25_;
            v23_.push(Val::Str(p::str(&v)?));
        }
        Val::list(v23_)
    };
    fieldvalues = _pre_parse_validation(fieldvalues.clone())?;
    addr = p::call_method(&__g(3)?, S::join, Args::from([fieldvalues.clone()]))?;
    a = p::call(&crate::email::_parseaddr::g__AddressList()?, Args::from([addr.clone()]))?;
    result = _post_parse_validation(p::attr(&a, S::addresslist)?)?;
    n = Val::Int(0i64);
    let mut it26_ = p::iter(&fieldvalues)?;
    'l28_: while let Some(t27_) = it26_.next()? {
        v = t27_;
        v = _strip_quoted_realnames(v.clone())?;
        p::augment(p::Op::Add, p::add(1i64, &p::call_method(&v, S::count, Args::from([__k(30)]))?)?, &mut n)?;
    }
    if p::ne(p::len(&result)?, &n)? {
        return Ok(Val::list(vec![__k(31)]));
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getaddresses__v(a: &mut [Val]) -> R {
    getaddresses(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static getaddresses__D: p::FnDef = p::FnDef {
    name: "getaddresses",
    qualname: "getaddresses",
    module: __NAME,
    params: &[(S::fieldvalues, p::Kind::Normal), (S::strict, p::Kind::KeywordOnly)],
};
pub fn getaddresses__f() -> Val {
    p::cached(&__G, 17, || p::Func::plain(&getaddresses__D, getaddresses__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn _check_parenthesis(mut addr: Val) -> R {
    let mut opens = Val::Unbound;
    let mut pos = Val::Unbound;
    let mut ch = Val::Unbound;
    addr = _strip_quoted_realnames(addr.clone())?;
    opens = Val::Int(0i64);
    let mut it29_ = p::iter(&_iter_escaped_chars(addr.clone())?)?;
    'l31_: while let Some(t30_) = it29_.next()? {
        let [t32_, t33_] = p::unpack::<2>(&t30_)?;
        pos = t32_;
        ch = t33_;
        if p::eq_str(&ch, "(")? {
            p::augment(p::Op::Add, Val::Int(1i64), &mut opens)?;
        } else {
            if p::eq_str(&ch, ")")? {
                p::augment(p::Op::Sub, Val::Int(1i64), &mut opens)?;
                if p::lt(&opens, 0i64)? {
                    return Ok(Val::Bool(false));
                }
            }
        }
    }
    return Ok(p::eq_v(&opens, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_parenthesis__v(a: &mut [Val]) -> R {
    _check_parenthesis(std::mem::take(&mut a[0]))
}
static _check_parenthesis__D: p::FnDef = p::FnDef {
    name: "_check_parenthesis",
    qualname: "_check_parenthesis",
    module: __NAME,
    params: &[(S::addr, p::Kind::Normal)],
};
pub fn _check_parenthesis__f() -> Val {
    p::cached(&__G, 18, || p::Func::plain(&_check_parenthesis__D, _check_parenthesis__v, vec![]))
}
pub fn _pre_parse_validation(mut email_header_fields: Val) -> R {
    let mut accepted_values = Val::Unbound;
    let mut v = Val::Unbound;
    accepted_values = Val::list(vec![]);
    let mut it34_ = p::iter(&email_header_fields)?;
    'l36_: while let Some(t35_) = it34_.next()? {
        v = t35_;
        if !p::truthy(&_check_parenthesis(v.clone())?)? {
            v = __k(32);
        }
        p::call_method(&accepted_values, S::append, Args::from([v.clone()]))?;
    }
    return Ok(accepted_values.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _pre_parse_validation__v(a: &mut [Val]) -> R {
    _pre_parse_validation(std::mem::take(&mut a[0]))
}
static _pre_parse_validation__D: p::FnDef = p::FnDef {
    name: "_pre_parse_validation",
    qualname: "_pre_parse_validation",
    module: __NAME,
    params: &[(S::email_header_fields, p::Kind::Normal)],
};
pub fn _pre_parse_validation__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&_pre_parse_validation__D, _pre_parse_validation__v, vec![]))
}
pub fn _post_parse_validation(mut parsed_email_header_tuples: Val) -> R {
    let mut accepted_values = Val::Unbound;
    let mut v = Val::Unbound;
    accepted_values = Val::list(vec![]);
    let mut it37_ = p::iter(&parsed_email_header_tuples)?;
    'l39_: while let Some(t38_) = it37_.next()? {
        v = t38_;
        if p::contains(&p::at(&v, 1i64)?, &__k(33))? {
            v = __k(31);
        }
        p::call_method(&accepted_values, S::append, Args::from([v.clone()]))?;
    }
    return Ok(accepted_values.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _post_parse_validation__v(a: &mut [Val]) -> R {
    _post_parse_validation(std::mem::take(&mut a[0]))
}
static _post_parse_validation__D: p::FnDef = p::FnDef {
    name: "_post_parse_validation",
    qualname: "_post_parse_validation",
    module: __NAME,
    params: &[(S::parsed_email_header_tuples, p::Kind::Normal)],
};
pub fn _post_parse_validation__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&_post_parse_validation__D, _post_parse_validation__v, vec![]))
}
pub fn _format_timetuple_and_zone(mut timetuple: Val, mut zone: Val) -> R {
    return Ok(p::modulo(
        &__k(53),
        &Val::tuple([
            p::getitem(
                &Val::list(vec![__k(34), __k(35), __k(36), __k(37), __k(38), __k(39), __k(40)]),
                &p::at(&timetuple, 6i64)?,
            )?,
            p::at(&timetuple, 2i64)?,
            p::getitem(
                &Val::list(vec![
                    __k(41),
                    __k(42),
                    __k(43),
                    __k(44),
                    __k(45),
                    __k(46),
                    __k(47),
                    __k(48),
                    __k(49),
                    __k(50),
                    __k(51),
                    __k(52),
                ]),
                &p::sub(&p::at(&timetuple, 1i64)?, 1i64)?,
            )?,
            p::at(&timetuple, 0i64)?,
            p::at(&timetuple, 3i64)?,
            p::at(&timetuple, 4i64)?,
            p::at(&timetuple, 5i64)?,
            zone.clone(),
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _format_timetuple_and_zone__v(a: &mut [Val]) -> R {
    _format_timetuple_and_zone(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _format_timetuple_and_zone__D: p::FnDef = p::FnDef {
    name: "_format_timetuple_and_zone",
    qualname: "_format_timetuple_and_zone",
    module: __NAME,
    params: &[(S::timetuple, p::Kind::Normal), (S::zone, p::Kind::Normal)],
};
pub fn _format_timetuple_and_zone__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&_format_timetuple_and_zone__D, _format_timetuple_and_zone__v, vec![]))
}
pub fn formatdate(mut timeval: Val, mut localtime: Val, mut usegmt: Val) -> R {
    let mut dt = Val::Unbound;
    if timeval.is_none() {
        timeval = p::time::time(Args::default())?;
    }
    dt = p::call_method(
        &crate::datetime::g__datetime()?,
        S::fromtimestamp,
        Args::from([timeval.clone(), p::attr(&crate::datetime::g__timezone()?, S::utc)?]),
    )?;
    if p::truthy(&localtime)? {
        dt = p::call_method(&dt, S::astimezone, Args::default())?;
        usegmt = Val::Bool(false);
    } else {
        if !p::truthy(&usegmt)? {
            dt = p::call_method(&dt, S::replace, Args::default().with(S::tzinfo, Val::None))?;
        }
    }
    return Ok(format_datetime(dt.clone(), usegmt.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn formatdate__v(a: &mut [Val]) -> R {
    formatdate(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static formatdate__D: p::FnDef = p::FnDef {
    name: "formatdate",
    qualname: "formatdate",
    module: __NAME,
    params: &[(S::timeval, p::Kind::Normal), (S::localtime, p::Kind::Normal), (S::usegmt, p::Kind::Normal)],
};
pub fn formatdate__f() -> Val {
    p::cached(&__G, 22, || {
        p::Func::plain(&formatdate__D, formatdate__v, vec![Val::None, Val::Bool(false), Val::Bool(false)])
    })
}
pub fn format_datetime(mut dt: Val, mut usegmt: Val) -> R {
    let mut now = Val::Unbound;
    let mut zone = Val::Unbound;
    now = p::call_method(&dt, S::timetuple, Args::default())?;
    if p::truthy(&usegmt)? {
        if (p::attr(&dt, S::tzinfo)?.is_none()
            || p::ne(&p::attr(&dt, S::tzinfo)?, &p::attr(&crate::datetime::g__timezone()?, S::utc)?)?)
        {
            {
                let e = p::raised(p::construct(T::ValueError, Args::from([__k(54)]))?);
                return Err(e);
            }
        }
        zone = __k(55);
    } else {
        if p::attr(&dt, S::tzinfo)?.is_none() {
            zone = __k(56);
        } else {
            zone = p::call_method(&dt, S::strftime, Args::from([__k(57)]))?;
        }
    }
    return Ok(_format_timetuple_and_zone(now.clone(), zone.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn format_datetime__v(a: &mut [Val]) -> R {
    format_datetime(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static format_datetime__D: p::FnDef = p::FnDef {
    name: "format_datetime",
    qualname: "format_datetime",
    module: __NAME,
    params: &[(S::dt, p::Kind::Normal), (S::usegmt, p::Kind::Normal)],
};
pub fn format_datetime__f() -> Val {
    p::cached(&__G, 23, || {
        p::Func::plain(&format_datetime__D, format_datetime__v, vec![Val::Unbound, Val::Bool(false)])
    })
}
pub fn make_msgid(mut idstring: Val, mut domain: Val) -> R {
    let mut timeval = Val::Unbound;
    let mut pid = Val::Unbound;
    let mut randint = Val::Unbound;
    let mut msgid = Val::Unbound;
    timeval = p::builtins::to_int(&p::mul(&p::time::time(Args::default())?, 100i64)?)?;
    pid = p::os::getpid(Args::default())?;
    randint = p::call(&__k(58), Args::from([Val::Int(64i64)]))?;
    if idstring.is_none() {
        idstring = __k(16);
    } else {
        idstring = p::add(&__k(59), &idstring)?;
    }
    if domain.is_none() {
        domain = p::call(&__k(60), Args::default())?;
    }
    msgid = p::modulo(
        &__k(61),
        &Val::tuple([timeval.clone(), pid.clone(), randint.clone(), idstring.clone(), domain.clone()]),
    )?;
    return Ok(msgid.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make_msgid__v(a: &mut [Val]) -> R {
    make_msgid(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static make_msgid__D: p::FnDef = p::FnDef {
    name: "make_msgid",
    qualname: "make_msgid",
    module: __NAME,
    params: &[(S::idstring, p::Kind::Normal), (S::domain, p::Kind::Normal)],
};
pub fn make_msgid__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&make_msgid__D, make_msgid__v, vec![Val::None, Val::None]))
}
pub fn parsedate_to_datetime(mut data: Val) -> R {
    let mut parsed_date_tz = Val::Unbound;
    let mut dtuple = Val::Unbound;
    let mut tz = Val::Unbound;
    parsed_date_tz = crate::email::_parseaddr::_parsedate_tz(data.clone())?;
    if parsed_date_tz.is_none() {
        {
            let e =
                p::raised(p::construct(T::ValueError, Args::from([p::modulo(&__k(62), &Val::Str(p::str(&data)?))?]))?);
            return Err(e);
        }
    }
    let t40_ = parsed_date_tz.clone();
    let mut r43_ = p::unpack_rest(&t40_, 0, 1)?.into_iter();
    let t41_ = r43_.next().unwrap_or_default();
    let t42_ = r43_.next().unwrap_or_default();
    dtuple = t41_;
    tz = t42_;
    if tz.is_none() {
        return Ok(p::call(&crate::datetime::g__datetime()?, {
            let mut a44_ = Args::default();
            a44_.extend(&p::slice(&dtuple, &Val::None, &Val::Int(6i64), &Val::None)?)?;
            a44_
        })?);
    }
    return Ok(p::call(&crate::datetime::g__datetime()?, {
        let mut a45_ = Args::default();
        a45_.extend(&p::slice(&dtuple, &Val::None, &Val::Int(6i64), &Val::None)?)?;
        a45_ = a45_.with(
            S::tzinfo,
            p::call(
                &crate::datetime::g__timezone()?,
                Args::from([p::call(&crate::datetime::g__timedelta()?, Args::default().with(S::seconds, tz.clone()))?]),
            )?,
        );
        a45_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parsedate_to_datetime__v(a: &mut [Val]) -> R {
    parsedate_to_datetime(std::mem::take(&mut a[0]))
}
static parsedate_to_datetime__D: p::FnDef = p::FnDef {
    name: "parsedate_to_datetime",
    qualname: "parsedate_to_datetime",
    module: __NAME,
    params: &[(S::data, p::Kind::Normal)],
};
pub fn parsedate_to_datetime__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&parsedate_to_datetime__D, parsedate_to_datetime__v, vec![]))
}
pub fn parseaddr(mut addr: Val, mut strict: Val) -> R {
    let mut addrs = Val::Unbound;
    if !p::truthy(&strict)? {
        addrs = p::attr(
            &p::call(&crate::email::_parseaddr::g__AddressList()?, Args::from([addr.clone()]))?,
            S::addresslist,
        )?;
        if !p::truthy(&addrs)? {
            return Ok(__k(31));
        }
        return Ok(p::at(&addrs, 0i64)?);
    }
    if p::is_a(&addr, T::List) {
        addr = p::at(&addr, 0i64)?;
    }
    if !p::is_a(&addr, T::Str) {
        return Ok(__k(31));
    }
    addr = p::at(&_pre_parse_validation(Val::list(vec![addr.clone()]))?, 0i64)?;
    addrs = _post_parse_validation(p::attr(
        &p::call(&crate::email::_parseaddr::g__AddressList()?, Args::from([addr.clone()]))?,
        S::addresslist,
    )?)?;
    if (!p::truthy(&addrs)? || p::gt(p::len(&addrs)?, 1i64)?) {
        return Ok(__k(31));
    }
    return Ok(p::at(&addrs, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn parseaddr__v(a: &mut [Val]) -> R {
    parseaddr(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static parseaddr__D: p::FnDef = p::FnDef {
    name: "parseaddr",
    qualname: "parseaddr",
    module: __NAME,
    params: &[(S::addr, p::Kind::Normal), (S::strict, p::Kind::KeywordOnly)],
};
pub fn parseaddr__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&parseaddr__D, parseaddr__v, vec![Val::Unbound, Val::Bool(true)]))
}
pub fn unquote(mut str: Val) -> R {
    if p::gt(p::len(&str)?, 1i64)? {
        if (p::truthy(&p::call_method(&str, S::startswith, Args::from([__k(25)]))?)?
            && p::truthy(&p::call_method(&str, S::endswith, Args::from([__k(25)]))?)?)
        {
            return Ok(p::call_method(
                &p::call_method(
                    &p::slice(&str, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?,
                    S::replace,
                    Args::from([__k(63), __k(29)]),
                )?,
                S::replace,
                Args::from([__k(64), __k(25)]),
            )?);
        }
        if (p::truthy(&p::call_method(&str, S::startswith, Args::from([__k(65)]))?)?
            && p::truthy(&p::call_method(&str, S::endswith, Args::from([__k(66)]))?)?)
        {
            return Ok(p::slice(&str, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?);
        }
    }
    return Ok(str.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unquote__v(a: &mut [Val]) -> R {
    unquote(std::mem::take(&mut a[0]))
}
static unquote__D: p::FnDef =
    p::FnDef { name: "unquote", qualname: "unquote", module: __NAME, params: &[(S::str, p::Kind::Normal)] };
pub fn unquote__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&unquote__D, unquote__v, vec![]))
}
pub fn decode_rfc2231(mut s: Val) -> R {
    let mut parts = Val::Unbound;
    parts = p::call_method(&s, S::split, Args::from([__g(7)?, Val::Int(2i64)]))?;
    if p::le(p::len(&parts)?, 2i64)? {
        return Ok(Val::tuple([Val::None, Val::None, s.clone()]));
    }
    return Ok(parts.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode_rfc2231__v(a: &mut [Val]) -> R {
    decode_rfc2231(std::mem::take(&mut a[0]))
}
static decode_rfc2231__D: p::FnDef =
    p::FnDef { name: "decode_rfc2231", qualname: "decode_rfc2231", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn decode_rfc2231__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&decode_rfc2231__D, decode_rfc2231__v, vec![]))
}
pub fn encode_rfc2231(mut s: Val, mut charset: Val, mut language: Val) -> R {
    s = crate::urllib::parse::quote(
        s.clone(),
        __k(16),
        {
            let t46_ = charset.clone();
            if !p::truthy(&t46_)? { __k(24) } else { t46_ }
        },
        Val::None,
    )?;
    if (charset.is_none() && language.is_none()) {
        return Ok(s.clone());
    }
    if language.is_none() {
        language = __k(16);
    }
    return Ok(p::modulo(&__k(67), &Val::tuple([charset.clone(), language.clone(), s.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn encode_rfc2231__v(a: &mut [Val]) -> R {
    encode_rfc2231(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static encode_rfc2231__D: p::FnDef = p::FnDef {
    name: "encode_rfc2231",
    qualname: "encode_rfc2231",
    module: __NAME,
    params: &[(S::s, p::Kind::Normal), (S::charset, p::Kind::Normal), (S::language, p::Kind::Normal)],
};
pub fn encode_rfc2231__f() -> Val {
    p::cached(&__G, 29, || {
        p::Func::plain(&encode_rfc2231__D, encode_rfc2231__v, vec![Val::Unbound, Val::None, Val::None])
    })
}
pub fn decode_params(mut params: Val) -> R {
    let mut new_params = Val::Unbound;
    let mut rfc2231_params = Val::Unbound;
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let mut encoded = Val::Unbound;
    let mut mo = Val::Unbound;
    let mut num = Val::Unbound;
    let mut continuations = Val::Unbound;
    let mut extended = Val::Unbound;
    let mut s = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut language = Val::Unbound;
    new_params = Val::list(vec![p::at(&params, 0i64)?]);
    rfc2231_params = Val::dict(Default::default());
    let mut it47_ = p::iter(&p::slice(&params, &Val::Int(1i64), &Val::None, &Val::None)?)?;
    'l49_: while let Some(t48_) = it47_.next()? {
        let [t50_, t51_] = p::unpack::<2>(&t48_)?;
        name = t50_;
        value = t51_;
        encoded = p::call_method(&name, S::endswith, Args::from([__k(70)]))?;
        value = unquote(value.clone())?;
        mo = p::call_method(&__g(11)?, S::r#match, Args::from([name.clone()]))?;
        if p::truthy(&mo)? {
            let t52_ = p::call_method(&mo, S::group, Args::from([__k(71), __k(72)]))?;
            let [t53_, t54_] = p::unpack::<2>(&t52_)?;
            name = t53_;
            num = t54_;
            if !num.is_none() {
                num = p::builtins::to_int(&num)?;
            }
            p::call_method(
                &p::call_method(&rfc2231_params, S::setdefault, Args::from([name.clone(), Val::list(vec![])]))?,
                S::append,
                Args::from([Val::tuple([num.clone(), value.clone(), encoded.clone()])]),
            )?;
        } else {
            p::call_method(
                &new_params,
                S::append,
                Args::from([Val::tuple([
                    name.clone(),
                    p::modulo(&__k(73), &crate::email::_parseaddr::quote(value.clone())?)?,
                ])]),
            )?;
        }
    }
    if p::truthy(&rfc2231_params)? {
        let mut it55_ = p::iter(&p::call_method(&rfc2231_params, S::items, Args::default())?)?;
        'l57_: while let Some(t56_) = it55_.next()? {
            let [t58_, t59_] = p::unpack::<2>(&t56_)?;
            name = t58_;
            continuations = t59_;
            value = Val::list(vec![]);
            extended = Val::Bool(false);
            p::call_method(&continuations, S::sort, Args::default())?;
            let mut it60_ = p::iter(&continuations)?;
            'l62_: while let Some(t61_) = it60_.next()? {
                let [t63_, t64_, t65_] = p::unpack::<3>(&t61_)?;
                num = t63_;
                s = t64_;
                encoded = t65_;
                if p::truthy(&encoded)? {
                    s = crate::urllib::parse::unquote(s.clone(), __k(74), __k(23))?;
                    extended = Val::Bool(true);
                }
                p::call_method(&value, S::append, Args::from([s.clone()]))?;
            }
            value = crate::email::_parseaddr::quote(p::call_method(&__g(4)?, S::join, Args::from([value.clone()]))?)?;
            if p::truthy(&extended)? {
                let t66_ = decode_rfc2231(value.clone())?;
                let [t67_, t68_, t69_] = p::unpack::<3>(&t66_)?;
                charset = t67_;
                language = t68_;
                value = t69_;
                p::call_method(
                    &new_params,
                    S::append,
                    Args::from([Val::tuple([
                        name.clone(),
                        Val::tuple([charset.clone(), language.clone(), p::modulo(&__k(73), &value)?]),
                    ])]),
                )?;
            } else {
                p::call_method(
                    &new_params,
                    S::append,
                    Args::from([Val::tuple([name.clone(), p::modulo(&__k(73), &value)?])]),
                )?;
            }
        }
    }
    return Ok(new_params.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode_params__v(a: &mut [Val]) -> R {
    decode_params(std::mem::take(&mut a[0]))
}
static decode_params__D: p::FnDef = p::FnDef {
    name: "decode_params",
    qualname: "decode_params",
    module: __NAME,
    params: &[(S::params, p::Kind::Normal)],
};
pub fn decode_params__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&decode_params__D, decode_params__v, vec![]))
}
pub fn collapse_rfc2231_value(mut value: Val, mut errors: Val, mut fallback_charset: Val) -> R {
    let mut charset = Val::Unbound;
    let mut language = Val::Unbound;
    let mut text = Val::Unbound;
    let mut rawbytes = Val::Unbound;
    if (!p::is_a(&value, T::Tuple) || p::ne(p::len(&value)?, 3i64)?) {
        return Ok(unquote(value.clone())?);
    }
    let t70_ = value.clone();
    let [t71_, t72_, t73_] = p::unpack::<3>(&t70_)?;
    charset = t71_;
    language = t72_;
    text = t73_;
    if charset.is_none() {
        charset = fallback_charset.clone();
    }
    rawbytes = p::construct(T::Bytes, Args::from([text.clone(), __k(75)]))?;
    let r75_: R<()> = 'try74_: {
        return Ok(
            p::t!('try74_, p::construct(T::Str, Args::from([rawbytes.clone(), charset.clone(), errors.clone()]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r75_ {
        Ok(()) => {}
        Err(e76_) => {
            if e76_.is(T::LookupError) {
                return Ok(unquote(text.clone())?);
            } else {
                return Err(e76_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn collapse_rfc2231_value__v(a: &mut [Val]) -> R {
    collapse_rfc2231_value(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static collapse_rfc2231_value__D: p::FnDef = p::FnDef {
    name: "collapse_rfc2231_value",
    qualname: "collapse_rfc2231_value",
    module: __NAME,
    params: &[(S::value, p::Kind::Normal), (S::errors, p::Kind::Normal), (S::fallback_charset, p::Kind::Normal)],
};
pub fn collapse_rfc2231_value__f() -> Val {
    p::cached(&__G, 31, || {
        p::Func::plain(
            &collapse_rfc2231_value__D,
            collapse_rfc2231_value__v,
            vec![Val::Unbound, Val::str("replace"), Val::str("us-ascii")],
        )
    })
}
pub fn localtime(mut dt: Val, mut isdst: Val) -> R {
    if !isdst.is_none() {
        p::weak::warnings::_deprecated(Args::from([__k(76)]).with(S::message, __k(77)).with(S::remove, __k(78)))?;
    }
    if dt.is_none() {
        dt = p::call_method(&crate::datetime::g__datetime()?, S::now, Args::default())?;
    }
    return Ok(p::call_method(&dt, S::astimezone, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn localtime__v(a: &mut [Val]) -> R {
    localtime(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static localtime__D: p::FnDef = p::FnDef {
    name: "localtime",
    qualname: "localtime",
    module: __NAME,
    params: &[(S::dt, p::Kind::Normal), (S::isdst, p::Kind::Normal)],
};
pub fn localtime__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&localtime__D, localtime__v, vec![Val::None, Val::None]))
}

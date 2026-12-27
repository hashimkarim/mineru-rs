//! `email.header`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.header";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2)]));
    crate::email::__init()?;
    crate::email::quoprimime::__init()?;
    crate::email::__init()?;
    crate::email::base64mime::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    __set(1, crate::email::errors::g__HeaderParseError()?);
    crate::email::__init()?;
    crate::email::charset::__init()?;
    __set(2, crate::email::charset::g__Charset()?);
    __set(3, __k(3));
    __set(4, __k(4));
    __set(5, __k(5));
    __set(6, p::mul(&__k(4), 8i64)?);
    __set(7, __k(6));
    __set(8, Val::Int(78i64));
    __set(9, __k(7));
    __set(10, p::call(&__g(2)?, Args::from([__k(8)]))?);
    __set(11, p::call(&__g(2)?, Args::from([__k(9)]))?);
    __set(12, p::re::compile(Args::from([__k(10), p::bitor(&__k(11), &__k(12))?]))?);
    __set(13, p::re::compile(Args::from([__k(13)]))?);
    __set(14, p::re::compile(Args::from([__k(14)]))?);
    __set(15, crate::email::quoprimime::_max_append__f());
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Header___init___38__D,
                Header___init___38__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None, Val::None, __k(4), __k(20)],
            ),
        );
        ns.set(S::__str__, p::Func::plain(&Header___str___45__D, Header___str___45__v, vec![]));
        ns.set(S::__eq__, p::Func::plain(&Header___eq___53__D, Header___eq___53__v, vec![]));
        ns.set(
            S::append,
            p::Func::plain(
                &Header_append_54__D,
                Header_append_54__v,
                vec![Val::Unbound, Val::Unbound, Val::None, __k(20)],
            ),
        );
        ns.set(S::_nonctext, p::Func::plain(&Header__nonctext_60__D, Header__nonctext_60__v, vec![]));
        ns.set(
            S::encode,
            p::Func::plain(&Header_encode_62__D, Header_encode_62__v, vec![Val::Unbound, __k(27), Val::None, __k(3)]),
        );
        ns.set(S::_normalize, p::Func::plain(&Header__normalize_74__D, Header__normalize_74__v, vec![]));
        let made = p::build_class("Header", "Header", __NAME, vec![], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_ValueFormatter___init___81__D, _ValueFormatter___init___81__v, vec![]));
        ns.set(S::_str, p::Func::plain(&_ValueFormatter__str_88__D, _ValueFormatter__str_88__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&_ValueFormatter___str___89__D, _ValueFormatter___str___89__v, vec![]));
        ns.set(S::newline, p::Func::plain(&_ValueFormatter_newline_90__D, _ValueFormatter_newline_90__v, vec![]));
        ns.set(
            S::add_transition,
            p::Func::plain(&_ValueFormatter_add_transition_95__D, _ValueFormatter_add_transition_95__v, vec![]),
        );
        ns.set(S::feed, p::Func::plain(&_ValueFormatter_feed_96__D, _ValueFormatter_feed_96__v, vec![]));
        ns.set(
            S::_maxlengths,
            p::Func::plain(&_ValueFormatter__maxlengths_106__D, _ValueFormatter__maxlengths_106__v, vec![]),
        );
        ns.set(
            S::_ascii_split,
            p::Func::plain(&_ValueFormatter__ascii_split_108__D, _ValueFormatter__ascii_split_108__v, vec![]),
        );
        ns.set(
            S::_append_chunk,
            p::Func::plain(&_ValueFormatter__append_chunk_116__D, _ValueFormatter__append_chunk_116__v, vec![]),
        );
        let made = p::build_class("_ValueFormatter", "_ValueFormatter", __NAME, vec![], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &_Accumulator___init___128__D,
                _Accumulator___init___128__v,
                vec![Val::Unbound, Val::Int(0i64)],
            ),
        );
        ns.set(S::push, p::Func::plain(&_Accumulator_push_130__D, _Accumulator_push_130__v, vec![]));
        ns.set(
            S::pop_from,
            p::Func::plain(
                &_Accumulator_pop_from_131__D,
                _Accumulator_pop_from_131__v,
                vec![Val::Unbound, Val::Int(0i64)],
            ),
        );
        ns.set(S::pop, p::Func::plain(&_Accumulator_pop_133__D, _Accumulator_pop_133__v, vec![]));
        ns.set(S::__len__, p::Func::plain(&_Accumulator___len___134__D, _Accumulator___len___134__v, vec![]));
        ns.set(S::__str__, p::Func::plain(&_Accumulator___str___141__D, _Accumulator___str___141__v, vec![]));
        ns.set(
            S::reset,
            p::Func::plain(&_Accumulator_reset_147__D, _Accumulator_reset_147__v, vec![Val::Unbound, Val::None]),
        );
        ns.set(S::is_onlyws, p::Func::plain(&_Accumulator_is_onlyws_150__D, _Accumulator_is_onlyws_150__v, vec![]));
        ns.set(S::part_count, p::Func::plain(&_Accumulator_part_count_153__D, _Accumulator_part_count_153__v, vec![]));
        let made = p::build_class("_Accumulator", "_Accumulator", __NAME, vec![__k(33)], ns)?;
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
pub fn g__HeaderParseError() -> R {
    __g(1)
}
pub fn g__Charset() -> R {
    __g(2)
}
pub fn g__NL() -> R {
    __g(3)
}
pub fn g__SPACE() -> R {
    __g(4)
}
pub fn g__BSPACE() -> R {
    __g(5)
}
pub fn g__SPACE8() -> R {
    __g(6)
}
pub fn g__EMPTYSTRING() -> R {
    __g(7)
}
pub fn g__MAXLINELEN() -> R {
    __g(8)
}
pub fn g__FWS() -> R {
    __g(9)
}
pub fn g__USASCII() -> R {
    __g(10)
}
pub fn g__UTF8() -> R {
    __g(11)
}
pub fn g__ecre() -> R {
    __g(12)
}
pub fn g__fcre() -> R {
    __g(13)
}
pub fn g___embedded_header() -> R {
    __g(14)
}
pub fn g___max_append() -> R {
    __g(15)
}
pub fn g__Header() -> R {
    __g(16)
}
pub fn g___ValueFormatter() -> R {
    __g(17)
}
pub fn g___Accumulator() -> R {
    __g(18)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "binascii" => p::codecs::binascii::module(),
        "email" => crate::email::module(),
        "_charset" => crate::email::charset::module(),
        "decode_header" => decode_header__f(),
        "make_header" => make_header__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(21); static __K: p::Globals = p::Globals::new(36); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Header"),
    || Val::str("decode_header"),
    || Val::str("make_header"),
    || Val::str("\n"),
    || Val::str(" "),
    || Val::bytes(b" "),
    || Val::str(""),
    || Val::str(" \t"),
    || Val::str("us-ascii"),
    || Val::str("utf-8"),
    || {
        Val::str(
            "\n  =\\?                   # literal =?\n  (?P<charset>[^?]*?)   # non-greedy up to the next ? is the charset\n  \\?                    # literal ?\n  (?P<encoding>[qQbB])  # either a \"q\" or a \"b\", case insensitive\n  \\?                    # literal ?\n  (?P<encoded>.*?)      # non-greedy up to the next ?= is the encoded string\n  \\?=                   # literal ?=\n  ",
        )
    },
    || p::native_attr(&p::re::module(), S::VERBOSE),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || Val::str("[\\041-\\176]+:$"),
    || Val::str("\\n[^ \\t]+:"),
    || Val::str("==="),
    || p::native_attr(&p::codecs::binascii::module(), S::Error),
    || Val::str("Base64 decoding error"),
    || Val::str("Unexpected encoding: "),
    || Val::str("raw-unicode-escape"),
    || Val::str("strict"),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || Val::str("replace"),
    || Val::tuple([Val::None, Val::str("us-ascii")]),
    || Val::tuple([Val::str("("), Val::str(")"), Val::str("\\")]),
    || Val::str("header value appears to contain an embedded header: {!r}"),
    || Val::str(";, \t"),
    || Val::tuple([Val::str(" "), Val::str("")]),
    || Val::str("(["),
    || Val::str("]+)"),
    || p::builtins::function(S::zip).unwrap_or_default(),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || p::tval(T::List),
    || Val::tuple([Val::str(""), Val::str("")]),
    || p::builtins::function(S::sum).unwrap_or_default(),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "HeaderParseError",
    "Charset",
    "NL",
    "SPACE",
    "BSPACE",
    "SPACE8",
    "EMPTYSTRING",
    "MAXLINELEN",
    "FWS",
    "USASCII",
    "UTF8",
    "ecre",
    "fcre",
    "_embedded_header",
    "_max_append",
    "Header",
    "_ValueFormatter",
    "_Accumulator",
    "decode_header",
    "make_header",
];
pub fn decode_header(mut header: Val) -> R {
    let mut words = Val::Unbound;
    let mut line = Val::Unbound;
    let mut parts = Val::Unbound;
    let mut first = Val::Unbound;
    let mut unencoded = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut encoding = Val::Unbound;
    let mut encoded = Val::Unbound;
    let mut droplist = Val::Unbound;
    let mut n = Val::Unbound;
    let mut w = Val::Unbound;
    let mut d = Val::Unbound;
    let mut decoded_words = Val::Unbound;
    let mut encoded_string = Val::Unbound;
    let mut word = Val::Unbound;
    let mut paderr = Val::Unbound;
    let mut collapsed = Val::Unbound;
    let mut last_word = Val::Unbound;
    let mut last_charset = Val::Unbound;
    if p::has_attr(&header, S::_chunks)? {
        return Ok({
            let mut v1_: Vec<Val> = vec![];
            let mut it2_ = p::iter(&p::attr(&header, S::_chunks)?)?;
            while let Some(t3_) = it2_.next()? {
                let mut string = Val::Unbound;
                let mut charset = Val::Unbound;
                let [t4_, t5_] = p::unpack::<2>(&t3_)?;
                string = t4_;
                charset = t5_;
                v1_.push(Val::tuple([
                    crate::email::charset::_encode(string.clone(), Val::Str(p::str(&charset)?))?,
                    Val::Str(p::str(&charset)?),
                ]));
            }
            Val::list(v1_)
        });
    }
    if !p::truthy(&p::call_method(&__g(12)?, S::search, Args::from([header.clone()]))?)? {
        return Ok(Val::list(vec![Val::tuple([header.clone(), Val::None])]));
    }
    words = Val::list(vec![]);
    let mut it6_ = p::iter(&p::call_method(&header, S::splitlines, Args::default())?)?;
    'l8_: while let Some(t7_) = it6_.next()? {
        line = t7_;
        parts = p::call_method(&__g(12)?, S::split, Args::from([line.clone()]))?;
        first = Val::Bool(true);
        'l9_: while p::truthy(&parts)? {
            unencoded = p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?;
            if p::truthy(&first)? {
                unencoded = p::call_method(&unencoded, S::lstrip, Args::default())?;
                first = Val::Bool(false);
            }
            if p::truthy(&unencoded)? {
                p::call_method(&words, S::append, Args::from([Val::tuple([unencoded.clone(), Val::None, Val::None])]))?;
            }
            if p::truthy(&parts)? {
                charset = p::call_method(
                    &p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?,
                    S::lower,
                    Args::default(),
                )?;
                encoding = p::call_method(
                    &p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?,
                    S::lower,
                    Args::default(),
                )?;
                encoded = p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?;
                p::call_method(
                    &words,
                    S::append,
                    Args::from([Val::tuple([encoded.clone(), encoding.clone(), charset.clone()])]),
                )?;
            }
        }
    }
    droplist = Val::list(vec![]);
    let mut it10_ = p::builtins::enumerate(&words, &Val::Unbound)?;
    'l12_: while let Some(t11_) = it10_.next()? {
        let [t13_, t14_] = p::unpack::<2>(&t11_)?;
        n = t13_;
        w = t14_;
        if (p::gt(&n, 1i64)?
            && p::truthy(&p::at(&w, 1i64)?)?
            && p::truthy(&p::at(&p::getitem(&words, &p::sub(&n, 2i64)?)?, 1i64)?)?
            && p::truthy(&p::call_method(
                &p::at(&p::getitem(&words, &p::sub(&n, 1i64)?)?, 0i64)?,
                S::isspace,
                Args::default(),
            )?)?)
        {
            p::call_method(&droplist, S::append, Args::from([p::sub(&n, 1i64)?]))?;
        }
    }
    let mut it15_ = p::builtins::reversed(&droplist)?;
    'l17_: while let Some(t16_) = it15_.next()? {
        d = t16_;
        p::delitem(&words, &d.clone())?;
    }
    decoded_words = Val::list(vec![]);
    let mut it18_ = p::iter(&words)?;
    'l20_: while let Some(t19_) = it18_.next()? {
        let [t21_, t22_, t23_] = p::unpack::<3>(&t19_)?;
        encoded_string = t21_;
        encoding = t22_;
        charset = t23_;
        if encoding.is_none() {
            p::call_method(
                &decoded_words,
                S::append,
                Args::from([Val::tuple([encoded_string.clone(), charset.clone()])]),
            )?;
        } else {
            if p::eq_str(&encoding, "q")? {
                word = crate::email::quoprimime::header_decode(encoded_string.clone())?;
                p::call_method(&decoded_words, S::append, Args::from([Val::tuple([word.clone(), charset.clone()])]))?;
            } else {
                if p::eq_str(&encoding, "b")? {
                    paderr = p::modulo(p::len(&encoded_string)?, 4i64)?;
                    if p::truthy(&paderr)? {
                        p::augment(
                            p::Op::Add,
                            p::slice(&__k(15), &Val::None, &p::sub(4i64, &paderr)?, &Val::None)?,
                            &mut encoded_string,
                        )?;
                    }
                    let r25_: R<()> = 'try24_: {
                        word = p::t!('try24_, crate::email::base64mime::decode(encoded_string.clone()));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r25_ {
                        Ok(()) => {
                            p::call_method(
                                &decoded_words,
                                S::append,
                                Args::from([Val::tuple([word.clone(), charset.clone()])]),
                            )?;
                        }
                        Err(e26_) => {
                            if e26_.matches(&__k(16))? {
                                {
                                    let e = p::raised(p::call(
                                        &crate::email::errors::g__HeaderParseError()?,
                                        Args::from([__k(17)]),
                                    )?)
                                    .during(&e26_);
                                    return Err(e);
                                }
                            } else {
                                return Err(e26_);
                            }
                        }
                    }
                } else {
                    {
                        let e = p::raised(p::construct(T::AssertionError, Args::from([p::add(&__k(18), &encoding)?]))?);
                        return Err(e);
                    }
                }
            }
        }
    }
    collapsed = Val::list(vec![]);
    let t27_ = Val::None;
    last_word = t27_.clone();
    last_charset = t27_;
    let mut it28_ = p::iter(&decoded_words)?;
    'l30_: while let Some(t29_) = it28_.next()? {
        let [t31_, t32_] = p::unpack::<2>(&t29_)?;
        word = t31_;
        charset = t32_;
        if p::is_a(&word, T::Str) {
            word = p::construct(T::Bytes, Args::from([word.clone(), __k(19)]))?;
        }
        if last_word.is_none() {
            last_word = word.clone();
            last_charset = charset.clone();
        } else {
            if p::ne(&charset, &last_charset)? {
                p::call_method(
                    &collapsed,
                    S::append,
                    Args::from([Val::tuple([last_word.clone(), last_charset.clone()])]),
                )?;
                last_word = word.clone();
                last_charset = charset.clone();
            } else {
                if last_charset.is_none() {
                    p::augment(p::Op::Add, p::add(&__g(5)?, &word)?, &mut last_word)?;
                } else {
                    p::augment(p::Op::Add, word.clone(), &mut last_word)?;
                }
            }
        }
    }
    p::call_method(&collapsed, S::append, Args::from([Val::tuple([last_word.clone(), last_charset.clone()])]))?;
    return Ok(collapsed.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn decode_header__v(a: &mut [Val]) -> R {
    decode_header(std::mem::take(&mut a[0]))
}
static decode_header__D: p::FnDef = p::FnDef {
    name: "decode_header",
    qualname: "decode_header",
    module: __NAME,
    params: &[(S::header, p::Kind::Normal)],
};
pub fn decode_header__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&decode_header__D, decode_header__v, vec![]))
}
pub fn make_header(mut decoded_seq: Val, mut maxlinelen: Val, mut header_name: Val, mut continuation_ws: Val) -> R {
    let mut h = Val::Unbound;
    let mut s = Val::Unbound;
    let mut charset = Val::Unbound;
    h = p::call(
        &__g(16)?,
        Args::default()
            .with(S::maxlinelen, maxlinelen.clone())
            .with(S::header_name, header_name.clone())
            .with(S::continuation_ws, continuation_ws.clone()),
    )?;
    let mut it33_ = p::iter(&decoded_seq)?;
    'l35_: while let Some(t34_) = it33_.next()? {
        let [t36_, t37_] = p::unpack::<2>(&t34_)?;
        s = t36_;
        charset = t37_;
        if (!charset.is_none() && !p::isinstance(&charset, &__g(2)?)?) {
            charset = p::call(&__g(2)?, Args::from([charset.clone()]))?;
        }
        p::call_method(&h, S::append, Args::from([s.clone(), charset.clone()]))?;
    }
    return Ok(h.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make_header__v(a: &mut [Val]) -> R {
    make_header(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static make_header__D: p::FnDef = p::FnDef {
    name: "make_header",
    qualname: "make_header",
    module: __NAME,
    params: &[
        (S::decoded_seq, p::Kind::Normal),
        (S::maxlinelen, p::Kind::Normal),
        (S::header_name, p::Kind::Normal),
        (S::continuation_ws, p::Kind::Normal),
    ],
};
pub fn make_header__f() -> Val {
    p::cached(&__G, 20, || {
        p::Func::plain(&make_header__D, make_header__v, vec![Val::Unbound, Val::None, Val::None, Val::str(" ")])
    })
}
pub fn Header___init___38(
    mut self_: Val,
    mut s: Val,
    mut charset: Val,
    mut maxlinelen: Val,
    mut header_name: Val,
    mut continuation_ws: Val,
    mut errors: Val,
) -> R {
    if charset.is_none() {
        charset = __g(10)?;
    } else {
        if !p::isinstance(&charset, &__g(2)?)? {
            charset = p::call(&__g(2)?, Args::from([charset.clone()]))?;
        }
    }
    let t39_ = charset.clone();
    p::set_attr(&self_, S::_charset, t39_)?;
    let t40_ = continuation_ws.clone();
    p::set_attr(&self_, S::_continuation_ws, t40_)?;
    let t41_ = Val::list(vec![]);
    p::set_attr(&self_, S::_chunks, t41_)?;
    if !s.is_none() {
        p::call_method(&self_, S::append, Args::from([s.clone(), charset.clone(), errors.clone()]))?;
    }
    if maxlinelen.is_none() {
        maxlinelen = __g(8)?;
    }
    let t42_ = maxlinelen.clone();
    p::set_attr(&self_, S::_maxlinelen, t42_)?;
    if header_name.is_none() {
        let t43_ = Val::Int(0i64);
        p::set_attr(&self_, S::_headerlen, t43_)?;
    } else {
        let t44_ = p::add(p::len(&header_name)?, 2i64)?;
        p::set_attr(&self_, S::_headerlen, t44_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header___init___38__v(a: &mut [Val]) -> R {
    Header___init___38(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static Header___init___38__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Header.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::s, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::maxlinelen, p::Kind::Normal),
        (S::header_name, p::Kind::Normal),
        (S::continuation_ws, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
    ],
};
pub fn Header___str___45(mut self_: Val) -> R {
    let mut uchunks = Val::Unbound;
    let mut lastcs = Val::Unbound;
    let mut lastspace = Val::Unbound;
    let mut string = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut nextcs = Val::Unbound;
    let mut original_bytes = Val::Unbound;
    let mut hasspace = Val::Unbound;
    p::call_method(&self_, S::_normalize, Args::default())?;
    uchunks = Val::list(vec![]);
    lastcs = Val::None;
    lastspace = Val::None;
    let mut it46_ = p::iter(&p::attr(&self_, S::_chunks)?)?;
    'l48_: while let Some(t47_) = it46_.next()? {
        let [t49_, t50_] = p::unpack::<2>(&t47_)?;
        string = t49_;
        charset = t50_;
        nextcs = charset.clone();
        if p::eq(&nextcs, &crate::email::charset::g__UNKNOWN8BIT()?)? {
            original_bytes = p::call_method(&string, S::encode, Args::from([__k(21), __k(22)]))?;
            string = p::call_method(&original_bytes, S::decode, Args::from([__k(21), __k(23)]))?;
        }
        if p::truthy(&uchunks)? {
            hasspace = {
                let t51_ = string.clone();
                if p::truthy(&t51_)? {
                    p::call_method(&self_, S::_nonctext, Args::from([p::at(&string, 0i64)?]))?
                } else {
                    t51_
                }
            };
            if !p::contains(&__k(24), &lastcs)? {
                if (p::contains(&__k(24), &nextcs)? && !p::truthy(&hasspace)?) {
                    p::call_method(&uchunks, S::append, Args::from([__g(4)?]))?;
                    nextcs = Val::None;
                }
            } else {
                if (!p::contains(&__k(24), &nextcs)? && !p::truthy(&lastspace)?) {
                    p::call_method(&uchunks, S::append, Args::from([__g(4)?]))?;
                }
            }
        }
        lastspace = {
            let t52_ = string.clone();
            if p::truthy(&t52_)? {
                p::call_method(&self_, S::_nonctext, Args::from([p::at(&string, (-1i64))?]))?
            } else {
                t52_
            }
        };
        lastcs = nextcs.clone();
        p::call_method(&uchunks, S::append, Args::from([string.clone()]))?;
    }
    return Ok(p::call_method(&__g(7)?, S::join, Args::from([uchunks.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header___str___45__v(a: &mut [Val]) -> R {
    Header___str___45(std::mem::take(&mut a[0]))
}
static Header___str___45__D: p::FnDef =
    p::FnDef { name: "__str__", qualname: "Header.__str__", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn Header___eq___53(mut self_: Val, mut other: Val) -> R {
    return Ok(p::eq_v(&other, &Val::Str(p::str(&self_)?))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header___eq___53__v(a: &mut [Val]) -> R {
    Header___eq___53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Header___eq___53__D: p::FnDef = p::FnDef {
    name: "__eq__",
    qualname: "Header.__eq__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn Header_append_54(mut self_: Val, mut s: Val, mut charset: Val, mut errors: Val) -> R {
    let mut input_charset = Val::Unbound;
    let mut output_charset = Val::Unbound;
    if charset.is_none() {
        charset = p::attr(&self_, S::_charset)?;
    } else {
        if !p::isinstance(&charset, &__g(2)?)? {
            charset = p::call(&__g(2)?, Args::from([charset.clone()]))?;
        }
    }
    if !p::is_a(&s, T::Str) {
        input_charset = {
            let t55_ = p::attr(&charset, S::input_codec)?;
            if !p::truthy(&t55_)? { __k(8) } else { t55_ }
        };
        if p::eq(&input_charset, &crate::email::charset::g__UNKNOWN8BIT()?)? {
            s = p::call_method(&s, S::decode, Args::from([__k(8), __k(22)]))?;
        } else {
            s = p::call_method(&s, S::decode, Args::from([input_charset.clone(), errors.clone()]))?;
        }
    }
    output_charset = {
        let t56_ = p::attr(&charset, S::output_codec)?;
        if !p::truthy(&t56_)? { __k(8) } else { t56_ }
    };
    if p::ne(&output_charset, &crate::email::charset::g__UNKNOWN8BIT()?)? {
        let r58_: R<()> = 'try57_: {
            p::t!('try57_, p::call_method(&s, S::encode, Args::from([output_charset.clone(), errors.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r58_ {
            Ok(()) => {}
            Err(e59_) => {
                if e59_.is(T::UnicodeEncodeError) {
                    if !p::eq_str(&output_charset, "us-ascii")? {
                        return Err(e59_.clone());
                    }
                    charset = __g(11)?;
                } else {
                    return Err(e59_);
                }
            }
        }
    }
    p::call_method(&p::attr(&self_, S::_chunks)?, S::append, Args::from([Val::tuple([s.clone(), charset.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header_append_54__v(a: &mut [Val]) -> R {
    Header_append_54(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Header_append_54__D: p::FnDef = p::FnDef {
    name: "append",
    qualname: "Header.append",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::s, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::errors, p::Kind::Normal),
    ],
};
pub fn Header__nonctext_60(mut self_: Val, mut s: Val) -> R {
    return Ok({
        let t61_ = p::call_method(&s, S::isspace, Args::default())?;
        if !p::truthy(&t61_)? { Val::Bool(p::contains(&__k(25), &s)?) } else { t61_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header__nonctext_60__v(a: &mut [Val]) -> R {
    Header__nonctext_60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Header__nonctext_60__D: p::FnDef = p::FnDef {
    name: "_nonctext",
    qualname: "Header._nonctext",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn Header_encode_62(mut self_: Val, mut splitchars: Val, mut maxlinelen: Val, mut linesep: Val) -> R {
    let mut formatter = Val::Unbound;
    let mut lastcs = Val::Unbound;
    let mut hasspace = Val::Unbound;
    let mut lastspace = Val::Unbound;
    let mut string = Val::Unbound;
    let mut charset = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut line = Val::Unbound;
    let mut sline = Val::Unbound;
    let mut fws = Val::Unbound;
    let mut value = Val::Unbound;
    p::call_method(&self_, S::_normalize, Args::default())?;
    if maxlinelen.is_none() {
        maxlinelen = p::attr(&self_, S::_maxlinelen)?;
    }
    if p::eq(&maxlinelen, 0i64)? {
        maxlinelen = Val::Int(1000000i64);
    }
    formatter = p::call(
        &__g(17)?,
        Args::from([
            p::attr(&self_, S::_headerlen)?,
            maxlinelen.clone(),
            p::attr(&self_, S::_continuation_ws)?,
            splitchars.clone(),
        ]),
    )?;
    lastcs = Val::None;
    let t63_ = Val::None;
    hasspace = t63_.clone();
    lastspace = t63_;
    let mut it64_ = p::iter(&p::attr(&self_, S::_chunks)?)?;
    'l66_: while let Some(t65_) = it64_.next()? {
        let [t67_, t68_] = p::unpack::<2>(&t65_)?;
        string = t67_;
        charset = t68_;
        if !hasspace.is_none() {
            hasspace = {
                let t69_ = string.clone();
                if p::truthy(&t69_)? {
                    p::call_method(&self_, S::_nonctext, Args::from([p::at(&string, 0i64)?]))?
                } else {
                    t69_
                }
            };
            if !p::contains(&__k(24), &lastcs)? {
                if (!p::truthy(&hasspace)? || !p::contains(&__k(24), &charset)?) {
                    p::call_method(&formatter, S::add_transition, Args::default())?;
                }
            } else {
                if (!p::contains(&__k(24), &charset)? && !p::truthy(&lastspace)?) {
                    p::call_method(&formatter, S::add_transition, Args::default())?;
                }
            }
        }
        lastspace = {
            let t70_ = string.clone();
            if p::truthy(&t70_)? {
                p::call_method(&self_, S::_nonctext, Args::from([p::at(&string, (-1i64))?]))?
            } else {
                t70_
            }
        };
        lastcs = charset.clone();
        hasspace = Val::Bool(false);
        lines = p::call_method(&string, S::splitlines, Args::default())?;
        if p::truthy(&lines)? {
            p::call_method(&formatter, S::feed, Args::from([__k(6), p::at(&lines, 0i64)?, charset.clone()]))?;
        } else {
            p::call_method(&formatter, S::feed, Args::from([__k(6), __k(6), charset.clone()]))?;
        }
        let mut it71_ = p::iter(&p::slice(&lines, &Val::Int(1i64), &Val::None, &Val::None)?)?;
        'l73_: while let Some(t72_) = it71_.next()? {
            line = t72_;
            p::call_method(&formatter, S::newline, Args::default())?;
            if !p::attr(&charset, S::header_encoding)?.is_none() {
                p::call_method(
                    &formatter,
                    S::feed,
                    Args::from([
                        p::attr(&self_, S::_continuation_ws)?,
                        p::add(&__k(4), &p::call_method(&line, S::lstrip, Args::default())?)?,
                        charset.clone(),
                    ]),
                )?;
            } else {
                sline = p::call_method(&line, S::lstrip, Args::default())?;
                fws = p::slice(&line, &Val::None, &p::sub(p::len(&line)?, p::len(&sline)?)?, &Val::None)?;
                p::call_method(&formatter, S::feed, Args::from([fws.clone(), sline.clone(), charset.clone()]))?;
            }
        }
        if p::gt(p::len(&lines)?, 1i64)? {
            p::call_method(&formatter, S::newline, Args::default())?;
        }
    }
    if p::truthy(&p::attr(&self_, S::_chunks)?)? {
        p::call_method(&formatter, S::add_transition, Args::default())?;
    }
    value = p::call_method(&formatter, S::_str, Args::from([linesep.clone()]))?;
    if p::truthy(&p::call_method(&__g(14)?, S::search, Args::from([value.clone()]))?)? {
        {
            let e = p::raised(p::call(
                &crate::email::errors::g__HeaderParseError()?,
                Args::from([p::call_method(&__k(26), S::format, Args::from([value.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    return Ok(value.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header_encode_62__v(a: &mut [Val]) -> R {
    Header_encode_62(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Header_encode_62__D: p::FnDef = p::FnDef {
    name: "encode",
    qualname: "Header.encode",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::splitchars, p::Kind::Normal),
        (S::maxlinelen, p::Kind::Normal),
        (S::linesep, p::Kind::Normal),
    ],
};
pub fn Header__normalize_74(mut self_: Val) -> R {
    let mut chunks = Val::Unbound;
    let mut last_charset = Val::Unbound;
    let mut last_chunk = Val::Unbound;
    let mut string = Val::Unbound;
    let mut charset = Val::Unbound;
    chunks = Val::list(vec![]);
    last_charset = Val::None;
    last_chunk = Val::list(vec![]);
    let mut it75_ = p::iter(&p::attr(&self_, S::_chunks)?)?;
    'l77_: while let Some(t76_) = it75_.next()? {
        let [t78_, t79_] = p::unpack::<2>(&t76_)?;
        string = t78_;
        charset = t79_;
        if p::eq(&charset, &last_charset)? {
            p::call_method(&last_chunk, S::append, Args::from([string.clone()]))?;
        } else {
            if !last_charset.is_none() {
                p::call_method(
                    &chunks,
                    S::append,
                    Args::from([Val::tuple([
                        p::call_method(&__g(4)?, S::join, Args::from([last_chunk.clone()]))?,
                        last_charset.clone(),
                    ])]),
                )?;
            }
            last_chunk = Val::list(vec![string.clone()]);
            last_charset = charset.clone();
        }
    }
    if p::truthy(&last_chunk)? {
        p::call_method(
            &chunks,
            S::append,
            Args::from([Val::tuple([
                p::call_method(&__g(4)?, S::join, Args::from([last_chunk.clone()]))?,
                last_charset.clone(),
            ])]),
        )?;
    }
    let t80_ = chunks.clone();
    p::set_attr(&self_, S::_chunks, t80_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Header__normalize_74__v(a: &mut [Val]) -> R {
    Header__normalize_74(std::mem::take(&mut a[0]))
}
static Header__normalize_74__D: p::FnDef = p::FnDef {
    name: "_normalize",
    qualname: "Header._normalize",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ValueFormatter___init___81(
    mut self_: Val,
    mut headerlen: Val,
    mut maxlen: Val,
    mut continuation_ws: Val,
    mut splitchars: Val,
) -> R {
    let t82_ = maxlen.clone();
    p::set_attr(&self_, S::_maxlen, t82_)?;
    let t83_ = continuation_ws.clone();
    p::set_attr(&self_, S::_continuation_ws, t83_)?;
    let t84_ = Val::Int(p::len(&continuation_ws)?);
    p::set_attr(&self_, S::_continuation_ws_len, t84_)?;
    let t85_ = splitchars.clone();
    p::set_attr(&self_, S::_splitchars, t85_)?;
    let t86_ = Val::list(vec![]);
    p::set_attr(&self_, S::_lines, t86_)?;
    let t87_ = p::call(&__g(18)?, Args::from([headerlen.clone()]))?;
    p::set_attr(&self_, S::_current_line, t87_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter___init___81__v(a: &mut [Val]) -> R {
    _ValueFormatter___init___81(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _ValueFormatter___init___81__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_ValueFormatter.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::headerlen, p::Kind::Normal),
        (S::maxlen, p::Kind::Normal),
        (S::continuation_ws, p::Kind::Normal),
        (S::splitchars, p::Kind::Normal),
    ],
};
pub fn _ValueFormatter__str_88(mut self_: Val, mut linesep: Val) -> R {
    p::call_method(&self_, S::newline, Args::default())?;
    return Ok(p::call_method(&linesep, S::join, Args::from([p::attr(&self_, S::_lines)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter__str_88__v(a: &mut [Val]) -> R {
    _ValueFormatter__str_88(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _ValueFormatter__str_88__D: p::FnDef = p::FnDef {
    name: "_str",
    qualname: "_ValueFormatter._str",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::linesep, p::Kind::Normal)],
};
pub fn _ValueFormatter___str___89(mut self_: Val) -> R {
    return Ok(p::call_method(&self_, S::_str, Args::from([__g(3)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter___str___89__v(a: &mut [Val]) -> R {
    _ValueFormatter___str___89(std::mem::take(&mut a[0]))
}
static _ValueFormatter___str___89__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "_ValueFormatter.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ValueFormatter_newline_90(mut self_: Val) -> R {
    let mut end_of_line = Val::Unbound;
    end_of_line = p::call_method(&p::attr(&self_, S::_current_line)?, S::pop, Args::default())?;
    if p::ne(&end_of_line, &__k(28))? {
        p::call_method(&p::attr(&self_, S::_current_line)?, S::push, {
            let mut a91_ = Args::default();
            a91_.extend(&end_of_line)?;
            a91_
        })?;
    }
    if p::gt(p::len(&p::attr(&self_, S::_current_line)?)?, 0i64)? {
        if (p::truthy(&p::call_method(&p::attr(&self_, S::_current_line)?, S::is_onlyws, Args::default())?)?
            && p::truthy(&p::attr(&self_, S::_lines)?)?)
        {
            let t92_ = p::attr(&self_, S::_lines)?;
            let t93_ = Val::Int((-1i64));
            let t94_ = p::getitem(&t92_, &t93_)?;
            let t94_ = p::inplace(p::Op::Add, &t94_, &Val::Str(p::str(&p::attr(&self_, S::_current_line)?)?))?;
            p::setitem(&t92_, &t93_, t94_)?;
        } else {
            p::call_method(
                &p::attr(&self_, S::_lines)?,
                S::append,
                Args::from([Val::Str(p::str(&p::attr(&self_, S::_current_line)?)?)]),
            )?;
        }
    }
    p::call_method(&p::attr(&self_, S::_current_line)?, S::reset, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter_newline_90__v(a: &mut [Val]) -> R {
    _ValueFormatter_newline_90(std::mem::take(&mut a[0]))
}
static _ValueFormatter_newline_90__D: p::FnDef = p::FnDef {
    name: "newline",
    qualname: "_ValueFormatter.newline",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ValueFormatter_add_transition_95(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::_current_line)?, S::push, Args::from([__k(4), __k(6)]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter_add_transition_95__v(a: &mut [Val]) -> R {
    _ValueFormatter_add_transition_95(std::mem::take(&mut a[0]))
}
static _ValueFormatter_add_transition_95__D: p::FnDef = p::FnDef {
    name: "add_transition",
    qualname: "_ValueFormatter.add_transition",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ValueFormatter_feed_96(mut self_: Val, mut fws: Val, mut string: Val, mut charset: Val) -> R {
    let mut encoded_lines = Val::Unbound;
    let mut first_line = Val::Unbound;
    let mut last_line = Val::Unbound;
    let mut line = Val::Unbound;
    if p::attr(&charset, S::header_encoding)?.is_none() {
        p::call_method(
            &self_,
            S::_ascii_split,
            Args::from([fws.clone(), string.clone(), p::attr(&self_, S::_splitchars)?]),
        )?;
        return Ok(Val::None);
    }
    encoded_lines = p::call_method(
        &charset,
        S::header_encode_lines,
        Args::from([string.clone(), p::call_method(&self_, S::_maxlengths, Args::default())?]),
    )?;
    let r98_: R<()> = 'try97_: {
        first_line = p::t!('try97_, p::call_method(&encoded_lines, S::pop, Args::from([Val::Int(0i64)])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r98_ {
        Ok(()) => {}
        Err(e99_) => {
            if e99_.is(T::IndexError) {
                return Ok(Val::None);
            } else {
                return Err(e99_);
            }
        }
    }
    if !first_line.is_none() {
        p::call_method(&self_, S::_append_chunk, Args::from([fws.clone(), first_line.clone()]))?;
    }
    let r101_: R<()> = 'try100_: {
        last_line = p::t!('try100_, p::call_method(&encoded_lines, S::pop, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r101_ {
        Ok(()) => {}
        Err(e102_) => {
            if e102_.is(T::IndexError) {
                return Ok(Val::None);
            } else {
                return Err(e102_);
            }
        }
    }
    p::call_method(&self_, S::newline, Args::default())?;
    p::call_method(
        &p::attr(&self_, S::_current_line)?,
        S::push,
        Args::from([p::attr(&self_, S::_continuation_ws)?, last_line.clone()]),
    )?;
    let mut it103_ = p::iter(&encoded_lines)?;
    'l105_: while let Some(t104_) = it103_.next()? {
        line = t104_;
        p::call_method(
            &p::attr(&self_, S::_lines)?,
            S::append,
            Args::from([p::add(&p::attr(&self_, S::_continuation_ws)?, &line)?]),
        )?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter_feed_96__v(a: &mut [Val]) -> R {
    _ValueFormatter_feed_96(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _ValueFormatter_feed_96__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "_ValueFormatter.feed",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fws, p::Kind::Normal),
        (S::string, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
    ],
};
pub fn _ValueFormatter__maxlengths_106(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        y__.give(p::sub(&p::attr(&self_, S::_maxlen)?, p::len(&p::attr(&self_, S::_current_line)?)?)?).await?;
        'l107_: loop {
            y__.give(p::sub(&p::attr(&self_, S::_maxlen)?, &p::attr(&self_, S::_continuation_ws_len)?)?).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _ValueFormatter__maxlengths_106__v(a: &mut [Val]) -> R {
    _ValueFormatter__maxlengths_106(std::mem::take(&mut a[0]))
}
static _ValueFormatter__maxlengths_106__D: p::FnDef = p::FnDef {
    name: "_maxlengths",
    qualname: "_ValueFormatter._maxlengths",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _ValueFormatter__ascii_split_108(mut self_: Val, mut fws: Val, mut string: Val, mut splitchars: Val) -> R {
    let mut parts = Val::Unbound;
    let mut part = Val::Unbound;
    parts = p::re::split(Args::from([p::add(&p::add(&__k(29), &__g(9)?)?, &__k(30))?, p::add(&fws, &string)?]))?;
    if p::truthy(&p::at(&parts, 0i64)?)? {
        let t109_ = Val::list(vec![__k(6)]);
        p::setitem(&parts, &p::construct(T::Slice, Args::from([Val::None, Val::Int(0i64), Val::None]))?, t109_)?;
    } else {
        p::call_method(&parts, S::pop, Args::from([Val::Int(0i64)]))?;
    }
    let mut it110_ = p::iter(&p::call(&__k(31), {
        let mut a112_ = Args::default();
        a112_.extend(&p::mul(&Val::list(vec![p::call(&__k(32), Args::from([parts.clone()]))?]), 2i64)?)?;
        a112_
    })?)?;
    'l113_: while let Some(t111_) = it110_.next()? {
        let [t114_, t115_] = p::unpack::<2>(&t111_)?;
        fws = t114_;
        part = t115_;
        p::call_method(&self_, S::_append_chunk, Args::from([fws.clone(), part.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter__ascii_split_108__v(a: &mut [Val]) -> R {
    _ValueFormatter__ascii_split_108(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _ValueFormatter__ascii_split_108__D: p::FnDef = p::FnDef {
    name: "_ascii_split",
    qualname: "_ValueFormatter._ascii_split",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::fws, p::Kind::Normal),
        (S::string, p::Kind::Normal),
        (S::splitchars, p::Kind::Normal),
    ],
};
pub fn _ValueFormatter__append_chunk_116(mut self_: Val, mut fws: Val, mut string: Val) -> R {
    let mut ch = Val::Unbound;
    let mut i = Val::Unbound;
    let mut prevpart = Val::Unbound;
    let mut part = Val::Unbound;
    let mut remainder = Val::Unbound;
    p::call_method(&p::attr(&self_, S::_current_line)?, S::push, Args::from([fws.clone(), string.clone()]))?;
    if p::gt(p::len(&p::attr(&self_, S::_current_line)?)?, &p::attr(&self_, S::_maxlen)?)? {
        let mut it117_ = p::iter(&p::attr(&self_, S::_splitchars)?)?;
        'e120_: {
            'l119_: while let Some(t118_) = it117_.next()? {
                ch = t118_;
                let mut it121_ = p::range_iter(&[
                    p::sub(
                        &p::call_method(&p::attr(&self_, S::_current_line)?, S::part_count, Args::default())?,
                        1i64,
                    )?,
                    Val::Int(0i64),
                    Val::Int((-1i64)),
                ])?;
                'e124_: {
                    'l123_: while let Some(t122_) = it121_.next()? {
                        i = t122_;
                        if p::truthy(&p::call_method(&ch, S::isspace, Args::default())?)? {
                            fws = p::at(&p::getitem(&p::attr(&self_, S::_current_line)?, &i)?, 0i64)?;
                            if (p::truthy(&fws)? && p::eq(&p::at(&fws, 0i64)?, &ch)?) {
                                break 'e124_;
                            }
                        }
                        prevpart = p::at(&p::getitem(&p::attr(&self_, S::_current_line)?, &p::sub(&i, 1i64)?)?, 1i64)?;
                        if (p::truthy(&prevpart)? && p::eq(&p::at(&prevpart, (-1i64))?, &ch)?) {
                            break 'e124_;
                        }
                    }
                    continue 'l119_;
                }
                break 'e120_;
            }
            let t125_ = p::call_method(&p::attr(&self_, S::_current_line)?, S::pop, Args::default())?;
            let [t126_, t127_] = p::unpack::<2>(&t125_)?;
            fws = t126_;
            part = t127_;
            if p::gt(&p::attr(&p::attr(&self_, S::_current_line)?, S::_initial_size)?, 0i64)? {
                p::call_method(&self_, S::newline, Args::default())?;
                if !p::truthy(&fws)? {
                    fws = __k(4);
                }
            }
            p::call_method(&p::attr(&self_, S::_current_line)?, S::push, Args::from([fws.clone(), part.clone()]))?;
            return Ok(Val::None);
        }
        remainder = p::call_method(
            &p::attr(&self_, S::_current_line)?,
            S::pop_from,
            Args::from([(*p::bound(&i, "i")?).clone()]),
        )?;
        p::call_method(
            &p::attr(&self_, S::_lines)?,
            S::append,
            Args::from([Val::Str(p::str(&p::attr(&self_, S::_current_line)?)?)]),
        )?;
        p::call_method(&p::attr(&self_, S::_current_line)?, S::reset, Args::from([remainder.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ValueFormatter__append_chunk_116__v(a: &mut [Val]) -> R {
    _ValueFormatter__append_chunk_116(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _ValueFormatter__append_chunk_116__D: p::FnDef = p::FnDef {
    name: "_append_chunk",
    qualname: "_ValueFormatter._append_chunk",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fws, p::Kind::Normal), (S::string, p::Kind::Normal)],
};
pub fn _Accumulator___init___128(mut self_: Val, mut initial_size: Val) -> R {
    let t129_ = initial_size.clone();
    p::set_attr(&self_, S::_initial_size, t129_)?;
    p::super_call(&__g(18)?, &self_, S::__init__, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator___init___128__v(a: &mut [Val]) -> R {
    _Accumulator___init___128(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Accumulator___init___128__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_Accumulator.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::initial_size, p::Kind::Normal)],
};
pub fn _Accumulator_push_130(mut self_: Val, mut fws: Val, mut string: Val) -> R {
    p::call_method(&self_, S::append, Args::from([Val::tuple([fws.clone(), string.clone()])]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_push_130__v(a: &mut [Val]) -> R {
    _Accumulator_push_130(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _Accumulator_push_130__D: p::FnDef = p::FnDef {
    name: "push",
    qualname: "_Accumulator.push",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fws, p::Kind::Normal), (S::string, p::Kind::Normal)],
};
pub fn _Accumulator_pop_from_131(mut self_: Val, mut i: Val) -> R {
    let mut popped = Val::Unbound;
    popped = p::slice(&self_, &i, &Val::None, &Val::None)?;
    let t132_ = Val::list(vec![]);
    p::setitem(&self_, &p::construct(T::Slice, Args::from([i.clone(), Val::None, Val::None]))?, t132_)?;
    return Ok(popped.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_pop_from_131__v(a: &mut [Val]) -> R {
    _Accumulator_pop_from_131(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Accumulator_pop_from_131__D: p::FnDef = p::FnDef {
    name: "pop_from",
    qualname: "_Accumulator.pop_from",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn _Accumulator_pop_133(mut self_: Val) -> R {
    if p::eq(&p::call_method(&self_, S::part_count, Args::default())?, 0i64)? {
        return Ok(__k(34));
    }
    return Ok(p::super_call(&__g(18)?, &self_, S::pop, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_pop_133__v(a: &mut [Val]) -> R {
    _Accumulator_pop_133(std::mem::take(&mut a[0]))
}
static _Accumulator_pop_133__D: p::FnDef =
    p::FnDef { name: "pop", qualname: "_Accumulator.pop", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
static _Accumulator___len___genexpr_135__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "_Accumulator.__len__.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn _Accumulator___len___134(mut self_: Val) -> R {
    return Ok(p::call(
        &__k(35),
        Args::from([
            p::call1(
                &{
                    p::Func::closure(
                        &_Accumulator___len___genexpr_135__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut arg0__ = std::mem::take(&mut a__[0]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut fws = Val::Unbound;
                                let mut part = Val::Unbound;
                                let mut it136_ = p::iter(&arg0__)?;
                                'l138_: while let Some(t137_) = it136_.next()? {
                                    let [t139_, t140_] = p::unpack::<2>(&t137_)?;
                                    fws = t139_;
                                    part = t140_;
                                    y__.give(p::add(p::len(&fws)?, p::len(&part)?)?).await?;
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                },
                p::builtins::iter_value(&self_)?,
            )?,
            p::attr(&self_, S::_initial_size)?,
        ]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator___len___134__v(a: &mut [Val]) -> R {
    _Accumulator___len___134(std::mem::take(&mut a[0]))
}
static _Accumulator___len___134__D: p::FnDef = p::FnDef {
    name: "__len__",
    qualname: "_Accumulator.__len__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _Accumulator___str___141(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__g(7)?,
        S::join,
        Args::from([Val::list({
            let mut v142_: Vec<Val> = vec![];
            let mut it143_ = p::iter(&self_)?;
            while let Some(t144_) = it143_.next()? {
                let mut fws = Val::Unbound;
                let mut part = Val::Unbound;
                let [t145_, t146_] = p::unpack::<2>(&t144_)?;
                fws = t145_;
                part = t146_;
                v142_.push(p::call_method(&__g(7)?, S::join, Args::from([Val::tuple([fws.clone(), part.clone()])]))?);
            }
            v142_
        })]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator___str___141__v(a: &mut [Val]) -> R {
    _Accumulator___str___141(std::mem::take(&mut a[0]))
}
static _Accumulator___str___141__D: p::FnDef = p::FnDef {
    name: "__str__",
    qualname: "_Accumulator.__str__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _Accumulator_reset_147(mut self_: Val, mut startval: Val) -> R {
    if startval.is_none() {
        startval = Val::list(vec![]);
    }
    let t148_ = startval.clone();
    p::setitem(&self_, &p::construct(T::Slice, Args::from([Val::None, Val::None, Val::None]))?, t148_)?;
    let t149_ = Val::Int(0i64);
    p::set_attr(&self_, S::_initial_size, t149_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_reset_147__v(a: &mut [Val]) -> R {
    _Accumulator_reset_147(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _Accumulator_reset_147__D: p::FnDef = p::FnDef {
    name: "reset",
    qualname: "_Accumulator.reset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::startval, p::Kind::Normal)],
};
pub fn _Accumulator_is_onlyws_150(mut self_: Val) -> R {
    return Ok({
        let t152_ = p::eq_v(&p::attr(&self_, S::_initial_size)?, 0i64)?;
        if p::truthy(&t152_)? {
            (if !!p::truthy(&self_)? {
                p::call_method(&Val::Str(p::str(&self_)?), S::isspace, Args::default())?
            } else {
                Val::Bool(true)
            })
        } else {
            t152_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_is_onlyws_150__v(a: &mut [Val]) -> R {
    _Accumulator_is_onlyws_150(std::mem::take(&mut a[0]))
}
static _Accumulator_is_onlyws_150__D: p::FnDef = p::FnDef {
    name: "is_onlyws",
    qualname: "_Accumulator.is_onlyws",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _Accumulator_part_count_153(mut self_: Val) -> R {
    return Ok(p::super_call(&__g(18)?, &self_, S::__len__, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _Accumulator_part_count_153__v(a: &mut [Val]) -> R {
    _Accumulator_part_count_153(std::mem::take(&mut a[0]))
}
static _Accumulator_part_count_153__D: p::FnDef = p::FnDef {
    name: "part_count",
    qualname: "_Accumulator.part_count",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};

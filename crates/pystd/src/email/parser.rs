//! `email.parser`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.parser";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5)]));
    crate::email::__init()?;
    crate::email::feedparser::__init()?;
    __set(1, crate::email::feedparser::g__FeedParser()?);
    __set(2, crate::email::feedparser::g__BytesFeedParser()?);
    crate::email::__init()?;
    crate::email::_policybase::__init()?;
    __set(3, crate::email::_policybase::g__compat32()?);
    __set(4, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Parser___init___1__D,
                Parser___init___1__v,
                vec![Val::Unbound, Val::None, crate::email::_policybase::g__compat32()?],
            ),
        );
        ns.set(
            S::parse,
            p::Func::plain(&Parser_parse_4__D, Parser_parse_4__v, vec![Val::Unbound, Val::Unbound, Val::Bool(false)]),
        );
        ns.set(
            S::parsestr,
            p::Func::plain(
                &Parser_parsestr_7__D,
                Parser_parsestr_7__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        let made = p::build_class("Parser", "Parser", __NAME, vec![], ns)?;
        made
    });
    __set(5, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::parse,
            p::Func::plain(
                &HeaderParser_parse_8__D,
                HeaderParser_parse_8__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::parsestr,
            p::Func::plain(
                &HeaderParser_parsestr_9__D,
                HeaderParser_parsestr_9__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        let made = p::build_class("HeaderParser", "HeaderParser", __NAME, vec![__g(4)?], ns)?;
        made
    });
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&BytesParser___init___10__D, BytesParser___init___10__v, vec![]));
        ns.set(
            S::parse,
            p::Func::plain(
                &BytesParser_parse_13__D,
                BytesParser_parse_13__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        ns.set(
            S::parsebytes,
            p::Func::plain(
                &BytesParser_parsebytes_16__D,
                BytesParser_parsebytes_16__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        let made = p::build_class("BytesParser", "BytesParser", __NAME, vec![], ns)?;
        made
    });
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::parse,
            p::Func::plain(
                &BytesHeaderParser_parse_17__D,
                BytesHeaderParser_parse_17__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        ns.set(
            S::parsebytes,
            p::Func::plain(
                &BytesHeaderParser_parsebytes_18__D,
                BytesHeaderParser_parsebytes_18__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(true)],
            ),
        );
        let made = p::build_class("BytesHeaderParser", "BytesHeaderParser", __NAME, vec![__g(6)?], ns)?;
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
pub fn g__FeedParser() -> R {
    __g(1)
}
pub fn g__BytesFeedParser() -> R {
    __g(2)
}
pub fn g__compat32() -> R {
    __g(3)
}
pub fn g__Parser() -> R {
    __g(4)
}
pub fn g__HeaderParser() -> R {
    __g(5)
}
pub fn g__BytesParser() -> R {
    __g(6)
}
pub fn g__BytesHeaderParser() -> R {
    __g(7)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "StringIO" => __k(10),
        "TextIOWrapper" => __k(6),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(8); static __K: p::Globals = p::Globals::new(11); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Parser"),
    || Val::str("HeaderParser"),
    || Val::str("BytesParser"),
    || Val::str("BytesHeaderParser"),
    || Val::str("FeedParser"),
    || Val::str("BytesFeedParser"),
    || p::native_attr(&p::io::module(), S::TextIOWrapper),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || Val::str("ASCII"),
    || p::native_attr(&p::io::module(), S::StringIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "FeedParser",
    "BytesFeedParser",
    "compat32",
    "Parser",
    "HeaderParser",
    "BytesParser",
    "BytesHeaderParser",
];
pub fn Parser___init___1(mut self_: Val, mut _class: Val, mut policy: Val) -> R {
    let t2_ = _class.clone();
    p::set_attr(&self_, S::_class, t2_)?;
    let t3_ = policy.clone();
    p::set_attr(&self_, S::policy, t3_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Parser___init___1__v(a: &mut [Val]) -> R {
    Parser___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Parser___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Parser.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::_class, p::Kind::Normal), (S::policy, p::Kind::KeywordOnly)],
};
pub fn Parser_parse_4(mut self_: Val, mut fp: Val, mut headersonly: Val) -> R {
    let mut feedparser = Val::Unbound;
    let mut data = Val::Unbound;
    feedparser = p::call(
        &crate::email::feedparser::g__FeedParser()?,
        Args::from([p::attr(&self_, S::_class)?]).with(S::policy, p::attr(&self_, S::policy)?),
    )?;
    if p::truthy(&headersonly)? {
        p::call_method(&feedparser, S::_set_headersonly, Args::default())?;
    }
    'l6_: while p::truthy(&{
        let t5_ = p::call_method(&fp.clone(), S::read, Args::from([Val::Int(8192i64)]))?;
        data = t5_.clone();
        t5_
    })? {
        p::call_method(&feedparser, S::feed, Args::from([data.clone()]))?;
    }
    return Ok(p::call_method(&feedparser, S::close, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Parser_parse_4__v(a: &mut [Val]) -> R {
    Parser_parse_4(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Parser_parse_4__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "Parser.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn Parser_parsestr_7(mut self_: Val, mut text: Val, mut headersonly: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::parse,
        Args::from([p::io::StringIO(Args::from([text.clone()]))?]).with(S::headersonly, headersonly.clone()),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Parser_parsestr_7__v(a: &mut [Val]) -> R {
    Parser_parsestr_7(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Parser_parsestr_7__D: p::FnDef = p::FnDef {
    name: "parsestr",
    qualname: "Parser.parsestr",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn HeaderParser_parse_8(mut self_: Val, mut fp: Val, mut headersonly: Val) -> R {
    return Ok(p::call_method(&__g(4)?, S::parse, Args::from([self_.clone(), fp.clone(), Val::Bool(true)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderParser_parse_8__v(a: &mut [Val]) -> R {
    HeaderParser_parse_8(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HeaderParser_parse_8__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "HeaderParser.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn HeaderParser_parsestr_9(mut self_: Val, mut text: Val, mut headersonly: Val) -> R {
    return Ok(p::call_method(&__g(4)?, S::parsestr, Args::from([self_.clone(), text.clone(), Val::Bool(true)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn HeaderParser_parsestr_9__v(a: &mut [Val]) -> R {
    HeaderParser_parsestr_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static HeaderParser_parsestr_9__D: p::FnDef = p::FnDef {
    name: "parsestr",
    qualname: "HeaderParser.parsestr",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn BytesParser___init___10(mut self_: Val, mut args: Val, mut kw: Val) -> R {
    let t11_ = p::call(&__g(4)?, {
        let mut a12_ = Args::default();
        a12_.extend(&args)?;
        a12_.extend_kw(&kw)?;
        a12_
    })?;
    p::set_attr(&self_, S::parser, t11_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesParser___init___10__v(a: &mut [Val]) -> R {
    BytesParser___init___10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesParser___init___10__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "BytesParser.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest), (S::kw, p::Kind::Keywords)],
};
pub fn BytesParser_parse_13(mut self_: Val, mut fp: Val, mut headersonly: Val) -> R {
    fp = p::call(&__k(6), Args::from([fp.clone()]).with(S::encoding, __k(7)).with(S::errors, __k(8)))?;
    let f15_ = 'fin14_: {
        break 'fin14_ p::Flow::Return(
            p::f!('fin14_, p::call_method(&p::f!('fin14_, p::attr(&self_, S::parser)), S::parse, Args::from([fp.clone(), headersonly.clone()]))),
        );
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    p::call_method(&fp, S::detach, Args::default())?;
    match f15_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesParser_parse_13__v(a: &mut [Val]) -> R {
    BytesParser_parse_13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesParser_parse_13__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "BytesParser.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn BytesParser_parsebytes_16(mut self_: Val, mut text: Val, mut headersonly: Val) -> R {
    text = p::call_method(&text, S::decode, Args::from([__k(9)]).with(S::errors, __k(8)))?;
    return Ok(p::call_method(
        &p::attr(&self_, S::parser)?,
        S::parsestr,
        Args::from([text.clone(), headersonly.clone()]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesParser_parsebytes_16__v(a: &mut [Val]) -> R {
    BytesParser_parsebytes_16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesParser_parsebytes_16__D: p::FnDef = p::FnDef {
    name: "parsebytes",
    qualname: "BytesParser.parsebytes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn BytesHeaderParser_parse_17(mut self_: Val, mut fp: Val, mut headersonly: Val) -> R {
    return Ok(p::call_method(
        &__g(6)?,
        S::parse,
        Args::from([self_.clone(), fp.clone()]).with(S::headersonly, Val::Bool(true)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesHeaderParser_parse_17__v(a: &mut [Val]) -> R {
    BytesHeaderParser_parse_17(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesHeaderParser_parse_17__D: p::FnDef = p::FnDef {
    name: "parse",
    qualname: "BytesHeaderParser.parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};
pub fn BytesHeaderParser_parsebytes_18(mut self_: Val, mut text: Val, mut headersonly: Val) -> R {
    return Ok(p::call_method(
        &__g(6)?,
        S::parsebytes,
        Args::from([self_.clone(), text.clone()]).with(S::headersonly, Val::Bool(true)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesHeaderParser_parsebytes_18__v(a: &mut [Val]) -> R {
    BytesHeaderParser_parsebytes_18(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesHeaderParser_parsebytes_18__D: p::FnDef = p::FnDef {
    name: "parsebytes",
    qualname: "BytesHeaderParser.parsebytes",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::text, p::Kind::Normal), (S::headersonly, p::Kind::Normal)],
};

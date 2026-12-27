//! `email.feedparser`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.feedparser";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1)]));
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::_policybase::__init()?;
    __set(1, crate::email::_policybase::g__compat32()?);
    __set(2, p::re::compile(Args::from([__k(2)]))?);
    __set(3, p::re::compile(Args::from([__k(3)]))?);
    __set(4, p::re::compile(Args::from([__k(4)]))?);
    __set(5, p::re::compile(Args::from([__k(3)]))?);
    __set(6, p::re::compile(Args::from([__k(5)]))?);
    __set(7, __k(6));
    __set(8, __k(7));
    __set(9, p::construct(T::Object, Args::default())?);
    __set(10, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&BufferedSubFile___init___1__D, BufferedSubFile___init___1__v, vec![]));
        ns.set(
            S::push_eof_matcher,
            p::Func::plain(&BufferedSubFile_push_eof_matcher_6__D, BufferedSubFile_push_eof_matcher_6__v, vec![]),
        );
        ns.set(
            S::pop_eof_matcher,
            p::Func::plain(&BufferedSubFile_pop_eof_matcher_7__D, BufferedSubFile_pop_eof_matcher_7__v, vec![]),
        );
        ns.set(S::close, p::Func::plain(&BufferedSubFile_close_8__D, BufferedSubFile_close_8__v, vec![]));
        ns.set(S::readline, p::Func::plain(&BufferedSubFile_readline_10__D, BufferedSubFile_readline_10__v, vec![]));
        ns.set(
            S::unreadline,
            p::Func::plain(&BufferedSubFile_unreadline_14__D, BufferedSubFile_unreadline_14__v, vec![]),
        );
        ns.set(S::push, p::Func::plain(&BufferedSubFile_push_15__D, BufferedSubFile_push_15__v, vec![]));
        ns.set(S::pushlines, p::Func::plain(&BufferedSubFile_pushlines_16__D, BufferedSubFile_pushlines_16__v, vec![]));
        ns.set(S::__iter__, p::Func::plain(&BufferedSubFile___iter___17__D, BufferedSubFile___iter___17__v, vec![]));
        ns.set(S::__next__, p::Func::plain(&BufferedSubFile___next___18__D, BufferedSubFile___next___18__v, vec![]));
        let made = p::build_class("BufferedSubFile", "BufferedSubFile", __NAME, vec![__k(8)], ns)?;
        made
    });
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &FeedParser___init___19__D,
                FeedParser___init___19__v,
                vec![Val::Unbound, Val::None, crate::email::_policybase::g__compat32()?],
            ),
        );
        ns.set(
            S::_set_headersonly,
            p::Func::plain(&FeedParser__set_headersonly_35__D, FeedParser__set_headersonly_35__v, vec![]),
        );
        ns.set(S::feed, p::Func::plain(&FeedParser_feed_37__D, FeedParser_feed_37__v, vec![]));
        ns.set(S::_call_parse, p::Func::plain(&FeedParser__call_parse_38__D, FeedParser__call_parse_38__v, vec![]));
        ns.set(S::close, p::Func::plain(&FeedParser_close_42__D, FeedParser_close_42__v, vec![]));
        ns.set(S::_new_message, p::Func::plain(&FeedParser__new_message_43__D, FeedParser__new_message_43__v, vec![]));
        ns.set(S::_pop_message, p::Func::plain(&FeedParser__pop_message_46__D, FeedParser__pop_message_46__v, vec![]));
        ns.set(S::_parsegen, p::Func::plain(&FeedParser__parsegen_49__D, FeedParser__parsegen_49__v, vec![]));
        ns.set(
            S::_parse_headers,
            p::Func::plain(&FeedParser__parse_headers_89__D, FeedParser__parse_headers_89__v, vec![]),
        );
        let made = p::build_class("FeedParser", "FeedParser", __NAME, vec![], ns)?;
        made
    });
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::feed, p::Func::plain(&BytesFeedParser_feed_99__D, BytesFeedParser_feed_99__v, vec![]));
        let made = p::build_class("BytesFeedParser", "BytesFeedParser", __NAME, vec![__g(11)?], ns)?;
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
pub fn g__compat32() -> R {
    __g(1)
}
pub fn g__NLCRE() -> R {
    __g(2)
}
pub fn g__NLCRE_bol() -> R {
    __g(3)
}
pub fn g__NLCRE_eol() -> R {
    __g(4)
}
pub fn g__NLCRE_crack() -> R {
    __g(5)
}
pub fn g__headerRE() -> R {
    __g(6)
}
pub fn g__EMPTYSTRING() -> R {
    __g(7)
}
pub fn g__NL() -> R {
    __g(8)
}
pub fn g__NeedMoreData() -> R {
    __g(9)
}
pub fn g__BufferedSubFile() -> R {
    __g(10)
}
pub fn g__FeedParser() -> R {
    __g(11)
}
pub fn g__BytesFeedParser() -> R {
    __g(12)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "errors" => crate::email::errors::module(),
        "deque" => __k(9),
        "StringIO" => __k(28),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(13); static __K: p::Globals = p::Globals::new(29); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("FeedParser"),
    || Val::str("BytesFeedParser"),
    || Val::str("\\r\\n|\\r|\\n"),
    || Val::str("(\\r\\n|\\r|\\n)"),
    || Val::str("(\\r\\n|\\r|\\n)\\Z"),
    || Val::str("^(From |[\\041-\\071\\073-\\176]*:|[\\t ])"),
    || Val::str(""),
    || Val::str("\n"),
    || p::tval(T::Object),
    || p::native_attr(&p::collections::module(), S::deque),
    || Val::str("\r"),
    || p::tval(T::StopIteration),
    || Val::str("message/rfc822"),
    || Val::str("content-transfer-encoding"),
    || Val::str("8bit"),
    || Val::tuple([Val::str("7bit"), Val::str("8bit"), Val::str("binary")]),
    || Val::str("--"),
    || Val::str("(?P<sep>"),
    || Val::str(")(?P<end>--)?(?P<ws>[ \\t]*)(?P<linesep>\\r\\n|\\r|\\n)?$"),
    || Val::str("end"),
    || Val::str("linesep"),
    || Val::str(" \t"),
    || Val::str("From "),
    || Val::str(":"),
    || Val::str("Missing header name."),
    || Val::str("_parse_headers fed line with no : and no leading WS"),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || p::native_attr(&p::io::module(), S::StringIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "compat32",
    "NLCRE",
    "NLCRE_bol",
    "NLCRE_eol",
    "NLCRE_crack",
    "headerRE",
    "EMPTYSTRING",
    "NL",
    "NeedMoreData",
    "BufferedSubFile",
    "FeedParser",
    "BytesFeedParser",
];
pub fn BufferedSubFile___init___1(mut self_: Val) -> R {
    let t2_ = p::io::StringIO(Args::default().with(S::newline, __k(6)))?;
    p::set_attr(&self_, S::_partial, t2_)?;
    let t3_ = p::call(&__k(9), Args::default())?;
    p::set_attr(&self_, S::_lines, t3_)?;
    let t4_ = Val::list(vec![]);
    p::set_attr(&self_, S::_eofstack, t4_)?;
    let t5_ = Val::Bool(false);
    p::set_attr(&self_, S::_closed, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile___init___1__v(a: &mut [Val]) -> R {
    BufferedSubFile___init___1(std::mem::take(&mut a[0]))
}
static BufferedSubFile___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "BufferedSubFile.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BufferedSubFile_push_eof_matcher_6(mut self_: Val, mut pred: Val) -> R {
    p::call_method(&p::attr(&self_, S::_eofstack)?, S::append, Args::from([pred.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_push_eof_matcher_6__v(a: &mut [Val]) -> R {
    BufferedSubFile_push_eof_matcher_6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BufferedSubFile_push_eof_matcher_6__D: p::FnDef = p::FnDef {
    name: "push_eof_matcher",
    qualname: "BufferedSubFile.push_eof_matcher",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::pred, p::Kind::Normal)],
};
pub fn BufferedSubFile_pop_eof_matcher_7(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_eofstack)?, S::pop, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_pop_eof_matcher_7__v(a: &mut [Val]) -> R {
    BufferedSubFile_pop_eof_matcher_7(std::mem::take(&mut a[0]))
}
static BufferedSubFile_pop_eof_matcher_7__D: p::FnDef = p::FnDef {
    name: "pop_eof_matcher",
    qualname: "BufferedSubFile.pop_eof_matcher",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BufferedSubFile_close_8(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::_partial)?, S::seek, Args::from([Val::Int(0i64)]))?;
    p::call_method(
        &self_,
        S::pushlines,
        Args::from([p::call_method(&p::attr(&self_, S::_partial)?, S::readlines, Args::default())?]),
    )?;
    p::call_method(&p::attr(&self_, S::_partial)?, S::seek, Args::from([Val::Int(0i64)]))?;
    p::call_method(&p::attr(&self_, S::_partial)?, S::truncate, Args::default())?;
    let t9_ = Val::Bool(true);
    p::set_attr(&self_, S::_closed, t9_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_close_8__v(a: &mut [Val]) -> R {
    BufferedSubFile_close_8(std::mem::take(&mut a[0]))
}
static BufferedSubFile_close_8__D: p::FnDef = p::FnDef {
    name: "close",
    qualname: "BufferedSubFile.close",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BufferedSubFile_readline_10(mut self_: Val) -> R {
    let mut line = Val::Unbound;
    let mut ateof = Val::Unbound;
    if !p::truthy(&p::attr(&self_, S::_lines)?)? {
        if p::truthy(&p::attr(&self_, S::_closed)?)? {
            return Ok(__k(6));
        }
        return Ok(__g(9)?);
    }
    line = p::call_method(&p::attr(&self_, S::_lines)?, S::popleft, Args::default())?;
    let mut it11_ = p::builtins::reversed(&p::attr(&self_, S::_eofstack)?)?;
    'l13_: while let Some(t12_) = it11_.next()? {
        ateof = t12_;
        if p::truthy(&p::call(&ateof, Args::from([line.clone()]))?)? {
            p::call_method(&p::attr(&self_, S::_lines)?, S::appendleft, Args::from([line.clone()]))?;
            return Ok(__k(6));
        }
    }
    return Ok(line.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_readline_10__v(a: &mut [Val]) -> R {
    BufferedSubFile_readline_10(std::mem::take(&mut a[0]))
}
static BufferedSubFile_readline_10__D: p::FnDef = p::FnDef {
    name: "readline",
    qualname: "BufferedSubFile.readline",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BufferedSubFile_unreadline_14(mut self_: Val, mut line: Val) -> R {
    if !!p::same(&line, &__g(9)?) {
        return Err(p::exc(T::AssertionError, ""));
    }
    p::call_method(&p::attr(&self_, S::_lines)?, S::appendleft, Args::from([line.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_unreadline_14__v(a: &mut [Val]) -> R {
    BufferedSubFile_unreadline_14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BufferedSubFile_unreadline_14__D: p::FnDef = p::FnDef {
    name: "unreadline",
    qualname: "BufferedSubFile.unreadline",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::line, p::Kind::Normal)],
};
pub fn BufferedSubFile_push_15(mut self_: Val, mut data: Val) -> R {
    let mut parts = Val::Unbound;
    p::call_method(&p::attr(&self_, S::_partial)?, S::write, Args::from([data.clone()]))?;
    if (!p::contains(&data, &__k(7))? && !p::contains(&data, &__k(10))?) {
        return Ok(Val::None);
    }
    p::call_method(&p::attr(&self_, S::_partial)?, S::seek, Args::from([Val::Int(0i64)]))?;
    parts = p::call_method(&p::attr(&self_, S::_partial)?, S::readlines, Args::default())?;
    p::call_method(&p::attr(&self_, S::_partial)?, S::seek, Args::from([Val::Int(0i64)]))?;
    p::call_method(&p::attr(&self_, S::_partial)?, S::truncate, Args::default())?;
    if !p::truthy(&p::call_method(&p::at(&parts, (-1i64))?, S::endswith, Args::from([__k(7)]))?)? {
        p::call_method(
            &p::attr(&self_, S::_partial)?,
            S::write,
            Args::from([p::call_method(&parts, S::pop, Args::default())?]),
        )?;
    }
    p::call_method(&self_, S::pushlines, Args::from([parts.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_push_15__v(a: &mut [Val]) -> R {
    BufferedSubFile_push_15(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BufferedSubFile_push_15__D: p::FnDef = p::FnDef {
    name: "push",
    qualname: "BufferedSubFile.push",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn BufferedSubFile_pushlines_16(mut self_: Val, mut lines: Val) -> R {
    p::call_method(&p::attr(&self_, S::_lines)?, S::extend, Args::from([lines.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile_pushlines_16__v(a: &mut [Val]) -> R {
    BufferedSubFile_pushlines_16(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BufferedSubFile_pushlines_16__D: p::FnDef = p::FnDef {
    name: "pushlines",
    qualname: "BufferedSubFile.pushlines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::lines, p::Kind::Normal)],
};
pub fn BufferedSubFile___iter___17(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile___iter___17__v(a: &mut [Val]) -> R {
    BufferedSubFile___iter___17(std::mem::take(&mut a[0]))
}
static BufferedSubFile___iter___17__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "BufferedSubFile.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BufferedSubFile___next___18(mut self_: Val) -> R {
    let mut line = Val::Unbound;
    line = p::call_method(&self_, S::readline, Args::default())?;
    if p::eq_str(&line, "")? {
        {
            let e = p::raised(__k(11));
            return Err(e);
        }
    }
    return Ok(line.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BufferedSubFile___next___18__v(a: &mut [Val]) -> R {
    BufferedSubFile___next___18(std::mem::take(&mut a[0]))
}
static BufferedSubFile___next___18__D: p::FnDef = p::FnDef {
    name: "__next__",
    qualname: "BufferedSubFile.__next__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser___init___19(mut self_: Val, mut _factory: Val, mut policy: Val) -> R {
    let t20_ = policy.clone();
    p::set_attr(&self_, S::policy, t20_)?;
    let t21_ = Val::Bool(false);
    p::set_attr(&self_, S::_old_style_factory, t21_)?;
    if _factory.is_none() {
        if p::attr(&policy, S::message_factory)?.is_none() {
            crate::email::__init()?;
            crate::email::message::__init()?;
            let t22_ = crate::email::message::g__Message()?;
            p::set_attr(&self_, S::_factory, t22_)?;
        } else {
            let t23_ = p::attr(&policy, S::message_factory)?;
            p::set_attr(&self_, S::_factory, t23_)?;
        }
    } else {
        let t24_ = _factory.clone();
        p::set_attr(&self_, S::_factory, t24_)?;
        let r26_: R<()> = 'try25_: {
            p::t!('try25_, p::call(&_factory, Args::default().with(S::policy, p::t!('try25_, p::attr(&self_, S::policy)))));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r26_ {
            Ok(()) => {}
            Err(e27_) => {
                if e27_.is(T::TypeError) {
                    let t28_ = Val::Bool(true);
                    p::set_attr(&self_, S::_old_style_factory, t28_)?;
                } else {
                    return Err(e27_);
                }
            }
        }
    }
    let t29_ = p::call(&__g(10)?, Args::default())?;
    p::set_attr(&self_, S::_input, t29_)?;
    let t30_ = Val::list(vec![]);
    p::set_attr(&self_, S::_msgstack, t30_)?;
    let t31_ = p::attr(&p::call_method(&self_, S::_parsegen, Args::default())?, S::__next__)?;
    p::set_attr(&self_, S::_parse, t31_)?;
    let t32_ = Val::None;
    p::set_attr(&self_, S::_cur, t32_)?;
    let t33_ = Val::None;
    p::set_attr(&self_, S::_last, t33_)?;
    let t34_ = Val::Bool(false);
    p::set_attr(&self_, S::_headersonly, t34_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser___init___19__v(a: &mut [Val]) -> R {
    FeedParser___init___19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static FeedParser___init___19__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "FeedParser.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::_factory, p::Kind::Normal), (S::policy, p::Kind::KeywordOnly)],
};
pub fn FeedParser__set_headersonly_35(mut self_: Val) -> R {
    let t36_ = Val::Bool(true);
    p::set_attr(&self_, S::_headersonly, t36_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser__set_headersonly_35__v(a: &mut [Val]) -> R {
    FeedParser__set_headersonly_35(std::mem::take(&mut a[0]))
}
static FeedParser__set_headersonly_35__D: p::FnDef = p::FnDef {
    name: "_set_headersonly",
    qualname: "FeedParser._set_headersonly",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser_feed_37(mut self_: Val, mut data: Val) -> R {
    p::call_method(&p::attr(&self_, S::_input)?, S::push, Args::from([data.clone()]))?;
    p::call_method(&self_, S::_call_parse, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser_feed_37__v(a: &mut [Val]) -> R {
    FeedParser_feed_37(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static FeedParser_feed_37__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "FeedParser.feed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};
pub fn FeedParser__call_parse_38(mut self_: Val) -> R {
    let r40_: R<()> = 'try39_: {
        p::t!('try39_, p::call_method(&self_, S::_parse, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r40_ {
        Ok(()) => {}
        Err(e41_) => {
            if e41_.is(T::StopIteration) {
            } else {
                return Err(e41_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser__call_parse_38__v(a: &mut [Val]) -> R {
    FeedParser__call_parse_38(std::mem::take(&mut a[0]))
}
static FeedParser__call_parse_38__D: p::FnDef = p::FnDef {
    name: "_call_parse",
    qualname: "FeedParser._call_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser_close_42(mut self_: Val) -> R {
    let mut root = Val::Unbound;
    let mut defect = Val::Unbound;
    p::call_method(&p::attr(&self_, S::_input)?, S::close, Args::default())?;
    p::call_method(&self_, S::_call_parse, Args::default())?;
    root = p::call_method(&self_, S::_pop_message, Args::default())?;
    if !!p::truthy(&p::attr(&self_, S::_msgstack)?)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    if (p::eq_str(&p::call_method(&root, S::get_content_maintype, Args::default())?, "multipart")?
        && !p::truthy(&p::call_method(&root, S::is_multipart, Args::default())?)?
        && !p::truthy(&p::attr(&self_, S::_headersonly)?)?)
    {
        defect = p::call(&crate::email::errors::g__MultipartInvariantViolationDefect()?, Args::default())?;
        p::call_method(&p::attr(&self_, S::policy)?, S::handle_defect, Args::from([root.clone(), defect.clone()]))?;
    }
    return Ok(root.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser_close_42__v(a: &mut [Val]) -> R {
    FeedParser_close_42(std::mem::take(&mut a[0]))
}
static FeedParser_close_42__D: p::FnDef =
    p::FnDef { name: "close", qualname: "FeedParser.close", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn FeedParser__new_message_43(mut self_: Val) -> R {
    let mut msg = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_old_style_factory)?)? {
        msg = p::call_method(&self_, S::_factory, Args::default())?;
    } else {
        msg = p::call_method(&self_, S::_factory, Args::default().with(S::policy, p::attr(&self_, S::policy)?))?;
    }
    if (p::truthy(&p::attr(&self_, S::_cur)?)?
        && p::eq_str(
            &p::call_method(&p::attr(&self_, S::_cur)?, S::get_content_type, Args::default())?,
            "multipart/digest",
        )?)
    {
        p::call_method(&msg, S::set_default_type, Args::from([__k(12)]))?;
    }
    if p::truthy(&p::attr(&self_, S::_msgstack)?)? {
        p::call_method(&p::at(&p::attr(&self_, S::_msgstack)?, (-1i64))?, S::attach, Args::from([msg.clone()]))?;
    }
    p::call_method(&p::attr(&self_, S::_msgstack)?, S::append, Args::from([msg.clone()]))?;
    let t44_ = msg.clone();
    p::set_attr(&self_, S::_cur, t44_)?;
    let t45_ = msg.clone();
    p::set_attr(&self_, S::_last, t45_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser__new_message_43__v(a: &mut [Val]) -> R {
    FeedParser__new_message_43(std::mem::take(&mut a[0]))
}
static FeedParser__new_message_43__D: p::FnDef = p::FnDef {
    name: "_new_message",
    qualname: "FeedParser._new_message",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser__pop_message_46(mut self_: Val) -> R {
    let mut retval = Val::Unbound;
    retval = p::call_method(&p::attr(&self_, S::_msgstack)?, S::pop, Args::default())?;
    if p::truthy(&p::attr(&self_, S::_msgstack)?)? {
        let t47_ = p::at(&p::attr(&self_, S::_msgstack)?, (-1i64))?;
        p::set_attr(&self_, S::_cur, t47_)?;
    } else {
        let t48_ = Val::None;
        p::set_attr(&self_, S::_cur, t48_)?;
    }
    return Ok(retval.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser__pop_message_46__v(a: &mut [Val]) -> R {
    FeedParser__pop_message_46(std::mem::take(&mut a[0]))
}
static FeedParser__pop_message_46__D: p::FnDef = p::FnDef {
    name: "_pop_message",
    qualname: "FeedParser._pop_message",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser__parsegen_49(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut headers = Val::Unbound;
        let mut line = Val::Unbound;
        let mut defect = Val::Unbound;
        let mut lines = Val::Unbound;
        let mut retval = Val::Unbound;
        let mut boundary = Val::Unbound;
        let mut separator = Val::Unbound;
        let mut boundaryre = Val::Unbound;
        let mut capturing_preamble = Val::Unbound;
        let mut preamble = Val::Unbound;
        let mut linesep = Val::Unbound;
        let mut close_boundary_seen = Val::Unbound;
        let mut mo = Val::Unbound;
        let mut lastline = Val::Unbound;
        let mut eolmo = Val::Unbound;
        let mut epilogue = Val::Unbound;
        let mut end = Val::Unbound;
        let mut payload = Val::Unbound;
        let mut firstline = Val::Unbound;
        let mut bolmo = Val::Unbound;
        p::call_method(&self_, S::_new_message, Args::default())?;
        headers = Val::list(vec![]);
        let mut it50_ = p::iter(&p::attr(&self_, S::_input)?)?;
        'l52_: while let Some(t51_) = it50_.next()? {
            line = t51_;
            if p::same(&line, &__g(9)?) {
                y__.give(__g(9)?).await?;
                continue 'l52_;
            }
            if !p::truthy(&p::call_method(&__g(6)?, S::r#match, Args::from([line.clone()]))?)? {
                if !p::truthy(&p::call_method(&__g(2)?, S::r#match, Args::from([line.clone()]))?)? {
                    defect = p::call(&crate::email::errors::g__MissingHeaderBodySeparatorDefect()?, Args::default())?;
                    p::call_method(
                        &p::attr(&self_, S::policy)?,
                        S::handle_defect,
                        Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                    )?;
                    p::call_method(&p::attr(&self_, S::_input)?, S::unreadline, Args::from([line.clone()]))?;
                }
                break 'l52_;
            }
            p::call_method(&headers, S::append, Args::from([line.clone()]))?;
        }
        p::call_method(&self_, S::_parse_headers, Args::from([headers.clone()]))?;
        if p::truthy(&p::attr(&self_, S::_headersonly)?)? {
            lines = Val::list(vec![]);
            'l53_: loop {
                line = p::call_method(&p::attr(&self_, S::_input)?, S::readline, Args::default())?;
                if p::same(&line, &__g(9)?) {
                    y__.give(__g(9)?).await?;
                    continue 'l53_;
                }
                if p::eq_str(&line, "")? {
                    break 'l53_;
                }
                p::call_method(&lines, S::append, Args::from([line.clone()]))?;
            }
            p::call_method(
                &p::attr(&self_, S::_cur)?,
                S::set_payload,
                Args::from([p::call_method(&__g(7)?, S::join, Args::from([lines.clone()]))?]),
            )?;
            return Ok(Val::None);
        }
        if p::eq_str(
            &p::call_method(&p::attr(&self_, S::_cur)?, S::get_content_type, Args::default())?,
            "message/delivery-status",
        )? {
            'l54_: loop {
                p::call_method(
                    &p::attr(&self_, S::_input)?,
                    S::push_eof_matcher,
                    Args::from([p::attr(&__g(2)?, S::r#match)?]),
                )?;
                let mut it55_ = p::iter(&p::call_method(&self_, S::_parsegen, Args::default())?)?;
                'l57_: while let Some(t56_) = it55_.next()? {
                    retval = t56_;
                    if p::same(&retval, &__g(9)?) {
                        y__.give(__g(9)?).await?;
                        continue 'l57_;
                    }
                    break 'l57_;
                }
                p::call_method(&self_, S::_pop_message, Args::default())?;
                p::call_method(&p::attr(&self_, S::_input)?, S::pop_eof_matcher, Args::default())?;
                'l58_: loop {
                    line = p::call_method(&p::attr(&self_, S::_input)?, S::readline, Args::default())?;
                    if p::same(&line, &__g(9)?) {
                        y__.give(__g(9)?).await?;
                        continue 'l58_;
                    }
                    break 'l58_;
                }
                'l59_: loop {
                    line = p::call_method(&p::attr(&self_, S::_input)?, S::readline, Args::default())?;
                    if p::same(&line, &__g(9)?) {
                        y__.give(__g(9)?).await?;
                        continue 'l59_;
                    }
                    break 'l59_;
                }
                if p::eq_str(&(*p::bound(&line, "line")?), "")? {
                    break 'l54_;
                }
                p::call_method(
                    &p::attr(&self_, S::_input)?,
                    S::unreadline,
                    Args::from([(*p::bound(&line, "line")?).clone()]),
                )?;
            }
            return Ok(Val::None);
        }
        if p::eq_str(&p::call_method(&p::attr(&self_, S::_cur)?, S::get_content_maintype, Args::default())?, "message")?
        {
            let mut it60_ = p::iter(&p::call_method(&self_, S::_parsegen, Args::default())?)?;
            'l62_: while let Some(t61_) = it60_.next()? {
                retval = t61_;
                if p::same(&retval, &__g(9)?) {
                    y__.give(__g(9)?).await?;
                    continue 'l62_;
                }
                break 'l62_;
            }
            p::call_method(&self_, S::_pop_message, Args::default())?;
            return Ok(Val::None);
        }
        if p::eq_str(
            &p::call_method(&p::attr(&self_, S::_cur)?, S::get_content_maintype, Args::default())?,
            "multipart",
        )? {
            boundary = p::call_method(&p::attr(&self_, S::_cur)?, S::get_boundary, Args::default())?;
            if boundary.is_none() {
                defect = p::call(&crate::email::errors::g__NoBoundaryInMultipartDefect()?, Args::default())?;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                )?;
                lines = Val::list(vec![]);
                let mut it63_ = p::iter(&p::attr(&self_, S::_input)?)?;
                'l65_: while let Some(t64_) = it63_.next()? {
                    line = t64_;
                    if p::same(&line, &__g(9)?) {
                        y__.give(__g(9)?).await?;
                        continue 'l65_;
                    }
                    p::call_method(&lines, S::append, Args::from([line.clone()]))?;
                }
                p::call_method(
                    &p::attr(&self_, S::_cur)?,
                    S::set_payload,
                    Args::from([p::call_method(&__g(7)?, S::join, Args::from([lines.clone()]))?]),
                )?;
                return Ok(Val::None);
            }
            if !p::contains(
                &__k(15),
                &p::call_method(
                    &Val::Str(p::str(&p::call_method(
                        &p::attr(&self_, S::_cur)?,
                        S::get,
                        Args::from([__k(13), __k(14)]),
                    )?)?),
                    S::lower,
                    Args::default(),
                )?,
            )? {
                defect = p::call(
                    &crate::email::errors::g__InvalidMultipartContentTransferEncodingDefect()?,
                    Args::default(),
                )?;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                )?;
            }
            separator = p::add(&__k(16), &boundary)?;
            boundaryre = p::re::compile(Args::from([p::add(
                &p::add(&__k(17), &p::re::escape(Args::from([separator.clone()]))?)?,
                &__k(18),
            )?]))?;
            capturing_preamble = Val::Bool(true);
            preamble = Val::list(vec![]);
            linesep = Val::Bool(false);
            close_boundary_seen = Val::Bool(false);
            'l66_: loop {
                line = p::call_method(&p::attr(&self_, S::_input)?, S::readline, Args::default())?;
                if p::same(&line, &__g(9)?) {
                    y__.give(__g(9)?).await?;
                    continue 'l66_;
                }
                if p::eq_str(&line, "")? {
                    break 'l66_;
                }
                mo = p::call_method(&boundaryre, S::r#match, Args::from([line.clone()]))?;
                if p::truthy(&mo)? {
                    if p::truthy(&p::call_method(&mo, S::group, Args::from([__k(19)]))?)? {
                        close_boundary_seen = Val::Bool(true);
                        linesep = p::call_method(&mo, S::group, Args::from([__k(20)]))?;
                        break 'l66_;
                    }
                    if p::truthy(&capturing_preamble)? {
                        if p::truthy(&preamble)? {
                            lastline = p::at(&preamble, (-1i64))?;
                            eolmo = p::call_method(&__g(4)?, S::search, Args::from([lastline.clone()]))?;
                            if p::truthy(&eolmo)? {
                                let t67_ = p::slice(
                                    &lastline,
                                    &Val::None,
                                    &p::neg(p::len(&p::call_method(&eolmo, S::group, Args::from([Val::Int(0i64)]))?)?)?,
                                    &Val::None,
                                )?;
                                p::setitem(&preamble, &Val::Int((-1i64)), t67_)?;
                            }
                            let t68_ = p::call_method(&__g(7)?, S::join, Args::from([preamble.clone()]))?;
                            p::set_attr(&p::attr(&self_, S::_cur)?, S::preamble, t68_)?;
                        }
                        capturing_preamble = Val::Bool(false);
                        p::call_method(&p::attr(&self_, S::_input)?, S::unreadline, Args::from([line.clone()]))?;
                        continue 'l66_;
                    }
                    'l69_: loop {
                        line = p::call_method(&p::attr(&self_, S::_input)?, S::readline, Args::default())?;
                        if p::same(&line, &__g(9)?) {
                            y__.give(__g(9)?).await?;
                            continue 'l69_;
                        }
                        mo = p::call_method(&boundaryre, S::r#match, Args::from([line.clone()]))?;
                        if !p::truthy(&mo)? {
                            p::call_method(&p::attr(&self_, S::_input)?, S::unreadline, Args::from([line.clone()]))?;
                            break 'l69_;
                        }
                    }
                    p::call_method(
                        &p::attr(&self_, S::_input)?,
                        S::push_eof_matcher,
                        Args::from([p::attr(&boundaryre, S::r#match)?]),
                    )?;
                    let mut it70_ = p::iter(&p::call_method(&self_, S::_parsegen, Args::default())?)?;
                    'l72_: while let Some(t71_) = it70_.next()? {
                        retval = t71_;
                        if p::same(&retval, &__g(9)?) {
                            y__.give(__g(9)?).await?;
                            continue 'l72_;
                        }
                        break 'l72_;
                    }
                    if p::eq_str(
                        &p::call_method(&p::attr(&self_, S::_last)?, S::get_content_maintype, Args::default())?,
                        "multipart",
                    )? {
                        epilogue = p::attr(&p::attr(&self_, S::_last)?, S::epilogue)?;
                        if p::eq_str(&epilogue, "")? {
                            let t73_ = Val::None;
                            p::set_attr(&p::attr(&self_, S::_last)?, S::epilogue, t73_)?;
                        } else {
                            if !epilogue.is_none() {
                                mo = p::call_method(&__g(4)?, S::search, Args::from([epilogue.clone()]))?;
                                if p::truthy(&mo)? {
                                    end = Val::Int(p::len(&p::call_method(
                                        &mo,
                                        S::group,
                                        Args::from([Val::Int(0i64)]),
                                    )?)?);
                                    let t74_ = p::slice(&epilogue, &Val::None, &p::neg(&end)?, &Val::None)?;
                                    p::set_attr(&p::attr(&self_, S::_last)?, S::epilogue, t74_)?;
                                }
                            }
                        }
                    } else {
                        payload = p::attr(&p::attr(&self_, S::_last)?, S::_payload)?;
                        if p::is_a(&payload, T::Str) {
                            mo = p::call_method(&__g(4)?, S::search, Args::from([payload.clone()]))?;
                            if p::truthy(&mo)? {
                                payload = p::slice(
                                    &payload,
                                    &Val::None,
                                    &p::neg(p::len(&p::call_method(&mo, S::group, Args::from([Val::Int(0i64)]))?)?)?,
                                    &Val::None,
                                )?;
                                let t75_ = payload.clone();
                                p::set_attr(&p::attr(&self_, S::_last)?, S::_payload, t75_)?;
                            }
                        }
                    }
                    p::call_method(&p::attr(&self_, S::_input)?, S::pop_eof_matcher, Args::default())?;
                    p::call_method(&self_, S::_pop_message, Args::default())?;
                    let t76_ = p::attr(&self_, S::_cur)?;
                    p::set_attr(&self_, S::_last, t76_)?;
                } else {
                    if !p::truthy(&capturing_preamble)? {
                        return Err(p::exc(T::AssertionError, ""));
                    }
                    p::call_method(&preamble, S::append, Args::from([line.clone()]))?;
                }
            }
            if p::truthy(&capturing_preamble)? {
                defect = p::call(&crate::email::errors::g__StartBoundaryNotFoundDefect()?, Args::default())?;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                )?;
                p::call_method(
                    &p::attr(&self_, S::_cur)?,
                    S::set_payload,
                    Args::from([p::call_method(&__g(7)?, S::join, Args::from([preamble.clone()]))?]),
                )?;
                epilogue = Val::list(vec![]);
                let mut it77_ = p::iter(&p::attr(&self_, S::_input)?)?;
                'l79_: while let Some(t78_) = it77_.next()? {
                    line = t78_;
                    if p::same(&line, &__g(9)?) {
                        y__.give(__g(9)?).await?;
                        continue 'l79_;
                    }
                }
                let t80_ = p::call_method(&__g(7)?, S::join, Args::from([epilogue.clone()]))?;
                p::set_attr(&p::attr(&self_, S::_cur)?, S::epilogue, t80_)?;
                return Ok(Val::None);
            }
            if !p::truthy(&close_boundary_seen)? {
                defect = p::call(&crate::email::errors::g__CloseBoundaryNotFoundDefect()?, Args::default())?;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                )?;
                return Ok(Val::None);
            }
            if p::truthy(&linesep)? {
                epilogue = Val::list(vec![__k(6)]);
            } else {
                epilogue = Val::list(vec![]);
            }
            let mut it81_ = p::iter(&p::attr(&self_, S::_input)?)?;
            'l83_: while let Some(t82_) = it81_.next()? {
                line = t82_;
                if p::same(&line, &__g(9)?) {
                    y__.give(__g(9)?).await?;
                    continue 'l83_;
                }
                p::call_method(&epilogue, S::append, Args::from([line.clone()]))?;
            }
            if p::truthy(&epilogue)? {
                firstline = p::at(&epilogue, 0i64)?;
                bolmo = p::call_method(&__g(3)?, S::r#match, Args::from([firstline.clone()]))?;
                if p::truthy(&bolmo)? {
                    let t84_ = p::slice(
                        &firstline,
                        &Val::Int(p::len(&p::call_method(&bolmo, S::group, Args::from([Val::Int(0i64)]))?)?),
                        &Val::None,
                        &Val::None,
                    )?;
                    p::setitem(&epilogue, &Val::Int(0i64), t84_)?;
                }
            }
            let t85_ = p::call_method(&__g(7)?, S::join, Args::from([epilogue.clone()]))?;
            p::set_attr(&p::attr(&self_, S::_cur)?, S::epilogue, t85_)?;
            return Ok(Val::None);
        }
        lines = Val::list(vec![]);
        let mut it86_ = p::iter(&p::attr(&self_, S::_input)?)?;
        'l88_: while let Some(t87_) = it86_.next()? {
            line = t87_;
            if p::same(&line, &__g(9)?) {
                y__.give(__g(9)?).await?;
                continue 'l88_;
            }
            p::call_method(&lines, S::append, Args::from([line.clone()]))?;
        }
        p::call_method(
            &p::attr(&self_, S::_cur)?,
            S::set_payload,
            Args::from([p::call_method(&__g(7)?, S::join, Args::from([lines.clone()]))?]),
        )?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn FeedParser__parsegen_49__v(a: &mut [Val]) -> R {
    FeedParser__parsegen_49(std::mem::take(&mut a[0]))
}
static FeedParser__parsegen_49__D: p::FnDef = p::FnDef {
    name: "_parsegen",
    qualname: "FeedParser._parsegen",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn FeedParser__parse_headers_89(mut self_: Val, mut lines: Val) -> R {
    let mut lastheader = Val::Unbound;
    let mut lastvalue = Val::Unbound;
    let mut lineno = Val::Unbound;
    let mut line = Val::Unbound;
    let mut defect = Val::Unbound;
    let mut mo = Val::Unbound;
    let mut i = Val::Unbound;
    lastheader = __k(6);
    lastvalue = Val::list(vec![]);
    let mut it90_ = p::builtins::enumerate(&lines, &Val::Unbound)?;
    'l92_: while let Some(t91_) = it90_.next()? {
        let [t93_, t94_] = p::unpack::<2>(&t91_)?;
        lineno = t93_;
        line = t94_;
        if p::contains(&__k(21), &p::at(&line, 0i64)?)? {
            if !p::truthy(&lastheader)? {
                defect = p::call(
                    &crate::email::errors::g__FirstHeaderLineIsContinuationDefect()?,
                    Args::from([line.clone()]),
                )?;
                p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::handle_defect,
                    Args::from([p::attr(&self_, S::_cur)?, defect.clone()]),
                )?;
                continue 'l92_;
            }
            p::call_method(&lastvalue, S::append, Args::from([line.clone()]))?;
            continue 'l92_;
        }
        if p::truthy(&lastheader)? {
            p::call_method(&p::attr(&self_, S::_cur)?, S::set_raw, {
                let mut a95_ = Args::default();
                a95_.extend(&p::call_method(
                    &p::attr(&self_, S::policy)?,
                    S::header_source_parse,
                    Args::from([lastvalue.clone()]),
                )?)?;
                a95_
            })?;
            let t96_ = __k(6);
            let t97_ = Val::list(vec![]);
            lastheader = t96_;
            lastvalue = t97_;
        }
        if p::truthy(&p::call_method(&line, S::startswith, Args::from([__k(22)]))?)? {
            if p::eq(&lineno, 0i64)? {
                mo = p::call_method(&__g(4)?, S::search, Args::from([line.clone()]))?;
                if p::truthy(&mo)? {
                    line = p::slice(
                        &line,
                        &Val::None,
                        &p::neg(p::len(&p::call_method(&mo, S::group, Args::from([Val::Int(0i64)]))?)?)?,
                        &Val::None,
                    )?;
                }
                p::call_method(&p::attr(&self_, S::_cur)?, S::set_unixfrom, Args::from([line.clone()]))?;
                continue 'l92_;
            } else {
                if p::eq(&lineno, &p::sub(p::len(&lines)?, 1i64)?)? {
                    p::call_method(&p::attr(&self_, S::_input)?, S::unreadline, Args::from([line.clone()]))?;
                    return Ok(Val::None);
                } else {
                    defect = p::call(
                        &crate::email::errors::g__MisplacedEnvelopeHeaderDefect()?,
                        Args::from([line.clone()]),
                    )?;
                    p::call_method(
                        &p::attr(&p::attr(&self_, S::_cur)?, S::defects)?,
                        S::append,
                        Args::from([defect.clone()]),
                    )?;
                    continue 'l92_;
                }
            }
        }
        i = p::call_method(&line, S::find, Args::from([__k(23)]))?;
        if p::eq(&i, 0i64)? {
            defect = p::call(&crate::email::errors::g__InvalidHeaderDefect()?, Args::from([__k(24)]))?;
            p::call_method(&p::attr(&p::attr(&self_, S::_cur)?, S::defects)?, S::append, Args::from([defect.clone()]))?;
            continue 'l92_;
        }
        if !p::gt(&i, 0i64)? {
            return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(25)])).unwrap_or_else(|e| e.val())));
        }
        lastheader = p::slice(&line, &Val::None, &i, &Val::None)?;
        lastvalue = Val::list(vec![line.clone()]);
    }
    if p::truthy(&lastheader)? {
        p::call_method(&p::attr(&self_, S::_cur)?, S::set_raw, {
            let mut a98_ = Args::default();
            a98_.extend(&p::call_method(
                &p::attr(&self_, S::policy)?,
                S::header_source_parse,
                Args::from([lastvalue.clone()]),
            )?)?;
            a98_
        })?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn FeedParser__parse_headers_89__v(a: &mut [Val]) -> R {
    FeedParser__parse_headers_89(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static FeedParser__parse_headers_89__D: p::FnDef = p::FnDef {
    name: "_parse_headers",
    qualname: "FeedParser._parse_headers",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::lines, p::Kind::Normal)],
};
pub fn BytesFeedParser_feed_99(mut self_: Val, mut data: Val) -> R {
    p::super_call(
        &__g(12)?,
        &self_,
        S::feed,
        Args::from([p::call_method(&data, S::decode, Args::from([__k(26), __k(27)]))?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesFeedParser_feed_99__v(a: &mut [Val]) -> R {
    BytesFeedParser_feed_99(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BytesFeedParser_feed_99__D: p::FnDef = p::FnDef {
    name: "feed",
    qualname: "BytesFeedParser.feed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};

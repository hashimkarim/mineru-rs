//! `email.generator`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.generator";
fn __part0() -> R<()> {
    __set(0, Val::list(vec![__k(0), __k(1), __k(2)]));
    crate::email::__init()?;
    crate::email::utils::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    __set(1, crate::email::errors::g__HeaderWriteError()?);
    __set(2, __k(3));
    __set(3, __k(4));
    __set(4, p::re::compile(Args::from([__k(5)]))?);
    __set(5, p::re::compile(Args::from([__k(6), __k(7)]))?);
    __set(6, p::re::compile(Args::from([__k(8)]))?);
    __set(7, p::re::compile(Args::from([__k(9)]))?);
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &Generator___init___1__D,
                Generator___init___1__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(S::write, p::Func::plain(&Generator_write_6__D, Generator_write_6__v, vec![]));
        ns.set(
            S::flatten,
            p::Func::plain(
                &Generator_flatten_7__D,
                Generator_flatten_7__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false), Val::None],
            ),
        );
        ns.set(S::clone, p::Func::plain(&Generator_clone_18__D, Generator_clone_18__v, vec![]));
        ns.set(S::_new_buffer, p::Func::plain(&Generator__new_buffer_19__D, Generator__new_buffer_19__v, vec![]));
        ns.set(S::_encode, p::Func::plain(&Generator__encode_20__D, Generator__encode_20__v, vec![]));
        ns.set(S::_write_lines, p::Func::plain(&Generator__write_lines_21__D, Generator__write_lines_21__v, vec![]));
        ns.set(S::_write, p::Func::plain(&Generator__write_25__D, Generator__write_25__v, vec![]));
        ns.set(S::_dispatch, p::Func::plain(&Generator__dispatch_32__D, Generator__dispatch_32__v, vec![]));
        ns.set(
            S::_write_headers,
            p::Func::plain(&Generator__write_headers_33__D, Generator__write_headers_33__v, vec![]),
        );
        ns.set(S::_handle_text, p::Func::plain(&Generator__handle_text_41__D, Generator__handle_text_41__v, vec![]));
        ns.set(S::_writeBody, p::bound_in(&ns, S::_handle_text)?);
        ns.set(
            S::_handle_multipart,
            p::Func::plain(&Generator__handle_multipart_43__D, Generator__handle_multipart_43__v, vec![]),
        );
        ns.set(
            S::_handle_multipart_signed,
            p::Func::plain(&Generator__handle_multipart_signed_50__D, Generator__handle_multipart_signed_50__v, vec![]),
        );
        ns.set(
            S::_handle_message_delivery_status,
            p::Func::plain(
                &Generator__handle_message_delivery_status_55__D,
                Generator__handle_message_delivery_status_55__v,
                vec![],
            ),
        );
        ns.set(
            S::_handle_message,
            p::Func::plain(&Generator__handle_message_59__D, Generator__handle_message_59__v, vec![]),
        );
        ns.set(
            S::_make_boundary,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Generator__make_boundary_60__D,
                Generator__make_boundary_60__v,
                vec![Val::Unbound, Val::None],
            )]))?,
        );
        ns.set(
            S::_compile_re,
            p::functools::classmethod(Args::from([p::Func::plain(
                &Generator__compile_re_62__D,
                Generator__compile_re_62__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Generator", "Generator", __NAME, vec![], ns)?;
        made
    });
    __set(9, {
        let mut ns = p::Namespace::default();
        ns.set(S::write, p::Func::plain(&BytesGenerator_write_63__D, BytesGenerator_write_63__v, vec![]));
        ns.set(
            S::_new_buffer,
            p::Func::plain(&BytesGenerator__new_buffer_64__D, BytesGenerator__new_buffer_64__v, vec![]),
        );
        ns.set(S::_encode, p::Func::plain(&BytesGenerator__encode_65__D, BytesGenerator__encode_65__v, vec![]));
        ns.set(
            S::_write_headers,
            p::Func::plain(&BytesGenerator__write_headers_66__D, BytesGenerator__write_headers_66__v, vec![]),
        );
        ns.set(
            S::_handle_text,
            p::Func::plain(&BytesGenerator__handle_text_74__D, BytesGenerator__handle_text_74__v, vec![]),
        );
        ns.set(S::_writeBody, p::bound_in(&ns, S::_handle_text)?);
        ns.set(
            S::_compile_re,
            p::functools::classmethod(Args::from([p::Func::plain(
                &BytesGenerator__compile_re_76__D,
                BytesGenerator__compile_re_76__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("BytesGenerator", "BytesGenerator", __NAME, vec![__g(8)?], ns)?;
        made
    });
    __set(10, __k(31));
    __set(11, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &DecodedGenerator___init___77__D,
                DecodedGenerator___init___77__v,
                vec![Val::Unbound, Val::Unbound, Val::None, Val::None, Val::None, Val::None],
            ),
        );
        ns.set(
            S::_dispatch,
            p::Func::plain(&DecodedGenerator__dispatch_80__D, DecodedGenerator__dispatch_80__v, vec![]),
        );
        let made = p::build_class("DecodedGenerator", "DecodedGenerator", __NAME, vec![__g(8)?], ns)?;
        made
    });
    __set(12, Val::Int(p::len(&Val::Str(p::repr(&p::sub(&__k(22), 1i64)?)?))?));
    __set(13, p::modulo(&__k(42), &__g(12)?)?);
    __set(14, p::attr(&__g(8)?, S::_make_boundary)?);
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
pub fn g__HeaderWriteError() -> R {
    __g(1)
}
pub fn g__UNDERSCORE() -> R {
    __g(2)
}
pub fn g__NL() -> R {
    __g(3)
}
pub fn g__NLCRE() -> R {
    __g(4)
}
pub fn g__fcre() -> R {
    __g(5)
}
pub fn g__NEWLINE_WITHOUT_FWSP() -> R {
    __g(6)
}
pub fn g__NEWLINE_WITHOUT_FWSP_BYTES() -> R {
    __g(7)
}
pub fn g__Generator() -> R {
    __g(8)
}
pub fn g__BytesGenerator() -> R {
    __g(9)
}
pub fn g___FMT() -> R {
    __g(10)
}
pub fn g__DecodedGenerator() -> R {
    __g(11)
}
pub fn g___width() -> R {
    __g(12)
}
pub fn g___fmt() -> R {
    __g(13)
}
pub fn g___make_boundary() -> R {
    __g(14)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "sys" => p::os::sys::module(),
        "time" => p::time::module(),
        "random" => __k(43),
        "deepcopy" => __k(44),
        "StringIO" => __k(45),
        "BytesIO" => __k(46),
        "_has_surrogates" => crate::email::utils::_has_surrogates__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(15); static __K: p::Globals = p::Globals::new(47); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Generator"),
    || Val::str("DecodedGenerator"),
    || Val::str("BytesGenerator"),
    || Val::str("_"),
    || Val::str("\n"),
    || Val::str("\\r\\n|\\r|\\n"),
    || Val::str("^From "),
    || p::native_attr(&p::re::module(), S::MULTILINE),
    || Val::str("\\r\\n[^ \\t]|\\r[^ \\n\\t]|\\n[^ \\t]"),
    || Val::bytes(b"\x5cr\x5cn[^ \x5ct]|\x5cr[^ \x5cn\x5ct]|\x5cn[^ \x5ct]"),
    || Val::str(""),
    || Val::str("From nobody "),
    || Val::str("content-transfer-encoding"),
    || Val::str("Content-Transfer-Encoding"),
    || Val::str("content-type"),
    || Val::str("-"),
    || Val::str("_handle_"),
    || Val::str("string payload expected: %s"),
    || Val::str("charset"),
    || Val::str(">From "),
    || Val::str("--"),
    || p::stub("random.randrange"),
    || p::native_attr(&p::os::sys::module(), S::maxsize),
    || Val::str("="),
    || Val::str("=="),
    || Val::str("^--"),
    || Val::str("(--)?$"),
    || Val::str("."),
    || p::tval(T::ClassMethod),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || Val::str("[Non-text (%(type)s) part of message omitted, filename %(filename)s]"),
    || Val::str("type"),
    || Val::str("maintype"),
    || Val::str("subtype"),
    || Val::str("filename"),
    || Val::str("[no filename]"),
    || Val::str("description"),
    || Val::str("Content-Description"),
    || Val::str("[no description]"),
    || Val::str("encoding"),
    || Val::str("[no encoding]"),
    || Val::str("%%0%dd"),
    || p::stub("random"),
    || p::native_attr(&p::copy::module(), S::deepcopy),
    || p::native_attr(&p::io::module(), S::StringIO),
    || p::native_attr(&p::io::module(), S::BytesIO),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "HeaderWriteError",
    "UNDERSCORE",
    "NL",
    "NLCRE",
    "fcre",
    "NEWLINE_WITHOUT_FWSP",
    "NEWLINE_WITHOUT_FWSP_BYTES",
    "Generator",
    "BytesGenerator",
    "_FMT",
    "DecodedGenerator",
    "_width",
    "_fmt",
    "_make_boundary",
];
pub fn Generator___init___1(
    mut self_: Val,
    mut outfp: Val,
    mut mangle_from_: Val,
    mut maxheaderlen: Val,
    mut policy: Val,
) -> R {
    if mangle_from_.is_none() {
        mangle_from_ = (if policy.is_none() { Val::Bool(true) } else { p::attr(&policy, S::mangle_from_)? });
    }
    let t2_ = outfp.clone();
    p::set_attr(&self_, S::_fp, t2_)?;
    let t3_ = mangle_from_.clone();
    p::set_attr(&self_, S::_mangle_from_, t3_)?;
    let t4_ = maxheaderlen.clone();
    p::set_attr(&self_, S::maxheaderlen, t4_)?;
    let t5_ = policy.clone();
    p::set_attr(&self_, S::policy, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator___init___1__v(a: &mut [Val]) -> R {
    Generator___init___1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static Generator___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "Generator.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::outfp, p::Kind::Normal),
        (S::mangle_from_, p::Kind::Normal),
        (S::maxheaderlen, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
    ],
};
pub fn Generator_write_6(mut self_: Val, mut s: Val) -> R {
    p::call_method(&p::attr(&self_, S::_fp)?, S::write, Args::from([s.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator_write_6__v(a: &mut [Val]) -> R {
    Generator_write_6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator_write_6__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "Generator.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn Generator_flatten_7(mut self_: Val, mut msg: Val, mut unixfrom: Val, mut linesep: Val) -> R {
    let mut policy = Val::Unbound;
    let mut old_gen_policy = Val::Unbound;
    let mut old_msg_policy = Val::Unbound;
    let mut ufrom = Val::Unbound;
    policy =
        (if p::attr(&self_, S::policy)?.is_none() { p::attr(&msg, S::policy)? } else { p::attr(&self_, S::policy)? });
    if !linesep.is_none() {
        policy = p::call_method(&policy, S::clone, Args::default().with(S::linesep, linesep.clone()))?;
    }
    if !p::attr(&self_, S::maxheaderlen)?.is_none() {
        policy = p::call_method(
            &policy,
            S::clone,
            Args::default().with(S::max_line_length, p::attr(&self_, S::maxheaderlen)?),
        )?;
    }
    let t8_ = p::attr(&policy, S::linesep)?;
    p::set_attr(&self_, S::_NL, t8_)?;
    let t9_ = p::call_method(&self_, S::_encode, Args::from([p::attr(&self_, S::_NL)?]))?;
    p::set_attr(&self_, S::_encoded_NL, t9_)?;
    let t10_ = __k(10);
    p::set_attr(&self_, S::_EMPTY, t10_)?;
    let t11_ = p::call_method(&self_, S::_encode, Args::from([p::attr(&self_, S::_EMPTY)?]))?;
    p::set_attr(&self_, S::_encoded_EMPTY, t11_)?;
    old_gen_policy = p::attr(&self_, S::policy)?;
    old_msg_policy = p::attr(&msg, S::policy)?;
    let f13_ = 'fin12_: {
        let t14_ = policy.clone();
        p::f!('fin12_, p::set_attr(&self_, S::policy, t14_));
        let t15_ = policy.clone();
        p::f!('fin12_, p::set_attr(&msg, S::policy, t15_));
        if p::f!('fin12_, p::truthy(&unixfrom)) {
            ufrom = p::f!('fin12_, p::call_method(&msg, S::get_unixfrom, Args::default()));
            if !p::f!('fin12_, p::truthy(&ufrom)) {
                ufrom = p::f!('fin12_, p::add(&__k(11), &p::f!('fin12_, p::time::ctime(Args::from([p::f!('fin12_, p::time::time(Args::default()))])))));
            }
            p::f!('fin12_, p::call_method(&self_, S::write, Args::from([p::f!('fin12_, p::add(&ufrom, &p::f!('fin12_, p::attr(&self_, S::_NL))))])));
        }
        p::f!('fin12_, p::call_method(&self_, S::_write, Args::from([msg.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    let t16_ = old_gen_policy.clone();
    p::set_attr(&self_, S::policy, t16_)?;
    let t17_ = old_msg_policy.clone();
    p::set_attr(&msg, S::policy, t17_)?;
    match f13_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator_flatten_7__v(a: &mut [Val]) -> R {
    Generator_flatten_7(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Generator_flatten_7__D: p::FnDef = p::FnDef {
    name: "flatten",
    qualname: "Generator.flatten",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::msg, p::Kind::Normal),
        (S::unixfrom, p::Kind::Normal),
        (S::linesep, p::Kind::Normal),
    ],
};
pub fn Generator_clone_18(mut self_: Val, mut fp: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::__class__,
        Args::from([fp.clone(), p::attr(&self_, S::_mangle_from_)?, Val::None])
            .with(S::policy, p::attr(&self_, S::policy)?),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator_clone_18__v(a: &mut [Val]) -> R {
    Generator_clone_18(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator_clone_18__D: p::FnDef = p::FnDef {
    name: "clone",
    qualname: "Generator.clone",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::fp, p::Kind::Normal)],
};
pub fn Generator__new_buffer_19(mut self_: Val) -> R {
    return Ok(p::io::StringIO(Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__new_buffer_19__v(a: &mut [Val]) -> R {
    Generator__new_buffer_19(std::mem::take(&mut a[0]))
}
static Generator__new_buffer_19__D: p::FnDef = p::FnDef {
    name: "_new_buffer",
    qualname: "Generator._new_buffer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn Generator__encode_20(mut self_: Val, mut s: Val) -> R {
    return Ok(s.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__encode_20__v(a: &mut [Val]) -> R {
    Generator__encode_20(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__encode_20__D: p::FnDef = p::FnDef {
    name: "_encode",
    qualname: "Generator._encode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn Generator__write_lines_21(mut self_: Val, mut lines: Val) -> R {
    let mut line = Val::Unbound;
    if !p::truthy(&lines)? {
        return Ok(Val::None);
    }
    lines = p::call_method(&__g(4)?, S::split, Args::from([lines.clone()]))?;
    let mut it22_ = p::iter(&p::slice(&lines, &Val::None, &Val::Int((-1i64)), &Val::None)?)?;
    'l24_: while let Some(t23_) = it22_.next()? {
        line = t23_;
        p::call_method(&self_, S::write, Args::from([line.clone()]))?;
        p::call_method(&self_, S::write, Args::from([p::attr(&self_, S::_NL)?]))?;
    }
    if p::truthy(&p::at(&lines, (-1i64))?)? {
        p::call_method(&self_, S::write, Args::from([p::at(&lines, (-1i64))?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__write_lines_21__v(a: &mut [Val]) -> R {
    Generator__write_lines_21(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__write_lines_21__D: p::FnDef = p::FnDef {
    name: "_write_lines",
    qualname: "Generator._write_lines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::lines, p::Kind::Normal)],
};
pub fn Generator__write_25(mut self_: Val, mut msg: Val) -> R {
    let mut oldfp = Val::Unbound;
    let mut sfp = Val::Unbound;
    let mut munge_cte = Val::Unbound;
    let mut meth = Val::Unbound;
    oldfp = p::attr(&self_, S::_fp)?;
    let f27_ = 'fin26_: {
        let t28_ = Val::None;
        p::f!('fin26_, p::set_attr(&self_, S::_munge_cte, t28_));
        let t29_ = p::f!('fin26_, p::call_method(&self_, S::_new_buffer, Args::default()));
        p::f!('fin26_, p::set_attr(&self_, S::_fp, t29_.clone()));
        sfp = t29_;
        p::f!('fin26_, p::call_method(&self_, S::_dispatch, Args::from([msg.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    let t30_ = oldfp.clone();
    p::set_attr(&self_, S::_fp, t30_)?;
    munge_cte = p::attr(&self_, S::_munge_cte)?;
    p::del_attr(&self_, S::_munge_cte)?;
    match f27_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    if p::truthy(&munge_cte)? {
        msg = p::copy::deepcopy(Args::from([msg.clone()]))?;
        if p::call_method(&msg, S::get, Args::from([__k(12)]))?.is_none() {
            let t31_ = p::at(&munge_cte, 0i64)?;
            p::setitem(&msg, &__k(13), t31_)?;
        } else {
            p::call_method(&msg, S::replace_header, Args::from([__k(12), p::at(&munge_cte, 0i64)?]))?;
        }
        p::call_method(&msg, S::replace_header, Args::from([__k(14), p::at(&munge_cte, 1i64)?]))?;
    }
    meth = p::attr_or(&msg, S::_write_headers, Val::None)?;
    if meth.is_none() {
        p::call_method(&self_, S::_write_headers, Args::from([msg.clone()]))?;
    } else {
        p::call(&meth, Args::from([self_.clone()]))?;
    }
    p::call_method(
        &p::attr(&self_, S::_fp)?,
        S::write,
        Args::from([p::call_method(&sfp, S::getvalue, Args::default())?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__write_25__v(a: &mut [Val]) -> R {
    Generator__write_25(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__write_25__D: p::FnDef = p::FnDef {
    name: "_write",
    qualname: "Generator._write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__dispatch_32(mut self_: Val, mut msg: Val) -> R {
    let mut main = Val::Unbound;
    let mut sub = Val::Unbound;
    let mut specific = Val::Unbound;
    let mut meth = Val::Unbound;
    let mut generic = Val::Unbound;
    main = p::call_method(&msg, S::get_content_maintype, Args::default())?;
    sub = p::call_method(&msg, S::get_content_subtype, Args::default())?;
    specific = p::call_method(
        &p::call_method(&__g(2)?, S::join, Args::from([Val::tuple([main.clone(), sub.clone()])]))?,
        S::replace,
        Args::from([__k(15), __k(3)]),
    )?;
    meth = p::builtins::getattr(Args::from([self_.clone(), p::add(&__k(16), &specific)?, Val::None]))?;
    if meth.is_none() {
        generic = p::call_method(&main, S::replace, Args::from([__k(15), __k(3)]))?;
        meth = p::builtins::getattr(Args::from([self_.clone(), p::add(&__k(16), &generic)?, Val::None]))?;
        if meth.is_none() {
            meth = p::attr(&self_, S::_writeBody)?;
        }
    }
    p::call(&meth, Args::from([msg.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__dispatch_32__v(a: &mut [Val]) -> R {
    Generator__dispatch_32(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__dispatch_32__D: p::FnDef = p::FnDef {
    name: "_dispatch",
    qualname: "Generator._dispatch",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__write_headers_33(mut self_: Val, mut msg: Val) -> R {
    let mut h = Val::Unbound;
    let mut v = Val::Unbound;
    let mut folded = Val::Unbound;
    let mut linesep = Val::Unbound;
    let mut it34_ = p::iter(&p::call_method(&msg, S::raw_items, Args::default())?)?;
    'l36_: while let Some(t35_) = it34_.next()? {
        let [t37_, t38_] = p::unpack::<2>(&t35_)?;
        h = t37_;
        v = t38_;
        folded = p::call_method(&p::attr(&self_, S::policy)?, S::fold, Args::from([h.clone(), v.clone()]))?;
        if p::truthy(&p::attr(&p::attr(&self_, S::policy)?, S::verify_generated_headers)?)? {
            linesep = p::attr(&p::attr(&self_, S::policy)?, S::linesep)?;
            if !p::truthy(&p::call_method(
                &folded,
                S::endswith,
                Args::from([p::attr(&p::attr(&self_, S::policy)?, S::linesep)?]),
            )?)? {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__HeaderWriteError()?,
                        Args::from([{
                            let mut s39_ = String::new();
                            s39_.push_str("folded header does not end with ");
                            p::piece(&mut s39_, &linesep, 'r', "")?;
                            s39_.push_str(": ");
                            p::piece(&mut s39_, &folded, 'r', "")?;
                            Val::str(s39_)
                        }]),
                    )?);
                    return Err(e);
                }
            }
            if p::truthy(&p::call_method(
                &__g(6)?,
                S::search,
                Args::from([p::call_method(&folded, S::removesuffix, Args::from([linesep.clone()]))?]),
            )?)? {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__HeaderWriteError()?,
                        Args::from([{
                            let mut s40_ = String::new();
                            s40_.push_str("folded header contains newline: ");
                            p::piece(&mut s40_, &folded, 'r', "")?;
                            Val::str(s40_)
                        }]),
                    )?);
                    return Err(e);
                }
            }
        }
        p::call_method(&self_, S::write, Args::from([folded.clone()]))?;
    }
    p::call_method(&self_, S::write, Args::from([p::attr(&self_, S::_NL)?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__write_headers_33__v(a: &mut [Val]) -> R {
    Generator__write_headers_33(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__write_headers_33__D: p::FnDef = p::FnDef {
    name: "_write_headers",
    qualname: "Generator._write_headers",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__handle_text_41(mut self_: Val, mut msg: Val) -> R {
    let mut payload = Val::Unbound;
    let mut charset = Val::Unbound;
    payload = p::call_method(&msg, S::get_payload, Args::default())?;
    if payload.is_none() {
        return Ok(Val::None);
    }
    if !p::is_a(&payload, T::Str) {
        {
            let e = p::raised(p::construct(
                T::TypeError,
                Args::from([p::modulo(&__k(17), &Val::Class(p::class_of(&payload)))?]),
            )?);
            return Err(e);
        }
    }
    if p::truthy(&crate::email::utils::_has_surrogates(p::attr(&msg, S::_payload)?)?)? {
        charset = p::call_method(&msg, S::get_param, Args::from([__k(18)]))?;
        if !charset.is_none() {
            msg = p::copy::deepcopy(Args::from([msg.clone()]))?;
            p::delitem(&msg, &__k(12))?;
            p::call_method(&msg, S::set_payload, Args::from([p::attr(&msg, S::_payload)?, charset.clone()]))?;
            payload = p::call_method(&msg, S::get_payload, Args::default())?;
            let t42_ = Val::tuple([p::getitem(&msg, &__k(12))?, p::getitem(&msg, &__k(14))?]);
            p::set_attr(&self_, S::_munge_cte, t42_)?;
        }
    }
    if p::truthy(&p::attr(&self_, S::_mangle_from_)?)? {
        payload = p::call_method(&__g(5)?, S::sub, Args::from([__k(19), payload.clone()]))?;
    }
    p::call_method(&self_, S::_write_lines, Args::from([payload.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__handle_text_41__v(a: &mut [Val]) -> R {
    Generator__handle_text_41(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__handle_text_41__D: p::FnDef = p::FnDef {
    name: "_handle_text",
    qualname: "Generator._handle_text",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__handle_multipart_43(mut self_: Val, mut msg: Val) -> R {
    let mut msgtexts = Val::Unbound;
    let mut subparts = Val::Unbound;
    let mut part = Val::Unbound;
    let mut s = Val::Unbound;
    let mut g = Val::Unbound;
    let mut boundary = Val::Unbound;
    let mut alltext = Val::Unbound;
    let mut preamble = Val::Unbound;
    let mut body_part = Val::Unbound;
    let mut epilogue = Val::Unbound;
    msgtexts = Val::list(vec![]);
    subparts = p::call_method(&msg, S::get_payload, Args::default())?;
    if subparts.is_none() {
        subparts = Val::list(vec![]);
    } else {
        if p::is_a(&subparts, T::Str) {
            p::call_method(&self_, S::write, Args::from([subparts.clone()]))?;
            return Ok(Val::None);
        } else {
            if !p::is_a(&subparts, T::List) {
                subparts = Val::list(vec![subparts.clone()]);
            }
        }
    }
    let mut it44_ = p::iter(&subparts)?;
    'l46_: while let Some(t45_) = it44_.next()? {
        part = t45_;
        s = p::call_method(&self_, S::_new_buffer, Args::default())?;
        g = p::call_method(&self_, S::clone, Args::from([s.clone()]))?;
        p::call_method(
            &g,
            S::flatten,
            Args::from([part.clone()]).with(S::unixfrom, Val::Bool(false)).with(S::linesep, p::attr(&self_, S::_NL)?),
        )?;
        p::call_method(&msgtexts, S::append, Args::from([p::call_method(&s, S::getvalue, Args::default())?]))?;
    }
    boundary = p::call_method(&msg, S::get_boundary, Args::default())?;
    if !p::truthy(&boundary)? {
        alltext = p::call_method(&p::attr(&self_, S::_encoded_NL)?, S::join, Args::from([msgtexts.clone()]))?;
        boundary = p::call_method(&self_, S::_make_boundary, Args::from([alltext.clone()]))?;
        p::call_method(&msg, S::set_boundary, Args::from([boundary.clone()]))?;
    }
    if !p::attr(&msg, S::preamble)?.is_none() {
        if p::truthy(&p::attr(&self_, S::_mangle_from_)?)? {
            preamble = p::call_method(&__g(5)?, S::sub, Args::from([__k(19), p::attr(&msg, S::preamble)?]))?;
        } else {
            preamble = p::attr(&msg, S::preamble)?;
        }
        p::call_method(&self_, S::_write_lines, Args::from([preamble.clone()]))?;
        p::call_method(&self_, S::write, Args::from([p::attr(&self_, S::_NL)?]))?;
    }
    p::call_method(&self_, S::write, Args::from([p::add(&p::add(&__k(20), &boundary)?, &p::attr(&self_, S::_NL)?)?]))?;
    if p::truthy(&msgtexts)? {
        p::call_method(
            &p::attr(&self_, S::_fp)?,
            S::write,
            Args::from([p::call_method(&msgtexts, S::pop, Args::from([Val::Int(0i64)]))?]),
        )?;
    }
    let mut it47_ = p::iter(&msgtexts)?;
    'l49_: while let Some(t48_) = it47_.next()? {
        body_part = t48_;
        p::call_method(
            &self_,
            S::write,
            Args::from([p::add(
                &p::add(&p::add(&p::attr(&self_, S::_NL)?, &__k(20))?, &boundary)?,
                &p::attr(&self_, S::_NL)?,
            )?]),
        )?;
        p::call_method(&p::attr(&self_, S::_fp)?, S::write, Args::from([body_part.clone()]))?;
    }
    p::call_method(
        &self_,
        S::write,
        Args::from([p::add(
            &p::add(&p::add(&p::add(&p::attr(&self_, S::_NL)?, &__k(20))?, &boundary)?, &__k(20))?,
            &p::attr(&self_, S::_NL)?,
        )?]),
    )?;
    if !p::attr(&msg, S::epilogue)?.is_none() {
        if p::truthy(&p::attr(&self_, S::_mangle_from_)?)? {
            epilogue = p::call_method(&__g(5)?, S::sub, Args::from([__k(19), p::attr(&msg, S::epilogue)?]))?;
        } else {
            epilogue = p::attr(&msg, S::epilogue)?;
        }
        p::call_method(&self_, S::_write_lines, Args::from([epilogue.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__handle_multipart_43__v(a: &mut [Val]) -> R {
    Generator__handle_multipart_43(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__handle_multipart_43__D: p::FnDef = p::FnDef {
    name: "_handle_multipart",
    qualname: "Generator._handle_multipart",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__handle_multipart_signed_50(mut self_: Val, mut msg: Val) -> R {
    let mut p_ = Val::Unbound;
    p_ = p::attr(&self_, S::policy)?;
    let t51_ = p::call_method(&p_, S::clone, Args::default().with(S::max_line_length, Val::Int(0i64)))?;
    p::set_attr(&self_, S::policy, t51_)?;
    let f53_ = 'fin52_: {
        p::f!('fin52_, p::call_method(&self_, S::_handle_multipart, Args::from([msg.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    let t54_ = p_.clone();
    p::set_attr(&self_, S::policy, t54_)?;
    match f53_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__handle_multipart_signed_50__v(a: &mut [Val]) -> R {
    Generator__handle_multipart_signed_50(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__handle_multipart_signed_50__D: p::FnDef = p::FnDef {
    name: "_handle_multipart_signed",
    qualname: "Generator._handle_multipart_signed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__handle_message_delivery_status_55(mut self_: Val, mut msg: Val) -> R {
    let mut blocks = Val::Unbound;
    let mut part = Val::Unbound;
    let mut s = Val::Unbound;
    let mut g = Val::Unbound;
    let mut text = Val::Unbound;
    let mut lines = Val::Unbound;
    blocks = Val::list(vec![]);
    let mut it56_ = p::iter(&p::call_method(&msg, S::get_payload, Args::default())?)?;
    'l58_: while let Some(t57_) = it56_.next()? {
        part = t57_;
        s = p::call_method(&self_, S::_new_buffer, Args::default())?;
        g = p::call_method(&self_, S::clone, Args::from([s.clone()]))?;
        p::call_method(
            &g,
            S::flatten,
            Args::from([part.clone()]).with(S::unixfrom, Val::Bool(false)).with(S::linesep, p::attr(&self_, S::_NL)?),
        )?;
        text = p::call_method(&s, S::getvalue, Args::default())?;
        lines = p::call_method(&text, S::split, Args::from([p::attr(&self_, S::_encoded_NL)?]))?;
        if (p::truthy(&lines)? && p::eq(&p::at(&lines, (-1i64))?, &p::attr(&self_, S::_encoded_EMPTY)?)?) {
            p::call_method(
                &blocks,
                S::append,
                Args::from([p::call_method(
                    &p::attr(&self_, S::_encoded_NL)?,
                    S::join,
                    Args::from([p::slice(&lines, &Val::None, &Val::Int((-1i64)), &Val::None)?]),
                )?]),
            )?;
        } else {
            p::call_method(&blocks, S::append, Args::from([text.clone()]))?;
        }
    }
    p::call_method(
        &p::attr(&self_, S::_fp)?,
        S::write,
        Args::from([p::call_method(&p::attr(&self_, S::_encoded_NL)?, S::join, Args::from([blocks.clone()]))?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__handle_message_delivery_status_55__v(a: &mut [Val]) -> R {
    Generator__handle_message_delivery_status_55(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__handle_message_delivery_status_55__D: p::FnDef = p::FnDef {
    name: "_handle_message_delivery_status",
    qualname: "Generator._handle_message_delivery_status",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__handle_message_59(mut self_: Val, mut msg: Val) -> R {
    let mut s = Val::Unbound;
    let mut g = Val::Unbound;
    let mut payload = Val::Unbound;
    s = p::call_method(&self_, S::_new_buffer, Args::default())?;
    g = p::call_method(&self_, S::clone, Args::from([s.clone()]))?;
    payload = p::attr(&msg, S::_payload)?;
    if p::is_a(&payload, T::List) {
        p::call_method(
            &g,
            S::flatten,
            Args::from([p::call_method(&msg, S::get_payload, Args::from([Val::Int(0i64)]))?])
                .with(S::unixfrom, Val::Bool(false))
                .with(S::linesep, p::attr(&self_, S::_NL)?),
        )?;
        payload = p::call_method(&s, S::getvalue, Args::default())?;
    } else {
        payload = p::call_method(&self_, S::_encode, Args::from([payload.clone()]))?;
    }
    p::call_method(&p::attr(&self_, S::_fp)?, S::write, Args::from([payload.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__handle_message_59__v(a: &mut [Val]) -> R {
    Generator__handle_message_59(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__handle_message_59__D: p::FnDef = p::FnDef {
    name: "_handle_message",
    qualname: "Generator._handle_message",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn Generator__make_boundary_60(mut cls: Val, mut text: Val) -> R {
    let mut token = Val::Unbound;
    let mut boundary = Val::Unbound;
    let mut b = Val::Unbound;
    let mut counter = Val::Unbound;
    let mut cre = Val::Unbound;
    token = p::call(&__k(21), Args::from([__k(22)]))?;
    boundary = p::add(&p::add(&p::mul(&__k(23), 15i64)?, &p::modulo(&__g(13)?, &token)?)?, &__k(24))?;
    if text.is_none() {
        return Ok(boundary.clone());
    }
    b = boundary.clone();
    counter = Val::Int(0i64);
    'l61_: loop {
        cre = p::call_method(
            &cls,
            S::_compile_re,
            Args::from([p::add(&p::add(&__k(25), &p::re::escape(Args::from([b.clone()]))?)?, &__k(26))?, __k(7)]),
        )?;
        if !p::truthy(&p::call_method(&cre, S::search, Args::from([text.clone()]))?)? {
            break 'l61_;
        }
        b = p::add(&p::add(&boundary, &__k(27))?, &Val::Str(p::str(&counter)?))?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut counter)?;
    }
    return Ok(b.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__make_boundary_60__v(a: &mut [Val]) -> R {
    Generator__make_boundary_60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Generator__make_boundary_60__D: p::FnDef = p::FnDef {
    name: "_make_boundary",
    qualname: "Generator._make_boundary",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::text, p::Kind::Normal)],
};
pub fn Generator__compile_re_62(mut cls: Val, mut s: Val, mut flags: Val) -> R {
    return Ok(p::re::compile(Args::from([s.clone(), flags.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Generator__compile_re_62__v(a: &mut [Val]) -> R {
    Generator__compile_re_62(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Generator__compile_re_62__D: p::FnDef = p::FnDef {
    name: "_compile_re",
    qualname: "Generator._compile_re",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::s, p::Kind::Normal), (S::flags, p::Kind::Normal)],
};
pub fn BytesGenerator_write_63(mut self_: Val, mut s: Val) -> R {
    p::call_method(
        &p::attr(&self_, S::_fp)?,
        S::write,
        Args::from([p::call_method(&s, S::encode, Args::from([__k(29), __k(30)]))?]),
    )?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator_write_63__v(a: &mut [Val]) -> R {
    BytesGenerator_write_63(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BytesGenerator_write_63__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "BytesGenerator.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn BytesGenerator__new_buffer_64(mut self_: Val) -> R {
    return Ok(p::io::BytesIO(Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator__new_buffer_64__v(a: &mut [Val]) -> R {
    BytesGenerator__new_buffer_64(std::mem::take(&mut a[0]))
}
static BytesGenerator__new_buffer_64__D: p::FnDef = p::FnDef {
    name: "_new_buffer",
    qualname: "BytesGenerator._new_buffer",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn BytesGenerator__encode_65(mut self_: Val, mut s: Val) -> R {
    return Ok(p::call_method(&s, S::encode, Args::from([__k(29)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator__encode_65__v(a: &mut [Val]) -> R {
    BytesGenerator__encode_65(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BytesGenerator__encode_65__D: p::FnDef = p::FnDef {
    name: "_encode",
    qualname: "BytesGenerator._encode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn BytesGenerator__write_headers_66(mut self_: Val, mut msg: Val) -> R {
    let mut h = Val::Unbound;
    let mut v = Val::Unbound;
    let mut folded = Val::Unbound;
    let mut linesep = Val::Unbound;
    let mut it67_ = p::iter(&p::call_method(&msg, S::raw_items, Args::default())?)?;
    'l69_: while let Some(t68_) = it67_.next()? {
        let [t70_, t71_] = p::unpack::<2>(&t68_)?;
        h = t70_;
        v = t71_;
        folded = p::call_method(&p::attr(&self_, S::policy)?, S::fold_binary, Args::from([h.clone(), v.clone()]))?;
        if p::truthy(&p::attr(&p::attr(&self_, S::policy)?, S::verify_generated_headers)?)? {
            linesep = p::call_method(&p::attr(&p::attr(&self_, S::policy)?, S::linesep)?, S::encode, Args::default())?;
            if !p::truthy(&p::call_method(&folded, S::endswith, Args::from([linesep.clone()]))?)? {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__HeaderWriteError()?,
                        Args::from([{
                            let mut s72_ = String::new();
                            s72_.push_str("folded header does not end with ");
                            p::piece(&mut s72_, &linesep, 'r', "")?;
                            s72_.push_str(": ");
                            p::piece(&mut s72_, &folded, 'r', "")?;
                            Val::str(s72_)
                        }]),
                    )?);
                    return Err(e);
                }
            }
            if p::truthy(&p::call_method(
                &__g(7)?,
                S::search,
                Args::from([p::call_method(&folded, S::removesuffix, Args::from([linesep.clone()]))?]),
            )?)? {
                {
                    let e = p::raised(p::call(
                        &crate::email::errors::g__HeaderWriteError()?,
                        Args::from([{
                            let mut s73_ = String::new();
                            s73_.push_str("folded header contains newline: ");
                            p::piece(&mut s73_, &folded, 'r', "")?;
                            Val::str(s73_)
                        }]),
                    )?);
                    return Err(e);
                }
            }
        }
        p::call_method(&p::attr(&self_, S::_fp)?, S::write, Args::from([folded.clone()]))?;
    }
    p::call_method(&self_, S::write, Args::from([p::attr(&self_, S::_NL)?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator__write_headers_66__v(a: &mut [Val]) -> R {
    BytesGenerator__write_headers_66(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BytesGenerator__write_headers_66__D: p::FnDef = p::FnDef {
    name: "_write_headers",
    qualname: "BytesGenerator._write_headers",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn BytesGenerator__handle_text_74(mut self_: Val, mut msg: Val) -> R {
    if p::attr(&msg, S::_payload)?.is_none() {
        return Ok(Val::None);
    }
    if (p::truthy(&crate::email::utils::_has_surrogates(p::attr(&msg, S::_payload)?)?)?
        && !p::eq_str(&p::attr(&p::attr(&self_, S::policy)?, S::cte_type)?, "7bit")?)
    {
        if p::truthy(&p::attr(&self_, S::_mangle_from_)?)? {
            let t75_ = p::call_method(&__g(5)?, S::sub, Args::from([__k(19), p::attr(&msg, S::_payload)?]))?;
            p::set_attr(&msg, S::_payload, t75_)?;
        }
        p::call_method(&self_, S::_write_lines, Args::from([p::attr(&msg, S::_payload)?]))?;
    } else {
        p::super_call(&__g(9)?, &self_, S::_handle_text, Args::from([msg.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator__handle_text_74__v(a: &mut [Val]) -> R {
    BytesGenerator__handle_text_74(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static BytesGenerator__handle_text_74__D: p::FnDef = p::FnDef {
    name: "_handle_text",
    qualname: "BytesGenerator._handle_text",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};
pub fn BytesGenerator__compile_re_76(mut cls: Val, mut s: Val, mut flags: Val) -> R {
    return Ok(p::re::compile(Args::from([p::call_method(&s, S::encode, Args::from([__k(29)]))?, flags.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn BytesGenerator__compile_re_76__v(a: &mut [Val]) -> R {
    BytesGenerator__compile_re_76(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static BytesGenerator__compile_re_76__D: p::FnDef = p::FnDef {
    name: "_compile_re",
    qualname: "BytesGenerator._compile_re",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal), (S::s, p::Kind::Normal), (S::flags, p::Kind::Normal)],
};
pub fn DecodedGenerator___init___77(
    mut self_: Val,
    mut outfp: Val,
    mut mangle_from_: Val,
    mut maxheaderlen: Val,
    mut fmt: Val,
    mut policy: Val,
) -> R {
    p::call_method(
        &__g(8)?,
        S::__init__,
        Args::from([self_.clone(), outfp.clone(), mangle_from_.clone(), maxheaderlen.clone()])
            .with(S::policy, policy.clone()),
    )?;
    if fmt.is_none() {
        let t78_ = __g(10)?;
        p::set_attr(&self_, S::_fmt, t78_)?;
    } else {
        let t79_ = fmt.clone();
        p::set_attr(&self_, S::_fmt, t79_)?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DecodedGenerator___init___77__v(a: &mut [Val]) -> R {
    DecodedGenerator___init___77(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static DecodedGenerator___init___77__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "DecodedGenerator.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::outfp, p::Kind::Normal),
        (S::mangle_from_, p::Kind::Normal),
        (S::maxheaderlen, p::Kind::Normal),
        (S::fmt, p::Kind::Normal),
        (S::policy, p::Kind::KeywordOnly),
    ],
};
pub fn DecodedGenerator__dispatch_80(mut self_: Val, mut msg: Val) -> R {
    let mut part = Val::Unbound;
    let mut maintype = Val::Unbound;
    let mut it81_ = p::iter(&p::call_method(&msg, S::walk, Args::default())?)?;
    'l83_: while let Some(t82_) = it81_.next()? {
        part = t82_;
        maintype = p::call_method(&part, S::get_content_maintype, Args::default())?;
        if p::eq_str(&maintype, "text")? {
            p::builtins::print(
                Args::from([p::call_method(&part, S::get_payload, Args::default().with(S::decode, Val::Bool(false)))?])
                    .with(S::file, self_.clone()),
            )?;
        } else {
            if p::eq_str(&maintype, "multipart")? {
            } else {
                p::builtins::print(
                    Args::from([p::modulo(&p::attr(&self_, S::_fmt)?, &{
                        let mut d84_ = p::Dict::with_capacity(6);
                        d84_.insert(__k(32), p::call_method(&part, S::get_content_type, Args::default())?)?;
                        d84_.insert(__k(33), p::call_method(&part, S::get_content_maintype, Args::default())?)?;
                        d84_.insert(__k(34), p::call_method(&part, S::get_content_subtype, Args::default())?)?;
                        d84_.insert(__k(35), p::call_method(&part, S::get_filename, Args::from([__k(36)]))?)?;
                        d84_.insert(__k(37), p::call_method(&part, S::get, Args::from([__k(38), __k(39)]))?)?;
                        d84_.insert(__k(40), p::call_method(&part, S::get, Args::from([__k(13), __k(41)]))?)?;
                        Val::dict(d84_)
                    })?])
                    .with(S::file, self_.clone()),
                )?;
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn DecodedGenerator__dispatch_80__v(a: &mut [Val]) -> R {
    DecodedGenerator__dispatch_80(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static DecodedGenerator__dispatch_80__D: p::FnDef = p::FnDef {
    name: "_dispatch",
    qualname: "DecodedGenerator._dispatch",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal)],
};

//! `email.contentmanager`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.contentmanager";
fn __part0() -> R<()> {
    crate::email::__init()?;
    crate::email::charset::__init()?;
    crate::email::__init()?;
    crate::email::message::__init()?;
    crate::email::__init()?;
    crate::email::errors::__init()?;
    crate::email::__init()?;
    crate::email::quoprimime::__init()?;
    __set(0, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&ContentManager___init___1__D, ContentManager___init___1__v, vec![]));
        ns.set(
            S::add_get_handler,
            p::Func::plain(&ContentManager_add_get_handler_4__D, ContentManager_add_get_handler_4__v, vec![]),
        );
        ns.set(
            S::get_content,
            p::Func::plain(&ContentManager_get_content_6__D, ContentManager_get_content_6__v, vec![]),
        );
        ns.set(
            S::add_set_handler,
            p::Func::plain(&ContentManager_add_set_handler_10__D, ContentManager_add_set_handler_10__v, vec![]),
        );
        ns.set(
            S::set_content,
            p::Func::plain(&ContentManager_set_content_12__D, ContentManager_set_content_12__v, vec![]),
        );
        ns.set(
            S::_find_set_handler,
            p::Func::plain(&ContentManager__find_set_handler_14__D, ContentManager__find_set_handler_14__v, vec![]),
        );
        let made = p::build_class("ContentManager", "ContentManager", __NAME, vec![], ns)?;
        made
    });
    __set(1, p::call(&__g(0)?, Args::default())?);
    p::call_method(&__g(1)?, S::add_get_handler, Args::from([__k(4), get_text_content__f()]))?;
    let mut it18_ = p::iter(&p::call_method(&__k(5), S::split, Args::default())?)?;
    'l20_: while let Some(t19_) = it18_.next()? {
        __set(2, t19_);
        p::call_method(&__g(1)?, S::add_get_handler, Args::from([__g(2)?, get_non_text_content__f()]))?;
    }
    __set(2, Val::Unbound);
    let mut it21_ = p::iter(&p::call_method(&__k(6), S::split, Args::default())?)?;
    'l23_: while let Some(t22_) = it21_.next()? {
        __set(3, t22_);
        p::call_method(
            &__g(1)?,
            S::add_get_handler,
            Args::from([p::add(&__k(7), &__g(3)?)?, get_message_content__f()]),
        )?;
    }
    __set(3, Val::Unbound);
    p::call_method(&__g(1)?, S::add_get_handler, Args::from([__k(8), get_and_fixup_unknown_message_content__f()]))?;
    p::call_method(&__g(1)?, S::add_set_handler, Args::from([__k(26), set_text_content__f()]))?;
    p::call_method(
        &__g(1)?,
        S::add_set_handler,
        Args::from([crate::email::message::g__Message()?, set_message_content__f()]),
    )?;
    let mut it60_ = p::iter(&Val::tuple([__k(34), __k(35), __k(36)]))?;
    'l62_: while let Some(t61_) = it60_.next()? {
        __set(4, t61_);
        p::call_method(&__g(1)?, S::add_set_handler, Args::from([__g(4)?, set_bytes_content__f()]))?;
    }
    __set(4, Val::Unbound);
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
pub fn g__ContentManager() -> R {
    __g(0)
}
pub fn g__raw_data_manager() -> R {
    __g(1)
}
pub fn g__maintype() -> R {
    __g(2)
}
pub fn g__subtype() -> R {
    __g(3)
}
pub fn g__typ() -> R {
    __g(4)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "binascii" => p::codecs::binascii::module(),
        "email" => crate::email::module(),
        "quoprimime" => crate::email::quoprimime::module(),
        "get_text_content" => get_text_content__f(),
        "get_non_text_content" => get_non_text_content__f(),
        "get_message_content" => get_message_content__f(),
        "get_and_fixup_unknown_message_content" => get_and_fixup_unknown_message_content__f(),
        "_prepare_set" => _prepare_set__f(),
        "_finalize_set" => _finalize_set__f(),
        "_encode_base64" => _encode_base64__f(),
        "_encode_text" => _encode_text__f(),
        "set_text_content" => set_text_content__f(),
        "set_message_content" => set_message_content__f(),
        "set_bytes_content" => set_bytes_content__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(16); static __K: p::Globals = p::Globals::new(37); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str(""),
    || Val::str("set_content not valid on multipart"),
    || Val::str("charset"),
    || Val::str("ASCII"),
    || Val::str("text"),
    || Val::str("audio image video application"),
    || Val::str("rfc822 external-body"),
    || Val::str("message/"),
    || Val::str("message"),
    || Val::str("Content-Type"),
    || Val::str("Invalid header: {}"),
    || Val::str("attachment"),
    || Val::str("Content-Disposition"),
    || Val::str("filename"),
    || Val::str("Content-ID"),
    || p::native_attr(&p::codecs::binascii::module(), S::b2a_base64),
    || Val::str("ascii"),
    || Val::bytes(b"\x0a"),
    || Val::str("7bit"),
    || Val::str("8bit"),
    || Val::str("surrogateescape"),
    || Val::str("latin-1"),
    || Val::str("base64"),
    || Val::str("quoted-printable"),
    || Val::str("Unknown content transfer encoding {}"),
    || Val::str("Content-Transfer-Encoding"),
    || p::tval(T::Str),
    || Val::str("message/partial is not supported for Message objects"),
    || Val::tuple([Val::None, Val::str("7bit"), Val::str("8bit"), Val::str("binary")]),
    || Val::str("message/rfc822 parts do not support cte={}"),
    || Val::tuple([Val::None, Val::str("7bit")]),
    || Val::str("message/external-body parts do not support cte={}"),
    || p::native_attr(&p::codecs::binascii::module(), S::b2a_qp),
    || Val::tuple([Val::str("8bit"), Val::str("binary")]),
    || p::tval(T::Bytes),
    || p::tval(T::ByteArray),
    || p::tval(T::MemoryView),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "ContentManager",
    "raw_data_manager",
    "maintype",
    "subtype",
    "typ",
    "get_text_content",
    "get_non_text_content",
    "get_message_content",
    "get_and_fixup_unknown_message_content",
    "_prepare_set",
    "_finalize_set",
    "_encode_base64",
    "_encode_text",
    "set_text_content",
    "set_message_content",
    "set_bytes_content",
];
pub fn ContentManager___init___1(mut self_: Val) -> R {
    let t2_ = Val::dict(Default::default());
    p::set_attr(&self_, S::get_handlers, t2_)?;
    let t3_ = Val::dict(Default::default());
    p::set_attr(&self_, S::set_handlers, t3_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager___init___1__v(a: &mut [Val]) -> R {
    ContentManager___init___1(std::mem::take(&mut a[0]))
}
static ContentManager___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ContentManager.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ContentManager_add_get_handler_4(mut self_: Val, mut key: Val, mut handler: Val) -> R {
    let t5_ = handler.clone();
    p::setitem(&p::attr(&self_, S::get_handlers)?, &key, t5_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager_add_get_handler_4__v(a: &mut [Val]) -> R {
    ContentManager_add_get_handler_4(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ContentManager_add_get_handler_4__D: p::FnDef = p::FnDef {
    name: "add_get_handler",
    qualname: "ContentManager.add_get_handler",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::key, p::Kind::Normal), (S::handler, p::Kind::Normal)],
};
pub fn ContentManager_get_content_6(mut self_: Val, mut msg: Val, mut args: Val, mut kw: Val) -> R {
    let mut content_type = Val::Unbound;
    let mut maintype = Val::Unbound;
    content_type = p::call_method(&msg, S::get_content_type, Args::default())?;
    if p::contains(&p::attr(&self_, S::get_handlers)?, &content_type)? {
        return Ok(p::call(&p::getitem(&p::attr(&self_, S::get_handlers)?, &content_type)?, {
            let mut a7_ = Args::default();
            a7_.push(msg.clone());
            a7_.extend(&args)?;
            a7_.extend_kw(&kw)?;
            a7_
        })?);
    }
    maintype = p::call_method(&msg, S::get_content_maintype, Args::default())?;
    if p::contains(&p::attr(&self_, S::get_handlers)?, &maintype)? {
        return Ok(p::call(&p::getitem(&p::attr(&self_, S::get_handlers)?, &maintype)?, {
            let mut a8_ = Args::default();
            a8_.push(msg.clone());
            a8_.extend(&args)?;
            a8_.extend_kw(&kw)?;
            a8_
        })?);
    }
    if p::contains(&p::attr(&self_, S::get_handlers)?, &__k(0))? {
        return Ok(p::call(&p::getitem(&p::attr(&self_, S::get_handlers)?, &__k(0))?, {
            let mut a9_ = Args::default();
            a9_.push(msg.clone());
            a9_.extend(&args)?;
            a9_.extend_kw(&kw)?;
            a9_
        })?);
    }
    {
        let e = p::raised(p::construct(T::KeyError, Args::from([content_type.clone()]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager_get_content_6__v(a: &mut [Val]) -> R {
    ContentManager_get_content_6(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static ContentManager_get_content_6__D: p::FnDef = p::FnDef {
    name: "get_content",
    qualname: "ContentManager.get_content",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::msg, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn ContentManager_add_set_handler_10(mut self_: Val, mut typekey: Val, mut handler: Val) -> R {
    let t11_ = handler.clone();
    p::setitem(&p::attr(&self_, S::set_handlers)?, &typekey, t11_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager_add_set_handler_10__v(a: &mut [Val]) -> R {
    ContentManager_add_set_handler_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ContentManager_add_set_handler_10__D: p::FnDef = p::FnDef {
    name: "add_set_handler",
    qualname: "ContentManager.add_set_handler",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::typekey, p::Kind::Normal), (S::handler, p::Kind::Normal)],
};
pub fn ContentManager_set_content_12(mut self_: Val, mut msg: Val, mut obj: Val, mut args: Val, mut kw: Val) -> R {
    let mut handler = Val::Unbound;
    if p::eq_str(&p::call_method(&msg, S::get_content_maintype, Args::default())?, "multipart")? {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(1)]))?);
            return Err(e);
        }
    }
    handler = p::call_method(&self_, S::_find_set_handler, Args::from([msg.clone(), obj.clone()]))?;
    p::call_method(&msg, S::clear_content, Args::default())?;
    p::call(&handler, {
        let mut a13_ = Args::default();
        a13_.push(msg.clone());
        a13_.push(obj.clone());
        a13_.extend(&args)?;
        a13_.extend_kw(&kw)?;
        a13_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager_set_content_12__v(a: &mut [Val]) -> R {
    ContentManager_set_content_12(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static ContentManager_set_content_12__D: p::FnDef = p::FnDef {
    name: "set_content",
    qualname: "ContentManager.set_content",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::msg, p::Kind::Normal),
        (S::obj, p::Kind::Normal),
        (S::args, p::Kind::Rest),
        (S::kw, p::Kind::Keywords),
    ],
};
pub fn ContentManager__find_set_handler_14(mut self_: Val, mut msg: Val, mut obj: Val) -> R {
    let mut full_path_for_error = Val::Unbound;
    let mut typ = Val::Unbound;
    let mut qname = Val::Unbound;
    let mut modname = Val::Unbound;
    let mut full_path = Val::Unbound;
    let mut name = Val::Unbound;
    full_path_for_error = Val::None;
    let mut it15_ = p::iter(&p::attr(&Val::Class(p::class_of(&obj)), S::__mro__)?)?;
    'l17_: while let Some(t16_) = it15_.next()? {
        typ = t16_;
        if p::contains(&p::attr(&self_, S::set_handlers)?, &typ)? {
            return Ok(p::getitem(&p::attr(&self_, S::set_handlers)?, &typ)?);
        }
        qname = p::attr(&typ, S::__qualname__)?;
        modname = p::attr_or(&typ, S::__module__, __k(0))?;
        full_path = (if p::truthy(&modname)? {
            p::strs::join(".", &Val::tuple([modname.clone(), qname.clone()]))?
        } else {
            qname.clone()
        });
        if full_path_for_error.is_none() {
            full_path_for_error = full_path.clone();
        }
        if p::contains(&p::attr(&self_, S::set_handlers)?, &full_path)? {
            return Ok(p::getitem(&p::attr(&self_, S::set_handlers)?, &full_path)?);
        }
        if p::contains(&p::attr(&self_, S::set_handlers)?, &qname)? {
            return Ok(p::getitem(&p::attr(&self_, S::set_handlers)?, &qname)?);
        }
        name = p::attr(&typ, S::__name__)?;
        if p::contains(&p::attr(&self_, S::set_handlers)?, &name)? {
            return Ok(p::getitem(&p::attr(&self_, S::set_handlers)?, &name)?);
        }
    }
    if p::contains(&p::attr(&self_, S::set_handlers)?, &Val::None)? {
        return Ok(p::getitem(&p::attr(&self_, S::set_handlers)?, &Val::None)?);
    }
    {
        let e = p::raised(p::construct(T::KeyError, Args::from([full_path_for_error.clone()]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ContentManager__find_set_handler_14__v(a: &mut [Val]) -> R {
    ContentManager__find_set_handler_14(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ContentManager__find_set_handler_14__D: p::FnDef = p::FnDef {
    name: "_find_set_handler",
    qualname: "ContentManager._find_set_handler",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::msg, p::Kind::Normal), (S::obj, p::Kind::Normal)],
};
pub fn get_text_content(mut msg: Val, mut errors: Val) -> R {
    let mut content = Val::Unbound;
    let mut charset = Val::Unbound;
    content = p::call_method(&msg, S::get_payload, Args::default().with(S::decode, Val::Bool(true)))?;
    charset = p::call_method(&msg, S::get_param, Args::from([__k(2), __k(3)]))?;
    return Ok(p::call_method(&content, S::decode, Args::from([charset.clone()]).with(S::errors, errors.clone()))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_text_content__v(a: &mut [Val]) -> R {
    get_text_content(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static get_text_content__D: p::FnDef = p::FnDef {
    name: "get_text_content",
    qualname: "get_text_content",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal), (S::errors, p::Kind::Normal)],
};
pub fn get_text_content__f() -> Val {
    p::cached(&__G, 5, || {
        p::Func::plain(&get_text_content__D, get_text_content__v, vec![Val::Unbound, Val::str("replace")])
    })
}
pub fn get_non_text_content(mut msg: Val) -> R {
    return Ok(p::call_method(&msg, S::get_payload, Args::default().with(S::decode, Val::Bool(true)))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_non_text_content__v(a: &mut [Val]) -> R {
    get_non_text_content(std::mem::take(&mut a[0]))
}
static get_non_text_content__D: p::FnDef = p::FnDef {
    name: "get_non_text_content",
    qualname: "get_non_text_content",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal)],
};
pub fn get_non_text_content__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&get_non_text_content__D, get_non_text_content__v, vec![]))
}
pub fn get_message_content(mut msg: Val) -> R {
    return Ok(p::call_method(&msg, S::get_payload, Args::from([Val::Int(0i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_message_content__v(a: &mut [Val]) -> R {
    get_message_content(std::mem::take(&mut a[0]))
}
static get_message_content__D: p::FnDef = p::FnDef {
    name: "get_message_content",
    qualname: "get_message_content",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal)],
};
pub fn get_message_content__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&get_message_content__D, get_message_content__v, vec![]))
}
pub fn get_and_fixup_unknown_message_content(mut msg: Val) -> R {
    return Ok(p::construct(
        T::Bytes,
        Args::from([p::call_method(&msg, S::get_payload, Args::from([Val::Int(0i64)]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_and_fixup_unknown_message_content__v(a: &mut [Val]) -> R {
    get_and_fixup_unknown_message_content(std::mem::take(&mut a[0]))
}
static get_and_fixup_unknown_message_content__D: p::FnDef = p::FnDef {
    name: "get_and_fixup_unknown_message_content",
    qualname: "get_and_fixup_unknown_message_content",
    module: __NAME,
    params: &[(S::msg, p::Kind::Normal)],
};
pub fn get_and_fixup_unknown_message_content__f() -> Val {
    p::cached(&__G, 8, || {
        p::Func::plain(&get_and_fixup_unknown_message_content__D, get_and_fixup_unknown_message_content__v, vec![])
    })
}
pub fn _prepare_set(mut msg: Val, mut maintype: Val, mut subtype: Val, mut headers: Val) -> R {
    let mut mp = Val::Unbound;
    let mut header = Val::Unbound;
    let mut exc = Val::Unbound;
    let t24_ = p::strs::join("/", &Val::tuple([maintype.clone(), subtype.clone()]))?;
    p::setitem(&msg, &__k(9), t24_)?;
    if p::truthy(&headers)? {
        if !p::has_attr(&p::at(&headers, 0i64)?, S::name)? {
            mp = p::attr(&msg, S::policy)?;
            headers = {
                let mut v25_: Vec<Val> = vec![];
                let mut it26_ = p::iter(&headers)?;
                while let Some(t27_) = it26_.next()? {
                    let mut header = Val::Unbound;
                    header = t27_;
                    v25_.push(p::call_method(&mp, S::header_factory, {
                        let mut a28_ = Args::default();
                        a28_.extend(&p::call_method(
                            &mp,
                            S::header_source_parse,
                            Args::from([Val::list(vec![header.clone()])]),
                        )?)?;
                        a28_
                    })?);
                }
                Val::list(v25_)
            };
        }
        let r30_: R<()> = 'try29_: {
            let mut it32_ = p::t!('try29_, p::iter(&headers));
            'l34_: while let Some(t33_) = p::t!('try29_, it32_.next()) {
                header = t33_;
                if p::t!('try29_, p::truthy(&p::t!('try29_, p::attr(&header, S::defects)))) {
                    {
                        let e = p::raised(p::t!('try29_, p::at(&p::t!('try29_, p::attr(&header, S::defects)), 0i64)));
                        break 'try29_ Err(e);
                    }
                }
                let t35_ = header.clone();
                p::t!('try29_, p::setitem(&msg, &p::t!('try29_, p::attr(&header, S::name)), t35_));
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r30_ {
            Ok(()) => {}
            Err(e31_) => {
                if e31_.matches(&crate::email::errors::g__HeaderDefect()?)? {
                    exc = e31_.val();
                    {
                        let e = p::raised_from(
                            p::construct(
                                T::ValueError,
                                Args::from([p::call_method(
                                    &__k(10),
                                    S::format,
                                    Args::from([p::call_method(
                                        &(*p::bound(&header, "header")?),
                                        S::fold,
                                        Args::default().with(S::policy, p::attr(&msg, S::policy)?),
                                    )?]),
                                )?]),
                            )?,
                            exc.clone(),
                        )
                        .during(&e31_);
                        return Err(e);
                    }
                } else {
                    return Err(e31_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _prepare_set__v(a: &mut [Val]) -> R {
    _prepare_set(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _prepare_set__D: p::FnDef = p::FnDef {
    name: "_prepare_set",
    qualname: "_prepare_set",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::maintype, p::Kind::Normal),
        (S::subtype, p::Kind::Normal),
        (S::headers, p::Kind::Normal),
    ],
};
pub fn _prepare_set__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&_prepare_set__D, _prepare_set__v, vec![]))
}
pub fn _finalize_set(mut msg: Val, mut disposition: Val, mut filename: Val, mut cid: Val, mut params: Val) -> R {
    let mut key = Val::Unbound;
    let mut value = Val::Unbound;
    if (disposition.is_none() && !filename.is_none()) {
        disposition = __k(11);
    }
    if !disposition.is_none() {
        let t36_ = disposition.clone();
        p::setitem(&msg, &__k(12), t36_)?;
    }
    if !filename.is_none() {
        p::call_method(
            &msg,
            S::set_param,
            Args::from([__k(13), filename.clone()]).with(S::header, __k(12)).with(S::replace, Val::Bool(true)),
        )?;
    }
    if !cid.is_none() {
        let t37_ = cid.clone();
        p::setitem(&msg, &__k(14), t37_)?;
    }
    if !params.is_none() {
        let mut it38_ = p::iter(&p::call_method(&params, S::items, Args::default())?)?;
        'l40_: while let Some(t39_) = it38_.next()? {
            let [t41_, t42_] = p::unpack::<2>(&t39_)?;
            key = t41_;
            value = t42_;
            p::call_method(&msg, S::set_param, Args::from([key.clone(), value.clone()]))?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _finalize_set__v(a: &mut [Val]) -> R {
    _finalize_set(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _finalize_set__D: p::FnDef = p::FnDef {
    name: "_finalize_set",
    qualname: "_finalize_set",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::disposition, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::cid, p::Kind::Normal),
        (S::params, p::Kind::Normal),
    ],
};
pub fn _finalize_set__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&_finalize_set__D, _finalize_set__v, vec![]))
}
pub fn _encode_base64(mut data: Val, mut max_line_length: Val) -> R {
    let mut encoded_lines = Val::Unbound;
    let mut unencoded_bytes_per_line = Val::Unbound;
    let mut i = Val::Unbound;
    let mut thisline = Val::Unbound;
    encoded_lines = Val::list(vec![]);
    unencoded_bytes_per_line = p::mul(&p::floordiv(&max_line_length, 4i64)?, 3i64)?;
    let mut it43_ = p::range_iter(&[Val::Int(0i64), Val::Int(p::len(&data)?), unencoded_bytes_per_line.clone()])?;
    'l45_: while let Some(t44_) = it43_.next()? {
        i = t44_;
        thisline = p::slice(&data, &i, &p::add(&i, &unencoded_bytes_per_line)?, &Val::None)?;
        p::call_method(
            &encoded_lines,
            S::append,
            Args::from([p::call_method(
                &p::call(&__k(15), Args::from([thisline.clone()]))?,
                S::decode,
                Args::from([__k(16)]),
            )?]),
        )?;
    }
    return Ok(p::strs::join("", &encoded_lines)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _encode_base64__v(a: &mut [Val]) -> R {
    _encode_base64(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _encode_base64__D: p::FnDef = p::FnDef {
    name: "_encode_base64",
    qualname: "_encode_base64",
    module: __NAME,
    params: &[(S::data, p::Kind::Normal), (S::max_line_length, p::Kind::Normal)],
};
pub fn _encode_base64__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&_encode_base64__D, _encode_base64__v, vec![]))
}
static _encode_text_embedded_body_46__D: p::FnDef = p::FnDef {
    name: "embedded_body",
    qualname: "_encode_text.<locals>.embedded_body",
    module: __NAME,
    params: &[(S::lines, p::Kind::Normal)],
};
pub fn _encode_text_normal_body_47(mut lines: Val) -> R {
    return Ok(p::add(&p::call_method(&__k(17), S::join, Args::from([lines.clone()]))?, &__k(17))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _encode_text_normal_body_47__v(a: &mut [Val]) -> R {
    _encode_text_normal_body_47(std::mem::take(&mut a[0]))
}
static _encode_text_normal_body_47__D: p::FnDef = p::FnDef {
    name: "normal_body",
    qualname: "_encode_text.<locals>.normal_body",
    module: __NAME,
    params: &[(S::lines, p::Kind::Normal)],
};
pub fn _encode_text(mut string: Val, mut charset: Val, mut cte: Val, mut policy: Val) -> R {
    let mut lines = Val::Unbound;
    let mut linesep = Val::Unbound;
    let mut embedded_body = Val::Unbound;
    let mut normal_body = Val::Unbound;
    let mut sniff = Val::Unbound;
    let mut sniff_qp = Val::Unbound;
    let mut sniff_base64 = Val::Unbound;
    let mut data = Val::Unbound;
    lines = p::call_method(
        &p::call_method(&string, S::encode, Args::from([charset.clone()]))?,
        S::splitlines,
        Args::default(),
    )?;
    linesep = p::call_method(&p::attr(&policy, S::linesep)?, S::encode, Args::from([__k(16)]))?;
    embedded_body = {
        let linesep = linesep.clone();
        p::Func::closure(
            &_encode_text_embedded_body_46__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut linesep = linesep.clone();
                let mut lines = std::mem::take(&mut a__[0]);
                return Ok(p::add(&p::call_method(&linesep, S::join, Args::from([lines.clone()]))?, &linesep)?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    normal_body = p::Func::plain(&_encode_text_normal_body_47__D, _encode_text_normal_body_47__v, vec![]);
    if cte.is_none() {
        if p::le(
            &p::builtins::max(
                Args::from([Val::list({
                    let mut v48_: Vec<Val> = vec![];
                    let mut it49_ = p::iter(&lines)?;
                    while let Some(t50_) = it49_.next()? {
                        let mut x = Val::Unbound;
                        x = t50_;
                        v48_.push(Val::Int(p::len(&x)?));
                    }
                    v48_
                })])
                .with(S::default, Val::Int(0i64)),
            )?,
            &p::attr(&policy, S::max_line_length)?,
        )? {
            let r52_: R<()> = 'try51_: {
                return Ok(Val::tuple([
                    __k(18),
                    p::t!('try51_, p::call_method(&p::t!('try51_, p::call(&normal_body, Args::from([lines.clone()]))), S::decode, Args::from([__k(16)]))),
                ]));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r52_ {
                Ok(()) => {}
                Err(e53_) => {
                    if e53_.is(T::UnicodeDecodeError) {
                    } else {
                        return Err(e53_);
                    }
                }
            }
            if p::eq_str(&p::attr(&policy, S::cte_type)?, "8bit")? {
                return Ok(Val::tuple([
                    __k(19),
                    p::call_method(
                        &p::call(&normal_body, Args::from([lines.clone()]))?,
                        S::decode,
                        Args::from([__k(16), __k(20)]),
                    )?,
                ]));
            }
        }
        sniff = p::call(&embedded_body, Args::from([p::slice(&lines, &Val::None, &Val::Int(10i64), &Val::None)?]))?;
        sniff_qp = crate::email::quoprimime::body_encode(
            p::call_method(&sniff, S::decode, Args::from([__k(21)]))?,
            p::attr(&policy, S::max_line_length)?,
            crate::email::quoprimime::__default("body_encode.eol")?,
        )?;
        sniff_base64 = p::call(&__k(15), Args::from([sniff.clone()]))?;
        if p::gt(p::len(&sniff_qp)?, p::len(&sniff_base64)?)? {
            cte = __k(22);
        } else {
            cte = __k(23);
            if p::le(p::len(&lines)?, 10i64)? {
                return Ok(Val::tuple([cte.clone(), sniff_qp.clone()]));
            }
        }
    }
    if p::eq_str(&cte, "7bit")? {
        data = p::call_method(&p::call(&normal_body, Args::from([lines.clone()]))?, S::decode, Args::from([__k(16)]))?;
    } else {
        if p::eq_str(&cte, "8bit")? {
            data = p::call_method(
                &p::call(&normal_body, Args::from([lines.clone()]))?,
                S::decode,
                Args::from([__k(16), __k(20)]),
            )?;
        } else {
            if p::eq_str(&cte, "quoted-printable")? {
                data = crate::email::quoprimime::body_encode(
                    p::call_method(
                        &p::call(&normal_body, Args::from([lines.clone()]))?,
                        S::decode,
                        Args::from([__k(21)]),
                    )?,
                    p::attr(&policy, S::max_line_length)?,
                    crate::email::quoprimime::__default("body_encode.eol")?,
                )?;
            } else {
                if p::eq_str(&cte, "base64")? {
                    data = _encode_base64(
                        p::call(&embedded_body, Args::from([lines.clone()]))?,
                        p::attr(&policy, S::max_line_length)?,
                    )?;
                } else {
                    {
                        let e = p::raised(p::construct(
                            T::ValueError,
                            Args::from([p::call_method(&__k(24), S::format, Args::from([cte.clone()]))?]),
                        )?);
                        return Err(e);
                    }
                }
            }
        }
    }
    return Ok(Val::tuple([cte.clone(), data.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _encode_text__v(a: &mut [Val]) -> R {
    _encode_text(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _encode_text__D: p::FnDef = p::FnDef {
    name: "_encode_text",
    qualname: "_encode_text",
    module: __NAME,
    params: &[
        (S::string, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::cte, p::Kind::Normal),
        (S::policy, p::Kind::Normal),
    ],
};
pub fn _encode_text__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&_encode_text__D, _encode_text__v, vec![]))
}
pub fn set_text_content(
    mut msg: Val,
    mut string: Val,
    mut subtype: Val,
    mut charset: Val,
    mut cte: Val,
    mut disposition: Val,
    mut filename: Val,
    mut cid: Val,
    mut params: Val,
    mut headers: Val,
) -> R {
    let mut payload = Val::Unbound;
    _prepare_set(msg.clone(), __k(4), subtype.clone(), headers.clone())?;
    let t54_ = _encode_text(string.clone(), charset.clone(), cte.clone(), p::attr(&msg, S::policy)?)?;
    let [t55_, t56_] = p::unpack::<2>(&t54_)?;
    cte = t55_;
    payload = t56_;
    p::call_method(&msg, S::set_payload, Args::from([payload.clone()]))?;
    p::call_method(
        &msg,
        S::set_param,
        Args::from([
            __k(2),
            p::call_method(
                &crate::email::charset::g__ALIASES()?,
                S::get,
                Args::from([charset.clone(), charset.clone()]),
            )?,
        ])
        .with(S::replace, Val::Bool(true)),
    )?;
    let t57_ = cte.clone();
    p::setitem(&msg, &__k(25), t57_)?;
    _finalize_set(msg.clone(), disposition.clone(), filename.clone(), cid.clone(), params.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn set_text_content__v(a: &mut [Val]) -> R {
    set_text_content(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
        std::mem::take(&mut a[9]),
    )
}
static set_text_content__D: p::FnDef = p::FnDef {
    name: "set_text_content",
    qualname: "set_text_content",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::string, p::Kind::Normal),
        (S::subtype, p::Kind::Normal),
        (S::charset, p::Kind::Normal),
        (S::cte, p::Kind::Normal),
        (S::disposition, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::cid, p::Kind::Normal),
        (S::params, p::Kind::Normal),
        (S::headers, p::Kind::Normal),
    ],
};
pub fn set_text_content__f() -> Val {
    p::cached(&__G, 13, || {
        p::Func::plain(
            &set_text_content__D,
            set_text_content__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::str("plain"),
                Val::str("utf-8"),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}
pub fn set_message_content(
    mut msg: Val,
    mut message: Val,
    mut subtype: Val,
    mut cte: Val,
    mut disposition: Val,
    mut filename: Val,
    mut cid: Val,
    mut params: Val,
    mut headers: Val,
) -> R {
    if p::eq_str(&subtype, "partial")? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(27)]))?);
            return Err(e);
        }
    }
    if p::eq_str(&subtype, "rfc822")? {
        if !p::contains(&__k(28), &cte)? {
            {
                let e = p::raised(p::construct(
                    T::ValueError,
                    Args::from([p::call_method(&__k(29), S::format, Args::from([cte.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        cte = (if cte.is_none() { __k(19) } else { cte.clone() });
    } else {
        if p::eq_str(&subtype, "external-body")? {
            if !p::contains(&__k(30), &cte)? {
                {
                    let e = p::raised(p::construct(
                        T::ValueError,
                        Args::from([p::call_method(&__k(31), S::format, Args::from([cte.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
            cte = __k(18);
        } else {
            if cte.is_none() {
                cte = __k(18);
            }
        }
    }
    _prepare_set(msg.clone(), __k(8), subtype.clone(), headers.clone())?;
    p::call_method(&msg, S::set_payload, Args::from([Val::list(vec![message.clone()])]))?;
    let t58_ = cte.clone();
    p::setitem(&msg, &__k(25), t58_)?;
    _finalize_set(msg.clone(), disposition.clone(), filename.clone(), cid.clone(), params.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn set_message_content__v(a: &mut [Val]) -> R {
    set_message_content(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
    )
}
static set_message_content__D: p::FnDef = p::FnDef {
    name: "set_message_content",
    qualname: "set_message_content",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::message, p::Kind::Normal),
        (S::subtype, p::Kind::Normal),
        (S::cte, p::Kind::Normal),
        (S::disposition, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::cid, p::Kind::Normal),
        (S::params, p::Kind::Normal),
        (S::headers, p::Kind::Normal),
    ],
};
pub fn set_message_content__f() -> Val {
    p::cached(&__G, 14, || {
        p::Func::plain(
            &set_message_content__D,
            set_message_content__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::str("rfc822"),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}
pub fn set_bytes_content(
    mut msg: Val,
    mut data: Val,
    mut maintype: Val,
    mut subtype: Val,
    mut cte: Val,
    mut disposition: Val,
    mut filename: Val,
    mut cid: Val,
    mut params: Val,
    mut headers: Val,
) -> R {
    _prepare_set(msg.clone(), maintype.clone(), subtype.clone(), headers.clone())?;
    if p::eq_str(&cte, "base64")? {
        data = _encode_base64(data.clone(), p::attr(&p::attr(&msg, S::policy)?, S::max_line_length)?)?;
    } else {
        if p::eq_str(&cte, "quoted-printable")? {
            data = p::call(
                &__k(32),
                Args::from([data.clone()])
                    .with(S::istext, Val::Bool(false))
                    .with(S::header, Val::Bool(false))
                    .with(S::quotetabs, Val::Bool(true)),
            )?;
            data = p::call_method(&data, S::decode, Args::from([__k(16)]))?;
        } else {
            if p::eq_str(&cte, "7bit")? {
                data = p::call_method(&data, S::decode, Args::from([__k(16)]))?;
            } else {
                if p::contains(&__k(33), &cte)? {
                    data = p::call_method(&data, S::decode, Args::from([__k(16), __k(20)]))?;
                }
            }
        }
    }
    p::call_method(&msg, S::set_payload, Args::from([data.clone()]))?;
    let t59_ = cte.clone();
    p::setitem(&msg, &__k(25), t59_)?;
    _finalize_set(msg.clone(), disposition.clone(), filename.clone(), cid.clone(), params.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn set_bytes_content__v(a: &mut [Val]) -> R {
    set_bytes_content(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
        std::mem::take(&mut a[9]),
    )
}
static set_bytes_content__D: p::FnDef = p::FnDef {
    name: "set_bytes_content",
    qualname: "set_bytes_content",
    module: __NAME,
    params: &[
        (S::msg, p::Kind::Normal),
        (S::data, p::Kind::Normal),
        (S::maintype, p::Kind::Normal),
        (S::subtype, p::Kind::Normal),
        (S::cte, p::Kind::Normal),
        (S::disposition, p::Kind::Normal),
        (S::filename, p::Kind::Normal),
        (S::cid, p::Kind::Normal),
        (S::params, p::Kind::Normal),
        (S::headers, p::Kind::Normal),
    ],
};
pub fn set_bytes_content__f() -> Val {
    p::cached(&__G, 15, || {
        p::Func::plain(
            &set_bytes_content__D,
            set_bytes_content__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::str("base64"),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}

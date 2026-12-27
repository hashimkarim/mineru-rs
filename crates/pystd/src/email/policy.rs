//! `email.policy`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email.policy";
fn __part0() -> R<()> {
    crate::email::__init()?;
    crate::email::_policybase::__init()?;
    __set(0, crate::email::_policybase::g__Policy()?);
    __set(1, crate::email::_policybase::g__Compat32()?);
    __set(2, crate::email::_policybase::g__compat32()?);
    crate::email::__init()?;
    crate::email::utils::__init()?;
    crate::email::__init()?;
    crate::email::headerregistry::__init()?;
    __set(3, crate::email::headerregistry::g__HeaderRegistry()?);
    crate::email::__init()?;
    crate::email::contentmanager::__init()?;
    __set(4, crate::email::contentmanager::g__raw_data_manager()?);
    crate::email::__init()?;
    crate::email::message::__init()?;
    __set(5, crate::email::message::g__EmailMessage()?);
    __set(6, Val::list(vec![__k(0), __k(1), __k(2), __k(3), __k(4), __k(5), __k(6), __k(7)]));
    __set(7, p::re::compile(Args::from([__k(8)]))?);
    __set(8, {
        let mut ns = p::Namespace::default();
        ns.set(S::message_factory, crate::email::message::g__EmailMessage()?);
        ns.set(S::utf8, Val::Bool(false));
        ns.set(S::refold_source, __k(9));
        ns.set(S::header_factory, p::call(&crate::email::headerregistry::g__HeaderRegistry()?, Args::default())?);
        ns.set(S::content_manager, crate::email::contentmanager::g__raw_data_manager()?);
        ns.set(S::__init__, p::Func::plain(&EmailPolicy___init___1__D, EmailPolicy___init___1__v, vec![]));
        ns.set(
            S::header_max_count,
            p::Func::plain(&EmailPolicy_header_max_count_3__D, EmailPolicy_header_max_count_3__v, vec![]),
        );
        ns.set(
            S::header_source_parse,
            p::Func::plain(&EmailPolicy_header_source_parse_4__D, EmailPolicy_header_source_parse_4__v, vec![]),
        );
        ns.set(
            S::header_store_parse,
            p::Func::plain(&EmailPolicy_header_store_parse_9__D, EmailPolicy_header_store_parse_9__v, vec![]),
        );
        ns.set(
            S::header_fetch_parse,
            p::Func::plain(&EmailPolicy_header_fetch_parse_10__D, EmailPolicy_header_fetch_parse_10__v, vec![]),
        );
        ns.set(S::fold, p::Func::plain(&EmailPolicy_fold_11__D, EmailPolicy_fold_11__v, vec![]));
        ns.set(S::fold_binary, p::Func::plain(&EmailPolicy_fold_binary_12__D, EmailPolicy_fold_binary_12__v, vec![]));
        ns.set(
            S::_fold,
            p::Func::plain(
                &EmailPolicy__fold_13__D,
                EmailPolicy__fold_13__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
            ),
        );
        let made =
            p::build_class("EmailPolicy", "EmailPolicy", __NAME, vec![crate::email::_policybase::g__Policy()?], ns)?;
        made
    });
    __set(8, p::call1(&crate::email::_policybase::_extend_docstrings__f(), __g(8)?)?);
    __set(9, p::call(&__g(8)?, Args::default())?);
    p::del_attr(&__g(9)?, S::header_factory)?;
    __set(10, p::call_method(&__g(9)?, S::clone, Args::default().with(S::raise_on_defect, Val::Bool(true)))?);
    __set(11, p::call_method(&__g(9)?, S::clone, Args::default().with(S::linesep, __k(14)))?);
    __set(
        12,
        p::call_method(
            &__g(9)?,
            S::clone,
            Args::default().with(S::linesep, __k(14)).with(S::max_line_length, Val::None),
        )?,
    );
    __set(13, p::call_method(&__g(11)?, S::clone, Args::default().with(S::utf8, Val::Bool(true)))?);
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
pub fn g__Policy() -> R {
    __g(0)
}
pub fn g__Compat32() -> R {
    __g(1)
}
pub fn g__compat32() -> R {
    __g(2)
}
pub fn g__HeaderRegistry() -> R {
    __g(3)
}
pub fn g__raw_data_manager() -> R {
    __g(4)
}
pub fn g__EmailMessage() -> R {
    __g(5)
}
pub fn g____all__() -> R {
    __g(6)
}
pub fn g__linesep_splitter() -> R {
    __g(7)
}
pub fn g__EmailPolicy() -> R {
    __g(8)
}
pub fn g__default() -> R {
    __g(9)
}
pub fn g__strict() -> R {
    __g(10)
}
pub fn g__SMTP() -> R {
    __g(11)
}
pub fn g__HTTP() -> R {
    __g(12)
}
pub fn g__SMTPUTF8() -> R {
    __g(13)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "sys" => p::os::sys::module(),
        "_extend_docstrings" => crate::email::_policybase::_extend_docstrings__f(),
        "_has_surrogates" => crate::email::utils::_has_surrogates__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(14); static __K: p::Globals = p::Globals::new(23); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Compat32"),
    || Val::str("compat32"),
    || Val::str("Policy"),
    || Val::str("EmailPolicy"),
    || Val::str("default"),
    || Val::str("strict"),
    || Val::str("SMTP"),
    || Val::str("HTTP"),
    || Val::str("\\n|\\r\\n?"),
    || Val::str("long"),
    || Val::str("header_factory"),
    || p::tval(T::Object),
    || Val::str(":"),
    || Val::str(" \t\r\n"),
    || Val::str("\r\n"),
    || Val::str("Header values may not contain linefeed or carriage return characters"),
    || Val::str("7bit"),
    || Val::str("utf8"),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || p::native_attr(&p::os::sys::module(), S::maxsize),
    || Val::str("all"),
    || Val::str(": "),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "Policy",
    "Compat32",
    "compat32",
    "HeaderRegistry",
    "raw_data_manager",
    "EmailMessage",
    "__all__",
    "linesep_splitter",
    "EmailPolicy",
    "default",
    "strict",
    "SMTP",
    "HTTP",
    "SMTPUTF8",
];
pub fn EmailPolicy___init___1(mut self_: Val, mut kw: Val) -> R {
    if !p::contains(&kw, &__k(10))? {
        p::call_method(
            &__k(11),
            S::__setattr__,
            Args::from([
                self_.clone(),
                __k(10),
                p::call(&crate::email::headerregistry::g__HeaderRegistry()?, Args::default())?,
            ]),
        )?;
    }
    p::super_call(&__g(8)?, &self_, S::__init__, {
        let mut a2_ = Args::default();
        a2_.extend_kw(&kw)?;
        a2_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy___init___1__v(a: &mut [Val]) -> R {
    EmailPolicy___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static EmailPolicy___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "EmailPolicy.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::kw, p::Kind::Keywords)],
};
pub fn EmailPolicy_header_max_count_3(mut self_: Val, mut name: Val) -> R {
    return Ok(p::attr(&p::getitem(&p::attr(&self_, S::header_factory)?, &name)?, S::max_count)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_header_max_count_3__v(a: &mut [Val]) -> R {
    EmailPolicy_header_max_count_3(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static EmailPolicy_header_max_count_3__D: p::FnDef = p::FnDef {
    name: "header_max_count",
    qualname: "EmailPolicy.header_max_count",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn EmailPolicy_header_source_parse_4(mut self_: Val, mut sourcelines: Val) -> R {
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let t5_ = p::call_method(&p::at(&sourcelines, 0i64)?, S::split, Args::from([__k(12), Val::Int(1i64)]))?;
    let [t6_, t7_] = p::unpack::<2>(&t5_)?;
    name = t6_;
    value = t7_;
    value = p::call_method(
        &p::strs::join(
            "",
            &Val::tuple({
                let mut v8_: Vec<Val> = vec![];
                v8_.push(value.clone());
                p::extend_vec(&mut v8_, &p::slice(&sourcelines, &Val::Int(1i64), &Val::None, &Val::None)?)?;
                v8_
            }),
        )?,
        S::lstrip,
        Args::from([__k(13)]),
    )?;
    return Ok(Val::tuple([name.clone(), p::call_method(&value, S::rstrip, Args::from([__k(14)]))?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_header_source_parse_4__v(a: &mut [Val]) -> R {
    EmailPolicy_header_source_parse_4(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static EmailPolicy_header_source_parse_4__D: p::FnDef = p::FnDef {
    name: "header_source_parse",
    qualname: "EmailPolicy.header_source_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sourcelines, p::Kind::Normal)],
};
pub fn EmailPolicy_header_store_parse_9(mut self_: Val, mut name: Val, mut value: Val) -> R {
    if (p::has_attr(&value, S::name)?
        && p::eq(
            &p::call_method(&p::attr(&value, S::name)?, S::lower, Args::default())?,
            &p::call_method(&name, S::lower, Args::default())?,
        )?)
    {
        return Ok(Val::tuple([name.clone(), value.clone()]));
    }
    if (p::is_a(&value, T::Str) && p::gt(p::len(&p::call_method(&value, S::splitlines, Args::default())?)?, 1i64)?) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(15)]))?);
            return Err(e);
        }
    }
    return Ok(Val::tuple([
        name.clone(),
        p::call_method(&self_, S::header_factory, Args::from([name.clone(), value.clone()]))?,
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_header_store_parse_9__v(a: &mut [Val]) -> R {
    EmailPolicy_header_store_parse_9(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static EmailPolicy_header_store_parse_9__D: p::FnDef = p::FnDef {
    name: "header_store_parse",
    qualname: "EmailPolicy.header_store_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn EmailPolicy_header_fetch_parse_10(mut self_: Val, mut name: Val, mut value: Val) -> R {
    if p::has_attr(&value, S::name)? {
        return Ok(value.clone());
    }
    value = p::strs::join("", &p::call_method(&__g(7)?, S::split, Args::from([value.clone()]))?)?;
    return Ok(p::call_method(&self_, S::header_factory, Args::from([name.clone(), value.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_header_fetch_parse_10__v(a: &mut [Val]) -> R {
    EmailPolicy_header_fetch_parse_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static EmailPolicy_header_fetch_parse_10__D: p::FnDef = p::FnDef {
    name: "header_fetch_parse",
    qualname: "EmailPolicy.header_fetch_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn EmailPolicy_fold_11(mut self_: Val, mut name: Val, mut value: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_fold,
        Args::from([name.clone(), value.clone()]).with(S::refold_binary, Val::Bool(true)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_fold_11__v(a: &mut [Val]) -> R {
    EmailPolicy_fold_11(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static EmailPolicy_fold_11__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "EmailPolicy.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn EmailPolicy_fold_binary_12(mut self_: Val, mut name: Val, mut value: Val) -> R {
    let mut folded = Val::Unbound;
    let mut charset = Val::Unbound;
    folded = p::call_method(
        &self_,
        S::_fold,
        Args::from([name.clone(), value.clone()])
            .with(S::refold_binary, p::eq_v(&p::attr(&self_, S::cte_type)?, &__k(16))?),
    )?;
    charset = (if p::truthy(&p::attr(&self_, S::utf8)?)? { __k(17) } else { __k(18) });
    return Ok(p::call_method(&folded, S::encode, Args::from([charset.clone(), __k(19)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy_fold_binary_12__v(a: &mut [Val]) -> R {
    EmailPolicy_fold_binary_12(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static EmailPolicy_fold_binary_12__D: p::FnDef = p::FnDef {
    name: "fold_binary",
    qualname: "EmailPolicy.fold_binary",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn EmailPolicy__fold_13(mut self_: Val, mut name: Val, mut value: Val, mut refold_binary: Val) -> R {
    let mut maxlen = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut refold = Val::Unbound;
    if p::has_attr(&value, S::name)? {
        return Ok(p::call_method(&value, S::fold, Args::default().with(S::policy, self_.clone()))?);
    }
    maxlen = (if p::truthy(&p::attr(&self_, S::max_line_length)?)? {
        p::attr(&self_, S::max_line_length)?
    } else {
        __k(20)
    });
    lines = p::call_method(&__g(7)?, S::split, Args::from([value.clone()]))?;
    refold = {
        let t21_ = p::eq_v(&p::attr(&self_, S::refold_source)?, &__k(21))?;
        if !p::truthy(&t21_)? {
            {
                let t20_ = p::eq_v(&p::attr(&self_, S::refold_source)?, &__k(9))?;
                if p::truthy(&t20_)? {
                    {
                        let t19_ = {
                            let t14_ = lines.clone();
                            if p::truthy(&t14_)? {
                                p::gt_v(
                                    &p::add(&p::add(p::len(&p::at(&lines, 0i64)?)?, p::len(&name)?)?, 2i64)?,
                                    &maxlen,
                                )?
                            } else {
                                t14_
                            }
                        };
                        if !p::truthy(&t19_)? {
                            Val::Bool('any16_: {
                                let mut it17_ = p::iter(&p::slice(&lines, &Val::Int(1i64), &Val::None, &Val::None)?)?;
                                while let Some(t18_) = it17_.next()? {
                                    let mut x = Val::Unbound;
                                    x = t18_;
                                    if p::gt(p::len(&x)?, &maxlen)? {
                                        break 'any16_ true;
                                    }
                                }
                                false
                            })
                        } else {
                            t19_
                        }
                    }
                } else {
                    t20_
                }
            }
        } else {
            t21_
        }
    };
    if !p::truthy(&refold)? {
        if !p::truthy(&p::attr(&self_, S::utf8)?)? {
            refold = Val::Bool(!p::truthy(&p::call_method(&value, S::isascii, Args::default())?)?);
        } else {
            if p::truthy(&refold_binary)? {
                refold = crate::email::utils::_has_surrogates(value.clone())?;
            }
        }
    }
    if p::truthy(&refold)? {
        return Ok(p::call_method(
            &p::call_method(&self_, S::header_factory, Args::from([name.clone(), p::strs::join("", &lines)?]))?,
            S::fold,
            Args::default().with(S::policy, self_.clone()),
        )?);
    }
    return Ok(p::add(
        &p::add(
            &p::add(&name, &__k(22))?,
            &p::call_method(&p::attr(&self_, S::linesep)?, S::join, Args::from([lines.clone()]))?,
        )?,
        &p::attr(&self_, S::linesep)?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn EmailPolicy__fold_13__v(a: &mut [Val]) -> R {
    EmailPolicy__fold_13(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static EmailPolicy__fold_13__D: p::FnDef = p::FnDef {
    name: "_fold",
    qualname: "EmailPolicy._fold",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::refold_binary, p::Kind::Normal),
    ],
};

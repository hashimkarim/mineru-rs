//! `email._policybase`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "email._policybase";
fn __part0() -> R<()> {
    crate::email::__init()?;
    crate::email::header::__init()?;
    crate::email::__init()?;
    crate::email::charset::__init()?;
    crate::email::__init()?;
    crate::email::utils::__init()?;
    __set(0, Val::list(vec![__k(0), __k(1), __k(2)]));
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&_PolicyBase___init___1__D, _PolicyBase___init___1__v, vec![]));
        ns.set(S::__repr__, p::Func::plain(&_PolicyBase___repr___7__D, _PolicyBase___repr___7__v, vec![]));
        ns.set(S::clone, p::Func::plain(&_PolicyBase_clone_13__D, _PolicyBase_clone_13__v, vec![]));
        ns.set(S::__setattr__, p::Func::plain(&_PolicyBase___setattr___24__D, _PolicyBase___setattr___24__v, vec![]));
        ns.set(S::__add__, p::Func::plain(&_PolicyBase___add___25__D, _PolicyBase___add___25__v, vec![]));
        let made = p::build_class("_PolicyBase", "_PolicyBase", __NAME, vec![], ns)?;
        made
    });
    __set(2, {
        let mut ns = p::Namespace::default();
        ns.set(S::raise_on_defect, Val::Bool(false));
        ns.set(S::linesep, __k(10));
        ns.set(S::cte_type, __k(12));
        ns.set(S::max_line_length, Val::Int(78i64));
        ns.set(S::mangle_from_, Val::Bool(false));
        ns.set(S::message_factory, Val::None);
        ns.set(S::verify_generated_headers, Val::Bool(true));
        ns.set(S::handle_defect, p::Func::plain(&Policy_handle_defect_44__D, Policy_handle_defect_44__v, vec![]));
        ns.set(S::register_defect, p::Func::plain(&Policy_register_defect_45__D, Policy_register_defect_45__v, vec![]));
        ns.set(
            S::header_max_count,
            p::Func::plain(&Policy_header_max_count_46__D, Policy_header_max_count_46__v, vec![]),
        );
        ns.set(
            S::header_source_parse,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Policy_header_source_parse_47__D,
                Policy_header_source_parse_47__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::header_store_parse,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Policy_header_store_parse_48__D,
                Policy_header_store_parse_48__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::header_fetch_parse,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Policy_header_fetch_parse_49__D,
                Policy_header_fetch_parse_49__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fold,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Policy_fold_50__D,
                Policy_fold_50__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fold_binary,
            p::typing::abc::abstractmethod(Args::from([p::Func::plain(
                &Policy_fold_binary_51__D,
                Policy_fold_binary_51__v,
                vec![],
            )]))?,
        );
        let made = p::build_class("Policy", "Policy", __NAME, vec![__g(1)?], ns)?;
        made
    });
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::mangle_from_, Val::Bool(true));
        ns.set(
            S::_sanitize_header,
            p::Func::plain(&Compat32__sanitize_header_52__D, Compat32__sanitize_header_52__v, vec![]),
        );
        ns.set(
            S::header_source_parse,
            p::Func::plain(&Compat32_header_source_parse_53__D, Compat32_header_source_parse_53__v, vec![]),
        );
        ns.set(
            S::header_store_parse,
            p::Func::plain(&Compat32_header_store_parse_58__D, Compat32_header_store_parse_58__v, vec![]),
        );
        ns.set(
            S::header_fetch_parse,
            p::Func::plain(&Compat32_header_fetch_parse_59__D, Compat32_header_fetch_parse_59__v, vec![]),
        );
        ns.set(S::fold, p::Func::plain(&Compat32_fold_60__D, Compat32_fold_60__v, vec![]));
        ns.set(S::fold_binary, p::Func::plain(&Compat32_fold_binary_61__D, Compat32_fold_binary_61__v, vec![]));
        ns.set(S::_fold, p::Func::plain(&Compat32__fold_62__D, Compat32__fold_62__v, vec![]));
        let made = p::build_class("Compat32", "Compat32", __NAME, vec![__g(2)?], ns)?;
        made
    });
    __set(3, p::call1(&_extend_docstrings__f(), __g(3)?)?);
    __set(4, p::call(&__g(3)?, Args::default())?);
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
pub fn g___PolicyBase() -> R {
    __g(1)
}
pub fn g__Policy() -> R {
    __g(2)
}
pub fn g__Compat32() -> R {
    __g(3)
}
pub fn g__compat32() -> R {
    __g(4)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "abc" => p::typing::abc::module(),
        "header" => crate::email::header::module(),
        "_charset" => crate::email::charset::module(),
        "_has_surrogates" => crate::email::utils::_has_surrogates__f(),
        "_append_doc" => _append_doc__f(),
        "_extend_docstrings" => _extend_docstrings__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(7); static __K: p::Globals = p::Globals::new(22); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("Policy"),
    || Val::str("Compat32"),
    || Val::str("compat32"),
    || p::builtins::function(S::hasattr).unwrap_or_default(),
    || Val::str("{!r} is an invalid keyword argument for {}"),
    || Val::str("{}={!r}"),
    || Val::str("{}({})"),
    || p::tval(T::Object),
    || Val::str("{!r} object attribute {!r} is read-only"),
    || Val::str("{!r} object has no attribute {!r}"),
    || Val::str("\n"),
    || Val::str("+"),
    || Val::str("8bit"),
    || p::tval(T::NotImplementedError),
    || p::native_attr(&p::typing::abc::module(), S::abstractmethod),
    || Val::str(":"),
    || Val::str(" \t\r\n"),
    || Val::str("\r\n"),
    || Val::str("7bit"),
    || Val::str("ascii"),
    || Val::str("surrogateescape"),
    || Val::str("%s: "),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] =
    &["__all__", "_PolicyBase", "Policy", "Compat32", "compat32", "_append_doc", "_extend_docstrings"];
pub fn _PolicyBase___init___1(mut self_: Val, mut kw: Val) -> R {
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let mut it2_ = p::iter(&p::call_method(&kw, S::items, Args::default())?)?;
    'l4_: while let Some(t3_) = it2_.next()? {
        let [t5_, t6_] = p::unpack::<2>(&t3_)?;
        name = t5_;
        value = t6_;
        if p::truthy(&p::call(&__k(3), Args::from([self_.clone(), name.clone()]))?)? {
            p::super_call(&__g(1)?, &self_, S::__setattr__, Args::from([name.clone(), value.clone()]))?;
        } else {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::call_method(
                        &__k(4),
                        S::format,
                        Args::from([name.clone(), p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PolicyBase___init___1__v(a: &mut [Val]) -> R {
    _PolicyBase___init___1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PolicyBase___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_PolicyBase.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::kw, p::Kind::Keywords)],
};
pub fn _PolicyBase___repr___7(mut self_: Val) -> R {
    let mut args = Val::Unbound;
    args = {
        let mut v8_: Vec<Val> = vec![];
        let mut it9_ = p::iter(&p::call_method(&p::attr(&self_, S::__dict__)?, S::items, Args::default())?)?;
        while let Some(t10_) = it9_.next()? {
            let mut name = Val::Unbound;
            let mut value = Val::Unbound;
            let [t11_, t12_] = p::unpack::<2>(&t10_)?;
            name = t11_;
            value = t12_;
            v8_.push(p::call_method(&__k(5), S::format, Args::from([name.clone(), value.clone()]))?);
        }
        Val::list(v8_)
    };
    return Ok(p::call_method(
        &__k(6),
        S::format,
        Args::from([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, p::strs::join(", ", &args)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PolicyBase___repr___7__v(a: &mut [Val]) -> R {
    _PolicyBase___repr___7(std::mem::take(&mut a[0]))
}
static _PolicyBase___repr___7__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "_PolicyBase.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _PolicyBase_clone_13(mut self_: Val, mut kw: Val) -> R {
    let mut newpolicy = Val::Unbound;
    let mut attr = Val::Unbound;
    let mut value = Val::Unbound;
    newpolicy =
        p::call_method(&p::attr(&self_, S::__class__)?, S::__new__, Args::from([p::attr(&self_, S::__class__)?]))?;
    let mut it14_ = p::iter(&p::call_method(&p::attr(&self_, S::__dict__)?, S::items, Args::default())?)?;
    'l16_: while let Some(t15_) = it14_.next()? {
        let [t17_, t18_] = p::unpack::<2>(&t15_)?;
        attr = t17_;
        value = t18_;
        p::call_method(&__k(7), S::__setattr__, Args::from([newpolicy.clone(), attr.clone(), value.clone()]))?;
    }
    let mut it19_ = p::iter(&p::call_method(&kw, S::items, Args::default())?)?;
    'l21_: while let Some(t20_) = it19_.next()? {
        let [t22_, t23_] = p::unpack::<2>(&t20_)?;
        attr = t22_;
        value = t23_;
        if !p::truthy(&p::call(&__k(3), Args::from([self_.clone(), attr.clone()]))?)? {
            {
                let e = p::raised(p::construct(
                    T::TypeError,
                    Args::from([p::call_method(
                        &__k(4),
                        S::format,
                        Args::from([attr.clone(), p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?]),
                    )?]),
                )?);
                return Err(e);
            }
        }
        p::call_method(&__k(7), S::__setattr__, Args::from([newpolicy.clone(), attr.clone(), value.clone()]))?;
    }
    return Ok(newpolicy.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PolicyBase_clone_13__v(a: &mut [Val]) -> R {
    _PolicyBase_clone_13(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PolicyBase_clone_13__D: p::FnDef = p::FnDef {
    name: "clone",
    qualname: "_PolicyBase.clone",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::kw, p::Kind::Keywords)],
};
pub fn _PolicyBase___setattr___24(mut self_: Val, mut name: Val, mut value: Val) -> R {
    let mut msg = Val::Unbound;
    if p::truthy(&p::call(&__k(3), Args::from([self_.clone(), name.clone()]))?)? {
        msg = __k(8);
    } else {
        msg = __k(9);
    }
    {
        let e = p::raised(p::construct(
            T::AttributeError,
            Args::from([p::call_method(
                &msg,
                S::format,
                Args::from([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, name.clone()]),
            )?]),
        )?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PolicyBase___setattr___24__v(a: &mut [Val]) -> R {
    _PolicyBase___setattr___24(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _PolicyBase___setattr___24__D: p::FnDef = p::FnDef {
    name: "__setattr__",
    qualname: "_PolicyBase.__setattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn _PolicyBase___add___25(mut self_: Val, mut other: Val) -> R {
    return Ok(p::call_method(&self_, S::clone, {
        let mut a26_ = Args::default();
        a26_.extend_kw(&p::attr(&other, S::__dict__)?)?;
        a26_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _PolicyBase___add___25__v(a: &mut [Val]) -> R {
    _PolicyBase___add___25(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _PolicyBase___add___25__D: p::FnDef = p::FnDef {
    name: "__add__",
    qualname: "_PolicyBase.__add__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::other, p::Kind::Normal)],
};
pub fn _append_doc(mut doc: Val, mut added_doc: Val) -> R {
    doc = p::at(&p::call_method(&doc, S::rsplit, Args::from([__k(10), Val::Int(1i64)]))?, 0i64)?;
    added_doc = p::at(&p::call_method(&added_doc, S::split, Args::from([__k(10), Val::Int(1i64)]))?, 1i64)?;
    return Ok(p::add(&p::add(&doc, &__k(10))?, &added_doc)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _append_doc__v(a: &mut [Val]) -> R {
    _append_doc(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _append_doc__D: p::FnDef = p::FnDef {
    name: "_append_doc",
    qualname: "_append_doc",
    module: __NAME,
    params: &[(S::doc, p::Kind::Normal), (S::added_doc, p::Kind::Normal)],
};
pub fn _append_doc__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&_append_doc__D, _append_doc__v, vec![]))
}
static _extend_docstrings_genexpr_35__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "_extend_docstrings.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn _extend_docstrings(mut cls: Val) -> R {
    let mut name = Val::Unbound;
    let mut attr = Val::Unbound;
    let mut c = Val::Unbound;
    let mut doc = Val::Unbound;
    if (p::truthy(&p::attr(&cls, S::__doc__)?)?
        && p::truthy(&p::call_method(&p::attr(&cls, S::__doc__)?, S::startswith, Args::from([__k(11)]))?)?)
    {
        let t27_ = _append_doc(
            p::attr(&p::at(&p::attr(&cls, S::__bases__)?, 0i64)?, S::__doc__)?,
            p::attr(&cls, S::__doc__)?,
        )?;
        p::set_attr(&cls, S::__doc__, t27_)?;
    }
    let mut it28_ = p::iter(&p::call_method(&p::attr(&cls, S::__dict__)?, S::items, Args::default())?)?;
    'l30_: while let Some(t29_) = it28_.next()? {
        let [t31_, t32_] = p::unpack::<2>(&t29_)?;
        name = t31_;
        attr = t32_;
        if (p::truthy(&p::attr(&attr, S::__doc__)?)?
            && p::truthy(&p::call_method(&p::attr(&attr, S::__doc__)?, S::startswith, Args::from([__k(11)]))?)?)
        {
            let mut it33_ = p::iter(&p::call1(
                &{
                    p::Func::closure(
                        &_extend_docstrings_genexpr_35__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut arg0__ = std::mem::take(&mut a__[0]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut base = Val::Unbound;
                                let mut c = Val::Unbound;
                                let mut it36_ = p::iter(&arg0__)?;
                                'l38_: while let Some(t37_) = it36_.next()? {
                                    base = t37_;
                                    let mut it39_ = p::iter(&p::call_method(&base, S::mro, Args::default())?)?;
                                    'l41_: while let Some(t40_) = it39_.next()? {
                                        c = t40_;
                                        y__.give(c.clone()).await?;
                                    }
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                },
                p::builtins::iter_value(&p::attr(&cls, S::__bases__)?)?,
            )?)?;
            'l42_: while let Some(t34_) = it33_.next()? {
                c = t34_;
                doc = p::attr(&p::builtins::getattr(Args::from([c.clone(), name.clone()]))?, S::__doc__)?;
                if p::truthy(&doc)? {
                    let t43_ = _append_doc(doc.clone(), p::attr(&attr, S::__doc__)?)?;
                    p::set_attr(&attr, S::__doc__, t43_)?;
                    break 'l42_;
                }
            }
        }
    }
    return Ok(cls.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _extend_docstrings__v(a: &mut [Val]) -> R {
    _extend_docstrings(std::mem::take(&mut a[0]))
}
static _extend_docstrings__D: p::FnDef = p::FnDef {
    name: "_extend_docstrings",
    qualname: "_extend_docstrings",
    module: __NAME,
    params: &[(S::cls, p::Kind::Normal)],
};
pub fn _extend_docstrings__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&_extend_docstrings__D, _extend_docstrings__v, vec![]))
}
pub fn Policy_handle_defect_44(mut self_: Val, mut obj: Val, mut defect: Val) -> R {
    if p::truthy(&p::attr(&self_, S::raise_on_defect)?)? {
        {
            let e = p::raised(defect.clone());
            return Err(e);
        }
    }
    p::call_method(&self_, S::register_defect, Args::from([obj.clone(), defect.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_handle_defect_44__v(a: &mut [Val]) -> R {
    Policy_handle_defect_44(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_handle_defect_44__D: p::FnDef = p::FnDef {
    name: "handle_defect",
    qualname: "Policy.handle_defect",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::obj, p::Kind::Normal), (S::defect, p::Kind::Normal)],
};
pub fn Policy_register_defect_45(mut self_: Val, mut obj: Val, mut defect: Val) -> R {
    p::call_method(&p::attr(&obj, S::defects)?, S::append, Args::from([defect.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_register_defect_45__v(a: &mut [Val]) -> R {
    Policy_register_defect_45(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_register_defect_45__D: p::FnDef = p::FnDef {
    name: "register_defect",
    qualname: "Policy.register_defect",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::obj, p::Kind::Normal), (S::defect, p::Kind::Normal)],
};
pub fn Policy_header_max_count_46(mut self_: Val, mut name: Val) -> R {
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_header_max_count_46__v(a: &mut [Val]) -> R {
    Policy_header_max_count_46(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Policy_header_max_count_46__D: p::FnDef = p::FnDef {
    name: "header_max_count",
    qualname: "Policy.header_max_count",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn Policy_header_source_parse_47(mut self_: Val, mut sourcelines: Val) -> R {
    {
        let e = p::raised(__k(13));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_header_source_parse_47__v(a: &mut [Val]) -> R {
    Policy_header_source_parse_47(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Policy_header_source_parse_47__D: p::FnDef = p::FnDef {
    name: "header_source_parse",
    qualname: "Policy.header_source_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sourcelines, p::Kind::Normal)],
};
pub fn Policy_header_store_parse_48(mut self_: Val, mut name: Val, mut value: Val) -> R {
    {
        let e = p::raised(__k(13));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_header_store_parse_48__v(a: &mut [Val]) -> R {
    Policy_header_store_parse_48(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_header_store_parse_48__D: p::FnDef = p::FnDef {
    name: "header_store_parse",
    qualname: "Policy.header_store_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Policy_header_fetch_parse_49(mut self_: Val, mut name: Val, mut value: Val) -> R {
    {
        let e = p::raised(__k(13));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_header_fetch_parse_49__v(a: &mut [Val]) -> R {
    Policy_header_fetch_parse_49(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_header_fetch_parse_49__D: p::FnDef = p::FnDef {
    name: "header_fetch_parse",
    qualname: "Policy.header_fetch_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Policy_fold_50(mut self_: Val, mut name: Val, mut value: Val) -> R {
    {
        let e = p::raised(__k(13));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_fold_50__v(a: &mut [Val]) -> R {
    Policy_fold_50(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_fold_50__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "Policy.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Policy_fold_binary_51(mut self_: Val, mut name: Val, mut value: Val) -> R {
    {
        let e = p::raised(__k(13));
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Policy_fold_binary_51__v(a: &mut [Val]) -> R {
    Policy_fold_binary_51(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Policy_fold_binary_51__D: p::FnDef = p::FnDef {
    name: "fold_binary",
    qualname: "Policy.fold_binary",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32__sanitize_header_52(mut self_: Val, mut name: Val, mut value: Val) -> R {
    if !p::is_a(&value, T::Str) {
        return Ok(value.clone());
    }
    if p::truthy(&crate::email::utils::_has_surrogates(value.clone())?)? {
        return Ok(p::call(
            &crate::email::header::g__Header()?,
            Args::from([value.clone()])
                .with(S::charset, crate::email::charset::g__UNKNOWN8BIT()?)
                .with(S::header_name, name.clone()),
        )?);
    } else {
        return Ok(value.clone());
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32__sanitize_header_52__v(a: &mut [Val]) -> R {
    Compat32__sanitize_header_52(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Compat32__sanitize_header_52__D: p::FnDef = p::FnDef {
    name: "_sanitize_header",
    qualname: "Compat32._sanitize_header",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32_header_source_parse_53(mut self_: Val, mut sourcelines: Val) -> R {
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let t54_ = p::call_method(&p::at(&sourcelines, 0i64)?, S::split, Args::from([__k(15), Val::Int(1i64)]))?;
    let [t55_, t56_] = p::unpack::<2>(&t54_)?;
    name = t55_;
    value = t56_;
    value = p::call_method(
        &p::strs::join(
            "",
            &Val::tuple({
                let mut v57_: Vec<Val> = vec![];
                v57_.push(value.clone());
                p::extend_vec(&mut v57_, &p::slice(&sourcelines, &Val::Int(1i64), &Val::None, &Val::None)?)?;
                v57_
            }),
        )?,
        S::lstrip,
        Args::from([__k(16)]),
    )?;
    return Ok(Val::tuple([name.clone(), p::call_method(&value, S::rstrip, Args::from([__k(17)]))?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32_header_source_parse_53__v(a: &mut [Val]) -> R {
    Compat32_header_source_parse_53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static Compat32_header_source_parse_53__D: p::FnDef = p::FnDef {
    name: "header_source_parse",
    qualname: "Compat32.header_source_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::sourcelines, p::Kind::Normal)],
};
pub fn Compat32_header_store_parse_58(mut self_: Val, mut name: Val, mut value: Val) -> R {
    return Ok(Val::tuple([name.clone(), value.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32_header_store_parse_58__v(a: &mut [Val]) -> R {
    Compat32_header_store_parse_58(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Compat32_header_store_parse_58__D: p::FnDef = p::FnDef {
    name: "header_store_parse",
    qualname: "Compat32.header_store_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32_header_fetch_parse_59(mut self_: Val, mut name: Val, mut value: Val) -> R {
    return Ok(p::call_method(&self_, S::_sanitize_header, Args::from([name.clone(), value.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32_header_fetch_parse_59__v(a: &mut [Val]) -> R {
    Compat32_header_fetch_parse_59(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Compat32_header_fetch_parse_59__D: p::FnDef = p::FnDef {
    name: "header_fetch_parse",
    qualname: "Compat32.header_fetch_parse",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32_fold_60(mut self_: Val, mut name: Val, mut value: Val) -> R {
    return Ok(p::call_method(
        &self_,
        S::_fold,
        Args::from([name.clone(), value.clone()]).with(S::sanitize, Val::Bool(true)),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32_fold_60__v(a: &mut [Val]) -> R {
    Compat32_fold_60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Compat32_fold_60__D: p::FnDef = p::FnDef {
    name: "fold",
    qualname: "Compat32.fold",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32_fold_binary_61(mut self_: Val, mut name: Val, mut value: Val) -> R {
    let mut folded = Val::Unbound;
    folded = p::call_method(
        &self_,
        S::_fold,
        Args::from([name.clone(), value.clone()]).with(S::sanitize, p::eq_v(&p::attr(&self_, S::cte_type)?, &__k(18))?),
    )?;
    return Ok(p::call_method(&folded, S::encode, Args::from([__k(19), __k(20)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32_fold_binary_61__v(a: &mut [Val]) -> R {
    Compat32_fold_binary_61(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static Compat32_fold_binary_61__D: p::FnDef = p::FnDef {
    name: "fold_binary",
    qualname: "Compat32.fold_binary",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal), (S::value, p::Kind::Normal)],
};
pub fn Compat32__fold_62(mut self_: Val, mut name: Val, mut value: Val, mut sanitize: Val) -> R {
    let mut parts = Val::Unbound;
    let mut h = Val::Unbound;
    let mut maxlinelen = Val::Unbound;
    parts = Val::list(vec![]);
    p::call_method(&parts, S::append, Args::from([p::modulo(&__k(21), &name)?]))?;
    if p::is_a(&value, T::Str) {
        if p::truthy(&crate::email::utils::_has_surrogates(value.clone())?)? {
            if p::truthy(&sanitize)? {
                h = p::call(
                    &crate::email::header::g__Header()?,
                    Args::from([value.clone()])
                        .with(S::charset, crate::email::charset::g__UNKNOWN8BIT()?)
                        .with(S::header_name, name.clone()),
                )?;
            } else {
                p::call_method(&parts, S::append, Args::from([value.clone()]))?;
                h = Val::None;
            }
        } else {
            h = p::call(
                &crate::email::header::g__Header()?,
                Args::from([value.clone()]).with(S::header_name, name.clone()),
            )?;
        }
    } else {
        h = value.clone();
    }
    if !h.is_none() {
        maxlinelen = Val::Int(0i64);
        if !p::attr(&self_, S::max_line_length)?.is_none() {
            maxlinelen = p::attr(&self_, S::max_line_length)?;
        }
        p::call_method(
            &parts,
            S::append,
            Args::from([p::call_method(
                &h,
                S::encode,
                Args::default().with(S::linesep, p::attr(&self_, S::linesep)?).with(S::maxlinelen, maxlinelen.clone()),
            )?]),
        )?;
    }
    p::call_method(&parts, S::append, Args::from([p::attr(&self_, S::linesep)?]))?;
    return Ok(p::strs::join("", &parts)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn Compat32__fold_62__v(a: &mut [Val]) -> R {
    Compat32__fold_62(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static Compat32__fold_62__D: p::FnDef = p::FnDef {
    name: "_fold",
    qualname: "Compat32._fold",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::sanitize, p::Kind::Normal),
    ],
};

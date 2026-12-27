//! `xml.etree.ElementPath`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "xml.etree.ElementPath";
fn __part0() -> R<()> {
    __set(0, p::re::compile(Args::from([__k(0)]))?);
    __set(1, {
        let mut d140_ = p::Dict::with_capacity(6);
        d140_.insert(__k(1), prepare_child__f())?;
        d140_.insert(__k(11), prepare_star__f())?;
        d140_.insert(__k(24), prepare_self__f())?;
        d140_.insert(__k(25), prepare_parent__f())?;
        d140_.insert(__k(26), prepare_descendant__f())?;
        d140_.insert(__k(27), prepare_predicate__f())?;
        Val::dict(d140_)
    });
    __set(2, Val::dict(Default::default()));
    __set(3, {
        let mut ns = p::Namespace::default();
        ns.set(S::parent_map, Val::None);
        ns.set(
            S::__init__,
            p::Func::plain(&_SelectorContext___init___141__D, _SelectorContext___init___141__v, vec![]),
        );
        let made = p::build_class("_SelectorContext", "_SelectorContext", __NAME, vec![], ns)?;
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
pub fn g__xpath_tokenizer_re() -> R {
    __g(0)
}
pub fn g__ops() -> R {
    __g(1)
}
pub fn g___cache() -> R {
    __g(2)
}
pub fn g___SelectorContext() -> R {
    __g(3)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "re" => p::re::module(),
        "xpath_tokenizer" => xpath_tokenizer__f(),
        "get_parent_map" => get_parent_map__f(),
        "_is_wildcard_tag" => _is_wildcard_tag__f(),
        "_prepare_tag" => _prepare_tag__f(),
        "prepare_child" => prepare_child__f(),
        "prepare_star" => prepare_star__f(),
        "prepare_self" => prepare_self__f(),
        "prepare_descendant" => prepare_descendant__f(),
        "prepare_parent" => prepare_parent__f(),
        "prepare_predicate" => prepare_predicate__f(),
        "iterfind" => iterfind__f(),
        "find" => find__f(),
        "findall" => findall__f(),
        "findtext" => findtext__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(18); static __K: p::Globals = p::Globals::new(32); }
static __CONSTS: &[fn() -> Val] = &[
    || {
        Val::str(
            "('[^']*'|\\\"[^\\\"]*\\\"|::|//?|\\.\\.|\\(\\)|!=|[/.*:\\[\\]\\(\\)@=])|((?:\\{[^}]+\\})?[^/\\[\\]\\(\\)@!=\\s]+)|\\s+",
        )
    },
    || Val::str(""),
    || Val::str(":"),
    || p::tval(T::KeyError),
    || Val::str("{%s}%s"),
    || Val::str("prefix %r not found in prefix map"),
    || Val::str("@"),
    || Val::str("{*}"),
    || Val::str("}*"),
    || p::builtins::function(S::isinstance).unwrap_or_default(),
    || p::tval(T::Str),
    || Val::str("*"),
    || Val::str("invalid descendant"),
    || Val::tuple([Val::str(""), Val::str("")]),
    || Val::str("'\""),
    || Val::str("'"),
    || Val::str("-"),
    || Val::str("!="),
    || Val::str("\\-?\\d+$"),
    || Val::str("XPath position >= 1 expected"),
    || Val::str("unsupported function"),
    || Val::str("unsupported expression"),
    || Val::str("XPath offset from last() must be negative"),
    || Val::str("invalid predicate"),
    || Val::str("."),
    || Val::str(".."),
    || Val::str("//"),
    || Val::str("["),
    || Val::str("cannot use absolute path on element"),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || Val::str("invalid path"),
    || p::builtins::function(S::next).unwrap_or_default(),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "xpath_tokenizer_re",
    "ops",
    "_cache",
    "_SelectorContext",
    "xpath_tokenizer",
    "get_parent_map",
    "_is_wildcard_tag",
    "_prepare_tag",
    "prepare_child",
    "prepare_star",
    "prepare_self",
    "prepare_descendant",
    "prepare_parent",
    "prepare_predicate",
    "iterfind",
    "find",
    "findall",
    "findtext",
];
pub fn xpath_tokenizer(mut pattern: Val, mut namespaces: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut default_namespace = Val::Unbound;
        let mut parsing_attribute = Val::Unbound;
        let mut token = Val::Unbound;
        let mut ttype = Val::Unbound;
        let mut tag = Val::Unbound;
        let mut prefix = Val::Unbound;
        let mut uri = Val::Unbound;
        default_namespace = (if p::truthy(&namespaces)? {
            p::call_method(&namespaces, S::get, Args::from([__k(1)]))?
        } else {
            Val::None
        });
        parsing_attribute = Val::Bool(false);
        let mut it1_ = p::iter(&p::call_method(&__g(0)?, S::findall, Args::from([pattern.clone()]))?)?;
        'l3_: while let Some(t2_) = it1_.next()? {
            token = t2_;
            let t4_ = token.clone();
            let [t5_, t6_] = p::unpack::<2>(&t4_)?;
            ttype = t5_;
            tag = t6_;
            if (p::truthy(&tag)? && !p::eq_str(&p::at(&tag, 0i64)?, "{")?) {
                if p::contains(&tag, &__k(2))? {
                    let t7_ = p::call_method(&tag, S::split, Args::from([__k(2), Val::Int(1i64)]))?;
                    let [t8_, t9_] = p::unpack::<2>(&t7_)?;
                    prefix = t8_;
                    uri = t9_;
                    let r11_: R<()> = 'try10_: {
                        if !p::t!('try10_, p::truthy(&namespaces)) {
                            {
                                let e = p::raised(__k(3));
                                break 'try10_ Err(e);
                            }
                        }
                        p::t!('try10_, y__.give(Val::tuple([ttype.clone(), p::t!('try10_, p::modulo(&__k(4), &Val::tuple([p::t!('try10_, p::getitem(&namespaces, &prefix)), uri.clone()])))])).await);
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r11_ {
                        Ok(()) => {}
                        Err(e12_) => {
                            if e12_.is(T::KeyError) {
                                {
                                    let e = p::raised_from(
                                        p::construct(T::SyntaxError, Args::from([p::modulo(&__k(5), &prefix)?]))?,
                                        Val::None,
                                    )
                                    .during(&e12_);
                                    return Err(e);
                                }
                            } else {
                                return Err(e12_);
                            }
                        }
                    }
                } else {
                    if (p::truthy(&default_namespace)? && !p::truthy(&parsing_attribute)?) {
                        y__.give(Val::tuple([
                            ttype.clone(),
                            p::modulo(&__k(4), &Val::tuple([default_namespace.clone(), tag.clone()]))?,
                        ]))
                        .await?;
                    } else {
                        y__.give(token.clone()).await?;
                    }
                }
                parsing_attribute = Val::Bool(false);
            } else {
                y__.give(token.clone()).await?;
                parsing_attribute = p::eq_v(&ttype, &__k(6))?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn xpath_tokenizer__v(a: &mut [Val]) -> R {
    xpath_tokenizer(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static xpath_tokenizer__D: p::FnDef = p::FnDef {
    name: "xpath_tokenizer",
    qualname: "xpath_tokenizer",
    module: __NAME,
    params: &[(S::pattern, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn xpath_tokenizer__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&xpath_tokenizer__D, xpath_tokenizer__v, vec![Val::Unbound, Val::None]))
}
pub fn get_parent_map(mut context: Val) -> R {
    let mut parent_map = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut e = Val::Unbound;
    parent_map = p::attr(&context, S::parent_map)?;
    if parent_map.is_none() {
        let t13_ = Val::dict(Default::default());
        p::set_attr(&context, S::parent_map, t13_.clone())?;
        parent_map = t13_;
        let mut it14_ = p::iter(&p::call_method(&p::attr(&context, S::root)?, S::iter, Args::default())?)?;
        'l16_: while let Some(t15_) = it14_.next()? {
            p_ = t15_;
            let mut it17_ = p::iter(&p_)?;
            'l19_: while let Some(t18_) = it17_.next()? {
                e = t18_;
                let t20_ = p_.clone();
                p::setitem(&parent_map, &e, t20_)?;
            }
        }
    }
    return Ok(parent_map.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_parent_map__v(a: &mut [Val]) -> R {
    get_parent_map(std::mem::take(&mut a[0]))
}
static get_parent_map__D: p::FnDef = p::FnDef {
    name: "get_parent_map",
    qualname: "get_parent_map",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal)],
};
pub fn get_parent_map__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&get_parent_map__D, get_parent_map__v, vec![]))
}
pub fn _is_wildcard_tag(mut tag: Val) -> R {
    return Ok({
        let t21_ = p::eq_v(&p::slice(&tag, &Val::None, &Val::Int(3i64), &Val::None)?, &__k(7))?;
        if !p::truthy(&t21_)? {
            p::eq_v(&p::slice(&tag, &Val::Int((-2i64)), &Val::None, &Val::None)?, &__k(8))?
        } else {
            t21_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_wildcard_tag__v(a: &mut [Val]) -> R {
    _is_wildcard_tag(std::mem::take(&mut a[0]))
}
static _is_wildcard_tag__D: p::FnDef = p::FnDef {
    name: "_is_wildcard_tag",
    qualname: "_is_wildcard_tag",
    module: __NAME,
    params: &[(S::tag, p::Kind::Normal)],
};
pub fn _is_wildcard_tag__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&_is_wildcard_tag__D, _is_wildcard_tag__v, vec![]))
}
static _prepare_tag_select_24__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "_prepare_tag.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static _prepare_tag_select_28__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "_prepare_tag.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static _prepare_tag_select_32__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "_prepare_tag.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static _prepare_tag_select_36__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "_prepare_tag.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn _prepare_tag(mut tag: Val) -> R {
    let tag = p::Cell::new(tag);
    let mut _isinstance = Val::Unbound;
    let mut _str = Val::Unbound;
    let mut select = Val::Unbound;
    let mut suffix = Val::Unbound;
    let mut no_ns = Val::Unbound;
    let mut ns = Val::Unbound;
    let mut ns_only = Val::Unbound;
    let t22_ = __k(9);
    let t23_ = __k(10);
    _isinstance = t22_;
    _str = t23_;
    if p::eq_str(&tag.get("tag")?, "{*}*")? {
        select = {
            let _isinstance = _isinstance.clone();
            let _str = _str.clone();
            p::Func::closure(
                &_prepare_tag_select_24__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut _isinstance = _isinstance.clone();
                    let mut _str = _str.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut it25_ = p::iter(&result)?;
                        'l27_: while let Some(t26_) = it25_.next()? {
                            elem = t26_;
                            if p::truthy(&p::call(&_isinstance, Args::from([p::attr(&elem, S::tag)?, _str.clone()]))?)?
                            {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
    } else {
        if p::eq_str(&tag.get("tag")?, "{}*")? {
            select = {
                let _isinstance = _isinstance.clone();
                let _str = _str.clone();
                p::Func::closure(
                    &_prepare_tag_select_28__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut _isinstance = _isinstance.clone();
                        let mut _str = _str.clone();
                        let mut context = std::mem::take(&mut a__[0]);
                        let mut result = std::mem::take(&mut a__[1]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut elem = Val::Unbound;
                            let mut el_tag = Val::Unbound;
                            let mut it29_ = p::iter(&result)?;
                            'l31_: while let Some(t30_) = it29_.next()? {
                                elem = t30_;
                                el_tag = p::attr(&elem, S::tag)?;
                                if (p::truthy(&p::call(&_isinstance, Args::from([el_tag.clone(), _str.clone()]))?)?
                                    && !p::eq_str(&p::at(&el_tag, 0i64)?, "{")?)
                                {
                                    y__.give(elem.clone()).await?;
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            };
        } else {
            if p::eq_str(&p::slice(&tag.get("tag")?, &Val::None, &Val::Int(3i64), &Val::None)?, "{*}")? {
                suffix = p::slice(&tag.get("tag")?, &Val::Int(2i64), &Val::None, &Val::None)?;
                no_ns = p::construct(T::Slice, Args::from([p::neg(p::len(&suffix)?)?, Val::None]))?;
                tag.set(p::slice(&tag.get("tag")?, &Val::Int(3i64), &Val::None, &Val::None)?);
                select = {
                    let _isinstance = _isinstance.clone();
                    let _str = _str.clone();
                    let no_ns = no_ns.clone();
                    let suffix = suffix.clone();
                    let tag = tag.clone();
                    p::Func::closure(
                        &_prepare_tag_select_32__D,
                        move |this__: &Val, a__: &mut [Val]| -> R {
                            let mut _isinstance = _isinstance.clone();
                            let mut _str = _str.clone();
                            let mut no_ns = no_ns.clone();
                            let mut suffix = suffix.clone();
                            let mut tag = tag.clone();
                            let mut context = std::mem::take(&mut a__[0]);
                            let mut result = std::mem::take(&mut a__[1]);
                            Ok(p::generator(async move |y__: p::Yield| -> R {
                                let mut elem = Val::Unbound;
                                let mut el_tag = Val::Unbound;
                                let mut it33_ = p::iter(&result)?;
                                'l35_: while let Some(t34_) = it33_.next()? {
                                    elem = t34_;
                                    el_tag = p::attr(&elem, S::tag)?;
                                    if (p::eq(&el_tag, &tag.get("tag")?)?
                                        || (p::truthy(&p::call(
                                            &_isinstance,
                                            Args::from([el_tag.clone(), _str.clone()]),
                                        )?)? && p::eq(&p::getitem(&el_tag, &no_ns)?, &suffix)?))
                                    {
                                        y__.give(elem.clone()).await?;
                                    }
                                }
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            }))
                        },
                        vec![],
                    )
                };
            } else {
                if p::eq_str(&p::slice(&tag.get("tag")?, &Val::Int((-2i64)), &Val::None, &Val::None)?, "}*")? {
                    ns = p::slice(&tag.get("tag")?, &Val::None, &Val::Int((-1i64)), &Val::None)?;
                    ns_only = p::construct(T::Slice, Args::from([Val::None, Val::Int(p::len(&ns)?)]))?;
                    select = {
                        let _isinstance = _isinstance.clone();
                        let _str = _str.clone();
                        let ns = ns.clone();
                        let ns_only = ns_only.clone();
                        p::Func::closure(
                            &_prepare_tag_select_36__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut _isinstance = _isinstance.clone();
                                let mut _str = _str.clone();
                                let mut ns = ns.clone();
                                let mut ns_only = ns_only.clone();
                                let mut context = std::mem::take(&mut a__[0]);
                                let mut result = std::mem::take(&mut a__[1]);
                                Ok(p::generator(async move |y__: p::Yield| -> R {
                                    let mut elem = Val::Unbound;
                                    let mut el_tag = Val::Unbound;
                                    let mut it37_ = p::iter(&result)?;
                                    'l39_: while let Some(t38_) = it37_.next()? {
                                        elem = t38_;
                                        el_tag = p::attr(&elem, S::tag)?;
                                        if (p::truthy(&p::call(
                                            &_isinstance,
                                            Args::from([el_tag.clone(), _str.clone()]),
                                        )?)? && p::eq(&p::getitem(&el_tag, &ns_only)?, &ns)?)
                                        {
                                            y__.give(elem.clone()).await?;
                                        }
                                    }
                                    #[allow(unreachable_code)]
                                    Ok(Val::None)
                                }))
                            },
                            vec![],
                        )
                    };
                } else {
                    {
                        let e = p::raised(p::construct(
                            T::RuntimeError,
                            Args::from([{
                                let mut s40_ = String::new();
                                s40_.push_str("internal parser error, got ");
                                p::piece(&mut s40_, &tag.get("tag")?, ' ', "")?;
                                Val::str(s40_)
                            }]),
                        )?);
                        return Err(e);
                    }
                }
            }
        }
    }
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _prepare_tag__v(a: &mut [Val]) -> R {
    _prepare_tag(std::mem::take(&mut a[0]))
}
static _prepare_tag__D: p::FnDef =
    p::FnDef { name: "_prepare_tag", qualname: "_prepare_tag", module: __NAME, params: &[(S::tag, p::Kind::Normal)] };
pub fn _prepare_tag__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&_prepare_tag__D, _prepare_tag__v, vec![]))
}
pub fn prepare_child_select_select_child_42(mut result: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut elem = Val::Unbound;
        let mut it43_ = p::iter(&result)?;
        'l45_: while let Some(t44_) = it43_.next()? {
            elem = t44_;
            y__.from(&elem).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn prepare_child_select_select_child_42__v(a: &mut [Val]) -> R {
    prepare_child_select_select_child_42(std::mem::take(&mut a[0]))
}
static prepare_child_select_select_child_42__D: p::FnDef = p::FnDef {
    name: "select_child",
    qualname: "prepare_child.<locals>.select.<locals>.select_child",
    module: __NAME,
    params: &[(S::result, p::Kind::Normal)],
};
static prepare_child_select_41__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_child.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_child_select_46__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_child.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_child(mut next: Val, mut token: Val) -> R {
    let tag = p::Cell::empty();
    let mut select_tag = Val::Unbound;
    let mut select = Val::Unbound;
    tag.set(p::at(&token, 1i64)?);
    if p::truthy(&_is_wildcard_tag(tag.get("tag")?)?)? {
        select_tag = _prepare_tag(tag.get("tag")?)?;
        select = {
            let select_tag = select_tag.clone();
            p::Func::closure(
                &prepare_child_select_41__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut select_tag = select_tag.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    let mut select_child = Val::Unbound;
                    select_child = p::Func::plain(
                        &prepare_child_select_select_child_42__D,
                        prepare_child_select_select_child_42__v,
                        vec![],
                    );
                    return Ok(p::call(
                        &select_tag,
                        Args::from([context.clone(), p::call(&select_child, Args::from([result.clone()]))?]),
                    )?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
    } else {
        if p::eq_str(&p::slice(&tag.get("tag")?, &Val::None, &Val::Int(2i64), &Val::None)?, "{}")? {
            tag.set(p::slice(&tag.get("tag")?, &Val::Int(2i64), &Val::None, &Val::None)?);
        }
        select = {
            let tag = tag.clone();
            p::Func::closure(
                &prepare_child_select_46__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut tag = tag.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut e = Val::Unbound;
                        let mut it47_ = p::iter(&result)?;
                        'l49_: while let Some(t48_) = it47_.next()? {
                            elem = t48_;
                            let mut it50_ = p::iter(&elem)?;
                            'l52_: while let Some(t51_) = it50_.next()? {
                                e = t51_;
                                if p::eq(&p::attr(&e, S::tag)?, &tag.get("tag")?)? {
                                    y__.give(e.clone()).await?;
                                }
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
    }
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_child__v(a: &mut [Val]) -> R {
    prepare_child(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_child__D: p::FnDef = p::FnDef {
    name: "prepare_child",
    qualname: "prepare_child",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_child__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&prepare_child__D, prepare_child__v, vec![]))
}
pub fn prepare_star_select_53(mut context: Val, mut result: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut elem = Val::Unbound;
        let mut it54_ = p::iter(&result)?;
        'l56_: while let Some(t55_) = it54_.next()? {
            elem = t55_;
            y__.from(&elem).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn prepare_star_select_53__v(a: &mut [Val]) -> R {
    prepare_star_select_53(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_star_select_53__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_star.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_star(mut next: Val, mut token: Val) -> R {
    let mut select = Val::Unbound;
    select = p::Func::plain(&prepare_star_select_53__D, prepare_star_select_53__v, vec![]);
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_star__v(a: &mut [Val]) -> R {
    prepare_star(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_star__D: p::FnDef = p::FnDef {
    name: "prepare_star",
    qualname: "prepare_star",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_star__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&prepare_star__D, prepare_star__v, vec![]))
}
pub fn prepare_self_select_57(mut context: Val, mut result: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        y__.from(&result).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn prepare_self_select_57__v(a: &mut [Val]) -> R {
    prepare_self_select_57(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_self_select_57__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_self.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_self(mut next: Val, mut token: Val) -> R {
    let mut select = Val::Unbound;
    select = p::Func::plain(&prepare_self_select_57__D, prepare_self_select_57__v, vec![]);
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_self__v(a: &mut [Val]) -> R {
    prepare_self(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_self__D: p::FnDef = p::FnDef {
    name: "prepare_self",
    qualname: "prepare_self",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_self__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&prepare_self__D, prepare_self__v, vec![]))
}
pub fn prepare_descendant_select_select_child_62(mut result: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut elem = Val::Unbound;
        let mut e = Val::Unbound;
        let mut it63_ = p::iter(&result)?;
        'l65_: while let Some(t64_) = it63_.next()? {
            elem = t64_;
            let mut it66_ = p::iter(&p::call_method(&elem, S::iter, Args::default())?)?;
            'l68_: while let Some(t67_) = it66_.next()? {
                e = t67_;
                if !p::same(&e, &elem) {
                    y__.give(e.clone()).await?;
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn prepare_descendant_select_select_child_62__v(a: &mut [Val]) -> R {
    prepare_descendant_select_select_child_62(std::mem::take(&mut a[0]))
}
static prepare_descendant_select_select_child_62__D: p::FnDef = p::FnDef {
    name: "select_child",
    qualname: "prepare_descendant.<locals>.select.<locals>.select_child",
    module: __NAME,
    params: &[(S::result, p::Kind::Normal)],
};
static prepare_descendant_select_61__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_descendant.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_descendant_select_69__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_descendant.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_descendant(mut next: Val, mut token: Val) -> R {
    let tag = p::Cell::empty();
    let mut select_tag = Val::Unbound;
    let mut select = Val::Unbound;
    let r59_: R<()> = 'try58_: {
        token = p::t!('try58_, p::call(&next, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r59_ {
        Ok(()) => {}
        Err(e60_) => {
            if e60_.is(T::StopIteration) {
                return Ok(Val::None);
            } else {
                return Err(e60_);
            }
        }
    }
    if p::eq_str(&p::at(&token, 0i64)?, "*")? {
        tag.set(__k(11));
    } else {
        if !p::truthy(&p::at(&token, 0i64)?)? {
            tag.set(p::at(&token, 1i64)?);
        } else {
            {
                let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(12)]))?);
                return Err(e);
            }
        }
    }
    if p::truthy(&_is_wildcard_tag(tag.get("tag")?)?)? {
        select_tag = _prepare_tag(tag.get("tag")?)?;
        select = {
            let select_tag = select_tag.clone();
            p::Func::closure(
                &prepare_descendant_select_61__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut select_tag = select_tag.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    let mut select_child = Val::Unbound;
                    select_child = p::Func::plain(
                        &prepare_descendant_select_select_child_62__D,
                        prepare_descendant_select_select_child_62__v,
                        vec![],
                    );
                    return Ok(p::call(
                        &select_tag,
                        Args::from([context.clone(), p::call(&select_child, Args::from([result.clone()]))?]),
                    )?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
    } else {
        if p::eq_str(&p::slice(&tag.get("tag")?, &Val::None, &Val::Int(2i64), &Val::None)?, "{}")? {
            tag.set(p::slice(&tag.get("tag")?, &Val::Int(2i64), &Val::None, &Val::None)?);
        }
        select = {
            let tag = tag.clone();
            p::Func::closure(
                &prepare_descendant_select_69__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut tag = tag.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut e = Val::Unbound;
                        let mut it70_ = p::iter(&result)?;
                        'l72_: while let Some(t71_) = it70_.next()? {
                            elem = t71_;
                            let mut it73_ = p::iter(&p::call_method(&elem, S::iter, Args::from([tag.get("tag")?]))?)?;
                            'l75_: while let Some(t74_) = it73_.next()? {
                                e = t74_;
                                if !p::same(&e, &elem) {
                                    y__.give(e.clone()).await?;
                                }
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
    }
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_descendant__v(a: &mut [Val]) -> R {
    prepare_descendant(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_descendant__D: p::FnDef = p::FnDef {
    name: "prepare_descendant",
    qualname: "prepare_descendant",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_descendant__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&prepare_descendant__D, prepare_descendant__v, vec![]))
}
pub fn prepare_parent_select_76(mut context: Val, mut result: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut parent_map = Val::Unbound;
        let mut result_map = Val::Unbound;
        let mut elem = Val::Unbound;
        let mut parent = Val::Unbound;
        parent_map = get_parent_map(context.clone())?;
        result_map = Val::dict(Default::default());
        let mut it77_ = p::iter(&result)?;
        'l79_: while let Some(t78_) = it77_.next()? {
            elem = t78_;
            if p::contains(&parent_map, &elem)? {
                parent = p::getitem(&parent_map, &elem)?;
                if !p::contains(&result_map, &parent)? {
                    let t80_ = Val::None;
                    p::setitem(&result_map, &parent, t80_)?;
                    y__.give(parent.clone()).await?;
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn prepare_parent_select_76__v(a: &mut [Val]) -> R {
    prepare_parent_select_76(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_parent_select_76__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_parent.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_parent(mut next: Val, mut token: Val) -> R {
    let mut select = Val::Unbound;
    select = p::Func::plain(&prepare_parent_select_76__D, prepare_parent_select_76__v, vec![]);
    return Ok(select.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_parent__v(a: &mut [Val]) -> R {
    prepare_parent(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_parent__D: p::FnDef = p::FnDef {
    name: "prepare_parent",
    qualname: "prepare_parent",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_parent__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&prepare_parent__D, prepare_parent__v, vec![]))
}
static prepare_predicate_select_86__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_90__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_negated_94__D: p::FnDef = p::FnDef {
    name: "select_negated",
    qualname: "prepare_predicate.<locals>.select_negated",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_99__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_103__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_negated_110__D: p::FnDef = p::FnDef {
    name: "select_negated",
    qualname: "prepare_predicate.<locals>.select_negated",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_117__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_negated_121__D: p::FnDef = p::FnDef {
    name: "select_negated",
    qualname: "prepare_predicate.<locals>.select_negated",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
static prepare_predicate_select_128__D: p::FnDef = p::FnDef {
    name: "select",
    qualname: "prepare_predicate.<locals>.select",
    module: __NAME,
    params: &[(S::context, p::Kind::Normal), (S::result, p::Kind::Normal)],
};
pub fn prepare_predicate(mut next: Val, mut token: Val) -> R {
    let mut signature = Val::Unbound;
    let mut predicate = Val::Unbound;
    let key = p::Cell::empty();
    let mut select = Val::Unbound;
    let value = p::Cell::empty();
    let mut select_negated = Val::Unbound;
    let tag = p::Cell::empty();
    let index = p::Cell::empty();
    signature = Val::list(vec![]);
    predicate = Val::list(vec![]);
    'l81_: loop {
        let r83_: R<()> = 'try82_: {
            token = p::t!('try82_, p::call(&next, Args::default()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r83_ {
            Ok(()) => {}
            Err(e84_) => {
                if e84_.is(T::StopIteration) {
                    return Ok(Val::None);
                } else {
                    return Err(e84_);
                }
            }
        }
        if p::eq_str(&p::at(&token, 0i64)?, "]")? {
            break 'l81_;
        }
        if p::eq(&token, &__k(13))? {
            continue 'l81_;
        }
        if (p::truthy(&p::at(&token, 0i64)?)?
            && p::contains(&__k(14), &p::slice(&p::at(&token, 0i64)?, &Val::None, &Val::Int(1i64), &Val::None)?)?)
        {
            token = Val::tuple([
                __k(15),
                p::slice(&p::at(&token, 0i64)?, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?,
            ]);
        }
        p::call_method(
            &signature,
            S::append,
            Args::from([{
                let t85_ = p::at(&token, 0i64)?;
                if !p::truthy(&t85_)? { __k(16) } else { t85_ }
            }]),
        )?;
        p::call_method(&predicate, S::append, Args::from([p::at(&token, 1i64)?]))?;
    }
    signature = p::strs::join("", &signature)?;
    if p::eq_str(&signature, "@-")? {
        key.set(p::at(&predicate, 1i64)?);
        select = {
            let key = key.clone();
            p::Func::closure(
                &prepare_predicate_select_86__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut key = key.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut it87_ = p::iter(&result)?;
                        'l89_: while let Some(t88_) = it87_.next()? {
                            elem = t88_;
                            if !p::call_method(&elem, S::get, Args::from([key.get("key")?]))?.is_none() {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        return Ok(select.clone());
    }
    if (p::eq_str(&signature, "@-='")? || p::eq_str(&signature, "@-!='")?) {
        key.set(p::at(&predicate, 1i64)?);
        value.set(p::at(&predicate, (-1i64))?);
        select = {
            let key = key.clone();
            let value = value.clone();
            p::Func::closure(
                &prepare_predicate_select_90__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut key = key.clone();
                    let mut value = value.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut it91_ = p::iter(&result)?;
                        'l93_: while let Some(t92_) = it91_.next()? {
                            elem = t92_;
                            if p::eq(
                                &p::call_method(&elem, S::get, Args::from([key.get("key")?]))?,
                                &value.get("value")?,
                            )? {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        select_negated = {
            let key = key.clone();
            let value = value.clone();
            p::Func::closure(
                &prepare_predicate_select_negated_94__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut key = key.clone();
                    let mut value = value.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut attr_value = Val::Unbound;
                        let mut it95_ = p::iter(&result)?;
                        'l97_: while let Some(t96_) = it95_.next()? {
                            elem = t96_;
                            if (!{
                                let t98_ = p::call_method(&elem.clone(), S::get, Args::from([key.get("key")?]))?;
                                attr_value = t98_.clone();
                                t98_
                            }
                            .is_none()
                                && p::ne(&attr_value.clone(), &value.get("value")?)?)
                            {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        return Ok((if p::contains(&signature, &__k(17))? { select_negated.clone() } else { select.clone() }));
    }
    if (p::eq_str(&signature, "-")? && !p::truthy(&p::re::match_(Args::from([__k(18), p::at(&predicate, 0i64)?]))?)?) {
        tag.set(p::at(&predicate, 0i64)?);
        select = {
            let tag = tag.clone();
            p::Func::closure(
                &prepare_predicate_select_99__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut tag = tag.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut elem = Val::Unbound;
                        let mut it100_ = p::iter(&result)?;
                        'l102_: while let Some(t101_) = it100_.next()? {
                            elem = t101_;
                            if !p::call_method(&elem, S::find, Args::from([tag.get("tag")?]))?.is_none() {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        return Ok(select.clone());
    }
    if (p::eq_str(&signature, ".='")?
        || p::eq_str(&signature, ".!='")?
        || ((p::eq_str(&signature, "-='")? || p::eq_str(&signature, "-!='")?)
            && !p::truthy(&p::re::match_(Args::from([__k(18), p::at(&predicate, 0i64)?]))?)?))
    {
        tag.set(p::at(&predicate, 0i64)?);
        value.set(p::at(&predicate, (-1i64))?);
        if p::truthy(&tag.get("tag")?)? {
            select = {
                let tag = tag.clone();
                let value = value.clone();
                p::Func::closure(
                    &prepare_predicate_select_103__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut tag = tag.clone();
                        let mut value = value.clone();
                        let mut context = std::mem::take(&mut a__[0]);
                        let mut result = std::mem::take(&mut a__[1]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut elem = Val::Unbound;
                            let mut e = Val::Unbound;
                            let mut it104_ = p::iter(&result)?;
                            'l106_: while let Some(t105_) = it104_.next()? {
                                elem = t105_;
                                let mut it107_ =
                                    p::iter(&p::call_method(&elem, S::findall, Args::from([tag.get("tag")?]))?)?;
                                'l109_: while let Some(t108_) = it107_.next()? {
                                    e = t108_;
                                    if p::eq(
                                        &p::strs::join("", &p::call_method(&e, S::itertext, Args::default())?)?,
                                        &value.get("value")?,
                                    )? {
                                        y__.give(elem.clone()).await?;
                                        break 'l109_;
                                    }
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            };
            select_negated = {
                let tag = tag.clone();
                let value = value.clone();
                p::Func::closure(
                    &prepare_predicate_select_negated_110__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut tag = tag.clone();
                        let mut value = value.clone();
                        let mut context = std::mem::take(&mut a__[0]);
                        let mut result = std::mem::take(&mut a__[1]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut elem = Val::Unbound;
                            let mut e = Val::Unbound;
                            let mut it111_ = p::iter(&result)?;
                            'l113_: while let Some(t112_) = it111_.next()? {
                                elem = t112_;
                                let mut it114_ =
                                    p::iter(&p::call_method(&elem, S::iterfind, Args::from([tag.get("tag")?]))?)?;
                                'l116_: while let Some(t115_) = it114_.next()? {
                                    e = t115_;
                                    if p::ne(
                                        &p::strs::join("", &p::call_method(&e, S::itertext, Args::default())?)?,
                                        &value.get("value")?,
                                    )? {
                                        y__.give(elem.clone()).await?;
                                        break 'l116_;
                                    }
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            };
        } else {
            select = {
                let value = value.clone();
                p::Func::closure(
                    &prepare_predicate_select_117__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut value = value.clone();
                        let mut context = std::mem::take(&mut a__[0]);
                        let mut result = std::mem::take(&mut a__[1]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut elem = Val::Unbound;
                            let mut it118_ = p::iter(&result)?;
                            'l120_: while let Some(t119_) = it118_.next()? {
                                elem = t119_;
                                if p::eq(
                                    &p::strs::join("", &p::call_method(&elem, S::itertext, Args::default())?)?,
                                    &value.get("value")?,
                                )? {
                                    y__.give(elem.clone()).await?;
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            };
            select_negated = {
                let value = value.clone();
                p::Func::closure(
                    &prepare_predicate_select_negated_121__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut value = value.clone();
                        let mut context = std::mem::take(&mut a__[0]);
                        let mut result = std::mem::take(&mut a__[1]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut elem = Val::Unbound;
                            let mut it122_ = p::iter(&result)?;
                            'l124_: while let Some(t123_) = it122_.next()? {
                                elem = t123_;
                                if p::ne(
                                    &p::strs::join("", &p::call_method(&elem, S::itertext, Args::default())?)?,
                                    &value.get("value")?,
                                )? {
                                    y__.give(elem.clone()).await?;
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            };
        }
        return Ok((if p::contains(&signature, &__k(17))? { select_negated.clone() } else { select.clone() }));
    }
    if (p::eq_str(&signature, "-")? || p::eq_str(&signature, "-()")? || p::eq_str(&signature, "-()-")?) {
        if p::eq_str(&signature, "-")? {
            index.set(p::sub(&p::builtins::to_int(&p::at(&predicate, 0i64)?)?, 1i64)?);
            if p::lt(&index.get("index")?, 0i64)? {
                {
                    let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(19)]))?);
                    return Err(e);
                }
            }
        } else {
            if !p::eq_str(&p::at(&predicate, 0i64)?, "last")? {
                {
                    let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(20)]))?);
                    return Err(e);
                }
            }
            if p::eq_str(&signature, "-()-")? {
                let r126_: R<()> = 'try125_: {
                    index.set(p::t!('try125_, p::sub(&p::t!('try125_, p::builtins::to_int(&p::t!('try125_, p::at(&predicate, 2i64)))), 1i64)));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r126_ {
                    Ok(()) => {}
                    Err(e127_) => {
                        if e127_.is(T::ValueError) {
                            {
                                let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(21)]))?).during(&e127_);
                                return Err(e);
                            }
                        } else {
                            return Err(e127_);
                        }
                    }
                }
                if p::gt(&index.get("index")?, (-2i64))? {
                    {
                        let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(22)]))?);
                        return Err(e);
                    }
                }
            } else {
                index.set(Val::Int((-1i64)));
            }
        }
        select = {
            let index = index.clone();
            p::Func::closure(
                &prepare_predicate_select_128__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut index = index.clone();
                    let mut context = std::mem::take(&mut a__[0]);
                    let mut result = std::mem::take(&mut a__[1]);
                    Ok(p::generator(async move |y__: p::Yield| -> R {
                        let mut parent_map = Val::Unbound;
                        let mut cache = Val::Unbound;
                        let mut elem = Val::Unbound;
                        let mut parent = Val::Unbound;
                        let mut key = Val::Unbound;
                        let mut elems = Val::Unbound;
                        parent_map = get_parent_map(context.clone())?;
                        cache = Val::dict(Default::default());
                        let mut it129_ = p::iter(&result)?;
                        'l131_: while let Some(t130_) = it129_.next()? {
                            elem = t130_;
                            let r133_: R<()> = 'try132_: {
                                parent = p::t!('try132_, p::getitem(&parent_map, &elem));
                                #[allow(unreachable_code)]
                                Ok(())
                            };
                            match r133_ {
                                Ok(()) => {}
                                Err(e134_) => {
                                    if e134_.is(T::KeyError) {
                                        continue 'l131_;
                                    } else {
                                        return Err(e134_);
                                    }
                                }
                            }
                            key = Val::tuple([parent.clone(), p::attr(&elem, S::tag)?]);
                            if !p::contains(&cache, &key)? {
                                elems = p::call_method(&parent, S::findall, Args::from([p::attr(&elem, S::tag)?]))?;
                                let r136_: R<()> = 'try135_: {
                                    let t138_ =
                                        p::t!('try135_, p::getitem(&elems, &p::t!('try135_, index.get("index"))));
                                    p::t!('try135_, p::setitem(&cache, &key, t138_));
                                    #[allow(unreachable_code)]
                                    Ok(())
                                };
                                match r136_ {
                                    Ok(()) => {}
                                    Err(e137_) => {
                                        if e137_.is(T::IndexError) {
                                            let t139_ = Val::None;
                                            p::setitem(&cache, &key, t139_)?;
                                        } else {
                                            return Err(e137_);
                                        }
                                    }
                                }
                            }
                            if p::same(&p::getitem(&cache, &key)?, &elem) {
                                y__.give(elem.clone()).await?;
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(Val::None)
                    }))
                },
                vec![],
            )
        };
        return Ok(select.clone());
    }
    {
        let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(23)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn prepare_predicate__v(a: &mut [Val]) -> R {
    prepare_predicate(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static prepare_predicate__D: p::FnDef = p::FnDef {
    name: "prepare_predicate",
    qualname: "prepare_predicate",
    module: __NAME,
    params: &[(S::next, p::Kind::Normal), (S::token, p::Kind::Normal)],
};
pub fn prepare_predicate__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&prepare_predicate__D, prepare_predicate__v, vec![]))
}
pub fn _SelectorContext___init___141(mut self_: Val, mut root: Val) -> R {
    let t142_ = root.clone();
    p::set_attr(&self_, S::root, t142_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _SelectorContext___init___141__v(a: &mut [Val]) -> R {
    _SelectorContext___init___141(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _SelectorContext___init___141__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_SelectorContext.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::root, p::Kind::Normal)],
};
pub fn iterfind(mut elem: Val, mut path: Val, mut namespaces: Val) -> R {
    let mut cache_key = Val::Unbound;
    let mut selector = Val::Unbound;
    let mut next = Val::Unbound;
    let mut token = Val::Unbound;
    let mut result = Val::Unbound;
    let mut context = Val::Unbound;
    let mut select = Val::Unbound;
    if p::eq_str(&p::slice(&path, &Val::Int((-1i64)), &Val::None, &Val::None)?, "/")? {
        path = p::add(&path, &__k(11))?;
    }
    cache_key = Val::tuple([path.clone()]);
    if p::truthy(&namespaces)? {
        p::augment(
            p::Op::Add,
            p::construct(
                T::Tuple,
                Args::from([p::builtins::sorted(Args::from([p::call_method(
                    &namespaces,
                    S::items,
                    Args::default(),
                )?]))?]),
            )?,
            &mut cache_key,
        )?;
    }
    let r144_: R<()> = 'try143_: {
        selector = p::t!('try143_, p::getitem(&p::t!('try143_, __g(2)), &cache_key));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r144_ {
        Ok(()) => {}
        Err(e145_) => {
            if e145_.is(T::KeyError) {
                if p::gt(p::len(&__g(2)?)?, 100i64)? {
                    p::call_method(&__g(2)?, S::clear, Args::default())?;
                }
                if p::eq_str(&p::slice(&path, &Val::None, &Val::Int(1i64), &Val::None)?, "/")? {
                    {
                        let e = p::raised(p::construct(T::SyntaxError, Args::from([__k(28)]))?).during(&e145_);
                        return Err(e);
                    }
                }
                next = p::attr(
                    &p::call(&__k(29), Args::from([xpath_tokenizer(path.clone(), namespaces.clone())?]))?,
                    S::__next__,
                )?;
                let r147_: R<()> = 'try146_: {
                    token = p::t!('try146_, p::call(&next, Args::default()));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r147_ {
                    Ok(()) => {}
                    Err(e148_) => {
                        if e148_.is(T::StopIteration) {
                            return Ok(Val::None);
                        } else {
                            return Err(e148_);
                        }
                    }
                }
                selector = Val::list(vec![]);
                'l149_: loop {
                    let r151_: R<()> = 'try150_: {
                        p::t!('try150_, p::call_method(&selector, S::append, Args::from([p::t!('try150_, p::call(&p::t!('try150_, p::getitem(&p::t!('try150_, __g(1)), &p::t!('try150_, p::at(&token, 0i64)))), Args::from([next.clone(), token.clone()])))])));
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r151_ {
                        Ok(()) => {}
                        Err(e152_) => {
                            if e152_.is(T::StopIteration) {
                                {
                                    let e =
                                        p::raised_from(p::construct(T::SyntaxError, Args::from([__k(30)]))?, Val::None)
                                            .during(&e152_);
                                    return Err(e);
                                }
                            } else {
                                return Err(e152_);
                            }
                        }
                    }
                    let r154_: R<()> = 'try153_: {
                        token = p::t!('try153_, p::call(&next, Args::default()));
                        if p::t!('try153_, p::eq_str(&p::t!('try153_, p::at(&token, 0i64)), "/")) {
                            token = p::t!('try153_, p::call(&next, Args::default()));
                        }
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r154_ {
                        Ok(()) => {}
                        Err(e155_) => {
                            if e155_.is(T::StopIteration) {
                                break 'l149_;
                            } else {
                                return Err(e155_);
                            }
                        }
                    }
                }
                let t156_ = selector.clone();
                p::setitem(&__g(2)?, &cache_key, t156_)?;
            } else {
                return Err(e145_);
            }
        }
    }
    result = Val::list(vec![elem.clone()]);
    context = p::call(&__g(3)?, Args::from([elem.clone()]))?;
    let mut it157_ = p::iter(&selector)?;
    'l159_: while let Some(t158_) = it157_.next()? {
        select = t158_;
        result = p::call(&select, Args::from([context.clone(), result.clone()]))?;
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn iterfind__v(a: &mut [Val]) -> R {
    iterfind(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static iterfind__D: p::FnDef = p::FnDef {
    name: "iterfind",
    qualname: "iterfind",
    module: __NAME,
    params: &[(S::elem, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn iterfind__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&iterfind__D, iterfind__v, vec![Val::Unbound, Val::Unbound, Val::None]))
}
pub fn find(mut elem: Val, mut path: Val, mut namespaces: Val) -> R {
    return Ok(p::call(&__k(31), Args::from([iterfind(elem.clone(), path.clone(), namespaces.clone())?, Val::None]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn find__v(a: &mut [Val]) -> R {
    find(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static find__D: p::FnDef = p::FnDef {
    name: "find",
    qualname: "find",
    module: __NAME,
    params: &[(S::elem, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn find__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&find__D, find__v, vec![Val::Unbound, Val::Unbound, Val::None]))
}
pub fn findall(mut elem: Val, mut path: Val, mut namespaces: Val) -> R {
    return Ok(Val::list(p::to_vec(&iterfind(elem.clone(), path.clone(), namespaces.clone())?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn findall__v(a: &mut [Val]) -> R {
    findall(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static findall__D: p::FnDef = p::FnDef {
    name: "findall",
    qualname: "findall",
    module: __NAME,
    params: &[(S::elem, p::Kind::Normal), (S::path, p::Kind::Normal), (S::namespaces, p::Kind::Normal)],
};
pub fn findall__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&findall__D, findall__v, vec![Val::Unbound, Val::Unbound, Val::None]))
}
pub fn findtext(mut elem: Val, mut path: Val, mut default: Val, mut namespaces: Val) -> R {
    let r161_: R<()> = 'try160_: {
        elem = p::t!('try160_, p::builtins::next(&p::t!('try160_, iterfind(elem.clone(), path.clone(), namespaces.clone()))));
        if p::t!('try160_, p::attr(&elem, S::text)).is_none() {
            return Ok(__k(1));
        }
        return Ok(p::t!('try160_, p::attr(&elem, S::text)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r161_ {
        Ok(()) => {}
        Err(e162_) => {
            if e162_.is(T::StopIteration) {
                return Ok(default.clone());
            } else {
                return Err(e162_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn findtext__v(a: &mut [Val]) -> R {
    findtext(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static findtext__D: p::FnDef = p::FnDef {
    name: "findtext",
    qualname: "findtext",
    module: __NAME,
    params: &[
        (S::elem, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::default, p::Kind::Normal),
        (S::namespaces, p::Kind::Normal),
    ],
};
pub fn findtext__f() -> Val {
    p::cached(&__G, 17, || {
        p::Func::plain(&findtext__D, findtext__v, vec![Val::Unbound, Val::Unbound, Val::None, Val::None])
    })
}

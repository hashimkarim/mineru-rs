//! `_markupbase`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "_markupbase";
fn __part0() -> R<()> {
    __set(0, p::re::module());
    __set(1, p::attr(&p::call_method(&__g(0)?, S::compile, Args::from([__k(0)]))?, S::r#match)?);
    __set(2, p::attr(&p::call_method(&__g(0)?, S::compile, Args::from([__k(1)]))?, S::r#match)?);
    __set(3, p::call_method(&__g(0)?, S::compile, Args::from([__k(2)]))?);
    __set(4, p::call_method(&__g(0)?, S::compile, Args::from([__k(3)]))?);
    __set(5, p::call_method(&__g(0)?, S::compile, Args::from([__k(4)]))?);
    __set(0, Val::Unbound);
    __set(6, {
        let mut ns = p::Namespace::default();
        ns.set(S::__init__, p::Func::plain(&ParserBase___init___1__D, ParserBase___init___1__v, vec![]));
        ns.set(S::reset, p::Func::plain(&ParserBase_reset_2__D, ParserBase_reset_2__v, vec![]));
        ns.set(S::getpos, p::Func::plain(&ParserBase_getpos_5__D, ParserBase_getpos_5__v, vec![]));
        ns.set(S::updatepos, p::Func::plain(&ParserBase_updatepos_6__D, ParserBase_updatepos_6__v, vec![]));
        ns.set(S::_decl_otherchars, __k(7));
        ns.set(
            S::parse_declaration,
            p::Func::plain(&ParserBase_parse_declaration_10__D, ParserBase_parse_declaration_10__v, vec![]),
        );
        ns.set(
            S::parse_marked_section,
            p::Func::plain(
                &ParserBase_parse_marked_section_19__D,
                ParserBase_parse_marked_section_19__v,
                vec![Val::Unbound, Val::Unbound, Val::Int(1i64)],
            ),
        );
        ns.set(
            S::parse_comment,
            p::Func::plain(
                &ParserBase_parse_comment_23__D,
                ParserBase_parse_comment_23__v,
                vec![Val::Unbound, Val::Unbound, Val::Int(1i64)],
            ),
        );
        ns.set(
            S::_parse_doctype_subset,
            p::Func::plain(&ParserBase__parse_doctype_subset_24__D, ParserBase__parse_doctype_subset_24__v, vec![]),
        );
        ns.set(
            S::_parse_doctype_element,
            p::Func::plain(&ParserBase__parse_doctype_element_33__D, ParserBase__parse_doctype_element_33__v, vec![]),
        );
        ns.set(
            S::_parse_doctype_attlist,
            p::Func::plain(&ParserBase__parse_doctype_attlist_37__D, ParserBase__parse_doctype_attlist_37__v, vec![]),
        );
        ns.set(
            S::_parse_doctype_notation,
            p::Func::plain(&ParserBase__parse_doctype_notation_52__D, ParserBase__parse_doctype_notation_52__v, vec![]),
        );
        ns.set(
            S::_parse_doctype_entity,
            p::Func::plain(&ParserBase__parse_doctype_entity_60__D, ParserBase__parse_doctype_entity_60__v, vec![]),
        );
        ns.set(S::_scan_name, p::Func::plain(&ParserBase__scan_name_69__D, ParserBase__scan_name_69__v, vec![]));
        ns.set(S::unknown_decl, p::Func::plain(&ParserBase_unknown_decl_70__D, ParserBase_unknown_decl_70__v, vec![]));
        let made = p::build_class("ParserBase", "ParserBase", __NAME, vec![], ns)?;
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
pub fn g__re() -> R {
    __g(0)
}
pub fn g___declname_match() -> R {
    __g(1)
}
pub fn g___declstringlit_match() -> R {
    __g(2)
}
pub fn g___commentclose() -> R {
    __g(3)
}
pub fn g___markedsectionclose() -> R {
    __g(4)
}
pub fn g___msmarkedsectionclose() -> R {
    __g(5)
}
pub fn g__ParserBase() -> R {
    __g(6)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(7); static __K: p::Globals = p::Globals::new(32); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("[a-zA-Z][-_.a-zA-Z0-9]*\\s*"),
    || Val::str("(\\'[^\\']*\\'|\"[^\"]*\")\\s*"),
    || Val::str("--\\s*>"),
    || Val::str("]\\s*]\\s*>"),
    || Val::str("]\\s*>"),
    || Val::str("_markupbase.ParserBase must be subclassed"),
    || Val::str("\n"),
    || Val::str(""),
    || Val::str("unexpected call to parse_declaration"),
    || Val::tuple([Val::str("-"), Val::str("")]),
    || Val::str("\"'"),
    || Val::str("abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ"),
    || p::const_set([Val::str("link"), Val::str("attlist"), Val::str("element"), Val::str("linktype")]),
    || Val::str("unsupported '[' char in %s declaration"),
    || Val::str("unexpected '[' char in declaration"),
    || Val::str("unexpected %r char in declaration"),
    || Val::str("unexpected call to parse_marked_section()"),
    || p::const_set([Val::str("temp"), Val::str("cdata"), Val::str("ignore"), Val::str("rcdata"), Val::str("include")]),
    || p::const_set([Val::str("if"), Val::str("else"), Val::str("endif")]),
    || Val::str("unknown status keyword %r in marked section"),
    || Val::str("unexpected call to parse_comment()"),
    || Val::str("unexpected char in internal subset (in %r)"),
    || p::const_set([Val::str("entity"), Val::str("attlist"), Val::str("element"), Val::str("notation")]),
    || Val::str("unknown declaration %r in internal subset"),
    || Val::str("_parse_doctype_"),
    || Val::str("unexpected char after internal subset"),
    || Val::str("unexpected char %r in internal subset"),
    || Val::str(">"),
    || Val::str(")"),
    || Val::str("'\""),
    || Val::tuple([Val::None, Val::Int((-1i64))]),
    || Val::str("expected name token at %r"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "re",
    "_declname_match",
    "_declstringlit_match",
    "_commentclose",
    "_markedsectionclose",
    "_msmarkedsectionclose",
    "ParserBase",
];
pub fn ParserBase___init___1(mut self_: Val) -> R {
    if p::same(&p::attr(&self_, S::__class__)?, &__g(6)?) {
        {
            let e = p::raised(p::construct(T::RuntimeError, Args::from([__k(5)]))?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase___init___1__v(a: &mut [Val]) -> R {
    ParserBase___init___1(std::mem::take(&mut a[0]))
}
static ParserBase___init___1__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "ParserBase.__init__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ParserBase_reset_2(mut self_: Val) -> R {
    let t3_ = Val::Int(1i64);
    p::set_attr(&self_, S::lineno, t3_)?;
    let t4_ = Val::Int(0i64);
    p::set_attr(&self_, S::offset, t4_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_reset_2__v(a: &mut [Val]) -> R {
    ParserBase_reset_2(std::mem::take(&mut a[0]))
}
static ParserBase_reset_2__D: p::FnDef =
    p::FnDef { name: "reset", qualname: "ParserBase.reset", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ParserBase_getpos_5(mut self_: Val) -> R {
    return Ok(Val::tuple([p::attr(&self_, S::lineno)?, p::attr(&self_, S::offset)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_getpos_5__v(a: &mut [Val]) -> R {
    ParserBase_getpos_5(std::mem::take(&mut a[0]))
}
static ParserBase_getpos_5__D: p::FnDef =
    p::FnDef { name: "getpos", qualname: "ParserBase.getpos", module: __NAME, params: &[(S::self_, p::Kind::Normal)] };
pub fn ParserBase_updatepos_6(mut self_: Val, mut i: Val, mut j: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut nlines = Val::Unbound;
    let mut pos = Val::Unbound;
    if p::ge(&i, &j)? {
        return Ok(j.clone());
    }
    rawdata = p::attr(&self_, S::rawdata)?;
    nlines = p::call_method(&rawdata, S::count, Args::from([__k(6), i.clone(), j.clone()]))?;
    if p::truthy(&nlines)? {
        let t7_ = p::add(&p::attr(&self_, S::lineno)?, &nlines)?;
        p::set_attr(&self_, S::lineno, t7_)?;
        pos = p::call_method(&rawdata, S::rindex, Args::from([__k(6), i.clone(), j.clone()]))?;
        let t8_ = p::sub(&j, &p::add(&pos, 1i64)?)?;
        p::set_attr(&self_, S::offset, t8_)?;
    } else {
        let t9_ = p::sub(&p::add(&p::attr(&self_, S::offset)?, &j)?, &i)?;
        p::set_attr(&self_, S::offset, t9_)?;
    }
    return Ok(j.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_updatepos_6__v(a: &mut [Val]) -> R {
    ParserBase_updatepos_6(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase_updatepos_6__D: p::FnDef = p::FnDef {
    name: "updatepos",
    qualname: "ParserBase.updatepos",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::j, p::Kind::Normal)],
};
pub fn ParserBase_parse_declaration_10(mut self_: Val, mut i: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut j = Val::Unbound;
    let mut n = Val::Unbound;
    let mut decltype = Val::Unbound;
    let mut c = Val::Unbound;
    let mut data = Val::Unbound;
    let mut m = Val::Unbound;
    let mut name = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    j = p::add(&i, 2i64)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &j, &Val::None)?, "<!")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(8)])).unwrap_or_else(|e| e.val())));
    }
    if p::eq_str(&p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?, ">")? {
        return Ok(p::add(&j, 1i64)?);
    }
    if p::contains(&__k(9), &p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?)? {
        return Ok(Val::Int((-1i64)));
    }
    n = Val::Int(p::len(&rawdata)?);
    if p::eq_str(&p::slice(&rawdata, &j, &p::add(&j, 2i64)?, &Val::None)?, "--")? {
        return Ok(p::call_method(&self_, S::parse_comment, Args::from([i.clone()]))?);
    } else {
        if p::eq_str(&p::getitem(&rawdata, &j)?, "[")? {
            return Ok(p::call_method(&self_, S::parse_marked_section, Args::from([i.clone()]))?);
        } else {
            let t11_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), i.clone()]))?;
            let [t12_, t13_] = p::unpack::<2>(&t11_)?;
            decltype = t12_;
            j = t13_;
        }
    }
    if p::lt(&j, 0i64)? {
        return Ok(j.clone());
    }
    if p::eq_str(&decltype, "doctype")? {
        let t14_ = __k(7);
        p::set_attr(&self_, S::_decl_otherchars, t14_)?;
    }
    'l15_: while p::lt(&j, &n)? {
        c = p::getitem(&rawdata, &j)?;
        if p::eq_str(&c, ">")? {
            data = p::slice(&rawdata, &p::add(&i, 2i64)?, &j, &Val::None)?;
            if p::eq_str(&decltype, "doctype")? {
                p::call_method(&self_, S::handle_decl, Args::from([data.clone()]))?;
            } else {
                p::call_method(&self_, S::unknown_decl, Args::from([data.clone()]))?;
            }
            return Ok(p::add(&j, 1i64)?);
        }
        if p::contains(&__k(10), &c)? {
            m = p::call(&__g(2)?, Args::from([rawdata.clone(), j.clone()]))?;
            if !p::truthy(&m)? {
                return Ok(Val::Int((-1i64)));
            }
            j = p::call_method(&m, S::end, Args::default())?;
        } else {
            if p::contains(&__k(11), &c)? {
                let t16_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), i.clone()]))?;
                let [t17_, t18_] = p::unpack::<2>(&t16_)?;
                name = t17_;
                j = t18_;
            } else {
                if p::contains(&p::attr(&self_, S::_decl_otherchars)?, &c)? {
                    j = p::add(&j, 1i64)?;
                } else {
                    if p::eq_str(&c, "[")? {
                        if p::eq_str(&decltype, "doctype")? {
                            j = p::call_method(
                                &self_,
                                S::_parse_doctype_subset,
                                Args::from([p::add(&j, 1i64)?, i.clone()]),
                            )?;
                        } else {
                            if p::contains(&__k(12), &decltype)? {
                                {
                                    let e = p::raised(p::construct(
                                        T::AssertionError,
                                        Args::from([p::modulo(&__k(13), &decltype)?]),
                                    )?);
                                    return Err(e);
                                }
                            } else {
                                {
                                    let e = p::raised(p::construct(T::AssertionError, Args::from([__k(14)]))?);
                                    return Err(e);
                                }
                            }
                        }
                    } else {
                        {
                            let e = p::raised(p::construct(
                                T::AssertionError,
                                Args::from([p::modulo(&__k(15), &p::getitem(&rawdata, &j)?)?]),
                            )?);
                            return Err(e);
                        }
                    }
                }
            }
        }
        if p::lt(&j, 0i64)? {
            return Ok(j.clone());
        }
    }
    return Ok(Val::Int((-1i64)));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_parse_declaration_10__v(a: &mut [Val]) -> R {
    ParserBase_parse_declaration_10(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ParserBase_parse_declaration_10__D: p::FnDef = p::FnDef {
    name: "parse_declaration",
    qualname: "ParserBase.parse_declaration",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal)],
};
pub fn ParserBase_parse_marked_section_19(mut self_: Val, mut i: Val, mut report: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut sectName = Val::Unbound;
    let mut j = Val::Unbound;
    let mut r#match = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 3i64)?, &Val::None)?, "<![")? {
        return Err(p::raised(p::construct(T::AssertionError, Args::from([__k(16)])).unwrap_or_else(|e| e.val())));
    }
    let t20_ = p::call_method(&self_, S::_scan_name, Args::from([p::add(&i, 3i64)?, i.clone()]))?;
    let [t21_, t22_] = p::unpack::<2>(&t20_)?;
    sectName = t21_;
    j = t22_;
    if p::lt(&j, 0i64)? {
        return Ok(j.clone());
    }
    if p::contains(&__k(17), &sectName)? {
        r#match = p::call_method(&__g(4)?, S::search, Args::from([rawdata.clone(), p::add(&i, 3i64)?]))?;
    } else {
        if p::contains(&__k(18), &sectName)? {
            r#match = p::call_method(&__g(5)?, S::search, Args::from([rawdata.clone(), p::add(&i, 3i64)?]))?;
        } else {
            {
                let e = p::raised(p::construct(
                    T::AssertionError,
                    Args::from([p::modulo(&__k(19), &p::slice(&rawdata, &p::add(&i, 3i64)?, &j, &Val::None)?)?]),
                )?);
                return Err(e);
            }
        }
    }
    if !p::truthy(&r#match)? {
        return Ok(Val::Int((-1i64)));
    }
    if p::truthy(&report)? {
        j = p::call_method(&r#match, S::start, Args::from([Val::Int(0i64)]))?;
        p::call_method(&self_, S::unknown_decl, Args::from([p::slice(&rawdata, &p::add(&i, 3i64)?, &j, &Val::None)?]))?;
    }
    return Ok(p::call_method(&r#match, S::end, Args::from([Val::Int(0i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_parse_marked_section_19__v(a: &mut [Val]) -> R {
    ParserBase_parse_marked_section_19(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase_parse_marked_section_19__D: p::FnDef = p::FnDef {
    name: "parse_marked_section",
    qualname: "ParserBase.parse_marked_section",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::report, p::Kind::Normal)],
};
pub fn ParserBase_parse_comment_23(mut self_: Val, mut i: Val, mut report: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut j = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if !p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 4i64)?, &Val::None)?, "<!--")? {
        {
            let e = p::raised(p::construct(T::AssertionError, Args::from([__k(20)]))?);
            return Err(e);
        }
    }
    r#match = p::call_method(&__g(3)?, S::search, Args::from([rawdata.clone(), p::add(&i, 4i64)?]))?;
    if !p::truthy(&r#match)? {
        return Ok(Val::Int((-1i64)));
    }
    if p::truthy(&report)? {
        j = p::call_method(&r#match, S::start, Args::from([Val::Int(0i64)]))?;
        p::call_method(
            &self_,
            S::handle_comment,
            Args::from([p::slice(&rawdata, &p::add(&i, 4i64)?, &j, &Val::None)?]),
        )?;
    }
    return Ok(p::call_method(&r#match, S::end, Args::from([Val::Int(0i64)]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_parse_comment_23__v(a: &mut [Val]) -> R {
    ParserBase_parse_comment_23(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase_parse_comment_23__D: p::FnDef = p::FnDef {
    name: "parse_comment",
    qualname: "ParserBase.parse_comment",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::report, p::Kind::Normal)],
};
pub fn ParserBase__parse_doctype_subset_24(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut n = Val::Unbound;
    let mut j = Val::Unbound;
    let mut c = Val::Unbound;
    let mut s = Val::Unbound;
    let mut name = Val::Unbound;
    let mut meth = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    n = Val::Int(p::len(&rawdata)?);
    j = i.clone();
    'l25_: while p::lt(&j, &n)? {
        c = p::getitem(&rawdata, &j)?;
        if p::eq_str(&c, "<")? {
            s = p::slice(&rawdata, &j, &p::add(&j, 2i64)?, &Val::None)?;
            if p::eq_str(&s, "<")? {
                return Ok(Val::Int((-1i64)));
            }
            if !p::eq_str(&s, "<!")? {
                p::call_method(&self_, S::updatepos, Args::from([declstartpos.clone(), p::add(&j, 1i64)?]))?;
                {
                    let e = p::raised(p::construct(T::AssertionError, Args::from([p::modulo(&__k(21), &s)?]))?);
                    return Err(e);
                }
            }
            if p::eq(&p::add(&j, 2i64)?, &n)? {
                return Ok(Val::Int((-1i64)));
            }
            if p::gt(&p::add(&j, 4i64)?, &n)? {
                return Ok(Val::Int((-1i64)));
            }
            if p::eq_str(&p::slice(&rawdata, &j, &p::add(&j, 4i64)?, &Val::None)?, "<!--")? {
                j = p::call_method(&self_, S::parse_comment, Args::from([j.clone()]).with(S::report, Val::Int(0i64)))?;
                if p::lt(&j, 0i64)? {
                    return Ok(j.clone());
                }
                continue 'l25_;
            }
            let t26_ = p::call_method(&self_, S::_scan_name, Args::from([p::add(&j, 2i64)?, declstartpos.clone()]))?;
            let [t27_, t28_] = p::unpack::<2>(&t26_)?;
            name = t27_;
            j = t28_;
            if p::eq(&j, (-1i64))? {
                return Ok(Val::Int((-1i64)));
            }
            if !p::contains(&__k(22), &name)? {
                p::call_method(&self_, S::updatepos, Args::from([declstartpos.clone(), p::add(&j, 2i64)?]))?;
                {
                    let e = p::raised(p::construct(T::AssertionError, Args::from([p::modulo(&__k(23), &name)?]))?);
                    return Err(e);
                }
            }
            meth = p::builtins::getattr(Args::from([self_.clone(), p::add(&__k(24), &name)?]))?;
            j = p::call(&meth, Args::from([j.clone(), declstartpos.clone()]))?;
            if p::lt(&j, 0i64)? {
                return Ok(j.clone());
            }
        } else {
            if p::eq_str(&c, "%")? {
                if p::eq(&p::add(&j, 1i64)?, &n)? {
                    return Ok(Val::Int((-1i64)));
                }
                let t29_ =
                    p::call_method(&self_, S::_scan_name, Args::from([p::add(&j, 1i64)?, declstartpos.clone()]))?;
                let [t30_, t31_] = p::unpack::<2>(&t29_)?;
                s = t30_;
                j = t31_;
                if p::lt(&j, 0i64)? {
                    return Ok(j.clone());
                }
                if p::eq_str(&p::getitem(&rawdata, &j)?, ";")? {
                    j = p::add(&j, 1i64)?;
                }
            } else {
                if p::eq_str(&c, "]")? {
                    j = p::add(&j, 1i64)?;
                    'l32_: while (p::lt(&j, &n)?
                        && p::truthy(&p::call_method(&p::getitem(&rawdata, &j)?, S::isspace, Args::default())?)?)
                    {
                        j = p::add(&j, 1i64)?;
                    }
                    if p::lt(&j, &n)? {
                        if p::eq_str(&p::getitem(&rawdata, &j)?, ">")? {
                            return Ok(j.clone());
                        }
                        p::call_method(&self_, S::updatepos, Args::from([declstartpos.clone(), j.clone()]))?;
                        {
                            let e = p::raised(p::construct(T::AssertionError, Args::from([__k(25)]))?);
                            return Err(e);
                        }
                    } else {
                        return Ok(Val::Int((-1i64)));
                    }
                } else {
                    if p::truthy(&p::call_method(&c, S::isspace, Args::default())?)? {
                        j = p::add(&j, 1i64)?;
                    } else {
                        p::call_method(&self_, S::updatepos, Args::from([declstartpos.clone(), j.clone()]))?;
                        {
                            let e = p::raised(p::construct(T::AssertionError, Args::from([p::modulo(&__k(26), &c)?]))?);
                            return Err(e);
                        }
                    }
                }
            }
        }
    }
    return Ok(Val::Int((-1i64)));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__parse_doctype_subset_24__v(a: &mut [Val]) -> R {
    ParserBase__parse_doctype_subset_24(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase__parse_doctype_subset_24__D: p::FnDef = p::FnDef {
    name: "_parse_doctype_subset",
    qualname: "ParserBase._parse_doctype_subset",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase__parse_doctype_element_33(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut name = Val::Unbound;
    let mut j = Val::Unbound;
    let mut rawdata = Val::Unbound;
    let t34_ = p::call_method(&self_, S::_scan_name, Args::from([i.clone(), declstartpos.clone()]))?;
    let [t35_, t36_] = p::unpack::<2>(&t34_)?;
    name = t35_;
    j = t36_;
    if p::eq(&j, (-1i64))? {
        return Ok(Val::Int((-1i64)));
    }
    rawdata = p::attr(&self_, S::rawdata)?;
    if p::contains(&p::slice(&rawdata, &j, &Val::None, &Val::None)?, &__k(27))? {
        return Ok(p::add(&p::call_method(&rawdata, S::find, Args::from([__k(27), j.clone()]))?, 1i64)?);
    }
    return Ok(Val::Int((-1i64)));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__parse_doctype_element_33__v(a: &mut [Val]) -> R {
    ParserBase__parse_doctype_element_33(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static ParserBase__parse_doctype_element_33__D: p::FnDef = p::FnDef {
    name: "_parse_doctype_element",
    qualname: "ParserBase._parse_doctype_element",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase__parse_doctype_attlist_37(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut name = Val::Unbound;
    let mut j = Val::Unbound;
    let mut c = Val::Unbound;
    let mut m = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    let t38_ = p::call_method(&self_, S::_scan_name, Args::from([i.clone(), declstartpos.clone()]))?;
    let [t39_, t40_] = p::unpack::<2>(&t38_)?;
    name = t39_;
    j = t40_;
    c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
    if p::eq_str(&c, "")? {
        return Ok(Val::Int((-1i64)));
    }
    if p::eq_str(&c, ">")? {
        return Ok(p::add(&j, 1i64)?);
    }
    'l41_: loop {
        let t42_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), declstartpos.clone()]))?;
        let [t43_, t44_] = p::unpack::<2>(&t42_)?;
        name = t43_;
        j = t44_;
        if p::lt(&j, 0i64)? {
            return Ok(j.clone());
        }
        c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
        if p::eq_str(&c, "")? {
            return Ok(Val::Int((-1i64)));
        }
        if p::eq_str(&c, "(")? {
            if p::contains(&p::slice(&rawdata, &j, &Val::None, &Val::None)?, &__k(28))? {
                j = p::add(&p::call_method(&rawdata, S::find, Args::from([__k(28), j.clone()]))?, 1i64)?;
            } else {
                return Ok(Val::Int((-1i64)));
            }
            'l45_: while p::truthy(&p::call_method(
                &p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?,
                S::isspace,
                Args::default(),
            )?)? {
                j = p::add(&j, 1i64)?;
            }
            if !p::truthy(&p::slice(&rawdata, &j, &Val::None, &Val::None)?)? {
                return Ok(Val::Int((-1i64)));
            }
        } else {
            let t46_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), declstartpos.clone()]))?;
            let [t47_, t48_] = p::unpack::<2>(&t46_)?;
            name = t47_;
            j = t48_;
        }
        c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
        if !p::truthy(&c)? {
            return Ok(Val::Int((-1i64)));
        }
        if p::contains(&__k(29), &c)? {
            m = p::call(&__g(2)?, Args::from([rawdata.clone(), j.clone()]))?;
            if p::truthy(&m)? {
                j = p::call_method(&m, S::end, Args::default())?;
            } else {
                return Ok(Val::Int((-1i64)));
            }
            c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
            if !p::truthy(&c)? {
                return Ok(Val::Int((-1i64)));
            }
        }
        if p::eq_str(&c, "#")? {
            if p::eq_str(&p::slice(&rawdata, &j, &Val::None, &Val::None)?, "#")? {
                return Ok(Val::Int((-1i64)));
            }
            let t49_ = p::call_method(&self_, S::_scan_name, Args::from([p::add(&j, 1i64)?, declstartpos.clone()]))?;
            let [t50_, t51_] = p::unpack::<2>(&t49_)?;
            name = t50_;
            j = t51_;
            if p::lt(&j, 0i64)? {
                return Ok(j.clone());
            }
            c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
            if !p::truthy(&c)? {
                return Ok(Val::Int((-1i64)));
            }
        }
        if p::eq_str(&c, ">")? {
            return Ok(p::add(&j, 1i64)?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__parse_doctype_attlist_37__v(a: &mut [Val]) -> R {
    ParserBase__parse_doctype_attlist_37(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static ParserBase__parse_doctype_attlist_37__D: p::FnDef = p::FnDef {
    name: "_parse_doctype_attlist",
    qualname: "ParserBase._parse_doctype_attlist",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase__parse_doctype_notation_52(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut name = Val::Unbound;
    let mut j = Val::Unbound;
    let mut rawdata = Val::Unbound;
    let mut c = Val::Unbound;
    let mut m = Val::Unbound;
    let t53_ = p::call_method(&self_, S::_scan_name, Args::from([i.clone(), declstartpos.clone()]))?;
    let [t54_, t55_] = p::unpack::<2>(&t53_)?;
    name = t54_;
    j = t55_;
    if p::lt(&j, 0i64)? {
        return Ok(j.clone());
    }
    rawdata = p::attr(&self_, S::rawdata)?;
    'l56_: loop {
        c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
        if !p::truthy(&c)? {
            return Ok(Val::Int((-1i64)));
        }
        if p::eq_str(&c, ">")? {
            return Ok(p::add(&j, 1i64)?);
        }
        if p::contains(&__k(29), &c)? {
            m = p::call(&__g(2)?, Args::from([rawdata.clone(), j.clone()]))?;
            if !p::truthy(&m)? {
                return Ok(Val::Int((-1i64)));
            }
            j = p::call_method(&m, S::end, Args::default())?;
        } else {
            let t57_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), declstartpos.clone()]))?;
            let [t58_, t59_] = p::unpack::<2>(&t57_)?;
            name = t58_;
            j = t59_;
            if p::lt(&j, 0i64)? {
                return Ok(j.clone());
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__parse_doctype_notation_52__v(a: &mut [Val]) -> R {
    ParserBase__parse_doctype_notation_52(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
    )
}
static ParserBase__parse_doctype_notation_52__D: p::FnDef = p::FnDef {
    name: "_parse_doctype_notation",
    qualname: "ParserBase._parse_doctype_notation",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase__parse_doctype_entity_60(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut j = Val::Unbound;
    let mut c = Val::Unbound;
    let mut name = Val::Unbound;
    let mut m = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    if p::eq_str(&p::slice(&rawdata, &i, &p::add(&i, 1i64)?, &Val::None)?, "%")? {
        j = p::add(&i, 1i64)?;
        'l61_: loop {
            c = p::slice(&rawdata, &j, &p::add(&j, 1i64)?, &Val::None)?;
            if !p::truthy(&c)? {
                return Ok(Val::Int((-1i64)));
            }
            if p::truthy(&p::call_method(&c, S::isspace, Args::default())?)? {
                j = p::add(&j, 1i64)?;
            } else {
                break 'l61_;
            }
        }
    } else {
        j = i.clone();
    }
    let t62_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), declstartpos.clone()]))?;
    let [t63_, t64_] = p::unpack::<2>(&t62_)?;
    name = t63_;
    j = t64_;
    if p::lt(&j, 0i64)? {
        return Ok(j.clone());
    }
    'l65_: loop {
        c = p::slice(&p::attr(&self_, S::rawdata)?, &j, &p::add(&j, 1i64)?, &Val::None)?;
        if !p::truthy(&c)? {
            return Ok(Val::Int((-1i64)));
        }
        if p::contains(&__k(29), &c)? {
            m = p::call(&__g(2)?, Args::from([rawdata.clone(), j.clone()]))?;
            if p::truthy(&m)? {
                j = p::call_method(&m, S::end, Args::default())?;
            } else {
                return Ok(Val::Int((-1i64)));
            }
        } else {
            if p::eq_str(&c, ">")? {
                return Ok(p::add(&j, 1i64)?);
            } else {
                let t66_ = p::call_method(&self_, S::_scan_name, Args::from([j.clone(), declstartpos.clone()]))?;
                let [t67_, t68_] = p::unpack::<2>(&t66_)?;
                name = t67_;
                j = t68_;
                if p::lt(&j, 0i64)? {
                    return Ok(j.clone());
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__parse_doctype_entity_60__v(a: &mut [Val]) -> R {
    ParserBase__parse_doctype_entity_60(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase__parse_doctype_entity_60__D: p::FnDef = p::FnDef {
    name: "_parse_doctype_entity",
    qualname: "ParserBase._parse_doctype_entity",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase__scan_name_69(mut self_: Val, mut i: Val, mut declstartpos: Val) -> R {
    let mut rawdata = Val::Unbound;
    let mut n = Val::Unbound;
    let mut m = Val::Unbound;
    let mut s = Val::Unbound;
    let mut name = Val::Unbound;
    rawdata = p::attr(&self_, S::rawdata)?;
    n = Val::Int(p::len(&rawdata)?);
    if p::eq(&i, &n)? {
        return Ok(__k(30));
    }
    m = p::call(&__g(1)?, Args::from([rawdata.clone(), i.clone()]))?;
    if p::truthy(&m)? {
        s = p::call_method(&m, S::group, Args::default())?;
        name = p::call_method(&s, S::strip, Args::default())?;
        if p::eq(&p::add(&i, p::len(&s)?)?, &n)? {
            return Ok(__k(30));
        }
        return Ok(Val::tuple([
            p::call_method(&name, S::lower, Args::default())?,
            p::call_method(&m, S::end, Args::default())?,
        ]));
    } else {
        p::call_method(&self_, S::updatepos, Args::from([declstartpos.clone(), i.clone()]))?;
        {
            let e = p::raised(p::construct(
                T::AssertionError,
                Args::from([p::modulo(
                    &__k(31),
                    &p::slice(&rawdata, &declstartpos, &p::add(&declstartpos, 20i64)?, &Val::None)?,
                )?]),
            )?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase__scan_name_69__v(a: &mut [Val]) -> R {
    ParserBase__scan_name_69(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static ParserBase__scan_name_69__D: p::FnDef = p::FnDef {
    name: "_scan_name",
    qualname: "ParserBase._scan_name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::i, p::Kind::Normal), (S::declstartpos, p::Kind::Normal)],
};
pub fn ParserBase_unknown_decl_70(mut self_: Val, mut data: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ParserBase_unknown_decl_70__v(a: &mut [Val]) -> R {
    ParserBase_unknown_decl_70(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static ParserBase_unknown_decl_70__D: p::FnDef = p::FnDef {
    name: "unknown_decl",
    qualname: "ParserBase.unknown_decl",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::data, p::Kind::Normal)],
};

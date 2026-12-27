//! `fnmatch`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "fnmatch";
fn __part0() -> R<()> {
    crate::posixpath::__init()?;
    __set(0, Val::list(vec![__k(0), __k(1), __k(2), __k(3)]));
    __set(
        1,
        p::call1(
            &p::functools::lru_cache(
                Args::default().with(S::maxsize, Val::Int(32768i64)).with(S::typed, Val::Bool(true)),
            )?,
            p::Func::plain(&_compile_pattern_1__D, _compile_pattern_1__v, vec![]),
        )?,
    );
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
pub fn g___compile_pattern() -> R {
    __g(1)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "posixpath" => crate::posixpath::module(),
        "re" => p::re::module(),
        "functools" => p::functools::module(),
        "fnmatch" => fnmatch__f(),
        "filter" => filter__f(),
        "fnmatchcase" => fnmatchcase__f(),
        "translate" => translate__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(6); static __K: p::Globals = p::Globals::new(18); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("filter"),
    || Val::str("fnmatch"),
    || Val::str("fnmatchcase"),
    || Val::str("translate"),
    || p::native_attr(&p::os::module(), S::path),
    || Val::str("ISO-8859-1"),
    || Val::str("."),
    || Val::str("\\["),
    || Val::str("-"),
    || Val::str("\\"),
    || Val::str("\\\\"),
    || Val::str("\\-"),
    || Val::str("([&~|])"),
    || Val::str("\\\\\\1"),
    || Val::str("(?!)"),
    || Val::str("^"),
    || Val::tuple([Val::str("^"), Val::str("[")]),
    || Val::str(".*"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &["__all__", "_compile_pattern", "fnmatch", "filter", "fnmatchcase", "translate"];
pub fn fnmatch(mut name: Val, mut pat: Val) -> R {
    name = p::call_method(&__k(4), S::normcase, Args::from([name.clone()]))?;
    pat = p::call_method(&__k(4), S::normcase, Args::from([pat.clone()]))?;
    return Ok(fnmatchcase(name.clone(), pat.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn fnmatch__v(a: &mut [Val]) -> R {
    fnmatch(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static fnmatch__D: p::FnDef = p::FnDef {
    name: "fnmatch",
    qualname: "fnmatch",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal), (S::pat, p::Kind::Normal)],
};
pub fn fnmatch__f() -> Val {
    p::cached(&__G, 2, || p::Func::plain(&fnmatch__D, fnmatch__v, vec![]))
}
pub fn _compile_pattern_1(mut pat: Val) -> R {
    let mut pat_str = Val::Unbound;
    let mut res_str = Val::Unbound;
    let mut res = Val::Unbound;
    if p::is_a(&pat, T::Bytes) {
        pat_str = p::construct(T::Str, Args::from([pat.clone(), __k(5)]))?;
        res_str = translate(pat_str.clone())?;
        res = p::construct(T::Bytes, Args::from([res_str.clone(), __k(5)]))?;
    } else {
        res = translate(pat.clone())?;
    }
    return Ok(p::attr(&p::re::compile(Args::from([res.clone()]))?, S::r#match)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _compile_pattern_1__v(a: &mut [Val]) -> R {
    _compile_pattern_1(std::mem::take(&mut a[0]))
}
static _compile_pattern_1__D: p::FnDef = p::FnDef {
    name: "_compile_pattern",
    qualname: "_compile_pattern",
    module: __NAME,
    params: &[(S::pat, p::Kind::Normal)],
};
pub fn filter(mut names: Val, mut pat: Val) -> R {
    let mut result = Val::Unbound;
    let mut r#match = Val::Unbound;
    let mut name = Val::Unbound;
    result = Val::list(vec![]);
    pat = p::call_method(&__k(4), S::normcase, Args::from([pat.clone()]))?;
    r#match = p::call(&__g(1)?, Args::from([pat.clone()]))?;
    if p::same(&__k(4), &crate::posixpath::module()) {
        let mut it2_ = p::iter(&names)?;
        'l4_: while let Some(t3_) = it2_.next()? {
            name = t3_;
            if p::truthy(&p::call(&r#match, Args::from([name.clone()]))?)? {
                p::call_method(&result, S::append, Args::from([name.clone()]))?;
            }
        }
    } else {
        let mut it5_ = p::iter(&names)?;
        'l7_: while let Some(t6_) = it5_.next()? {
            name = t6_;
            if p::truthy(&p::call(
                &r#match,
                Args::from([p::call_method(&__k(4), S::normcase, Args::from([name.clone()]))?]),
            )?)? {
                p::call_method(&result, S::append, Args::from([name.clone()]))?;
            }
        }
    }
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn filter__v(a: &mut [Val]) -> R {
    filter(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static filter__D: p::FnDef = p::FnDef {
    name: "filter",
    qualname: "filter",
    module: __NAME,
    params: &[(S::names, p::Kind::Normal), (S::pat, p::Kind::Normal)],
};
pub fn filter__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&filter__D, filter__v, vec![]))
}
pub fn fnmatchcase(mut name: Val, mut pat: Val) -> R {
    let mut r#match = Val::Unbound;
    r#match = p::call(&__g(1)?, Args::from([pat.clone()]))?;
    return Ok(Val::Bool(!p::call(&r#match, Args::from([name.clone()]))?.is_none()));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn fnmatchcase__v(a: &mut [Val]) -> R {
    fnmatchcase(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static fnmatchcase__D: p::FnDef = p::FnDef {
    name: "fnmatchcase",
    qualname: "fnmatchcase",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal), (S::pat, p::Kind::Normal)],
};
pub fn fnmatchcase__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&fnmatchcase__D, fnmatchcase__v, vec![]))
}
pub fn translate(mut pat: Val) -> R {
    let mut STAR = Val::Unbound;
    let mut res = Val::Unbound;
    let mut add = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut c = Val::Unbound;
    let mut j = Val::Unbound;
    let mut stuff = Val::Unbound;
    let mut chunks = Val::Unbound;
    let mut k = Val::Unbound;
    let mut chunk = Val::Unbound;
    let mut inp = Val::Unbound;
    let mut fixed = Val::Unbound;
    STAR = p::construct(T::Object, Args::default())?;
    res = Val::list(vec![]);
    add = p::attr(&res, S::append)?;
    let t8_ = Val::Int(0i64);
    let t9_ = Val::Int(p::len(&pat)?);
    i = t8_;
    n = t9_;
    'l10_: while p::lt(&i, &n)? {
        c = p::getitem(&pat, &i)?;
        i = p::add(&i, 1i64)?;
        if p::eq_str(&c, "*")? {
            if (!p::truthy(&res)? || !p::same(&p::at(&res, (-1i64))?, &STAR)) {
                p::call(&add, Args::from([STAR.clone()]))?;
            }
        } else {
            if p::eq_str(&c, "?")? {
                p::call(&add, Args::from([__k(6)]))?;
            } else {
                if p::eq_str(&c, "[")? {
                    j = i.clone();
                    if (p::lt(&j, &n)? && p::eq_str(&p::getitem(&pat, &j)?, "!")?) {
                        j = p::add(&j, 1i64)?;
                    }
                    if (p::lt(&j, &n)? && p::eq_str(&p::getitem(&pat, &j)?, "]")?) {
                        j = p::add(&j, 1i64)?;
                    }
                    'l11_: while (p::lt(&j, &n)? && !p::eq_str(&p::getitem(&pat, &j)?, "]")?) {
                        j = p::add(&j, 1i64)?;
                    }
                    if p::ge(&j, &n)? {
                        p::call(&add, Args::from([__k(7)]))?;
                    } else {
                        stuff = p::slice(&pat, &i, &j, &Val::None)?;
                        if !p::contains(&stuff, &__k(8))? {
                            stuff = p::call_method(&stuff, S::replace, Args::from([__k(9), __k(10)]))?;
                        } else {
                            chunks = Val::list(vec![]);
                            k = (if p::eq_str(&p::getitem(&pat, &i)?, "!")? {
                                p::add(&i, 2i64)?
                            } else {
                                p::add(&i, 1i64)?
                            });
                            'l12_: loop {
                                k = p::call_method(&pat, S::find, Args::from([__k(8), k.clone(), j.clone()]))?;
                                if p::lt(&k, 0i64)? {
                                    break 'l12_;
                                }
                                p::call_method(&chunks, S::append, Args::from([p::slice(&pat, &i, &k, &Val::None)?]))?;
                                i = p::add(&k, 1i64)?;
                                k = p::add(&k, 3i64)?;
                            }
                            chunk = p::slice(&pat, &i, &j, &Val::None)?;
                            if p::truthy(&chunk)? {
                                p::call_method(&chunks, S::append, Args::from([chunk.clone()]))?;
                            } else {
                                let t13_ = chunks.clone();
                                let t14_ = Val::Int((-1i64));
                                let t15_ = p::getitem(&t13_, &t14_)?;
                                let t15_ = p::inplace(p::Op::Add, &t15_, &__k(8))?;
                                p::setitem(&t13_, &t14_, t15_)?;
                            }
                            let mut it16_ =
                                p::range_iter(&[p::sub(p::len(&chunks)?, 1i64)?, Val::Int(0i64), Val::Int((-1i64))])?;
                            'l18_: while let Some(t17_) = it16_.next()? {
                                k = t17_;
                                if p::gt(
                                    &p::at(&p::getitem(&chunks, &p::sub(&k, 1i64)?)?, (-1i64))?,
                                    &p::at(&p::getitem(&chunks, &k)?, 0i64)?,
                                )? {
                                    let t19_ = p::add(
                                        &p::slice(
                                            &p::getitem(&chunks, &p::sub(&k, 1i64)?)?,
                                            &Val::None,
                                            &Val::Int((-1i64)),
                                            &Val::None,
                                        )?,
                                        &p::slice(&p::getitem(&chunks, &k)?, &Val::Int(1i64), &Val::None, &Val::None)?,
                                    )?;
                                    p::setitem(&chunks, &p::sub(&k, 1i64)?, t19_)?;
                                    p::delitem(&chunks, &k.clone())?;
                                }
                            }
                            stuff = p::call_method(
                                &__k(8),
                                S::join,
                                Args::from([Val::list({
                                    let mut v20_: Vec<Val> = vec![];
                                    let mut it21_ = p::iter(&chunks)?;
                                    while let Some(t22_) = it21_.next()? {
                                        let mut s = Val::Unbound;
                                        s = t22_;
                                        v20_.push(p::call_method(
                                            &p::call_method(&s, S::replace, Args::from([__k(9), __k(10)]))?,
                                            S::replace,
                                            Args::from([__k(8), __k(11)]),
                                        )?);
                                    }
                                    v20_
                                })]),
                            )?;
                        }
                        stuff = p::re::sub(Args::from([__k(12), __k(13), stuff.clone()]))?;
                        i = p::add(&j, 1i64)?;
                        if !p::truthy(&stuff)? {
                            p::call(&add, Args::from([__k(14)]))?;
                        } else {
                            if p::eq_str(&stuff, "!")? {
                                p::call(&add, Args::from([__k(6)]))?;
                            } else {
                                if p::eq_str(&p::at(&stuff, 0i64)?, "!")? {
                                    stuff =
                                        p::add(&__k(15), &p::slice(&stuff, &Val::Int(1i64), &Val::None, &Val::None)?)?;
                                } else {
                                    if p::contains(&__k(16), &p::at(&stuff, 0i64)?)? {
                                        stuff = p::add(&__k(9), &stuff)?;
                                    }
                                }
                                p::call(
                                    &add,
                                    Args::from([{
                                        let mut s23_ = String::new();
                                        s23_.push_str("[");
                                        p::piece(&mut s23_, &stuff, ' ', "")?;
                                        s23_.push_str("]");
                                        Val::str(s23_)
                                    }]),
                                )?;
                            }
                        }
                    }
                } else {
                    p::call(&add, Args::from([p::re::escape(Args::from([c.clone()]))?]))?;
                }
            }
        }
    }
    if !p::eq(&i, &n)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    inp = res.clone();
    res = Val::list(vec![]);
    add = p::attr(&res, S::append)?;
    let t24_ = Val::Int(0i64);
    let t25_ = Val::Int(p::len(&inp)?);
    i = t24_;
    n = t25_;
    'l26_: while (p::lt(&i, &n)? && !p::same(&p::getitem(&inp, &i)?, &STAR)) {
        p::call(&add, Args::from([p::getitem(&inp, &i)?]))?;
        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
    }
    'l27_: while p::lt(&i, &n)? {
        if !p::same(&p::getitem(&inp, &i)?, &STAR) {
            return Err(p::exc(T::AssertionError, ""));
        }
        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        if p::eq(&i, &n)? {
            p::call(&add, Args::from([__k(17)]))?;
            break 'l27_;
        }
        if !!p::same(&p::getitem(&inp, &i)?, &STAR) {
            return Err(p::exc(T::AssertionError, ""));
        }
        fixed = Val::list(vec![]);
        'l28_: while (p::lt(&i, &n)? && !p::same(&p::getitem(&inp, &i)?, &STAR)) {
            p::call_method(&fixed, S::append, Args::from([p::getitem(&inp, &i)?]))?;
            p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
        }
        fixed = p::strs::join("", &fixed)?;
        if p::eq(&i, &n)? {
            p::call(&add, Args::from([__k(17)]))?;
            p::call(&add, Args::from([fixed.clone()]))?;
        } else {
            p::call(
                &add,
                Args::from([{
                    let mut s29_ = String::new();
                    s29_.push_str("(?>.*?");
                    p::piece(&mut s29_, &fixed, ' ', "")?;
                    s29_.push_str(")");
                    Val::str(s29_)
                }]),
            )?;
        }
    }
    if !p::eq(&i, &n)? {
        return Err(p::exc(T::AssertionError, ""));
    }
    res = p::strs::join("", &res)?;
    return Ok({
        let mut s30_ = String::new();
        s30_.push_str("(?s:");
        p::piece(&mut s30_, &res, ' ', "")?;
        s30_.push_str(")\\Z");
        Val::str(s30_)
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn translate__v(a: &mut [Val]) -> R {
    translate(std::mem::take(&mut a[0]))
}
static translate__D: p::FnDef =
    p::FnDef { name: "translate", qualname: "translate", module: __NAME, params: &[(S::pat, p::Kind::Normal)] };
pub fn translate__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&translate__D, translate__v, vec![]))
}

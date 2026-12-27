//! `genericpath`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "genericpath";
fn __part0() -> R<()> {
    __set(
        0,
        Val::list(vec![
            __k(0),
            __k(1),
            __k(2),
            __k(3),
            __k(4),
            __k(5),
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            __k(12),
        ]),
    );
    __set(1, {
        let mut ns = p::Namespace::default();
        ns.set(S::__repr__, p::Func::plain(&ALLOW_MISSING___repr___25__D, ALLOW_MISSING___repr___25__v, vec![]));
        ns.set(S::__reduce__, p::Func::plain(&ALLOW_MISSING___reduce___26__D, ALLOW_MISSING___reduce___26__v, vec![]));
        let made = p::build_class("ALLOW_MISSING", "ALLOW_MISSING", __NAME, vec![], ns)?;
        made
    });
    __set(1, p::call1(&p::attr(&__k(20), S::__new__)?, __g(1)?)?);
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
pub fn g__ALLOW_MISSING() -> R {
    __g(1)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "stat" => p::os::stat_::module(),
        "exists" => exists__f(),
        "isfile" => isfile__f(),
        "isdir" => isdir__f(),
        "islink" => islink__f(),
        "getsize" => getsize__f(),
        "getmtime" => getmtime__f(),
        "getatime" => getatime__f(),
        "getctime" => getctime__f(),
        "commonprefix" => commonprefix__f(),
        "samestat" => samestat__f(),
        "samefile" => samefile__f(),
        "sameopenfile" => sameopenfile__f(),
        "_splitext" => _splitext__f(),
        "_check_arg_types" => _check_arg_types__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(16); static __K: p::Globals = p::Globals::new(21); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("commonprefix"),
    || Val::str("exists"),
    || Val::str("getatime"),
    || Val::str("getctime"),
    || Val::str("getmtime"),
    || Val::str("getsize"),
    || Val::str("isdir"),
    || Val::str("isfile"),
    || Val::str("islink"),
    || Val::str("samefile"),
    || Val::str("sameopenfile"),
    || Val::str("samestat"),
    || Val::str("ALLOW_MISSING"),
    || Val::str(""),
    || p::tval(T::List),
    || p::tval(T::Tuple),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::native_attr(&p::os::module(), S::fspath),
    || Val::str("Can't mix strings and bytes in path components"),
    || Val::str("os.path.ALLOW_MISSING"),
    || p::tval(T::Object),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "ALLOW_MISSING",
    "exists",
    "isfile",
    "isdir",
    "islink",
    "getsize",
    "getmtime",
    "getatime",
    "getctime",
    "commonprefix",
    "samestat",
    "samefile",
    "sameopenfile",
    "_splitext",
    "_check_arg_types",
];
pub fn exists(mut path: Val) -> R {
    let r2_: R<()> = 'try1_: {
        p::t!('try1_, p::os::stat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if (e3_.is(T::OSError) || e3_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e3_);
            }
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn exists__v(a: &mut [Val]) -> R {
    exists(std::mem::take(&mut a[0]))
}
static exists__D: p::FnDef =
    p::FnDef { name: "exists", qualname: "exists", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn exists__f() -> Val {
    p::cached(&__G, 2, || p::Func::plain(&exists__D, exists__v, vec![]))
}
pub fn isfile(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let r5_: R<()> = 'try4_: {
        st = p::t!('try4_, p::os::stat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if (e6_.is(T::OSError) || e6_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e6_);
            }
        }
    }
    return Ok(p::os::stat_::S_ISREG(Args::from([p::attr(&st, S::st_mode)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isfile__v(a: &mut [Val]) -> R {
    isfile(std::mem::take(&mut a[0]))
}
static isfile__D: p::FnDef =
    p::FnDef { name: "isfile", qualname: "isfile", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn isfile__f() -> Val {
    p::cached(&__G, 3, || p::Func::plain(&isfile__D, isfile__v, vec![]))
}
pub fn isdir(mut s: Val) -> R {
    let mut st = Val::Unbound;
    let r8_: R<()> = 'try7_: {
        st = p::t!('try7_, p::os::stat(Args::from([s.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r8_ {
        Ok(()) => {}
        Err(e9_) => {
            if (e9_.is(T::OSError) || e9_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e9_);
            }
        }
    }
    return Ok(p::os::stat_::S_ISDIR(Args::from([p::attr(&st, S::st_mode)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isdir__v(a: &mut [Val]) -> R {
    isdir(std::mem::take(&mut a[0]))
}
static isdir__D: p::FnDef =
    p::FnDef { name: "isdir", qualname: "isdir", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn isdir__f() -> Val {
    p::cached(&__G, 4, || p::Func::plain(&isdir__D, isdir__v, vec![]))
}
pub fn islink(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let r11_: R<()> = 'try10_: {
        st = p::t!('try10_, p::os::lstat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r11_ {
        Ok(()) => {}
        Err(e12_) => {
            if (e12_.is(T::OSError) || e12_.is(T::ValueError) || e12_.is(T::AttributeError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e12_);
            }
        }
    }
    return Ok(p::os::stat_::S_ISLNK(Args::from([p::attr(&st, S::st_mode)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn islink__v(a: &mut [Val]) -> R {
    islink(std::mem::take(&mut a[0]))
}
static islink__D: p::FnDef =
    p::FnDef { name: "islink", qualname: "islink", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn islink__f() -> Val {
    p::cached(&__G, 5, || p::Func::plain(&islink__D, islink__v, vec![]))
}
pub fn getsize(mut filename: Val) -> R {
    return Ok(p::attr(&p::os::stat(Args::from([filename.clone()]))?, S::st_size)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getsize__v(a: &mut [Val]) -> R {
    getsize(std::mem::take(&mut a[0]))
}
static getsize__D: p::FnDef =
    p::FnDef { name: "getsize", qualname: "getsize", module: __NAME, params: &[(S::filename, p::Kind::Normal)] };
pub fn getsize__f() -> Val {
    p::cached(&__G, 6, || p::Func::plain(&getsize__D, getsize__v, vec![]))
}
pub fn getmtime(mut filename: Val) -> R {
    return Ok(p::attr(&p::os::stat(Args::from([filename.clone()]))?, S::st_mtime)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getmtime__v(a: &mut [Val]) -> R {
    getmtime(std::mem::take(&mut a[0]))
}
static getmtime__D: p::FnDef =
    p::FnDef { name: "getmtime", qualname: "getmtime", module: __NAME, params: &[(S::filename, p::Kind::Normal)] };
pub fn getmtime__f() -> Val {
    p::cached(&__G, 7, || p::Func::plain(&getmtime__D, getmtime__v, vec![]))
}
pub fn getatime(mut filename: Val) -> R {
    return Ok(p::attr(&p::os::stat(Args::from([filename.clone()]))?, S::st_atime)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getatime__v(a: &mut [Val]) -> R {
    getatime(std::mem::take(&mut a[0]))
}
static getatime__D: p::FnDef =
    p::FnDef { name: "getatime", qualname: "getatime", module: __NAME, params: &[(S::filename, p::Kind::Normal)] };
pub fn getatime__f() -> Val {
    p::cached(&__G, 8, || p::Func::plain(&getatime__D, getatime__v, vec![]))
}
pub fn getctime(mut filename: Val) -> R {
    return Ok(p::attr(&p::os::stat(Args::from([filename.clone()]))?, S::st_ctime)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn getctime__v(a: &mut [Val]) -> R {
    getctime(std::mem::take(&mut a[0]))
}
static getctime__D: p::FnDef =
    p::FnDef { name: "getctime", qualname: "getctime", module: __NAME, params: &[(S::filename, p::Kind::Normal)] };
pub fn getctime__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&getctime__D, getctime__v, vec![]))
}
pub fn commonprefix(mut m: Val) -> R {
    let mut s1 = Val::Unbound;
    let mut s2 = Val::Unbound;
    let mut i = Val::Unbound;
    let mut c = Val::Unbound;
    if !p::truthy(&m)? {
        return Ok(__k(13));
    }
    if !p::isinstance(&p::at(&m, 0i64)?, &Val::tuple([__k(14), __k(15)]))? {
        m = p::construct(T::Tuple, Args::from([p::call(&__k(16), Args::from([__k(17), m.clone()]))?]))?;
    }
    s1 = p::builtins::min(Args::from([m.clone()]))?;
    s2 = p::builtins::max(Args::from([m.clone()]))?;
    let mut it13_ = p::builtins::enumerate(&s1, &Val::Unbound)?;
    'l15_: while let Some(t14_) = it13_.next()? {
        let [t16_, t17_] = p::unpack::<2>(&t14_)?;
        i = t16_;
        c = t17_;
        if p::ne(&c, &p::getitem(&s2, &i)?)? {
            return Ok(p::slice(&s1, &Val::None, &i, &Val::None)?);
        }
    }
    return Ok(s1.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn commonprefix__v(a: &mut [Val]) -> R {
    commonprefix(std::mem::take(&mut a[0]))
}
static commonprefix__D: p::FnDef =
    p::FnDef { name: "commonprefix", qualname: "commonprefix", module: __NAME, params: &[(S::m, p::Kind::Normal)] };
pub fn commonprefix__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&commonprefix__D, commonprefix__v, vec![]))
}
pub fn samestat(mut s1: Val, mut s2: Val) -> R {
    return Ok({
        let t18_ = p::eq_v(&p::attr(&s1, S::st_ino)?, &p::attr(&s2, S::st_ino)?)?;
        if p::truthy(&t18_)? { p::eq_v(&p::attr(&s1, S::st_dev)?, &p::attr(&s2, S::st_dev)?)? } else { t18_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn samestat__v(a: &mut [Val]) -> R {
    samestat(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static samestat__D: p::FnDef = p::FnDef {
    name: "samestat",
    qualname: "samestat",
    module: __NAME,
    params: &[(S::s1, p::Kind::Normal), (S::s2, p::Kind::Normal)],
};
pub fn samestat__f() -> Val {
    p::cached(&__G, 11, || p::Func::plain(&samestat__D, samestat__v, vec![]))
}
pub fn samefile(mut f1: Val, mut f2: Val) -> R {
    let mut s1 = Val::Unbound;
    let mut s2 = Val::Unbound;
    s1 = p::os::stat(Args::from([f1.clone()]))?;
    s2 = p::os::stat(Args::from([f2.clone()]))?;
    return Ok(samestat(s1.clone(), s2.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn samefile__v(a: &mut [Val]) -> R {
    samefile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static samefile__D: p::FnDef = p::FnDef {
    name: "samefile",
    qualname: "samefile",
    module: __NAME,
    params: &[(S::f1, p::Kind::Normal), (S::f2, p::Kind::Normal)],
};
pub fn samefile__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&samefile__D, samefile__v, vec![]))
}
pub fn sameopenfile(mut fp1: Val, mut fp2: Val) -> R {
    let mut s1 = Val::Unbound;
    let mut s2 = Val::Unbound;
    s1 = p::os::fstat(Args::from([fp1.clone()]))?;
    s2 = p::os::fstat(Args::from([fp2.clone()]))?;
    return Ok(samestat(s1.clone(), s2.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn sameopenfile__v(a: &mut [Val]) -> R {
    sameopenfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static sameopenfile__D: p::FnDef = p::FnDef {
    name: "sameopenfile",
    qualname: "sameopenfile",
    module: __NAME,
    params: &[(S::fp1, p::Kind::Normal), (S::fp2, p::Kind::Normal)],
};
pub fn sameopenfile__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&sameopenfile__D, sameopenfile__v, vec![]))
}
pub fn _splitext(mut p_: Val, mut sep: Val, mut altsep: Val, mut extsep: Val) -> R {
    let mut sepIndex = Val::Unbound;
    let mut altsepIndex = Val::Unbound;
    let mut dotIndex = Val::Unbound;
    let mut filenameIndex = Val::Unbound;
    sepIndex = p::call_method(&p_, S::rfind, Args::from([sep.clone()]))?;
    if p::truthy(&altsep)? {
        altsepIndex = p::call_method(&p_, S::rfind, Args::from([altsep.clone()]))?;
        sepIndex = p::builtins::max2(sepIndex.clone(), altsepIndex.clone())?;
    }
    dotIndex = p::call_method(&p_, S::rfind, Args::from([extsep.clone()]))?;
    if p::gt(&dotIndex, &sepIndex)? {
        filenameIndex = p::add(&sepIndex, 1i64)?;
        'l19_: while p::lt(&filenameIndex, &dotIndex)? {
            if p::ne(&p::slice(&p_, &filenameIndex, &p::add(&filenameIndex, 1i64)?, &Val::None)?, &extsep)? {
                return Ok(Val::tuple([
                    p::slice(&p_, &Val::None, &dotIndex, &Val::None)?,
                    p::slice(&p_, &dotIndex, &Val::None, &Val::None)?,
                ]));
            }
            p::augment(p::Op::Add, Val::Int(1i64), &mut filenameIndex)?;
        }
    }
    return Ok(Val::tuple([p_.clone(), p::slice(&p_, &Val::None, &Val::Int(0i64), &Val::None)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _splitext__v(a: &mut [Val]) -> R {
    _splitext(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _splitext__D: p::FnDef = p::FnDef {
    name: "_splitext",
    qualname: "_splitext",
    module: __NAME,
    params: &[
        (S::p, p::Kind::Normal),
        (S::sep, p::Kind::Normal),
        (S::altsep, p::Kind::Normal),
        (S::extsep, p::Kind::Normal),
    ],
};
pub fn _splitext__f() -> Val {
    p::cached(&__G, 14, || p::Func::plain(&_splitext__D, _splitext__v, vec![]))
}
pub fn _check_arg_types(mut funcname: Val, mut args: Val) -> R {
    let mut hasstr = Val::Unbound;
    let mut hasbytes = Val::Unbound;
    let mut s = Val::Unbound;
    let t20_ = Val::Bool(false);
    hasstr = t20_.clone();
    hasbytes = t20_;
    let mut it21_ = p::iter(&args)?;
    'l23_: while let Some(t22_) = it21_.next()? {
        s = t22_;
        if p::is_a(&s, T::Str) {
            hasstr = Val::Bool(true);
        } else {
            if p::is_a(&s, T::Bytes) {
                hasbytes = Val::Bool(true);
            } else {
                {
                    let e = p::raised_from(
                        p::construct(
                            T::TypeError,
                            Args::from([{
                                let mut s24_ = String::new();
                                p::piece(&mut s24_, &funcname, ' ', "")?;
                                s24_.push_str("() argument must be str, bytes, or os.PathLike object, not ");
                                p::piece(&mut s24_, &p::attr(&p::attr(&s, S::__class__)?, S::__name__)?, 'r', "")?;
                                Val::str(s24_)
                            }]),
                        )?,
                        Val::None,
                    );
                    return Err(e);
                }
            }
        }
    }
    if (p::truthy(&hasstr)? && p::truthy(&hasbytes)?) {
        {
            let e = p::raised_from(p::construct(T::TypeError, Args::from([__k(18)]))?, Val::None);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_arg_types__v(a: &mut [Val]) -> R {
    _check_arg_types(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _check_arg_types__D: p::FnDef = p::FnDef {
    name: "_check_arg_types",
    qualname: "_check_arg_types",
    module: __NAME,
    params: &[(S::funcname, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn _check_arg_types__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&_check_arg_types__D, _check_arg_types__v, vec![]))
}
pub fn ALLOW_MISSING___repr___25(mut self_: Val) -> R {
    return Ok(__k(19));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ALLOW_MISSING___repr___25__v(a: &mut [Val]) -> R {
    ALLOW_MISSING___repr___25(std::mem::take(&mut a[0]))
}
static ALLOW_MISSING___repr___25__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "ALLOW_MISSING.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn ALLOW_MISSING___reduce___26(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ALLOW_MISSING___reduce___26__v(a: &mut [Val]) -> R {
    ALLOW_MISSING___reduce___26(std::mem::take(&mut a[0]))
}
static ALLOW_MISSING___reduce___26__D: p::FnDef = p::FnDef {
    name: "__reduce__",
    qualname: "ALLOW_MISSING.__reduce__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};

//! `posixpath`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "posixpath";
fn __part0() -> R<()> {
    __set(0, __k(0));
    __set(1, __k(1));
    __set(2, __k(0));
    __set(3, __k(2));
    __set(4, __k(3));
    __set(5, __k(4));
    __set(6, Val::None);
    __set(7, __k(5));
    crate::genericpath::__init()?;
    crate::genericpath::__init()?;
    __set(
        8,
        Val::list(vec![
            __k(6),
            __k(7),
            __k(8),
            __k(9),
            __k(10),
            __k(11),
            __k(12),
            __k(13),
            __k(14),
            __k(15),
            __k(16),
            __k(17),
            __k(18),
            __k(19),
            __k(20),
            __k(21),
            __k(22),
            __k(23),
            __k(24),
            __k(25),
            __k(26),
            __k(27),
            __k(28),
            __k(29),
            __k(30),
            __k(31),
            __k(32),
            __k(33),
            __k(34),
            __k(35),
            __k(36),
            __k(37),
            __k(38),
            __k(39),
            __k(40),
            __k(41),
            __k(42),
            __k(43),
            __k(44),
            __k(45),
            __k(46),
        ]),
    );
    let t10_ = p::attr(&crate::genericpath::_splitext__f(), S::__doc__)?;
    p::set_attr(&splitext__f(), S::__doc__, t10_)?;
    __set(9, __k(60));
    __set(10, Val::None);
    __set(11, Val::None);
    let r38_: R<()> = 'try37_: {
        __set(12, __k(67));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r38_ {
        Ok(()) => {}
        Err(e39_) => {
            if e39_.is(T::ImportError) {
                __set(12, p::Func::plain(&normpath_40__D, normpath_40__v, vec![]));
            } else {
                return Err(e39_);
            }
        }
    }
    __set(13, p::eq_v(&__k(59), &__k(72))?);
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
pub fn g__curdir() -> R {
    __g(0)
}
pub fn g__pardir() -> R {
    __g(1)
}
pub fn g__extsep() -> R {
    __g(2)
}
pub fn g__sep() -> R {
    __g(3)
}
pub fn g__pathsep() -> R {
    __g(4)
}
pub fn g__defpath() -> R {
    __g(5)
}
pub fn g__altsep() -> R {
    __g(6)
}
pub fn g__devnull() -> R {
    __g(7)
}
pub fn g____all__() -> R {
    __g(8)
}
pub fn g___varpattern() -> R {
    __g(9)
}
pub fn g___varsub() -> R {
    __g(10)
}
pub fn g___varsubb() -> R {
    __g(11)
}
pub fn g__normpath() -> R {
    __g(12)
}
pub fn g__supports_unicode_filenames() -> R {
    __g(13)
}
pub fn g__ALLOW_MISSING() -> R {
    __g(14)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "sys" => p::os::sys::module(),
        "stat" => p::os::stat_::module(),
        "genericpath" => crate::genericpath::module(),
        "_get_sep" => _get_sep__f(),
        "normcase" => normcase__f(),
        "isabs" => isabs__f(),
        "join" => join__f(),
        "split" => split__f(),
        "splitext" => splitext__f(),
        "splitdrive" => splitdrive__f(),
        "splitroot" => splitroot__f(),
        "basename" => basename__f(),
        "dirname" => dirname__f(),
        "isjunction" => isjunction__f(),
        "lexists" => lexists__f(),
        "ismount" => ismount__f(),
        "expanduser" => expanduser__f(),
        "expandvars" => expandvars__f(),
        "abspath" => abspath__f(),
        "realpath" => realpath__f(),
        "_joinrealpath" => _joinrealpath__f(),
        "relpath" => relpath__f(),
        "commonpath" => commonpath__f(),
        "commonprefix" => crate::genericpath::commonprefix__f(),
        "exists" => crate::genericpath::exists__f(),
        "getatime" => crate::genericpath::getatime__f(),
        "getctime" => crate::genericpath::getctime__f(),
        "getmtime" => crate::genericpath::getmtime__f(),
        "getsize" => crate::genericpath::getsize__f(),
        "isdir" => crate::genericpath::isdir__f(),
        "isfile" => crate::genericpath::isfile__f(),
        "islink" => crate::genericpath::islink__f(),
        "samefile" => crate::genericpath::samefile__f(),
        "sameopenfile" => crate::genericpath::sameopenfile__f(),
        "samestat" => crate::genericpath::samestat__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(35); static __K: p::Globals = p::Globals::new(76); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("."),
    || Val::str(".."),
    || Val::str("/"),
    || Val::str(":"),
    || Val::str("/bin:/usr/bin"),
    || Val::str("/dev/null"),
    || Val::str("normcase"),
    || Val::str("isabs"),
    || Val::str("join"),
    || Val::str("splitdrive"),
    || Val::str("splitroot"),
    || Val::str("split"),
    || Val::str("splitext"),
    || Val::str("basename"),
    || Val::str("dirname"),
    || Val::str("commonprefix"),
    || Val::str("getsize"),
    || Val::str("getmtime"),
    || Val::str("getatime"),
    || Val::str("getctime"),
    || Val::str("islink"),
    || Val::str("exists"),
    || Val::str("lexists"),
    || Val::str("isdir"),
    || Val::str("isfile"),
    || Val::str("ismount"),
    || Val::str("expanduser"),
    || Val::str("expandvars"),
    || Val::str("normpath"),
    || Val::str("abspath"),
    || Val::str("samefile"),
    || Val::str("sameopenfile"),
    || Val::str("samestat"),
    || Val::str("curdir"),
    || Val::str("pardir"),
    || Val::str("sep"),
    || Val::str("pathsep"),
    || Val::str("defpath"),
    || Val::str("altsep"),
    || Val::str("extsep"),
    || Val::str("devnull"),
    || Val::str("realpath"),
    || Val::str("supports_unicode_filenames"),
    || Val::str("relpath"),
    || Val::str("commonpath"),
    || Val::str("isjunction"),
    || Val::str("ALLOW_MISSING"),
    || Val::bytes(b"/"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::native_attr(&p::os::module(), S::fspath),
    || Val::bytes(b"."),
    || Val::bytes(b""),
    || Val::str(""),
    || Val::bytes(b".."),
    || Val::bytes(b"~"),
    || Val::str("~"),
    || p::native_attr(&p::os::module(), S::environ),
    || Val::str("HOME"),
    || p::stub("pwd"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::str("\\$(\\w+|\\{[^}]*\\}?)"),
    || Val::bytes(b"$"),
    || Val::bytes(b"{"),
    || Val::bytes(b"}"),
    || Val::str("$"),
    || Val::str("{"),
    || Val::str("}"),
    || p::native_attr(&p::os::module(), S::_path_normpath),
    || p::native_attr(&p::os::module(), S::getcwd),
    || p::tval(T::FileNotFoundError),
    || Val::tuple([]),
    || p::tval(T::OSError),
    || Val::str("darwin"),
    || Val::str("no path specified"),
    || Val::str("commonpath() arg is an empty sequence"),
    || Val::str("Can't mix absolute and relative paths"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "curdir",
    "pardir",
    "extsep",
    "sep",
    "pathsep",
    "defpath",
    "altsep",
    "devnull",
    "__all__",
    "_varpattern",
    "_varsub",
    "_varsubb",
    "normpath",
    "supports_unicode_filenames",
    "ALLOW_MISSING",
    "_get_sep",
    "normcase",
    "isabs",
    "join",
    "split",
    "splitext",
    "splitdrive",
    "splitroot",
    "basename",
    "dirname",
    "isjunction",
    "lexists",
    "ismount",
    "expanduser",
    "expandvars",
    "abspath",
    "realpath",
    "_joinrealpath",
    "relpath",
    "commonpath",
];
pub fn _get_sep(mut path: Val) -> R {
    if p::is_a(&path, T::Bytes) {
        return Ok(__k(47));
    } else {
        return Ok(__k(2));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_sep__v(a: &mut [Val]) -> R {
    _get_sep(std::mem::take(&mut a[0]))
}
static _get_sep__D: p::FnDef =
    p::FnDef { name: "_get_sep", qualname: "_get_sep", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _get_sep__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&_get_sep__D, _get_sep__v, vec![]))
}
pub fn normcase(mut s: Val) -> R {
    return Ok(p::os::fspath(Args::from([s.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn normcase__v(a: &mut [Val]) -> R {
    normcase(std::mem::take(&mut a[0]))
}
static normcase__D: p::FnDef =
    p::FnDef { name: "normcase", qualname: "normcase", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn normcase__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&normcase__D, normcase__v, vec![]))
}
pub fn isabs(mut s: Val) -> R {
    let mut sep = Val::Unbound;
    s = p::os::fspath(Args::from([s.clone()]))?;
    sep = _get_sep(s.clone())?;
    return Ok(p::call_method(&s, S::startswith, Args::from([sep.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isabs__v(a: &mut [Val]) -> R {
    isabs(std::mem::take(&mut a[0]))
}
static isabs__D: p::FnDef =
    p::FnDef { name: "isabs", qualname: "isabs", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn isabs__f() -> Val {
    p::cached(&__G, 17, || p::Func::plain(&isabs__D, isabs__v, vec![]))
}
pub fn join(mut a: Val, mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut path = Val::Unbound;
    let mut b = Val::Unbound;
    a = p::os::fspath(Args::from([a.clone()]))?;
    sep = _get_sep(a.clone())?;
    path = a.clone();
    let r2_: R<()> = 'try1_: {
        if !p::t!('try1_, p::truthy(&p_)) {
            p::t!('try1_, p::add(&p::t!('try1_, p::slice(&path, &Val::None, &Val::Int(0i64), &Val::None)), &sep));
        }
        let mut it4_ = p::t!('try1_, p::iter(&p::t!('try1_, p::call(&__k(48), Args::from([__k(49), p_.clone()])))));
        'l6_: while let Some(t5_) = p::t!('try1_, it4_.next()) {
            b = t5_;
            if p::t!('try1_, p::truthy(&p::t!('try1_, p::call_method(&b, S::startswith, Args::from([sep.clone()]))))) {
                path = b.clone();
            } else {
                if (!p::t!('try1_, p::truthy(&path))
                    || p::t!('try1_, p::truthy(&p::t!('try1_, p::call_method(&path, S::endswith, Args::from([sep.clone()]))))))
                {
                    p::t!('try1_, p::augment(p::Op::Add, b.clone(), &mut path));
                } else {
                    p::t!('try1_, p::augment(p::Op::Add, p::t!('try1_, p::add(&sep, &b)), &mut path));
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if (e3_.is(T::TypeError) || e3_.is(T::AttributeError) || e3_.matches(&p::no_name("BytesWarning")?)?) {
                p::call(&crate::genericpath::_check_arg_types__f(), {
                    let mut a7_ = Args::default();
                    a7_.push(__k(8));
                    a7_.push(a.clone());
                    a7_.extend(&p_)?;
                    a7_
                })?;
                return Err(e3_.clone());
            } else {
                return Err(e3_);
            }
        }
    }
    return Ok(path.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn join__v(a: &mut [Val]) -> R {
    join(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static join__D: p::FnDef = p::FnDef {
    name: "join",
    qualname: "join",
    module: __NAME,
    params: &[(S::a, p::Kind::Normal), (S::p, p::Kind::Rest)],
};
pub fn join__f() -> Val {
    p::cached(&__G, 18, || p::Func::plain(&join__D, join__v, vec![]))
}
pub fn split(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut i = Val::Unbound;
    let mut head = Val::Unbound;
    let mut tail = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    sep = _get_sep(p_.clone())?;
    i = p::add(&p::call_method(&p_, S::rfind, Args::from([sep.clone()]))?, 1i64)?;
    let t8_ = p::slice(&p_, &Val::None, &i, &Val::None)?;
    let t9_ = p::slice(&p_, &i, &Val::None, &Val::None)?;
    head = t8_;
    tail = t9_;
    if (p::truthy(&head)? && p::ne(&head, &p::mul(&sep, p::len(&head)?)?)?) {
        head = p::call_method(&head, S::rstrip, Args::from([sep.clone()]))?;
    }
    return Ok(Val::tuple([head.clone(), tail.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn split__v(a: &mut [Val]) -> R {
    split(std::mem::take(&mut a[0]))
}
static split__D: p::FnDef =
    p::FnDef { name: "split", qualname: "split", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn split__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&split__D, split__v, vec![]))
}
pub fn splitext(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut extsep = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    if p::is_a(&p_, T::Bytes) {
        sep = __k(47);
        extsep = __k(50);
    } else {
        sep = __k(2);
        extsep = __k(0);
    }
    return Ok(crate::genericpath::_splitext(p_.clone(), sep.clone(), Val::None, extsep.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitext__v(a: &mut [Val]) -> R {
    splitext(std::mem::take(&mut a[0]))
}
static splitext__D: p::FnDef =
    p::FnDef { name: "splitext", qualname: "splitext", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn splitext__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&splitext__D, splitext__v, vec![]))
}
pub fn splitdrive(mut p_: Val) -> R {
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    return Ok(Val::tuple([p::slice(&p_, &Val::None, &Val::Int(0i64), &Val::None)?, p_.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitdrive__v(a: &mut [Val]) -> R {
    splitdrive(std::mem::take(&mut a[0]))
}
static splitdrive__D: p::FnDef =
    p::FnDef { name: "splitdrive", qualname: "splitdrive", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn splitdrive__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&splitdrive__D, splitdrive__v, vec![]))
}
pub fn splitroot(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut empty = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    if p::is_a(&p_, T::Bytes) {
        sep = __k(47);
        empty = __k(51);
    } else {
        sep = __k(2);
        empty = __k(52);
    }
    if p::ne(&p::slice(&p_, &Val::None, &Val::Int(1i64), &Val::None)?, &sep)? {
        return Ok(Val::tuple([empty.clone(), empty.clone(), p_.clone()]));
    } else {
        if (p::ne(&p::slice(&p_, &Val::Int(1i64), &Val::Int(2i64), &Val::None)?, &sep)?
            || p::eq(&p::slice(&p_, &Val::Int(2i64), &Val::Int(3i64), &Val::None)?, &sep)?)
        {
            return Ok(Val::tuple([
                empty.clone(),
                sep.clone(),
                p::slice(&p_, &Val::Int(1i64), &Val::None, &Val::None)?,
            ]));
        } else {
            return Ok(Val::tuple([
                empty.clone(),
                p::slice(&p_, &Val::None, &Val::Int(2i64), &Val::None)?,
                p::slice(&p_, &Val::Int(2i64), &Val::None, &Val::None)?,
            ]));
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitroot__v(a: &mut [Val]) -> R {
    splitroot(std::mem::take(&mut a[0]))
}
static splitroot__D: p::FnDef =
    p::FnDef { name: "splitroot", qualname: "splitroot", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn splitroot__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&splitroot__D, splitroot__v, vec![]))
}
pub fn basename(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut i = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    sep = _get_sep(p_.clone())?;
    i = p::add(&p::call_method(&p_, S::rfind, Args::from([sep.clone()]))?, 1i64)?;
    return Ok(p::slice(&p_, &i, &Val::None, &Val::None)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn basename__v(a: &mut [Val]) -> R {
    basename(std::mem::take(&mut a[0]))
}
static basename__D: p::FnDef =
    p::FnDef { name: "basename", qualname: "basename", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn basename__f() -> Val {
    p::cached(&__G, 23, || p::Func::plain(&basename__D, basename__v, vec![]))
}
pub fn dirname(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut i = Val::Unbound;
    let mut head = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    sep = _get_sep(p_.clone())?;
    i = p::add(&p::call_method(&p_, S::rfind, Args::from([sep.clone()]))?, 1i64)?;
    head = p::slice(&p_, &Val::None, &i, &Val::None)?;
    if (p::truthy(&head)? && p::ne(&head, &p::mul(&sep, p::len(&head)?)?)?) {
        head = p::call_method(&head, S::rstrip, Args::from([sep.clone()]))?;
    }
    return Ok(head.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn dirname__v(a: &mut [Val]) -> R {
    dirname(std::mem::take(&mut a[0]))
}
static dirname__D: p::FnDef =
    p::FnDef { name: "dirname", qualname: "dirname", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn dirname__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&dirname__D, dirname__v, vec![]))
}
pub fn isjunction(mut path: Val) -> R {
    p::os::fspath(Args::from([path.clone()]))?;
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isjunction__v(a: &mut [Val]) -> R {
    isjunction(std::mem::take(&mut a[0]))
}
static isjunction__D: p::FnDef =
    p::FnDef { name: "isjunction", qualname: "isjunction", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn isjunction__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&isjunction__D, isjunction__v, vec![]))
}
pub fn lexists(mut path: Val) -> R {
    let r12_: R<()> = 'try11_: {
        p::t!('try11_, p::os::lstat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r12_ {
        Ok(()) => {}
        Err(e13_) => {
            if (e13_.is(T::OSError) || e13_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e13_);
            }
        }
    }
    return Ok(Val::Bool(true));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn lexists__v(a: &mut [Val]) -> R {
    lexists(std::mem::take(&mut a[0]))
}
static lexists__D: p::FnDef =
    p::FnDef { name: "lexists", qualname: "lexists", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn lexists__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&lexists__D, lexists__v, vec![]))
}
pub fn ismount(mut path: Val) -> R {
    let mut s1 = Val::Unbound;
    let mut parent = Val::Unbound;
    let mut s2 = Val::Unbound;
    let mut dev1 = Val::Unbound;
    let mut dev2 = Val::Unbound;
    let mut ino1 = Val::Unbound;
    let mut ino2 = Val::Unbound;
    let r15_: R<()> = 'try14_: {
        s1 = p::t!('try14_, p::os::lstat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r15_ {
        Ok(()) => {
            if p::truthy(&p::os::stat_::S_ISLNK(Args::from([p::attr(&s1, S::st_mode)?]))?)? {
                return Ok(Val::Bool(false));
            }
        }
        Err(e16_) => {
            if (e16_.is(T::OSError) || e16_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e16_);
            }
        }
    }
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        parent = join(path.clone(), Val::tuple(vec![__k(53)]))?;
    } else {
        parent = join(path.clone(), Val::tuple(vec![__k(1)]))?;
    }
    parent = realpath(parent.clone(), Val::Bool(false))?;
    let r18_: R<()> = 'try17_: {
        s2 = p::t!('try17_, p::os::lstat(Args::from([parent.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r18_ {
        Ok(()) => {}
        Err(e19_) => {
            if (e19_.is(T::OSError) || e19_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e19_);
            }
        }
    }
    dev1 = p::attr(&s1, S::st_dev)?;
    dev2 = p::attr(&s2, S::st_dev)?;
    if p::ne(&dev1, &dev2)? {
        return Ok(Val::Bool(true));
    }
    ino1 = p::attr(&s1, S::st_ino)?;
    ino2 = p::attr(&s2, S::st_ino)?;
    if p::eq(&ino1, &ino2)? {
        return Ok(Val::Bool(true));
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ismount__v(a: &mut [Val]) -> R {
    ismount(std::mem::take(&mut a[0]))
}
static ismount__D: p::FnDef =
    p::FnDef { name: "ismount", qualname: "ismount", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn ismount__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&ismount__D, ismount__v, vec![]))
}
pub fn expanduser(mut path: Val) -> R {
    let mut tilde = Val::Unbound;
    let mut sep = Val::Unbound;
    let mut i = Val::Unbound;
    let mut pwd = Val::Unbound;
    let mut userhome = Val::Unbound;
    let mut name = Val::Unbound;
    let mut pwent = Val::Unbound;
    let mut root = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        tilde = __k(54);
    } else {
        tilde = __k(55);
    }
    if !p::truthy(&p::call_method(&path, S::startswith, Args::from([tilde.clone()]))?)? {
        return Ok(path.clone());
    }
    sep = _get_sep(path.clone())?;
    i = p::call_method(&path, S::find, Args::from([sep.clone(), Val::Int(1i64)]))?;
    if p::lt(&i, 0i64)? {
        i = Val::Int(p::len(&path)?);
    }
    if p::eq(&i, 1i64)? {
        if !p::contains(&__k(56), &__k(57))? {
            let r21_: R<()> = 'try20_: {
                pwd = __k(58);
                #[allow(unreachable_code)]
                Ok(())
            };
            match r21_ {
                Ok(()) => {}
                Err(e22_) => {
                    if e22_.is(T::ImportError) {
                        return Ok(path.clone());
                    } else {
                        return Err(e22_);
                    }
                }
            }
            let r24_: R<()> = 'try23_: {
                userhome = p::t!('try23_, p::attr(&p::t!('try23_, p::call_method(&pwd, S::getpwuid, Args::from([p::t!('try23_, p::os::getuid(Args::default()))]))), S::pw_dir));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r24_ {
                Ok(()) => {}
                Err(e25_) => {
                    if e25_.is(T::KeyError) {
                        return Ok(path.clone());
                    } else {
                        return Err(e25_);
                    }
                }
            }
        } else {
            userhome = p::getitem(&__k(56), &__k(57))?;
        }
    } else {
        let r27_: R<()> = 'try26_: {
            pwd = __k(58);
            #[allow(unreachable_code)]
            Ok(())
        };
        match r27_ {
            Ok(()) => {}
            Err(e28_) => {
                if e28_.is(T::ImportError) {
                    return Ok(path.clone());
                } else {
                    return Err(e28_);
                }
            }
        }
        name = p::slice(&path, &Val::Int(1i64), &i, &Val::None)?;
        if p::is_a(&name, T::Bytes) {
            name = p::os::fsdecode(Args::from([name.clone()]))?;
        }
        let r30_: R<()> = 'try29_: {
            pwent = p::t!('try29_, p::call_method(&pwd, S::getpwnam, Args::from([name.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r30_ {
            Ok(()) => {}
            Err(e31_) => {
                if e31_.is(T::KeyError) {
                    return Ok(path.clone());
                } else {
                    return Err(e31_);
                }
            }
        }
        userhome = p::attr(&pwent, S::pw_dir)?;
    }
    if (userhome.is_none() && p::eq_str(&__k(59), "vxworks")?) {
        return Ok(path.clone());
    }
    if p::is_a(&path, T::Bytes) {
        userhome = p::os::fsencode(Args::from([userhome.clone()]))?;
        root = __k(47);
    } else {
        root = __k(2);
    }
    userhome = p::call_method(&userhome, S::rstrip, Args::from([root.clone()]))?;
    return Ok({
        let t32_ = p::add(&userhome, &p::slice(&path, &i, &Val::None, &Val::None)?)?;
        if !p::truthy(&t32_)? { root.clone() } else { t32_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn expanduser__v(a: &mut [Val]) -> R {
    expanduser(std::mem::take(&mut a[0]))
}
static expanduser__D: p::FnDef =
    p::FnDef { name: "expanduser", qualname: "expanduser", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn expanduser__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&expanduser__D, expanduser__v, vec![]))
}
static expandvars_repl_33__D: p::FnDef =
    p::FnDef { name: "repl", qualname: "expandvars.<locals>.repl", module: __NAME, params: &[(S::m, p::Kind::Normal)] };
pub fn expandvars(mut path: Val) -> R {
    let mut re = Val::Unbound;
    let mut sub = Val::Unbound;
    let start = p::Cell::empty();
    let end = p::Cell::empty();
    let environ = p::Cell::empty();
    let mut repl = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        if !p::contains(&path, &__k(61))? {
            return Ok(path.clone());
        }
        if !p::truthy(&__g(11)?)? {
            re = p::re::module();
            __set(
                11,
                p::attr(
                    &p::call_method(
                        &re,
                        S::compile,
                        Args::from([p::call_method(&__g(9)?, S::encode, Args::default())?, p::attr(&re, S::ASCII)?]),
                    )?,
                    S::sub,
                )?,
            );
        }
        sub = __g(11)?;
        start.set(__k(62));
        end.set(__k(63));
        environ.set(p::attr_or(&p::os::module(), S::environb, Val::None)?);
    } else {
        if !p::contains(&path, &__k(64))? {
            return Ok(path.clone());
        }
        if !p::truthy(&__g(10)?)? {
            re = p::re::module();
            __set(
                10,
                p::attr(&p::call_method(&re, S::compile, Args::from([__g(9)?, p::attr(&re, S::ASCII)?]))?, S::sub)?,
            );
        }
        sub = __g(10)?;
        start.set(__k(65));
        end.set(__k(66));
        environ.set(__k(56));
    }
    repl = {
        let end = end.clone();
        let environ = environ.clone();
        let start = start.clone();
        p::Func::closure(
            &expandvars_repl_33__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut end = end.clone();
                let mut environ = environ.clone();
                let mut start = start.clone();
                let mut m = std::mem::take(&mut a__[0]);
                let mut name = Val::Unbound;
                let mut value = Val::Unbound;
                name = p::at(&m, 1i64)?;
                if p::truthy(&p::call_method(&name, S::startswith, Args::from([start.get("start")?]))?)? {
                    if !p::truthy(&p::call_method(&name, S::endswith, Args::from([end.get("end")?]))?)? {
                        return Ok(p::at(&m, 0i64)?);
                    }
                    name = p::slice(&name, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?;
                }
                let r35_: R<()> = 'try34_: {
                    if p::t!('try34_, environ.get("environ")).is_none() {
                        value = p::t!('try34_, p::os::fsencode(Args::from([p::t!('try34_, p::getitem(&__k(56), &p::t!('try34_, p::os::fsdecode(Args::from([name.clone()])))))])));
                    } else {
                        value = p::t!('try34_, p::getitem(&p::t!('try34_, environ.get("environ")), &name));
                    }
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r35_ {
                    Ok(()) => {
                        return Ok(value.clone());
                    }
                    Err(e36_) => {
                        if e36_.is(T::KeyError) {
                            return Ok(p::at(&m, 0i64)?);
                        } else {
                            return Err(e36_);
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(p::call(&sub, Args::from([repl.clone(), path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn expandvars__v(a: &mut [Val]) -> R {
    expandvars(std::mem::take(&mut a[0]))
}
static expandvars__D: p::FnDef =
    p::FnDef { name: "expandvars", qualname: "expandvars", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn expandvars__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&expandvars__D, expandvars__v, vec![]))
}
pub fn normpath_40(mut path: Val) -> R {
    let mut sep = Val::Unbound;
    let mut empty = Val::Unbound;
    let mut dot = Val::Unbound;
    let mut dotdot = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut initial_slashes = Val::Unbound;
    let mut comps = Val::Unbound;
    let mut new_comps = Val::Unbound;
    let mut comp = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        sep = __k(47);
        empty = __k(51);
        dot = __k(50);
        dotdot = __k(53);
    } else {
        sep = __k(2);
        empty = __k(52);
        dot = __k(0);
        dotdot = __k(1);
    }
    if p::eq(&path, &empty)? {
        return Ok(dot.clone());
    }
    let t41_ = splitroot(path.clone())?;
    let [t42_, t43_, t44_] = p::unpack::<3>(&t41_)?;
    __ = t42_;
    initial_slashes = t43_;
    path = t44_;
    comps = p::call_method(&path, S::split, Args::from([sep.clone()]))?;
    new_comps = Val::list(vec![]);
    let mut it45_ = p::iter(&comps)?;
    'l47_: while let Some(t46_) = it45_.next()? {
        comp = t46_;
        if p::contains(&Val::tuple([empty.clone(), dot.clone()]), &comp)? {
            continue 'l47_;
        }
        if (p::ne(&comp, &dotdot)?
            || (!p::truthy(&initial_slashes)? && !p::truthy(&new_comps)?)
            || (p::truthy(&new_comps)? && p::eq(&p::at(&new_comps, (-1i64))?, &dotdot)?))
        {
            p::call_method(&new_comps, S::append, Args::from([comp.clone()]))?;
        } else {
            if p::truthy(&new_comps)? {
                p::call_method(&new_comps, S::pop, Args::default())?;
            }
        }
    }
    comps = new_comps.clone();
    path = p::add(&initial_slashes, &p::call_method(&sep, S::join, Args::from([comps.clone()]))?)?;
    return Ok({
        let t48_ = path.clone();
        if !p::truthy(&t48_)? { dot.clone() } else { t48_ }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn normpath_40__v(a: &mut [Val]) -> R {
    normpath_40(std::mem::take(&mut a[0]))
}
static normpath_40__D: p::FnDef =
    p::FnDef { name: "normpath", qualname: "normpath", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn abspath(mut path: Val) -> R {
    let mut cwd = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if !p::truthy(&isabs(path.clone())?)? {
        if p::is_a(&path, T::Bytes) {
            cwd = p::os::getcwdb(Args::default())?;
        } else {
            cwd = p::os::getcwd(Args::default())?;
        }
        path = join(cwd.clone(), Val::tuple(vec![path.clone()]))?;
    }
    return Ok(p::call(&__g(12)?, Args::from([path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn abspath__v(a: &mut [Val]) -> R {
    abspath(std::mem::take(&mut a[0]))
}
static abspath__D: p::FnDef =
    p::FnDef { name: "abspath", qualname: "abspath", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn abspath__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&abspath__D, abspath__v, vec![]))
}
pub fn realpath(mut filename: Val, mut strict: Val) -> R {
    let mut path = Val::Unbound;
    let mut ok = Val::Unbound;
    filename = p::os::fspath(Args::from([filename.clone()]))?;
    let t49_ = _joinrealpath(
        p::slice(&filename, &Val::None, &Val::Int(0i64), &Val::None)?,
        filename.clone(),
        strict.clone(),
        Val::dict(Default::default()),
    )?;
    let [t50_, t51_] = p::unpack::<2>(&t49_)?;
    path = t50_;
    ok = t51_;
    return Ok(abspath(path.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn realpath__v(a: &mut [Val]) -> R {
    realpath(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static realpath__D: p::FnDef = p::FnDef {
    name: "realpath",
    qualname: "realpath",
    module: __NAME,
    params: &[(S::filename, p::Kind::Normal), (S::strict, p::Kind::KeywordOnly)],
};
pub fn realpath__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&realpath__D, realpath__v, vec![Val::Unbound, Val::Bool(false)]))
}
pub fn _joinrealpath(mut path: Val, mut rest: Val, mut strict: Val, mut seen: Val) -> R {
    let mut sep = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut pardir = Val::Unbound;
    let mut getcwd = Val::Unbound;
    let mut ignored_error = Val::Unbound;
    let mut maxlinks = Val::Unbound;
    let mut name = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut newpath = Val::Unbound;
    let mut st = Val::Unbound;
    let mut is_link = Val::Unbound;
    let mut ok = Val::Unbound;
    if p::is_a(&path, T::Bytes) {
        sep = __k(47);
        curdir = __k(50);
        pardir = __k(53);
    } else {
        sep = __k(2);
        curdir = __k(0);
        pardir = __k(1);
        getcwd = __k(68);
    }
    if p::same(&strict, &crate::genericpath::g__ALLOW_MISSING()?) {
        ignored_error = __k(69);
    } else {
        if p::truthy(&strict)? {
            ignored_error = __k(70);
        } else {
            ignored_error = __k(71);
        }
    }
    maxlinks = Val::None;
    if p::truthy(&isabs(rest.clone())?)? {
        rest = p::slice(&rest, &Val::Int(1i64), &Val::None, &Val::None)?;
        path = sep.clone();
    }
    'l52_: while p::truthy(&rest)? {
        let t53_ = p::call_method(&rest, S::partition, Args::from([sep.clone()]))?;
        let [t54_, t55_, t56_] = p::unpack::<3>(&t53_)?;
        name = t54_;
        __ = t55_;
        rest = t56_;
        if (!p::truthy(&name)? || p::eq(&name, &curdir)?) {
            continue 'l52_;
        }
        if p::eq(&name, &pardir)? {
            if p::truthy(&path)? {
                let t57_ = split(path.clone())?;
                let [t58_, t59_] = p::unpack::<2>(&t57_)?;
                path = t58_;
                name = t59_;
                if p::eq(&name, &pardir)? {
                    path = join(path.clone(), Val::tuple(vec![pardir.clone(), pardir.clone()]))?;
                }
            } else {
                path = pardir.clone();
            }
            continue 'l52_;
        }
        newpath = join(path.clone(), Val::tuple(vec![name.clone()]))?;
        let r61_: R<()> = 'try60_: {
            st = p::t!('try60_, p::os::lstat(Args::from([newpath.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r61_ {
            Ok(()) => {
                is_link = p::os::stat_::S_ISLNK(Args::from([p::attr(&st, S::st_mode)?]))?;
            }
            Err(e62_) => {
                if e62_.matches(&ignored_error)? {
                    is_link = Val::Bool(false);
                } else {
                    return Err(e62_);
                }
            }
        }
        if !p::truthy(&is_link)? {
            path = newpath.clone();
            continue 'l52_;
        }
        if p::contains(&seen, &newpath)? {
            path = p::getitem(&seen, &newpath)?;
            if !path.is_none() {
                continue 'l52_;
            }
            if p::truthy(&strict)? {
                p::os::stat(Args::from([newpath.clone()]))?;
            } else {
                return Ok(Val::tuple([join(newpath.clone(), Val::tuple(vec![rest.clone()]))?, Val::Bool(false)]));
            }
        }
        let t63_ = Val::None;
        p::setitem(&seen, &newpath, t63_)?;
        let t64_ =
            _joinrealpath(path.clone(), p::os::readlink(Args::from([newpath.clone()]))?, strict.clone(), seen.clone())?;
        let [t65_, t66_] = p::unpack::<2>(&t64_)?;
        path = t65_;
        ok = t66_;
        if !p::truthy(&ok)? {
            return Ok(Val::tuple([join(path.clone(), Val::tuple(vec![rest.clone()]))?, Val::Bool(false)]));
        }
        let t67_ = path.clone();
        p::setitem(&seen, &newpath, t67_)?;
    }
    return Ok(Val::tuple([path.clone(), Val::Bool(true)]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _joinrealpath__v(a: &mut [Val]) -> R {
    _joinrealpath(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _joinrealpath__D: p::FnDef = p::FnDef {
    name: "_joinrealpath",
    qualname: "_joinrealpath",
    module: __NAME,
    params: &[
        (S::path, p::Kind::Normal),
        (S::rest, p::Kind::Normal),
        (S::strict, p::Kind::Normal),
        (S::seen, p::Kind::Normal),
    ],
};
pub fn _joinrealpath__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_joinrealpath__D, _joinrealpath__v, vec![]))
}
pub fn relpath(mut path: Val, mut start: Val) -> R {
    let mut curdir = Val::Unbound;
    let mut sep = Val::Unbound;
    let mut pardir = Val::Unbound;
    let mut start_list = Val::Unbound;
    let mut path_list = Val::Unbound;
    let mut i = Val::Unbound;
    let mut rel_list = Val::Unbound;
    if !p::truthy(&path)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(73)]))?);
            return Err(e);
        }
    }
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        curdir = __k(50);
        sep = __k(47);
        pardir = __k(53);
    } else {
        curdir = __k(0);
        sep = __k(2);
        pardir = __k(1);
    }
    if start.is_none() {
        start = curdir.clone();
    } else {
        start = p::os::fspath(Args::from([start.clone()]))?;
    }
    let r69_: R<()> = 'try68_: {
        start_list = {
            let mut v71_: Vec<Val> = vec![];
            let mut it72_ = p::t!('try68_, p::iter(&p::t!('try68_, p::call_method(&p::t!('try68_, abspath(start.clone())), S::split, Args::from([sep.clone()])))));
            while let Some(t73_) = p::t!('try68_, it72_.next()) {
                let mut x = Val::Unbound;
                x = t73_;
                if !p::t!('try68_, p::truthy(&x)) {
                    continue;
                }
                v71_.push(x.clone());
            }
            Val::list(v71_)
        };
        path_list = {
            let mut v74_: Vec<Val> = vec![];
            let mut it75_ = p::t!('try68_, p::iter(&p::t!('try68_, p::call_method(&p::t!('try68_, abspath(path.clone())), S::split, Args::from([sep.clone()])))));
            while let Some(t76_) = p::t!('try68_, it75_.next()) {
                let mut x = Val::Unbound;
                x = t76_;
                if !p::t!('try68_, p::truthy(&x)) {
                    continue;
                }
                v74_.push(x.clone());
            }
            Val::list(v74_)
        };
        i = Val::Int(
            p::t!('try68_, p::len(&p::t!('try68_, crate::genericpath::commonprefix(Val::list(vec![start_list.clone(), path_list.clone()]))))),
        );
        rel_list = p::t!('try68_, p::add(&p::t!('try68_, p::mul(&Val::list(vec![pardir.clone()]), &p::t!('try68_, p::sub(p::t!('try68_, p::len(&start_list)), &i)))), &p::t!('try68_, p::slice(&path_list, &i, &Val::None, &Val::None))));
        if !p::t!('try68_, p::truthy(&rel_list)) {
            return Ok(curdir.clone());
        }
        return Ok(
            p::t!('try68_, p::call(&join__f(), { let mut a77_ = Args::default(); p::t!('try68_, a77_.extend(&rel_list)); a77_ })),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r69_ {
        Ok(()) => {}
        Err(e70_) => {
            if (e70_.is(T::TypeError)
                || e70_.is(T::AttributeError)
                || e70_.matches(&p::no_name("BytesWarning")?)?
                || e70_.is(T::DeprecationWarning))
            {
                crate::genericpath::_check_arg_types(__k(43), Val::tuple(vec![path.clone(), start.clone()]))?;
                return Err(e70_.clone());
            } else {
                return Err(e70_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn relpath__v(a: &mut [Val]) -> R {
    relpath(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static relpath__D: p::FnDef = p::FnDef {
    name: "relpath",
    qualname: "relpath",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::start, p::Kind::Normal)],
};
pub fn relpath__f() -> Val {
    p::cached(&__G, 33, || p::Func::plain(&relpath__D, relpath__v, vec![Val::Unbound, Val::None]))
}
pub fn commonpath(mut paths: Val) -> R {
    let mut sep = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut split_paths = Val::Unbound;
    let mut isabs = Val::Unbound;
    let mut s1 = Val::Unbound;
    let mut s2 = Val::Unbound;
    let mut common = Val::Unbound;
    let mut i = Val::Unbound;
    let mut c = Val::Unbound;
    let mut prefix = Val::Unbound;
    if !p::truthy(&paths)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(74)]))?);
            return Err(e);
        }
    }
    paths = p::construct(T::Tuple, Args::from([p::call(&__k(48), Args::from([__k(49), paths.clone()]))?]))?;
    if p::is_a(&p::at(&paths, 0i64)?, T::Bytes) {
        sep = __k(47);
        curdir = __k(50);
    } else {
        sep = __k(2);
        curdir = __k(0);
    }
    let r79_: R<()> = 'try78_: {
        split_paths = {
            let mut v81_: Vec<Val> = vec![];
            let mut it82_ = p::t!('try78_, p::iter(&paths));
            while let Some(t83_) = p::t!('try78_, it82_.next()) {
                let mut path = Val::Unbound;
                path = t83_;
                v81_.push(p::t!('try78_, p::call_method(&path, S::split, Args::from([sep.clone()]))));
            }
            Val::list(v81_)
        };
        let r85_: R<()> = 'try84_: {
            let t87_ = p::t!('try84_, p::set_of({ let mut v88_: Vec<Val> = vec![]; let mut it89_ = p::t!('try84_, p::iter(&paths)); while let Some(t90_) = p::t!('try84_, it89_.next()) { let mut p_ = Val::Unbound; p_ = t90_; v88_.push(p::t!('try84_, p::eq_v(&p::t!('try84_, p::slice(&p_, &Val::None, &Val::Int(1i64), &Val::None)), &sep))); } v88_ }));
            let [t91_] = p::t!('try84_, p::unpack::<1>(&t87_));
            isabs = t91_;
            #[allow(unreachable_code)]
            Ok(())
        };
        match r85_ {
            Ok(()) => {}
            Err(e86_) => {
                if e86_.is(T::ValueError) {
                    {
                        let e = p::raised_from(
                            p::t!('try78_, p::construct(T::ValueError, Args::from([__k(75)]))),
                            Val::None,
                        )
                        .during(&e86_);
                        break 'try78_ Err(e);
                    }
                } else {
                    break 'try78_ Err(e86_);
                }
            }
        }
        split_paths = {
            let mut v92_: Vec<Val> = vec![];
            let mut it93_ = p::t!('try78_, p::iter(&split_paths));
            while let Some(t94_) = p::t!('try78_, it93_.next()) {
                let mut s = Val::Unbound;
                s = t94_;
                v92_.push({
                    let mut v95_: Vec<Val> = vec![];
                    let mut it96_ = p::t!('try78_, p::iter(&s));
                    while let Some(t97_) = p::t!('try78_, it96_.next()) {
                        let mut c = Val::Unbound;
                        c = t97_;
                        if !(p::t!('try78_, p::truthy(&c)) && p::t!('try78_, p::ne(&c, &curdir))) {
                            continue;
                        }
                        v95_.push(c.clone());
                    }
                    Val::list(v95_)
                });
            }
            Val::list(v92_)
        };
        s1 = p::t!('try78_, p::builtins::min(Args::from([split_paths.clone()])));
        s2 = p::t!('try78_, p::builtins::max(Args::from([split_paths.clone()])));
        common = s1.clone();
        let mut it98_ = p::t!('try78_, p::builtins::enumerate(&s1, &Val::Unbound));
        'l100_: while let Some(t99_) = p::t!('try78_, it98_.next()) {
            let [t101_, t102_] = p::t!('try78_, p::unpack::<2>(&t99_));
            i = t101_;
            c = t102_;
            if p::t!('try78_, p::ne(&c, &p::t!('try78_, p::getitem(&s2, &i)))) {
                common = p::t!('try78_, p::slice(&s1, &Val::None, &i, &Val::None));
                break 'l100_;
            }
        }
        prefix = (if p::t!('try78_, p::truthy(&isabs)) {
            sep.clone()
        } else {
            p::t!('try78_, p::slice(&sep, &Val::None, &Val::Int(0i64), &Val::None))
        });
        return Ok(
            p::t!('try78_, p::add(&prefix, &p::t!('try78_, p::call_method(&sep, S::join, Args::from([common.clone()]))))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r79_ {
        Ok(()) => {}
        Err(e80_) => {
            if (e80_.is(T::TypeError) || e80_.is(T::AttributeError)) {
                p::call(&crate::genericpath::_check_arg_types__f(), {
                    let mut a103_ = Args::default();
                    a103_.push(__k(44));
                    a103_.extend(&paths)?;
                    a103_
                })?;
                return Err(e80_.clone());
            } else {
                return Err(e80_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn commonpath__v(a: &mut [Val]) -> R {
    commonpath(std::mem::take(&mut a[0]))
}
static commonpath__D: p::FnDef =
    p::FnDef { name: "commonpath", qualname: "commonpath", module: __NAME, params: &[(S::paths, p::Kind::Normal)] };
pub fn commonpath__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&commonpath__D, commonpath__v, vec![]))
}

//! `ntpath`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "ntpath";
fn __part0() -> R<()> {
    __set(0, __k(0));
    __set(1, __k(1));
    __set(2, __k(0));
    __set(3, __k(2));
    __set(4, __k(3));
    __set(5, __k(4));
    __set(6, __k(5));
    __set(7, __k(6));
    crate::genericpath::__init()?;
    crate::genericpath::__init()?;
    __set(
        8,
        Val::list(vec![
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
            __k(47),
        ]),
    );
    let r2_: R<()> = 'try1_: {
        break 'try1_ Err(p::exc(T::ModuleNotFoundError, "No module named '_winapi'"));
        __set(9, p::Func::plain(&normcase_4__D, normcase_4__v, vec![]));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(9, p::Func::plain(&normcase_5__D, normcase_5__v, vec![]));
            } else {
                return Err(e3_);
            }
        }
    }
    let t32_ = p::attr(&crate::genericpath::_splitext__f(), S::__doc__)?;
    p::set_attr(&splitext__f(), S::__doc__, t32_)?;
    if p::has_attr(&__k(67), S::st_reparse_tag)? {
        __set(10, p::Func::plain(&isjunction_33__D, isjunction_33__v, vec![]));
    } else {
        __set(10, p::Func::plain(&isjunction_37__D, isjunction_37__v, vec![]));
    }
    let r42_: R<()> = 'try41_: {
        break 'try41_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r42_ {
        Ok(()) => {}
        Err(e43_) => {
            if e43_.is(T::ImportError) {
                __set(11, Val::None);
            } else {
                return Err(e43_);
            }
        }
    }
    __set(12, __k(76));
    __set(13, Val::None);
    __set(14, Val::None);
    let r59_: R<()> = 'try58_: {
        break 'try58_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r59_ {
        Ok(()) => {}
        Err(e60_) => {
            if e60_.is(T::ImportError) {
                __set(15, p::Func::plain(&normpath_61__D, normpath_61__v, vec![]));
            } else {
                return Err(e60_);
            }
        }
    }
    let r68_: R<()> = 'try67_: {
        break 'try67_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r68_ {
        Ok(()) => {
            __set(16, p::Func::plain(&abspath_70__D, abspath_70__v, vec![]));
        }
        Err(e69_) => {
            if e69_.is(T::ImportError) {
                __set(16, p::Func::plain(&abspath_81__D, abspath_81__v, vec![]));
            } else {
                return Err(e69_);
            }
        }
    }
    let r83_: R<()> = 'try82_: {
        break 'try82_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r83_ {
        Ok(()) => {
            __set(18, p::Func::plain(&_readlink_deep_85__D, _readlink_deep_85__v, vec![Val::Unbound, __k(92)]));
            __set(
                19,
                p::Func::plain(
                    &_getfinalpathname_nonstrict_90__D,
                    _getfinalpathname_nonstrict_90__v,
                    vec![Val::Unbound, __k(92)],
                ),
            );
            __set(17, p::Func::plain(&realpath_101__D, realpath_101__v, vec![Val::Unbound, Val::Bool(false)]));
        }
        Err(e84_) => {
            if e84_.is(T::ImportError) {
                __set(17, p::Func::plain(&realpath_108__D, realpath_108__v, vec![Val::Unbound, Val::Bool(false)]));
            } else {
                return Err(e84_);
            }
        }
    }
    __set(20, Val::Bool(true));
    let r177_: R<()> = 'try176_: {
        break 'try176_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        break 'try176_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        break 'try176_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        break 'try176_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r177_ {
        Ok(()) => {}
        Err(e178_) => {
            if e178_.is(T::ImportError) {
            } else {
                return Err(e178_);
            }
        }
    }
    let r180_: R<()> = 'try179_: {
        break 'try179_ Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r180_ {
        Ok(()) => {
            __set(21, p::Func::plain(&isdevdrive_182__D, isdevdrive_182__v, vec![]));
        }
        Err(e181_) => {
            if e181_.is(T::ImportError) {
                __set(21, p::Func::plain(&isdevdrive_186__D, isdevdrive_186__v, vec![]));
            } else {
                return Err(e181_);
            }
        }
    }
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
pub fn g__altsep() -> R {
    __g(5)
}
pub fn g__defpath() -> R {
    __g(6)
}
pub fn g__devnull() -> R {
    __g(7)
}
pub fn g____all__() -> R {
    __g(8)
}
pub fn g__normcase() -> R {
    __g(9)
}
pub fn g__isjunction() -> R {
    __g(10)
}
pub fn g___getvolumepathname() -> R {
    __g(11)
}
pub fn g___varpattern() -> R {
    __g(12)
}
pub fn g___varsub() -> R {
    __g(13)
}
pub fn g___varsubb() -> R {
    __g(14)
}
pub fn g__normpath() -> R {
    __g(15)
}
pub fn g__abspath() -> R {
    __g(16)
}
pub fn g__realpath() -> R {
    __g(17)
}
pub fn g___readlink_deep() -> R {
    __g(18)
}
pub fn g___getfinalpathname_nonstrict() -> R {
    __g(19)
}
pub fn g__supports_unicode_filenames() -> R {
    __g(20)
}
pub fn g__isdevdrive() -> R {
    __g(21)
}
pub fn g__ALLOW_MISSING() -> R {
    __g(22)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "sys" => p::os::sys::module(),
        "stat" => p::os::stat_::module(),
        "genericpath" => crate::genericpath::module(),
        "_get_bothseps" => _get_bothseps__f(),
        "_LCMapStringEx" => __k(51),
        "_LOCALE_NAME_INVARIANT" => __k(52),
        "_LCMAP_LOWERCASE" => __k(53),
        "isabs" => isabs__f(),
        "join" => join__f(),
        "splitdrive" => splitdrive__f(),
        "splitroot" => splitroot__f(),
        "split" => split__f(),
        "splitext" => splitext__f(),
        "basename" => basename__f(),
        "dirname" => dirname__f(),
        "lexists" => lexists__f(),
        "ismount" => ismount__f(),
        "expanduser" => expanduser__f(),
        "expandvars" => expandvars__f(),
        "_getfullpathname" => __k(86),
        "_getfinalpathname" => __k(94),
        "_nt_readlink" => __k(90),
        "relpath" => relpath__f(),
        "commonpath" => commonpath__f(),
        "isdir" => __k(109),
        "isfile" => __k(110),
        "islink" => __k(91),
        "exists" => __k(111),
        "_path_isdevdrive" => __k(108),
        "commonprefix" => crate::genericpath::commonprefix__f(),
        "getatime" => crate::genericpath::getatime__f(),
        "getctime" => crate::genericpath::getctime__f(),
        "getmtime" => crate::genericpath::getmtime__f(),
        "getsize" => crate::genericpath::getsize__f(),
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
thread_local! { static __G: p::Globals = p::Globals::new(38); static __K: p::Globals = p::Globals::new(112); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("."),
    || Val::str(".."),
    || Val::str("\\"),
    || Val::str(";"),
    || Val::str("/"),
    || Val::str(".;C:\\bin"),
    || Val::str("nul"),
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
    || Val::str("samefile"),
    || Val::str("sameopenfile"),
    || Val::str("samestat"),
    || Val::str("commonpath"),
    || Val::str("isjunction"),
    || Val::str("ALLOW_MISSING"),
    || Val::bytes(b"\x5c/"),
    || Val::str("\\/"),
    || Val::str("surrogateescape"),
    || p::stub("_winapi.LCMapStringEx"),
    || p::stub("_winapi.LOCALE_NAME_INVARIANT"),
    || p::stub("_winapi.LCMAP_LOWERCASE"),
    || Val::bytes(b"\x5c"),
    || Val::bytes(b"/"),
    || Val::bytes(b":\x5c"),
    || Val::str(":\\"),
    || Val::bytes(b":"),
    || Val::str(":"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::native_attr(&p::os::module(), S::fspath),
    || Val::bytes(b"\x5c\x5c?\x5cUNC\x5c"),
    || Val::bytes(b""),
    || Val::str("\\\\?\\UNC\\"),
    || Val::str(""),
    || Val::bytes(b"."),
    || p::native_attr(&p::os::module(), S::stat_result),
    || p::native_attr(&p::os::stat_::module(), S::IO_REPARSE_TAG_MOUNT_POINT),
    || Val::bytes(b"~"),
    || Val::str("~"),
    || p::native_attr(&p::os::module(), S::environ),
    || Val::str("USERPROFILE"),
    || Val::str("HOMEPATH"),
    || Val::str("HOMEDRIVE"),
    || Val::str("USERNAME"),
    || Val::str("'[^']*'?|%(%|[^%]*%?)|\\$(\\$|[-\\w]+|\\{[^}]*\\}?)"),
    || Val::bytes(b"$"),
    || Val::bytes(b"%"),
    || Val::bytes(b"{"),
    || Val::bytes(b"}"),
    || Val::str("$"),
    || Val::str("%"),
    || Val::str("{"),
    || Val::str("}"),
    || Val::bytes(b".."),
    || p::stub("nt._getfullpathname"),
    || p::native_attr(&p::os::module(), S::getcwdb),
    || p::native_attr(&p::os::module(), S::getcwd),
    || {
        Val::tuple([
            Val::Int(1i64),
            Val::Int(2i64),
            Val::Int(3i64),
            Val::Int(5i64),
            Val::Int(21i64),
            Val::Int(32i64),
            Val::Int(50i64),
            Val::Int(67i64),
            Val::Int(87i64),
            Val::Int(4390i64),
            Val::Int(4392i64),
            Val::Int(4393i64),
        ])
    },
    || p::stub("nt.readlink"),
    || p::stub("nt._path_islink"),
    || p::tval(T::OSError),
    || {
        Val::tuple([
            Val::Int(1i64),
            Val::Int(2i64),
            Val::Int(3i64),
            Val::Int(5i64),
            Val::Int(21i64),
            Val::Int(32i64),
            Val::Int(50i64),
            Val::Int(53i64),
            Val::Int(65i64),
            Val::Int(67i64),
            Val::Int(87i64),
            Val::Int(123i64),
            Val::Int(161i64),
            Val::Int(1920i64),
            Val::Int(1921i64),
        ])
    },
    || p::stub("nt._getfinalpathname"),
    || Val::bytes(b"\x5c\x5c?\x5c"),
    || Val::bytes(b"\x5c\x5c"),
    || Val::bytes(b"\x5c\x5c.\x5cNUL"),
    || Val::str("\\\\?\\"),
    || Val::str("\\\\"),
    || Val::str("\\\\.\\NUL"),
    || p::tval(T::FileNotFoundError),
    || Val::tuple([]),
    || Val::str("no path specified"),
    || Val::str("path is on mount %r, start on mount %r"),
    || Val::str("commonpath() arg is an empty sequence"),
    || Val::str("Can't mix absolute and relative paths"),
    || Val::str("Paths don't have the same drive"),
    || p::stub("nt._path_isdevdrive"),
    || p::stub("nt._path_isdir"),
    || p::stub("nt._path_isfile"),
    || p::stub("nt._path_exists"),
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
    "altsep",
    "defpath",
    "devnull",
    "__all__",
    "normcase",
    "isjunction",
    "_getvolumepathname",
    "_varpattern",
    "_varsub",
    "_varsubb",
    "normpath",
    "abspath",
    "realpath",
    "_readlink_deep",
    "_getfinalpathname_nonstrict",
    "supports_unicode_filenames",
    "isdevdrive",
    "ALLOW_MISSING",
    "_get_bothseps",
    "isabs",
    "join",
    "splitdrive",
    "splitroot",
    "split",
    "splitext",
    "basename",
    "dirname",
    "lexists",
    "ismount",
    "expanduser",
    "expandvars",
    "relpath",
    "commonpath",
];
pub fn _get_bothseps(mut path: Val) -> R {
    if p::is_a(&path, T::Bytes) {
        return Ok(__k(48));
    } else {
        return Ok(__k(49));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_bothseps__v(a: &mut [Val]) -> R {
    _get_bothseps(std::mem::take(&mut a[0]))
}
static _get_bothseps__D: p::FnDef = p::FnDef {
    name: "_get_bothseps",
    qualname: "_get_bothseps",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal)],
};
pub fn _get_bothseps__f() -> Val {
    p::cached(&__G, 23, || p::Func::plain(&_get_bothseps__D, _get_bothseps__v, vec![]))
}
pub fn normcase_4(mut s: Val) -> R {
    let mut encoding = Val::Unbound;
    s = p::os::fspath(Args::from([s.clone()]))?;
    if !p::truthy(&s)? {
        return Ok(s.clone());
    }
    if p::is_a(&s, T::Bytes) {
        encoding = p::os::sys::getfilesystemencoding(Args::default())?;
        s = p::call_method(
            &p::call_method(&s, S::decode, Args::from([encoding.clone(), __k(50)]))?,
            S::replace,
            Args::from([__k(4), __k(2)]),
        )?;
        s = p::call(&__k(51), Args::from([__k(52), __k(53), s.clone()]))?;
        return Ok(p::call_method(&s, S::encode, Args::from([encoding.clone(), __k(50)]))?);
    } else {
        return Ok(p::call(
            &__k(51),
            Args::from([__k(52), __k(53), p::call_method(&s, S::replace, Args::from([__k(4), __k(2)]))?]),
        )?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn normcase_4__v(a: &mut [Val]) -> R {
    normcase_4(std::mem::take(&mut a[0]))
}
static normcase_4__D: p::FnDef =
    p::FnDef { name: "normcase", qualname: "normcase", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn normcase_5(mut s: Val) -> R {
    s = p::os::fspath(Args::from([s.clone()]))?;
    if p::is_a(&s, T::Bytes) {
        return Ok(p::os::fsencode(Args::from([p::call_method(
            &p::call_method(&p::os::fsdecode(Args::from([s.clone()]))?, S::replace, Args::from([__k(4), __k(2)]))?,
            S::lower,
            Args::default(),
        )?]))?);
    }
    return Ok(p::call_method(
        &p::call_method(&s, S::replace, Args::from([__k(4), __k(2)]))?,
        S::lower,
        Args::default(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn normcase_5__v(a: &mut [Val]) -> R {
    normcase_5(std::mem::take(&mut a[0]))
}
static normcase_5__D: p::FnDef =
    p::FnDef { name: "normcase", qualname: "normcase", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn isabs(mut s: Val) -> R {
    let mut sep = Val::Unbound;
    let mut altsep = Val::Unbound;
    let mut colon_sep = Val::Unbound;
    s = p::os::fspath(Args::from([s.clone()]))?;
    if p::is_a(&s, T::Bytes) {
        sep = __k(54);
        altsep = __k(55);
        colon_sep = __k(56);
    } else {
        sep = __k(2);
        altsep = __k(4);
        colon_sep = __k(57);
    }
    s = p::call_method(
        &p::slice(&s, &Val::None, &Val::Int(3i64), &Val::None)?,
        S::replace,
        Args::from([altsep.clone(), sep.clone()]),
    )?;
    if (p::truthy(&p::call_method(&s, S::startswith, Args::from([sep.clone()]))?)?
        || p::truthy(&p::call_method(&s, S::startswith, Args::from([colon_sep.clone(), Val::Int(1i64)]))?)?)
    {
        return Ok(Val::Bool(true));
    }
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isabs__v(a: &mut [Val]) -> R {
    isabs(std::mem::take(&mut a[0]))
}
static isabs__D: p::FnDef =
    p::FnDef { name: "isabs", qualname: "isabs", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn isabs__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&isabs__D, isabs__v, vec![]))
}
pub fn join(mut path: Val, mut paths: Val) -> R {
    let mut sep = Val::Unbound;
    let mut seps = Val::Unbound;
    let mut colon = Val::Unbound;
    let mut result_drive = Val::Unbound;
    let mut result_root = Val::Unbound;
    let mut result_path = Val::Unbound;
    let mut p_ = Val::Unbound;
    let mut p_drive = Val::Unbound;
    let mut p_root = Val::Unbound;
    let mut p_path = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        sep = __k(54);
        seps = __k(48);
        colon = __k(58);
    } else {
        sep = __k(2);
        seps = __k(49);
        colon = __k(59);
    }
    let r7_: R<()> = 'try6_: {
        if !p::t!('try6_, p::truthy(&paths)) {
            p::t!('try6_, p::add(&p::t!('try6_, p::slice(&path, &Val::None, &Val::Int(0i64), &Val::None)), &sep));
        }
        let t9_ = p::t!('try6_, splitroot(path.clone()));
        let [t10_, t11_, t12_] = p::t!('try6_, p::unpack::<3>(&t9_));
        result_drive = t10_;
        result_root = t11_;
        result_path = t12_;
        let mut it13_ = p::t!('try6_, p::iter(&p::t!('try6_, p::call(&__k(60), Args::from([__k(61), paths.clone()])))));
        'l15_: while let Some(t14_) = p::t!('try6_, it13_.next()) {
            p_ = t14_;
            let t16_ = p::t!('try6_, splitroot(p_.clone()));
            let [t17_, t18_, t19_] = p::t!('try6_, p::unpack::<3>(&t16_));
            p_drive = t17_;
            p_root = t18_;
            p_path = t19_;
            if p::t!('try6_, p::truthy(&p_root)) {
                if (p::t!('try6_, p::truthy(&p_drive)) || !p::t!('try6_, p::truthy(&result_drive))) {
                    result_drive = p_drive.clone();
                }
                result_root = p_root.clone();
                result_path = p_path.clone();
                continue 'l15_;
            } else {
                if (p::t!('try6_, p::truthy(&p_drive)) && p::t!('try6_, p::ne(&p_drive, &result_drive))) {
                    if p::t!('try6_, p::ne(&p::t!('try6_, p::call_method(&p_drive, S::lower, Args::default())), &p::t!('try6_, p::call_method(&result_drive, S::lower, Args::default()))))
                    {
                        result_drive = p_drive.clone();
                        result_root = p_root.clone();
                        result_path = p_path.clone();
                        continue 'l15_;
                    }
                    result_drive = p_drive.clone();
                }
            }
            if (p::t!('try6_, p::truthy(&result_path))
                && !p::t!('try6_, p::contains(&seps, &p::t!('try6_, p::at(&result_path, (-1i64))))))
            {
                result_path = p::t!('try6_, p::add(&result_path, &sep));
            }
            result_path = p::t!('try6_, p::add(&result_path, &p_path));
        }
        if (p::t!('try6_, p::truthy(&result_path))
            && !p::t!('try6_, p::truthy(&result_root))
            && p::t!('try6_, p::truthy(&result_drive))
            && !p::t!('try6_, p::contains(&p::t!('try6_, p::add(&colon, &seps)), &p::t!('try6_, p::slice(&result_drive, &Val::Int((-1i64)), &Val::None, &Val::None)))))
        {
            return Ok(p::t!('try6_, p::add(&p::t!('try6_, p::add(&result_drive, &sep)), &result_path)));
        }
        return Ok(p::t!('try6_, p::add(&p::t!('try6_, p::add(&result_drive, &result_root)), &result_path)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r7_ {
        Ok(()) => {}
        Err(e8_) => {
            if (e8_.is(T::TypeError) || e8_.is(T::AttributeError) || e8_.matches(&p::no_name("BytesWarning")?)?) {
                p::call(&crate::genericpath::_check_arg_types__f(), {
                    let mut a20_ = Args::default();
                    a20_.push(__k(9));
                    a20_.push(path.clone());
                    a20_.extend(&paths)?;
                    a20_
                })?;
                return Err(e8_.clone());
            } else {
                return Err(e8_);
            }
        }
    }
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
    params: &[(S::path, p::Kind::Normal), (S::paths, p::Kind::Rest)],
};
pub fn join__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&join__D, join__v, vec![]))
}
pub fn splitdrive(mut p_: Val) -> R {
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let mut tail = Val::Unbound;
    let t21_ = splitroot(p_.clone())?;
    let [t22_, t23_, t24_] = p::unpack::<3>(&t21_)?;
    drive = t22_;
    root = t23_;
    tail = t24_;
    return Ok(Val::tuple([drive.clone(), p::add(&root, &tail)?]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitdrive__v(a: &mut [Val]) -> R {
    splitdrive(std::mem::take(&mut a[0]))
}
static splitdrive__D: p::FnDef =
    p::FnDef { name: "splitdrive", qualname: "splitdrive", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn splitdrive__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&splitdrive__D, splitdrive__v, vec![]))
}
pub fn splitroot(mut p_: Val) -> R {
    let mut sep = Val::Unbound;
    let mut altsep = Val::Unbound;
    let mut colon = Val::Unbound;
    let mut unc_prefix = Val::Unbound;
    let mut empty = Val::Unbound;
    let mut normp = Val::Unbound;
    let mut start = Val::Unbound;
    let mut index = Val::Unbound;
    let mut index2 = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    if p::is_a(&p_, T::Bytes) {
        sep = __k(54);
        altsep = __k(55);
        colon = __k(58);
        unc_prefix = __k(62);
        empty = __k(63);
    } else {
        sep = __k(2);
        altsep = __k(4);
        colon = __k(59);
        unc_prefix = __k(64);
        empty = __k(65);
    }
    normp = p::call_method(&p_, S::replace, Args::from([altsep.clone(), sep.clone()]))?;
    if p::eq(&p::slice(&normp, &Val::None, &Val::Int(1i64), &Val::None)?, &sep)? {
        if p::eq(&p::slice(&normp, &Val::Int(1i64), &Val::Int(2i64), &Val::None)?, &sep)? {
            start = Val::Int(
                (if p::eq(
                    &p::call_method(
                        &p::slice(&normp, &Val::None, &Val::Int(8i64), &Val::None)?,
                        S::upper,
                        Args::default(),
                    )?,
                    &unc_prefix,
                )? {
                    8i64
                } else {
                    2i64
                }),
            );
            index = p::call_method(&normp, S::find, Args::from([sep.clone(), start.clone()]))?;
            if p::eq(&index, (-1i64))? {
                return Ok(Val::tuple([p_.clone(), empty.clone(), empty.clone()]));
            }
            index2 = p::call_method(&normp, S::find, Args::from([sep.clone(), p::add(&index, 1i64)?]))?;
            if p::eq(&index2, (-1i64))? {
                return Ok(Val::tuple([p_.clone(), empty.clone(), empty.clone()]));
            }
            return Ok(Val::tuple([
                p::slice(&p_, &Val::None, &index2, &Val::None)?,
                p::slice(&p_, &index2, &p::add(&index2, 1i64)?, &Val::None)?,
                p::slice(&p_, &p::add(&index2, 1i64)?, &Val::None, &Val::None)?,
            ]));
        } else {
            return Ok(Val::tuple([
                empty.clone(),
                p::slice(&p_, &Val::None, &Val::Int(1i64), &Val::None)?,
                p::slice(&p_, &Val::Int(1i64), &Val::None, &Val::None)?,
            ]));
        }
    } else {
        if p::eq(&p::slice(&normp, &Val::Int(1i64), &Val::Int(2i64), &Val::None)?, &colon)? {
            if p::eq(&p::slice(&normp, &Val::Int(2i64), &Val::Int(3i64), &Val::None)?, &sep)? {
                return Ok(Val::tuple([
                    p::slice(&p_, &Val::None, &Val::Int(2i64), &Val::None)?,
                    p::slice(&p_, &Val::Int(2i64), &Val::Int(3i64), &Val::None)?,
                    p::slice(&p_, &Val::Int(3i64), &Val::None, &Val::None)?,
                ]));
            } else {
                return Ok(Val::tuple([
                    p::slice(&p_, &Val::None, &Val::Int(2i64), &Val::None)?,
                    empty.clone(),
                    p::slice(&p_, &Val::Int(2i64), &Val::None, &Val::None)?,
                ]));
            }
        } else {
            return Ok(Val::tuple([empty.clone(), empty.clone(), p_.clone()]));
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
    p::cached(&__G, 27, || p::Func::plain(&splitroot__D, splitroot__v, vec![]))
}
pub fn split(mut p_: Val) -> R {
    let mut seps = Val::Unbound;
    let mut d = Val::Unbound;
    let mut r = Val::Unbound;
    let mut i = Val::Unbound;
    let mut head = Val::Unbound;
    let mut tail = Val::Unbound;
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    seps = _get_bothseps(p_.clone())?;
    let t25_ = splitroot(p_.clone())?;
    let [t26_, t27_, t28_] = p::unpack::<3>(&t25_)?;
    d = t26_;
    r = t27_;
    p_ = t28_;
    i = Val::Int(p::len(&p_)?);
    'l29_: while (p::truthy(&i)? && !p::contains(&seps, &p::getitem(&p_, &p::sub(&i, 1i64)?)?)?) {
        p::augment(p::Op::Sub, Val::Int(1i64), &mut i)?;
    }
    let t30_ = p::slice(&p_, &Val::None, &i, &Val::None)?;
    let t31_ = p::slice(&p_, &i, &Val::None, &Val::None)?;
    head = t30_;
    tail = t31_;
    return Ok(Val::tuple([
        p::add(&p::add(&d, &r)?, &p::call_method(&head, S::rstrip, Args::from([seps.clone()]))?)?,
        tail.clone(),
    ]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn split__v(a: &mut [Val]) -> R {
    split(std::mem::take(&mut a[0]))
}
static split__D: p::FnDef =
    p::FnDef { name: "split", qualname: "split", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn split__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&split__D, split__v, vec![]))
}
pub fn splitext(mut p_: Val) -> R {
    p_ = p::os::fspath(Args::from([p_.clone()]))?;
    if p::is_a(&p_, T::Bytes) {
        return Ok(crate::genericpath::_splitext(p_.clone(), __k(54), __k(55), __k(66))?);
    } else {
        return Ok(crate::genericpath::_splitext(p_.clone(), __k(2), __k(4), __k(0))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn splitext__v(a: &mut [Val]) -> R {
    splitext(std::mem::take(&mut a[0]))
}
static splitext__D: p::FnDef =
    p::FnDef { name: "splitext", qualname: "splitext", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn splitext__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&splitext__D, splitext__v, vec![]))
}
pub fn basename(mut p_: Val) -> R {
    return Ok(p::at(&split(p_.clone())?, 1i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn basename__v(a: &mut [Val]) -> R {
    basename(std::mem::take(&mut a[0]))
}
static basename__D: p::FnDef =
    p::FnDef { name: "basename", qualname: "basename", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn basename__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&basename__D, basename__v, vec![]))
}
pub fn dirname(mut p_: Val) -> R {
    return Ok(p::at(&split(p_.clone())?, 0i64)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn dirname__v(a: &mut [Val]) -> R {
    dirname(std::mem::take(&mut a[0]))
}
static dirname__D: p::FnDef =
    p::FnDef { name: "dirname", qualname: "dirname", module: __NAME, params: &[(S::p, p::Kind::Normal)] };
pub fn dirname__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&dirname__D, dirname__v, vec![]))
}
pub fn isjunction_33(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let r35_: R<()> = 'try34_: {
        st = p::t!('try34_, p::os::lstat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r35_ {
        Ok(()) => {}
        Err(e36_) => {
            if (e36_.is(T::OSError) || e36_.is(T::ValueError) || e36_.is(T::AttributeError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e36_);
            }
        }
    }
    return Ok(Val::Bool(p::truthy(&p::eq_v(&p::attr(&st, S::st_reparse_tag)?, &__k(68))?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isjunction_33__v(a: &mut [Val]) -> R {
    isjunction_33(std::mem::take(&mut a[0]))
}
static isjunction_33__D: p::FnDef =
    p::FnDef { name: "isjunction", qualname: "isjunction", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn isjunction_37(mut path: Val) -> R {
    p::os::fspath(Args::from([path.clone()]))?;
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isjunction_37__v(a: &mut [Val]) -> R {
    isjunction_37(std::mem::take(&mut a[0]))
}
static isjunction_37__D: p::FnDef =
    p::FnDef { name: "isjunction", qualname: "isjunction", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn lexists(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let r39_: R<()> = 'try38_: {
        st = p::t!('try38_, p::os::lstat(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r39_ {
        Ok(()) => {}
        Err(e40_) => {
            if (e40_.is(T::OSError) || e40_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e40_);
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
    p::cached(&__G, 32, || p::Func::plain(&lexists__D, lexists__v, vec![]))
}
pub fn ismount(mut path: Val) -> R {
    let mut seps = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let mut rest = Val::Unbound;
    let mut x = Val::Unbound;
    let mut y = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    seps = _get_bothseps(path.clone())?;
    path = p::call(&__g(16)?, Args::from([path.clone()]))?;
    let t44_ = splitroot(path.clone())?;
    let [t45_, t46_, t47_] = p::unpack::<3>(&t44_)?;
    drive = t45_;
    root = t46_;
    rest = t47_;
    if (p::truthy(&drive)? && p::contains(&seps, &p::at(&drive, 0i64)?)?) {
        return Ok(Val::Bool(!p::truthy(&rest)?));
    }
    if (p::truthy(&root)? && !p::truthy(&rest)?) {
        return Ok(Val::Bool(true));
    }
    if p::truthy(&__g(11)?)? {
        x = p::call_method(&path, S::rstrip, Args::from([seps.clone()]))?;
        y = p::call_method(&p::call(&__g(11)?, Args::from([path.clone()]))?, S::rstrip, Args::from([seps.clone()]))?;
        return Ok(p::eq_v(
            &p::call_method(&x, S::casefold, Args::default())?,
            &p::call_method(&y, S::casefold, Args::default())?,
        )?);
    } else {
        return Ok(Val::Bool(false));
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ismount__v(a: &mut [Val]) -> R {
    ismount(std::mem::take(&mut a[0]))
}
static ismount__D: p::FnDef =
    p::FnDef { name: "ismount", qualname: "ismount", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn ismount__f() -> Val {
    p::cached(&__G, 33, || p::Func::plain(&ismount__D, ismount__v, vec![]))
}
pub fn expanduser(mut path: Val) -> R {
    let mut tilde = Val::Unbound;
    let mut i = Val::Unbound;
    let mut n = Val::Unbound;
    let mut userhome = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut target_user = Val::Unbound;
    let mut current_user = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        tilde = __k(69);
    } else {
        tilde = __k(70);
    }
    if !p::truthy(&p::call_method(&path, S::startswith, Args::from([tilde.clone()]))?)? {
        return Ok(path.clone());
    }
    let t48_ = Val::Int(1i64);
    let t49_ = Val::Int(p::len(&path)?);
    i = t48_;
    n = t49_;
    'l50_: while (p::lt(&i, &n)? && !p::contains(&_get_bothseps(path.clone())?, &p::getitem(&path, &i)?)?) {
        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
    }
    if p::contains(&__k(71), &__k(72))? {
        userhome = p::getitem(&__k(71), &__k(72))?;
    } else {
        if !p::contains(&__k(71), &__k(73))? {
            return Ok(path.clone());
        } else {
            let r52_: R<()> = 'try51_: {
                drive = p::t!('try51_, p::getitem(&__k(71), &__k(74)));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r52_ {
                Ok(()) => {}
                Err(e53_) => {
                    if e53_.is(T::KeyError) {
                        drive = __k(65);
                    } else {
                        return Err(e53_);
                    }
                }
            }
            userhome = join(drive.clone(), Val::tuple(vec![p::getitem(&__k(71), &__k(73))?]))?;
        }
    }
    if p::ne(&i, 1i64)? {
        target_user = p::slice(&path, &Val::Int(1i64), &i, &Val::None)?;
        if p::is_a(&target_user, T::Bytes) {
            target_user = p::os::fsdecode(Args::from([target_user.clone()]))?;
        }
        current_user = p::call_method(&__k(71), S::get, Args::from([__k(75)]))?;
        if p::ne(&target_user, &current_user)? {
            if p::ne(&current_user, &basename(userhome.clone())?)? {
                return Ok(path.clone());
            }
            userhome = join(dirname(userhome.clone())?, Val::tuple(vec![target_user.clone()]))?;
        }
    }
    if p::is_a(&path, T::Bytes) {
        userhome = p::os::fsencode(Args::from([userhome.clone()]))?;
    }
    return Ok(p::add(&userhome, &p::slice(&path, &i, &Val::None, &Val::None)?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn expanduser__v(a: &mut [Val]) -> R {
    expanduser(std::mem::take(&mut a[0]))
}
static expanduser__D: p::FnDef =
    p::FnDef { name: "expanduser", qualname: "expanduser", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn expanduser__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&expanduser__D, expanduser__v, vec![]))
}
static expandvars_repl_54__D: p::FnDef =
    p::FnDef { name: "repl", qualname: "expandvars.<locals>.repl", module: __NAME, params: &[(S::m, p::Kind::Normal)] };
pub fn expandvars(mut path: Val) -> R {
    let mut re = Val::Unbound;
    let mut sub = Val::Unbound;
    let percent = p::Cell::empty();
    let brace = p::Cell::empty();
    let rbrace = p::Cell::empty();
    let dollar = p::Cell::empty();
    let environ = p::Cell::empty();
    let mut repl = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        if (!p::contains(&path, &__k(77))? && !p::contains(&path, &__k(78))?) {
            return Ok(path.clone());
        }
        if !p::truthy(&__g(14)?)? {
            re = p::re::module();
            __set(
                14,
                p::attr(
                    &p::call_method(
                        &re,
                        S::compile,
                        Args::from([p::call_method(&__g(12)?, S::encode, Args::default())?, p::attr(&re, S::ASCII)?]),
                    )?,
                    S::sub,
                )?,
            );
        }
        sub = __g(14)?;
        percent.set(__k(78));
        brace.set(__k(79));
        rbrace.set(__k(80));
        dollar.set(__k(77));
        environ.set(p::attr_or(&p::os::module(), S::environb, Val::None)?);
    } else {
        if (!p::contains(&path, &__k(81))? && !p::contains(&path, &__k(82))?) {
            return Ok(path.clone());
        }
        if !p::truthy(&__g(13)?)? {
            re = p::re::module();
            __set(
                13,
                p::attr(&p::call_method(&re, S::compile, Args::from([__g(12)?, p::attr(&re, S::ASCII)?]))?, S::sub)?,
            );
        }
        sub = __g(13)?;
        percent.set(__k(82));
        brace.set(__k(83));
        rbrace.set(__k(84));
        dollar.set(__k(81));
        environ.set(__k(71));
    }
    repl = {
        let brace = brace.clone();
        let dollar = dollar.clone();
        let environ = environ.clone();
        let percent = percent.clone();
        let rbrace = rbrace.clone();
        p::Func::closure(
            &expandvars_repl_54__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut brace = brace.clone();
                let mut dollar = dollar.clone();
                let mut environ = environ.clone();
                let mut percent = percent.clone();
                let mut rbrace = rbrace.clone();
                let mut m = std::mem::take(&mut a__[0]);
                let mut lastindex = Val::Unbound;
                let mut name = Val::Unbound;
                lastindex = p::attr(&m, S::lastindex)?;
                if lastindex.is_none() {
                    return Ok(p::at(&m, 0i64)?);
                }
                name = p::getitem(&m, &lastindex)?;
                if p::eq(&lastindex, 1i64)? {
                    if p::eq(&name, &percent.get("percent")?)? {
                        return Ok(name.clone());
                    }
                    if !p::truthy(&p::call_method(&name, S::endswith, Args::from([percent.get("percent")?]))?)? {
                        return Ok(p::at(&m, 0i64)?);
                    }
                    name = p::slice(&name, &Val::None, &Val::Int((-1i64)), &Val::None)?;
                } else {
                    if p::eq(&name, &dollar.get("dollar")?)? {
                        return Ok(name.clone());
                    }
                    if p::truthy(&p::call_method(&name, S::startswith, Args::from([brace.get("brace")?]))?)? {
                        if !p::truthy(&p::call_method(&name, S::endswith, Args::from([rbrace.get("rbrace")?]))?)? {
                            return Ok(p::at(&m, 0i64)?);
                        }
                        name = p::slice(&name, &Val::Int(1i64), &Val::Int((-1i64)), &Val::None)?;
                    }
                }
                let r56_: R<()> = 'try55_: {
                    if p::t!('try55_, environ.get("environ")).is_none() {
                        return Ok(
                            p::t!('try55_, p::os::fsencode(Args::from([p::t!('try55_, p::getitem(&__k(71), &p::t!('try55_, p::os::fsdecode(Args::from([name.clone()])))))]))),
                        );
                    } else {
                        return Ok(p::t!('try55_, p::getitem(&p::t!('try55_, environ.get("environ")), &name)));
                    }
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r56_ {
                    Ok(()) => {}
                    Err(e57_) => {
                        if e57_.is(T::KeyError) {
                            return Ok(p::at(&m, 0i64)?);
                        } else {
                            return Err(e57_);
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
    p::cached(&__G, 35, || p::Func::plain(&expandvars__D, expandvars__v, vec![]))
}
pub fn normpath_61(mut path: Val) -> R {
    let mut sep = Val::Unbound;
    let mut altsep = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut pardir = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let mut prefix = Val::Unbound;
    let mut comps = Val::Unbound;
    let mut i = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        sep = __k(54);
        altsep = __k(55);
        curdir = __k(66);
        pardir = __k(85);
    } else {
        sep = __k(2);
        altsep = __k(4);
        curdir = __k(0);
        pardir = __k(1);
    }
    path = p::call_method(&path, S::replace, Args::from([altsep.clone(), sep.clone()]))?;
    let t62_ = splitroot(path.clone())?;
    let [t63_, t64_, t65_] = p::unpack::<3>(&t62_)?;
    drive = t63_;
    root = t64_;
    path = t65_;
    prefix = p::add(&drive, &root)?;
    comps = p::call_method(&path, S::split, Args::from([sep.clone()]))?;
    i = Val::Int(0i64);
    'l66_: while p::lt(&i, p::len(&comps)?)? {
        if (!p::truthy(&p::getitem(&comps, &i)?)? || p::eq(&p::getitem(&comps, &i)?, &curdir)?) {
            p::delitem(&comps, &i.clone())?;
        } else {
            if p::eq(&p::getitem(&comps, &i)?, &pardir)? {
                if (p::gt(&i, 0i64)? && p::ne(&p::getitem(&comps, &p::sub(&i, 1i64)?)?, &pardir)?) {
                    p::delitem(
                        &comps,
                        &p::construct(T::Slice, Args::from([p::sub(&i, 1i64)?, p::add(&i, 1i64)?, Val::None]))?,
                    )?;
                    p::augment(p::Op::Sub, Val::Int(1i64), &mut i)?;
                } else {
                    if (p::eq(&i, 0i64)? && p::truthy(&root)?) {
                        p::delitem(&comps, &i.clone())?;
                    } else {
                        p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
                    }
                }
            } else {
                p::augment(p::Op::Add, Val::Int(1i64), &mut i)?;
            }
        }
    }
    if (!p::truthy(&prefix)? && !p::truthy(&comps)?) {
        p::call_method(&comps, S::append, Args::from([curdir.clone()]))?;
    }
    return Ok(p::add(&prefix, &p::call_method(&sep, S::join, Args::from([comps.clone()]))?)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn normpath_61__v(a: &mut [Val]) -> R {
    normpath_61(std::mem::take(&mut a[0]))
}
static normpath_61__D: p::FnDef =
    p::FnDef { name: "normpath", qualname: "normpath", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn abspath_70(mut path: Val) -> R {
    let mut sep = Val::Unbound;
    let mut getcwd = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let r72_: R<()> = 'try71_: {
        return Ok(
            p::t!('try71_, p::call(&__k(86), Args::from([p::t!('try71_, p::call(&p::t!('try71_, __g(15)), Args::from([path.clone()])))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r72_ {
        Ok(()) => {}
        Err(e73_) => {
            if (e73_.is(T::OSError) || e73_.is(T::ValueError)) {
            } else {
                return Err(e73_);
            }
        }
    }
    path = p::os::fspath(Args::from([path.clone()]))?;
    if !p::truthy(&isabs(path.clone())?)? {
        if p::is_a(&path, T::Bytes) {
            sep = __k(54);
            getcwd = __k(87);
        } else {
            sep = __k(2);
            getcwd = __k(88);
        }
        let t74_ = splitroot(path.clone())?;
        let [t75_, t76_, t77_] = p::unpack::<3>(&t74_)?;
        drive = t75_;
        root = t76_;
        path = t77_;
        if (p::truthy(&drive)? || p::truthy(&root)?) {
            let r79_: R<()> = 'try78_: {
                path = p::t!('try78_, join(p::t!('try78_, p::call(&__k(86), Args::from([p::t!('try78_, p::add(&drive, &root))]))), Val::tuple(vec![path.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r79_ {
                Ok(()) => {}
                Err(e80_) => {
                    if (e80_.is(T::OSError) || e80_.is(T::ValueError)) {
                        path = p::add(&p::add(&drive, &sep)?, &path)?;
                    } else {
                        return Err(e80_);
                    }
                }
            }
        } else {
            path = join(p::call(&getcwd, Args::default())?, Val::tuple(vec![path.clone()]))?;
        }
    }
    return Ok(p::call(&__g(15)?, Args::from([path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn abspath_70__v(a: &mut [Val]) -> R {
    abspath_70(std::mem::take(&mut a[0]))
}
static abspath_70__D: p::FnDef =
    p::FnDef { name: "abspath", qualname: "abspath", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn abspath_81(mut path: Val) -> R {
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
    return Ok(p::call(&__g(15)?, Args::from([path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn abspath_81__v(a: &mut [Val]) -> R {
    abspath_81(std::mem::take(&mut a[0]))
}
static abspath_81__D: p::FnDef =
    p::FnDef { name: "abspath", qualname: "abspath", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _readlink_deep_85(mut path: Val, mut ignored_error: Val) -> R {
    let mut allowed_winerror = Val::Unbound;
    let mut seen = Val::Unbound;
    let mut old_path = Val::Unbound;
    let mut ex = Val::Unbound;
    allowed_winerror = __k(89);
    seen = Val::set(Default::default());
    'l86_: while !p::contains(&seen, &p::call(&__g(9)?, Args::from([path.clone()]))?)? {
        p::call_method(&seen, S::add, Args::from([p::call(&__g(9)?, Args::from([path.clone()]))?]))?;
        let r88_: R<()> = 'try87_: {
            old_path = path.clone();
            path = p::t!('try87_, p::call(&__k(90), Args::from([path.clone()])));
            if !p::t!('try87_, p::truthy(&p::t!('try87_, isabs(path.clone())))) {
                if !p::t!('try87_, p::truthy(&p::t!('try87_, p::call(&__k(91), Args::from([old_path.clone()]))))) {
                    path = old_path.clone();
                    break 'l86_;
                }
                path = p::t!('try87_, p::call(&p::t!('try87_, __g(15)), Args::from([p::t!('try87_, join(p::t!('try87_, dirname(old_path.clone())), Val::tuple(vec![path.clone()])))])));
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r88_ {
            Ok(()) => {}
            Err(e89_) => {
                if e89_.matches(&ignored_error)? {
                    ex = e89_.val();
                    if p::contains(&allowed_winerror, &p::attr(&ex, S::winerror)?)? {
                        break 'l86_;
                    }
                    return Err(e89_.clone());
                } else if e89_.is(T::ValueError) {
                    break 'l86_;
                } else {
                    return Err(e89_);
                }
            }
        }
    }
    return Ok(path.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _readlink_deep_85__v(a: &mut [Val]) -> R {
    _readlink_deep_85(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _readlink_deep_85__D: p::FnDef = p::FnDef {
    name: "_readlink_deep",
    qualname: "_readlink_deep",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::ignored_error, p::Kind::Normal)],
};
pub fn _getfinalpathname_nonstrict_90(mut path: Val, mut ignored_error: Val) -> R {
    let mut allowed_winerror = Val::Unbound;
    let mut tail = Val::Unbound;
    let mut ex = Val::Unbound;
    let mut new_path = Val::Unbound;
    let mut name = Val::Unbound;
    allowed_winerror = __k(93);
    tail = p::slice(&path, &Val::None, &Val::Int(0i64), &Val::None)?;
    'l91_: while p::truthy(&path)? {
        let r93_: R<()> = 'try92_: {
            path = p::t!('try92_, p::call(&__k(94), Args::from([path.clone()])));
            return Ok((if p::t!('try92_, p::truthy(&tail)) {
                p::t!('try92_, join(path.clone(), Val::tuple(vec![tail.clone()])))
            } else {
                path.clone()
            }));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r93_ {
            Ok(()) => {}
            Err(e94_) => {
                if e94_.matches(&ignored_error)? {
                    ex = e94_.val();
                    if !p::contains(&allowed_winerror, &p::attr(&ex, S::winerror)?)? {
                        return Err(e94_.clone());
                    }
                    let r96_: R<()> = 'try95_: {
                        new_path = p::t!('try95_, p::call(&p::t!('try95_, __g(18)), Args::from([path.clone()]).with(S::ignored_error, ignored_error.clone())));
                        if p::t!('try95_, p::ne(&new_path, &path)) {
                            return Ok((if p::t!('try95_, p::truthy(&tail)) {
                                p::t!('try95_, join(new_path.clone(), Val::tuple(vec![tail.clone()])))
                            } else {
                                new_path.clone()
                            }));
                        }
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r96_ {
                        Ok(()) => {}
                        Err(e97_) => {
                            if e97_.matches(&ignored_error)? {
                            } else {
                                return Err(e97_);
                            }
                        }
                    }
                    let t98_ = split(path.clone())?;
                    let [t99_, t100_] = p::unpack::<2>(&t98_)?;
                    path = t99_;
                    name = t100_;
                    if (p::truthy(&path)? && !p::truthy(&name)?) {
                        return Ok(p::add(&path, &tail)?);
                    }
                    tail = (if p::truthy(&tail)? {
                        join(name.clone(), Val::tuple(vec![tail.clone()]))?
                    } else {
                        name.clone()
                    });
                    ex = Val::Unbound;
                } else {
                    return Err(e94_);
                }
            }
        }
    }
    return Ok(tail.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _getfinalpathname_nonstrict_90__v(a: &mut [Val]) -> R {
    _getfinalpathname_nonstrict_90(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _getfinalpathname_nonstrict_90__D: p::FnDef = p::FnDef {
    name: "_getfinalpathname_nonstrict",
    qualname: "_getfinalpathname_nonstrict",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::ignored_error, p::Kind::Normal)],
};
pub fn realpath_101(mut path: Val, mut strict: Val) -> R {
    let mut prefix = Val::Unbound;
    let mut unc_prefix = Val::Unbound;
    let mut new_unc_prefix = Val::Unbound;
    let mut cwd = Val::Unbound;
    let mut had_prefix = Val::Unbound;
    let mut ignored_error = Val::Unbound;
    let mut initial_winerror = Val::Unbound;
    let mut ex = Val::Unbound;
    let mut spath = Val::Unbound;
    path = p::call(&__g(15)?, Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        prefix = __k(95);
        unc_prefix = __k(62);
        new_unc_prefix = __k(96);
        cwd = p::os::getcwdb(Args::default())?;
        if p::eq(
            &p::call(&__g(9)?, Args::from([path.clone()]))?,
            &p::call(&__g(9)?, Args::from([p::os::fsencode(Args::from([__g(7)?]))?]))?,
        )? {
            return Ok(__k(97));
        }
    } else {
        prefix = __k(98);
        unc_prefix = __k(64);
        new_unc_prefix = __k(99);
        cwd = p::os::getcwd(Args::default())?;
        if p::eq(&p::call(&__g(9)?, Args::from([path.clone()]))?, &p::call(&__g(9)?, Args::from([__g(7)?]))?)? {
            return Ok(__k(100));
        }
    }
    had_prefix = p::call_method(&path, S::startswith, Args::from([prefix.clone()]))?;
    if p::same(&strict, &crate::genericpath::g__ALLOW_MISSING()?) {
        ignored_error = __k(101);
        strict = Val::Bool(true);
    } else {
        if p::truthy(&strict)? {
            ignored_error = __k(102);
        } else {
            ignored_error = __k(92);
        }
    }
    if (!p::truthy(&had_prefix)? && !p::truthy(&isabs(path.clone())?)?) {
        path = join(cwd.clone(), Val::tuple(vec![path.clone()]))?;
    }
    let r103_: R<()> = 'try102_: {
        path = p::t!('try102_, p::call(&__k(94), Args::from([path.clone()])));
        initial_winerror = Val::Int(0i64);
        #[allow(unreachable_code)]
        Ok(())
    };
    match r103_ {
        Ok(()) => {}
        Err(e104_) => {
            if e104_.is(T::ValueError) {
                ex = e104_.val();
                if p::truthy(&strict)? {
                    {
                        let e =
                            p::raised_from(p::construct(T::OSError, Args::from([Val::Str(p::str(&ex)?)]))?, Val::None)
                                .during(&e104_);
                        return Err(e);
                    }
                }
                path = p::call(&__g(15)?, Args::from([path.clone()]))?;
                ex = Val::Unbound;
            } else if e104_.matches(&ignored_error)? {
                ex = e104_.val();
                initial_winerror = p::attr(&ex, S::winerror)?;
                path = p::call(&__g(19)?, Args::from([path.clone()]).with(S::ignored_error, ignored_error.clone()))?;
                ex = Val::Unbound;
            } else {
                return Err(e104_);
            }
        }
    }
    if (!p::truthy(&had_prefix)? && p::truthy(&p::call_method(&path, S::startswith, Args::from([prefix.clone()]))?)?) {
        if p::truthy(&p::call_method(&path, S::startswith, Args::from([unc_prefix.clone()]))?)? {
            spath =
                p::add(&new_unc_prefix, &p::slice(&path, &Val::Int(p::len(&unc_prefix)?), &Val::None, &Val::None)?)?;
        } else {
            spath = p::slice(&path, &Val::Int(p::len(&prefix)?), &Val::None, &Val::None)?;
        }
        let r106_: R<()> = 'try105_: {
            if p::t!('try105_, p::eq(&p::t!('try105_, p::call(&__k(94), Args::from([spath.clone()]))), &path)) {
                path = spath.clone();
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r106_ {
            Ok(()) => {}
            Err(e107_) => {
                if e107_.is(T::ValueError) {
                    ex = e107_.val();
                    ex = Val::Unbound;
                } else if e107_.is(T::OSError) {
                    ex = e107_.val();
                    if p::eq(&p::attr(&ex, S::winerror)?, &(*p::bound(&initial_winerror, "initial_winerror")?))? {
                        path = spath.clone();
                    }
                    ex = Val::Unbound;
                } else {
                    return Err(e107_);
                }
            }
        }
    }
    return Ok(path.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn realpath_101__v(a: &mut [Val]) -> R {
    realpath_101(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static realpath_101__D: p::FnDef = p::FnDef {
    name: "realpath",
    qualname: "realpath",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::strict, p::Kind::KeywordOnly)],
};
pub fn realpath_108(mut path: Val, mut strict: Val) -> R {
    return Ok(p::call(&__g(16)?, Args::from([path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn realpath_108__v(a: &mut [Val]) -> R {
    realpath_108(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static realpath_108__D: p::FnDef = p::FnDef {
    name: "realpath",
    qualname: "realpath",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::strict, p::Kind::KeywordOnly)],
};
pub fn relpath(mut path: Val, mut start: Val) -> R {
    let mut sep = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut pardir = Val::Unbound;
    let mut start_abs = Val::Unbound;
    let mut path_abs = Val::Unbound;
    let mut start_drive = Val::Unbound;
    let mut __ = Val::Unbound;
    let mut start_rest = Val::Unbound;
    let mut path_drive = Val::Unbound;
    let mut path_rest = Val::Unbound;
    let mut start_list = Val::Unbound;
    let mut path_list = Val::Unbound;
    let mut i = Val::Unbound;
    let mut e1 = Val::Unbound;
    let mut e2 = Val::Unbound;
    let mut rel_list = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    if p::is_a(&path, T::Bytes) {
        sep = __k(54);
        curdir = __k(66);
        pardir = __k(85);
    } else {
        sep = __k(2);
        curdir = __k(0);
        pardir = __k(1);
    }
    if start.is_none() {
        start = curdir.clone();
    }
    if !p::truthy(&path)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(103)]))?);
            return Err(e);
        }
    }
    start = p::os::fspath(Args::from([start.clone()]))?;
    let r110_: R<()> = 'try109_: {
        start_abs = p::t!('try109_, p::call(&p::t!('try109_, __g(16)), Args::from([p::t!('try109_, p::call(&p::t!('try109_, __g(15)), Args::from([start.clone()])))])));
        path_abs = p::t!('try109_, p::call(&p::t!('try109_, __g(16)), Args::from([p::t!('try109_, p::call(&p::t!('try109_, __g(15)), Args::from([path.clone()])))])));
        let t112_ = p::t!('try109_, splitroot(start_abs.clone()));
        let [t113_, t114_, t115_] = p::t!('try109_, p::unpack::<3>(&t112_));
        start_drive = t113_;
        __ = t114_;
        start_rest = t115_;
        let t116_ = p::t!('try109_, splitroot(path_abs.clone()));
        let [t117_, t118_, t119_] = p::t!('try109_, p::unpack::<3>(&t116_));
        path_drive = t117_;
        __ = t118_;
        path_rest = t119_;
        if p::t!('try109_, p::ne(&p::t!('try109_, p::call(&p::t!('try109_, __g(9)), Args::from([start_drive.clone()]))), &p::t!('try109_, p::call(&p::t!('try109_, __g(9)), Args::from([path_drive.clone()])))))
        {
            {
                let e = p::raised(
                    p::t!('try109_, p::construct(T::ValueError, Args::from([p::t!('try109_, p::modulo(&__k(104), &Val::tuple([path_drive.clone(), start_drive.clone()])))]))),
                );
                break 'try109_ Err(e);
            }
        }
        start_list = {
            let mut v120_: Vec<Val> = vec![];
            let mut it121_ = p::t!('try109_, p::iter(&p::t!('try109_, p::call_method(&start_rest, S::split, Args::from([sep.clone()])))));
            while let Some(t122_) = p::t!('try109_, it121_.next()) {
                let mut x = Val::Unbound;
                x = t122_;
                if !p::t!('try109_, p::truthy(&x)) {
                    continue;
                }
                v120_.push(x.clone());
            }
            Val::list(v120_)
        };
        path_list = {
            let mut v123_: Vec<Val> = vec![];
            let mut it124_ = p::t!('try109_, p::iter(&p::t!('try109_, p::call_method(&path_rest, S::split, Args::from([sep.clone()])))));
            while let Some(t125_) = p::t!('try109_, it124_.next()) {
                let mut x = Val::Unbound;
                x = t125_;
                if !p::t!('try109_, p::truthy(&x)) {
                    continue;
                }
                v123_.push(x.clone());
            }
            Val::list(v123_)
        };
        i = Val::Int(0i64);
        let mut it126_ = p::t!('try109_, p::builtins::zip(Args::from([start_list.clone(), path_list.clone()])));
        'l128_: while let Some(t127_) = p::t!('try109_, it126_.next()) {
            let [t129_, t130_] = p::t!('try109_, p::unpack::<2>(&t127_));
            e1 = t129_;
            e2 = t130_;
            if p::t!('try109_, p::ne(&p::t!('try109_, p::call(&p::t!('try109_, __g(9)), Args::from([e1.clone()]))), &p::t!('try109_, p::call(&p::t!('try109_, __g(9)), Args::from([e2.clone()])))))
            {
                break 'l128_;
            }
            p::t!('try109_, p::augment(p::Op::Add, Val::Int(1i64), &mut i));
        }
        rel_list = p::t!('try109_, p::add(&p::t!('try109_, p::mul(&Val::list(vec![pardir.clone()]), &p::t!('try109_, p::sub(p::t!('try109_, p::len(&start_list)), &i)))), &p::t!('try109_, p::slice(&path_list, &i, &Val::None, &Val::None))));
        if !p::t!('try109_, p::truthy(&rel_list)) {
            return Ok(curdir.clone());
        }
        return Ok(
            p::t!('try109_, p::call(&join__f(), { let mut a131_ = Args::default(); p::t!('try109_, a131_.extend(&rel_list)); a131_ })),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r110_ {
        Ok(()) => {}
        Err(e111_) => {
            if (e111_.is(T::TypeError)
                || e111_.is(T::ValueError)
                || e111_.is(T::AttributeError)
                || e111_.matches(&p::no_name("BytesWarning")?)?
                || e111_.is(T::DeprecationWarning))
            {
                crate::genericpath::_check_arg_types(__k(41), Val::tuple(vec![path.clone(), start.clone()]))?;
                return Err(e111_.clone());
            } else {
                return Err(e111_);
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
    p::cached(&__G, 36, || p::Func::plain(&relpath__D, relpath__v, vec![Val::Unbound, Val::None]))
}
pub fn commonpath(mut paths: Val) -> R {
    let mut sep = Val::Unbound;
    let mut altsep = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut drivesplits = Val::Unbound;
    let mut split_paths = Val::Unbound;
    let mut drive = Val::Unbound;
    let mut root = Val::Unbound;
    let mut path = Val::Unbound;
    let mut common = Val::Unbound;
    let mut s1 = Val::Unbound;
    let mut s2 = Val::Unbound;
    let mut i = Val::Unbound;
    let mut c = Val::Unbound;
    if !p::truthy(&paths)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(105)]))?);
            return Err(e);
        }
    }
    paths = p::construct(T::Tuple, Args::from([p::call(&__k(60), Args::from([__k(61), paths.clone()]))?]))?;
    if p::is_a(&p::at(&paths, 0i64)?, T::Bytes) {
        sep = __k(54);
        altsep = __k(55);
        curdir = __k(66);
    } else {
        sep = __k(2);
        altsep = __k(4);
        curdir = __k(0);
    }
    let r133_: R<()> = 'try132_: {
        drivesplits = {
            let mut v135_: Vec<Val> = vec![];
            let mut it136_ = p::t!('try132_, p::iter(&paths));
            while let Some(t137_) = p::t!('try132_, it136_.next()) {
                let mut p_ = Val::Unbound;
                p_ = t137_;
                v135_.push(p::t!('try132_, splitroot(p::t!('try132_, p::call_method(&p::t!('try132_, p::call_method(&p_, S::replace, Args::from([altsep.clone(), sep.clone()]))), S::lower, Args::default())))));
            }
            Val::list(v135_)
        };
        split_paths = {
            let mut v138_: Vec<Val> = vec![];
            let mut it139_ = p::t!('try132_, p::iter(&drivesplits));
            while let Some(t140_) = p::t!('try132_, it139_.next()) {
                let mut d = Val::Unbound;
                let mut r = Val::Unbound;
                let mut p_ = Val::Unbound;
                let [t141_, t142_, t143_] = p::t!('try132_, p::unpack::<3>(&t140_));
                d = t141_;
                r = t142_;
                p_ = t143_;
                v138_.push(p::t!('try132_, p::call_method(&p_, S::split, Args::from([sep.clone()]))));
            }
            Val::list(v138_)
        };
        if p::t!('try132_, p::ne(p::t!('try132_, p::len(&{ let mut v144_ = p::Set::new(); let mut it145_ = p::t!('try132_, p::iter(&drivesplits)); while let Some(t146_) = p::t!('try132_, it145_.next()) { let mut d = Val::Unbound; let mut r = Val::Unbound; let mut p_ = Val::Unbound; let [t147_, t148_, t149_] = p::t!('try132_, p::unpack::<3>(&t146_)); d = t147_; r = t148_; p_ = t149_; p::t!('try132_, v144_.add(r.clone())); } Val::set(v144_) })), 1i64))
        {
            {
                let e = p::raised(p::t!('try132_, p::construct(T::ValueError, Args::from([__k(106)]))));
                break 'try132_ Err(e);
            }
        }
        if p::t!('try132_, p::ne(p::t!('try132_, p::len(&{ let mut v150_ = p::Set::new(); let mut it151_ = p::t!('try132_, p::iter(&drivesplits)); while let Some(t152_) = p::t!('try132_, it151_.next()) { let mut d = Val::Unbound; let mut r = Val::Unbound; let mut p_ = Val::Unbound; let [t153_, t154_, t155_] = p::t!('try132_, p::unpack::<3>(&t152_)); d = t153_; r = t154_; p_ = t155_; p::t!('try132_, v150_.add(d.clone())); } Val::set(v150_) })), 1i64))
        {
            {
                let e = p::raised(p::t!('try132_, p::construct(T::ValueError, Args::from([__k(107)]))));
                break 'try132_ Err(e);
            }
        }
        let t156_ = p::t!('try132_, splitroot(p::t!('try132_, p::call_method(&p::t!('try132_, p::at(&paths, 0i64)), S::replace, Args::from([altsep.clone(), sep.clone()])))));
        let [t157_, t158_, t159_] = p::t!('try132_, p::unpack::<3>(&t156_));
        drive = t157_;
        root = t158_;
        path = t159_;
        common = p::t!('try132_, p::call_method(&path, S::split, Args::from([sep.clone()])));
        common = {
            let mut v160_: Vec<Val> = vec![];
            let mut it161_ = p::t!('try132_, p::iter(&common));
            while let Some(t162_) = p::t!('try132_, it161_.next()) {
                let mut c = Val::Unbound;
                c = t162_;
                if !(p::t!('try132_, p::truthy(&c)) && p::t!('try132_, p::ne(&c, &curdir))) {
                    continue;
                }
                v160_.push(c.clone());
            }
            Val::list(v160_)
        };
        split_paths = {
            let mut v163_: Vec<Val> = vec![];
            let mut it164_ = p::t!('try132_, p::iter(&split_paths));
            while let Some(t165_) = p::t!('try132_, it164_.next()) {
                let mut s = Val::Unbound;
                s = t165_;
                v163_.push({
                    let mut v166_: Vec<Val> = vec![];
                    let mut it167_ = p::t!('try132_, p::iter(&s));
                    while let Some(t168_) = p::t!('try132_, it167_.next()) {
                        let mut c = Val::Unbound;
                        c = t168_;
                        if !(p::t!('try132_, p::truthy(&c)) && p::t!('try132_, p::ne(&c, &curdir))) {
                            continue;
                        }
                        v166_.push(c.clone());
                    }
                    Val::list(v166_)
                });
            }
            Val::list(v163_)
        };
        s1 = p::t!('try132_, p::builtins::min(Args::from([split_paths.clone()])));
        s2 = p::t!('try132_, p::builtins::max(Args::from([split_paths.clone()])));
        let mut it169_ = p::t!('try132_, p::builtins::enumerate(&s1, &Val::Unbound));
        'e172_: {
            'l171_: while let Some(t170_) = p::t!('try132_, it169_.next()) {
                let [t173_, t174_] = p::t!('try132_, p::unpack::<2>(&t170_));
                i = t173_;
                c = t174_;
                if p::t!('try132_, p::ne(&c, &p::t!('try132_, p::getitem(&s2, &i)))) {
                    common = p::t!('try132_, p::slice(&common, &Val::None, &i, &Val::None));
                    break 'e172_;
                }
            }
            common =
                p::t!('try132_, p::slice(&common, &Val::None, &Val::Int(p::t!('try132_, p::len(&s1))), &Val::None));
        }
        return Ok(
            p::t!('try132_, p::add(&p::t!('try132_, p::add(&drive, &root)), &p::t!('try132_, p::call_method(&sep, S::join, Args::from([common.clone()]))))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r133_ {
        Ok(()) => {}
        Err(e134_) => {
            if (e134_.is(T::TypeError) || e134_.is(T::AttributeError)) {
                p::call(&crate::genericpath::_check_arg_types__f(), {
                    let mut a175_ = Args::default();
                    a175_.push(__k(45));
                    a175_.extend(&paths)?;
                    a175_
                })?;
                return Err(e134_.clone());
            } else {
                return Err(e134_);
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
    p::cached(&__G, 37, || p::Func::plain(&commonpath__D, commonpath__v, vec![]))
}
pub fn isdevdrive_182(mut path: Val) -> R {
    let r184_: R<()> = 'try183_: {
        return Ok(
            p::t!('try183_, p::call(&__k(108), Args::from([p::t!('try183_, p::call(&p::t!('try183_, __g(16)), Args::from([path.clone()])))]))),
        );
        #[allow(unreachable_code)]
        Ok(())
    };
    match r184_ {
        Ok(()) => {}
        Err(e185_) => {
            if e185_.is(T::OSError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e185_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isdevdrive_182__v(a: &mut [Val]) -> R {
    isdevdrive_182(std::mem::take(&mut a[0]))
}
static isdevdrive_182__D: p::FnDef =
    p::FnDef { name: "isdevdrive", qualname: "isdevdrive", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn isdevdrive_186(mut path: Val) -> R {
    return Ok(Val::Bool(false));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn isdevdrive_186__v(a: &mut [Val]) -> R {
    isdevdrive_186(std::mem::take(&mut a[0]))
}
static isdevdrive_186__D: p::FnDef =
    p::FnDef { name: "isdevdrive", qualname: "isdevdrive", module: __NAME, params: &[(S::path, p::Kind::Normal)] };

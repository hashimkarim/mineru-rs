//! `glob`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "glob";
fn __part0() -> R<()> {
    crate::fnmatch::__init()?;
    __set(0, Val::list(vec![__k(0), __k(1), __k(2)]));
    __set(1, p::re::compile(Args::from([__k(10)]))?);
    __set(2, p::re::compile(Args::from([__k(11)]))?);
    __set(3, p::bitor(&__k(18), &p::attr_or(&p::os::module(), S::O_DIRECTORY, Val::Int(0i64))?)?);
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
pub fn g__magic_check() -> R {
    __g(1)
}
pub fn g__magic_check_bytes() -> R {
    __g(2)
}
pub fn g___dir_open_flags() -> R {
    __g(3)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "contextlib" => p::itertools::contextlib::module(),
        "os" => p::os::module(),
        "re" => p::re::module(),
        "fnmatch" => crate::fnmatch::module(),
        "itertools" => p::itertools::module(),
        "stat" => p::os::stat_::module(),
        "sys" => p::os::sys::module(),
        "glob" => glob__f(),
        "iglob" => iglob__f(),
        "_iglob" => _iglob__f(),
        "_glob1" => _glob1__f(),
        "_glob0" => _glob0__f(),
        "glob0" => glob0__f(),
        "glob1" => glob1__f(),
        "_glob2" => _glob2__f(),
        "_iterdir" => _iterdir__f(),
        "_listdir" => _listdir__f(),
        "_rlistdir" => _rlistdir__f(),
        "_lexists" => _lexists__f(),
        "_isdir" => _isdir__f(),
        "_join" => _join__f(),
        "has_magic" => has_magic__f(),
        "_ishidden" => _ishidden__f(),
        "_isrecursive" => _isrecursive__f(),
        "escape" => escape__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(22); static __K: p::Globals = p::Globals::new(19); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("glob"),
    || Val::str("iglob"),
    || Val::str("escape"),
    || Val::str("glob.glob"),
    || Val::str("glob.glob/2"),
    || p::native_attr(&p::itertools::module(), S::chain),
    || p::native_attr(&p::os::module(), S::path),
    || p::native_attr(&p::os::module(), S::fsencode),
    || p::native_attr(&p::os::module(), S::curdir),
    || Val::str("ASCII"),
    || Val::str("([*?[])"),
    || Val::bytes(b"([*?[])"),
    || Val::str("."),
    || Val::bytes(b"."),
    || Val::bytes(b"**"),
    || Val::str("**"),
    || Val::bytes(b"[\x5c1]"),
    || Val::str("[\\1]"),
    || p::native_attr(&p::os::module(), S::O_RDONLY),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "magic_check",
    "magic_check_bytes",
    "_dir_open_flags",
    "glob",
    "iglob",
    "_iglob",
    "_glob1",
    "_glob0",
    "glob0",
    "glob1",
    "_glob2",
    "_iterdir",
    "_listdir",
    "_rlistdir",
    "_lexists",
    "_isdir",
    "_join",
    "has_magic",
    "_ishidden",
    "_isrecursive",
    "escape",
];
pub fn glob(mut pathname: Val, mut root_dir: Val, mut dir_fd: Val, mut recursive: Val, mut include_hidden: Val) -> R {
    return Ok(Val::list(p::to_vec(&iglob(
        pathname.clone(),
        root_dir.clone(),
        dir_fd.clone(),
        recursive.clone(),
        include_hidden.clone(),
    )?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn glob__v(a: &mut [Val]) -> R {
    glob(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static glob__D: p::FnDef = p::FnDef {
    name: "glob",
    qualname: "glob",
    module: __NAME,
    params: &[
        (S::pathname, p::Kind::Normal),
        (S::root_dir, p::Kind::KeywordOnly),
        (S::dir_fd, p::Kind::KeywordOnly),
        (S::recursive, p::Kind::KeywordOnly),
        (S::include_hidden, p::Kind::KeywordOnly),
    ],
};
pub fn glob__f() -> Val {
    p::cached(&__G, 4, || {
        p::Func::plain(&glob__D, glob__v, vec![Val::Unbound, Val::None, Val::None, Val::Bool(false), Val::Bool(false)])
    })
}
pub fn iglob(mut pathname: Val, mut root_dir: Val, mut dir_fd: Val, mut recursive: Val, mut include_hidden: Val) -> R {
    let mut it = Val::Unbound;
    let mut s = Val::Unbound;
    p::os::sys::audit(Args::from([__k(3), pathname.clone(), recursive.clone()]))?;
    p::os::sys::audit(Args::from([__k(4), pathname.clone(), recursive.clone(), root_dir.clone(), dir_fd.clone()]))?;
    if !root_dir.is_none() {
        root_dir = p::os::fspath(Args::from([root_dir.clone()]))?;
    } else {
        root_dir = p::slice(&pathname, &Val::None, &Val::Int(0i64), &Val::None)?;
    }
    it = _iglob(
        pathname.clone(),
        root_dir.clone(),
        dir_fd.clone(),
        recursive.clone(),
        Val::Bool(false),
        include_hidden.clone(),
    )?;
    if (!p::truthy(&pathname)?
        || (p::truthy(&recursive)?
            && p::truthy(&_isrecursive(p::slice(&pathname, &Val::None, &Val::Int(2i64), &Val::None)?)?)?))
    {
        let r2_: R<()> = 'try1_: {
            s = p::t!('try1_, p::builtins::next(&it));
            if p::t!('try1_, p::truthy(&s)) {
                it = p::t!('try1_, p::call(&__k(5), Args::from([Val::tuple([s.clone()]), it.clone()])));
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r2_ {
            Ok(()) => {}
            Err(e3_) => {
                if e3_.is(T::StopIteration) {
                } else {
                    return Err(e3_);
                }
            }
        }
    }
    return Ok(it.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn iglob__v(a: &mut [Val]) -> R {
    iglob(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static iglob__D: p::FnDef = p::FnDef {
    name: "iglob",
    qualname: "iglob",
    module: __NAME,
    params: &[
        (S::pathname, p::Kind::Normal),
        (S::root_dir, p::Kind::KeywordOnly),
        (S::dir_fd, p::Kind::KeywordOnly),
        (S::recursive, p::Kind::KeywordOnly),
        (S::include_hidden, p::Kind::KeywordOnly),
    ],
};
pub fn iglob__f() -> Val {
    p::cached(&__G, 5, || {
        p::Func::plain(
            &iglob__D,
            iglob__v,
            vec![Val::Unbound, Val::None, Val::None, Val::Bool(false), Val::Bool(false)],
        )
    })
}
pub fn _iglob(
    mut pathname: Val,
    mut root_dir: Val,
    mut dir_fd: Val,
    mut recursive: Val,
    mut dironly: Val,
    mut include_hidden: Val,
) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut dirname = Val::Unbound;
        let mut basename = Val::Unbound;
        let mut dirs = Val::Unbound;
        let mut glob_in_dir = Val::Unbound;
        let mut name = Val::Unbound;
        let t4_ = p::call_method(&__k(6), S::split, Args::from([pathname.clone()]))?;
        let [t5_, t6_] = p::unpack::<2>(&t4_)?;
        dirname = t5_;
        basename = t6_;
        if !p::truthy(&has_magic(pathname.clone())?)? {
            if !!p::truthy(&dironly)? {
                return Err(p::exc(T::AssertionError, ""));
            }
            if p::truthy(&basename)? {
                if p::truthy(&_lexists(_join(root_dir.clone(), pathname.clone())?, dir_fd.clone())?)? {
                    y__.give(pathname.clone()).await?;
                }
            } else {
                if p::truthy(&_isdir(_join(root_dir.clone(), dirname.clone())?, dir_fd.clone())?)? {
                    y__.give(pathname.clone()).await?;
                }
            }
            return Ok(Val::None);
        }
        if !p::truthy(&dirname)? {
            if (p::truthy(&recursive)? && p::truthy(&_isrecursive(basename.clone())?)?) {
                y__.from(&_glob2(
                    root_dir.clone(),
                    basename.clone(),
                    dir_fd.clone(),
                    dironly.clone(),
                    include_hidden.clone(),
                )?)
                .await?;
            } else {
                y__.from(&_glob1(
                    root_dir.clone(),
                    basename.clone(),
                    dir_fd.clone(),
                    dironly.clone(),
                    include_hidden.clone(),
                )?)
                .await?;
            }
            return Ok(Val::None);
        }
        if (p::ne(&dirname, &pathname)? && p::truthy(&has_magic(dirname.clone())?)?) {
            dirs = _iglob(
                dirname.clone(),
                root_dir.clone(),
                dir_fd.clone(),
                recursive.clone(),
                Val::Bool(true),
                include_hidden.clone(),
            )?;
        } else {
            dirs = Val::list(vec![dirname.clone()]);
        }
        if p::truthy(&has_magic(basename.clone())?)? {
            if (p::truthy(&recursive)? && p::truthy(&_isrecursive(basename.clone())?)?) {
                glob_in_dir = _glob2__f();
            } else {
                glob_in_dir = _glob1__f();
            }
        } else {
            glob_in_dir = _glob0__f();
        }
        let mut it7_ = p::iter(&dirs)?;
        'l9_: while let Some(t8_) = it7_.next()? {
            dirname = t8_;
            let mut it10_ = p::iter(&p::call(
                &glob_in_dir,
                Args::from([
                    _join(root_dir.clone(), dirname.clone())?,
                    basename.clone(),
                    dir_fd.clone(),
                    dironly.clone(),
                ])
                .with(S::include_hidden, include_hidden.clone()),
            )?)?;
            'l12_: while let Some(t11_) = it10_.next()? {
                name = t11_;
                y__.give(p::call_method(&__k(6), S::join, Args::from([dirname.clone(), name.clone()]))?).await?;
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _iglob__v(a: &mut [Val]) -> R {
    _iglob(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static _iglob__D: p::FnDef = p::FnDef {
    name: "_iglob",
    qualname: "_iglob",
    module: __NAME,
    params: &[
        (S::pathname, p::Kind::Normal),
        (S::root_dir, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::recursive, p::Kind::Normal),
        (S::dironly, p::Kind::Normal),
        (S::include_hidden, p::Kind::Normal),
    ],
};
pub fn _iglob__f() -> Val {
    p::cached(&__G, 6, || {
        p::Func::plain(
            &_iglob__D,
            _iglob__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
static _glob1_genexpr_13__D: p::FnDef = p::FnDef {
    name: "<genexpr>",
    qualname: "_glob1.<locals>.<genexpr>",
    module: __NAME,
    params: &[(S::_0, p::Kind::Normal)],
};
pub fn _glob1(mut dirname: Val, mut pattern: Val, mut dir_fd: Val, mut dironly: Val, mut include_hidden: Val) -> R {
    let mut names = Val::Unbound;
    names = _listdir(dirname.clone(), dir_fd.clone(), dironly.clone())?;
    if (p::truthy(&include_hidden)? || !p::truthy(&_ishidden(pattern.clone())?)?) {
        names = p::call1(
            &{
                let include_hidden = include_hidden.clone();
                p::Func::closure(
                    &_glob1_genexpr_13__D,
                    move |this__: &Val, a__: &mut [Val]| -> R {
                        let mut include_hidden = include_hidden.clone();
                        let mut arg0__ = std::mem::take(&mut a__[0]);
                        Ok(p::generator(async move |y__: p::Yield| -> R {
                            let mut x = Val::Unbound;
                            let mut it14_ = p::iter(&arg0__)?;
                            'l16_: while let Some(t15_) = it14_.next()? {
                                x = t15_;
                                if (p::truthy(&include_hidden)? || !p::truthy(&_ishidden(x.clone())?)?) {
                                    y__.give(x.clone()).await?;
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(Val::None)
                        }))
                    },
                    vec![],
                )
            },
            p::builtins::iter_value(&names)?,
        )?;
    }
    return Ok(crate::fnmatch::filter(names.clone(), pattern.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _glob1__v(a: &mut [Val]) -> R {
    _glob1(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _glob1__D: p::FnDef = p::FnDef {
    name: "_glob1",
    qualname: "_glob1",
    module: __NAME,
    params: &[
        (S::dirname, p::Kind::Normal),
        (S::pattern, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::dironly, p::Kind::Normal),
        (S::include_hidden, p::Kind::Normal),
    ],
};
pub fn _glob1__f() -> Val {
    p::cached(&__G, 7, || {
        p::Func::plain(
            &_glob1__D,
            _glob1__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn _glob0(mut dirname: Val, mut basename: Val, mut dir_fd: Val, mut dironly: Val, mut include_hidden: Val) -> R {
    if p::truthy(&basename)? {
        if p::truthy(&_lexists(_join(dirname.clone(), basename.clone())?, dir_fd.clone())?)? {
            return Ok(Val::list(vec![basename.clone()]));
        }
    } else {
        if p::truthy(&_isdir(dirname.clone(), dir_fd.clone())?)? {
            return Ok(Val::list(vec![basename.clone()]));
        }
    }
    return Ok(Val::list(vec![]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _glob0__v(a: &mut [Val]) -> R {
    _glob0(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _glob0__D: p::FnDef = p::FnDef {
    name: "_glob0",
    qualname: "_glob0",
    module: __NAME,
    params: &[
        (S::dirname, p::Kind::Normal),
        (S::basename, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::dironly, p::Kind::Normal),
        (S::include_hidden, p::Kind::Normal),
    ],
};
pub fn _glob0__f() -> Val {
    p::cached(&__G, 8, || {
        p::Func::plain(
            &_glob0__D,
            _glob0__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn glob0(mut dirname: Val, mut pattern: Val) -> R {
    return Ok(_glob0(dirname.clone(), pattern.clone(), Val::None, Val::Bool(false), Val::Bool(false))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn glob0__v(a: &mut [Val]) -> R {
    glob0(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static glob0__D: p::FnDef = p::FnDef {
    name: "glob0",
    qualname: "glob0",
    module: __NAME,
    params: &[(S::dirname, p::Kind::Normal), (S::pattern, p::Kind::Normal)],
};
pub fn glob0__f() -> Val {
    p::cached(&__G, 9, || p::Func::plain(&glob0__D, glob0__v, vec![]))
}
pub fn glob1(mut dirname: Val, mut pattern: Val) -> R {
    return Ok(_glob1(dirname.clone(), pattern.clone(), Val::None, Val::Bool(false), Val::Bool(false))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn glob1__v(a: &mut [Val]) -> R {
    glob1(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static glob1__D: p::FnDef = p::FnDef {
    name: "glob1",
    qualname: "glob1",
    module: __NAME,
    params: &[(S::dirname, p::Kind::Normal), (S::pattern, p::Kind::Normal)],
};
pub fn glob1__f() -> Val {
    p::cached(&__G, 10, || p::Func::plain(&glob1__D, glob1__v, vec![]))
}
pub fn _glob2(mut dirname: Val, mut pattern: Val, mut dir_fd: Val, mut dironly: Val, mut include_hidden: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        if !p::truthy(&_isrecursive(pattern.clone())?)? {
            return Err(p::exc(T::AssertionError, ""));
        }
        if (!p::truthy(&dirname)? || p::truthy(&_isdir(dirname.clone(), dir_fd.clone())?)?) {
            y__.give(p::slice(&pattern, &Val::None, &Val::Int(0i64), &Val::None)?).await?;
        }
        y__.from(&_rlistdir(dirname.clone(), dir_fd.clone(), dironly.clone(), include_hidden.clone())?).await?;
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _glob2__v(a: &mut [Val]) -> R {
    _glob2(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _glob2__D: p::FnDef = p::FnDef {
    name: "_glob2",
    qualname: "_glob2",
    module: __NAME,
    params: &[
        (S::dirname, p::Kind::Normal),
        (S::pattern, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::dironly, p::Kind::Normal),
        (S::include_hidden, p::Kind::Normal),
    ],
};
pub fn _glob2__f() -> Val {
    p::cached(&__G, 11, || {
        p::Func::plain(
            &_glob2__D,
            _glob2__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)],
        )
    })
}
pub fn _iterdir(mut dirname: Val, mut dir_fd: Val, mut dironly: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut fd = Val::Unbound;
        let mut fsencode = Val::Unbound;
        let mut arg = Val::Unbound;
        let mut it = Val::Unbound;
        let mut entry = Val::Unbound;
        let r18_: R<()> = 'try17_: {
            fd = Val::None;
            fsencode = Val::None;
            if !dir_fd.is_none() {
                if p::t!('try17_, p::truthy(&dirname)) {
                    let t20_ = p::t!('try17_, p::os::open(Args::from([dirname.clone(), p::t!('try17_, __g(3))]).with(S::dir_fd, dir_fd.clone())));
                    fd = t20_.clone();
                    arg = t20_;
                } else {
                    arg = dir_fd.clone();
                }
                if p::is_a(&dirname, T::Bytes) {
                    fsencode = __k(7);
                }
            } else {
                if p::t!('try17_, p::truthy(&dirname)) {
                    arg = dirname.clone();
                } else {
                    if p::is_a(&dirname, T::Bytes) {
                        arg = p::t!('try17_, p::construct(T::Bytes, Args::from([__k(8), __k(9)])));
                    } else {
                        arg = __k(8);
                    }
                }
            }
            let f22_ = 'fin21_: {
                let cm23_ = p::f!('fin21_, p::os::scandir(Args::from([arg.clone()])));
                let t26_ = p::f!('fin21_, p::enter(&cm23_));
                let f25_ = 'fin24_: {
                    it = t26_;
                    let mut it27_ = p::f!('fin24_, p::iter(&it));
                    'l29_: while let Some(t28_) = p::f!('fin24_, it27_.next()) {
                        entry = t28_;
                        let r31_: R<()> = 'try30_: {
                            if (!p::t!('try30_, p::truthy(&dironly))
                                || p::t!('try30_, p::truthy(&p::t!('try30_, p::call_method(&entry, S::is_dir, Args::default())))))
                            {
                                if !fsencode.is_none() {
                                    p::t!('try30_, y__.give(p::t!('try30_, p::call(&fsencode, Args::from([p::t!('try30_, p::attr(&entry, S::name))])))).await);
                                } else {
                                    p::t!('try30_, y__.give(p::t!('try30_, p::attr(&entry, S::name))).await);
                                }
                            }
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r31_ {
                            Ok(()) => {}
                            Err(e32_) => {
                                if e32_.is(T::OSError) {
                                } else {
                                    break 'fin24_ p::Flow::Raise(e32_);
                                }
                            }
                        }
                    }
                    #[allow(unreachable_code)]
                    p::Flow::Done
                };
                match p::f!('fin21_, p::leave(&cm23_, f25_)) {
                    p::Flow::Done => {}
                    p::Flow::Raise(e) => {
                        break 'fin21_ p::Flow::Raise(e);
                    }
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
                #[allow(unreachable_code)]
                p::Flow::Done
            };
            if !fd.is_none() {
                p::t!('try17_, p::os::close(Args::from([fd.clone()])));
            }
            match f22_ {
                p::Flow::Done => {}
                p::Flow::Raise(e) => {
                    break 'try17_ Err(e);
                }
                #[allow(unreachable_patterns)]
                _ => {}
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r18_ {
            Ok(()) => {}
            Err(e19_) => {
                if e19_.is(T::OSError) {
                    return Ok(Val::None);
                } else {
                    return Err(e19_);
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _iterdir__v(a: &mut [Val]) -> R {
    _iterdir(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _iterdir__D: p::FnDef = p::FnDef {
    name: "_iterdir",
    qualname: "_iterdir",
    module: __NAME,
    params: &[(S::dirname, p::Kind::Normal), (S::dir_fd, p::Kind::Normal), (S::dironly, p::Kind::Normal)],
};
pub fn _iterdir__f() -> Val {
    p::cached(&__G, 12, || p::Func::plain(&_iterdir__D, _iterdir__v, vec![]))
}
pub fn _listdir(mut dirname: Val, mut dir_fd: Val, mut dironly: Val) -> R {
    let mut it = Val::Unbound;
    let cm33_ =
        p::itertools::contextlib::closing(Args::from([_iterdir(dirname.clone(), dir_fd.clone(), dironly.clone())?]))?;
    let t36_ = p::enter(&cm33_)?;
    let f35_ = 'fin34_: {
        it = t36_;
        break 'fin34_ p::Flow::Return(Val::list(p::f!('fin34_, p::to_vec(&it))));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm33_, f35_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        p::Flow::Return(v) => {
            return Ok(v);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _listdir__v(a: &mut [Val]) -> R {
    _listdir(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _listdir__D: p::FnDef = p::FnDef {
    name: "_listdir",
    qualname: "_listdir",
    module: __NAME,
    params: &[(S::dirname, p::Kind::Normal), (S::dir_fd, p::Kind::Normal), (S::dironly, p::Kind::Normal)],
};
pub fn _listdir__f() -> Val {
    p::cached(&__G, 13, || p::Func::plain(&_listdir__D, _listdir__v, vec![]))
}
pub fn _rlistdir(mut dirname: Val, mut dir_fd: Val, mut dironly: Val, mut include_hidden: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut names = Val::Unbound;
        let mut x = Val::Unbound;
        let mut path = Val::Unbound;
        let mut y = Val::Unbound;
        names = _listdir(dirname.clone(), dir_fd.clone(), dironly.clone())?;
        let mut it37_ = p::iter(&names)?;
        'l39_: while let Some(t38_) = it37_.next()? {
            x = t38_;
            if (p::truthy(&include_hidden)? || !p::truthy(&_ishidden(x.clone())?)?) {
                y__.give(x.clone()).await?;
                path = (if p::truthy(&dirname)? { _join(dirname.clone(), x.clone())? } else { x.clone() });
                let mut it40_ =
                    p::iter(&_rlistdir(path.clone(), dir_fd.clone(), dironly.clone(), include_hidden.clone())?)?;
                'l42_: while let Some(t41_) = it40_.next()? {
                    y = t41_;
                    y__.give(_join(x.clone(), y.clone())?).await?;
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _rlistdir__v(a: &mut [Val]) -> R {
    _rlistdir(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _rlistdir__D: p::FnDef = p::FnDef {
    name: "_rlistdir",
    qualname: "_rlistdir",
    module: __NAME,
    params: &[
        (S::dirname, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::dironly, p::Kind::Normal),
        (S::include_hidden, p::Kind::Normal),
    ],
};
pub fn _rlistdir__f() -> Val {
    p::cached(&__G, 14, || {
        p::Func::plain(&_rlistdir__D, _rlistdir__v, vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false)])
    })
}
pub fn _lexists(mut pathname: Val, mut dir_fd: Val) -> R {
    if dir_fd.is_none() {
        return Ok(p::call_method(&__k(6), S::lexists, Args::from([pathname.clone()]))?);
    }
    let r44_: R<()> = 'try43_: {
        p::t!('try43_, p::os::lstat(Args::from([pathname.clone()]).with(S::dir_fd, dir_fd.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r44_ {
        Ok(()) => {
            return Ok(Val::Bool(true));
        }
        Err(e45_) => {
            if (e45_.is(T::OSError) || e45_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e45_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _lexists__v(a: &mut [Val]) -> R {
    _lexists(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _lexists__D: p::FnDef = p::FnDef {
    name: "_lexists",
    qualname: "_lexists",
    module: __NAME,
    params: &[(S::pathname, p::Kind::Normal), (S::dir_fd, p::Kind::Normal)],
};
pub fn _lexists__f() -> Val {
    p::cached(&__G, 15, || p::Func::plain(&_lexists__D, _lexists__v, vec![]))
}
pub fn _isdir(mut pathname: Val, mut dir_fd: Val) -> R {
    let mut st = Val::Unbound;
    if dir_fd.is_none() {
        return Ok(p::call_method(&__k(6), S::isdir, Args::from([pathname.clone()]))?);
    }
    let r47_: R<()> = 'try46_: {
        st = p::t!('try46_, p::os::stat(Args::from([pathname.clone()]).with(S::dir_fd, dir_fd.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r47_ {
        Ok(()) => {
            return Ok(p::os::stat_::S_ISDIR(Args::from([p::attr(&st, S::st_mode)?]))?);
        }
        Err(e48_) => {
            if (e48_.is(T::OSError) || e48_.is(T::ValueError)) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e48_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _isdir__v(a: &mut [Val]) -> R {
    _isdir(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _isdir__D: p::FnDef = p::FnDef {
    name: "_isdir",
    qualname: "_isdir",
    module: __NAME,
    params: &[(S::pathname, p::Kind::Normal), (S::dir_fd, p::Kind::Normal)],
};
pub fn _isdir__f() -> Val {
    p::cached(&__G, 16, || p::Func::plain(&_isdir__D, _isdir__v, vec![]))
}
pub fn _join(mut dirname: Val, mut basename: Val) -> R {
    if (!p::truthy(&dirname)? || !p::truthy(&basename)?) {
        return Ok({
            let t49_ = dirname.clone();
            if !p::truthy(&t49_)? { basename.clone() } else { t49_ }
        });
    }
    return Ok(p::call_method(&__k(6), S::join, Args::from([dirname.clone(), basename.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _join__v(a: &mut [Val]) -> R {
    _join(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _join__D: p::FnDef = p::FnDef {
    name: "_join",
    qualname: "_join",
    module: __NAME,
    params: &[(S::dirname, p::Kind::Normal), (S::basename, p::Kind::Normal)],
};
pub fn _join__f() -> Val {
    p::cached(&__G, 17, || p::Func::plain(&_join__D, _join__v, vec![]))
}
pub fn has_magic(mut s: Val) -> R {
    let mut r#match = Val::Unbound;
    if p::is_a(&s, T::Bytes) {
        r#match = p::call_method(&__g(2)?, S::search, Args::from([s.clone()]))?;
    } else {
        r#match = p::call_method(&__g(1)?, S::search, Args::from([s.clone()]))?;
    }
    return Ok(Val::Bool(!r#match.is_none()));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn has_magic__v(a: &mut [Val]) -> R {
    has_magic(std::mem::take(&mut a[0]))
}
static has_magic__D: p::FnDef =
    p::FnDef { name: "has_magic", qualname: "has_magic", module: __NAME, params: &[(S::s, p::Kind::Normal)] };
pub fn has_magic__f() -> Val {
    p::cached(&__G, 18, || p::Func::plain(&has_magic__D, has_magic__v, vec![]))
}
pub fn _ishidden(mut path: Val) -> R {
    return Ok(Val::Bool(p::contains(&Val::tuple([__k(12), p::at(&__k(13), 0i64)?]), &p::at(&path, 0i64)?)?));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ishidden__v(a: &mut [Val]) -> R {
    _ishidden(std::mem::take(&mut a[0]))
}
static _ishidden__D: p::FnDef =
    p::FnDef { name: "_ishidden", qualname: "_ishidden", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _ishidden__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&_ishidden__D, _ishidden__v, vec![]))
}
pub fn _isrecursive(mut pattern: Val) -> R {
    if p::is_a(&pattern, T::Bytes) {
        return Ok(p::eq_v(&pattern, &__k(14))?);
    } else {
        return Ok(p::eq_v(&pattern, &__k(15))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _isrecursive__v(a: &mut [Val]) -> R {
    _isrecursive(std::mem::take(&mut a[0]))
}
static _isrecursive__D: p::FnDef = p::FnDef {
    name: "_isrecursive",
    qualname: "_isrecursive",
    module: __NAME,
    params: &[(S::pattern, p::Kind::Normal)],
};
pub fn _isrecursive__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&_isrecursive__D, _isrecursive__v, vec![]))
}
pub fn escape(mut pathname: Val) -> R {
    let mut drive = Val::Unbound;
    let t50_ = p::call_method(&__k(6), S::splitdrive, Args::from([pathname.clone()]))?;
    let [t51_, t52_] = p::unpack::<2>(&t50_)?;
    drive = t51_;
    pathname = t52_;
    if p::is_a(&pathname, T::Bytes) {
        pathname = p::call_method(&__g(2)?, S::sub, Args::from([__k(16), pathname.clone()]))?;
    } else {
        pathname = p::call_method(&__g(1)?, S::sub, Args::from([__k(17), pathname.clone()]))?;
    }
    return Ok(p::add(&drive, &pathname)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn escape__v(a: &mut [Val]) -> R {
    escape(std::mem::take(&mut a[0]))
}
static escape__D: p::FnDef =
    p::FnDef { name: "escape", qualname: "escape", module: __NAME, params: &[(S::pathname, p::Kind::Normal)] };
pub fn escape__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&escape__D, escape__v, vec![]))
}

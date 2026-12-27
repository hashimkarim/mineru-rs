//! `tempfile`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "tempfile";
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
    crate::shutil::__init()?;
    __set(1, __k(13));
    __set(2, p::bitor(&p::bitor(&__k(14), &__k(15))?, &__k(16))?);
    if p::has_attr(&p::os::module(), S::O_NOFOLLOW)? {
        __set(2, p::inplace(p::Op::Or, &__g(2)?, &__k(17))?);
    }
    __set(3, __g(2)?);
    if p::has_attr(&p::os::module(), S::O_BINARY)? {
        __set(3, p::inplace(p::Op::Or, &__g(3)?, &__k(18))?);
    }
    if p::has_attr(&p::os::module(), S::TMP_MAX)? {
        __set(4, __k(19));
    } else {
        __set(4, Val::Int(10000i64));
    }
    __set(5, __k(20));
    __set(6, p::call(&__g(1)?, Args::default())?);
    __set(7, {
        let mut ns = p::Namespace::default();
        ns.set(S::characters, __k(25));
        ns.set(
            S::rng,
            p::functools::property(Args::from([p::Func::plain(
                &_RandomNameSequence_rng_7__D,
                _RandomNameSequence_rng_7__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::__iter__,
            p::Func::plain(&_RandomNameSequence___iter___10__D, _RandomNameSequence___iter___10__v, vec![]),
        );
        ns.set(
            S::__next__,
            p::Func::plain(&_RandomNameSequence___next___11__D, _RandomNameSequence___next___11__v, vec![]),
        );
        let made = p::build_class("_RandomNameSequence", "_RandomNameSequence", __NAME, vec![], ns)?;
        made
    });
    __set(8, Val::None);
    __set(9, {
        let t44_ = p::le_v(&p::set_of(vec![__k(52), __k(53), __k(54)])?, &__k(55))?;
        if p::truthy(&t44_)? { Val::Bool(p::contains(&__k(56), &__k(52))?) } else { t44_ }
    });
    let r46_: R<()> = 'try45_: {
        __set(10, p::t!('try45_, p::bitor(&p::t!('try45_, p::bitor(&__k(57), &__k(58))), &__k(17))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r46_ {
        Ok(()) => {}
        Err(e47_) => {
            if e47_.is(T::AttributeError) {
                __set(10, Val::None);
            } else {
                return Err(e47_);
            }
        }
    }
    __set(11, Val::None);
    __set(37, __g(5)?);
    __set(12, {
        let mut ns = p::Namespace::default();
        ns.set(S::cleanup_called, Val::Bool(false));
        ns.set(S::close_called, Val::Bool(false));
        ns.set(
            S::__init__,
            p::Func::plain(
                &_TemporaryFileCloser___init___74__D,
                _TemporaryFileCloser___init___74__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(true), Val::Bool(true)],
            ),
        );
        ns.set(
            S::cleanup,
            p::Func::plain(
                &_TemporaryFileCloser_cleanup_79__D,
                _TemporaryFileCloser_cleanup_79__v,
                vec![Val::Unbound, p::eq_v(&__k(29), &__k(62))?, __k(53)],
            ),
        );
        ns.set(S::close, p::Func::plain(&_TemporaryFileCloser_close_87__D, _TemporaryFileCloser_close_87__v, vec![]));
        ns.set(
            S::__del__,
            p::Func::plain(&_TemporaryFileCloser___del___91__D, _TemporaryFileCloser___del___91__v, vec![]),
        );
        let made = p::build_class("_TemporaryFileCloser", "_TemporaryFileCloser", __NAME, vec![], ns)?;
        made
    });
    __set(13, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &_TemporaryFileWrapper___init___92__D,
                _TemporaryFileWrapper___init___92__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(true), Val::Bool(true)],
            ),
        );
        ns.set(
            S::__getattr__,
            p::Func::plain(&_TemporaryFileWrapper___getattr___96__D, _TemporaryFileWrapper___getattr___96__v, vec![]),
        );
        ns.set(
            S::__enter__,
            p::Func::plain(&_TemporaryFileWrapper___enter___100__D, _TemporaryFileWrapper___enter___100__v, vec![]),
        );
        ns.set(
            S::__exit__,
            p::Func::plain(&_TemporaryFileWrapper___exit___101__D, _TemporaryFileWrapper___exit___101__v, vec![]),
        );
        ns.set(
            S::close,
            p::Func::plain(&_TemporaryFileWrapper_close_102__D, _TemporaryFileWrapper_close_102__v, vec![]),
        );
        ns.set(
            S::__iter__,
            p::Func::plain(&_TemporaryFileWrapper___iter___103__D, _TemporaryFileWrapper___iter___103__v, vec![]),
        );
        let made = p::build_class("_TemporaryFileWrapper", "_TemporaryFileWrapper", __NAME, vec![], ns)?;
        made
    });
    if (!p::eq_str(&__k(29), "posix")? || p::eq_str(&__k(67), "cygwin")?) {
        __set(14, NamedTemporaryFile__f());
    } else {
        __set(15, Val::Bool(p::has_attr(&p::os::module(), S::O_TMPFILE)?));
        __set(
            14,
            p::Func::plain(
                &TemporaryFile_123__D,
                TemporaryFile_123__v,
                vec![__k(69), Val::Int((-1i64)), Val::None, Val::None, Val::None, Val::None, Val::None, Val::None],
            ),
        );
    }
    __set(16, {
        let mut ns = p::Namespace::default();
        ns.set(S::_rolled, Val::Bool(false));
        ns.set(
            S::__init__,
            p::Func::plain(
                &SpooledTemporaryFile___init___142__D,
                SpooledTemporaryFile___init___142__v,
                vec![
                    Val::Unbound,
                    Val::Int(0i64),
                    __k(69),
                    Val::Int((-1i64)),
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                    Val::None,
                ],
            ),
        );
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(80)]))?);
        ns.set(
            S::_check,
            p::Func::plain(&SpooledTemporaryFile__check_149__D, SpooledTemporaryFile__check_149__v, vec![]),
        );
        ns.set(
            S::rollover,
            p::Func::plain(&SpooledTemporaryFile_rollover_150__D, SpooledTemporaryFile_rollover_150__v, vec![]),
        );
        ns.set(
            S::__enter__,
            p::Func::plain(&SpooledTemporaryFile___enter___154__D, SpooledTemporaryFile___enter___154__v, vec![]),
        );
        ns.set(
            S::__exit__,
            p::Func::plain(&SpooledTemporaryFile___exit___155__D, SpooledTemporaryFile___exit___155__v, vec![]),
        );
        ns.set(
            S::__iter__,
            p::Func::plain(&SpooledTemporaryFile___iter___156__D, SpooledTemporaryFile___iter___156__v, vec![]),
        );
        ns.set(
            S::__del__,
            p::Func::plain(&SpooledTemporaryFile___del___157__D, SpooledTemporaryFile___del___157__v, vec![]),
        );
        ns.set(S::close, p::Func::plain(&SpooledTemporaryFile_close_158__D, SpooledTemporaryFile_close_158__v, vec![]));
        ns.set(
            S::closed,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_closed_159__D,
                SpooledTemporaryFile_closed_159__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::encoding,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_encoding_160__D,
                SpooledTemporaryFile_encoding_160__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::errors,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_errors_161__D,
                SpooledTemporaryFile_errors_161__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::fileno,
            p::Func::plain(&SpooledTemporaryFile_fileno_162__D, SpooledTemporaryFile_fileno_162__v, vec![]),
        );
        ns.set(S::flush, p::Func::plain(&SpooledTemporaryFile_flush_163__D, SpooledTemporaryFile_flush_163__v, vec![]));
        ns.set(
            S::isatty,
            p::Func::plain(&SpooledTemporaryFile_isatty_164__D, SpooledTemporaryFile_isatty_164__v, vec![]),
        );
        ns.set(
            S::mode,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_mode_165__D,
                SpooledTemporaryFile_mode_165__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::name,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_name_169__D,
                SpooledTemporaryFile_name_169__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::newlines,
            p::functools::property(Args::from([p::Func::plain(
                &SpooledTemporaryFile_newlines_173__D,
                SpooledTemporaryFile_newlines_173__v,
                vec![],
            )]))?,
        );
        ns.set(
            S::readable,
            p::Func::plain(&SpooledTemporaryFile_readable_174__D, SpooledTemporaryFile_readable_174__v, vec![]),
        );
        ns.set(S::read, p::Func::plain(&SpooledTemporaryFile_read_175__D, SpooledTemporaryFile_read_175__v, vec![]));
        ns.set(S::read1, p::Func::plain(&SpooledTemporaryFile_read1_177__D, SpooledTemporaryFile_read1_177__v, vec![]));
        ns.set(
            S::readinto,
            p::Func::plain(&SpooledTemporaryFile_readinto_179__D, SpooledTemporaryFile_readinto_179__v, vec![]),
        );
        ns.set(
            S::readinto1,
            p::Func::plain(&SpooledTemporaryFile_readinto1_180__D, SpooledTemporaryFile_readinto1_180__v, vec![]),
        );
        ns.set(
            S::readline,
            p::Func::plain(&SpooledTemporaryFile_readline_181__D, SpooledTemporaryFile_readline_181__v, vec![]),
        );
        ns.set(
            S::readlines,
            p::Func::plain(&SpooledTemporaryFile_readlines_183__D, SpooledTemporaryFile_readlines_183__v, vec![]),
        );
        ns.set(
            S::seekable,
            p::Func::plain(&SpooledTemporaryFile_seekable_185__D, SpooledTemporaryFile_seekable_185__v, vec![]),
        );
        ns.set(S::seek, p::Func::plain(&SpooledTemporaryFile_seek_186__D, SpooledTemporaryFile_seek_186__v, vec![]));
        ns.set(S::tell, p::Func::plain(&SpooledTemporaryFile_tell_188__D, SpooledTemporaryFile_tell_188__v, vec![]));
        ns.set(
            S::truncate,
            p::Func::plain(
                &SpooledTemporaryFile_truncate_189__D,
                SpooledTemporaryFile_truncate_189__v,
                vec![Val::Unbound, Val::None],
            ),
        );
        ns.set(
            S::writable,
            p::Func::plain(&SpooledTemporaryFile_writable_190__D, SpooledTemporaryFile_writable_190__v, vec![]),
        );
        ns.set(S::write, p::Func::plain(&SpooledTemporaryFile_write_191__D, SpooledTemporaryFile_write_191__v, vec![]));
        ns.set(
            S::writelines,
            p::Func::plain(&SpooledTemporaryFile_writelines_192__D, SpooledTemporaryFile_writelines_192__v, vec![]),
        );
        ns.set(
            S::detach,
            p::Func::plain(&SpooledTemporaryFile_detach_196__D, SpooledTemporaryFile_detach_196__v, vec![]),
        );
        let made = p::build_class("SpooledTemporaryFile", "SpooledTemporaryFile", __NAME, vec![__k(70)], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(17, {
        let mut ns = p::Namespace::default();
        ns.set(
            S::__init__,
            p::Func::plain(
                &TemporaryDirectory___init___197__D,
                TemporaryDirectory___init___197__v,
                vec![Val::Unbound, Val::None, Val::None, Val::None, Val::Bool(false), Val::Bool(true)],
            ),
        );
        ns.set(
            S::_rmtree,
            p::functools::classmethod(Args::from([p::Func::plain(
                &TemporaryDirectory__rmtree_202__D,
                TemporaryDirectory__rmtree_202__v,
                vec![Val::Unbound, Val::Unbound, Val::Bool(false), Val::Bool(false), Val::None, Val::None],
            )]))?,
        );
        ns.set(
            S::_cleanup,
            p::functools::classmethod(Args::from([p::Func::plain(
                &TemporaryDirectory__cleanup_212__D,
                TemporaryDirectory__cleanup_212__v,
                vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::Bool(false), Val::Bool(true)],
            )]))?,
        );
        ns.set(
            S::__repr__,
            p::Func::plain(&TemporaryDirectory___repr___213__D, TemporaryDirectory___repr___213__v, vec![]),
        );
        ns.set(
            S::__enter__,
            p::Func::plain(&TemporaryDirectory___enter___214__D, TemporaryDirectory___enter___214__v, vec![]),
        );
        ns.set(
            S::__exit__,
            p::Func::plain(&TemporaryDirectory___exit___215__D, TemporaryDirectory___exit___215__v, vec![]),
        );
        ns.set(
            S::cleanup,
            p::Func::plain(&TemporaryDirectory_cleanup_216__D, TemporaryDirectory_cleanup_216__v, vec![]),
        );
        ns.set(S::__class_getitem__, p::construct(T::ClassMethod, Args::from([__k(80)]))?);
        let made = p::build_class("TemporaryDirectory", "TemporaryDirectory", __NAME, vec![], ns)?;
        made
    });
    #[allow(unreachable_code)]
    Ok(())
}
pub fn __init() -> R<()> {
    p::init_module(&__G, &[__part0, __part1])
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
pub fn g___allocate_lock() -> R {
    __g(1)
}
pub fn g___text_openflags() -> R {
    __g(2)
}
pub fn g___bin_openflags() -> R {
    __g(3)
}
pub fn g__TMP_MAX() -> R {
    __g(4)
}
pub fn g__template() -> R {
    __g(5)
}
pub fn g___once_lock() -> R {
    __g(6)
}
pub fn g___RandomNameSequence() -> R {
    __g(7)
}
pub fn g___name_sequence() -> R {
    __g(8)
}
pub fn g___rmtree_use_dir_fd() -> R {
    __g(9)
}
pub fn g___nofollow_mode() -> R {
    __g(10)
}
pub fn g__tempdir() -> R {
    __g(11)
}
pub fn g___TemporaryFileCloser() -> R {
    __g(12)
}
pub fn g___TemporaryFileWrapper() -> R {
    __g(13)
}
pub fn g__TemporaryFile() -> R {
    __g(14)
}
pub fn g___O_TMPFILE_WORKS() -> R {
    __g(15)
}
pub fn g__SpooledTemporaryFile() -> R {
    __g(16)
}
pub fn g__TemporaryDirectory() -> R {
    __g(17)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "_functools" => p::functools::module(),
        "_warnings" => p::weak::warnings::module(),
        "_io" => p::io::module(),
        "_os" => p::os::module(),
        "_shutil" => crate::shutil::module(),
        "_errno" => p::os::errno::module(),
        "_Random" => __k(26),
        "_stat" => p::os::stat_::module(),
        "_sys" => p::os::sys::module(),
        "_types" => p::weak::types::module(),
        "_weakref" => p::weak::module(),
        "_thread" => p::threading::_thread::module(),
        "_exists" => _exists__f(),
        "_infer_return_type" => _infer_return_type__f(),
        "_sanitize_params" => _sanitize_params__f(),
        "_candidate_tempdir_list" => _candidate_tempdir_list__f(),
        "_get_default_tempdir" => _get_default_tempdir__f(),
        "_get_candidate_names" => _get_candidate_names__f(),
        "_mkstemp_inner" => _mkstemp_inner__f(),
        "_dont_follow_symlinks" => _dont_follow_symlinks__f(),
        "_resetflags" => _resetflags__f(),
        "_resetperms" => _resetperms__f(),
        "_resetperms_fd" => _resetperms_fd__f(),
        "_resetperms_at" => _resetperms_at__f(),
        "gettempprefix" => gettempprefix__f(),
        "gettempprefixb" => gettempprefixb__f(),
        "_gettempdir" => _gettempdir__f(),
        "gettempdir" => gettempdir__f(),
        "gettempdirb" => gettempdirb__f(),
        "mkstemp" => mkstemp__f(),
        "mkdtemp" => mkdtemp__f(),
        "mktemp" => mktemp__f(),
        "NamedTemporaryFile" => NamedTemporaryFile__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(40); static __K: p::Globals = p::Globals::new(87); }
static __CONSTS: &[fn() -> Val] = &[
    || Val::str("NamedTemporaryFile"),
    || Val::str("TemporaryFile"),
    || Val::str("SpooledTemporaryFile"),
    || Val::str("TemporaryDirectory"),
    || Val::str("mkstemp"),
    || Val::str("mkdtemp"),
    || Val::str("mktemp"),
    || Val::str("TMP_MAX"),
    || Val::str("gettempprefix"),
    || Val::str("tempdir"),
    || Val::str("gettempdir"),
    || Val::str("gettempprefixb"),
    || Val::str("gettempdirb"),
    || p::native_attr(&p::threading::_thread::module(), S::allocate_lock),
    || p::native_attr(&p::os::module(), S::O_RDWR),
    || p::native_attr(&p::os::module(), S::O_CREAT),
    || p::native_attr(&p::os::module(), S::O_EXCL),
    || p::native_attr(&p::os::module(), S::O_NOFOLLOW),
    || p::native_attr(&p::os::module(), S::O_BINARY),
    || p::native_attr(&p::os::module(), S::TMP_MAX),
    || Val::str("tmp"),
    || p::native_attr(&p::os::module(), S::PathLike),
    || p::tval(T::Str),
    || Val::str("Can't mix bytes and non-bytes in path components."),
    || p::tval(T::Bytes),
    || Val::str("abcdefghijklmnopqrstuvwxyz0123456789_"),
    || p::stub("random.Random"),
    || p::tval(T::Property),
    || Val::tuple([Val::str("TMPDIR"), Val::str("TEMP"), Val::str("TMP")]),
    || p::native_attr(&p::os::module(), S::name),
    || p::native_attr(&p::os::module(), S::path),
    || Val::str("~\\AppData\\Local\\Temp"),
    || Val::str("%SYSTEMROOT%\\Temp"),
    || Val::str("c:\\temp"),
    || Val::str("c:\\tmp"),
    || Val::str("\\temp"),
    || Val::str("\\tmp"),
    || Val::str("/tmp"),
    || Val::str("/var/tmp"),
    || Val::str("/usr/tmp"),
    || p::native_attr(&p::os::module(), S::curdir),
    || Val::bytes(b"blat"),
    || p::native_attr(&p::os::module(), S::W_OK),
    || p::native_attr(&p::os::errno::module(), S::ENOENT),
    || Val::str("No usable temporary directory found in %s"),
    || p::builtins::function(S::map).unwrap_or_default(),
    || p::native_attr(&p::os::module(), S::fsencode),
    || Val::str("tempfile.mkstemp"),
    || p::native_attr(&p::os::errno::module(), S::EEXIST),
    || Val::str("No usable temporary file name found"),
    || p::native_attr(&p::os::module(), S::supports_follow_symlinks),
    || p::native_attr(&p::os::module(), S::chflags),
    || p::native_attr(&p::os::module(), S::chmod),
    || p::native_attr(&p::os::module(), S::unlink),
    || p::native_attr(&p::os::module(), S::lstat),
    || p::native_attr(&p::os::module(), S::supports_dir_fd),
    || p::native_attr(&p::os::module(), S::supports_fd),
    || p::native_attr(&p::os::module(), S::O_RDONLY),
    || p::native_attr(&p::os::module(), S::O_NONBLOCK),
    || Val::str("tempfile.mkdtemp"),
    || Val::str("No usable temporary directory name found"),
    || Val::str("No usable temporary filename found"),
    || Val::str("nt"),
    || Val::str("file"),
    || p::builtins::function(S::setattr).unwrap_or_default(),
    || p::native_attr(&p::os::module(), S::O_TEMPORARY),
    || Val::str("b"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || p::native_attr(&p::os::module(), S::O_TMPFILE),
    || Val::str("w+b"),
    || p::native_attr(&p::io::module(), S::IOBase),
    || p::native_attr(&p::io::module(), S::TextIOWrapper),
    || Val::str("mode"),
    || Val::str("buffering"),
    || Val::str("suffix"),
    || Val::str("prefix"),
    || Val::str("encoding"),
    || Val::str("newline"),
    || Val::str("dir"),
    || Val::str("errors"),
    || p::native_attr(&p::weak::types::module(), S::GenericAlias),
    || Val::str("Cannot enter context with closed file"),
    || Val::str("Unclosed file {!r}"),
    || p::builtins::function(S::iter).unwrap_or_default(),
    || Val::str("Implicitly cleaning up {!r}"),
    || p::tval(T::ClassMethod),
    || Val::str("<{} {!r}>"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "__all__",
    "_allocate_lock",
    "_text_openflags",
    "_bin_openflags",
    "TMP_MAX",
    "template",
    "_once_lock",
    "_RandomNameSequence",
    "_name_sequence",
    "_rmtree_use_dir_fd",
    "_nofollow_mode",
    "tempdir",
    "_TemporaryFileCloser",
    "_TemporaryFileWrapper",
    "TemporaryFile",
    "_O_TMPFILE_WORKS",
    "SpooledTemporaryFile",
    "TemporaryDirectory",
    "_exists",
    "_infer_return_type",
    "_sanitize_params",
    "_candidate_tempdir_list",
    "_get_default_tempdir",
    "_get_candidate_names",
    "_mkstemp_inner",
    "_dont_follow_symlinks",
    "_resetflags",
    "_resetperms",
    "_resetperms_fd",
    "_resetperms_at",
    "gettempprefix",
    "gettempprefixb",
    "_gettempdir",
    "gettempdir",
    "gettempdirb",
    "mkstemp",
    "mkdtemp",
    "mktemp.prefix",
    "mktemp",
    "NamedTemporaryFile",
];
pub fn _exists(mut r#fn: Val) -> R {
    let r2_: R<()> = 'try1_: {
        p::t!('try1_, p::os::lstat(Args::from([r#fn.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {
            return Ok(Val::Bool(true));
        }
        Err(e3_) => {
            if e3_.is(T::OSError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e3_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _exists__v(a: &mut [Val]) -> R {
    _exists(std::mem::take(&mut a[0]))
}
static _exists__D: p::FnDef =
    p::FnDef { name: "_exists", qualname: "_exists", module: __NAME, params: &[(S::r#fn, p::Kind::Normal)] };
pub fn _exists__f() -> Val {
    p::cached(&__G, 18, || p::Func::plain(&_exists__D, _exists__v, vec![]))
}
pub fn _infer_return_type(mut args: Val) -> R {
    let mut return_type = Val::Unbound;
    let mut arg = Val::Unbound;
    return_type = Val::None;
    let mut it4_ = p::iter(&args)?;
    'l6_: while let Some(t5_) = it4_.next()? {
        arg = t5_;
        if arg.is_none() {
            continue 'l6_;
        }
        if p::isinstance(&arg, &__k(21))? {
            arg = p::os::fspath(Args::from([arg.clone()]))?;
        }
        if p::is_a(&arg, T::Bytes) {
            if p::same(&return_type, &__k(22)) {
                {
                    let e = p::raised(p::construct(T::TypeError, Args::from([__k(23)]))?);
                    return Err(e);
                }
            }
            return_type = __k(24);
        } else {
            if p::same(&return_type, &__k(24)) {
                {
                    let e = p::raised(p::construct(T::TypeError, Args::from([__k(23)]))?);
                    return Err(e);
                }
            }
            return_type = __k(22);
        }
    }
    if return_type.is_none() {
        if (__g(11)?.is_none() || p::is_a(&__g(11)?, T::Str)) {
            return Ok(__k(22));
        } else {
            return Ok(__k(24));
        }
    }
    return Ok(return_type.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _infer_return_type__v(a: &mut [Val]) -> R {
    _infer_return_type(std::mem::take(&mut a[0]))
}
static _infer_return_type__D: p::FnDef = p::FnDef {
    name: "_infer_return_type",
    qualname: "_infer_return_type",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest)],
};
pub fn _infer_return_type__f() -> Val {
    p::cached(&__G, 19, || p::Func::plain(&_infer_return_type__D, _infer_return_type__v, vec![]))
}
pub fn _sanitize_params(mut prefix: Val, mut suffix: Val, mut dir: Val) -> R {
    let mut output_type = Val::Unbound;
    output_type = _infer_return_type(Val::tuple(vec![prefix.clone(), suffix.clone(), dir.clone()]))?;
    if suffix.is_none() {
        suffix = p::call(&output_type, Args::default())?;
    }
    if prefix.is_none() {
        if p::same(&output_type, &__k(22)) {
            prefix = __g(5)?;
        } else {
            prefix = p::os::fsencode(Args::from([__g(5)?]))?;
        }
    }
    if dir.is_none() {
        if p::same(&output_type, &__k(22)) {
            dir = gettempdir()?;
        } else {
            dir = gettempdirb()?;
        }
    }
    return Ok(Val::tuple([prefix.clone(), suffix.clone(), dir.clone(), output_type.clone()]));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _sanitize_params__v(a: &mut [Val]) -> R {
    _sanitize_params(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _sanitize_params__D: p::FnDef = p::FnDef {
    name: "_sanitize_params",
    qualname: "_sanitize_params",
    module: __NAME,
    params: &[(S::prefix, p::Kind::Normal), (S::suffix, p::Kind::Normal), (S::dir, p::Kind::Normal)],
};
pub fn _sanitize_params__f() -> Val {
    p::cached(&__G, 20, || p::Func::plain(&_sanitize_params__D, _sanitize_params__v, vec![]))
}
pub fn _RandomNameSequence_rng_7(mut self_: Val) -> R {
    let mut cur_pid = Val::Unbound;
    cur_pid = p::os::getpid(Args::default())?;
    if p::ne(&cur_pid, &p::attr_or(&self_, S::_rng_pid, Val::None)?)? {
        let t8_ = p::call(&__k(26), Args::default())?;
        p::set_attr(&self_, S::_rng, t8_)?;
        let t9_ = cur_pid.clone();
        p::set_attr(&self_, S::_rng_pid, t9_)?;
    }
    return Ok(p::attr(&self_, S::_rng)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _RandomNameSequence_rng_7__v(a: &mut [Val]) -> R {
    _RandomNameSequence_rng_7(std::mem::take(&mut a[0]))
}
static _RandomNameSequence_rng_7__D: p::FnDef = p::FnDef {
    name: "rng",
    qualname: "_RandomNameSequence.rng",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _RandomNameSequence___iter___10(mut self_: Val) -> R {
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _RandomNameSequence___iter___10__v(a: &mut [Val]) -> R {
    _RandomNameSequence___iter___10(std::mem::take(&mut a[0]))
}
static _RandomNameSequence___iter___10__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "_RandomNameSequence.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _RandomNameSequence___next___11(mut self_: Val) -> R {
    return Ok(p::strs::join(
        "",
        &p::call_method(
            &p::attr(&self_, S::rng)?,
            S::choices,
            Args::from([p::attr(&self_, S::characters)?]).with(S::k, Val::Int(8i64)),
        )?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _RandomNameSequence___next___11__v(a: &mut [Val]) -> R {
    _RandomNameSequence___next___11(std::mem::take(&mut a[0]))
}
static _RandomNameSequence___next___11__D: p::FnDef = p::FnDef {
    name: "__next__",
    qualname: "_RandomNameSequence.__next__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _candidate_tempdir_list() -> R {
    let mut dirlist = Val::Unbound;
    let mut envname = Val::Unbound;
    let mut dirname = Val::Unbound;
    dirlist = Val::list(vec![]);
    let mut it12_ = p::iter(&__k(28))?;
    'l14_: while let Some(t13_) = it12_.next()? {
        envname = t13_;
        dirname = p::os::getenv(Args::from([envname.clone()]))?;
        if p::truthy(&dirname)? {
            p::call_method(&dirlist, S::append, Args::from([dirname.clone()]))?;
        }
    }
    if p::eq_str(&__k(29), "nt")? {
        p::call_method(
            &dirlist,
            S::extend,
            Args::from([Val::list(vec![
                p::call_method(&__k(30), S::expanduser, Args::from([__k(31)]))?,
                p::call_method(&__k(30), S::expandvars, Args::from([__k(32)]))?,
                __k(33),
                __k(34),
                __k(35),
                __k(36),
            ])]),
        )?;
    } else {
        p::call_method(&dirlist, S::extend, Args::from([Val::list(vec![__k(37), __k(38), __k(39)])]))?;
    }
    let r16_: R<()> = 'try15_: {
        p::t!('try15_, p::call_method(&dirlist, S::append, Args::from([p::t!('try15_, p::os::getcwd(Args::default()))])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r16_ {
        Ok(()) => {}
        Err(e17_) => {
            if (e17_.is(T::AttributeError) || e17_.is(T::OSError)) {
                p::call_method(&dirlist, S::append, Args::from([__k(40)]))?;
            } else {
                return Err(e17_);
            }
        }
    }
    return Ok(dirlist.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _candidate_tempdir_list__v(a: &mut [Val]) -> R {
    _candidate_tempdir_list()
}
static _candidate_tempdir_list__D: p::FnDef =
    p::FnDef { name: "_candidate_tempdir_list", qualname: "_candidate_tempdir_list", module: __NAME, params: &[] };
pub fn _candidate_tempdir_list__f() -> Val {
    p::cached(&__G, 21, || p::Func::plain(&_candidate_tempdir_list__D, _candidate_tempdir_list__v, vec![]))
}
pub fn _get_default_tempdir() -> R {
    let mut namer = Val::Unbound;
    let mut dirlist = Val::Unbound;
    let mut dir = Val::Unbound;
    let mut seq = Val::Unbound;
    let mut name = Val::Unbound;
    let mut filename = Val::Unbound;
    let mut fd = Val::Unbound;
    namer = p::call(&__g(7)?, Args::default())?;
    dirlist = _candidate_tempdir_list()?;
    let mut it18_ = p::iter(&dirlist)?;
    'l20_: while let Some(t19_) = it18_.next()? {
        dir = t19_;
        if p::ne(&dir, &__k(40))? {
            dir = p::call_method(&__k(30), S::abspath, Args::from([dir.clone()]))?;
        }
        let mut it21_ = p::range_iter(&[Val::Int(100i64)])?;
        'l23_: while let Some(t22_) = it21_.next()? {
            seq = t22_;
            name = p::builtins::next(&namer)?;
            filename = p::call_method(&__k(30), S::join, Args::from([dir.clone(), name.clone()]))?;
            let r25_: R<()> = 'try24_: {
                fd = p::t!('try24_, p::os::open(Args::from([filename.clone(), p::t!('try24_, __g(3)), Val::Int(384i64)])));
                let f28_ = 'fin27_: {
                    let f30_ = 'fin29_: {
                        p::f!('fin29_, p::os::write(Args::from([fd.clone(), __k(41)])));
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    p::f!('fin27_, p::os::close(Args::from([fd.clone()])));
                    match f30_ {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            break 'fin27_ p::Flow::Raise(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                    #[allow(unreachable_code)]
                    p::Flow::Done
                };
                p::t!('try24_, p::os::unlink(Args::from([filename.clone()])));
                match f28_ {
                    p::Flow::Done => {}
                    p::Flow::Raise(e) => {
                        break 'try24_ Err(e);
                    }
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
                return Ok(dir.clone());
                #[allow(unreachable_code)]
                Ok(())
            };
            match r25_ {
                Ok(()) => {}
                Err(e26_) => {
                    if e26_.is(T::FileExistsError) {
                    } else if e26_.is(T::PermissionError) {
                        if (p::eq_str(&__k(29), "nt")?
                            && p::truthy(&p::call_method(&__k(30), S::isdir, Args::from([dir.clone()]))?)?
                            && p::truthy(&p::os::access(Args::from([dir.clone(), __k(42)]))?)?)
                        {
                            continue 'l23_;
                        }
                        break 'l23_;
                    } else if e26_.is(T::OSError) {
                        break 'l23_;
                    } else {
                        return Err(e26_);
                    }
                }
            }
        }
    }
    {
        let e = p::raised(p::construct(T::FileNotFoundError, Args::from([__k(43), p::modulo(&__k(44), &dirlist)?]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_default_tempdir__v(a: &mut [Val]) -> R {
    _get_default_tempdir()
}
static _get_default_tempdir__D: p::FnDef =
    p::FnDef { name: "_get_default_tempdir", qualname: "_get_default_tempdir", module: __NAME, params: &[] };
pub fn _get_default_tempdir__f() -> Val {
    p::cached(&__G, 22, || p::Func::plain(&_get_default_tempdir__D, _get_default_tempdir__v, vec![]))
}
pub fn _get_candidate_names() -> R {
    if __g(8)?.is_none() {
        p::call_method(&__g(6)?, S::acquire, Args::default())?;
        let f32_ = 'fin31_: {
            if p::f!('fin31_, __g(8)).is_none() {
                __set(8, p::f!('fin31_, p::call(&p::f!('fin31_, __g(7)), Args::default())));
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&__g(6)?, S::release, Args::default())?;
        match f32_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    return Ok(__g(8)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_candidate_names__v(a: &mut [Val]) -> R {
    _get_candidate_names()
}
static _get_candidate_names__D: p::FnDef =
    p::FnDef { name: "_get_candidate_names", qualname: "_get_candidate_names", module: __NAME, params: &[] };
pub fn _get_candidate_names__f() -> Val {
    p::cached(&__G, 23, || p::Func::plain(&_get_candidate_names__D, _get_candidate_names__v, vec![]))
}
pub fn _mkstemp_inner(mut dir: Val, mut pre: Val, mut suf: Val, mut flags: Val, mut output_type: Val) -> R {
    let mut names = Val::Unbound;
    let mut seq = Val::Unbound;
    let mut name = Val::Unbound;
    let mut file = Val::Unbound;
    let mut fd = Val::Unbound;
    dir = p::call_method(&__k(30), S::abspath, Args::from([dir.clone()]))?;
    names = _get_candidate_names()?;
    if p::same(&output_type, &__k(24)) {
        names = p::call(&__k(45), Args::from([__k(46), names.clone()]))?;
    }
    let mut it33_ = p::range_iter(&[__g(4)?])?;
    'l35_: while let Some(t34_) = it33_.next()? {
        seq = t34_;
        name = p::builtins::next(&names)?;
        file = p::call_method(&__k(30), S::join, Args::from([dir.clone(), p::add(&p::add(&pre, &name)?, &suf)?]))?;
        p::os::sys::audit(Args::from([__k(47), file.clone()]))?;
        let r37_: R<()> = 'try36_: {
            fd = p::t!('try36_, p::os::open(Args::from([file.clone(), flags.clone(), Val::Int(384i64)])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r37_ {
            Ok(()) => {}
            Err(e38_) => {
                if e38_.is(T::FileExistsError) {
                    continue 'l35_;
                } else if e38_.is(T::PermissionError) {
                    if (p::eq_str(&__k(29), "nt")?
                        && p::truthy(&p::call_method(&__k(30), S::isdir, Args::from([dir.clone()]))?)?
                        && p::truthy(&p::os::access(Args::from([dir.clone(), __k(42)]))?)?)
                    {
                        continue 'l35_;
                    } else {
                        return Err(e38_.clone());
                    }
                } else {
                    return Err(e38_);
                }
            }
        }
        return Ok(Val::tuple([fd.clone(), file.clone()]));
    }
    {
        let e = p::raised(p::construct(T::FileExistsError, Args::from([__k(48), __k(49)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _mkstemp_inner__v(a: &mut [Val]) -> R {
    _mkstemp_inner(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _mkstemp_inner__D: p::FnDef = p::FnDef {
    name: "_mkstemp_inner",
    qualname: "_mkstemp_inner",
    module: __NAME,
    params: &[
        (S::dir, p::Kind::Normal),
        (S::pre, p::Kind::Normal),
        (S::suf, p::Kind::Normal),
        (S::flags, p::Kind::Normal),
        (S::output_type, p::Kind::Normal),
    ],
};
pub fn _mkstemp_inner__f() -> Val {
    p::cached(&__G, 24, || p::Func::plain(&_mkstemp_inner__D, _mkstemp_inner__v, vec![]))
}
pub fn _dont_follow_symlinks(mut func: Val, mut path: Val, mut args: Val) -> R {
    if p::contains(&__k(50), &func)? {
        p::call(&func, {
            let mut a39_ = Args::default();
            a39_.push(path.clone());
            a39_.extend(&args)?;
            a39_ = a39_.with(S::follow_symlinks, Val::Bool(false));
            a39_
        })?;
    } else {
        if (p::eq_str(&__k(29), "nt")?
            || !p::truthy(&p::call_method(&__k(30), S::islink, Args::from([path.clone()]))?)?)
        {
            p::call(&func, {
                let mut a40_ = Args::default();
                a40_.push(path.clone());
                a40_.extend(&args)?;
                a40_
            })?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _dont_follow_symlinks__v(a: &mut [Val]) -> R {
    _dont_follow_symlinks(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _dont_follow_symlinks__D: p::FnDef = p::FnDef {
    name: "_dont_follow_symlinks",
    qualname: "_dont_follow_symlinks",
    module: __NAME,
    params: &[(S::func, p::Kind::Normal), (S::path, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn _dont_follow_symlinks__f() -> Val {
    p::cached(&__G, 25, || p::Func::plain(&_dont_follow_symlinks__D, _dont_follow_symlinks__v, vec![]))
}
pub fn _resetflags(mut path: Val) -> R {
    let mut chflags = Val::Unbound;
    let r42_: R<()> = 'try41_: {
        chflags = __k(51);
        #[allow(unreachable_code)]
        Ok(())
    };
    match r42_ {
        Ok(()) => {
            _dont_follow_symlinks(chflags.clone(), path.clone(), Val::tuple(vec![Val::Int(0i64)]))?;
        }
        Err(e43_) => {
            if e43_.is(T::AttributeError) {
            } else {
                return Err(e43_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _resetflags__v(a: &mut [Val]) -> R {
    _resetflags(std::mem::take(&mut a[0]))
}
static _resetflags__D: p::FnDef =
    p::FnDef { name: "_resetflags", qualname: "_resetflags", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _resetflags__f() -> Val {
    p::cached(&__G, 26, || p::Func::plain(&_resetflags__D, _resetflags__v, vec![]))
}
pub fn _resetperms(mut path: Val) -> R {
    _resetflags(path.clone())?;
    _dont_follow_symlinks(__k(52), path.clone(), Val::tuple(vec![Val::Int(448i64)]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _resetperms__v(a: &mut [Val]) -> R {
    _resetperms(std::mem::take(&mut a[0]))
}
static _resetperms__D: p::FnDef =
    p::FnDef { name: "_resetperms", qualname: "_resetperms", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _resetperms__f() -> Val {
    p::cached(&__G, 27, || p::Func::plain(&_resetperms__D, _resetperms__v, vec![]))
}
pub fn _resetperms_fd(mut dir_fd: Val, mut path: Val) -> R {
    if dir_fd.is_none() {
        _resetperms(path.clone())?;
        return Ok(Val::None);
    }
    _resetflags(path.clone())?;
    p::os::chmod(Args::from([dir_fd.clone(), Val::Int(448i64)]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _resetperms_fd__v(a: &mut [Val]) -> R {
    _resetperms_fd(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _resetperms_fd__D: p::FnDef = p::FnDef {
    name: "_resetperms_fd",
    qualname: "_resetperms_fd",
    module: __NAME,
    params: &[(S::dir_fd, p::Kind::Normal), (S::path, p::Kind::Normal)],
};
pub fn _resetperms_fd__f() -> Val {
    p::cached(&__G, 28, || p::Func::plain(&_resetperms_fd__D, _resetperms_fd__v, vec![]))
}
pub fn _resetperms_at(mut name: Val, mut dir_fd: Val, mut path: Val) -> R {
    let mut fd = Val::Unbound;
    let mut stat = Val::Unbound;
    if dir_fd.is_none() {
        _resetperms(path.clone())?;
        return Ok(Val::None);
    }
    _resetflags(path.clone())?;
    if p::contains(&__k(50), &__k(52))? {
        p::os::chmod(
            Args::from([name.clone(), Val::Int(448i64)])
                .with(S::dir_fd, dir_fd.clone())
                .with(S::follow_symlinks, Val::Bool(false)),
        )?;
    } else {
        if !__g(10)?.is_none() {
            let r49_: R<()> = 'try48_: {
                fd = p::t!('try48_, p::os::open(Args::from([name.clone(), p::t!('try48_, __g(10))]).with(S::dir_fd, dir_fd.clone())));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r49_ {
                Ok(()) => {
                    let f52_ = 'fin51_: {
                        p::f!('fin51_, p::os::chmod(Args::from([fd.clone(), Val::Int(448i64)])));
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    p::os::close(Args::from([fd.clone()]))?;
                    match f52_ {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            return Err(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                    return Ok(Val::None);
                }
                Err(e50_) => {
                    if e50_.is(T::OSError) {
                    } else {
                        return Err(e50_);
                    }
                }
            }
        }
        stat = p::os::lstat(Args::from([name.clone()]).with(S::dir_fd, dir_fd.clone()))?;
        if !p::truthy(&p::os::stat_::S_ISLNK(Args::from([p::attr(&stat, S::st_mode)?]))?)? {
            p::os::chmod(Args::from([name.clone(), Val::Int(448i64)]).with(S::dir_fd, dir_fd.clone()))?;
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _resetperms_at__v(a: &mut [Val]) -> R {
    _resetperms_at(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _resetperms_at__D: p::FnDef = p::FnDef {
    name: "_resetperms_at",
    qualname: "_resetperms_at",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal), (S::dir_fd, p::Kind::Normal), (S::path, p::Kind::Normal)],
};
pub fn _resetperms_at__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_resetperms_at__D, _resetperms_at__v, vec![]))
}
pub fn gettempprefix() -> R {
    return Ok(p::os::fsdecode(Args::from([__g(5)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn gettempprefix__v(a: &mut [Val]) -> R {
    gettempprefix()
}
static gettempprefix__D: p::FnDef =
    p::FnDef { name: "gettempprefix", qualname: "gettempprefix", module: __NAME, params: &[] };
pub fn gettempprefix__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&gettempprefix__D, gettempprefix__v, vec![]))
}
pub fn gettempprefixb() -> R {
    return Ok(p::os::fsencode(Args::from([__g(5)?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn gettempprefixb__v(a: &mut [Val]) -> R {
    gettempprefixb()
}
static gettempprefixb__D: p::FnDef =
    p::FnDef { name: "gettempprefixb", qualname: "gettempprefixb", module: __NAME, params: &[] };
pub fn gettempprefixb__f() -> Val {
    p::cached(&__G, 31, || p::Func::plain(&gettempprefixb__D, gettempprefixb__v, vec![]))
}
pub fn _gettempdir() -> R {
    if __g(11)?.is_none() {
        p::call_method(&__g(6)?, S::acquire, Args::default())?;
        let f54_ = 'fin53_: {
            if p::f!('fin53_, __g(11)).is_none() {
                __set(11, p::f!('fin53_, _get_default_tempdir()));
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&__g(6)?, S::release, Args::default())?;
        match f54_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    return Ok(__g(11)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _gettempdir__v(a: &mut [Val]) -> R {
    _gettempdir()
}
static _gettempdir__D: p::FnDef =
    p::FnDef { name: "_gettempdir", qualname: "_gettempdir", module: __NAME, params: &[] };
pub fn _gettempdir__f() -> Val {
    p::cached(&__G, 32, || p::Func::plain(&_gettempdir__D, _gettempdir__v, vec![]))
}
pub fn gettempdir() -> R {
    return Ok(p::os::fsdecode(Args::from([_gettempdir()?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn gettempdir__v(a: &mut [Val]) -> R {
    gettempdir()
}
static gettempdir__D: p::FnDef = p::FnDef { name: "gettempdir", qualname: "gettempdir", module: __NAME, params: &[] };
pub fn gettempdir__f() -> Val {
    p::cached(&__G, 33, || p::Func::plain(&gettempdir__D, gettempdir__v, vec![]))
}
pub fn gettempdirb() -> R {
    return Ok(p::os::fsencode(Args::from([_gettempdir()?]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn gettempdirb__v(a: &mut [Val]) -> R {
    gettempdirb()
}
static gettempdirb__D: p::FnDef =
    p::FnDef { name: "gettempdirb", qualname: "gettempdirb", module: __NAME, params: &[] };
pub fn gettempdirb__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&gettempdirb__D, gettempdirb__v, vec![]))
}
pub fn mkstemp(mut suffix: Val, mut prefix: Val, mut dir: Val, mut text: Val) -> R {
    let mut output_type = Val::Unbound;
    let mut flags = Val::Unbound;
    let t55_ = _sanitize_params(prefix.clone(), suffix.clone(), dir.clone())?;
    let [t56_, t57_, t58_, t59_] = p::unpack::<4>(&t55_)?;
    prefix = t56_;
    suffix = t57_;
    dir = t58_;
    output_type = t59_;
    if p::truthy(&text)? {
        flags = __g(2)?;
    } else {
        flags = __g(3)?;
    }
    return Ok(_mkstemp_inner(dir.clone(), prefix.clone(), suffix.clone(), flags.clone(), output_type.clone())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn mkstemp__v(a: &mut [Val]) -> R {
    mkstemp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]), std::mem::take(&mut a[3]))
}
static mkstemp__D: p::FnDef = p::FnDef {
    name: "mkstemp",
    qualname: "mkstemp",
    module: __NAME,
    params: &[
        (S::suffix, p::Kind::Normal),
        (S::prefix, p::Kind::Normal),
        (S::dir, p::Kind::Normal),
        (S::text, p::Kind::Normal),
    ],
};
pub fn mkstemp__f() -> Val {
    p::cached(&__G, 35, || {
        p::Func::plain(&mkstemp__D, mkstemp__v, vec![Val::None, Val::None, Val::None, Val::Bool(false)])
    })
}
pub fn mkdtemp(mut suffix: Val, mut prefix: Val, mut dir: Val) -> R {
    let mut output_type = Val::Unbound;
    let mut names = Val::Unbound;
    let mut seq = Val::Unbound;
    let mut name = Val::Unbound;
    let mut file = Val::Unbound;
    let t60_ = _sanitize_params(prefix.clone(), suffix.clone(), dir.clone())?;
    let [t61_, t62_, t63_, t64_] = p::unpack::<4>(&t60_)?;
    prefix = t61_;
    suffix = t62_;
    dir = t63_;
    output_type = t64_;
    names = _get_candidate_names()?;
    if p::same(&output_type, &__k(24)) {
        names = p::call(&__k(45), Args::from([__k(46), names.clone()]))?;
    }
    let mut it65_ = p::range_iter(&[__g(4)?])?;
    'l67_: while let Some(t66_) = it65_.next()? {
        seq = t66_;
        name = p::builtins::next(&names)?;
        file =
            p::call_method(&__k(30), S::join, Args::from([dir.clone(), p::add(&p::add(&prefix, &name)?, &suffix)?]))?;
        p::os::sys::audit(Args::from([__k(59), file.clone()]))?;
        let r69_: R<()> = 'try68_: {
            p::t!('try68_, p::os::mkdir(Args::from([file.clone(), Val::Int(448i64)])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r69_ {
            Ok(()) => {}
            Err(e70_) => {
                if e70_.is(T::FileExistsError) {
                    continue 'l67_;
                } else if e70_.is(T::PermissionError) {
                    if (p::eq_str(&__k(29), "nt")?
                        && p::truthy(&p::call_method(&__k(30), S::isdir, Args::from([dir.clone()]))?)?
                        && p::truthy(&p::os::access(Args::from([dir.clone(), __k(42)]))?)?)
                    {
                        continue 'l67_;
                    } else {
                        return Err(e70_.clone());
                    }
                } else {
                    return Err(e70_);
                }
            }
        }
        return Ok(p::call_method(&__k(30), S::abspath, Args::from([file.clone()]))?);
    }
    {
        let e = p::raised(p::construct(T::FileExistsError, Args::from([__k(48), __k(60)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn mkdtemp__v(a: &mut [Val]) -> R {
    mkdtemp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static mkdtemp__D: p::FnDef = p::FnDef {
    name: "mkdtemp",
    qualname: "mkdtemp",
    module: __NAME,
    params: &[(S::suffix, p::Kind::Normal), (S::prefix, p::Kind::Normal), (S::dir, p::Kind::Normal)],
};
pub fn mkdtemp__f() -> Val {
    p::cached(&__G, 36, || p::Func::plain(&mkdtemp__D, mkdtemp__v, vec![Val::None, Val::None, Val::None]))
}
pub fn mktemp(mut suffix: Val, mut prefix: Val, mut dir: Val) -> R {
    let mut names = Val::Unbound;
    let mut seq = Val::Unbound;
    let mut name = Val::Unbound;
    let mut file = Val::Unbound;
    if dir.is_none() {
        dir = gettempdir()?;
    }
    names = _get_candidate_names()?;
    let mut it71_ = p::range_iter(&[__g(4)?])?;
    'l73_: while let Some(t72_) = it71_.next()? {
        seq = t72_;
        name = p::builtins::next(&names)?;
        file =
            p::call_method(&__k(30), S::join, Args::from([dir.clone(), p::add(&p::add(&prefix, &name)?, &suffix)?]))?;
        if !p::truthy(&_exists(file.clone())?)? {
            return Ok(file.clone());
        }
    }
    {
        let e = p::raised(p::construct(T::FileExistsError, Args::from([__k(48), __k(61)]))?);
        return Err(e);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn mktemp__v(a: &mut [Val]) -> R {
    mktemp(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static mktemp__D: p::FnDef = p::FnDef {
    name: "mktemp",
    qualname: "mktemp",
    module: __NAME,
    params: &[(S::suffix, p::Kind::Normal), (S::prefix, p::Kind::Normal), (S::dir, p::Kind::Normal)],
};
pub fn mktemp__f() -> Val {
    p::cached(&__G, 38, || {
        p::Func::plain(&mktemp__D, mktemp__v, vec![Val::str(""), __g(37).unwrap_or_default(), Val::None])
    })
}
pub fn _TemporaryFileCloser___init___74(
    mut self_: Val,
    mut file: Val,
    mut name: Val,
    mut delete: Val,
    mut delete_on_close: Val,
) -> R {
    let t75_ = file.clone();
    p::set_attr(&self_, S::file, t75_)?;
    let t76_ = name.clone();
    p::set_attr(&self_, S::name, t76_)?;
    let t77_ = delete.clone();
    p::set_attr(&self_, S::delete, t77_)?;
    let t78_ = delete_on_close.clone();
    p::set_attr(&self_, S::delete_on_close, t78_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileCloser___init___74__v(a: &mut [Val]) -> R {
    _TemporaryFileCloser___init___74(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _TemporaryFileCloser___init___74__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_TemporaryFileCloser.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::delete, p::Kind::Normal),
        (S::delete_on_close, p::Kind::Normal),
    ],
};
pub fn _TemporaryFileCloser_cleanup_79(mut self_: Val, mut windows: Val, mut unlink: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::cleanup_called)?)? {
        let t80_ = Val::Bool(true);
        p::set_attr(&self_, S::cleanup_called, t80_)?;
        let f82_ = 'fin81_: {
            if !p::f!('fin81_, p::truthy(&p::f!('fin81_, p::attr(&self_, S::close_called)))) {
                let t83_ = Val::Bool(true);
                p::f!('fin81_, p::set_attr(&self_, S::close_called, t83_));
                p::f!('fin81_, p::call_method(&p::f!('fin81_, p::attr(&self_, S::file)), S::close, Args::default()));
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        if (p::truthy(&p::attr(&self_, S::delete)?)?
            && !(p::truthy(&windows)? && p::truthy(&p::attr(&self_, S::delete_on_close)?)?))
        {
            let r85_: R<()> = 'try84_: {
                p::t!('try84_, p::call(&unlink, Args::from([p::t!('try84_, p::attr(&self_, S::name))])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r85_ {
                Ok(()) => {}
                Err(e86_) => {
                    if e86_.is(T::FileNotFoundError) {
                    } else {
                        return Err(e86_);
                    }
                }
            }
        }
        match f82_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileCloser_cleanup_79__v(a: &mut [Val]) -> R {
    _TemporaryFileCloser_cleanup_79(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _TemporaryFileCloser_cleanup_79__D: p::FnDef = p::FnDef {
    name: "cleanup",
    qualname: "_TemporaryFileCloser.cleanup",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::windows, p::Kind::Normal), (S::unlink, p::Kind::Normal)],
};
pub fn _TemporaryFileCloser_close_87(mut self_: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::close_called)?)? {
        let t88_ = Val::Bool(true);
        p::set_attr(&self_, S::close_called, t88_)?;
        let f90_ = 'fin89_: {
            p::f!('fin89_, p::call_method(&p::f!('fin89_, p::attr(&self_, S::file)), S::close, Args::default()));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        if (p::truthy(&p::attr(&self_, S::delete)?)? && p::truthy(&p::attr(&self_, S::delete_on_close)?)?) {
            p::call_method(&self_, S::cleanup, Args::default())?;
        }
        match f90_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileCloser_close_87__v(a: &mut [Val]) -> R {
    _TemporaryFileCloser_close_87(std::mem::take(&mut a[0]))
}
static _TemporaryFileCloser_close_87__D: p::FnDef = p::FnDef {
    name: "close",
    qualname: "_TemporaryFileCloser.close",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _TemporaryFileCloser___del___91(mut self_: Val) -> R {
    p::call_method(&self_, S::cleanup, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileCloser___del___91__v(a: &mut [Val]) -> R {
    _TemporaryFileCloser___del___91(std::mem::take(&mut a[0]))
}
static _TemporaryFileCloser___del___91__D: p::FnDef = p::FnDef {
    name: "__del__",
    qualname: "_TemporaryFileCloser.__del__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _TemporaryFileWrapper___init___92(
    mut self_: Val,
    mut file: Val,
    mut name: Val,
    mut delete: Val,
    mut delete_on_close: Val,
) -> R {
    let t93_ = file.clone();
    p::set_attr(&self_, S::file, t93_)?;
    let t94_ = name.clone();
    p::set_attr(&self_, S::name, t94_)?;
    let t95_ = p::call(&__g(12)?, Args::from([file.clone(), name.clone(), delete.clone(), delete_on_close.clone()]))?;
    p::set_attr(&self_, S::_closer, t95_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileWrapper___init___92__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper___init___92(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static _TemporaryFileWrapper___init___92__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "_TemporaryFileWrapper.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::file, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::delete, p::Kind::Normal),
        (S::delete_on_close, p::Kind::Normal),
    ],
};
static _TemporaryFileWrapper___getattr___func_wrapper_97__D: p::FnDef = p::FnDef {
    name: "func_wrapper",
    qualname: "_TemporaryFileWrapper.__getattr__.<locals>.func_wrapper",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn _TemporaryFileWrapper___getattr___96(mut self_: Val, mut name: Val) -> R {
    let mut file = Val::Unbound;
    let mut a = Val::Unbound;
    let mut func = Val::Unbound;
    let mut func_wrapper = Val::Unbound;
    file = p::getitem(&p::attr(&self_, S::__dict__)?, &__k(63))?;
    a = p::builtins::getattr(Args::from([file.clone(), name.clone()]))?;
    if p::has_attr(&a, S::__call__)? {
        func = a.clone();
        func_wrapper = p::call1(&p::functools::wraps(Args::from([func.clone()]))?, {
            let func = func.clone();
            p::Func::closure(
                &_TemporaryFileWrapper___getattr___func_wrapper_97__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut func = func.clone();
                    let mut args = std::mem::take(&mut a__[0]);
                    let mut kwargs = std::mem::take(&mut a__[1]);
                    return Ok(p::call(&func, {
                        let mut a98_ = Args::default();
                        a98_.extend(&args)?;
                        a98_.extend_kw(&kwargs)?;
                        a98_
                    })?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        })?;
        let t99_ = p::attr(&self_, S::_closer)?;
        p::set_attr(&func_wrapper, S::_closer, t99_)?;
        a = func_wrapper.clone();
    }
    if !p::is_a(&a, T::Int) {
        p::call(&__k(64), Args::from([self_.clone(), name.clone(), a.clone()]))?;
    }
    return Ok(a.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileWrapper___getattr___96__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper___getattr___96(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _TemporaryFileWrapper___getattr___96__D: p::FnDef = p::FnDef {
    name: "__getattr__",
    qualname: "_TemporaryFileWrapper.__getattr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::name, p::Kind::Normal)],
};
pub fn _TemporaryFileWrapper___enter___100(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::file)?, S::__enter__, Args::default())?;
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileWrapper___enter___100__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper___enter___100(std::mem::take(&mut a[0]))
}
static _TemporaryFileWrapper___enter___100__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "_TemporaryFileWrapper.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _TemporaryFileWrapper___exit___101(mut self_: Val, mut exc: Val, mut value: Val, mut tb: Val) -> R {
    let mut result = Val::Unbound;
    result =
        p::call_method(&p::attr(&self_, S::file)?, S::__exit__, Args::from([exc.clone(), value.clone(), tb.clone()]))?;
    p::call_method(&p::attr(&self_, S::_closer)?, S::cleanup, Args::default())?;
    return Ok(result.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileWrapper___exit___101__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper___exit___101(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static _TemporaryFileWrapper___exit___101__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "_TemporaryFileWrapper.__exit__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::exc, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::tb, p::Kind::Normal),
    ],
};
pub fn _TemporaryFileWrapper_close_102(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::_closer)?, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _TemporaryFileWrapper_close_102__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper_close_102(std::mem::take(&mut a[0]))
}
static _TemporaryFileWrapper_close_102__D: p::FnDef = p::FnDef {
    name: "close",
    qualname: "_TemporaryFileWrapper.close",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn _TemporaryFileWrapper___iter___103(mut self_: Val) -> R {
    Ok(p::generator(async move |y__: p::Yield| -> R {
        let mut line = Val::Unbound;
        let mut it104_ = p::iter(&p::attr(&self_, S::file)?)?;
        'l106_: while let Some(t105_) = it104_.next()? {
            line = t105_;
            y__.give(line.clone()).await?;
        }
        #[allow(unreachable_code)]
        Ok(Val::None)
    }))
}
fn _TemporaryFileWrapper___iter___103__v(a: &mut [Val]) -> R {
    _TemporaryFileWrapper___iter___103(std::mem::take(&mut a[0]))
}
static _TemporaryFileWrapper___iter___103__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "_TemporaryFileWrapper.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
static NamedTemporaryFile_opener_112__D: p::FnDef = p::FnDef {
    name: "opener",
    qualname: "NamedTemporaryFile.<locals>.opener",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest)],
};
pub fn NamedTemporaryFile(
    mut mode: Val,
    mut buffering: Val,
    mut encoding: Val,
    mut newline: Val,
    mut suffix: Val,
    mut prefix: Val,
    mut dir: Val,
    mut delete: Val,
    mut errors: Val,
    mut delete_on_close: Val,
) -> R {
    let suffix = p::Cell::new(suffix);
    let prefix = p::Cell::new(prefix);
    let dir = p::Cell::new(dir);
    let mut output_type = Val::Unbound;
    let flags = p::Cell::empty();
    let name = p::Cell::empty();
    let mut opener = Val::Unbound;
    let mut file = Val::Unbound;
    let mut raw = Val::Unbound;
    let t107_ = _sanitize_params(prefix.get("prefix")?, suffix.get("suffix")?, dir.get("dir")?)?;
    let [t108_, t109_, t110_, t111_] = p::unpack::<4>(&t107_)?;
    prefix.set(t108_);
    suffix.set(t109_);
    dir.set(t110_);
    output_type = t111_;
    flags.set(__g(3)?);
    if (p::eq_str(&__k(29), "nt")? && p::truthy(&delete)? && p::truthy(&delete_on_close)?) {
        flags.set(p::inplace(p::Op::Or, &flags.get("flags")?, &__k(65))?);
    }
    if !p::contains(&mode, &__k(66))? {
        encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
    }
    name.set(Val::None);
    opener = {
        let dir = dir.clone();
        let flags = flags.clone();
        let name = name.clone();
        let output_type = output_type.clone();
        let prefix = prefix.clone();
        let suffix = suffix.clone();
        p::Func::closure(
            &NamedTemporaryFile_opener_112__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut dir = dir.clone();
                let mut flags = flags.clone();
                let mut name = name.clone();
                let mut output_type = output_type.clone();
                let mut prefix = prefix.clone();
                let mut suffix = suffix.clone();
                let mut args = std::mem::take(&mut a__[0]);
                let mut fd = Val::Unbound;
                let t113_ = _mkstemp_inner(
                    dir.get("dir")?,
                    prefix.get("prefix")?,
                    suffix.get("suffix")?,
                    flags.get("flags")?,
                    output_type.clone(),
                )?;
                let [t114_, t115_] = p::unpack::<2>(&t113_)?;
                fd = t114_;
                name.set(t115_);
                return Ok(fd.clone());
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    let r117_: R<()> = 'try116_: {
        file = p::t!('try116_, p::io::open(Args::from([p::t!('try116_, dir.get("dir")), mode.clone()]).with(S::buffering, buffering.clone()).with(S::newline, newline.clone()).with(S::encoding, encoding.clone()).with(S::errors, errors.clone()).with(S::opener, opener.clone())));
        let r120_: R<()> = 'try119_: {
            raw = p::t!('try119_, p::attr_or(&file, S::buffer, file.clone()));
            raw = p::t!('try119_, p::attr_or(&raw, S::raw, raw.clone()));
            let t122_ = p::t!('try119_, name.get("name"));
            p::t!('try119_, p::set_attr(&raw, S::name, t122_));
            return Ok(
                p::t!('try119_, p::call(&p::t!('try119_, __g(13)), Args::from([file.clone(), p::t!('try119_, name.get("name")), delete.clone(), delete_on_close.clone()]))),
            );
            #[allow(unreachable_code)]
            Ok(())
        };
        match r120_ {
            Ok(()) => {}
            Err(e121_) => {
                p::t!('try116_, p::call_method(&file, S::close, Args::default()));
                break 'try116_ Err(e121_.clone());
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r117_ {
        Ok(()) => {}
        Err(e118_) => {
            if (!name.get("name")?.is_none()
                && !(p::eq_str(&__k(29), "nt")? && p::truthy(&delete)? && p::truthy(&delete_on_close)?))
            {
                p::os::unlink(Args::from([name.get("name")?]))?;
            }
            return Err(e118_.clone());
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn NamedTemporaryFile__v(a: &mut [Val]) -> R {
    NamedTemporaryFile(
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
static NamedTemporaryFile__D: p::FnDef = p::FnDef {
    name: "NamedTemporaryFile",
    qualname: "NamedTemporaryFile",
    module: __NAME,
    params: &[
        (S::mode, p::Kind::Normal),
        (S::buffering, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::newline, p::Kind::Normal),
        (S::suffix, p::Kind::Normal),
        (S::prefix, p::Kind::Normal),
        (S::dir, p::Kind::Normal),
        (S::delete, p::Kind::Normal),
        (S::errors, p::Kind::KeywordOnly),
        (S::delete_on_close, p::Kind::KeywordOnly),
    ],
};
pub fn NamedTemporaryFile__f() -> Val {
    p::cached(&__G, 39, || {
        p::Func::plain(
            &NamedTemporaryFile__D,
            NamedTemporaryFile__v,
            vec![
                Val::str("w+b"),
                Val::Int((-1i64)),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::None,
                Val::Bool(true),
                Val::None,
                Val::Bool(true),
            ],
        )
    })
}
static TemporaryFile_opener_129__D: p::FnDef = p::FnDef {
    name: "opener",
    qualname: "TemporaryFile.<locals>.opener",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest)],
};
static TemporaryFile_opener_134__D: p::FnDef = p::FnDef {
    name: "opener",
    qualname: "TemporaryFile.<locals>.opener",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest)],
};
pub fn TemporaryFile_123(
    mut mode: Val,
    mut buffering: Val,
    mut encoding: Val,
    mut newline: Val,
    mut suffix: Val,
    mut prefix: Val,
    mut dir: Val,
    mut errors: Val,
) -> R {
    let suffix = p::Cell::new(suffix);
    let prefix = p::Cell::new(prefix);
    let dir = p::Cell::new(dir);
    let mut output_type = Val::Unbound;
    let mut flags = Val::Unbound;
    let fd = p::Cell::empty();
    let mut opener = Val::Unbound;
    let mut file = Val::Unbound;
    let mut raw = Val::Unbound;
    if !p::contains(&mode, &__k(66))? {
        encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
    }
    let t124_ = _sanitize_params(prefix.get("prefix")?, suffix.get("suffix")?, dir.get("dir")?)?;
    let [t125_, t126_, t127_, t128_] = p::unpack::<4>(&t124_)?;
    prefix.set(t125_);
    suffix.set(t126_);
    dir.set(t127_);
    output_type = t128_;
    flags = __g(3)?;
    if p::truthy(&__g(15)?)? {
        fd.set(Val::None);
        opener = {
            let dir = dir.clone();
            let fd = fd.clone();
            let flags = flags.clone();
            p::Func::closure(
                &TemporaryFile_opener_129__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut dir = dir.clone();
                    let mut fd = fd.clone();
                    let mut flags = flags.clone();
                    let mut args = std::mem::take(&mut a__[0]);
                    let mut flags2 = Val::Unbound;
                    flags2 = p::bitand(&p::bitor(&flags, &__k(68))?, &p::invert(&__k(15))?)?;
                    fd.set(p::os::open(Args::from([dir.get("dir")?, flags2.clone(), Val::Int(384i64)]))?);
                    return Ok(fd.get("fd")?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
        let r131_: R<()> = 'try130_: {
            file = p::t!('try130_, p::io::open(Args::from([p::t!('try130_, dir.get("dir")), mode.clone()]).with(S::buffering, buffering.clone()).with(S::newline, newline.clone()).with(S::encoding, encoding.clone()).with(S::errors, errors.clone()).with(S::opener, opener.clone())));
            raw = p::t!('try130_, p::attr_or(&file, S::buffer, file.clone()));
            raw = p::t!('try130_, p::attr_or(&raw, S::raw, raw.clone()));
            let t133_ = p::t!('try130_, fd.get("fd"));
            p::t!('try130_, p::set_attr(&raw, S::name, t133_));
            return Ok(file.clone());
            #[allow(unreachable_code)]
            Ok(())
        };
        match r131_ {
            Ok(()) => {}
            Err(e132_) => {
                if e132_.is(T::IsADirectoryError) {
                    __set(15, Val::Bool(false));
                } else if e132_.is(T::OSError) {
                } else {
                    return Err(e132_);
                }
            }
        }
    }
    fd.set(Val::None);
    opener = {
        let dir = dir.clone();
        let fd = fd.clone();
        let flags = flags.clone();
        let output_type = output_type.clone();
        let prefix = prefix.clone();
        let suffix = suffix.clone();
        p::Func::closure(
            &TemporaryFile_opener_134__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut dir = dir.clone();
                let mut fd = fd.clone();
                let mut flags = flags.clone();
                let mut output_type = output_type.clone();
                let mut prefix = prefix.clone();
                let mut suffix = suffix.clone();
                let mut args = std::mem::take(&mut a__[0]);
                let mut name = Val::Unbound;
                let mut e = Val::Unbound;
                let t135_ = _mkstemp_inner(
                    dir.get("dir")?,
                    prefix.get("prefix")?,
                    suffix.get("suffix")?,
                    flags.clone(),
                    output_type.clone(),
                )?;
                let [t136_, t137_] = p::unpack::<2>(&t135_)?;
                fd.set(t136_);
                name = t137_;
                let r139_: R<()> = 'try138_: {
                    p::t!('try138_, p::os::unlink(Args::from([name.clone()])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r139_ {
                    Ok(()) => {}
                    Err(e140_) => {
                        e = e140_.val();
                        p::os::close(Args::from([fd.get("fd")?]))?;
                        return Err(e140_.clone());
                    }
                }
                return Ok(fd.get("fd")?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    file = p::io::open(
        Args::from([dir.get("dir")?, mode.clone()])
            .with(S::buffering, buffering.clone())
            .with(S::newline, newline.clone())
            .with(S::encoding, encoding.clone())
            .with(S::errors, errors.clone())
            .with(S::opener, opener.clone()),
    )?;
    raw = p::attr_or(&file, S::buffer, file.clone())?;
    raw = p::attr_or(&raw, S::raw, raw.clone())?;
    let t141_ = fd.get("fd")?;
    p::set_attr(&raw, S::name, t141_)?;
    return Ok(file.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryFile_123__v(a: &mut [Val]) -> R {
    TemporaryFile_123(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
    )
}
static TemporaryFile_123__D: p::FnDef = p::FnDef {
    name: "TemporaryFile",
    qualname: "TemporaryFile",
    module: __NAME,
    params: &[
        (S::mode, p::Kind::Normal),
        (S::buffering, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::newline, p::Kind::Normal),
        (S::suffix, p::Kind::Normal),
        (S::prefix, p::Kind::Normal),
        (S::dir, p::Kind::Normal),
        (S::errors, p::Kind::KeywordOnly),
    ],
};
pub fn SpooledTemporaryFile___init___142(
    mut self_: Val,
    mut max_size: Val,
    mut mode: Val,
    mut buffering: Val,
    mut encoding: Val,
    mut newline: Val,
    mut suffix: Val,
    mut prefix: Val,
    mut dir: Val,
    mut errors: Val,
) -> R {
    if p::contains(&mode, &__k(66))? {
        let t143_ = p::io::BytesIO(Args::default())?;
        p::set_attr(&self_, S::_file, t143_)?;
    } else {
        encoding = p::io::text_encoding(Args::from([encoding.clone()]))?;
        let t144_ = p::call(
            &__k(71),
            Args::from([p::io::BytesIO(Args::default())?])
                .with(S::encoding, encoding.clone())
                .with(S::errors, errors.clone())
                .with(S::newline, newline.clone()),
        )?;
        p::set_attr(&self_, S::_file, t144_)?;
    }
    let t145_ = max_size.clone();
    p::set_attr(&self_, S::_max_size, t145_)?;
    let t146_ = Val::Bool(false);
    p::set_attr(&self_, S::_rolled, t146_)?;
    let t147_ = {
        let mut d148_ = p::Dict::with_capacity(8);
        d148_.insert(__k(72), mode.clone())?;
        d148_.insert(__k(73), buffering.clone())?;
        d148_.insert(__k(74), suffix.clone())?;
        d148_.insert(__k(75), prefix.clone())?;
        d148_.insert(__k(76), encoding.clone())?;
        d148_.insert(__k(77), newline.clone())?;
        d148_.insert(__k(78), dir.clone())?;
        d148_.insert(__k(79), errors.clone())?;
        Val::dict(d148_)
    };
    p::set_attr(&self_, S::_TemporaryFileArgs, t147_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile___init___142__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile___init___142(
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
static SpooledTemporaryFile___init___142__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "SpooledTemporaryFile.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::max_size, p::Kind::Normal),
        (S::mode, p::Kind::Normal),
        (S::buffering, p::Kind::Normal),
        (S::encoding, p::Kind::Normal),
        (S::newline, p::Kind::Normal),
        (S::suffix, p::Kind::Normal),
        (S::prefix, p::Kind::Normal),
        (S::dir, p::Kind::Normal),
        (S::errors, p::Kind::KeywordOnly),
    ],
};
pub fn SpooledTemporaryFile__check_149(mut self_: Val, mut file: Val) -> R {
    let mut max_size = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_rolled)?)? {
        return Ok(Val::None);
    }
    max_size = p::attr(&self_, S::_max_size)?;
    if (p::truthy(&max_size)? && p::gt(&p::call_method(&file, S::tell, Args::default())?, &max_size)?) {
        p::call_method(&self_, S::rollover, Args::default())?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile__check_149__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile__check_149(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile__check_149__D: p::FnDef = p::FnDef {
    name: "_check",
    qualname: "SpooledTemporaryFile._check",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::file, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_rollover_150(mut self_: Val) -> R {
    let mut file = Val::Unbound;
    let mut newfile = Val::Unbound;
    let mut pos = Val::Unbound;
    if p::truthy(&p::attr(&self_, S::_rolled)?)? {
        return Ok(Val::None);
    }
    file = p::attr(&self_, S::_file)?;
    let t151_ = p::call(&__g(14)?, {
        let mut a152_ = Args::default();
        a152_.extend_kw(&p::attr(&self_, S::_TemporaryFileArgs)?)?;
        a152_
    })?;
    newfile = t151_.clone();
    p::set_attr(&self_, S::_file, t151_)?;
    p::del_attr(&self_, S::_TemporaryFileArgs)?;
    pos = p::call_method(&file, S::tell, Args::default())?;
    if p::has_attr(&newfile, S::buffer)? {
        p::call_method(
            &p::attr(&newfile, S::buffer)?,
            S::write,
            Args::from([p::call_method(
                &p::call_method(&file, S::detach, Args::default())?,
                S::getvalue,
                Args::default(),
            )?]),
        )?;
    } else {
        p::call_method(&newfile, S::write, Args::from([p::call_method(&file, S::getvalue, Args::default())?]))?;
    }
    p::call_method(&newfile, S::seek, Args::from([pos.clone(), Val::Int(0i64)]))?;
    let t153_ = Val::Bool(true);
    p::set_attr(&self_, S::_rolled, t153_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_rollover_150__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_rollover_150(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_rollover_150__D: p::FnDef = p::FnDef {
    name: "rollover",
    qualname: "SpooledTemporaryFile.rollover",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile___enter___154(mut self_: Val) -> R {
    if p::truthy(&p::attr(&p::attr(&self_, S::_file)?, S::closed)?)? {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(81)]))?);
            return Err(e);
        }
    }
    return Ok(self_.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile___enter___154__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile___enter___154(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile___enter___154__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "SpooledTemporaryFile.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile___exit___155(mut self_: Val, mut exc: Val, mut value: Val, mut tb: Val) -> R {
    p::call_method(&p::attr(&self_, S::_file)?, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile___exit___155__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile___exit___155(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static SpooledTemporaryFile___exit___155__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "SpooledTemporaryFile.__exit__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::exc, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::tb, p::Kind::Normal),
    ],
};
pub fn SpooledTemporaryFile___iter___156(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::__iter__, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile___iter___156__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile___iter___156(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile___iter___156__D: p::FnDef = p::FnDef {
    name: "__iter__",
    qualname: "SpooledTemporaryFile.__iter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile___del___157(mut self_: Val) -> R {
    if !p::truthy(&p::attr(&self_, S::closed)?)? {
        p::weak::warnings::warn(
            Args::from([
                p::call_method(&__k(82), S::format, Args::from([self_.clone()]))?,
                p::no_name("ResourceWarning")?,
            ])
            .with(S::stacklevel, Val::Int(2i64))
            .with(S::source, self_.clone()),
        )?;
        p::call_method(&self_, S::close, Args::default())?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile___del___157__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile___del___157(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile___del___157__D: p::FnDef = p::FnDef {
    name: "__del__",
    qualname: "SpooledTemporaryFile.__del__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_close_158(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::_file)?, S::close, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_close_158__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_close_158(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_close_158__D: p::FnDef = p::FnDef {
    name: "close",
    qualname: "SpooledTemporaryFile.close",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_closed_159(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::_file)?, S::closed)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_closed_159__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_closed_159(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_closed_159__D: p::FnDef = p::FnDef {
    name: "closed",
    qualname: "SpooledTemporaryFile.closed",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_encoding_160(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::_file)?, S::encoding)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_encoding_160__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_encoding_160(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_encoding_160__D: p::FnDef = p::FnDef {
    name: "encoding",
    qualname: "SpooledTemporaryFile.encoding",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_errors_161(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::_file)?, S::errors)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_errors_161__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_errors_161(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_errors_161__D: p::FnDef = p::FnDef {
    name: "errors",
    qualname: "SpooledTemporaryFile.errors",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_fileno_162(mut self_: Val) -> R {
    p::call_method(&self_, S::rollover, Args::default())?;
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::fileno, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_fileno_162__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_fileno_162(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_fileno_162__D: p::FnDef = p::FnDef {
    name: "fileno",
    qualname: "SpooledTemporaryFile.fileno",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_flush_163(mut self_: Val) -> R {
    p::call_method(&p::attr(&self_, S::_file)?, S::flush, Args::default())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_flush_163__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_flush_163(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_flush_163__D: p::FnDef = p::FnDef {
    name: "flush",
    qualname: "SpooledTemporaryFile.flush",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_isatty_164(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::isatty, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_isatty_164__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_isatty_164(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_isatty_164__D: p::FnDef = p::FnDef {
    name: "isatty",
    qualname: "SpooledTemporaryFile.isatty",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_mode_165(mut self_: Val) -> R {
    let r167_: R<()> = 'try166_: {
        return Ok(p::t!('try166_, p::attr(&p::t!('try166_, p::attr(&self_, S::_file)), S::mode)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r167_ {
        Ok(()) => {}
        Err(e168_) => {
            if e168_.is(T::AttributeError) {
                return Ok(p::getitem(&p::attr(&self_, S::_TemporaryFileArgs)?, &__k(72))?);
            } else {
                return Err(e168_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_mode_165__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_mode_165(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_mode_165__D: p::FnDef = p::FnDef {
    name: "mode",
    qualname: "SpooledTemporaryFile.mode",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_name_169(mut self_: Val) -> R {
    let r171_: R<()> = 'try170_: {
        return Ok(p::t!('try170_, p::attr(&p::t!('try170_, p::attr(&self_, S::_file)), S::name)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r171_ {
        Ok(()) => {}
        Err(e172_) => {
            if e172_.is(T::AttributeError) {
                return Ok(Val::None);
            } else {
                return Err(e172_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_name_169__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_name_169(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_name_169__D: p::FnDef = p::FnDef {
    name: "name",
    qualname: "SpooledTemporaryFile.name",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_newlines_173(mut self_: Val) -> R {
    return Ok(p::attr(&p::attr(&self_, S::_file)?, S::newlines)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_newlines_173__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_newlines_173(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_newlines_173__D: p::FnDef = p::FnDef {
    name: "newlines",
    qualname: "SpooledTemporaryFile.newlines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_readable_174(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::readable, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_readable_174__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_readable_174(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_readable_174__D: p::FnDef = p::FnDef {
    name: "readable",
    qualname: "SpooledTemporaryFile.readable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_read_175(mut self_: Val, mut args: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::read, {
        let mut a176_ = Args::default();
        a176_.extend(&args)?;
        a176_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_read_175__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_read_175(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_read_175__D: p::FnDef = p::FnDef {
    name: "read",
    qualname: "SpooledTemporaryFile.read",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn SpooledTemporaryFile_read1_177(mut self_: Val, mut args: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::read1, {
        let mut a178_ = Args::default();
        a178_.extend(&args)?;
        a178_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_read1_177__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_read1_177(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_read1_177__D: p::FnDef = p::FnDef {
    name: "read1",
    qualname: "SpooledTemporaryFile.read1",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn SpooledTemporaryFile_readinto_179(mut self_: Val, mut b: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::readinto, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_readinto_179__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_readinto_179(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_readinto_179__D: p::FnDef = p::FnDef {
    name: "readinto",
    qualname: "SpooledTemporaryFile.readinto",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_readinto1_180(mut self_: Val, mut b: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::readinto1, Args::from([b.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_readinto1_180__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_readinto1_180(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_readinto1_180__D: p::FnDef = p::FnDef {
    name: "readinto1",
    qualname: "SpooledTemporaryFile.readinto1",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::b, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_readline_181(mut self_: Val, mut args: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::readline, {
        let mut a182_ = Args::default();
        a182_.extend(&args)?;
        a182_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_readline_181__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_readline_181(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_readline_181__D: p::FnDef = p::FnDef {
    name: "readline",
    qualname: "SpooledTemporaryFile.readline",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn SpooledTemporaryFile_readlines_183(mut self_: Val, mut args: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::readlines, {
        let mut a184_ = Args::default();
        a184_.extend(&args)?;
        a184_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_readlines_183__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_readlines_183(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_readlines_183__D: p::FnDef = p::FnDef {
    name: "readlines",
    qualname: "SpooledTemporaryFile.readlines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn SpooledTemporaryFile_seekable_185(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::seekable, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_seekable_185__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_seekable_185(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_seekable_185__D: p::FnDef = p::FnDef {
    name: "seekable",
    qualname: "SpooledTemporaryFile.seekable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_seek_186(mut self_: Val, mut args: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::seek, {
        let mut a187_ = Args::default();
        a187_.extend(&args)?;
        a187_
    })?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_seek_186__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_seek_186(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_seek_186__D: p::FnDef = p::FnDef {
    name: "seek",
    qualname: "SpooledTemporaryFile.seek",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::args, p::Kind::Rest)],
};
pub fn SpooledTemporaryFile_tell_188(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::tell, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_tell_188__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_tell_188(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_tell_188__D: p::FnDef = p::FnDef {
    name: "tell",
    qualname: "SpooledTemporaryFile.tell",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_truncate_189(mut self_: Val, mut size: Val) -> R {
    if size.is_none() {
        return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::truncate, Args::default())?);
    } else {
        if p::gt(&size, &p::attr(&self_, S::_max_size)?)? {
            p::call_method(&self_, S::rollover, Args::default())?;
        }
        return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::truncate, Args::from([size.clone()]))?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_truncate_189__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_truncate_189(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_truncate_189__D: p::FnDef = p::FnDef {
    name: "truncate",
    qualname: "SpooledTemporaryFile.truncate",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::size, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_writable_190(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::writable, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_writable_190__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_writable_190(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_writable_190__D: p::FnDef = p::FnDef {
    name: "writable",
    qualname: "SpooledTemporaryFile.writable",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_write_191(mut self_: Val, mut s: Val) -> R {
    let mut file = Val::Unbound;
    let mut rv = Val::Unbound;
    file = p::attr(&self_, S::_file)?;
    rv = p::call_method(&file, S::write, Args::from([s.clone()]))?;
    p::call_method(&self_, S::_check, Args::from([file.clone()]))?;
    return Ok(rv.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_write_191__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_write_191(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_write_191__D: p::FnDef = p::FnDef {
    name: "write",
    qualname: "SpooledTemporaryFile.write",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::s, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_writelines_192(mut self_: Val, mut iterable: Val) -> R {
    let mut it = Val::Unbound;
    let mut line = Val::Unbound;
    if (p::eq(&p::attr(&self_, S::_max_size)?, 0i64)? || p::truthy(&p::attr(&self_, S::_rolled)?)?) {
        return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::writelines, Args::from([iterable.clone()]))?);
    }
    it = p::call(&__k(83), Args::from([iterable.clone()]))?;
    let mut it193_ = p::iter(&it)?;
    'l195_: while let Some(t194_) = it193_.next()? {
        line = t194_;
        p::call_method(&self_, S::write, Args::from([line.clone()]))?;
        if p::truthy(&p::attr(&self_, S::_rolled)?)? {
            return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::writelines, Args::from([it.clone()]))?);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_writelines_192__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_writelines_192(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static SpooledTemporaryFile_writelines_192__D: p::FnDef = p::FnDef {
    name: "writelines",
    qualname: "SpooledTemporaryFile.writelines",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal), (S::iterable, p::Kind::Normal)],
};
pub fn SpooledTemporaryFile_detach_196(mut self_: Val) -> R {
    return Ok(p::call_method(&p::attr(&self_, S::_file)?, S::detach, Args::default())?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn SpooledTemporaryFile_detach_196__v(a: &mut [Val]) -> R {
    SpooledTemporaryFile_detach_196(std::mem::take(&mut a[0]))
}
static SpooledTemporaryFile_detach_196__D: p::FnDef = p::FnDef {
    name: "detach",
    qualname: "SpooledTemporaryFile.detach",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TemporaryDirectory___init___197(
    mut self_: Val,
    mut suffix: Val,
    mut prefix: Val,
    mut dir: Val,
    mut ignore_cleanup_errors: Val,
    mut delete: Val,
) -> R {
    let t198_ = mkdtemp(suffix.clone(), prefix.clone(), dir.clone())?;
    p::set_attr(&self_, S::name, t198_)?;
    let t199_ = ignore_cleanup_errors.clone();
    p::set_attr(&self_, S::_ignore_cleanup_errors, t199_)?;
    let t200_ = delete.clone();
    p::set_attr(&self_, S::_delete, t200_)?;
    let t201_ = p::weak::finalize(
        Args::from([self_.clone(), p::attr(&self_, S::_cleanup)?, p::attr(&self_, S::name)?])
            .with(S::warn_message, p::call_method(&__k(84), S::format, Args::from([self_.clone()]))?)
            .with(S::ignore_errors, p::attr(&self_, S::_ignore_cleanup_errors)?)
            .with(S::delete, p::attr(&self_, S::_delete)?),
    )?;
    p::set_attr(&self_, S::_finalizer, t201_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory___init___197__v(a: &mut [Val]) -> R {
    TemporaryDirectory___init___197(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static TemporaryDirectory___init___197__D: p::FnDef = p::FnDef {
    name: "__init__",
    qualname: "TemporaryDirectory.__init__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::suffix, p::Kind::Normal),
        (S::prefix, p::Kind::Normal),
        (S::dir, p::Kind::Normal),
        (S::ignore_cleanup_errors, p::Kind::Normal),
        (S::delete, p::Kind::KeywordOnly),
    ],
};
static TemporaryDirectory__rmtree_onexc_203__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "TemporaryDirectory._rmtree.<locals>.onexc",
    module: __NAME,
    params: &[
        (S::func, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::exc, p::Kind::Normal),
        (S::direntry, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
    ],
};
pub fn TemporaryDirectory__rmtree_202(
    mut cls: Val,
    mut name: Val,
    mut ignore_errors: Val,
    mut repeated: Val,
    mut dir_fd: Val,
    mut fullname: Val,
) -> R {
    let fullname = p::Cell::new(fullname);
    let mut onexc = Val::Unbound;
    if fullname.get("fullname")?.is_none() {
        fullname.set(name.clone());
    }
    onexc = {
        let cls = cls.clone();
        let fullname = fullname.clone();
        let ignore_errors = ignore_errors.clone();
        let name = name.clone();
        let repeated = repeated.clone();
        p::Func::closure(
            &TemporaryDirectory__rmtree_onexc_203__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut cls = cls.clone();
                let mut fullname = fullname.clone();
                let mut ignore_errors = ignore_errors.clone();
                let mut name = name.clone();
                let mut repeated = repeated.clone();
                let mut func = std::mem::take(&mut a__[0]);
                let mut path = std::mem::take(&mut a__[1]);
                let mut exc = std::mem::take(&mut a__[2]);
                let mut direntry = std::mem::take(&mut a__[3]);
                let mut dir_fd = std::mem::take(&mut a__[4]);
                let mut fullpath = Val::Unbound;
                let mut base = Val::Unbound;
                if p::is_a(&exc, T::PermissionError) {
                    if (p::truthy(&repeated)? && p::eq(&path, &name)?) {
                        if p::truthy(&ignore_errors)? {
                            return Ok(Val::None);
                        }
                        return Err(p::exc(T::RuntimeError, "No active exception to reraise"));
                    }
                    fullpath = p::add(
                        &fullname.get("fullname")?,
                        &p::slice(&path, &Val::Int(p::len(&name)?), &Val::None, &Val::None)?,
                    )?;
                    if (dir_fd.is_none() || !p::truthy(&__g(9)?)?) {
                        let t204_ = path.clone();
                        let t205_ = Val::None;
                        base = t204_;
                        dir_fd = t205_;
                    } else {
                        if direntry.is_none() {
                            base = path.clone();
                        } else {
                            base = p::attr(&direntry, S::name)?;
                        }
                    }
                    let r207_: R<()> = 'try206_: {
                        if p::t!('try206_, p::ne(&path, &name)) {
                            p::t!('try206_, _resetperms_fd(dir_fd.clone(), p::t!('try206_, p::call_method(&__k(30), S::dirname, Args::from([fullpath.clone()])))));
                        }
                        p::t!('try206_, _resetperms_at(base.clone(), dir_fd.clone(), fullpath.clone()));
                        let r210_: R<()> = 'try209_: {
                            p::t!('try209_, p::os::unlink(Args::from([base.clone()]).with(S::dir_fd, dir_fd.clone())));
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r210_ {
                            Ok(()) => {}
                            Err(e211_) => {
                                if e211_.is(T::IsADirectoryError) {
                                    p::t!('try206_, p::call_method(&cls, S::_rmtree, Args::from([base.clone()]).with(S::ignore_errors, ignore_errors.clone()).with(S::repeated, p::t!('try206_, p::eq_v(&path, &name))).with(S::dir_fd, dir_fd.clone()).with(S::fullname, fullpath.clone())));
                                } else if e211_.is(T::PermissionError) {
                                    if (!p::t!('try206_, p::truthy(&p::t!('try206_, p::call_method(&__k(30), S::isdir, Args::from([fullpath.clone()])))))
                                        || p::t!('try206_, p::truthy(&p::t!('try206_, p::call_method(&__k(30), S::isjunction, Args::from([fullpath.clone()]))))))
                                    {
                                        if p::t!('try206_, p::truthy(&ignore_errors)) {
                                            return Ok(Val::None);
                                        }
                                        break 'try206_ Err(e211_.clone());
                                    }
                                    p::t!('try206_, p::call_method(&cls, S::_rmtree, Args::from([base.clone()]).with(S::ignore_errors, ignore_errors.clone()).with(S::repeated, p::t!('try206_, p::eq_v(&path, &name))).with(S::dir_fd, dir_fd.clone()).with(S::fullname, fullpath.clone())));
                                } else {
                                    break 'try206_ Err(e211_);
                                }
                            }
                        }
                        #[allow(unreachable_code)]
                        Ok(())
                    };
                    match r207_ {
                        Ok(()) => {}
                        Err(e208_) => {
                            if e208_.is(T::FileNotFoundError) {
                            } else if e208_.is(T::OSError) {
                                if p::truthy(&ignore_errors)? {
                                    return Ok(Val::None);
                                }
                                return Err(e208_.clone());
                            } else {
                                return Err(e208_);
                            }
                        }
                    }
                } else {
                    if p::is_a(&exc, T::FileNotFoundError) {
                    } else {
                        if !p::truthy(&ignore_errors)? {
                            return Err(p::exc(T::RuntimeError, "No active exception to reraise"));
                        }
                    }
                }
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::None],
        )
    };
    crate::shutil::rmtree(name.clone(), Val::Bool(false), Val::None, onexc.clone(), dir_fd.clone(), Val::Bool(true))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory__rmtree_202__v(a: &mut [Val]) -> R {
    TemporaryDirectory__rmtree_202(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static TemporaryDirectory__rmtree_202__D: p::FnDef = p::FnDef {
    name: "_rmtree",
    qualname: "TemporaryDirectory._rmtree",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::ignore_errors, p::Kind::Normal),
        (S::repeated, p::Kind::Normal),
        (S::dir_fd, p::Kind::Normal),
        (S::fullname, p::Kind::Normal),
    ],
};
pub fn TemporaryDirectory__cleanup_212(
    mut cls: Val,
    mut name: Val,
    mut warn_message: Val,
    mut ignore_errors: Val,
    mut delete: Val,
) -> R {
    if p::truthy(&delete)? {
        p::call_method(&cls, S::_rmtree, Args::from([name.clone()]).with(S::ignore_errors, ignore_errors.clone()))?;
        p::weak::warnings::warn(Args::from([warn_message.clone(), p::no_name("ResourceWarning")?]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory__cleanup_212__v(a: &mut [Val]) -> R {
    TemporaryDirectory__cleanup_212(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static TemporaryDirectory__cleanup_212__D: p::FnDef = p::FnDef {
    name: "_cleanup",
    qualname: "TemporaryDirectory._cleanup",
    module: __NAME,
    params: &[
        (S::cls, p::Kind::Normal),
        (S::name, p::Kind::Normal),
        (S::warn_message, p::Kind::Normal),
        (S::ignore_errors, p::Kind::Normal),
        (S::delete, p::Kind::Normal),
    ],
};
pub fn TemporaryDirectory___repr___213(mut self_: Val) -> R {
    return Ok(p::call_method(
        &__k(86),
        S::format,
        Args::from([p::attr(&p::attr(&self_, S::__class__)?, S::__name__)?, p::attr(&self_, S::name)?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory___repr___213__v(a: &mut [Val]) -> R {
    TemporaryDirectory___repr___213(std::mem::take(&mut a[0]))
}
static TemporaryDirectory___repr___213__D: p::FnDef = p::FnDef {
    name: "__repr__",
    qualname: "TemporaryDirectory.__repr__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TemporaryDirectory___enter___214(mut self_: Val) -> R {
    return Ok(p::attr(&self_, S::name)?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory___enter___214__v(a: &mut [Val]) -> R {
    TemporaryDirectory___enter___214(std::mem::take(&mut a[0]))
}
static TemporaryDirectory___enter___214__D: p::FnDef = p::FnDef {
    name: "__enter__",
    qualname: "TemporaryDirectory.__enter__",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};
pub fn TemporaryDirectory___exit___215(mut self_: Val, mut exc: Val, mut value: Val, mut tb: Val) -> R {
    if p::truthy(&p::attr(&self_, S::_delete)?)? {
        p::call_method(&self_, S::cleanup, Args::default())?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory___exit___215__v(a: &mut [Val]) -> R {
    TemporaryDirectory___exit___215(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static TemporaryDirectory___exit___215__D: p::FnDef = p::FnDef {
    name: "__exit__",
    qualname: "TemporaryDirectory.__exit__",
    module: __NAME,
    params: &[
        (S::self_, p::Kind::Normal),
        (S::exc, p::Kind::Normal),
        (S::value, p::Kind::Normal),
        (S::tb, p::Kind::Normal),
    ],
};
pub fn TemporaryDirectory_cleanup_216(mut self_: Val) -> R {
    if (p::truthy(&p::call_method(&p::attr(&self_, S::_finalizer)?, S::detach, Args::default())?)?
        || p::truthy(&p::call_method(&__k(30), S::exists, Args::from([p::attr(&self_, S::name)?]))?)?)
    {
        p::call_method(
            &self_,
            S::_rmtree,
            Args::from([p::attr(&self_, S::name)?]).with(S::ignore_errors, p::attr(&self_, S::_ignore_cleanup_errors)?),
        )?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn TemporaryDirectory_cleanup_216__v(a: &mut [Val]) -> R {
    TemporaryDirectory_cleanup_216(std::mem::take(&mut a[0]))
}
static TemporaryDirectory_cleanup_216__D: p::FnDef = p::FnDef {
    name: "cleanup",
    qualname: "TemporaryDirectory.cleanup",
    module: __NAME,
    params: &[(S::self_, p::Kind::Normal)],
};

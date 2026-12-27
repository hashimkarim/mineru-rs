//! `shutil`

use py as p;
#[allow(unused_imports)]
use py::{Args, R, S, T, Val};

const __NAME: &str = "shutil";
fn __part0() -> R<()> {
    crate::fnmatch::__init()?;
    let r2_: R<()> = 'try1_: {
        __set(0, p::zlib::module());
        __set(0, Val::Unbound);
        __set(1, Val::Bool(true));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r2_ {
        Ok(()) => {}
        Err(e3_) => {
            if e3_.is(T::ImportError) {
                __set(1, Val::Bool(false));
            } else {
                return Err(e3_);
            }
        }
    }
    let r5_: R<()> = 'try4_: {
        __set(2, __k(0));
        __set(2, Val::Unbound);
        __set(3, Val::Bool(true));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r5_ {
        Ok(()) => {}
        Err(e6_) => {
            if e6_.is(T::ImportError) {
                __set(3, Val::Bool(false));
            } else {
                return Err(e6_);
            }
        }
    }
    let r8_: R<()> = 'try7_: {
        __set(4, __k(1));
        __set(4, Val::Unbound);
        __set(5, Val::Bool(true));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r8_ {
        Ok(()) => {}
        Err(e9_) => {
            if e9_.is(T::ImportError) {
                __set(5, Val::Bool(false));
            } else {
                return Err(e9_);
            }
        }
    }
    __set(6, p::eq_v(&__k(2), &__k(3))?);
    let t10_ = Val::None;
    __set(7, t10_.clone());
    __set(8, t10_);
    if p::eq_str(&__k(2), "posix")? {
        __set(7, p::os::module());
    } else {
        if p::truthy(&__g(6)?)? {
            return Err(p::exc(T::ModuleNotFoundError, "No module named 'nt'"));
        }
    }
    if p::eq_str(&__k(4), "win32")? {
        return Err(p::exc(T::ModuleNotFoundError, "No module named '_winapi'"));
    } else {
        __set(9, Val::None);
    }
    __set(10, Val::Int((if p::truthy(&__g(6)?)? { 1048576i64 } else { 65536i64 })));
    __set(
        11,
        (if p::has_attr(&p::os::module(), S::sendfile)? {
            p::call_method(&__k(4), S::startswith, Args::from([__k(5)]))?
        } else {
            Val::Bool(false)
        }),
    );
    __set(12, {
        let t12_ = __g(7)?;
        if p::truthy(&t12_)? { Val::Bool(p::has_attr(&__g(7)?, S::_fcopyfile)?) } else { t12_ }
    });
    __set(13, __k(6));
    __set(
        14,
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
        ]),
    );
    __set(15, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("Error", "Error", __NAME, vec![__k(32)], ns)?;
        made
    });
    __set(16, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("SameFileError", "SameFileError", __NAME, vec![__g(15)?], ns)?;
        made
    });
    __set(17, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("SpecialFileError", "SpecialFileError", __NAME, vec![__k(32)], ns)?;
        made
    });
    __set(18, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("ExecError", "ExecError", __NAME, vec![__k(32)], ns)?;
        made
    });
    __set(19, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("ReadError", "ReadError", __NAME, vec![__k(32)], ns)?;
        made
    });
    __set(20, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("RegistryError", "RegistryError", __NAME, vec![__k(33)], ns)?;
        made
    });
    __set(21, {
        let mut ns = p::Namespace::default();
        let made = p::build_class("_GiveupOnFastCopy", "_GiveupOnFastCopy", __NAME, vec![__k(33)], ns)?;
        made
    });
    __set(31, __g(10)?);
    if p::has_attr(&p::os::module(), S::listxattr)? {
        __set(
            22,
            p::Func::plain(&_copyxattr_82__D, _copyxattr_82__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]),
        );
    } else {
        __set(22, p::Func::plain(&_copyxattr_92__D, _copyxattr_92__v, vec![]));
    }
    __set(44, copy2__f());
    if p::has_attr(&__k(70), S::st_file_attributes)? {
        __set(23, p::Func::plain(&_rmtree_islink_133__D, _rmtree_islink_133__v, vec![]));
    } else {
        __set(23, p::Func::plain(&_rmtree_islink_139__D, _rmtree_islink_139__v, vec![]));
    }
    __set(24, {
        let t187_ = p::le_v(&p::set_of(vec![__k(77), __k(81), __k(75), __k(74)])?, &__k(82))?;
        if p::truthy(&t187_)? {
            if p::contains(&__k(83), &__k(72))? {
                Val::Bool(p::contains(&__k(60), &__k(81))?)
            } else {
                Val::Bool(false)
            }
        } else {
            t187_
        }
    });
    let t212_ = __g(24)?;
    p::set_attr(&rmtree__f(), S::avoids_symlink_attacks, t212_)?;
    __set(50, copy2__f());
    let t255_ = Val::Bool(true);
    p::set_attr(&_make_tarball__f(), S::supports_root_dir, t255_)?;
    let t256_ = Val::Bool(true);
    p::set_attr(&_make_zipfile__f(), S::supports_root_dir, t256_)?;
    __set(25, {
        let mut d257_ = p::Dict::with_capacity(1);
        d257_.insert(__k(112), Val::tuple([_make_tarball__f(), Val::list(vec![__k(113)]), __k(114)]))?;
        Val::dict(d257_)
    });
    if p::truthy(&__g(1)?)? {
        let t258_ = Val::tuple([_make_tarball__f(), Val::list(vec![__k(115)]), __k(116)]);
        p::setitem(&__g(25)?, &__k(117), t258_)?;
        let t259_ = Val::tuple([_make_zipfile__f(), Val::list(vec![]), __k(118)]);
        p::setitem(&__g(25)?, &__k(119), t259_)?;
    }
    if p::truthy(&__g(3)?)? {
        let t260_ = Val::tuple([_make_tarball__f(), Val::list(vec![__k(120)]), __k(121)]);
        p::setitem(&__g(25)?, &__k(122), t260_)?;
    }
    if p::truthy(&__g(5)?)? {
        let t261_ = Val::tuple([_make_tarball__f(), Val::list(vec![__k(123)]), __k(124)]);
        p::setitem(&__g(25)?, &__k(125), t261_)?;
    }
    __set(26, {
        let mut d313_ = p::Dict::with_capacity(2);
        d313_.insert(
            __k(112),
            Val::tuple([Val::list(vec![__k(102)]), _unpack_tarfile__f(), Val::list(vec![]), __k(114)]),
        )?;
        d313_.insert(
            __k(119),
            Val::tuple([Val::list(vec![__k(107)]), _unpack_zipfile__f(), Val::list(vec![]), __k(118)]),
        )?;
        Val::dict(d313_)
    });
    if p::truthy(&__g(1)?)? {
        let t314_ =
            Val::tuple([Val::list(vec![__k(145), __k(146)]), _unpack_tarfile__f(), Val::list(vec![]), __k(116)]);
        p::setitem(&__g(26)?, &__k(117), t314_)?;
    }
    if p::truthy(&__g(3)?)? {
        let t315_ =
            Val::tuple([Val::list(vec![__k(147), __k(148)]), _unpack_tarfile__f(), Val::list(vec![]), __k(121)]);
        p::setitem(&__g(26)?, &__k(122), t315_)?;
    }
    if p::truthy(&__g(5)?)? {
        let t316_ =
            Val::tuple([Val::list(vec![__k(149), __k(150)]), _unpack_tarfile__f(), Val::list(vec![]), __k(124)]);
        p::setitem(&__g(26)?, &__k(125), t316_)?;
    }
    if p::has_attr(&p::os::module(), S::statvfs)? {
        p::call_method(&__g(14)?, S::append, Args::from([__k(155)]))?;
        __set(27, p::collections::namedtuple(Args::from([__k(156), __k(157)]))?);
        let t331_ = __k(158);
        p::set_attr(&p::attr(&__g(27)?, S::total)?, S::__doc__, t331_)?;
        let t332_ = __k(159);
        p::set_attr(&p::attr(&__g(27)?, S::used)?, S::__doc__, t332_)?;
        let t333_ = __k(160);
        p::set_attr(&p::attr(&__g(27)?, S::free)?, S::__doc__, t333_)?;
        __set(28, p::Func::plain(&disk_usage_334__D, disk_usage_334__v, vec![]));
    } else {
        if p::truthy(&__g(6)?)? {
            p::call_method(&__g(14)?, S::append, Args::from([__k(155)]))?;
            __set(27, p::collections::namedtuple(Args::from([__k(156), __k(157)]))?);
            __set(28, p::Func::plain(&disk_usage_335__D, disk_usage_335__v, vec![]));
        }
    }
    #[allow(unreachable_code)]
    Ok(())
}
fn __part1() -> R<()> {
    __set(75, p::bitor(&__k(172), &__k(171))?);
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
pub fn g__zlib() -> R {
    __g(0)
}
pub fn g___ZLIB_SUPPORTED() -> R {
    __g(1)
}
pub fn g__bz2() -> R {
    __g(2)
}
pub fn g___BZ2_SUPPORTED() -> R {
    __g(3)
}
pub fn g__lzma() -> R {
    __g(4)
}
pub fn g___LZMA_SUPPORTED() -> R {
    __g(5)
}
pub fn g___WINDOWS() -> R {
    __g(6)
}
pub fn g__posix() -> R {
    __g(7)
}
pub fn g__nt() -> R {
    __g(8)
}
pub fn g___winapi() -> R {
    __g(9)
}
pub fn g__COPY_BUFSIZE() -> R {
    __g(10)
}
pub fn g___USE_CP_SENDFILE() -> R {
    __g(11)
}
pub fn g___HAS_FCOPYFILE() -> R {
    __g(12)
}
pub fn g___WIN_DEFAULT_PATHEXT() -> R {
    __g(13)
}
pub fn g____all__() -> R {
    __g(14)
}
pub fn g__Error() -> R {
    __g(15)
}
pub fn g__SameFileError() -> R {
    __g(16)
}
pub fn g__SpecialFileError() -> R {
    __g(17)
}
pub fn g__ExecError() -> R {
    __g(18)
}
pub fn g__ReadError() -> R {
    __g(19)
}
pub fn g__RegistryError() -> R {
    __g(20)
}
pub fn g___GiveupOnFastCopy() -> R {
    __g(21)
}
pub fn g___copyxattr() -> R {
    __g(22)
}
pub fn g___rmtree_islink() -> R {
    __g(23)
}
pub fn g___use_fd_functions() -> R {
    __g(24)
}
pub fn g___ARCHIVE_FORMATS() -> R {
    __g(25)
}
pub fn g___UNPACK_FORMATS() -> R {
    __g(26)
}
pub fn g___ntuple_diskusage() -> R {
    __g(27)
}
pub fn g__disk_usage() -> R {
    __g(28)
}
fn __find(name: p::Sym) -> Option<Val> {
    __init().ok()?;
    Some(match &*name.name() {
        "os" => p::os::module(),
        "sys" => p::os::sys::module(),
        "stat" => p::os::stat_::module(),
        "fnmatch" => crate::fnmatch::module(),
        "collections" => p::collections::module(),
        "errno" => p::os::errno::module(),
        "warnings" => p::weak::warnings::module(),
        "_fastcopy_fcopyfile" => _fastcopy_fcopyfile__f(),
        "_fastcopy_sendfile" => _fastcopy_sendfile__f(),
        "_copyfileobj_readinto" => _copyfileobj_readinto__f(),
        "copyfileobj" => copyfileobj__f(),
        "_samefile" => _samefile__f(),
        "_stat" => _stat__f(),
        "_islink" => _islink__f(),
        "copyfile" => copyfile__f(),
        "copymode" => copymode__f(),
        "copystat" => copystat__f(),
        "copy" => copy__f(),
        "copy2" => copy2__f(),
        "ignore_patterns" => ignore_patterns__f(),
        "_copytree" => _copytree__f(),
        "copytree" => copytree__f(),
        "_rmtree_unsafe" => _rmtree_unsafe__f(),
        "_rmtree_safe_fd" => _rmtree_safe_fd__f(),
        "rmtree" => rmtree__f(),
        "_basename" => _basename__f(),
        "move" => r#move__f(),
        "_destinsrc" => _destinsrc__f(),
        "_is_immutable" => _is_immutable__f(),
        "_get_gid" => _get_gid__f(),
        "_get_uid" => _get_uid__f(),
        "_make_tarball" => _make_tarball__f(),
        "_make_zipfile" => _make_zipfile__f(),
        "get_archive_formats" => get_archive_formats__f(),
        "register_archive_format" => register_archive_format__f(),
        "unregister_archive_format" => unregister_archive_format__f(),
        "make_archive" => make_archive__f(),
        "get_unpack_formats" => get_unpack_formats__f(),
        "_check_unpack_options" => _check_unpack_options__f(),
        "register_unpack_format" => register_unpack_format__f(),
        "unregister_unpack_format" => unregister_unpack_format__f(),
        "_ensure_directory" => _ensure_directory__f(),
        "_unpack_zipfile" => _unpack_zipfile__f(),
        "_unpack_tarfile" => _unpack_tarfile__f(),
        "_find_unpack_format" => _find_unpack_format__f(),
        "unpack_archive" => unpack_archive__f(),
        "chown" => chown__f(),
        "get_terminal_size" => get_terminal_size__f(),
        "_access_check" => _access_check__f(),
        "_win_path_needs_curdir" => _win_path_needs_curdir__f(),
        "which" => which__f(),
        n => return p::slot_named(&__G, n, __SLOTS),
    })
}
pub fn module() -> Val {
    thread_local! { static M: Val = p::new_module(__NAME, __find); }
    M.with(Val::clone)
}
thread_local! { static __G: p::Globals = p::Globals::new(77); static __K: p::Globals = p::Globals::new(179); }
static __CONSTS: &[fn() -> Val] = &[
    || p::stub("bz2"),
    || p::stub("lzma"),
    || p::native_attr(&p::os::module(), S::name),
    || Val::str("nt"),
    || p::native_attr(&p::os::sys::module(), S::platform),
    || Val::str("linux"),
    || Val::str(".COM;.EXE;.BAT;.CMD;.VBS;.JS;.WS;.MSC"),
    || Val::str("copyfileobj"),
    || Val::str("copyfile"),
    || Val::str("copymode"),
    || Val::str("copystat"),
    || Val::str("copy"),
    || Val::str("copy2"),
    || Val::str("copytree"),
    || Val::str("move"),
    || Val::str("rmtree"),
    || Val::str("Error"),
    || Val::str("SpecialFileError"),
    || Val::str("ExecError"),
    || Val::str("make_archive"),
    || Val::str("get_archive_formats"),
    || Val::str("register_archive_format"),
    || Val::str("unregister_archive_format"),
    || Val::str("get_unpack_formats"),
    || Val::str("register_unpack_format"),
    || Val::str("unregister_unpack_format"),
    || Val::str("unpack_archive"),
    || Val::str("ignore_patterns"),
    || Val::str("chown"),
    || Val::str("which"),
    || Val::str("get_terminal_size"),
    || Val::str("SameFileError"),
    || p::tval(T::OSError),
    || p::tval(T::Exception),
    || p::native_attr(&p::os::errno::module(), S::EINVAL),
    || p::native_attr(&p::os::errno::module(), S::ENOTSUP),
    || p::native_attr(&p::os::sys::module(), S::maxsize),
    || p::native_attr(&p::os::module(), S::sendfile),
    || p::native_attr(&p::os::errno::module(), S::ENOTSOCK),
    || p::native_attr(&p::os::errno::module(), S::ENOSPC),
    || p::native_attr(&p::os::module(), S::SEEK_CUR),
    || p::native_attr(&p::os::module(), S::DirEntry),
    || p::native_attr(&p::os::module(), S::path),
    || Val::str("shutil.copyfile"),
    || Val::str("{!r} and {!r} are the same file"),
    || Val::str("`%s` is a named pipe"),
    || p::builtins::function(S::open).unwrap_or_default(),
    || Val::str("rb"),
    || Val::str("wb"),
    || Val::str("shutil.copymode"),
    || p::native_attr(&p::os::module(), S::lstat),
    || p::native_attr(&p::os::module(), S::chmod),
    || p::native_attr(&p::os::module(), S::lchmod),
    || p::native_attr(&p::os::module(), S::listxattr),
    || p::native_attr(&p::os::errno::module(), S::ENODATA),
    || p::native_attr(&p::os::module(), S::getxattr),
    || p::native_attr(&p::os::module(), S::setxattr),
    || p::native_attr(&p::os::errno::module(), S::EPERM),
    || p::native_attr(&p::os::errno::module(), S::EACCES),
    || Val::str("shutil.copystat"),
    || p::native_attr(&p::os::module(), S::supports_follow_symlinks),
    || Val::str("stat"),
    || Val::str("utime"),
    || Val::str("chmod"),
    || Val::str("chflags"),
    || Val::tuple([Val::str("EOPNOTSUPP"), Val::str("ENOTSUP")]),
    || p::builtins::function(S::hasattr).unwrap_or_default(),
    || Val::tuple([]),
    || p::native_attr(&p::os::stat_::module(), S::IO_REPARSE_TAG_MOUNT_POINT),
    || Val::str("shutil.copytree"),
    || p::native_attr(&p::os::module(), S::stat_result),
    || p::native_attr(&p::os::stat_::module(), S::FILE_ATTRIBUTE_REPARSE_POINT),
    || p::native_attr(&p::os::module(), S::scandir),
    || p::native_attr(&p::os::module(), S::_walk_symlinks_as_files),
    || p::native_attr(&p::os::module(), S::rmdir),
    || p::native_attr(&p::os::module(), S::unlink),
    || p::native_attr(&p::os::module(), S::close),
    || p::native_attr(&p::os::module(), S::open),
    || p::native_attr(&p::os::module(), S::O_RDONLY),
    || p::native_attr(&p::os::module(), S::O_NONBLOCK),
    || Val::str("Cannot call rmtree on a symbolic link"),
    || p::native_attr(&p::os::module(), S::stat),
    || p::native_attr(&p::os::module(), S::supports_dir_fd),
    || p::native_attr(&p::os::module(), S::supports_fd),
    || Val::str("shutil.rmtree"),
    || Val::tuple([Val::None, Val::None, Val::None]),
    || Val::str("dir_fd unavailable on this platform"),
    || Val::str(""),
    || Val::str("shutil.move"),
    || Val::str("Destination path '%s' already exists"),
    || Val::str("Cannot move a directory '%s' into itself '%s'."),
    || p::native_attr(&p::os::module(), S::W_OK),
    || Val::str("Cannot move the non-empty directory '%s': Lacking write permission to '%s'."),
    || p::native_attr(&p::os::stat_::module(), S::UF_IMMUTABLE),
    || p::native_attr(&p::os::stat_::module(), S::SF_IMMUTABLE),
    || p::stub("grp.getgrnam"),
    || p::stub("pwd.getpwnam"),
    || Val::str("gz"),
    || Val::str("bz2"),
    || Val::str("xz"),
    || Val::str("bad value for 'compress', or compression format not supported : {0}"),
    || Val::str("."),
    || Val::str(".tar"),
    || Val::str("creating %s"),
    || Val::str("Creating tar archive"),
    || p::stub("tarfile.open"),
    || Val::str("w|%s"),
    || Val::str(".zip"),
    || Val::str("creating '%s' and adding '%s' to it"),
    || Val::str("w"),
    || p::native_attr(&p::os::module(), S::curdir),
    || Val::str("adding '%s'"),
    || Val::str("tar"),
    || Val::tuple([Val::str("compress"), Val::None]),
    || Val::str("uncompressed tar file"),
    || Val::tuple([Val::str("compress"), Val::str("gzip")]),
    || Val::str("gzip'ed tar-file"),
    || Val::str("gztar"),
    || Val::str("ZIP file"),
    || Val::str("zip"),
    || Val::tuple([Val::str("compress"), Val::str("bzip2")]),
    || Val::str("bzip2'ed tar-file"),
    || Val::str("bztar"),
    || Val::tuple([Val::str("compress"), Val::str("xz")]),
    || Val::str("xz'ed tar-file"),
    || Val::str("xztar"),
    || Val::str("The %s object is not callable"),
    || Val::str("extra_args needs to be a sequence"),
    || Val::str("extra_args elements are : (arg_name, value)"),
    || Val::str("shutil.make_archive"),
    || Val::str("unknown archive format '%s'"),
    || Val::str("dry_run"),
    || Val::str("logger"),
    || Val::str("owner"),
    || Val::str("group"),
    || p::native_attr(&p::os::errno::module(), S::ENOTDIR),
    || Val::str("Not a directory"),
    || Val::str("root_dir"),
    || Val::str("changing into '%s'"),
    || Val::str("changing back to '%s'"),
    || Val::str("%s is already registered for \"%s\""),
    || Val::str("The registered function must be a callable"),
    || Val::str("%s is not a zip file"),
    || p::stub("tarfile.TarError"),
    || Val::str("%s is not a compressed or uncompressed tar file"),
    || Val::str(".tar.gz"),
    || Val::str(".tgz"),
    || Val::str(".tar.bz2"),
    || Val::str(".tbz2"),
    || Val::str(".tar.xz"),
    || Val::str(".txz"),
    || Val::str("shutil.unpack_archive"),
    || Val::str("filter"),
    || Val::str("Unknown unpack format '{0}'"),
    || Val::str("Unknown archive format '{0}'"),
    || Val::str("disk_usage"),
    || Val::str("usage"),
    || Val::str("total used free"),
    || Val::str("Total space in bytes"),
    || Val::str("Used space in bytes"),
    || Val::str("Free space in bytes"),
    || Val::str("shutil.chown"),
    || Val::str("user and/or group must be set"),
    || Val::str("no such user: {!r}"),
    || Val::str("no such group: {!r}"),
    || p::native_attr(&p::os::module(), S::chown),
    || p::native_attr(&p::os::module(), S::environ),
    || Val::str("COLUMNS"),
    || Val::str("LINES"),
    || p::native_attr(&p::os::sys::module(), S::__stdout__),
    || p::native_attr(&p::os::module(), S::terminal_size),
    || p::native_attr(&p::os::module(), S::X_OK),
    || p::native_attr(&p::os::module(), S::F_OK),
    || Val::str("PATH"),
    || p::native_attr(&p::os::module(), S::confstr),
    || Val::str("CS_PATH"),
    || p::native_attr(&p::os::module(), S::defpath),
    || p::native_attr(&p::os::module(), S::pathsep),
    || Val::str("PATHEXT"),
];
#[inline]
fn __k(i: usize) -> Val {
    p::constant(&__K, i, __CONSTS)
}
static __SLOTS: &[&str] = &[
    "zlib",
    "_ZLIB_SUPPORTED",
    "bz2",
    "_BZ2_SUPPORTED",
    "lzma",
    "_LZMA_SUPPORTED",
    "_WINDOWS",
    "posix",
    "nt",
    "_winapi",
    "COPY_BUFSIZE",
    "_USE_CP_SENDFILE",
    "_HAS_FCOPYFILE",
    "_WIN_DEFAULT_PATHEXT",
    "__all__",
    "Error",
    "SameFileError",
    "SpecialFileError",
    "ExecError",
    "ReadError",
    "RegistryError",
    "_GiveupOnFastCopy",
    "_copyxattr",
    "_rmtree_islink",
    "_use_fd_functions",
    "_ARCHIVE_FORMATS",
    "_UNPACK_FORMATS",
    "_ntuple_diskusage",
    "disk_usage",
    "_fastcopy_fcopyfile",
    "_fastcopy_sendfile",
    "_copyfileobj_readinto.length",
    "_copyfileobj_readinto",
    "copyfileobj",
    "_samefile",
    "_stat",
    "_islink",
    "copyfile",
    "copymode",
    "copystat",
    "copy",
    "copy2",
    "ignore_patterns",
    "_copytree",
    "copytree.copy_function",
    "copytree",
    "_rmtree_unsafe",
    "_rmtree_safe_fd",
    "rmtree",
    "_basename",
    "move.copy_function",
    "move",
    "_destinsrc",
    "_is_immutable",
    "_get_gid",
    "_get_uid",
    "_make_tarball",
    "_make_zipfile",
    "get_archive_formats",
    "register_archive_format",
    "unregister_archive_format",
    "make_archive",
    "get_unpack_formats",
    "_check_unpack_options",
    "register_unpack_format",
    "unregister_unpack_format",
    "_ensure_directory",
    "_unpack_zipfile",
    "_unpack_tarfile",
    "_find_unpack_format",
    "unpack_archive",
    "chown",
    "get_terminal_size",
    "_access_check",
    "_win_path_needs_curdir",
    "which.mode",
    "which",
];
pub fn _fastcopy_fcopyfile(mut fsrc: Val, mut fdst: Val, mut flags: Val) -> R {
    let mut infd = Val::Unbound;
    let mut outfd = Val::Unbound;
    let mut err = Val::Unbound;
    let r14_: R<()> = 'try13_: {
        infd = p::t!('try13_, p::call_method(&fsrc, S::fileno, Args::default()));
        outfd = p::t!('try13_, p::call_method(&fdst, S::fileno, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r14_ {
        Ok(()) => {}
        Err(e15_) => {
            if e15_.is(T::Exception) {
                err = e15_.val();
                {
                    let e = p::raised(p::call(&__g(21)?, Args::from([err.clone()]))?).during(&e15_);
                    return Err(e);
                }
            } else {
                return Err(e15_);
            }
        }
    }
    let r17_: R<()> = 'try16_: {
        p::t!('try16_, p::call_method(&p::t!('try16_, __g(7)), S::_fcopyfile, Args::from([infd.clone(), outfd.clone(), flags.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r17_ {
        Ok(()) => {}
        Err(e18_) => {
            if e18_.is(T::OSError) {
                err = e18_.val();
                let t19_ = p::attr(&fsrc, S::name)?;
                p::set_attr(&err, S::filename, t19_)?;
                let t20_ = p::attr(&fdst, S::name)?;
                p::set_attr(&err, S::filename2, t20_)?;
                if p::contains(&p::set_of(vec![__k(34), __k(35)])?, &p::attr(&err, S::errno)?)? {
                    {
                        let e = p::raised(p::call(&__g(21)?, Args::from([err.clone()]))?).during(&e18_);
                        return Err(e);
                    }
                } else {
                    {
                        let e = p::raised_from(err.clone(), Val::None).during(&e18_);
                        return Err(e);
                    }
                }
            } else {
                return Err(e18_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _fastcopy_fcopyfile__v(a: &mut [Val]) -> R {
    _fastcopy_fcopyfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _fastcopy_fcopyfile__D: p::FnDef = p::FnDef {
    name: "_fastcopy_fcopyfile",
    qualname: "_fastcopy_fcopyfile",
    module: __NAME,
    params: &[(S::fsrc, p::Kind::Normal), (S::fdst, p::Kind::Normal), (S::flags, p::Kind::Normal)],
};
pub fn _fastcopy_fcopyfile__f() -> Val {
    p::cached(&__G, 29, || p::Func::plain(&_fastcopy_fcopyfile__D, _fastcopy_fcopyfile__v, vec![]))
}
pub fn _fastcopy_sendfile(mut fsrc: Val, mut fdst: Val) -> R {
    let mut infd = Val::Unbound;
    let mut outfd = Val::Unbound;
    let mut err = Val::Unbound;
    let mut blocksize = Val::Unbound;
    let mut offset = Val::Unbound;
    let mut sent = Val::Unbound;
    let r22_: R<()> = 'try21_: {
        infd = p::t!('try21_, p::call_method(&fsrc, S::fileno, Args::default()));
        outfd = p::t!('try21_, p::call_method(&fdst, S::fileno, Args::default()));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r22_ {
        Ok(()) => {}
        Err(e23_) => {
            if e23_.is(T::Exception) {
                err = e23_.val();
                {
                    let e = p::raised(p::call(&__g(21)?, Args::from([err.clone()]))?).during(&e23_);
                    return Err(e);
                }
            } else {
                return Err(e23_);
            }
        }
    }
    let r25_: R<()> = 'try24_: {
        blocksize = p::t!('try24_, p::builtins::max2(p::t!('try24_, p::attr(&p::t!('try24_, p::os::fstat(Args::from([infd.clone()]))), S::st_size)), Val::Int(8388608i64)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r25_ {
        Ok(()) => {}
        Err(e26_) => {
            if e26_.is(T::OSError) {
                blocksize = Val::Int(134217728i64);
            } else {
                return Err(e26_);
            }
        }
    }
    if p::lt(&__k(36), 4294967296i64)? {
        blocksize = p::builtins::min2(blocksize.clone(), Val::Int(1073741824i64))?;
    }
    offset = Val::Int(0i64);
    'l27_: loop {
        let r29_: R<()> = 'try28_: {
            sent = p::t!('try28_, p::call(&__k(37), Args::from([outfd.clone(), infd.clone(), offset.clone(), blocksize.clone()])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r29_ {
            Ok(()) => {
                if p::eq(&sent, 0i64)? {
                    break 'l27_;
                }
                p::augment(p::Op::Add, sent.clone(), &mut offset)?;
            }
            Err(e30_) => {
                if e30_.is(T::OSError) {
                    err = e30_.val();
                    let t31_ = p::attr(&fsrc, S::name)?;
                    p::set_attr(&err, S::filename, t31_)?;
                    let t32_ = p::attr(&fdst, S::name)?;
                    p::set_attr(&err, S::filename2, t32_)?;
                    if p::eq(&p::attr(&err, S::errno)?, &__k(38))? {
                        __set(11, Val::Bool(false));
                        {
                            let e = p::raised(p::call(&__g(21)?, Args::from([err.clone()]))?).during(&e30_);
                            return Err(e);
                        }
                    }
                    if p::eq(&p::attr(&err, S::errno)?, &__k(39))? {
                        {
                            let e = p::raised_from(err.clone(), Val::None).during(&e30_);
                            return Err(e);
                        }
                    }
                    if (p::eq(&offset, 0i64)?
                        && p::eq(&p::os::lseek(Args::from([outfd.clone(), Val::Int(0i64), __k(40)]))?, 0i64)?)
                    {
                        {
                            let e = p::raised(p::call(&__g(21)?, Args::from([err.clone()]))?).during(&e30_);
                            return Err(e);
                        }
                    }
                    {
                        let e = p::raised(err.clone()).during(&e30_);
                        return Err(e);
                    }
                } else {
                    return Err(e30_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _fastcopy_sendfile__v(a: &mut [Val]) -> R {
    _fastcopy_sendfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _fastcopy_sendfile__D: p::FnDef = p::FnDef {
    name: "_fastcopy_sendfile",
    qualname: "_fastcopy_sendfile",
    module: __NAME,
    params: &[(S::fsrc, p::Kind::Normal), (S::fdst, p::Kind::Normal)],
};
pub fn _fastcopy_sendfile__f() -> Val {
    p::cached(&__G, 30, || p::Func::plain(&_fastcopy_sendfile__D, _fastcopy_sendfile__v, vec![]))
}
pub fn _copyfileobj_readinto(mut fsrc: Val, mut fdst: Val, mut length: Val) -> R {
    let mut fsrc_readinto = Val::Unbound;
    let mut fdst_write = Val::Unbound;
    let mut mv = Val::Unbound;
    let mut n = Val::Unbound;
    let mut smv = Val::Unbound;
    fsrc_readinto = p::attr(&fsrc, S::readinto)?;
    fdst_write = p::attr(&fdst, S::write)?;
    let cm33_ = p::construct(T::MemoryView, Args::from([p::construct(T::ByteArray, Args::from([length.clone()]))?]))?;
    let t36_ = p::enter(&cm33_)?;
    let f35_ = 'fin34_: {
        mv = t36_;
        'l37_: loop {
            n = p::f!('fin34_, p::call(&fsrc_readinto, Args::from([mv.clone()])));
            if !p::f!('fin34_, p::truthy(&n)) {
                break 'l37_;
            } else {
                if p::f!('fin34_, p::lt(&n, &length)) {
                    let cm38_ = p::f!('fin34_, p::slice(&mv, &Val::None, &n, &Val::None));
                    let t41_ = p::f!('fin34_, p::enter(&cm38_));
                    let f40_ = 'fin39_: {
                        smv = t41_;
                        p::f!('fin39_, p::call(&fdst_write, Args::from([smv.clone()])));
                        #[allow(unreachable_code)]
                        p::Flow::Done
                    };
                    match p::f!('fin34_, p::leave(&cm38_, f40_)) {
                        p::Flow::Done => {}
                        p::Flow::Raise(e) => {
                            break 'fin34_ p::Flow::Raise(e);
                        }
                        #[allow(unreachable_patterns)]
                        _ => {}
                    }
                    break 'l37_;
                } else {
                    p::f!('fin34_, p::call(&fdst_write, Args::from([mv.clone()])));
                }
            }
        }
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm33_, f35_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _copyfileobj_readinto__v(a: &mut [Val]) -> R {
    _copyfileobj_readinto(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _copyfileobj_readinto__D: p::FnDef = p::FnDef {
    name: "_copyfileobj_readinto",
    qualname: "_copyfileobj_readinto",
    module: __NAME,
    params: &[(S::fsrc, p::Kind::Normal), (S::fdst, p::Kind::Normal), (S::length, p::Kind::Normal)],
};
pub fn _copyfileobj_readinto__f() -> Val {
    p::cached(&__G, 32, || {
        p::Func::plain(
            &_copyfileobj_readinto__D,
            _copyfileobj_readinto__v,
            vec![Val::Unbound, Val::Unbound, __g(31).unwrap_or_default()],
        )
    })
}
pub fn copyfileobj(mut fsrc: Val, mut fdst: Val, mut length: Val) -> R {
    let mut fsrc_read = Val::Unbound;
    let mut fdst_write = Val::Unbound;
    let mut buf = Val::Unbound;
    if !p::truthy(&length)? {
        length = __g(10)?;
    }
    fsrc_read = p::attr(&fsrc, S::read)?;
    fdst_write = p::attr(&fdst, S::write)?;
    'l43_: while p::truthy(&{
        let t42_ = p::call(&fsrc_read.clone(), Args::from([length.clone()]))?;
        buf = t42_.clone();
        t42_
    })? {
        p::call(&fdst_write, Args::from([buf.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copyfileobj__v(a: &mut [Val]) -> R {
    copyfileobj(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copyfileobj__D: p::FnDef = p::FnDef {
    name: "copyfileobj",
    qualname: "copyfileobj",
    module: __NAME,
    params: &[(S::fsrc, p::Kind::Normal), (S::fdst, p::Kind::Normal), (S::length, p::Kind::Normal)],
};
pub fn copyfileobj__f() -> Val {
    p::cached(&__G, 33, || {
        p::Func::plain(&copyfileobj__D, copyfileobj__v, vec![Val::Unbound, Val::Unbound, Val::Int(0i64)])
    })
}
pub fn _samefile(mut src: Val, mut dst: Val) -> R {
    if (p::isinstance(&src, &__k(41))? && p::has_attr(&__k(42), S::samestat)?) {
        let r45_: R<()> = 'try44_: {
            return Ok(
                p::t!('try44_, p::call_method(&__k(42), S::samestat, Args::from([p::t!('try44_, p::call_method(&src, S::stat, Args::default())), p::t!('try44_, p::os::stat(Args::from([dst.clone()])))]))),
            );
            #[allow(unreachable_code)]
            Ok(())
        };
        match r45_ {
            Ok(()) => {}
            Err(e46_) => {
                if e46_.is(T::OSError) {
                    return Ok(Val::Bool(false));
                } else {
                    return Err(e46_);
                }
            }
        }
    }
    if p::has_attr(&__k(42), S::samefile)? {
        let r48_: R<()> = 'try47_: {
            return Ok(p::t!('try47_, p::call_method(&__k(42), S::samefile, Args::from([src.clone(), dst.clone()]))));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r48_ {
            Ok(()) => {}
            Err(e49_) => {
                if e49_.is(T::OSError) {
                    return Ok(Val::Bool(false));
                } else {
                    return Err(e49_);
                }
            }
        }
    }
    return Ok(p::eq_v(
        &p::call_method(
            &__k(42),
            S::normcase,
            Args::from([p::call_method(&__k(42), S::abspath, Args::from([src.clone()]))?]),
        )?,
        &p::call_method(
            &__k(42),
            S::normcase,
            Args::from([p::call_method(&__k(42), S::abspath, Args::from([dst.clone()]))?]),
        )?,
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _samefile__v(a: &mut [Val]) -> R {
    _samefile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _samefile__D: p::FnDef = p::FnDef {
    name: "_samefile",
    qualname: "_samefile",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal)],
};
pub fn _samefile__f() -> Val {
    p::cached(&__G, 34, || p::Func::plain(&_samefile__D, _samefile__v, vec![]))
}
pub fn _stat(mut r#fn: Val) -> R {
    return Ok((if p::isinstance(&r#fn, &__k(41))? {
        p::call_method(&r#fn, S::stat, Args::default())?
    } else {
        p::os::stat(Args::from([r#fn.clone()]))?
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _stat__v(a: &mut [Val]) -> R {
    _stat(std::mem::take(&mut a[0]))
}
static _stat__D: p::FnDef =
    p::FnDef { name: "_stat", qualname: "_stat", module: __NAME, params: &[(S::r#fn, p::Kind::Normal)] };
pub fn _stat__f() -> Val {
    p::cached(&__G, 35, || p::Func::plain(&_stat__D, _stat__v, vec![]))
}
pub fn _islink(mut r#fn: Val) -> R {
    return Ok((if p::isinstance(&r#fn, &__k(41))? {
        p::call_method(&r#fn, S::is_symlink, Args::default())?
    } else {
        p::call_method(&__k(42), S::islink, Args::from([r#fn.clone()]))?
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _islink__v(a: &mut [Val]) -> R {
    _islink(std::mem::take(&mut a[0]))
}
static _islink__D: p::FnDef =
    p::FnDef { name: "_islink", qualname: "_islink", module: __NAME, params: &[(S::r#fn, p::Kind::Normal)] };
pub fn _islink__f() -> Val {
    p::cached(&__G, 36, || p::Func::plain(&_islink__D, _islink__v, vec![]))
}
pub fn copyfile(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    let mut file_size = Val::Unbound;
    let mut i = Val::Unbound;
    let mut r#fn = Val::Unbound;
    let mut st = Val::Unbound;
    let mut fsrc = Val::Unbound;
    let mut fdst = Val::Unbound;
    let mut e = Val::Unbound;
    p::os::sys::audit(Args::from([__k(43), src.clone(), dst.clone()]))?;
    if p::truthy(&_samefile(src.clone(), dst.clone())?)? {
        {
            let e = p::raised(p::call(
                &__g(16)?,
                Args::from([p::call_method(&__k(44), S::format, Args::from([src.clone(), dst.clone()]))?]),
            )?);
            return Err(e);
        }
    }
    file_size = Val::Int(0i64);
    let mut it50_ = p::builtins::enumerate(&Val::list(vec![src.clone(), dst.clone()]), &Val::Unbound)?;
    'l52_: while let Some(t51_) = it50_.next()? {
        let [t53_, t54_] = p::unpack::<2>(&t51_)?;
        i = t53_;
        r#fn = t54_;
        let r56_: R<()> = 'try55_: {
            st = p::t!('try55_, _stat(r#fn.clone()));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r56_ {
            Ok(()) => {
                if p::truthy(&p::os::stat_::S_ISFIFO(Args::from([p::attr(&st, S::st_mode)?]))?)? {
                    r#fn = (if p::isinstance(&r#fn, &__k(41))? { p::attr(&r#fn, S::path)? } else { r#fn.clone() });
                    {
                        let e = p::raised(p::call(&__g(17)?, Args::from([p::modulo(&__k(45), &r#fn)?]))?);
                        return Err(e);
                    }
                }
                if (p::truthy(&__g(6)?)? && p::eq(&i, 0i64)?) {
                    file_size = p::attr(&st, S::st_size)?;
                }
            }
            Err(e57_) => {
                if e57_.is(T::OSError) {
                } else {
                    return Err(e57_);
                }
            }
        }
    }
    if (!p::truthy(&follow_symlinks)? && p::truthy(&_islink(src.clone())?)?) {
        p::os::symlink(Args::from([p::os::readlink(Args::from([src.clone()]))?, dst.clone()]))?;
    } else {
        let cm58_ = p::call(&__k(46), Args::from([src.clone(), __k(47)]))?;
        let t61_ = p::enter(&cm58_)?;
        let f60_ = 'fin59_: {
            fsrc = t61_;
            let r63_: R<()> = 'try62_: {
                let cm65_ = p::t!('try62_, p::call(&__k(46), Args::from([dst.clone(), __k(48)])));
                let t68_ = p::t!('try62_, p::enter(&cm65_));
                let f67_ = 'fin66_: {
                    fdst = t68_;
                    if p::f!('fin66_, p::truthy(&p::f!('fin66_, __g(12)))) {
                        let r70_: R<()> = 'try69_: {
                            p::t!('try69_, _fastcopy_fcopyfile(fsrc.clone(), fdst.clone(), p::t!('try69_, p::attr(&p::t!('try69_, __g(7)), S::_COPYFILE_DATA))));
                            break 'fin66_ p::Flow::Return(dst.clone());
                            #[allow(unreachable_code)]
                            Ok(())
                        };
                        match r70_ {
                            Ok(()) => {}
                            Err(e71_) => {
                                if p::f!('fin66_, e71_.matches(&p::f!('fin66_, __g(21)))) {
                                } else {
                                    break 'fin66_ p::Flow::Raise(e71_);
                                }
                            }
                        }
                    } else {
                        if p::f!('fin66_, p::truthy(&p::f!('fin66_, __g(11)))) {
                            let r73_: R<()> = 'try72_: {
                                p::t!('try72_, _fastcopy_sendfile(fsrc.clone(), fdst.clone()));
                                break 'fin66_ p::Flow::Return(dst.clone());
                                #[allow(unreachable_code)]
                                Ok(())
                            };
                            match r73_ {
                                Ok(()) => {}
                                Err(e74_) => {
                                    if p::f!('fin66_, e74_.matches(&p::f!('fin66_, __g(21)))) {
                                    } else {
                                        break 'fin66_ p::Flow::Raise(e74_);
                                    }
                                }
                            }
                        } else {
                            if (p::f!('fin66_, p::truthy(&p::f!('fin66_, __g(6))))
                                && p::f!('fin66_, p::gt(&file_size, 0i64)))
                            {
                                p::f!('fin66_, _copyfileobj_readinto(fsrc.clone(), fdst.clone(), p::f!('fin66_, p::builtins::min2(file_size.clone(), p::f!('fin66_, __g(10))))));
                                break 'fin66_ p::Flow::Return(dst.clone());
                            }
                        }
                    }
                    p::f!('fin66_, copyfileobj(fsrc.clone(), fdst.clone(), Val::Int(0i64)));
                    #[allow(unreachable_code)]
                    p::Flow::Done
                };
                match p::t!('try62_, p::leave(&cm65_, f67_)) {
                    p::Flow::Done => {}
                    p::Flow::Raise(e) => {
                        break 'try62_ Err(e);
                    }
                    p::Flow::Return(v) => {
                        break 'fin59_ p::Flow::Return(v);
                    }
                    #[allow(unreachable_patterns)]
                    _ => {}
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r63_ {
                Ok(()) => {}
                Err(e64_) => {
                    if e64_.is(T::IsADirectoryError) {
                        e = e64_.val();
                        if !p::f!('fin59_, p::truthy(&p::f!('fin59_, p::call_method(&__k(42), S::exists, Args::from([dst.clone()])))))
                        {
                            {
                                let e = p::raised_from(p::f!('fin59_, p::construct(T::FileNotFoundError, Args::from([{ let mut s75_ = String::new(); s75_.push_str("Directory does not exist: "); p::f!('fin59_, p::piece(&mut s75_, &dst, ' ', "")); Val::str(s75_) }]))), e.clone()).during(&e64_);
                                break 'fin59_ p::Flow::Raise(e);
                            }
                        } else {
                            break 'fin59_ p::Flow::Raise(e64_.clone());
                        }
                    } else {
                        break 'fin59_ p::Flow::Raise(e64_);
                    }
                }
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::leave(&cm58_, f60_)? {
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
    }
    return Ok(dst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copyfile__v(a: &mut [Val]) -> R {
    copyfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copyfile__D: p::FnDef = p::FnDef {
    name: "copyfile",
    qualname: "copyfile",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn copyfile__f() -> Val {
    p::cached(&__G, 37, || p::Func::plain(&copyfile__D, copyfile__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn copymode(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    let mut stat_func = Val::Unbound;
    let mut chmod_func = Val::Unbound;
    let mut st = Val::Unbound;
    p::os::sys::audit(Args::from([__k(49), src.clone(), dst.clone()]))?;
    if (!p::truthy(&follow_symlinks)?
        && p::truthy(&_islink(src.clone())?)?
        && p::truthy(&p::call_method(&__k(42), S::islink, Args::from([dst.clone()]))?)?)
    {
        if p::eq_str(&__k(2), "nt")? {
            let t76_ = __k(50);
            let t77_ = __k(51);
            stat_func = t76_;
            chmod_func = t77_;
        } else {
            if p::has_attr(&p::os::module(), S::lchmod)? {
                let t78_ = __k(50);
                let t79_ = __k(52);
                stat_func = t78_;
                chmod_func = t79_;
            } else {
                return Ok(Val::None);
            }
        }
    } else {
        if (p::eq_str(&__k(2), "nt")? && p::truthy(&p::call_method(&__k(42), S::islink, Args::from([dst.clone()]))?)?) {
            dst = p::call_method(&__k(42), S::realpath, Args::from([dst.clone()]).with(S::strict, Val::Bool(true)))?;
        }
        let t80_ = _stat__f();
        let t81_ = __k(51);
        stat_func = t80_;
        chmod_func = t81_;
    }
    st = p::call(&stat_func, Args::from([src.clone()]))?;
    p::call(&chmod_func, Args::from([dst.clone(), p::os::stat_::S_IMODE(Args::from([p::attr(&st, S::st_mode)?]))?]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copymode__v(a: &mut [Val]) -> R {
    copymode(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copymode__D: p::FnDef = p::FnDef {
    name: "copymode",
    qualname: "copymode",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn copymode__f() -> Val {
    p::cached(&__G, 38, || p::Func::plain(&copymode__D, copymode__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn _copyxattr_82(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    let mut names = Val::Unbound;
    let mut e = Val::Unbound;
    let mut name = Val::Unbound;
    let mut value = Val::Unbound;
    let r84_: R<()> = 'try83_: {
        names = p::t!('try83_, p::call(&__k(53), Args::from([src.clone()]).with(S::follow_symlinks, follow_symlinks.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r84_ {
        Ok(()) => {}
        Err(e85_) => {
            if e85_.is(T::OSError) {
                e = e85_.val();
                if !p::contains(&Val::tuple([__k(35), __k(54), __k(34)]), &p::attr(&e, S::errno)?)? {
                    return Err(e85_.clone());
                }
                return Ok(Val::None);
            } else {
                return Err(e85_);
            }
        }
    }
    let mut it86_ = p::iter(&names)?;
    'l88_: while let Some(t87_) = it86_.next()? {
        name = t87_;
        let r90_: R<()> = 'try89_: {
            value = p::t!('try89_, p::call(&__k(55), Args::from([src.clone(), name.clone()]).with(S::follow_symlinks, follow_symlinks.clone())));
            p::t!('try89_, p::call(&__k(56), Args::from([dst.clone(), name.clone(), value.clone()]).with(S::follow_symlinks, follow_symlinks.clone())));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r90_ {
            Ok(()) => {}
            Err(e91_) => {
                if e91_.is(T::OSError) {
                    e = e91_.val();
                    if !p::contains(
                        &Val::tuple([__k(57), __k(35), __k(54), __k(34), __k(58)]),
                        &p::attr(&e, S::errno)?,
                    )? {
                        return Err(e91_.clone());
                    }
                    e = Val::Unbound;
                } else {
                    return Err(e91_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _copyxattr_82__v(a: &mut [Val]) -> R {
    _copyxattr_82(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _copyxattr_82__D: p::FnDef = p::FnDef {
    name: "_copyxattr",
    qualname: "_copyxattr",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn _copyxattr_92(mut args: Val, mut kwargs: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _copyxattr_92__v(a: &mut [Val]) -> R {
    _copyxattr_92(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _copyxattr_92__D: p::FnDef = p::FnDef {
    name: "_copyxattr",
    qualname: "_copyxattr",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn copystat__nop_93(mut args: Val, mut ns: Val, mut follow_symlinks: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copystat__nop_93__v(a: &mut [Val]) -> R {
    copystat__nop_93(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copystat__nop_93__D: p::FnDef = p::FnDef {
    name: "_nop",
    qualname: "copystat.<locals>._nop",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::ns, p::Kind::KeywordOnly), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
static copystat_lookup_96__D: p::FnDef = p::FnDef {
    name: "lookup",
    qualname: "copystat.<locals>.lookup",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal)],
};
static copystat_lookup_97__D: p::FnDef = p::FnDef {
    name: "lookup",
    qualname: "copystat.<locals>.lookup",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal)],
};
pub fn copystat__chmod_98(mut args: Val, mut kwargs: Val) -> R {
    p::os::chmod({
        let mut a99_ = Args::default();
        a99_.extend(&args)?;
        a99_
    })?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copystat__chmod_98__v(a: &mut [Val]) -> R {
    copystat__chmod_98(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static copystat__chmod_98__D: p::FnDef = p::FnDef {
    name: "_chmod",
    qualname: "copystat.<locals>._chmod",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn copystat(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    let mut _nop = Val::Unbound;
    let mut follow = Val::Unbound;
    let mut lookup = Val::Unbound;
    let mut st = Val::Unbound;
    let mut mode = Val::Unbound;
    let mut _chmod = Val::Unbound;
    let mut why = Val::Unbound;
    let mut err = Val::Unbound;
    p::os::sys::audit(Args::from([__k(59), src.clone(), dst.clone()]))?;
    _nop = p::Func::plain(&copystat__nop_93__D, copystat__nop_93__v, vec![Val::Unbound, Val::None, Val::None]);
    follow = {
        let t95_ = follow_symlinks.clone();
        if !p::truthy(&t95_)? {
            Val::Bool(!p::truthy(&{
                let t94_ = _islink(src.clone())?;
                if p::truthy(&t94_)? { p::call_method(&__k(42), S::islink, Args::from([dst.clone()]))? } else { t94_ }
            })?)
        } else {
            t95_
        }
    };
    if p::truthy(&follow)? {
        lookup = {
            let _nop = _nop.clone();
            p::Func::closure(
                &copystat_lookup_96__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut _nop = _nop.clone();
                    let mut name = std::mem::take(&mut a__[0]);
                    return Ok(p::builtins::getattr(Args::from([p::os::module(), name.clone(), _nop.clone()]))?);
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
    } else {
        lookup = {
            let _nop = _nop.clone();
            p::Func::closure(
                &copystat_lookup_97__D,
                move |this__: &Val, a__: &mut [Val]| -> R {
                    let mut _nop = _nop.clone();
                    let mut name = std::mem::take(&mut a__[0]);
                    let mut r#fn = Val::Unbound;
                    r#fn = p::builtins::getattr(Args::from([p::os::module(), name.clone(), _nop.clone()]))?;
                    if p::contains(&__k(60), &r#fn)? {
                        return Ok(r#fn.clone());
                    }
                    return Ok(_nop.clone());
                    #[allow(unreachable_code)]
                    Ok(Val::None)
                },
                vec![],
            )
        };
    }
    if p::isinstance(&src, &__k(41))? {
        st = p::call_method(&src, S::stat, Args::default().with(S::follow_symlinks, follow.clone()))?;
    } else {
        st = p::call(
            &p::call(&lookup, Args::from([__k(61)]))?,
            Args::from([src.clone()]).with(S::follow_symlinks, follow.clone()),
        )?;
    }
    mode = p::os::stat_::S_IMODE(Args::from([p::attr(&st, S::st_mode)?]))?;
    p::call(
        &p::call(&lookup, Args::from([__k(62)]))?,
        Args::from([dst.clone()])
            .with(S::ns, Val::tuple([p::attr(&st, S::st_atime_ns)?, p::attr(&st, S::st_mtime_ns)?]))
            .with(S::follow_symlinks, follow.clone()),
    )?;
    p::call(&__g(22)?, Args::from([src.clone(), dst.clone()]).with(S::follow_symlinks, follow.clone()))?;
    _chmod = p::call(&lookup, Args::from([__k(63)]))?;
    if p::eq_str(&__k(2), "nt")? {
        if p::truthy(&follow)? {
            if p::truthy(&p::call_method(&__k(42), S::islink, Args::from([dst.clone()]))?)? {
                dst =
                    p::call_method(&__k(42), S::realpath, Args::from([dst.clone()]).with(S::strict, Val::Bool(true)))?;
            }
        } else {
            _chmod = p::Func::plain(&copystat__chmod_98__D, copystat__chmod_98__v, vec![]);
        }
    }
    let r101_: R<()> = 'try100_: {
        p::t!('try100_, p::call(&_chmod, Args::from([dst.clone(), mode.clone()]).with(S::follow_symlinks, follow.clone())));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r101_ {
        Ok(()) => {}
        Err(e102_) => {
            if e102_.is(T::NotImplementedError) {
            } else {
                return Err(e102_);
            }
        }
    }
    if p::has_attr(&st, S::st_flags)? {
        let r104_: R<()> = 'try103_: {
            p::t!('try103_, p::call(&p::t!('try103_, p::call(&lookup, Args::from([__k(64)]))), Args::from([dst.clone(), p::t!('try103_, p::attr(&st, S::st_flags))]).with(S::follow_symlinks, follow.clone())));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r104_ {
            Ok(()) => {}
            Err(e105_) => {
                if e105_.is(T::OSError) {
                    why = e105_.val();
                    let mut it106_ = p::iter(&__k(65))?;
                    'e109_: {
                        'l108_: while let Some(t107_) = it106_.next()? {
                            err = t107_;
                            if (p::truthy(&p::call(&__k(66), Args::from([p::os::errno::module(), err.clone()]))?)?
                                && p::eq(
                                    &p::attr(&why, S::errno)?,
                                    &p::builtins::getattr(Args::from([p::os::errno::module(), err.clone()]))?,
                                )?)
                            {
                                break 'e109_;
                            }
                        }
                        return Err(e105_.clone());
                    }
                    why = Val::Unbound;
                } else {
                    return Err(e105_);
                }
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copystat__v(a: &mut [Val]) -> R {
    copystat(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copystat__D: p::FnDef = p::FnDef {
    name: "copystat",
    qualname: "copystat",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn copystat__f() -> Val {
    p::cached(&__G, 39, || p::Func::plain(&copystat__D, copystat__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn copy(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    if p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([dst.clone()]))?)? {
        dst = p::call_method(
            &__k(42),
            S::join,
            Args::from([dst.clone(), p::call_method(&__k(42), S::basename, Args::from([src.clone()]))?]),
        )?;
    }
    copyfile(src.clone(), dst.clone(), follow_symlinks.clone())?;
    copymode(src.clone(), dst.clone(), follow_symlinks.clone())?;
    return Ok(dst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copy__v(a: &mut [Val]) -> R {
    copy(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copy__D: p::FnDef = p::FnDef {
    name: "copy",
    qualname: "copy",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn copy__f() -> Val {
    p::cached(&__G, 40, || p::Func::plain(&copy__D, copy__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
pub fn copy2(mut src: Val, mut dst: Val, mut follow_symlinks: Val) -> R {
    let mut src_ = Val::Unbound;
    let mut dst_ = Val::Unbound;
    let mut flags = Val::Unbound;
    let mut exc = Val::Unbound;
    if p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([dst.clone()]))?)? {
        dst = p::call_method(
            &__k(42),
            S::join,
            Args::from([dst.clone(), p::call_method(&__k(42), S::basename, Args::from([src.clone()]))?]),
        )?;
    }
    if p::has_attr(&__g(9)?, S::CopyFile2)? {
        src_ = p::os::fsdecode(Args::from([src.clone()]))?;
        dst_ = p::os::fsdecode(Args::from([dst.clone()]))?;
        flags = p::attr(&__g(9)?, S::COPY_FILE_ALLOW_DECRYPTED_DESTINATION)?;
        if !p::truthy(&follow_symlinks)? {
            p::augment(p::Op::Or, p::attr(&__g(9)?, S::COPY_FILE_COPY_SYMLINK)?, &mut flags)?;
        }
        let r111_: R<()> = 'try110_: {
            p::t!('try110_, p::call_method(&p::t!('try110_, __g(9)), S::CopyFile2, Args::from([src_.clone(), dst_.clone(), flags.clone()])));
            return Ok(dst.clone());
            #[allow(unreachable_code)]
            Ok(())
        };
        match r111_ {
            Ok(()) => {}
            Err(e112_) => {
                if e112_.is(T::OSError) {
                    exc = e112_.val();
                    if (p::eq(&p::attr(&exc, S::winerror)?, &p::attr(&__g(9)?, S::ERROR_PRIVILEGE_NOT_HELD)?)?
                        && !p::truthy(&follow_symlinks)?)
                    {
                    } else {
                        if p::eq(&p::attr(&exc, S::winerror)?, &p::attr(&__g(9)?, S::ERROR_ACCESS_DENIED)?)? {
                        } else {
                            return Err(e112_.clone());
                        }
                    }
                    exc = Val::Unbound;
                } else {
                    return Err(e112_);
                }
            }
        }
    }
    copyfile(src.clone(), dst.clone(), follow_symlinks.clone())?;
    copystat(src.clone(), dst.clone(), follow_symlinks.clone())?;
    return Ok(dst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copy2__v(a: &mut [Val]) -> R {
    copy2(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static copy2__D: p::FnDef = p::FnDef {
    name: "copy2",
    qualname: "copy2",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::follow_symlinks, p::Kind::KeywordOnly)],
};
pub fn copy2__f() -> Val {
    p::cached(&__G, 41, || p::Func::plain(&copy2__D, copy2__v, vec![Val::Unbound, Val::Unbound, Val::Bool(true)]))
}
static ignore_patterns__ignore_patterns_113__D: p::FnDef = p::FnDef {
    name: "_ignore_patterns",
    qualname: "ignore_patterns.<locals>._ignore_patterns",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::names, p::Kind::Normal)],
};
pub fn ignore_patterns(mut patterns: Val) -> R {
    let mut _ignore_patterns = Val::Unbound;
    _ignore_patterns = {
        let patterns = patterns.clone();
        p::Func::closure(
            &ignore_patterns__ignore_patterns_113__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut patterns = patterns.clone();
                let mut path = std::mem::take(&mut a__[0]);
                let mut names = std::mem::take(&mut a__[1]);
                let mut ignored_names = Val::Unbound;
                let mut pattern = Val::Unbound;
                ignored_names = Val::list(vec![]);
                let mut it114_ = p::iter(&patterns)?;
                'l116_: while let Some(t115_) = it114_.next()? {
                    pattern = t115_;
                    p::call_method(
                        &ignored_names,
                        S::extend,
                        Args::from([crate::fnmatch::filter(names.clone(), pattern.clone())?]),
                    )?;
                }
                return Ok(p::construct(T::Set, Args::from([ignored_names.clone()]))?);
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    return Ok(_ignore_patterns.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn ignore_patterns__v(a: &mut [Val]) -> R {
    ignore_patterns(std::mem::take(&mut a[0]))
}
static ignore_patterns__D: p::FnDef = p::FnDef {
    name: "ignore_patterns",
    qualname: "ignore_patterns",
    module: __NAME,
    params: &[(S::patterns, p::Kind::Rest)],
};
pub fn ignore_patterns__f() -> Val {
    p::cached(&__G, 42, || p::Func::plain(&ignore_patterns__D, ignore_patterns__v, vec![]))
}
pub fn _copytree(
    mut entries: Val,
    mut src: Val,
    mut dst: Val,
    mut symlinks: Val,
    mut ignore: Val,
    mut copy_function: Val,
    mut ignore_dangling_symlinks: Val,
    mut dirs_exist_ok: Val,
) -> R {
    let mut ignored_names = Val::Unbound;
    let mut errors = Val::Unbound;
    let mut use_srcentry = Val::Unbound;
    let mut srcentry = Val::Unbound;
    let mut srcname = Val::Unbound;
    let mut dstname = Val::Unbound;
    let mut srcobj = Val::Unbound;
    let mut is_symlink = Val::Unbound;
    let mut lstat = Val::Unbound;
    let mut linkto = Val::Unbound;
    let mut err = Val::Unbound;
    let mut why = Val::Unbound;
    if !ignore.is_none() {
        ignored_names = p::call(
            &ignore,
            Args::from([p::os::fspath(Args::from([src.clone()]))?, {
                let mut v117_: Vec<Val> = vec![];
                let mut it118_ = p::iter(&entries)?;
                while let Some(t119_) = it118_.next()? {
                    let mut x = Val::Unbound;
                    x = t119_;
                    v117_.push(p::attr(&x, S::name)?);
                }
                Val::list(v117_)
            }]),
        )?;
    } else {
        ignored_names = __k(67);
    }
    p::os::makedirs(Args::from([dst.clone()]).with(S::exist_ok, dirs_exist_ok.clone()))?;
    errors = Val::list(vec![]);
    use_srcentry = Val::Bool((p::same(&copy_function, &copy2__f()) || p::same(&copy_function, &copy__f())));
    let mut it120_ = p::iter(&entries)?;
    'l122_: while let Some(t121_) = it120_.next()? {
        srcentry = t121_;
        if p::contains(&ignored_names, &p::attr(&srcentry, S::name)?)? {
            continue 'l122_;
        }
        srcname = p::call_method(&__k(42), S::join, Args::from([src.clone(), p::attr(&srcentry, S::name)?]))?;
        dstname = p::call_method(&__k(42), S::join, Args::from([dst.clone(), p::attr(&srcentry, S::name)?]))?;
        srcobj = (if p::truthy(&use_srcentry)? { srcentry.clone() } else { srcname.clone() });
        let r124_: R<()> = 'try123_: {
            is_symlink = p::t!('try123_, p::call_method(&srcentry, S::is_symlink, Args::default()));
            if (p::t!('try123_, p::truthy(&is_symlink)) && p::t!('try123_, p::eq_str(&__k(2), "nt"))) {
                lstat = p::t!('try123_, p::call_method(&srcentry, S::stat, Args::default().with(S::follow_symlinks, Val::Bool(false))));
                if p::t!('try123_, p::eq(&p::t!('try123_, p::attr(&lstat, S::st_reparse_tag)), &__k(68))) {
                    is_symlink = Val::Bool(false);
                }
            }
            if p::t!('try123_, p::truthy(&is_symlink)) {
                linkto = p::t!('try123_, p::os::readlink(Args::from([srcname.clone()])));
                if p::t!('try123_, p::truthy(&symlinks)) {
                    p::t!('try123_, p::os::symlink(Args::from([linkto.clone(), dstname.clone()])));
                    p::t!('try123_, copystat(srcobj.clone(), dstname.clone(), Val::Bool(!p::t!('try123_, p::truthy(&symlinks)))));
                } else {
                    if (!p::t!('try123_, p::truthy(&p::t!('try123_, p::call_method(&__k(42), S::exists, Args::from([linkto.clone()])))))
                        && p::t!('try123_, p::truthy(&ignore_dangling_symlinks)))
                    {
                        continue 'l122_;
                    }
                    if p::t!('try123_, p::truthy(&p::t!('try123_, p::call_method(&srcentry, S::is_dir, Args::default()))))
                    {
                        p::t!('try123_, copytree(srcobj.clone(), dstname.clone(), symlinks.clone(), ignore.clone(), copy_function.clone(), ignore_dangling_symlinks.clone(), dirs_exist_ok.clone()));
                    } else {
                        p::t!('try123_, p::call(&copy_function, Args::from([srcobj.clone(), dstname.clone()])));
                    }
                }
            } else {
                if p::t!('try123_, p::truthy(&p::t!('try123_, p::call_method(&srcentry, S::is_dir, Args::default())))) {
                    p::t!('try123_, copytree(srcobj.clone(), dstname.clone(), symlinks.clone(), ignore.clone(), copy_function.clone(), ignore_dangling_symlinks.clone(), dirs_exist_ok.clone()));
                } else {
                    p::t!('try123_, p::call(&copy_function, Args::from([srcobj.clone(), dstname.clone()])));
                }
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r124_ {
            Ok(()) => {}
            Err(e125_) => {
                if e125_.matches(&__g(15)?)? {
                    err = e125_.val();
                    p::call_method(&errors, S::extend, Args::from([p::at(&p::attr(&err, S::args)?, 0i64)?]))?;
                    err = Val::Unbound;
                } else if e125_.is(T::OSError) {
                    why = e125_.val();
                    p::call_method(
                        &errors,
                        S::append,
                        Args::from([Val::tuple([srcname.clone(), dstname.clone(), Val::Str(p::str(&why)?)])]),
                    )?;
                    why = Val::Unbound;
                } else {
                    return Err(e125_);
                }
            }
        }
    }
    let r127_: R<()> = 'try126_: {
        p::t!('try126_, copystat(src.clone(), dst.clone(), Val::Bool(true)));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r127_ {
        Ok(()) => {}
        Err(e128_) => {
            if e128_.is(T::OSError) {
                why = e128_.val();
                if p::attr_or(&why, S::winerror, Val::None)?.is_none() {
                    p::call_method(
                        &errors,
                        S::append,
                        Args::from([Val::tuple([src.clone(), dst.clone(), Val::Str(p::str(&why)?)])]),
                    )?;
                }
                why = Val::Unbound;
            } else {
                return Err(e128_);
            }
        }
    }
    if p::truthy(&errors)? {
        {
            let e = p::raised(p::call(&__g(15)?, Args::from([errors.clone()]))?);
            return Err(e);
        }
    }
    return Ok(dst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _copytree__v(a: &mut [Val]) -> R {
    _copytree(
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
static _copytree__D: p::FnDef = p::FnDef {
    name: "_copytree",
    qualname: "_copytree",
    module: __NAME,
    params: &[
        (S::entries, p::Kind::Normal),
        (S::src, p::Kind::Normal),
        (S::dst, p::Kind::Normal),
        (S::symlinks, p::Kind::Normal),
        (S::ignore, p::Kind::Normal),
        (S::copy_function, p::Kind::Normal),
        (S::ignore_dangling_symlinks, p::Kind::Normal),
        (S::dirs_exist_ok, p::Kind::Normal),
    ],
};
pub fn _copytree__f() -> Val {
    p::cached(&__G, 43, || {
        p::Func::plain(
            &_copytree__D,
            _copytree__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Unbound,
                Val::Bool(false),
            ],
        )
    })
}
pub fn copytree(
    mut src: Val,
    mut dst: Val,
    mut symlinks: Val,
    mut ignore: Val,
    mut copy_function: Val,
    mut ignore_dangling_symlinks: Val,
    mut dirs_exist_ok: Val,
) -> R {
    let mut itr = Val::Unbound;
    let mut entries = Val::Unbound;
    p::os::sys::audit(Args::from([__k(69), src.clone(), dst.clone()]))?;
    let cm129_ = p::os::scandir(Args::from([src.clone()]))?;
    let t132_ = p::enter(&cm129_)?;
    let f131_ = 'fin130_: {
        itr = t132_;
        entries = Val::list(p::f!('fin130_, p::to_vec(&itr)));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm129_, f131_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    return Ok(_copytree(
        entries.clone(),
        src.clone(),
        dst.clone(),
        symlinks.clone(),
        ignore.clone(),
        copy_function.clone(),
        ignore_dangling_symlinks.clone(),
        dirs_exist_ok.clone(),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn copytree__v(a: &mut [Val]) -> R {
    copytree(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
    )
}
static copytree__D: p::FnDef = p::FnDef {
    name: "copytree",
    qualname: "copytree",
    module: __NAME,
    params: &[
        (S::src, p::Kind::Normal),
        (S::dst, p::Kind::Normal),
        (S::symlinks, p::Kind::Normal),
        (S::ignore, p::Kind::Normal),
        (S::copy_function, p::Kind::Normal),
        (S::ignore_dangling_symlinks, p::Kind::Normal),
        (S::dirs_exist_ok, p::Kind::Normal),
    ],
};
pub fn copytree__f() -> Val {
    p::cached(&__G, 45, || {
        p::Func::plain(
            &copytree__D,
            copytree__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::Bool(false),
                Val::None,
                __g(44).unwrap_or_default(),
                Val::Bool(false),
                Val::Bool(false),
            ],
        )
    })
}
pub fn _rmtree_islink_133(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let r135_: R<()> = 'try134_: {
        st = p::t!('try134_, p::os::lstat(Args::from([path.clone()])));
        return Ok({
            let t138_ = p::t!('try134_, p::os::stat_::S_ISLNK(Args::from([p::t!('try134_, p::attr(&st, S::st_mode))])));
            if !p::t!('try134_, p::truthy(&t138_)) {
                {
                    let t137_ =
                        p::t!('try134_, p::bitand(&p::t!('try134_, p::attr(&st, S::st_file_attributes)), &__k(71)));
                    if p::t!('try134_, p::truthy(&t137_)) {
                        p::t!('try134_, p::eq_v(&p::t!('try134_, p::attr(&st, S::st_reparse_tag)), &__k(68)))
                    } else {
                        t137_
                    }
                }
            } else {
                t138_
            }
        });
        #[allow(unreachable_code)]
        Ok(())
    };
    match r135_ {
        Ok(()) => {}
        Err(e136_) => {
            if e136_.is(T::OSError) {
                return Ok(Val::Bool(false));
            } else {
                return Err(e136_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rmtree_islink_133__v(a: &mut [Val]) -> R {
    _rmtree_islink_133(std::mem::take(&mut a[0]))
}
static _rmtree_islink_133__D: p::FnDef = p::FnDef {
    name: "_rmtree_islink",
    qualname: "_rmtree_islink",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal)],
};
pub fn _rmtree_islink_139(mut path: Val) -> R {
    return Ok(p::call_method(&__k(42), S::islink, Args::from([path.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rmtree_islink_139__v(a: &mut [Val]) -> R {
    _rmtree_islink_139(std::mem::take(&mut a[0]))
}
static _rmtree_islink_139__D: p::FnDef = p::FnDef {
    name: "_rmtree_islink",
    qualname: "_rmtree_islink",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal)],
};
static _rmtree_unsafe_onerror_140__D: p::FnDef = p::FnDef {
    name: "onerror",
    qualname: "_rmtree_unsafe.<locals>.onerror",
    module: __NAME,
    params: &[(S::err, p::Kind::Normal)],
};
pub fn _rmtree_unsafe(mut path: Val, mut onexc: Val) -> R {
    let mut onerror = Val::Unbound;
    let mut results = Val::Unbound;
    let mut dirpath = Val::Unbound;
    let mut dirnames = Val::Unbound;
    let mut filenames = Val::Unbound;
    let mut name = Val::Unbound;
    let mut fullname = Val::Unbound;
    let mut err = Val::Unbound;
    onerror = {
        let onexc = onexc.clone();
        p::Func::closure(
            &_rmtree_unsafe_onerror_140__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut onexc = onexc.clone();
                let mut err = std::mem::take(&mut a__[0]);
                p::call(&onexc, Args::from([__k(72), p::attr(&err, S::filename)?, err.clone()]))?;
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    results = p::os::walk(
        Args::from([path.clone()])
            .with(S::topdown, Val::Bool(false))
            .with(S::onerror, onerror.clone())
            .with(S::followlinks, __k(73)),
    )?;
    let mut it141_ = p::iter(&results)?;
    'l143_: while let Some(t142_) = it141_.next()? {
        let [t144_, t145_, t146_] = p::unpack::<3>(&t142_)?;
        dirpath = t144_;
        dirnames = t145_;
        filenames = t146_;
        let mut it147_ = p::iter(&dirnames)?;
        'l149_: while let Some(t148_) = it147_.next()? {
            name = t148_;
            fullname = p::call_method(&__k(42), S::join, Args::from([dirpath.clone(), name.clone()]))?;
            let r151_: R<()> = 'try150_: {
                p::t!('try150_, p::os::rmdir(Args::from([fullname.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r151_ {
                Ok(()) => {}
                Err(e152_) => {
                    if e152_.is(T::OSError) {
                        err = e152_.val();
                        p::call(&onexc, Args::from([__k(74), fullname.clone(), err.clone()]))?;
                        err = Val::Unbound;
                    } else {
                        return Err(e152_);
                    }
                }
            }
        }
        let mut it153_ = p::iter(&filenames)?;
        'l155_: while let Some(t154_) = it153_.next()? {
            name = t154_;
            fullname = p::call_method(&__k(42), S::join, Args::from([dirpath.clone(), name.clone()]))?;
            let r157_: R<()> = 'try156_: {
                p::t!('try156_, p::os::unlink(Args::from([fullname.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r157_ {
                Ok(()) => {}
                Err(e158_) => {
                    if e158_.is(T::OSError) {
                        err = e158_.val();
                        p::call(&onexc, Args::from([__k(75), fullname.clone(), err.clone()]))?;
                        err = Val::Unbound;
                    } else {
                        return Err(e158_);
                    }
                }
            }
        }
    }
    let r160_: R<()> = 'try159_: {
        p::t!('try159_, p::os::rmdir(Args::from([path.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r160_ {
        Ok(()) => {}
        Err(e161_) => {
            if e161_.is(T::OSError) {
                err = e161_.val();
                p::call(&onexc, Args::from([__k(74), path.clone(), err.clone()]))?;
                err = Val::Unbound;
            } else {
                return Err(e161_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rmtree_unsafe__v(a: &mut [Val]) -> R {
    _rmtree_unsafe(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _rmtree_unsafe__D: p::FnDef = p::FnDef {
    name: "_rmtree_unsafe",
    qualname: "_rmtree_unsafe",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::onexc, p::Kind::Normal)],
};
pub fn _rmtree_unsafe__f() -> Val {
    p::cached(&__G, 46, || p::Func::plain(&_rmtree_unsafe__D, _rmtree_unsafe__v, vec![]))
}
pub fn _rmtree_safe_fd(mut stack: Val, mut onexc: Val) -> R {
    let mut func = Val::Unbound;
    let mut dirfd = Val::Unbound;
    let mut path = Val::Unbound;
    let mut orig_entry = Val::Unbound;
    let mut name = Val::Unbound;
    let mut parent_fd = Val::Unbound;
    let mut orig_st = Val::Unbound;
    let mut topfd = Val::Unbound;
    let mut scandir_it = Val::Unbound;
    let mut entries = Val::Unbound;
    let mut entry = Val::Unbound;
    let mut fullname = Val::Unbound;
    let mut err = Val::Unbound;
    let t162_ = p::call_method(&stack, S::pop, Args::default())?;
    let [t163_, t164_, t165_, t166_] = p::unpack::<4>(&t162_)?;
    func = t163_;
    dirfd = t164_;
    path = t165_;
    orig_entry = t166_;
    name = (if orig_entry.is_none() { path.clone() } else { p::attr(&orig_entry, S::name)? });
    parent_fd = (if p::same(&func, &__k(76)) { Val::None } else { dirfd.clone() });
    let r168_: R<()> = 'try167_: {
        if p::same(&func, &__k(76)) {
            p::t!('try167_, p::os::close(Args::from([dirfd.clone()])));
            return Ok(Val::None);
        }
        if p::same(&func, &__k(74)) {
            p::t!('try167_, p::os::rmdir(Args::from([name.clone()]).with(S::dir_fd, dirfd.clone())));
            return Ok(Val::None);
        }
        if !p::same(&func, &__k(50)) {
            break 'try167_ Err(p::exc(T::AssertionError, ""));
        }
        if orig_entry.is_none() {
            orig_st = p::t!('try167_, p::os::lstat(Args::from([name.clone()]).with(S::dir_fd, dirfd.clone())));
        } else {
            orig_st = p::t!('try167_, p::call_method(&orig_entry, S::stat, Args::default().with(S::follow_symlinks, Val::Bool(false))));
        }
        func = __k(77);
        topfd = p::t!('try167_, p::os::open(Args::from([name.clone(), p::t!('try167_, p::bitor(&__k(78), &__k(79)))]).with(S::dir_fd, dirfd.clone())));
        func = p::t!('try167_, p::attr(&__k(42), S::islink));
        let f171_ = 'fin170_: {
            if !p::f!('fin170_, p::truthy(&p::f!('fin170_, p::call_method(&__k(42), S::samestat, Args::from([orig_st.clone(), p::f!('fin170_, p::os::fstat(Args::from([topfd.clone()])))])))))
            {
                {
                    let e = p::raised(p::f!('fin170_, p::construct(T::OSError, Args::from([__k(80)]))));
                    break 'fin170_ p::Flow::Raise(e);
                }
            }
            p::f!('fin170_, p::call_method(&stack, S::append, Args::from([Val::tuple([__k(74), dirfd.clone(), path.clone(), orig_entry.clone()])])));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::t!('try167_, p::call_method(&stack, S::append, Args::from([Val::tuple([__k(76), topfd.clone(), path.clone(), orig_entry.clone()])])));
        match f171_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'try167_ Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        func = __k(72);
        let cm172_ = p::t!('try167_, p::os::scandir(Args::from([topfd.clone()])));
        let t175_ = p::t!('try167_, p::enter(&cm172_));
        let f174_ = 'fin173_: {
            scandir_it = t175_;
            entries = Val::list(p::f!('fin173_, p::to_vec(&scandir_it)));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::t!('try167_, p::leave(&cm172_, f174_)) {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                break 'try167_ Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
        let mut it176_ = p::t!('try167_, p::iter(&entries));
        'l178_: while let Some(t177_) = p::t!('try167_, it176_.next()) {
            entry = t177_;
            fullname = p::t!('try167_, p::call_method(&__k(42), S::join, Args::from([path.clone(), p::t!('try167_, p::attr(&entry, S::name))])));
            let r180_: R<()> = 'try179_: {
                if p::t!('try179_, p::truthy(&p::t!('try179_, p::call_method(&entry, S::is_dir, Args::default().with(S::follow_symlinks, Val::Bool(false))))))
                {
                    p::t!('try179_, p::call_method(&stack, S::append, Args::from([Val::tuple([__k(50), topfd.clone(), fullname.clone(), entry.clone()])])));
                    continue 'l178_;
                }
                #[allow(unreachable_code)]
                Ok(())
            };
            match r180_ {
                Ok(()) => {}
                Err(e181_) => {
                    if e181_.is(T::OSError) {
                    } else {
                        break 'try167_ Err(e181_);
                    }
                }
            }
            let r183_: R<()> = 'try182_: {
                p::t!('try182_, p::os::unlink(Args::from([p::t!('try182_, p::attr(&entry, S::name))]).with(S::dir_fd, topfd.clone())));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r183_ {
                Ok(()) => {}
                Err(e184_) => {
                    if e184_.is(T::OSError) {
                        err = e184_.val();
                        p::t!('try167_, p::call(&onexc, Args::from([__k(75), fullname.clone(), err.clone()]).with(S::direntry, entry.clone()).with(S::dir_fd, topfd.clone())));
                        err = Val::Unbound;
                    } else {
                        break 'try167_ Err(e184_);
                    }
                }
            }
        }
        #[allow(unreachable_code)]
        Ok(())
    };
    match r168_ {
        Ok(()) => {}
        Err(e169_) => {
            if e169_.is(T::OSError) {
                err = e169_.val();
                let t185_ = path.clone();
                p::set_attr(&err, S::filename, t185_)?;
                p::call(
                    &onexc,
                    Args::from([func.clone(), path.clone(), err.clone()])
                        .with(S::direntry, orig_entry.clone())
                        .with(S::dir_fd, parent_fd.clone()),
                )?;
                err = Val::Unbound;
            } else {
                return Err(e169_);
            }
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _rmtree_safe_fd__v(a: &mut [Val]) -> R {
    _rmtree_safe_fd(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _rmtree_safe_fd__D: p::FnDef = p::FnDef {
    name: "_rmtree_safe_fd",
    qualname: "_rmtree_safe_fd",
    module: __NAME,
    params: &[(S::stack, p::Kind::Normal), (S::onexc, p::Kind::Normal)],
};
pub fn _rmtree_safe_fd__f() -> Val {
    p::cached(&__G, 47, || p::Func::plain(&_rmtree_safe_fd__D, _rmtree_safe_fd__v, vec![]))
}
pub fn rmtree_onexc_188(mut args: Val, mut kwargs: Val) -> R {
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rmtree_onexc_188__v(a: &mut [Val]) -> R {
    rmtree_onexc_188(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static rmtree_onexc_188__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "rmtree.<locals>.onexc",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn rmtree_onexc_189(mut args: Val, mut kwargs: Val) -> R {
    return Err(p::exc(T::RuntimeError, "No active exception to reraise"));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rmtree_onexc_189__v(a: &mut [Val]) -> R {
    rmtree_onexc_189(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static rmtree_onexc_189__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "rmtree.<locals>.onexc",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
pub fn rmtree_onexc_190(mut args: Val, mut kwargs: Val) -> R {
    return Err(p::exc(T::RuntimeError, "No active exception to reraise"));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rmtree_onexc_190__v(a: &mut [Val]) -> R {
    rmtree_onexc_190(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static rmtree_onexc_190__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "rmtree.<locals>.onexc",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
static rmtree_onexc_191__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "rmtree.<locals>.onexc",
    module: __NAME,
    params: &[(S::args, p::Kind::Rest), (S::kwargs, p::Kind::Keywords)],
};
static rmtree_onexc_196__D: p::FnDef = p::FnDef {
    name: "onexc",
    qualname: "rmtree.<locals>.onexc",
    module: __NAME,
    params: &[
        (S::func, p::Kind::Normal),
        (S::path, p::Kind::Normal),
        (S::err, p::Kind::Normal),
        (S::kwargs, p::Kind::Keywords),
    ],
};
pub fn rmtree(
    mut path: Val,
    mut ignore_errors: Val,
    mut onerror: Val,
    mut onexc: Val,
    mut dir_fd: Val,
    mut _onexc_kwargs: Val,
) -> R {
    let mut _onexc = Val::Unbound;
    let mut stack = Val::Unbound;
    let mut func = Val::Unbound;
    let mut fd = Val::Unbound;
    let mut entry = Val::Unbound;
    let mut err = Val::Unbound;
    p::os::sys::audit(Args::from([__k(84), path.clone(), dir_fd.clone()]))?;
    if p::truthy(&ignore_errors)? {
        onexc = p::Func::plain(&rmtree_onexc_188__D, rmtree_onexc_188__v, vec![]);
    } else {
        if (onerror.is_none() && onexc.is_none()) {
            onexc = p::Func::plain(&rmtree_onexc_189__D, rmtree_onexc_189__v, vec![]);
        } else {
            if onexc.is_none() {
                if onerror.is_none() {
                    onexc = p::Func::plain(&rmtree_onexc_190__D, rmtree_onexc_190__v, vec![]);
                } else {
                    onexc = {
                        let onerror = onerror.clone();
                        p::Func::closure(
                            &rmtree_onexc_191__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut onerror = onerror.clone();
                                let mut args = std::mem::take(&mut a__[0]);
                                let mut kwargs = std::mem::take(&mut a__[1]);
                                let mut func = Val::Unbound;
                                let mut path = Val::Unbound;
                                let mut exc = Val::Unbound;
                                let mut exc_info = Val::Unbound;
                                let t192_ = args.clone();
                                let [t193_, t194_, t195_] = p::unpack::<3>(&t192_)?;
                                func = t193_;
                                path = t194_;
                                exc = t195_;
                                if exc.is_none() {
                                    exc_info = __k(85);
                                } else {
                                    exc_info = Val::tuple([
                                        Val::Class(p::class_of(&exc)),
                                        exc.clone(),
                                        p::attr(&exc, S::__traceback__)?,
                                    ]);
                                }
                                return Ok(p::call(
                                    &onerror,
                                    Args::from([func.clone(), path.clone(), exc_info.clone()]),
                                )?);
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            },
                            vec![],
                        )
                    };
                }
            } else {
                if !p::truthy(&_onexc_kwargs)? {
                    _onexc = onexc.clone();
                    onexc = {
                        let _onexc = _onexc.clone();
                        p::Func::closure(
                            &rmtree_onexc_196__D,
                            move |this__: &Val, a__: &mut [Val]| -> R {
                                let mut _onexc = _onexc.clone();
                                let mut func = std::mem::take(&mut a__[0]);
                                let mut path = std::mem::take(&mut a__[1]);
                                let mut err = std::mem::take(&mut a__[2]);
                                let mut kwargs = std::mem::take(&mut a__[3]);
                                return Ok(p::call(&_onexc, Args::from([func.clone(), path.clone(), err.clone()]))?);
                                #[allow(unreachable_code)]
                                Ok(Val::None)
                            },
                            vec![],
                        )
                    };
                }
            }
        }
    }
    if p::truthy(&__g(24)?)? {
        if p::is_a(&path, T::Bytes) {
            path = p::os::fsdecode(Args::from([path.clone()]))?;
        }
        stack = Val::list(vec![Val::tuple([__k(50), dir_fd.clone(), path.clone(), Val::None])]);
        let f198_ = 'fin197_: {
            'l199_: while p::f!('fin197_, p::truthy(&stack)) {
                p::f!('fin197_, _rmtree_safe_fd(stack.clone(), onexc.clone()));
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        'l200_: while p::truthy(&stack)? {
            let t201_ = p::call_method(&stack, S::pop, Args::default())?;
            let [t202_, t203_, t204_, t205_] = p::unpack::<4>(&t201_)?;
            func = t202_;
            fd = t203_;
            path = t204_;
            entry = t205_;
            if !p::same(&func, &__k(76)) {
                continue 'l200_;
            }
            let r207_: R<()> = 'try206_: {
                p::t!('try206_, p::os::close(Args::from([fd.clone()])));
                #[allow(unreachable_code)]
                Ok(())
            };
            match r207_ {
                Ok(()) => {}
                Err(e208_) => {
                    if e208_.is(T::OSError) {
                        err = e208_.val();
                        p::call(&onexc, Args::from([__k(76), path.clone(), err.clone()]))?;
                        err = Val::Unbound;
                    } else {
                        return Err(e208_);
                    }
                }
            }
        }
        match f198_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    } else {
        if !dir_fd.is_none() {
            {
                let e = p::raised(p::construct(T::NotImplementedError, Args::from([__k(86)]))?);
                return Err(e);
            }
        }
        let r210_: R<()> = 'try209_: {
            if p::t!('try209_, p::truthy(&p::t!('try209_, p::call(&p::t!('try209_, __g(23)), Args::from([path.clone()])))))
            {
                {
                    let e = p::raised(p::t!('try209_, p::construct(T::OSError, Args::from([__k(80)]))));
                    break 'try209_ Err(e);
                }
            }
            #[allow(unreachable_code)]
            Ok(())
        };
        match r210_ {
            Ok(()) => {}
            Err(e211_) => {
                if e211_.is(T::OSError) {
                    err = e211_.val();
                    p::call(&onexc, Args::from([p::attr(&__k(42), S::islink)?, path.clone(), err.clone()]))?;
                    return Ok(Val::None);
                } else {
                    return Err(e211_);
                }
            }
        }
        return Ok(_rmtree_unsafe(path.clone(), onexc.clone())?);
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn rmtree__v(a: &mut [Val]) -> R {
    rmtree(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
    )
}
static rmtree__D: p::FnDef = p::FnDef {
    name: "rmtree",
    qualname: "rmtree",
    module: __NAME,
    params: &[
        (S::path, p::Kind::Normal),
        (S::ignore_errors, p::Kind::Normal),
        (S::onerror, p::Kind::Normal),
        (S::onexc, p::Kind::KeywordOnly),
        (S::dir_fd, p::Kind::KeywordOnly),
        (S::_onexc_kwargs, p::Kind::KeywordOnly),
    ],
};
pub fn rmtree__f() -> Val {
    p::cached(&__G, 48, || {
        p::Func::plain(
            &rmtree__D,
            rmtree__v,
            vec![Val::Unbound, Val::Bool(false), Val::None, Val::None, Val::None, Val::Bool(false)],
        )
    })
}
pub fn _basename(mut path: Val) -> R {
    let mut sep = Val::Unbound;
    path = p::os::fspath(Args::from([path.clone()]))?;
    sep = p::add(&p::attr(&__k(42), S::sep)?, &{
        let t213_ = p::attr(&__k(42), S::altsep)?;
        if !p::truthy(&t213_)? { __k(87) } else { t213_ }
    })?;
    return Ok(p::call_method(
        &__k(42),
        S::basename,
        Args::from([p::call_method(&path, S::rstrip, Args::from([sep.clone()]))?]),
    )?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _basename__v(a: &mut [Val]) -> R {
    _basename(std::mem::take(&mut a[0]))
}
static _basename__D: p::FnDef =
    p::FnDef { name: "_basename", qualname: "_basename", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn _basename__f() -> Val {
    p::cached(&__G, 49, || p::Func::plain(&_basename__D, _basename__v, vec![]))
}
pub fn r#move(mut src: Val, mut dst: Val, mut copy_function: Val) -> R {
    let mut real_dst = Val::Unbound;
    let mut linkto = Val::Unbound;
    p::os::sys::audit(Args::from([__k(88), src.clone(), dst.clone()]))?;
    real_dst = dst.clone();
    if p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([dst.clone()]))?)? {
        if (p::truthy(&_samefile(src.clone(), dst.clone())?)?
            && !p::truthy(&p::call_method(&__k(42), S::islink, Args::from([src.clone()]))?)?)
        {
            p::os::rename(Args::from([src.clone(), dst.clone()]))?;
            return Ok(Val::None);
        }
        real_dst = p::call_method(&__k(42), S::join, Args::from([dst.clone(), _basename(src.clone())?]))?;
        if p::truthy(&p::call_method(&__k(42), S::exists, Args::from([real_dst.clone()]))?)? {
            {
                let e = p::raised(p::call(&__g(15)?, Args::from([p::modulo(&__k(89), &real_dst)?]))?);
                return Err(e);
            }
        }
    }
    let r215_: R<()> = 'try214_: {
        p::t!('try214_, p::os::rename(Args::from([src.clone(), real_dst.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r215_ {
        Ok(()) => {}
        Err(e216_) => {
            if e216_.is(T::OSError) {
                if p::truthy(&p::call_method(&__k(42), S::islink, Args::from([src.clone()]))?)? {
                    linkto = p::os::readlink(Args::from([src.clone()]))?;
                    p::os::symlink(Args::from([linkto.clone(), real_dst.clone()]))?;
                    p::os::unlink(Args::from([src.clone()]))?;
                } else {
                    if p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([src.clone()]))?)? {
                        if p::truthy(&_destinsrc(src.clone(), dst.clone())?)? {
                            {
                                let e = p::raised(p::call(
                                    &__g(15)?,
                                    Args::from([p::modulo(&__k(90), &Val::tuple([src.clone(), dst.clone()]))?]),
                                )?)
                                .during(&e216_);
                                return Err(e);
                            }
                        }
                        if (p::truthy(&_is_immutable(src.clone())?)?
                            || (!p::truthy(&p::os::access(Args::from([src.clone(), __k(91)]))?)?
                                && p::truthy(&p::os::listdir(Args::from([src.clone()]))?)?
                                && p::eq_str(&__k(4), "darwin")?))
                        {
                            {
                                let e = p::raised(p::construct(
                                    T::PermissionError,
                                    Args::from([p::modulo(&__k(92), &Val::tuple([src.clone(), src.clone()]))?]),
                                )?)
                                .during(&e216_);
                                return Err(e);
                            }
                        }
                        {
                            let t217_ = src.clone();
                            let t218_ = real_dst.clone();
                            let t219_ = copy_function.clone();
                            copytree(
                                t217_,
                                t218_,
                                Val::Bool(true),
                                Val::None,
                                t219_,
                                Val::Bool(false),
                                Val::Bool(false),
                            )?
                        };
                        rmtree(src.clone(), Val::Bool(false), Val::None, Val::None, Val::None, Val::Bool(false))?;
                    } else {
                        p::call(&copy_function, Args::from([src.clone(), real_dst.clone()]))?;
                        p::os::unlink(Args::from([src.clone()]))?;
                    }
                }
            } else {
                return Err(e216_);
            }
        }
    }
    return Ok(real_dst.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn move__v(a: &mut [Val]) -> R {
    r#move(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static move__D: p::FnDef = p::FnDef {
    name: "move",
    qualname: "move",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal), (S::copy_function, p::Kind::Normal)],
};
pub fn move__f() -> Val {
    p::cached(&__G, 51, || {
        p::Func::plain(&move__D, move__v, vec![Val::Unbound, Val::Unbound, __g(50).unwrap_or_default()])
    })
}
pub fn _destinsrc(mut src: Val, mut dst: Val) -> R {
    src = p::call_method(&__k(42), S::abspath, Args::from([src.clone()]))?;
    dst = p::call_method(&__k(42), S::abspath, Args::from([dst.clone()]))?;
    if !p::truthy(&p::call_method(&src, S::endswith, Args::from([p::attr(&__k(42), S::sep)?]))?)? {
        p::augment(p::Op::Add, p::attr(&__k(42), S::sep)?, &mut src)?;
    }
    if !p::truthy(&p::call_method(&dst, S::endswith, Args::from([p::attr(&__k(42), S::sep)?]))?)? {
        p::augment(p::Op::Add, p::attr(&__k(42), S::sep)?, &mut dst)?;
    }
    return Ok(p::call_method(&dst, S::startswith, Args::from([src.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _destinsrc__v(a: &mut [Val]) -> R {
    _destinsrc(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _destinsrc__D: p::FnDef = p::FnDef {
    name: "_destinsrc",
    qualname: "_destinsrc",
    module: __NAME,
    params: &[(S::src, p::Kind::Normal), (S::dst, p::Kind::Normal)],
};
pub fn _destinsrc__f() -> Val {
    p::cached(&__G, 52, || p::Func::plain(&_destinsrc__D, _destinsrc__v, vec![]))
}
pub fn _is_immutable(mut src: Val) -> R {
    let mut st = Val::Unbound;
    let mut immutable_states = Val::Unbound;
    st = _stat(src.clone())?;
    immutable_states = Val::list(vec![__k(93), __k(94)]);
    return Ok(Val::Bool(
        (p::has_attr(&st, S::st_flags)? && p::contains(&immutable_states, &p::attr(&st, S::st_flags)?)?),
    ));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _is_immutable__v(a: &mut [Val]) -> R {
    _is_immutable(std::mem::take(&mut a[0]))
}
static _is_immutable__D: p::FnDef =
    p::FnDef { name: "_is_immutable", qualname: "_is_immutable", module: __NAME, params: &[(S::src, p::Kind::Normal)] };
pub fn _is_immutable__f() -> Val {
    p::cached(&__G, 53, || p::Func::plain(&_is_immutable__D, _is_immutable__v, vec![]))
}
pub fn _get_gid(mut name: Val) -> R {
    let mut result = Val::Unbound;
    if name.is_none() {
        return Ok(Val::None);
    }
    let r221_: R<()> = 'try220_: {
        #[allow(unreachable_code)]
        Ok(())
    };
    match r221_ {
        Ok(()) => {}
        Err(e222_) => {
            if e222_.is(T::ImportError) {
                return Ok(Val::None);
            } else {
                return Err(e222_);
            }
        }
    }
    let r224_: R<()> = 'try223_: {
        result = p::t!('try223_, p::call(&__k(95), Args::from([name.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r224_ {
        Ok(()) => {}
        Err(e225_) => {
            if e225_.is(T::KeyError) {
                result = Val::None;
            } else {
                return Err(e225_);
            }
        }
    }
    if !result.is_none() {
        return Ok(p::at(&result, 2i64)?);
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_gid__v(a: &mut [Val]) -> R {
    _get_gid(std::mem::take(&mut a[0]))
}
static _get_gid__D: p::FnDef =
    p::FnDef { name: "_get_gid", qualname: "_get_gid", module: __NAME, params: &[(S::name, p::Kind::Normal)] };
pub fn _get_gid__f() -> Val {
    p::cached(&__G, 54, || p::Func::plain(&_get_gid__D, _get_gid__v, vec![]))
}
pub fn _get_uid(mut name: Val) -> R {
    let mut result = Val::Unbound;
    if name.is_none() {
        return Ok(Val::None);
    }
    let r227_: R<()> = 'try226_: {
        #[allow(unreachable_code)]
        Ok(())
    };
    match r227_ {
        Ok(()) => {}
        Err(e228_) => {
            if e228_.is(T::ImportError) {
                return Ok(Val::None);
            } else {
                return Err(e228_);
            }
        }
    }
    let r230_: R<()> = 'try229_: {
        result = p::t!('try229_, p::call(&__k(96), Args::from([name.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r230_ {
        Ok(()) => {}
        Err(e231_) => {
            if e231_.is(T::KeyError) {
                result = Val::None;
            } else {
                return Err(e231_);
            }
        }
    }
    if !result.is_none() {
        return Ok(p::at(&result, 2i64)?);
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _get_uid__v(a: &mut [Val]) -> R {
    _get_uid(std::mem::take(&mut a[0]))
}
static _get_uid__D: p::FnDef =
    p::FnDef { name: "_get_uid", qualname: "_get_uid", module: __NAME, params: &[(S::name, p::Kind::Normal)] };
pub fn _get_uid__f() -> Val {
    p::cached(&__G, 55, || p::Func::plain(&_get_uid__D, _get_uid__v, vec![]))
}
static _make_tarball__set_uid_gid_232__D: p::FnDef = p::FnDef {
    name: "_set_uid_gid",
    qualname: "_make_tarball.<locals>._set_uid_gid",
    module: __NAME,
    params: &[(S::tarinfo, p::Kind::Normal)],
};
pub fn _make_tarball(
    mut base_name: Val,
    mut base_dir: Val,
    mut compress: Val,
    mut verbose: Val,
    mut dry_run: Val,
    mut owner: Val,
    mut group: Val,
    mut logger: Val,
    mut root_dir: Val,
) -> R {
    let mut tar_compression = Val::Unbound;
    let mut compress_ext = Val::Unbound;
    let mut archive_name = Val::Unbound;
    let mut archive_dir = Val::Unbound;
    let mut uid = Val::Unbound;
    let mut gid = Val::Unbound;
    let mut _set_uid_gid = Val::Unbound;
    let mut tar = Val::Unbound;
    let mut arcname = Val::Unbound;
    if compress.is_none() {
        tar_compression = __k(87);
    } else {
        if (p::truthy(&__g(1)?)? && p::eq_str(&compress, "gzip")?) {
            tar_compression = __k(97);
        } else {
            if (p::truthy(&__g(3)?)? && p::eq_str(&compress, "bzip2")?) {
                tar_compression = __k(98);
            } else {
                if (p::truthy(&__g(5)?)? && p::eq_str(&compress, "xz")?) {
                    tar_compression = __k(99);
                } else {
                    {
                        let e = p::raised(p::construct(
                            T::ValueError,
                            Args::from([p::call_method(&__k(100), S::format, Args::from([compress.clone()]))?]),
                        )?);
                        return Err(e);
                    }
                }
            }
        }
    }
    compress_ext = (if p::truthy(&compress)? { p::add(&__k(101), &tar_compression)? } else { __k(87) });
    archive_name = p::add(&p::add(&base_name, &__k(102))?, &compress_ext)?;
    archive_dir = p::call_method(&__k(42), S::dirname, Args::from([archive_name.clone()]))?;
    if (p::truthy(&archive_dir)?
        && !p::truthy(&p::call_method(&__k(42), S::exists, Args::from([archive_dir.clone()]))?)?)
    {
        if !logger.is_none() {
            p::call_method(&logger, S::info, Args::from([__k(103), archive_dir.clone()]))?;
        }
        if !p::truthy(&dry_run)? {
            p::os::makedirs(Args::from([archive_dir.clone()]))?;
        }
    }
    if !logger.is_none() {
        p::call_method(&logger, S::info, Args::from([__k(104)]))?;
    }
    uid = _get_uid(owner.clone())?;
    gid = _get_gid(group.clone())?;
    _set_uid_gid = {
        let gid = gid.clone();
        let group = group.clone();
        let owner = owner.clone();
        let uid = uid.clone();
        p::Func::closure(
            &_make_tarball__set_uid_gid_232__D,
            move |this__: &Val, a__: &mut [Val]| -> R {
                let mut gid = gid.clone();
                let mut group = group.clone();
                let mut owner = owner.clone();
                let mut uid = uid.clone();
                let mut tarinfo = std::mem::take(&mut a__[0]);
                if !gid.is_none() {
                    let t233_ = gid.clone();
                    p::set_attr(&tarinfo, S::gid, t233_)?;
                    let t234_ = group.clone();
                    p::set_attr(&tarinfo, S::gname, t234_)?;
                }
                if !uid.is_none() {
                    let t235_ = uid.clone();
                    p::set_attr(&tarinfo, S::uid, t235_)?;
                    let t236_ = owner.clone();
                    p::set_attr(&tarinfo, S::uname, t236_)?;
                }
                return Ok(tarinfo.clone());
                #[allow(unreachable_code)]
                Ok(Val::None)
            },
            vec![],
        )
    };
    if !p::truthy(&dry_run)? {
        tar = p::call(&__k(105), Args::from([archive_name.clone(), p::modulo(&__k(106), &tar_compression)?]))?;
        arcname = base_dir.clone();
        if !root_dir.is_none() {
            base_dir = p::call_method(&__k(42), S::join, Args::from([root_dir.clone(), base_dir.clone()]))?;
        }
        let f238_ = 'fin237_: {
            p::f!('fin237_, p::call_method(&tar, S::add, Args::from([base_dir.clone(), arcname.clone()]).with(S::filter, _set_uid_gid.clone())));
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        p::call_method(&tar, S::close, Args::default())?;
        match f238_ {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    if !root_dir.is_none() {
        archive_name = p::call_method(&__k(42), S::abspath, Args::from([archive_name.clone()]))?;
    }
    return Ok(archive_name.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _make_tarball__v(a: &mut [Val]) -> R {
    _make_tarball(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
    )
}
static _make_tarball__D: p::FnDef = p::FnDef {
    name: "_make_tarball",
    qualname: "_make_tarball",
    module: __NAME,
    params: &[
        (S::base_name, p::Kind::Normal),
        (S::base_dir, p::Kind::Normal),
        (S::compress, p::Kind::Normal),
        (S::verbose, p::Kind::Normal),
        (S::dry_run, p::Kind::Normal),
        (S::owner, p::Kind::Normal),
        (S::group, p::Kind::Normal),
        (S::logger, p::Kind::Normal),
        (S::root_dir, p::Kind::Normal),
    ],
};
pub fn _make_tarball__f() -> Val {
    p::cached(&__G, 56, || {
        p::Func::plain(
            &_make_tarball__D,
            _make_tarball__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::str("gzip"),
                Val::Int(0i64),
                Val::Int(0i64),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}
pub fn _make_zipfile(
    mut base_name: Val,
    mut base_dir: Val,
    mut verbose: Val,
    mut dry_run: Val,
    mut logger: Val,
    mut owner: Val,
    mut group: Val,
    mut root_dir: Val,
) -> R {
    let mut zip_filename = Val::Unbound;
    let mut archive_dir = Val::Unbound;
    let mut zf = Val::Unbound;
    let mut arcname = Val::Unbound;
    let mut dirpath = Val::Unbound;
    let mut dirnames = Val::Unbound;
    let mut filenames = Val::Unbound;
    let mut arcdirpath = Val::Unbound;
    let mut name = Val::Unbound;
    let mut path = Val::Unbound;
    crate::zipfile::__init()?;
    zip_filename = p::add(&base_name, &__k(107))?;
    archive_dir = p::call_method(&__k(42), S::dirname, Args::from([base_name.clone()]))?;
    if (p::truthy(&archive_dir)?
        && !p::truthy(&p::call_method(&__k(42), S::exists, Args::from([archive_dir.clone()]))?)?)
    {
        if !logger.is_none() {
            p::call_method(&logger, S::info, Args::from([__k(103), archive_dir.clone()]))?;
        }
        if !p::truthy(&dry_run)? {
            p::os::makedirs(Args::from([archive_dir.clone()]))?;
        }
    }
    if !logger.is_none() {
        p::call_method(&logger, S::info, Args::from([__k(108), zip_filename.clone(), base_dir.clone()]))?;
    }
    if !p::truthy(&dry_run)? {
        let cm239_ = p::call(
            &crate::zipfile::g__ZipFile()?,
            Args::from([zip_filename.clone(), __k(109)]).with(S::compression, crate::zipfile::g__ZIP_DEFLATED()?),
        )?;
        let t242_ = p::enter(&cm239_)?;
        let f241_ = 'fin240_: {
            zf = t242_;
            arcname = p::f!('fin240_, p::call_method(&__k(42), S::normpath, Args::from([base_dir.clone()])));
            if !root_dir.is_none() {
                base_dir = p::f!('fin240_, p::call_method(&__k(42), S::join, Args::from([root_dir.clone(), base_dir.clone()])));
            }
            base_dir = p::f!('fin240_, p::call_method(&__k(42), S::normpath, Args::from([base_dir.clone()])));
            if p::f!('fin240_, p::ne(&arcname, &__k(110))) {
                p::f!('fin240_, p::call_method(&zf, S::write, Args::from([base_dir.clone(), arcname.clone()])));
                if !logger.is_none() {
                    p::f!('fin240_, p::call_method(&logger, S::info, Args::from([__k(111), base_dir.clone()])));
                }
            }
            let mut it243_ = p::f!('fin240_, p::iter(&p::f!('fin240_, p::os::walk(Args::from([base_dir.clone()])))));
            'l245_: while let Some(t244_) = p::f!('fin240_, it243_.next()) {
                let [t246_, t247_, t248_] = p::f!('fin240_, p::unpack::<3>(&t244_));
                dirpath = t246_;
                dirnames = t247_;
                filenames = t248_;
                arcdirpath = dirpath.clone();
                if !root_dir.is_none() {
                    arcdirpath = p::f!('fin240_, p::call_method(&__k(42), S::relpath, Args::from([arcdirpath.clone(), root_dir.clone()])));
                }
                arcdirpath = p::f!('fin240_, p::call_method(&__k(42), S::normpath, Args::from([arcdirpath.clone()])));
                let mut it249_ =
                    p::f!('fin240_, p::iter(&p::f!('fin240_, p::builtins::sorted(Args::from([dirnames.clone()])))));
                'l251_: while let Some(t250_) = p::f!('fin240_, it249_.next()) {
                    name = t250_;
                    path =
                        p::f!('fin240_, p::call_method(&__k(42), S::join, Args::from([dirpath.clone(), name.clone()])));
                    arcname = p::f!('fin240_, p::call_method(&__k(42), S::join, Args::from([arcdirpath.clone(), name.clone()])));
                    p::f!('fin240_, p::call_method(&zf, S::write, Args::from([path.clone(), arcname.clone()])));
                    if !logger.is_none() {
                        p::f!('fin240_, p::call_method(&logger, S::info, Args::from([__k(111), path.clone()])));
                    }
                }
                let mut it252_ = p::f!('fin240_, p::iter(&filenames));
                'l254_: while let Some(t253_) = p::f!('fin240_, it252_.next()) {
                    name = t253_;
                    path =
                        p::f!('fin240_, p::call_method(&__k(42), S::join, Args::from([dirpath.clone(), name.clone()])));
                    path = p::f!('fin240_, p::call_method(&__k(42), S::normpath, Args::from([path.clone()])));
                    if p::f!('fin240_, p::truthy(&p::f!('fin240_, p::call_method(&__k(42), S::isfile, Args::from([path.clone()])))))
                    {
                        arcname = p::f!('fin240_, p::call_method(&__k(42), S::join, Args::from([arcdirpath.clone(), name.clone()])));
                        p::f!('fin240_, p::call_method(&zf, S::write, Args::from([path.clone(), arcname.clone()])));
                        if !logger.is_none() {
                            p::f!('fin240_, p::call_method(&logger, S::info, Args::from([__k(111), path.clone()])));
                        }
                    }
                }
            }
            #[allow(unreachable_code)]
            p::Flow::Done
        };
        match p::leave(&cm239_, f241_)? {
            p::Flow::Done => {}
            p::Flow::Raise(e) => {
                return Err(e);
            }
            #[allow(unreachable_patterns)]
            _ => {}
        }
    }
    if !root_dir.is_none() {
        zip_filename = p::call_method(&__k(42), S::abspath, Args::from([zip_filename.clone()]))?;
    }
    return Ok(zip_filename.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _make_zipfile__v(a: &mut [Val]) -> R {
    _make_zipfile(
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
static _make_zipfile__D: p::FnDef = p::FnDef {
    name: "_make_zipfile",
    qualname: "_make_zipfile",
    module: __NAME,
    params: &[
        (S::base_name, p::Kind::Normal),
        (S::base_dir, p::Kind::Normal),
        (S::verbose, p::Kind::Normal),
        (S::dry_run, p::Kind::Normal),
        (S::logger, p::Kind::Normal),
        (S::owner, p::Kind::Normal),
        (S::group, p::Kind::Normal),
        (S::root_dir, p::Kind::Normal),
    ],
};
pub fn _make_zipfile__f() -> Val {
    p::cached(&__G, 57, || {
        p::Func::plain(
            &_make_zipfile__D,
            _make_zipfile__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::Int(0i64),
                Val::Int(0i64),
                Val::None,
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}
pub fn get_archive_formats() -> R {
    let mut formats = Val::Unbound;
    formats = {
        let mut v262_: Vec<Val> = vec![];
        let mut it263_ = p::iter(&p::call_method(&__g(25)?, S::items, Args::default())?)?;
        while let Some(t264_) = it263_.next()? {
            let mut name = Val::Unbound;
            let mut registry = Val::Unbound;
            let [t265_, t266_] = p::unpack::<2>(&t264_)?;
            name = t265_;
            registry = t266_;
            v262_.push(Val::tuple([name.clone(), p::at(&registry, 2i64)?]));
        }
        Val::list(v262_)
    };
    p::call_method(&formats, S::sort, Args::default())?;
    return Ok(formats.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_archive_formats__v(a: &mut [Val]) -> R {
    get_archive_formats()
}
static get_archive_formats__D: p::FnDef =
    p::FnDef { name: "get_archive_formats", qualname: "get_archive_formats", module: __NAME, params: &[] };
pub fn get_archive_formats__f() -> Val {
    p::cached(&__G, 58, || p::Func::plain(&get_archive_formats__D, get_archive_formats__v, vec![]))
}
pub fn register_archive_format(mut name: Val, mut function: Val, mut extra_args: Val, mut description: Val) -> R {
    let mut element = Val::Unbound;
    if extra_args.is_none() {
        extra_args = Val::list(vec![]);
    }
    if !p::callable(&function) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([p::modulo(&__k(126), &function)?]))?);
            return Err(e);
        }
    }
    if !(p::is_a(&extra_args, T::Tuple) || p::is_a(&extra_args, T::List)) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(127)]))?);
            return Err(e);
        }
    }
    let mut it267_ = p::iter(&extra_args)?;
    'l269_: while let Some(t268_) = it267_.next()? {
        element = t268_;
        if (!(p::is_a(&element, T::Tuple) || p::is_a(&element, T::List)) || p::ne(p::len(&element)?, 2i64)?) {
            {
                let e = p::raised(p::construct(T::TypeError, Args::from([__k(128)]))?);
                return Err(e);
            }
        }
    }
    let t270_ = Val::tuple([function.clone(), extra_args.clone(), description.clone()]);
    p::setitem(&__g(25)?, &name, t270_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn register_archive_format__v(a: &mut [Val]) -> R {
    register_archive_format(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static register_archive_format__D: p::FnDef = p::FnDef {
    name: "register_archive_format",
    qualname: "register_archive_format",
    module: __NAME,
    params: &[
        (S::name, p::Kind::Normal),
        (S::function, p::Kind::Normal),
        (S::extra_args, p::Kind::Normal),
        (S::description, p::Kind::Normal),
    ],
};
pub fn register_archive_format__f() -> Val {
    p::cached(&__G, 59, || {
        p::Func::plain(
            &register_archive_format__D,
            register_archive_format__v,
            vec![Val::Unbound, Val::Unbound, Val::None, Val::str("")],
        )
    })
}
pub fn unregister_archive_format(mut name: Val) -> R {
    p::delitem(&__g(25)?, &name.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unregister_archive_format__v(a: &mut [Val]) -> R {
    unregister_archive_format(std::mem::take(&mut a[0]))
}
static unregister_archive_format__D: p::FnDef = p::FnDef {
    name: "unregister_archive_format",
    qualname: "unregister_archive_format",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal)],
};
pub fn unregister_archive_format__f() -> Val {
    p::cached(&__G, 60, || p::Func::plain(&unregister_archive_format__D, unregister_archive_format__v, vec![]))
}
pub fn make_archive(
    mut base_name: Val,
    mut format: Val,
    mut root_dir: Val,
    mut base_dir: Val,
    mut verbose: Val,
    mut dry_run: Val,
    mut owner: Val,
    mut group: Val,
    mut logger: Val,
) -> R {
    let mut format_info = Val::Unbound;
    let mut kwargs = Val::Unbound;
    let mut func = Val::Unbound;
    let mut arg = Val::Unbound;
    let mut val = Val::Unbound;
    let mut supports_root_dir = Val::Unbound;
    let mut save_cwd = Val::Unbound;
    let mut stmd = Val::Unbound;
    let mut filename = Val::Unbound;
    p::os::sys::audit(Args::from([__k(129), base_name.clone(), format.clone(), root_dir.clone(), base_dir.clone()]))?;
    let r272_: R<()> = 'try271_: {
        format_info = p::t!('try271_, p::getitem(&p::t!('try271_, __g(25)), &format));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r272_ {
        Ok(()) => {}
        Err(e273_) => {
            if e273_.is(T::KeyError) {
                {
                    let e = p::raised_from(
                        p::construct(T::ValueError, Args::from([p::modulo(&__k(130), &format)?]))?,
                        Val::None,
                    )
                    .during(&e273_);
                    return Err(e);
                }
            } else {
                return Err(e273_);
            }
        }
    }
    kwargs = {
        let mut d274_ = p::Dict::with_capacity(4);
        d274_.insert(__k(131), dry_run.clone())?;
        d274_.insert(__k(132), logger.clone())?;
        d274_.insert(__k(133), owner.clone())?;
        d274_.insert(__k(134), group.clone())?;
        Val::dict(d274_)
    };
    func = p::at(&format_info, 0i64)?;
    let mut it275_ = p::iter(&p::at(&format_info, 1i64)?)?;
    'l277_: while let Some(t276_) = it275_.next()? {
        let [t278_, t279_] = p::unpack::<2>(&t276_)?;
        arg = t278_;
        val = t279_;
        let t280_ = val.clone();
        p::setitem(&kwargs, &arg, t280_)?;
    }
    if base_dir.is_none() {
        base_dir = __k(110);
    }
    supports_root_dir = p::attr_or(&func, S::supports_root_dir, Val::Bool(false))?;
    save_cwd = Val::None;
    if !root_dir.is_none() {
        stmd = p::attr(&p::os::stat(Args::from([root_dir.clone()]))?, S::st_mode)?;
        if !p::truthy(&p::os::stat_::S_ISDIR(Args::from([stmd.clone()]))?)? {
            {
                let e =
                    p::raised(p::construct(T::NotADirectoryError, Args::from([__k(135), __k(136), root_dir.clone()]))?);
                return Err(e);
            }
        }
        if p::truthy(&supports_root_dir)? {
            base_name = p::os::fspath(Args::from([base_name.clone()]))?;
            let t281_ = root_dir.clone();
            p::setitem(&kwargs, &__k(137), t281_)?;
        } else {
            save_cwd = p::os::getcwd(Args::default())?;
            if !logger.is_none() {
                p::call_method(&logger, S::debug, Args::from([__k(138), root_dir.clone()]))?;
            }
            base_name = p::call_method(&__k(42), S::abspath, Args::from([base_name.clone()]))?;
            if !p::truthy(&dry_run)? {
                p::os::chdir(Args::from([root_dir.clone()]))?;
            }
        }
    }
    let f283_ = 'fin282_: {
        filename = p::f!('fin282_, p::call(&func, { let mut a284_ = Args::default(); a284_.push(base_name.clone()); a284_.push(base_dir.clone()); p::f!('fin282_, a284_.extend_kw(&kwargs)); a284_ }));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    if !save_cwd.is_none() {
        if !logger.is_none() {
            p::call_method(&logger, S::debug, Args::from([__k(139), save_cwd.clone()]))?;
        }
        p::os::chdir(Args::from([save_cwd.clone()]))?;
    }
    match f283_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    return Ok(filename.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn make_archive__v(a: &mut [Val]) -> R {
    make_archive(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
        std::mem::take(&mut a[5]),
        std::mem::take(&mut a[6]),
        std::mem::take(&mut a[7]),
        std::mem::take(&mut a[8]),
    )
}
static make_archive__D: p::FnDef = p::FnDef {
    name: "make_archive",
    qualname: "make_archive",
    module: __NAME,
    params: &[
        (S::base_name, p::Kind::Normal),
        (S::format, p::Kind::Normal),
        (S::root_dir, p::Kind::Normal),
        (S::base_dir, p::Kind::Normal),
        (S::verbose, p::Kind::Normal),
        (S::dry_run, p::Kind::Normal),
        (S::owner, p::Kind::Normal),
        (S::group, p::Kind::Normal),
        (S::logger, p::Kind::Normal),
    ],
};
pub fn make_archive__f() -> Val {
    p::cached(&__G, 61, || {
        p::Func::plain(
            &make_archive__D,
            make_archive__v,
            vec![
                Val::Unbound,
                Val::Unbound,
                Val::None,
                Val::None,
                Val::Int(0i64),
                Val::Int(0i64),
                Val::None,
                Val::None,
                Val::None,
            ],
        )
    })
}
pub fn get_unpack_formats() -> R {
    let mut formats = Val::Unbound;
    formats = {
        let mut v285_: Vec<Val> = vec![];
        let mut it286_ = p::iter(&p::call_method(&__g(26)?, S::items, Args::default())?)?;
        while let Some(t287_) = it286_.next()? {
            let mut name = Val::Unbound;
            let mut info = Val::Unbound;
            let [t288_, t289_] = p::unpack::<2>(&t287_)?;
            name = t288_;
            info = t289_;
            v285_.push(Val::tuple([name.clone(), p::at(&info, 0i64)?, p::at(&info, 3i64)?]));
        }
        Val::list(v285_)
    };
    p::call_method(&formats, S::sort, Args::default())?;
    return Ok(formats.clone());
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_unpack_formats__v(a: &mut [Val]) -> R {
    get_unpack_formats()
}
static get_unpack_formats__D: p::FnDef =
    p::FnDef { name: "get_unpack_formats", qualname: "get_unpack_formats", module: __NAME, params: &[] };
pub fn get_unpack_formats__f() -> Val {
    p::cached(&__G, 62, || p::Func::plain(&get_unpack_formats__D, get_unpack_formats__v, vec![]))
}
pub fn _check_unpack_options(mut extensions: Val, mut function: Val, mut extra_args: Val) -> R {
    let mut existing_extensions = Val::Unbound;
    let mut name = Val::Unbound;
    let mut info = Val::Unbound;
    let mut ext = Val::Unbound;
    let mut extension = Val::Unbound;
    let mut msg = Val::Unbound;
    existing_extensions = Val::dict(Default::default());
    let mut it290_ = p::iter(&p::call_method(&__g(26)?, S::items, Args::default())?)?;
    'l292_: while let Some(t291_) = it290_.next()? {
        let [t293_, t294_] = p::unpack::<2>(&t291_)?;
        name = t293_;
        info = t294_;
        let mut it295_ = p::iter(&p::at(&info, 0i64)?)?;
        'l297_: while let Some(t296_) = it295_.next()? {
            ext = t296_;
            let t298_ = name.clone();
            p::setitem(&existing_extensions, &ext, t298_)?;
        }
    }
    let mut it299_ = p::iter(&extensions)?;
    'l301_: while let Some(t300_) = it299_.next()? {
        extension = t300_;
        if p::contains(&existing_extensions, &extension)? {
            msg = __k(140);
            {
                let e = p::raised(p::call(
                    &__g(20)?,
                    Args::from([p::modulo(
                        &msg,
                        &Val::tuple([extension.clone(), p::getitem(&existing_extensions, &extension)?]),
                    )?]),
                )?);
                return Err(e);
            }
        }
    }
    if !p::callable(&function) {
        {
            let e = p::raised(p::construct(T::TypeError, Args::from([__k(141)]))?);
            return Err(e);
        }
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _check_unpack_options__v(a: &mut [Val]) -> R {
    _check_unpack_options(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _check_unpack_options__D: p::FnDef = p::FnDef {
    name: "_check_unpack_options",
    qualname: "_check_unpack_options",
    module: __NAME,
    params: &[(S::extensions, p::Kind::Normal), (S::function, p::Kind::Normal), (S::extra_args, p::Kind::Normal)],
};
pub fn _check_unpack_options__f() -> Val {
    p::cached(&__G, 63, || p::Func::plain(&_check_unpack_options__D, _check_unpack_options__v, vec![]))
}
pub fn register_unpack_format(
    mut name: Val,
    mut extensions: Val,
    mut function: Val,
    mut extra_args: Val,
    mut description: Val,
) -> R {
    if extra_args.is_none() {
        extra_args = Val::list(vec![]);
    }
    _check_unpack_options(extensions.clone(), function.clone(), extra_args.clone())?;
    let t302_ = Val::tuple([extensions.clone(), function.clone(), extra_args.clone(), description.clone()]);
    p::setitem(&__g(26)?, &name, t302_)?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn register_unpack_format__v(a: &mut [Val]) -> R {
    register_unpack_format(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
        std::mem::take(&mut a[4]),
    )
}
static register_unpack_format__D: p::FnDef = p::FnDef {
    name: "register_unpack_format",
    qualname: "register_unpack_format",
    module: __NAME,
    params: &[
        (S::name, p::Kind::Normal),
        (S::extensions, p::Kind::Normal),
        (S::function, p::Kind::Normal),
        (S::extra_args, p::Kind::Normal),
        (S::description, p::Kind::Normal),
    ],
};
pub fn register_unpack_format__f() -> Val {
    p::cached(&__G, 64, || {
        p::Func::plain(
            &register_unpack_format__D,
            register_unpack_format__v,
            vec![Val::Unbound, Val::Unbound, Val::Unbound, Val::None, Val::str("")],
        )
    })
}
pub fn unregister_unpack_format(mut name: Val) -> R {
    p::delitem(&__g(26)?, &name.clone())?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unregister_unpack_format__v(a: &mut [Val]) -> R {
    unregister_unpack_format(std::mem::take(&mut a[0]))
}
static unregister_unpack_format__D: p::FnDef = p::FnDef {
    name: "unregister_unpack_format",
    qualname: "unregister_unpack_format",
    module: __NAME,
    params: &[(S::name, p::Kind::Normal)],
};
pub fn unregister_unpack_format__f() -> Val {
    p::cached(&__G, 65, || p::Func::plain(&unregister_unpack_format__D, unregister_unpack_format__v, vec![]))
}
pub fn _ensure_directory(mut path: Val) -> R {
    let mut dirname = Val::Unbound;
    dirname = p::call_method(&__k(42), S::dirname, Args::from([path.clone()]))?;
    if !p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([dirname.clone()]))?)? {
        p::os::makedirs(Args::from([dirname.clone()]))?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _ensure_directory__v(a: &mut [Val]) -> R {
    _ensure_directory(std::mem::take(&mut a[0]))
}
static _ensure_directory__D: p::FnDef = p::FnDef {
    name: "_ensure_directory",
    qualname: "_ensure_directory",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal)],
};
pub fn _ensure_directory__f() -> Val {
    p::cached(&__G, 66, || p::Func::plain(&_ensure_directory__D, _ensure_directory__v, vec![]))
}
pub fn _unpack_zipfile(mut filename: Val, mut extract_dir: Val) -> R {
    let mut zip = Val::Unbound;
    crate::zipfile::__init()?;
    if !p::truthy(&crate::zipfile::is_zipfile(filename.clone())?)? {
        {
            let e = p::raised(p::call(&__g(19)?, Args::from([p::modulo(&__k(142), &filename)?]))?);
            return Err(e);
        }
    }
    let cm303_ = p::call(&crate::zipfile::g__ZipFile()?, Args::from([filename.clone()]))?;
    let t306_ = p::enter(&cm303_)?;
    let f305_ = 'fin304_: {
        zip = t306_;
        let t307_ = Val::Bool(true);
        p::f!('fin304_, p::set_attr(&zip, S::_ignore_invalid_names, t307_));
        p::f!('fin304_, p::call_method(&zip, S::extractall, Args::from([extract_dir.clone()])));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    match p::leave(&cm303_, f305_)? {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unpack_zipfile__v(a: &mut [Val]) -> R {
    _unpack_zipfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _unpack_zipfile__D: p::FnDef = p::FnDef {
    name: "_unpack_zipfile",
    qualname: "_unpack_zipfile",
    module: __NAME,
    params: &[(S::filename, p::Kind::Normal), (S::extract_dir, p::Kind::Normal)],
};
pub fn _unpack_zipfile__f() -> Val {
    p::cached(&__G, 67, || p::Func::plain(&_unpack_zipfile__D, _unpack_zipfile__v, vec![]))
}
pub fn _unpack_tarfile(mut filename: Val, mut extract_dir: Val, mut filter: Val) -> R {
    let mut tarobj = Val::Unbound;
    let r309_: R<()> = 'try308_: {
        tarobj = p::t!('try308_, p::call(&__k(105), Args::from([filename.clone()])));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r309_ {
        Ok(()) => {}
        Err(e310_) => {
            if e310_.matches(&__k(143))? {
                {
                    let e =
                        p::raised(p::call(&__g(19)?, Args::from([p::modulo(&__k(144), &filename)?]))?).during(&e310_);
                    return Err(e);
                }
            } else {
                return Err(e310_);
            }
        }
    }
    let f312_ = 'fin311_: {
        p::f!('fin311_, p::call_method(&tarobj, S::extractall, Args::from([extract_dir.clone()]).with(S::filter, filter.clone())));
        #[allow(unreachable_code)]
        p::Flow::Done
    };
    p::call_method(&tarobj, S::close, Args::default())?;
    match f312_ {
        p::Flow::Done => {}
        p::Flow::Raise(e) => {
            return Err(e);
        }
        #[allow(unreachable_patterns)]
        _ => {}
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _unpack_tarfile__v(a: &mut [Val]) -> R {
    _unpack_tarfile(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static _unpack_tarfile__D: p::FnDef = p::FnDef {
    name: "_unpack_tarfile",
    qualname: "_unpack_tarfile",
    module: __NAME,
    params: &[(S::filename, p::Kind::Normal), (S::extract_dir, p::Kind::Normal), (S::filter, p::Kind::KeywordOnly)],
};
pub fn _unpack_tarfile__f() -> Val {
    p::cached(&__G, 68, || {
        p::Func::plain(&_unpack_tarfile__D, _unpack_tarfile__v, vec![Val::Unbound, Val::Unbound, Val::None])
    })
}
pub fn _find_unpack_format(mut filename: Val) -> R {
    let mut name = Val::Unbound;
    let mut info = Val::Unbound;
    let mut extension = Val::Unbound;
    let mut it317_ = p::iter(&p::call_method(&__g(26)?, S::items, Args::default())?)?;
    'l319_: while let Some(t318_) = it317_.next()? {
        let [t320_, t321_] = p::unpack::<2>(&t318_)?;
        name = t320_;
        info = t321_;
        let mut it322_ = p::iter(&p::at(&info, 0i64)?)?;
        'l324_: while let Some(t323_) = it322_.next()? {
            extension = t323_;
            if p::truthy(&p::call_method(&filename, S::endswith, Args::from([extension.clone()]))?)? {
                return Ok(name.clone());
            }
        }
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _find_unpack_format__v(a: &mut [Val]) -> R {
    _find_unpack_format(std::mem::take(&mut a[0]))
}
static _find_unpack_format__D: p::FnDef = p::FnDef {
    name: "_find_unpack_format",
    qualname: "_find_unpack_format",
    module: __NAME,
    params: &[(S::filename, p::Kind::Normal)],
};
pub fn _find_unpack_format__f() -> Val {
    p::cached(&__G, 69, || p::Func::plain(&_find_unpack_format__D, _find_unpack_format__v, vec![]))
}
pub fn unpack_archive(mut filename: Val, mut extract_dir: Val, mut format: Val, mut filter: Val) -> R {
    let mut filter_kwargs = Val::Unbound;
    let mut format_info = Val::Unbound;
    let mut func = Val::Unbound;
    let mut kwargs = Val::Unbound;
    p::os::sys::audit(Args::from([__k(151), filename.clone(), extract_dir.clone(), format.clone()]))?;
    if extract_dir.is_none() {
        extract_dir = p::os::getcwd(Args::default())?;
    }
    extract_dir = p::os::fspath(Args::from([extract_dir.clone()]))?;
    filename = p::os::fspath(Args::from([filename.clone()]))?;
    if filter.is_none() {
        filter_kwargs = Val::dict(Default::default());
    } else {
        filter_kwargs = {
            let mut d325_ = p::Dict::with_capacity(1);
            d325_.insert(__k(152), filter.clone())?;
            Val::dict(d325_)
        };
    }
    if !format.is_none() {
        let r327_: R<()> = 'try326_: {
            format_info = p::t!('try326_, p::getitem(&p::t!('try326_, __g(26)), &format));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r327_ {
            Ok(()) => {}
            Err(e328_) => {
                if e328_.is(T::KeyError) {
                    {
                        let e = p::raised_from(
                            p::construct(
                                T::ValueError,
                                Args::from([p::call_method(&__k(153), S::format, Args::from([format.clone()]))?]),
                            )?,
                            Val::None,
                        )
                        .during(&e328_);
                        return Err(e);
                    }
                } else {
                    return Err(e328_);
                }
            }
        }
        func = p::at(&format_info, 1i64)?;
        p::call(&func, {
            let mut a329_ = Args::default();
            a329_.push(filename.clone());
            a329_.push(extract_dir.clone());
            a329_.extend_kw(&p::construct(T::Dict, Args::from([p::at(&format_info, 2i64)?]))?)?;
            a329_.extend_kw(&filter_kwargs)?;
            a329_
        })?;
    } else {
        format = _find_unpack_format(filename.clone())?;
        if format.is_none() {
            {
                let e = p::raised(p::call(
                    &__g(19)?,
                    Args::from([p::call_method(&__k(154), S::format, Args::from([filename.clone()]))?]),
                )?);
                return Err(e);
            }
        }
        func = p::at(&p::getitem(&__g(26)?, &format)?, 1i64)?;
        kwargs = p::bitor(
            &p::construct(T::Dict, Args::from([p::at(&p::getitem(&__g(26)?, &format)?, 2i64)?]))?,
            &filter_kwargs,
        )?;
        p::call(&func, {
            let mut a330_ = Args::default();
            a330_.push(filename.clone());
            a330_.push(extract_dir.clone());
            a330_.extend_kw(&kwargs)?;
            a330_
        })?;
    }
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn unpack_archive__v(a: &mut [Val]) -> R {
    unpack_archive(
        std::mem::take(&mut a[0]),
        std::mem::take(&mut a[1]),
        std::mem::take(&mut a[2]),
        std::mem::take(&mut a[3]),
    )
}
static unpack_archive__D: p::FnDef = p::FnDef {
    name: "unpack_archive",
    qualname: "unpack_archive",
    module: __NAME,
    params: &[
        (S::filename, p::Kind::Normal),
        (S::extract_dir, p::Kind::Normal),
        (S::format, p::Kind::Normal),
        (S::filter, p::Kind::KeywordOnly),
    ],
};
pub fn unpack_archive__f() -> Val {
    p::cached(&__G, 70, || {
        p::Func::plain(&unpack_archive__D, unpack_archive__v, vec![Val::Unbound, Val::None, Val::None, Val::None])
    })
}
pub fn disk_usage_334(mut path: Val) -> R {
    let mut st = Val::Unbound;
    let mut free = Val::Unbound;
    let mut total = Val::Unbound;
    let mut used = Val::Unbound;
    st = p::os::statvfs(Args::from([path.clone()]))?;
    free = p::mul(&p::attr(&st, S::f_bavail)?, &p::attr(&st, S::f_frsize)?)?;
    total = p::mul(&p::attr(&st, S::f_blocks)?, &p::attr(&st, S::f_frsize)?)?;
    used = p::mul(&p::sub(&p::attr(&st, S::f_blocks)?, &p::attr(&st, S::f_bfree)?)?, &p::attr(&st, S::f_frsize)?)?;
    return Ok(p::call(&__g(27)?, Args::from([total.clone(), used.clone(), free.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn disk_usage_334__v(a: &mut [Val]) -> R {
    disk_usage_334(std::mem::take(&mut a[0]))
}
static disk_usage_334__D: p::FnDef =
    p::FnDef { name: "disk_usage", qualname: "disk_usage", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn disk_usage_335(mut path: Val) -> R {
    let mut total = Val::Unbound;
    let mut free = Val::Unbound;
    let mut used = Val::Unbound;
    let t336_ = p::call_method(&__g(8)?, S::_getdiskusage, Args::from([path.clone()]))?;
    let [t337_, t338_] = p::unpack::<2>(&t336_)?;
    total = t337_;
    free = t338_;
    used = p::sub(&total, &free)?;
    return Ok(p::call(&__g(27)?, Args::from([total.clone(), used.clone(), free.clone()]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn disk_usage_335__v(a: &mut [Val]) -> R {
    disk_usage_335(std::mem::take(&mut a[0]))
}
static disk_usage_335__D: p::FnDef =
    p::FnDef { name: "disk_usage", qualname: "disk_usage", module: __NAME, params: &[(S::path, p::Kind::Normal)] };
pub fn chown(mut path: Val, mut user: Val, mut group: Val) -> R {
    let mut _user = Val::Unbound;
    let mut _group = Val::Unbound;
    p::os::sys::audit(Args::from([__k(161), path.clone(), user.clone(), group.clone()]))?;
    if (user.is_none() && group.is_none()) {
        {
            let e = p::raised(p::construct(T::ValueError, Args::from([__k(162)]))?);
            return Err(e);
        }
    }
    _user = user.clone();
    _group = group.clone();
    if user.is_none() {
        _user = Val::Int((-1i64));
    } else {
        if p::is_a(&user, T::Str) {
            _user = _get_uid(user.clone())?;
            if _user.is_none() {
                {
                    let e = p::raised(p::construct(
                        T::LookupError,
                        Args::from([p::call_method(&__k(163), S::format, Args::from([user.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
        }
    }
    if group.is_none() {
        _group = Val::Int((-1i64));
    } else {
        if !p::is_a(&group, T::Int) {
            _group = _get_gid(group.clone())?;
            if _group.is_none() {
                {
                    let e = p::raised(p::construct(
                        T::LookupError,
                        Args::from([p::call_method(&__k(164), S::format, Args::from([group.clone()]))?]),
                    )?);
                    return Err(e);
                }
            }
        }
    }
    p::call(&__k(165), Args::from([path.clone(), _user.clone(), _group.clone()]))?;
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn chown__v(a: &mut [Val]) -> R {
    chown(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static chown__D: p::FnDef = p::FnDef {
    name: "chown",
    qualname: "chown",
    module: __NAME,
    params: &[(S::path, p::Kind::Normal), (S::user, p::Kind::Normal), (S::group, p::Kind::Normal)],
};
pub fn chown__f() -> Val {
    p::cached(&__G, 71, || p::Func::plain(&chown__D, chown__v, vec![Val::Unbound, Val::None, Val::None]))
}
pub fn get_terminal_size(mut fallback: Val) -> R {
    let mut columns = Val::Unbound;
    let mut lines = Val::Unbound;
    let mut size = Val::Unbound;
    let r340_: R<()> = 'try339_: {
        columns = p::t!('try339_, p::builtins::to_int(&p::t!('try339_, p::getitem(&__k(166), &__k(167)))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r340_ {
        Ok(()) => {}
        Err(e341_) => {
            if (e341_.is(T::KeyError) || e341_.is(T::ValueError)) {
                columns = Val::Int(0i64);
            } else {
                return Err(e341_);
            }
        }
    }
    let r343_: R<()> = 'try342_: {
        lines = p::t!('try342_, p::builtins::to_int(&p::t!('try342_, p::getitem(&__k(166), &__k(168)))));
        #[allow(unreachable_code)]
        Ok(())
    };
    match r343_ {
        Ok(()) => {}
        Err(e344_) => {
            if (e344_.is(T::KeyError) || e344_.is(T::ValueError)) {
                lines = Val::Int(0i64);
            } else {
                return Err(e344_);
            }
        }
    }
    if (p::le(&columns, 0i64)? || p::le(&lines, 0i64)?) {
        let r346_: R<()> = 'try345_: {
            size = p::t!('try345_, p::os::get_terminal_size(Args::from([p::t!('try345_, p::call_method(&__k(169), S::fileno, Args::default()))])));
            #[allow(unreachable_code)]
            Ok(())
        };
        match r346_ {
            Ok(()) => {}
            Err(e347_) => {
                if (e347_.is(T::AttributeError) || e347_.is(T::ValueError) || e347_.is(T::OSError)) {
                    size = p::call(&__k(170), Args::from([fallback.clone()]))?;
                } else {
                    return Err(e347_);
                }
            }
        }
        if p::le(&columns, 0i64)? {
            columns = {
                let t348_ = p::attr(&size, S::columns)?;
                if !p::truthy(&t348_)? { p::at(&fallback, 0i64)? } else { t348_ }
            };
        }
        if p::le(&lines, 0i64)? {
            lines = {
                let t349_ = p::attr(&size, S::lines)?;
                if !p::truthy(&t349_)? { p::at(&fallback, 1i64)? } else { t349_ }
            };
        }
    }
    return Ok(p::call(&__k(170), Args::from([Val::tuple([columns.clone(), lines.clone()])]))?);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn get_terminal_size__v(a: &mut [Val]) -> R {
    get_terminal_size(std::mem::take(&mut a[0]))
}
static get_terminal_size__D: p::FnDef = p::FnDef {
    name: "get_terminal_size",
    qualname: "get_terminal_size",
    module: __NAME,
    params: &[(S::fallback, p::Kind::Normal)],
};
pub fn get_terminal_size__f() -> Val {
    p::cached(&__G, 72, || {
        p::Func::plain(
            &get_terminal_size__D,
            get_terminal_size__v,
            vec![Val::tuple([Val::Int(80i64), Val::Int(24i64)])],
        )
    })
}
pub fn _access_check(mut r#fn: Val, mut mode: Val) -> R {
    return Ok({
        let t351_ = p::call_method(&__k(42), S::exists, Args::from([r#fn.clone()]))?;
        if p::truthy(&t351_)? {
            {
                let t350_ = p::os::access(Args::from([r#fn.clone(), mode.clone()]))?;
                if p::truthy(&t350_)? {
                    Val::Bool(!p::truthy(&p::call_method(&__k(42), S::isdir, Args::from([r#fn.clone()]))?)?)
                } else {
                    t350_
                }
            }
        } else {
            t351_
        }
    });
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _access_check__v(a: &mut [Val]) -> R {
    _access_check(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _access_check__D: p::FnDef = p::FnDef {
    name: "_access_check",
    qualname: "_access_check",
    module: __NAME,
    params: &[(S::r#fn, p::Kind::Normal), (S::mode, p::Kind::Normal)],
};
pub fn _access_check__f() -> Val {
    p::cached(&__G, 73, || p::Func::plain(&_access_check__D, _access_check__v, vec![]))
}
pub fn _win_path_needs_curdir(mut cmd: Val, mut mode: Val) -> R {
    return Ok((if !!p::truthy(&p::bitand(&mode, &__k(171))?)? {
        p::call_method(
            &__g(9)?,
            S::NeedCurrentDirectoryForExePath,
            Args::from([p::os::fsdecode(Args::from([cmd.clone()]))?]),
        )?
    } else {
        Val::Bool(true)
    }));
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn _win_path_needs_curdir__v(a: &mut [Val]) -> R {
    _win_path_needs_curdir(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]))
}
static _win_path_needs_curdir__D: p::FnDef = p::FnDef {
    name: "_win_path_needs_curdir",
    qualname: "_win_path_needs_curdir",
    module: __NAME,
    params: &[(S::cmd, p::Kind::Normal), (S::mode, p::Kind::Normal)],
};
pub fn _win_path_needs_curdir__f() -> Val {
    p::cached(&__G, 74, || p::Func::plain(&_win_path_needs_curdir__D, _win_path_needs_curdir__v, vec![]))
}
pub fn which(mut cmd: Val, mut mode: Val, mut path: Val) -> R {
    let mut use_bytes = Val::Unbound;
    let mut dirname = Val::Unbound;
    let mut curdir = Val::Unbound;
    let mut pathext_source = Val::Unbound;
    let mut pathext = Val::Unbound;
    let mut files = Val::Unbound;
    let mut normcmd = Val::Unbound;
    let mut seen = Val::Unbound;
    let mut dir = Val::Unbound;
    let mut normdir = Val::Unbound;
    let mut thefile = Val::Unbound;
    let mut name = Val::Unbound;
    use_bytes = Val::Bool(p::is_a(&cmd, T::Bytes));
    let t353_ = p::call_method(&__k(42), S::split, Args::from([cmd.clone()]))?;
    let [t354_, t355_] = p::unpack::<2>(&t353_)?;
    dirname = t354_;
    cmd = t355_;
    if p::truthy(&dirname)? {
        path = Val::list(vec![dirname.clone()]);
    } else {
        if path.is_none() {
            path = p::call_method(&__k(166), S::get, Args::from([__k(173), Val::None]))?;
            if path.is_none() {
                let r357_: R<()> = 'try356_: {
                    path = p::t!('try356_, p::call(&__k(174), Args::from([__k(175)])));
                    #[allow(unreachable_code)]
                    Ok(())
                };
                match r357_ {
                    Ok(()) => {}
                    Err(e358_) => {
                        if (e358_.is(T::AttributeError) || e358_.is(T::ValueError)) {
                            path = __k(176);
                        } else {
                            return Err(e358_);
                        }
                    }
                }
            }
        }
        if !p::truthy(&path)? {
            return Ok(Val::None);
        }
        if p::truthy(&use_bytes)? {
            path = p::os::fsencode(Args::from([path.clone()]))?;
            path = p::call_method(&path, S::split, Args::from([p::os::fsencode(Args::from([__k(177)]))?]))?;
        } else {
            path = p::os::fsdecode(Args::from([path.clone()]))?;
            path = p::call_method(&path, S::split, Args::from([__k(177)]))?;
        }
        if (p::eq_str(&__k(4), "win32")? && p::truthy(&_win_path_needs_curdir(cmd.clone(), mode.clone())?)?) {
            curdir = __k(110);
            if p::truthy(&use_bytes)? {
                curdir = p::os::fsencode(Args::from([curdir.clone()]))?;
            }
            p::call_method(&path, S::insert, Args::from([Val::Int(0i64), curdir.clone()]))?;
        }
    }
    if p::eq_str(&__k(4), "win32")? {
        pathext_source = {
            let t359_ = p::os::getenv(Args::from([__k(178)]))?;
            if !p::truthy(&t359_)? { __g(13)? } else { t359_ }
        };
        pathext = p::call_method(&pathext_source, S::split, Args::from([__k(177)]))?;
        pathext = {
            let mut v360_: Vec<Val> = vec![];
            let mut it361_ = p::iter(&pathext)?;
            while let Some(t362_) = it361_.next()? {
                let mut ext = Val::Unbound;
                ext = t362_;
                if !p::truthy(&ext)? {
                    continue;
                }
                v360_.push(p::call_method(&ext, S::rstrip, Args::from([__k(101)]))?);
            }
            Val::list(v360_)
        };
        if p::truthy(&use_bytes)? {
            pathext = {
                let mut v363_: Vec<Val> = vec![];
                let mut it364_ = p::iter(&pathext)?;
                while let Some(t365_) = it364_.next()? {
                    let mut ext = Val::Unbound;
                    ext = t365_;
                    v363_.push(p::os::fsencode(Args::from([ext.clone()]))?);
                }
                Val::list(v363_)
            };
        }
        files = {
            let mut v366_: Vec<Val> = vec![];
            let mut it367_ = p::iter(&pathext)?;
            while let Some(t368_) = it367_.next()? {
                let mut ext = Val::Unbound;
                ext = t368_;
                v366_.push(p::add(&cmd, &ext)?);
            }
            Val::list(v366_)
        };
        normcmd = p::call_method(&cmd, S::upper, Args::default())?;
        if (!p::truthy(&p::bitand(&mode, &__k(171))?)?
            || 'any370_: {
                let mut it371_ = p::iter(&pathext)?;
                while let Some(t372_) = it371_.next()? {
                    let mut ext = Val::Unbound;
                    ext = t372_;
                    if p::truthy(&p::call_method(
                        &normcmd,
                        S::endswith,
                        Args::from([p::call_method(&ext, S::upper, Args::default())?]),
                    )?)? {
                        break 'any370_ true;
                    }
                }
                false
            })
        {
            p::call_method(&files, S::insert, Args::from([Val::Int(0i64), cmd.clone()]))?;
        }
    } else {
        files = Val::list(vec![cmd.clone()]);
    }
    seen = Val::set(Default::default());
    let mut it373_ = p::iter(&path)?;
    'l375_: while let Some(t374_) = it373_.next()? {
        dir = t374_;
        normdir = p::call_method(&__k(42), S::normcase, Args::from([dir.clone()]))?;
        if !p::contains(&seen, &normdir)? {
            p::call_method(&seen, S::add, Args::from([normdir.clone()]))?;
            let mut it376_ = p::iter(&files)?;
            'l378_: while let Some(t377_) = it376_.next()? {
                thefile = t377_;
                name = p::call_method(&__k(42), S::join, Args::from([dir.clone(), thefile.clone()]))?;
                if p::truthy(&_access_check(name.clone(), mode.clone())?)? {
                    return Ok(name.clone());
                }
            }
        }
    }
    return Ok(Val::None);
    #[allow(unreachable_code)]
    Ok(Val::None)
}
fn which__v(a: &mut [Val]) -> R {
    which(std::mem::take(&mut a[0]), std::mem::take(&mut a[1]), std::mem::take(&mut a[2]))
}
static which__D: p::FnDef = p::FnDef {
    name: "which",
    qualname: "which",
    module: __NAME,
    params: &[(S::cmd, p::Kind::Normal), (S::mode, p::Kind::Normal), (S::path, p::Kind::Normal)],
};
pub fn which__f() -> Val {
    p::cached(&__G, 76, || {
        p::Func::plain(&which__D, which__v, vec![Val::Unbound, __g(75).unwrap_or_default(), Val::None])
    })
}

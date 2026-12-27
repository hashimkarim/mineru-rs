//! `os`, `sys`, `errno`, `stat` and `platform`, for Linux.

use crate::*;
use std::cell::RefCell;
use std::ffi::OsStr;
use std::fs;
use std::os::fd::{AsRawFd, FromRawFd, IntoRawFd};
use std::os::unix::ffi::OsStrExt;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt, PermissionsExt};
use std::path::PathBuf;
use std::rc::Rc;

thread_local! {
    static ENVIRON: Val = Val::dict({
        let mut d = Dict::default();
        for (k, v) in std::env::vars_os() {
            let _ = d.insert(Val::str(k.to_string_lossy()), Val::str(v.to_string_lossy()));
        }
        d
    });
    static MODULES: RefCell<Vec<(&'static str, fn() -> Val)>> = const { RefCell::new(vec![]) };
    static ARGV: Val = Val::list(std::env::args().map(Val::str).collect());
}

/// Makes a translated module known by name, for `os.path` and `sys.modules`.
pub fn register(name: &'static str, module: fn() -> Val) {
    MODULES.with(|m| {
        let mut m = m.borrow_mut();
        if !m.iter().any(|(n, _)| *n == name) {
            m.push((name, module));
        }
    });
}

pub fn registered(name: &str) -> Option<Val> {
    let f = MODULES.with(|m| m.borrow().iter().find(|(n, _)| *n == name).map(|(_, f)| *f))?;
    Some(f())
}

/// `os.fspath`
pub fn path_val(v: &Val) -> R<Val> {
    match v.plain() {
        p @ (Val::Str(_) | Val::Bytes(_)) => Ok(p),
        _ => match lookup(v, S::__fspath__)? {
            Some(f) => call0(&f),
            None => raise(T::TypeError, format!("expected str, bytes or os.PathLike object, not {}", type_name(v))),
        },
    }
}

pub fn path_of(v: &Val) -> R<PathBuf> {
    Ok(match path_val(v)? {
        Val::Str(s) => {
            if s.contains('\0') {
                return raise(T::ValueError, "embedded null byte");
            }
            PathBuf::from(OsStr::from_bytes(&codecs::encode(&s, "utf-8", "surrogateescape")?))
        }
        v => PathBuf::from(OsStr::from_bytes(&buffer(&v).unwrap_or_default())),
    })
}

fn text_of(p: &OsStr) -> R {
    codecs::decode(p.as_bytes(), "utf-8", "surrogateescape").map(Val::str)
}

fn check<V>(r: std::io::Result<V>, path: &Val) -> R<V> {
    r.map_err(|e| {
        let shown = path_val(path).ok().and_then(|p| str(&p).ok()).map(|s| s.to_string());
        io::os_error(&e, shown.as_deref())
    })
}

/// A call of the C library: fails with `errno` if the result is negative.
fn sys_call(r: i32, path: &Val) -> R<i32> {
    if r < 0 { check(Err(std::io::Error::last_os_error()), path) } else { Ok(r) }
}

fn c_path(v: &Val) -> R<std::ffi::CString> {
    let p = path_of(v)?;
    std::ffi::CString::new(p.as_os_str().as_bytes()).map_err(|_| exc(T::ValueError, "embedded null byte"))
}

fn stat_result(m: &fs::Metadata) -> R {
    let mut d = Dict::default();
    let time = |s: i64, n: i64| Val::Float(s as f64 + 1e-9 * n as f64);
    let ns = |s: i64, n: i64| Val::Int(s * 1_000_000_000 + n);
    for (k, v) in [
        ("st_mode", (m.mode() as i64).into()),
        ("st_ino", m.ino().into()),
        ("st_dev", m.dev().into()),
        ("st_nlink", m.nlink().into()),
        ("st_uid", (m.uid() as i64).into()),
        ("st_gid", (m.gid() as i64).into()),
        ("st_size", m.size().into()),
        ("st_atime", time(m.atime(), m.atime_nsec())),
        ("st_mtime", time(m.mtime(), m.mtime_nsec())),
        ("st_ctime", time(m.ctime(), m.ctime_nsec())),
        ("st_atime_ns", ns(m.atime(), m.atime_nsec())),
        ("st_mtime_ns", ns(m.mtime(), m.mtime_nsec())),
        ("st_ctime_ns", ns(m.ctime(), m.ctime_nsec())),
    ] {
        d.insert(Val::str(k), v)?;
    }
    Ok(namespace(d))
}

fn no_follow(args: &mut Args) -> R<bool> {
    Ok(match args.take(S::follow_symlinks) {
        Some(v) => !truthy(&v)?,
        None => false,
    })
}

pub fn stat(mut args: Args) -> R {
    let link = no_follow(&mut args)?;
    let v = &args.pos[0];
    if let Val::Int(fd) = v {
        return fstat(Args::from([Val::Int(*fd)]));
    }
    let p = path_of(v)?;
    stat_result(&check(if link { fs::symlink_metadata(&p) } else { fs::metadata(&p) }, v)?)
}
pub fn lstat(args: Args) -> R {
    stat_result(&check(fs::symlink_metadata(path_of(&args.pos[0])?), &args.pos[0])?)
}
pub fn fstat(args: Args) -> R {
    // The descriptor stays with its owner.
    let f = std::mem::ManuallyDrop::new(unsafe { fs::File::from_raw_fd(index_of(&args.pos[0])? as i32) });
    stat_result(&f.metadata().map_err(|e| io::os_error(&e, None))?)
}
pub fn fspath(args: Args) -> R {
    path_val(&args.pos[0])
}
pub fn fsencode(args: Args) -> R {
    Ok(match path_val(&args.pos[0])? {
        Val::Str(s) => Val::bytes(codecs::encode(&s, "utf-8", "surrogateescape")?),
        v => v,
    })
}
pub fn fsdecode(args: Args) -> R {
    match path_val(&args.pos[0])? {
        v @ Val::Str(_) => Ok(v),
        v => codecs::decode(&buffer(&v).unwrap_or_default(), "utf-8", "surrogateescape").map(Val::str),
    }
}
/// `posixpath.normpath`
pub fn _path_normpath(args: Args) -> R {
    let v = path_val(&args.pos[0])?;
    let b = match &v {
        Val::Str(s) => s.as_bytes().to_vec(),
        v => buffer(v).unwrap_or_default().into_owned(),
    };
    let lead = b.iter().take_while(|c| **c == b'/').count();
    let lead = if lead == 2 { 2 } else { lead.min(1) };
    let mut parts: Vec<&[u8]> = vec![];
    for p in b.split(|c| *c == b'/') {
        match p {
            b"" | b"." => {}
            b".." if lead > 0 && parts.is_empty() => {}
            b".." if !parts.is_empty() && *parts[parts.len() - 1] != *b".." => {
                parts.pop();
            }
            p => parts.push(p),
        }
    }
    let mut out = vec![b'/'; lead];
    out.extend(parts.join(&b'/'));
    if out.is_empty() {
        out.push(b'.');
    }
    Ok(match v {
        Val::Str(_) => Val::str(String::from_utf8_lossy(&out).into_owned()),
        _ => Val::bytes(out),
    })
}
pub fn getcwd(_: Args) -> R {
    text_of(std::env::current_dir().map_err(|e| io::os_error(&e, None))?.as_os_str())
}
pub fn getcwdb(_: Args) -> R {
    Ok(Val::bytes(std::env::current_dir().map_err(|e| io::os_error(&e, None))?.as_os_str().as_bytes()))
}
pub fn chdir(args: Args) -> R {
    check(std::env::set_current_dir(path_of(&args.pos[0])?), &args.pos[0]).map(|_| Val::None)
}
pub fn listdir(args: Args) -> R {
    let v = args.pos.first().cloned().unwrap_or_else(|| Val::str("."));
    let mut out = vec![];
    for e in check(fs::read_dir(path_of(&v)?), &v)? {
        out.push(text_of(&check(e, &v)?.file_name())?);
    }
    Ok(Val::list(out))
}

struct DirEntry {
    name: Val,
    path: Val,
    entry: fs::DirEntry,
}

impl Native for DirEntry {
    fn class(&self) -> Rc<Class> {
        thread_class!("DirEntry", "posix")
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::name => Some(self.name.clone()),
            S::path => Some(self.path.clone()),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["is_dir", "is_file", "is_symlink", "stat", "inode"]
    }
    fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let link = no_follow(args)?;
        let meta = || if link { fs::symlink_metadata(self.entry.path()) } else { fs::metadata(self.entry.path()) };
        Ok(Some(match name {
            S::is_dir => Val::Bool(meta().is_ok_and(|m| m.is_dir())),
            S::is_file => Val::Bool(meta().is_ok_and(|m| m.is_file())),
            S::is_symlink => Val::Bool(self.entry.file_type().is_ok_and(|t| t.is_symlink())),
            S::stat => stat_result(&check(meta(), &self.path)?)?,
            S::__fspath__ => self.path.clone(),
            _ => return Ok(None),
        }))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<DirEntry {}>", repr(&self.name)?))
    }
}

struct Scan(RefCell<It>);

impl Native for Scan {
    fn class(&self) -> Rc<Class> {
        thread_class!("ScandirIterator", "posix")
    }
    fn iter(&self, this: &Val) -> R<It> {
        Ok(It::Object(this.clone()))
    }
    fn iterates(&self) -> bool {
        true
    }
    fn next(&self) -> Option<R<Option<Val>>> {
        Some(self.0.borrow_mut().next())
    }
    fn call_method(&self, _: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok((name == S::close).then_some(Val::None))
    }
    fn repr(&self) -> R<String> {
        Ok("<posix.ScandirIterator object at 0x7f0000000000>".into())
    }
}

pub fn scandir(args: Args) -> R {
    let v = match args.pos.first() {
        Some(v) if !v.is_none() => path_val(v)?,
        _ => Val::str("."),
    };
    let base = str(&v)?;
    let mut out = vec![];
    for e in check(fs::read_dir(path_of(&v)?), &v)? {
        let entry = check(e, &v)?;
        let name = text_of(&entry.file_name())?;
        let path = Val::str(if base.ends_with('/') {
            format!("{base}{}", str(&name)?)
        } else {
            format!("{base}/{}", str(&name)?)
        });
        out.push(Val::native(DirEntry { name, path, entry }));
    }
    Ok(Val::native(Scan(RefCell::new(It::Owned(out.into_iter())))))
}

pub fn walk(args: Args) -> R {
    let [top, topdown, _, links] = args.bind("walk", ["top", "topdown", "onerror", "followlinks"], 1)?;
    let down = matches!(topdown, Val::Unbound) || truthy(&topdown)?;
    let links = !matches!(links, Val::Unbound) && truthy(&links)?;
    fn below(dir: &Val, down: bool, links: bool, out: &mut Vec<Val>) -> R<()> {
        let Ok(entries) = fs::read_dir(path_of(dir)?) else { return Ok(()) };
        let (mut dirs, mut files, mut into) = (vec![], vec![], vec![]);
        for e in entries.flatten() {
            let name = text_of(&e.file_name())?;
            if e.path().is_dir() {
                if links || !e.path().is_symlink() {
                    into.push(name.clone());
                }
                dirs.push(name);
            } else {
                files.push(name);
            }
        }
        let this = Val::tuple([dir.clone(), Val::list(dirs), Val::list(files)]);
        if down {
            out.push(this.clone());
        }
        let base = str(dir)?;
        for n in into {
            below(
                &Val::str(if base.ends_with('/') {
                    format!("{base}{}", str(&n)?)
                } else {
                    format!("{base}/{}", str(&n)?)
                }),
                down,
                links,
                out,
            )?;
        }
        if !down {
            out.push(this);
        }
        Ok(())
    }
    let mut out = vec![];
    below(&path_val(&top)?, down, links, &mut out)?;
    Ok(Val::iter(It::Owned(out.into_iter())))
}

pub fn mkdir(args: Args) -> R {
    let [p, mode] = args.bind("mkdir", ["path", "mode"], 1)?;
    let mode = if matches!(mode, Val::Unbound) { 0o777 } else { index_of(&mode)? as u32 };
    sys_call(unsafe { libc::mkdir(c_path(&p)?.as_ptr(), mode) }, &p).map(|_| Val::None)
}
pub fn makedirs(args: Args) -> R {
    let [p, _, exist] = args.bind("makedirs", ["name", "mode", "exist_ok"], 1)?;
    let path = path_of(&p)?;
    if path.is_dir() && (matches!(exist, Val::Unbound) || !truthy(&exist)?) {
        return check(Err(std::io::Error::from_raw_os_error(libc::EEXIST)), &p);
    }
    check(fs::create_dir_all(path), &p).map(|_| Val::None)
}
pub fn rmdir(args: Args) -> R {
    check(fs::remove_dir(path_of(&args.pos[0])?), &args.pos[0]).map(|_| Val::None)
}
pub fn unlink(args: Args) -> R {
    check(fs::remove_file(path_of(&args.pos[0])?), &args.pos[0]).map(|_| Val::None)
}
pub fn rename(args: Args) -> R {
    check(fs::rename(path_of(&args.pos[0])?, path_of(&args.pos[1])?), &args.pos[0]).map(|_| Val::None)
}
pub fn symlink(args: Args) -> R {
    check(std::os::unix::fs::symlink(path_of(&args.pos[0])?, path_of(&args.pos[1])?), &args.pos[0]).map(|_| Val::None)
}
pub fn link(args: Args) -> R {
    check(fs::hard_link(path_of(&args.pos[0])?, path_of(&args.pos[1])?), &args.pos[0]).map(|_| Val::None)
}
pub fn readlink(args: Args) -> R {
    text_of(check(fs::read_link(path_of(&args.pos[0])?), &args.pos[0])?.as_os_str())
}
pub fn chmod(args: Args) -> R {
    let mode = index_of(&args.pos[1])? as u32;
    check(fs::set_permissions(path_of(&args.pos[0])?, fs::Permissions::from_mode(mode)), &args.pos[0])
        .map(|_| Val::None)
}
pub fn access(args: Args) -> R {
    let mode = index_of(&args.pos[1])? as i32;
    Ok(Val::Bool(unsafe { libc::access(c_path(&args.pos[0])?.as_ptr(), mode) } == 0))
}
pub fn utime(mut args: Args) -> R {
    let ns = args.take(S::ns);
    let times = match (ns, args.pos.get(1)) {
        (Some(ns), _) => {
            let v = to_vec(&ns)?;
            Some([index_of(&v[0])?, index_of(&v[1])?])
        }
        (_, Some(t)) if !t.is_none() => {
            let v = to_vec(t)?;
            Some([(builtins::to_f64(&v[0])? * 1e9) as i64, (builtins::to_f64(&v[1])? * 1e9) as i64])
        }
        _ => None,
    };
    let spec = times.map(|t| {
        t.map(|n| libc::timespec { tv_sec: n.div_euclid(1_000_000_000), tv_nsec: n.rem_euclid(1_000_000_000) })
    });
    let r = unsafe {
        libc::utimensat(
            libc::AT_FDCWD,
            c_path(&args.pos[0])?.as_ptr(),
            spec.as_ref().map_or(std::ptr::null(), |s| s.as_ptr()),
            0,
        )
    };
    sys_call(r, &args.pos[0]).map(|_| Val::None)
}
/// Of a descriptor or of a path.
pub fn statvfs(args: Args) -> R {
    let mut s: libc::statvfs = unsafe { std::mem::zeroed() };
    sys_call(unsafe { libc::statvfs(c_path(&args.pos[0])?.as_ptr(), &mut s) }, &args.pos[0])?;
    let mut d = Dict::default();
    for (k, v) in [
        ("f_bsize", s.f_bsize),
        ("f_frsize", s.f_frsize),
        ("f_blocks", s.f_blocks),
        ("f_bfree", s.f_bfree),
        ("f_bavail", s.f_bavail),
    ] {
        d.insert(Val::str(k), v.into())?;
    }
    Ok(namespace(d))
}

pub fn open(args: Args) -> R {
    let [p, flags, mode, _] = args.bind("open", ["path", "flags", "mode", "dir_fd"], 2)?;
    let mode = if matches!(mode, Val::Unbound) { 0o777 } else { index_of(&mode)? as libc::c_uint };
    sys_call(unsafe { libc::open(c_path(&p)?.as_ptr(), index_of(&flags)? as i32 | libc::O_CLOEXEC, mode) }, &p)
        .map(|n| n.into())
}
pub fn close(args: Args) -> R {
    sys_call(unsafe { libc::close(index_of(&args.pos[0])? as i32) }, &Val::None).map(|_| Val::None)
}
pub fn write(args: Args) -> R {
    use std::io::Write;
    let mut f = std::mem::ManuallyDrop::new(unsafe { fs::File::from_raw_fd(index_of(&args.pos[0])? as i32) });
    let n = f.write(&buffer(&args.pos[1]).unwrap_or_default()).map_err(|e| io::os_error(&e, None))?;
    Ok(n.into())
}
pub fn read(args: Args) -> R {
    use std::io::Read;
    let mut f = std::mem::ManuallyDrop::new(unsafe { fs::File::from_raw_fd(index_of(&args.pos[0])? as i32) });
    let mut out = vec![0; index_of(&args.pos[1])?.max(0) as usize];
    let n = f.read(&mut out).map_err(|e| io::os_error(&e, None))?;
    out.truncate(n);
    Ok(Val::bytes(out))
}
pub fn lseek(args: Args) -> R {
    let n =
        unsafe { libc::lseek(index_of(&args.pos[0])? as i32, index_of(&args.pos[1])?, index_of(&args.pos[2])? as i32) };
    sys_call(n.min(0) as i32, &Val::None)?;
    Ok(n.into())
}
pub fn fsync(args: Args) -> R {
    sys_call(unsafe { libc::fsync(index_of(&args.pos[0])? as i32) }, &Val::None).map(|_| Val::None)
}
/// A new file with this mode, for `tempfile`: its descriptor.
pub fn create_new(p: &std::path::Path, mode: u32) -> std::io::Result<i32> {
    fs::OpenOptions::new().read(true).write(true).create_new(true).mode(mode).open(p).map(|f| f.into_raw_fd())
}

pub fn getenv(args: Args) -> R {
    let [k, default] = args.bind("getenv", ["key", "default"], 1)?;
    let Val::Dict(d) = ENVIRON.with(Val::clone) else { return Ok(Val::None) };
    let found = d.map.borrow().get(&k)?.cloned();
    Ok(found.unwrap_or(if matches!(default, Val::Unbound) { Val::None } else { default }))
}
pub fn putenv(args: Args) -> R {
    // SAFETY: programs set variables before they start threads.
    unsafe { std::env::set_var(&*str(&args.pos[0])?, &*str(&args.pos[1])?) };
    Ok(Val::None)
}
pub fn getpid(_: Args) -> R {
    Ok((std::process::id() as i64).into())
}
pub fn getppid(_: Args) -> R {
    Ok((std::os::unix::process::parent_id() as i64).into())
}
pub fn getuid(_: Args) -> R {
    Ok((unsafe { libc::getuid() } as i64).into())
}
pub fn cpu_count(_: Args) -> R {
    let n = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
    Ok(if n > 0 { n.into() } else { Val::None })
}
pub fn sched_getaffinity(_: Args) -> R {
    let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
    unsafe { libc::sched_getaffinity(0, size_of::<libc::cpu_set_t>(), &mut set) };
    Ok(Val::set(Set::from_vals(
        (0..libc::CPU_SETSIZE as usize).filter(|i| unsafe { libc::CPU_ISSET(*i, &set) }).map(Val::from),
    )?))
}
pub fn urandom(args: Args) -> R {
    let mut out = vec![0u8; index_of(&args.pos[0])?.max(0) as usize];
    for part in out.chunks_mut(256) {
        unsafe { libc::getrandom(part.as_mut_ptr().cast(), part.len(), 0) };
    }
    Ok(Val::bytes(out))
}
pub fn kill(args: Args) -> R {
    sys_call(unsafe { libc::kill(index_of(&args.pos[0])? as i32, index_of(&args.pos[1])? as i32) }, &Val::None)
        .map(|_| Val::None)
}
pub fn _exit(args: Args) -> R {
    std::process::exit(index_of(&args.pos[0])? as i32)
}
pub fn isatty(args: Args) -> R {
    Ok(Val::Bool(unsafe { libc::isatty(index_of(&args.pos[0])? as i32) } == 1))
}
pub fn get_terminal_size(_: Args) -> R {
    let mut w: libc::winsize = unsafe { std::mem::zeroed() };
    if unsafe { libc::ioctl(std::io::stdout().as_raw_fd(), libc::TIOCGWINSZ, &mut w) } != 0 {
        return Err(io::os_error(&std::io::Error::last_os_error(), None));
    }
    Ok(Val::tuple([(w.ws_col as i64).into(), (w.ws_row as i64).into()]))
}

fn os_others(name: Sym) -> Option<Val> {
    let int = |n: i32| Some(Val::Int(n as i64));
    match &*name.name() {
        "environ" => Some(ENVIRON.with(Val::clone)),
        "path" => registered("posixpath"),
        "name" => Some(Val::str("posix")),
        "sep" => Some(Val::str("/")),
        "linesep" => Some(Val::str("\n")),
        "pathsep" => Some(Val::str(":")),
        "curdir" => Some(Val::str(".")),
        "pardir" => Some(Val::str("..")),
        "extsep" => Some(Val::str(".")),
        "altsep" => Some(Val::None),
        "defpath" => Some(Val::str("/bin:/usr/bin")),
        "devnull" => Some(Val::str("/dev/null")),
        "error" => Some(tval(T::OSError)),
        "PathLike" => Some(Val::Class(thread_class!("PathLike", "os"))),
        "DirEntry" => Some(Val::Class(thread_class!("DirEntry", "posix"))),
        "stat_result" => Some(Val::Class(thread_class!("SimpleNamespace", "types"))),
        "supports_dir_fd" | "supports_fd" | "supports_follow_symlinks" => Some(Val::set(Set::new())),
        "F_OK" => int(0),
        "X_OK" => int(1),
        "W_OK" => int(2),
        "R_OK" => int(4),
        "SEEK_SET" => int(0),
        "SEEK_CUR" => int(1),
        "SEEK_END" => int(2),
        "O_RDONLY" => int(libc::O_RDONLY),
        "O_WRONLY" => int(libc::O_WRONLY),
        "O_RDWR" => int(libc::O_RDWR),
        "O_CREAT" => int(libc::O_CREAT),
        "O_EXCL" => int(libc::O_EXCL),
        "O_TRUNC" => int(libc::O_TRUNC),
        "O_APPEND" => int(libc::O_APPEND),
        "O_NOFOLLOW" => int(libc::O_NOFOLLOW),
        "O_NONBLOCK" => int(libc::O_NONBLOCK),
        "O_DIRECTORY" => int(libc::O_DIRECTORY),
        "O_CLOEXEC" => int(libc::O_CLOEXEC),
        _ => None,
    }
}

native_module!("os"; stat, _path_normpath, lstat, fstat, fspath, fsencode, fsdecode, getcwd, getcwdb, chdir, listdir, scandir, walk, mkdir, makedirs, rmdir, unlink, unlink as remove, rename, rename as replace, symlink, link, readlink,
    chmod, access, utime, statvfs, open, close, write, read, lseek, fsync, getenv, putenv, getpid, getppid, getuid, cpu_count, sched_getaffinity, urandom, kill, _exit, isatty, get_terminal_size => os_others);

pub mod sys {
    use super::*;

    pub fn exit(args: Args) -> R {
        let e = construct(T::SystemExit, args)?;
        Err(raised(e))
    }
    pub fn intern(args: Args) -> R {
        Ok(args.pos[0].clone())
    }
    pub fn getdefaultencoding(_: Args) -> R {
        Ok(Val::str("utf-8"))
    }
    pub fn getfilesystemencoding(_: Args) -> R {
        Ok(Val::str("utf-8"))
    }
    pub fn getrecursionlimit(_: Args) -> R {
        Ok(Val::Int(1000))
    }
    pub fn setrecursionlimit(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn audit(_: Args) -> R {
        Ok(Val::None)
    }
    pub fn getsizeof(args: Args) -> R {
        Ok(match &args.pos[0] {
            Val::Str(s) => (49 + s.len()).into(),
            v => buffer(v).map_or(Val::Int(56), |b| (33 + b.len()).into()),
        })
    }
    pub fn exc_info(_: Args) -> R {
        Ok(Val::tuple([Val::None, Val::None, Val::None]))
    }

    struct Loaded;

    impl Native for Loaded {
        fn class(&self) -> Rc<Class> {
            cls(T::Dict)
        }
        fn getitem(&self, key: &Val) -> R {
            match registered(&*str(key)?) {
                Some(m) => Ok(m),
                None => key_error(key),
            }
        }
        fn contains(&self, _: &Val, item: &Val) -> R<bool> {
            Ok(registered(&*str(item)?).is_some())
        }
        fn call_method(&self, _: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
            Ok(match name {
                S::get => Some(
                    registered(&*str(&args.pos[0])?).unwrap_or_else(|| args.pos.get(1).cloned().unwrap_or(Val::None)),
                ),
                _ => None,
            })
        }
        fn repr(&self) -> R<String> {
            Ok("{...}".into())
        }
    }

    fn others(name: Sym) -> Option<Val> {
        let space = |items: &[(&str, Val)]| {
            let mut d = Dict::default();
            for (k, v) in items {
                let _ = d.insert(Val::str(*k), v.clone());
            }
            Some(namespace(d))
        };
        match &*name.name() {
            "modules" => Some(Val::native(Loaded)),
            "argv" => Some(ARGV.with(Val::clone)),
            "platform" => Some(Val::str("linux")),
            "maxsize" => Some(Val::Int(i64::MAX)),
            "maxunicode" => Some(Val::Int(0x10FFFF)),
            "byteorder" => Some(Val::str("little")),
            "version" => Some(Val::str("3.12.16")),
            "version_info" => Some(Val::tuple([3.into(), 12.into(), 16.into(), Val::str("final"), 0.into()])),
            "stdout" | "__stdout__" => Some(io::std_stream(1)),
            "stderr" | "__stderr__" => Some(io::std_stream(2)),
            "executable" => std::env::current_exe().ok().map(|p| Val::str(p.to_string_lossy())),
            "flags" => space(&[
                ("optimize", 0.into()),
                ("dev_mode", Val::Bool(false)),
                ("utf8_mode", 1.into()),
                ("verbose", 0.into()),
            ]),
            "hash_info" => space(&[
                ("modulus", Val::Int((1 << 61) - 1)),
                ("inf", Val::Int(314159)),
                ("nan", 0.into()),
                ("imag", Val::Int(1000003)),
            ]),
            "float_info" => space(&[
                ("max", f64::MAX.into()),
                ("min", f64::MIN_POSITIVE.into()),
                ("epsilon", f64::EPSILON.into()),
                ("dig", 15.into()),
                ("mant_dig", 53.into()),
            ]),
            _ => None,
        }
    }

    native_module!("sys"; exit, intern, getdefaultencoding, getfilesystemencoding, getrecursionlimit, setrecursionlimit, audit, getsizeof, exc_info => others);
}

pub mod errno {
    use super::*;

    fn others(name: Sym) -> Option<Val> {
        Some(Val::Int(match &*name.name() {
            "EPERM" => libc::EPERM,
            "ENOENT" => libc::ENOENT,
            "EACCES" => libc::EACCES,
            "EEXIST" => libc::EEXIST,
            "ENOTDIR" => libc::ENOTDIR,
            "EISDIR" => libc::EISDIR,
            "EINVAL" => libc::EINVAL,
            "ENOSPC" => libc::ENOSPC,
            "EBADF" => libc::EBADF,
            "ELOOP" => libc::ELOOP,
            "ENODATA" => libc::ENODATA,
            "ENOTSUP" => libc::ENOTSUP,
            "ENOTSOCK" => libc::ENOTSOCK,
            "ENOTEMPTY" => libc::ENOTEMPTY,
            "EADDRINUSE" => libc::EADDRINUSE,
            "ESRCH" => libc::ESRCH,
            "EXDEV" => libc::EXDEV,
            "EAGAIN" => libc::EAGAIN,
            "ENAMETOOLONG" => libc::ENAMETOOLONG,
            _ => return None,
        } as i64))
    }

    pub fn strerror(args: Args) -> R {
        Ok(Val::str(std::io::Error::from_raw_os_error(index_of(&args.pos[0])? as i32).to_string()))
    }

    native_module!("errno"; strerror => others);
}

pub mod stat_ {
    use super::*;

    fn kind(args: &Args, want: u32) -> R {
        Ok(Val::Bool(index_of(&args.pos[0])? as u32 & libc::S_IFMT == want))
    }
    #[allow(non_snake_case)]
    pub fn S_ISDIR(args: Args) -> R {
        kind(&args, libc::S_IFDIR)
    }
    #[allow(non_snake_case)]
    pub fn S_ISREG(args: Args) -> R {
        kind(&args, libc::S_IFREG)
    }
    #[allow(non_snake_case)]
    pub fn S_ISLNK(args: Args) -> R {
        kind(&args, libc::S_IFLNK)
    }
    #[allow(non_snake_case)]
    pub fn S_ISFIFO(args: Args) -> R {
        kind(&args, libc::S_IFIFO)
    }
    #[allow(non_snake_case)]
    pub fn S_ISBLK(args: Args) -> R {
        kind(&args, libc::S_IFBLK)
    }
    #[allow(non_snake_case)]
    pub fn S_ISCHR(args: Args) -> R {
        kind(&args, libc::S_IFCHR)
    }
    #[allow(non_snake_case)]
    pub fn S_ISSOCK(args: Args) -> R {
        kind(&args, libc::S_IFSOCK)
    }
    #[allow(non_snake_case)]
    pub fn S_IMODE(args: Args) -> R {
        Ok((index_of(&args.pos[0])? & 0o7777).into())
    }

    fn others(name: Sym) -> Option<Val> {
        Some(Val::Int(match &*name.name() {
            "S_IRUSR" => 0o400,
            "S_IWUSR" => 0o200,
            "S_IXUSR" => 0o100,
            "S_IRWXU" => 0o700,
            "S_IRGRP" => 0o40,
            "S_IWGRP" => 0o20,
            "S_IXGRP" => 0o10,
            "S_IROTH" => 4,
            "S_IWOTH" => 2,
            "S_IXOTH" => 1,
            "S_IFREG" => libc::S_IFREG as i64,
            "S_IFDIR" => libc::S_IFDIR as i64,
            "S_IFLNK" => libc::S_IFLNK as i64,
            "FILE_ATTRIBUTE_REPARSE_POINT" => 1024,
            "IO_REPARSE_TAG_MOUNT_POINT" => 0xA0000003,
            _ => return None,
        }))
    }

    native_module!("stat"; S_ISDIR, S_ISREG, S_ISLNK, S_ISFIFO, S_ISBLK, S_ISCHR, S_ISSOCK, S_IMODE => others);
}

pub mod platform {
    use super::*;

    fn uts(get: fn(&libc::utsname) -> &[libc::c_char]) -> R {
        let mut u: libc::utsname = unsafe { std::mem::zeroed() };
        unsafe { libc::uname(&mut u) };
        Ok(Val::str(get(&u).iter().take_while(|c| **c != 0).map(|c| *c as u8 as char).collect::<String>()))
    }
    pub fn system(_: Args) -> R {
        Ok(Val::str("Linux"))
    }
    pub fn machine(_: Args) -> R {
        uts(|u| &u.machine)
    }
    pub fn release(_: Args) -> R {
        uts(|u| &u.release)
    }
    pub fn node(_: Args) -> R {
        uts(|u| &u.nodename)
    }
    pub fn python_version(_: Args) -> R {
        Ok(Val::str("3.12.16"))
    }

    native_module!("platform"; system, machine, release, node, python_version);
}

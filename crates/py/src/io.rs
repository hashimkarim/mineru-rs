//! Streams in memory and on disk, and `memoryview`.

use crate::*;
use std::cell::{Cell, RefCell};
use std::fs::File;
use std::io::{Read, Seek, SeekFrom, Write};
use std::rc::Rc;

pub struct MemoryView {
    base: Val,
    from: usize,
    len: usize,
}

impl MemoryView {
    pub fn bytes(&self) -> Vec<u8> {
        buffer(&self.base).map_or(vec![], |b| b[self.from..self.from + self.len].to_vec())
    }
}

pub fn memoryview(v: &Val) -> R {
    if let Some(m) = v.as_native::<MemoryView>() {
        return Ok(Val::native(MemoryView { base: m.base.clone(), from: m.from, len: m.len }));
    }
    match buffer(v) {
        Some(b) => {
            let len = b.len();
            Ok(Val::native(MemoryView { base: v.clone(), from: 0, len }))
        }
        None => raise(T::TypeError, format!("memoryview: a bytes-like object is required, not '{}'", type_name(v))),
    }
}

impl Native for MemoryView {
    fn buffer(&self) -> Option<(std::borrow::Cow<'_, [u8]>, char)> {
        Some((self.bytes().into(), 'B'))
    }
    fn class(&self) -> Rc<Class> {
        cls(T::MemoryView)
    }
    fn getattr(&self, _: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::nbytes => Some(self.len.into()),
            S::itemsize => Some(Val::Int(1)),
            S::ndim => Some(Val::Int(1)),
            S::obj => Some(self.base.clone()),
            S::readonly => Some(Val::Bool(!matches!(self.base, Val::ByteArray(_)))),
            S::format => Some(Val::str("B")),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        &["tobytes", "release", "cast", "toreadonly", "tolist", "hex"]
    }
    fn call_method(&self, this: &Val, name: Sym, _: &mut Args) -> R<Option<Val>> {
        Ok(match name {
            S::tobytes | S::__bytes__ => Some(Val::bytes(self.bytes())),
            S::release => Some(Val::None),
            S::cast | S::toreadonly => Some(this.clone()),
            S::tolist => Some(Val::list(self.bytes().into_iter().map(Into::into).collect())),
            S::hex => Some(Val::str(self.bytes().iter().map(|b| format!("{b:02x}")).collect::<String>())),
            _ => None,
        })
    }
    fn len(&self) -> Option<R<usize>> {
        Some(Ok(self.len))
    }
    fn getitem(&self, key: &Val) -> R {
        if let Val::Slice(s) = key {
            let (from, to, step) = slice_bounds(&s[0], &s[1], &s[2], self.len)?;
            if step == 1 {
                let len = (to - from).max(0) as usize;
                return Ok(Val::native(MemoryView {
                    base: self.base.clone(),
                    from: self.from + from.min(self.len as i64) as usize,
                    len,
                }));
            }
            return memoryview(&slice(&Val::bytes(self.bytes()), &s[0], &s[1], &s[2])?);
        }
        let i = index_of(key)?;
        let i = if i < 0 { i + self.len as i64 } else { i };
        if !(0..self.len as i64).contains(&i) {
            return raise(T::IndexError, "index out of bounds on dimension 1");
        }
        Ok(buffer(&self.base).map_or(0, |b| b[self.from + i as usize]).into())
    }
    fn setitem(&self, key: &Val, value: Val) -> R<()> {
        let Val::ByteArray(b) = &self.base else { return raise(T::TypeError, "cannot modify read-only memory") };
        if let Val::Slice(s) = key {
            let (from, to, _) = slice_bounds(&s[0], &s[1], &s[2], self.len)?;
            let new = buffer(&value).unwrap_or_default().into_owned();
            if new.len() as i64 != to - from {
                return raise(T::ValueError, "memoryview assignment: lvalue and rvalue have different structures");
            }
            b.borrow_mut()[self.from + from as usize..self.from + to as usize].copy_from_slice(&new);
            return Ok(());
        }
        let i = index_of(key)?;
        let i = if i < 0 { i + self.len as i64 } else { i };
        b.borrow_mut()[self.from + i as usize] = index_of(&value)? as u8;
        Ok(())
    }
    fn iter(&self, _: &Val) -> R<It> {
        Ok(It::Bytes(Rc::new(self.bytes()), 0))
    }
    fn eq(&self, _: &Val, other: &Val) -> R<Option<Val>> {
        Ok(buffer(other).map(|b| Val::Bool(b[..] == self.bytes()[..])))
    }
    fn hash(&self) -> R<Option<i64>> {
        Ok(Some(hash::bytes(&self.bytes())))
    }
    fn repr(&self) -> R<String> {
        Ok("<memory at 0x7f0000000000>".into())
    }
}

/// An error of the operating system as the exception Python raises for it.
pub fn os_error(e: &std::io::Error, path: Option<&str>) -> Exc {
    use std::io::ErrorKind as K;
    let t = match e.kind() {
        K::NotFound => T::FileNotFoundError,
        K::PermissionDenied => T::PermissionError,
        K::AlreadyExists => T::FileExistsError,
        K::IsADirectory => T::IsADirectoryError,
        K::NotADirectory => T::NotADirectoryError,
        K::TimedOut => T::TimeoutError,
        K::BrokenPipe => T::BrokenPipeError,
        K::ConnectionRefused => T::ConnectionRefusedError,
        K::ConnectionReset => T::ConnectionResetError,
        _ => T::OSError,
    };
    let text = e.to_string();
    let text = text.split(" (os error").next().unwrap_or("").to_string();
    let mut args = Args::from([e.raw_os_error().unwrap_or(0).into(), Val::str(text)]);
    if let Some(p) = path {
        args.push(Val::str(p));
    }
    construct(t, args).map_or_else(|e| e, raised)
}

pub fn write_out(fd: i32, data: &[u8]) -> R<()> {
    let r = if fd == 2 { std::io::stderr().write_all(data) } else { std::io::stdout().lock().write_all(data) };
    r.map_err(|e| os_error(&e, None))
}

enum Store {
    Memory(Vec<u8>, usize),
    /// Characters and the position among them.
    Text(Vec<char>, usize),
    Disk(File),
    Out(i32),
    Closed,
}

/// `BytesIO`, `StringIO`, files and the standard streams.
pub struct Stream {
    store: RefCell<Store>,
    text: bool,
    kind: &'static str,
    name: Val,
    mode: String,
    /// `newline` other than the default keeps line ends as they are.
    keep_newlines: bool,
    append: bool,
    encoding: String,
    errors: String,
    /// Text that was read ahead of the lines given so far.
    ahead: RefCell<Option<(Vec<char>, usize)>>,
    remove: Cell<bool>,
}

impl Stream {
    fn memory(store: Store, text: bool, kind: &'static str) -> Stream {
        Stream {
            store: store.into(),
            text,
            kind,
            name: Val::None,
            mode: "rb+".into(),
            keep_newlines: true,
            append: false,
            encoding: "utf-8".into(),
            errors: "strict".into(),
            ahead: RefCell::new(None),
            remove: Cell::new(false),
        }
    }

    pub fn file(file: File, name: Val, mode: &str, keep_newlines: bool) -> Stream {
        Stream {
            store: Store::Disk(file).into(),
            text: !mode.contains('b'),
            kind: "file",
            name,
            mode: mode.into(),
            keep_newlines,
            append: mode.contains('a'),
            encoding: "utf-8".into(),
            errors: "strict".into(),
            ahead: RefCell::new(None),
            remove: Cell::new(false),
        }
    }

    pub fn delete_at_close(self) -> Stream {
        self.remove.set(true);
        self
    }

    /// The whole content of a stream in memory.
    pub fn content(&self) -> Option<Vec<u8>> {
        match &*self.store.borrow() {
            Store::Memory(d, _) => Some(d.clone()),
            Store::Text(t, _) => Some(t.iter().collect::<String>().into_bytes()),
            _ => None,
        }
    }

    fn closed<V>() -> R<V> {
        raise(T::ValueError, "I/O operation on closed file")
    }

    pub fn read(&self, n: Option<usize>) -> R {
        if self.text && matches!(&*self.store.borrow(), Store::Disk(_)) {
            return self.with_text(|t, at| {
                let end = n.map_or(t.len(), |n| (*at + n).min(t.len()));
                let s: String = t[(*at).min(end)..end].iter().collect();
                *at = end;
                Val::str(s)
            });
        }
        Ok(match &mut *self.store.borrow_mut() {
            Store::Memory(d, at) => {
                let from = (*at).min(d.len());
                let end = n.map_or(d.len(), |n| from.saturating_add(n).min(d.len()));
                *at = (*at).max(end);
                Val::bytes(&d[from..end])
            }
            Store::Text(t, at) => {
                let from = (*at).min(t.len());
                let end = n.map_or(t.len(), |n| from.saturating_add(n).min(t.len()));
                *at = (*at).max(end);
                Val::str(t[from..end].iter().collect::<String>())
            }
            Store::Disk(f) => {
                let mut out = vec![];
                let r = match n {
                    Some(n) => f.take(n as u64).read_to_end(&mut out),
                    None => f.read_to_end(&mut out),
                };
                r.map_err(|e| os_error(&e, None))?;
                Val::bytes(out)
            }
            Store::Out(_) => return raise(T::OSError, "not readable"),
            Store::Closed => return Self::closed(),
        })
    }

    fn with_text(&self, f: impl FnOnce(&[char], &mut usize) -> Val) -> R {
        let mut ahead = self.ahead.borrow_mut();
        if ahead.is_none() {
            let Store::Disk(file) = &mut *self.store.borrow_mut() else { return Self::closed() };
            let mut data = vec![];
            file.read_to_end(&mut data).map_err(|e| os_error(&e, None))?;
            let s = codecs::decode(&data, &self.encoding, &self.errors)?;
            let s = if self.keep_newlines { s } else { s.replace("\r\n", "\n").replace('\r', "\n") };
            *ahead = Some((s.chars().collect(), 0));
        }
        let Some((t, at)) = ahead.as_mut() else { return Self::closed() };
        Ok(f(t, at))
    }

    fn line(&self) -> R {
        let end_of = |t: &[char], at: usize| {
            t[at.min(t.len())..].iter().position(|c| *c == '\n').map_or(t.len(), |i| at + i + 1)
        };
        if self.text && matches!(&*self.store.borrow(), Store::Disk(_)) {
            return self.with_text(|t, at| {
                let end = end_of(t, *at);
                let s: String = t[*at..end].iter().collect();
                *at = end;
                Val::str(s)
            });
        }
        Ok(match &mut *self.store.borrow_mut() {
            Store::Memory(d, at) => {
                let from = (*at).min(d.len());
                let end = d[from..].iter().position(|b| *b == b'\n').map_or(d.len(), |i| from + i + 1);
                *at = end.max(*at);
                Val::bytes(&d[from..end])
            }
            Store::Text(t, at) => {
                let from = (*at).min(t.len());
                let end = end_of(t, from);
                *at = end.max(*at);
                Val::str(t[from..end].iter().collect::<String>())
            }
            Store::Disk(f) => {
                let (mut out, mut b) = (vec![], [0]);
                while f.read(&mut b).map_err(|e| os_error(&e, None))? == 1 {
                    out.push(b[0]);
                    if b[0] == b'\n' {
                        break;
                    }
                }
                Val::bytes(out)
            }
            Store::Out(_) => return raise(T::OSError, "not readable"),
            Store::Closed => return Self::closed(),
        })
    }

    pub fn write(&self, v: &Val) -> R {
        let mut store = self.store.borrow_mut();
        if self.text {
            let Val::Str(s) = &v.plain() else {
                return raise(T::TypeError, format!("write() argument must be str, not {}", type_name(v)));
            };
            match &mut *store {
                Store::Text(t, at) => {
                    if *at > t.len() {
                        t.resize(*at, '\0');
                    }
                    let new: Vec<char> = s.chars().collect();
                    let end = (*at + new.len()).min(t.len());
                    let n = new.len();
                    t.splice(*at..end, new);
                    *at += n;
                }
                Store::Disk(f) => {
                    f.write_all(&codecs::encode(s, &self.encoding, &self.errors)?).map_err(|e| os_error(&e, None))?
                }
                Store::Out(fd) => write_out(*fd, s.as_bytes())?,
                _ => return Self::closed(),
            }
            return Ok(s.count().into());
        }
        let Some(data) = buffer(v) else {
            return raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(v)));
        };
        match &mut *store {
            Store::Memory(d, at) => {
                if *at > d.len() {
                    d.resize(*at, 0);
                }
                let end = (*at + data.len()).min(d.len());
                d.splice(*at..end, data.iter().copied());
                *at += data.len();
            }
            Store::Disk(f) => {
                if self.append {
                    f.seek(SeekFrom::End(0)).map_err(|e| os_error(&e, None))?;
                }
                f.write_all(&data).map_err(|e| os_error(&e, None))?
            }
            Store::Out(fd) => write_out(*fd, &data)?,
            _ => return Self::closed(),
        }
        Ok(data.len().into())
    }

    fn seek(&self, to: i64, whence: i64) -> R {
        *self.ahead.borrow_mut() = None;
        Ok(match &mut *self.store.borrow_mut() {
            Store::Memory(d, at) => {
                *at = (match whence {
                    1 => *at as i64,
                    2 => d.len() as i64,
                    _ => 0,
                } + to)
                    .max(0) as usize;
                if whence == 0 && to < 0 {
                    return raise(T::ValueError, format!("negative seek value {to}"));
                }
                (*at).into()
            }
            Store::Text(t, at) => {
                *at = (match whence {
                    1 => *at as i64,
                    2 => t.len() as i64,
                    _ => 0,
                } + to)
                    .max(0) as usize;
                (*at).into()
            }
            Store::Disk(f) => {
                let to = match whence {
                    1 => SeekFrom::Current(to),
                    2 => SeekFrom::End(to),
                    _ => SeekFrom::Start(to as u64),
                };
                f.seek(to).map_err(|e| os_error(&e, None))?.into()
            }
            _ => return Self::closed(),
        })
    }

    pub fn close(&self) {
        *self.store.borrow_mut() = Store::Closed;
        if self.remove.take()
            && let Val::Str(s) = &self.name
        {
            let _ = std::fs::remove_file(&**s);
        }
    }
}

impl Drop for Stream {
    fn drop(&mut self) {
        self.close();
    }
}

impl Native for Stream {
    fn class(&self) -> Rc<Class> {
        match self.kind {
            "BytesIO" => thread_class!("BytesIO", "_io"),
            "StringIO" => thread_class!("StringIO", "_io"),
            _ if self.text => thread_class!("TextIOWrapper", "_io"),
            _ => thread_class!("BufferedReader", "_io"),
        }
    }
    fn getattr(&self, this: &Val, name: Sym) -> R<Option<Val>> {
        Ok(match name {
            S::closed => Some(Val::Bool(matches!(&*self.store.borrow(), Store::Closed))),
            S::name if self.kind == "file" => Some(self.name.clone()),
            S::mode if self.kind == "file" => Some(Val::str(self.mode.clone())),
            S::buffer if self.kind == "file" => Some(this.clone()),
            S::encoding if self.text => Some(Val::str("utf-8")),
            _ => None,
        })
    }
    fn methods(&self) -> &'static [&'static str] {
        let all = &[
            "getvalue",
            "getbuffer",
            "read",
            "read1",
            "readline",
            "readlines",
            "write",
            "writelines",
            "seek",
            "tell",
            "truncate",
            "flush",
            "close",
            "seekable",
            "readable",
            "writable",
            "isatty",
            "fileno",
        ];
        if self.kind == "file" { &all[2..] } else { all }
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let count = |args: &Args| -> R<Option<usize>> {
            match args.pos.first() {
                None | Some(Val::None) => Ok(None),
                Some(v) => Ok(usize::try_from(index_of(v)?).ok()),
            }
        };
        Ok(Some(match name {
            S::read | S::read1 => self.read(count(args)?)?,
            S::readline => self.line()?,
            S::readlines => Val::list(to_vec(this)?),
            S::write => self.write(&args.pos[0])?,
            S::writelines => {
                for v in to_vec(&args.pos[0])? {
                    self.write(&v)?;
                }
                Val::None
            }
            S::seek => self.seek(index_of(&args.pos[0])?, args.pos.get(1).map_or(Ok(0), index_of)?)?,
            S::tell => self.seek(0, 1)?,
            S::getvalue => match &*self.store.borrow() {
                Store::Memory(d, _) => Val::bytes(d.clone()),
                Store::Text(t, _) => Val::str(t.iter().collect::<String>()),
                _ => return Self::closed(),
            },
            S::getbuffer => memoryview(&Val::bytes(self.content().unwrap_or_default()))?,
            S::truncate => {
                let n = match count(args)? {
                    Some(n) => n,
                    None => index_of(&self.seek(0, 1)?)? as usize,
                };
                match &mut *self.store.borrow_mut() {
                    Store::Memory(d, _) => d.truncate(n),
                    Store::Text(t, _) => t.truncate(n),
                    Store::Disk(f) => f.set_len(n as u64).map_err(|e| os_error(&e, None))?,
                    _ => return Self::closed(),
                }
                n.into()
            }
            S::flush => {
                if let Store::Out(_) = &*self.store.borrow() {
                    let _ = std::io::stdout().flush();
                }
                Val::None
            }
            S::close => {
                self.close();
                Val::None
            }
            S::seekable => Val::Bool(!matches!(&*self.store.borrow(), Store::Out(_))),
            S::readable => Val::Bool(self.kind != "file" || self.mode.contains(['r', '+'])),
            S::writable => Val::Bool(self.kind != "file" || self.mode.contains(['w', 'a', '+', 'x'])),
            S::isatty => {
                use std::io::IsTerminal;
                Val::Bool(match &*self.store.borrow() {
                    Store::Out(2) => std::io::stderr().is_terminal(),
                    Store::Out(_) => std::io::stdout().is_terminal(),
                    _ => false,
                })
            }
            S::fileno => {
                use std::os::fd::AsRawFd;
                match &*self.store.borrow() {
                    Store::Disk(f) => f.as_raw_fd().into(),
                    Store::Out(fd) => (*fd).into(),
                    _ => return raise(T::OSError, "fileno"),
                }
            }
            _ => return Ok(None),
        }))
    }
    fn iter(&self, this: &Val) -> R<It> {
        let this = this.clone();
        Ok(It::Fn(Box::new(move || {
            let Some(s) = this.as_native::<Stream>() else { return Ok(None) };
            let line = s.line()?;
            Ok(truthy(&line)?.then_some(line))
        })))
    }
    fn exit(&self, _: &Val, _: Option<&Exc>) -> R<bool> {
        self.close();
        Ok(false)
    }
    fn repr(&self) -> R<String> {
        Ok(if self.kind == "file" {
            format!("<_io.{} name={}>", &*self.class().name, &*repr(&self.name)?)
        } else {
            format!("<_io.{} object at 0x7f0000000000>", self.kind)
        })
    }
}

#[allow(non_snake_case)]
pub fn BytesIO(args: Args) -> R {
    let [data] = args.bind("BytesIO", ["initial_bytes"], 0)?;
    let data = match &data {
        Val::Unbound | Val::None => vec![],
        v => match buffer(v) {
            Some(b) => b.into_owned(),
            None => return raise(T::TypeError, format!("a bytes-like object is required, not '{}'", type_name(v))),
        },
    };
    Ok(Val::native(Stream::memory(Store::Memory(data, 0), false, "BytesIO")))
}

#[allow(non_snake_case)]
pub fn StringIO(args: Args) -> R {
    let [text, _newline] = args.bind("StringIO", ["initial_value", "newline"], 0)?;
    let text = if matches!(text, Val::Unbound | Val::None) { vec![] } else { str(&text)?.chars().collect() };
    Ok(Val::native(Stream::memory(Store::Text(text, 0), true, "StringIO")))
}

pub fn std_stream(fd: i32) -> Val {
    let mut s = Stream::memory(Store::Out(fd), true, "file");
    s.name = Val::str(if fd == 2 { "<stderr>" } else { "<stdout>" });
    s.mode = "w".into();
    Val::native(s)
}

/// A path as text: `str`, `bytes` or something with `__fspath__`.
pub fn fspath(v: &Val) -> R<Str> {
    match v {
        Val::Str(s) => Ok(s.clone()),
        Val::Bytes(b) => Ok(Str::new(codecs::decode(b, "utf-8", "surrogateescape")?)),
        v => match lookup(v, S::__fspath__)? {
            Some(f) => fspath(&call0(&f)?),
            None => raise(T::TypeError, format!("expected str, bytes or os.PathLike object, not {}", type_name(v))),
        },
    }
}

pub fn open(args: Args) -> R {
    let [file, mode, _buffering, encoding, errors, newline, _closefd, _opener] =
        args.bind("open", ["file", "mode", "buffering", "encoding", "errors", "newline", "closefd", "opener"], 1)?;
    let mode = if matches!(mode, Val::Unbound) { Str::new("r") } else { str(&mode)? };
    let given = |v: &Val, default: &str| -> R<String> {
        if matches!(v, Val::Unbound | Val::None) { Ok(default.into()) } else { str(v).map(|s| s.to_string()) }
    };
    let (encoding, errors) = (given(&encoding, "utf-8")?, given(&errors, "strict")?);
    let made = |f: File, name: Val, keep: bool| {
        let mut s = Stream::file(f, name, &mode, keep);
        (s.encoding, s.errors) = (encoding.clone(), errors.clone());
        Val::native(s)
    };
    if let Val::Int(fd) = &file {
        use std::os::fd::FromRawFd;
        // SAFETY: the caller passes a descriptor that it opened and gives up.
        let f = unsafe { File::from_raw_fd(*fd as i32) };
        return Ok(made(f, file.clone(), true));
    }
    let path = fspath(&file)?;
    let mut o = std::fs::OpenOptions::new();
    let plus = mode.contains('+');
    if mode.contains('w') {
        o.write(true).create(true).truncate(true).read(plus);
    } else if mode.contains('a') {
        o.append(true).create(true).read(plus);
    } else if mode.contains('x') {
        o.write(true).create_new(true).read(plus);
    } else {
        o.read(true).write(plus);
    }
    let f = o.open(&*path).map_err(|e| os_error(&e, Some(&path)))?;
    if f.metadata().is_ok_and(|m| m.is_dir()) {
        return Err(os_error(&std::io::Error::from_raw_os_error(21), Some(&path)));
    }
    Ok(made(f, Val::Str(path), matches!(&newline, Val::Str(_))))
}

/// `text_encoding(encoding)`: the default is what `locale` says.
pub fn text_encoding(args: Args) -> R {
    Ok(match args.pos.first() {
        Some(v) if !v.is_none() => v.clone(),
        _ => Val::str("locale"),
    })
}

native_module!("io"; text_encoding, BytesIO, StringIO, open; SEEK_SET = Val::Int(0), SEEK_CUR = Val::Int(1), SEEK_END = Val::Int(2), UnsupportedOperation = tval(T::OSError));

//! Exceptions: ordinary objects that travel as the error of a `Result`.

use crate::*;
use std::fmt;
use std::rc::Rc;

/// A raised exception.
#[derive(Clone)]
pub struct Exc(pub Rc<Obj>);

pub type R<V = Val> = Result<V, Exc>;

/// With `PY_TRACE` set, shows from where an exception comes, as there are no
/// tracebacks.
#[cold]
fn trace(message: &str) {
    static WANTED: std::sync::LazyLock<bool> = std::sync::LazyLock::new(|| std::env::var_os("PY_TRACE").is_some());
    if !*WANTED {
        return;
    }
    let all = std::backtrace::Backtrace::force_capture().to_string();
    let mut lines = all.lines().peekable();
    eprintln!("raised: {message}");
    let mut shown = 0;
    while let Some(l) = lines.next() {
        if let Some(at) =
            lines.peek().filter(|a| a.trim_start().starts_with("at ./crates/") && !a.contains("crates/py/src/"))
        {
            eprintln!("    {} {}", l.trim(), at.trim());
            shown += 1;
            if shown > 25 {
                break;
            }
        }
    }
}

/// A new exception with a message as its only argument.
#[cold]
pub fn exc(kind: T, message: impl Into<Box<str>>) -> Exc {
    let message = message.into();
    trace(&message);
    Exc(blank(&cls(kind), Val::tuple([Val::str(message)])))
}

#[cold]
pub fn raise<V>(kind: T, message: impl Into<Box<str>>) -> R<V> {
    Err(exc(kind, message))
}

#[cold]
pub fn key_error<V>(key: &Val) -> R<V> {
    if let Ok(k) = repr(key) {
        trace(&format!("KeyError {k}"));
    }
    Err(Exc(blank(&cls(T::KeyError), Val::tuple([key.clone()]))))
}

/// `raise value`, with a class or an instance.
#[cold]
pub fn raised(value: Val) -> Exc {
    if let Val::Obj(o) = &value {
        trace(&o.cls.name);
    }
    let value = match value {
        Val::Class(_) => match call(&value, Args::default()) {
            Ok(v) => v,
            Err(e) => return e,
        },
        v => v,
    };
    match value {
        Val::Obj(o) if o.cls.derives(T::BaseException) => Exc(o),
        _ => exc(T::TypeError, "exceptions must derive from BaseException"),
    }
}

/// `raise value from cause`
#[cold]
pub fn raised_from(value: Val, cause: Val) -> Exc {
    let e = raised(value);
    let cause = if cause.is_none() { Val::None } else { raised(cause).val() };
    e.0.set(S::__cause__, cause);
    e.0.set(S::__suppress_context__, Val::Bool(true));
    e
}

/// Attributes that some exceptions take from their arguments.
pub fn fill(o: &Obj, t: T, args: &Args) -> R<()> {
    let class = cls(t);
    if class.derives(T::OSError) && args.pos.len() >= 2 {
        o.set(S::errno, args.pos[0].clone());
        o.set(S::strerror, args.pos[1].clone());
        if let Some(name) = args.pos.get(2) {
            o.set(S::filename, name.clone());
        }
    } else if t == T::StopIteration {
        o.set(S::value, args.pos.first().cloned().unwrap_or(Val::None));
    } else if t == T::SystemExit {
        o.set(S::code, args.pos.first().cloned().unwrap_or(Val::None));
    } else if matches!(t, T::UnicodeDecodeError | T::UnicodeEncodeError) && args.pos.len() == 5 {
        for (name, v) in [S::encoding, S::object, S::start, S::end, S::reason].into_iter().zip(args.pos.iter()) {
            o.set(name, v.clone());
        }
    }
    Ok(())
}

impl Exc {
    pub fn val(&self) -> Val {
        Val::Obj(self.0.clone())
    }

    /// `except kind`
    pub fn is(&self, kind: T) -> bool {
        self.0.cls.derives(kind)
    }

    /// `except value`, where the value is a class or a tuple of them.
    pub fn matches(&self, value: &Val) -> R<bool> {
        Ok(match value {
            Val::Class(c) => self.0.cls.is_subclass(c),
            Val::Tuple(all) => {
                for c in all.iter() {
                    if self.matches(c)? {
                        return Ok(true);
                    }
                }
                false
            }
            _ => return raise(T::TypeError, "catching classes that do not inherit from BaseException is not allowed"),
        })
    }

    pub fn args(&self) -> Val {
        self.0.base.borrow().clone()
    }

    /// `str(e)`
    pub fn message(&self) -> String {
        str(&self.val()).map_or_else(|_| "<exception str() failed>".into(), |s| s.to_string())
    }

    /// The exception that was being handled when this one was raised.
    pub fn during(self, handled: &Exc) -> Exc {
        if !Rc::ptr_eq(&self.0, &handled.0) && self.0.get(S::__context__).is_none() {
            self.0.set(S::__context__, handled.val());
        }
        self
    }
}

impl fmt::Display for Exc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = self.message();
        let name = self.0.cls.full_name();
        if message.is_empty() { f.write_str(&name) } else { write!(f, "{name}: {message}") }
    }
}

impl fmt::Debug for Exc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl std::error::Error for Exc {}

/// `str(e)` for the builtin exceptions.
pub fn exception_str(o: &Obj) -> R<String> {
    let args = o.base.borrow().clone();
    let Val::Tuple(args) = &args else { return Ok(String::new()) };
    if o.cls.derives(T::KeyError) && args.len() == 1 {
        return repr(&args[0]).map(|s| s.to_string());
    }
    if o.cls.derives(T::OSError) && args.len() >= 2 {
        let base = format!("[Errno {}] {}", &*str(&args[0])?, &*str(&args[1])?);
        return Ok(match args.get(2) {
            Some(name) => format!("{base}: {}", &*repr(name)?),
            None => base,
        });
    }
    if args.len() == 5 && (o.cls.derives(T::UnicodeDecodeError) || o.cls.derives(T::UnicodeEncodeError)) {
        return unicode_error(o, args);
    }
    Ok(match &args[..] {
        [] => String::new(),
        [only] => str(only)?.to_string(),
        _ => repr(&Val::Tuple(args.clone()))?.to_string(),
    })
}

fn unicode_error(o: &Obj, args: &Tuple) -> R<String> {
    let (codec, reason) = (str(&args[0])?, str(&args[4])?);
    let (Val::Int(from), Val::Int(to)) = (&args[2], &args[3]) else { return Ok(String::new()) };
    let decode = o.cls.derives(T::UnicodeDecodeError);
    let verb = if decode { "decode" } else { "encode" };
    let (one, many) = if decode { ("byte", "bytes") } else { ("character", "characters") };
    if to - from == 1 {
        let shown = match &args[1] {
            Val::Bytes(b) => b.get(*from as usize).map(|b| format!("0x{b:02x}")).unwrap_or_default(),
            Val::Str(s) => match s.char_at(*from as usize).map_or(0, text::code) {
                c @ 0..=0xff => format!("'\\x{c:02x}'"),
                c @ 0x100..=0xffff => format!("'\\u{c:04x}'"),
                c => format!("'\\U{c:08x}'"),
            },
            _ => String::new(),
        };
        return Ok(format!("'{}' codec can't {verb} {one} {shown} in position {from}: {}", &*codec, &*reason));
    }
    Ok(format!("'{}' codec can't {verb} {many} in position {from}-{}: {}", &*codec, to - 1, &*reason))
}

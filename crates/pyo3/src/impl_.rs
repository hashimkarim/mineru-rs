//! What the code that the attributes write calls.

use crate::convert::{FromPyObject, IntoPyObject};
use crate::types::PyModule;
use crate::{Bound, PyClass, PyErr, PyResult, sym};
use py::{Args, Class, Exc, It, Native, R, Str, Sym, T, Val};
use std::cell::RefCell;
use std::ops::Deref;
use std::rc::Rc;

/// What `#[pymethods]` writes for a class.
pub trait PyMethods: Sized {
    const METHODS: &'static [&'static str];
    const ITERATES: bool;
    const NEW: Option<fn(Args) -> R<Self>>;
    const STATICS: &'static [(&'static str, fn(Args) -> R)];
    fn call(this: &Val, name: &str, args: Args) -> R<Option<Val>>;
    fn get(this: &Val, name: &str) -> R<Option<Val>>;
    fn len(this: &Val) -> Option<R<usize>>;
}

/// An instance.
pub struct Cell<X: PyClass>(pub RefCell<X>);

pub fn instance<X: PyClass>(value: X) -> Val {
    Val::Native(Rc::new(Cell(RefCell::new(value))))
}

impl<X: PyClass> Cell<X> {
    /// The value that holds this object, for methods that get no `this`.
    fn this(&self) -> Val {
        let at = self as *const Self;
        // Every instance is made by `instance`, inside an `Rc`.
        unsafe {
            Rc::increment_strong_count(at);
            Val::Native(Rc::from_raw(at))
        }
    }
}

impl<X: PyClass> Native for Cell<X> {
    fn class(&self) -> Rc<Class> {
        X::class()
    }
    fn getattr(&self, this: &Val, name: Sym) -> R<Option<Val>> {
        X::get(this, &name.name())
    }
    fn call_method(&self, this: &Val, name: Sym, args: &mut Args) -> R<Option<Val>> {
        let n = name.name();
        if !X::METHODS.contains(&&*n) {
            return Ok(None);
        }
        X::call(this, &n, std::mem::take(args))
    }
    fn methods(&self) -> &'static [&'static str] {
        X::METHODS
    }
    fn len(&self) -> Option<R<usize>> {
        X::len(&self.this())
    }
    fn iter(&self, this: &Val) -> R<It> {
        if X::ITERATES {
            Ok(It::Object(this.clone()))
        } else {
            py::raise(T::TypeError, format!("'{}' object is not iterable", &*X::class().name))
        }
    }
    fn iterates(&self) -> bool {
        X::ITERATES
    }
    fn next(&self) -> Option<R<Option<Val>>> {
        if !X::ITERATES {
            return None;
        }
        // `None` ends the iteration, as in PyO3.
        Some(X::call(&self.this(), "__next__", Args::default()).map(|v| v.filter(|v| !v.is_none())))
    }
    fn repr(&self) -> R<String> {
        Ok(format!("<{}.{} object at 0x7f0000000000>", &*X::class().module, &*X::class().name))
    }
}

pub fn class_with<X: PyClass>(name: &str, module: &str) -> Rc<Class> {
    let c = Class::native(name, module, vec![]);
    c.make.set(Some(|class, args| match X::NEW {
        Some(new) => Ok(instance(new(args)?)),
        None => py::raise(T::TypeError, format!("cannot create '{}' instances", class.full_name())),
    }));
    for (name, f) in X::STATICS {
        c.set(sym(name), py::Func::raw(name, *f));
    }
    c
}

pub fn module_with(name: &str, fill: fn(&Bound<'_, PyModule>) -> PyResult<()>) -> Val {
    let m: Bound<PyModule> = Bound::new_val(py::new_module(name, |_| None));
    fill(&m).unwrap_or_else(|e| panic!("module {name}: {e}"));
    m.v
}

/// An argument of a function; type errors name it.
pub fn argument<X: FromPyObject>(v: &Val, name: &str) -> R<X> {
    X::from_val(v).map_err(|e| {
        if e.0.is(T::TypeError) { py::exc(T::TypeError, format!("argument '{name}': {}", e.0.message())) } else { e.0 }
    })
}

/// What `&[u8]` borrows from.
pub struct ByteSlice(Rc<Vec<u8>>);

impl Deref for ByteSlice {
    type Target = [u8];
    fn deref(&self) -> &[u8] {
        &self.0
    }
}

impl FromPyObject for ByteSlice {
    fn from_val(v: &Val) -> PyResult<ByteSlice> {
        match v.plain() {
            Val::Bytes(b) => Ok(ByteSlice(b)),
            _ => Err(PyErr(py::exc(
                T::TypeError,
                format!("'{}' object is not an instance of 'bytes'", py::type_name(v)),
            ))),
        }
    }
}

/// Results of functions: a value, nothing, or either with an error.
pub trait Output {
    fn output(self) -> R;
}

impl Output for () {
    fn output(self) -> R {
        Ok(Val::None)
    }
}

impl Output for PyResult<()> {
    fn output(self) -> R {
        self.map(|_| Val::None).map_err(|e| e.0)
    }
}

impl<'py, X: IntoPyObject<'py>> Output for X {
    fn output(self) -> R {
        self.into_val().map_err(|e| e.0)
    }
}

impl<'py, X: IntoPyObject<'py>> Output for PyResult<X> {
    fn output(self) -> R {
        self.and_then(X::into_val).map_err(|e| e.0)
    }
}

/// `new` may fail or not.
pub trait IntoResult<X> {
    fn into_result(self) -> PyResult<X>;
}

impl<X: PyClass> IntoResult<X> for X {
    fn into_result(self) -> PyResult<X> {
        Ok(self)
    }
}

impl<X: PyClass> IntoResult<X> for PyResult<X> {
    fn into_result(self) -> PyResult<X> {
        self
    }
}

/// The number that `id` gives.
pub fn identity(v: &Val) -> usize {
    match py::builtins::id(v) {
        Val::Int(i) => i as usize,
        Val::Big(b) => u64::try_from(&*b).unwrap_or(0) as usize,
        _ => 0,
    }
}

/// Text with lone surrogates is no UTF-8.
pub fn encodable(s: &Str) -> R<()> {
    if !s.is_ascii() && s.chars().any(py::text::is_surrogate) {
        return Err(Exc::clone(
            &py::codecs::encode(s, "utf-8", "strict")
                .err()
                .unwrap_or_else(|| py::exc(T::UnicodeError, "surrogates not allowed")),
        ));
    }
    Ok(())
}
